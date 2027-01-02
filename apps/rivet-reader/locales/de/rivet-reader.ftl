# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-reader --help, and what it prints. Keep the command, its options and FILE as they are; the descriptions are lined up after them by the program.

help-title = Rivet Reader: PDFs und Comics lesen, scrollend oder Seite für Seite
help-usage = Aufruf:
help-desktop-entry = Rivet Reader zum App-Starter hinzufügen (für diesen Benutzer)
help-help = Diese Hilfe
help-version = Die Version
cli-added = { $path } hinzugefügt
help-open-empty = Ohne Dokument öffnen: eins öffnen oder hineinziehen
help-open-file = Ein PDF, einen Comic (cbz, cbr, cb7) oder ein Bild öffnen
help-resume = Eine Datei öffnet sich auf der Seite, auf der sie verlassen wurde.

## Errors on the command line, after "rivet-reader: ". Clauses in lower case. $error is the system's reason.

error-no-program = dieses Programm wurde nicht gefunden: { $error }
error-write = { $path } konnte nicht geschrieben werden: { $error }
error-unknown-option = unbekannte Option { $option } (siehe --help)
error-window = das Fenster konnte nicht geöffnet werden: { $error }
error-settings = die Einstellungen konnten nicht gespeichert werden: { $error }

## The window title.

window-title = { $name } – Rivet Reader

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Datei
menu-edit = Bearbeiten
menu-view = Ansicht
menu-help = Hilfe
menu-button = Menü
menu-go = Gehe zu
menu-copy = Kopieren
menu-dark-pages = Dunkle Seiten
menu-zoom = Zoom
dark-with-desktop = Wie der Desktop
dark-always = Immer
dark-never = Nie
zoom-fit-width = Breite anpassen
zoom-fit-page = Seite anpassen
zoom-percent = { $percent } %

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Öffnen …
action-print = Drucken …
action-select_all = Text der Seite auswählen
action-single_page = Einzelseite
action-status_bar = Statusleiste
action-dark_pages = Dunkle Seiten
action-fit_width = Breite anpassen
action-actual_size = Originalgröße
action-fit_page = Seite anpassen
action-rotate_right = Nach rechts drehen
action-rotate_left = Nach links drehen
action-menu_bar = Menüleiste anzeigen
action-first_page = Erste Seite
action-last_page = Letzte Seite
action-about = Über Rivet Reader

## Keyboard page and Quick Actions: groups of Rivet Reader's own, and keys that can't be changed.

group-zoom = Zoom
group-find = Suchen
key-copy-the-selected-text = Ausgewählten Text kopieren
key-next-or-previous-match-in-the-find-box = Nächster oder vorheriger Treffer, im Suchfeld
key-close-the-find-bar-or-clear-the-selection = Suchleiste schließen oder Auswahl aufheben
key-next-or-previous-page = Nächste oder vorherige Seite
key-scroll = Scrollen
key-scroll-a-screen = Eine Bildschirmseite scrollen

## Quick Actions (Ctrl+Shift+P): commands, the outline's sections and pages.

quick-hint = Befehl, Abschnitt oder Seitenzahl eingeben …
quick-empty = Keine Treffer
quick-legend = Up/Down wählen   ·   Enter ausführen   ·   Esc schließen
quick-go-to-page = Gehe zu Seite { $page }
page-number = Seite { $page }

## The toolbar and status bar.

tip-sidebar = Seitenleiste
tip-open = Ein Dokument öffnen
tip-find = Suchen
tip-dark-pages = Dunkle Seiten: heller Text auf dunklen Seiten
tip-single-page = Einzelseite: eine Seite nach der anderen statt Scrollen
tip-rotate = Drehen
tip-zoom-in = Vergrößern
tip-zoom-out = Verkleinern
page-field = Seitenzahl
page-of = von { $total }

## The find bar.

find-hint = Im Dokument suchen
find-previous = Vorheriger
find-next = Nächster
find-match-case = Groß/Klein
find-match-case-tip = Groß- und Kleinschreibung beachten
find-not-found = Nicht gefunden
find-searching = Durchsuche Seite { $page } von { $total } …
find-count = { $count }
find-count-searching = { $count }, suche …
find-at = { $at } von { $count }
find-at-searching = { $at } von { $count }, suche …
find-close = Schließen (Esc)

## The sidebar.

side-pages = Seiten
side-outline = Gliederung

## The pages.

pages-name = Seiten
scroll-name = Position im Dokument
opening = { $name } wird geöffnet …
opening-stop = Stopp
empty-title = Kein Dokument geöffnet
empty-line = Öffne ein PDF oder einen Comic oder zieh es hierher.
empty-open = Öffnen …
failed-title = { $name } konnte nicht geöffnet werden
no-pdfium-title = PDFium ist nicht installiert
no-pdfium-line = Installiere es mit deiner Paketverwaltung oder hol dir Rivet Reader über Rivet Manager.

## Messages at the bottom for a few seconds. $error is why, from the system.

said-printed = An den Drucker gesendet.
error-print = Das Dokument wurde nicht gedruckt.
error-link = Der Link wurde nicht geöffnet.

## A locked PDF: the password window.

password-title = { $name } ist gesperrt
password-line = Gib sein Passwort ein, um es zu öffnen.
password-wrong = Mit diesem Passwort ließ es sich nicht öffnen. Versuch es noch einmal.
password-open = Öffnen
password-field = Passwort

## Properties: a window of the document's details. Row names are narrow; keep them short.

props-title = Eigenschaften
props-file = Datei
props-folder = Ordner
props-doc-title = Titel
props-author = Autor
props-subject = Thema
props-made-with = Erstellt mit
props-pdf-version = PDF-Version
props-pages = Seiten
props-page-size = Seitengröße
props-page-size-value = { $width } × { $height } mm ({ $width_in } × { $height_in } Zoll)
props-file-size = Dateigröße

## The file picker, and dropping a file on the window.

picker-open = Ein Dokument öffnen
picker-pictures = Bilder
drop-to-open = Zum Öffnen loslassen

## Preferences.

prefs-appearance-about = Farben, Stil und Textgröße
prefs-keyboard-about = Tasten und was sie tun
prefs-general-about = Wie Rivet Reader Dokumente zeigt
prefs-pages = Seiten
prefs-dark-pages = Dunkle Seiten
prefs-single = Eine Seite nach der anderen zeigen
prefs-window = Fenster
prefs-menubar = Menüleiste anzeigen
prefs-statusbar = Statusleiste anzeigen
about-line = PDFs und Comics lesen.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Seine Werkzeuge für KI-Assistenten über Standardein- und -ausgabe anbieten
prefs-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
tool-read_document = Angaben zu einem Dokument lesen
tool-read_document-about = Wie viele Seiten ein Dokument hat, Titel und Autor sowie die Gliederung mit der Seite jeder Überschrift.
tool-read_pages = Seiten als Text lesen
tool-read_pages-about = Der Text der Seiten eines PDFs, so wie ihn das Kopieren aus dem Fenster liefert.
tool-search_document = Dokument durchsuchen
tool-search_document-about = Wörter in einem PDF finden: jede Fundstelle mit Seite und den Wörtern darum herum.
tool-list_recent = Zuletzt geöffnete Dokumente auflisten
tool-list_recent-about = Die zuletzt geöffneten Dokumente, das neueste zuerst, mit der Seite, auf der jedes verlassen wurde.
tool-open_document = Dokument in Rivet Reader öffnen
tool-open_document-about = Der Person ein Dokument in einem Fenster von Rivet Reader zeigen, auf einer angegebenen Seite oder dort, wo sie aufgehört hat.
