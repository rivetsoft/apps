# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-snip --help, and what it prints. Keep the commands, their options, FILE and SECONDS as they are; the descriptions are lined up after them by the program.

help-title = Rivet Snip: Bildschirmfotos zuschneiden und markieren sowie den Bildschirm aufnehmen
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

## Screen recording.

help-record = Auswählen, was aufgenommen wird
help-record-now = Bildschirmaufnahme starten
help-record-options = Mit Ton oder als WebM
help-record-stop = Aufnahme beenden und speichern
help-video = Eine Aufnahme öffnen, kopieren oder kürzen
action-record_screen = Bildschirm aufnehmen …
record-what = Aufnehmen
record-sound = Ton
record-screen = Bildschirm
record-window = Fenster
record-region = Bereich
record-microphone = Mikrofon
record-computer-sound = Computerton
record-format = Format
record-start = Aufnehmen
record-cancel = Abbrechen
record-stop = Aufnahme beenden
record-close = Schließen
record-open = Öffnen
record-copy-path = Pfad kopieren
record-trim = Kürzen …
record-save-trimmed = Gekürzt speichern
record-trim-start = Anfang
record-trim-end = Ende
record-trim-needs = Zum Kürzen wird ffmpeg benötigt.
record-trim-failed = Die Aufnahme konnte nicht gekürzt werden: { $error }
record-saved = Aufnahme gespeichert
record-failed = Der Bildschirm konnte nicht aufgenommen werden
record-copied-path = Pfad kopiert
record-drag = Ziehe über den Teil, der aufgenommen werden soll. Esc bricht ab.
record-tray-time = Aufnahme { $time }
record-file = Bildschirmaufnahme vom { $date }
record-file-trimmed = { $name } gekürzt
record-none-running = es wird nichts aufgenommen
record-already = es läuft bereits eine Aufnahme
record-cant-listen = auf den Stopp-Befehl konnte nicht gewartet werden: { $error }
record-cant-write = { $path } konnte nicht geschrieben werden: { $error }
record-didnt-start = Die Aufnahme startete nicht: { $error }
record-nothing = Nichts wurde aufgenommen. { $error }
record-no-frame = vom geteilten Bildschirm kam kein Bild
record-sound-failed = Der Ton konnte nicht hinzugefügt werden ({ $error }). Die Dateien liegen in { $path }.
record-no-sound = es kam kein Ton an, die Aufnahme ist daher stumm
record-missing-screen = Installiere GStreamer mit dem PipeWire-Plugin oder wf-recorder.
record-missing-encoder = Installiere einen Videoencoder für GStreamer (gst-plugins-good und gst-plugins-ugly).
record-missing-portal = Auf diesem Desktop ist Bildschirmfreigabe nicht verfügbar. Installiere xdg-desktop-portal und das Backend für deinen Desktop.
record-missing-window = Zum Aufnehmen eines Fensters wird GStreamer mit dem PipeWire-Plugin oder gpu-screen-recorder benötigt.
record-missing-region = Zum Aufnehmen eines Bereichs werden wf-recorder und slurp benötigt.
record-missing-sound = Zum Aufnehmen von Ton wird ffmpeg benötigt.
record-missing-pipewire = Zum Aufnehmen von Ton wird pw-record von PipeWire benötigt.

## AI tools

help-mcp = Seine Werkzeuge für KI-Assistenten über Standardein- und -ausgabe anbieten
prefs-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
tool-list_captures = Bildschirmfotos und Aufnahmen auflisten
tool-list_captures-about = Die auf diesem Computer gespeicherten Bildschirmfotos und Bildschirmaufnahmen, die neuesten zuerst.
tool-take_screenshot = Bildschirmfoto aufnehmen
tool-take_screenshot-about = Ein Bild des ganzen Bildschirms bei den anderen Bildschirmfotos speichern.
tool-open_picture = Bild in Rivet Snip öffnen
tool-open_picture-about = Ein Bild im Fenster von Rivet Snip öffnen, damit die Person es zuschneiden und markieren kann.
tool-start_recording = Bildschirm aufnehmen
tool-start_recording-about = Den Bildschirm oder ein Fenster oder einen Bereich aufnehmen, den die Person wählt, auf Wunsch mit Ton.
tool-stop_recording = Bildschirmaufnahme beenden
tool-stop_recording-about = Die laufende Aufnahme von Rivet Snip beenden und in Videos speichern.
