# Rivet Contacts

<!-- copy:lead -->
**Find out which Dave that was.** Everyone you write to and meet, in plain vCard files. Finds duplicates and merges them, and Rivet Mail and Rivet Calendar suggest addresses from the same book.
<!-- /copy:lead -->

**Early alpha**, held back from release: build it from source. Syncing with a CardDAV server,
Google or Microsoft is new and has only been tested against stand-in servers. Not there yet:
Burrow Bubble address books, and the later history of being in touch.
[docs/contacts.md](../../docs/contacts.md) is the design and the plan.

![Rivet Contacts with a contact open](../../docs/screenshots/rivet-contacts-wide-light.png)

- **Address books.** Each one is a folder of `.vcf` files in `~/.local/share/rivet-contacts`,
  the layout khard and vdirsyncer use, so either can share the folders. A card is read and
  written without dropping a field Rivet does not show.
- **The window.** Address books and groups in the sidebar, a list with search and a letter
  jump, and the contact: name, email, phone, address, birthday, organization, notes and a photo.
- **Opening someone.** An email starts a new message in Rivet Mail when it is installed, and
  otherwise in the mail app already set. A phone number and an address open in the app set
  for them.
- **Accounts.** Google, Microsoft, iCloud, Fastmail and any CardDAV server, synced both ways.
  An account added once, here, in another Rivetsoft app or on the Accounts page, is there for every
  Rivetsoft app ([docs/accounts.md](../../docs/accounts.md)).
- **Import and export.** A `.vcf` file, one contact or many.
- **Duplicates.** Find two contacts that share an email or a phone, and merge them. Both sides'
  emails, phones and notes are kept.
- **On Rivet Shell's panel.** Turn on Contacts in Settings, Plugins. People are listed under
  @contacts, and choosing one opens them here. Rivet Mail and Rivet Calendar suggest the same
  people as an address is typed.

```sh
cargo run -p rivet-contacts          # the window
rivet-contacts people.vcf            # open, and import that file
```

Keys: Ctrl+N for a new contact, J and K or the arrows to move, Escape to go back and Ctrl+Shift+P for Quick Actions; F1 lists the rest. Every key but Escape can be changed on the Keyboard page in Preferences.
