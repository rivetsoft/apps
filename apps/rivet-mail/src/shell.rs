//! Rivet Mail as a Rivet Shell plugin (`rivet-mail shell-plugin`, started by the shell's Mail
//! plugin and kept running): the inboxes' unread count on the panel and their newest unread
//! messages in its menu; in the launcher, Write a Message and, under `@mail`, Search Mail and the
//! inboxes' messages by subject and sender. Choosing a message opens its conversation in a Rivet
//! Mail window.
//!
//! It reads the mail Rivet Mail keeps on this computer, and brings new mail down itself as often
//! as the window would (one sync of an account at a time, `sync::BUSY`), so the count stays
//! right while the window is closed. The shell's side of it is in its PLUGINS.md.

use std::io::BufRead;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use rivet_mailbox::account::{self, Account};
use rivet_mailbox::cache::{Cache, Kept, Summary};
use rivet_mailbox::imap::Role;
use rivet_mailbox::sync;
use serde_json::{Value, json};

/// How often the kept mail is read again.
const EVERY: Duration = Duration::from_secs(15);
/// Unread messages in the menu, for each account.
const MENU: usize = 8;
/// Messages under `@mail`, newest first.
const LISTED: usize = 300;

/// An account's inbox, as kept here.
fn inbox(c: &Cache) -> Option<&Kept> {
    c.by_role(Role::Inbox).or_else(|| c.find("INBOX")).map(|i| &c.folders[i])
}

fn subject(m: &Summary) -> &str {
    if m.subject.trim().is_empty() { "(No subject)" } else { &m.subject }
}

/// What choosing a message sends back: `open:UID:ACCOUNT:FOLDER` (an account's id has no colon;
/// a folder's name may).
fn message_id(acct: &Account, folder: &str, m: &Summary) -> String {
    format!("open:{}:{}:{}", m.uid, acct.id, folder)
}

/// What the shell shows: the panel item, its menu and the launcher's entries.
pub fn status(accounts: &[(Account, Cache)], rules: &rivet_mailbox::sort::Rules) -> Value {
    let mut all: Vec<(&Account, &str, &Summary)> = accounts.iter().filter_map(|(a, c)| inbox(c).map(|k| (a, k))).flat_map(|(a, k)| k.messages.iter().map(move |m| (a, k.folder.name.as_str(), m))).collect();
    all.sort_by_key(|(_, _, m)| std::cmp::Reverse(m.date));
    // Newsletters and promotions are counted as the window's inbox counts them: apart.
    let sorters: Vec<(String, rivet_mailbox::sort::Sorter)> = accounts.iter().filter(|(a, _)| !a.no_sort).map(|(a, c)| (a.id.clone(), rivet_mailbox::sort::Sorter::new(c, &a.addresses().into_iter().map(|x| x.email).collect::<Vec<_>>(), rules.clone()))).collect();
    let bulk = |a: &Account, m: &Summary| sorters.iter().find(|(id, _)| *id == a.id).is_some_and(|(_, s)| s.kind(m).bulk());
    let unread = all.iter().filter(|(a, _, m)| !m.seen() && !bulk(a, m)).count();
    let mut menu = Vec::new();
    if accounts.is_empty() {
        menu.push(json!({"label": "No accounts yet: add one in Rivet Mail", "quiet": true}));
    } else if unread == 0 {
        menu.push(json!({"label": "No unread mail", "quiet": true}));
    }
    for (a, _) in accounts {
        let mine: Vec<_> = all.iter().filter(|(acct, _, m)| acct.id == a.id && !m.seen() && !bulk(acct, m)).take(MENU).collect();
        if mine.is_empty() {
            continue;
        }
        if accounts.len() > 1 {
            menu.push(json!({"heading": true, "label": a.email}));
        }
        menu.extend(mine.iter().map(|(acct, folder, m)| json!({"id": message_id(acct, folder, m), "label": m.from.first().map(|f| f.shown()).unwrap_or(""), "sub": subject(m)})));
    }
    menu.push(json!({"heading": true, "label": ""}));
    let mut launcher = Vec::new();
    if !accounts.is_empty() {
        menu.push(json!({"id": "write", "label": "Write a Message", "icon": "mail-message-new-symbolic"}));
        launcher.push(json!({"id": "write", "label": "Write a Message", "sub": "Rivet Mail", "icon": "mail-message-new-symbolic"}));
        launcher.push(json!({"id": "search", "label": "Search Mail", "icon": "edit-find-symbolic", "query": true, "scoped": true}));
    }
    menu.push(json!({"id": "window", "label": "Open Rivet Mail", "icon": "rivet-mail"}));
    launcher.extend(all.iter().take(LISTED).map(|(acct, folder, m)| {
        let from = m.from.first().map(|f| if f.name.is_empty() { f.email.clone() } else { format!("{} · {}", f.name, f.email) }).unwrap_or_default();
        json!({"id": message_id(acct, folder, m), "label": subject(m), "sub": from, "icon": "mail-unread-symbolic", "scoped": true})
    }));
    let tooltip = match (accounts.is_empty(), unread) {
        (true, _) => "No mail accounts yet".to_string(),
        (_, 0) => "No unread mail".to_string(),
        (_, 1) => "1 unread message".to_string(),
        (_, n) => format!("{n} unread messages"),
    };
    json!({"icon": "mail-unread-symbolic", "text": if unread > 0 { unread.to_string() } else { String::new() }, "tooltip": tooltip, "menu": menu, "launcher": launcher})
}

/// What a line from the shell asks the window for.
#[derive(Debug, PartialEq)]
enum Want {
    Window,
    Write,
    Search(String),
    Open(String, String, u32),
}

fn wanted(line: &str) -> Option<Want> {
    let ev: Value = serde_json::from_str(line).ok()?;
    let s = |k: &str| ev.get(k).and_then(Value::as_str).unwrap_or("");
    if !matches!(s("event"), "menu" | "launch") {
        return None;
    }
    match s("id") {
        "window" => Some(Want::Window),
        "write" => Some(Want::Write),
        "search" if s("query").trim().is_empty() => Some(Want::Window),
        "search" => Some(Want::Search(s("query").trim().to_string())),
        id => {
            let mut parts = id.strip_prefix("open:")?.splitn(3, ':');
            let uid = parts.next()?.parse().ok()?;
            Some(Want::Open(parts.next()?.to_string(), parts.next()?.to_string(), uid))
        }
    }
}

/// A new Rivet Mail window, doing what was asked.
fn open(want: Want) {
    let Ok(exe) = std::env::current_exe() else { return };
    let args: Vec<String> = match want {
        Want::Window => Vec::new(),
        Want::Write => vec!["mailto:".into()],
        Want::Search(q) => vec!["--search".into(), q],
        Want::Open(acct, folder, uid) => vec!["--open".into(), acct, folder, uid.to_string()],
    };
    let mut c = std::process::Command::new(exe);
    c.args(args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null());
    if let Ok(mut child) = c.spawn() {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}

/// Bring every account's new mail down, on a thread, with a notification for new mail when
/// Rivet Mail's settings ask for one. `busy` is set while it runs.
fn check(busy: Arc<AtomicBool>) {
    busy.store(true, Ordering::Relaxed);
    std::thread::spawn(move || {
        let s = crate::settings::Settings::load();
        for a in account::list() {
            let mut cache = Cache::open(&a.id);
            if let Ok(report) = sync::sync(&a, &mut cache, s.first_sync, &|_| {})
                && s.notify
                && !s.quiet.contains(&a.id)
                && !report.new_mail.is_empty()
            {
                crate::worker::announce(&a, &report.new_mail);
            }
        }
        busy.store(false, Ordering::Relaxed);
    });
}

pub fn run(sample: bool) -> ExitCode {
    if sample {
        // Checks: what the plugin says for the sample mail, once.
        let caches = crate::sample::caches(false);
        let accounts: Vec<(Account, Cache)> = [crate::sample::account(), crate::sample::work_account()].into_iter().zip(caches).collect();
        println!("{}", status(&accounts, &rivet_mailbox::sort::Rules::load()));
        let _ = std::fs::remove_dir_all(crate::sample::root());
        return ExitCode::SUCCESS;
    }
    let (tx, rx) = channel::<Option<String>>();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if tx.send(Some(line)).is_err() {
                return;
            }
        }
        // The shell closed our input: it's done with us.
        let _ = tx.send(None);
    });
    let busy = Arc::new(AtomicBool::new(false));
    let mut checked: Option<Instant> = None;
    let mut last = String::new();
    loop {
        let every = Duration::from_secs(crate::settings::Settings::load().check_minutes as u64 * 60);
        if !busy.load(Ordering::Relaxed) && checked.is_none_or(|t| t.elapsed() >= every) {
            checked = Some(Instant::now());
            check(busy.clone());
        }
        let accounts: Vec<(Account, Cache)> = account::list()
            .into_iter()
            .map(|a| {
                let c = Cache::open(&a.id);
                (a, c)
            })
            .collect();
        let text = status(&accounts, &rivet_mailbox::sort::Rules::load()).to_string();
        if text != last {
            println!("{text}");
            last = text;
        }
        match rx.recv_timeout(EVERY) {
            Ok(Some(line)) => {
                if let Some(w) = wanted(&line) {
                    open(w);
                }
            }
            Ok(None) | Err(RecvTimeoutError::Disconnected) => return ExitCode::SUCCESS,
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_unread_mail_and_lists_it() {
        let _one = crate::sample::ONE_AT_A_TIME.lock();
        let accounts: Vec<(Account, Cache)> = [crate::sample::account(), crate::sample::work_account()].into_iter().zip(crate::sample::caches(false)).collect();
        let s = status(&accounts, &Default::default());
        assert_eq!(s["text"], "3");
        assert_eq!(s["tooltip"], "3 unread messages");
        let menu = s["menu"].as_array().unwrap();
        let labels: Vec<&str> = menu.iter().map(|r| r["label"].as_str().unwrap_or("")).collect();
        assert_eq!(labels, ["rivet@example.com", "Sam Lee", "Kim Park", "Harbor Books", "", "Write a Message", "Open Rivet Mail"]);
        assert_eq!(menu[1]["sub"], "Re: Lunch on Friday?");
        let launcher = s["launcher"].as_array().unwrap();
        assert_eq!(launcher[0]["label"], "Write a Message");
        assert!(launcher.iter().skip(1).all(|e| e["scoped"] == true));
        assert!(launcher.iter().any(|e| e["label"] == "Garden plans" && e["sub"] == "Priya Nair · priya@example.org"));
        assert_eq!(status(&[], &Default::default())["menu"][0]["label"], "No accounts yet: add one in Rivet Mail");
    }

    #[test]
    fn reads_what_was_chosen() {
        assert_eq!(wanted(r#"{"event":"menu","id":"open:12:rivet-example-com:Lists:Rust"}"#), Some(Want::Open("rivet-example-com".into(), "Lists:Rust".into(), 12)));
        assert_eq!(wanted(r#"{"event":"launch","id":"search","query":" lunch "}"#), Some(Want::Search("lunch".into())));
        assert_eq!(wanted(r#"{"event":"launch","id":"search","query":""}"#), Some(Want::Window));
        assert_eq!(wanted(r#"{"event":"menu","id":"write"}"#), Some(Want::Write));
        assert_eq!(wanted(r#"{"event":"click","button":"left"}"#), None);
        assert_eq!(wanted(r#"{"event":"menu","id":"open:x:a:b"}"#), None);
    }
}
