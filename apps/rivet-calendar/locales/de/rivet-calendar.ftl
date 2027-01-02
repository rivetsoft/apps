# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-calendar --help, and what it prints. Keep the commands, their options and the words in capitals (DAY, UID, URL, NAME…) as they are; the descriptions are lined up after them by the program. A description of several lines keeps its line breaks.

help-title = Rivet Calendar: deine Termine nach Tag, Woche oder Monat, aus einfachen Ordnern oder Online-Konten
help-usage = Aufruf:
help-desktop-entry = Rivet Calendar zum App-Starter hinzufügen (für diesen Benutzer)
help-help = Diese Hilfe
help-version = Die Version
cli-added = { $path } hinzugefügt
help-open = Das Fenster mit dem heutigen Tag öffnen
help-date = …an diesem Tag
help-event = …mit diesem Termin geöffnet
help-webcal = Das Fenster öffnen und fragen, ob dieser Feed abonniert werden soll
help-file = Das Fenster öffnen und fragen, zu welchem Kalender seine Termine kommen
help-list = Die Termine der nächsten DAYS Tage ausgeben (7, wenn nicht angegeben)
help-subscribe = Einen Kalender-Feed abonnieren (webcal:// oder https://)
help-refresh = Alle abonnierten Feeds jetzt neu lesen
help-account-add = Ein CalDAV-Konto hinzufügen (das Passwort wird von der Eingabe gelesen)
help-account-sign-in =
    Ein Google- oder Microsoft-Konto hinzufügen, mit Anmeldung im
    Browser; mit deiner eigenen Client-ID (ein Google-Client-
    Secret wird dann von der Eingabe gelesen)
help-accounts = Die Konten
help-account-remove = Eines entfernen (seine Kalender hier kommen in den Papierkorb)
help-sync = Alle Kalender auf einem Server jetzt synchronisieren
help-reminders = Erinnerungen an Termine als Benachrichtigungen zeigen, ohne Fenster (das Fenster startet dies)
help-shell-plugin = Als Calendar-Plugin von Rivet Shell laufen (die Shell startet das)
help-mcp =
    Die Kalender KI-Assistenten als Werkzeuge anbieten, über
    Standardein- und -ausgabe (MCP)
help-folders =
    Jeder Kalender ist ein Ordner mit .ics-Dateien in ~/.local/share/rivet-calendar (die Struktur,
    die vdirsyncer und khal nutzen), mit Namen und Farbe in displayname und color.
    Abonnements werden alle 6 Stunden neu gelesen, solange das Fenster oder das Panel-Plugin läuft.

## Errors on the command line, after "rivet-calendar: ". Clauses in lower case. $error is the system's reason.

error-no-program = dieses Programm wurde nicht gefunden: { $error }
error-settings = die Einstellungen konnten nicht gespeichert werden: { $error }
error-write = { $path } konnte nicht geschrieben werden: { $error }
error-window = das Fenster konnte nicht geöffnet werden: { $error }

## What the commands print. Lines after "rivet-calendar: " are lower case.

cli-subscribe-what = was abonnieren? (rivet-calendar subscribe URL [NAME])
cli-subscribed = Abonniert: { $path }
cli-client-secret = Client-Secret
cli-password-for = Passwort für { $user }
cli-sign-in = Melde dich im Browser, der sich öffnet, bei { $provider } an.
cli-account-add-usage = account add URL USER [NAME] (das Passwort wird von der Eingabe gelesen)
cli-account-remove-usage = account remove ID (rivet-calendar account list)
cli-account-signed-in = { $id }  { $name } ({ $user } bei { $provider })
cli-account-own-client = { $id }  { $name } ({ $user } bei { $provider }, eigene Client-ID)
cli-account-password = { $id }  { $name } ({ $user } bei { $url })
cli-synced = { $down } empfangen, { $up } gesendet, { $removed } entfernt
cli-merged = { $merged } an zwei Stellen geändert und zusammengeführt, { $copies } als Konfliktkopien behalten
cli-all-day = ganztägig

## Counts.

events-count = { $count ->
    [one] { $count } Termin
   *[other] { $count } Termine
}
calendars-count = { $count ->
    [one] { $count } Kalender
   *[other] { $count } Kalender
}
added-calendars = { $count ->
    [one] { $count } Kalender hinzugefügt
   *[other] { $count } Kalender hinzugefügt
}
ago-now = gerade eben
ago-minutes = vor { $count } Min.
ago-hours = vor { $count } Std.
ago-days = { $count ->
    [one] vor { $count } Tag
   *[other] vor { $count } Tagen
}

## Dates in the toolbar's title. $from and $to are days of the month (numbers), $month a month's name and $year the year. Days and months in full come from rivet-cal.

week-in-month = { $from }.–{ $to }. { $month } { $year }
week-in-month-short = { $from }.–{ $to }. { $month }
range = { $from } – { $to }

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Datei
menu-edit = Bearbeiten
menu-view = Ansicht
menu-help = Hilfe
menu-button = Menü
menu-accounts = Konten
menu-add-account = Konto hinzufügen …
menu-add-google = Google-Konto hinzufügen …
menu-add-microsoft = Microsoft-Konto hinzufügen …
menu-add-bubble = Burrow-Bubble-Konto hinzufügen …

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-new_event = Neuer Termin
action-new_calendar = Neuer Kalender …
action-subscribe = Feed abonnieren …
action-import = Termine importieren …
action-sync = Jetzt synchronisieren
action-today = Heute
action-later = Später
action-earlier = Früher
action-view_day = Tag
action-view_week = Woche
action-view_month = Monat
action-view_agenda = Agenda
action-about = Über Rivet Calendar
key-earlier-or-later = Früher oder später
key-move-between-days-in-the-month = Zwischen den Tagen im Monat wechseln
key-open-the-day-s-event-or-make-one = Den Termin des Tages öffnen oder einen anlegen
key-close-the-event-or-a-dialog = Den Termin oder einen Dialog schließen
key-delete-the-open-event = Den geöffneten Termin löschen
keys-left-right = Links / Rechts
keys-arrows = Pfeiltasten
keys-delete = Entf
keys-left = Links
keys-right = Rechts

## The toolbar.

tip-hide-sidebar = Seitenleiste ausblenden
tip-show-sidebar = Seitenleiste einblenden
tip-previous = Zurück
tip-next = Weiter
tip-view = Ansicht

## The sidebar: the month, the calendars, and how syncing went.

previous-month = Vorheriger Monat
next-month = Nächster Monat
calendars = Kalender
tip-new-calendar = Neuer Kalender oder Abonnement
calendar-read-only-name = { $name } (schreibgeschützt)
feed-tip =
    Abonniert: { $url }
    Aktualisiert { $when }
feed-not-yet = noch nicht
synced-with = Synchronisiert mit { $name }
item-rename = Umbenennen oder umfärben …
item-refresh = Jetzt aktualisieren
item-change-server = Serveradresse ändern …
item-move-to-bubble = Zu Burrow Bubble verschieben …
item-remove-account = Konto entfernen …
item-unsubscribe = Abo beenden …
item-trash = In den Papierkorb …
refreshing = { $name } wird aktualisiert …
no-calendars = Noch keine Kalender
no-calendars-line = Lege einen mit + an.
reading = Deine Kalender werden gelesen …
syncing = Wird synchronisiert …
foot-dismiss = Zum Schließen klicken
foot-cant-sync = Synchronisieren fehlgeschlagen
foot-cant-sync-tip = { $names } konnte nicht synchronisiert werden. Zum erneuten Versuch klicken.
foot-synced = Synchronisiert { $ago }
foot-not-synced = Noch nicht synchronisiert
sync-what = deine Kalender

## The day, week, month and agenda views.

untitled = Termin ohne Titel
all-day = Ganztägig
all-day-event = Ganztägig, { $title }
times-to = { $from } bis { $to }
month-cell-help = Die Pfeiltasten wechseln zwischen den Tagen, Enter öffnet den ersten Termin.
more = { $count } weitere
more-on = { $count ->
    [one] { $count } weiterer Termin am { $day }
   *[other] { $count } weitere Termine am { $day }
}
agenda-empty = Nichts in den { $days } Tagen ab dem { $day }
agenda-empty-line = Termine, die du hinzufügst, erscheinen hier Tag für Tag.
agenda-today = Heute · { $day }
search-hint = Termine suchen
search-none = Keine Termine passen zu „{ $query }“
search-none-line = Die Suche schaut in Titel, Orte, Notizen und Gäste.
search-upcoming = Demnächst
search-earlier = Früher
in-calendars = In { $names }

## The event editor.

editor-title = Termin
field-title = Titel
field-all-day = Ganztägig
field-starts = Beginn
field-ends = Ende
field-calendar = Kalender
calendar-all-only = Um die Serie in einen anderen Kalender zu verschieben, wähle „Alle“.
field-repeats = Wiederholung
field-remind = Erinnern
remind-none = Keine
remind-at-start = Zu Beginn
remind-minutes = { $n ->
    [one] { $n } Minute vorher
   *[other] { $n } Minuten vorher
}
remind-hours = { $n ->
    [one] { $n } Stunde vorher
   *[other] { $n } Stunden vorher
}
remind-days = { $n ->
    [one] { $n } Tag vorher
   *[other] { $n } Tage vorher
}
remind-on-the-day = Am Tag um { $time }
remind-day-before = Am Vortag um { $time }
remind-custom = Eigene
field-place = Ort
field-invite = Einladen
field-notes = Notizen
field-start-date = Startdatum
field-start-time = Startzeit
field-end-date = Enddatum
field-end-time = Endzeit
optional = Optional
read-only-calendar = Schreibgeschützter Kalender
repeat-never = Keine Wiederholung
repeat-daily = Jeden Tag
repeat-weekly = Jede Woche
repeat-weekdays = Jeden Werktag
repeat-monthly = Jeden Monat
repeat-yearly = Jedes Jahr
repeat-custom = Eigene
button-delete = Löschen …
button-save = Speichern
button-cancel = Abbrechen
this-one = Nur diesen
every-one = Alle
this-or-every-tip = Nur dieses Vorkommen ändern oder alle

## Why an event couldn't be saved. Sentences.

bad-start-date = Das Startdatum ist ungültig: Schreibe es als 2026-11-24.
bad-end-date = Das Enddatum ist ungültig: Schreibe es als 2026-11-24.
ends-before-starts-date = Er endet, bevor er beginnt: Wähle ein späteres Enddatum.
bad-start-time = Die Startzeit ist ungültig: Schreibe sie als 9:30 oder 14:00.
bad-end-time = Die Endzeit ist ungültig: Schreibe sie als 9:30 oder 14:00.
ends-before-starts = Er endet, bevor er beginnt: Wähle ein späteres Ende.
bad-email = „{ $address }“ ist keine E-Mail-Adresse.
calendar-read-only = „{ $name }“ ist schreibgeschützt: Seine Termine können hier nicht geändert werden.
all-read-only = Alle Kalender hier sind schreibgeschützt. Lege einen mit + neben Kalender an.
cant-save-event = Der Termin konnte nicht gespeichert werden: { $error }
cant-delete-event = Der Termin konnte nicht gelöscht werden: { $error }
cant-answer = Deine Antwort konnte nicht gespeichert werden: { $error }

## Deleting an event.

delete-ask = Diesen Termin löschen?
delete-titled-ask = „{ $title }“ löschen?
delete-occurrence-ask = Dieses Vorkommen des Termins löschen?
delete-titled-occurrence-ask = Dieses Vorkommen von „{ $title }“ löschen?
delete-occurrence-line = Die anderen bleiben. Das kann nicht rückgängig gemacht werden.
delete-line = Er wird endgültig aus dem Kalender entfernt.
delete-button = Termin löschen

## An event's details.

answer-accepted = Zugesagt
answer-declined = Abgesagt
answer-maybe = Vielleicht
answer-waiting = Keine Antwort
reply-going = Teilnehmen?
reply-yes = Ja
reply-maybe = Vielleicht
reply-no = Nein
answers-accepted = { $count } zugesagt
answers-declined = { $count } abgesagt
answers-maybe = { $count } vielleicht
answers-waiting = { $count } ohne Antwort
guests = { $count ->
    [one] { $count } Gast
   *[other] { $count } Gäste
}
guest-organizer = { $name } · Organisator
guest-optional = { $name } · Optional
show-all = Alle { $count } anzeigen
canceled = Abgesagt
join = { $service } beitreten
meeting = Besprechung
copy-link = Link kopieren
link-copied = Link kopiert
link-refused = Aus einem Termin lassen sich nur Web-, E-Mail-, Telefon- und Kartenlinks öffnen.
call = Anrufen
pin = PIN { $pin }
joining-show = Einwahldetails anzeigen
joining-hide = Einwahldetails ausblenden
edit = Bearbeiten

## Calendars and subscriptions.

first-calendar = Persönlich
cal-edit-title = Kalender
subscribe-title = Feed abonnieren
new-calendar-title = Neuer Kalender
feed-hint = webcal://- oder https://-Adresse
feed-address = Feed-Adresse
name = Name
name-feed-hint = Name (der des Feeds, wenn leer)
color-n = Farbe { $n }
subscribing = Wird abonniert …
subscribe = Abonnieren
make-calendar = Kalender anlegen
subscribed = Abonniert: { $events }
subscriptions-updated = Abonnements aktualisiert
cant-save-calendar = Der Kalender konnte nicht gespeichert werden: { $error }
cant-save-read-only = Der Kalender konnte nicht gespeichert werden: Der Ordner ist schreibgeschützt.
unsubscribe-ask = Abo von „{ $name }“ beenden?
unsubscribe-line = Seine Termine verschwinden aus deinem Kalender. Abonniere ihn erneut, um sie zurückzubekommen.
unsubscribe-button = Abo beenden
trash-ask = „{ $name }“ in den Papierkorb verschieben?
trash-line = Seine Termine kommen mit. Hole ihn aus dem Papierkorb zurück, um sie wiederzuhaben.
trash-button = In den Papierkorb
cant-trash = „{ $name }“ konnte nicht in den Papierkorb verschoben werden: { $error }

## Adding events from a file.

picker-import = Termine importieren
drop-add = Ablegen, um Termine hinzuzufügen
not-calendar-file = { $file } ist keine Kalenderdatei.
no-events-in = { $file } enthält keine Termine.
cant-open-file = { $file } konnte nicht geöffnet werden: { $error }.
import-all-read-only = Alle Kalender hier sind schreibgeschützt. Lege einen mit + neben Kalender an und öffne die Datei erneut.
import-ask = { $events } aus { $file } hinzufügen?
import-button = Termine hinzufügen
import-line = Ein Termin, der schon in diesem Kalender ist, wird durch den aus der Datei ersetzt.
into = In
added-events = { $events } hinzugefügt
cant-add-events = Die Termine konnten nicht hinzugefügt werden: { $error }

## Accounts and syncing.

removed = Entfernt: { $names }
synced = Synchronisiert
synced-copies = { $count ->
    [one] Synchronisiert. 1 Termin wurde an zwei Stellen geändert: Die Version dieses Computers bleibt als Kopie erhalten.
   *[other] Synchronisiert. { $count } Termine wurden an zwei Stellen geändert: Die Versionen dieses Computers bleiben als Kopien erhalten.
}
sign-in-finish = Schließe die Anmeldung im Browser ab.
signed-in = Angemeldet
sign-in-failed = Calendar konnte sich nicht anmelden. Versuche es erneut.
fix-sign-in = Erneut anmelden
fix-retry = Erneut versuchen
fix-stop = Stoppen
notice-no-client = Diese Kopie von Calendar kann sich nicht bei { $provider } anmelden. Entferne das Konto und füge es mit deiner eigenen Client-ID erneut hinzu.
notice-sign-in = { $count ->
    [one] { $provider } hat die Anmeldung von Calendar nicht angenommen. Melde dich erneut an, damit dieser Kalender aktuell bleibt.
   *[other] { $provider } hat die Anmeldung von Calendar nicht angenommen, darum konnten { $count } Kalender nicht synchronisiert werden. Melde dich erneut an, damit sie aktuell bleiben.
}
notice-password = Calendar konnte sich mit dem Passwort dieses Kontos nicht anmelden. Entferne das Konto und füge es erneut hinzu.
notice-retry = { $count ->
    [one] { $count } Kalender konnte nicht synchronisiert werden. Calendar versucht es in 5 Minuten erneut.
   *[other] { $count } Kalender konnten nicht synchronisiert werden. Calendar versucht es in 5 Minuten erneut.
}
adding-account = Konto wird hinzugefügt …
waiting-browser = Warten auf den Browser …
adding-bubble = Burrow Bubble wird hinzugefügt …
moving-to-bubble = Wird zu Burrow Bubble verschoben …
bubble-add-title = Burrow-Bubble-Konto hinzufügen
bubble-syncs = Rivet Calendar synchronisiert die Kalender auf { $server } in beide Richtungen.
bubble-app-password = Telefone und andere Kalender-Apps nutzen ein App-Passwort, das auf der Seite des Servers erstellt wird.
adding = Wird hinzugefügt …
add-account = Konto hinzufügen
server-address-title = Serveradresse
paired-with = Gekoppelt mit { $url }
not-paired = Dieser Computer ist mit keinem Burrow-Bubble-Server gekoppelt.
remove-ask = „{ $name }“ entfernen?
remove-button = Konto entfernen
remove-line = Seine Kalender hier kommen in den Papierkorb. Auf dem Server bleiben sie, wie sie sind.
cant-remove = „{ $name }“ konnte nicht entfernt werden: { $error }
move-ask = „{ $name }“ zu Burrow Bubble verschieben?
move-button = Konto verschieben
move-line = Es wird vom Server aus synchronisiert, auch wenn Rivet Calendar nicht geöffnet ist, und verlässt diesen Computer.
keep-here = Hier behalten
pair-button = Koppeln …
pair-first = Kopple diesen Computer zuerst mit einem Burrow-Bubble-Server.
now-syncs = „{ $name }“ wird jetzt von Burrow Bubble aus synchronisiert.

## Preferences.

page-accounts = Konten
prefs-general-about = Wie der Kalender Tage und Zeiten zeigt
prefs-appearance-about = Stil, Farben und Textgröße
prefs-accounts-about = Online-Kalender, die mit diesem Computer im Gleichschritt bleiben
prefs-cloud-about = Dein Burrow und was damit synchronisiert wird
prefs-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
prefs-keyboard-about = Tasten und was sie tun
about-line = Ein Kalender in einfachen .ics-Ordnern.
days-and-times = Tage und Zeiten
weeks-start-on = Wochen beginnen am
times = Uhrzeiten
show-sidebar = Seitenleiste anzeigen
show-menu-bar = Menüleiste anzeigen
reminders = Erinnerungen
show-reminders = Erinnerungen zeigen
show-reminders-hint = Sie erscheinen als Benachrichtigungen, auch wenn Kalender geschlossen ist.
reminder-open = Öffnen
reminder-snooze = In 10 Minuten erinnern
reminder-dismiss = Schließen
your-accounts = Deine Konten
no-accounts = Noch keine Konten. Füge unten eines hinzu, um seine Kalender zu synchronisieren.
user-at = { $user } bei { $server }
remove = Entfernen …
remove-named = { $name } entfernen
add-an-account = Konto hinzufügen
add-account-button = Konto hinzufügen …
add-bubble-button = Burrow Bubble …
add-bubble-named = Burrow-Bubble-Konto hinzufügen
accounts-hint = Ein Konto, das einmal hinzugefügt wurde, hier oder in einer anderen Rivetsoft-App, steht allen Rivetsoft-Apps zur Verfügung.
cloud-why = Kopple diesen Computer mit deinem Burrow, damit deine Kalender auf jedem Gerät gleich sind.
cloud-not-added = Die Kalender des Servers sind noch nicht in Calendar.
cloud-add = Seine Kalender hinzufügen
cloud-add-hint = Calendar fügt sie hinzu und synchronisiert sie in beide Richtungen. Deine anderen Kalender bleiben, wie sie sind.
cloud-switch-hint = Alle Kalender des Burrow-Bubble-Kontos. Deine anderen Konten werden weiter synchronisiert.

## Its tools for AI assistants, as the AI Tools page shows them.

tool-list_events = Termine auflisten
tool-list_events-about = Die Termine ab einem Tag, frühester zuerst, ein wiederkehrender Termin einmal für jedes Vorkommen, und die vorhandenen Kalender.
tool-add_event = Termin hinzufügen
tool-add_event-about = Einen Termin anlegen.
tool-change_event = Termin ändern
tool-change_event-about = Ändert das Angegebene eines Termins anhand seiner uid aus calendar_list_events; der Rest bleibt.
