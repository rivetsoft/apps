# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Command line

help-title = Rivet Disk Jockey: kümmert sich um deine Laufwerke und schreibt Abbilder auf USB-Sticks
help-usage = Aufruf:
help-open = Das Fenster öffnen
help-image = Mit einem Abbild zum Schreiben öffnen
help-device = Ein Laufwerk anzeigen
help-screenshot = Das Fenster mit Beispieldaten zeichnen und speichern
help-desktop-entry = Rivet Disk Jockey für diesen Benutzer in den App-Starter aufnehmen
help-mcp = Die Werkzeuge für KI-Assistenten über Standardeingabe und -ausgabe anbieten
help-version = Die Version ausgeben
cli-added = { $path } hinzugefügt
error-unknown-option = unbekannte Option { $option }

## Menus, tooltips and keys

menu-file = Datei
menu-edit = Bearbeiten
menu-view = Ansicht
menu-help = Hilfe
action-open = Abbild wählen…
action-sidebar = Seitenleiste anzeigen
action-about = Über Rivet Disk Jockey
tip-menu = Menü
tip-hide-sidebar = Seitenleiste ausblenden
tip-show-sidebar = Seitenleiste anzeigen
tip-reload = Laufwerke neu einlesen
close-preferences-or-a-dialog = Einstellungen oder einen Dialog schließen

## Sidebar

sidebar-drives = Laufwerke
sidebar-images = Abbilder
empty-drives = Keine Laufwerke gefunden
empty-drives-hint = Steck eines ein, dann erscheint es hier.

## A drive's page

card-drive = Laufwerk
drive-model = Modell
drive-size = Größe
drive-connection = Anschluss
drive-device = Gerät
drive-table = Partitionstabelle
drive-health = Zustand
bus-card = Speicherkarte
bus-file = Abbilddatei
bus-internal = Intern
health-good = Gut
health-failing = Fällt aus
health-celsius = { $n } °C
health-hours = { $count ->
    [one] { $count } Betriebsstunde
   *[other] { $count } Betriebsstunden
}
health-bad-sectors = { $count ->
    [one] { $count } defekter Sektor
   *[other] { $count } defekte Sektoren
}
needs-udisks = Zum Ändern von Laufwerken braucht es UDisks, das nicht läuft.
button-eject = Auswerfen
button-power-off = Ausschalten
button-write-here = Abbild hierauf schreiben
button-format-drive = Laufwerk formatieren…

## Partitions

volume-whole = Ganzes Laufwerk
volume-numbered = Partition { $n }
volume-used = { $used } von { $size } belegt
volume-mounted = Eingehängt unter { $path }
volume-unmounted = Nicht eingehängt
volume-swap = Als Auslagerungsspeicher in Benutzung
fs-none = Kein Dateisystem
fs-swap = Auslagerung
fs-encrypted = Verschlüsselt
button-mount = Einhängen
button-unmount = Aushängen
button-rename = Umbenennen…
button-check = Prüfen
button-format = Formatieren…

## Writing an image

write-title = Abbild schreiben
card-image = Abbild
card-target = Laufwerk
button-choose-image = Abbild wählen…
picker-title = Abbild wählen
picker-images = Datenträgerabbilder
write-sha256 = SHA-256 (optional)
write-sha256-hint = Prüfsumme von der Download-Seite einfügen
write-sha256-wrong = Eine SHA-256-Prüfsumme hat 64 Buchstaben und Ziffern.
write-no-drive = Steck einen USB-Stick oder eine Speicherkarte ein.
write-verify = Laufwerk nach dem Schreiben prüfen
button-write = Schreiben…
phase-checking = { $image } wird geprüft
phase-writing = { $image } wird auf { $drive } geschrieben
phase-verifying = { $drive } wird zurückgelesen
write-progress = { $percent } % · { $done } · { $speed }/s
button-stop = Abbrechen
ended-done = { $drive } ist fertig
ended-done-verified = { $image } wurde geschrieben und fehlerfrei zurückgelesen.
ended-done-written = { $image } wurde geschrieben.
ended-failed = { $image } wurde nicht geschrieben
button-write-another = Noch eines schreiben

## Questions

confirm-write-title = { $drive } ({ $size }) löschen?
confirm-write-line = Der gesamte Inhalt wird durch { $image } ersetzt.
button-write-confirm = Abbild schreiben
confirm-format-volume = { $volume } auf { $drive } ({ $size }) formatieren?
confirm-format-drive = { $drive } ({ $size }) formatieren?
confirm-format-line = Der gesamte Inhalt wird gelöscht.
button-format-confirm = Formatieren
field-name = Name
rename-title = Partition umbenennen
button-rename-confirm = Umbenennen
confirm-stop-title = Schreiben abbrechen?
confirm-stop-line = Das Laufwerk bleibt halb beschrieben.
button-stop-confirm = Schreiben abbrechen
button-keep-writing = Weiter schreiben

## Status messages

doing-eject = { $name } wird ausgeworfen…
done-eject = { $name } kann entfernt werden
doing-power-off = { $name } wird ausgeschaltet…
doing-mount = { $name } wird eingehängt…
done-mount = Eingehängt unter { $path }
doing-unmount = { $name } wird ausgehängt…
done-unmount = { $name } ausgehängt
doing-check = { $name } wird geprüft…
done-check = { $name } hat keine Fehler
doing-format = { $name } wird formatiert…
done-format = { $name } formatiert
doing-rename = Wird umbenannt…
done-rename = Umbenannt

## What went wrong

fail-check = { $name } hat Fehler
fail-gone = Das Laufwerk wurde gewechselt oder abgezogen.
fail-dismissed = Das Passwortfenster wurde geschlossen.
fail-not-allowed = Du darfst dieses Laufwerk nicht ändern.
fail-busy = Das Laufwerk wird gerade benutzt. Schließe, was darauf geöffnet ist, und versuch es erneut.
fail-checksum = Das Abbild passt nicht zur SHA-256-Prüfsumme, daher wurde nichts geschrieben.
fail-differs = Das Zurückgelesene weicht ab. Das Laufwerk ist vielleicht verschlissen oder gefälscht.
fail-too-big = Das Abbild ist größer als das Laufwerk.
fail-cancelled = Vor dem Ende abgebrochen.
fail-corrupt = Das komprimierte Abbild ist beschädigt.
fail-packed = Entpacke diese Datei zuerst und wähle dann das Abbild darin.
fail-image-on-target = Das Abbild liegt auf dem Laufwerk, das du beschreiben willst.
fail-io = Das Laufwerk antwortet nicht mehr. Vielleicht wurde es abgezogen, oder es fällt aus.
fail-changed = Das Abbild hat sich beim Schreiben verändert. Prüfe, ob der Download fertig ist, und schreib es dann noch einmal.
fail-stopped = Ohne Angabe von Gründen beendet.

## Why a drive is never erased

refusal-system = Auf diesem Laufwerk läuft dein System, daher kann man es nur ansehen.
refusal-internal = Interne Laufwerke werden hier nie gelöscht.
refusal-optical = Optische Laufwerke können hier nicht beschrieben werden.
refusal-read-only = Das Laufwerk ist schreibgeschützt.
refusal-empty = Im Laufwerk ist nichts.
refusal-in-use = Ein Teil des Laufwerks ist entsperrt oder wird von einem anderen Volume benutzt.

## Preferences and About

prefs-general-about = Wie sich Rivet Disk Jockey verhält
prefs-appearance-about = Stil, Farben und Textgröße
prefs-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
prefs-keyboard-about = Tasten und was sie tun
prefs-writing = Abbilder schreiben
prefs-window = Fenster
prefs-sidebar = Seitenleiste anzeigen
about-line = Kümmert sich um deine Laufwerke und schreibt Abbilder auf USB-Sticks.
tool-list_drives = Laufwerke auflisten
tool-list_drives-about = Die Laufwerke und Partitionen des Computers mit Größen, Dateisystemen, Einhängepunkten und Zustand.
