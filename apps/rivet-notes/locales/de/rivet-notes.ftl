# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-notes --help, and what it prints. Keep the command, its options
## (--note, --vault) and FOLDER, PATH, NOTE.md, ID, TITLE as they are.

help-title = Rivet Notes: Markdown-Notizen in einfachen Ordnern, mit Links, Tags und Todos
help-usage = Aufruf:
help-open = Das Fenster öffnen (mit FOLDER als Vault oder dem zuletzt genutzten)
help-note = …auf dieser Notiz (PATH ab der obersten Ebene des Vaults)
help-file =
    Eine Notiz in ihrem Vault öffnen, auf einem Aufzählungspunkt (oder #Überschrift);
    eine file://-Adresse geht auch
help-new = Eine Notiz anlegen und öffnen
help-tags = Die Tags eines Vaults auflisten, mit der Zahl der Notizen je Tag
help-vaults = Die Vaults und das Todo-Tag, für andere Rivet-Apps
help-shell-plugin = Als Notizen-Plugin von Rivet Shell laufen (die Shell startet das)
help-mcp =
    Die Vaults KI-Assistenten als Werkzeuge anbieten, über Standard-
    ein- und -ausgabe (MCP), ohne Fenster
help-desktop-entry = Rivet Notes zum App-Starter hinzufügen (für diesen Benutzer)
help-help = Diese Hilfe
help-version = Die Version
help-vault =
    Ein Vault ist ein beliebiger Ordner: Seine .md-Dateien sind die Notizen, seine Unterordner deren Ordner.
    Ordner und Dateien, die mit einem Punkt beginnen (.git, .obsidian), werden ausgelassen.
cli-new-which-vault = rivet-notes: Welcher Vault? (rivet-notes new --vault FOLDER TITLE)
cli-tags-which-vault = rivet-notes: Welcher Vault? (rivet-notes tags FOLDER)
cli-new-failed = rivet-notes: Die Notiz konnte nicht angelegt werden: { $error }
cli-added = { $path } hinzugefügt
cli-window-failed = rivet-notes: Das Fenster konnte nicht geöffnet werden: { $error }
error-no-program = Dieses Programm wurde nicht gefunden: { $error }
error-write = { $path } konnte nicht geschrieben werden: { $error }
desktop-dev-launcher = ein Starter-Eintrag
untitled = Ohne Titel
duplicate-name = { $name } Kopie

## Dates. $us is 1 in American English, which puts the month first. $month and $weekday are
## rivet-i18n's names for them (short or in full, as each note says).

date-day-month = { $day }. { $month }
date-day-month-year = { $day }. { $month } { $year }
date-weekday-day-month = { $weekday }, { $day }. { $month }
date-full = { $weekday }, { $day }. { $month } { $year }
date-month-year = { $month } { $year }
date-time = { $date }, { $time }

## The window: menus. Menu items are Title Case in English.

menu-file = Datei
menu-edit = Bearbeiten
menu-format = Format
menu-view = Ansicht
menu-help = Hilfe
menu-todos = Todos
menu-switch-vault = Vault wechseln
menu-open-vault = Ordner als Vault öffnen…
menu-show-vault-folder = Vault-Ordner anzeigen
menu-no-vaults = Noch keine Vaults
menu-by-folder = Nach Ordner
menu-by-tag = Nach Tag
menu-tags-below = Tags unter den Ordnern
menu-drag-hint = Oder zieh den Titel eines Bereichs in der Seitenleiste
menu-properties = Eigenschaften
menu-live-mode = Live-Modus
menu-breadcrumbs = Pfadleiste
menu-center-notes = Notizen standardmäßig zentrieren
menu-status-bar = Statusleiste
menu-zoom-out = Verkleinern
menu-about = Über Rivet Notes

## The window: messages in the status bar and over the note.

vault-open-title = Ordner als Vault öffnen
no-vault = Kein Vault
msg-no-folder = Es gibt keinen Ordner { $path }
msg-open-failed = { $path } konnte nicht geöffnet werden
msg-save-failed = Speichern fehlgeschlagen: { $error }
msg-close-again = Schließ noch einmal, um ohne Speichern zu beenden.
msg-merged = Die anderswo an dieser Notiz gemachten Änderungen wurden übernommen.
msg-copied = Diese Notiz wurde auch anderswo geändert, deine Fassung steht deshalb in „{ $name }“.
msg-daily-made = Die heutige Notiz wurde angelegt: { $date }.
msg-daily-folder-failed = Der Ordner für Tagesnotizen konnte nicht angelegt werden. Prüfe, ob du dort schreiben darfst. ({ $error })
msg-daily-failed = Die heutige Notiz konnte nicht angelegt werden. Prüfe, ob du in den Ordner für Tagesnotizen schreiben darfst. ({ $error })
msg-new-failed = Die Notiz konnte nicht angelegt werden: { $error }
msg-exists = „{ $name }“ gibt es dort schon.
msg-rename-failed = Umbenennen fehlgeschlagen: { $error }
msg-taken = In { $folder } gibt es schon „{ $name }“.
msg-taken-top = Auf der obersten Ebene des Vaults gibt es schon „{ $name }“.
msg-moved = „{ $name }“ nach „{ $folder }“ verschoben.
msg-moved-top = „{ $name }“ auf die oberste Ebene des Vaults verschoben.
msg-move-failed = Verschieben fehlgeschlagen: { $error }
msg-duplicate-failed = Duplizieren fehlgeschlagen: { $error }
msg-trashed = „{ $name }“ in den Papierkorb verschoben.
msg-trash-failed = Verschieben in den Papierkorb fehlgeschlagen (gio wird benötigt).

## Rivet memories: a vault of what each Rivet (an AI helper in the Riveting app) remembers.
## Rivet memories is its name and stays as it is; Riveting and Burrow Bubble are app names.

memories-ask-title = Rivet memories als Vault hinzufügen?
memories-ask-line = Das Gedächtnis jedes Rivets und jedes Raums ist darin eine Notiz.
memories-ask-add = Vault hinzufügen
memories-ask-no = Nicht hinzufügen
memories-now-server = Deine Rivets laufen jetzt auf Burrow Bubble, deshalb zeigt Rivet memories ihr Gedächtnis von dort.
memories-now-here = Deine Rivets laufen wieder auf diesem Computer, deshalb zeigt Rivet memories ihr Gedächtnis von hier.
memories-stopped = Deine Rivets laufen nicht mehr auf Burrow Bubble, deshalb synchronisiert Rivet memories nicht mehr. Die Notizen bleiben auf diesem Computer.
memories-added = { $name } ist jetzt bei deinen Vaults. Wechsle über Datei → Vault wechseln dorthin.
msg-location-copied = Speicherort kopiert
msg-open-folder-failed = Der Ordner konnte nicht geöffnet werden: { $error }
msg-folder-failed = Der Ordner konnte nicht angelegt werden: { $error }
msg-bullet-gone = Dieser Aufzählungspunkt ist nicht mehr in der Notiz.
msg-block-moved = Dieser Block ist jetzt in { $note }.
msg-no-block = Hier gibt es keinen Block, auf den verlinkt werden kann.
msg-block-id-failed = Der Notiz konnte keine Block-ID hinzugefügt werden. Prüfe, ob du in sie schreiben darfst.
msg-hide = Meldung ausblenden
msg-hide-tip = Zum Ausblenden klicken
tip-keys = { $words } ({ $keys })
top-of-vault = Oberste Ebene des Vaults

## The toolbar and the status bar.

toolbar-menu = Menü
toolbar-sidebar = Seitenleiste
toolbar-new-or-daily = Neue Notiz oder Tagesnotiz
toolbar-new-or-daily-keys = Neue Notiz ({ $new }) oder Tagesnotiz ({ $daily })
toolbar-new-note = Neue Notiz
toolbar-daily-note = Tagesnotiz
toolbar-new-note-tip = Neue Notiz
toolbar-peek = Peek: Details und Darstellung dieser Notiz
toolbar-graph = Graph
toolbar-todos = Todos: alle Super-Todos im Vault
toolbar-search = Notizen oder #Tag suchen
status-vault-tip =
    { $path }
    Vault wechseln über Datei → Vault wechseln
status-words = { $count ->
    [one] { $count } Wort
   *[other] { $count } Wörter
    }

## The window when nothing is open.

empty-title = Noch keine Notizen
empty-line = Leg eine an oder füge diesem Ordner Markdown-Dateien hinzu.
empty-new = Neue Notiz
empty-pick-left = Wähl links eine Notiz
empty-pick-quick = Wähl eine Notiz mit Ctrl+P
empty-or-new = oder leg mit Ctrl+N eine neue an
welcome-line = Ein Vault ist ein Ordner mit Markdown-Notizen. Öffne einen, um anzufangen.
welcome-recent = Zuletzt genutzte Vaults

## The sidebar: folders and tags, each a panel. Menu items are Title Case.

side-open = Öffnen
side-new-note = Neue Notiz…
side-new-folder = Neuen Ordner anlegen…
side-rename = Umbenennen…
side-duplicate = Duplizieren
side-trash = In den Papierkorb verschieben…
side-share = Teilen…
side-copy-location = Speicherort kopieren
side-show-in-folder = Im Ordner anzeigen
side-open-in-files = In der Dateiverwaltung öffnen
side-collapse = Einklappen
side-expand = Ausklappen
side-collapse-all = Alle einklappen
side-expand-all = Alle ausklappen
side-only-tag = Nur #{ $tag } anzeigen
side-untagged = Ohne Tag
side-no-tags = Noch keine Tags. Füge sie in den Eigenschaften einer Notiz hinzu oder schreib #tag in ihren Text.
side-found = { $count } gefunden
side-splitter = Platz zwischen den Bereichen aufteilen
side-splitter-tip = Ziehen, um den Platz aufzuteilen
side-drop-tab = { $panel } (als Tab)
side-drop-above = { $panel } (darüber)
side-drop-below = { $panel } (darunter)
side-drop-top = Auf die oberste Ebene des Vaults verschieben
side-fold-panel = Diesen Bereich einklappen
side-panel-bar = Titelleiste des Bereichs
side-move-panel = { $panel } verschieben
side-tabs = Tabs
side-stacked = Gestapelt
side-panel-options = Bereichsoptionen
side-panel-options-tip = Bereichsoptionen
side-edited = Bearbeitet { $date }
panel-folders = Ordner
panel-tags = Tags

## The note: its header, title and text.

note-reading-view = Leseansicht
note-read = Lesen
note-mode-live = Live
note-mode-live-tip = Live-Modus: formatiert außer der Zeile, auf der du bist. Klicken für den Quelltextmodus
note-mode-source-tip = Quelltextmodus: Markdown, wie geschrieben. Klicken für den Live-Modus
note-title = Titel der Notiz
note-title-tip = Klicken, um die Notiz umzubenennen
note-placeholder = In Markdown schreiben…
note-text = Notiz
crumb-whole-note = Auf die ganze Notiz verkleinern
crumb-bullet = Auf diesen Aufzählungspunkt verkleinern
crumb-zoom-out = Verkleinern
crumb-zoom-out-tip = Verkleinern (Esc)
grip-line = Diese Zeile verschieben
grip-lines = Diese Zeilen verschieben
grip-line-tip = Ziehen, um diese Zeile zu verschieben
grip-lines-tip = Ziehen, um diese Zeilen zu verschieben
memories-not-read = Deine Rivets lesen diese Notiz nicht: Jeder liest sein eigenes Gedächtnis, das seines Raums und das gemeinsame.
memories-too-long = Dieses Gedächtnis ist größer als { $kb } KB, deshalb fügt sein Rivet nichts mehr hinzu, bis einige Zeilen herauskommen.

## The note's right-click menus. Menu items are Title Case.

text-undo = Rückgängig
text-redo = Wiederholen
text-cut = Ausschneiden
text-copy = Kopieren
text-paste = Einfügen
text-delete = Löschen
text-select-all = Alles auswählen
text-copy-heading-link = Link zur Überschrift kopieren
text-copy-block-link = Link zum Block kopieren
bullet-zoom-in = Hineinzoomen
bullet-fold = Einklappen
bullet-unfold = Ausklappen
bullet-copy-link = Link zum Aufzählungspunkt kopieren
bullet-copy-file-link = Dateilink kopieren
bullet-move-up = Nach oben
bullet-move-down = Nach unten
bullet-indent = Einrücken
bullet-outdent = Ausrücken
bullet-signifier = Markierung
bullet-migrate = Auf heute übertragen
bullet-delete = Löschen
signifier-todo = Todo
signifier-done = Erledigt
signifier-event = Termin
signifier-note = Notiz
signifier-migrated = Übertragen
signifier-scheduled = Geplant
signifier-cancelled = Abgesagt

## The format bar over selected text: tooltips and the words shown when an icon is missing.

fmt-code = Code
fmt-list = Liste
fmt-bulleted-list = Aufzählung
fmt-numbered-list = Nummerierte Liste

## Lists under the cursor (slash commands, links): the keys line at their foot, such as
## "Up/Down choose · Enter add · Esc close". Each word follows its key.

legend-choose = wählen
legend-add = hinzufügen
legend-link = verlinken
legend-close = schließen
legend-open = öffnen
legend-create = anlegen
legend-insert = einfügen
legend-run = ausführen
legend-enter-or-tab = Enter oder Tab

## Questions.

prompt-new-note = Neue Notiz
prompt-new-folder = Neuer Ordner
prompt-create = Anlegen
prompt-title = Titel
prompt-folder-name = Ordnername
prompt-in = In „{ $folder }“
prompt-at-top = Auf der obersten Ebene des Vaults
prompt-rename = Umbenennen
prompt-new-name = Neuer Name
prompt-trash-title = „{ $name }“ in den Papierkorb verschieben?
prompt-trash-folder = Der Ordner und seine Notizen kommen in den Papierkorb.
prompt-trash-note = Du kannst sie aus dem Papierkorb zurückholen.
prompt-trash = In den Papierkorb
prompt-changed-title = Die Notiz hat sich auf der Festplatte geändert
prompt-changed-line = Ein anderes Programm hat sie geändert, während du ungespeicherte Änderungen hattest.
prompt-changed-load = Deren Fassung laden
prompt-changed-keep = Meine behalten

## Peek: the panel on the right about the open note. Card titles are shown in capitals. The
## names in its rows have a narrow column (about 12 letters) before they're cut off.

peek-display = Darstellung
peek-full-width = Volle Breite
peek-centered = Zentriert
peek-reset = Zurücksetzen
peek-reset-centered = Zurück zum Standard (zentriert)
peek-reset-full = Zurück zum Standard (volle Breite)
peek-show-properties = Eigenschaften anzeigen
peek-no-note = Öffne eine Notiz, um ihre Details zu sehen
peek-backlinks = Rückverweise  { $count }
peek-links = Links  { $count }
peek-open-note = Diese Notiz öffnen
peek-not-made = Noch nicht angelegt
peek-file = Datei
peek-name = Name
peek-folder = Ordner
peek-size = Größe
peek-words = Wörter
peek-characters = Zeichen
peek-lines = Zeilen
peek-reading-time = Lesezeit
peek-minutes = Etwa { $count } Min.
peek-location = Speicherort
peek-dates = Daten
peek-edited = Bearbeitet
peek-created = Erstellt
peek-saved = Gespeichert
peek-saving = Noch nicht (wird gespeichert…)
peek-today-at = Heute um { $time }
peek-yesterday-at = Gestern um { $time }
peek-unchanged = Seit dem Öffnen unverändert
peek-properties = Eigenschaften
peek-no-properties = Keine Eigenschaften
peek-todos = Todos
peek-due = Fällig
peek-where = Wo
peek-notes = Notizen
peek-todo-tags = Todo-Tags

## The Todos page: every super todo in the vault, as a list or a board of three columns.

todos-list = Liste
todos-board = Board
todos-to-do = Zu erledigen
todos-in-progress = In Arbeit
todos-done = Erledigt
todos-no-text = (kein Text)
todos-todo = Todo
todos-none = Noch keine Todos. Versieh ein Todo mit #{ $tag }, um es hier aufzunehmen
todos-nothing-matches = Keine Treffer
todos-nothing-here = Hier ist nichts
todos-search = Todos suchen
todos-card-described = Öffnet seine Notiz. Links und Rechts verschieben es um eine Spalte, Leertaste hakt es ab
todos-card-tip = Klicken, um seine Notiz zu öffnen · in eine andere Spalte ziehen
todos-row-described = { $note }. Leertaste hakt es ab
todos-row-described-done = Erledigt. { $note }. Leertaste hakt es ab
todos-row-tip = { $note } öffnen
todos-open-count = { $count } offen
todos-open = Offen
todos-all = Alle
todos-by-due = Nach Fälligkeit
todos-by-priority = Nach Priorität
todos-by-note = Nach Notiz
todos-any-time = Jederzeit
todos-overdue = Überfällig
todos-due-today = Heute fällig
todos-next-7-days = Nächste 7 Tage
todos-no-date = Kein Datum
todos-today = Heute
todos-later = Später
todos-no-priority = Keine Priorität
todos-low-priority = Niedrige Priorität
todos-medium-priority = Mittlere Priorität
todos-high-priority = Hohe Priorität
todos-tag = Tag { $tag }
todos-every-tag = Alle Tags anzeigen
todos-only-tag = Nur dieses Tag
todos-changed = Dieses Todo hat sich geändert; es wird neu angezeigt.
todos-progress = Fortschritt
todos-priority = Priorität
todos-tags = Tags
todos-mark-done = Als erledigt markieren
todos-mark-not-done = Als nicht erledigt markieren
todos-close = Schließen
todos-close-tip = Schließen (Esc)
todos-remove-due = Fälligkeitsdatum entfernen
todos-remove-due-tip = Kein Fälligkeitsdatum
todos-date = Datum…
todos-remove-tag = Tag { $tag } entfernen
todos-remove-tag-tip = Dieses Tag entfernen
todos-add-tag-hint = Tag hinzufügen
todos-add-tag = Tag hinzufügen
todos-make-plain = Zum einfachen Todo machen
todos-make-plain-described = Entfernt Todo-Tag, Fälligkeitsdatum und Priorität
todos-make-plain-tip = Wieder ein einfaches Todo daraus machen: entfernt Todo-Tag, Fälligkeitsdatum und Priorität
todos-edit-text = Text bearbeiten
todos-edit-text-tip = Den Cursor ans Ende der Zeile des Todos setzen
due-tomorrow = Morgen
due-yesterday = Gestern
due-next-week = Nächste Woche
due-late = { $count ->
    [one] { $count } Tag überfällig
   *[other] { $count } Tage überfällig
    }
priority-none = Keine
priority-low = Niedrig
priority-medium = Mittel
priority-high = Hoch

## Properties: a note's frontmatter, as names and values. Each value has a type.

prop-type-text = Text
prop-type-number = Zahl
prop-type-checkbox = Kontrollkästchen
prop-type-date = Datum
prop-type-list = Liste
prop-type-tags = Tags
prop-type-link = Link
prop-type-raw = Wie geschrieben

## Linking to a heading or block: the kind of each block in the list of suggestions.

target-heading = Überschrift
target-bullet = Aufzählungspunkt
target-paragraph = Absatz
target-quote = Zitat
target-code = Code
target-table = Tabelle
props-add-block = +  Eigenschaften hinzufügen
props-add-block-name = Eigenschaften hinzufügen
props-add-block-tip = Einen Frontmatter-Block für diese Notiz beginnen
props-fold = Eigenschaften einklappen
props-show = Eigenschaften anzeigen
props-add-one = +  Eigenschaft hinzufügen
props-type-is = Typ: { $kind }
props-type-tip = Typ: { $kind } (zum Ändern klicken)
props-type = Typ
props-name = Name der Eigenschaft
props-add = Hinzufügen
props-cancel = Abbrechen
props-property = Eigenschaft { $name }
props-property-described = { $kind }. Öffnet ihr Menü, um den Typ zu ändern, sie umzubenennen oder zu entfernen
props-property-tip =
    { $name } · { $kind }
    Klicken, um den Typ zu ändern, sie umzubenennen oder zu entfernen
props-nested = Verschachteltes YAML: in der Datei bearbeiten
props-nested-tip = Verschachteltes YAML, so belassen wie geschrieben. Bearbeite es im Text der Datei.
props-rename = Umbenennen…
props-remove = Entfernen
props-remove-property = Eigenschaft entfernen
props-remove-property-tip = Diese Eigenschaft entfernen
props-remove-item = { $item } entfernen
props-empty = Leer
props-value = Wert
props-add-item = Eintrag hinzufügen
props-not-a-number = Keine Zahl
props-date-format = Daten werden als YYYY-MM-DD geschrieben
props-pick-date = Datum wählen
props-pick-date-tip = Ein Datum wählen
props-open-link = Link öffnen
props-open-link-tip = Den Link öffnen
props-previous-month = Vorheriger Monat
props-next-month = Nächster Monat
picker-weekday = { $day ->
    [1] Mo
    [2] Di
    [3] Mi
    [4] Do
    [5] Fr
    [6] Sa
   *[7] So
    }

## Quick Open (Ctrl+P), Quick Actions and the template lists: a box to type in over a list.
## Actions are Title Case in English; their groups are shown beside them.

quick-open-hint = Zu einer Notiz gehen…
quick-open-none = Keine passenden Notizen
quick-template-new-hint = Neue Notiz aus einer Vorlage…
quick-template-insert-hint = Eine Vorlage einfügen…
quick-template-none = Keine passenden Vorlagen
quick-no-templates = Noch keine Vorlagen. Notizen im Ordner { $folder } sind Vorlagen.
quick-actions-hint = Befehl oder Option eingeben…
quick-actions-none = Keine passenden Befehle
qa-group-note = Notiz
qa-group-todos = Todos
qa-group-view = Ansicht
qa-group-editor = Editor
qa-group-theme = Design
qa-group-app = App
qa-group-vault = Vault
qa-group-plugin = Plugin
qa-new-note = Neue Notiz
qa-new-folder = Neuer Ordner
qa-new-from-template = Neue Notiz aus Vorlage…
qa-insert-template = Vorlage einfügen…
qa-daily-note = Tagesnotiz
qa-todos-page = Todo-Seite
qa-super-todo = Zum Super-Todo machen
qa-reading-view = Leseansicht
qa-graph = Graph
qa-graph-note = Graph dieser Notiz
qa-switch-panels = Ordner und Tags tauschen
qa-sidebar = Seitenleiste
qa-peek = Peek
qa-menu-bar = Menüleiste
qa-colored-headings = Farbige Überschriften
qa-zen = Zen-Modus
qa-zen-dim = Andere Absätze im Zen-Modus abdunkeln
qa-follow-system = Wie das System
qa-light = Hell
qa-dark = Dunkel
qa-preferences = Einstellungen
qa-keyboard = Tastenkürzel
qa-reload = Vault neu laden
qa-switch-to = Zu { $name } wechseln

## Preferences: its pages (in a sidebar, each with a line under its title) and their cards.
## Keywords are more words the sidebar's search finds a page by: translate them as search
## words, and keep app names (claude, codex) as they are.

page-editor = Editor
page-sidebar = Seitenleiste
page-vaults = Vaults
page-modules = Module
page-plugins = Plugins
page-appearance-about = Hell oder dunkel, Akzentfarbe, Symbole und Breite der Notiz
page-editor-about = Live- oder Quelltextbearbeitung, Schriften, Rechtschreibung und Anhänge
page-sidebar-about = Wie sich Ordner und Tags die Seitenleiste teilen
page-vaults-about = Deine Vaults und mit dir geteilte Vaults
page-modules-about = Super-Todos, Journal-Blöcke, Tagesnotizen und Vorlagen
page-cloud-about = Dein Burrow und was damit synchronisiert wird
page-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
page-plugins-about = Was Plugins zu Rivet Notes hinzufügen und welche an sind
page-keyboard-about = Tasten und was sie tun
page-appearance-keywords = Design dunkel hell Farben Menüleiste Überschriften theme dark light
page-editor-keywords = Markdown Schrift Abstand Eigenschaften Frontmatter speichern Zen Fokus abdunkeln Rechtschreibung Wörterbuch Sprache
page-sidebar-keywords = Ordner Tags Bereiche
page-vaults-keywords = Ordner öffnen hinzufügen geteilt
page-modules-keywords = Todo Tagesnotiz Journal Vorlagen
page-cloud-keywords = Synchronisieren Server koppeln sync
page-tools-keywords = KI Assistent Agent Werkzeuge ai claude codex
page-plugins-keywords = Plugins Erweiterungen Add-ons Bereiche Vorlagen Befehle
page-keyboard-keywords = Tastenkürzel Tasten
page-about-keywords = Version
about-line = Markdown-Notizen in einfachen Ordnern, mit Links, Tags und Todos.
prefs-icons = Symbole
prefs-icon-set = Symbolsatz
prefs-icons-rivet = Rivets eigene
prefs-icons-rivet-tip = Rivets Symbolsatz, in den Farben deines Designs
prefs-icons-desktop = Symbolthema des Desktops
prefs-note-width = Standardbreite der Notizen
prefs-full-width-tip = Der Text nutzt das ganze Fenster
prefs-centered-tip = Der Text bleibt in einer gut lesbaren Spalte in der Mitte
prefs-width-hint = Eine in Peek gewählte Breite bleibt für diese Notiz erhalten.
prefs-headings = Überschriften
prefs-colored-headings = Farbige Überschriften
prefs-colored-headings-hint = Jede Ebene bekommt eine Farbe aus deinem Design, im Live-Modus und in der Leseansicht.
prefs-window = Fenster
prefs-menu-bar = Menüleiste
prefs-status-bar = Statusleiste
prefs-breadcrumbs = Pfadleiste über dem Titel der Notiz
prefs-editing-mode = Bearbeitungsmodus
prefs-source = Quelltext
prefs-source-tip = Markdown, wie geschrieben, mit Farben
prefs-live-tip = Formatiert, außer der Zeile, die du bearbeitest
prefs-live-hint = Live: Du schreibst weiter Markdown, aber jede Zeile wird formatiert, sobald du sie verlässt.
prefs-attachments = Anhänge
prefs-attachments-folder = Ordner für Anhänge
prefs-attachments-hint = Auf eine Notiz gezogene Dateien werden hierher kopiert und an der Cursorposition verlinkt; Bilder erscheinen in der Notiz.
prefs-fonts = Schriften
prefs-font-interface = Oberfläche
prefs-font-editor = Editor
prefs-font-mono = Festbreite
prefs-font-desktop = Wie der Desktop ({ $name })
prefs-font-system = System ({ $name })
prefs-font-same = Wie die Oberfläche
prefs-line-spacing = Zeilenabstand
prefs-compact = Kompakt
prefs-comfortable = Angenehm
prefs-roomy = Großzügig
prefs-editor-size = Editorgröße
prefs-small = Klein
prefs-medium = Mittel
prefs-large = Groß
prefs-larger = Größer
prefs-font-sample = Notizen werden in dieser Schrift geschrieben.
prefs-font-sample-code = let code = "in dieser";
prefs-mono-hint = Festbreite gilt für Codeblöcke, `Inline-Code` und anderen eingebetteten Text.
prefs-show-properties = Eigenschaften (das Frontmatter) über dem Text anzeigen
prefs-autosave = Notizen werden eine Sekunde, nachdem du aufhörst zu tippen, gespeichert.
prefs-spelling = Rechtschreibung
prefs-spell-check = Falsch geschriebene Wörter unterstreichen
prefs-spell-none = Installiere ein Hunspell-Wörterbuch für deine Sprache, um die Rechtschreibung zu prüfen.
prefs-spell-language = Sprache
prefs-spell-system = Wie das System
prefs-spell-system-named = Wie das System: { $name }
prefs-spell-no-system = Für die Sprache des Systems gibt es kein Wörterbuch. Wähl eins, um die Rechtschreibung zu prüfen.
prefs-spell-hint = Rechtsklick auf ein unterstrichenes Wort zeigt Vorschläge.
prefs-zen = Zen-Modus
prefs-zen-dim = Alles außer dem Absatz, an dem du schreibst, abdunkeln
prefs-zen-hint = Der Zen-Modus zeigt nur die Notiz. Esc verlässt ihn.
prefs-zen-hint-keys = Der Zen-Modus ({ $keys }) zeigt nur die Notiz. Esc oder { $keys } verlässt ihn.
prefs-panels = Bereiche
prefs-tabs-tip = Ordner und Tags teilen sich die Seitenleiste
prefs-tabs-tip-keys = Ordner und Tags teilen sich die Seitenleiste ({ $keys } wechselt)
prefs-stacked-tip = Tags unter den Ordnern
prefs-super-todos = Super-Todos
prefs-super-todos-hint = Ein Todo mit Todo-Tag bekommt Fälligkeitsdatum, Priorität und Tags und erscheint auf der Todo-Seite.
prefs-journal = Journal-Blöcke
prefs-journal-hint = Aufzählungspunkte, die du einklappen, verschieben, auswählen und vergrößern kannst. Deine Listen bleiben so oder so einfaches Markdown.
prefs-daily = Tagesnotizen
prefs-daily-hint = Eine Notiz für jeden Tag, nach dem Datum benannt. Ctrl+D (oder die Schaltfläche +) öffnet die heutige und legt sie bei Bedarf an.
prefs-daily-folder = Ordner für Tagesnotizen
prefs-choose = Auswählen…
prefs-daily-today = Heutige Notiz: { $path }
prefs-daily-today-fresh = Heutige Notiz: { $path } (der Ordner wird bei Bedarf angelegt)
prefs-daily-template = Vorlage
prefs-none = Keine
prefs-templates = Vorlagen
prefs-templates-hint = Notizen in diesem Ordner sind Vorlagen. Sie tauchen nicht in Suche, Tags und auf der Todo-Seite auf.
prefs-templates-folder = Ordner für Vorlagen
prefs-templates-none = Noch keine Vorlagen. Leg eine Notiz in diesem Ordner an, um eine zu erstellen.
prefs-templates-count = { $count ->
    [one] { $count } Vorlage. Ctrl+Alt+N legt daraus eine Notiz an.
   *[other] { $count } Vorlagen. Ctrl+Alt+N legt aus einer davon eine Notiz an.
    }
prefs-your-vaults = Deine Vaults
prefs-none-yet = Noch keine.
prefs-forget = Vergessen
prefs-forget-tip = Von dieser Liste nehmen (der Ordner bleibt, wie er ist)
prefs-vault-open = Offen
prefs-vault-switch = Wechseln
prefs-add-memories = Rivet memories hinzufügen
prefs-add-memories-tip = Wo Riveting aufbewahrt, was sich jeder Rivet und jeder Raum merkt
prefs-shared = Mit mir geteilt
prefs-shared-read = Geteilt von { $name }, zum Lesen
prefs-shared-change = Geteilt von { $name }, zum Lesen und Ändern
prefs-add-shared = Zu Notes hinzufügen
prefs-add-shared-tip = Behält eine Kopie auf diesem Computer, mit dem Server synchronisiert

## Burrow Bubble: syncing vaults with a server the person hosts. "Your Burrow" is their server.

cloud-why = Kopple diesen Computer mit deinem Burrow, damit deine Vaults auf jedem Gerät gleich sind.
cloud-settings = Hält Aussehen, Schriften und Editor-Einstellungen von Notes auf jedem gekoppelten Computer gleich.
cloud-sync-vaults = Vaults synchronisieren
cloud-sync-vaults-on = Hält jeden hier eingeschalteten Vault auf jedem gekoppelten Gerät gleich.
cloud-sync-vaults-off = Solange das aus ist, wird kein Vault synchronisiert. Jeder Vault behält seinen eigenen Schalter für später.
cloud-not-paired-again = Dieser Computer ist nicht mehr mit einem Burrow-Bubble-Server gekoppelt. Kopple ihn erneut.
cloud-stopped = { $name } wird nicht mehr synchronisiert. Die Notizen bleiben hier und auf dem Server.
sync-this-vault = dieser Vault
sync-not-paired = Dieser Computer ist nicht mehr mit einem Burrow-Bubble-Server gekoppelt. Kopple ihn in den Einstellungen.
sync-memories-refused = Das Gedächtnis deiner Rivets zieht mit deinen Rivets zu Burrow Bubble: Nutze „Move My Rivets“ in Riveting.
sync-on = { $name } wird jetzt mit Burrow Bubble synchronisiert.
sync-on-again = { $name } wird wieder mit Burrow Bubble synchronisiert.
sync-bad-folder = Dieser Ordner kann auf dem Server kein Vault sein.
sync-folder-failed = Für { $name } konnte kein Ordner angelegt werden: { $error }
sync-keep-failed = Das Synchronisierte konnte nicht behalten werden: { $error }
sync-read-failed = { $path } konnte nicht gelesen werden: { $error }
sync-trash-failed = { $path } konnte nicht in den Papierkorb verschoben werden: { $error }
sync-shared-added = { $name } ist jetzt in Notes, geteilt von { $by }.
sync-other-server = Dieser Vault wird mit einem anderen Server synchronisiert. Schalte seine Synchronisierung aus und wieder ein, um diesen zu nutzen.
sync-off = Die Synchronisierung ist für diesen Vault aus.
sync-share-ended = { $name } ist nicht mehr mit dir geteilt. Die Notizen bleiben auf diesem Computer.
sync-server-answered = Der Server hat mit { $status } geantwortet.
sync-up-to-date = Auf dem neuesten Stand.
sync-sent = { $count ->
    [one] { $count } Änderung gesendet.
   *[other] { $count } Änderungen gesendet.
    }
sync-got = { $count ->
    [one] { $count } Änderung empfangen.
   *[other] { $count } Änderungen empfangen.
    }
sync-sent-got = { $sent } Änderungen gesendet und { $got } empfangen.
sync-merged = { $count ->
    [one] Änderungen von einem anderen Gerät in { $count } Notiz übernommen.
   *[other] Änderungen von einem anderen Gerät in { $count } Notizen übernommen.
    }
sync-kept-both = { $count ->
    [one] Beide Fassungen von { $count } Notiz behalten, die auch auf einem anderen Gerät geändert wurde. Wähl über das Wolkensymbol, was bleibt.
   *[other] Beide Fassungen von { $count } Notizen behalten, die auch auf anderen Geräten geändert wurden. Wähl über das Wolkensymbol, was bleibt.
    }
sync-synced-vaults = { $count ->
    [one] { $count } Vault synchronisiert.
   *[other] { $count } Vaults synchronisiert.
    }
sync-ago = Synchronisiert { $ago }.
sync-just-now = Gerade eben synchronisiert.
share-ended = { $name } teilt diesen Vault nicht mehr mit dir. Die Notizen bleiben auf diesem Computer.
share-read-only = Geteilt von { $name }, zum Lesen. Eine Notiz, die du hier änderst, bleibt auf diesem Computer.
share-by = Geteilt von { $name }.

## Rivet Shell's Notes plugin: an item on the desktop's panel with a menu, and entries in the
## launcher. Plugins and Notes in "Plugins, Notes" are the shell's Settings page and its card.

shell-no-vault = Kein Vault gewählt
shell-choose-vault = Vault wählen…
shell-choose-vault-sub = Öffnet die Einstellungen; zu finden unter Plugins, Notes
shell-todos-count = Todos · { $count }
shell-no-todos = Keine offenen Todos
shell-more = { $count } weitere in Notes…
shell-latest = Neueste Notizen
shell-open = { $name } öffnen
shell-in = In { $name }
shell-tooltip-due = { $count ->
    [one] { $name } · { $count } Todo fällig
   *[other] { $name } · { $count } Todos fällig
    }
shell-due-today = { $count ->
    [one] { $count } Todo ist heute fällig
   *[other] { $count } Todos sind heute fällig
    }
shell-new-failed = Die Notiz konnte nicht angelegt werden
shell-just-now = gerade eben
shell-minutes-ago = vor { $count } Min.
shell-hours-ago = vor { $count } Std.
shell-yesterday = gestern
shell-days-ago = { $count ->
    [one] vor { $count } Tag
   *[other] vor { $count } Tagen
    }

## Resolving a note changed on two devices: both versions were kept, the second as a
## "conflict copy". The person keeps one, both, or parts of each.

resolve-this-computer = Dieser Computer
resolve-another-device = Ein anderes Gerät
resolve-whose-mine = die Fassung dieses Computers
resolve-whose-other = die Fassung des anderen Geräts
resolve-whose-device = die Fassung von { $device }
resolve-set-aside = Die Fassung von { $device } vom { $day } wurde beiseitegelegt.
resolve-same = Beide Fassungen waren gleich, deshalb kam die Kopie in den Papierkorb.
resolve-note-has-all = Die Notiz enthielt schon alles aus der Kopie, deshalb kam die Kopie in den Papierkorb.
resolve-copy-has-all = Die Kopie enthielt alles aus der Notiz und mehr, deshalb ist sie jetzt die Notiz.
resolve-note-gone = Die Notiz war weg, deshalb ist ihre Kopie jetzt die Notiz.
resolve-all-done = { $count ->
    [one] { $count } Konflikt gelöst, bei dem nichts verloren ging.
   *[other] { $count } Konflikte gelöst, bei denen nichts verloren ging.
    }
resolve-all-left = { $count ->
    [one] { $count } braucht deine Entscheidung.
   *[other] { $count } brauchen deine Entscheidung.
    }
resolve-undone = Beide Fassungen wiederhergestellt.
resolve-kept-both = Beide behalten. Die andere Fassung ist jetzt eine eigene Notiz.
resolve-kept-both-named = Beide behalten. Die andere Fassung ist jetzt die Notiz { $name }.
resolve-kept = { $whose } behalten. Die andere liegt im Papierkorb.
resolve-kept-parts = Die gewählten Teile behalten. Beide früheren Fassungen liegen im Papierkorb.
resolve-banner-copy = Das ist { $whose }, behalten, als die Notiz auf zwei Geräten geändert wurde.
resolve-banner-note = Diese Notiz wurde auf zwei Geräten geändert, und beide Fassungen wurden behalten.
resolve-resolve = Lösen
resolve-not-now = Nicht jetzt
resolve-title = Zwei Fassungen von { $name }
resolve-line = Behalte eine Fassung, beide oder hake die Teile an, die du aus jeder behalten willst.
resolve-keep-this = Diese behalten
resolve-keep-whose = { $whose } behalten
resolve-not-in-version = Nicht in dieser Fassung
resolve-all-chosen = Für jeden abweichenden Teil ist etwas gewählt.
resolve-parts-differ = { $count ->
    [one] { $count } Teil weicht ab. Hake die Seite an, die bleiben soll, oder beide.
   *[other] { $count } Teile weichen ab. Hake bei jedem die Seite an, die bleiben soll, oder beide.
    }
resolve-parts-left = Bei { $left } von { $count } abweichenden Teilen fehlt noch eine Wahl.
resolve-keep-parts = Gewählte Teile behalten
resolve-keep-parts-tip = Hake zuerst bei jedem abweichenden Teil eine Seite an.
resolve-keep-both = Beide behalten
resolve-keep-both-tip = Behält { $whose } als eigene Notiz.

## Journal blocks, links and the reading view.

journal-links-updated = { $count ->
    [one] { $count } Link auf diese Überschrift aktualisiert.
   *[other] { $count } Links auf diese Überschrift aktualisiert.
    }
journal-links-undone = Die Überschrift und ihre Links wiederhergestellt.
msg-block-gone = Dieser Block ist nicht mehr in der Notiz.
msg-heading-gone = Diese Überschrift ist nicht mehr in der Notiz.
msg-today-already = Das ist schon die heutige Notiz.
msg-today-open-failed = Die heutige Notiz konnte nicht geöffnet werden.
msg-today-add-failed = Es konnte nicht zur heutigen Notiz hinzugefügt werden.
msg-migrated = Auf die heutige Notiz übertragen.
bullet-links = { $count ->
    [one] { $count } Link
   *[other] { $count } Links
    }
link-block-gone = Dieser Block ist nicht mehr in { $note }.
link-heading-gone = Diese Überschrift ist nicht mehr in { $note }.
drop-to-top = Ablegen, um es auf der obersten Ebene des Vaults hinzuzufügen
drop-to-folder = Ablegen, um es zu „{ $folder }“ hinzuzufügen
drop-add-failed = { $path } konnte nicht hinzugefügt werden: { $error }
pasted-name = Eingefügt { $stamp }
pasted-failed = Das eingefügte Bild konnte nicht gespeichert werden: { $error }
read-open-link = { $name } öffnen
read-tag-tip = Notizen mit diesem Tag anzeigen
read-picture = Bild: { $name }
read-copy-code = Den Code kopieren
read-code-copied = Code kopiert
read-back = ‹ Zurück
read-back-tip = Zurück (Rücktaste)
read-empty = Diese Notiz ist leer.
read-no-note = In diesem Vault gibt es keine Notiz „{ $name }“.
read-link-refused = Notes öffnet diese Art von Link nicht.
read-link-ask-title = Diesen Link in einer anderen App öffnen?
read-link-ask-open = Öffnen
read-link-ask-always = { $kind }:-Links immer öffnen
read-file-refused = Notes öffnet { $name } nicht. Die Datei liegt außerhalb dieses Vaults, oder das Öffnen könnte sie ausführen.
spell-looking = Vorschläge werden gesucht…
spell-none = Keine Vorschläge
spell-add = Zum Wörterbuch hinzufügen
spell-ignore = Ignorieren
zen-leave = Zen-Modus verlassen
zen-leave-tip = F12 oder Esc
template-read-failed = Die Vorlage konnte nicht gelesen werden. Vielleicht wurde sie verschoben oder gelöscht.
template-new-failed = Die Notiz konnte nicht angelegt werden. Prüfe, ob du in diesen Ordner schreiben darfst. ({ $error })

## Share Note: a link anyone can read the note at, made by Burrow Bubble.

share-title = Notiz teilen
share-asking = Burrow Bubble wird gefragt…
share-not-paired = Dieser Computer ist nicht mehr mit Burrow Bubble gekoppelt. Kopple ihn in den Einstellungen.
share-by-link = Per Link teilen
share-by-link-line = Jeder mit dem Link kann sie lesen
share-here-only = Nur dieser Computer kann die Adresse dieses Servers öffnen
share-copy-link = Link kopieren
share-copied = Kopiert
share-expires = Link läuft ab
share-never = Nie
share-in-days = { $count ->
    [one] In { $count } Tag
   *[other] In { $count } Tagen
    }
share-expires-on = Am { $date }, { $time }
share-new-link = Neuer Link
share-new-link-tip = Der alte Link funktioniert dann nicht mehr
share-done = Fertig

## The graph: notes as dots, links as lines between them.

graph-image = Graph der Notizen und ihrer Links
graph-vault = Vault
graph-this-note = Diese Notiz
graph-one-link = 1 Link
graph-two-links = 2 Links
graph-close = Graph schließen (Esc)
graph-filters = Was der Graph zeigt
graph-tags = Tags als Knoten
graph-orphans = Notizen ohne Links
graph-templates = Vorlagen
graph-daily = Tagesnotizen
graph-folder-colors = Nach Ordner färben
graph-find = Eine Notiz finden
graph-none = Mit diesen Filtern gibt es keine Notizen zu zeigen
graph-open-page = Auf der Graph-Seite öffnen
graph-no-links = Noch keine Links

## The / menu: typing / in a note offers blocks to add, each with a short line under it.

slash-h1 = Überschrift 1
slash-h1-hint = Große Abschnittsüberschrift
slash-h2 = Überschrift 2
slash-h2-hint = Mittlere Überschrift
slash-h3 = Überschrift 3
slash-h3-hint = Kleine Überschrift
slash-bullet = Aufzählung
slash-bullet-hint = Eine einfache Liste
slash-numbered = Nummerierte Liste
slash-numbered-hint = Eine Liste mit Nummern
slash-journal = Journal-Block
slash-journal-hint = Aufzählungspunkte, die sich einklappen, verschieben und verlinken lassen
slash-todo = Todo
slash-todo-hint = Ein Kästchen zum Abhaken
slash-super-todo = Super-Todo
slash-super-todo-hint = Ein Todo mit Fälligkeitsdatum und Priorität
slash-quote = Zitat
slash-quote-hint = Eine Passage absetzen
slash-code = Codeblock
slash-code-hint = Code, eingefärbt nach seiner Sprache
slash-divider = Trennlinie
slash-divider-hint = Eine Linie quer über die Seite
slash-link = Link zu einer Notiz
slash-link-hint = Eine andere Notiz verlinken
slash-date = Heutiges Datum
slash-date-hint = Das heutige Datum einfügen
slash-paragraph = Absatz
slash-paragraph-hint = Mehr Text unter diesem Aufzählungspunkt
slash-table = Tabelle
slash-table-hint = Zeilen und Spalten
cli-settings-failed = { $program }: Die Einstellungen konnten nicht gespeichert werden: { $error }

## AI Tools in Preferences: what AI assistants can do in Rivet Notes. Each tool's name, then a
## line about it. A vault is a folder of notes.

tool-list_vaults = Die Vaults auflisten
tool-list_vaults-about = Die Vaults, die Rivet Notes kennt, die neuesten zuerst, jeweils mit Ordner und Zahl der Notizen.
tool-search = Notizen suchen
tool-search-about = Notizen in einem Vault nach Wörtern in Titel, Pfad oder Text finden, nach Tag oder nach beidem.
tool-open_note = Eine Notiz lesen
tool-open_note-about = Das Markdown einer Notiz, wie geschrieben, samt Frontmatter, mit Titel, Tags und Todos (jeweils mit Zeilennummer).
tool-write_note = Eine Notiz schreiben
tool-write_note-about = Eine Notiz anlegen oder den ganzen Text einer Notiz durch dieses Markdown ersetzen.
tool-tick_todo = Ein Todo abhaken oder freigeben
tool-tick_todo-about = Ein Todo in einer Notiz als erledigt oder als nicht erledigt markieren.

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page. Title Case.

action-new_note = Neue Notiz…
action-new_from_template = Neue Notiz aus Vorlage…
action-daily_note = Tagesnotiz
action-new_folder = Neuen Ordner anlegen…
action-rename = Notiz umbenennen…
action-trash = Notiz in den Papierkorb verschieben…
action-super_todo = Zum Super-Todo machen
action-insert_template = Vorlage einfügen…
action-copy_block_link = Link zum Block kopieren
action-bold = Fett
action-italic = Kursiv
action-strikethrough = Durchgestrichen
action-inline_code = Inline-Code
action-link = Link
action-heading_1 = Überschrift 1
action-heading_2 = Überschrift 2
action-heading_3 = Überschrift 3
action-plain_text = Normaler Text
action-bulleted_list = Aufzählung
action-numbered_list = Nummerierte Liste
action-todo_list = Todo-Liste
action-tick_todo = Todo abhaken
action-quote = Zitat
action-code_block = Codeblock
action-journal_block = Journal-Block
action-reading_view = Leseansicht
action-graph = Graph
action-switch_panels = Ordner und Tags tauschen
action-peek = Peek
action-reload = Vault neu laden

## The Keyboard page: group headings, and keys that can't be changed.

group-note = Notiz
group-format = Format
group-journal-blocks = Journal-Blöcke
group-reading-view = Leseansicht
key-back-forward = Zurück / vor
keys-mouse-side-buttons = Seitentasten der Maus
key-close-the-reading-view = Leseansicht schließen
key-back = Zurück
key-scroll = Scrollen
key-scroll-a-page = Seitenweise scrollen
key-top-bottom = Anfang / Ende
key-indent-outdent-a-bullet = Aufzählungspunkt ein- / ausrücken
key-move-a-bullet-up-down = Aufzählungspunkt nach oben / unten
key-fold-unfold-a-bullet = Aufzählungspunkt ein- / ausklappen
key-select-a-bullet = Aufzählungspunkt auswählen
keys-click-its-dot = Auf seinen Punkt klicken
key-select-the-bullet-above-below = Punkt darüber / darunter auswählen
key-open-the-selected-bullet-s-menu = Menü des gewählten Punkts öffnen
keys-shift-f10-or-menu = Shift+F10 oder Menü
key-let-go-of-the-selected-bullet = Gewählten Punkt loslassen
key-zoom-into-a-bullet = In einen Aufzählungspunkt zoomen
keys-ctrl-click-its-dot = Ctrl+Klick auf seinen Punkt
key-zoom-into-out-of-a-bullet = In einen Punkt hinein / heraus zoomen
key-zoom-out-one-level = Eine Ebene herauszoomen
key-zoom-all-the-way-out = Ganz herauszoomen
keys-ctrl-esc-or-shift-esc = Ctrl+Esc (oder Shift+Esc)
slash-blocks = Blöcke
read-picture-shown = [Bild: { $name }]
resolve-keep-part = Diesen Teil von { $who } behalten

## Putting a conflict copy away, when a file can't be changed. $name is a note's file name.

conflict-put-back-failed = { $name } konnte nicht zurückgelegt werden: { $error }
conflict-trash-failed = { $name } konnte nicht in den Papierkorb verschoben werden: { $error }
conflict-save-failed = { $name } konnte nicht gespeichert werden: { $error }
conflict-read-failed = { $name } konnte nicht gelesen werden: { $error }
conflict-rename-failed = { $name } konnte nicht umbenannt werden: { $error }
resolve-same-lines = { $count ->
    [one] { $count } weitere gleiche Zeile
   *[other] { $count } weitere gleiche Zeilen
    }
journal-copied-bullet-link = Link zu diesem Aufzählungspunkt kopiert.
journal-copied-heading-link = Link zu dieser Überschrift kopiert.
journal-copied-block-link = Link zu diesem Block kopiert.
