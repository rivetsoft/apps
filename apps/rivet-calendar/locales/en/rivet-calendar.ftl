### Rivet Calendar, the calendar app (apps/rivet-calendar). An event is something on the calendar; a feed or subscription is a calendar read from a web address. English is the source.

## The command line: rivet-calendar --help, and what it prints. Keep the commands, their options and the words in capitals (DAY, UID, URL, NAME…) as they are; the descriptions are lined up after them by the program. A description of several lines keeps its line breaks.

# The first line of --help.
help-title = Rivet Calendar: your events by day, week or month, from plain folders or online accounts
help-usage = Usage:
help-desktop-entry = Add Rivet Calendar to the app launcher (for this user)
help-help = This help
help-version = The version
# After --install-desktop-entry. $path is the launcher entry it wrote.
cli-added = Added { $path }
help-open = Open the window on today
# After "--date 2026-11-24": the window opens on that day instead.
help-date = …on that day
help-event = …with that event open
help-webcal = Open the window, asking to subscribe to that feed
help-file = Open the window, asking which calendar to add its events to
help-list = Print the events of the next DAYS days (7 if not given)
help-subscribe = Subscribe to a calendar feed (webcal:// or https://)
help-refresh = Read every subscribed feed again now
help-account-add = Add a CalDAV account (the password is read from input)
# Three lines.
help-account-sign-in =
    Add a Google or Microsoft account, signing in through the
    browser; with your own client ID (a Google client
    secret is then read from input)
help-accounts = The accounts
help-account-remove = Remove one (its calendars here go to the Trash)
help-sync = Sync every calendar on a server now
help-reminders = Show events' reminders as notifications, with no window (the window starts this)
help-shell-plugin = Run as Rivet Shell's Calendar plugin (the shell starts this)
# Two lines.
help-mcp =
    Serve the calendars to AI assistants as tools, over standard
    input and output (MCP)
# The last lines of --help. Keep the folder, the program names and displayname and color, which are file names.
help-folders =
    Each calendar is a folder of .ics files in ~/.local/share/rivet-calendar (the layout
    vdirsyncer and khal use), with its name and color in displayname and color.
    Subscriptions are read again every 6 hours while the window or the panel's plugin runs.

## Errors on the command line, after "rivet-calendar: ". Clauses in lower case. $error is the system's reason.

error-no-program = couldn't find this program: { $error }
# $path is a file.
error-write = couldn't write { $path }: { $error }
error-window = couldn't open the window: { $error }

## What the commands print. Lines after "rivet-calendar: " are lower case.

cli-subscribe-what = subscribe to what? (rivet-calendar subscribe URL [NAME])
# $path is the calendar's folder.
cli-subscribed = Subscribed: { $path }
# Asked for on the terminal; the program adds ": ".
cli-client-secret = Client secret
# The same. $user is a user name.
cli-password-for = Password for { $user }
# $provider is Google or Microsoft.
cli-sign-in = Sign in to { $provider } in the browser that opens.
cli-account-add-usage = account add URL USER [NAME] (the password is read from input)
cli-account-remove-usage = account remove ID (rivet-calendar account list)
# A line of "rivet-calendar account list". Keep the two spaces after $id.
cli-account-signed-in = { $id }  { $name } ({ $user } at { $provider })
cli-account-own-client = { $id }  { $name } ({ $user } at { $provider }, own client ID)
# $url is the server.
cli-account-password = { $id }  { $name } ({ $user } at { $url })
# After "rivet-calendar sync": how many events came down, went up and were removed.
cli-synced = { $down } down, { $up } up, { $removed } removed
cli-merged = { $merged } changed in two places and merged, { $copies } kept as conflict copies
# In "rivet-calendar list", in place of an event's times. Lower case.
cli-all-day = all day

## Counts.

events-count = { $count ->
    [one] { $count } event
   *[other] { $count } events
}
calendars-count = { $count ->
    [one] { $count } calendar
   *[other] { $count } calendars
}
# After an account is added, here or on the command line.
added-calendars = { $count ->
    [one] Added { $count } calendar
   *[other] Added { $count } calendars
}
# How long ago a feed was updated or a sync ran. Short.
ago-now = a moment ago
# $count is 1 to 59.
ago-minutes = { $count } min ago
# $count is 1 to 23.
ago-hours = { $count } h ago
ago-days = { $count ->
    [one] { $count } day ago
   *[other] { $count } days ago
}

## Dates in the toolbar's title. $from and $to are days of the month (numbers), $month a month's name and $year the year. Days and months in full come from rivet-cal.

# A week within one month: "15–21 December 2025".
week-in-month = { $from }–{ $to } { $month } { $year }
# The same in a narrow window: "15–21 Dec".
week-in-month-short = { $from }–{ $to } { $month }
# A week across two months: "29 Dec – 4 Jan 2026". $from and $to are dates.
range = { $from } – { $to }

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = File
menu-edit = Edit
menu-view = View
menu-help = Help
# The toolbar button that opens the menus when the menu bar is hidden (its tooltip, and for screen readers).
menu-button = Menu
menu-accounts = Accounts
menu-add-account = Add an Account…
menu-add-google = Add a Google Account…
menu-add-microsoft = Add a Microsoft Account…
menu-add-bubble = Add a Burrow Bubble Account…

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

# Also the toolbar's + and the editor's title for a new event.
action-new_event = New Event
action-new_calendar = New Calendar…
# A feed is a calendar read from a web address.
action-subscribe = Subscribe to a Feed…
# Adds the events of an .ics file.
action-import = Import Events…
action-sync = Sync Now
# Also the toolbar's button.
action-today = Today
# The next day, week or month.
action-later = Later
action-earlier = Earlier
# The views; also in the toolbar's view button. Short.
action-view_day = Day
action-view_week = Week
action-view_month = Month
# A list of the coming days' events.
action-view_agenda = Agenda
action-about = About Rivet Calendar
# Keys that can't change, on the Keyboard page.
key-earlier-or-later = Earlier or later
key-move-between-days-in-the-month = Move between days in the month
key-open-the-day-s-event-or-make-one = Open the day's event, or make one
key-close-the-event-or-a-dialog = Close the event or a dialog
key-delete-the-open-event = Delete the open event
# The arrow keys, by name.
keys-left-right = Left / Right
keys-arrows = Arrows
keys-delete = Delete
# In the tooltips of the toolbar's arrows.
keys-left = Left
keys-right = Right

## The toolbar.

# A tooltip with the keys that do the same after it. $tip is one of the tips; $keys is a key, such as "Ctrl+O".
tip-with-keys = { $tip } ({ $keys })
tip-hide-sidebar = Hide the sidebar
tip-show-sidebar = Show the sidebar
# The arrows beside the title: the day, week or month before or after.
tip-previous = Previous
tip-next = Next
# The button that picks the view.
tip-view = View

## The sidebar: the month, the calendars, and how syncing went.

previous-month = Previous month
next-month = Next month
# The sidebar's heading.
calendars = Calendars
# The + beside it.
tip-new-calendar = New Calendar or Subscription
# A calendar that can only be read, in the list.
calendar-read-only-name = { $name } (read only)
# A subscription's tooltip, two lines. $when is from ago- or feed-not-yet.
feed-tip =
    Subscribed to { $url }
    Updated { $when }
feed-not-yet = not yet
# $name is the account.
synced-with = Synced with { $name }
# A calendar's right-click menu.
item-rename = Rename or Recolor…
item-refresh = Refresh Now
item-change-server = Change Server Address…
item-move-to-bubble = Move to Burrow Bubble…
item-remove-account = Remove Account…
item-unsubscribe = Unsubscribe…
item-trash = Move to Trash…
# At the foot while a feed is read. $name is the calendar.
refreshing = Refreshing { $name }…
no-calendars = No calendars yet
no-calendars-line = Make one with +.
# The line at the sidebar's foot.
reading = Reading your calendars…
syncing = Syncing…
# Its tooltip, over a note.
foot-dismiss = Click to dismiss
foot-cant-sync = Couldn't sync
# $names are the calendars or accounts, joined with "and".
foot-cant-sync-tip = Couldn't sync { $names }. Click to try again.
# $ago is from the ago- messages.
foot-synced = Synced { $ago }
foot-not-synced = Not synced yet
# Fills in Burrow Bubble's sync messages, as in "Turn it on for your calendars".
sync-what = your calendars

## The day, week, month and agenda views.

# An event with no title.
untitled = Untitled event
# Over the week view's row of all-day events, and in place of an event's times. Short.
all-day = All day
# What screen readers say for an all-day event.
all-day-event = All day, { $title }
# What screen readers say for an event's times: "9:00 to 10:00".
times-to = { $from } to { $to }
# What screen readers say on a day of the month view.
month-cell-help = Arrow keys move between days, and Enter opens the first event.
# A day of the month with more events than fit: "3 more". Short.
more = { $count } more
# What screen readers say for it. $day is a day in full.
more-on = { $count ->
    [one] { $count } more event on { $day }
   *[other] { $count } more events on { $day }
}
# The agenda with nothing in it. $days is how many days it shows; $day is like "18 December".
agenda-empty = Nothing in the { $days } days from { $day }
agenda-empty-line = Events you add show here, day by day.
# Today's heading. $day is like "Thursday 18 December".
agenda-today = Today · { $day }
# The search box in the toolbar.
search-hint = Search events
# $query is what was typed.
search-none = No events match “{ $query }”
search-none-line = Search looks at titles, places, notes and who's invited.
search-upcoming = Upcoming
search-earlier = Earlier
# An event that is in several calendars. $names are joined with "and".
in-calendars = In { $names }

## The event editor.

# Its title for an event that already exists.
editor-title = Event
# The event's name.
field-title = Title
# The labels down the left. Short.
field-all-day = All day
field-starts = Starts
field-ends = Ends
field-calendar = Calendar
calendar-all-only = To move the series to another calendar, choose Every One.
field-repeats = Repeats
field-remind = Remind
# A reminder, in the editor's Remind list.
remind-none = None
remind-at-start = When it starts
remind-minutes = { $n ->
    [one] { $n } minute before
   *[other] { $n } minutes before
}
remind-hours = { $n ->
    [one] { $n } hour before
   *[other] { $n } hours before
}
remind-days = { $n ->
    [one] { $n } day before
   *[other] { $n } days before
}
# For an all-day event; $time is 09:00 or 9:00 AM.
remind-on-the-day = On the day at { $time }
remind-day-before = The day before at { $time }
# Reminders made in another program that the list doesn't offer.
remind-custom = Custom
field-place = Place
# People to invite.
field-invite = Invite
field-notes = Notes
# What screen readers say for the fields.
field-start-date = Start date
field-start-time = Start time
field-end-date = End date
field-end-time = End time
# A hint in an empty field.
optional = Optional
# In place of the calendar when the event's can only be read.
read-only-calendar = Read-only calendar
# How an event repeats, in the Repeats menu.
repeat-never = Doesn't repeat
repeat-daily = Every day
repeat-weekly = Every week
# Monday to Friday.
repeat-weekdays = Every weekday
repeat-monthly = Every month
repeat-yearly = Every year
repeat-custom = Custom
# Buttons.
button-delete = Delete…
button-save = Save
button-cancel = Cancel
# Which events of a repeating one a change or a delete is for.
this-one = This One
every-one = Every One
this-or-every-tip = Change this occurrence, or every one

## Why an event couldn't be saved. Sentences.

# Keep the date as it is written.
bad-start-date = The start date isn't one: write it as 2026-11-24.
bad-end-date = The end date isn't one: write it as 2026-11-24.
ends-before-starts-date = It ends before it starts: pick a later end date.
bad-start-time = The start time isn't one: write it as 9:30 or 14:00.
bad-end-time = The end time isn't one: write it as 9:30 or 14:00.
ends-before-starts = It ends before it starts: pick a later end.
# $address is what was typed.
bad-email = “{ $address }” isn't an email address.
# $name is the calendar.
calendar-read-only = “{ $name }” can only be read: its events can't be changed here.
all-read-only = Every calendar here can only be read. Make one with + beside Calendars.
# $error is the reason.
cant-save-event = Couldn't save the event: { $error }
cant-delete-event = Couldn't delete the event: { $error }
cant-answer = Couldn't save your answer: { $error }

## Deleting an event.

delete-ask = Delete this event?
# $title is the event's.
delete-titled-ask = Delete “{ $title }”?
# Of a repeating event.
delete-occurrence-ask = Delete this occurrence of this event?
delete-titled-occurrence-ask = Delete this occurrence of “{ $title }”?
delete-occurrence-line = The others stay. This can't be undone.
delete-line = It's removed from the calendar for good.
delete-button = Delete Event

## An event's details.

# A guest's answer.
answer-accepted = Accepted
answer-declined = Declined
answer-maybe = Maybe
answer-waiting = No reply
# Your own answer to an invitation, by its buttons: "Going?  Yes | Maybe | No".
reply-going = Going?
reply-yes = Yes
reply-maybe = Maybe
reply-no = No
# How many said what, joined with " · ": "3 accepted · 1 declined".
answers-accepted = { $count } accepted
answers-declined = { $count } declined
answers-maybe = { $count } maybe
answers-waiting = { $count } no reply
# The heading over the people.
guests = { $count ->
    [one] { $count } guest
   *[other] { $count } guests
}
# $name is a person's.
guest-organizer = { $name } · Organizer
guest-optional = { $name } · Optional
# A button under the first few people. $count is how many there are.
show-all = Show All { $count }
# A tag on an event called off.
canceled = Canceled
# The button that joins an online meeting. $service is like "Google Meet".
join = Join { $service }
# An online meeting whose service isn't known.
meeting = Meeting
copy-link = Copy Link
link-copied = Link copied
# Shown along the bottom when a link in an event is a file or another app's own kind of address.
link-refused = Only web, mail, phone and map links open from an event.
# A phone number's tooltip.
call = Call
# A phone meeting's PIN.
pin = PIN { $pin }
# The words a meeting service puts in an event's notes.
joining-show = Show Joining Details
joining-hide = Hide Joining Details
edit = Edit

## Calendars and subscriptions.

# The name of the calendar Calendar makes the first time it runs.
first-calendar = Personal
# The window's title for a calendar that exists.
cal-edit-title = Calendar
subscribe-title = Subscribe to a Feed
new-calendar-title = New Calendar
# A hint in the empty field. Keep webcal:// and https://.
feed-hint = webcal:// or https:// address
# What screen readers say for it.
feed-address = Feed address
name = Name
name-feed-hint = Name (the feed's own when left empty)
# Each color to pick, for screen readers.
color-n = Color { $n }
subscribing = Subscribing…
subscribe = Subscribe
make-calendar = Make Calendar
# $events is from events-count.
subscribed = Subscribed: { $events }
subscriptions-updated = Subscriptions updated
cant-save-calendar = Couldn't save the calendar: { $error }
cant-save-read-only = Couldn't save the calendar: the folder can only be read.
# $name is the calendar.
unsubscribe-ask = Unsubscribe from “{ $name }”?
unsubscribe-line = Its events are removed from your calendar. Subscribe again to have them back.
unsubscribe-button = Unsubscribe
trash-ask = Move “{ $name }” to the Trash?
trash-line = Its events go with it. Put it back from the Trash to have them again.
trash-button = Move to Trash
cant-trash = Couldn't move “{ $name }” to the Trash: { $error }

## Adding events from a file.

# The file picker's title.
picker-import = Import Events
# Over the window while a file is dragged over it.
drop-add = Drop to add events
# $file is a file's name.
not-calendar-file = { $file } isn't a calendar file.
no-events-in = { $file } has no events in it.
cant-open-file = Couldn't open { $file }: { $error }.
import-all-read-only = Every calendar here can only be read. Make one with + beside Calendars, then open the file again.
# $events is from events-count; $file a file's name.
import-ask = Add { $events } from { $file }?
import-button = Add Events
import-line = An event already in that calendar is replaced by the file's.
# The calendar they go into.
into = Into
added-events = Added { $events }
cant-add-events = Couldn't add the events: { $error }

## Accounts and syncing.

# Accounts removed in another app, now gone here too. $names are their names.
removed = Removed { $names }
synced = Synced
# After a sync where an event changed both here and on the server.
synced-copies = { $count ->
    [one] Synced. 1 event changed in two places: this computer's version is kept as a copy.
   *[other] Synced. { $count } events changed in two places: this computer's versions are kept as copies.
}
sign-in-finish = Finish signing in with your browser.
signed-in = Signed in
sign-in-failed = Calendar couldn't sign in. Try again.
# Buttons beside a problem.
fix-sign-in = Sign In Again
fix-retry = Retry
fix-stop = Stop
# Why a sync failed. $provider is Google or Microsoft. Keep "client ID" as your language says it in Google's and Microsoft's own pages.
notice-no-client = This copy of Calendar can't sign in to { $provider }. Remove the account and add it again with your own client ID.
# $count is how many calendars of the account couldn't sync.
notice-sign-in = { $count ->
    [one] { $provider } didn't accept Calendar's sign-in. Sign in again to keep this calendar up to date.
   *[other] { $provider } didn't accept Calendar's sign-in, so { $count } calendars couldn't sync. Sign in again to keep them up to date.
}
notice-password = Calendar couldn't sign in with this account's password. Remove the account and add it again.
notice-retry = { $count ->
    [one] { $count } calendar couldn't sync. Calendar tries again in 5 minutes.
   *[other] { $count } calendars couldn't sync. Calendar tries again in 5 minutes.
}
# At the foot while an account is added.
adding-account = Adding the account…
waiting-browser = Waiting for the browser…
adding-bubble = Adding Burrow Bubble…
moving-to-bubble = Moving to Burrow Bubble…
# The window that adds a paired Burrow Bubble server's account.
bubble-add-title = Add a Burrow Bubble Account
# $server is its address.
bubble-syncs = Rivet Calendar syncs the calendars on { $server } both ways.
bubble-app-password = Phones and other calendar apps use an app password, made on the server's page.
adding = Adding…
add-account = Add Account
server-address-title = Server Address
paired-with = Paired with { $url }
not-paired = This computer isn't paired with a Burrow Bubble server.
# $name is the account.
remove-ask = Remove “{ $name }”?
remove-button = Remove Account
remove-line = Its calendars here go to the Trash. On the server they stay as they are.
cant-remove = Couldn't remove “{ $name }”: { $error }
move-ask = Move “{ $name }” to Burrow Bubble?
move-button = Move Account
move-line = It syncs from the server, even when Rivet Calendar isn't open, and leaves this computer.
keep-here = Keep It Here
pair-button = Pair…
pair-first = Pair this computer with a Burrow Bubble server first.
now-syncs = “{ $name }” now syncs from Burrow Bubble.

## Preferences.

# A page's name.
page-accounts = Accounts
# The line under each page's title.
prefs-general-about = How the calendar shows days and times
prefs-appearance-about = The style, colors and text size
prefs-accounts-about = Online calendars kept in step with this computer
# "Your Burrow" is the person's Burrow Bubble server.
prefs-cloud-about = Your Burrow, and what syncs with it
prefs-tools-about = What AI assistants can use, and when they ask
prefs-keyboard-about = Keys and what they do
# The About page's line under the name.
about-line = A calendar kept in plain .ics folders.
# General's card.
days-and-times = Days and times
# Then Monday or Sunday.
weeks-start-on = Weeks start on
# Then 14:00 or 2 PM.
times = Times
show-sidebar = Show the sidebar
show-menu-bar = Show the menu bar
reminders = Reminders
show-reminders = Show reminders
show-reminders-hint = They show as notifications, even when Calendar is closed.
# A reminder notification's buttons.
reminder-open = Open
reminder-snooze = Snooze 10 Minutes
reminder-dismiss = Dismiss
# Accounts' cards.
your-accounts = Your accounts
no-accounts = No accounts yet. Add one below to sync its calendars.
# An account's user at its server.
user-at = { $user } at { $server }
remove = Remove…
# What screen readers say for it.
remove-named = Remove { $name }
add-an-account = Add an account
add-account-button = Add Account…
# Keep Burrow Bubble.
add-bubble-button = Burrow Bubble…
# What screen readers say for it.
add-bubble-named = Add a Burrow Bubble account
accounts-hint = An account added once, here or in any Rivet app, is there for every Rivet app.
# Burrow Bubble's page.
cloud-why = Pair this computer with your Burrow to keep your calendars the same on every device.
cloud-not-added = The server's calendars aren't in Calendar yet.
cloud-add = Add Its Calendars
cloud-add-hint = Calendar adds them and syncs them both ways. Your other calendars stay as they are.
# Under the switch that syncs the calendars.
cloud-switch-hint = Every calendar of the Burrow Bubble account. Your other accounts keep syncing.

## Its tools for AI assistants, as the AI Tools page shows them.

tool-list_events = List events
tool-list_events-about = The events from a day on, earliest first, a repeating event once for each time it happens, and the calendars there are.
tool-add_event = Add an event
tool-add_event-about = Make an event.
tool-change_event = Change an event
tool-change_event-about = Change what's given of an event, by its uid from calendar_list_events; the rest stays.
