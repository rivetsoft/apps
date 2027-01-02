# App tools: one way for every Rivet app to offer tools to AI assistants

Any AI assistant connected to `rivet-tui mcp` can use the Rivet apps the way a person does. It can find a note, list today's events, move a file, and, once Mail has tools, check mail and read the latest message. Every app declares its tools the same way, serves them the same way, and shows the same AI Tools page in Preferences, where the person decides what assistants may use.

This is the standard. Code lives in `crates/rivet-tools`, the page is `rivet_look::prefs::tools`, and rivet-tui is the controller.

## How it fits together

```mermaid
flowchart LR
    subgraph AI["An AI program"]
        CC["Claude Code, Codex, any MCP client"]
    end
    subgraph Desktop["This computer"]
        CTL["rivet-tui mcp<br/>(controller)"]
        N["rivet-notes mcp"]
        F["rivet-files mcp"]
        C["rivet-calendar mcp"]
        E["rivet-edit mcp"]
        B["rivet-bookmarks mcp"]
        M["rivet-mail mcp"]
        S[("each app's settings file<br/>ai_tools, ai_tools_ask, ai_tools_off")]
        P["Preferences → AI Tools<br/>(rivet_look::prefs::tools)"]
    end
    subgraph Rivet["A Rivet's computer (container)"]
        CM["computer-mcp"]
        N2["rivet-notes mcp …"]
    end
    CC -- "MCP over stdio" --> CTL
    CC -. "or one app directly" .-> N
    CTL -- "rivet_tools::client<br/>(one run per list or call)" --> N & F & C & E & B & M
    CM -- "rivet_tools::client<br/>(through the provider)" --> N2
    P --> S
    N & F & C & E & B & M -. "read on every call" .-> S
    CTL -. "read on every call" .-> S
```

## Phase 1: what was there, and what changed

### The audit (December 2026)

| | Notes, Files, Calendar, Edit, Bookmarks | rivet-tui | computer-mcp | Burrow Bubble `/mcp` |
| --- | --- | --- | --- | --- |
| Protocol code | The same `handle`/`serve_on` copied into each app, with the same versions list and error codes | Another copy, formatted differently | Its own loop: bad lines skipped, not answered | Its own, over HTTP with OAuth |
| Tool names | Short (`search`, `move`, `save`) | Short (`list_apps`) | Prefixed the apps' names itself (`notes_search`) | Its own (Notes first) |
| Read or change | Annotations written by hand on each tool | By hand | None on its own tools | Rights per agent |
| Confirming a change | None | A `confirm: true` argument, with a dry run first | A per-Rivet block list | Rights ticked per agent |
| Errors | `isError` results with one sentence, `-32602` for an unknown tool | Same | Same shape | Same shape |
| Window or files | Files only, no window (Files' `open_with` launches an app) | Installs | Runs app servers inside the container | Server-side files |

What was written more than once: the JSON-RPC loop, `initialize`, the versions list, `answer`/`refused`, and, in computer-mcp, the code that runs an app's server and parses its answers, which rivet-tui now needs too.

### The crate: `rivet-tools`

`rivet-tools` has no interface and depends only on `rivet-xdg`, `serde_json` and Driftpin, the general library it is Rivetsoft's layer over (see The library: Driftpin, below). It holds:

- **`Tool`**: one declaration per tool, with the tool's own name, a title, a description (its first sentence is what Preferences shows), the JSON schema of its arguments, and its `Effect`. It also carries `idempotent()` and `open_world()` where they apply. The MCP annotations (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`) are worked out from these, so no app writes them by hand.
- **`Effect`**:
  - `Reads` changes nothing.
  - `Changes` makes or changes something that can be changed back (a new event, a moved file).
  - `Destroys` loses or sends something that can't be taken back (replacing a file's text, trashing, sending mail).
- **`App`**: an app's tools plus the function that runs them. `App::serve()` is the whole of `PROGRAM mcp`.
- **`server`**: the Model Context Protocol on standard input and output, one JSON-RPC message per line.
  - It answers `initialize` (versions 2025-11-25, 2025-06-18, 2025-03-26 and 2024-11-05, newest when the client's is unknown), `ping`, `tools/list` and `tools/call`.
  - Errors: `-32700` for a line that isn't JSON, `-32600` for one that isn't a request, `-32601` for an unknown method, and `-32602` for an unknown tool.
  - A tool that runs but can't do what was asked answers with `isError: true` and one sentence saying what happened and what to do.
  - Nothing else goes to standard output.
- **`Switches`**: the person's AI Tools switches (below).
- **`client`**: the controller's side, lifted out of computer-mcp.
  - It runs an app's tool server with the handshake and one message, finds the answer in what the server printed, and names the tools for their app.
  - Where the server runs is a `Runner`: `client::Local` runs it on this computer, and computer-mcp runs it through its provider.
- **`known::APPS`**: the apps that have tools. A test holds this list to the `tools = true` marks in the apps' Cargo.toml files.

### Naming

A tool's full name is `app_verb_object`: the app's id, then the tool's own name (`notes_search`, `files_list`, `calendar_add_event`, `edit_save`). The app's own server lists its tools under these full names. A controller passes them through unchanged and only adds the prefix for an older app that still gives short names. A call by the short name still works, so older controllers keep working.

The names Rivets saw through computer-mcp were already full names, so nothing changed for them. The visible change is for anyone who pointed an AI program straight at `rivet-notes mcp` (or another app). Each app's changelog lists the renames.

rivet-tui's own tools are the controller's, so they have no prefix (`list_apps`, `install_app`). Rivet Manager serves the same ones as an app does, named `manager_list_apps`, `manager_install_app` and so on.

### Reads, changes and the person's OK

| Effect | Ask first on (default) | Ask first off |
| --- | --- | --- |
| Reads | Runs | Runs |
| Reads something private | Asks first | Runs |
| Changes | Asks first | Runs |
| Destroys | Always asks | Always asks |

**Reads something private** (`Tool::reads_private`) is for a tool that changes nothing but can show a password or a key: a terminal's output, the clipboard, notifications, what is in a window. AI programs are still told it is read-only (`readOnlyHint`), and `driftpin/private` in its `_meta` tells a controller built on Driftpin to ask. One built before the kind existed doesn't ask, and gets the app's refusal with none of the text.

Asking goes through the AI program, with MCP's **elicitation** (`elicitation/create`), when the program declared it can ask in `initialize` (`capabilities.elicitation`). The question names the app, the change and its arguments, such as "Let an AI assistant write a note in Rivet Notes?". Accept runs the tool. Decline or cancel leaves things unchanged, and the assistant is told the person said no.

A program that can't ask gets a refusal saying so. For a change or a private read, the person can turn off Ask first. For a tool that destroys something, they make the change in the app itself.

**Controllers ask once.** rivet-tui does the asking itself, with its own client, before it runs the app's server. It then runs the server with `RIVET_TOOLS_ASKED=1`, so the app doesn't ask a second time.

A Rivet's computer is the Rivet's own container, and the person decides which tools that Rivet may use in Riveting. computer-mcp therefore runs the apps' tools there with `RIVET_TOOLS_ASKED=1`, as Rivets always have. The one exception to keep in mind is the computer's shared folder; see phase 2.

Elicitation is the standard way for a tool server to ask the person through the program the person is using. rivet-integrations' ask before a change, where Riveting's window asks over a socket, is the right shape for Riveting's own Rivets. Phase 2 connects the two (see Riveting below).

rivet-tui's own tools that change the computer (install, update, pin, remove, and the plugin tools) keep their `confirm: true` dry-run first. `confirm` is the assistant's own word, though, and an assistant can be talked into giving it by a page or a file it read. So a call with `confirm: true` also asks the person through elicitation when the assistant's program supports it, under the same switches as an app's tools: a change asks while Ask first is on in Rivet Manager's AI Tools, and a tool that destroys (remove_app, remove_plugin) always asks. With a program that can't ask, `confirm: true` alone goes ahead, as it always has.

### The AI Tools page

`rivet_look::prefs::tools(ui, app, id, &tools, &mut switches)` draws the whole page from the declarations, so an app writes no interface of its own:

- **Access**: Let AI tools use *App* (the main switch), and Ask first.
- **Tools**: one row per tool, showing its title, the first sentence of its description, a tag (Reads, Asks first or Changes, Always asks), and its own switch. A tool that destroys something can still be turned off, but it can never skip the ask.

The page sits before Keyboard in Notes, Files, Calendar, Edit, Bookmarks and Mail. Rivet Manager's Settings shows it for its own tools, which are rivet-tui's too: both are declared and run in `rivet_install::tools`. Manager's take no `confirm`, because its server asks the person as every app's does. One switch turns a tool off in both, kept in Manager's settings under the name rivet-tui lists (`remove_app`).

The switches live in the app's own settings file through `rivet_xdg::settings`:

| Key | Meaning | Default |
| --- | --- | --- |
| `ai_tools` | AI tools may use the app | `true` |
| `ai_tools_ask` | A change waits for the person's OK | `true` |
| `ai_tools_off` | Tools turned off, by full name, comma-separated | empty |

These keys are portable: settings sync carries them in the apps that sync settings (Notes and Edit). Every reader checks them on every call: the app's own server, rivet-tui's controller, and so computer-mcp through the app's server. A switched-off tool isn't listed, and a call to it is refused with a sentence naming where to turn it on.

computer-mcp's per-Rivet block list (`rivet_computer::Settings::blocked`) uses the same full names (`notes_write_note`). It is a second, narrower layer: what one Rivet may use, on top of what the app allows anyone.

### `[package.metadata.rivet]` `tools`

`tools = true` marks an app with `PROGRAM mcp`. `rivet-build` reads it (`Meta::tools`), and `known::APPS` is held to it by a test. rivet-tui and computer-mcp use `known::APPS`, so they know which apps to ask without running every program.

### check-app

The `tools` rule:

- An app whose `main.rs` dispatches `mcp` must depend on `rivet-tools` and must not write the MCP handshake itself.
- An app marked `tools = true` must have an `mcp` command.

### The `rivet-build new` template

A new app comes with `src/mcp.rs`, holding one sample tool (`about`, which reads). It also gets the `mcp` command, `tools = true`, a line in `known::APPS`, and the AI Tools page. Replace the sample with the app's real tools.

### Running-window actions and file-level tools

Every tool so far works on files, with no window. That is the default. A tool should work with the app closed, because an assistant runs when the person isn't looking.

A tool that only makes sense with the window open, such as opening this file in the open window or showing an event, reaches the running window through `rivet_xdg::instance`. That is the same socket a second launch uses, and since apps#413 it carries replies (`instance::ask`). When no window is running, such a tool opens the app (as Files' `open_with` does) or says so plainly.

Window actions are marked `open_world()`, because they reach beyond the app's files. They declare their effect like any other tool.

docs/app-actions.md proposed a D-Bus interface for the same layer. Building on the instance socket instead reuses what every app already has, and keeps MCP as the one channel for AI.

### rivet-tui as the controller

`rivet-tui mcp` lists its own tools and then every installed app's tools: each app in `known::APPS` whose program is on the PATH (but Rivet Manager, whose tools are rivet-tui's own), listed through the app's own server and filtered by its switches.

A call to an app's tool goes through the same steps every time:

1. Check the app's switches.
2. Ask the person through the AI program if the tool's effect needs it.
3. Run `PROGRAM mcp` for that one call, with `RIVET_TOOLS_ASKED=1` when the person said yes.

computer-mcp does the same with `rivet_tools::client`, inside the Rivet's computer.

Add rivet-tui to an AI program:

```sh
claude mcp add rivet -- rivet-tui mcp        # Claude Code
codex mcp add rivet -- rivet-tui mcp         # Codex
```

or in `~/.codex/config.toml`:

```toml
[mcp_servers.rivet]
command = "rivet-tui"
args = ["mcp"]
```

One app on its own works too (`claude mcp add notes -- rivet-notes mcp`), with the same names and the same switches.

### The library: Driftpin

The general part of `rivet-tools` is a library of its own, **Driftpin** ([rivetsoft/driftpin](https://github.com/rivetsoft/driftpin), pre-release), taken as a git dependency pinned to one commit in the workspace's Cargo.toml: change it there, then move the pin. It holds `Tool`, `Effect`, the server, `Switches`, the client, and the registry, hub and setup lines below, with one dependency (`serde_json`). Any desktop app can use it.

`rivet-tools` is Rivetsoft's layer over it and re-exports it, so an app's code reads as it did. The layer is one `Family` (`rivet_tools::Rivet`): the switches in each app's own settings file (`rivet_xdg::settings`), the registry's folder name, `known::APPS`, and `RIVET_TOOLS_ASKED`, which is still honored and still set beside Driftpin's own `DRIFTPIN_ASKED`, so an app from before the split and a controller from after it understand each other.

### Where each app is: the registry

An AI app's settings need a command that runs, and that depends on how the app got here. So each app writes down its own command when its window starts (`rivet_tools::announce`; `rivet-app` does it for the apps it starts) and on every `PROGRAM mcp`: one file per app, `~/.local/share/rivet-tools/apps/ID.json`, with the command, the version and the tools it declares.

| Installed as | The command written down |
| --- | --- |
| A distribution's package, Rivet Mixtape | `/usr/bin/rivet-notes` |
| Rivet Manager or rivet-tui, built from source or not | `~/.local/bin/rivet-notes`, the place on the PATH, which stays when an update swaps what it points at |
| An AppImage | The AppImage file (`$APPIMAGE`), when the program really is inside it (`$APPDIR`): an app that an AppImage started inherits the variable without being in it |
| A build in a cargo `target` folder | Not written |

An entry whose command is gone (a deleted AppImage, a removed app) isn't offered, and the next app to start removes it. Nothing is written in a screenshot run.

### One line for every app: `PROGRAM mcp --all`

Any app with tools is also the hub: `rivet-notes mcp --all` serves its own tools and those of each other Rivetsoft app that has them, from the registry and from `known::APPS` on the PATH (a package nobody has opened yet). There is no hub program to install and nothing that has to be running, and it needs neither Rivet Manager nor rivet-tui, which a desktop installed from packages may not have.

Each app stays in charge of its own tools. The hub runs `COMMAND mcp` for each list and each call, so the app's own server applies its switches. When a call needs the person's OK, the app's refusal carries the question (`_meta`, `driftpin/ask`); the hub asks it through the AI app (elicitation) and on a yes runs the call again with the OK in hand. An AI app that can't ask gets the app's refusal as it is.

An installed version from before an app had tools is on the PATH too, and some of those (Reader 0.3.2, Long Shot 0.4.2, Vice 0.5.2) take `mcp` for a file and open a window. So `client::list` runs each app with no display (`WAYLAND_DISPLAY`, `WAYLAND_SOCKET` and `DISPLAY` empty): an app with tools lists them as ever, and an old one ends at once. The hub calls only an app that has listed its tools. An app's `mcp` must therefore list its tools without a display; a call gets the person's own.

rivet-tui's controller does the same job with its own tools on top, and can read the same registry as a client. Nothing depends on it.

### Copy MCP setup

The AI Tools page ends with Connect an AI app: Copy MCP setup, with This App and Rivetsoft's Apps. Each copies an `mcpServers` entry with the command for this copy of the app (`rivet_tools::own_setup`), such as:

```json
{
  "mcpServers": {
    "rivetsoft": {
      "command": "/home/me/Apps/Rivet-Notes-x86_64.AppImage",
      "args": ["mcp", "--all"]
    }
  }
}
```

### Burrow Bubble's `/mcp`

It speaks MCP over HTTP, with its own OAuth sign-in and rights per agent, so it doesn't share the stdio server. Sharing `rivet_tools`' message handling with it is a follow-up. That needs a public `server::handle` that answers one message (with `server::NoAsker`), plus a `Provider` built for each request from the agent's rights.

## Phase 2: tools for the apps that have none

Mail's tools are built. The rest are proposals. Names follow `app_verb_object`, and each tool's effect is in brackets.

### Mail (built, December 2026)

Any agent connected to rivet-tui can check mail and read the latest message. The code is `apps/rivet-mail/src/mcp.rs`.

The tools work on Mail's plain-file cache (`rivet_mailbox::cache`), so they work with Mail closed and offline. Read tools return text only: HTML is made into text as Mail shows it (`html::to_plain`), with no pictures from the internet and no tracking pixels. Reading a message doesn't mark it read.

| Tool | Effect | What it does |
| --- | --- | --- |
| `mail_latest` | reads | The newest messages in the inboxes of every account, or one (`account`), or in another folder (`folder`), with `limit` (10, at most 100). |
| `mail_unread` | reads | The same for unread messages only, with how many there are. |
| `mail_read` | reads | One message as text: From, To, Cc, Date, Subject, its attachments' names and its text. With `conversation: true`, every message of its conversation in the account, oldest first, joined by Message-ID as the window joins them. |
| `mail_search` | reads | The search bar's query language (`rivet_mailbox::filter`): words, `from:`, `to:`, `subject:`, `has:attachment`, `is:unread`, `is:starred`, `is:newsletter`, `after:`, `before:`, `newer_than:`, `older_than:`, `in:`. The Trash and Junk only with `in:`. |
| `mail_list_accounts` | reads | Each account's id, address, name, aliases, unread mail in its inbox and which one new mail is from. |
| `mail_list_folders` | reads | Each account's folders as the sidebar shows them (`app::folders::side`, from apps#418): one entry for each of Inbox, Drafts, Sent, Archive, Junk and Trash, naming every folder merged into it, then the person's own folders as paths. |
| `mail_mark` | changes, idempotent | Read or unread, starred or not. |
| `mail_archive` | changes, idempotent | To the account's archive (`sync::archive_dest`: Archive, or Gmail's All Mail). |
| `mail_move` | changes, idempotent | To a folder by its role (`inbox`, `junk`, `trash`…) or its name. |
| `mail_draft` | changes | A new message or a reply, kept as Mail's composer keeps a draft, in the account named, else the account of the message replied to, else the one new mail is from. A reply is addressed, titled, quoted and signed as the window does it. |
| `mail_send` | destroys, always asks | Sends a draft from `mail_draft`. |

A message's id is `ACCOUNT:FOLDER:UID` (an account's id has no colon; a folder's name may). A draft's is `draft:ACCOUNT:ID`.

**Changes.** A change is made in the kept mail and added to the account's `pending` list, the same as a change made in the window, and the next sync takes it to the server. Drafts go up to the server's Drafts folder at the next sync too. When Mail is open, the tool sends the window a message through `rivet_xdg::instance` (the field `tools-changed`, with the account's id). The window reads that account again and takes the change and any new draft up at once, without coming to the front.

**Sending.** `mail_send` takes the draft's id and also its recipients and subject, which must match the draft. The person's OK is asked with a tool's arguments, by the app or by a controller that can't see the draft, so this is how the question shows who the message goes to and what it's called. The message is sent over SMTP from the tool's own process (`sync::send`). When the server can't be reached, it waits in the Outbox for the next sync, as the window's sends do. Once it's sent or waiting, the draft goes, and the message it answers is marked answered.

Not built yet: trashing (`mail_trash_message`, destroys, always asks), and attachments on drafts.

### Contacts

`contacts_search` [reads], `contacts_read_contact` [reads], `contacts_add_contact` [changes], `contacts_change_contact` [changes], `contacts_delete_contact` [destroys]. These are vCard files through `rivet-card`, the same files Mail and Calendar take addresses from.

### Riveting

`riveting_list_rivets` [reads], `riveting_read_chat` [reads], `riveting_send_message` [destroys: it starts a Rivet's turn, which spends], `riveting_list_board` [reads], `riveting_add_task` [changes].

**Two ways for a Rivet to reach mail, calendars and contacts, both kept.** On a desktop, Riveting can give its Rivets the Rivet apps' tools through rivet-tui: mail, calendar and contacts from Rivet Mail, Calendar and Contacts, with the person's switches and asks from those apps, and no Gmail or Google keys of Riveting's own. That route is an option beside Riveting's direct integrations (Gmail, Google Calendar and Composio), not in place of them: the person picks either, or both, for each Rivet. The direct integrations keep working everywhere they work today, on a desktop and on Burrow Bubble, where a Rivet can't reach the desktop's apps. Both avenues stay open. Wiring rivet-tui into Riveting comes in phase 2, along with routing a Rivet computer's changes to the shared folder through Riveting's ask before a change.

### Terminal (built, January 2027)

`terminal_list_sessions` [reads], `terminal_read_output` [reads something private, asks first]: what a terminal shows, with its scrollback, up to 2,000 lines. `terminal_run_command` [destroys, always asks, window]: types a command into a new tab of the person's shell, where they see it, and answers with the new terminal's number as soon as it's started. These are window actions: `rivet-terminal mcp` asks the running Rivet Terminal over its instance socket (`ask=sessions`, `ask=output`, `ask=run`), and the window answers in its next frame. With no Rivet Terminal open the reads say so; `run_command` opens one.

### Reader (built, January 2027)

`reader_read_document` [reads]: pages, title, author and outline. `reader_read_pages` [reads]: a page range as text, through `rivet-doc`, up to 50 pages a call. `reader_search_document` [reads]. `reader_list_recent` [reads]: the documents opened lately and the page each was left at. `reader_open_document` [changes, window]: opens a document at a page. Text and search are a PDF's, and need PDFium as the window does.

### Color (built, January 2027)

`color_convert`, `color_check_contrast`, `color_list_shades`, `color_list_harmony`, `color_list_history`, `color_list_palettes` [reads]. `color_add_to_palette` [changes]. `color_pick_color` [changes, window]: lets the person pick a color from the screen.

### Long Shot (built, January 2027)

`longshot_list_pictures` [reads]: a folder's pictures in the order the window steps through them. `longshot_read_details` [reads]: size and camera details. `longshot_turn_picture` [changes]: turns or flips a picture and saves it. `longshot_open_picture` [changes, window].

### Vice (built, January 2027)

`vice_list_archive` [reads]. `vice_extract` [changes]: all or some of an archive, never over a file that is there, held to the usual size and count. `vice_compress` [changes]: a new archive beside the files.

### An app's check of its tools

`rivet_tools::check` is for each app's `tests/tools.rs`: `Home` is a throwaway home (its XDG folders and runtime folder too, so no tool reaches an app the person has running) in which the built program's tools are listed and called as a controller does, and `talk` is a conversation with `PROGRAM mcp` as an AI app has it, asks included.

### FTP (built, January 2027)

`ftp_list_connections`, `ftp_list_folder` [reads]. `ftp_download` [changes]. `ftp_upload` [destroys, always asks: others may see a file the moment it's on the server]. `ftp_open_connection` [changes, window]. Only saved connections, by name, logged in to as the window does, with passwords from the keyring and never in an argument or an answer. Nothing is written over on either side, and a call is stopped after 100 seconds.

### Cinema (built, January 2027)

`cinema_now_playing`, `cinema_list_queue` [reads]. `cinema_play_files`, `cinema_control_playback` [changes, window]. Through the running window's D-Bus service: MPRIS, and `org.rivetsoft.Cinema` for the queue.

### Snip (built, January 2027)

`snip_list_captures` [reads]: the saved screenshots and recordings, newest first. `snip_take_screenshot` [changes, window]: the whole screen, saved with the other screenshots and answered as a file, with `open` to mark it up. `snip_open_picture` [changes, window]. `snip_start_recording`, `snip_stop_recording` [changes, window]: the recording is `rivet-snip record`'s own, so its stop control shows while it runs. The microphone and the computer's sound are recorded only when asked for, and the question the person gets says so.

### Shell (built, January 2027)

`shell_status` [reads]: volume, brightness, what is playing, network, battery, and whether Do Not Disturb, night light and keep awake are on. `shell_list_notifications` [reads something private, asks first]: the panel's list, from `ask notifications`. `shell_set_volume`, `shell_set_brightness`, `shell_control_media`, `shell_turn`, `shell_set_wallpaper`, `shell_lock_screen` [changes, window]. They reach the running shell over the socket `rivet-shell msg` uses: `ask status` is answered with its state as JSON, a change is the message a key sends, and the tool answers once the change shows in that state. The switches are on the AI Tools page in Settings, in the shell's own settings file, and a profile never carries them.

Left out on purpose: the clipboard history, unlocking, and log out, restart and shut down.
