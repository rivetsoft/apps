# <img src="data/rivet-greeter.svg" width="40" alt=""> Rivet Greeter

<!-- copy:lead -->
**Look good before you log in.** The login screen in the wallpaper and colors you chose last, with Rivet Shell's lock screen as its face. It remembers which desktop you start.
<!-- /copy:lead -->

**Released.** Rivet Greeter has stable releases. Not there yet: a keyboard layout switch,
sign-ins that ask for a second code after the password, and accounts that aren't on this
computer's own list, such as network logins. Rivet Manager and rivet-tui don't install it: it's
`./install.sh` or the Arch package, then one line in greetd's settings.

![Rivet Greeter: the time, Sam Rivers and the password field over a blurred wallpaper](../../docs/screenshots/rivet-greeter-wide.png)

- **The lock screen's face.** The same clock, picture, password field and power buttons as
  Rivet Shell's lock screen: both draw it from the `rivet-lockscreen` crate.
- **Everyone's own wallpaper.** It shows whoever changed their wallpaper last, in their colors
  and with their clock. Up or Down goes to the next account.
- **Pick the desktop.** With more than one installed, the end of the password field names the
  desktop you'll sign in to; click it or press Left or Right to change it. It remembers each
  person's choice.
- **Works without Rivet Shell.** Rivet Shell leaves your wallpaper and look for it whenever they
  change. On any other desktop, `rivet-greeter sync` does the same.
- **Signs in through greetd**, which starts the desktop you picked (else the one you were
  using last, else the Rivetsoft desktop, else the first Wayland session installed). Signed in
  to Softcore before Rivetsoft was installed? It offers Rivetsoft once; pick Softcore after that
  and it stays picked.

![A wrong password: the field turns red and says so](../../docs/screenshots/rivet-greeter-error-wide.png)

![The Retro style: the clock as a tilted sticker over the same wallpaper](../../docs/screenshots/rivet-greeter-retro-wide.png)

## Setting it up

You need greetd and a compositor to show the login screen in: cage, Sway or Softcore. Rivet
Greeter is installed for everyone, so there's no AppImage. Download
`rivet-greeter-VERSION-x86_64-linux.tar.gz` from its
[release](https://github.com/rivetsoft/apps/releases), then:

```sh
tar xzf rivet-greeter-*-x86_64-linux.tar.gz
cd rivet-greeter-*-x86_64-linux
./install.sh              # asks for your password
```

It puts `rivet-greeter` in `/usr/local/bin` and runs `sudo rivet-greeter --setup`. From the
source code, `apps/rivet-greeter/install.sh` builds it first. `./install.sh --uninstall` takes
it away again, once greetd's settings no longer start it.

On Arch Linux, it's the `rivet-greeter` package in Rivetsoft's pacman repository
([Rivetsoft on Arch Linux](../../docs/arch.md)): `sudo pacman -S rivet-greeter` installs it with
greetd and makes the folder below, so only greetd's settings are left to you.

`--setup` makes `/var/lib/rivet-greeter`, where each person's session leaves a copy of their
wallpaper, look, name, picture and session (greetd runs the greeter as its own user, which can't
read anyone's home folder). It then prints the lines for greetd. In `/etc/greetd/config.toml`,
with one of:

```toml
[default_session]
command = "cage -s -- rivet-greeter"
# command = "softcore --greeter rivet-greeter"
user = "greeter"
```

With Sway, put `exec "rivet-greeter; swaymsg exit"` in a file and use
`command = "sway --config FILE"`. Then change your wallpaper (or run `rivet-greeter sync`) so
yours is there, and restart greetd.

## From Rivet Shell's Settings

With Rivet Greeter installed, Settings has a Login Screen page. Its changes to greetd's settings
go through `rivet-greeter configure` as root:

```sh
sudo rivet-greeter configure --use                  # greetd shows Rivet Greeter
sudo rivet-greeter configure --auto sam /usr/bin/rivetsoft-session   # sign sam in without asking
sudo rivet-greeter configure --no-auto
sudo rivet-greeter configure --hide kim             # leave kim off the login screen
sudo rivet-greeter configure --undo                 # put back greetd's previous settings
```

The desktop given to `--auto` is a session file's `Exec` line, as written there. Before writing,
the new file is checked the way greetd reads it (a comment on the same line as a value stops
greetd starting), and the previous file is kept as `config.toml.rivet-backup` (or
`greetd.conf.rivet-backup`, where greetd reads that file instead). None of this changes which
login manager the computer starts.

## Your wallpaper without Rivet Shell

```sh
rivet-greeter sync --wallpaper ~/Pictures/dusk.png
rivet-greeter sync --wallpaper ~/Pictures/dusk.png --clock "%-I:%M %p" --name "Sam Rivers"
```

`sync` takes your desktop's colors the way every Rivetsoft app does (`~/.config/rivet/colors.css`,
matugen's colors, the GTK theme's), and the picture you give it. Run it again when you change
the wallpaper, or from your wallpaper program's own hook. Without `--wallpaper` it updates the
colors and keeps the picture left before.

## Coming from `rivet-shell greeter`

Rivet Shell 0.1.2 was its own greeter, and `rivet-shell greeter` still is: it runs
`rivet-greeter` with the same words when it's installed, and the same login screen from Rivet
Shell when it isn't. The shared
folder and what's in it haven't changed, so wallpapers already left there show as before.
`sudo rivet-greeter --setup` tells you when greetd's settings still name `rivet-shell greeter`.

## Trust

The shared folder works like `/tmp`: anyone can add their own folder, nobody can change
another's. The greeter only reads a person's folder, and the files in it, when that person owns
them, so no one can put a wallpaper or a name on someone else's account. Nothing private is
left there: no settings beyond the look, and never a password.

## Checks

```sh
cargo test -p rivet-greeter -p rivet-lockscreen
target/debug/rivet-greeter --screenshot out.png
```

Screenshot hooks: `RIVET_GREETER_THEME` (light or dark), `RIVET_GREETER_ACCENT` (a color like
`#d53f8c`), `RIVET_GREETER_WALL` (a picture to show), and the lock screen's `RIVET_LOCK_TYPED=N`,
`RIVET_LOCK_ERROR=1` and `RIVET_LOCK_CONFIRM=1`. `RIVET_GREETER_DIR` reads and writes another
folder in place of `/var/lib/rivet-greeter`, to try it without root.
