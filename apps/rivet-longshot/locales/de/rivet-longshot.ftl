# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-longshot --help, and what it prints. Keep the command, its options and PICTURE, FOLDER as they are; the descriptions are lined up after them by the program.

help-title = Rivet Long Shot: die Bilder eines Ordners durchsehen
help-usage = Aufruf:
help-open-empty = Ohne Bild öffnen: eins öffnen oder hineinziehen
help-open-picture = Ein Bild öffnen und durch den Rest seines Ordners blättern
help-open-folder = Das erste Bild eines Ordners öffnen
help-sort =
    Den Ordner in dieser Reihenfolge durchgehen (Rivet Files
    gibt die Reihenfolge weiter, in der es ihn zeigt)
help-slideshow = Eine Diashow ab diesem Bild starten
help-desktop-entry = Rivet Long Shot zum App-Starter hinzufügen (für diesen Benutzer)
help-help = Diese Hilfe
help-version = Die Version
help-keys =
    Tasten: Left und Right blättern, + und - zoomen, 0 passt ein, 1 zeigt 100 %, R und Shift+R drehen,
    H und V spiegeln, F5 startet eine Diashow, F11 füllt den Bildschirm, I zeigt die Details,
    Delete verschiebt das Bild in den Papierkorb.
cli-added = { $path } hinzugefügt

## Errors on the command line, after "rivet-longshot: ". Clauses in lower case.

error-no-program = dieses Programm wurde nicht gefunden: { $error }
error-write = { $path } konnte nicht geschrieben werden: { $error }
error-sort = --sort nimmt name, size, type oder modified
error-unknown-option = unbekannte Option { $option } (siehe --help)
error-window = das Fenster konnte nicht geöffnet werden: { $error }
error-settings = die Einstellungen konnten nicht gespeichert werden: { $error }
error-samples = die Beispielbilder konnten nicht erstellt werden: { $error }

## The window title.

window-title = { $name } – Rivet Long Shot

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Datei
menu-edit = Bearbeiten
menu-view = Ansicht
menu-help = Hilfe
menu-button = Menü
menu-open-with = Öffnen mit
menu-copy = Kopieren
menu-slideshow-speed = Diashow-Tempo
menu-every-seconds = { $seconds ->
    [one] Jede Sekunde
   *[other] Alle { $seconds } Sekunden
}

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Öffnen …
action-open_folder = Ordner öffnen …
action-save = Gedrehtes Bild speichern
action-save_as = Kopie speichern …
action-set_wallpaper = Als Hintergrundbild festlegen
action-turn_left = Nach links drehen
action-turn_right = Nach rechts drehen
action-flip_across = Horizontal spiegeln
action-flip_down = Vertikal spiegeln
action-previous = Vorheriges
action-next = Nächstes
action-first = Erstes Bild
action-last = Letztes Bild
action-fit = An Fenster anpassen
action-actual_size = Originalgröße
action-details = Details
action-strip = Bildleiste
action-slideshow = Diashow
action-about = Über Rivet Long Shot

## Keyboard page: keys that can't be changed.

key-copy-the-picture = Bild kopieren
key-pause-the-slideshow = Diashow anhalten
key-leave-the-slideshow-or-full-screen = Diashow oder Vollbild verlassen

## The toolbar: tooltips on its buttons.

tip-open = Ein Bild öffnen
tip-previous = Vorheriges
tip-next = Nächstes
tip-details = Details
tip-slideshow = Diashow
tip-turn-right = Nach rechts drehen
tip-turn-left = Nach links drehen
tip-zoom-in = Vergrößern
tip-zoom-out = Verkleinern
tip-flip = Horizontal spiegeln
tip-flip-key = Horizontal spiegeln ({ $across })
tip-flip-keys = Horizontal spiegeln ({ $across }); { $down } spiegelt vertikal
tip-zoom = An Fenster anpassen oder in 100 % zeigen
tip-zoom-keys = An Fenster anpassen ({ $fit }) oder in 100 % zeigen ({ $actual })
tip-zoom-fit-key = An Fenster anpassen ({ $fit }) oder in 100 % zeigen
tip-zoom-actual-key = An Fenster anpassen oder in 100 % zeigen ({ $actual })

## The toolbar: the picture's place in its folder and the zoom level.

count = { $place } von { $total }
zoom-fit = Passend
zoom-percent = { $percent } %
zoom-name = Zoom, { $level }

## Messages that show for a few seconds at the bottom. $name is a picture's file name; $error is the system's reason.

said-saved-turned = Gedreht gespeichert.
said-trashed = „{ $name }“ wurde in den Papierkorb verschoben.
said-copy-saved = Kopie als „{ $name }“ gespeichert.
said-copied = „{ $name }“ kopiert.
said-wallpaper = „{ $name }“ ist jetzt das Hintergrundbild.
error-copy-save = Die Kopie konnte nicht als „{ $name }“ gespeichert werden: { $error }.
error-trash = „{ $name }“ konnte nicht in den Papierkorb verschoben werden ({ $error }).
error-restore-taken = „{ $name }“ ist noch im Papierkorb: Eine andere Datei hat jetzt ihren Namen.
error-restore = „{ $name }“ konnte nicht zurückgelegt werden ({ $error }).
error-wallpaper = Rivet Shell war nicht erreichbar, um das Hintergrundbild zu ändern.
error-read = Das Bild konnte nicht gelesen werden ({ $error }).
error-read-plain = Das Bild konnte nicht gelesen werden.
error-copy = Das Bild konnte nicht kopiert werden.

## Saving a turned picture: why it didn't work.

error-read-again = Das Bild konnte nicht erneut gelesen werden ({ $error }).
error-jpeg-layout = Die Angaben in diesem JPEG sind so abgelegt, dass sie sich nicht sicher ändern lassen, also blieb es, wie es war.
error-write-turned = Das gedrehte Bild konnte nicht geschrieben werden ({ $error }).
error-cant-turn-kind = Diese Art von Bild kann nicht gedreht gespeichert werden.
error-permission = Du hast keine Berechtigung, dieses Bild zu ändern.
error-save-turned = Das gedrehte Bild konnte nicht gespeichert werden ({ $error }).

## The file picker.

picker-open-folder = Einen Ordner öffnen
picker-open-picture = Ein Bild öffnen
picker-pictures = Bilder
picker-save-copy = Kopie speichern
picker-kind-pictures = { $kind }-Bilder

## The picture.

picture-cant-show = „{ $name }“ kann nicht angezeigt werden
picture-paused = Diashow angehalten
empty-title = Kein Bild geöffnet
empty-line = Öffne eins oder zieh eins hierher, um seinen Ordner durchzusehen.
empty-open = Öffnen …
drop-to-open = Zum Öffnen loslassen
arrow-previous = Vorheriges Bild
arrow-next = Nächstes Bild
arrow-previous-tip = Vorheriges (Left)
arrow-next-tip = Nächstes (Right)
strip-name = Bilder in diesem Ordner

## A bar over the picture while it's turned or flipped.

turn-view-only = Nur zur Ansicht gedreht: Diese Art von Bild kann nicht gedreht gespeichert werden.
turn-ask = Zur Ansicht gedreht. So speichern?
turn-save = Speichern
turn-back = Zurückdrehen

## "Save the turned picture?", asked before moving on from a turned picture.

ask-title = Gedrehtes Bild speichern?
ask-save = Gedreht speichern
ask-leave = So lassen, wie es war
ask-note-only = Nur die Angabe, wo oben ist, ändert sich, also geht kein Pixel verloren.
ask-rewrite = Es wird mit denselben Pixeln neu als { $kind } geschrieben.
ask-rewrite-camera = Es wird mit denselben Pixeln neu als { $kind } geschrieben. Die Kameradaten bleiben nicht erhalten.

## The details beside the picture. Row names are narrow; keep them short.

details-kind-size = { $kind } · { $size }
details-picture = Bild
details-camera = Kamera
details-size = Größe
details-pixels = { $width } × { $height } Pixel
details-kind = Art
details-color = Farbe
details-frames = Frames
details-frames-value = { $frames }, { $seconds } Sekunden
details-file-size = Dateigröße
details-changed = Geändert
details-changed-value = { $date }, { $time }
details-folder = Ordner

## Preferences: the line under each page's title, and the About page.

prefs-appearance-about = Farben, Stil und Textgröße
prefs-keyboard-about = Tasten und was sie tun
about-line = Die Bilder eines Ordners durchsehen

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Seine Werkzeuge für KI-Assistenten über Standardein- und -ausgabe anbieten
prefs-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
tool-list_pictures = Bilder eines Ordners auflisten
tool-list_pictures-about = Die Bilder in einem Ordner ansehen, in der Reihenfolge, in der Rivet Long Shot sie durchblättert, jeweils mit Größe und Änderungsdatum.
tool-read_details = Details eines Bildes lesen
tool-read_details-about = Größe in Pixeln, Format, Farben und Einzelbilder eines Bildes ansehen und was die Kamera gespeichert hat: Datum, Kamera, Objektiv, Belichtung und Ort.
tool-turn_picture = Bild drehen oder spiegeln
tool-turn_picture-about = Ein Bild um eine Vierteldrehung drehen, auf den Kopf stellen oder spiegeln und die Änderung in seiner Datei speichern.
tool-open_picture = Bild öffnen
tool-open_picture-about = Ein Bild in einem Fenster von Rivet Long Shot zeigen, mit dem Rest seines Ordners zum Durchblättern.
