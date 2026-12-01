//! Rivet Mail against a real IMAP and SMTP server, when one is named:
//! RIVET_MAIL_LIVE=HOST:IMAP_PORT:SMTP_PORT (plain connections, so a server on this computer such
//! as GreenMail: `docs/mail.md` says how to run one). Skipped otherwise.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rivet_mailbox::account::{Account, Auth, Credential, Security, Server};
use rivet_mailbox::cache::{Action, Cache};
use rivet_mailbox::compose::{self, Draft};
use rivet_mailbox::imap::{Imap, Role};
use rivet_mailbox::mime::Addr;
use rivet_mailbox::sync;

fn server() -> Option<(String, u16, u16)> {
    let v = std::env::var("RIVET_MAIL_LIVE").ok()?;
    let mut it = v.split(':');
    Some((it.next()?.to_string(), it.next()?.parse().ok()?, it.next()?.parse().ok()?))
}

fn send(acct: &Account, cred: &Credential, cache: &Cache, to: &str, subject: &str, body: &str, reply: Option<&rivet_mailbox::Message>) {
    let mut d = match reply {
        Some(m) => compose::reply(m, &Addr::new(&acct.name, &acct.email), &[], false),
        None => Draft { from: Addr::new(&acct.name, &acct.email), to: to.into(), subject: subject.into(), ..Default::default() },
    };
    d.body = format!("{body}{}", d.body);
    if reply.is_none() {
        d.attachments.push(rivet_mailbox::mime::Attachment { name: "notes.txt".into(), mime: "text/plain".into(), data: b"attached".to_vec(), ..Default::default() });
    }
    let (bytes, _) = compose::build(&d, chrono::Local::now().fixed_offset());
    sync::send_with(acct, cred, cache, &d.recipients(), &bytes).expect("send");
}

#[test]
fn a_whole_round_trip() {
    let Some((host, imap_port, smtp_port)) = server() else {
        eprintln!("RIVET_MAIL_LIVE isn't set: skipped");
        return;
    };
    let stamp = chrono::Utc::now().timestamp_millis();
    let email = format!("rivet{stamp}@example.org");
    let acct = Account { id: "live".into(), email: email.clone(), name: "Rivet".into(), auth: Auth::Password(email.clone()), imap: Server::new(&host, imap_port, Security::Plain), smtp: Server::new(&host, smtp_port, Security::Plain), ..Default::default() };
    let cred = Credential::Password { user: email.clone(), pass: "secret".into() };
    let dir = std::env::temp_dir().join(format!("rivet-mail-live-{stamp}"));
    let mut cache = Cache::open_at(&dir);

    // Mail to ourselves, through SMTP; it lands in the inbox.
    send(&acct, &cred, &cache, &email, "Lunch on Friday", "The blue cafe at noon?", None);
    send(&acct, &cred, &cache, &email, "Report", "Numbers for November.", None);
    std::thread::sleep(Duration::from_millis(500));
    let imap = Imap::connect(&acct.imap, &cred).expect("connect");
    let report = sync::sync_with(&acct, imap, &cred, &mut cache, 300, &|_| {}).expect("sync");
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    let inbox = cache.by_role(Role::Inbox).expect("an inbox");
    assert_eq!(cache.folders[inbox].messages.len(), 2);
    assert_eq!(report.new_mail.len(), 2);
    let lunch = cache.folders[inbox].messages.iter().find(|m| m.subject == "Lunch on Friday").cloned().expect("lunch");
    let raw = cache.raw("INBOX", lunch.uid).expect("kept");
    let m = rivet_mailbox::mime::parse(&raw);
    assert_eq!(m.attachments[0].name, "notes.txt");
    assert_eq!(cache.search("blue cafe").len(), 1);

    // A reply threads with it.
    send(&acct, &cred, &cache, &email, "", "Noon works.", Some(&m));
    std::thread::sleep(Duration::from_millis(500));
    let report = sync::sync(&acct_with(&acct), &mut cache, 300, &|_| {}).or_else(|_| sync::sync_with(&acct, Imap::connect(&acct.imap, &cred).unwrap(), &cred, &mut cache, 300, &|_| {})).expect("sync");
    assert_eq!(report.new_mail.len(), 1);
    let msgs = &cache.folders[inbox].messages;
    let keys: Vec<(&str, &[String])> = msgs.iter().map(|m| (m.message_id.as_str(), m.parents.as_slice())).collect();
    let groups = rivet_mailbox::thread::group(&keys);
    let reply = msgs.iter().position(|m| m.subject == "Re: Lunch on Friday").expect("reply");
    let first = msgs.iter().position(|m| m.subject == "Lunch on Friday").unwrap();
    assert_eq!(groups[reply], groups[first]);

    // Read, flag, archive, delete: here at once, on the server at the next sync.
    let uids: Vec<u32> = msgs.iter().map(|m| m.uid).collect();
    cache.apply(Action::Flag { folder: "INBOX".into(), uids: vec![uids[0]], flag: "\\Seen".into(), on: true }).unwrap();
    cache.apply(Action::Flag { folder: "INBOX".into(), uids: vec![uids[0]], flag: "\\Flagged".into(), on: true }).unwrap();
    cache.apply(Action::Move { folder: "INBOX".into(), uids: vec![uids[1]], dest: sync::archive_dest(&acct, &cache) }).unwrap();
    cache.apply(sync::delete_action(&cache, "INBOX", vec![uids[2]])).unwrap();
    let imap = Imap::connect(&acct.imap, &cred).expect("connect");
    let report = sync::sync_with(&acct, imap, &cred, &mut cache, 300, &|_| {}).expect("sync");
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    assert!(cache.pending().is_empty());
    let inbox = cache.by_role(Role::Inbox).unwrap();
    assert_eq!(cache.folders[inbox].messages.len(), 1);
    assert!(cache.folders[inbox].messages[0].seen() && cache.folders[inbox].messages[0].flagged());
    let archive = cache.find("Archive").expect("Archive made on the server");
    assert_eq!(cache.folders[archive].messages.len(), 1);

    // New mail is heard while waiting (IDLE).
    let stop = Arc::new(AtomicBool::new(false));
    let heard = Arc::new(AtomicBool::new(false));
    let watcher = {
        let (stop, heard) = (stop.clone(), heard.clone());
        let imap = Imap::connect(&acct.imap, &cred).expect("connect");
        std::thread::spawn(move || {
            let _ = sync::watch_with(imap, &stop, || {
                heard.store(true, Ordering::Relaxed);
                stop.store(true, Ordering::Relaxed);
            });
        })
    };
    std::thread::sleep(Duration::from_millis(800));
    send(&acct, &cred, &cache, &email, "Ping", "New mail while waiting.", None);
    for _ in 0..40 {
        if heard.load(Ordering::Relaxed) {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    stop.store(true, Ordering::Relaxed);
    let _ = watcher.join();
    assert!(heard.load(Ordering::Relaxed), "IDLE didn't hear the new message");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The account as is (its password isn't in a keyring in a test, so sync() fails over to
/// sync_with()).
fn acct_with(a: &Account) -> Account {
    a.clone()
}

/// A TLS connection to a real server, checked against this computer's authorities:
/// RIVET_MAIL_TLS=HOST:PORT[,HOST:PORT…] (only the greeting is read; nothing signs in).
#[test]
fn tls_to_real_servers() {
    let Ok(list) = std::env::var("RIVET_MAIL_TLS") else {
        eprintln!("RIVET_MAIL_TLS isn't set: skipped");
        return;
    };
    for hp in list.split(',') {
        let (host, port) = hp.rsplit_once(':').expect("HOST:PORT");
        let mut c = rivet_mailbox::net::Conn::open(host, port.parse().unwrap(), true).unwrap_or_else(|e| panic!("{hp}: {e}"));
        let greeting = String::from_utf8_lossy(&c.line().expect("greeting")).to_string();
        assert!(greeting.starts_with("* OK") || greeting.starts_with("220"), "{hp}: {greeting}");
    }
    // A name that doesn't match the certificate is turned away.
    let wrong = std::net::ToSocketAddrs::to_socket_addrs(&("imap.gmail.com", 993)).ok().and_then(|mut a| a.next());
    if let Some(addr) = wrong {
        assert!(rivet_mailbox::net::Conn::open(&addr.ip().to_string(), 993, true).is_err());
    }
}
