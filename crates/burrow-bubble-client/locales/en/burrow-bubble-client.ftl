### What Rivet's apps show of Burrow Bubble, the server people host themselves
### (crates/burrow-bubble-client): the Burrow Bubble page of Preferences in Rivet Notes, Edit,
### Calendar, Bookmarks, Terminal and Riveting and in Rivet Manager, the sync status icon on
### their status bars and its popover, pairing this computer with a server, and AI access.
### Burrow Bubble and Rivet are names. "Rivets" are Riveting's AI helpers, a name too.
### "Pair" means joining this computer to a Burrow Bubble server with a short code.

## How long ago something happened. These follow "Synced" in last-synced.

ago-now = just now
ago-minute = a minute ago
# $count is a number of minutes, 2 to 59.
ago-minutes = { $count ->
    [one] { $count } minute ago
   *[other] { $count } minutes ago
}
ago-hour = an hour ago
# $count is a number of hours, 2 to 23.
ago-hours = { $count ->
    [one] { $count } hour ago
   *[other] { $count } hours ago
}
ago-yesterday = yesterday
# $count is a number of days, 2 or more.
ago-days = { $count ->
    [one] { $count } day ago
   *[other] { $count } days ago
}

## How an app's sync is going: the popover's heading, the icon's tooltip and the lines under them

# The sentence every app shows when the server can't be reached.
unreachable = Burrow Bubble can't be reached.
# The popover's heading when everything is sent and received.
headline-synced = Synced
# The heading while a sync runs.
headline-syncing = Syncing…
# The heading when changes made on this computer haven't been sent yet. $count is how many.
headline-waiting = { $count ->
    [one] { $count } change waiting to send
   *[other] { $count } changes waiting to send
}
# The heading when the server can't be reached.
headline-offline = Can't reach Burrow Bubble
# The heading when files changed both here and on another device. $count is how many.
headline-conflicts = { $count ->
    [one] { $count } conflict to resolve
   *[other] { $count } conflicts to resolve
}
# The heading when the last sync failed.
headline-problem = Couldn't sync
# The heading when sync is turned off for this.
headline-off = Sync is off
# The icon's tooltip: $headline is one of the headings above, $last is last-synced or last-never.
tooltip = { $headline }. { $last }
# When the last sync that worked was. $ago is one of the ago- messages: "2 minutes ago", "yesterday".
last-synced = Synced { $ago }.
last-never = Not synced yet.
# The popover's line when sync is off. Burrow Bubble Preferences is the page in the app's Preferences.
off-line = Turn it on in Burrow Bubble Preferences.
# The same when the app says what sync is off for. $what is the app's words, such as "this vault".
off-line-for = Turn it on for { $what } in Burrow Bubble Preferences.
# The popover's line when the server can't be reached.
offline-line = Burrow Bubble can't be reached. Changes made here are sent when it's back.
# $count is how many changes made on this computer haven't been sent yet.
waiting-line = { $count ->
    [one] { $count } change waiting to send.
   *[other] { $count } changes waiting to send.
}
# The popover's line over the list of conflicts.
conflicts-line = Changed on two devices, and both versions were kept. Choose what to keep.
# The status line on the Burrow Bubble page when sync is off.
line-off = Sync is off.
# The status line when files changed both here and on another device. $count is how many.
line-conflicts = { $count ->
    [one] { $count } conflict to resolve.
   *[other] { $count } conflicts to resolve.
}

## The status icon's popover

# The icon's name for screen readers. $status is its tooltip.
status-name = Burrow Bubble: { $status }
# Button beside a conflict: opens both versions to choose from.
button-resolve = Resolve
# Button that settles every conflict that can be settled with nothing lost.
button-resolve-all = Resolve All
# Tooltip on Resolve All when every conflict can be settled with nothing lost.
tip-resolve-all = Nothing would be lost in any of them.
# Tooltip on Resolve All when only some can. $count is how many it settles.
tip-resolve-some = Settles the { $count } where nothing would be lost.
# Button that syncs right away.
button-sync-now = Sync Now
# Button that opens the Burrow Bubble page of the app's Preferences.
button-preferences = Burrow Bubble Preferences…

## The Burrow Bubble page of Preferences

# Shown while the page finds out whether this computer is paired.
page-looking = Looking…
# The card with the server: pairing this computer, or what it's paired with.
section-server = Server
# The card with what the app syncs.
section-sync = Sync
# The card with which of the app's things AI can read.
section-ai = AI access
# The hint under the pairing form. "Pair a Device" and "Computer" are the server's own buttons
# (in its web app, which isn't translated yet).
page-code-hint = For a code, open the server's page on a paired device and choose Pair a Device, then Computer.
# $server is the server's address, such as cloud.example.org.
paired-with = Paired with { $server }.
# $server is the server's address, $name this computer's name on the server.
paired-with-as = Paired with { $server } as { $name }.
# A checkbox: sync this app's settings (look, fonts, keys) with the server.
check-sync-settings = Sync settings
# The hint under Sync settings. $what is the app's own sentence on what it keeps the same.
settings-hint = { $what } Turning it on takes the settings already on the server.

## What an app syncs, in Rivet Manager's list of apps

# A checkbox in the Rivet Bookmarks row.
data-bookmarks-label = Sync bookmarks
# The line under it. The start page is the web page Rivet Bookmarks makes from them.
data-bookmarks-what = Your bookmarks and groups, and the start page on the server.
# A checkbox in the Rivet Calendar row.
data-calendars-label = Sync calendars
data-calendars-what = The calendars of the Burrow Bubble account in Rivet Calendar.
# A checkbox in the Rivet Notes row. A vault is a folder of notes.
data-vaults-label = Sync vaults
data-vaults-what = Each vault whose own switch is on in Rivet Notes' Preferences.

## Pairing this computer

# A field's label: the server's address.
field-server = Server
# A field's label: the six-digit code the server shows.
field-pairing-code = Pairing code
# A field's label: this computer's name on the server.
field-this-computer = This computer
# The pairing button while it pairs.
button-pairing = Pairing…
button-pair = Pair
# An error when this computer has no server to work with.
error-not-paired = This computer isn't paired with a Burrow Bubble server.
# An error when the server at a new address doesn't know this computer.
error-unknown-here = The server at that address doesn't know this computer, so it's another server. Check the address.

## Changing the server's address and forgetting it

# A warning under an address that starts with http:// rather than https://.
address-plain = This address isn't encrypted. The phone app and notifications need an https address.
# Shown when the server sends requests on to a new address. $server is that address.
moved = The server answers at { $server } now.
# The button that checks an address, while it checks.
button-checking = Checking…
# Button beside "moved": switches to the new address.
button-use-new = Use the New Address
# Shown after the address changed. $server is the new address.
moved-done = This computer now uses { $server }. Each app takes the new address the next time it syncs.
# Button that opens the form for a new address.
button-change-address-open = Change Address…
# A field's label.
field-new-address = New address
# The hint under the new address field.
address-hint = For a server that moved: this computer stays paired, and nothing is sent again.
# The form's button that moves to the new address.
button-change-address = Change Address
# Button that asks before forgetting the server.
button-forget-this = Forget This Server…
# The question's title.
forget-title = Forget This Server
# The question's body. $server is the server's address.
forget-line = This computer stops syncing with { $server }. What's already on it stays, and so does the server's copy.
# The question's button while it forgets.
button-forgetting = Forgetting…
# The question's button that forgets the server.
button-forget-server = Forget Server
# Shown when the server at a new address doesn't know this computer. $server is the address in use now.
pair-again-offer = To use that server instead, pair this computer with it. This computer then stops using { $server }.
button-pair-again = Pair Again at This Address
# The hint under that form. $server is the new server's address; Preferences, Devices and Pair a
# Device are places in the server's web app (not translated yet).
pair-again-hint = For a code, open { $server } on a device paired with it, then Preferences, Devices and Pair a Device.

## Pairing another device from this computer

# Button that starts making a code for a phone or another computer.
button-pair-device = Pair a Device…
# The button while the server makes the code.
button-making-code = Making a Code…
# Read together with the buttons after it: "Pair a [Phone] [Computer]". If your language can't
# split it, translate as "Pair:".
pair-kind = Pair a
kind-phone = Phone
kind-computer = Computer
pair-kinds-hint = A computer can pair and forget devices; a phone can't.
# Shown under the code. $server is the server's address.
pair-code-hint = On the new device, open { $server } and enter this code. It works once, for 2 minutes.
button-done = Done
error-no-code = The server didn't give a code. Try again.

## AI access

# The tag beside a thing AI can't read, and its icon's tooltip.
hidden-from-ai = Hidden from AI
# A checkbox: lets AI read this app's synced things on the server.
ai-allow = Allow AI providers to access my data
ai-allow-hint = Your Rivets and the AI agents you let in read only what's turned on here.
# A checkbox beside one synced thing (a vault, a calendar).
ai-can-read = AI can read it
# Shown under the Rivet memories vault, whose checkbox is always on.
ai-memories = Your Rivets always read their memories here. AI agents never do.
