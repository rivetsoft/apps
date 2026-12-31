# The desktop portal

Apps that aren't Rivetsoft's, and every app in a sandbox (Flatpak, Snap), ask the desktop for
things through [xdg-desktop-portal](https://flatpak.github.io/xdg-desktop-portal/): open a file,
share the screen, print, show a notification, may I take a screenshot. The portal hands each
question to a *backend*. In a Softcore session every backend is Rivetsoft's own (the keyring is
Rivet Lockbox's once it's installed), so no other desktop's portal is needed. This page is the one reference for what answers what,
why, and how to check it.

- [Who answers what](#who-answers-what)
- [What is left out, on purpose](#what-is-left-out-on-purpose)
- [What apps get](#what-apps-get)
- [The files](#the-files)
- [Installing](#installing)
- [Checking and debugging](#checking-and-debugging)

## Who answers what

Three programs are backends, each with its own `.portal` file:

| Backend (conf name) | Program | Bus name | Started by |
| --- | --- | --- | --- |
| `softcore` | `softcore portal` | `org.freedesktop.impl.portal.desktop.softcore` | Softcore, for its session |
| `rivet` | `rivet-files --portal` | `org.freedesktop.impl.portal.desktop.rivet` | the session bus, on the first Open or Save |
| `rivet-shell` | `rivet-shell portal` | `org.freedesktop.impl.portal.desktop.rivetshell` | the session bus, on the first question; leaves after ten idle minutes |

| Interface | Backend | What the person sees |
| --- | --- | --- |
| ScreenCast | Softcore | Softcore's own picker, a card for each display and window with a live picture. The stream ends when the app, the window or the asker goes. |
| Screenshot, PickColor | Softcore | Softcore's own chooser (an area, a window or the display), or the focused display after Access asks once. A color is picked with a click. |
| Inhibit | Softcore | Nothing: the screen stays awake while the app asks. An app watching the session is told it's running and that no screen saver is on. |
| GlobalShortcuts | Softcore | Nothing: each shortcut gets the keys its app suggests unless something has them already, or keys from a `bind.` line in Softcore's settings. |
| Wallpaper | Softcore, through Rivet Shell | "Set “picture” as your wallpaper?" every time an app offers a preview, else Access asks once; then the picture becomes the wallpaper and the desktop's colors. Without Rivet Shell the app is told it couldn't be done. |
| Settings | Softcore | Nothing: apps go dark or light, take the accent, the font, the cursor and the clock (see [What apps get](#what-apps-get)). |
| FileChooser | Rivet Files | Rivet Files' Open and Save window. |
| AppChooser | Rivet Shell | "Open “file”": the apps that can open it, with the last one chosen selected. |
| Access | Rivet Shell | "Allow…?" with the app's own words, its icon, and its extra choices. Screenshot without a chooser and Wallpaper ask through it. |
| Account | Rivet Shell | "Share your name and picture with App?" with your name, login and picture. |
| DynamicLauncher | Rivet Shell | "Add “Name” to your apps?" with its icon and a name to edit. |
| Print | Rivet Shell | A print window: printer, copies, pages, paper, orientation, color, two-sided. The job goes to CUPS with `lp`. |
| Notification | Rivet Shell | The notification as Rivet Shell's card, its buttons working. |
| Email | Rivet Shell | A new message in your default mail app (a `mailto:` link). |
| Secret | Rivet Lockbox, else GNOME Keyring, else oo7 | Nothing: the app's key is kept in the keyring. GNOME Keyring or oo7 answers only where Lockbox isn't installed ([the keyring](keyring.md)). |

Rivet Shell's questions are each a window of their own (`rivet-shell portal-dialog`), a fixed
size so Softcore floats it, drawn in the desktop's style and colors. Closing it is No.

## What is left out, on purpose

These are `none` in the conf, so an app asking is told no rather than reaching another
desktop's backend:

| Interface | Why |
| --- | --- |
| Background | Apps running with no window aren't tracked yet, so there's no list to show or permission to give. |
| Lockdown | Nothing is locked down; everything is allowed. |
| RemoteDesktop, InputCapture | Remote control and sharing input aren't built. |
| Clipboard | It only goes with RemoteDesktop. |
| Usb | No device chooser yet. |

## What apps get

- **GTK 4 and libadwaita** read Settings for dark or light, the accent (as GNOME's nearest
  named accent), the font, the cursor, the clock and the title bar buttons, and use the
  FileChooser, AppChooser, Print and Notification portals when sandboxed or when
  `GTK_USE_PORTAL=1`.
- **GTK 3** reads its own settings files and, in a sandbox, the same portals.
- **Qt 6** apps with the `xdgdesktopportal` platform theme (`QT_QPA_PLATFORMTHEME=xdgdesktopportal`)
  use the FileChooser and Settings portals; KDE apps also use Print, Email and Notification
  through it when sandboxed.
- **Firefox and Thunderbird** read Settings for dark or light and fonts, and use FileChooser
  (`widget.use-xdg-desktop-portal.file-picker=1`, on by default in Flatpak), ScreenCast for
  sharing the screen in calls, and Notification in a sandbox.
- **Chromium and Electron** use ScreenCast for sharing the screen, Settings for dark or light,
  FileChooser when the portal offers it, and Notification in a sandbox.
- **Flatpak apps** reach the desktop only through the portal: every row above applies to them.
  A launcher a web browser makes (DynamicLauncher) is added after the question.

## The files

| File | From | Installed to |
| --- | --- | --- |
| `softcore.portal` | `apps/softcore/data` | `/usr/share/xdg-desktop-portal/portals` (or `~/.local/share/…`) |
| `softcore-portals.conf` | `apps/softcore/data` | `/usr/share/xdg-desktop-portal` (or `~/.config/xdg-desktop-portal`) |
| `rivet.portal` and its D-Bus service | `apps/rivet-files/data` | `/usr/share/…` by the package; `~/.local/share/…` by Preferences → File picker |
| `rivet-shell.portal` and its D-Bus service | `apps/rivet-shell/data` | `/usr/share/…` by the package; `~/.local/share/…` by `rivet-shell --install-desktop-entry` |

xdg-desktop-portal picks `softcore-portals.conf` because `XDG_CURRENT_DESKTOP` is `softcore`.
In the Rivetsoft desktop it is `Rivetsoft:softcore`: the portal looks for `rivetsoft-portals.conf`
first, finds none (there isn't one, on purpose), and reads `softcore-portals.conf`, so the one
file routes both and can't drift from a copy. It reads
`~/.config/xdg-desktop-portal/softcore-portals.conf` before the system's: copy it there and
change a line to send one interface elsewhere. A `rivetsoft-portals.conf` of your own there works
too, for the Rivetsoft desktop alone; it takes the place of the whole file, not single lines.

## Installing

The Arch packages put every file in place: `softcore` (its `.portal` and the conf),
`rivet-files` and `rivet-shell` (theirs). `rivet-desktop` depends on `xdg-desktop-portal`
and nothing else for it. Without packages, `softcore install` writes Softcore's files for one
person (or `--system` for everyone), Rivet Manager and the archives' `install.sh` run
`rivet-shell --install-desktop-entry`, and Rivet Files' Preferences turn its picker on.

## Checking and debugging

`utilities/lib/portal-check.sh` starts a bus of its own with xdg-desktop-portal, Softcore's and
Rivet Shell's backends and a stand-in notification server, and asks through the portal as an
app does: Settings, Account, Notification, Print's question and DynamicLauncher, once as
`softcore` and once as `Rivetsoft:softcore`, checking each time that `softcore-portals.conf`
chose every backend. Rivet Shell's
questions answer Yes by themselves (`RIVET_PORTAL_ANSWER=yes`), so no window opens and the
session you're in isn't touched. Build `rivet-shell` and `softcore` first. What needs a
screen (ScreenCast, Screenshot, Rivet Files' picker) is checked in a Softcore session, by hand.

By hand, in a Softcore session:

```sh
# Which backends the portal found, and which conf it read.
/usr/lib/xdg-desktop-portal --replace --verbose 2>&1 | grep -iE 'portal|conf|backend'

# Settings: what GTK apps are told.
gdbus call --session -d org.freedesktop.portal.Desktop -o /org/freedesktop/portal/desktop \
  -m org.freedesktop.portal.Settings.ReadAll "['org.gnome.desktop.interface']"

# Account: shows Rivet Shell's question, then prints the answer on the request's Response.
gdbus call --session -d org.freedesktop.portal.Desktop -o /org/freedesktop/portal/desktop \
  -m org.freedesktop.portal.Account.GetUserInformation "" "{'reason': <'A check'>}"
gdbus monitor --session -d org.freedesktop.portal.Desktop

# Notification, through the portal to Rivet Shell's cards.
gdbus call --session -d org.freedesktop.portal.Desktop -o /org/freedesktop/portal/desktop \
  -m org.freedesktop.portal.Notification.AddNotification check "{'title': <'Hello'>}"

# A backend directly, without the portal: Rivet Shell's Access question.
busctl --user call org.freedesktop.impl.portal.desktop.rivetshell /org/freedesktop/portal/desktop \
  org.freedesktop.impl.portal.Access AccessDialog osssssa{sv} \
  /org/freedesktop/portal/desktop/request/1/check org.example.App "" "Allow this?" "" "" 0

# A question's window without a bus, as a picture.
RIVET_PORTAL_SAMPLE=print rivet-shell portal-dialog --screenshot /tmp/print.png
```

When an app gets no answer: `busctl --user list | grep portal` shows which backends are
running; `journalctl --user -u xdg-desktop-portal` says which backend it chose and why one
failed; `rivet-shell portal` and `softcore portal` print what went wrong on their standard
error, which the journal keeps.

When GTK's dialogs still show up after an update: xdg-desktop-portal reads the first
`softcore-portals.conf` it finds, and yours in `~/.config/xdg-desktop-portal` comes before the
system's. One left by an older `softcore install` for one person still names `gtk`, and wins
over the package's new one. Run `softcore install` again, which writes the current one, or
delete yours to use the system's; then `systemctl --user restart xdg-desktop-portal`.
