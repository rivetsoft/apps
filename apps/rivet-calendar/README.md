# Rivet Calendar

<!-- copy:lead -->
**See the meetings you want to skip.** Day, week, month or a list, with events that repeat. Google, Microsoft and CalDAV accounts in one window, kept as plain files on this computer.
<!-- /copy:lead -->

Your events show on Rivet Shell's panel calendar too.

![Rivet Calendar's month view, with four calendars](../../docs/screenshots/rivet-calendar-wide.png)

![An invitation in Rivet Calendar, with a Join button, Yes, Maybe and No, and who's coming](../../docs/screenshots/rivet-calendar-invite-wide.png)

- **Plain files.** Each calendar is a folder in `~/.local/share/rivet-calendar` with one `.ics`
  file per event, and its name and color in the files `displayname` and `color`. It's the
  layout vdirsyncer and khal use, so they share the same calendars.
- **Nothing lost.** An event made elsewhere keeps its alarms, attendees and anything else Rivet
  doesn't show when you change it here.
- **Details first.** Clicking an event shows when it is in words, how it repeats, its place,
  who's coming and their answers, and its notes with links that open. Edit changes it.
- **Answer invitations.** Invited on a Google, Microsoft or CalDAV account? Yes, Maybe and No in
  the details answer it, and the next sync sends your answer to the organizer. A CalDAV server
  that doesn't handle invitations keeps the answer without telling them.
  For a repeating event, choose This One or Every One; Every One is the default.
- **Join.** An event on Google Meet, Zoom, Microsoft Teams, Webex, Jitsi Meet, Whereby, GoTo
  Meeting or Amazon Chime has a Join button, Copy Link and its dial-in numbers. The service's
  joining instructions are folded away in the notes.
- **Repeating events.** Every day, weekday, week, month or year from the editor; a rule made in
  another program is kept as it is and said in words ("Monthly on the third Thursday"). Change
  or delete one occurrence, or all of them.
- **Search.** Ctrl+F or the toolbar's magnifier finds events in every calendar shown, by title,
  place, notes and who's invited: upcoming ones first, then earlier ones.
- **Reminders.** An event's reminders show as notifications, even with the window closed, with
  Snooze (10 minutes) and Dismiss; clicking one opens its event. The editor's Remind list sets
  one. Each reminder shows once, however many calendars have its event. Opening the window starts
  `rivet-calendar reminders` with your session (as a systemd user service where there is one), and
  turning reminders off on Preferences' General page stops it.
- **Subscriptions.** Subscribe to a feed (holidays, a shared calendar, any `webcal://` link)
  from + beside Calendars, or by opening the link with Rivet Calendar. It's kept as a calendar
  folder like the others, read-only, and read again every 6 hours. Opening an `.ics` file adds
  its events to a calendar you choose.
- **CalDAV accounts.** Nextcloud, Fastmail, iCloud (with an app password), Radicale and other
  CalDAV servers, from + beside Calendars. Each of the server's calendars is a folder here like
  the others, synced both ways every 5 minutes and soon after a change. When an event changed on
  both sides since the last sync, both changes are kept: a new time here and a new place there
  both stay, and when both changed the same thing, the event keeps the server's and this
  computer's version becomes a second event named "(conflict, this computer, the day)", which
  you keep or delete. Passwords are in the keyring.
- **Google and Microsoft.** Sign in in the browser and their calendars sync the same way
  (Google over CalDAV, Outlook and Microsoft 365 over Microsoft Graph), with Quick Sign-In for
  Google, or your own Google or Microsoft app.
- **Added once.** An account added here, in another Rivetsoft app or on the Accounts page of Rivet
  Manager or Rivet Shell's Settings is there for every Rivetsoft app, and removing it there removes
  it here ([docs/accounts.md](../../docs/accounts.md)).
- **On the panel.** Turn on the Calendar plugin in Rivet Shell's Settings, Plugins: days with
  events get a dot in the panel's calendar, and the chosen day's events are listed under it.
  Click one to open it here.
- **Burrow Bubble.** A Burrow Bubble server's calendars sync like any account's, signed in as this
  computer. Preferences, Burrow Bubble pairs the computer, adds the calendars, turns their sync
  on or off and chooses which calendars AI can read.
- **The menu and Preferences.** The toolbar's menu button adds calendars, subscriptions and
  accounts (as + beside Calendars does), switches views and opens Preferences: General,
  Accounts, Burrow Bubble and Keyboard. The view button at the right of the toolbar switches
  views too, and the foot of the sidebar says when your accounts last synced.
- **Keys.** T today, Left and Right back and on, D W M A for the views, N for a new event, Ctrl+F to search, Ctrl+,
  for Preferences, Esc to close a window.

```sh
cargo run -p rivet-calendar                 # the window
rivet-calendar list 14                      # the next fortnight in the terminal
rivet-calendar subscribe webcal://…/a.ics   # subscribe from the terminal
rivet-calendar refresh                      # read every subscription again now
rivet-calendar account add https://dav.example.org me   # a CalDAV account (password from input)
rivet-calendar account add google          # a Google account, signing in in the browser
rivet-calendar account add microsoft --client-id ID   # …Microsoft, as your own app
rivet-calendar sync                         # sync every server calendar now
rivet-calendar reminders                    # show reminders, with no window (the window starts it)
rivet-calendar mcp                          # tools for AI assistants, no window
rivet-calendar --date 2026-12-24            # the window on a day
utilities/rivet-dev install calendar        # into ~/.local/bin and the app launcher
```

`rivet-calendar mcp` is a tool server for AI assistants (MCP, over standard input and output):
list events, add an event and change one. It opens no window, so it works with no display. A
calendar whose server keeps it from AI is left out, and subscriptions can't be changed.

`rivet-calendar mcp --all` also offers the tools of your other Rivetsoft apps that have them. The AI
Tools page in Preferences has a switch for each tool and for Ask first, and it copies the lines your
AI app's settings need.

Checks: `rivet-calendar --screenshot out.png` draws sample calendars around today, never your
own. `RIVET_CALENDAR_VIEW=day|week|month|agenda` picks the view, `RIVET_CALENDAR_EDIT=1` opens
the editor on today's first event, `RIVET_CALENDAR_DETAILS=meet|meet-html|teams|zoom|plain` puts
a sample meeting in Work today and opens its details (with `RIVET_CALENDAR_EDIT=1`, its editor), `RIVET_CALENDAR_SUBSCRIBE=1` the subscribe dialog, `RIVET_CALENDAR_ACCOUNT=1` the add-account dialog (`=google`, `=microsoft`, `=google-own`
for the others).

Release builds are given Rivetsoft's client IDs as `RIVET_GOOGLE_CLIENT_ID`,
`RIVET_GOOGLE_CLIENT_SECRET` and `RIVET_MICROSOFT_CLIENT_ID` when they're compiled (or from
`keys.env`, never committed); a build without them asks for your own.
