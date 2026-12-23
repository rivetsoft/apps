//! Everything that takes time, on threads: syncing, waiting for new mail, opening messages,
//! sending, finding a provider's servers, signing in, fetching pictures and searching. Each
//! answers on one channel and wakes the window.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::Duration;

use eframe::egui::{self, ColorImage};
use rivet_accounts::Error;
use rivet_accounts::{Client, Provider, Service, signins};
use rivet_mailbox::account::{self, Account, Auth, Credential};
use rivet_mailbox::autoconfig::{self, Found};
use rivet_mailbox::bulk::{self, Done, Job, Outcome};
use rivet_mailbox::cache::{Cache, Summary};
use rivet_mailbox::filter::{self, Filter};
use rivet_mailbox::html::{self, Doc};
use rivet_mailbox::imap::Imap;
use rivet_mailbox::mime::{self, Message};
use rivet_mailbox::sort::Sorter;
use rivet_mailbox::sync::{self, Report};
use rivet_mailbox::unsubscribe;

/// A message opened to read.
pub struct Opened {
    pub msg: Message,
    pub doc: Doc,
    /// Pictures attached to it that its HTML shows (`cid:`), decoded.
    pub inline: Vec<(String, ColorImage)>,
}

pub enum Reply {
    /// What's being done for an account (its address), for the status bar.
    Note {
        who: String,
        text: String,
    },
    Synced {
        id: String,
        cache: Cache,
        report: Report,
    },
    SyncFailed {
        id: String,
        problem: Error,
    },
    Opened {
        key: u64,
        messages: Vec<Opened>,
    },
    /// A message sent from an account (its id): its draft's name, and how it went.
    Sent {
        draft: String,
        result: Result<(), Error>,
    },
    /// An account's drafts put in its Drafts folder: how many went up, or why none could.
    DraftsPut {
        id: String,
        result: Result<usize, Error>,
    },
    Detected {
        email: String,
        found: Result<Found, String>,
    },
    Added(Result<Account, String>),
    /// The server said something changed in an inbox.
    Changed(String),
    Picture {
        url: String,
        image: Option<ColorImage>,
    },
    /// What a search matched in the account with this id.
    Searched {
        id: String,
        query: String,
        hits: Vec<(usize, u32)>,
    },
    /// An account's mail as kept here, read again after another program synced it.
    Reloaded {
        id: String,
        cache: Cache,
    },
    /// An account's mail as kept here, read at the start.
    Loaded {
        id: String,
        cache: Cache,
    },
    /// Changes taken to the server; what it turned down.
    Pushed {
        id: String,
        result: Result<Vec<String>, Error>,
    },
    /// How many messages of a batch of changes (its number) are done.
    BulkProgress {
        batch: u64,
        done: usize,
    },
    /// A batch of changes done, or as far as it got; `undone`: what taking it back did, when
    /// Undo was chosen while it ran.
    BulkDone {
        batch: u64,
        outcome: Result<Outcome, String>,
        undone: Option<Outcome>,
    },
    /// A batch of changes taken back.
    BulkUndone {
        batch: u64,
        outcome: Result<Outcome, String>,
    },
    /// Every message on the server matching a search, by folder.
    Matched {
        query: String,
        found: Result<bulk::Found, String>,
    },
    /// Unsubscribed from a sender (their address), or why it couldn't be done.
    Unsubscribed {
        email: String,
        result: Result<(), String>,
    },
}

/// How to unsubscribe, made ready on the window's thread.
pub enum Unsub {
    /// The list's one-click address (RFC 8058).
    Post(String),
    /// A message to send: who to, and its bytes.
    Send(Vec<String>, Vec<u8>),
}

#[derive(Clone)]
pub struct Worker {
    tx: Sender<Reply>,
    ctx: egui::Context,
}

impl Worker {
    pub fn new(tx: Sender<Reply>, ctx: egui::Context) -> Worker {
        Worker { tx, ctx }
    }

    fn spawn(&self, work: impl FnOnce(&dyn Fn(Reply)) + Send + 'static) {
        let w = self.clone();
        std::thread::spawn(move || {
            let say = |r: Reply| {
                let _ = w.tx.send(r);
                w.ctx.request_repaint();
            };
            work(&say);
        });
    }

    pub fn sync(&self, acct: Account, first: usize, notify: bool) {
        self.spawn(move |say| {
            let mut cache = Cache::open(&acct.id);
            match sync::sync(&acct, &mut cache, first, &|text| say(Reply::Note { who: acct.email.clone(), text })) {
                Ok(report) => {
                    if notify && !report.new_mail.is_empty() {
                        announce(&acct, &report.new_mail);
                    }
                    say(Reply::Synced { id: acct.id.clone(), cache, report });
                }
                Err(problem) => say(Reply::SyncFailed { id: acct.id.clone(), problem }),
            }
        });
    }

    /// Read and make ready the messages of a conversation, from their files.
    pub fn open(&self, key: u64, items: Vec<PathBuf>) {
        self.spawn(move |say| {
            let messages = items.into_iter().filter_map(|path| std::fs::read(path).ok().map(|raw| read(&raw))).collect();
            say(Reply::Opened { key, messages });
        });
    }

    /// Send a message; `draft` names the draft it was written as.
    pub fn send(&self, acct: Account, cache: Cache, to: Vec<String>, bytes: Vec<u8>, draft: String) {
        self.spawn(move |say| {
            say(Reply::Note { who: acct.email.clone(), text: "Sending…".into() });
            let result = sync::send(&acct, &cache, &to, &bytes);
            say(Reply::Sent { draft, result });
        });
    }

    /// Keep a draft's file, off the window's thread.
    pub fn keep_draft(&self, cache: Cache, id: String, file: Vec<u8>) {
        self.spawn(move |_| {
            let _ = cache.keep_draft(&id, &file);
        });
    }

    /// Put an account's drafts that changed in its Drafts folder on the server.
    pub fn put_drafts(&self, acct: Account, cache: Cache) {
        self.spawn(move |say| {
            let result = sync::put_drafts(&acct, &cache);
            say(Reply::DraftsPut { id: acct.id.clone(), result });
        });
    }

    pub fn detect(&self, email: String) {
        self.spawn(move |say| {
            let found = autoconfig::lookup(&email);
            say(Reply::Detected { email, found });
        });
    }

    /// Check an account with a password (usually an app password) can sign in to its server,
    /// keep it once for every Rivet app, then add it here.
    pub fn add_shared(&self, shared: rivet_accounts::passwords::PasswordAccount, password: String, name: String) {
        self.spawn(move |say| {
            let acct = account::from_shared(&shared, &name);
            say(Reply::Note { who: acct.email.clone(), text: format!("Signing in to {}…", acct.imap.host) });
            let cred = Credential::Password { user: acct.user().to_string(), pass: password.clone() };
            let result = Imap::connect(&acct.imap, &cred).map_err(String::from).and_then(|imap| {
                imap.logout();
                let kept = rivet_accounts::passwords::keep(&shared, &password, Some(Service::Mail))?;
                account::add(account::from_shared(&kept, &name), None).inspect_err(|_| rivet_accounts::passwords::release(&kept.id, Service::Mail))
            });
            say(Reply::Added(result));
        });
    }

    /// Add an account another Rivet app or the Online Accounts page already added. A sign-in that
    /// doesn't reach mail yet opens the browser once to add it to the same sign-in.
    pub fn add_existing(&self, entry: rivet_accounts::store::Entry, name: String, cancel: Arc<AtomicBool>) {
        self.spawn(move |say| {
            let result = match entry.kind {
                rivet_accounts::store::Kind::Password(p) => rivet_accounts::passwords::adopt(&p.id, Service::Mail).and_then(|p| account::add(account::from_shared(&p, &name), None).inspect_err(|_| rivet_accounts::passwords::release(&p.id, Service::Mail))),
                rivet_accounts::store::Kind::SignIn(s) => signins::grow(&s, Service::Mail, &cancel).and_then(|s| account::from_sign_in(&s, &name).ok_or_else(|| "This sign-in has no provider.".to_string())).and_then(|a| account::add(a, None)),
            };
            say(Reply::Added(result));
        });
    }

    /// Sign in at Google or Microsoft in the browser, then add the account it signed in to. When
    /// it renews an account's sign-in (again), that account's address must be the one signed in to.
    pub fn add_with_sign_in(&self, name: String, provider: Provider, own: Option<Client>, cancel: Arc<AtomicBool>, again: Option<Account>) {
        self.spawn(move |say| {
            let result = (|| {
                let client = match &own {
                    Some(c) if !c.id.trim().is_empty() => c.clone(),
                    _ => provider.builtin().ok_or_else(|| format!("This build has no {} client ID: use your own.", provider.name()))?,
                };
                let tokens = rivet_accounts::oauth::sign_in(provider, &client, Service::Mail, &cancel)?;
                if tokens.email.is_empty() {
                    return Err(format!("{} didn't say which address was signed in to.", provider.name()));
                }
                let found = autoconfig::known(&tokens.email).filter(|f| f.provider == Some(provider)).unwrap_or_else(|| match provider {
                    Provider::Google => autoconfig::known("x@gmail.com").unwrap_or_else(|| unreachable!()),
                    Provider::Microsoft => autoconfig::known("x@outlook.com").unwrap_or_else(|| unreachable!()),
                });
                if let Some(old) = &again
                    && !old.email.eq_ignore_ascii_case(&tokens.email)
                {
                    return Err(format!("You signed in as {}. Sign in as {} to renew this account.", tokens.email, old.email));
                }
                signins::keep(provider, &tokens.email, &client, own.is_some(), Service::Mail, &tokens)?;
                let acct = Account { email: tokens.email.clone(), name, auth: Auth::SignIn(provider), imap: found.imap, smtp: found.smtp, client: if own.is_some() { client.id.clone() } else { String::new() }, ..Default::default() };
                match again {
                    Some(old) => account::add(Account { auth: Auth::SignIn(provider), client: acct.client, ..old }, None),
                    None => account::add(acct, None),
                }
            })();
            say(Reply::Added(result));
        });
    }

    /// Wait on an account's inbox for new mail until `stop`; after a failure, try again in a
    /// minute.
    pub fn watch(&self, acct: Account, stop: Arc<AtomicBool>) {
        self.spawn(move |say| {
            while !stop.load(Ordering::Relaxed) {
                let id = acct.id.clone();
                let _ = sync::watch(&acct, &stop, || say(Reply::Changed(id.clone())));
                for _ in 0..120 {
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(500));
                }
            }
        });
    }

    /// Fetch pictures from the internet (asked for with Show Images).
    pub fn pictures(&self, urls: Vec<String>) {
        for url in urls {
            self.spawn(move |say| {
                let full = if url.starts_with("//") { format!("https:{url}") } else { url.clone() };
                let image = rivet_accounts::http::download(&full, 8 << 20).ok().and_then(|b| decode(&b));
                say(Reply::Picture { url, image });
            });
        }
    }

    pub fn load(&self, id: String) {
        self.spawn(move |say| {
            let cache = Cache::open(&id);
            say(Reply::Loaded { id, cache });
        });
    }

    pub fn reload(&self, id: String) {
        self.spawn(move |say| {
            let cache = Cache::open(&id);
            say(Reply::Reloaded { id, cache });
        });
    }

    pub fn push(&self, acct: Account) {
        self.spawn(move |say| {
            let cache = Cache::open(&acct.id);
            let result = sync::push(&acct, &cache);
            say(Reply::Pushed { id: acct.id.clone(), result });
        });
    }

    /// Make changes to many messages on the server, in batches. `stop` set while it runs takes
    /// back what was done.
    pub fn bulk(&self, acct: Account, batch: u64, jobs: Vec<Job>, stop: Arc<AtomicBool>) {
        self.spawn(move |say| {
            let outcome = sync::connect(&acct).map_err(String::from).map(|(mut imap, _)| {
                let out = bulk::apply(&mut imap, &jobs, &stop, &mut |done| say(Reply::BulkProgress { batch, done }));
                let undone = stop.load(Ordering::Relaxed).then(|| bulk::undo(&mut imap, &out.done, &mut |_| {}));
                imap.logout();
                (out, undone)
            });
            match outcome {
                Ok((out, undone)) => say(Reply::BulkDone { batch, outcome: Ok(out), undone }),
                Err(e) => say(Reply::BulkDone { batch, outcome: Err(e), undone: None }),
            }
        });
    }

    /// Take back a batch of changes that finished.
    pub fn bulk_undo(&self, acct: Account, batch: u64, done: Vec<Done>) {
        self.spawn(move |say| {
            let outcome = sync::connect(&acct).map_err(String::from).map(|(mut imap, _)| {
                let out = bulk::undo(&mut imap, &done, &mut |_| {});
                imap.logout();
                out
            });
            say(Reply::BulkUndone { batch, outcome });
        });
    }

    /// Find every message on the server matching `query` in `folders`.
    pub fn find_all(&self, acct: Account, query: String, folders: Vec<String>) {
        self.spawn(move |say| {
            let found = sync::connect(&acct).map_err(String::from).and_then(|(mut imap, _)| {
                let found = bulk::search(&mut imap, &folders, &Filter::parse(&query), filter::today());
                imap.logout();
                found
            });
            say(Reply::Matched { query, found });
        });
    }

    pub fn search(&self, id: String, cache: Cache, query: String, sorter: Arc<Sorter>) {
        self.spawn(move |say| {
            let hits = cache.search_sorted(&Filter::parse(&query), filter::today(), &sorter);
            say(Reply::Searched { id, query, hits });
        });
    }

    /// Unsubscribe from a sender, only when the person asked.
    pub fn unsubscribe(&self, acct: Account, cache: Cache, email: String, how: Unsub) {
        self.spawn(move |say| {
            let result = match how {
                Unsub::Post(url) => unsubscribe::post(&url),
                Unsub::Send(to, bytes) => sync::send(&acct, &cache, &to, &bytes).map_err(String::from),
            };
            say(Reply::Unsubscribed { email, result });
        });
    }
}

/// A picture's bytes decoded, no wider than a message.
pub fn decode(bytes: &[u8]) -> Option<ColorImage> {
    let img = image::load_from_memory(bytes).ok()?;
    let img = if img.width() > 1200 { img.resize(1200, 1200 * img.height() / img.width().max(1), image::imageops::FilterType::Triangle) } else { img };
    let rgba = img.to_rgba8();
    Some(ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()))
}

/// A message read and made ready to draw.
pub fn read(raw: &[u8]) -> Opened {
    let msg = mime::parse(raw);
    let doc = match (&msg.html, &msg.text) {
        (Some(h), _) => html::convert(h),
        (None, Some(t)) => html::from_text(t),
        (None, None) => Doc::default(),
    };
    let inline = msg.attachments.iter().filter(|a| !a.cid.is_empty() && a.mime.starts_with("image/") && doc.images.iter().any(|i| i.src.eq_ignore_ascii_case(&format!("cid:{}", a.cid)))).filter_map(|a| decode(&a.data).map(|img| (format!("cid:{}", a.cid), img))).collect();
    Opened { msg, doc, inline }
}

/// A notification for new mail.
pub fn announce(acct: &Account, new: &[Summary]) {
    let (summary, body) = match new {
        [one] => (one.from.first().map(|a| a.shown().to_string()).unwrap_or_else(|| "New mail".into()), one.subject.clone()),
        many => (format!("{} new messages", many.len()), many.iter().take(3).map(|m| format!("{}: {}", m.from.first().map(|a| a.shown()).unwrap_or(""), m.subject)).collect::<Vec<_>>().join("\n")),
    };
    // With more than one account, which one it came to.
    let body = if account::list().len() > 1 {
        format!(
            "{body}
To {}",
            acct.email
        )
    } else {
        body
    };
    let _ = rivet_xdg::notify::notify("Rivet Mail", "rivet-mail", &summary, &body, -1, false);
}
