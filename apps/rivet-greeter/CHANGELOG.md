# Changelog

## 0.5.1

- **Rivet Lockbox's login lines on Fedora and openSUSE.** `rivet-greeter --setup` offered to add Rivet Lockbox's lines only when greetd's PAM file was in /etc/pam.d. Where the system keeps it in /usr/lib/pam.d instead, it now copies the file to /etc/pam.d and adds them there.

## 0.5.0

- **The login screen takes taps.** Tap the power buttons, pick the desktop to start, or tap another display to move the login screen there.
- The login screen shows your style and colors from the first frame, instead of blinking dark for one frame first.
- **Rivet Lockbox at login.** With Rivet Lockbox installed, `rivet-greeter --setup` offers to set up greetd so your login password unlocks the keyring.
- Rivet Shell's Settings can change the login screen: automatic sign-in and who is listed. greetd's settings are checked before they're written, and the previous file is kept as a backup.
- With nothing picked yet, the login screen offers the Rivetsoft desktop first.
- Signed in to Softcore before Rivetsoft was installed? You're offered Rivetsoft once. Pick Softcore after that and it stays picked.
- A desktop that's no longer installed isn't offered. You get the default instead.

## 0.4.2

Still looks good before you log in, even when someone left junk in its folder.

- **A safer shared folder.** The login screen reads only ordinary files a person owns from `/var/lib/rivet-greeter`, of a sensible size: a link, a pipe or a huge file left there no longer stalls or stops it for everyone. `rivet-greeter sync` refuses to write through a link someone else left under your name, and `sudo rivet-greeter --setup` clears those.
- **Pictures.** A pipe left in place of a wallpaper or a face is passed over instead of stalling the login screen.

## 0.4.1

Aged Beige got easier to read, even before your coffee.

- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.

## 0.4.0

A login screen in beige or in proper glass. First impressions matter, apparently.

- **Rivet's wallpaper for newcomers.** With Rivet's wallpapers installed (the rivet-wallpapers package), anyone who hasn't left a wallpaper yet signs in over Dusk instead of plain gray.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels such as "Alpha" and "Edge" are soft round tags with no outline.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder.
- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.
- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.

## 0.3.0

Your login screen goes Glass when your desktop does.

- **Glass.** When your session uses the Glass style, the login screen's cards are see-through over the blurred wallpaper, with your Clarity, Tint, Edge and Sheen. They stay nearly solid over a sharp wallpaper, and solid with high contrast.

## 0.2.0

Stable now. Same login screen, full releases, and it stops blaming your typing when the account
is locked.

- **Stable.** Rivet Greeter's releases are full releases now. Still to come: a keyboard layout
  switch, sign-ins that ask for a second code after the password, and accounts that aren't on
  this computer's own list, such as network logins.
- **A locked account says so.** After too many wrong passwords, the system can lock an account
  for a while. The login screen now shows its message, such as "The account is locked due to 3
  failed logins. (10 minutes left to unlock)", instead of "Wrong password" for the right one.

## 0.1.1

No password? Then Enter is all it takes.

- An account with no password signs in when you press Enter on the empty field. Before, you had to type something first.
- On Arch Linux, Rivet Greeter is the `rivet-greeter` package in Rivet's pacman repository. It brings greetd and makes its folder; greetd's settings stay yours to change.

## 0.1.0

The first release, an alpha. Not there yet: a keyboard layout switch, sign-ins that ask for a
second code after the password, accounts that aren't on this computer's own list, such as
network logins, and installing it from Rivet Manager or rivetctl.

- **Rivet Greeter, a login screen for greetd**: Rivet Shell's lock screen as the screen you sign
  in from, over the wallpaper and in the colors you chose last. It runs in cage, Sway or Softcore
  and doesn't need Rivet Shell.
- **Installed for everyone**: the download's `./install.sh` puts `rivet-greeter` in
  `/usr/local/bin` with sudo and runs `rivet-greeter --setup`, which makes the folder it reads
  everyone's wallpaper and look from and prints the lines for greetd's settings.
  `./install.sh --uninstall` takes it away. There's no AppImage, since greetd starts it.
- **Everyone's own wallpaper**: it opens on whoever changed their wallpaper last, in their colors
  and with their clock, and Up or Down goes to the next account.
- **Your wallpaper from any desktop**: Rivet Shell leaves yours whenever it changes. On another
  desktop, `rivet-greeter sync --wallpaper PICTURE` leaves it with your desktop's colors;
  `--clock` sets the clock's format and `--name` the name shown.
- **Pick the desktop to sign in to**: the end of the password field names the desktop, such as
  GNOME or Softcore, and a click or Left and Right changes it. It remembers each person's choice.
  A session whose program isn't installed, such as Hyprland's uwsm session without uwsm, is
  skipped.
- **GNOME starts from it**: the session is told it's a Wayland session and which desktop it is,
  as GDM does.
- **The lock screen's look**: the layout, corners, message and the rest of what you chose for
  Rivet Shell's lock screen, in the Modern or Retro style. Its buttons use the symbols every
  Rivet app shares, and a wrong password is marked in the theme's danger color.
- **One screen for the password**: with more than one screen, the login screen starts on the one
  at the top left and moves to any screen you click. The others show your wallpaper.
- **A screen reader and the keyboard**: Orca reads the password field and buttons, and Tab goes
  through the power buttons with a ring round the one that has the keyboard. Ctrl+V pastes into
  the password field.
- Sign-in errors say what happened and what to do, such as "Couldn't reach the login service.
  Try again." A long name or message ends in "…" at the card's edge.
- **Coming from `rivet-shell greeter`**: Rivet Shell 0.1.2's own greeter runs Rivet Greeter when
  it's installed, and `sudo rivet-greeter --setup` says when greetd's settings still name it.
- **A Modern icon**, with the Retro one still in `data/`.
