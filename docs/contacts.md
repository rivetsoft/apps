# Rivet Contacts

Rivet Contacts is the address book: people you write to and meet, kept as vCard files on this
computer. Rivet Mail and Rivet Calendar read the same files when they suggest an address or an
invitee. It is early alpha and held back from release. Build it with `cargo build -p rivet-contacts`.

This page is the design. The first pass is a contact manager. The later passes are sync, then a
personal CRM that Burrow Bubble can hold. The CRM itself, cloud sync, and signing in to a real
account are not in the first pass.

## On disk

`~/.local/share/rivet-contacts` is a folder of address books. Each address book is a folder of
`.vcf` files, one contact each, with `displayname` and `color` beside them. That is the vdir
layout khard and vdirsyncer use, the same idea as Rivet Calendar's `.ics` folders, so either
program can share the folders.

A card is vCard 3.0 or 4.0. Rivet reads both and writes a card back in the version it was read
in. A new contact is 3.0, which those programs and the CardDAV servers people already use both
accept. A field Rivet does not show (a server's own property, a custom label grouped with a
phone, an anniversary) is kept and written back unchanged.

Groups in the sidebar are the `CATEGORIES` on contacts, which is how khard names a group. A
card with `KIND:group` is kept and listed as a group, not as a person.

Accounts live in `~/.config/rivet-contacts/accounts` in the same shape as
`~/.config/rivet-calendar/accounts`: an id, a URL, a user, a name, and `kind=google`,
`kind=microsoft` or `kind=burrow-bubble`. A CardDAV password stays in the keyring
(`service=rivet-contacts account=ID`); a Google or Microsoft account has no secret of its own
and uses the shared sign-in (see Sync).

## Sync

An address book on a server is a folder like any other, with `.rivet-carddav` beside the
cards: the account, the address book's address (or Google's or Microsoft's API), and for each
file the server's id for it, its version there (an ETag or change key) and a hash of the file
as it was when the two last matched. `.rivet-synced` holds each file as it was then. A sync
brings down what changed on the server, sends what changed here, and deletes on each side what
was deleted on the other. When both sides changed the same contact, the two are merged field
by field against the `.rivet-synced` copy: a change to one field here and to another there both
stay, and an email or phone added on each side are both kept. When both changed the same field,
the server's value is kept and this computer's version becomes a second contact, named
`NAME (conflict, COMPUTER, DATE)` with `X-RIVET-CONFLICT-OF` pointing at the first. Rivet
Calendar's events follow the same rules.

`rivet-card`'s `sync` module is the engine; `carddav`, `google` and `graph` are each server's
side of it. CardDAV keeps the card as it is. Google (the People API) and Microsoft (Graph's
contacts) hold JSON with fewer fields: names, nickname, emails, phones, addresses,
organization and title, birthday and notes go both ways, and anything else (a photo, another
program's property, the UID a card was made with) stays on this computer's card and isn't
sent. Microsoft has one field for each kind of address and phone, so a fourth address doesn't
reach it.

Rivet Contacts syncs every five minutes while its window is open, and on Sync Now.
`rivet-contacts sync` does the same from a terminal, and `rivet-contacts account` lists, adds
and removes accounts. Accounts… in the menu adds a CardDAV server or a Google or Microsoft
account.

The sync is tested against stand-in servers in `crates/rivet-card/src/sync_tests.rs`: two
computers sharing one address book through CardDAV, Google and Microsoft, each changing the
same contact, with no change lost. It has not been run against a real account yet.

## The window

The toolbar and the sidebar are one surface, and the list and the contact are set into it, as
in Rivet Files.

- **Sidebar.** All Contacts, then the address books, then the groups. A narrow window hides it.
- **List.** Search, and a letter jump down the right edge.
- **Contact.** Name, emails, phones, addresses, birthday, organization, job title, notes and a
  photo. An email opens a new message in Rivet Mail when it is installed, and otherwise in the
  mail app the desktop uses. A phone number and an address open with the desktop's handler.
- **Editor.** The same fields, plus import and export of a `.vcf` file.

Screenshot runs use `--screenshot` and `RIVET_SHOT_SIZE`, `RIVET_CONTACTS_THEME=light|dark`,
`RIVET_CONTACTS_EMPTY=1`, `RIVET_CONTACTS_SELECT=1` and `RIVET_CONTACTS_EDIT=1`. They draw
sample people, never the person's own.

## What the other apps use

Mail and Calendar do not talk to the Contacts window. They call `rivet-card`, the crate with no
interface, and `Store::suggest` returns a name and an email. The shell plugin is the Contacts
program (`rivet-contacts shell-plugin`), with `@contacts` in the launcher. Choosing a person
opens them in the window.

## Phased plan

1. **This pass.** The `rivet-card` crate and the Rivet Contacts window: vCard read and write,
   search, merging duplicates, photos, import and export. No accounts, no sync.
2. **Hooks.** Rivet Mail suggests addresses in To. Rivet Calendar suggests invitees. The shell
   plugin lists people under `@contacts`. If one of those grows past a small change, it is its
   own pull request.
3. **Sync.** CardDAV, Google People and Microsoft Graph, both ways, into the same folders.
   A change on both sides is merged field by field against `.rivet-synced`, and a field both
   sides changed becomes a second contact, as calendars already do. `.rivet-carddav` in the
   folder records the server and each file's state, as `.rivet-caldav` does.

   Sign-in is not a second account. It uses the sign-in Calendar or Mail already kept in
   `~/.config/rivet-accounts/sign-ins`, tokens in the keyring. The request adds the contacts
   scopes to that grant:

   - Google People: `https://www.googleapis.com/auth/contacts`, with `include_granted_scopes`,
     so the token still serves Calendar and Mail.
   - Microsoft Graph: `Contacts.ReadWrite`, asked together with the scopes already granted.
     Microsoft's token is only what the latest request named, so asking for contacts alone
     would drop Calendar and Mail. `Service::incremental` in `rivet-accounts` is that union.

   `signins::grow` does this: Accounts… lists the sign-ins Calendar and Mail keep, and adding
   one opens the browser only when its grant doesn't reach contacts yet. A CardDAV server uses
   a password, the same way a CalDAV account does. Burrow Bubble's pairing comes with step 4.

4. **Burrow Bubble holds the address books.** The server already speaks CardDAV at `/dav`. This
   pass adds address books beside the calendars: the same vdir folders, synced through the
   CardDAV account above, signed in as the computer's pairing. The phone's address book reads
   the same folders. No second store.

5. **A personal CRM.** Still the same contacts. What is added is the history of being in touch,
   and a reminder when it has been a while:

   - **Mail** contributes the conversations with that address: the last message, and that one
     was sent or received. It does not copy the mail. It records a date and a subject the
     person can open in Rivet Mail.
   - **Calendar** contributes the events that person was invited to.
   - **Recap** contributes the meetings recorded on this computer where that person was named
     in the notes.
   - A reminder is a date on the contact ("write to Ada in June"), shown in the window and, later,
     on the panel. It is not a calendar event unless the person asks to make one.

   The history is a plain file beside the address book, not a field stuffed into the vCard, so
   khard and vdirsyncer still see a normal card. Burrow Bubble holds that file too, once the
   address books sync, so the phone shows the same history. None of this is built yet.
