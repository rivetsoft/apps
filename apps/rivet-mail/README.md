# Rivet Mail

<!-- copy:lead -->
**Your unread mail, now available offline.** Google, Microsoft and IMAP accounts as conversations, kept on this computer so they read with no connection. Pictures from the internet wait until you ask, trackers are dropped, and newsletters get a view of their own.
<!-- /copy:lead -->

**Early alpha**, held back from release: build it from source. Not there yet: accepting
invitations and PGP. [docs/mail.md](../../docs/mail.md) is the design and the plan.

![Rivet Mail with a conversation open](../../docs/screenshots/rivet-mail-wide.png)

- **Accounts.** Google and Microsoft sign in through the browser, with Quick Sign-In or your own
  Google or Microsoft app, and Gmail also takes an app password. An account is added once for
  every Rivetsoft app ([docs/accounts.md](../../docs/accounts.md)), so one used in Calendar too has
  one sign-in. Any other address signs
  in with a password, kept in the keyring, and its servers are found from the address (common
  providers, then the Thunderbird provider database, then the domain's own settings). Server
  settings shows them to check or change.
- **Conversations.** Messages are grouped by the replies they answer, and your own replies from
  Sent are shown in place. Older messages fold to one line.
- **Offline first.** Mail is kept in `~/.local/share/rivet-mail` as plain files. Read, star,
  archive and delete apply at once, and go to the server at the next sync, offline included.
  Mail that can't be sent waits and goes with the next sync.
- **New mail** comes in as it arrives on servers that can say so, and every 10 minutes
  otherwise, with a notification.
- **Private by default.** Pictures from the internet stay hidden until you choose Show Images.
  Preferences, Reading, can show them for people you've written to instead. Tracking pixels are
  removed, and links lose their `utm_` tracking parameters.
- **Writing.** Write, reply, reply to all and forward, with attachments, from any of your
  accounts. Email links open here once Rivet Mail is the app for them.
- **Search** covers the mail kept on this computer, with filters such as `from:`, `is:unread`, `older_than:30d` and `in:`; Select All Matching reaches the matches only on the server.
- **Tabs and Split.** Double-click a conversation to open it in a tab of its own. Pick two to four with Ctrl-click or Shift-click, right-click and choose Split to read them side by side, each with its own reply box; drag the gap between them to resize.
- **Many conversations at once:** pick them with Ctrl-click, Shift-click or Ctrl+A, then archive, delete, move, mark, star or junk them together, with one Undo.
- **Newsletters and promotions** leave the inbox for views of their own, sorted on this computer from their headers and whether you've ever written to the sender. Unsubscribe in one click, and clean up a sender's mail at once from Senders.
- **On Rivet Shell's panel.** Turn on the Mail plugin in Rivet Shell's Settings, Plugins: the
  unread count on the panel and the newest unread messages in its menu; in the launcher, Write a
  Message, and under `@mail` your messages by subject and sender, each opening its conversation
  here. The plugin brings new mail down while the window is closed too.
- **Keys.** Ctrl+N write, Ctrl+R reply, Ctrl+Shift+R reply all, Ctrl+L forward, A archive,
  S star, Delete, J and K or the arrows to move, Ctrl+Enter send.

```sh
cargo run -p rivet-mail                     # the window
rivet-mail mailto:sam@example.org           # write to someone
rivet-mail account                          # the accounts
rivet-mail sync                             # bring every account's new mail down now
rivet-mail mcp                              # tools for AI assistants, no window
rivet-mail --search lunch                   # the window, searching
rivet-mail --open ACCOUNT INBOX 42          # the window on one message's conversation
utilities/rivet-dev install mail            # into ~/.local/bin and the app launcher, and the app for email links
```

`rivet-mail mcp` is a tool server for AI assistants (MCP, over standard input and output): the
latest and unread mail, a message or conversation as text, search, the accounts and folders,
marking, archiving and moving, drafts, and sending a draft, which always asks you first. It reads
the mail kept on this computer, so it works with Mail closed. `rivet-tui mcp` offers the same tools
with the other apps'. The tools and their rules are in `docs/app-tools.md`; Preferences, AI Tools
turns them on and off.

Checks: `rivet-mail --screenshot out.png` draws sample mail for an account called Rivet, never
your own. `RIVET_MAIL_SCENE` picks what it shows: `compose` (a reply under its conversation),
`compose-window`, `reply-all`, `forward`, `draft-restored`, `send-failed`, `newsletter`, `attachment`,
`search`, `tabs`, `split`, `split-menu`, `setup`, `setup-password`, `setup-google`, `empty`, or for many conversations at once
`bulk`, `bulk-filter`, `bulk-suggest`, `bulk-people`, `bulk-matching`, `bulk-progress`, `bulk-undo`
and `bulk-failed`, or for newsletters `sorted`, `newsletters`, `promotions`, `senders`, `sender-menu`,
`unsubscribe` and `unsubscribed`. `RIVET_MAIL_THEME=light` draws
it light, and `RIVET_STYLE=retro` in the Retro style. `sample-NAME` opens one of the rendering
samples in `crates/rivet-mailbox/tests/corpus` (`sample-newsletter`, `sample-receipt`,
`sample-reply-chain`…), and `RIVET_MAIL_SHOW=pictures,quoted` shows their pictures (from the
samples, nothing is fetched) and their quoted history. `RIVET_MAIL_REPLIES=window` opens replies
and forwards in a window of their own, as the setting in Preferences, Writing does.

`crates/rivet-mailbox` has a test that sends and reads mail on a real server, run when
`RIVET_MAIL_LIVE=HOST:IMAP_PORT:SMTP_PORT` names one that takes any user and password (GreenMail):

```sh
podman run -d --name rivet-mail-test -p 127.0.0.1:3143:3143 -p 127.0.0.1:3025:3025 \
  -e GREENMAIL_OPTS="-Dgreenmail.setup.test.all -Dgreenmail.hostname=0.0.0.0 -Dgreenmail.auth.disabled" \
  docker.io/greenmail/standalone:2.1.2
RIVET_MAIL_LIVE=127.0.0.1:3143:3025 cargo test -p rivet-mailbox --test live
```

Release builds are given Rivetsoft's client IDs as `RIVET_GOOGLE_CLIENT_ID`,
`RIVET_GOOGLE_CLIENT_SECRET` and `RIVET_MICROSOFT_CLIENT_ID` when they're compiled (or from
`keys.env`, never committed); a build without them asks for your own
([docs/calendar-accounts.md](../../docs/calendar-accounts.md)).
