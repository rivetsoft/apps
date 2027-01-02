# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-vice --help, and what it prints. Keep the command, its options and ARCHIVE, FILE, FOLDER as they are; the descriptions are lined up after them by the program.

help-title = Rivet Vice: Archive öffnen, entpacken und neue erstellen
help-usage = Aufruf:
help-desktop-entry = Rivet Vice zum App-Starter hinzufügen (für diesen Benutzer)
help-help = Diese Hilfe
help-version = Die Version
cli-added = { $path } hinzugefügt
help-open-empty = Ohne Archiv öffnen: eins öffnen oder Dateien hineinziehen
help-open-archive = Ein Archiv öffnen und seinen Inhalt zeigen
help-open-files = Öffnen, bereit zum Komprimieren
help-extract-here = Jedes Archiv neben sich entpacken, ohne Fenster
help-extract-to = Jedes Archiv nach FOLDER entpacken, ohne Fenster
help-no-limit = Mit beiden: ein Archiv entpacken, egal wie groß es wird
help-compress =
    Ein Archiv aus den Dateien erstellen, neben der ersten
    davon, ohne Fenster, und ausgeben, wo es liegt
help-names =
    Ein Archiv mit nur einem Eintrag oben wird als dieser Eintrag entpackt; eines mit mehreren
    bekommt einen Ordner mit dem Namen des Archivs. Nichts Vorhandenes wird überschrieben:
    Ein vergebener Name bekommt eine Zahl angehängt.

## Errors on the command line, after "rivet-vice: ". Clauses in lower case. $error is the system's reason.

error-no-program = dieses Programm wurde nicht gefunden: { $error }
error-write = { $path } konnte nicht geschrieben werden: { $error }
error-unknown-option = unbekannte Option { $option } (siehe --help)
error-window = das Fenster konnte nicht geöffnet werden: { $error }
error-settings = die Einstellungen konnten nicht gespeichert werden: { $error }
error-nothing-named = nichts angegeben (siehe --help)
error-no-tool = das Programm für { $kind }-Archive ist nicht installiert
error-no-file = { $path }: diese Datei gibt es nicht
error-extract-to = --extract-to braucht einen Ordner
error-past-limit = { $path }: Entpackt wären es mehr als { $size } oder { $files } Dateien, daher wurde es nicht entpackt. Mit --no-limit wird es trotzdem entpackt.
error-format = --format nimmt zip, tar.gz, tar.xz, tar.zst oder 7z

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Datei
menu-edit = Bearbeiten
menu-view = Ansicht
menu-help = Hilfe
menu-button = Menü
menu-go = Gehe zu
menu-sort = Sortieren
sort-name = Nach Name
sort-size = Nach Größe
sort-type = Nach Typ
sort-changed = Nach Änderungsdatum
sort-reversed = Umgekehrte Reihenfolge
menu-open = Öffnen
menu-extract = Entpacken …
menu-extract-many = { $count ->
    [one] { $count } Element entpacken …
   *[other] { $count } Elemente entpacken …
}

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Archiv öffnen …
action-compress_files = Dateien komprimieren …
action-compress_folder = Ordner komprimieren …
action-add_files = Dateien hinzufügen …
action-extract_all = Alles entpacken …
action-extract_selected = Auswahl entpacken …
action-show_in_files = In Files zeigen
action-clear_selection = Auswahl aufheben
action-menu_bar = Menüleiste anzeigen
action-up = Einen Ordner nach oben
action-about = Über Rivet Vice
group-help = Hilfe

## Keyboard page: keys that can't be changed. Keep "click" in the keys as your language says it.

key-close-find = Suche schließen
key-add-to-the-selection = Zur Auswahl hinzufügen
key-select-a-run = Einen Bereich auswählen
key-open-a-folder = Einen Ordner öffnen
keys-ctrl-click = Ctrl+Klick
keys-shift-click = Shift+Klick

## The toolbar.

toolbar-name = Werkzeugleiste
tip-up = Einen Ordner nach oben
tip-open = Ein Archiv öffnen
toolbar-new = Neu
tip-new = Neues Archiv
tip-add-closed = Öffne ein Archiv, um etwas hinzuzufügen
tip-add = Dateien zu { $place } hinzufügen (oder hierher ziehen)
tip-add-cant = Vice kann noch nichts zu { $kind }-Archiven hinzufügen: nur zip, 7z und tar
toolbar-extract = Entpacken
tip-extract = Alles entpacken
toolbar-some = Auswahl
tip-some-none = Wähle Elemente aus, um nur diese zu entpacken
tip-some = { $count ->
    [one] Das { $count } ausgewählte Element entpacken
   *[other] Die { $count } ausgewählten Elemente entpacken
}
tip-find = In diesem Archiv suchen
find-hint = In diesem Archiv suchen
no-archive = Kein Archiv geöffnet

## The list of what is in the archive.

reading = Archiv wird gelesen …
column-name = Name
column-size = Größe
column-type = Typ
column-folder = Ordner
column-changed = Änderungsdatum
list-no-match = Nichts in diesem Archiv passt zu „{ $find }“
list-type-to-find = Tippe, um Namen im ganzen Archiv zu finden
list-empty-folder = Dieser Ordner ist leer
list-name = Archivinhalt
row-folder = { $files ->
    [one] Ordner, { $files } Datei
   *[other] Ordner, { $files } Dateien
}
row-file = { $size }, { $date }
files = { $count ->
    [one] { $count } Datei
   *[other] { $count } Dateien
}

## With nothing open.

welcome-title = Öffne ein Archiv oder zieh eins hierher
welcome-line = Zieh andere Dateien oder einen Ordner hierher, um ein neues Archiv zu erstellen.
welcome-open = Archiv öffnen …

## Dropping files on the window.

drop-add = Loslassen, um zu { $place } hinzuzufügen
drop-add-line = In { $archive } wird nichts überschrieben.
drop-open = Loslassen, um ein Archiv zu öffnen oder zu erstellen
drop-cant-add = Vice kann nichts zu { $archive } hinzufügen, also werden andere Dateien ein neues Archiv.
drop-open-line = Ein Archiv wird geöffnet; andere Dateien werden ein neues.

## The status bar along the bottom.

status-selected = { $files ->
    [one] { $files } Datei ausgewählt, { $size }
   *[other] { $files } Dateien ausgewählt, { $size }
}
status-found = { $count ->
    [one] { $count } Element gefunden
   *[other] { $count } Elemente gefunden
}
status-total = { $files ->
    [one] { $files } Datei, { $size } entpackt
   *[other] { $files } Dateien, { $size } entpackt
}
status-stop = Stopp
show-in-files = In Files zeigen

## Work under way, and what happened. $name is an archive's file name; $place a folder; $error the archive tool's own words.

work-extracting-from = Entpacke aus { $name } …
work-extracting = Entpacke { $name } …
work-adding = Füge zu { $name } hinzu …
work-making = Erstelle { $name } …
said-extracted-some = { $count ->
    [one] { $count } Element nach { $place } entpackt.
   *[other] { $count } Elemente nach { $place } entpackt.
}
said-extracted = Nach { $place } entpackt.
said-added = { $count ->
    [one] { $count } Element zu { $place } hinzugefügt.
   *[other] { $count } Elemente zu { $place } hinzugefügt.
}
said-made = { $place } erstellt.
said-stopped = Angehalten.
error-extract = Entpacken nicht möglich.
error-add = Zum Archiv konnte nichts hinzugefügt werden.
error-make = Das Archiv konnte nicht erstellt werden.
error-open = { $name } konnte nicht geöffnet werden.

## The file picker's titles.

picker-archive = Ein Archiv öffnen
picker-extract = Entpacken nach
picker-folder = Zu komprimierender Ordner
picker-files = Zu komprimierende Dateien
picker-add = Zum Archiv hinzufügen

## New Archive: the window that names a new archive and picks its kind.

making-title = Neues Archiv
making-button = Archiv erstellen
making-line-one = { $name } komprimieren
making-name = Archivname
items = { $count ->
    [one] { $count } Element
   *[other] { $count } Elemente
}

## Preferences.

prefs-appearance-about = Farben, Stil und Textgröße
prefs-keyboard-about = Tasten und was sie tun
prefs-general-about = Wie sich Rivet Vice verhält
prefs-window = Fenster
prefs-menubar = Menüleiste anzeigen
about-line = Archive öffnen, entpacken und neue erstellen.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Seine Werkzeuge für KI-Assistenten über Standardein- und -ausgabe anbieten
prefs-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
tool-list_archive = Inhalt eines Archivs auflisten
tool-list_archive-about = Die Dateien und Ordner in einem Archiv mit ihrer entpackten Größe ansehen, ohne etwas zu entpacken.
tool-extract = Archiv entpacken
tool-extract-about = Alles oder nur einen Teil aus einem Archiv in einen Ordner entpacken.
tool-compress = Archiv erstellen
tool-compress-about = Aus Dateien und Ordnern ein neues Archiv erstellen und neben dem ersten davon speichern.
