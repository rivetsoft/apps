### rivet-cal: calendars with no interface, for Rivet Calendar and its Rivet Shell plugin (crates/rivet-cal). English is the source.

## Days and dates in Rivet Calendar. $weekday and $month are names from rivet-i18n (weekday-long or -short, month-long or -short); $day is the day of the month, $year the year. English puts the day first here, as Calendar always has.

# A day in full: "Thursday, 18 December 2025". The day view's title, and what screen readers say for a day.
day-full = { $weekday }, { $day } { $month } { $year }
# "Thursday 18 December": the agenda's day headings.
day-long = { $weekday } { $day } { $month }
# "Thu 18 Dec": the day view's title in a narrow window.
day-short = { $weekday } { $day } { $month }
# "18 December" or "18 Dec".
day-month = { $day } { $month }
# "18 Dec 2025".
day-month-year = { $day } { $month } { $year }
# "December 2025" or "Dec 2025": the month view's title.
month-year = { $month } { $year }
# An event's date in its details: "Thu, Dec 18". The month is short.
date-weekday = { $weekday }, { $month } { $day }
# The same in another year: "Thu, Dec 18, 2025".
date-weekday-year = { $weekday }, { $month } { $day }, { $year }
# The last day of a repeat: "Mar 31, 2027".
date-year = { $month } { $day }, { $year }
# Between the names in a list, before list-and: ", " in "Monday, Wednesday and Friday".
list-separator = {", "}
# Names joined: "Monday, Wednesday and Friday". $rest is all but the last, joined with commas.
list-and = { $rest } and { $last }

## When an event is, in its details.

# $date is like "Thu, Dec 18".
span-all-day = { $date } · All day
# $time is a time or a span of times: "8:45–9:00 AM".
span-at = { $date } · { $time }
# From one day (or day and time) to another.
span-days = { $from } – { $to }
span-date-time = { $date }, { $time }

## How an event repeats, in words: "Weekly on Thursday", "Every 2 weeks on Monday and Wednesday", "Monthly on the third Thursday", "Yearly on December 18, 10 times". $n is how many days, weeks, months or years apart (2 or more); $on is one of the on- messages below, or a weekday or a list of them.

# A rule too unusual to put in words.
repeat-custom = Repeats on a custom schedule
repeat-daily = Daily
repeat-every-days = Every { $n } days
# Monday to Friday.
repeat-weekdays = Every weekday
# $on is a weekday, or several: "Monday and Wednesday".
repeat-weekly = Weekly on { $on }
repeat-every-weeks-weekdays = Every { $n } weeks on weekdays
repeat-every-weeks = Every { $n } weeks on { $on }
# $on is on-day, on-last-day or on-weekday.
repeat-monthly = Monthly on { $on }
repeat-every-months = Every { $n } months on { $on }
# $on is on-month-day, on-last-day-of or on-weekday-of.
repeat-yearly = Yearly on { $on }
repeat-every-years = Every { $n } years on { $on }
# A repeat that stops after so many times. $head is the rest, such as "Daily".
repeat-times = { $count ->
    [one] { $head }, once
   *[other] { $head }, { $count } times
}
# A repeat that stops on a day. $date is like "Mar 31, 2027" (date-year).
repeat-until = { $head }, until { $date }
# A day of the month as an ordinal: "18th". $suffix is English's ("st", "nd", "rd" or "th"); other languages leave it out.
nth = { $n }{ $suffix }
# The last one of the month, as in "the last Friday".
nth-last = last
nth-second-last = second to last
# $n is 3 or more; $nth is from nth.
nth-from-last = { $nth } from last
# A day of the month: "the 18th". $n is the number; $nth from nth.
on-day = { $n ->
   *[other] the { $nth }
}
on-last-day = the last day
# A weekday of a week of the month: "the third Thursday", "the last Friday". $n is 1 to 5 for the first to the fifth, -1 for the last and -2 for the second to last; $nth is that from nth or nth-last; $day is the weekday, 1 for Monday to 7 for Sunday, for languages whose ordinal agrees with the day.
on-weekday = { $day ->
   *[other] the { $n ->
        [1] first
        [2] second
        [3] third
        [4] fourth
        [5] fifth
       *[other] { $nth }
    } { $weekday }
}
# "the fourth Thursday of November". $on is from on-weekday; $m is the month, 1 to 12.
on-weekday-of = { $m ->
   *[other] { $on } of { $month }
}
on-last-day-of = { $m ->
   *[other] the last day of { $month }
}
# "December 18".
on-month-day = { $month } { $day }

## Why a calendar couldn't sync, be added or be refreshed: shown in Rivet Calendar under the line that says it. Sentences. $error is the system's or the server's reason; $status a number the server answered with. Calendar offers Sign In Again when an error is one of the sign-in messages here, compared in the person's language, so keep each whole.

# What the server was asked for, in server-forbidden, server-missing and server-answered.
what-calendars = the calendars
what-this-calendar = this calendar
server-forbidden = The server wouldn't let this account see { $what }.
server-missing = The server has no { $what } at that address.
server-silent = The server didn't answer.
server-answered = The server answered { $status } when asked for { $what }.
server-no-calendars = The server has no calendars for this account.
server-refused-change = The server wouldn't take a change ({ $status }).
not-on-server = This calendar isn't on a server.
account-gone = Its account is gone: add it again.
that-account-gone = That account is gone: add it again.
syncing-already = It's being synced already.
unpaired = This computer isn't paired with a Burrow Bubble server.
unpaired-any-more = This computer isn't paired with that Burrow Bubble server anymore. Pair it again to sync.
already-an-account = That Burrow Bubble server is already one of your accounts.
sign-in-no-provider = This sign-in has no provider.
password-account = This account signs in with a password, not in the browser.
# Keep the API names.
google-apis-off = Google turned the calendars down: the client's project needs the Google Calendar API and CalDAV API turned on.
google-answered = Google answered { $status } when asked for the calendars.
google-no-calendars = Google has no calendars for this account.
cant-save-account = Couldn't save the account: { $error }
cant-make-calendar = Couldn't make the calendar: { $error }
cant-save-calendar = Couldn't save the calendar: { $error }
# After syncing with a Burrow Bubble server.
synced-calendars = { $count ->
    [one] Synced { $count } calendar.
   *[other] Synced { $count } calendars.
}

login-refused = The server didn't take the user name and password.
pairing-refused = The server didn't take this computer's pairing. Pair it again to sync.
microsoft-sign-in-refused = Microsoft didn't take the sign-in.
microsoft-event-refused = Microsoft didn't take the new event.
# $provider is Google or Microsoft. Keep "client ID" as your language says it in Google's and Microsoft's own pages.
no-client-id = This build has no { $provider } client ID: remove the account and add it again with your own.
password-missing = Its password isn't in the keyring: add the account again.
password-missing-remove = Its password isn't in the keyring: remove the account and add it again.
not-signed-in = It isn't signed in: remove the account and add it again.
feed-not-address = That isn't a web address: it should start with webcal:// or https://.

## Subscribed calendars (feeds).

# Keep curl.
feed-needs-curl = Feeds are read with curl, which isn't installed. Install curl to subscribe.
feed-silent = The address didn't answer.
# $error is curl's own words.
feed-no-calendar = The address didn't give a calendar ({ $error }).
feed-not-calendar = The address answered, but not with a calendar.
feed-not-subscription = This calendar isn't a subscription.
feed-refreshing-already = It's being refreshed already.

## Microsoft (Outlook) calendars.

microsoft-forbidden = Microsoft wouldn't let this account do that.
microsoft-silent = Microsoft didn't answer.
# $message is Microsoft's own words.
microsoft-answered = Microsoft answered { $status }: { $message }
microsoft-answered-plain = Microsoft answered { $status }.
microsoft-no-calendar = Microsoft has no such calendar anymore.
microsoft-no-calendars = Microsoft has no calendars for this account.
outlook-cant-repeat = Outlook can't repeat an event that way: change how it repeats, or make it in a calendar of your own.
event-no-start = An event here has no start.

## Accounts, subscriptions and conflict copies.

added-already = { $account } is added already.
no-client-id-add = This build has no { $provider } client ID: use your own.
bubble-already-there = A Burrow Bubble account already lives on the server.
subscription-name = Subscription
# The name of the second event made when both sides changed the same thing.
conflict-title = { $title } (conflict, { $device }, { $day })
conflict-untitled = Event
conflict-device = this computer
