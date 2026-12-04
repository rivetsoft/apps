# Changelog

## 0.5.0

- Rivet Welcome is now Rivet Manager. Rivet Welcome updates itself into Rivet Manager and keeps its settings, the versions you kept and the tray; `rivet-welcome` still starts it.
- Rivet Cloud, the server you host yourself, is early and not released yet: the features below that use it need a server built from source or its edge image.
- **A Rivet Cloud page**, beside Apps, Doctor and Settings: pair this computer, change the server's
  address or forget it, see whether the server answers and who you're signed in as, and for each
  installed app that syncs, turn its sync on or off, see when it last synced and choose what AI can
  read. It reads like each app's own Rivet Cloud page, in the same words and order.
- **Doctor**, a new page beside Apps and Settings, lists each installed app's optional programs
  and libraries, such as ffmpeg, grim, libmpv or a keyring, with what each one adds. A missing
  one comes with the command that installs it on your system (Fedora, Debian and Ubuntu, Arch or
  openSUSE) and a Copy button. It also checks that `~/.local/bin` is on PATH, that Softcore is
  on the login screen, that Rivet Files still works as the Open and Save window, and that
  something shows Rivet Manager's tray icon, with a button where Rivet Manager can fix it itself.
- Group and section headings use sentence case (Get more apps, Coming soon, Where apps go), and the Edge channel's note says nightly builds are early and can break.
- **Keep This Version**, in an app's … menu, keeps the app at the version it has. Its card is
  marked Kept and still says when a newer version is out, but Update All, the tray's count and
  its notifications leave it alone until you choose Allow Updates in the same menu. Removing an
  app lets go of it.
- On the Edge channel, apps with no stable or alpha release yet are listed with the others, from
  their nightly edge builds.
- **Modern or Retro**: Rivet Manager follows the desktop's style, chosen in Rivet Shell's settings,
  and Settings → Style can keep it Modern or Retro on its own. Retro draws the app cards, the
  Settings cards, the Apps and Settings switch, the quick panel and menus with square 4 px corners,
  quiet ink outlines and hard shadows, as on Rivet's website, with full ink for what you choose,
  press or point at. Group headings sit on tags. For full ink everywhere, set Retro to Loud on the
  Appearance page of Rivet Shell's settings.
- **Softcore, the compositor.** It's listed beside Rivet Shell under Desktop, and installs and
  updates like the apps. Installing it also puts it on the login screen, which asks for your
  password once. If that doesn't happen, its card says Softcore won't show at login yet and has
  Add to Login Screen to try again. Removing it takes it off the login screen too.
- Rivet Shell and Softcore sit together at the top of the list, under Desktop, whatever their
  state.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.
- **Edge versions.** Choose Stable, Alpha or Edge under Versions in Settings. Edge installs a
  build of each app's newest code, made every night, and shows which commit and day it's from.
  Going back to Stable or Alpha replaces the edge builds with the releases, even though their
  version numbers are lower. "Offer alpha versions of stable apps" from 0.4.0 carries over as
  Alpha.
- **No false "busy" message.** Installing, updating or removing an app right after the last job
  on it finished no longer sometimes says another Rivet Welcome is working on it.
- A short introduction with Rivet the mascot opens the first time: what Rivet Manager is for, installing and updating, the Doctor page and Rivet Cloud. Skip it any time, and open it again from Settings with Show the Introduction.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.

## 0.4.0

- **Stable versions first.** An app with a stable release is updated to its next stable release,
  and its alpha versions are left out. Turn on "Offer alpha versions of stable apps" in Settings
  to get them too. An app with no stable release yet still gets its alpha versions.
- **Every release is checked.** A download with no published SHA-256 sum is refused instead of
  installed unchecked, and only the archive with the app's exact name is used.
- **Downloads survive a bad connection.** A download that stops picks up where it left off,
  with up to four tries, and one that stalls is stopped instead of hanging.
- **Nothing is half-installed.** Before downloading, Rivet Welcome checks there's room on the
  disk and that it can write to the folder the programs go in. If an app's installer fails, the
  version you had before is put back.
- **Clearer messages when something goes wrong**: a full disk, a release with a file missing,
  or GitHub's limit on checks, with the time you can check again.
- **Checks are lighter.** Every release is read, not only the newest hundred, and an unchanged
  list costs nothing against GitHub's limit. Set `GITHUB_TOKEN` to raise the limit.
- **Flatpak and system installs are labeled** with where they came from, and left for that
  package manager to update.
- Two Rivet Welcomes (the window and the tray, or two terminals) no longer work on the same app
  at once.
- After Rivet Welcome updates itself, the tray restarts as the new version, and launchers never
  point at the old, deleted program. Removing Rivet Welcome also removes the tray's sign-in
  entry.

## 0.3.1

- An idle window follows desktop color changes right away.

## 0.3.0

- **A new icon**: the box the apps come in, with the apps on a shelf behind it, drawn in the website's colors with a plum outline and a hard shadow.
- **Rivet Snip is listed**, as coming soon until its first release. Then it installs and updates
  like the other apps.
- **Rivet Color is listed**, and installs and updates like the other apps.
- **Every Rivet app is listed**: Rivet Shell, Vice, Calendar and Fetch install and update here
  like the others. Rivet Fetch is a program for the terminal, so it has no Open button: run
  `rivetfetch` in a terminal.

## 0.2.0

- A new icon in Rivet's pink, to match the rest of the apps and the website.
- Clicking the tray icon again brings the open window forward instead of opening another one.
- Opened from an AppImage, Rivet Welcome is listed as running instead of offering to install
  itself. Install on This Computer is still in its menu if you want it in your app launcher.

## 0.1.0

The first version.

- Every Rivet app as a card: what's installed, what's released, and Install, Update, Open and
  Remove. Apps released after this version are found in the releases and offered too.
- Installs from the GitHub release archives for this computer, checked against their SHA-256
  sums, with each archive's own installer: programs in ~/.local/bin and the apps in the
  launcher, no password. Apps installed another way (a package, AUR) are shown and left alone.
- Looks for releases as soon as it opens, and from a tray icon that starts when you sign in:
  it checks then and every few hours, shows a dot and sends a notification when there are
  updates, and can install them all from its menu.
- `rivet-welcome check`, `list`, `install APP`, `update` and `remove APP` from a terminal.
