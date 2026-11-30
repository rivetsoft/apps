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
and the menu (adding and removing accounts, notifications, the style and theme). Writing opens in the third column in place of the
conversation, with From, To (Cc and Bcc on request), Subject, the text, Attach Files and Send.

Keys: Ctrl+N write, Ctrl+R reply, Ctrl+Shift+R reply all, Ctrl+L forward, A archive, S star,
Delete, J and K or the arrows to move through the list, Ctrl+Enter send.

Everything is drawn with `rivet-look`: the desktop's colors and font, Modern and Retro, light
and dark, Rivet's icons. There's no web engine.

## Taken from Geary and Aerion, and left out

Both were studied from their screenshots, docs and behavior only; no code was read or copied.

Taken from **Geary**: conversations as the unit, with your own replies pulled in from Sent; the
cards that fold older messages; one window, no separate message windows; writing inline, beside
the list; a quiet look with few controls; search over the mail kept locally.

Taken from **Aerion**: a fast, offline-first cache, so starting is reading files and the server
is caught up with behind it; signing in to Google and Microsoft in the browser rather than with
app passwords; changes applied here at once and taken to the server later; remote pictures held
back by default, with the tracking pixels counted.

Left out, for now or for good:

- **A web engine.** Geary draws mail in WebKitGTK and Aerion in a webview. Rivet has no GTK and no
  web engine, so mail's HTML is made into formatted text (below). Most mail reads well this way;
  heavily designed newsletters lose their layout but keep their words, links and pictures.
- **Unified inbox.** Each account's folders stand alone. A combined inbox is a later step.
- **Rich text writing.** The composer writes plain text, which every client reads.
- **Contacts.** Addresses aren't completed from an address book yet.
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
```

A folder's name is percent-encoded as its folder name. Opening the window reads the indexes only;
a message's file is read when it's opened. Search reads the `.txt` files of the account, on a
thread, so it covers what's kept here, not what's only on the server.

Read, star, archive and delete are applied to the cache at once and added to `pending`; the
next sync takes them to the server and drops the ones it accepted. They work offline, and stay
applied here when a sync brings older flags down.

## HTML without a web engine

`crates/rivet-mailbox/src/html.rs` makes mail's HTML into formatted text the window draws with
egui: paragraphs, headings, lists, quotes and preformatted text, with bold, italic and links.
Scripts, styles and hidden parts are left out. Tables are read as rows of text.

Pictures are kept as a list beside the text. Pictures attached to the message are shown. Remote
ones are fetched only after **Show Images**, or for people the account has sent mail to when
Reading is set that way, so a sender can't tell when the message was opened. A picture that is
itself a link stays as that link while the picture is held back, and long lines wrap. Tracking
pixels (pictures too small or hidden to see, or from known trackers' addresses) are dropped and
counted, and the banner says how many. Links lose their `utm_` parameters.

Plain text goes through the same form, so every message is drawn one way.

## Checking it

Unit tests cover the codecs, MIME, HTML, threading, the cache and the account files.
`crates/rivet-mailbox/tests/live.rs` sends, reads, replies to, flags, archives and deletes mail
on a real server when `RIVET_MAIL_LIVE=HOST:IMAP_PORT:SMTP_PORT` names one over plain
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
- **Rivet Shell's Mail plugin** (`apps/rivet-shell/data/plugins/mail`, run as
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
replying, replying to all and forwarding, with attachments; archive, delete, star, read and
unread, offline included; search of the kept mail; notifications; IDLE; `mailto:` links; Rivet
Shell's Mail plugin.

Later, roughly in order:

1. Drafts saved as you write, to the server's Drafts.
2. Moving to any folder by dragging, and folder management.
3. Address completion from the addresses in the kept mail.
4. A unified inbox.
5. Showing calendar invitations as events with Accept and Decline, through Rivet Calendar.
6. PGP, JMAP and Exchange (EWS) accounts.
7. One window: `--open` and `--search` from the plugin open a new window even when one is
   open, as Rivet FTP's plugin does.
