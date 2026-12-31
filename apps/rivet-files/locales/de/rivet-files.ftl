# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Preferences pages: the sidebar names, each page's title and the line under it.

prefs-views = Ansichten
prefs-behavior = Verhalten
prefs-menu = Menü
prefs-modules = Module
prefs-system = System
prefs-plugins = Plugins
prefs-menu-title = Menü und Werkzeugleiste
prefs-appearance-about = Wie Rivet Files aussieht: Stil, Farben, Symbole und Schriften
prefs-views-about = Wie Ordner ihre Dateien zeigen
prefs-behavior-about = Wie Klicks, Löschen und die Tastatur funktionieren
prefs-menu-about = Ob die Menüleiste angezeigt wird, und die Knöpfe der Werkzeugleiste
prefs-modules-about = Zusätzliche Werkzeuge, die du ein- oder ausschalten kannst
prefs-system-about = Wie sich Rivet Files in den Desktop und das Terminal einfügt
prefs-ai-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
prefs-plugins-about = Was Plugins zu Rivet Files hinzufügen und welche an sind
prefs-keyboard-about = Tasten und was sie tun

## Messages after an action: short lines in the status bar.

flash-opening = „{ $name }“ wird geöffnet…
flash-restore-to-open = Stelle das Element aus dem Papierkorb wieder her, um es zu öffnen.
flash-cut = { $count ->
    [one] { $count } Element ausgeschnitten. Füge es ein, um es zu verschieben.
   *[other] { $count } Elemente ausgeschnitten. Füge sie ein, um sie zu verschieben.
}
flash-copied = { $count ->
    [one] { $count } Element kopiert. Füge es ein, um es zu kopieren.
   *[other] { $count } Elemente kopiert. Füge sie ein, um sie zu kopieren.
}
flash-undo = Rückgängig: { $what }
flash-redo = Wiederholt: { $what }
flash-nothing-to-undo = Nichts rückgängig zu machen
flash-nothing-to-redo = Nichts zu wiederholen
flash-bookmarked = Lesezeichen für „{ $name }“ gesetzt
flash-location-copied = Ort kopiert
flash-safe-to-remove = { $name } kann sicher entfernt werden
flash-window-failed = Fenster konnte nicht geöffnet werden: { $error }
flash-vim-keys-on = Vim-Tasten sind an: Drücke / zum Suchen, oder schalte sie in Einstellungen, Verhalten aus
flash-menu-bar-hidden = Menüleiste ausgeblendet.
flash-menu-bar-hidden-key = Menüleiste ausgeblendet. { $key } holt sie zurück.
flash-desktop-colors = Die Desktopfarben haben sich geändert. Rivet nutzt sie jetzt.

## Names for new items, before the person renames them.

new-folder-name = Unbenannter Ordner
new-file-name = Unbenanntes Dokument

## Error windows: a title, and a line saying what happened.

error-open-title = Öffnen nicht möglich
error-open-file-title = Datei kann nicht geöffnet werden
error-open-edit-title = Rivet Edit kann nicht geöffnet werden
error-open-diskjockey-title = Rivet Disk Jockey ließ sich nicht öffnen
error-open-longshot-title = Rivet Long Shot kann nicht geöffnet werden
error-terminal-title = Terminal kann nicht geöffnet werden
error-eject-title = Auswerfen nicht möglich
error-run-title = Ausführen nicht möglich
error-undo-rename-title = Umbenennen kann nicht rückgängig gemacht werden
error-gone = { $path } existiert nicht mehr.
error-eject = { $name } wird gerade verwendet, oder dir fehlt die Berechtigung zum Aushängen.
error-already-exists = „{ $name }“ existiert bereits.

## Status bar

status-vim-visual = -- VISUAL --

## The menu bar. Menu names are short; the bar is narrow.

menu-file = Datei
menu-edit = Bearbeiten
menu-view = Ansicht
menu-go = Gehe zu
menu-bookmarks = Lesezeichen
menu-help = Hilfe
menu-empty-trash = Papierkorb leeren
menu-undo-what = Rückgängig: { $what }
menu-redo-what = Wiederholen: { $what }
menu-cut = Ausschneiden
menu-copy = Kopieren
menu-paste = Einfügen
menu-bulk-rename = Mehrere umbenennen…
menu-restore = Wiederherstellen
menu-thumbnails = Bildvorschauen
menu-sort = Sortieren
menu-connect-to-server = Mit Server verbinden…
menu-about = Über Rivet Files
menu-leave-zen = Zen-Modus verlassen
menu-show-menu-bar = Menüleiste anzeigen
menu-customize-toolbar = Werkzeugleiste anpassen…
menu-reset-toolbar = Werkzeugleiste zurücksetzen
menu-edit-location = Ort bearbeiten
menu-open-in-new-tab = In neuem Tab öffnen
menu-open = Öffnen
menu-rename-bookmark = Umbenennen…
menu-remove-bookmark = Entfernen
menu-unmount = Aushängen
menu-open-in-diskjockey = In Rivet Disk Jockey öffnen

## Sorting, in the View menu and the column headers' menu.

sort-by-name = Nach Name
sort-by-size = Nach Größe
sort-by-type = Nach Typ
sort-by-modified = Nach Änderungsdatum
sort-reversed = Umgekehrte Reihenfolge
sort-folders-first = Ordner zuerst

## What an action undoes, after "Undo" or "Redo" in the Edit menu and the status bar.
## $count is the number of items; $name is a file's name.

undo-copy = { $count ->
    [one] Kopieren
   *[other] Kopieren ({ $count } Elemente)
}
undo-move = { $count ->
    [one] Verschieben
   *[other] Verschieben ({ $count } Elemente)
}
undo-trash = { $count ->
    [one] In den Papierkorb verschieben
   *[other] In den Papierkorb verschieben ({ $count } Elemente)
}
undo-restore = { $count ->
    [one] Wiederherstellen
   *[other] Wiederherstellen ({ $count } Elemente)
}
undo-rename = { $count ->
    [one] Umbenennen
   *[other] Umbenennen ({ $count } Elemente)
}
undo-rename-to = Umbenennen in „{ $name }“
undo-create = „{ $name }“ erstellen

## What an action did, shown in the status bar with an Undo button.
## $count is the number of items; $name is the file's name when there is one.

done-copied = { $count ->
    [one] „{ $name }“ kopiert.
   *[other] { $count } Elemente kopiert.
}
done-moved = { $count ->
    [one] „{ $name }“ verschoben.
   *[other] { $count } Elemente verschoben.
}
done-trashed = { $count ->
    [one] „{ $name }“ in den Papierkorb verschoben.
   *[other] { $count } Elemente in den Papierkorb verschoben.
}
done-restored = { $count ->
    [one] „{ $name }“ wiederhergestellt.
   *[other] { $count } Elemente wiederhergestellt.
}
done-renamed-many = { $count ->
    [one] { $count } Element umbenannt.
   *[other] { $count } Elemente umbenannt.
}
done-renamed = Umbenannt in „{ $name }“.

## Window buttons, for screen readers.

window-minimize = Minimieren
window-restore = Wiederherstellen
window-maximize = Maximieren
window-close = Schließen

## Tooltips on the toolbar and status bar buttons.

tip-back = Zurück
tip-forward = Vorwärts
tip-up = Übergeordneten Ordner öffnen
tip-type-location = Ort eingeben
tip-search = Suchen
tip-icon-view = Symbolansicht
tip-list-view = Listenansicht
tip-compact-view = Kompakte Ansicht
tip-column-view = Spaltenansicht
tip-show-hidden = Versteckte Dateien anzeigen
tip-sidebar = Seitenleiste ein- oder ausblenden
tip-peek = Peek-Bereich ein- oder ausblenden
tip-filters = Filter
tip-menu = Menü
tip-menu-key = Menü ({ $key } zeigt die Menüleiste wieder)
tip-new-tab = Neuer Tab
tip-show-places = Orte anzeigen
tip-show-tree = Ordnerbaum anzeigen
tip-hide-sidebar = Seitenleiste ausblenden (F9)
tip-show-sidebar = Seitenleiste einblenden (F9)
tip-hide-peek = Peek-Bereich ausblenden (F11)
tip-show-peek = Peek-Bereich einblenden (F11)
tip-zoom-out = Verkleinern
tip-zoom-in = Vergrößern
tip-eject = Auswerfen

## For screen readers.

a11y-toolbar = Werkzeugleiste
a11y-zoom = Zoom
a11y-disk-full = { $percent } % belegt

## The location bar and search.

location-hint = Pfad eingeben, z. B. /home oder ~/Dokumente
error-location-title = Ort nicht gefunden
error-location = „{ $location }“ existiert nicht.
search-hint = Diesen Ordner filtern
search-tip = Enter durchsucht auch die Unterordner
search-subfolders = Unterordner durchsuchen
crumb-search = Suche nach „{ $query }“ in { $folder }

## The status bar at the bottom of the window.

status-searching = Suche läuft… { $count } gefunden
status-items = { $count ->
    [one] { $count } Element
   *[other] { $count } Elemente
}
status-folder-selected = { $count ->
    [one] „{ $name }“ ausgewählt (enthält { $count } Element)
   *[other] „{ $name }“ ausgewählt (enthält { $count } Elemente)
}
status-file-selected = „{ $name }“ ausgewählt ({ $size })
status-folders-selected = { $count ->
    [one] { $count } Ordner ausgewählt
   *[other] { $count } Ordner ausgewählt
}
status-items-selected = { $count ->
    [one] { $count } Element ausgewählt ({ $size })
   *[other] { $count } Elemente ausgewählt ({ $size })
}
status-folders-and-items-selected = { $folders ->
    [one] { $folders } Ordner ausgewählt
   *[other] { $folders } Ordner ausgewählt
}, { $count ->
    [one] { $count } weiteres Element ausgewählt ({ $size })
   *[other] { $count } weitere Elemente ausgewählt ({ $size })
}
status-op = { $verb } „{ $name }“…
status-op-count = { $verb } „{ $name }“… ({ $at } von { $total })

## The sidebar.

sidebar-my-computer = Mein Computer
sidebar-bookmarks = Lesezeichen
sidebar-devices = Geräte
sidebar-network = Netzwerk
sidebar-places = Orte
sidebar-folders = Ordner

## Places: names of folders and locations. The user folders (Desktop, Documents…) show their real names when they have one.

place-home = Persönlicher Ordner
place-file-system = Dateisystem
place-recent = Zuletzt verwendet
place-trash = Papierkorb
place-network = Netzwerk
place-network-tip = Eingehängte Netzwerkfreigaben
place-desktop = Schreibtisch
place-documents = Dokumente
place-music = Musik
place-pictures = Bilder
place-videos = Videos
place-downloads = Downloads
place-host-files = Systemdateien des Hosts
place-host-files-tip = Die eigenen Systemordner des Computers, nicht die Kopien des Flatpaks

## Buttons used in several windows.

button-create = Erstellen
button-rename = Umbenennen
button-open = Öffnen
button-remove = Entfernen
button-delete-permanently = Endgültig löschen
button-move-to-trash = In den Papierkorb

## The Compress window: makes an archive (zip, tar…) of the selected items.

compress-title = Komprimieren
compress-what = { $count ->
    [one] Archiv aus „{ $name }“ erstellen
   *[other] Archiv aus { $count } Elementen erstellen
}
compress-name = Archivname
compress-format = Format
compress-not-installed = Auf diesem System nicht installiert

## Rename and New Folder / New Document windows.

rename-title = Umbenennen
new-folder-title = Neuer Ordner
new-document-title = Neues Dokument
new-in-folder = in „{ $folder }“
new-folder-hint = Ordnername
new-file-hint = Dateiname
new-problem-slash = Namen dürfen kein „/“ enthalten.
new-problem-dots = Dieser Name ist vom System belegt.
new-problem-exists = „{ $name }“ existiert hier bereits.
new-hidden-note = Beginnt mit einem Punkt und wird daher versteckt.
error-invalid-name-title = Ungültiger Name
error-name-slash = Namen dürfen kein „/“ enthalten.
error-name-empty-or-slash = Namen dürfen nicht leer sein oder „/“ enthalten.
error-name-used-title = Name bereits vergeben
error-name-used-folder = „{ $name }“ existiert in diesem Ordner bereits.
error-rename-title = Umbenennen nicht möglich
error-could-not-rename-title = Umbenennen nicht möglich
error-rename = Wurde nicht in „{ $name }“ umbenannt: { $error }.
error-create-title = Erstellen nicht möglich
error-create = „{ $name }“ wurde nicht erstellt: { $error }.
error-permissions-title = Berechtigungen konnten nicht geändert werden
error-file-picker-title = Dateiauswahl konnte nicht geändert werden
error-command-title = Der Befehl rivet-files konnte nicht erstellt werden

## Confirmations.

empty-trash-title = Papierkorb leeren?
empty-trash-line = { $count ->
    [one] { $count } Element wird endgültig gelöscht. Das lässt sich nicht rückgängig machen.
   *[other] { $count } Elemente werden endgültig gelöscht. Das lässt sich nicht rückgängig machen.
}
close-title = Abbrechen und schließen?
close-yes = Abbrechen und schließen
close-no = Weitermachen
close-line = { $action } ist noch nicht fertig, und Schließen bricht es mittendrin ab.
bookmark-rename-title = Lesezeichen umbenennen
bookmark-rename-hint = Name

## The Delete window.

delete-title = { $count ->
    [one] „{ $name }“ löschen?
   *[other] { $count } Elemente löschen?
}
delete-summary = { $kind ->
    [folders] { $folders ->
        [one] { $folders } Ordner
       *[other] { $folders } Ordner
    }
    [files] { $files ->
        [one] { $files } Datei
       *[other] { $files } Dateien
    }
   *[both] { $folders ->
        [one] { $folders } Ordner
       *[other] { $folders } Ordner
    }, { $files ->
        [one] { $files } Datei
       *[other] { $files } Dateien
    }
} · { $size }
delete-size-at-least = mindestens { $size }
delete-more = …und { $count } weitere
delete-trash-line = Im Papierkorb lassen sie sich wiederherstellen. Endgültiges Löschen lässt sich nicht rückgängig machen.
delete-permanent-line = Diese werden endgültig gelöscht. Das lässt sich nicht rückgängig machen.

## The Open With window.

open-with-title = { $count ->
    [one] „{ $name }“ öffnen
   *[other] { $count } Dateien öffnen
}
open-with-search = Anwendungen suchen
open-with-none = Keine passenden Anwendungen
open-with-recommended = Empfohlen
open-with-other = Andere Anwendungen
open-with-default = Standard
open-with-remember = Immer für diesen Dateityp verwenden
open-with-show-recommended = Nur empfohlene anzeigen
open-with-show-all = Alle Anwendungen anzeigen
flash-default-app = { $app } ist jetzt Standard für { $kind }

## The Properties window.

props-title = Eigenschaften
props-summary-folder = { $count ->
    [one] { $kind } · { $count } Element · { $size }
   *[other] { $kind } · { $count } Elemente · { $size }
}
props-summary-file = { $kind } · { $size }
props-basic = Übersicht
props-permissions = Berechtigungen
props-general = Allgemein
props-type = Typ
props-contents-label = Inhalt
props-contents = { $count ->
    [one] { $count } Element, { $size }
   *[other] { $count } Elemente, { $size }
}
props-contents-more = { $count ->
    [one] { $count } Element, { $size } oder mehr
   *[other] { $count } Elemente, { $size } oder mehr
}
props-counting = Wird gezählt…
props-size = Größe
props-bytes = { $count ->
    [one] { $count } Byte
   *[other] { $count } Byte
}
props-link-to = Verweist auf
props-location = Ort
props-dates = Daten
props-modified = Geändert
props-created = Erstellt
props-last-opened = Zuletzt geöffnet
props-ownership = Besitz
props-owner = Besitzer
props-group = Gruppe
props-others = Andere
props-access = Zugriff
props-read = Lesen
props-write = Schreiben
props-open = Öffnen
props-run = Ausführen

## Preferences: Appearance.

prefs-style = Stil
prefs-desktop-colors = Desktopfarben
prefs-follow-desktop-colors = Desktopfarben folgen
prefs-no-color-file = Keine Farbdatei des Desktops gefunden
prefs-add-matugen = Vorlage zu matugen hinzufügen
prefs-add-matugen-tip = Rivetsoft-Apps wechseln dann die Farbe mit dem Hintergrundbild.
prefs-matugen-failed = Die Konfiguration von matugen konnte nicht aktualisiert werden: { $error }
prefs-copy-template = Vorlage kopieren
prefs-copy-template-tip = Den Text der matugen-Vorlage kopieren
prefs-template-copied = Vorlage kopiert.
prefs-colors = Farben
prefs-light-or-dark = Hell oder dunkel
prefs-follow-system = Wie das System
prefs-light = Hell
prefs-dark = Dunkel
prefs-mode = Modus
prefs-mode-standard = Standard
prefs-mode-terminal = Terminal
prefs-nerd-font-hint = Installiere eine Nerd Font oder wähle eine als Festbreitenschrift, um Symbole im Terminal-Stil zu bekommen.
prefs-accent = Akzent
prefs-icons = Symbole
prefs-icon-theme = Symbolthema
prefs-system-named = System ({ $name })
prefs-rivet-icons = Rivets eigene
prefs-rivet-icons-tip = Rivets Symbole, in den Farben deines Desktops
prefs-icon-color = Symbolfarbe
prefs-typography = Typografie
prefs-font = Schrift
prefs-mono-font = Festbreitenschrift
prefs-text-size = Textgröße
prefs-use-system-size = Systemgröße verwenden
prefs-window = Fenster
prefs-title-bar = Titelleiste
prefs-title-bar-system = System
prefs-title-bar-app = App
prefs-toolbar = Werkzeugleiste
prefs-status-bar = Statusleiste
prefs-sidebar = Seitenleiste
prefs-peek-panel = Peek-Bereich
prefs-top = Oben
prefs-bottom = Unten
prefs-left = Links
prefs-right = Rechts
prefs-off = Aus

## Preferences: Views and Behavior.

prefs-folders = Ordner
prefs-default-view = Standardansicht
prefs-show-hidden = Versteckte Dateien anzeigen
prefs-folders-first = Ordner vor Dateien sortieren
prefs-show-thumbnails = Bildvorschauen anzeigen
prefs-sidebar-icons = Symbole der Seitenleiste
prefs-small = Klein
prefs-medium = Mittel
prefs-large = Groß
prefs-opening-deleting = Öffnen und Löschen
prefs-single-click = Elemente mit einem Klick öffnen
prefs-confirm-trash = Vor dem Verschieben in den Papierkorb fragen
prefs-keyboard-card = Tastatur
prefs-vim-keys = Vim-Tasten
prefs-show-keys = Tasten anzeigen
prefs-menu-bar = Menüleiste
prefs-show-menu-bar = Menüleiste anzeigen

## Preferences: Modules, extra tools that can be turned on or off.

module-bulk-rename = Mehrere umbenennen
module-bulk-rename-about = Viele Elemente auf einmal umbenennen. Drücke F2, wenn mehrere ausgewählt sind.
module-media = Umwandeln & Größe ändern
module-media-about = Bilder, Videos und Audio umwandeln und die Größe von Bildern ändern. Nutzt ffmpeg.
module-media-missing = Braucht ffmpeg, das nicht installiert ist. Installiere es aus den Paketen deiner Distribution.
module-actions = Eigene Aktionen
module-actions-about = Deine eigenen Befehle im Rechtsklickmenü. Jeder ist eine eigene Datei.
module-actions-count = { $count ->
    [one] { $count } Aktion: deine eigenen Befehle im Rechtsklickmenü.
   *[other] { $count } Aktionen: deine eigenen Befehle im Rechtsklickmenü.
}
module-actions-folder = Aktionsordner öffnen
module-actions-example = Beispiel hinzufügen
module-actions-example-tip = Eine kleine Aktion zum Kopieren und Anpassen: Make Executable

## Preferences: System. Each row is a narrow name, a status and buttons.

system-desktop = Desktop
system-launcher = App-Starter
system-added = Hinzugefügt
system-not-added = Nicht hinzugefügt
system-launcher-removed = Aus dem App-Starter entfernt.
system-update = Aktualisieren
system-update-tip = Den Starter auf diese Kopie von Rivet zeigen lassen
system-launcher-updated = Starter-Eintrag aktualisiert.
system-add = Hinzufügen
system-launcher-added = Rivet ist jetzt in deinem App-Starter.
system-default-manager = Standard-Dateimanager
system-another-app = Eine andere App
system-another-app-named = Eine andere App ({ $name })
system-make-default = Als Standard festlegen
system-default-done = Rivet ist jetzt dein Standard-Dateimanager.
system-terminal-command = Terminalbefehl
system-this-account = Dieses Konto
system-everyone = Alle
system-link = Verknüpfen
system-linked = Verknüpft
system-by-package = Von einem Paket installiert
system-other-copy = Zeigt auf eine andere Kopie
system-not-linked = Nicht verknüpft
system-unlinked = { $path } entfernt
system-needs-password = Fragt nach deinem Administratorpasswort
system-no-password = Kein Passwort nötig
system-file-picker = Dateiauswahl
system-open-save = Öffnen- und Speichern-Fenster
system-stop-rivet = Rivet nicht mehr verwenden
system-stop-rivet-tip = Stellt die vorherige Dateiauswahl wieder her
system-use-rivet = Rivet verwenden
system-use-rivet-tip = Andere Apps öffnen und speichern Dateien in Rivet Files
system-crash-reports = Absturzberichte
system-crash-saved-here = Auf diesem Computer gespeichert
system-crash-none = Keine
system-crash-saved = { $count ->
    [one] { $count } gespeichert
   *[other] { $count } gespeichert
}
system-show-latest = Neuesten anzeigen
system-open-folder = Ordner öffnen

## Preferences: About.

about-line = Ordne und öffne deine Dateien.
about-icon-theme = Verwendetes Symbolthema: { $name }

## Quick Actions (Ctrl+Shift+P): a searchable list of commands and options, under small group headings.

qa-hint = Befehl oder Option eingeben…
qa-none = Keine passenden Befehle
qa-footer = Up/Down wählen   ·   Enter ausführen   ·   Esc schließen
qa-group-view = Ansicht
qa-group-sort = Sortieren
qa-group-layout = Anordnung
qa-group-theme = Thema
qa-group-rivet = Rivet
qa-group-go = Gehe zu
qa-group-file = Datei
qa-group-edit = Bearbeiten
qa-group-help = Hilfe
qa-icon-view = Symbolansicht
qa-list-view = Listenansicht
qa-compact-view = Kompakte Ansicht
qa-column-view = Spaltenansicht
qa-show-hidden-files = Versteckte Dateien anzeigen
qa-picture-thumbnails = Bildvorschauen
qa-sidebar = Seitenleiste
qa-folder-tree-in-the-sidebar = Ordnerbaum in der Seitenleiste
qa-peek = Peek
qa-status-bar = Statusleiste
qa-menu-bar = Menüleiste
qa-split-view = Geteilte Ansicht
qa-other-pane = Anderer Bereich
qa-zen-mode = Zen-Modus
qa-terminal-mode = Terminal-Modus
qa-filters = Filter
qa-reload = Neu laden
qa-zoom-in = Vergrößern
qa-zoom-out = Verkleinern
qa-usual-size = Normale Größe
qa-reversed-order = Umgekehrte Reihenfolge
qa-folders-first = Ordner zuerst
qa-sidebar-on-the-right = Seitenleiste rechts
qa-peek-on-the-left = Peek links
qa-toolbar-at-the-bottom = Werkzeugleiste unten
qa-status-bar-at-the-top = Statusleiste oben
qa-app-title-bar = Titelleiste der App
qa-follow-system = Wie das System
qa-light = Hell
qa-dark = Dunkel
qa-preferences = Einstellungen
qa-quick-open = Schnell öffnen
qa-back = Zurück
qa-forward = Vorwärts
qa-open-parent = Übergeordneten Ordner öffnen
qa-home = Persönlicher Ordner
qa-file-system = Dateisystem
qa-recent = Zuletzt verwendet
qa-trash = Papierkorb
qa-network = Netzwerk
qa-connect-to-server = Mit Server verbinden
qa-type-a-location = Ort eingeben
qa-search-for-files = Nach Dateien suchen
qa-create-new-folder = Neuen Ordner erstellen
qa-create-new-document = Neues Dokument erstellen
qa-new-window = Neues Fenster
qa-new-tab = Neuer Tab
qa-close-tab = Tab schließen
qa-open-in-terminal = Im Terminal öffnen
qa-properties = Eigenschaften
qa-add-to-bookmarks = Zu Lesezeichen hinzufügen
qa-undo = Rückgängig
qa-redo = Wiederholen
qa-select-all = Alles auswählen
qa-copy-location = Ort kopieren
qa-move-to-trash = In den Papierkorb verschieben
qa-empty-trash = Papierkorb leeren
qa-keyboard-shortcuts = Tastenkürzel
qa-about-rivet-files = Über Rivet Files
qa-close-window = Fenster schließen
qa-sort-by-name = Nach Name sortieren
qa-sort-by-size = Nach Größe sortieren
qa-sort-by-type = Nach Typ sortieren
qa-sort-by-modification-date = Nach Änderungsdatum sortieren
qa-bulk-rename = Mehrere umbenennen
qa-rename = Umbenennen

## The file list.

a11y-folder = Ordner
a11y-files = Dateien
trash-restore-selected = Ausgewählte wiederherstellen
empty-cant-open = Dieser Ordner kann nicht geöffnet werden
empty-trash = Der Papierkorb ist leer
empty-network = Keine Netzwerkorte eingehängt
empty-searching = Suche läuft…
empty-search = Keine passenden Dateien
empty-filter = Keine Elemente passen zum Filter
empty-folder = Der Ordner ist leer
column-name = Name
column-size = Größe
column-type = Typ
column-original-location = Ursprünglicher Ort
column-deleted = Gelöscht
column-location = Ort
column-modified = Geändert

## The right-click menu on files and folders.

menu-open-in-edit = In Rivet Edit öffnen
menu-open-with-app = Mit { $app } öffnen
menu-open-in-longshot = In Rivet Long Shot öffnen
menu-run = Ausführen
menu-open-with = Öffnen mit
menu-other-app = Andere Anwendung…
menu-extract-here = Hier entpacken
menu-open-in-vice = In Rivet Vice öffnen
menu-convert = Umwandeln in…
menu-resize = Größe ändern…
menu-compress = Komprimieren…
menu-copy-to-pane = In anderen Bereich kopieren
menu-move-to-pane = In anderen Bereich verschieben
menu-paste-into = In Ordner einfügen
menu-open-containing = Übergeordneten Ordner öffnen
menu-empty-document = Leeres Dokument
error-run-action-title = „{ $name }“ konnte nicht ausgeführt werden

## Peek: the panel beside the files with a preview and details of the selected item.
## Row labels in its cards are narrow; keep them short.

peek-title = Peek
peek-nothing = Wähle ein Element aus, um seine Details zu sehen
peek-play-video = Video abspielen
peek-folder = Ordner
peek-summary-items = { $count ->
    [one] { $kind } · { $count } Element
   *[other] { $kind } · { $count } Elemente
}
peek-summary-size = { $kind } · { $size }
peek-contents = { $folders ->
    [one] { $folders } Ordner
   *[other] { $folders } Ordner
}, { $files ->
    [one] { $files } Datei
   *[other] { $files } Dateien
}
{ $inside }
peek-inside = { $count ->
    [one] { $count } Element darin, { $size }
   *[other] { $count } Elemente darin, { $size }
}
peek-inside-more = { $count ->
    [one] { $count } Element darin, { $size } oder mehr
   *[other] { $count } Elemente darin, { $size } oder mehr
}
peek-counting-items = { $count ->
    [one] { $count } Element, wird gezählt…
   *[other] { $count } Elemente, wird gezählt…
}
peek-opens-with = Öffnet mit
peek-deleted-from = Gelöscht aus
peek-picture = Bild
peek-video = Video
peek-audio = Audio
peek-text = Text
peek-document = Dokument
peek-details = Details
peek-read-write = Lesen und schreiben
peek-read-only = Nur lesen
peek-write-only = Nur schreiben
peek-no-access = Kein Zugriff
peek-owner-can = Besitzer darf
peek-others-can = Andere dürfen
peek-mode = Modus
peek-mode-runs = { $mode }, als Programm ausführbar
peek-disk = Datenträger
peek-space-used = Belegt
peek-free-of = { $free } frei von { $total }
peek-resize = Vorschaugröße ändern
sidebar-width = Breite der Seitenleiste
peek-width = Breite von Peek
peek-resize-tip = Ziehen ändert die Größe der Vorschau · Doppelklick setzt sie zurück
peek-open-folder = Ordner öffnen
peek-open-with = Mit { $app } öffnen
peek-other-app = Mit einer anderen Anwendung öffnen
peek-other-app-tip = Mit einer anderen Anwendung öffnen…
peek-pause = Pause
peek-play = Abspielen
peek-play-muted = Abspielen (stumm)
peek-position = Position
peek-today = Heute, { $time }
peek-yesterday = Gestern, { $time }
peek-date-time = { $weekday }, { $date }, { $time }
peek-many-title = { $count ->
    [one] { $count } Element ausgewählt
   *[other] { $count } Elemente ausgewählt
}
peek-many-summary = { $kind ->
    [folders] { $folders ->
        [one] { $folders } Ordner
       *[other] { $folders } Ordner
    }
    [files] { $files ->
        [one] { $files } Datei
       *[other] { $files } Dateien
    }
    [both] { $folders ->
        [one] { $folders } Ordner
       *[other] { $folders } Ordner
    }, { $files ->
        [one] { $files } Datei
       *[other] { $files } Dateien
    }
   *[none] {""}
}
peek-size-files-only = { $size }
    nur Dateien
peek-kinds = Arten
peek-newest = Neueste
peek-oldest = Älteste
peek-selection = Auswahl
tip-trash-origin = Aus: { $folder }
    Gelöscht: { $date }
drag-copy = { $count ->
    [one] + { $name } kopieren
   *[other] + { $count } Elemente kopieren
}
drag-move = { $count ->
    [one] { $name } verschieben
   *[other] { $count } Elemente verschieben
}

## Zen Mode: the window shows only the files; the toolbar and sidebar slide in from an edge.

zen-hint = Zen-Modus · zum { $toolbar ->
    [left] linken
    [right] rechten
    [top] oberen
   *[bottom] unteren
} Rand für die Werkzeugleiste
zen-hint-both = Zen-Modus · zum { $toolbar ->
    [left] linken
    [right] rechten
    [top] oberen
   *[bottom] unteren
} Rand für die Werkzeugleiste, zum { $sidebar ->
    [left] linken
    [right] rechten
    [top] oberen
   *[bottom] unteren
} Rand für die Seitenleiste
zen-hint-open = { $key } öffnet jeden Ordner
zen-hint-leave = { $key } zum Verlassen

## Quick Open (Ctrl+P): jump to a folder by typing part of its name.

spot-hint = Zu einem Ordner gehen…  (oder Pfad eingeben: / oder ~)
spot-none = Keine passenden Ordner
spot-footer = Up/Down wählen   ·   Enter öffnen   ·   Tab ergänzen   ·   Esc schließen
spot-trash = Gelöschte Elemente
spot-recent = Zuletzt verwendete Dateien

## The Network page and Connect to Server. $server is a server's name.

net-not-ready = Verbunden, aber der Ordner ist noch nicht verfügbar.
net-shares-on = Freigaben auf { $server }
net-all-servers = Alle Server
net-refresh = Aktualisieren
net-shares = Freigaben
net-no-shares = Dieser Server hat keine freigegebenen Ordner, die du sehen kannst.
net-shared-folder = Freigegebener Ordner
net-on-this-network = In diesem Netzwerk
net-looking = Suche nach Servern…
net-none-found = Keine Server gefunden. Gib mit „Mit Server verbinden…“ eine Adresse ein.
net-kind-smb = Dateifreigabe (SMB)
net-kind-sftp = Fernanmeldung (SFTP)
net-connected = Verbunden
net-disconnect = Trennen
net-nothing-connected = Noch nichts verbunden.
net-disconnected = Getrennt
net-disconnect-failed = Trennen nicht möglich
net-log-in-to = Bei { $server } anmelden
net-connect-title = Mit Server verbinden
net-needs-login = Dieser Server braucht einen Benutzernamen und ein Passwort.
net-address-example = Zum Beispiel smb://nas.local/share, sftp://server, ftp://host oder dav://host/path
net-address = Serveradresse
net-guest = Als Gast verbinden (ohne Passwort)
net-user = Benutzername
net-domain = Domäne (optional)
net-password = Passwort
net-connect = Verbinden
net-bad-address = Beginne die Adresse mit smb://, sftp://, ftp:// oder dav://
net-looking-at = { $server } wird durchsucht…
net-connecting = Verbindung zu { $server } wird hergestellt…
tip-close-esc = Schließen (Esc)

## Filters: show only some files in a folder, by type, name and date.

filters-show = Filter anzeigen
filters-strip = { $scope } — { $rule }
filters-strip-instead = { $scope } — { $rule } (statt { $others })
filters-turn-off = Ausschalten
filters-turn-off-tip = Diesen Filter ausschalten (seine Einstellungen bleiben erhalten)
filters-edit = Bearbeiten
filters-hidden = { $count ->
    [one] { $count } ausgeblendet
   *[other] { $count } ausgeblendet
}
filters-no-folder = Öffne einen Ordner, um ihn zu filtern.
filters-global = Global
filters-this-folder = Dieser Ordner
filters-this-folder-below = Dieser Ordner & darunter
filters-folder-below = „{ $name }“ & darunter
filters-global-tip = Global: für jeden Ordner ohne eigenen Filter
filters-this-folder-tip = Dieser Ordner: nur „{ $name }“
filters-below-tip = Dieser Ordner & darunter: „{ $name }“ und jeder Ordner darin
filters-in-use-here = Hier aktiv
filters-in-use = Aktiv: { $name }
filters-parent-tip = Ein Filter eines übergeordneten Ordners; zum Bearbeiten klicken
filters-use = Diese Filter verwenden
filters-on = An
filters-type = Typ
filters-name = Name
filters-modified = Geändert
filters-types-note = Nur die gewählten Typen werden angezeigt
filters-contains = Enthält
filters-excludes = Ohne
filters-includes = Muster
filters-excludes-hint = Namen ausblenden mit…
filters-contains-hint = Namen anzeigen mit…
filters-reset = Zurücksetzen
filters-reset-tip = Diesen Filter entfernen
filters-note = Es gilt immer nur ein Filter. Zuerst der eigene Filter eines Ordners, dann einer von einem übergeordneten Ordner, dann Global.
filter-type-folders = Ordner
filter-type-pictures = Bilder
filter-type-videos = Videos
filter-type-audio = Audio
filter-type-documents = Dokumente
filter-type-archives = Archive
filter-type-text = Code & Text
filter-type-other = Andere
filter-date-any = Jederzeit
filter-date-today = Heute
filter-date-week = Letzte Woche
filter-date-month = Letzter Monat
filter-date-year = Letztes Jahr
filter-date-older = Älter als ein Jahr
filter-name-contains = Name enthält „{ $text }“
filter-name-excludes = Name ohne „{ $text }“
filter-name-includes = Namen wie { $text }
filter-date-summary = { $range ->
    [today] heute
    [week] letzte Woche
    [month] letzter Monat
    [year] letztes Jahr
    [older] älter als ein Jahr
   *[any] jederzeit
}
filter-everything = alles

## Bulk Rename: renames several items at once, with a preview.

bulk-title = { $count ->
    [one] { $count } Element umbenennen
   *[other] { $count } Elemente umbenennen
}
bulk-preview = Vorschau
bulk-mode-insert = Einfügen / Überschreiben
bulk-mode-date = Datum / Uhrzeit
bulk-mode-number = Nummerierung
bulk-mode-remove = Zeichen entfernen
bulk-mode-replace = Suchen & Ersetzen
bulk-mode-case = Groß- / Kleinschreibung
bulk-text = Text
bulk-position = Position
bulk-mode = Modus
bulk-format = Format
bulk-date-of = Datum von
bulk-start-at = Beginn bei
bulk-text-between = Text dazwischen
bulk-number-goes = Nummer setzen
bulk-remove = Entfernen
bulk-starting-at = Ab
bulk-find = Suchen
bulk-replace-with = Ersetzen durch
bulk-change-to = Ändern in
bulk-apply-to = Anwenden auf
bulk-hint-text-to-insert = Einzufügender Text
bulk-hint-between = z. B. „ - “ oder „_“
bulk-hint-text-to-look-for = Zu suchender Text
bulk-hint-leave-empty-to-remove-it = Leer lassen, um ihn zu entfernen
bulk-start = Anfang
bulk-end = Ende
bulk-insert = Einfügen
bulk-overwrite = Überschreiben
bulk-last-modified = Zuletzt geändert
bulk-now = Jetzt
bulk-before-the-name = Vor den Namen
bulk-after-the-name = Hinter den Namen
bulk-lowercase = kleinbuchstaben
bulk-uppercase = GROSSBUCHSTABEN
bulk-title-case = Jedes Wort Groß
bulk-sentence-case = Erster Buchstabe groß
bulk-name = Name
bulk-extension = Endung
bulk-name-and-extension = Name und Endung
bulk-characters-suffix = {" "}Zeichen
bulk-from = ab
bulk-step = Schritt
bulk-digits = Stellen
bulk-match-case = Groß-/Kleinschreibung beachten
bulk-problems = { $count ->
    [one] { $count } kann nicht umbenannt werden. { $problem }
   *[other] { $count } können nicht umbenannt werden. { $problem }
}
bulk-changes = { $count } von { $total } werden umbenannt
bulk-done = { $count ->
    [one] { $count } Element umbenannt
   *[other] { $count } Elemente umbenannt
}
bulk-failed-title = Einige Elemente konnten nicht umbenannt werden
bulk-problem-empty = Leerer Name
bulk-problem-slash = Namen dürfen kein „/“ enthalten
bulk-problem-invalid = Kein gültiger Name
bulk-problem-same = Gleicher Name wie ein anderes Element
bulk-problem-exists = Eine Datei mit diesem Namen existiert bereits
bulk-kept-as = { $path }: { $error } (behalten als { $temp })

## Convert and Resize (with ffmpeg).

convert-title = { $count ->
    [one] „{ $name }“ umwandeln
   *[other] { $count } Dateien umwandeln
}
convert-to = Umwandeln in
convert-quality = Qualität
media-originals = Originale
media-keep = Behalten
convert-replace = Ersetzen
convert-replace-note = Die Originale kommen in den Papierkorb, sobald jedes umgewandelt ist.
convert-note = Neben den Originalen als .{ $ext } gespeichert
convert-button = Umwandeln
resize-one = Größe von „{ $name }“ ändern
resize-many = { $count ->
    [one] Größe von { $count } Bild ändern
   *[other] Größe von { $count } Bildern ändern
}
resize-by = Ändern nach
resize-percentage = Prozent
resize-fit = Einpassen in
resize-scale = Skalierung
resize-box = Rahmen
resize-overwrite = Überschreiben
resize-note-replace = Die Bilder werden direkt überschrieben
resize-note-copies = Neue Kopien tragen ihre Größe im Namen
resize-button = Größe ändern

## The file picker: the Open and Save window Rivet Files shows for other apps.

picker-name = Name
picker-all-files = Alle Dateien
picker-open-folder = Ordner öffnen
picker-use-name = Diesen Namen verwenden
picker-choose-files = Eine oder mehrere Dateien auswählen
picker-choose-file = Eine Datei auswählen
picker-files-selected = { $count ->
    [one] { $count } Datei ausgewählt
   *[other] { $count } Dateien ausgewählt
}
picker-save-into = { $count ->
    [one] { $count } Datei in „{ $folder }“ speichern
   *[other] { $count } Dateien in „{ $folder }“ speichern
}
picker-folder = Ordner: { $folder }
picker-replace-one = „{ $name }“ ersetzen?
picker-replace-one-body = Hier existiert bereits eine Datei mit diesem Namen. Beim Ersetzen wird ihr Inhalt überschrieben.
picker-replace-many = { $count } Dateien ersetzen?
picker-replace-many-body = { $names } und weitere existieren hier bereits. Beim Ersetzen wird ihr Inhalt überschrieben.
picker-replace = Ersetzen
picker-select = Auswählen
picker-save = Speichern
picker-title-folder = Ordner auswählen
picker-title-open-files = Dateien öffnen
picker-title-open-file = Datei öffnen
picker-title-save-file = Datei speichern
picker-title-save-files = Dateien speichern
column-no-permission = Keine Berechtigung
column-unreadable = Nicht lesbar

## Toolbar buttons, as the toolbar editor in Preferences names them.

tool-item-back = Zurück
tool-item-forward = Vorwärts
tool-item-up = Übergeordneter Ordner
tool-item-reload = Neu laden
tool-item-home = Persönlicher Ordner
tool-item-computer = Dateisystem
tool-item-editlocation = Ort eingeben
tool-item-pathbar = Ortsleiste
tool-item-search = Suchen
tool-item-viewicons = Symbolansicht
tool-item-viewlist = Listenansicht
tool-item-viewcompact = Kompakte Ansicht
tool-item-viewcolumns = Spaltenansicht
tool-item-newfolder = Neuer Ordner
tool-item-newtab = Neuer Tab
tool-item-terminal = Im Terminal öffnen
tool-item-showhidden = Versteckte Dateien anzeigen
tool-item-trash = Papierkorb
tool-item-properties = Eigenschaften
tool-item-bookmark = Lesezeichen für diesen Ordner
tool-item-sidebar = Seitenleiste ein/aus
tool-item-peek = Peek-Bereich ein/aus
tool-item-filters = Filter
tool-item-separator = Lücke
tool-item-flexspace = Flexibler Abstand
tool-item-menu = Menü (wenn die Menüleiste ausgeblendet ist)
icon-color-primary = Primär
icon-color-secondary = Sekundär
icon-color-tertiary = Tertiär

## What a running action is doing, in the status bar: "Copying “photo.jpg”…".

op-copy = Kopieren
op-move = Verschieben
op-trash = In den Papierkorb verschieben
op-delete = Löschen
op-restore = Wiederherstellen
op-emptytrash = Papierkorb leeren
op-compress = Komprimieren
op-extract = Entpacken
op-convert = Umwandeln
op-resize = Größe ändern
op-error-copy-into-itself = Ein Ordner kann nicht in sich selbst kopiert werden
op-error-move-into-itself = Ein Ordner kann nicht in sich selbst verschoben werden
op-error-cancelled = Abgebrochen
op-error-no-restore-info = Keine Informationen zum Wiederherstellen
copy-suffix = {" "}(Kopie)
copy-suffix-n = {" "}(Kopie { $n })

## Errors from connecting to network places.

net-error-no-gio = gio ist nicht verfügbar: { $error }
net-error-network-timeout = Das Netzwerk hat nicht rechtzeitig geantwortet.
net-share-on = { $share } auf { $server }
net-error-login-loop = Der Server fragt immer wieder nach einer Anmeldung. Prüfe Benutzername und Passwort.
net-error-connect = Verbindung nicht möglich.
net-error-server-timeout = Der Server hat nicht rechtzeitig geantwortet.
net-error-disconnect = Trennen nicht möglich (wird es noch verwendet?)

## Making Rivet Files the file picker (Preferences, System).

picker-unavailable-flatpak = In Flatpak nicht verfügbar
picker-unavailable-system = Das System legt fest, wo Portale liegen
picker-error-path = Rivets Pfad enthält ein Leerzeichen oder Anführungszeichen, womit der Sitzungsbus es nicht starten kann. Verknüpfe den Terminalbefehl (Einstellungen → System) oder verschiebe Rivet an einen einfacheren Ort.
picker-error-link = { $path } ist eine Verknüpfung; lege die Dateiauswahl dort fest, wo diese Datei erzeugt wird
convert-mp3-sound-only = MP3 (nur Ton)
media-error-start = ffmpeg konnte nicht gestartet werden: { $error }
media-error-trash = Umgewandelt, aber das Original konnte nicht in den Papierkorb verschoben werden: { $error }
media-error-picture = Kein lesbares Bild: { $error }
vice-not-installed = Rivet Vice ist nicht installiert
vice-error-start = Rivet Vice konnte nicht gestartet werden: { $error }

## Tabs and folders.

tab-search = Suche: { $query }
folder-error-permission = Du hast keine Berechtigung, diesen Ordner anzusehen.
folder-error-gone = Dieser Ordner existiert nicht mehr.
folder-error-other = Dieser Ordner kann nicht geöffnet werden: { $error }

## Adding Rivet Files to the desktop (Preferences, System).

desktop-error-no-exe = Der eigene Ort dieses Programms wurde nicht gefunden.
desktop-error-default = Die Liste der Standardanwendungen konnte nicht aktualisiert werden.
desktop-error-real-file = { $path } ist eine echte Programmdatei (vermutlich aus einem Paket) und wurde daher nicht angetastet.
desktop-error-real-file-short = Das ist eine echte Programmdatei und wurde daher nicht angetastet.
desktop-linked = Der Befehl rivet-files öffnet jetzt diesen Build ({ $path }).
desktop-linked-everyone = Der Befehl rivet-files öffnet jetzt für alle diesen Build ({ $path }).
desktop-error-password-command = Die Passwortabfrage wurde abgebrochen oder ist nicht verfügbar. Du kannst stattdessen dies in einem Terminal ausführen (es ist in deiner Zwischenablage):

    { $command }
desktop-error-password = Die Passwortabfrage wurde abgebrochen oder ist nicht verfügbar.
desktop-dev-launcher = einen Starter-Eintrag
desktop-dev-picker = die Dateiauswahl

## AI Tools in Preferences: what AI assistants can do in Rivet Files. Each tool's name, then a line about it.

tool-list = Ordner auflisten
tool-list-about = Was in einem Ordner liegt, Ordner zuerst: Name, Art (Ordner, Datei oder Verknüpfung), Größe in Byte, letzte Änderung und Dateityp jedes Eintrags.
tool-move = Verschieben oder umbenennen
tool-move-about = Eine Datei oder einen Ordner in einen anderen Ordner verschieben, oder an einen neuen Pfad, was sie umbenennt.
tool-copy = Kopieren
tool-copy-about = Eine Datei, oder einen Ordner mit allem darin, in einen anderen Ordner oder an einen neuen Pfad kopieren.
tool-trash = In den Papierkorb verschieben
tool-trash-about = Eine Datei oder einen Ordner in den Papierkorb verschieben, aus dem die Person sie in Rivet Files oder einem anderen Dateimanager wiederherstellen kann.
tool-open_with = Mit einer App öffnen
tool-open_with-about = Listet die Apps, die eine Datei öffnen können, die Standard-App zuerst, mit ihren IDs. Mit einer App öffnet es die Datei darin.

## The command line: rivet-files --help, and messages it prints. Keep option names (--home), the command name and MODE, FOLDER, FILE, SECS, DIR as they are.

cli-help = Rivet Files { $version }: der Dateimanager, den deine Freunde auch wollen

    Usage: rivet-files [OPTIONS] [FOLDER]
           rivet-files mcp

    Ohne FOLDER öffnet Rivet den Ort, an dem du zuletzt warst. Ein Pfad, ~ oder eine file://-URL öffnet diesen Ordner.
    `rivet-files mcp` gibt KI-Assistenten Werkzeuge zum Auflisten, Verschieben, Kopieren, Löschen in den Papierkorb und Öffnen von Dateien,
    über Standardeingabe und -ausgabe (MCP), ohne Fenster. Um einen Ordner namens mcp zu öffnen, nutze rivet-files ./mcp.
cli-options = Optionen:
cli-opt-help = Diese Hilfe anzeigen und beenden
cli-opt-version = Die Version ausgeben und beenden
cli-opt-home = Den persönlichen Ordner öffnen
cli-opt-view = In der Ansicht icons, list, compact oder columns starten
cli-opt-tree = Die Seitenleiste als Ordnerbaum anzeigen
cli-opt-hide-menubar = Mit ausgeblendeter Menüleiste starten
cli-opt-decorations = Die Titelleiste des Desktops verwenden
cli-opt-no-decorations = Rivets eigene Titelleiste verwenden
cli-opt-csd = Wie --no-decorations
cli-opt-screenshot = Ein Bild des Fensters speichern und beenden
    (--screenshot=FILE.png geht auch)
cli-opt-measure = Ein Fenster öffnen und nach SECS Sekunden beenden (Standard 15)
cli-opt-bench = Ordner ohne Fenster einlesen und die Zeit messen, dann beenden
cli-opt-export-icons = Die Logo-Symbole schreiben und beenden (Standard: data/icons)
cli-opt-install-desktop-entry = Rivet zum App-Starter hinzufügen und beenden
cli-opt-file-picker = Rivet zur Dateiauswahl anderer Apps machen, das beenden, oder anzeigen, welche es ist
cli-opt-portal = Den Dienst der Dateiauswahl ausführen (der Sitzungsbus startet ihn)
cli-opt-pick = Ein Auswahlfenster für eine Anfrage von stdin anzeigen
cli-picker-on = Rivet ist jetzt die Dateiauswahl.
cli-picker-off = Rivet ist nicht mehr die Dateiauswahl.
cli-picker-status = Dateiauswahl: { $app }
cli-picker-status-other = Dateiauswahl: eine andere App
cli-picker-status-unavailable = Dateiauswahl: nicht verfügbar ({ $why })
cli-picker-unknown = Unbekannte Wahl „{ $choice }“: nutze on, off oder status
cli-installed = { $path } installiert
cli-install-failed = Der Desktop-Eintrag konnte nicht installiert werden: { $error }

## Keyboard actions: menu items and rows on the Keyboard page.

action-new_folder = Neuen Ordner erstellen
action-new_document = Neues Dokument erstellen
action-preview = Vorschau
action-open_in_terminal = Im Terminal öffnen
action-add_bookmark = Zu Lesezeichen hinzufügen
action-copy_location = Ort kopieren
action-rename = Umbenennen…
action-view_icons = Symbole
action-view_list = Liste
action-view_compact = Kompakt
action-view_columns = Spalten
action-hidden_files = Versteckte Dateien anzeigen
action-peek = Peek
action-status_bar = Statusleiste
action-split_view = Geteilte Ansicht
action-next_pane = Anderer Bereich
action-terminal_mode = Terminal-Modus
action-filters = Filter
action-home = Persönlicher Ordner
action-location = Ort…
action-find = Nach Dateien suchen…

## Keyboard page: groups, and keys that can't be changed.

group-vim-keys = Vim-Tasten
key-step-through-the-preview = Durch die Vorschau blättern
key-copy-cut-paste = Kopieren / Ausschneiden / Einfügen
key-clear-the-selection = Auswahl aufheben
key-move-between-items = Zwischen Elementen wechseln
key-extend-the-selection = Auswahl erweitern
key-first-last-item = Erstes / letztes Element
key-open = Öffnen
key-complete-the-suggested-folder = Vorgeschlagenen Ordner übernehmen
key-search-subfolders-too-from-the-search-box = Auch Unterordner durchsuchen, aus dem Suchfeld
key-go-to-a-tab = Zu einem Tab wechseln
key-open-the-menus-on-the-panel = Die Menüs im Panel öffnen
key-move-down-up = Nach unten / oben
key-left-right-in-the-list-parent-open = Links / rechts (in der Liste: übergeordneter Ordner / öffnen)
key-parent-folder-open = Übergeordneter Ordner / öffnen
key-counts-move-5-go-to-item-10 = Zahlen davor: 5 weiter, zu Element 10
key-visual-select-as-you-move-esc-ends = Visual: beim Bewegen auswählen (Esc beendet)
key-copy = Kopieren
key-cut = Ausschneiden
key-paste = Einfügen
key-rename = Umbenennen
key-move-to-trash = In den Papierkorb verschieben
key-hidden-files = Versteckte Dateien
key-back-forward = Zurück / vorwärts
key-search-this-folder = Diesen Ordner durchsuchen
key-quick-actions = Schnellaktionen
key-home = Persönlicher Ordner
keys-arrows = Pfeiltasten
keys-alt-1-to-alt-9 = Alt+1 bis Alt+9
keys-d-d-or-x = d d oder x
keys-or-z-h = . oder z h
error-some-items-title = Einige Elemente konnten nicht verarbeitet werden
