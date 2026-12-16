//! Sample mail for screenshot runs: an account for a person called Rivet, with conversations,
//! a newsletter with pictures held back and a tracker, attachments and an invitation. Checks never
//! show a person's own mail.

use std::path::PathBuf;

use chrono::{Duration, Local};
use rivet_mailbox::account::{Account, Auth, Security, Server};
use rivet_mailbox::cache::{Cache, Kept};
use rivet_mailbox::imap::{Folder, Role};

pub fn account() -> Account {
    Account {
        id: "rivet-example-com".into(),
        email: "rivet@example.com".into(),
        name: "Rivet".into(),
        auth: Auth::Password("rivet@example.com".into()),
        imap: Server::new("imap.example.com", 993, Security::Tls),
        smtp: Server::new("smtp.example.com", 465, Security::Tls),
        client: String::new(),
        signature: String::new(),
        sign_replies: Some(false),
        aliases: vec![rivet_mailbox::Addr::new("Rivet", "hello@example.com")],
        no_sort: false,
        bulk_folder: String::new(),
        shared: String::new(),
    }
}

pub fn work_account() -> Account {
    Account {
        id: "rivet-work-example".into(),
        email: "rivet@work.example".into(),
        name: "Rivet".into(),
        auth: Auth::SignIn(rivet_accounts::Provider::Microsoft),
        imap: Server::new("outlook.office365.com", 993, Security::Tls),
        smtp: Server::new("smtp-mail.outlook.com", 587, Security::StartTls),
        client: String::new(),
        signature: String::new(),
        sign_replies: Some(false),
        aliases: Vec::new(),
        no_sort: false,
        bulk_folder: String::new(),
        shared: String::new(),
    }
}

struct Mail<'a> {
    from: &'a str,
    to: &'a str,
    subject: &'a str,
    /// Hours ago.
    ago: i64,
    id: &'a str,
    cc: &'a str,
    reply_to: &'a str,
    body: &'a str,
    html: Option<&'a str>,
    attach: Option<(&'a str, &'a str, &'a [u8])>,
    seen: bool,
    flagged: bool,
}

fn raw(m: &Mail) -> Vec<u8> {
    // Counted back from 5:20 this afternoon, so the times read as a day's mail whenever it's drawn.
    let now = Local::now().date_naive().and_hms_opt(17, 20, 0).and_then(|t| t.and_local_timezone(Local).single()).unwrap_or_else(Local::now);
    let date = (now - Duration::minutes(m.ago * 60 + 7)).to_rfc2822();
    let mut h = format!("From: {}\r\nTo: {}\r\nSubject: {}\r\nDate: {date}\r\nMessage-ID: <{}@example.com>\r\nMIME-Version: 1.0\r\n", m.from, m.to, m.subject, m.id);
    if !m.cc.is_empty() {
        h.push_str(&format!("Cc: {}\r\n", m.cc));
    }
    if !m.reply_to.is_empty() {
        h.push_str(&format!("In-Reply-To: <{0}@example.com>\r\nReferences: <{0}@example.com>\r\n", m.reply_to));
    }
    let text = format!("Content-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n{}\r\n", rivet_mailbox::codec::qp(m.body));
    let body = match (m.html, m.attach) {
        (Some(html), _) => format!("Content-Type: multipart/alternative; boundary=\"alt\"\r\n\r\n--alt\r\n{text}--alt\r\nContent-Type: text/html; charset=utf-8\r\n\r\n{html}\r\n--alt--\r\n"),
        (None, Some((name, mime, data))) => {
            format!("Content-Type: multipart/mixed; boundary=\"mix\"\r\n\r\n--mix\r\n{text}--mix\r\nContent-Type: {mime}\r\nContent-Disposition: attachment; filename=\"{name}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{}--mix--\r\n", rivet_mailbox::codec::b64_lines(data))
        }
        (None, None) => text,
    };
    (h + &body).into_bytes()
}

const NEWSLETTER: &str = r#"<html><head><style>.x{color:red}</style></head><body><div style="display:none">Ten new arrivals and a reading night</div><table><tr><td><img src="https://books.example/logo.png" alt="Harbor Books" width="160"></td></tr></table><h1>Ten new arrivals this week</h1><p>Winter is here, and so is a shelf of <b>new arrivals</b>: sea stories, a field guide to clouds and three new cookbooks. Winter hours start this week, the reading night is Thursday at 7, and you are welcome to bring a book you have finished with.</p><p><a href="https://books.example/shelf"><img src="https://books.example/shelf.jpg" alt="The new arrivals shelf"></a></p><ul><li>Reading night: Thursday at 7</li><li>Members get 10% off all week</li></ul><p><a href="https://books.example/new?utm_source=newsletter&amp;utm_medium=email">See the whole list</a></p><p><a href="https://books.example/arrivals/this-week/field-guide-to-clouds-and-the-harbor-cookbook">https://books.example/arrivals/this-week/field-guide-to-clouds-and-the-harbor-cookbook</a></p><img src="https://track.books.example/open.gif?u=81" width="1" height="1"></body></html>"#;

/// The rendering samples: realistic mail of every kind, written for Rivet's checks
/// (`crates/rivet-mailbox/tests/corpus`), in a Samples folder for `RIVET_MAIL_SCENE=sample-NAME`.
/// Each is its name, sender, subject, HTML or plain text, the pictures attached to it by `cid:`,
/// and a file attached to it.
pub struct Sample {
    pub name: &'static str,
    from: &'static str,
    pub subject: &'static str,
    html: bool,
    body: &'static str,
    /// The plain-text version the sender's mailer wrote beside the HTML, when it sent one.
    alt: Option<&'static str>,
    related: &'static [(&'static str, &'static [u8])],
    attach: Option<(&'static str, &'static str, &'static [u8])>,
}

macro_rules! corpus {
    ($f:literal) => {
        include_str!(concat!("../../../crates/rivet-mailbox/tests/corpus/", $f))
    };
}
macro_rules! picture {
    ($f:literal) => {
        include_bytes!(concat!("../../../crates/rivet-mailbox/tests/corpus/pictures/", $f))
    };
}

const INVITE: &[u8] = b"BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:REQUEST\r\nBEGIN:VEVENT\r\nUID:dr1203@calendar.example\r\nSUMMARY:Design review\r\nDTSTART:20261203T150000Z\r\nDTEND:20261203T160000Z\r\nLOCATION:Harbor office, room 2B\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

pub const SAMPLES: &[Sample] = &[
    Sample { name: "newsletter", from: "Tidewater Outfitters <news@tidewater.example>", subject: "The winter gear guide", html: true, body: corpus!("newsletter.html"), alt: None, related: &[], attach: None },
    Sample { name: "receipt", from: "Lantern Coffee Roasters <orders@lantern.example>", subject: "Your order #10482", html: true, body: corpus!("receipt.html"), alt: None, related: &[("lantern-logo@coffee.example", picture!("lantern-logo.png"))], attach: None },
    Sample { name: "github", from: "Maria Ostrow <notifications@github.com>", subject: "Re: [harbor/tide-tables] Low water after midnight is shown on the previous day (Issue #212)", html: true, body: corpus!("github.html"), alt: None, related: &[], attach: None },
    Sample { name: "invite", from: "Ada Moreno <ada@example.net>", subject: "Invitation: Design review @ Thu Dec 3, 2026 10am - 11am (EST)", html: true, body: corpus!("invite.html"), alt: None, related: &[], attach: Some(("invite.ics", "text/calendar", INVITE)) },
    Sample { name: "reply-chain", from: "Priya Nair <priya@example.org>", subject: "Re: Climbing this weekend", html: false, body: corpus!("reply-chain.txt"), alt: None, related: &[], attach: None },
    Sample { name: "forward", from: "Rivet <rivet@example.com>", subject: "Fwd: Room 2B for Thursday", html: true, body: corpus!("forward.html"), alt: None, related: &[], attach: None },
    Sample {
        name: "pictures",
        from: "Sam Lee <sam@example.org>",
        subject: "Pictures from the harbor walk",
        html: true,
        body: corpus!("pictures.html"),
        alt: None,
        related: &[("lighthouse@example.org", picture!("lighthouse.png")), ("walk-chart@example.org", picture!("walk-chart.png"))],
        attach: None,
    },
    Sample { name: "long-urls", from: "Ada Moreno <ada@example.net>", subject: "Permit form for the harbor market", html: true, body: corpus!("long-urls.html"), alt: None, related: &[], attach: None },
    Sample { name: "code", from: "Kim Park <kim@example.org>", subject: "Nightly build failed", html: true, body: corpus!("code.html"), alt: None, related: &[], attach: None },
    Sample { name: "rtl", from: "Noa Levi <noa@example.co.il>", subject: "פגישה ביום חמישי", html: true, body: corpus!("rtl.html"), alt: None, related: &[], attach: None },
    Sample { name: "dark-hostile", from: "Port Ellis Book Club <club@club.example>", subject: "Annual meeting on December 9", html: true, body: corpus!("dark-hostile.html"), alt: None, related: &[], attach: None },
    Sample { name: "reply-html", from: "Ada Moreno <ada@example.net>", subject: "Re: Design review on Wednesday", html: true, body: corpus!("reply-html.html"), alt: None, related: &[], attach: None },
    Sample { name: "promo", from: "Lumen Docs <hello@lumen.example>", subject: "Don't open this after 48 hours", html: true, body: corpus!("promo.html"), alt: Some(corpus!("promo.txt")), related: &[], attach: None },
    Sample { name: "outlook-reply", from: "Marcus Bell <marcus@harborlabs.example>", subject: "RE: Invoice 2026-114", html: true, body: corpus!("outlook-reply.html"), alt: None, related: &[], attach: None },
];

/// The pictures the samples show from the internet, by the last part of their address without
/// its extension, so a scene can show them without fetching anything.
pub const REMOTE_PICTURES: &[(&str, &[u8])] = &[
    ("boats", picture!("boats.png")),
    ("logo", picture!("logo.png")),
    ("hero-winter", picture!("hero-winter.png")),
    ("parka", picture!("parka.png")),
    ("boots", picture!("boots.png")),
    ("icon-photos", picture!("icon-photos.png")),
    ("icon-video", picture!("icon-video.png")),
    ("icon-news", picture!("icon-news.png")),
];

/// A sample as the server would send it.
fn sample_raw(s: &Sample, n: i64) -> Vec<u8> {
    let now = Local::now().date_naive().and_hms_opt(17, 20, 0).and_then(|t| t.and_local_timezone(Local).single()).unwrap_or_else(Local::now);
    let date = (now - Duration::minutes(n * 37 + 5)).to_rfc2822();
    let subject = rivet_mailbox::codec::encode_words(s.subject);
    let mut out = format!("From: {}\r\nTo: Rivet <rivet@example.com>\r\nSubject: {subject}\r\nDate: {date}\r\nMessage-ID: <sample-{}@example.com>\r\nMIME-Version: 1.0\r\n", s.from, s.name);
    let ty = if s.html { "text/html" } else { "text/plain" };
    let mut body = format!("Content-Type: {ty}; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{}", rivet_mailbox::codec::b64_lines(s.body.as_bytes()));
    if let Some(text) = s.alt {
        body = format!("Content-Type: multipart/alternative; boundary=\"alt\"\r\n\r\n--alt\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{}--alt\r\n{body}--alt--\r\n", rivet_mailbox::codec::b64_lines(text.as_bytes()));
    }
    if !s.related.is_empty() {
        let mut rel = format!("Content-Type: multipart/related; boundary=\"rel\"\r\n\r\n--rel\r\n{body}");
        for (cid, data) in s.related {
            rel.push_str(&format!("--rel\r\nContent-Type: image/png\r\nContent-ID: <{cid}>\r\nContent-Disposition: inline\r\nContent-Transfer-Encoding: base64\r\n\r\n{}", rivet_mailbox::codec::b64_lines(data)));
        }
        rel.push_str("--rel--\r\n");
        body = rel;
    }
    if let Some((name, mime, data)) = s.attach {
        body = format!("Content-Type: multipart/mixed; boundary=\"mix\"\r\n\r\n--mix\r\n{body}--mix\r\nContent-Type: {mime}; method=REQUEST\r\nContent-Disposition: attachment; filename=\"{name}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{}--mix--\r\n", rivet_mailbox::codec::b64_lines(data));
    }
    out.push_str(&body);
    out.into_bytes()
}

/// The sample mail in a folder of its own (removed and made again each run), with the rendering
/// samples in a Samples folder when asked for.
pub fn caches(samples: bool) -> Vec<Cache> {
    let root = root();
    let _ = std::fs::remove_dir_all(&root);
    let me = "Rivet <rivet@example.com>";
    let mut folders = vec![("INBOX", Role::Inbox), ("Drafts", Role::Drafts), ("Sent", Role::Sent), ("Archive", Role::Archive), ("Junk", Role::Junk), ("Trash", Role::Trash), ("Projects", Role::Other), ("Receipts", Role::Other)];
    if samples {
        folders.push(("Samples", Role::Other));
    }
    let mut c = Cache { dir: root.join("rivet-example-com"), folders: folders.iter().map(|(n, r)| Kept { folder: Folder { name: n.to_string(), delim: Some('/'), attrs: Vec::new(), role: *r }, uidvalidity: 1, uidnext: 100, messages: Vec::new() }).collect() };
    let report = b"%PDF-1.4\n% Q4 report (sample)\n";
    let invite = b"BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:REQUEST\r\nBEGIN:VEVENT\r\nUID:review@example.com\r\nSUMMARY:Design review\r\nDTSTART:20261203T150000Z\r\nDTEND:20261203T160000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let inbox: Vec<Mail> = vec![
        Mail {
            from: "Sam Lee <sam@example.org>",
            to: me,
            subject: "Lunch on Friday?",
            ago: 30,
            id: "lunch1",
            cc: "",
            reply_to: "",
            body: "Hi Rivet,\n\nAre you free for lunch on Friday? The blue café by the harbor has a new winter menu.\n\nSam",
            html: None,
            attach: None,
            seen: true,
            flagged: false,
        },
        Mail { from: "Sam Lee <sam@example.org>", to: me, subject: "Re: Lunch on Friday?", ago: 1, id: "lunch3", cc: "", reply_to: "lunch2", body: "Noon it is. I'll book a table by the window.\n\nSam\n\n> Friday works. Noon?\n", html: None, attach: None, seen: false, flagged: false },
        Mail {
            from: "Kim Park <kim@example.org>",
            to: me,
            subject: "Q4 report draft",
            ago: 3,
            id: "q4",
            cc: "",
            reply_to: "",
            body: "Here's the draft of the Q4 report. The numbers on page 3 still need a second look before Thursday.\n\nThanks,\nKim",
            html: None,
            attach: Some(("Q4 report.pdf", "application/pdf", report)),
            seen: false,
            flagged: true,
        },
        Mail { from: "Harbor Books <news@books.example>", to: me, subject: "Ten new arrivals this week", ago: 5, id: "news", cc: "", reply_to: "", body: "Ten new arrivals this week. See the whole list: https://books.example/new", html: Some(NEWSLETTER), attach: None, seen: false, flagged: false },
        Mail {
            from: "Ada Moreno <ada@example.net>",
            to: me,
            subject: "Design review on Thursday",
            ago: 8,
            id: "invite",
            cc: "",
            reply_to: "",
            body: "I've put the design review in for Thursday at 3. The invitation is attached.\n\nAda",
            html: None,
            attach: Some(("invite.ics", "text/calendar", invite)),
            seen: true,
            flagged: false,
        },
        Mail { from: "Build Server <builds@ci.example>", to: me, subject: "Nightly build passed", ago: 14, id: "build", cc: "", reply_to: "", body: "All 1,204 checks passed on main.\n\nhttps://ci.example/runs/4821", html: None, attach: None, seen: true, flagged: false },
        Mail { from: "Lee Chen <lee@example.org>", to: me, subject: "Climbing on Saturday", ago: 26, id: "climb", cc: "", reply_to: "", body: "The gym opens at 9. Bring your own chalk, theirs is always out.\n\nLee", html: None, attach: None, seen: true, flagged: false },
        Mail { from: "City Library <holds@library.example>", to: me, subject: "Your hold is ready", ago: 50, id: "hold", cc: "", reply_to: "", body: "\"A Field Guide to Clouds\" is ready for you at the Main Street branch until Saturday.", html: None, attach: None, seen: true, flagged: false },
        Mail { from: "Priya Nair <priya@example.org>", to: me, subject: "Garden plans", ago: 75, id: "garden", cc: "", reply_to: "", body: "I sketched the beds for spring. Tomatoes along the fence this time?\n\nPriya", html: None, attach: None, seen: true, flagged: false },
        Mail {
            from: "Ada Moreno <ada@example.net>",
            to: "Rivet <rivet@example.com>, Kim Park <kim@example.org>, Sam Lee <sam@example.org>",
            subject: "Team offsite on Thursday",
            ago: 40,
            id: "offsite",
            cc: "Rivet <rivet@work.example>, kim@example.org, Lee Chen <lee@example.org>",
            reply_to: "",
            body: "The offsite is on Thursday from 10 at the harbor office. Lunch is on us. Tell me by Tuesday if you can't make it.\n\nAda",
            html: None,
            attach: None,
            seen: true,
            flagged: false,
        },
    ];
    let sent: Vec<Mail> = vec![Mail { from: me, to: "Sam Lee <sam@example.org>", subject: "Re: Lunch on Friday?", ago: 4, id: "lunch2", cc: "", reply_to: "lunch1", body: "Friday works. Noon?\n\nRivet\n\n> Are you free for lunch on Friday?\n", html: None, attach: None, seen: true, flagged: false }];
    // Drafts left in the Drafts folder by another program: a reply and a new message.
    let drafts: Vec<Mail> = vec![
        Mail {
            from: me,
            to: "Priya Nair <priya@example.org>",
            subject: "Re: Garden plans",
            ago: 2,
            id: "draft-garden",
            cc: "",
            reply_to: "garden",
            body: "Tomatoes along the fence works. I'll start the seeds this weekend and

Rivet

> I sketched the beds for spring. Tomatoes along the fence this time?
",
            html: None,
            attach: None,
            seen: true,
            flagged: false,
        },
        Mail {
            from: me,
            to: "Sam Lee <sam@example.org>",
            subject: "A gift for Lee",
            ago: 20,
            id: "draft-gift",
            cc: "",
            reply_to: "",
            body: "Lee's birthday is on the 12th. Should we go in together on the climbing shoes she wanted?

Rivet",
            html: None,
            attach: None,
            seen: true,
            flagged: false,
        },
    ];
    // Newsletters and promotions, which Mail shows apart from the inbox.
    for (n, (m, headers)) in bulk_mail(me).iter().enumerate() {
        let flags = if m.seen { vec!["\\Seen".to_string()] } else { Vec::new() };
        let mut bytes = headers.replace('\n', "\r\n").into_bytes();
        bytes.extend(raw(m));
        let _ = c.put(0, 40 + n as u32, flags, &bytes);
    }
    for (folder, list) in [(0usize, inbox), (1, drafts), (2, sent)] {
        for (n, m) in list.iter().enumerate() {
            let mut flags = if folder == 1 { vec!["\\Draft".to_string()] } else { Vec::new() };
            if m.seen {
                flags.push("\\Seen".to_string());
            }
            if m.flagged {
                flags.push("\\Flagged".to_string());
            }
            let _ = c.put(folder, 10 + n as u32, flags, &raw(m));
        }
    }
    if samples {
        let i = c.folders.len() - 1;
        for (n, s) in SAMPLES.iter().enumerate() {
            let _ = c.put(i, 10 + n as u32, vec!["\\Seen".into()], &sample_raw(s, n as i64));
        }
    }
    for i in 0..c.folders.len() {
        let _ = c.save_folder(i);
    }
    let _ = c.save_folders();
    let work =
        Cache { dir: root.join("rivet-work-example"), folders: [("INBOX", Role::Inbox), ("Sent Items", Role::Sent), ("Deleted Items", Role::Trash)].iter().map(|(n, r)| Kept { folder: Folder { name: n.to_string(), delim: Some('/'), attrs: Vec::new(), role: *r }, ..Default::default() }).collect() };
    vec![c, work]
}

/// An issue of the sample newsletter.
const HARBOR_ISSUE: &str = "This week we walked the harbor wall at dawn and talked to the people who keep the lights on.\n\nThe last two keepers on the coast still climb the 112 steps every evening. One of them has done it for thirty years and still counts them.\n\nAlso in this issue: the best bench for watching the ferries come in, a recipe for fish soup from the café by the slipway, and the tide tables for the holidays.\n\nSee you next week.";

/// Sample newsletters and promotions, each with the headers a mailing service adds.
fn bulk_mail(me: &str) -> Vec<(Mail<'_>, String)> {
    let harbor = "List-Id: The Weekly Harbor <weekly.harbor-weekly.example>\nList-Unsubscribe: <https://harbor-weekly.example/unsubscribe/r1v3t>, <mailto:leave@harbor-weekly.example?subject=unsubscribe>\nList-Unsubscribe-Post: List-Unsubscribe=One-Click\nX-Mailgun-Sid: WyI0YzE5Il0=\n";
    let field = "List-Id: <fieldnotes.example>\nList-Unsubscribe: <mailto:unsubscribe@fieldnotes.example?subject=unsubscribe>\nFeedback-ID: 18:fieldnotes:newsletter:substack\n";
    let pine = "List-Unsubscribe: <https://pine.example/u/7Hq2>\nList-Unsubscribe-Post: List-Unsubscribe=One-Click\nX-SG-EID: u001.Zk3PQ\n";
    let trail = "List-Unsubscribe: <https://trailhead.example/email/preferences?u=48>\nX-Campaign: winter-2026\n";
    let cloud = "Precedence: bulk\nX-SES-Outgoing: 2026.12.01-54.240.8.1\n";
    let long = HARBOR_ISSUE;
    let mail = |from: &'static str, subject: &'static str, ago: i64, id: &'static str, body: &'static str, seen: bool| Mail { from, to: me, subject, ago, id, cc: "", reply_to: "", body, html: None, attach: None, seen, flagged: false };
    vec![
        (mail("The Weekly Harbor <newsletter@harbor-weekly.example>", "Issue 48: The lighthouse keepers", 6, "harbor48", long, false), harbor.to_string()),
        (mail("The Weekly Harbor <newsletter@harbor-weekly.example>", "Issue 47: Winter on the water", 174, "harbor47", long, true), harbor.to_string()),
        (mail("The Weekly Harbor <newsletter@harbor-weekly.example>", "Issue 46: Ferry timetables, explained", 342, "harbor46", long, true), harbor.to_string()),
        (mail("The Weekly Harbor <newsletter@harbor-weekly.example>", "Issue 45: Who names the boats?", 510, "harbor45", long, true), harbor.to_string()),
        (mail("Field Notes <hello@fieldnotes.example>", "Moss, lichen and the slow city", 20, "field3", "A walk through the old quarter, looking down for once.", false), field.to_string()),
        (mail("Field Notes <hello@fieldnotes.example>", "A year of birdsong recordings", 190, "field2", "Twelve months of mornings from the same window.", true), field.to_string()),
        (mail("Field Notes <hello@fieldnotes.example>", "Notes from the night ferry", 360, "field1", "The crossing takes four hours and nobody sleeps.", true), field.to_string()),
        (mail("Pine & Co <deals@pine.example>", "30% off winter jackets", 9, "pine5", "Warm layers for the cold months, this weekend only.", false), pine.to_string()),
        (mail("Pine & Co <deals@pine.example>", "Last chance: free shipping ends tonight", 60, "pine4", "Orders before midnight ship free.", true), pine.to_string()),
        (mail("Pine & Co <deals@pine.example>", "New in: wool socks and scarves", 130, "pine3", "Knitted in small batches.", true), pine.to_string()),
        (mail("Pine & Co <deals@pine.example>", "Members save 20% this weekend", 280, "pine2", "Sign in to see your price.", true), pine.to_string()),
        (mail("Pine & Co <deals@pine.example>", "Flash sale on boots", 400, "pine1", "Six hours only.", true), pine.to_string()),
        (mail("Trailhead Outfitters <news@trailhead.example>", "Flash sale: tents and packs", 30, "trail2", "Up to 40% off two-person tents.", false), trail.to_string()),
        (mail("Trailhead Outfitters <news@trailhead.example>", "Gear guide for winter camping", 220, "trail1", "What to pack when the nights drop below freezing.", true), trail.to_string()),
        (mail("Cloud Status <status@cloud.example>", "Your November usage summary", 100, "cloud2", "Storage 41 GB of 100 GB. Transfer 120 GB.", true), cloud.to_string()),
        (mail("Cloud Status <status@cloud.example>", "Your October usage summary", 820, "cloud1", "Storage 39 GB of 100 GB. Transfer 98 GB.", true), cloud.to_string()),
    ]
}

/// The folder sample mail is in, to remove at the end of a run. Each test has its own (tests
/// run on threads named for them), so one test's sample mail is never rewritten or removed under
/// another's.
pub fn root() -> PathBuf {
    let run = format!("rivet-mail-sample-{}", std::process::id());
    match std::thread::current().name().filter(|_| cfg!(test)) {
        Some(test) => std::env::temp_dir().join(format!("{run}-{}", test.replace("::", "-"))),
        None => std::env::temp_dir().join(run),
    }
}

/// Checks: two accounts with many folders, as people's grow. A Gmail account keeps its plain
/// Drafts, Sent and Junk beside the folders the server marks for them, and a folder named with a
/// space in front; a work account has about twenty folders of its own, some inside others, and
/// mail in its inbox for All Inboxes.
pub fn crowd(caches: &mut [Cache]) {
    let folder = |name: &str, attrs: &[&str]| {
        let attrs: Vec<String> = attrs.iter().map(|a| a.to_string()).collect();
        Kept { folder: Folder { name: name.into(), delim: Some('/'), role: rivet_mailbox::imap::role_of(name, &attrs), attrs }, uidvalidity: 1, uidnext: 100, messages: Vec::new() }
    };
    let me = "Rivet <rivet@work.example>";
    let mail = |from: &'static str, subject: &'static str, ago: i64, id: &'static str, body: &'static str, seen: bool| Mail { from, to: me, subject, ago, id, cc: "", reply_to: "", body, html: None, attach: None, seen, flagged: false };
    if let Some(c) = caches.get_mut(0) {
        for (name, attrs) in [
            ("[Gmail]", &["\\noselect"][..]),
            ("[Gmail]/All Mail", &["\\all"][..]),
            ("[Gmail]/Drafts", &["\\drafts"][..]),
            ("[Gmail]/Sent Mail", &["\\sent"][..]),
            ("[Gmail]/Spam", &["\\junk"][..]),
            ("[Gmail]/Starred", &["\\flagged"][..]),
            ("[Gmail]/Important", &["\\important"][..]),
            ("[Gmail]/Trash", &["\\trash"][..]),
            (" Outcast", &[][..]),
            ("Family", &[][..]),
            ("Travel", &[][..]),
            ("Taxes 2026", &[][..]),
        ] {
            c.folders.push(folder(name, attrs));
        }
        let i = c.folders.iter().position(|k| k.folder.name == "Family").unwrap_or(0);
        let _ = c.put(i, 10, Vec::new(), &raw(&Mail { to: "Rivet <rivet@example.com>", ..mail("Lee Chen <lee@example.org>", "Photos from Sunday", 26, "crowd-family", "The good ones are in the shared album.", false) }));
        for i in 0..c.folders.len() {
            let _ = c.save_folder(i);
        }
        let _ = c.save_folders();
    }
    if let Some(c) = caches.get_mut(1) {
        for (name, attrs) in [
            ("Drafts", &["\\drafts"][..]),
            ("Junk Email", &["\\junk"][..]),
            ("Archive", &["\\archive"][..]),
            ("Clients", &["\\noselect"][..]),
            ("Clients/Acme", &[][..]),
            ("Clients/Harbor Labs", &[][..]),
            ("Clients/Northwind", &[][..]),
            ("Clients/Tidewater", &[][..]),
            ("Projects", &[][..]),
            ("Projects/Lighthouse", &[][..]),
            ("Projects/Ferry App", &[][..]),
            ("Projects/Ferry App/Design", &[][..]),
            ("Projects/Ferry App/Release", &[][..]),
            ("Team", &[][..]),
            ("Team/Standups", &[][..]),
            ("Team/Hiring", &[][..]),
            ("Team/Offsite", &[][..]),
            ("Invoices", &[][..]),
            ("Invoices/2025", &[][..]),
            ("Invoices/2026", &[][..]),
            ("Vendors", &[][..]),
            ("Conferences", &[][..]),
            ("Expenses", &[][..]),
            ("Legal", &[][..]),
        ] {
            c.folders.push(folder(name, attrs));
        }
        let at = |c: &Cache, name: &str| c.folders.iter().position(|k| k.folder.name == name).unwrap_or(0);
        let list = [
            ("INBOX", mail("Marcus Bell <marcus@harborlabs.example>", "Ferry app: release notes for 2.4", 1, "work-release", "Draft notes are in the doc. Can you look before Friday?", false)),
            ("INBOX", mail("Ada Moreno <ada@example.net>", "Standup moved to 9:30", 3, "work-standup", "Room 2B is taken at 9.", false)),
            ("INBOX", mail("Priya Nair <priya@harborlabs.example>", "Lighthouse budget, second pass", 8, "work-budget", "I trimmed the travel line. Numbers attached tomorrow.", true)),
            ("INBOX", mail("Facilities <facilities@work.example>", "Badge readers on the third floor", 30, "work-badges", "They're being replaced on Thursday afternoon.", true)),
            ("Clients/Harbor Labs", mail("Marcus Bell <marcus@harborlabs.example>", "Invoice 2026-118", 12, "work-invoice", "Paid today, thanks.", false)),
            ("Clients/Harbor Labs", mail("Marcus Bell <marcus@harborlabs.example>", "Kickoff dates", 50, "work-kickoff", "The 14th works for us.", false)),
            ("Projects/Ferry App/Release", mail("Build Server <ci@work.example>", "Release 2.4 built", 2, "work-build", "All checks passed.", false)),
            ("Team/Hiring", mail("Kim Park <kim@example.org>", "Two more candidates", 20, "work-hiring", "Both can come in next week.", false)),
        ];
        for (n, (name, m)) in list.iter().enumerate() {
            let i = at(c, name);
            let flags = if m.seen { vec!["\\Seen".to_string()] } else { Vec::new() };
            let _ = c.put(i, 10 + n as u32, flags, &raw(m));
        }
        for i in 0..c.folders.len() {
            let _ = c.save_folder(i);
        }
        let _ = c.save_folders();
    }
}
