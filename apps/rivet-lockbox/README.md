# Rivet Lockbox

<!-- copy:lead -->
**Keeps your secrets. Unlike your coworkers.** Keeps the passwords your apps save, encrypted on disk, unlocked when you log in and locked before the computer sleeps.
<!-- /copy:lead -->

Rivetsoft's own keyring. Apps keep passwords, tokens and keys in it through the freedesktop
Secret Service, the same way they use GNOME Keyring or KWallet, so `secret-tool`, libsecret,
browsers, editors and sync clients work with it unchanged. Every collection is encrypted on disk
with a key made from its password.

**Early alpha.** On Arch, `rivet-desktop` brings it (`sudo pacman -S rivet-lockbox` on its own);
elsewhere, the release download's `install.sh` installs it for everyone. Either way, the lines
that unlock it at login are yours to add, and both print them. The design is
[docs/keyring.md](../../docs/keyring.md).

- **One keyring at a time.** It takes `org.freedesktop.secrets` only when no other keyring has
  it, and `rivet-lockbox status` says which one does. While GNOME Keyring or KWallet keeps
  passwords here and it has none yet, it leaves the name to them until you import.
- **Locked means locked.** A locked collection's key isn't in memory. Apps can still find what
  they saved, and asking for it brings up the unlock prompt.
- **Locks itself** before the computer suspends and when the screen locks, unless you turn
  either off.
- **Unlocks when you log in.** Its PAM module hands your login password over, and a password
  change through `passwd` changes the keyring's too.
- **Asks in Rivet Shell.** The unlock prompt is the shell's own dialog, and Settings' Passwords
  page shows what apps saved.
- **Flatpak apps too.** It answers the Secret portal, so sandboxed apps keep their passwords here.
- **Brings your passwords along.** `rivet-lockbox import` copies them from the keyring that
  answers now.

```sh
rivet-lockbox status   # who answers as the Secret Service, and each collection
rivet-lockbox import   # bring over the passwords of the keyring that answers now
rivet-lockbox lock     # lock every collection
```
