//! `rivet-mail mcp`: Rivet Mail's tools for AI assistants, over the Model Context Protocol on
//! standard input and output (docs/app-tools.md). They work on the mail Mail keeps on this
//! computer (`rivet_mailbox::cache`), so they work with Mail closed and offline.
//!
//! Reading gives text only: a message's HTML is made into text as Mail shows it, with no remote
//! pictures and no tracking pixels. A change (marking, moving, archiving, a draft) is made in the
//! kept mail and kept for the server, as the window makes it, and goes up at the next sync; when
//! the window is open, it's told (`CHANGED` through `rivet_xdg::instance`), reads the account
//! again and takes the change up at once. Sending always asks the person first.

use std::path::PathBuf;
use std::process::ExitCode;

use chrono::{Local, TimeZone};
use rivet_mailbox::account::Account;
use rivet_mailbox::cache::{Action, Cache, Kept, Summary};
use rivet_mailbox::compose::{self, Draft};
use rivet_mailbox::filter::Filter;
use rivet_mailbox::imap::Role;
use rivet_mailbox::mime::{self, Addr};
use rivet_mailbox::sort::{Kind, Rules, Sorter};
use rivet_mailbox::{signature, sync, thread};
use rivet_tools::{App, Tool, answer, refused};
use serde_json::{Value, json};

use crate::app::folders;
use crate::settings::Settings;

const INSTRUCTIONS: &str = "Tools for Rivet Mail: each account's mail as kept on this computer, readable offline. mail_latest and mail_unread give the newest messages in the inboxes, mail_read reads a message or its whole conversation as text, and mail_search finds messages with the words and filters of Mail's search bar (from:, to:, subject:, has:attachment, is:unread, is:starred, after:2026-12-01, before:, newer_than:2w, older_than:, in:FOLDER, in:anywhere). A message's id names it for the other tools. mail_draft saves a draft the person can open in Mail; mail_send sends a draft and always asks the person first. Changes go to the mail server at Mail's next sync.";

/// The field a change sends to the open window: the id of the account that changed.
pub const CHANGED: &str = "tools-changed";

/// Messages listed unless asked, and at most.
const LIMIT: u64 = 10;
const MAX_LIMIT: u64 = 100;
/// Messages a change takes at most.
const MAX_IDS: usize = 200;
/// A message's text, and a conversation's messages, at most.
const MAX_TEXT: usize = 20_000;
const MAX_CONVERSATION: usize = 30;

/// Sends a message: the account, its kept mail, everyone it goes to and its bytes.
pub type Send = fn(&Account, &Cache, &[String], &[u8]) -> Result<(), String>;

/// What the tools work on.
pub struct Ctx {
    pub accounts: Vec<Account>,
    /// The folder the accounts' kept mail is in, one folder per account.
    pub root: PathBuf,
    pub settings: Settings,
    pub rules: Rules,
    /// Where signatures are kept (`signature::root`).
    pub signatures: PathBuf,
    /// Tell an open window about changes.
    pub window: bool,
    pub send: Send,
}

impl Ctx {
    fn cache(&self, a: &Account) -> Cache {
        Cache::open_at(&self.root.join(&a.id))
    }

    /// An account by its id or any of its addresses.
    fn account(&self, s: &str) -> Option<&Account> {
        let s = s.trim();
        self.accounts.iter().find(|a| a.id == s || a.addresses().iter().any(|x| x.email.eq_ignore_ascii_case(s)))
    }

    /// The accounts a call is about: the one it names, or all.
    fn accounts_for(&self, args: &Value) -> Result<Vec<&Account>, Value> {
        if self.accounts.is_empty() {
            return Err(refused("There are no mail accounts yet. The person adds one in Rivet Mail."));
        }
        match text(args, "account") {
            Some(s) => self.account(s).map(|a| vec![a]).ok_or_else(|| no_account(s)),
            None => Ok(self.accounts.iter().collect()),
        }
    }

    /// Tell the open window that an account's kept mail changed.
    fn tell_window(&self, acct: &str) {
        if self.window {
            let mut m = rivet_xdg::instance::Message::new();
            m.push(CHANGED, acct);
            let _ = rivet_xdg::instance::send("rivet-mail", &m);
        }
    }
}

fn no_account(s: &str) -> Value {
    refused(format!("There's no account {s}. mail_list_accounts lists them."))
}

fn text<'a>(args: &'a Value, k: &str) -> Option<&'a str> {
    args.get(k).and_then(Value::as_str).filter(|s| !s.trim().is_empty())
}

fn flag(args: &Value, k: &str) -> Option<bool> {
    args.get(k).and_then(Value::as_bool)
}

fn limit(args: &Value, default: u64) -> usize {
    args.get("limit").and_then(Value::as_u64).unwrap_or(default).clamp(1, MAX_LIMIT) as usize
}

/// A message's id: its account, its folder and its UID (`rivet-example-com:INBOX:41`). An
/// account's id has no colon; a folder's name may.
fn message_id(acct: &Account, folder: &str, uid: u32) -> String {
    format!("{}:{folder}:{uid}", acct.id)
}

fn parse_id(id: &str) -> Option<(&str, &str, u32)> {
    let (acct, rest) = id.trim().split_once(':')?;
    let (folder, uid) = rest.rsplit_once(':')?;
    Some((acct, folder, uid.parse().ok()?))
}

/// A draft's id: `draft:ACCOUNT:ID`.
fn draft_id(acct: &Account, id: &str) -> String {
    format!("draft:{}:{id}", acct.id)
}

fn when(secs: i64) -> String {
    Local.timestamp_opt(secs, 0).single().map(|d| d.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default()
}

fn people(list: &[Addr]) -> String {
    list.iter().map(Addr::display).collect::<Vec<_>>().join(", ")
}

fn subject(s: &str) -> &str {
    if s.trim().is_empty() { "(No subject)" } else { s }
}

fn kind_key(k: Kind) -> &'static str {
    match k {
        Kind::Person => "person",
        Kind::Newsletter => "newsletter",
        Kind::Promotion => "promotion",
    }
}

fn role_key(role: Role) -> &'static str {
    match role {
        Role::Junk => "junk",
        r => r.key(),
    }
}

/// An account's sorter: newsletters and promotions apart, as the window sorts them.
fn sorter(ctx: &Ctx, a: &Account, c: &Cache) -> Option<Sorter> {
    (!a.no_sort).then(|| Sorter::new(c, &a.addresses().into_iter().map(|x| x.email).collect::<Vec<_>>(), ctx.rules.clone()))
}

fn kind_of(s: &Option<Sorter>, m: &Summary) -> Kind {
    s.as_ref().map_or(Kind::Person, |s| s.kind(m))
}

/// A message as a list gives it.
fn message_json(a: &Account, k: &Kept, m: &Summary, kind: Kind) -> Value {
    json!({
        "id": message_id(a, &k.folder.name, m.uid),
        "account": a.email,
        "folder": k.folder.shown(),
        "from": people(&m.from),
        "to": people(&m.to),
        "subject": m.subject,
        "date": when(m.date),
        "unread": !m.seen(),
        "flagged": m.flagged(),
        "attachments": m.attachments,
        "kind": kind_key(kind),
        "preview": m.preview,
    })
}

/// A message as one line of a list.
fn message_line(a: &Account, many: bool, m: &Summary, kind: Kind, id: &str) -> String {
    let from = m.from.first().map(|f| f.shown().to_string()).unwrap_or_default();
    let mut marks = Vec::new();
    if !m.seen() {
        marks.push("unread");
    }
    if m.flagged() {
        marks.push("starred");
    }
    if m.attachments {
        marks.push("attachments");
    }
    if kind != Kind::Person {
        marks.push(kind_key(kind));
    }
    let marks = if marks.is_empty() { String::new() } else { format!("  [{}]", marks.join(", ")) };
    let acct = if many { format!("  ({})", a.email) } else { String::new() };
    format!("{}  {from}  {}{marks}{acct}\n    id {id}", when(m.date), subject(&m.subject))
}

/// The folders a name stands for in an account: a role (`inbox`, `sent`, `archive`, `drafts`,
/// `junk` or `spam`, `trash`) is every folder of that role, merged as the sidebar shows it;
/// else the folder with that name, as shown or as the server names it.
fn folders_named(c: &Cache, name: &str) -> Vec<usize> {
    let n = name.trim();
    let role = match n.to_lowercase().as_str() {
        "inbox" => Some(Role::Inbox),
        "drafts" => Some(Role::Drafts),
        "sent" => Some(Role::Sent),
        "archive" => Some(Role::Archive),
        "junk" | "spam" => Some(Role::Junk),
        "trash" => Some(Role::Trash),
        _ => None,
    };
    if let Some(role) = role
        && let Some(s) = folders::side(&c.folders).standard.into_iter().find(|s| s.role == role)
    {
        return s.all;
    }
    if let Some(i) = c.find(n) {
        return vec![i];
    }
    c.folders.iter().position(|k| k.folder.shown().eq_ignore_ascii_case(n)).into_iter().collect()
}

/// The folder a message is moved to for a name: a role's main folder, or the folder named.
fn folder_to(c: &Cache, name: &str) -> Option<String> {
    folders_named(c, name).first().map(|&i| c.folders[i].folder.name.clone())
}

/// mail_latest and mail_unread: the newest messages in a folder (the inboxes when none is
/// named) of one account or all.
fn listing(ctx: &Ctx, args: &Value, unread_only: bool) -> Value {
    let accts = match ctx.accounts_for(args) {
        Ok(a) => a,
        Err(e) => return e,
    };
    let folder = text(args, "folder");
    let limit = limit(args, LIMIT);
    let many = accts.len() > 1;
    let mut hits: Vec<(i64, Value, String)> = Vec::new();
    let mut unread = 0;
    let mut found = false;
    for a in accts {
        let c = ctx.cache(a);
        let set = folders_named(&c, folder.unwrap_or("inbox"));
        found |= !set.is_empty();
        let sort = sorter(ctx, a, &c);
        for i in set {
            let k = &c.folders[i];
            for m in &k.messages {
                if unread_only && m.seen() {
                    continue;
                }
                unread += usize::from(!m.seen());
                let kind = kind_of(&sort, m);
                let id = message_id(a, &k.folder.name, m.uid);
                hits.push((m.date, message_json(a, k, m, kind), message_line(a, many, m, kind, &id)));
            }
        }
    }
    if let Some(f) = folder
        && !found
    {
        return refused(format!("There's no folder {f}. mail_list_folders lists them."));
    }
    hits.sort_by_key(|h| std::cmp::Reverse(h.0));
    let total = hits.len();
    hits.truncate(limit);
    let place = match folder {
        Some(f) => format!("in {f}"),
        None if many => "in the inboxes".to_string(),
        None => "in the inbox".to_string(),
    };
    let head = match (unread_only, total) {
        (true, 0) => format!("No unread mail {place}."),
        (false, 0) => format!("No mail {place}."),
        (true, n) if n > hits.len() => format!("{n} unread {place}; the newest {}:", hits.len()),
        (true, n) => format!("{n} unread {place}:"),
        (false, n) if n > hits.len() => format!("The newest {} of {n} messages {place} ({unread} unread):", hits.len()),
        (false, n) => format!("{n} messages {place} ({unread} unread):"),
    };
    let lines: Vec<String> = hits.iter().map(|h| h.2.clone()).collect();
    let text = if lines.is_empty() { head } else { format!("{head}\n{}", lines.join("\n")) };
    answer(text, json!({ "messages": hits.into_iter().map(|h| h.1).collect::<Vec<_>>(), "total": total, "unread": unread }))
}

/// One account's standard folders and own folders, as the sidebar shows them.
fn account_folders(c: &Cache) -> Value {
    let side = folders::side(&c.folders);
    let count = |all: &[usize]| (all.iter().map(|&i| c.folders[i].messages.len()).sum::<usize>(), all.iter().map(|&i| c.folders[i].unread()).sum::<usize>());
    let standard: Vec<Value> = side
        .standard
        .iter()
        .map(|s| {
            let (total, unread) = count(&s.all);
            json!({ "role": role_key(s.role), "name": c.folders[s.main].folder.shown(), "folders": s.all.iter().map(|&i| c.folders[i].folder.name.clone()).collect::<Vec<_>>(), "messages": total, "unread": unread })
        })
        .collect();
    let mut own = Vec::new();
    fn walk(nodes: &[folders::Node], at: &str, c: &Cache, out: &mut Vec<Value>) {
        for n in nodes {
            let path = if at.is_empty() { n.label.clone() } else { format!("{at}/{}", n.label) };
            if let Some(i) = n.index {
                let k = &c.folders[i];
                out.push(json!({ "name": path, "folder": k.folder.name, "messages": k.messages.len(), "unread": k.unread() }));
            }
            walk(&n.children, &path, c, out);
        }
    }
    walk(&side.own, "", c, &mut own);
    json!({ "standard": standard, "own": own })
}

fn list_accounts(ctx: &Ctx) -> Value {
    if ctx.accounts.is_empty() {
        return answer("There are no mail accounts yet. The person adds one in Rivet Mail.", json!({ "accounts": [] }));
    }
    let mut lines = Vec::new();
    let mut out = Vec::new();
    for (n, a) in ctx.accounts.iter().enumerate() {
        let c = ctx.cache(a);
        let inbox = folders_named(&c, "inbox");
        let unread: usize = inbox.iter().map(|&i| c.folders[i].unread()).sum();
        let default = if ctx.settings.from.is_empty() { n == 0 } else { ctx.settings.from == a.id };
        let how = match a.provider() {
            Some(p) => format!("signed in at {}", p.name()),
            None => a.imap.host.clone(),
        };
        let aliases: Vec<String> = a.addresses().iter().skip(1).map(Addr::display).collect();
        let roles: Vec<&str> = folders::side(&c.folders).standard.iter().map(|s| role_key(s.role)).collect();
        let mut line = format!("{} ({how}): {unread} unread in the inbox", Addr::new(&a.name, &a.email).display());
        if !aliases.is_empty() {
            line.push_str(&format!("; also sends as {}", aliases.join(", ")));
        }
        if default && ctx.accounts.len() > 1 {
            line.push_str("; new mail is from it");
        }
        lines.push(format!("{line}\n    account {}", a.id));
        out.push(json!({ "account": a.id, "address": a.email, "name": a.name, "aliases": aliases, "signed_in_at": a.provider().map(|p| p.name()), "unread": unread, "new_mail_from": default, "folders": roles }));
    }
    answer(lines.join("\n"), json!({ "accounts": out }))
}

fn list_folders(ctx: &Ctx, args: &Value) -> Value {
    let accts = match ctx.accounts_for(args) {
        Ok(a) => a,
        Err(e) => return e,
    };
    let mut lines = Vec::new();
    let mut out = Vec::new();
    for a in accts {
        let c = ctx.cache(a);
        let f = account_folders(&c);
        lines.push(format!("{} (account {}):", a.email, a.id));
        for s in f["standard"].as_array().into_iter().flatten().chain(f["own"].as_array().into_iter().flatten()) {
            let role = s["role"].as_str().map(|r| format!(", for {r}")).unwrap_or_default();
            lines.push(format!("  {}{role}: {} messages, {} unread", s["name"].as_str().unwrap_or(""), s["messages"], s["unread"]));
        }
        if c.folders.is_empty() {
            lines.push("  No folders kept yet: they come down at Mail's next sync.".into());
        }
        out.push(json!({ "account": a.id, "address": a.email, "standard": f["standard"], "own": f["own"] }));
    }
    answer(lines.join("\n"), json!({ "accounts": out }))
}

/// A message a call names, found in the kept mail.
struct Found<'c> {
    acct: &'c Account,
    cache: Cache,
    folder: usize,
    summary: Summary,
}

fn find<'c>(ctx: &'c Ctx, id: &str) -> Result<Found<'c>, Value> {
    let Some((acct, folder, uid)) = parse_id(id) else {
        return Err(refused(format!("{id:?} isn't a message's id. mail_latest, mail_unread and mail_search give them.")));
    };
    let Some(a) = ctx.account(acct) else { return Err(no_account(acct)) };
    let cache = ctx.cache(a);
    let Some(fi) = cache.find(folder) else {
        return Err(refused(format!("There's no folder {folder} in {}. mail_list_folders lists them.", a.email)));
    };
    let Some(summary) = cache.folders[fi].messages.iter().find(|m| m.uid == uid).cloned() else {
        return Err(refused(format!("There's no message {id} any more: it was moved or deleted. Look for it again with mail_search.")));
    };
    Ok(Found { acct: a, cache, folder: fi, summary })
}

/// A message read as text: its headers, its attachments' names and its text.
fn read_one(f: &Found, folder: usize, m: &Summary) -> Option<(String, Value)> {
    let k = &f.cache.folders[folder];
    let raw = f.cache.raw(&k.folder.name, m.uid)?;
    let msg = mime::parse(&raw);
    let mut body = msg.body_text().trim().to_string();
    if body.chars().count() > MAX_TEXT {
        body = body.chars().take(MAX_TEXT).collect::<String>() + "\n[The rest is left out: the message is long.]";
    }
    let files: Vec<&mime::Attachment> = msg.attachments.iter().filter(|a| !a.inline).collect();
    let date = msg.date.map(|d| d.format("%Y-%m-%d %H:%M %:z").to_string()).unwrap_or_else(|| when(m.date));
    let mut head = vec![format!("From: {}", people(&msg.from)), format!("To: {}", people(&msg.to))];
    if !msg.cc.is_empty() {
        head.push(format!("Cc: {}", people(&msg.cc)));
    }
    head.push(format!("Date: {date}"));
    head.push(format!("Subject: {}", subject(&msg.subject)));
    if !files.is_empty() {
        head.push(format!("Attachments: {}", files.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", ")));
    }
    let id = message_id(f.acct, &k.folder.name, m.uid);
    head.push(format!("Id: {id}"));
    let text = format!("{}\n\n{body}", head.join("\n"));
    let data = json!({
        "id": id,
        "account": f.acct.email,
        "folder": k.folder.shown(),
        "from": people(&msg.from),
        "to": people(&msg.to),
        "cc": people(&msg.cc),
        "date": date,
        "subject": msg.subject,
        "unread": !m.seen(),
        "flagged": m.flagged(),
        "attachments": files.iter().map(|a| json!({ "name": a.name, "type": a.mime, "size": a.data.len() })).collect::<Vec<_>>(),
        "text": body,
    });
    Some((text, data))
}

fn read(ctx: &Ctx, args: &Value) -> Value {
    let Some(id) = text(args, "id") else { return refused("mail_read needs a message's id, from mail_latest, mail_unread or mail_search.") };
    let f = match find(ctx, id) {
        Ok(f) => f,
        Err(e) => return e,
    };
    if !flag(args, "conversation").unwrap_or(false) {
        return match read_one(&f, f.folder, &f.summary) {
            Some((text, data)) => answer(text, data),
            None => refused(format!("Message {id} isn't kept on this computer yet. It comes down at Mail's next sync.")),
        };
    }
    // Every message of its conversation in the account: not the Trash or Junk unless it's
    // there, and not Gmail's views of other folders.
    let own_role = f.cache.folders[f.folder].folder.role;
    let mut all: Vec<(usize, &Summary)> = Vec::new();
    for (i, k) in f.cache.folders.iter().enumerate() {
        let r = k.folder.role;
        if i != f.folder && (matches!(r, Role::All | Role::Flagged) || (matches!(r, Role::Trash | Role::Junk) && r != own_role)) {
            continue;
        }
        all.extend(k.messages.iter().map(|m| (i, m)));
    }
    let ids: Vec<(&str, &[String])> = all.iter().map(|(_, m)| (m.message_id.as_str(), m.parents.as_slice())).collect();
    let groups = thread::group(&ids);
    let at = all.iter().position(|(i, m)| *i == f.folder && m.uid == f.summary.uid).unwrap_or(0);
    let mut conv: Vec<(usize, &Summary)> = Vec::new();
    for (n, (i, m)) in all.iter().enumerate() {
        if groups[n] == groups[at] && (m.message_id.is_empty() || !conv.iter().any(|(_, c)| c.message_id == m.message_id) || (*i == f.folder && m.uid == f.summary.uid)) {
            conv.retain(|(_, c)| m.message_id.is_empty() || c.message_id != m.message_id);
            conv.push((*i, m));
        }
    }
    conv.sort_by_key(|(_, m)| m.date);
    let left_out = conv.len().saturating_sub(MAX_CONVERSATION);
    let read: Vec<(String, Value)> = conv.iter().skip(left_out).filter_map(|(i, m)| read_one(&f, *i, m)).collect();
    if read.is_empty() {
        return refused(format!("Message {id} isn't kept on this computer yet. It comes down at Mail's next sync."));
    }
    let mut text = read.iter().map(|r| r.0.clone()).collect::<Vec<_>>().join("\n\n----------\n\n");
    if left_out > 0 {
        text = format!("[The {left_out} oldest messages of this conversation are left out.]\n\n{text}");
    }
    answer(text, json!({ "messages": read.into_iter().map(|r| r.1).collect::<Vec<_>>(), "left_out": left_out }))
}

fn search(ctx: &Ctx, args: &Value) -> Value {
    let Some(q) = text(args, "query") else { return refused("mail_search needs a query: words, and filters such as from:sam is:unread.") };
    let accts = match ctx.accounts_for(args) {
        Ok(a) => a,
        Err(e) => return e,
    };
    let filter = Filter::parse(q);
    if filter.is_empty() {
        return refused("mail_search needs a query: words, and filters such as from:sam is:unread.");
    }
    let limit = limit(args, 20);
    let many = accts.len() > 1;
    let today = Local::now().date_naive();
    let mut hits: Vec<(i64, Value, String)> = Vec::new();
    for a in accts {
        let c = ctx.cache(a);
        let sort = sorter(ctx, a, &c);
        let by = sort.clone().unwrap_or_default();
        for (i, uid) in c.search_sorted(&filter, today, &by) {
            let k = &c.folders[i];
            let Some(m) = k.messages.iter().find(|m| m.uid == uid) else { continue };
            let kind = kind_of(&sort, m);
            let id = message_id(a, &k.folder.name, m.uid);
            hits.push((m.date, message_json(a, k, m, kind), message_line(a, many, m, kind, &id)));
        }
    }
    hits.sort_by_key(|h| std::cmp::Reverse(h.0));
    let total = hits.len();
    hits.truncate(limit);
    let head = match total {
        0 => format!("Nothing matches {q}."),
        n if n > hits.len() => format!("{n} messages match {q}; the newest {}:", hits.len()),
        1 => format!("1 message matches {q}:"),
        n => format!("{n} messages match {q}:"),
    };
    let lines: Vec<String> = hits.iter().map(|h| h.2.clone()).collect();
    let text = if lines.is_empty() { head } else { format!("{head}\n{}", lines.join("\n")) };
    answer(text, json!({ "messages": hits.into_iter().map(|h| h.1).collect::<Vec<_>>(), "total": total }))
}

/// The messages a change names, by account and folder: each account's index, and each folder
/// with the UIDs in it.
type Picked<'c> = Vec<(&'c Account, Cache, Vec<(String, Vec<u32>)>)>;

fn picked<'c>(ctx: &'c Ctx, args: &Value, tool: &str) -> Result<(Picked<'c>, usize), Value> {
    let ids: Vec<&str> = match args.get("ids") {
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).collect(),
        Some(Value::String(s)) => vec![s.as_str()],
        _ => Vec::new(),
    };
    if ids.is_empty() {
        return Err(refused(format!("{tool} needs the ids of the messages, from mail_latest, mail_unread or mail_search.")));
    }
    if ids.len() > MAX_IDS {
        return Err(refused(format!("{tool} takes at most {MAX_IDS} messages at a time.")));
    }
    let mut out: Picked = Vec::new();
    let mut n = 0;
    for id in ids {
        let f = find(ctx, id)?;
        let name = f.cache.folders[f.folder].folder.name.clone();
        let at = match out.iter().position(|(a, _, _)| a.id == f.acct.id) {
            Some(at) => at,
            None => {
                out.push((f.acct, f.cache, Vec::new()));
                out.len() - 1
            }
        };
        let groups = &mut out[at].2;
        match groups.iter_mut().find(|(g, _)| *g == name) {
            Some((_, uids)) if uids.contains(&f.summary.uid) => continue,
            Some((_, uids)) => uids.push(f.summary.uid),
            None => groups.push((name, vec![f.summary.uid])),
        }
        n += 1;
    }
    Ok((out, n))
}

/// Make changes in an account's kept mail and keep them for the server, then tell the window.
fn apply(ctx: &Ctx, a: &Account, c: &mut Cache, actions: Vec<Action>) -> Result<(), Value> {
    if actions.is_empty() {
        return Ok(());
    }
    for x in actions {
        c.apply(x).map_err(|e| refused(format!("Rivet Mail couldn't save the change: {e}. Check there's room on the disk.")))?;
    }
    ctx.tell_window(&a.id);
    Ok(())
}

fn messages(n: usize) -> String {
    if n == 1 { "1 message".into() } else { format!("{n} messages") }
}

fn mark(ctx: &Ctx, args: &Value) -> Value {
    let (read, starred) = (flag(args, "read"), flag(args, "flagged"));
    if read.is_none() && starred.is_none() {
        return refused("mail_mark needs read, flagged or both: true or false.");
    }
    let (picked, n) = match picked(ctx, args, "mail_mark") {
        Ok(p) => p,
        Err(e) => return e,
    };
    for (a, mut c, groups) in picked {
        let mut actions = Vec::new();
        for (folder, uids) in groups {
            let Some(fi) = c.find(&folder) else { continue };
            for (name, on) in [("\\Seen", read), ("\\Flagged", starred)] {
                let Some(on) = on else { continue };
                let has = |m: &Summary| if name == "\\Seen" { m.seen() } else { m.flagged() };
                let need: Vec<u32> = c.folders[fi].messages.iter().filter(|m| uids.contains(&m.uid) && has(m) != on).map(|m| m.uid).collect();
                if !need.is_empty() {
                    actions.push(Action::Flag { folder: folder.clone(), uids: need, flag: name.into(), on });
                }
            }
        }
        if let Err(e) = apply(ctx, a, &mut c, actions) {
            return e;
        }
    }
    let mut what = Vec::new();
    if let Some(r) = read {
        what.push(if r { "read" } else { "unread" });
    }
    if let Some(s) = starred {
        what.push(if s { "starred" } else { "not starred" });
    }
    answer(format!("Marked {} {}.", messages(n), what.join(" and ")), json!({ "changed": n }))
}

/// Move the messages named to a folder each account works out for itself.
fn move_to(ctx: &Ctx, args: &Value, tool: &str, dest: &dyn Fn(&Account, &Cache) -> Option<String>, done: &str) -> Value {
    let (picked, n) = match picked(ctx, args, tool) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let mut moved = 0;
    let mut to = Vec::new();
    for (a, mut c, groups) in picked {
        let Some(d) = dest(a, &c) else {
            return refused(format!("There's no folder {} in {}. mail_list_folders lists them.", text(args, "folder").unwrap_or("to move to"), a.email));
        };
        let mut actions = Vec::new();
        for (folder, uids) in groups {
            if folder != d {
                moved += uids.len();
                actions.push(Action::Move { folder, uids, dest: d.clone() });
            }
        }
        let shown = c.find(&d).map(|i| c.folders[i].folder.shown()).unwrap_or_else(|| d.clone());
        if let Err(e) = apply(ctx, a, &mut c, actions) {
            return e;
        }
        if !to.contains(&shown) {
            to.push(shown);
        }
    }
    let already = n - moved;
    let mut text = format!("{done} {} to {}.", messages(moved), to.join(" and "));
    if already > 0 {
        text.push_str(&format!(" {} {} there already.", messages(already), if already == 1 { "was" } else { "were" }));
    }
    answer(text, json!({ "changed": moved }))
}

fn move_messages(ctx: &Ctx, args: &Value) -> Value {
    let Some(name) = text(args, "folder") else { return refused("mail_move needs a folder: inbox, archive, junk, trash, or a folder's name from mail_list_folders.") };
    move_to(ctx, args, "mail_move", &|_, c| folder_to(c, name), "Moved")
}

fn archive(ctx: &Ctx, args: &Value) -> Value {
    move_to(ctx, args, "mail_archive", &|a, c| Some(sync::archive_dest(a, c)), "Archived")
}

/// A new draft's id, as the composer makes one.
fn new_draft_id() -> String {
    compose::message_id("").split('@').next().unwrap_or("draft").to_string()
}

/// The parts of what's typed, between commas, that aren't an email address.
fn bad_addresses(typed: &str) -> Vec<String> {
    typed
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .filter(|part| {
            let found = mime::parse_addrs(part);
            found.len() != 1 || !compose::is_address(&found[0].email)
        })
        .map(String::from)
        .collect()
}

fn draft(ctx: &Ctx, args: &Value) -> Value {
    let replying = match text(args, "reply_to") {
        Some(id) => match find(ctx, id) {
            Ok(f) => Some(f),
            Err(e) => return e,
        },
        None => None,
    };
    if replying.is_none() && text(args, "to").is_none() {
        return refused("mail_draft needs who it's to (to), or the id of a message to reply to (reply_to).");
    }
    // The account and address it's from: the one named, else the one replied in, else the one
    // new mail is from.
    let (acct, from) = match text(args, "account") {
        Some(s) => match ctx.account(s) {
            Some(a) => (a, a.addresses().into_iter().find(|x| x.email.eq_ignore_ascii_case(s.trim())).unwrap_or_else(|| Addr::new(&a.name, &a.email))),
            None => return no_account(s),
        },
        None => match &replying {
            Some(f) => (f.acct, Addr::new(&f.acct.name, &f.acct.email)),
            None => match ctx.accounts.iter().find(|a| a.id == ctx.settings.from).or(ctx.accounts.first()) {
                Some(a) => (a, Addr::new(&a.name, &a.email)),
                None => return refused("There are no mail accounts yet. The person adds one in Rivet Mail."),
            },
        },
    };
    let mut d = match &replying {
        Some(f) => {
            let Some(raw) = f.cache.raw(&f.cache.folders[f.folder].folder.name, f.summary.uid) else {
                return refused("The message to reply to isn't kept on this computer yet. It comes down at Mail's next sync.");
            };
            let m = mime::parse(&raw);
            let mine: Vec<Addr> = ctx.accounts.iter().flat_map(|a| a.addresses()).collect();
            let own: Vec<String> = mine.iter().map(|a| a.email.clone()).collect();
            let me = if text(args, "account").is_some() { from.clone() } else { compose::addressed_as(&m, &acct.addresses()).cloned().unwrap_or(from.clone()) };
            let mut d = compose::reply(&m, &me, &own, flag(args, "reply_all").unwrap_or(false));
            if !ctx.settings.quote {
                d.quote.clear();
            }
            d
        }
        None => Draft { from: from.clone(), ..Default::default() },
    };
    for (k, field) in [("to", &mut d.to), ("cc", &mut d.cc), ("bcc", &mut d.bcc), ("subject", &mut d.subject), ("body", &mut d.body)] {
        if let Some(v) = args.get(k).and_then(Value::as_str) {
            *field = v.to_string();
        }
    }
    let bad: Vec<String> = [&d.to, &d.cc, &d.bcc].into_iter().flat_map(|t| bad_addresses(t)).collect();
    if !bad.is_empty() {
        return refused(format!("{} isn't an email address. Write addresses as sam@example.org or Sam Lee <sam@example.org>, with commas between.", bad.join(", ")));
    }
    if d.recipients().is_empty() {
        return refused("mail_draft needs who it's to: give to.");
    }
    // Signed as the composer signs it: new mail always, replies when the account says so.
    if replying.is_none() || acct.sign_replies.unwrap_or(ctx.settings.sign_replies) {
        d.sign(&signature::resolve(&ctx.signatures, acct, &d.from.email));
    }
    let cache = ctx.cache(acct);
    let id = new_draft_id();
    if let Err(e) = cache.keep_draft(&id, &compose::draft_file(&d, Local::now().fixed_offset())) {
        return refused(format!("Rivet Mail couldn't save the draft: {e}. Check there's room on the disk."));
    }
    ctx.tell_window(&acct.id);
    let did = draft_id(acct, &id);
    let to = people(&mime::parse_addrs(&d.to));
    let text = format!("Saved a draft to {to}, {:?}, from {}. The person can open it in Mail's Drafts; mail_send sends it.\n    draft {did}", subject(&d.subject), d.from.email);
    answer(text, json!({ "draft": did, "account": acct.email, "from": d.from.display(), "to": d.to, "cc": d.cc, "bcc": d.bcc, "subject": d.subject, "recipients": d.recipients() }))
}

/// The same people, in any order and however their names are written.
fn same_people(a: &[String], b: &[String]) -> bool {
    let set = |l: &[String]| {
        let mut v: Vec<String> = l.iter().map(|x| x.trim().to_lowercase()).collect();
        v.sort();
        v.dedup();
        v
    };
    set(a) == set(b)
}

fn send(ctx: &Ctx, args: &Value) -> Value {
    let Some(id) = text(args, "draft") else { return refused("mail_send needs a draft's id, from mail_draft.") };
    let Some((acct, did)) = id.trim().strip_prefix("draft:").and_then(|r| r.split_once(':')) else {
        return refused(format!("{id:?} isn't a draft's id. mail_draft gives one."));
    };
    let Some(a) = ctx.account(acct) else { return no_account(acct) };
    let mut cache = ctx.cache(a);
    let Some(raw) = cache.draft_raw(did) else {
        return refused(format!("There's no draft {id} any more: it was sent or deleted. Save it again with mail_draft."));
    };
    let d = compose::read_draft(&raw);
    let rcpts = d.recipients();
    // The person is asked with what was given, so it must be what goes.
    let given: Vec<String> = match args.get("recipients") {
        Some(Value::Array(l)) => l.iter().filter_map(Value::as_str).flat_map(mime::parse_addrs).map(|x| x.email).collect(),
        Some(Value::String(s)) => mime::parse_addrs(s).into_iter().map(|x| x.email).collect(),
        _ => Vec::new(),
    };
    let subject_given = args.get("subject").and_then(Value::as_str).map(str::trim);
    if !same_people(&given, &rcpts) || subject_given != Some(d.subject.trim()) {
        return refused(format!("mail_send needs the draft's recipients and subject as they are, so the person sees what goes when they're asked: recipients {:?}, subject {:?}.", rcpts.join(", "), d.subject));
    }
    if rcpts.is_empty() {
        return refused("The draft isn't to anyone yet. Give it recipients with mail_draft.");
    }
    let (bytes, _) = compose::build(&d, Local::now().fixed_offset());
    let queued = match (ctx.send)(a, &cache, &rcpts, &bytes) {
        Ok(()) => false,
        Err(e) if e.contains("Outbox") => true,
        Err(e) => return refused(format!("{e} The draft is kept.")),
    };
    // Sent: the draft goes, and what it answers is marked as answered.
    if let Some(x) = cache.drop_draft(did) {
        let _ = cache.apply_here(&x);
    }
    let answered: Vec<Action> = cache
        .folders
        .iter()
        .filter_map(|k| {
            let uids: Vec<u32> = k.messages.iter().filter(|m| !m.answered() && !m.message_id.is_empty() && d.in_reply_to.trim_matches(['<', '>']) == m.message_id).map(|m| m.uid).collect();
            (!uids.is_empty()).then(|| Action::Flag { folder: k.folder.name.clone(), uids, flag: "\\Answered".into(), on: true })
        })
        .collect();
    for x in answered {
        let _ = cache.apply(x);
    }
    ctx.tell_window(&a.id);
    let to = people(&[mime::parse_addrs(&d.to), mime::parse_addrs(&d.cc), mime::parse_addrs(&d.bcc)].concat());
    let text = if queued { format!("Rivet Mail couldn't reach the mail server, so the message to {to} waits in the Outbox and goes at the next sync.") } else { format!("Sent {:?} to {to}.", subject(&d.subject)) };
    answer(text, json!({ "sent": !queued, "queued": queued, "to": rcpts, "subject": d.subject }))
}

/// The tools, as Preferences lists them and the tool server serves them.
pub fn tools() -> Vec<Tool> {
    let account = json!({ "type": "string", "description": "Only this account, by its id or address; left out, every account" });
    let lim = |d: u64| json!({ "type": "integer", "minimum": 1, "maximum": MAX_LIMIT, "default": d });
    let ids = json!({ "type": "array", "items": { "type": "string" }, "minItems": 1, "maxItems": MAX_IDS, "description": "Messages' ids, from mail_latest, mail_unread or mail_search" });
    vec![
        Tool::reads(
            "latest",
            "Show the latest mail",
            "The newest messages in the inboxes or another folder. Gives who each one is from, its subject, when it came, whether it's read, and its id.",
            json!({
                "type": "object",
                "properties": {
                    "account": account,
                    "folder": { "type": "string", "description": "inbox, sent, archive, drafts, junk, trash, or a folder's name; left out, the inbox" },
                    "limit": lim(LIMIT),
                },
                "additionalProperties": false,
            }),
        ),
        Tool::reads(
            "unread",
            "Show unread mail",
            "The unread messages in the inboxes, newest first. Gives how many there are too.",
            json!({
                "type": "object",
                "properties": {
                    "account": account,
                    "folder": { "type": "string", "description": "Another folder than the inbox: sent, archive, junk, or a folder's name" },
                    "limit": lim(LIMIT),
                },
                "additionalProperties": false,
            }),
        ),
        Tool::reads(
            "read",
            "Read a message",
            "A message or its whole conversation, as text. Gives who it's from and to, its date, its subject and its attachments' names; a conversation comes oldest first. Mail's HTML is made into text, with no pictures from the internet and no trackers. Reading doesn't mark it read.",
            json!({
                "type": "object",
                "properties": {
                    "id": { "type": "string", "description": "The message's id" },
                    "conversation": { "type": "boolean", "default": false, "description": "Every message of its conversation, oldest first" },
                },
                "required": ["id"],
                "additionalProperties": false,
            }),
        ),
        Tool::reads(
            "search",
            "Search mail",
            "Find messages as Mail's search bar does. It takes words, and filters such as from:sam, to:, subject:, has:attachment, is:unread, is:starred, after:2026-12-01, before:, newer_than:2w, older_than:, in:sent or in:anywhere. Newest first; the Trash and Junk only with in:.",
            json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string" },
                    "account": account,
                    "limit": lim(20),
                },
                "required": ["query"],
                "additionalProperties": false,
            }),
        ),
        Tool::reads("list_accounts", "List the accounts", "The mail accounts, with their addresses and unread mail. Gives each one's name and id too, the other addresses it sends as, and which one new mail is from.", json!({ "type": "object", "properties": {}, "additionalProperties": false })),
        Tool::reads(
            "list_folders",
            "List the folders",
            "Each account's folders, as Mail's sidebar shows them. One for each of Inbox, Drafts, Sent, Archive, Junk and Trash, with the folders it stands for, then the person's own, with how many messages and how many unread.",
            json!({ "type": "object", "properties": { "account": account }, "additionalProperties": false }),
        ),
        Tool::changes(
            "mark",
            "Mark messages",
            "Mark messages read or unread, starred or not.",
            json!({
                "type": "object",
                "properties": {
                    "ids": ids,
                    "read": { "type": "boolean" },
                    "flagged": { "type": "boolean", "description": "Starred" },
                },
                "required": ["ids"],
                "additionalProperties": false,
            }),
        )
        .idempotent(),
        Tool::changes("archive", "Archive messages", "Move messages out of the inbox to the archive.", json!({ "type": "object", "properties": { "ids": ids }, "required": ["ids"], "additionalProperties": false })).idempotent(),
        Tool::changes(
            "move",
            "Move messages",
            "Move messages to another folder of their account.",
            json!({
                "type": "object",
                "properties": {
                    "ids": ids,
                    "folder": { "type": "string", "description": "inbox, archive, junk, trash, or a folder's name from mail_list_folders" },
                },
                "required": ["ids", "folder"],
                "additionalProperties": false,
            }),
        )
        .idempotent(),
        Tool::changes(
            "draft",
            "Write a draft",
            "Save a new message or a reply as a draft in Mail. It's kept in the right account, for the person to open in Mail or for mail_send. A reply goes to who wrote it (everyone with reply_all), with Re: and the quote, unless to or subject are given.",
            json!({
                "type": "object",
                "properties": {
                    "to": { "type": "string", "description": "Addresses with commas between: sam@example.org, Kim Park <kim@example.org>" },
                    "cc": { "type": "string" },
                    "bcc": { "type": "string" },
                    "subject": { "type": "string" },
                    "body": { "type": "string", "description": "What's written, as plain text" },
                    "reply_to": { "type": "string", "description": "The id of a message this answers" },
                    "reply_all": { "type": "boolean", "default": false },
                    "account": { "type": "string", "description": "The account or address it's from; left out, the one replied in, else the one new mail is from" },
                },
                "additionalProperties": false,
            }),
        ),
        Tool::destroys(
            "send",
            "Send a draft",
            "Send a saved draft, always after asking the person. It must be one from mail_draft, and sending can't be taken back: the person is asked with everyone it goes to and its subject, which you give as mail_draft gave them.",
            json!({
                "type": "object",
                "properties": {
                    "draft": { "type": "string", "description": "The draft's id, from mail_draft" },
                    "recipients": { "type": "array", "items": { "type": "string" }, "description": "Everyone it goes to: its To, Cc and Bcc, as mail_draft gave them" },
                    "subject": { "type": "string" },
                },
                "required": ["draft", "recipients", "subject"],
                "additionalProperties": false,
            }),
        )
        .open_world(),
    ]
}

fn call(ctx: &Ctx, name: &str, args: &Value) -> Result<Value, (i64, String)> {
    Ok(match name {
        "latest" => listing(ctx, args, false),
        "unread" => listing(ctx, args, true),
        "read" => read(ctx, args),
        "search" => search(ctx, args),
        "list_accounts" => list_accounts(ctx),
        "list_folders" => list_folders(ctx, args),
        "mark" => mark(ctx, args),
        "archive" => archive(ctx, args),
        "move" => move_messages(ctx, args),
        "draft" => draft(ctx, args),
        "send" => send(ctx, args),
        other => return Err((-32602, format!("There's no tool called {other}. tools/list has the tools."))),
    })
}

/// The app's tools with the code that runs them, as `rivet-mail mcp` serves them.
pub fn app(ctx: &Ctx) -> App<'_> {
    App::new("mail", "rivet-mail", "Rivet Mail", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools(), move |name, args| call(ctx, name, args).unwrap_or_else(|(_, e)| refused(e)))
}

pub fn serve() -> ExitCode {
    // Nothing here opens a window or saves Mail's settings.
    rivet_xdg::settings::hold();
    let ctx = Ctx { accounts: rivet_mailbox::account::list(), root: rivet_mailbox::cache::root(), settings: Settings::load(), rules: Rules::load(), signatures: signature::root(), window: true, send: |a, c, to, body| sync::send(a, c, to, body).map_err(String::from) };
    app(&ctx).serve();
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use rivet_tools::{Asker, Provider, Switches};

    use super::*;

    thread_local! {
        /// What the stand-in for the mail server was given to send: who to, and the message.
        static SENT: RefCell<Vec<(Vec<String>, String)>> = const { RefCell::new(Vec::new()) };
    }

    fn sends(_: &Account, _: &Cache, to: &[String], bytes: &[u8]) -> Result<(), String> {
        SENT.with(|s| s.borrow_mut().push((to.to_vec(), String::from_utf8_lossy(bytes).into_owned())));
        Ok(())
    }

    fn offline(a: &Account, c: &Cache, to: &[String], bytes: &[u8]) -> Result<(), String> {
        c.outbox_put(&a.email, to, bytes).map_err(|e| e.to_string())?;
        Err("Rivet Mail couldn't reach the mail server, so the message waits in the Outbox and goes at the next sync.".into())
    }

    fn refuses(_: &Account, _: &Cache, _: &[String], _: &[u8]) -> Result<(), String> {
        Err("The mail server won't send to nobody@example.org.".into())
    }

    /// The sample mail (its own folder for each test), with the work account's folders kept and
    /// a message just come in to it.
    fn sample() -> Ctx {
        let mut caches = crate::sample::caches(false);
        let root = crate::sample::root();
        // Newer than any of the sample mail, whose times are set around the day.
        let newest = caches[0].folders.iter().flat_map(|k| &k.messages).map(|m| m.date).max().unwrap_or(0);
        let at = |mins: i64| Local.timestamp_opt(newest + mins * 60, 0).unwrap().to_rfc2822();
        let work = &mut caches[1];
        let raw = format!("From: Ada Moreno <ada@work.example>\r\nTo: Rivet <rivet@work.example>\r\nSubject: Standup moved to 9:30\r\nDate: {}\r\nMessage-ID: <standup@work.example>\r\n\r\nStandup is at 9:30 tomorrow, in the small room.\r\n", at(10));
        work.put(0, 7, Vec::new(), raw.as_bytes()).unwrap();
        // A newsletter in HTML alone, with pictures from the internet and a tracking pixel.
        let html = format!(
            "From: Harbor Books <news@books.example>\r\nTo: Rivet <rivet@work.example>\r\nSubject: Reading night\r\nDate: {}\r\nMessage-ID: <reading@books.example>\r\nMIME-Version: 1.0\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<html><head><style>.x{{color:red}}</style></head><body><img src=\"https://books.example/logo.png\" alt=\"\"><h1>Reading night</h1><p>Thursday at <b>7</b>, by the window.</p><img src=\"https://track.books.example/open.gif?u=81\" width=\"1\" height=\"1\"></body></html>\r\n",
            at(-600)
        );
        work.put(0, 8, vec!["\\Seen".into()], html.as_bytes()).unwrap();
        work.save_folder(0).unwrap();
        work.save_folders().unwrap();
        Ctx { accounts: vec![crate::sample::account(), crate::sample::work_account()], signatures: root.join("signatures"), root, settings: Settings::default(), rules: Rules::default(), window: false, send: sends }
    }

    fn done(ctx: &Ctx) {
        let _ = std::fs::remove_dir_all(&ctx.root);
    }

    fn ok(ctx: &Ctx, name: &str, args: Value) -> Value {
        let r = call(ctx, name, &args).unwrap();
        assert_eq!(r["isError"], false, "{name}: {}", r["content"][0]["text"]);
        r
    }

    fn no(ctx: &Ctx, name: &str, args: Value) -> String {
        let r = call(ctx, name, &args).unwrap();
        assert_eq!(r["isError"], true, "{name} should be refused: {}", r["content"][0]["text"]);
        r["content"][0]["text"].as_str().unwrap().to_string()
    }

    fn subjects(r: &Value) -> Vec<String> {
        r["structuredContent"]["messages"].as_array().unwrap().iter().map(|m| m["subject"].as_str().unwrap().to_string()).collect()
    }

    /// The id of the newest message with this subject in an account's kept mail.
    fn id_of(ctx: &Ctx, subject: &str) -> String {
        for a in &ctx.accounts {
            let c = ctx.cache(a);
            for k in &c.folders {
                if let Some(m) = k.messages.iter().rev().find(|m| m.subject == subject) {
                    return message_id(a, &k.folder.name, m.uid);
                }
            }
        }
        panic!("no message {subject}")
    }

    fn text_of(r: &Value) -> &str {
        r["content"][0]["text"].as_str().unwrap()
    }

    #[test]
    fn the_latest_and_unread_mail_across_the_accounts() {
        let ctx = sample();
        let r = ok(&ctx, "latest", json!({ "limit": 3 }));
        assert_eq!(subjects(&r), ["Standup moved to 9:30", "Re: Lunch on Friday?", "Q4 report draft"], "newest first, from both accounts' inboxes");
        let first = &r["structuredContent"]["messages"][0];
        assert_eq!((first["account"].as_str(), first["folder"].as_str(), first["unread"].as_bool()), (Some("rivet@work.example"), Some("Inbox"), Some(true)));
        assert!(first["id"].as_str().unwrap().starts_with("rivet-work-example:INBOX:"));
        assert!(text_of(&r).starts_with("The newest 3 of "), "{}", text_of(&r));
        assert!(text_of(&r).contains("Ada Moreno  Standup moved to 9:30  [unread]  (rivet@work.example)"), "{}", text_of(&r));

        let unread = ok(&ctx, "unread", json!({ "limit": 100 }));
        let subs = subjects(&unread);
        assert!(subs.contains(&"Q4 report draft".to_string()) && subs.contains(&"Standup moved to 9:30".to_string()), "{subs:?}");
        assert!(unread["structuredContent"]["messages"].as_array().unwrap().iter().all(|m| m["unread"] == true));
        assert!(!subs.contains(&"Lunch on Friday?".to_string()), "read mail isn't listed");
        assert_eq!(unread["structuredContent"]["total"].as_u64(), Some(subs.len() as u64));
        let q4 = unread["structuredContent"]["messages"].as_array().unwrap().iter().find(|m| m["subject"] == "Q4 report draft").unwrap();
        assert_eq!((q4["flagged"].as_bool(), q4["attachments"].as_bool(), q4["from"].as_str()), (Some(true), Some(true), Some("Kim Park <kim@example.org>")));

        let work = ok(&ctx, "unread", json!({ "account": "rivet@work.example" }));
        assert_eq!(subjects(&work), ["Standup moved to 9:30"]);
        assert_eq!(text_of(&work).lines().next(), Some("1 unread in the inbox:"));
        let sent = ok(&ctx, "latest", json!({ "account": "rivet-example-com", "folder": "sent" }));
        assert_eq!(subjects(&sent), ["Re: Lunch on Friday?"]);
        assert!(no(&ctx, "latest", json!({ "account": "nobody@example.org" })).contains("There's no account nobody@example.org"));
        assert!(no(&ctx, "latest", json!({ "folder": "Holidays" })).contains("There's no folder Holidays"));
        done(&ctx);
    }

    #[test]
    fn a_message_and_its_conversation_read_as_text() {
        let ctx = sample();
        let q4 = id_of(&ctx, "Q4 report draft");
        let r = ok(&ctx, "read", json!({ "id": q4 }));
        let text = text_of(&r);
        assert!(text.starts_with("From: Kim Park <kim@example.org>\nTo: Rivet <rivet@example.com>\nDate: "), "{text}");
        assert!(text.contains("\nSubject: Q4 report draft\nAttachments: Q4 report.pdf\nId: ") && text.contains("The numbers on page 3 still need a second look"), "{text}");
        assert_eq!(r["structuredContent"]["attachments"][0]["name"], "Q4 report.pdf");
        assert_eq!(r["structuredContent"]["attachments"][0]["type"], "application/pdf");

        // A newsletter's HTML as text: no pictures from the internet, no tracking pixel, no markup.
        let news = ok(&ctx, "read", json!({ "id": id_of(&ctx, "Reading night") }));
        let text = text_of(&news);
        assert!(text.contains("Reading night") && text.contains("Thursday at 7, by the window."), "{text}");
        for gone in ["track.books.example", "open.gif", "logo.png", "<img", "<p>", "<b>", "color:red"] {
            assert!(!text.contains(gone), "{gone} in {text}");
        }

        // The conversation, oldest first, with the reply in Sent.
        let lunch = id_of(&ctx, "Re: Lunch on Friday?");
        let conv = ok(&ctx, "read", json!({ "id": lunch, "conversation": true }));
        let msgs = conv["structuredContent"]["messages"].as_array().unwrap();
        let froms: Vec<&str> = msgs.iter().map(|m| m["from"].as_str().unwrap()).collect();
        assert_eq!(froms, ["Sam Lee <sam@example.org>", "Rivet <rivet@example.com>", "Sam Lee <sam@example.org>"]);
        assert_eq!(msgs[1]["folder"], "Sent");
        assert_eq!(text_of(&conv).matches("\n\n----------\n\n").count(), 2);

        // Reading leaves it unread.
        assert!(subjects(&ok(&ctx, "unread", json!({ "limit": 100 }))).contains(&"Q4 report draft".to_string()));
        assert!(no(&ctx, "read", json!({ "id": "rivet-example-com:INBOX:9999" })).contains("moved or deleted"));
        assert!(no(&ctx, "read", json!({ "id": "lunch" })).contains("isn't a message's id"));
        done(&ctx);
    }

    #[test]
    fn search_takes_the_search_bars_words_and_filters() {
        let ctx = sample();
        assert_eq!(subjects(&ok(&ctx, "search", json!({ "query": "from:kim" }))), ["Q4 report draft"]);
        assert_eq!(subjects(&ok(&ctx, "search", json!({ "query": "is:unread has:attachment" }))), ["Q4 report draft"]);
        assert_eq!(subjects(&ok(&ctx, "search", json!({ "query": "standup room", "account": "rivet-work-example" }))), ["Standup moved to 9:30"]);
        let lunch = ok(&ctx, "search", json!({ "query": "lunch", "limit": 2 }));
        assert_eq!(subjects(&lunch).len(), 2);
        assert!(text_of(&lunch).starts_with("4 messages match lunch; the newest 2:"), "{}", text_of(&lunch));
        assert_eq!(text_of(&ok(&ctx, "search", json!({ "query": "zeppelin" }))), "Nothing matches zeppelin.");
        assert!(no(&ctx, "search", json!({ "query": " " })).contains("needs a query"));
        done(&ctx);
    }

    #[test]
    fn accounts_and_folders_with_each_role_once() {
        let ctx = sample();
        let mut caches = vec![Cache::open_at(&ctx.root.join("rivet-example-com")), Cache::open_at(&ctx.root.join("rivet-work-example"))];
        crate::sample::crowd(&mut caches);
        caches[1].save_folders().unwrap();
        let r = ok(&ctx, "list_accounts", json!({}));
        let accts = r["structuredContent"]["accounts"].as_array().unwrap();
        assert_eq!(accts.len(), 2);
        assert_eq!((accts[0]["account"].as_str(), accts[0]["address"].as_str(), accts[0]["new_mail_from"].as_bool()), (Some("rivet-example-com"), Some("rivet@example.com"), Some(true)));
        assert_eq!(accts[0]["aliases"], json!(["Rivet <hello@example.com>"]));
        assert_eq!(accts[1]["signed_in_at"], "Microsoft");
        assert!(text_of(&r).starts_with("Rivet <rivet@example.com> (imap.example.com): "), "{}", text_of(&r));

        let f = ok(&ctx, "list_folders", json!({ "account": "rivet@example.com" }));
        let a = &f["structuredContent"]["accounts"][0];
        let roles: Vec<&str> = a["standard"].as_array().unwrap().iter().map(|s| s["role"].as_str().unwrap()).collect();
        assert_eq!(roles, ["inbox", "drafts", "sent", "archive", "junk", "trash"], "each role once, Gmail's All Mail, Starred and Important left out");
        let sent = &a["standard"][2];
        assert_eq!(sent["name"], "Sent Mail", "the folder the server marks for Sent stands for it");
        assert_eq!(sent["folders"], json!(["[Gmail]/Sent Mail", "Sent"]));
        assert_eq!(sent["messages"].as_u64(), Some(1));
        let own: Vec<&str> = a["own"].as_array().unwrap().iter().map(|o| o["name"].as_str().unwrap()).collect();
        assert!(own.contains(&"Family") && own.contains(&"Projects") && !own.contains(&"[Gmail]"), "{own:?}");
        let work = ok(&ctx, "list_folders", json!({ "account": "rivet-work-example" }));
        let own: Vec<&str> = work["structuredContent"]["accounts"][0]["own"].as_array().unwrap().iter().map(|o| o["name"].as_str().unwrap()).collect();
        assert!(own.contains(&"Projects/Ferry App/Design"), "{own:?}");
        // A role finds every folder it stands for.
        assert_eq!(folders_named(&caches[0], "sent").len(), 2);
        done(&ctx);
    }

    #[test]
    fn marking_moving_and_archiving_change_the_kept_mail_and_wait_for_the_server() {
        let ctx = sample();
        let pending = |ctx: &Ctx| Cache::open_at(&ctx.root.join("rivet-example-com")).pending();
        let lunch = id_of(&ctx, "Re: Lunch on Friday?");
        let q4 = id_of(&ctx, "Q4 report draft");
        let r = ok(&ctx, "mark", json!({ "ids": [lunch, q4], "read": true }));
        assert_eq!(text_of(&r), "Marked 2 messages read.");
        assert!(!subjects(&ok(&ctx, "unread", json!({ "limit": 100 }))).iter().any(|s| s == "Q4 report draft" || s == "Re: Lunch on Friday?"));
        assert_eq!(pending(&ctx).len(), 1, "one change for the folder");
        ok(&ctx, "mark", json!({ "ids": [q4], "read": true }));
        assert_eq!(pending(&ctx).len(), 1, "marking again changes nothing");
        ok(&ctx, "mark", json!({ "ids": q4, "flagged": false }));
        assert!(matches!(pending(&ctx).last(), Some(Action::Flag { flag, on: false, .. }) if flag == "\\Flagged"));

        let r = ok(&ctx, "archive", json!({ "ids": [q4] }));
        assert_eq!(text_of(&r), "Archived 1 message to Archive.");
        assert!(matches!(pending(&ctx).last(), Some(Action::Move { folder, dest, .. }) if folder == "INBOX" && dest == "Archive"));
        assert!(no(&ctx, "read", json!({ "id": q4 })).contains("moved or deleted"));

        let news = id_of(&ctx, "Ten new arrivals this week");
        assert_eq!(text_of(&ok(&ctx, "move", json!({ "ids": [news], "folder": "projects" }))), "Moved 1 message to Projects.");
        let climb = id_of(&ctx, "Climbing on Saturday");
        assert_eq!(text_of(&ok(&ctx, "move", json!({ "ids": [climb], "folder": "inbox" }))), "Moved 0 messages to Inbox. 1 message was there already.");
        let before = pending(&ctx).len();
        assert!(no(&ctx, "move", json!({ "ids": [climb], "folder": "Holidays" })).contains("There's no folder Holidays"));
        assert!(no(&ctx, "mark", json!({ "ids": [climb, "rivet-example-com:INBOX:9999"], "read": false })).contains("moved or deleted"));
        assert!(no(&ctx, "mark", json!({ "ids": [climb] })).contains("needs read, flagged or both"));
        assert!(no(&ctx, "archive", json!({ "ids": [] })).contains("needs the ids"));
        assert_eq!(pending(&ctx).len(), before, "a refused call changes nothing");
        done(&ctx);
    }

    #[test]
    fn drafts_are_written_in_the_right_account_and_sent_as_given() {
        let ctx = sample();
        let kept = |ctx: &Ctx, acct: &str| Cache::open_at(&ctx.root.join(acct)).drafts();
        let before = kept(&ctx, "rivet-example-com").len();
        let r = ok(&ctx, "draft", json!({ "to": "Sam Lee <sam@example.org>", "subject": "Books", "body": "The library has the cloud guide." }));
        let did = r["structuredContent"]["draft"].as_str().unwrap().to_string();
        assert!(did.starts_with("draft:rivet-example-com:"), "new mail is from the first account: {did}");
        let drafts = kept(&ctx, "rivet-example-com");
        assert_eq!(drafts.len(), before + 1);
        let d = &drafts.iter().find(|(id, _, _)| did.ends_with(&format!(":{id}"))).expect("the draft is kept").1;
        assert_eq!((d.to.as_str(), d.subject.as_str(), d.body.as_str(), d.from.email.as_str()), ("Sam Lee <sam@example.org>", "Books", "The library has the cloud guide.", "rivet@example.com"));

        // A reply: in the account it came to, to who wrote it, quoting it.
        let standup = id_of(&ctx, "Standup moved to 9:30");
        let reply = ok(&ctx, "draft", json!({ "reply_to": standup, "body": "See you there." }));
        assert_eq!((reply["structuredContent"]["account"].as_str(), reply["structuredContent"]["subject"].as_str()), (Some("rivet@work.example"), Some("Re: Standup moved to 9:30")));
        let rd = kept(&ctx, "rivet-work-example").remove(0).1;
        assert!(rd.to.contains("ada@work.example") && rd.quote.starts_with("On ") && rd.in_reply_to.contains("standup@work.example"), "{rd:?}");
        // From an alias.
        let alias = ok(&ctx, "draft", json!({ "to": "kim@example.org", "account": "hello@example.com" }));
        assert_eq!(alias["structuredContent"]["from"], "Rivet <hello@example.com>");
        assert!(no(&ctx, "draft", json!({ "to": "sam at example" })).contains("sam at example isn't an email address"));
        assert!(no(&ctx, "draft", json!({ "subject": "Hi" })).contains("needs who it's to"));

        // Sending takes the recipients and subject the person is asked with, as they are.
        let wrong = no(&ctx, "send", json!({ "draft": did, "recipients": ["kim@example.org"], "subject": "Books" }));
        assert!(wrong.contains("recipients \"sam@example.org\", subject \"Books\""), "{wrong}");
        assert!(SENT.with(|s| s.borrow().is_empty()));
        let sent = ok(&ctx, "send", json!({ "draft": did, "recipients": ["Sam Lee <SAM@example.org>"], "subject": "Books" }));
        assert_eq!(text_of(&sent), "Sent \"Books\" to Sam Lee <sam@example.org>.");
        let (to, bytes) = SENT.with(|s| s.borrow()[0].clone());
        assert_eq!(to, ["sam@example.org"]);
        assert!(bytes.contains("Subject: Books") && bytes.contains("The library has the cloud guide."));
        assert!(!kept(&ctx, "rivet-example-com").iter().any(|(id, _, _)| did.ends_with(&format!(":{id}"))), "the draft goes once it's sent");
        assert!(no(&ctx, "send", json!({ "draft": did, "recipients": ["sam@example.org"], "subject": "Books" })).contains("sent or deleted"));

        // A reply sent marks what it answers.
        let rid = reply["structuredContent"]["draft"].as_str().unwrap();
        ok(&ctx, "send", json!({ "draft": rid, "recipients": reply["structuredContent"]["recipients"], "subject": "Re: Standup moved to 9:30" }));
        let work = Cache::open_at(&ctx.root.join("rivet-work-example"));
        assert!(work.folders[0].messages.iter().any(|m| m.subject == "Standup moved to 9:30" && m.answered()));
        assert!(work.pending().iter().any(|a| matches!(a, Action::Flag { flag, on: true, .. } if flag == "\\Answered")));
        done(&ctx);
    }

    #[test]
    fn a_message_that_cant_go_now_waits_and_one_refused_keeps_its_draft() {
        let mut ctx = sample();
        let make = |ctx: &Ctx| ok(ctx, "draft", json!({ "to": "nobody@example.org", "subject": "Hi" }))["structuredContent"]["draft"].as_str().unwrap().to_string();
        ctx.send = refuses;
        let did = make(&ctx);
        let e = no(&ctx, "send", json!({ "draft": did, "recipients": ["nobody@example.org"], "subject": "Hi" }));
        assert_eq!(e, "The mail server won't send to nobody@example.org. The draft is kept.");
        ctx.send = offline;
        let r = ok(&ctx, "send", json!({ "draft": did, "recipients": ["nobody@example.org"], "subject": "Hi" }));
        assert_eq!(r["structuredContent"]["queued"], true);
        assert!(text_of(&r).contains("waits in the Outbox"));
        let c = Cache::open_at(&ctx.root.join("rivet-example-com"));
        assert_eq!(c.outbox().len(), 1);
        assert!(c.draft_raw(did.rsplit(':').next().unwrap()).is_none());
        done(&ctx);
    }

    /// Says yes or no, and keeps what it was asked.
    struct Person(Option<bool>, Vec<String>);

    impl Asker for Person {
        fn ask(&mut self, q: &str) -> Option<bool> {
            self.1.push(q.to_string());
            self.0
        }
    }

    #[test]
    fn a_change_waits_for_the_persons_ok_and_sending_always_does() {
        let ctx = sample();
        let q4 = id_of(&ctx, "Q4 report draft");
        let asking = app(&ctx).with_switches(Switches::default());
        let mut no_thanks = Person(Some(false), Vec::new());
        let r = asking.call("mail_mark", &json!({ "ids": [q4], "read": true }), &mut no_thanks).unwrap();
        assert!(text_of(&r).contains("said no"));
        assert_eq!(no_thanks.1.len(), 1);
        assert!(no_thanks.1[0].starts_with("Let an AI assistant mark messages in Rivet Mail?"), "{}", no_thanks.1[0]);
        assert!(Cache::open_at(&ctx.root.join("rivet-example-com")).pending().is_empty());
        // Reading never asks.
        let r = asking.call("mail_unread", &json!({}), &mut no_thanks).unwrap();
        assert_eq!(r["isError"], false);
        assert_eq!(no_thanks.1.len(), 1);

        let did = ok(&ctx, "draft", json!({ "to": "sam@example.org", "subject": "Hi" }))["structuredContent"]["draft"].as_str().unwrap().to_string();
        let off = app(&ctx).with_switches(Switches { ask: false, ..Switches::default() });
        let r = off.call("mail_mark", &json!({ "ids": [q4], "read": true }), &mut rivet_tools::server::NoAsker).unwrap();
        assert_eq!(r["isError"], false, "with Ask before a change off, a change goes ahead");
        let mut yes = Person(Some(true), Vec::new());
        let args = json!({ "draft": did, "recipients": ["sam@example.org"], "subject": "Hi" });
        let r = off.call("mail_send", &args, &mut rivet_tools::server::NoAsker).unwrap();
        assert!(text_of(&r).contains("always asks the person"), "{}", text_of(&r));
        let r = off.call("mail_send", &args, &mut yes).unwrap();
        assert_eq!(r["isError"], false, "{}", text_of(&r));
        assert!(yes.1[0].contains("sam@example.org") && yes.1[0].contains("\"Hi\""), "the person sees who it goes to and its subject: {}", yes.1[0]);
        done(&ctx);
    }

    #[test]
    fn speaks_mcp_on_stdio() {
        let ctx = sample();
        let input = [
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } }),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
            json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "mail_latest", "arguments": { "limit": 1 } } }),
        ];
        let text: String = input.iter().map(|m| format!("{m}\n")).collect();
        let mut out = Vec::new();
        rivet_tools::serve(&app(&ctx).with_switches(Switches::default()), text.as_bytes(), &mut out);
        let replies: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(replies[0]["result"]["serverInfo"]["name"], "rivet-mail");
        let names: Vec<&str> = replies[1]["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["mail_latest", "mail_unread", "mail_read", "mail_search", "mail_list_accounts", "mail_list_folders", "mail_mark", "mail_archive", "mail_move", "mail_draft", "mail_send"]);
        assert_eq!(replies[2]["result"]["structuredContent"]["messages"][0]["subject"], "Standup moved to 9:30");
        for t in tools() {
            assert!(rivet_tools::valid_name(&rivet_tools::full_name("mail", t.name)));
        }
        done(&ctx);
    }
}
