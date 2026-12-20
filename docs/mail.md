# Rivet Mail

Rivet Mail is the mail client: IMAP and SMTP accounts, Google and Microsoft included, read as
conversations and kept on this computer so the window opens at once and reads offline. It's
early alpha and held back from release; build it with `cargo build -p rivet-mail`.

This page is the design: what the window looks like and why, what came from Geary and Aerion
and what didn't, how accounts, the protocols and the cache work, and what ships now and later.

## The window

Three columns, the layout most mail clients settled on and the one both Geary and Aerion use:

1. **Folders**, grouped under each account's address. The inbox first, then the special folders
   the server names (Drafts, Sent, Archive, Junk, Trash), then the rest by name. Unread counts sit
   on the right. **+ Add Account** is at the bottom.
2. **Conversations** in the open folder, newest first: who's in it (with "Me" when you replied),
   how many messages, the subject, the first words, the time, and marks for unread, starred and
   attachments.
3. **The conversation**: every message in it as a card, older ones folded to one line, the
   newest open. Replies you sent are shown in place, found in Sent, so a conversation reads the
   same from any folder. Quoted text is drawn as a quote, not as `>` lines.

The bar across the top has Write, the search field, and the actions on the open conversation:
Reply, Reply All, Forward, Mark as Read or Unread, Star, Archive and Delete, then Check for Mail
and the menu (adding and removing accounts, notifications, the style and theme). Each open
message has Reply and Reply All beside its date and the three in its … menu, which a right-click
on its header opens too, and the conversation ends with the three as buttons.

A new message is written in the third column in place of the conversation. A reply or forward is
written under the message it answers, as one more card, and opens scrolled so the end of that
message stays in view above it. Its text starts at six lines and grows with what's written to
about half the view, then scrolls; closing it goes back to where the conversation was read to.
In a narrow window a message's date and buttons move under its sender, and the folders and the
list give up width so the conversation keeps at least 360 pixels. The conversation ends in a
Reply box with Reply, Reply to All and Forward beside it; typing in the box opens a reply with
what was typed. The **Pop out** button (an icon, named in its tooltip) moves a reply or a new
message to a window of its own (Pop in brings a reply back).

### The composer

- **From** shows only when there's more than one address to send from: each account's address
  and its aliases (`alias=Name <address>` lines in the account). A reply goes from the address
  the message came to (`compose::addressed_as`). Another address in From swaps in its signature
  (`Draft::swap_signature`), leaving what's written alone.
- **To, Cc and Bcc** hold people as chips (`app/recipients.rs`). Tab, Enter, a comma or a
  semicolon makes what's typed a chip, a pasted list becomes several, leaving the field makes
  what's left a chip, and Backspace in the empty box takes the last one off. Clicking a chip
  puts it back in the box to change. A chip that isn't an address is drawn in the danger color
  and Send names it. Suggestions come from Rivet Contacts (`rivet-card`'s `suggest`, read once
  when the composer opens) and then the people mail came from or went to, newest first; the
  arrows move through them. Cc and Bcc are hidden behind their buttons on To's line until used.
- **Subject** is shown for a new message and a forward; a reply under its conversation keeps
  its `Re:` subject out of the way (the popped-out window shows it).
- **The text** is egui's text editor (cursor, selection, undo and redo, wrapping) with a
  layouter (`app/editor.rs`) that draws a little Markdown as what it means: `**bold**`,
  `*italic*` or `_italic_`, `[words](address)` and bare web addresses, `- ` and `1. ` lists, and
  `> ` quotes. On the cursor's line the marks show faintly; on other lines they fold away and list
  and quote marks become bullets and bars. The bar under the text and Ctrl+B, Ctrl+I, Ctrl+K,
  Shift+Ctrl+8, 7 and 9 apply them through `rivet_md::format`, which Notes' editor uses too.
  It's sent as HTML (`markup::to_html`) with a plain-text copy beside it (`markup::to_plain`:
  the marks gone, a link's address after its words, lists and quotes kept), as
  multipart/alternative, inside multipart/mixed with attachments. **Plain Text** in the
  composer's menu drops the marks and sends text/plain alone.
- **The signature** is the From address's, kept apart from the text and drawn under it, dimmer,
  after its `-- ` line; Signature in the menu leaves it off this message, and changing From then
  leaves it off too. Details under Signatures.
- **The quote** ("On <date>, <name> wrote:" and the quoted text, or a forward's block) is kept
  apart too, folded behind a `•••` button, and opens to read or change. It goes after the
  signature, as quoted lines in the plain copy and as `<blockquote type="cite">` in the HTML.
- **Attachments**: Attach in the bar, files dropped on the window, files pasted from a file
  manager and pictures pasted from the clipboard (attached as PNG). Each is a chip with its name,
  size and a button to remove it. When the text says "attached", "attachment" or "enclosed" (not
  in quoted lines) and nothing is attached, a line under the text says so, with Attach Files.
- **Sending**: Send (Ctrl+Enter) waits five seconds; the conversation shows "Sending to … in 3 s"
  with Undo, then a spinner until the server takes it. A failed send opens the composer again
  with the reason on one line (the server's words in its tooltip) and Try Again.

### Replying

- **Who it goes to.** Reply goes to the message's Reply-To, else its sender; a reply to a message
  you sent goes to the people it went to. Reply All puts everyone else on it in Cc, leaving out
  every address of every account and anyone named twice (`compose::reply`).
- **The subject** gets one `Re:` or `Fwd:`: a stack (`Re: RE: AW: Re[2]:`) becomes one, and the
  other kind stays (`Fwd: Re: …`).
- **Threading:** In-Reply-To names the message, References carries its References (or its
  In-Reply-To) and its id, so the reply joins the conversation in every client.
- **Signatures** (`rivet-mailbox`'s `signature`, `app/signatures.rs`) are one per address mail
  is sent from, aliases included, kept in `~/.config/rivet-mail/signatures/ADDRESS/`:
  `signature.md` holds the text with the composer's marks, and each picture is a line of its own,
  `![alt](logo.png)`, naming a file beside it. No folder for an alias means it signs as its
  account (Same as Account); an empty `signature.md` means None. Signatures kept in the accounts
  file before (`signature=`) move to these folders the first time Mail starts, and each account's
  `sign-replies=yes|no` line, which starts from the old Writing setting, says whether replies and
  forwards get it. The Signature card on an account's page in Preferences picks the address,
  None or Signature, and has the composer's editor and formatting bar (bold, italic, link, lists),
  Picture (a PNG, JPEG or GIF, made at most 600 pixels wide and kept under 256 KB, up to four),
  Import… for an HTML file, Edit HTML, and a preview drawn from what would be sent. HTML (typed
  in Edit HTML, imported, or pasted when the clipboard holds formatted text, read with `wl-paste`
  or `xclip`) goes through the same reading as mail's HTML (`html::convert`) and comes back as
  the marks: bold, italic, links, lists, line breaks, a table's rows as lines with ` · ` between
  cells, and pictures. Scripts, event attributes, styles (fonts and colors too), hidden parts,
  tracking pixels and `utm_` parameters are dropped. Pictures inside the HTML (`data:`) are kept
  as files; pictures from the internet stay as lines that are never sent until Fetch and Keep
  downloads them into the folder (Remove takes them out). A signature goes in the HTML as
  `<div class="rivet-signature">` with its pictures as `cid:` references, the pictures attached
  inline beside it (multipart/related holding multipart/alternative), and in the plain copy as
  text without pictures. A kept draft keeps the pictures with its signature.
- **The quote** (kept apart from the text, as above) is what the window shows: the message's HTML made into text when it has some,
  else its plain text, under "On <date>, <name> wrote:" in this computer's time zone. The plain
  version a mailer sends beside its HTML is a rough copy (picture and tracking addresses in
  brackets, blocks run together), so it's never quoted. From the HTML, pictures and a
  newsletter's footer (why it was sent, unsubscribe, the mailing address) are left out, and a
  link's address follows its words once, only when it's short and not a tracker's redirect
  (`compose::quote`, `html::plain_with_links`). Lines wrap at 76 characters, runs of empty
  quoted lines become one, and lines already quoted get one more `>`. The cursor starts in the empty text, and the signature
  (when replies are signed) goes between the text and the quote, after its `-- ` line.
- **A forward** has a block with From, Date, Subject, To and Cc, then the text, kept as its
  quote, and carries the attachments; pictures shown in an HTML message's text go as
  attachments, since the forwarded text is quoted as text.
- **Drafts** are kept two seconds after the last change, and when the composer closes, as the
  message they'd send (with Bcc) in the account's `.drafts` folder. At the start the newest comes
  back, under its conversation when it's a reply or forward; opening a conversation with a draft
  brings its draft back. A new message left for a conversation is kept, with **Open Draft** in the
  status bar. Discard asks first once something was written, and always for a draft brought back.
  A kept draft's plain copy holds the text with its marks, and an `X-Rivet-Parts` header says
  how long the text and the signature are and whether it's plain text, so it opens apart as it
  was written; other programs see its HTML. A draft another program left opens as one text.
- **Drafts on the server.** A kept draft goes up to the account's Drafts folder at most every 10
  seconds while it changes, and at once when the composer closes (details under The protocols).
  The Drafts folder lists drafts by who they're to and keeps them out of other folders'
  conversations; choosing one opens it in the composer, under its conversation for a reply or
  forward (or in a window, as Writing sets), else in place of one. A draft another program left
  there is taken as one written here, keeping its In-Reply-To and References.
- **Sending** waits 5 seconds with **Undo** in the status bar, then goes on a thread. When it
  went, the reply is put in Sent here at once (under a UID the index never saves; the next sync
  brings the server's copy in its place), the draft is dropped and the message replied to gets
  \Answered. A server out of reach keeps it in the Outbox, as before. Anything else opens the
  composer again with the reason in a plain sentence and the server's words under it; the draft
  stays.

Keys: Ctrl+N write, Ctrl+R reply, Ctrl+Shift+R reply all, Ctrl+Shift+F or Ctrl+L forward (each
to the newest message), E or A archive, # or Delete delete, V move to a folder, Shift+I mark as read,
Shift+U mark as unread, S star or unstar, ! junk or not junk, J and K or the arrows to move through
the list, Ctrl+Enter send, Alt+1 to Alt+9 a tab, F9 the folders, Ctrl+Shift+P Quick Actions. Each can
be changed on the Keyboard page in Preferences.

### Many conversations at once

Ctrl-click picks one more conversation (the open one is picked with it), Shift-click picks the run
from the last one picked, Ctrl+A picks the whole list, Space or X picks the one the arrows are on,
Shift+Up and Shift+Down grow the run, and Esc lets go. Hovering a row turns its picture into a box
to tick; while anything is picked every row shows its box. With more than one picked, the
conversation's place says how many ("12 conversations selected") with Archive, Delete, Move To,
Mark as Read or Unread, Star or Unstar, and Junk or Not Junk. The same actions are on the toolbar
(Move To and Junk can be added to it), on the keys above, and in a row's right-click menu, which
works on the picked conversations or, on a row not picked, on that one.

One conversation open works as before (its changes wait in `pending`). A change to many goes
straight to the server on a thread of its own (`rivet_mailbox::bulk`): the messages are grouped by
folder and changed 250 UIDs to a command, with `UID MOVE` (or `UID COPY` and `EXPUNGE` where the
server has no MOVE) and `UID STORE`. A flag change first asks the server which of the UIDs don't
have the flag that way yet (`UID SEARCH UID … UNSEEN`), so only those change and only those go
back on Undo. Google and Microsoft accounts are read over IMAP too, so they take the same path;
Gmail's Archive is a move to All Mail.

The list changes at once: moved messages are hidden (until a sync finds them gone), and flags are
set in the cache. Past 250 messages the status bar counts them ("Archiving 250 of 1,240
messages…"). **Undo** is there while it runs and for 10 seconds after: it shows everything again at
once, stops between batches, and moves each message back from where the server said it went
(UIDPLUS's `COPYUID`), or, on a server without UIDPLUS, finds it there by its Message-ID; flags go
back the other way. A sync then brings the moved-back messages under their new UIDs. Deleting from
the Trash is for good and offers no Undo. Batches that fail come back to the list and leave one
line, such as "3 messages couldn't be archived.", with **Try Again** and the server's words after
it. A batch needs the connection: offline it fails with Try Again rather than waiting in
`pending`.

### Search filters

The search bar takes filters beside plain words, every one of which must match:

| Filter | Matches |
| --- | --- |
| `word`, `"two words"` | The words anywhere: the people, the subject or the text |
| `from:sam`, `from:news@x.org` | The sender's name or address contains it |
| `to:kim` | To or Cc |
| `subject:"year end"` | Words in the subject |
| `has:attachment` | Files attached (on the server: a `multipart/mixed` message or an attachment part) |
| `is:unread`, `is:read`, `is:starred` | The message's flags |
| `before:2026-05-01`, `after:2026-05-01` | Came before that day, or on it and after |
| `older_than:30d`, `newer_than:2w` | By age: `d` days, `w` weeks, `m` months of 30 days, `y` years |
| `larger:5M`, `smaller:500K` | By size, in bytes, `K` or `M` |
| `in:inbox`, `in:archive`, `in:Receipts`, `in:anywhere` | The folder: by what it's for (`inbox`, `sent`, `drafts`, `archive`, `trash`, `junk` or `spam`) or its name |
| `is:newsletter`, `is:promotion`, `is:bulk` | Sorted as a newsletter, a promotion, or either (below) |

Keys are any case. A value with a space is quoted. Without `in:`, every folder but the Trash and
Junk is searched; `in:anywhere` takes those in too. A key Mail doesn't know, or a value it can't
read (`before:soon`), is searched for as words, and a key still being typed (`is:`) is left out
until it has its value. Typing a key's start suggests the keys (`is:` offers `is:unread`,
`is:read` and `is:starred`), and `from:` or `to:` suggests people from Rivet Contacts and those
mail came from; the arrows and Enter or a click put one in. The filters show as chips under the
list's title, each with a ✕ that takes it out of the search.

Search runs over the mail kept here (`Cache::search`, through `rivet_mailbox::filter`). With the
whole list picked (Ctrl+A), Mail asks the server for every match too (`UID SEARCH` in each folder
the filter looks in, the filter made into IMAP criteria by `Filter::criteria`), and a bar over the
list offers **Select All N Matching** when the server has more than the list shows. With it on,
an action takes in every match on the server, those never brought down included, so
`from:newsletter@x.org older_than:30d`, Ctrl+A, Select All Matching and Archive clears them from
the whole mailbox. On the server, dates are the day it got the message (`BEFORE`, `SINCE`), which
for most mail is the day it was sent.

Everything is drawn with `rivet-look`: the desktop's colors and font, Modern and Retro, light
and dark, Rivet's icons. There's no web engine.

### Newsletters and promotions

Mail sorts the inbox into conversations with people and mail sent to many, on this computer and
with no outside service (`rivet_mailbox::sort`). Each message's headers give its signs, kept in
the cache's index beside its people (an index from before signs were kept is read again from the
messages' headers once):

| Sign | Points |
| --- | --- |
| `List-Unsubscribe` with an address in angle brackets | 3 |
| `Precedence: bulk` or `junk` | 3 |
| A mailing service's own header: Mailgun (`X-Mailgun-Sid`), Amazon SES (`X-SES-Outgoing`), SendGrid (`X-SG-EID`), Mailchimp and Mandrill (`X-MC-User`), Postmark, Mailjet, Brevo, Klaviyo, HubSpot, Salesforce, Campaign Monitor, a `Feedback-ID`, or an `X-Mailer` naming one | 3 |
| `List-Id`, or `Precedence: list` | 2 |
| From an address no one reads (`noreply@`, `newsletter@`, `news@`, `digest@`…) | 1 |
| 10 or more messages from the sender kept here | 1 |
| A reply in a conversation (In-Reply-To or References) not sent through a mailing service | −3 |

A message with 3 points or more, from a sender this account has never written to (To or Cc of
its sent mail), is bulk; one from someone it has written to never is. Bulk mail is a
**promotion** when it's part of a campaign (a header with "campaign" in its name, or an address
such as `deals@`, `offers@`, `sales@`, `shop@`) or its subject sells something ("% off",
"sale", "coupon", "free shipping", "last chance"…); the rest is a **newsletter**. Two kinds,
because the signs split them well enough to help: what's read later (issues, digests, status
summaries) apart from what's selling, and a mistake between the two costs nothing, since both
are out of the inbox. A conversation is bulk only when every message in it is and none is in
Sent, so a newsletter replied to stays a conversation. A message's details show its kind and why
("List-Unsubscribe, List-Id, sent with Mailgun, never written to").

**Where it shows.** Each account chooses in Preferences, Accounts, Newsletters and promotions.
On (the default), the inbox shows people and conversations, and **Newsletters** and
**Promotions** under it in the folder list show the rest with their unread counts; nothing moves
on the server. **Move to a folder** moves them there with `UID MOVE` (the folder is made when
it isn't there; Newsletters by default) after each check for mail, as a batch of its own without
Undo, and the two views take in that folder too. Mail from a sender put in the inbox is moved
back from it. The accounts file keeps `sort=off` and `bulk-folder=NAME`.

**Choices per sender.** The kind button on a message's details opens its sender's menu: Always
in Inbox, Always in Newsletters, Always in Promotions, Let Mail Sort Them, Unsubscribe and Show
All from Sender. The choices are kept in `~/.config/rivet-mail/senders`, one line each, by
address or `@domain` (an address's own line wins over its domain's), and synced nowhere yet:

```
inbox=sam@example.org
newsletters=@weekly.example
promotions=deals@pine.example
keep=status@cloud.example
unsubscribed=old@shop.example 2026-12-09
```

Lines Mail doesn't know are kept as they are.

**Unsubscribe** asks once in a toast over the window, then unsubscribes as the newest message's
`List-Unsubscribe` offers, best first (`rivet_mailbox::unsubscribe`): when it has an HTTPS
address and `List-Unsubscribe-Post: List-Unsubscribe=One-Click` (RFC 8058), one `POST` of
`List-Unsubscribe=One-Click` through curl, with no cookies and no redirects followed; else a
message to its `mailto:` address, sent from the account (subject and body "unsubscribe" when the
address gives none); else its page opens in the browser. No link is fetched until the person
asks. The same toast then offers **Archive All** for that sender's mail. DKIM isn't checked
before the request; the request only ever reaches the address the message names.

**Senders**, under Promotions, lists everyone sending newsletters and promotions, from every
folder a search looks in, with how many messages, the newest and the room they take; the column
heads sort it. Each row has Unsubscribe, **Archive All** (their mail in the inbox and the
newsletters folder), **Delete All** (to the Trash, from every folder but Trash and Junk) and
**Keep** (moves them to the end of the list). Archive All and Delete All take what's kept here at
once and ask the server for the rest with `from:ADDRESS` (`UID SEARCH FROM`), then change it all
as one batch of many conversations, with its Undo.

`is:newsletter`, `is:promotion` and `is:bulk` match as the views sort, with the choices per
sender. On the server, which can't know whom the account writes to, they're the headers
(`OR HEADER List-Unsubscribe "" OR HEADER List-Id "" HEADER Precedence "bulk"`) and, for
promotions, the subject words.

## Taken from Geary and Aerion, and left out

Both were studied from their screenshots, docs and behavior only; no code was read or copied.

Taken from **Geary**: conversations as the unit, with your own replies pulled in from Sent; the
cards that fold older messages; one window, no separate message windows; writing inline, beside
the list; a quiet look with few controls; search over the mail kept locally.

Taken from **Aerion**: a fast, offline-first cache, so starting is reading files and the server
is caught up with behind it; signing in to Google and Microsoft in the browser rather than with
app passwords; changes applied here at once and taken to the server later; remote pictures held
back by default, with the tracking pixels counted.

## The folder list

With two or more accounts, **All Accounts** comes first: All Inboxes, Newsletters, Promotions,
Drafts, Sent and Spam, each merging that folder from every account, newest first, with a dot in
the account's color on each conversation and beside each account's name. Mail opens on All
Inboxes. What's done to a conversation there (reply, archive, move, delete, the bulk actions) is
done in its own account, and a reply is written from it. A search there looks through the
view's folders in every account; Select All Matching, which asks the server, works in one
account's folders only. Preferences, Reading, turns the section off (`combined=false`).

Each account's header folds it shut, with its unread mail beside it. Inside, the standard folders
come first: Inbox, Newsletters, Promotions, Senders, Drafts, Sent, Archive, Spam and Trash. The
folders sharing a role are one entry: the one the server marks for it (special-use, such as
Gmail's [Gmail]/Sent Mail) opens, and the others (a plain Sent label, a second Drafts) are merged
into it, their mail shown and acted on with its. Where new mail is kept for a role
(`Cache::by_role`) is that marked folder too. Gmail's All Mail, Starred and Important are left
out. The person's own folders are under **Folders**, a tree by the server's separator, in name
order, shut at the start when there are more than eight; a shut group or folder shows the unread
mail inside it. Names are shown without spaces at either end; nothing is renamed on the server.
What's folded is kept in the settings file (`sidebar_shut`, `sidebar_open`).

Left out, for now or for good:

- **A web engine.** Geary draws mail in WebKitGTK and Aerion in a webview. Rivet has no GTK and no
  web engine, so mail's HTML is made into formatted text (below). Most mail reads well this way;
  heavily designed newsletters lose their layout but keep their words, links and pictures.
- **A full rich-text editor.** The composer formats a little Markdown as it's typed (bold,
  italic, links, lists, quotes) rather than offering fonts, colors and tables.
- **Plugins inside the app.** Rivet Shell's plugin (below) is the way in from outside.

## Accounts

An account is the address you send as, the name shown with it, the IMAP and SMTP servers, and
how it signs in. The list is in `~/.config/rivet-mail/accounts` as `[id]` then `key=value`
lines, unknown keys skipped (`crates/rivet-mailbox/src/account.rs`).

Adding one starts from the address:

- **Google and Microsoft** addresses (and the ones whose servers are theirs) sign in in the
  browser, with OAuth 2.0 for desktop programs and PKCE. IMAP and SMTP then take the token with
  XOAUTH2. The sign-in is shared with Rivet Calendar through `rivet-accounts`: one sign-in per
  account, holding every scope either app asked for.
- **Any other address** asks for a password. The servers are found from the address: a list of
  common providers, then the Thunderbird project's provider database (ISPDB), then the domain's
  own autoconfig file, then a guess of `imap.` and `smtp.` the domain. Server settings opens
  them for checking or changing. The password is checked by signing in before the account is
  added, and kept in the keyring, never in a file.

### The shared crate: `rivet-accounts`

Rivet Calendar's sign-in code moved into `crates/rivet-accounts`, which both apps now use:

- `oauth`: the browser sign-in and token refresh, with a `Service` (Calendar or Mail) that
  picks the scopes.
- `signins`: sign-ins kept by provider and address in `~/.config/rivet-accounts/sign-ins`, with
  the scopes they cover and the apps using them; refresh tokens in the keyring under
  `service=rivet-accounts sign-in=ID kind=token`. When the last app lets go, it's removed.
- `http`: requests through `curl`, with every secret on its input, never on a command line.

Calendar accounts made before the move keep working unchanged: their `accounts` file is read as
before, and when there's no shared sign-in for them, their own keyring token
(`service=rivet-calendar account=ID kind=token`) is used as it always was.

The client IDs and scopes are in [calendar-accounts.md](calendar-accounts.md).

## The protocols

`crates/rivet-mailbox` is mail with no interface. Everything in it blocks; the app runs it on
threads. It's written for Rivet rather than built on an IMAP crate, to keep the dependencies to
TLS (rustls with the system's certificates) and character sets (encoding_rs).

- **IMAP** (RFC 3501) with the extensions most servers have: IDLE, MOVE, UIDPLUS, SPECIAL-USE and
  SASL-IR. Sign-in with LOGIN or XOAUTH2. Messages are fetched by UID.
- **SMTP** (RFC 5321), TLS from the start (465) or STARTTLS (587), PLAIN, LOGIN or XOAUTH2. A sent
  copy is put in Sent, except on servers that file one themselves (Gmail, Outlook). Archive
  moves to Gmail's All Mail, or to the Archive folder elsewhere (made when there's none).
- **TLS** with rustls, checking certificates against the system's authorities. A file of extra
  ones can be named in `RIVET_MAIL_CA` for a server with its own authority.
- **MIME** read and written: encoded words in headers, base64 and quoted-printable, any character
  set encoding_rs knows, attachments and inline pictures (`cid:`).

**Sync** takes changes made here up first, then brings each folder down: inbox first, then the
special folders, then the rest. The first time, a folder's newest 500 messages are fetched; after
that, everything above the last UID seen. Flags are brought up to date and messages gone from the
server are dropped. A change of UIDVALIDITY starts the folder again. Mail is checked every 10
minutes, and the inbox is watched with IDLE on servers that have it, so new mail comes in as it
arrives.

**Drafts** (`sync::put_drafts`) go to the folder the server marks \Drafts (SPECIAL-USE), else
the one named Drafts, else a Drafts folder made for them. Each version is added with APPEND
(flags \Draft and \Seen, and an `X-Rivet-Draft` header naming the draft here), then the one
before it is deleted and expunged by UID, so the folder holds one copy. Its UID comes from
UIDPLUS's APPENDUID, or else from searching the folder for its Message-ID. A file beside the
draft, `.drafts/ID.server`, says where its copy is and which version went up; a draft whose
Message-ID differs from that one has changed and goes up again. Only one upload runs at a time
in a program. A draft sent or discarded queues the deletion of its copy in `pending`, like any
other change, and a copy that goes up while its draft is being sent is deleted at once. Without a
connection nothing is lost: the draft stays here, the window tries again a minute later, and
every sync puts waiting drafts up before it brings the folders down. After a sync of the Drafts
folder, a draft here whose copy is gone and that hasn't changed since it went up was sent or
deleted elsewhere, so it's forgotten here; one changed here since goes up again instead.

**Conversations** are found from Message-ID, In-Reply-To and References: two messages are in one
conversation when a chain of those ids joins them, even through a message that isn't here.

## The cache

An account's mail is in `~/.local/share/rivet-mail/ACCOUNT`, plain files:

```text
folders                 the folders: name, role (Sent, Trash…), separator, attributes
INBOX/state             UIDVALIDITY and the next UID
INBOX/index             a line per message: UID, flags, date, people, subject, first words
INBOX/1234.eml          the message as the server sent it
INBOX/1234.txt          its text, for search
pending                 changes made here that the server hasn't had yet
outbox                  mail that couldn't be sent yet
.drafts/ID.eml          a draft being written, as the message it would send (with Bcc)
.drafts/ID.server       where its copy in the server's Drafts folder is, and which version
```

A folder's name is percent-encoded as its folder name. Opening the window reads the indexes only;
a message's file is read when it's opened. Search reads the `.txt` files of the account, on a
thread, so it covers what's kept here; Select All Matching asks the server for the rest.

Read, star, archive and delete are applied to the cache at once and added to `pending`; the
next sync takes them to the server and drops the ones it accepted. They work offline, and stay
applied here when a sync brings older flags down.

## HTML without a web engine

`crates/rivet-mailbox/src/html.rs` makes mail's HTML into formatted text the window draws with
egui: paragraphs, headings, lists, quotes and preformatted text, with bold, italic and links.
Scripts, styles and hidden parts are left out.

- **Tables.** A table of figures or labels (two rows or more, a row of two cells or more, short
  words in each cell and nothing but words) is kept as rows and columns: a receipt's items, an
  invitation's When and Where. Its columns are as wide as their words, the widest wraps when the
  table is too wide, and right-aligned cells stay on the right. Any other table only lays a page
  out, so each cell is read as its own lines, one column after the other.
- **Lines and paragraphs.** A `<br>` is a line in the same block and two are a new paragraph.
  Short lines in `div`s and cells (60 characters or fewer, as an address or a heading set in a
  cell) sit close together; longer text in a cell is a paragraph, and paragraphs, headings, lists
  and buttons get room around them, and a blank line the sender left is kept. Lines run at most 680 pixels, about 80
  characters.
- **Buttons.** A link with a filled or bordered box around it, or alone in a cell colored like
  one, is drawn as a button, side by side with the buttons next to it, with room around it.
- **Newsletter footers.** The end of a mailer's message that says why it was sent, with its
  unsubscribe link, mailing address and the row of social icons above it, is drawn smaller and
  dimmer (`html::Doc::footer`). It needs an unsubscribe link, so a personal message isn't taken
  for one.
- **Colors.** The sender's colors and backgrounds are never used. Everything is drawn in the
  reader's theme, so mail written for a white page reads in a dark one.
- **Signatures and quoted history.** A signature (after a `-- ` line, or Gmail's, Outlook's and
  Thunderbird's own marks) is drawn dimmer. The earlier messages quoted at the end of a reply
  ("On …, … wrote:" and its quote, or Outlook's From, Sent and Subject header and what follows)
  fold behind **Show Quoted Text**. A forward's message is never folded, nor are quotes answered
  in between.
- **Right to left.** A block whose first letter is Hebrew, Arabic or another right-to-left
  script is lined up on the right; egui shapes the words.

**Open in Browser** in a message's … menu writes its HTML to a file only this person can read,
in `~/.cache/rivet-mail/original` (cleared after a day), and opens it in the default browser.
The file keeps the window's rules: scripts, frames, forms, other pages' styles and tracking
pixels are taken out, links lose their `utm_` parameters, pictures attached to the message are
put inside it, and a Content-Security-Policy at its top lets the browser load pictures from the
internet only when Show Images was chosen for that message.

Pictures are kept as a list beside the text. Pictures attached to the message are shown. Remote
ones are fetched only after **Show Images**, or for people the account has sent mail to when
Reading is set that way, so a sender can't tell when the message was opened. A picture that is
itself a link stays as that link while the picture is held back (a row of icons becomes their
names set apart by dots), and long lines wrap. A held-back picture whose words say what it shows
is a quiet note of those words in its place; one with no words, or only a file name, leaves no
room at all. Tracking
pixels (pictures too small or hidden to see, or from known trackers' addresses) are dropped and
counted, and the banner says how many. Links lose their `utm_` parameters.

Plain text goes through the same form, so every message is drawn one way.

## Checking it

Unit tests cover the codecs, MIME, HTML, threading, the cache and the account files. The HTML
tests read `crates/rivet-mailbox/tests/corpus`: sample mail of each kind written for Rivet (a
newsletter, a receipt, a notification, an invitation, a reply chain quoted four deep, a
forward, pictures, long addresses, code, right-to-left text, colors made for a white page and
Gmail and Outlook replies), which the screenshot scenes show too.
`crates/rivet-mailbox/tests/drafts.rs` checks drafts in the server's Drafts folder against a
scripted IMAP server on this computer, with and without UIDPLUS and SPECIAL-USE: each save
replacing the last, sending or discarding deleting the copy, a draft written offline going up at
the next sync, drafts sent elsewhere forgotten here, and a draft from another program taken in.
`crates/rivet-mailbox/tests/live.rs` sends, reads, replies to, flags, archives and deletes mail,
and makes a Reply All the way a person does (the draft kept, sent, shown in Sent at once and then
replaced by the server's copy, threaded on both ends, and the Outbox used when the server can't
be reached), on a real server when `RIVET_MAIL_LIVE=HOST:IMAP_PORT:SMTP_PORT` names one over plain
connections. GreenMail in a container is one that takes any user and password:

```sh
podman run -d --name rivet-mail-test -p 127.0.0.1:3143:3143 -p 127.0.0.1:3025:3025 \
  -e GREENMAIL_OPTS="-Dgreenmail.setup.test.all -Dgreenmail.hostname=0.0.0.0 -Dgreenmail.auth.disabled" \
  docker.io/greenmail/standalone:2.1.2
RIVET_MAIL_LIVE=127.0.0.1:3143:3025 cargo test -p rivet-mailbox --test live
```

`RIVET_MAIL_TLS=host:port,…` checks that TLS to those servers is accepted (a greeting, no
sign-in). Screenshots of the window use sample mail (`apps/rivet-mail/README.md`).

## Programs talking to it

- `rivet-mail mailto:ADDRESS` opens the window writing to that address.
  `--install-desktop-entry` adds it to the launcher and makes it the app for `mailto:` links.
- Attachments are attached and saved through the Open and Save window (Rivet Files' portal when
  it's there), and opened with the default app for their type.
- New mail is a freedesktop notification.
- **Rivet Shell's Mail plugin** (`shell/plugins/mail` in rivetsoft/plugins, run as
  `rivet-mail shell-plugin`, `apps/rivet-mail/src/shell.rs`) reads the kept mail every 15
  seconds. The panel item shows the inboxes' unread count, and its menu lists the newest unread
  messages by sender and subject, plus Write a Message and Open Rivet Mail. In the launcher,
  Write a Message shows in an ordinary search that matches it; under `@mail` come Search Mail and the inboxes'
  newest 300 messages, labelled by subject with the sender after, so the launcher's matching
  covers both. Choosing a message runs `rivet-mail --open ACCOUNT FOLDER UID`, which opens a
  window on its conversation; Search Mail runs `rivet-mail --search WORDS`.
- The plugin also brings new mail down as often as the window would (every 10 minutes by
  default) and notifies, so the count is right with the window closed. One sync of an account
  runs at a time across programs: a sync holds the file `syncing` in the account's cache folder,
  with its process id, and a second one is told the account is busy (a file left by a process
  that's gone is taken over). The window, told so, reads what the other brought down and looks
  again half a minute later.

## Ships now, and later

Now: Google, Microsoft and password accounts with servers found from the address; folders;
conversations; reading HTML and plain text with pictures held back and trackers dropped; writing,
replying, replying to all and forwarding, with formatting sent as HTML, people as chips with
suggestions, attachments dropped or pasted, written under the conversation or in a window; drafts kept as you write, here and in the server's Drafts folder; Undo Send; archive, delete, star, read and
unread, offline included; search of the kept mail; notifications; IDLE; `mailto:` links; Rivet
Shell's Mail plugin.

Later, roughly in order:

1. Moving to any folder by dragging, and folder management.
2. Showing calendar invitations as events with Accept and Decline, through Rivet Calendar.
3. PGP, JMAP and Exchange (EWS) accounts.
4. One window: `--open` and `--search` from the plugin open a new window even when one is
   open, as Rivet FTP's plugin does.
