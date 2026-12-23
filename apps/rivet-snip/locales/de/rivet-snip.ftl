# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-snip --help, and what it prints. Keep the commands, their options, FILE and SECONDS as they are; the descriptions are lined up after them by the program.

help-title = Rivet Snip: Bildschirmfotos zuschneiden und markieren
help-usage = Aufruf:
help-desktop-entry = Rivet Snip zum App-Starter hinzufügen (für diesen Benutzer)
help-help = Diese Hilfe
help-version = Die Version
cli-added = { $path } hinzugefügt
help-open-file = Ein Bild (PNG, JPEG oder WebP) zum Zuschneiden und Markieren öffnen
help-stdin = Das Bild von der Standardeingabe lesen
help-capture =
    Ein Bild vom Bildschirm aufnehmen und öffnen, auf Wunsch
    nach einer Wartezeit
help-clipboard = Das Bild aus der Zwischenablage öffnen
help-empty = Ohne Bild öffnen: eins aufnehmen, öffnen oder einfügen
help-options = Optionen:
help-replace =
    Speichern überschreibt FILE. Ohne diese Option legt Speichern eine neue Datei
    neben FILE an, und das Original bleibt, wie es war.
help-compositor =
    Für einen Compositor: `rivet-snip FILE --replace` auf das gespeicherte Bildschirmfoto anwenden oder das PNG
    an `rivet-snip -` weiterleiten. Im Fenster: Ctrl+C kopiert das Bild, Ctrl+S speichert es.

## Errors on the command line, after "rivet-snip: ". Clauses in lower case. $error is the system's reason.

error-no-program = dieses Programm wurde nicht gefunden: { $error }
error-write = { $path } konnte nicht geschrieben werden: { $error }
error-unknown-option = unbekannte Option { $option } (siehe --help)
error-window = das Fenster konnte nicht geöffnet werden: { $error }
error-settings = die Einstellungen konnten nicht gespeichert werden: { $error }
error-delay = --delay braucht eine Zahl von Sekunden, höchstens 60

## Why a picture couldn't be opened or taken. $path is a file; $error the reason. Lower-case parts are put after one of the sentences.

cant-open-picture = Das Bild konnte nicht geöffnet werden: { $error }.
cant-take-screenshot = Das Bildschirmfoto konnte nicht aufgenommen werden: { $error }.
cant-open-clipboard = Das Bild aus der Zwischenablage konnte nicht geöffnet werden: { $error }.
cant-read-file = { $path } konnte nicht gelesen werden: { $error }
cant-open-file = { $path } konnte nicht geöffnet werden: { $error }
cant-save-file = { $path } konnte nicht gespeichert werden: { $error }.
not-a-picture = das ist kein lesbares Bild ({ $error })
picture-empty = das Bild ist leer
cant-read-stdin = das Bild konnte nicht gelesen werden: { $error }
no-picture-came = es kam kein Bild an
screenshot-refused = der Desktop hat das Bildschirmfoto nicht erlaubt
clipboard-needs-wl-paste = zum Lesen der Zwischenablage auf der Kommandozeile wird wl-paste (wl-clipboard) gebraucht
clipboard-no-picture = in der Zwischenablage ist kein Bild

## File names.

file-screenshot = Bildschirmfoto vom { $date }
file-marked = { $name } markiert
file-picture = Bild

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Datei
menu-edit = Bearbeiten
menu-view = Ansicht
menu-help = Hilfe
menu-button = Menü

## Keyboard actions: menu items, Quick Actions, the Keyboard page and the tools' tooltips.

action-take_screenshot = Bildschirmfoto aufnehmen
action-open = Öffnen …
action-copy = Kopieren
action-save_as = Speichern unter …
action-close_after_copying = Nach dem Kopieren schließen
action-remove_mark = Markierung entfernen
action-undo_crop = Zuschneiden rückgängig machen
action-zoom_fit = Einpassen
action-actual_size = Originalgröße
action-tool_select = Auswählen
action-tool_crop = Zuschneiden
action-tool_arrow = Pfeil
action-tool_line = Linie
action-tool_box = Rechteck
action-tool_oval = Oval
action-tool_pen = Stift
action-tool_highlighter = Textmarker
action-tool_text = Text
action-tool_number = Nummer
action-tool_blur = Unschärfe
action-about = Über Rivet Snip
group-tools = Werkzeuge
group-help = Hilfe

## Keyboard page: keys that can't be changed. Keep the key names; translate the words in them ("drag", "scroll").

key-paste-a-picture = Ein Bild einfügen
key-clear-the-selection-or-stop-a-crop = Auswahl aufheben oder Zuschneiden abbrechen
key-keep-a-line-straight-or-a-shape-square = Eine Linie gerade oder eine Form quadratisch halten
key-finish-the-text-start-a-new-line-in-it = Text beenden / neue Zeile darin beginnen
key-zoom = Zoomen
key-move-around-a-zoomed-picture = In einem vergrößerten Bild bewegen
keys-shift-drag = Shift+Ziehen
keys-ctrl-scroll = Ctrl+Scrollen
keys-scroll-or-middle-drag = Scrollen oder mit der mittleren Taste ziehen

## What each tool does, after its name in its tooltip.

tip-select = Eine Markierung verschieben.
tip-select-remove = Eine Markierung verschieben oder mit { $keys } entfernen.
tip-crop = Über den Teil ziehen, der bleiben soll.
tip-blur = Über das ziehen, was niemand lesen soll.
tip-text = Klicken, tippen, dann Enter drücken.
tip-number = Jeder Klick setzt die nächste Nummer.
tip-shape = Shift gedrückt halten, damit es gerade oder quadratisch bleibt.
tip-tool = { $tool }. { $what }

## The toolbar and the bar at the bottom.

tip-with-keys = { $tip } ({ $keys })
toolbar-save = Speichern
toolbar-copy = Kopieren
colors = Farbe
color-red = Rot
color-orange = Orange
color-yellow = Gelb
color-green = Grün
color-blue = Blau
color-pink = Pink
color-white = Weiß
color-black = Schwarz
widths = Linienstärke
width-thin = Dünn
width-medium = Mittel
width-thick = Dick
zoom-fit = Eingepasst

## The picture.

empty-title = Noch kein Bild
empty-line = Nimm ein Bildschirmfoto auf, öffne ein Bild mit Ctrl+O oder füge eins mit Ctrl+V ein.
canvas = Bild
drop-open = Zum Öffnen ablegen
sample-text = Den hier drücken

## The status bar.

said-copied = In die Zwischenablage kopiert
said-saved = Gespeichert als { $path }
said-cropped = Zugeschnitten auf { $width } × { $height }
said-drop-first = Kopiere oder speichere zuerst die Markierungen und lege das Bild dann erneut ab.

## Questions and the file picker.

ask-close = Schließen, ohne zu kopieren oder zu speichern?
ask-close-button = Schließen
ask-open = Ein anderes Bild öffnen, ohne dieses zu kopieren oder zu speichern?
ask-open-button = Anderes öffnen
ask-line = Deine Markierungen gehen verloren.
ask-keep = Weiter bearbeiten
picker-save = Bild speichern
picker-open = Bild öffnen
filter-png = PNG-Bilder

## Preferences.

prefs-appearance-about = Farben, Stil und Textgröße
prefs-keyboard-about = Tasten und was sie tun
about-line = Bildschirmfotos zuschneiden und markieren, dann kopieren oder speichern
