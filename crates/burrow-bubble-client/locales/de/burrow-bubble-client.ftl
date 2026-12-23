# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## How long ago something happened. These follow "Synced" in last-synced.

ago-now = gerade eben
ago-minute = vor einer Minute
ago-minutes = { $count ->
    [one] vor { $count } Minute
   *[other] vor { $count } Minuten
}
ago-hour = vor einer Stunde
ago-hours = { $count ->
    [one] vor { $count } Stunde
   *[other] vor { $count } Stunden
}
ago-yesterday = gestern
ago-days = { $count ->
    [one] vor { $count } Tag
   *[other] vor { $count } Tagen
}

## How an app's sync is going: the popover's heading, the icon's tooltip and the lines under them

unreachable = Burrow Bubble ist nicht erreichbar.
headline-synced = Synchronisiert
headline-syncing = Wird synchronisiert…
headline-waiting = { $count ->
    [one] { $count } Änderung wartet auf das Senden
   *[other] { $count } Änderungen warten auf das Senden
}
headline-offline = Burrow Bubble nicht erreichbar
headline-conflicts = { $count ->
    [one] { $count } Konflikt zu lösen
   *[other] { $count } Konflikte zu lösen
}
headline-problem = Synchronisieren fehlgeschlagen
headline-off = Synchronisieren ist aus
tooltip = { $headline }. { $last }
last-synced = Zuletzt synchronisiert: { $ago }.
last-never = Noch nicht synchronisiert.
off-line = Schalte es in den Burrow Bubble-Einstellungen ein.
off-line-for = Schalte es für { $what } in den Burrow Bubble-Einstellungen ein.
offline-line = Burrow Bubble ist nicht erreichbar. Änderungen von hier werden gesendet, sobald es wieder da ist.
waiting-line = { $count ->
    [one] { $count } Änderung wartet auf das Senden.
   *[other] { $count } Änderungen warten auf das Senden.
}
conflicts-line = Auf zwei Geräten geändert, und beide Versionen wurden behalten. Wähle, was bleiben soll.
line-off = Synchronisieren ist aus.
line-conflicts = { $count ->
    [one] { $count } Konflikt zu lösen.
   *[other] { $count } Konflikte zu lösen.
}

## The status icon's popover

status-name = Burrow Bubble: { $status }
button-resolve = Lösen
button-resolve-all = Alle lösen
tip-resolve-all = Bei keinem ginge etwas verloren.
tip-resolve-some = { $count ->
    [one] Löst den einen, bei dem nichts verloren ginge.
   *[other] Löst die { $count }, bei denen nichts verloren ginge.
}
button-sync-now = Jetzt synchronisieren
button-preferences = Burrow Bubble-Einstellungen…

## The Burrow Bubble page of Preferences

page-looking = Wird gesucht…
section-server = Server
section-sync = Synchronisieren
section-ai = KI-Zugriff
page-code-hint = Für einen Code öffne die Seite des Servers auf einem gekoppelten Gerät und wähle Pair a Device, dann Computer.
paired-with = Gekoppelt mit { $server }.
paired-with-as = Gekoppelt mit { $server } als { $name }.
check-sync-settings = Einstellungen synchronisieren
settings-hint = { $what } Beim Einschalten werden die Einstellungen übernommen, die schon auf dem Server sind.

## What an app syncs, in Rivet Manager's list of apps

data-bookmarks-label = Lesezeichen synchronisieren
data-bookmarks-what = Deine Lesezeichen und Gruppen und die Startseite auf dem Server.
data-calendars-label = Kalender synchronisieren
data-calendars-what = Die Kalender des Burrow Bubble-Kontos in Rivet Calendar.
data-vaults-label = Tresore synchronisieren
data-vaults-what = Jeder Tresor, dessen eigener Schalter in den Einstellungen von Rivet Notes an ist.

## Pairing this computer

field-server = Server
field-pairing-code = Kopplungscode
field-this-computer = Dieser Computer
button-pairing = Wird gekoppelt…
button-pair = Koppeln
error-not-paired = Dieser Computer ist mit keinem Burrow Bubble-Server gekoppelt.
error-unknown-here = Der Server unter dieser Adresse kennt diesen Computer nicht, es ist also ein anderer Server. Prüfe die Adresse.

## Changing the server's address and forgetting it

address-plain = Diese Adresse ist nicht verschlüsselt. Die Handy-App und Benachrichtigungen brauchen eine https-Adresse.
moved = Der Server antwortet jetzt unter { $server }.
button-checking = Wird geprüft…
button-use-new = Neue Adresse verwenden
moved-done = Dieser Computer nutzt jetzt { $server }. Jede App übernimmt die neue Adresse beim nächsten Synchronisieren.
button-change-address-open = Adresse ändern…
field-new-address = Neue Adresse
address-hint = Für einen umgezogenen Server: Dieser Computer bleibt gekoppelt, und nichts wird erneut gesendet.
button-change-address = Adresse ändern
button-forget-this = Diesen Server vergessen…
forget-title = Diesen Server vergessen
forget-line = Dieser Computer synchronisiert nicht mehr mit { $server }. Was schon hier ist, bleibt, und die Kopie auf dem Server auch.
button-forgetting = Wird vergessen…
button-forget-server = Server vergessen
pair-again-offer = Um stattdessen diesen Server zu nutzen, kopple diesen Computer mit ihm. Dieser Computer nutzt dann { $server } nicht mehr.
button-pair-again = Unter dieser Adresse neu koppeln
pair-again-hint = Für einen Code öffne { $server } auf einem damit gekoppelten Gerät, dann Preferences, Devices und Pair a Device.

## Pairing another device from this computer

button-pair-device = Gerät koppeln…
button-making-code = Code wird erstellt…
pair-kind = Koppeln:
kind-phone = Handy
kind-computer = Computer
pair-kinds-hint = Ein Computer kann Geräte koppeln und vergessen, ein Handy nicht.
pair-code-hint = Öffne auf dem neuen Gerät { $server } und gib diesen Code ein. Er funktioniert einmal, 2 Minuten lang.
button-done = Fertig
error-no-code = Der Server hat keinen Code geliefert. Versuch es noch einmal.

## AI access

hidden-from-ai = Vor KI verborgen
ai-allow = KI-Anbietern Zugriff auf meine Daten erlauben
ai-allow-hint = Deine Rivets und die KI-Agenten, die du zulässt, lesen nur, was hier eingeschaltet ist.
ai-can-read = KI darf es lesen
ai-memories = Deine Rivets lesen hier immer ihre Erinnerungen. KI-Agenten nie.
