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
    d.body = body.to_string();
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

/// A reply as a person makes one: Reply All to a message that named them twice, kept as a draft,
/// sent, shown in Sent at once, then the server's copy in its place, threaded on both ends. A
/// server that can't be reached keeps the message in the Outbox for the next sync.
#[test]
fn a_reply_round_trip() {
    let Some((host, imap_port, smtp_port)) = server() else {
        eprintln!("RIVET_MAIL_LIVE isn't set: skipped");
        return;
    };
    let stamp = chrono::Utc::now().timestamp_millis();
    let account = |who: &str, name: &str, smtp: u16| {
        let email = format!("{who}{stamp}@example.org");
        let a = Account { id: who.into(), email: email.clone(), name: name.into(), auth: Auth::Password(email.clone()), imap: Server::new(&host, imap_port, Security::Plain), smtp: Server::new(&host, smtp, Security::Plain), ..Default::default() };
        (a, Credential::Password { user: email, pass: "secret".into() })
    };
    let (me, me_cred) = account("replier", "Rivet", smtp_port);
    let (sam, sam_cred) = account("sam", "Sam Lee", smtp_port);
    let kim = format!("kim{stamp}@example.org");
    let alias = format!("rivet.work{stamp}@example.org");
    let root = std::env::temp_dir().join(format!("rivet-mail-live-reply-{stamp}"));
    let mut mine = Cache::open_at(&root.join("replier"));
    let mut sams = Cache::open_at(&root.join("sam"));
    let sync_with = |a: &Account, cred: &Credential, c: &mut Cache| sync::sync_with(a, Imap::connect(&a.imap, cred).expect("connect"), cred, c, 300, &|_| {}).expect("sync");
    let mut imap = Imap::connect(&me.imap, &me_cred).expect("connect");
    let _ = imap.create("Sent");
    imap.logout();

    // Sam writes to me (and my other address, and Kim twice).
    let d = Draft { from: Addr::new(&sam.name, &sam.email), to: format!("Rivet <{}>, {kim}", me.email), cc: format!("Kim <{kim}>, {alias}"), subject: "Re: Re: Lunch".into(), body: "Noon works.".into(), ..Default::default() };
    let (bytes, sams_id) = compose::build(&d, chrono::Local::now().fixed_offset());
    sync::send_with(&sam, &sam_cred, &sams, &d.recipients(), &bytes).expect("send");
    std::thread::sleep(Duration::from_millis(500));
    sync_with(&me, &me_cred, &mut mine);
    let inbox = mine.by_role(Role::Inbox).unwrap();
    let got = mine.folders[inbox].messages[0].clone();
    let m = rivet_mailbox::mime::parse(&mine.raw("INBOX", got.uid).unwrap());

    // Reply All: Sam in To, Kim once in Cc, none of my addresses; one Re:.
    let mut r = compose::reply(&m, &Addr::new(&me.name, &me.email), std::slice::from_ref(&alias), true);
    assert_eq!(r.to, format!("Sam Lee <{}>", sam.email));
    assert_eq!(r.cc, kim);
    assert_eq!(r.subject, "Re: Lunch");
    assert!(r.quote.contains("Sam Lee wrote:\n> Noon works."), "{}", r.quote);
    r.body = "See you there.".into();
    // Kept as a draft while it's written, and read back the same.
    mine.keep_draft("d1", &compose::draft_file(&r, chrono::Local::now().fixed_offset())).unwrap();
    assert_eq!(mine.drafts()[0].1, r);

    let (reply, reply_id) = compose::build(&r, chrono::Local::now().fixed_offset());
    sync::send_with(&me, &me_cred, &mine, &r.recipients(), &reply).expect("send the reply");
    mine.drop_draft("d1");
    let shown = mine.put_sent(&reply).expect("a Sent folder");
    assert!(shown.uid >= rivet_mailbox::cache::LOCAL_UID);
    let sent = mine.by_role(Role::Sent).unwrap();
    assert_eq!(mine.folders[sent].messages.len(), 1);
    std::thread::sleep(Duration::from_millis(500));
    sync_with(&me, &me_cred, &mut mine);
    let sent = mine.by_role(Role::Sent).unwrap();
    let copies = &mine.folders[sent].messages;
    assert_eq!(copies.len(), 1, "the server's copy replaces the one shown at once");
    assert!(copies[0].uid < rivet_mailbox::cache::LOCAL_UID);
    assert_eq!(copies[0].message_id, reply_id);

    // Sam gets it threaded with what Sam sent.
    sync_with(&sam, &sam_cred, &mut sams);
    let theirs = sams.by_role(Role::Inbox).unwrap();
    let back = sams.folders[theirs].messages.iter().find(|s| s.message_id == reply_id).expect("the reply came");
    let raw = rivet_mailbox::mime::parse(&sams.raw("INBOX", back.uid).unwrap());
    assert_eq!(raw.in_reply_to, std::slice::from_ref(&sams_id));
    assert_eq!(raw.references.last(), Some(&sams_id));
    assert_eq!(raw.subject, "Re: Lunch");

    // With the server out of reach, the message waits in the Outbox and goes at the next sync.
    let (away, _) = account("replier", "Rivet", 9);
    let later = Draft { subject: "Later".into(), body: "Sent from the Outbox.".into(), to: sam.email.clone(), from: Addr::new(&me.name, &me.email), ..Default::default() };
    let (bytes, _) = compose::build(&later, chrono::Local::now().fixed_offset());
    let e = sync::send_with(&away, &me_cred, &mine, &later.recipients(), &bytes).expect_err("unreachable");
    assert!(e.contains("Outbox"), "{e}");
    assert_eq!(mine.outbox().len(), 1);
    let report = sync_with(&me, &me_cred, &mut mine);
    assert_eq!(report.sent, 1);
    assert!(mine.outbox().is_empty());
    let _ = std::fs::remove_dir_all(&root);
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

/// The composer's message: formatted text, a signature, a quote folded under it and an
/// attachment, as a reply. It goes out through SMTP, comes back through IMAP, and reads back as
/// HTML with its plain copy, threaded under what it answers.
#[test]
fn a_formatted_reply_goes_and_comes_back() {
    let Some((host, imap_port, smtp_port)) = server() else {
        eprintln!("RIVET_MAIL_LIVE isn't set: skipped");
        return;
    };
    let stamp = chrono::Utc::now().timestamp_millis();
    let email = format!("composer{stamp}@example.org");
    let acct = Account { id: "live".into(), email: email.clone(), name: "Rivet".into(), auth: Auth::Password(email.clone()), imap: Server::new(&host, imap_port, Security::Plain), smtp: Server::new(&host, smtp_port, Security::Plain), ..Default::default() };
    let cred = Credential::Password { user: email.clone(), pass: "secret".into() };
    let dir = std::env::temp_dir().join(format!("rivet-mail-live-composer-{stamp}"));
    let mut cache = Cache::open_at(&dir);
    send(&acct, &cred, &cache, &email, "Re: RE: Seating", "Who sits where?", None);
    std::thread::sleep(Duration::from_millis(500));
    sync::sync_with(&acct, Imap::connect(&acct.imap, &cred).expect("connect"), &cred, &mut cache, 300, &|_| {}).expect("sync");
    let inbox = cache.by_role(Role::Inbox).expect("an inbox");
    let first = cache.folders[inbox].messages[0].clone();
    let asked = rivet_mailbox::mime::parse(&cache.raw("INBOX", first.uid).expect("kept"));

    let mut d = compose::reply(&asked, &Addr::new(&acct.name, &acct.email), &[], true);
    assert_eq!(d.subject, "Re: Seating");
    d.to = email.clone();
    d.body = "Here's the **plan**:\n\n1. Sam by the window\n2. Kim next to *Lee*\n\nMore at [the board](https://example.org/board).".into();
    d.signature = "Rivet".into();
    d.attachments.push(rivet_mailbox::mime::Attachment { name: "plan.pdf".into(), mime: "application/pdf".into(), data: b"%PDF-1.4 plan".to_vec(), ..Default::default() });
    let (bytes, id) = compose::build(&d, chrono::Local::now().fixed_offset());
    sync::send_with(&acct, &cred, &cache, &d.recipients(), &bytes).expect("send");
    std::thread::sleep(Duration::from_millis(500));
    sync::sync_with(&acct, Imap::connect(&acct.imap, &cred).expect("connect"), &cred, &mut cache, 300, &|_| {}).expect("sync");
    let inbox = cache.by_role(Role::Inbox).expect("an inbox");
    let got = cache.folders[inbox].messages.iter().find(|m| m.message_id == id).cloned().expect("the reply came back");
    let m = rivet_mailbox::mime::parse(&cache.raw("INBOX", got.uid).expect("kept"));
    assert_eq!(m.subject, "Re: Seating");
    assert_eq!(m.in_reply_to, std::slice::from_ref(&asked.message_id));
    assert_eq!(m.references, std::slice::from_ref(&asked.message_id));
    let text = m.text.clone().expect("a plain copy").replace("\r\n", "\n");
    assert!(text.starts_with("Here's the plan:\n\n1. Sam by the window\n2. Kim next to Lee\n\nMore at the board <https://example.org/board>.\n\n-- \nRivet\n\nOn "), "{text}");
    assert!(text.contains("wrote:\n> Who sits where?"), "{text}");
    let html = m.html.clone().expect("HTML");
    assert!(html.contains("<b>plan</b>") && html.contains("<ol>") && html.contains("<a href=\"https://example.org/board\">the board</a>") && html.contains("<blockquote type=\"cite\""), "{html}");
    assert_eq!(m.attachments.len(), 1);
    assert_eq!(m.attachments[0].data, b"%PDF-1.4 plan");
    // Both messages are one conversation.
    let ids: Vec<(&str, &[String])> = cache.folders[inbox].messages.iter().map(|m| (m.message_id.as_str(), m.parents.as_slice())).collect();
    let g = rivet_mailbox::thread::group(&ids);
    assert!(g.len() == 2 && g[0] == g[1], "one conversation: {g:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A signature pasted as HTML, with a logo inside it and a tracking pixel and a script beside it:
/// it goes out as HTML with the logo attached inline and a plain copy, and comes back that way.
#[test]
fn an_html_signature_with_a_logo_goes_and_comes_back() {
    let Some((host, imap_port, smtp_port)) = server() else {
        eprintln!("RIVET_MAIL_LIVE isn't set: skipped");
        return;
    };
    const PNG: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x7b, 0x40, 0xe8, 0xdd, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
        0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x56, 0xc7, 0x2f, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];
    let stamp = chrono::Utc::now().timestamp_millis();
    let email = format!("signature{stamp}@example.org");
    let acct = Account { id: "live".into(), email: email.clone(), name: "Rivet".into(), auth: Auth::Password(email.clone()), imap: Server::new(&host, imap_port, Security::Plain), smtp: Server::new(&host, smtp_port, Security::Plain), ..Default::default() };
    let cred = Credential::Password { user: email.clone(), pass: "secret".into() };
    let dir = std::env::temp_dir().join(format!("rivet-mail-live-signature-{stamp}"));
    let mut cache = Cache::open_at(&dir);

    let pasted = format!(
        r#"<div style="font-family:Georgia;color:#334" onmouseover="track()"><b>Rivet</b><br><i>Rivetsoft</i> · <a href="https://rivetsoft.github.io/?utm_source=sig">rivetsoft.github.io</a></div><script>track()</script><img src="data:image/png;base64,{}" alt="Logo"><img src="https://tracker.example/open.php?u=1" width="1" height="1">"#,
        rivet_mailbox::codec::b64(PNG)
    );
    let got = rivet_mailbox::signature::from_html(&pasted, &[]);
    assert_eq!(got.trackers, 1);
    let sig = rivet_mailbox::signature::Signature { text: got.text, pictures: got.pictures };
    let mut d = Draft { from: Addr::new(&acct.name, &acct.email), to: email.clone(), subject: "Signed".into(), body: "With a **logo**.".into(), ..Default::default() };
    d.sign(&sig);
    let cid = d.signature_pictures[0].cid.clone();
    let (bytes, id) = compose::build(&d, chrono::Local::now().fixed_offset());
    sync::send_with(&acct, &cred, &cache, &d.recipients(), &bytes).expect("send");
    std::thread::sleep(Duration::from_millis(500));
    sync::sync_with(&acct, Imap::connect(&acct.imap, &cred).expect("connect"), &cred, &mut cache, 300, &|_| {}).expect("sync");
    let inbox = cache.by_role(Role::Inbox).expect("an inbox");
    let back = cache.folders[inbox].messages.iter().find(|m| m.message_id == id).cloned().expect("it came back");
    let m = rivet_mailbox::mime::parse(&cache.raw("INBOX", back.uid).expect("kept"));
    let html = m.html.clone().expect("HTML");
    assert!(html.contains("<b>Rivet</b>") && html.contains("<a href=\"https://rivetsoft.github.io/\">rivetsoft.github.io</a>") && html.contains(&format!("src=\"cid:{cid}\"")), "{html}");
    assert!(!html.contains("script") && !html.contains("track") && !html.contains("Georgia") && !html.contains("utm_"), "{html}");
    let text = m.text.clone().expect("a plain copy").replace("\r\n", "\n");
    assert_eq!(text.trim_end(), "With a logo.\n\n-- \nRivet\nRivetsoft · rivetsoft.github.io <https://rivetsoft.github.io/>");
    let logo = m.attachments.iter().find(|a| a.cid == cid).expect("the logo, inline");
    assert!(logo.inline && logo.data == PNG && logo.mime == "image/png");
    assert_eq!(m.attachments.len(), 1);
    // Mail shows it as a picture of the message, not one from the internet.
    let doc = rivet_mailbox::html::convert(&html);
    assert!(doc.images.iter().any(|i| i.src == format!("cid:{cid}") && !i.remote));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Many messages at once: a filter finds 500 old newsletters on the server, most of them never
/// brought down, Select All archives them in batches, and Undo brings every one back. Then all
/// of them are marked read and that's undone too.
#[test]
fn archiving_500_by_filter_and_undoing_it() {
    use rivet_mailbox::bulk::{self, Job, Op};
    use rivet_mailbox::filter::{self, Filter};
    let Some((host, imap_port, smtp_port)) = server() else {
        eprintln!("RIVET_MAIL_LIVE isn't set: skipped");
        return;
    };
    let stamp = chrono::Utc::now().timestamp_millis();
    let email = format!("bulk{stamp}@example.org");
    let acct = Account { id: "bulk".into(), email: email.clone(), name: "Rivet".into(), auth: Auth::Password(email.clone()), imap: Server::new(&host, imap_port, Security::Plain), smtp: Server::new(&host, smtp_port, Security::Plain), ..Default::default() };
    let cred = Credential::Password { user: email.clone(), pass: "secret".into() };
    let dir = std::env::temp_dir().join(format!("rivet-mail-live-bulk-{stamp}"));
    let mut cache = Cache::open_at(&dir);

    // 500 newsletters from two months ago, 20 from this week, and 10 old letters from a friend.
    let mut imap = Imap::connect(&acct.imap, &cred).expect("connect");
    let then = chrono::Utc::now() - chrono::Duration::days(60);
    let old = then.format("%d-%b-%Y %H:%M:%S +0000").to_string();
    let put = |imap: &mut Imap, from: &str, n: usize, date: Option<&str>| {
        let sent = if date.is_some() { then.to_rfc2822() } else { chrono::Utc::now().to_rfc2822() };
        let message = format!("From: {from}\r\nTo: {email}\r\nSubject: Issue {n}\r\nDate: {sent}\r\nMessage-ID: <{n}.{stamp}.{}>\r\n\r\nThis week's news.\r\n", from.replace(['<', '>', ' '], ""));
        imap.append_at("INBOX", &[], date, message.as_bytes()).expect("append");
    };
    for n in 0..500 {
        put(&mut imap, "News <newsletter@x.org>", n, Some(&old));
    }
    for n in 500..520 {
        put(&mut imap, "News <newsletter@x.org>", n, None);
    }
    for n in 0..10 {
        put(&mut imap, "Sam <sam@example.org>", n, Some(&old));
    }
    // Only the newest 40 are brought down.
    let report = sync::sync_with(&acct, imap, &cred, &mut cache, 40, &|_| {}).expect("sync");
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    let inbox = cache.by_role(Role::Inbox).expect("an inbox");
    assert_eq!(cache.folders[inbox].messages.len(), 40);

    // Kept here, the filter finds only some; on the server, all 500.
    let f = Filter::parse("from:newsletter@x.org older_than:30d");
    let here = cache.search_filter(&f, filter::today());
    assert!(here.len() < 500, "{}", here.len());
    let folders: Vec<String> = f.scope(&cache.folders).into_iter().map(|i| cache.folders[i].folder.name.clone()).collect();
    let mut imap = Imap::connect(&acct.imap, &cred).expect("connect");
    let found = bulk::search(&mut imap, &folders, &f, filter::today()).expect("search");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1.len(), 500);
    for (_, u) in &here {
        assert!(found[0].1.contains(&cache.folders[inbox].messages.iter().find(|m| m.uid == *u).unwrap().uid));
    }

    // Archived, in batches.
    let dest = sync::archive_dest(&acct, &cache);
    let jobs: Vec<Job> = found.iter().map(|(folder, uids)| Job { folder: folder.clone(), uids: uids.clone(), op: Op::Move(dest.clone()) }).collect();
    let mut steps = Vec::new();
    let out = bulk::apply(&mut imap, &jobs, &AtomicBool::new(false), &mut |n| steps.push(n));
    assert!(out.failed.is_empty(), "{:?}", out.failed);
    assert_eq!(out.changed(), 500);
    assert_eq!(steps, vec![250, 500]);
    let count = |imap: &mut Imap, folder: &str, criteria: &str| {
        imap.select(folder, true).expect("select");
        imap.search(criteria).expect("search").len()
    };
    assert_eq!(count(&mut imap, "INBOX", "ALL"), 30);
    assert_eq!(count(&mut imap, &dest, "FROM \"newsletter@x.org\""), 500);

    // Undo puts every one back.
    let back = bulk::undo(&mut imap, &out.done, &mut |_| {});
    assert!(back.failed.is_empty(), "{:?}", back.failed);
    assert_eq!(back.changed(), 500);
    assert_eq!(count(&mut imap, "INBOX", "ALL"), 530);
    assert_eq!(count(&mut imap, &dest, "ALL"), 0);
    assert_eq!(count(&mut imap, "INBOX", &f.criteria(filter::today())), 500);

    // Marked read, then undone: only those that changed go back.
    let all = bulk::search(&mut imap, &["INBOX".into()], &Filter::parse("from:newsletter@x.org"), filter::today()).expect("search");
    imap.select("INBOX", false).expect("select");
    let first: Vec<u32> = all[0].1.iter().copied().take(5).collect();
    imap.store(&first, true, &["\\Seen"]).expect("store");
    let jobs = vec![Job { folder: "INBOX".into(), uids: all[0].1.clone(), op: Op::Flag("\\Seen".into(), true) }];
    let out = bulk::apply(&mut imap, &jobs, &AtomicBool::new(false), &mut |_| {});
    assert_eq!(out.changed(), 515);
    assert_eq!(count(&mut imap, "INBOX", "UNSEEN"), 10);
    let back = bulk::undo(&mut imap, &out.done, &mut |_| {});
    assert_eq!(back.changed(), 515);
    assert_eq!(count(&mut imap, "INBOX", "SEEN"), 5);
    imap.logout();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn newsletters_sorted_out_of_the_inbox_and_cleaned_up() {
    use rivet_mailbox::bulk::{self, Job, Op};
    use rivet_mailbox::filter::{self, Filter};
    use rivet_mailbox::sort::{Kind, Rules, Sorter};
    use rivet_mailbox::unsubscribe::{self, Method};
    let Some((host, imap_port, smtp_port)) = server() else {
        eprintln!("RIVET_MAIL_LIVE isn't set: skipped");
        return;
    };
    let stamp = chrono::Utc::now().timestamp_millis();
    let email = format!("sort{stamp}@example.org");
    let leave = format!("leave{stamp}@weekly.example");
    let acct = Account { id: "sort".into(), email: email.clone(), name: "Rivet".into(), auth: Auth::Password(email.clone()), imap: Server::new(&host, imap_port, Security::Plain), smtp: Server::new(&host, smtp_port, Security::Plain), ..Default::default() };
    let cred = Credential::Password { user: email.clone(), pass: "secret".into() };
    let dir = std::env::temp_dir().join(format!("rivet-mail-live-sort-{stamp}"));
    let mut cache = Cache::open_at(&dir);

    // 30 issues of a newsletter and 20 promotions, each with a mailing service's headers, and 10
    // letters from people.
    let mut imap = Imap::connect(&acct.imap, &cred).expect("connect");
    let now = chrono::Utc::now().to_rfc2822();
    let put = |imap: &mut Imap, head: &str, n: usize| {
        let message = format!("{head}To: {email}\r\nDate: {now}\r\nMessage-ID: <{n}.{stamp}@sort>\r\n\r\nThis week.\r\n");
        imap.append_at("INBOX", &[], None, message.as_bytes()).expect("append");
    };
    for n in 0..30 {
        put(&mut imap, &format!("From: The Weekly <newsletter@weekly.example>\r\nSubject: Issue {n}\r\nList-Id: <weekly.example>\r\nList-Unsubscribe: <mailto:{leave}?subject=unsubscribe>\r\nX-Mailgun-Sid: abc\r\n"), n);
    }
    for n in 30..50 {
        put(&mut imap, &format!("From: Pine <deals@pine.example>\r\nSubject: {n}% off boots\r\nList-Unsubscribe: <https://127.0.0.1:1/u>\r\nList-Unsubscribe-Post: List-Unsubscribe=One-Click\r\nX-SG-EID: x\r\n"), n);
    }
    for n in 50..60 {
        put(&mut imap, &format!("From: Sam <sam{n}@example.org>\r\nSubject: Lunch {n}\r\n"), n);
    }
    let report = sync::sync_with(&acct, imap, &cred, &mut cache, 300, &|_| {}).expect("sync");
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    let inbox = cache.by_role(Role::Inbox).expect("an inbox");
    assert_eq!(cache.folders[inbox].messages.len(), 60);

    // The inbox splits: people stay, the rest is newsletters and promotions.
    let sorter = Sorter::new(&cache, std::slice::from_ref(&email), Rules::default());
    let kinds: Vec<Kind> = cache.folders[inbox].messages.iter().map(|m| sorter.kind(m)).collect();
    assert_eq!(kinds.iter().filter(|k| **k == Kind::Person).count(), 10);
    assert_eq!(kinds.iter().filter(|k| **k == Kind::Newsletter).count(), 30);
    assert_eq!(kinds.iter().filter(|k| **k == Kind::Promotion).count(), 20);
    assert_eq!(cache.search_sorted(&Filter::parse("is:bulk"), filter::today(), &sorter).len(), 50);
    assert_eq!(cache.search_sorted(&Filter::parse("is:promotion"), filter::today(), &sorter).len(), 20);
    // The server finds them by their headers too.
    let mut imap = Imap::connect(&acct.imap, &cred).expect("connect");
    let found = bulk::search(&mut imap, &["INBOX".into()], &Filter::parse("is:bulk"), filter::today()).expect("search");
    assert_eq!(found[0].1.len(), 50);

    // Unsubscribing from the newsletter sends a message to its address.
    let newest = cache.folders[inbox].messages.iter().find(|m| m.subject == "Issue 29").expect("issue 29").uid;
    let method = unsubscribe::method_of(&cache.raw("INBOX", newest).expect("kept")).expect("a way to unsubscribe");
    let Method::Mail(url) = method else { panic!("{method:?}") };
    assert_eq!(url, format!("mailto:{leave}?subject=unsubscribe"));
    let d = Draft { from: Addr::new(&acct.name, &acct.email), to: leave.clone(), subject: "unsubscribe".into(), body: "unsubscribe".into(), plain: true, ..Default::default() };
    let (bytes, _) = compose::build(&d, chrono::Local::now().fixed_offset());
    sync::send_with(&acct, &cred, &cache, &d.recipients(), &bytes).expect("unsubscribe sent");
    std::thread::sleep(Duration::from_millis(500));
    let mut theirs = Imap::connect(&acct.imap, &Credential::Password { user: leave.clone(), pass: "secret".into() }).expect("connect");
    theirs.select("INBOX", true).expect("select");
    assert_eq!(theirs.search("SUBJECT \"unsubscribe\"").expect("search").len(), 1);
    theirs.logout();

    // Archive All for the promotions' sender, then Undo.
    let from = Filter::parse("from:deals@pine.example");
    let found = bulk::search(&mut imap, &["INBOX".into()], &from, filter::today()).expect("search");
    assert_eq!(found[0].1.len(), 20);
    let dest = sync::archive_dest(&acct, &cache);
    let jobs: Vec<Job> = found.iter().map(|(f, u)| Job { folder: f.clone(), uids: u.clone(), op: Op::Move(dest.clone()) }).collect();
    let out = bulk::apply(&mut imap, &jobs, &AtomicBool::new(false), &mut |_| {});
    assert!(out.failed.is_empty(), "{:?}", out.failed);
    assert_eq!(out.changed(), 20);
    let count = |imap: &mut Imap, folder: &str, criteria: &str| {
        imap.select(folder, true).expect("select");
        imap.search(criteria).expect("search").len()
    };
    assert_eq!(count(&mut imap, "INBOX", "ALL"), 40);
    assert_eq!(count(&mut imap, &dest, "FROM \"deals@pine.example\""), 20);
    let back = bulk::undo(&mut imap, &out.done, &mut |_| {});
    assert!(back.failed.is_empty(), "{:?}", back.failed);
    assert_eq!(count(&mut imap, "INBOX", "ALL"), 60);
    assert_eq!(count(&mut imap, &dest, "ALL"), 0);
    imap.logout();
    let _ = std::fs::remove_dir_all(&dir);
}
