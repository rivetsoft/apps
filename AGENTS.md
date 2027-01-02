# Rivet: notes for agents

Rivet is an ecosystem of Linux desktop software in Rust and egui, with no GTK or Qt: a
compositor, a desktop shell, a set of apps, and a helper that installs and updates them. Every piece works on its own
and is released on its own, but together they behave like one system. This file is what an
agent needs before changing anything; the README is the tour for people.

## The map

One Cargo workspace. Plain `cargo build` builds Rivet Files only; use `-p NAME` for another
app, or `--workspace` for everything.

| App | Program | What it is |
| --- | --- | --- |
| `apps/rivet-files` | `rivet-files` | The file manager. The stable one, with AppImage and AUR packaging. Can be the other apps' Open and Save window. |
| `apps/rivet-shell` | `rivet-shell` | The desktop for Wayland compositors with layer-shell (Softcore, niri, Hyprland, Sway, mango): panels, dock, launcher, quick settings, notifications, lock screen, widgets, wallpaper. Alpha, released as pre-releases. |
| `apps/softcore` | `softcore` | The compositor, on Smithay: windows in columns on a strip that scrolls, workspaces, tabs, an overview, floating windows, screen sharing (PipeWire and its own portal), Xwayland, `softcore msg`, sandboxed clients (wp-security-context-v1: a new privileged global takes `sandbox::trusted` as its filter and goes in `sandbox::PRIVILEGED`, which a test holds to), freezing apps out of sight (`src/freeze.rs`), the session's windows kept in XDG state and put back after a login (`src/session.rs`, `session_restore`; the apps it starts get `RIVET_SESSION_RESTORE`, and `tests/session_restore.rs` restarts a headless Softcore to check it). It runs the session, with XDG autostart (systemd's generator through `softcore-session.target`, or Softcore itself without systemd), starts Rivet Shell (`spawn=rivet-shell`) and binds its default keys to `rivet-shell msg`, and `softcore --greeter` hosts Rivet Greeter. The login screen lists the desktop as Rivetsoft (`rivetsoft.desktop` and `rivetsoft-session` in `packaging/arch/rivet-desktop`, which rivet-tui writes, and Rivet Manager takes away with a Softcore it installed, through `rivet_install::session`): Softcore with `XDG_CURRENT_DESKTOP=Rivetsoft:softcore`, names it keeps for its children (`src/desktop.rs`); Softcore on its own is listed as Softcore only by its own install (`softcore install --system`, the `softcore-session` package). Its settings file's format is its own crate, `apps/softcore/crates/softcore-settings`. Moved here from rivetsoft/softcore with its history (December 2026). Needs the compositor's system libraries, so CI checks it in a job of its own, and type checks it for FreeBSD from Linux against FreeBSD's packages (`utilities/lib/freebsd-sysroot.sh`). On FreeBSD, screen sharing (the pipewire crate doesn't build there; `src/cast_none.rs` refuses) and freezing are Linux-only. Released as pre-releases, tags `softcore-vX.Y.Z`, archive only, with a FreeBSD archive too, which rivet-tui installs there without the login-screen entry (`rivet_install::session::supported`). |
| `apps/rivet-edit` | `rivet-edit` | The code editor. |
| `apps/rivet-terminal` | `rivet-terminal` | Tabs and split panes around `crates/rivet-term`. |
| `apps/rivet-notes` | `rivet-notes` | Markdown notes in plain folders (vaults), with frontmatter, tags and tasks. |
| `apps/rivet-ftp` | `rivet-ftp` | A two-pane file-transfer client. SFTP runs through OpenSSH's `sftp`; FTP and FTPS (explicit and implicit, rustls) are its own client in `src/ftp`, behind the same `session::Server`. |
| `apps/rivet-manager` | `rivet-manager` | Installs and updates the apps; a tray icon. Called Rivet Welcome before, and `rivet-welcome` still runs it. |
| `apps/rivet-snip` | `rivet-snip` | Clips and marks up screenshots, and records the screen. A compositor hands it the picture as a file or on standard input; `rivet-snip capture` takes one itself anywhere else. `rivet-snip record` (`src/record`) records a screen, window or region to MP4 or WebM through the ScreenCast portal and GStreamer (frames paced between two of them), wf-recorder or gpu-screen-recorder, with sound from `rivet-capture`; `record --stop` ends it. Alpha, released as pre-releases. |
| `apps/rivet-vice` | `rivet-vice` | The archive manager: opens an archive, shows what is in it, extracts all or some of it and makes new ones. Rivet Files' right-click menu opens an archive in it. Alpha, released as pre-releases. |
| `apps/rivet-cinema` | `rivet-cinema` | The video and music player: a queue of files, folders and playlists, seek previews, tracks and subtitles, resume, MPRIS. Plays through the system's libmpv, loaded at run time (`rivet-media`'s `mpv` feature), which no download carries. Alpha, released as pre-releases. |
| `apps/rivet-calendar` | `rivet-calendar` | A calendar kept in plain `.ics` folders (the vdir layout vdirsyncer and khal use): day, week, month and agenda views, an event editor, repeating events. Its shell plugin gives the panel calendar its events. Alpha, released as pre-releases. |
| `apps/rivet-color` | `rivet-color` | The color picker: picks a color from the screen with its own loupe over a held-still screen (grim and layer-shell; else niri, hyprpicker, slurp or the portal) and copies it, with its shades, harmonies and contrast, a history and palettes kept as GIMP palette files. Its shell plugin puts the last color on the panel and `@color` in the launcher. Early alpha, released as pre-releases. |
| `apps/rivet-longshot` | `rivet-longshot` | The picture viewer: opens a picture and steps through its folder in Files' order, with zoom, turning (saved losslessly where it can be), slideshows, camera details and animations. Rivet Files hands pictures to it. Early alpha, released as pre-releases. |
| `apps/rivet-reader` | `rivet-reader` | The document reader: PDFs (through PDFium, loaded at run time), comic books and pictures, continuous or a page at a time, with thumbnails, the outline, search, text selection, links, dark pages and the last page per file. Stable, released with PDFium in its archive and AppImage (`BUNDLE=pdfium`). |
| `apps/rivet-greeter` | `rivet-greeter` | The login screen for greetd: Rivet Shell's lock screen (`rivet-lockscreen`) over the wallpaper and look each person's session leaves in `/var/lib/rivet-greeter`, in cage, Sway or Softcore. `--setup` makes that folder; `sync` fills it from a desktop without Rivet Shell. Signs in through greetd, so no PAM of its own. Stable, released as full releases: the archive alone, whose `install.sh` installs it for everyone with sudo (`SYSTEM=1`), so Rivet Manager and rivet-tui don't install it. |
| `apps/rivet-mail` | `rivet-mail` | The mail client: Google, Microsoft and IMAP/SMTP accounts, conversations, a plain-file cache that reads offline, mail's HTML drawn as formatted text with remote pictures held back and trackers dropped, `mailto:` links. Design in `docs/mail.md`. Held back from release (`HOLD=1`); built from source. |
| `apps/rivet-contacts` | `rivet-contacts` | The contact manager: people in plain vCard files, one folder per address book (the vdir layout khard and vdirsyncer use), shared with Mail and Calendar through `rivet-card`. Design in `docs/contacts.md`. Held back from release (`HOLD=1`); built from source. No site page yet. |
| `apps/rivet-bookmarks` | `rivet-bookmarks` | Bookmarks in groups in a plain file, and the start page drawn from them: `rivet-bookmarks serve` is a web server on 127.0.0.1 (port 7718) in the desktop's colors, style and wallpaper, run as a systemd user service from Preferences, which also makes it Firefox's (user.js) or Chromium's (Preferences) home page. Imports browsers' bookmark files. Its shell plugin puts the groups on the panel and the links under `@bookmarks`. Held back from release (`HOLD=1`); built from source. |
| `apps/rivet-recap` | `rivet-recap` | Records meetings on this computer through PipeWire (microphone and what the computer plays, as two tracks), with notes typed as it records. Never joins a meeting. A tray app. Held back from release (`HOLD=1`); built from source. |
| `apps/riveting` | `riveting` | The window on your Rivets, like a messaging app: a chat with each Rivet, side conversations when one Rivet messages another (shown in your chat as one line that opens), rooms you make with a lead, a task board and their memories. Each Rivet's face is one of the website's drawn Rivets (`rivet-team`'s `bots`) in its own color. Rivets answer through the person's `claude`, `codex` or `grok` command (`crates/rivet-engine`), each kept apart from the person's own MCP servers, plugins, hooks and memory. Each Rivet and each room keep a memory in plain Markdown files. Its Rivets can run on a Burrow Bubble server instead (`crates/burrow-bubble-client`), with the window reading from there. Early alpha. Held back from release (`HOLD=1`); built from source. No site page yet. |
| `apps/rivet-build` | `rivet-build` | Rivet Build, the command for Rivet apps: `new`, `dev`, `check`, `shot`, `bundle`, `release` (bump, changelog, ship, live, and a dry run of them), `catalog` (the catalog of apps Manager and rivet-tui fetch) and `doctor`, from each app's `[package.metadata.rivet]` in its Cargo.toml and the workspace's `rivet.toml` (internal release targets). Every `utilities/rivet-dev` command is a `rivet-build` command too, run through those scripts for now. No window, so no interface crates. Design in `docs/cli.md`. Listed under Utilities in Manager and the TUI (`category = "utility"`, id `build`). Released as pre-releases, tags `rivet-build-vX.Y.Z`, with an AppImage; or `cargo install --path apps/rivet-build`. It was Rivet CLI (`apps/rivet-cli`, id `cli`, program `rivet`, tags `rivet-cli-vX.Y.Z`) until January 2027: `old-name` and `old-program` in its Cargo.toml keep an installed one updating (each release also makes one at the old tag, `OLD_NAME` in apps.sh), and `rivet` stays as a link that says the new name, only where the old program was (`OLD_BIN`, install-app.sh). A `~/.local/bin/rivet` left by Files' old name, or anyone else's, is never replaced or removed (`local::program_before`). |
| `apps/rivet-calc` | `rivet-calc` | A calculator: standard, scientific and programmer modes, exact decimal arithmetic (big rationals, in `src/calc`), an answer that shows while you type, and a history kept in a plain file under XDG data. `rivet-calc mcp` has a `calculate` tool. Held back from release (`HOLD=1`); built from source. No site page yet. |
| `apps/rivet-gauge` | `rivet-gauge` | The system monitor and process manager: Processes (a list or a tree to sort and search, with End, Force Quit, End Process Tree, Pause, Priority and Properties with open files and sockets), Resources (a minute of graphs for the processor and each core, memory and swap, disks, network and graphics, plus temperatures, fans and the battery), File Systems and Startup Apps (XDG autostart, turned off with `Hidden=true` in the person's copy). Its readings are `crates/rivet-meter`, which Rivet Shell's system item and widgets read too; its panel item and the System widget open it. `rivet-gauge mcp` lists processes and usage and can end a process (destroys, so it asks). Its terminal front end is `gaugectl`, on the same crate (docs/gauge.md). Early alpha. Held back from release (`HOLD=1`); built from source. No site page yet. |
| `apps/gaugectl` | `gaugectl` | Rivet Gauge for the terminal (ratatui, as rivet-tui): Processes (a list or a tree to sort and find in by typing, with End, Force Quit, End Process Tree and Pause asked about first, and Priority from a list), Resources (graphs of the processor and each core, memory and swap, disks, network and graphics, plus temperatures) and File Systems, with the mouse (pages, column headings, rows, the keys along the bottom, the wheel) and rivet-tui's colors, none when `NO_COLOR` is set. Runs on `rivet-meter` and nothing with a window, so no `rivet-look` or `rivet-kit`, and on FreeBSD it shows what the crate reads there (CI lints it for FreeBSD). `GAUGECTL_SAMPLE=1` and the other `GAUGECTL_*` variables set the scene for checks; `utilities/lib/gaugectl-screenshots.sh` draws its pictures in Rivet Terminal. Early alpha. Held back from release (`HOLD=1`); built from source. No site page yet. |
| `apps/rivet-diskjockey` | `rivet-diskjockey` | Looks after your drives, and writes images to USB sticks. Held back from release (`HOLD=1`); built from source. |
| `apps/rivet-lockbox` | `rivet-lockbox` | Rivetsoft's own keyring: a daemon that answers as the freedesktop Secret Service (`org.freedesktop.secrets`: collections, items, the plain and dh-ietf1024 sessions, prompts, aliases) with every collection encrypted on disk through `rivet-lockbox-store`, so a session needs neither GNOME Keyring nor KWallet. It takes the name only when no other keyring holds it and otherwise serves only `org.rivetsoft.Lockbox1`, its own interface (`Status`, `Lock`, `ScreenLocked`, `UnlockWithPassword` with the password through a descriptor, `RegisterPrompter`), and is the Secret portal's backend (`org.freedesktop.impl.portal.Secret` in `src/portal.rs`, `data/rivet-lockbox.portal`: each sandboxed app's own 64-byte secret, kept in the login collection, given only to xdg-desktop-portal), and imports from the keyring that answers now as its client (`src/import.rs`, `Import`, `rivet-lockbox import`). Passwords are asked for by Rivet Shell, registered as its prompter (`RegisterPrompter`, `org.rivetsoft.Lockbox1.Prompter`, the answer on a pipe), or else by a program over JSON lines (`RIVET_LOCKBOX_PROMPTER`). `login` and `rewrap` are what its PAM module (`crates/pam-rivet-lockbox`) runs as the person: the login password unlocks the login collection (made at the first login), and a login password change re-wraps it. `tests/secret_service.rs` drives it on a private bus with secret-tool and libsecret, and `tests/pam.rs` runs the PAM module in a real stack without root (`pam_start_confdir`). Installed for everyone (`system = true`): its own `install.sh`, or the pacman package arch.sh writes, with the PAM module, the user unit Softcore's session wants, the activation and portal files. It leaves `org.freedesktop.secrets` to another keyring whose files are here until they're imported (`waits_for` in `src/main.rs`). Design in `docs/keyring.md`. Early alpha, released as pre-releases, tags `rivet-lockbox-vX.Y.Z`; rivet-desktop depends on it. |
| `apps/rivet-tui` | `rivet-tui` | Rivet Manager TUI, Rivet Manager for the terminal and presented as that, not as a product of its own (its card sits right after Manager's): a full-screen list (ratatui) and commands to install, update, remove, switch channel and build apps from source, plus `rivet-tui mcp`, an MCP server over stdio for AI assistants. It also installs the desktop pieces (Softcore with its login-screen entry, Rivet Shell), which Rivet Manager leaves to it and the packages. Runs on `rivet-install`, so it shares Welcome's state and lock. No window, so no `rivet-look` or `rivet-kit`. Stable, released as full releases with an AppImage, tags `rivet-tui-vX.Y.Z`; `rivet-dev rivet-tui-e2e` runs it end to end. It was rivetctl (`apps/rivetctl`, id `rivetctl`) until January 2027: an installed one updates through the release each new one makes at `rivetctl-vX.Y.Z`, `rivetctl` stays as a link that says the new name, and pins and per-app channels written under the old ids are read as `tui` and `build` (`catalog::id_now`). |
| `apps/rivet-fetch` | `rivetfetch` | A fastfetch-style summary of the computer in the terminal, beside the mascot drawn from his pixel art. No window, so it uses `rivet-xdg` but not `rivet-look` or `rivet-kit`. Alpha, released as pre-releases. |
| [rivetsoft/burrow-bubble](https://github.com/rivetsoft/burrow-bubble) | `burrow-bubble` | The Rivet server people host themselves, as a Docker image or a plain program: pairing, settings sync, Rivets on the server, CalDAV and CardDAV, `/mcp`, its web app. In a repository of its own since December 2026 (it was `apps/burrow-bubble`, and its history went with it); its own AGENTS.md is the guide. It takes `rivet-team`, `rivet-engine`, `rivet-computer`, `rivet-integrations`, `rivet-cal`, `rivet-marks`, `rivet-merge`, `rivet-md` and `rivet-accounts` from this repository as git dependencies pinned to one commit, so a change to them reaches it when it moves the pin, and its CI checks it then. Kept here: its public words (`[copy.elsewhere.burrow-bubble]` in `rivet.toml`), its icons (`crates/burrow-bubble-client/data`), and files it copies and holds to the pin: the colors rivet-look makes for its web app (`crates/rivet-look/tests/web-look-vectors.json`), rivet-look's schemes and accents, rivet-engine's `tests/fake.py`, rivet-team's `services_sample.json` and Notes' `tests/editor-vectors.json`. Its live check of computers at Boat is `crates/rivet-computer/tests/boat-live.sh`. Held back from release; its image is `ghcr.io/rivetsoft/burrow-bubble:edge`, built there. |

| Crate | What it holds |
| --- | --- |
| `rivet-look` | The shared look: live desktop colors, fonts (with color emoji from the system's emoji font, through epaint's `color_fonts`), icon themes, Rivetsoft's own icons, code colors, the egui theme, in-app windows. For input methods (fcitx5, IBus), `ime` drops the windowing library's reports that change nothing, which otherwise made a window with a text field draw itself over and over. |
| `rivet-kit` | Checks and screenshots: drawing a window in memory for `--screenshot`, with the software renderer re-exported from `snapset` as `rivet_kit::soft`. Built optimised even in debug builds, so put pixel-heavy code here. Re-exports `rivet-mem` as `rivet_kit::mem`. |
| `snapset` | A copy of rivetsoft/snapset (private, pre-release), Rivetsoft's standalone screenshot-testing library for egui, at the commit in `crates/snapset/PINNED`: the software renderer (`soft`: egui's triangles filled on the CPU, the same bytes on any machine), scenes on a fixed clock with input, reference PNGs with `.new.png` and `.diff.png` on failure and `SNAPSET_UPDATE=1`, a throwaway XDG home (`Home`) and fonts with a fingerprint. Change it in its own repository and copy it here with `crates/snapset/sync.sh`; this copy becomes a git dependency once the repository is public. Built optimised even in debug builds. |
| `rivet-app` | The Rivetsoft app layer (docs/app-layer.md): `App::new(…).run()` is an app's whole `main` (the allocator, its words, crash reports, `--help`, `--version`, `--install-desktop-entry`, `mcp`, `shell-plugin`, its own commands, `--screenshot`, files and the session put back, then the window); `#[derive(Settings)]` keeps each setting in one place, a field with its key (`#[key]`, `#[look]`, `#[menubar]`, `#[ai]`, `#[keys]`, `#[file]`); `#[derive(Keyed)]` writes `ALL`, `name` and `parse` for an enum kept by name; `test` has `Fixture` (the app's program in a throwaway home), `shot_matches` and `TempDir`. Its derives are `rivet-app-macros`. `rivet-build new` generates against it. |
| `rivet-mem` | Memory hygiene with no interface: the allocator's setup (call `alloc::setup()` first in `main`), handing freed memory back, caches kept to a size in bytes, file bytes read once per process, and how much memory a process uses. Numbers in `docs/memory.md`. |
| `rivet-xdg` | Desktop plumbing with no interface: XDG folders, bookmarks, drives, file types, default apps, launching, the trash, secrets in the keyring, what an app had open, kept for the desktop to put back after a login (`session`: Files' tabs, Edit's folder and files), what starts at sign-in (`autostart`: XDG autostart read and written, for Shell Settings, Gauge and Softcore), and private temporary files (`private`: a fresh 0700 folder with 0600 files, taken away when dropped, for a person's data that has to be a file for a moment). |
| `rivet-capture` | Recording sound through PipeWire, with no interface: the microphone and what the computer plays, as tracks in step, by running `pw-record` and `pw-dump`. |
| `rivet-transcribe` | Turning recorded speech into text, with no interface: whisper.cpp on this computer, and any OpenAI-compatible transcription service. |
| `rivet-media` | Previews: pictures, video frames, audio, text, thumbnails, the light box; full-size pictures with their frames and camera details (`picture`), and the stage that zooms and turns them (`stage`), shared by Long Shot and the light box. With the `mpv` feature, playback through libmpv, loaded at run time, drawn into an OpenGL texture. With the `doc` feature, the first pages of PDFs and comic zips (`rivet_doc::cover`). |
| `rivet-term` | The terminal: a shell in a pseudo-terminal, drawn as an egui widget. The pseudo-terminal is this machine's, or somewhere else with its output fed in as bytes (`Session::remote`). |
| `rivet-connections` | Saved server connections, shared by Rivet FTP's window, its command line and plain `ssh`. |
| `rivet-git` | Git with no interface, by running the `git` program. |
| `rivet-cal` | Calendars with no interface: the `.ics` folders, reading and writing iCalendar without losing what isn't used, repeating events, the occurrences in a span of days, subscribed feeds, and CalDAV, Google (CalDAV with a browser sign-in), Microsoft (Graph) and Burrow Bubble (CalDAV signed in as the computer's pairing) accounts synced both ways, all through `curl`. An event changed on both sides is merged field by field (`merge`, against the last synced version kept in the folder's `.rivet-synced`), and this computer's version becomes a conflict copy, a second event, when both changed the same field. |
| `rivet-card` | Address books with no interface: contacts in plain vCard files (the vdir layout), read and written without losing unused fields, search, merging duplicates and photos. Mail and Calendar suggest addresses through it. Sync both ways with CardDAV, Google (People API) and Microsoft (Graph) (`sync`, `.rivet-carddav` and `.rivet-synced` in each folder, a change on both sides merged field by field with a conflict copy when the same field changed, as Calendar does); Google and Microsoft accounts use the shared sign-in, grown to reach contacts (`signins::grow`). |
| `rivet-archive` | Archives with no interface, by running the system's archive tools: listing, extracting all or some, compressing. Extracting is held to a size and a count of files (`Limit`, `extract_within`), which the person can go past after being asked, and can be stopped. Used by Files, Vice and rivet-doc. |
| `rivet-accounts` | Online accounts with no interface, shared by Calendar, Mail, Contacts and Riveting: the Google and Microsoft browser sign-in (`oauth`, with Rivetsoft's client IDs compiled in from `keys.env`), sign-ins one app makes and the other uses (`signins`, `~/.config/rivet-accounts/sign-ins`, tokens in the keyring), HTTP through `curl` (`http`), and the XML WebDAV answers need (`xml`, for CalDAV and CardDAV). Contacts adds its scopes to a sign-in already kept (`Service::incremental`), never a second sign-in. |
| `rivet-html` | HTML made into formatted text, with no interface and no dependencies: blocks, spans with links, tables, pictures held back and trackers dropped. Mail reads messages with it (as `rivet_mailbox::html`), Calendar an event's notes. |
| `rivet-mailbox` | Mail with no interface: IMAP, SMTP and TLS (rustls), MIME read and written, HTML made into formatted text (`html`, which is `rivet-html`), conversations, the accounts and finding a provider's servers, and the plain-file cache with its sync. |
| `rivet-lockscreen` | What Rivet Shell's lock screen and Rivet Greeter share: the screen's face and look, the Wayland program that shows it (session lock, layer or one full-screen window), and the `/var/lib/rivet-greeter` folder each session leaves its wallpaper and look in, with its trust rules; and greetd's settings read and changed by greetd's own line rules (`greetd_config`), for `rivet-greeter configure` and Shell Settings. Checking the password is left to the program (PAM, greetd). |
| `rivet-install` | Installing, updating and removing the apps from their GitHub releases, with no interface: the catalog (fetched from the rolling `catalog` release with its icons, checked against its signature and sums, kept in the cache, and its built-in copy `catalog.json` for the first run and offline; docs/catalog.md), channels (Stable, Alpha and Edge, for every app or as a per-app channel), the releases list (from the signed index on the `catalog` release, `index`; GitHub's own list page by page when that can't be used), downloads checked against their sums, the install and its rollback, and the lock that keeps two programs off one app; the system's own updates (`system`: pacman by one fixed command as root, PackageKit, pkg and Flatpak, Manager's job on Rivet Mixtape and off elsewhere until turned on; docs/system-updates.md). Rivet Manager's engine; its files are `~/.config/rivet-manager`, `~/.cache/rivet-manager` and `~/.local/share/rivet-manager`, moved from Welcome's `rivet-welcome` folders, which stay as links. |
| `rivet-team` | Riveting with no window: the Rivets, their chats, rooms and side conversations, the lead's routing and hand-offs, the board, each Rivet's and each room's memory, one engine thread per Rivet, and where all of it is kept. The Riveting window runs it, and Burrow Bubble's server will run the same code. The drawn Rivets from the website, as SVG in `bots/` with their tint (`bots`), so Riveting and Burrow Bubble's web app show the same faces. |
| `rivet-computer` | A Rivet's own computer with no interface: a container through Podman (rootless) or Docker, with its own home volume, limits, network and an optional shared folder, made from the plain Containerfile beside it or from the image with Rivetsoft's apps (`image/`: one list, `contents`, and a `version`, which make `image/Containerfile` and the virtual machines' `image/bootstrap.sh`; the list follows `rivet-desktop`, every package it depends on named once (an app built from the release `[rivet]` carries, read from its database by `image/releases.py`; a Debian package in its place; a hand-written package whose recipe runs in the build, for its default apps and wallpaper; or one a computer goes without, with why), and a test fails while they disagree, so a computer is the same Rivetsoft desktop as Arch and Mixtape; only its own programs and held apps are built from the commit; a computer whose `/etc/rivet-computer-version` differs is made again on waking, keeping its home; GitHub builds the image again when `[rivet]` has a new release (checked daily, as Mixtape does) and each week with Debian's current packages and browser, under the same version, `Provider::refresh` fetches it again, and a sleeping computer made from an older build is made again on waking too), asleep when idle; and `computer-mcp`, the tool server whose `run`, `read_file` and `write_file` tools run inside it, with the apps' own tools and, on the image with the apps, the screen tools (`screen`, `click`, `type` and the rest, through `rivet-computer-session` in the computer; `Computer::take_over` pauses them while a person has the screen, a lease of 30 seconds that its holder renews) and the browser tools (`browser_open`, `browser_read`, `browser_click` and the rest, for the image's Chromium, through the same program and paused with the screen tools). Its `send_file` tool copies a file, or a fresh picture of the screen, out through the provider into the Rivet's outbox folder on this machine (`Computer::sending_to`), which `rivet-team` empties when the Rivet's turn starts and attaches to the Rivet's line when the turn ends, so the Rivet never names the conversation. The engine stays on the desktop, so its sign-in never enters the container. Where a computer runs is a `Provider`: `Local` is those containers, on this machine or over a Podman socket; `boat::Boat` is a virtual machine at Boat (boat.dev) in the owner's own account, through its HTTP API with `curl` and the key on standard input, closed to incoming connections, with a program someone follows live (the view of a screen, `Provider::pipe`) carried over its command call both ways, written from Boat's documentation and checked against `fake_boat` only; `incus::Incus` is a container (or a virtual machine) in one restricted project of the owner's Incus, through the `incus` command and a client certificate trusted for that project only, with `user.rivet.*` tags and a network ACL that keeps it off private addresses; `fake::Fake` keeps them in memory for tests and `fake_boat::FakeBoat` stands in for Boat's API over HTTP. |
| `rivet-computer-session` | A program inside a Rivet's computer, not a library: it starts the screen (`softcore --headless` in software at 1280x800 with Rivet Shell, under its own session bus) on the first call and stops it after 5 minutes unused, sends clicks and keys through the compositor's virtual pointer and keyboard, and lists windows, focuses them, opens apps and takes pictures through Softcore's socket. `view` is the live view: a PNG of what changed (ext-image-copy-capture's damage, at most 8 a second) on standard output and a person's input on standard input, which Burrow Bubble relays, so the computer opens no port. It keeps the computer's web browser too: `browser serve` starts Chromium (Debian's package, with the policies and dock entry in `rivet-computer`'s `image/files`) the first time it's asked, as a window on the screen while that runs and with no window otherwise, and holds its DevTools pipe, so the browser opens no port; `browser VERB` is what the browser tools run. Built into the computer image from its list; computer-mcp runs it there. |
| `rivet-integrations` | What a Rivet can reach outside Riveting, with no interface: the library (`catalog`, one file), the integrations file, their keys in the keyring, an MCP server at an address through `curl`, 1Password through its `op` command (a key read from an `op://` reference, and the 1Password integration's own tools), Google Calendar read through a `rivet-accounts` sign-in (`account`), Composio's tool router on the person's own Composio key (a project API key, or a Connect key for Composio's shared server), with the rest of Composio's API the library is to be filled from: its apps, a session held to chosen apps, connect links and connected accounts (`composio`), and `integration-mcp`, the tool server a Rivet's provider starts. It fetches each key itself, asks the window before a change over a socket of the person's own, and takes keys out of results, so no provider or Rivet holds one. |
| `rivet-engine` | Talking to the `claude`, `codex`, `grok` and `opencode` commands with no interface (OpenCode reaches a model service, OpenRouter, with the person's own key): one process per Rivet that stays up between turns, replies streamed or whole, the token form's hand-off, every request to run something refused, and each engine kept apart from the person's own MCP servers, plugins, hooks and memory. |
| `pam-rivet-lockbox` | `pam_rivet_lockbox.so`, Rivet Lockbox's PAM module, with no cryptography and no D-Bus: it keeps the password from authenticate to open-session and hands it to `rivet-lockbox login` run as the person on a pipe, and on a password change runs `rivet-lockbox rewrap` with the old and new ones. Fails open (always `PAM_IGNORE`) and never logs a password. Linux-PAM only; an empty crate elsewhere. |
| `rivet-lockbox-store` | Rivet Lockbox's collection files, with no interface: one file per collection, sealed whole with XChaCha20-Poly1305 under a random data key that Argon2id from the password wraps (the settings and the lookup key in the key's associated data, settings below a minimum refused), fingerprints of the items' attributes kept outside for searching while locked, and the 0700 folder written under a lock, atomically, with one backup. The daemon, its login hand-off and its password change all go through it. Design and threat model in `docs/keyring.md`. |
| `rivet-merge` | A note changed on two devices, with no interface and no dependencies: the line merge that keeps both sides' changes unless the same lines changed (`merge3`, and `merge2` when no version both started from is known), conflict copies' names (`copy`), and how a note and its copy compare, block by block (`compare`). Burrow Bubble merges with it; Notes and the web app resolve conflict copies with it. |
| `rivet-menu` | An app's menus written once: drawn as its in-window menu bar, or recorded as a tree and served over `com.canonical.dbusmenu`, registered with `com.canonical.AppMenu.Registrar` while something owns it (Rivet Shell's App Menu item does), so the app hides its bar. A click on the panel is played back through the same `if m.item(…)` on the app's thread. Design in `docs/app-menu.md`. |
| `rivet-md` | Markdown read for showing, with no interface and no dependencies: blocks (headings, paragraphs, code, quotes, lists with todos, tables, rules) and inline parts (emphasis, code, links, `[[wiki links]]`, `#tags`, images). Rivet Notes draws notes from it, and Burrow Bubble draws the pages of notes shared by link (`src/note_links.rs`) as HTML from it. |
| `rivet-marks` | Bookmarks with no interface: Rivet Bookmarks' file format, the start page drawn from it, and syncing it field by field with Burrow Bubble. Shared by Rivet Bookmarks and Burrow Bubble, so the file the server keeps is the app's own. |
| `burrow-bubble-client` | Reaching a Burrow Bubble server from an app, with no interface: the paired server (`~/.config/burrow-bubble/connection`, the device token in the keyring), pairing with a code, requests through `curl` with the token on standard input, the event stream followed on a thread, and settings sync (`settings`: an app's portable keys, per key with the later change winning). This desktop's colors, sent as they change while paired, for the web app's Follow your desktop (`desktop`). How an app's sync is going (`status`: one struct each app's sync code fills in, its states and words). With the `ui` feature, the Burrow Bubble page an app's Preferences shows (`ui::page::Page`, the same sections in the same order in every app, and in Rivet Manager) and the cloud icon and popover for an app's status bar (`ui::sync_status`), drawn with `rivet-look`. |
| `rivet-doc` | Page-based documents with no interface: PDFs through PDFium (pdfium-render, bound at run time; `utilities/lib/pdfium.sh` fetches the pinned library), comic archives and pictures, with text, links, the outline, search and dark pages, all on one worker thread because PDFium can't be called from two at once. `cover` draws a first page in a helper process (`PROGRAM --doc-cover`), for Files. `apart` is Reader's helper (`PROGRAM --doc-worker`, `Worker::start_apart`): the same worker in a second copy of the program, held to a memory limit, with what it answers checked and a crash or a page past a minute said in words; a program that reads documents calls `rivet_doc::apart::helper()` first in `main`. A comic that unpacks past `rivet_archive::Limit::USUAL` is asked about first. |
| `rivet-tools` | App tools for AI assistants with no interface: an app declares each tool once (`Tool`: name, title, description, schema, and whether it reads, changes or destroys), and `App::serve` is its `PROGRAM mcp` (MCP over stdio, the same protocol code and errors everywhere). The person's AI Tools switches in the app's settings file (`Switches`: `ai_tools`, `ai_tools_ask`, `ai_tools_off`), asking before a change through MCP elicitation, the controller's side that lists and calls apps' tools (`client`, used by rivet-tui and computer-mcp) and the apps with tools (`known`, held to `tools = true` in their metadata). It is Rivetsoft's layer (`Rivet`, a `driftpin::Family`) over `driftpin`, which it re-exports: each app writes its own command in the registry when it starts (`announce`, `~/.local/share/rivet-tools/apps`), `PROGRAM mcp --all` serves every app's tools from it (`hub`), and `own_setup` is what the AI Tools page's Copy MCP setup copies. Design in `docs/app-tools.md`. |
| `driftpin` | A copy of rivetsoft/driftpin (private, pre-release), Rivetsoft's standalone library for giving a desktop app tools an AI assistant can use, at the commit in `crates/driftpin/PINNED`: `Tool` and `Effect`, the Model Context Protocol over stdio written from its specification, the three switches, asking before a change, the client, the registry of where each app is (the command for a package, an installer's link, an AppImage), the hub behind `mcp --all` and the setup lines. One dependency, `serde_json`. Change it in its own repository and copy it here with `crates/driftpin/sync.sh`; this copy becomes a git dependency once the repository is public. |
| `rivet-spell` | Spell checking with no interface: the system's own Hunspell dictionaries (`.aff` and `.dic`, the ones Firefox and LibreOffice use) found in `$DICPATH`, `~/.local/share/hunspell` and the system's `hunspell` and `myspell` folders (`dicts`), the system language (`LC_ALL`, `LC_MESSAGES`, `LANG`) and the closest dictionary to it, the words in text worth checking, skipping addresses, paths and words with digits or capitals inside (`words`), checking and suggestions through spellbook (`Speller`), the person's own words in Enchant's `~/.config/enchant/LANG.dic`, so GTK apps and Rivetsoft's share them (`personal`), and a checker on a thread of its own for a window (`Checker`). The app says which parts of its text aren't prose. |
| `rivet-i18n` | The words in the person's language, with no interface: each crate's and app's Fluent messages in `locales/LANG/NAME.ftl`, embedded with `catalog!` and shown with `t!` (plurals and arguments), the language picked from `LC_ALL`, `LC_MESSAGES` and `LANG` with English behind every message, the catalogs a shared crate looks an app's words up in (`register`, `find`), numbers, sizes and dates the language's way without ICU (`fmt`), and the checks each catalog's test runs (`problems`). Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese; design in `docs/i18n.md`. |
| `rivet-cursor` | The pointer's pictures with no interface: Rivetsoft's own cursor themes, one per style (Modern, Retro, Glass, Aged Beige), drawn as SVG at any size and display scale (`draw`), a plugin's theme, a folder of SVGs named by its `cursors.conf` (`folder`), and the system's Xcursor themes (`system`). Softcore's `cursor_theme=` is a `Choice`: empty follows the style. Writing a theme out as an Xcursor and hyprcursor theme for every desktop (`export`), which its own small program, `rivet-cursors`, and `softcore install` run. Design in `docs/cursors.md`. `rivet-cursors` also has releases of its own (alpha, `rivet-cursors-vX.Y.Z`, `[package.metadata.rivet]` in the crate), which Manager and rivet-tui list under Utilities. |
| `rivet-icons` | Rivet's dynamic icon theme with no interface: installed apps' own pictures framed on matching tiles (`art`, `tile`), folders, places, the trash and file types drawn here (`drawn`), all painted in `rivet-look`'s live colors and written out as an ordinary freedesktop theme of scalable SVGs, `Rivet-Dynamic` (`theme`), with the choices (shape, finish, tile color, app style, folder style) following the desktop's style until picked, in `~/.config/rivet-icons/settings`. `follow` draws it again when the colors, style, choices or apps change and makes it the desktop's icon theme while it's on. Its small program, `rivet-icons`, writes it on any desktop. Design in `docs/dynamic-icons.md`. `rivet-icons` also has releases of its own (alpha, `rivet-icons-vX.Y.Z`, `[package.metadata.rivet]` in the crate), listed under Utilities. |
| `rivet-meter` | How busy the computer is, with no interface: the processor and each core with its clock, the load, memory and swap, each disk's and network interface's traffic, file systems' space, temperatures and fans (hwmon, read every 10 seconds at most), the battery, graphics cards (amdgpu and i915 in /sys, nvidia-smi when installed), and every process with its CPU share, memory, disk traffic, threads, niceness, owner, command and app (from its control group, Flatpaks named); a `Meter` gives each `Reading` against the last, and `Watch` reads on a thread of its own at a chosen rate. Acts on processes: `send` (End, Kill, Stop, Continue), `kill_tree`, `renice` and `open_files` (files and sockets named from /proc/net). Linux reads /proc and /sys; FreeBSD gets the processor, memory, the process list and the battery (ACPI's sysctls), and CI lints that half. No UI types, so gaugectl, a ratatui front end, uses it as it is (docs/gauge.md). |
| `rivet-usage` | AI plan usage with no interface: how much of each limit is used and when it resets, for Claude, Codex, Grok, OpenRouter and DeepSeek, and Hermes Agent's last week. Logins are only read, never refreshed or written, and keys go to curl on its standard input. |
| `rivet-search` | Finding files by their names and what's in them, with no interface: an indexer that runs as a helper process (`PROGRAM index …`, `serve`) at the lowest CPU and disk priority, which waits on battery or while the computer is busy; the folders it walks less hidden ones, `.gitignore` and `.ignore` rules, the person's exclusions and the ones never indexed (`never`: keys, keyrings, browser profiles); text from plain files, PDFs (`rivet-doc`), OpenDocument and Office files (`extract`); the size-bounded index in `~/.cache/rivet-search` (`store`, text folded to lower case with its capitals kept beside it, `fold`); changes followed with inotify, or a walk every ten minutes elsewhere (`watch`); and the client that starts the helper and asks it (`Client`). No network code. Design and numbers in `docs/search.md`. |
| `rivet-ext` | Plugins for the apps, with no interface (its `ui` feature draws the Plugins page and a panel's rows with `rivet-look`): `plugin.conf` read as a manifest of what a plugin adds to each app (commands, panels, Notes templates, Edit formatters, Files actions, Softcore cursor themes), the list plugins are installed from (`store`: the marketplace index, `index.json` in rivetsoft/plugins, with each list beside it, checksums and `revoked.json`; the Plugins page's Get Plugins tab installs from it for the app it's in), the shared folders (`~/.local/share/rivet-plugins`) and the plugins an app comes with, which are on (`~/.config/rivet-plugins/settings`, one switch for every app), and the plugin's program, kept running and spoken to in JSON-RPC over stdio, or a formatter's filter, in a sandbox on Linux (`sandbox`: bubblewrap, else Landlock, else only once the person allows it) that sees its own folder and the files its calls name. Design in `docs/extensions.md`. API 2 (docs/extensions-api.md): events a plugin listens for (`listen=`), reading and changing the open document as one undo step, status bar items, diagnostics and keys for commands; API 3: completions, hovers, Notes code-block renderers, link and tag providers, `choice` and `number` settings with `settings/changed`, and a data folder and stored values per plugin, each asked within a time budget and called off with `$/cancel`; all taken by `Host::poll` and woken by `Host::set_waker`, never waited on by a frame. |
| `rivet-ext-protocol` | The plugin API as data, with only `serde_json` under it: versions (`API`, `API_MIN`, `negotiate`), capabilities, events, documents, edits made together in characters (`apply`, `shift`), status items and diagnostics. `rivet-ext` re-exports it as `protocol`; `rivet-plugin` builds on it. |
| `rivet-plugin` | Writing a plugin in Rust: the program's side of the API (a `Plugin` trait and `run`, with `Cx` to send status items and diagnostics and to read and edit the document), and examples with their plugin.conf (`examples/word-goal` for Notes, `examples/todo-highlighter` for Edit, and API 3's `emoji`, `chart` and `mentions`), which `tests/e2e.rs` runs under `rivet-ext`'s host. Not used by the apps. |

Each app has its own `README.md`, `CHANGELOG.md`, `data/` (its `.desktop` file, its Retro icon `PROGRAM.svg` and Modern icon `PROGRAM-modern.svg`, picked by `rivet_look::app_icon`) and a
`[package.metadata.rivet]` table in its Cargo.toml that says what it is (`docs/cli.md`).
Longer write-ups are in `docs/`. Rivet Shell's plugin API is in `apps/rivet-shell/PLUGINS.md`; the apps' plugins, which share its `plugin.conf`, are in `docs/extensions.md`.

## What the apps share, and how

Sharing happens in three ways. Know which one you are touching, because each has a different
blast radius: a crate change rebuilds every app that uses it, a file format change affects
programs already running, and a program-to-program change needs both ends updated.

### 1. Code, through the crates

No app depends on another app; they only depend on crates. Burrow Bubble, in rivetsoft/burrow-bubble, uses them as git dependencies pinned to a commit of this repository, and is listed below with the apps. Who uses what:

| Crate | Used by |
| --- | --- |
| `rivet-app` | Calc, Vice and Long Shot (`main` and settings), the settings of Color, Snip, Reader, Gauge, Disk Jockey, Cinema, Contacts, Calendar and FTP, and every app `rivet-build new` makes; the rest move to it in batches (plans: Buckingbar §9) |
| `rivet-look`, `rivet-kit`, `rivet-xdg` | every app (Fetch and rivet-tui: `rivet-xdg` only; gaugectl: none of them directly; Burrow Bubble: none), and Softcore |
| `rivet-mem` | through `rivet-kit`, `rivet-look` and `rivet-media`; Fetch directly. `alloc::setup()`: Shell, Files, Terminal, Long Shot, Reader, Cinema, Greeter |
| `rivet-media` | Files, FTP, Shell, Long Shot, Cinema (with `mpv`) |
| `rivet-term` | Terminal, Edit (its terminal panel), Riveting (a terminal in a server Rivet's computer, fed bytes from Burrow Bubble through `Session::remote`) |
| `rivet-connections` | FTP |
| `rivet-git` | Edit (and meant for a Git app of its own) |
| `rivet-cal` | Calendar, Burrow Bubble (its XML and the phone's agenda) |
| `rivet-card` | Contacts; Mail and Calendar call `suggest` for addresses |
| `rivet-accounts` | Calendar (through `rivet-cal`), Mail, Contacts (through `rivet-card`), Riveting (Google Calendar for Rivets, also through `rivet-integrations`) |
| `rivet-mailbox` | Mail |
| `rivet-html` | Mail (through `rivet-mailbox`), Calendar (event notes) |
| `rivet-lockscreen` | Shell (its lock screen), Greeter |
| `rivet-doc` | Reader; Files (PDF and comic thumbnails and previews, through `rivet-media`'s `doc` feature, drawn in a process of their own) |
| `rivet-install` | Manager, rivet-tui |
| `rivet-team` | Riveting, Burrow Bubble; Notes takes only its `memory` module (no `team` feature) |
| `rivet-computer` | `rivet-team`, Riveting (its Computer section and `riveting computer-mcp`), Burrow Bubble (`src/computers.rs`: computers for Rivets on the server, through a rootless Podman socket, in the owner's Incus joined once with `BURROW_BUBBLE_INCUS_TOKEN`, or at Boat with the owner's key, sealed under `BURROW_BUBBLE_SECRET_KEY`; off unless the owner sets one up) |
| `rivet-computer-session` | no app: it's in the computer image, and `rivet-computer`'s computer-mcp runs it inside the computer |
| `rivet-engine` | `rivet-team`, Burrow Bubble |
| `rivet-integrations` | Riveting (its Integrations view and `riveting integration-mcp`), Burrow Bubble (`burrow-bubble integration-mcp`, with keys sealed on the server) |
| `burrow-bubble-client` | Riveting, Calendar (through `rivet-cal`), Bookmarks, Notes, Edit and Terminal (settings sync); all but Terminal show its sync status icon, and Terminal shows its status on its Preferences page |
| `rivet-marks` | Bookmarks, Burrow Bubble |
| `rivet-merge` | Notes, Burrow Bubble |
| `rivet-menu` | Files, Edit, Notes, Terminal, FTP (their menus); Shell (shortcut text) |
| `rivet-md` | Notes (its reading view and Peek), Burrow Bubble (the pages of notes shared by link) |
| `rivet-spell` | Notes (its editor; meant for Mail's compose window and Edit's comments and Markdown next) |
| `rivet-cursor` | Softcore (the pointer, and its themes installed by `softcore install`), Shell (the Cursor card on Appearance); its `rivet-cursors` program |
| `rivet-icons` | Shell (the Dynamic icons card on Appearance, and drawing the theme again as the colors change); its `rivet-icons` program |
| `rivet-meter` | Gauge; gaugectl; Shell (the system item, the System widget and the HUD: processor, memory and the battery when UPower isn't there) |
| `rivet-usage` | Shell (its AI item; meant for Riveting next) |
| `rivet-search` | Shell (files in the launcher; its `index` helper) |
| `rivet-i18n` | `rivet-look` (and through it `rivet-menu`'s standard actions), `rivet-ext` (the Plugins page and plugin errors), Files, Manager; an app is converted when its metadata says `i18n = true` (docs/i18n.md) |
| `rivet-ext` | Notes (panels in Peek, commands, templates; API 2's events, edits, keys and status items), Edit (formatters, Format on Save, commands; API 2's events, edits, keys, status items and diagnostics), Files (right-click actions), Shell (installing from its list, `store`), `rivet-install` (Manager's Plugins view and `rivet-tui plugin`, through its `plugins`) (docs/extensions.md) |
| `rivet-tools` | Notes, Files, Calendar, Edit, Bookmarks, Mail, Calc, Color, Long Shot, Vice, Reader, Terminal, FTP, Cinema, Snip, Shell (their `mcp` and AI Tools page), rivet-tui (the controller), `rivet-look` (`prefs::tools`), `rivet-install` (rivet-tui's own tools), `rivet-computer` (computer-mcp) |
| `rivet-capture` | Recap |
| `rivet-transcribe` | Recap |

What "the same in every app" means in practice is a module of `rivet-look`:

- `live`: what every app does to look like the others: the desktop's font, the theme from a
  light or dark choice and an accent, and the desktop's colors followed live.
- `theme`, `palette`, `fonts`, `icons`: the egui theme, corner radii, status colors, the icon
  theme and Rivet's own icons (`IconSet`: Rivet's set is every app's default for files, folders and
  places). An app never picks a color or radius of its own.
- `quick`: the quick panel (Ctrl+P: Quick Open, Quick Actions) and its fuzzy matching. Rivet
  Shell's launcher ranks with the same `fuzzy_score`.
- `windows`: windows inside the app (Preferences, About): title bar, drag, resize; `show_bare`
  for a window with no title bar that names itself in its body.
- `prefs`: Preferences' layout, like Rivet Shell's Settings: the sidebar of pages the window's
  full height (search from seven pages, small group headings), each page's title and one-line
  subtitle at its top, the cards, the Keyboard page's rows. Every app with Preferences draws it
  with `prefs::show`; Rivet Manager's Settings view uses `prefs::layout` inside its window.
- `widgets`, `tabdrag`: small drawn controls, and dragging tabs to reorder them.
- `keys`: keyboard shortcuts written once. An app declares its actions (`Action`, beside its
  menu code; the shared ones are in `rivet_menu::standard`), keeps them in a `Keymap` with the
  person's `keys.ID=` lines from its settings file, runs what `Keymap::take` returns, shows
  rows with `Menus::action` and draws the Keyboard page with `keys::page`, where any key can be
  changed. The matcher is the same everywhere: exact modifiers, the letter typed before the
  key's place, digits by place. The standard keymap and each app's exceptions are in
  docs/keyboard.md, and `rivet-build check` fails an app that drifts from them.
- `reading`: text an app lays out itself (Mail's messages) drawn so it can be selected across blocks, a word or line with a double- or triple-click, all of it with Ctrl+A, and copied in reading order; links in it still open on a click.
- `people`: a field of people as chips, with suggestions while typing: Mail's To, Cc and Bcc and Calendar's Invite. The app says how typed text becomes people and where suggestions come from.
- `panes`: split panes: how a tab's panes are arranged, moving between them, and the focused one's edge. Terminal's panes and Mail's splits.
- `schemes`: color schemes for code and terminals. Edit, Terminal and the Shell's palette
  picker all read the one list, which is how Terminal has Edit's themes.
- `highlight`: the light code coloring Files' Peek and other previews use.
- `ink`: the Retro look, as on the website: outlined stickers and tags with hard shadows,
  and tilted text. Every corner comes from one radius.
- `glass`: the Glass look, Modern with see-through surfaces, and its adjustments (the look
  file's `glass=` line). An app's window is see-through through `rivet_kit::glass`
  (`see_through`, `clear`). Text on glass always reads at 4.5 to 1. Design in docs/glass.md.
- `beige`: the Aged Beige look, an homage to late-1990s desktops: its colors (`colors`, `of`), the
  bevels (`Bevel`, `stroke`, `paint`, `paint_filled`), title bars (`paint_title`,
  `paint_title_button`), the dotted focus rectangle and the scroll bars. A frame asks for a bevel
  with `beige::stroke` and the `Bevels` plugin draws it. Design in docs/aged-beige.md.

Before writing something an app needs, look for it here. Before adding to one app something a
second app will want (a control, a dialog, a file-type rule, a way to launch things), put it in
the crate. A piece that is still written as part of one app's window needs lifting out first;
`docs/shared-crates.md` describes that work and what is still to move.

**A new app** starts from `rivet-build new NAME --line "…"` (Rivet Build, `docs/cli.md`), never
from a copy of another app, and follows `.claude/skills/rivet-app/SKILL.md`. `rivet-build check APP` lists what
drifts from the crates (its own colors, radii, fonts, Preferences or menus) and from Rivet's words;
CI fails a new app on any finding. `rivet-build shot APP OUT.png` draws it, and `rivet-build release` releases it.
`utilities/rivet-dev` is the old name: its commands still work, and `rivet-build` runs them.
`docs/new-app.md` has the details, and `docs/components.md` shows every shared part with the call that
draws it.

### 2. Files on disk

- **The desktop's colors.** GTK color files (`@define-color name value;`), the kind matugen
  and other theme generators write. `rivet-look::palette` reads `~/.config/rivet/colors.css`
  first (a file just for Rivet, which matugen fills from the template
  `~/.config/matugen/templates/rivet-colors.css`), then the desktop's `gtk-4.0` and `gtk-3.0`
  color files. Every app checks them every two seconds, so a new wallpaper recolors running
  apps with no restart, under Rivet Shell or any other desktop. Rivet Shell is one producer:
  it runs matugen on the wallpaper chosen. Changing a color name means changing the reader
  and the template together. Qt apps get the same palette through qt6ct and qt5ct
  (`rivet-look::qt`; `docs/qt-apps.md` covers it and what Ladybird follows).
- **Each app's own settings.** `key=value` lines, hand-editable, unknown keys skipped so a
  newer file still loads: `~/.config/rivet-files/settings` for Rivet Files (`~/.config/rivet/settings`
  before its program was renamed; it copies that on its first start), `~/.config/riveting/settings` for Riveting, `~/.config/rivet-NAME/settings` for the rest. An app may read another's file only
  through code that owns the format: the Notes plugin reads Notes' settings because it is
  Notes.
- **Calendars.** `~/.local/share/rivet-calendar`, a folder per calendar with an `.ics` file per
  event and its name and color in `displayname` and `color`, owned by `rivet-cal`. It's the
  layout vdirsyncer and khal use, so either can share the folders. A subscription's folder has
  `.rivet-feed`, a server calendar's (CalDAV, Google, Microsoft) `.rivet-caldav` (where it is on
  the server, and each file's state at the last sync) and `.rivet-synced` (each file as it was
  then, which a change on both sides is merged against); accounts are in
  `~/.config/rivet-calendar/accounts`, their passwords and sign-in tokens in the keyring. Rivet's
  own OAuth client IDs are compiled in from `RIVET_GOOGLE_CLIENT_ID`,
  `RIVET_GOOGLE_CLIENT_SECRET` and `RIVET_MICROSOFT_CLIENT_ID`, or from `keys.env` at the top
  of the workspace, which must never be committed (`docs/calendar-accounts.md`). The shell never reads any of it: Rivet Calendar's plugin sends the panel
  calendar its events.
- **Contacts.** `~/.local/share/rivet-contacts`, a folder per address book with a `.vcf` file per
  contact and its name and color in `displayname` and `color`, owned by `rivet-card`. It's the
  layout khard and vdirsyncer use, so either can share the folders. A folder on a server has
  `.rivet-carddav` and `.rivet-synced`, as calendars do; accounts are in `~/.config/rivet-contacts/accounts`, the same shape as Calendar's; the design is
  `docs/contacts.md`. The shell never reads the folder: Mail and Calendar call the crate.
- **Bookmarks.** `~/.local/share/rivet-bookmarks/bookmarks`, `[Group]` lines and a `link=` block per link,
  owned by Rivet Bookmarks. Its start page server and shell plugin read the same file, so a change
  in the window shows on the page and the panel within two seconds.
- **Saved connections.** `~/.config/rivet-ftp/connections.conf`, owned by `rivet-connections`,
  read by Rivet FTP's window and command line, and written out as an ssh config so plain
  `ssh`, `scp`, `rsync` and `git` reach them by name. Passwords are never in it.
- **The desktop's own files**, through `rivet-xdg`: bookmarks (`gtk-3.0/bookmarks`), default
  apps (`mimeapps.list`), user folders, `.desktop` entries. Rivet reads and writes the standard
  ones, so other desktops' apps see the same bookmarks and defaults.

### 3. Programs talking to each other

- **The file picker.** Rivet Files can be the Open and Save window for every app on the
  desktop, as an xdg-desktop-portal backend (`apps/rivet-files/src/portal.rs`, `picker.rs`).
  Other Rivet apps ask the portal, not Rivet Files; Rivet Shell's folder and picture choosers
  do the same (`src/portal.rs`).
- **Shell plugins.** An app joins the shell through a plugin: a folder with a `plugin.conf`
  whose program is the app itself (`rivet-notes shell-plugin`, `rivet-ftp shell-plugin`, `rivet-edit shell-plugin`, `rivet-calendar shell-plugin`, `rivet-color shell-plugin`, `rivet-mail shell-plugin`, `rivet-bookmarks shell-plugin`, `rivet-contacts shell-plugin`), kept
  running and speaking JSON lines. The shell shows what it says (a panel item, a menu, launcher
  entries under `@notes`, `@ftp`, `@edit` or `@contacts`) and tells it what was chosen; the app then opens its own
  window (`rivet-notes FOLDER --note PATH`, `rivet-ftp open NAME`). Read PLUGINS.md before
  adding a capability, and add it to the API for every plugin rather than special-casing one
  app.
  Plugins from other people are listed in `shell/registry.json` in rivetsoft/plugins, which
  the shell (`src/plugin_store.rs`) and the website both read; a listing is added by pull
  request there, and its check (`scripts/check-shell.mjs`) follows `plugin_store.rs`, so change
  them together. `plugins/registry.json` here is the frozen copy Rivet Shell 0.6.0 and earlier read.
- **Messages to the shell.** `rivet-shell msg COMMAND` talks to the running shell over a
  socket (`launcher`, `lock`, `volume up`, `reload`…). Compositor key bindings use it, and so
  do plugins (`"run"`). The Settings window is a separate process (`rivet-shell settings`) that
  saves on every change and tells the shell.
- **Standard desktop services.** Notifications, the tray, media players and the lock screen
  use the freedesktop D-Bus interfaces, so Rivet Manager's tray icon shows in any tray and any
  app's notifications show in Rivet Shell. Never invent a private channel where a standard one
  exists.
- **The dock** starts out with Files, Terminal, Edit and Notes pinned by their desktop ids,
  which is the only place the shell names the apps.
- **Softcore and the rest.** Softcore is the compositor the Rivet desktop runs on, and it and
  the other pieces meet only through programs and files, never code:
  - **Rivet Shell** runs on it as layer-shell surfaces, like any other shell. It knows Softcore
    by name (`apps/rivet-shell/src/comp.rs`) and asks `softcore msg` for workspaces, windows
    and displays, as it asks `niri msg`. Its Settings window's Softcore page draws its controls
    from `softcore settings describe` and changes a line with `softcore settings set`
    (`src/softcore.rs`), so Softcore owns its settings file and its format.
  - **The lock screen** (`rivet-lockscreen`, Rivet Shell's) locks through the
    ext-session-lock protocol Softcore serves. **Rivet Greeter** runs under
    `softcore --greeter rivet-greeter`, Softcore's session for a login screen: one program, no
    portal or session around it, gone once someone signs in.
  - **The look.** Softcore reads the desktop's colors and the Modern or Retro style through
    `rivet-look` (`palette`, `style`, `ink`), so its borders follow the wallpaper as the apps do,
    and in Retro they take the apps' ink outline and hard shadow. It paints its own panels with
    `rivet-kit`'s software renderer, and tells the apps it starts about Rivet's Qt colors
    (`rivet-look::qt`).
  - **Installing.** rivet-tui installs it from its release (`Kind::Compositor` in
    `crates/rivet-install`) and puts it on the login screen. Rivet Manager offers only the apps:
    it lists Softcore and Rivet Shell only when it installed them itself, to update or remove
    (`listed` in `apps/rivet-manager/src/main.rs`).
  Softcore runs other panels and shells, and Rivet Shell runs on niri, Hyprland or Sway.

Every piece must still work alone: an app with no shell, the shell with none of the apps.
When one is missing, the feature that needs it is left out quietly.

## Building and checking

```sh
cargo build -p rivet-shell          # one app
cargo test -p rivet-shell           # its tests
cargo clippy --workspace --all-targets -- -D warnings   # what CI runs: warnings fail it
rivet-build help                          # new, check, shot, release, and the rest (docs/cli.md)
```

CI builds, tests and lints the whole workspace with `--locked`, so commit `Cargo.lock` with any
dependency change. Softcore (`softcore` and `softcore-settings`) is the exception: it links the
compositor's system libraries (libseat, libinput, libgbm, libdrm, EGL, PipeWire, libdisplay-info,
and clang for bindgen), so the workspace job leaves it out with `--exclude`, and the Softcore job
builds, tests and lints it whenever `apps/softcore`, a crate it uses, `Cargo.toml` or
`Cargo.lock` changes (`app_paths` in `utilities/lib/apps.sh`). Without those libraries, add
`--exclude softcore --exclude softcore-settings` to `--workspace` commands. Smithay is a git
dependency pinned to a commit.

`cargo clippy` and `cargo check` do not rebuild the binary. Run `cargo build` before taking a
screenshot, or the picture shows the old code.

### Screenshots are the main way to see a change

Every app draws itself in memory and saves a PNG, without a display:

```sh
target/debug/rivet-shell --screenshot out.png             # the desktop
target/debug/rivet-shell settings --screenshot out.png    # the Settings window
target/debug/rivet-notes --screenshot out.png             # a sample vault
```

Environment variables set the scene: which popup is open, which page, a theme, a query. In
Rivet Shell they are `RIVET_SHELL_*` (`POPUP`, `PAGE`, `THEME`, `QUERY`, `GROUPS`, `PLUGIN`…),
read in `src/shot.rs` and `src/settings_app.rs`; the other apps have their own (`RIVET_NOTES_*`
and so on). When a feature can't be reached by an existing hook, add one beside the others
with a comment saying what it does.

Screenshot runs use sample data and never save settings. That makes them safe, and it also
means a screenshot proves how something draws, not that it works in a live session. Say which
of the two you checked.

## Conventions

**Code**
- Rust 2024, formatted with `cargo fmt` (long lines, from `rustfmt.toml`); CI checks it.
- Comments say what a thing is for or why it is so, in plain sentences, as the surrounding
  code does. No comments that restate the line.
- No new toolkit dependencies (GTK, Qt). Prefer a small amount of code over a large crate; a
  new dependency should earn its place, and goes in the crate that needs it.
- Work that takes time (reading folders, decoding pictures, running programs) happens on a
  thread and reports back; a frame never waits on it.
- A feature is general, not for one person or one machine: no hard-coded paths, compositors
  or hardware.

**Words in the interface**
- Plain, calm and direct. Say what a thing does, lead with the outcome, include the
  consequence. "No connections yet: add one in Rivet FTP", not "No items found".
- Sentence case for labels, title case for buttons and menu items as the apps already do; no
  exclamation marks, no "simply" or "just".
- One name per thing across the apps: vault (Notes), todo (Notes: a Markdown checkbox item), connection (FTP), panel, item, group,
  plugin, command (a launcher `@word`).
- Load the `rivet-copy` skill (`.claude/skills/rivet-copy/`) before writing or changing any of
  these words. A description is one sentence; a longer explanation goes in
  `docs/guide-backlog.md`, which the user docs will be written from.

**Changelogs**
- For anything a person would notice, add a fragment: a new file
  `apps/<app>/changes/<short-name>.md` holding one or more bullets, written for that person: what
  they can now do, not what the code does. Never edit `CHANGELOG.md` directly, so two pull
  requests never touch the same file. Pick a name no other change uses, such as the branch's.
- `utilities/rivet-dev changes APP` prints what the next release will say: the bullets already
  under `## Unreleased` in `CHANGELOG.md`, then the fragments, oldest commit first.
- Releasing (`utilities/rivet-dev bump`) writes those into the version's section and deletes the
  fragments in the same commit. Do not bump versions or tag by hand.

**Commits**
- One subject line: `App Name: what changed`, in plain words (`Rivet Shell: notifications get
  their own panel`). A short body when the why isn't obvious.
- Commit only the files of the change at hand. More than one session often works in this tree
  at once, on different apps: leave files you did not change out of the commit, and stage a
  shared file (such as `Cargo.lock`) only for your own lines.
- Do not push, tag or publish unless asked.

## Rivet Shell in particular

- `src/wl.rs` is the Wayland side: surfaces, the event loop, settings reloads, and `act()`,
  where every `Act` from the interface is carried out.
- `src/ui.rs` holds the model the drawing code reads, the `Act` and `PopupKind` enums, and
  `popup()`, which places and draws each popup. A new popup is a `PopupKind` variant, its
  drawing function, and its size in `popup()`.
- `src/bar.rs` draws a panel and its items; `src/panels.rs` is their configuration (zones,
  groups); `src/launcher.rs` the launcher; `src/quick.rs` quick settings.
- `src/config.rs` is the settings file: a field, its default, a line in the parser and a line
  in `text()`. The round-trip test there should cover a new field.
- `src/settings_app/` is the Settings window, one file per page. A new page also goes in
  `nav.rs` and `search.rs`.
- `src/plugins.rs` runs plugins and hooks. Only Disk Space comes with the shell (`data/plugins/disk`);
  the other official plugins are in rivetsoft/plugins (`shell/plugins/`), installed from the list.
- The shell must keep working without optional programs (matugen, playerctl, a compositor it
  doesn't know): detect what is there and leave the rest out, without errors on screen.
