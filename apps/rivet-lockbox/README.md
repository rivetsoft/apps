# Rivet Lockbox

<!-- copy:lead -->
**Keeps your secrets. Unlike your coworkers.** Keeps the passwords your apps save, encrypted on disk, unlocked when you log in and locked before the computer sleeps.
<!-- /copy:lead -->

Rivetsoft's own keyring. Apps keep passwords, tokens and keys in it through the freedesktop
Secret Service, the same way they use GNOME Keyring or KWallet, so `secret-tool`, libsecret,
browsers, editors and sync clients work with it unchanged. Every collection is encrypted on disk
with a key made from its password.

**Early alpha.** On Arch, `rivet-desktop` brings it in, or `sudo pacman -S rivet-lockbox`
installs it on its own. Elsewhere, the `install.sh` in the release download installs it for
everyone. Either way, you add the lines that unlock it at login yourself, and both print them
for you. The design is
[docs/keyring.md](../../docs/keyring.md).

![Rivet Shell asking for the keyring's password: Rivet FTP wants to use your saved passwords](../../docs/screenshots/rivet-lockbox-unlock.jpg)

- **One keyring at a time.** It takes `org.freedesktop.secrets` only when no other keyring has
  it, and `rivet-lockbox status` says which one does. If GNOME Keyring or KWallet already holds
  your passwords and Lockbox holds none, it lets that keyring keep answering until you import.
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

![Settings' Passwords page: four saved passwords with Copy and Delete, and when the keyring locks](../../docs/screenshots/rivet-lockbox-passwords.png)

```sh
rivet-lockbox status   # who answers as the Secret Service, and each collection
rivet-lockbox import   # bring over the passwords of the keyring that answers now
rivet-lockbox lock     # lock every collection
```
