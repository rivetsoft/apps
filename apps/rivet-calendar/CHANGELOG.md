# Changelog

## 0.8.0

- **One line for the AI tools in Rivetsoft's apps.** `rivet-calendar mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Preferences copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.
- **Your comments stay put.** Rivet Calendar keeps the comments and blank lines you write in its settings file while it's closed. Saving used to throw them out.
- **No false crash window.** Rivet Calendar no longer says it closed unexpectedly when its `--help` or `--version` output isn't read, as in `rivet-calendar --help | true`.

## 0.7.3

- The style choice in Preferences wraps onto a second row in a narrow window instead of being cut off.
- **A screen reader reads an event's notes.** The notes and the joining details in an event's window read as their text instead of a nameless control.
- In Aged Beige, the search field is sunk into the window like the style's other fields, where it was a flat box with a soft shadow.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- In Aged Beige, the close button of Preferences rises like the style's other flat buttons when pointed at and presses in while held, where it lit up as a red disc.
- In Preferences, Weeks start on and Times are each one control with the chosen option lit, as Light or dark is on the Appearance page, where each option was a word of its own.
- **From Rivetsoft.** The About page in Preferences now says who the app is from.
- **Rivetsoft's apps.** The accounts hint now calls the whole set of apps by that name.
- The empty Online Accounts page now reads the same wherever it shows.

## 0.7.2

Sign-ins got tougher and links got pickier. The meetings, sadly, are still on.

- A link in an event opens only when it is a web page, a mail address, a phone number or a place.
- A link Calendar doesn't open now says so along the bottom.
- Signing in to Google or Microsoft in the browser waits on a port no other program on the computer shares, and reads only a short request from whatever connects to it. A request that starts on https is never sent on to plain http.

## 0.7.1

Long dates fit in search results now, so you know which meeting to skip.

- Search results no longer cut off a long date and its time in a narrow window.
- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.

## 0.7.0

Your meetings, now available in Aged Beige. They're still meetings.

- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.
- In Aged Beige, text on a selected row or button uses the selection's own color, so it stays readable on the accent.

## 0.6.0

Calendar now nags you about the meetings you'd rather skip, finds the ones you forgot, and lets you say No to the rest.

- **Reminders.** An event's reminders show as notifications, even when Calendar is closed, with Snooze (10 minutes) and Dismiss. Click one to open its event. Each shows once, even when the event is in two calendars or the computer restarts. The editor's new Remind list sets one: when it starts, minutes, an hour or a day before, or for an all-day event, 9:00 on the day or the day before. Microsoft calendars sync it both ways. Turn reminders off on Preferences' General page.
- **Search.** Ctrl+F, or the magnifier in the toolbar, searches every calendar shown by title, place, notes and who's invited. Upcoming events come first, then earlier ones, each once at its next (or last) time. The arrow keys and Enter, or a click, open one on its day. Esc empties the box, then closes it.
- **Answer invitations.** An event you're invited to on a Google, Microsoft or CalDAV account shows Going? with Yes, Maybe and No in its details. Your answer is saved to the event and sent with the next sync: Microsoft and Google tell the organizer, as do CalDAV servers that handle invitations, such as Nextcloud, Fastmail and iCloud. For a repeating event, choose This One or Every One; Every One is the default.
- **Deleted stays deleted.** An event you delete on your phone, the web or another computer no longer comes back after Calendar syncs.
- When Google's or Microsoft's sign-in server is busy, Calendar tries again in 5 minutes instead of asking you to sign in again.
- **Saving an event leaves its copies in other calendars alone.** An invitation that sits in several calendars is no longer removed from the others when you save one.
- **Moving a repeating event keeps its history.** Occurrences you deleted or changed stay that way, and moving the series to another calendar takes all of it.
- **Repeats hold up around clock changes**, and events that list their dates one by one, or use Windows time zone names, now show up.
- **One event a server refuses no longer stops the whole sync**, and editing an event on a Microsoft calendar leaves its formatted notes alone unless you change them.
- **Typed times are read more carefully.** "9時" no longer crashes the app, 14pm is refused, and years need four digits.
- **More keys.** Ctrl+S saves an event, Ctrl+W closes the window, Delete deletes the open event and F5 syncs. A crowded all-day row in the week says how many more there are, and Invite is hidden on Microsoft calendars, since Calendar can't send invitations through Microsoft yet.
- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.

## 0.5.0

The meetings you'd rather skip, now in six more languages.

- **Rivet Calendar speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese.** It follows your system's language (`LANG`), with English for anything not translated yet. Days, months and repeats are written your language's way ("Wöchentlich am Dienstag", "21–27 décembre 2026"), and so are the errors a calendar's server gives. The first translations were drafted by machine and are waiting for native speakers to review them.
- **A FreeBSD download (alpha).** Releases now carry an x86_64 archive for FreeBSD 15 beside the Linux downloads, with the same `install.sh`.

## 0.4.0

For the meetings you can't skip: click one to see who's coming, and join it right from there. Plus keys you can change, and Glass.

- **Details first.** Clicking an event opens its details instead of the editor: when it is in words ("Thu, Dec 18 · 8:45–9:00 AM"), how it repeats ("Weekly on Thursday"), its calendar and place, the people on it with who accepted, declined, said maybe or hasn't replied, and its notes with working links. Edit (or E) opens the editor, and Cancel comes back to the details.
- **Join.** An event on Google Meet, Zoom, Microsoft Teams, Webex, Jitsi Meet, Whereby, GoTo Meeting or Amazon Chime has a Join button, with Copy Link and its dial-in numbers ready to call. The service's block of joining instructions is folded away under Show Joining Details; the notes themselves are left as they are.
- **Notes Google writes as HTML** show as formatted text, not tags.
- **Microsoft calendars bring down who's invited**, their answers and the Teams meeting.
- **A tidier editor.** The Invite field shows people as chips, with addresses from Contacts suggested as you type, and keeps the answers of people still invited when you save. A repeat the editor doesn't offer is said in words instead of "Custom", This One and Every One sit beside Save, and long notes scroll in their box so Save stays in view.
- **Your own keys.** Preferences' Keyboard page lists every action with its keys, and any of them can be changed: click a row and press the new keys. Reset puts one back, Reset All puts them all back, and the menus, the toolbar's tips and Quick Actions show the keys you chose.
- **J goes later and K earlier**, as in Rivet Mail and Contacts. They ran the other way before: J went earlier and K later. Left and Right still go earlier and later, and the Keyboard page can swap J and K back.
- **Ctrl+Q quits, F9 shows or hides the sidebar**, and Ctrl+Shift+P opens Quick Actions, which runs any action by its name. F1 or Ctrl+? opens the Keyboard page.
- **The File menu shows Ctrl+N for New Event**, beside N. Earlier and Later are in the View menu.
- **Ctrl+, and Ctrl+M work while a field has the keyboard too**, and keys with Ctrl no longer fire when Shift is held too.
- **Add an account once and every Rivet app can use it.** Add Account offers the accounts already on this computer first, then Google, Microsoft, iCloud, Yahoo, Fastmail and any CalDAV server.
- **Sign in to Google with Quick Sign-In or your own app**, and to Microsoft with your own app (its client ID, set up once for every Rivet app). iCloud, Yahoo and Fastmail take an app password.
- **An account removed in another Rivet app**, or on the Accounts page, is removed here too.
- **Glass** is a third style beside Modern and Retro: the window shows the desktop behind it, blurred, and Clarity, Blur, Tint and Edge adjust it for every Rivet app. Where the desktop can't blur behind windows, Glass stays mostly solid.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder. The Notes box has rounded corners instead of being drawn as an oval.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels such as "Alpha" and "Edge" are soft round tags with no outline.
- **Secondary text is easier to read.** Hints, subtitles and other quieter text now reach 4.5 to 1 contrast (WCAG AA) on every surface in Modern and Retro, in light and dark. In dark mode without a desktop color scheme, the main text is brighter too.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.
- **Fewer crashes and stalls.** A calendar file or CalDAV answer nested far deeper than any real one is cut short instead of crashing Calendar, and an event that repeats every few seconds or minutes from long ago no longer slows the calendar down. On X11 without libxkbcommon-x11, the app stops at start with the command that installs it, instead of crashing.

## 0.3.0

Rivet Calendar now looks like Rivet Files, so at least something about your meetings looks good.

- **A window like Rivet Files'.** The toolbar and the sidebar are one surface, with the days set into it on rounded corners, and the toolbar has Files' height and buttons.
- **A toolbar in groups.** The menu, the sidebar's switch, Today and the arrows are at the left, the view and New Event at the right, and the month, week or day shown sits in the middle. In a narrow window the title takes a shorter form, then Today becomes an icon, so nothing is cut off.
- **The views in one menu.** Day, Week, Month and Agenda are one button that shows the view you're on. D, W, M and A still switch views.
- **New Event as an icon.** It's the + at the right of the toolbar, and N still makes an event.
- **Sync at the foot of the sidebar.** It says when your accounts last synced, shows when they're syncing and when they couldn't, and its button syncs now. With the sidebar hidden, a bar at the bottom shows syncing and problems.
- **Move an account to Burrow Bubble.** Right-click a calendar of a Google, Microsoft or CalDAV account and choose Move to Burrow Bubble. The server keeps the sign-in and syncs the calendars, even when Rivet Calendar isn't open. The account leaves this computer. Add a Burrow Bubble account to see its calendars here again.
- **Invite** on an event suggests people from Rivet Contacts, and the ones chosen are kept on the event.
- **Preferences looks like Rivet Shell's Settings.** The sidebar runs the window's full height, and each page has its title and a line on what it's for at its top.
- **The menu at the right of the toolbar.** Its File, Accounts and View menus are the ones a menu bar shows. Turn the menu bar on with Ctrl+M or View > Menu Bar, and Rivet Shell's App Menu shows them on the panel.
- **Appearance and About pages in Preferences.** Appearance has the style, light or dark, the accent and the text size, as in the other apps. General keeps the days and times.
- **Questions in one frame.** Deleting an event, moving a calendar to the Trash, unsubscribing and removing an account ask in the same dialog as the other Rivet apps. Return never deletes; Esc keeps things as they are.
- **Drop an .ics file on the window** to add its events to a calendar.
- **One window.** Opening an .ics file, a webcal:// link or a day while Rivet Calendar is open hands it to the open window.
- **A note after a crash.** The next start shows what happened and how to report it.
- **The shared sidebar.** Calendars' rows, check boxes and the selected day look as they do in the other apps, and the sidebar is as wide as theirs.
- **A Help menu**, with Keyboard Shortcuts and About Rivet Calendar, as the other apps have, on the menu bar, the menu button and a panel's App Menu.
- **Preferences** in the View menu drops its ellipsis, as in the other apps.
- **AI Tools in Preferences.** A new page lists what AI assistants can do in Rivet Calendar. You can turn assistants off, turn single tools off, and choose whether a change waits for your OK (on by default).
- **The tools have the app's name in front.** For an AI program connected to `rivet-calendar mcp`, the tools are now `calendar_list_events`, `calendar_add_event` and `calendar_change_event` (they were `list_events`, `add_event` and `change_event`).
- **A Modern icon.** The app has a cleaner Modern icon beside its Retro one. The window, About and the launcher show the one for your style and change when it does.
- **Rivet Cloud is now Burrow Bubble.** Its page in Preferences and its account type have the new name. This computer's pairing and a Rivet Cloud account carry over, so there's nothing to pair or add again.

## 0.2.0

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
- **Calendars shared to read stay read only.** A calendar someone shared with you only to read, on Rivet Cloud or another CalDAV server, is added read only, so a change can't be made here and then refused by the server.
- Preferences and the other windows inside Rivet Calendar stand out from the app behind them in every color scheme.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.
- **Your desktop's colors on the web.** While this computer is paired with Rivet Cloud, Rivet Calendar sends the desktop's colors to your server when they change, so the web app and your phone can follow them (Preferences, Look, "Follow NAME's Desktop"). Only the colors are sent, and nothing is sent from a computer that isn't paired.
- **Tools for AI assistants.** `rivet-calendar mcp` lets an assistant list your events, add an event and change one, with no window open. A calendar its server keeps from AI is left out.
- **A change made on two devices is no longer lost.** When an event changed here and on the server since the last sync, Calendar used to keep the server's version and drop yours. Now both changes stay when they're to different things, such as a new time here and a new place there. When both changed the same thing, the event keeps the server's and your version becomes a second event named for this computer and the day, like "Dentist (conflict, Laptop, 2026-12-04)", for you to keep or delete. This covers Rivet Cloud, CalDAV, Google and Microsoft accounts.
- **A menu, and Preferences.** The toolbar has a menu button with everything the + beside Calendars adds (a calendar, a subscription, events from a file, an account of each kind), the views, Sync Now and Preferences (Ctrl+,). Preferences has General (light or dark, the day weeks start on, 14:00 or 2 PM times, the sidebar), Accounts (every account with how it's doing, Sign In Again, remove and add) and Keyboard.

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
