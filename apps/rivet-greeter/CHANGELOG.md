# Changelog

## 0.1.0

- A long name, desktop name or message no longer runs out of its card on the login screen: it ends in "…" at the card's edge.
- Sign-in errors say what happened and what to do, such as "Couldn't reach the login service. Try again.", instead of naming greetd.
- **A screen reader and the keyboard on the login screen**: Orca reads the password field and
  buttons, and Tab goes through the power buttons with a ring round the one that has the
  keyboard. Up or Down goes to the next account, so Tab is free for the buttons. Left and Right
  still change the desktop.
- **Pick the desktop to sign in to**: the end of the password field names the desktop, such as
  GNOME or Softcore, and a click or Left and Right changes it. The login screen remembers each
  person's choice for next time.
- **GNOME from the login screen**: the session you sign in to is told it's a Wayland session and
  which desktop it is, as GDM does, so GNOME starts instead of failing back to the login screen.
- **Signing in to Hyprland on Arch**: a session whose program isn't installed, such as
  Hyprland's uwsm session without uwsm, is skipped, so the login screen starts the session you
  were using instead of one that can't start.
- **The lock screen's new look**: the login screen takes the layout, corners, message and the
  rest of what you chose for Rivet Shell's lock screen, in the Modern or Retro style.
- **Rivet Greeter, a login screen for greetd**: it is Rivet Shell's lock screen as the screen you
  sign in from, over the wallpaper and in the colors you chose last. It shows whoever changed
  their wallpaper last, and Up or Down goes to the next account. It runs in cage, Sway
  or Softcore and no longer needs Rivet Shell: it was `rivet-shell greeter` before.
- Run `sudo rivet-greeter --setup` once to make the folder it reads everyone's wallpaper and look
  from; it prints the lines for greetd's settings, and says so when they still start
  `rivet-shell greeter`.
- **Your wallpaper on the login screen from any desktop**: Rivet Shell leaves yours whenever it
  changes. On another desktop, `rivet-greeter sync --wallpaper PICTURE` leaves it with your
  desktop's colors; `--clock` sets the clock's format and `--name` the name shown.
- **Ctrl+V pastes into the password field.** Before, it did nothing.
- **With more than one screen, the login screen is on one of them.** The others show your wallpaper. Before, cage stretched it across every screen, so the password field could sit on the edge between two, and Sway and Softcore showed it on each. It starts on the screen at the top left, and moves to any screen you click.
- The login screen's power and player buttons use the symbols every Rivet app shares, and a wrong password is marked in the theme's danger color. Text on the accent picks white, ink or black by contrast, as the apps do.
- **A Modern icon.** Packages now install its cleaner Modern icon. The Retro one is still in `data/`.

