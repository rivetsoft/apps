# Changelog

## Unreleased

- **When your Rivet Cloud server moves.** A Rivet Cloud account's menu has Change Server Address…: type the server's new
  address and this computer checks it's the same server, then uses it, staying paired and
  sending nothing again. Its calendars carry on syncing at the new address. When the server sends requests on to a new address, you're
  offered the switch instead of it being followed quietly, and a plain http address is flagged.
- **Rivet Cloud accounts.** Add a Rivet Cloud Account, in the calendars' + menu, keeps your
  calendars on your own Rivet Cloud server, synced both ways. It signs in as this computer's
  pairing with the server, so there's no password; a computer that isn't paired yet is paired there
  with a code. Rivet Cloud is early software, and nothing changes until you add the account.
- **Text fields stand out.** In Modern, the editor's fields have an outline, so they're easy to see on a light window.
- In the Retro style, outlines are a stronger version of the text color, tinted by your colors, instead of gray: bright in dark mode and deep in light mode.
- **The month grid from the keyboard**: Tab lands on a day, the arrow keys move between days, and
  Enter opens that day's first event. Each event is a Tab stop too, and Enter opens it.
- **Sync problems along the bottom.** When an account can't sync, its calendars share one line: what happened, the server's words beside it, and Sign In Again or Retry. Dismiss hides the line.
- **Google accounts in builds from GitHub.** An account signed in to Google keeps working after an
  update installed from GitHub, including an edge build.
- In the Retro style, the quick panel, in-app windows and menus have square 4 px corners and ink outlines, like the rest of the desktop.
- **Import Events…** in the + menu beside Calendars adds the events of a calendar file (.ics)
  through the desktop's file picker.
- **Modern or Retro**: Calendar follows the desktop's style, chosen in Rivet Shell's settings. Retro draws windows, menus and controls with ink outlines and hard shadows, as on Rivet's
  website, with 4 px corners on buttons and selected items in solid colors outlined in ink.
- **Retro, all the way through**: in the Retro style, events in the week and day views are
  solid, with square 4 px corners, ink outlines and hard shadows; today is a square sticker,
  whole-day events and calendar colors get ink outlines, the arrows
  use Rivet's own symbols, and Calendars and the agenda's days are headed by tags, like the
  rest of the desktop.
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
