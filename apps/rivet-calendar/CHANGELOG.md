# Changelog

## Unreleased

- Rivet Cloud, the server you host yourself, is early and not released yet: the features below that use it need a server built from source or its edge image.
- **Rivet Cloud accounts**: pair this computer with your own Rivet Cloud server on the Rivet Cloud
  page of Preferences, or with Add a Rivet Cloud Account… in the + menu, and your calendars stay on
  the server, synced both ways, with no password. Calendars shared with you arrive each time it
  syncs. Sync calendars turns the account's sync off or on while your other accounts keep syncing,
  and the same page chooses which calendars AI can read; they start hidden from AI. A cloud icon in
  the toolbar shows how the last sync went, with Sync Now. If the server moves, Change Server
  Address… keeps the pairing, and Forget This Server… works even when the old server is gone.
- **Text fields stand out.** In Modern, the editor's fields have an outline, so they're easy to see on a light window.
- **The month grid from the keyboard**: Tab lands on a day, the arrow keys move between days, and
  Enter opens that day's first event. Each event is a Tab stop too, and Enter opens it.
- **Sync problems along the bottom.** When an account can't sync, its calendars share one line: what happened, the server's words beside it, and Sign In Again or Retry. Dismiss hides the line.
- **Google accounts in builds from GitHub.** An account signed in to Google keeps working after an
  update installed from GitHub, including an edge build.
- **Import Events…** in the + menu beside Calendars adds the events of a calendar file (.ics)
  through the desktop's file picker.
- **Modern or Retro**: Rivet Calendar follows the desktop's style, chosen in Rivet Shell's settings.
  Retro draws events in the week and day views as solid blocks, and the quick panel, menus and
  buttons, with square 4 px corners, quiet ink outlines and hard shadows, as on Rivet's website,
  with full ink for what you choose, press or point at. Today is a square sticker, and Calendars and
  the agenda's days are headed by tags. For full ink everywhere, set Retro to Loud on the Appearance
  page of Rivet Shell's settings.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.

## 0.1.1

- The panel's Calendar plugin and the window sit idle when nothing changes: a store of tens of
  thousands of events no longer costs a steady few percent of a core. Events saved by another
  program still show within seconds, and one edited in place within five minutes.

## 0.1.0

- **Rivet Calendar, a new app**: your events by month, week, day or as a list, kept in plain
  `.ics` folders that vdirsyncer and khal share. Make, change and delete events, whole-day and
  repeating ones too, and change a single occurrence or all of them.
- Calendars in the sidebar: click one to show or hide it, right-click to rename or recolor it,
  and + to make another. A small month there marks the days with events.
- **On Rivet Shell's panel**: turn on the Calendar plugin and the panel's calendar marks the
  days with events and lists the chosen day's; click one to open it here.
- `rivet-calendar list` prints the next days' events in the terminal.
- **Subscriptions**: subscribe to a calendar feed (holidays, a team's shared calendar, a
  `webcal://` link) from + beside Calendars. It's read again every 6 hours, while the window
  or the panel's Calendar plugin runs; right-click it to refresh now or unsubscribe.
- Open a `webcal://` link or an `.ics` file with Rivet Calendar to subscribe to it, or to add
  its events to a calendar of yours.
- Right-click a calendar to move it to the Trash (it can be put back from there).
- **CalDAV accounts**: add Nextcloud, Fastmail, iCloud, Radicale or another CalDAV server from
  + beside Calendars. Its calendars sync both ways, every 5 minutes and a few seconds after you
  change something; when an event changed on both sides, the server's is kept. The password is
  kept in your keyring. Right-click one of its calendars to sync now or remove the account.
- **Google and Microsoft accounts**: + beside Calendars, then Add a Google Account or Add a
  Microsoft Account, and sign in in your browser. Their calendars sync both ways like a CalDAV
  account's; calendars shared with you to look at stay read-only. You can sign in with a client
  ID you registered yourself instead of Rivet's.
- An event that's in more than one calendar (a meeting in several colleagues' calendars) shows
  once, marked in each calendar's color; point at it to see which calendars it's in. The
  panel's calendar lists it once too.
- Large calendars (tens of thousands of events) open without freezing the window: they're read
  in the background, and the views stay quick while a sync is bringing events down.
