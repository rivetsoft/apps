//! Drafts kept in the server's Drafts folder, against a scripted IMAP server on this computer:
//! a stand-in that keeps its folders in memory and answers the commands Rivet Mail sends, with
//! and without UIDPLUS and SPECIAL-USE.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use rivet_mailbox::account::{Account, Auth, Credential, Security, Server};
use rivet_mailbox::cache::{Action, Cache, DRAFT_ID, OnServer};
use rivet_mailbox::compose::{self, Draft};
use rivet_mailbox::imap::{Imap, Value, parse_values};
use rivet_mailbox::mime::{self, Addr};
use rivet_mailbox::sync;

#[derive(Default)]
struct Box_ {
    name: String,
    attrs: &'static str,
    uidvalidity: u32,
    uidnext: u32,
    messages: Vec<(u32, Vec<String>, Vec<u8>)>,
}

#[derive(Default)]
struct State {
    caps: &'static str,
    boxes: Vec<Box_>,
}

impl State {
    fn find(&mut self, name: &str) -> Option<&mut Box_> {
        self.boxes.iter_mut().find(|b| b.name == name)
    }
}

type Shared = Arc<Mutex<State>>;

/// The stand-in: listens on a free port and serves each connection on a thread of its own.
fn stand_in(caps: &'static str, boxes: &[(&str, &'static str)]) -> (Shared, u16) {
    let state = Arc::new(Mutex::new(State { caps, boxes: boxes.iter().enumerate().map(|(i, (n, a))| Box_ { name: n.to_string(), attrs: a, uidvalidity: 100 + i as u32, uidnext: 1, messages: Vec::new() }).collect() }));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let s = state.clone();
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            let s = s.clone();
            std::thread::spawn(move || serve(conn, s));
        }
    });
    (state, port)
}

fn uids_in(set: &str, all: &[u32]) -> Vec<u32> {
    let max = all.iter().copied().max().unwrap_or(0);
    let mut out = Vec::new();
    for part in set.split(',') {
        let (a, b) = part.split_once(':').unwrap_or((part, part));
        let n = |s: &str| if s == "*" { max } else { s.parse().unwrap_or(0) };
        let (lo, hi) = (n(a).min(n(b)), n(a).max(n(b)));
        out.extend(all.iter().copied().filter(|u| *u >= lo && *u <= hi));
    }
    out
}

fn serve(conn: TcpStream, state: Shared) {
    let mut out = conn.try_clone().unwrap();
    let mut io = BufReader::new(conn);
    let mut selected: Option<String> = None;
    let _ = out.write_all(b"* OK stand-in ready\r\n");
    loop {
        let mut line = String::new();
        if io.read_line(&mut line).unwrap_or(0) == 0 {
            return;
        }
        let line = line.trim_end().to_string();
        let (tag, rest) = line.split_once(' ').unwrap_or((&line, ""));
        let (cmd, args) = rest.split_once(' ').unwrap_or((rest, ""));
        let mut cmd = cmd.to_ascii_uppercase();
        let mut args = args.to_string();
        if cmd == "UID" {
            let (c, a) = args.split_once(' ').unwrap_or((&args, ""));
            cmd = format!("UID {}", c.to_ascii_uppercase());
            args = a.to_string();
        }
        let mut s = state.lock().unwrap();
        let mut reply = String::new();
        let mut ok = String::from("done");
        match cmd.as_str() {
            "CAPABILITY" => reply = format!("* CAPABILITY IMAP4rev1 AUTH=PLAIN SASL-IR {}\r\n", s.caps),
            "AUTHENTICATE" | "LOGIN" | "NOOP" => {}
            "LOGOUT" => {
                let _ = out.write_all(format!("* BYE\r\n{tag} OK done\r\n").as_bytes());
                return;
            }
            "LIST" => {
                for b in &s.boxes {
                    reply.push_str(&format!("* LIST (\\HasNoChildren{}{}) \"/\" \"{}\"\r\n", if b.attrs.is_empty() { "" } else { " " }, b.attrs, b.name));
                }
            }
            "CREATE" => {
                let name = parse_values(args.as_bytes())[0].text().unwrap();
                let v = 900 + s.boxes.len() as u32;
                s.boxes.push(Box_ { name, uidvalidity: v, uidnext: 1, ..Default::default() });
            }
            "SELECT" | "EXAMINE" => {
                let name = parse_values(args.as_bytes())[0].text().unwrap();
                let b = s.find(&name).unwrap();
                reply = format!("* {} EXISTS\r\n* OK [UIDVALIDITY {}] ok\r\n* OK [UIDNEXT {}] ok\r\n", b.messages.len(), b.uidvalidity, b.uidnext);
                selected = Some(name);
            }
            "APPEND" => {
                let open = args.rfind('{').unwrap();
                let n: usize = args[open + 1..args.len() - 1].parse().unwrap();
                let v = parse_values(&args.as_bytes()[..open]);
                let name = v[0].text().unwrap();
                let flags: Vec<String> = match &v[1] {
                    Value::List(l) => l.iter().filter_map(Value::text).collect(),
                    _ => Vec::new(),
                };
                drop(s);
                let _ = out.write_all(b"+ go on\r\n");
                let mut body = vec![0; n];
                io.read_exact(&mut body).unwrap();
                let mut end = String::new();
                let _ = io.read_line(&mut end);
                s = state.lock().unwrap();
                let uidplus = s.caps.contains("UIDPLUS");
                let b = s.find(&name).unwrap();
                let uid = b.uidnext;
                b.uidnext += 1;
                b.messages.push((uid, flags, body));
                if uidplus {
                    ok = format!("[APPENDUID {} {uid}] done", b.uidvalidity);
                }
            }
            "UID SEARCH" => {
                let b = s.find(selected.as_deref().unwrap()).unwrap();
                let all: Vec<u32> = b.messages.iter().map(|m| m.0).collect();
                let hits: Vec<u32> = if let Some(q) = args.strip_prefix("HEADER Message-ID ") {
                    let want = parse_values(q.as_bytes())[0].text().unwrap();
                    b.messages.iter().filter(|m| String::from_utf8_lossy(&m.2).contains(&want)).map(|m| m.0).collect()
                } else if let Some(set) = args.strip_prefix("UID ") {
                    uids_in(set, &all)
                } else {
                    all
                };
                reply = format!("* SEARCH{}\r\n", hits.iter().map(|u| format!(" {u}")).collect::<String>());
            }
            "UID FETCH" => {
                let (set, items) = args.split_once(' ').unwrap();
                let b = s.find(selected.as_deref().unwrap()).unwrap();
                let all: Vec<u32> = b.messages.iter().map(|m| m.0).collect();
                let want = uids_in(set, &all);
                for (seq, (uid, flags, body)) in b.messages.iter().enumerate().filter(|(_, m)| want.contains(&m.0)) {
                    if items.contains("BODY") {
                        reply.push_str(&format!("* {} FETCH (UID {uid} FLAGS ({}) RFC822.SIZE {} BODY[] {{{}}}\r\n{})\r\n", seq + 1, flags.join(" "), body.len(), body.len(), String::from_utf8_lossy(body)));
                    } else {
                        reply.push_str(&format!("* {} FETCH (UID {uid} FLAGS ({}))\r\n", seq + 1, flags.join(" ")));
                    }
                }
            }
            "UID STORE" => {
                let (set, rest) = args.split_once(' ').unwrap();
                let flags: Vec<String> = rest.split_once('(').unwrap().1.trim_end_matches(')').split_whitespace().map(String::from).collect();
                let add = rest.starts_with('+');
                let b = s.find(selected.as_deref().unwrap()).unwrap();
                let all: Vec<u32> = b.messages.iter().map(|m| m.0).collect();
                let want = uids_in(set, &all);
                for m in b.messages.iter_mut().filter(|m| want.contains(&m.0)) {
                    m.1.retain(|f| !flags.contains(f));
                    if add {
                        m.1.extend(flags.iter().cloned());
                    }
                }
            }
            "UID EXPUNGE" | "EXPUNGE" => {
                let b = s.find(selected.as_deref().unwrap()).unwrap();
                let all: Vec<u32> = b.messages.iter().map(|m| m.0).collect();
                let within = if cmd == "EXPUNGE" { all.clone() } else { uids_in(&args, &all) };
                b.messages.retain(|m| !(within.contains(&m.0) && m.1.iter().any(|f| f == "\\Deleted")));
            }
            _ => {
                let _ = out.write_all(format!("{tag} BAD {cmd}?\r\n").as_bytes());
                continue;
            }
        }
        drop(s);
        let _ = out.write_all(format!("{reply}{tag} OK {ok}\r\n").as_bytes());
    }
}

fn account(port: u16) -> (Account, Credential) {
    let acct = Account { id: "drafts".into(), email: "rivet@example.org".into(), name: "Rivet".into(), auth: Auth::Password("rivet@example.org".into()), imap: Server::new("127.0.0.1", port, Security::Plain), smtp: Server::new("127.0.0.1", 1, Security::Plain), ..Default::default() };
    (acct, Credential::Password { user: "rivet@example.org".into(), pass: "secret".into() })
}

fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rivet-mail-drafts-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn reply_draft(body: &str) -> Draft {
    Draft { from: Addr::new("Rivet", "rivet@example.org"), to: "Sam Lee <sam@example.org>".into(), subject: "Re: Lunch".into(), body: body.into(), in_reply_to: "lunch@example.org".into(), references: vec!["plan@example.org".into(), "lunch@example.org".into()], ..Default::default() }
}

fn keep(cache: &Cache, id: &str, d: &Draft) {
    cache.keep_draft(id, &compose::draft_file(d, chrono::Local::now().fixed_offset())).unwrap();
}

fn sync_now(acct: &Account, cred: &Credential, cache: &mut Cache) -> sync::Report {
    sync::sync_with(acct, Imap::connect(&acct.imap, cred).unwrap(), cred, cache, 300, &|_| {}).unwrap()
}

/// The messages in a folder of the stand-in: UID, flags and text.
fn on_server(s: &Shared, name: &str) -> Vec<(u32, Vec<String>, String)> {
    s.lock().unwrap().find(name).unwrap().messages.iter().map(|(u, f, b)| (*u, f.clone(), String::from_utf8_lossy(b).into_owned())).collect()
}

#[test]
fn a_draft_goes_to_the_drafts_folder_and_each_save_replaces_it() {
    // Gmail's names: the Drafts folder is found by its \Drafts mark, not by a folder named Drafts.
    let (s, port) = stand_in("UIDPLUS SPECIAL-USE MOVE", &[("INBOX", ""), ("[Gmail]/Drafts", "\\Drafts"), ("Drafts", ""), ("[Gmail]/Sent Mail", "\\Sent")]);
    let (acct, cred) = account(port);
    let mut cache = Cache::open_at(&temp("replace"));
    sync_now(&acct, &cred, &mut cache);

    keep(&cache, "d1", &reply_draft("Noon works."));
    assert_eq!(cache.drafts_to_put(), ["d1"]);
    let mut imap = Imap::connect(&acct.imap, &cred).unwrap();
    assert_eq!(sync::put_drafts_with(&mut imap, &cache).unwrap(), 1);
    let first = on_server(&s, "[Gmail]/Drafts");
    assert_eq!(first.len(), 1);
    assert!(on_server(&s, "Drafts").is_empty());
    assert!(first[0].1.contains(&"\\Draft".to_string()), "{:?}", first[0].1);
    assert!(first[0].2.contains(&format!("{DRAFT_ID}: d1")));
    assert!(first[0].2.contains("In-Reply-To: <lunch@example.org>"));
    assert!(cache.drafts_to_put().is_empty(), "nothing new to send up");
    assert_eq!(sync::put_drafts_with(&mut imap, &cache).unwrap(), 0);

    // Saved again: the new version is added and the old one deleted, so there's one copy.
    keep(&cache, "d1", &reply_draft("Noon works. I'll book a table."));
    assert_eq!(sync::put_drafts_with(&mut imap, &cache).unwrap(), 1);
    let second = on_server(&s, "[Gmail]/Drafts");
    assert_eq!(second.len(), 1);
    assert_ne!(second[0].0, first[0].0);
    assert!(second[0].2.contains("I'll book a table."));
    assert_eq!(cache.draft_on_server("d1").map(|o| o.uid), Some(second[0].0));

    // Sent or discarded: the server's copy is deleted at the next sync, and gone here at once.
    let a = cache.drop_draft("d1").expect("a copy to delete");
    assert_eq!(a, Action::Delete { folder: "[Gmail]/Drafts".into(), uids: vec![second[0].0], uidvalidity: 101 });
    assert_eq!(cache.pending(), [a]);
    imap.logout();
    sync_now(&acct, &cred, &mut cache);
    assert!(on_server(&s, "[Gmail]/Drafts").is_empty());
    assert!(cache.pending().is_empty());
    let _ = std::fs::remove_dir_all(&cache.dir);
}

#[test]
fn discarding_a_draft_after_the_folder_is_numbered_afresh_deletes_nothing() {
    let (s, port) = stand_in("UIDPLUS SPECIAL-USE MOVE", &[("INBOX", ""), ("Drafts", "\\Drafts")]);
    let (acct, cred) = account(port);
    let mut cache = Cache::open_at(&temp("renumbered"));
    sync_now(&acct, &cred, &mut cache);
    keep(&cache, "d1", &reply_draft("Noon works."));
    let mut imap = Imap::connect(&acct.imap, &cred).unwrap();
    assert_eq!(sync::put_drafts_with(&mut imap, &cache).unwrap(), 1);
    imap.logout();
    let uid = on_server(&s, "Drafts")[0].0;
    let a = cache.drop_draft("d1").expect("a copy to delete");
    assert_eq!(a, Action::Delete { folder: "Drafts".into(), uids: vec![uid], uidvalidity: 101 });

    // The server numbers the folder afresh, and another draft now has the old copy's UID.
    {
        let mut st = s.lock().unwrap();
        let b = st.find("Drafts").unwrap();
        b.uidvalidity = 500;
        b.messages = vec![(
            uid,
            vec!["\\Draft".into()],
            b"Subject: Someone else's draft

Keep me.
"
            .to_vec(),
        )];
    }
    sync_now(&acct, &cred, &mut cache);
    let left = on_server(&s, "Drafts");
    assert_eq!(left.len(), 1, "the other draft is still there");
    assert!(left[0].2.contains("Keep me."));
    assert!(cache.pending().is_empty(), "the stale deletion is dropped");
    let _ = std::fs::remove_dir_all(&cache.dir);
}

#[test]
fn without_uidplus_or_special_use_the_folder_is_found_by_name() {
    let (s, port) = stand_in("", &[("INBOX", ""), ("INBOX/Drafts", ""), ("INBOX/Sent", "")]);
    let (acct, cred) = account(port);
    // Never synced: the folder is looked for on the server.
    let cache = Cache::open_at(&temp("by-name"));
    keep(&cache, "d2", &reply_draft("First go."));
    let mut imap = Imap::connect(&acct.imap, &cred).unwrap();
    sync::put_drafts_with(&mut imap, &cache).unwrap();
    let first = on_server(&s, "INBOX/Drafts");
    assert_eq!(first.len(), 1);
    // The UID is found by the draft's Message-ID.
    assert_eq!(cache.draft_on_server("d2").map(|o| (o.folder, o.uid)), Some(("INBOX/Drafts".into(), first[0].0)));
    keep(&cache, "d2", &reply_draft("Second go."));
    sync::put_drafts_with(&mut imap, &cache).unwrap();
    let second = on_server(&s, "INBOX/Drafts");
    assert_eq!(second.len(), 1);
    assert!(second[0].2.contains("Second go."));
    imap.logout();
    let _ = std::fs::remove_dir_all(&cache.dir);
}

#[test]
fn a_draft_written_offline_goes_up_at_the_next_sync() {
    let (s, port) = stand_in("UIDPLUS SPECIAL-USE", &[("INBOX", ""), ("Drafts", "\\Drafts")]);
    let (acct, cred) = account(port);
    let mut cache = Cache::open_at(&temp("offline"));
    sync_now(&acct, &cred, &mut cache);
    // The server can't be reached: the draft stays here, waiting to go up.
    keep(&cache, "d3", &reply_draft("Written on the train."));
    let gone = Server::new("127.0.0.1", 1, Security::Plain);
    assert!(Imap::connect(&gone, &cred).is_err());
    assert_eq!(cache.drafts_to_put(), ["d3"]);
    assert_eq!(cache.drafts()[0].1.body, "Written on the train.");
    // Back online, the next sync takes it up, and the Drafts folder comes down with it.
    let report = sync_now(&acct, &cred, &mut cache);
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    assert_eq!(on_server(&s, "Drafts").len(), 1);
    assert!(cache.drafts_to_put().is_empty());
    let i = cache.by_role(rivet_mailbox::imap::Role::Drafts).unwrap();
    assert_eq!(cache.folders[i].messages.len(), 1);
    assert_eq!(cache.folders[i].messages[0].subject, "Re: Lunch");
    let _ = std::fs::remove_dir_all(&cache.dir);
}

#[test]
fn drafts_sent_elsewhere_are_forgotten_and_changed_ones_kept() {
    let (s, port) = stand_in("UIDPLUS SPECIAL-USE", &[("INBOX", ""), ("Drafts", "\\Drafts")]);
    let (acct, cred) = account(port);
    let mut cache = Cache::open_at(&temp("elsewhere"));
    sync_now(&acct, &cred, &mut cache);
    keep(&cache, "sent-elsewhere", &reply_draft("Sent from the phone."));
    keep(&cache, "changed-here", &Draft { subject: "Plans".into(), body: "Day one".into(), ..reply_draft("") });
    sync_now(&acct, &cred, &mut cache);
    assert_eq!(on_server(&s, "Drafts").len(), 2);
    // Another computer sends one and deletes the other, while the second is changed here.
    s.lock().unwrap().find("Drafts").unwrap().messages.clear();
    keep(&cache, "changed-here", &Draft { subject: "Plans".into(), body: "Day one and day two".into(), ..reply_draft("") });
    sync_now(&acct, &cred, &mut cache);
    let ids: Vec<String> = cache.drafts().into_iter().map(|d| d.0).collect();
    assert_eq!(ids, ["changed-here"], "the unchanged draft is forgotten, the changed one kept");
    let left = on_server(&s, "Drafts");
    assert_eq!(left.len(), 1);
    assert!(left[0].2.contains("day two"));
    let _ = std::fs::remove_dir_all(&cache.dir);
}

#[test]
fn a_draft_made_elsewhere_opens_here_and_replaces_its_copy() {
    let (s, port) = stand_in("UIDPLUS SPECIAL-USE", &[("INBOX", ""), ("Drafts", "\\Drafts")]);
    {
        let mut st = s.lock().unwrap();
        let b = st.find("Drafts").unwrap();
        b.messages.push((7, vec!["\\Draft".into(), "\\Seen".into()], b"From: Rivet <rivet@example.org>\r\nTo: Sam Lee <sam@example.org>\r\nSubject: Re: Lunch\r\nMessage-ID: <tb1@example.org>\r\nIn-Reply-To: <lunch@example.org>\r\nReferences: <plan@example.org> <lunch@example.org>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nStarted in Thunderbird.\r\n".to_vec()));
        b.uidnext = 8;
    }
    let (acct, cred) = account(port);
    let mut cache = Cache::open_at(&temp("adopt"));
    sync_now(&acct, &cred, &mut cache);
    let i = cache.by_role(rivet_mailbox::imap::Role::Drafts).unwrap();
    let k = cache.folders[i].clone();
    assert_eq!(k.messages.len(), 1);
    let raw = cache.raw(&k.folder.name, 7).unwrap();
    cache.adopt_draft("tb", &raw, &OnServer { folder: k.folder.name.clone(), uidvalidity: k.uidvalidity, uid: 7, message_id: k.messages[0].message_id.clone() }).unwrap();
    assert!(cache.drafts_to_put().is_empty(), "taken as it is on the server");
    let mut d = cache.drafts()[0].1.clone();
    assert_eq!((d.in_reply_to.as_str(), d.references.len()), ("lunch@example.org", 2));
    assert_eq!(d.body, "Started in Thunderbird.");
    d.body.push_str("\nFinished in Rivet Mail.");
    keep(&cache, "tb", &d);
    sync_now(&acct, &cred, &mut cache);
    let left = on_server(&s, "Drafts");
    assert_eq!(left.len(), 1, "one copy, Rivet's");
    assert!(left[0].2.contains("Finished in Rivet Mail."));
    let m = mime::parse(left[0].2.as_bytes());
    assert_eq!(m.references, ["plan@example.org", "lunch@example.org"]);
    let _ = std::fs::remove_dir_all(&cache.dir);
}
