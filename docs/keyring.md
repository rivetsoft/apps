# Keyring

Rivet Lockbox is Rivetsoft's own keyring: the program that keeps the passwords, tokens and keys
apps save, encrypted on disk, and hands them back over the freedesktop Secret Service API. With it
a Rivetsoft session needs neither GNOME Keyring nor KWallet, and `secret-tool`, libsecret,
Chromium, VS Code, Nextcloud and every other Secret Service client work unchanged, as do the
apps' own secrets in `rivet-xdg::keyring`.

Status: being built. The file format and its crypto are `crates/rivet-lockbox-store`; the
rest of this document is the plan the next pieces follow.

## Naming

`rivet-keyring` is taken: it's the package with the key pacman checks the [rivet] repository
against. So:

| Thing | Name |
| --- | --- |
| Product, in words | Rivet Lockbox |
| Package and program | `rivet-lockbox` (one program: the daemon, its commands and its helpers) |
| PAM module | `pam_rivet_lockbox.so` |
| Own D-Bus name and interface | `org.rivetsoft.Lockbox1` at `/org/rivetsoft/Lockbox1` |
| Portal backend | `rivet-lockbox.portal`, served on the daemon's own bus name, `org.rivetsoft.Lockbox1` |
| Files | `~/.local/share/rivet-lockbox/`, `~/.config/rivet-lockbox/settings` |

"Lockbox" avoids "vault", which is Notes' word, and "wallet", which is KDE's. The words people
read (Settings' page title, the prompt) go past the copywriter first.

## What it's for, and the threat model

It protects:

- **Secrets on disk** from someone who gets the files without the password: a stolen or
  discarded drive, a backup copied somewhere, another user of the computer. Nothing secret is
  ever written in the clear, and every file is authenticated, so a changed file is refused, not
  half-read.
- **Secrets while locked.** A locked collection's key is not in memory: the daemon holds only
  what it needs to answer searches (below).
- **Secrets in transit on the session bus**, as far as the Secret Service's own transport goes
  (dh-ietf1024-sha256-aes128-cbc-pkcs7): a passive reader of bus traffic (`dbus-monitor`) sees
  ciphertext. The spec says plainly it is not meant to stop an active attacker, and it isn't.
- **Flatpak apps from each other.** A sandboxed app gets only its own secret, through the
  Secret portal, and can't reach `org.freedesktop.secrets` unless its manifest asks for it.

It does not protect, by design (this is how every Secret Service works, GNOME Keyring and KWallet
included):

- **From programs running as the same user, unsandboxed, while a collection is unlocked.** Any
  of them can ask for any unlocked secret over the bus. There's no per-app access control for
  unsandboxed apps; adding one would mean telling apps apart by their executable, which a
  same-user program can fake. Sandboxing is the real boundary.
- **From root**, a compromised kernel, or someone with the unlocked, running session.
- **From a weak password.** Argon2id makes each guess expensive; it can't make "hunter2" safe.
- **Recovery.** A forgotten keyring password loses the secrets. There's no escrow or backdoor.

Hardening that's cheap and done anyway: the daemon makes itself undumpable
(`PR_SET_DUMPABLE=0`, so no core files and no `ptrace` from other same-user processes without
privileges), sets no core limit, locks its key material into memory (`mlock`), and zeroes keys,
passwords and decrypted secrets when they're dropped (`zeroize`), building the decrypted body in
a buffer sized up front so no reallocation leaves an unwiped copy. Swap is still the system's:
encrypted swap is recommended in the guide, and secrets are held in as few copies as practical
rather than promised never to reach it.

## Crypto

Only well-reviewed RustCrypto crates; nothing written here does cryptography itself.

| Job | Algorithm | Crate |
| --- | --- | --- |
| Password to key | Argon2id (v1.3), parameters stored per file | `argon2` |
| Encryption at rest | XChaCha20-Poly1305 (192-bit random nonces, so a fresh nonce per write is safe) | `chacha20poly1305` |
| Search fingerprints | HMAC-SHA-256 | `hmac`, `sha2` |
| Bus transport key agreement | Diffie-Hellman over the 1024-bit MODP group the spec names (RFC 2409's second Oakley group), generator 2 | `crypto-bigint` (constant-time) |
| Bus transport key | HKDF-SHA-256, 128-bit output | `hkdf` |
| Bus transport cipher | AES-128-CBC with PKCS#7 padding, a random IV per secret | `aes`, `cbc` |
| Randomness | the OS (`getrandom`) | `rand_core`'s `OsRng` |
| Wiping | `Zeroizing` buffers | `zeroize` |

Key hierarchy, per collection:

1. A random 256-bit **data key** encrypts the collection.
2. The password, through Argon2id with a random 16-byte salt, gives a 256-bit **wrapping key**,
   which encrypts the data key (XChaCha20-Poly1305). Its associated data is the file's fixed
   header: the format version, the Argon2id settings and salt, and the lookup key. Lowering the
   settings or swapping the lookup key therefore makes the right password fail; it can never
   make the file open with less work.
3. Changing the password makes a new data key: a new salt (and today's default settings) wraps
   a fresh data key, and the body is sealed again under it. The lookup key stays, so the
   fingerprints do too. The old password with a copy of the old file (a backup, a disk image)
   opens only what the collection held then, and never what's written after the change; the
   folder keeps no copy the old password opens (below). The daemon that made the change holds
   the new key; another daemon finds its key no longer opens the file, and locks the collection
   (below).

Argon2id's default: 64 MiB, 3 passes, 1 lane (RFC 9106's second recommended choice, at one lane
because the crate computes one). That's about 0.12 seconds on a Ryzen 9 6900HX, and a few times
that on a slow laptop. Parameters are stored in each file, so they can be raised later: a file
unlocked with weaker parameters than the current defaults is re-wrapped with the new ones on
that unlock. A file with settings below a fixed minimum (19 MiB and 2 passes) or above a fixed
maximum (4 GiB, 64 passes, 16 lanes) is refused before any work is done.

**Whole collections are encrypted, not single items.** Every write re-encrypts the collection
with a fresh nonce. Collections are small (kilobytes), so the cost doesn't matter, and it hides
item labels, attributes, sizes and modification times. One field is kept outside, for searching
while locked (next section).

## Searching a locked collection

libsecret's lookups (`secret-tool lookup`, every app calling `secret_password_lookup`)
search first and then ask to unlock what the search found; that's what pops the password prompt.
If a locked collection answered nothing, an app started before the keyring was unlocked would
quietly find nothing and often ask the person to sign in again.

So each item has a list of **fingerprints** in the clear: HMAC-SHA-256 of each `name=value`
attribute pair, under a random 32-byte lookup key stored in the file's header, cut to 16 bytes.
`SearchItems` on a locked collection compares the fingerprints of the asked-for attributes with
these and reports matches as locked items.

The cost: someone with the file and no password can test guesses about attribute pairs
("does this keyring hold `service=rivet-ftp`?") and see how many items there are. They can't
read labels, secrets, or attribute values they can't guess.
The alternative, nothing searchable while locked, breaks the unlock-on-demand path above;
an option to turn fingerprints off per collection is possible later if wanted.

Fingerprints are authenticated too: the whole cleartext header, fingerprints included, is the
associated data of the body's encryption, so changing them while locked is caught at the next
unlock (the file is then refused and left untouched, never overwritten).

## Storage

`~/.local/share/rivet-lockbox/` (`$XDG_DATA_HOME`), the folder 0700, every file 0600, owned by
the person. One file per collection, `<id>.lockbox`, where `<id>` is the object path's
collection name (`login` for the login collection). The in-memory `session` collection is never
written.

Format, version 1. All integers little-endian; every length is checked against the bytes left
and against fixed limits (a file of at most 64 MiB, 100,000 items, 64 KiB per label or
attribute, 1 MiB per secret) before anything is allocated.

```
magic        "RLBX"                       4 bytes
version      1                            u16
header_len   length of the header below   u32
header:
  flags        u16 (0; reserved, anything else refused)
  created      u64, Unix seconds
  kdf          u8 id (1 = Argon2id 1.3), m_cost KiB u32, t_cost u32, p_cost u32, salt 16 bytes
  lookup_key   32 bytes
  wrapped_key  nonce 24 bytes + ciphertext 32 bytes + tag 16 bytes
                 AAD: magic, version and the fields above (flags to lookup_key)
  label        u32 length + UTF-8          the collection's label, readable while locked
  items        u32 count, then per item: id u32, fingerprint count u16, fingerprints 16 bytes each
body:
  nonce        24 bytes
  ciphertext   the rest, with its 16-byte tag; AAD: magic, version, header_len and the header
```

The body, once decrypted, holds per item: id, label, content type, created, modified, attributes
(name and value pairs), and the secret. It's the same length-prefixed style, parsed straight into
`Zeroizing` buffers so no secret passes through an intermediate string.

Writing: under an advisory lock (`flock` on `.lock` in the folder), read the current header
from disk (the PAM module may have re-wrapped the key since), write the new file to a temporary
file 0600 in the same folder, `fsync`, `rename` over the old one, `fsync` the folder. The
previous file is kept as `<id>.lockbox.bak` so a crash or bug can't cost more than the last
change. A password change is the exception: the backup is replaced by the new file too (a hard
link renamed over it, then the new file renamed into place), so after it nothing in the folder
opens with the old password. A crash between the two renames leaves the old file in place and
the new one as the backup, and the next write puts things right. Deleting a file doesn't scrub
the disk: copies on the disk's free space, in snapshots or in backups stay what they were. The
parser is fuzzed (below).

## The daemon

`rivet-lockbox` (the daemon is the program with no arguments, or `rivet-lockbox serve`),
async on zbus 5 as the rest of the workspace uses it. No window and no interface crates, so it
stays small and starts fast. It stops when its session bus goes away, so a session run under
`dbus-run-session` leaves no daemon behind.

### Secret Service surface

Everything in the spec (version 0.2), served at the spec's paths:

- `org.freedesktop.Secret.Service` at `/org/freedesktop/secrets`: `OpenSession` (`plain` and
  `dh-ietf1024-sha256-aes128-cbc-pkcs7`), `CreateCollection`, `SearchItems`, `Unlock`,
  `Lock`, `GetSecrets`, `ReadAlias`, `SetAlias`, the `Collections` property and the
  `CollectionCreated`, `CollectionDeleted` and `CollectionChanged` signals.
- `org.freedesktop.Secret.Collection` at `/org/freedesktop/secrets/collection/<id>`:
  `Delete`, `SearchItems`, `CreateItem` (with `replace`), the `Items`, `Label`, `Locked`,
  `Created` and `Modified` properties and the item signals.
- `org.freedesktop.Secret.Item` at `.../collection/<id>/<n>`: `Delete`, `GetSecret`,
  `SetSecret`, and `Locked`, `Attributes`, `Label`, `Type`, `Created`, `Modified`. A
  locked item shows an empty label and attributes.
- `org.freedesktop.Secret.Session` at `/org/freedesktop/secrets/session/<n>`: `Close`. A
  session belongs to the bus connection that opened it and is closed when that connection goes
  (`NameOwnerChanged`), and its key is wiped.
- `org.freedesktop.Secret.Prompt` at `/org/freedesktop/secrets/prompt/<n>`: `Prompt`,
  `Dismiss`, `Completed`.
- Aliases: `/org/freedesktop/secrets/aliases/<name>` answers as the collection it points at.
  `default` and `login` both point at the login collection until the person changes
  `default`; aliases are kept in `~/.local/share/rivet-lockbox/aliases`. `session` is the
  in-memory collection, gone when the daemon stops.

Errors are the spec's (`org.freedesktop.Secret.Error.IsLocked`, `NoSession`, `NoSuchObject`)
and D-Bus's own. Unsupported algorithms answer `NotSupported`, so clients fall back as the spec
says. Items are never handed over in plain transport to a caller that asked for encryption.

### Locking

- At login, through PAM (below), the login collection unlocks with the login password.
- Settings, through `~/.config/rivet-lockbox/settings`: lock when the screen locks (on by
  default: Rivet Shell's lock screen tells the daemon), lock before the computer suspends (on by
  default: logind's `PrepareForSleep` on the system bus). Lock after a time unused is planned,
  off by default.
- Locking wipes the data key and every decrypted secret; open sessions stay open.
- `Lock` never prompts. `Unlock` prompts.

### Prompts

A `Prompt` call asks the prompter: what is asked (unlock this collection, choose a password for
a new collection, change a password), the asking app's name where it can be told (from its
process), and the answer. The password comes back over a pipe, never over the bus.

The prompter is, first, an agent on the session bus: Rivet Shell calls
`org.rivetsoft.Lockbox1.RegisterPrompter(o)` when it starts and keeps the job until it leaves
the bus (a second program is refused while the first is there). The daemon calls the agent's
`org.rivetsoft.Lockbox1.Prompter.Ask(s id, s kind, s collection, s app, b wrong, h reply)`,
and the agent draws its password dialog (a centered layer-shell dialog with keyboard focus, as
its polkit dialog is) and writes the one-line answer into `reply`, then closes it.
`Prompter.Cancel(s id)` takes a question away when the app dismisses it; `id` is the prompt's
object path. Without an agent, `RIVET_LOCKBOX_PROMPTER` is run when it's set (a command line;
the tests set it to a script), spoken to in the same lines on its standard input and output.
With neither, the daemon waits 3 seconds for an agent (it can be asked
before Rivet Shell has registered at login) and then dismisses the prompt, so apps fall back to asking themselves or saving
nothing; a small window of the package's own for other desktops comes later.

Registering is as open as GNOME Keyring's system prompter: any program of the person's on the
session bus could register first. A program running as the person can already read their
files and talk to the daemon, so this gives it nothing new beyond a convincing dialog; the
threat model above doesn't defend against the person's own unsandboxed programs.

A wrong password waits a moment before the next try, longer after each failure (1 second,
doubling to 30), in the daemon, not the prompter. Dismissing returns `Completed(true, ...)`.

The answer, one JSON object a line: the daemon asks
`{"ask":"unlock","collection":"Login","app":"secret-tool","wrong":false}` (`ask` is `unlock`,
`create` or `change`; `wrong` says the last password was wrong) and the prompter answers
`{"password":"…"}`, `{"password":"…","new_password":"…"}` for `change`, or `{"dismiss":true}`.
An agent gets the same fields as `Ask`'s arguments and writes only the answer.

### Its own interface

`org.rivetsoft.Lockbox1` at `/org/rivetsoft/Lockbox1`, on the daemon's own name
`org.rivetsoft.Lockbox1`, which it holds even when another program owns
`org.freedesktop.secrets` (see Only one keyring):

- `Status`: whether it owns `org.freedesktop.secrets`, and if not, which program does
  (its process name from the bus); each collection's lock state; whether the login collection
  shares the login password.
- `UnlockWithPassword(h fd)`: unlocks the login collection with a password read from the file
  descriptor. For the lock screen: after PAM accepts the password, Rivet Shell passes it here if
  the login collection is locked. Through a descriptor, so the password is never in a bus
  message. Same waiting on failure as prompts.
- `ScreenLocked`: the screen locked; locks every collection when the person asked for that.
- `RegisterPrompter(o)`: the caller draws password questions from now on (see Prompts).
- `ChangePassword(s collection)`: a prompt object; prompted, it asks for the collection's
  password and a new one and re-wraps its key. `Completed`'s result is true once changed.
- `Import`: moves every password over from the keyring that answers now (below): (added,
  already here).
- `Lock` (every collection),
  `Reload` (settings changed).

## Login, the lock screen and password changes

`pam_rivet_lockbox.so`, a small module with no crypto and no D-Bus in it: it hands the password
to the person's own process and gets out of the way, so nothing heavy runs inside a root PAM
stack. Written in Rust as a `cdylib`, every entry point behind `catch_unwind`, always returning
`PAM_IGNORE` or `PAM_SUCCESS`: it fails open, so a login goes ahead when the hand-off
fails, and it never logs or prints the password.

```mermaid
sequenceDiagram
    participant G as greetd (root, PAM)
    participant M as pam_rivet_lockbox.so
    participant H as rivet-lockbox login (as the person)
    participant D as rivet-lockbox daemon
    G->>M: pam_sm_authenticate
    M->>M: keep PAM_AUTHTOK with pam_set_data
    G->>M: pam_sm_open_session (after pam_systemd)
    M->>H: fork, drop to the person (initgroups, setgid, setuid), exec; password on a pipe
    M->>M: drop the kept password (wiped), wait for H's first process, return PAM_IGNORE
    H->>H: fork and return; the child makes the login collection on first login, or checks the password opens it
    H->>D: UnlockWithPassword over the session bus, the password through a pipe (D-Bus starts D if needed)
    D->>D: takes in a login collection made since it started, unlocks it
```

- **Why a hand-off.** The daemon may not be up yet when PAM opens the session, so the password
  waits for it, briefly, in a process of the person's own: `rivet-lockbox login` tries the
  session bus once a second for up to 60 seconds, then gives up and wipes it. The password goes
  to the daemon through a pipe passed over the bus, never in a bus message, and never to disk.
  pam_systemd has started the person's systemd and session bus by then, so asking for
  `org.rivetsoft.Lockbox1` starts the daemon if the session hasn't yet. Only `HOME`, `USER`,
  `LOGNAME`, `PATH`, `XDG_RUNTIME_DIR` and, when PAM's environment has them,
  `DBUS_SESSION_BUS_ADDRESS`, `XDG_DATA_HOME` and `XDG_CONFIG_HOME` reach the helper.
- **Where the program is.** `helper=PATH` on the module's lines names it; without it the module
  runs `/usr/bin/rivet-lockbox` (a package's place), or else `/usr/local/bin/rivet-lockbox`
  (install.sh's), whichever is installed.
- **Not as root, not for root.** The module drops to the person before running anything and
  checks it can't get root back; run by a non-root program (a test) it only runs the helper for
  that same person. It does nothing for root's own logins.
- **Password changes** (`pam_sm_chauthtok`, on `PAM_UPDATE_AUTHTOK`): with the old and new
  passwords, the module forks, drops to the person and runs `rivet-lockbox rewrap` with both on
  a pipe (separated by a zero byte), which seals the login collection again under a new data key
  and the new password if the old password opens it, keeping no backup the old one opens. If it doesn't
  (the keyring password was already different), or there's no old password (root ran `passwd
  bob`), it changes nothing; the next unlock prompt then says the keyring still uses the old
  password and offers to change it. The change makes a new data key, so a running daemon's key
  no longer opens the file: it reads the file fresh before each write, and when its key doesn't
  open it, it locks the collection, refuses that change, and the next use asks for the new
  password.
- **The lock screen.** Rivet Shell's lock screen checks the password with PAM as now; on
  success, if the login collection is locked, it passes the same password to
  `UnlockWithPassword`. No change to the lock screen's PAM stack.
- **Autologin and no PAM unlock.** The collection stays locked until something asks for a secret,
  which brings up the prompt. The prompt also offers the login password as the keyring password
  so the next real login unlocks it.

PAM configuration, added to `/etc/pam.d/greetd` (and any other login service the person wants,
such as `login` for the console):

```
-auth      optional  pam_rivet_lockbox.so
-session   optional  pam_rivet_lockbox.so
-password  optional  pam_rivet_lockbox.so
```

The module finds its program in `/usr/bin` or `/usr/local/bin`; `helper=PATH` after
`pam_rivet_lockbox.so` names it outright, and install.sh and `rivet-greeter --setup` write it
with the path they find. The leading `-` makes a missing module harmless. `/etc/pam.d/greetd` is greetd's file, so a
package doesn't rewrite it: Rivet Mixtape writes these lines when it builds the image, and
`rivet-greeter --setup` (already run with sudo) offers to add them. The guide says how to add
them by hand. Password changes go through `passwd` (`/etc/pam.d/passwd`), and the same line
goes there.

## Secret portal

`org.freedesktop.impl.portal.Secret`, `RetrieveSecret(handle, app_id, fd, options)`: the
daemon writes the app's own secret, 64 random bytes made on first use, to the descriptor. It's
kept as an item in the login collection with the attributes
`xdg:schema=org.rivetsoft.Lockbox.PortalSecret` and `app_id=<id>`, and shown in Settings as
the app's id. A locked login collection brings up the unlock prompt first, and a missing one is
made through the new-password prompt. Only the owner of `org.freedesktop.portal.Desktop` may
call it: the app id is what the portal vouches for, so anyone else naming one would get that
app's secret. libsecret inside the
sandbox then keeps the app's secrets in a file of its own, encrypted with that secret.

The backend's file, `rivet-lockbox.portal`, names the interface; softcore-portals.conf's line
becomes:

```
org.freedesktop.impl.portal.Secret=rivet-lockbox;gnome-keyring;oo7-portal;
```

GNOME Keyring and oo7 stay after it for a Softcore session without Rivet Lockbox. That line is
the only change to the file; APPS-530 owns the rest of it.

The `.portal` file has no `UseIn`, so in any other session xdg-desktop-portal uses Rivet Lockbox
only where its configuration names it. Its configuration is one file per session, found by the
desktop's name (`$XDG_CURRENT_DESKTOP`): `~/.config/xdg-desktop-portal/NAME-portals.conf` first,
then `/etc/xdg-desktop-portal/`, then `/usr/share/xdg-desktop-portal/`, and the first one found
is the whole configuration. A file of Rivet Lockbox's own with only the Secret line would
therefore take every other portal away from that session, so none is installed. Instead, copy
the session's file (for niri, `/usr/share/xdg-desktop-portal/niri-portals.conf`) to
`~/.config/xdg-desktop-portal/`, add this line under `[preferred]`, and log in again:

```
org.freedesktop.impl.portal.Secret=rivet-lockbox;gnome-keyring;
```

A session with no such file gets a new one with `[preferred]`, `default=gtk;` (or what the
session's portals use) and the line. install.sh prints these steps.

## Settings

A Passwords page in Rivet Shell's Settings, shown only when `rivet-lockbox` is installed:

- The saved passwords: label, app (from the `xdg:schema` or a known attribute such as
  `service`), collection, and when changed; a search field; Copy, which asks first and clears
  the clipboard after 30 seconds; Delete, which asks first. A locked collection shows Unlock.
- Change the keyring password (through the daemon's prompt, so the page never holds it).
- Lock when the screen locks; lock before suspend; lock after a time unused; Lock Now.
- When another keyring answers: who it is, and Import (below).

Settings never reads a secret itself. Copy asks the running shell (`rivet-shell msg keyring copy
ITEM`), which reads that one password through a plain Secret Service session (two of the
person's own processes on the session bus; the encrypted transport would guard nothing more
there), puts it on the clipboard with KDE's `x-kde-passwordManagerHint` type saying `secret`,
so no clipboard history keeps it, and takes it off again after 30 seconds if nothing was copied
over it. The shell holds the clipboard, so it stays after Settings closes.

## Moving over from another keyring

Through the Secret Service API only, as a client: nothing here reads or copies another keyring's
files or code.

- The daemon always holds its own name. When it starts and another program owns
  `org.freedesktop.secrets` (GNOME Keyring, KWallet with its Secret Service on, KeePassXC,
  oo7), it doesn't take the name; `Status` names the owner and Settings offers Import.
- It doesn't take a free name either while another keyring keeps passwords here and Rivet
  Lockbox has none of its own: GNOME Keyring's `keyrings` or KWallet's `kwalletd` folder in the
  data folder has its files (only that they're there is looked at), Rivet Lockbox's folder has
  no `.lockbox` file, and that keyring is running or the bus can start it. Otherwise a desktop
  that gains Rivet Lockbox (rivet-desktop's depends, say) would start it first at the next
  login, and the passwords apps saved before would seem gone. `Status` names that keyring,
  Settings offers Import, and Import asks the bus to start it if nothing has yet. The import
  makes the login collection, so from the next login on Rivet Lockbox takes the name when it's
  free. Files left by a keyring that's no longer installed don't count: nothing would answer.
- Import reads every collection the other keyring has (it will ask for its own password through
  its own prompt), and adds each item to Rivet Lockbox's login collection with its label,
  attributes, content type and secret. An item already here with the same attributes is skipped,
  so importing twice doesn't double anything. The count imported and skipped is reported.
- `rivet-lockbox import` and Settings' Import Passwords run it. Turning the other keyring
  off is left to the person for now (its units differ by distribution); the moment it leaves
  the bus, Rivet Lockbox takes the name. Offering `systemctl --user mask` of its units from
  Settings comes later.
- Tested against a real GNOME Keyring on a private bus, as a client only.
- KWallet only answers through the Secret Service when its Secret Service option is on; when it
  isn't, Import says so. Its own API is out of scope.

## Only one keyring

Two programs can't both answer `org.freedesktop.secrets`, and whichever starts first wins.

- The daemon asks for the name without queueing (`DO_NOT_QUEUE`), and on failure logs the
  owner and keeps serving only its own name. It never replaces another owner.
- D-Bus activation: the package ships a D-Bus service file for `org.rivetsoft.Lockbox1` only,
  not for `org.freedesktop.secrets`, so installing it beside GNOME Keyring never fights over
  activation (and no two packages ship the same file). It's started instead by its systemd user
  unit, `rivet-lockbox.service` (`Type=dbus`, `BusName=org.rivetsoft.Lockbox1`), wanted by
  `softcore-session.target` and, for other desktops, enabled by the person.
- `rivet-lockbox status` and `rivet-build doctor` say who answers and why.

## Session wiring

- systemd user unit (`apps/rivet-lockbox/data/rivet-lockbox.service`) with `LimitCORE=0`,
  `NoNewPrivileges`, `LockPersonality` and `RestrictAddressFamilies=AF_UNIX`. Not
  `ProtectSystem` or `PrivateTmp`, which a user unit gets only where unprivileged user
  namespaces are allowed (it would fail to start elsewhere), and not `MemoryDenyWriteExecute`,
  which the prompter inherits and a window's graphics driver may need to break.
- Softcore's session target wants it; Softcore and Rivet Shell need nothing else. No package
  can enable a user unit, so both installs ship the link
  `softcore-session.target.wants/rivet-lockbox.service` themselves; another desktop runs
  `systemctl --user enable --now rivet-lockbox`.
- Installed for everyone, as Rivet Greeter is, because the PAM module has to be
  (`system = true`, `SYSTEM=1`):
  - The pacman package `rivet-lockbox` (`utilities/lib/arch.sh`): the program,
    `/usr/lib/security/pam_rivet_lockbox.so`, the unit and its link, the D-Bus activation file
    and `rivet-lockbox.portal`, with `provides=('org.freedesktop.secrets')` and no `conflicts`.
    Its install note prints the PAM lines.
  - The release archive's `install.sh` (`apps/rivet-lockbox/install.sh`): the same files in
    `/usr/local` (the PAM module beside `pam_unix.so`), with the program's path written into the
    unit and the activation file; it prints the PAM lines (with `helper=`) and how to route the
    Secret portal to it outside Softcore. `--uninstall` takes the files away, and the folders
    it made once they're empty. `release-app.sh` builds the PAM module beside the program, for
    the same glibc.
  - `rivet-greeter --setup` offers to add the PAM lines to `/etc/pam.d/greetd` when the module
    is installed and the file doesn't name it: asked at a terminal, else only printed.
  - Rivet Manager and rivet-tui don't install it (the catalog lists it, held and `system`).
- Released as pre-releases on the alpha channel, `rivet-lockbox-vX.Y.Z`. `arch` in rivet.toml's
  target list, so the Arch workflow writes its PKGBUILD and builds it into [rivet] when it's
  released (`rivet-build arch-pkgbuild lockbox` then records the PKGBUILD in a pull request, as for
  every app), and `rivet-desktop` (1.3.0) depends on it. Until its first release, the
  repository keeps the rivet-desktop it has (arch.sh's `DESKTOP_WAITS`), so other apps' releases
  never publish one that depends on a package [rivet] doesn't have; that release's run builds
  both. Mixtape's package list and PAM lines (rivetsoft/rivet-mixtape) can only name a package
  [rivet] has, so they land after that first release.

## Where the code goes

| Piece | Path |
| --- | --- |
| The file format and crypto, no D-Bus | `crates/rivet-lockbox-store` |
| The daemon, its commands, the hand-off, the fallback prompt window | `apps/rivet-lockbox` |
| The PAM module (`cdylib`, libc only; empty outside Linux) | `crates/pam-rivet-lockbox`, built as `libpam_rivet_lockbox.so` and installed as `pam_rivet_lockbox.so` |
| The prompt and Passwords page | `apps/rivet-shell` |
| `rivet-xdg::keyring` | unchanged: it already uses `secret-tool` |

## Tests

- Unit tests: the format (round trips, every truncation and bit flip refused), key wrapping and
  re-wrapping, fingerprints, the transport (DH and AES against fixed vectors, and against
  libsecret below), sessions and prompts as state machines.
- Fuzzing of the format parser on stable Rust, as an ordinary test: tens of thousands of seeded
  mutations (changed bytes, cuts, extreme length fields, inserted and random bytes) through the
  parser and the opener, which must never panic and never open. Every single-bit change and
  every cut of a small file is checked too.
- Integration: the daemon on a private `dbus-daemon` with a temporary home, driven by
  `secret-tool` (store, lookup, search, clear, lock and unlock), Python's libsecret bindings
  (`gi.repository.Secret`: plain and encrypted sessions, collections, aliases, prompts with a
  scripted prompter), and `busctl` for the odd corners.
- Import: GNOME Keyring started on its own private bus and temporary home, filled with
  `secret-tool`, then imported.
- PAM (`apps/rivet-lockbox/tests/pam.rs`): `pam_start_confdir` (Linux-PAM 1.4 and later) with a
  stack from a temporary folder naming the module by path, and a small module compiled by the
  test standing in for pam_unix, so authenticate, open session and change password run for
  real without root: the first login makes and unlocks the login collection, later ones unlock
  it, a wrong password leaves it locked and the login still succeeds, a password change
  carries the keyring along (and one from a wrong old password doesn't), and a missing helper
  never stops a login. A real login through greetd on a disposable
  machine before it's released.

## Out of scope

- An SSH agent, a GPG agent, PKCS#11 and smart cards.
- Unlocking with a fingerprint, a security key or a TPM.
- Per-app access control for unsandboxed apps (see the threat model).
- KWallet's own API, and GNOME Keyring's private interfaces.
- Reading other keyrings' files.
- Syncing secrets to Burrow Bubble.
- A collection with no password (stored effectively in the clear).
