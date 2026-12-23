# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Days and dates in Rivet Calendar. $weekday and $month are names from rivet-i18n (weekday-long or -short, month-long or -short); $day is the day of the month, $year the year. English puts the day first here, as Calendar always has.

day-full = { $weekday }, { $day }. { $month } { $year }
day-long = { $weekday }, { $day }. { $month }
day-short = { $weekday } { $day }. { $month }
day-month = { $day }. { $month }
day-month-year = { $day }. { $month } { $year }
month-year = { $month } { $year }
date-weekday = { $weekday }, { $day }. { $month }
date-weekday-year = { $weekday }, { $day }. { $month } { $year }
date-year = { $day }. { $month } { $year }
list-separator = {", "}
list-and = { $rest } und { $last }

## When an event is, in its details.

span-all-day = { $date } · Ganztägig
span-at = { $date } · { $time }
span-days = { $from } – { $to }
span-date-time = { $date }, { $time }

## How an event repeats, in words: "Weekly on Thursday", "Every 2 weeks on Monday and Wednesday", "Monthly on the third Thursday", "Yearly on December 18, 10 times". $n is how many days, weeks, months or years apart (2 or more); $on is one of the on- messages below, or a weekday or a list of them.

repeat-custom = Wiederholt sich nach eigenem Muster
repeat-daily = Täglich
repeat-every-days = Alle { $n } Tage
repeat-weekdays = Jeden Werktag
repeat-weekly = Wöchentlich am { $on }
repeat-every-weeks-weekdays = Alle { $n } Wochen an Werktagen
repeat-every-weeks = Alle { $n } Wochen am { $on }
repeat-monthly = Monatlich am { $on }
repeat-every-months = Alle { $n } Monate am { $on }
repeat-yearly = Jährlich am { $on }
repeat-every-years = Alle { $n } Jahre am { $on }
repeat-times = { $count ->
    [one] { $head }, einmal
   *[other] { $head }, { $count }-mal
}
repeat-until = { $head }, bis { $date }
nth = { $n }.
nth-last = letzten
nth-second-last = vorletzten
nth-from-last = { $nth }-letzten
on-day = { $nth }
on-last-day = letzten Tag
on-weekday = { $day ->
   *[other] { $n ->
        [1] ersten
        [2] zweiten
        [3] dritten
        [4] vierten
        [5] fünften
       *[other] { $nth }
    } { $weekday }
}
on-weekday-of = { $m ->
   *[other] { $on } im { $month }
}
on-last-day-of = { $m ->
   *[other] letzten Tag im { $month }
}
on-month-day = { $day }. { $month }

## Why a calendar couldn't sync, be added or be refreshed: shown in Rivet Calendar under the line that says it. Sentences. $error is the system's or the server's reason; $status a number the server answered with. Messages about signing in stay English for now: Calendar reads them to offer Sign In Again.

what-calendars = die Kalender
what-this-calendar = diesen Kalender
server-forbidden = Der Server erlaubt diesem Konto nicht, { $what } zu sehen.
server-missing = Der Server hat unter dieser Adresse nicht { $what }.
server-silent = Der Server hat nicht geantwortet.
server-answered = Der Server hat auf die Frage nach { $what } mit { $status } geantwortet.
server-no-calendars = Der Server hat keine Kalender für dieses Konto.
server-refused-change = Der Server hat eine Änderung nicht angenommen ({ $status }).
not-on-server = Dieser Kalender liegt auf keinem Server.
account-gone = Sein Konto gibt es nicht mehr: Füge es erneut hinzu.
that-account-gone = Dieses Konto gibt es nicht mehr: Füge es erneut hinzu.
syncing-already = Es wird bereits synchronisiert.
unpaired = Dieser Computer ist mit keinem Burrow-Bubble-Server gekoppelt.
unpaired-any-more = Dieser Computer ist nicht mehr mit diesem Burrow-Bubble-Server gekoppelt. Kopple ihn erneut, um zu synchronisieren.
already-an-account = Dieser Burrow-Bubble-Server ist schon eines deiner Konten.
sign-in-no-provider = Diese Anmeldung hat keinen Anbieter.
password-account = Dieses Konto meldet sich mit einem Passwort an, nicht im Browser.
google-apis-off = Google hat die Kalender abgelehnt: Im Projekt des Clients müssen Google Calendar API und CalDAV API aktiviert sein.
google-answered = Google hat auf die Frage nach den Kalendern mit { $status } geantwortet.
google-no-calendars = Google hat keine Kalender für dieses Konto.
cant-save-account = Das Konto konnte nicht gespeichert werden: { $error }
cant-make-calendar = Der Kalender konnte nicht angelegt werden: { $error }
cant-save-calendar = Der Kalender konnte nicht gespeichert werden: { $error }
synced-calendars = { $count ->
    [one] { $count } Kalender synchronisiert.
   *[other] { $count } Kalender synchronisiert.
}

login-refused = Der Server hat Benutzername und Passwort nicht angenommen.
pairing-refused = Der Server hat die Kopplung dieses Computers nicht angenommen. Kopple ihn erneut, um zu synchronisieren.
microsoft-sign-in-refused = Microsoft hat die Anmeldung nicht angenommen.
microsoft-event-refused = Microsoft hat den neuen Termin nicht angenommen.
no-client-id = Diese Version hat keine { $provider }-Client-ID: Entferne das Konto und füge es mit deiner eigenen wieder hinzu.
password-missing = Sein Passwort ist nicht im Schlüsselbund: Füge das Konto erneut hinzu.
password-missing-remove = Sein Passwort ist nicht im Schlüsselbund: Entferne das Konto und füge es erneut hinzu.
not-signed-in = Es ist nicht angemeldet: Entferne das Konto und füge es erneut hinzu.
feed-not-address = Das ist keine Webadresse: Sie sollte mit webcal:// oder https:// beginnen.

## Subscribed calendars (feeds).

feed-needs-curl = Feeds werden mit curl gelesen, das nicht installiert ist. Installiere curl, um zu abonnieren.
feed-silent = Die Adresse hat nicht geantwortet.
feed-no-calendar = Die Adresse hat keinen Kalender geliefert ({ $error }).
feed-not-calendar = Die Adresse hat geantwortet, aber nicht mit einem Kalender.
feed-not-subscription = Dieser Kalender ist kein Abonnement.
feed-refreshing-already = Es wird bereits aktualisiert.

## Microsoft (Outlook) calendars.

microsoft-forbidden = Microsoft erlaubt diesem Konto das nicht.
microsoft-silent = Microsoft hat nicht geantwortet.
microsoft-answered = Microsoft hat mit { $status } geantwortet: { $message }
microsoft-answered-plain = Microsoft hat mit { $status } geantwortet.
microsoft-no-calendar = Microsoft hat diesen Kalender nicht mehr.
microsoft-no-calendars = Microsoft hat keine Kalender für dieses Konto.
outlook-cant-repeat = Outlook kann einen Termin nicht so wiederholen: Ändere die Wiederholung oder lege ihn in einem eigenen Kalender an.
event-no-start = Ein Termin hier hat keinen Beginn.

## Accounts, subscriptions and conflict copies.

added-already = { $account } ist schon hinzugefügt.
no-client-id-add = Diese Version hat keine Client-ID für { $provider }: Verwende deine eigene.
bubble-already-there = Ein Burrow-Bubble-Konto liegt schon auf dem Server.
subscription-name = Abonnement
conflict-title = { $title } (Konflikt, { $device }, { $day })
conflict-untitled = Termin
conflict-device = dieser Computer
