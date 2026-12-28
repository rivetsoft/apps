# rivetctl

<!-- copy:lead -->
**Easy app management… without the app.** Install, update, remove and build Rivetsoft's apps in a full-screen list, or one command at a time for scripts. An AI assistant can do the same through rivetctl mcp, and nothing changes until it confirms.
<!-- /copy:lead -->

Rivet Manager for the terminal. **Stable** ([every version](https://rivetsoft.org/releases/?app=rivetctl)).

Run it on its own for a full-screen list of every app by category, with what's installed and
what each channel offers. Give it a command and it does that one thing, for scripts. And
`rivetctl mcp` lets an AI assistant do the same, asking first before anything changes.

![rivetctl's list of Rivetsoft's apps in Rivet Terminal](../../docs/screenshots/rivetctl-wide.png)

It runs on the same engine as Rivet Manager (`crates/rivet-install`): the same releases, the
same channels, the same installs in `~/.local/bin` and the same lock, so the two never disagree
and never install one app at the same time.

## Installing it

Rivet Manager installs it (System, rivetctl), and so does `rivetctl install rivetctl` once you
have one. Or download it from its [latest release](https://github.com/rivetsoft/apps/releases):
the AppImage runs as it is, and the archive's `install.sh` puts `rivetctl` in `~/.local/bin`.
From source: `cargo build --release -p rivetctl`.

## Using it

```sh
rivetctl                                     # the full-screen list
rivetctl list                                # every app, installed and offered
rivetctl install notes edit                  # install, or update
rivetctl install notes --channel edge        # from the edge channel, from now on
rivetctl update                              # every update (also: update --all, update notes)
rivetctl remove notes                        # its settings and notes stay
rivetctl channel                             # the channel every app follows, and the apps with a per-app channel
rivetctl channel notes alpha                 # stable, alpha, edge, or default to follow Rivet Manager
rivetctl build fetch@main                    # from source at a branch, tag or commit
rivetctl doctor                              # what the installed apps do without, and how to install it
rivetctl catalog refresh                     # fetch the list of apps now (rivetctl catalog: where it came from)
rivetctl system-update                       # on Rivet Mixtape: the system's own updates (--check only lists them)
```

`--json` prints JSON instead, for `list`, `install`, `update`, `remove`, `channel` and
`doctor`. `--held` includes the apps held back from release; without it they're never shown.

## Doctor

`rivetctl doctor` is Rivet Manager's Doctor page for the terminal. For each installed app it
lists the optional programs and libraries the app uses and what each adds, marked `here`,
`missing` or `problem`. Under each missing one is the command that installs it on this system,
read from `/etc/os-release` (dnf, rpm-ostree, apt, pacman or zypper), and at the end one
command for all of them. Where a piece isn't packaged for the system, it says so instead of a
command. It checks PATH, Softcore's place on the login screen, Rivet Files as the file picker
and the tray too. It runs nothing that needs a password. The exit status is 1 only for a problem
(something set up that isn't working); missing pieces are normal.

```text
Rivet Snip
  missing  grim: Taking the screenshot itself on Sway, Hyprland, niri and Softcore
           sudo dnf install grim
  here     wl-clipboard: A copied picture stays on the clipboard after the window closes
```

`rivetctl doctor --json` gives the same report as JSON (each item's `level`, `packages` and
`command`), and the MCP server's `doctor` tool returns it to AI assistants.

In the list: Up and Down pick an app, Enter installs it or its update, U installs every update,
c chooses its channel, r removes it, R looks for new releases, h shows the held apps, ? lists the
keys and q quits.

## Channels

- **Stable**: full releases, and the alpha of an app with no full release yet.
- **Alpha**: every release, alphas included.
- **Edge**: a build of each app's newest code, made every night. It can break.

Every app follows the channel chosen in Rivet Manager's settings (stable when there's none). One
app can have a per-app channel: `rivetctl channel notes edge`. Rivet Manager reads that too, so it
doesn't move Rivet Notes back to stable.

## Softcore

`rivetctl install softcore` installs Softcore, the compositor, from its releases, then puts it
on the login screen. That step needs root, so rivetctl says why and sudo
asks for your password (the full-screen list and `rivetctl mcp` use the desktop's password
window instead). It writes the same two files Rivet Manager does, and installing again tries
again if the password wasn't given. `rivetctl remove softcore` takes them away.
`rivetctl build softcore` builds it from source like the apps, then does the same login screen
step.

## Building from source

`rivetctl build APP[@REF]` keeps a copy of the source in `~/.cache/rivet-manager/source`, shared
with Rivet Manager, checks out the branch, tag or commit (`main` when there's none), and runs
that commit's own installer, the one `utilities/rivet-dev install` runs. For Rivet Reader on
Linux, the installer also fetches PDFium. It needs git and Rust's cargo. An app set to build
from source in Rivet Manager is built by `rivetctl install` and `rivetctl update` too, from the
release's tag.

In the full-screen list, b (or Build from Source in the m menu) does the same for the selected
app from `main`, or for every app marked with Space, one after another. Esc stops it and puts
back what was installed. Each app's last build log is kept in `~/.cache/rivet-manager/logs`.

## For AI assistants

`rivetctl mcp` speaks the Model Context Protocol over standard input and output. Add it to an
AI program as a local server:

```sh
claude mcp add rivet -- rivetctl mcp        # Claude Code
codex mcp add rivet -- rivetctl mcp         # Codex
```

Its own tools are `list_apps`, `app_status`, `install_app`, `update_apps`, `pin_app`,
`remove_app` and `doctor`. Installing, updating, pinning and removing change nothing until
they're called with `confirm` set to true; without it they say what they would do.

It also offers the tools of every Rivetsoft app installed here, named for the app: `notes_search`,
`files_list`, `calendar_list_events`, `edit_open_file`, `bookmarks_add_link` and the rest. They
work on the apps' files, so the apps' windows needn't be open. Before one of them changes
something, rivetctl asks you through your AI program; a tool that destroys something (replacing
a note, trashing a file) always asks. Each app's Preferences has an AI Tools page to turn tools
off or stop the asking, and Rivet Manager's Settings has the same page for rivetctl's own
tools. How it works is in `docs/app-tools.md`.
