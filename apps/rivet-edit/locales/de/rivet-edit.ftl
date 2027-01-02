# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-edit --help, and what it prints. Keep the commands, their options
## and FOLDER, FILE as they are.

help-title = Rivet Edit: ein Code-Editor mit Dateibaum, Schnellöffnen und Syntaxfarben
help-usage = Aufruf:
help-open =
    Öffnet das Fenster: FOLDER als Arbeitsbereich, FILEs in Tabs
    (ohne Angabe der zuletzt geöffnete Ordner)
help-new-window = Ein leeres Fenster (nicht der letzte Ordner)
help-desktop-entry = Fügt Rivet Edit dem App-Starter hinzu (für diesen Benutzer)
help-shell-plugin = Läuft als Edit-Plugin von Rivet Shell (die Shell startet das)
help-mcp =
    Stellt Textdateien KI-Assistenten als Werkzeuge bereit, über
    Standardein- und -ausgabe (MCP), ohne Fenster
help-help = Diese Hilfe
help-version = Die Version
help-keys = Im Fenster: Ctrl+P springt zu einer Datei, Shift+Ctrl+P führt einen Befehl aus, Ctrl+O öffnet einen Ordner.
cli-added = { $path } hinzugefügt
cli-window-failed = rivet-edit: Das Fenster konnte nicht geöffnet werden: { $error }
desktop-dev-launcher = ein Starter-Eintrag
error-no-program = Dieses Programm wurde nicht gefunden: { $error }
error-settings = die Einstellungen konnten nicht gespeichert werden: { $error }
error-write = { $path } konnte nicht geschrieben werden: { $error }

## Keyboard actions: their names in the menus, the command list and the Keyboard page.
## Buttons and menu items are Title Case in English; … means the action asks for more first.

action-new_file = Neue Datei
action-open_folder = Ordner öffnen …
action-open_in_new_window = In neuem Fenster öffnen …
action-open_file = Datei öffnen …
action-save_as = Speichern unter …
action-search_folder = Im Ordner suchen
action-add_next_match = Nächsten Treffer hinzufügen
action-every_match = Alle Treffer auswählen
action-cursor_above = Cursor darüber hinzufügen
action-cursor_below = Cursor darunter hinzufügen
action-move_lines_up = Zeilen nach oben verschieben
action-move_lines_down = Zeilen nach unten verschieben
action-copy_lines_up = Zeilen nach oben kopieren
action-copy_lines_down = Zeilen nach unten kopieren
action-delete_lines = Zeilen löschen
action-select_line = Zeile auswählen
action-expand_selection = Auswahl erweitern
action-shrink_selection = Auswahl verkleinern
action-comment = Auskommentieren
action-indent = Einrücken
action-outdent = Ausrücken
action-line_below = Neue Zeile darunter
action-line_above = Neue Zeile darüber
action-suggestions = Vorschläge
action-go_to_definition = Zur Definition
action-find_references = Verweise suchen
action-rename_symbol = Symbol umbenennen …
action-format_document = Dokument formatieren
action-quick_fix = Schnellkorrektur …
action-word_wrap = Zeilenumbruch
action-line_numbers = Zeilennummern
action-status_bar = Statusleiste
action-zoom_in = Code größer
action-zoom_out = Code kleiner
action-zoom_reset = Normale Codegröße
action-fold = Einklappen
action-unfold = Ausklappen
action-fold_all = Alles einklappen
action-unfold_all = Alles ausklappen
action-quick_open = Zu Datei springen …
action-go_to_line = Zu Zeile springen …
action-tab_1 = Zu Tab 1
action-tab_2 = Zu Tab 2
action-tab_3 = Zu Tab 3
action-tab_4 = Zu Tab 4
action-tab_5 = Zu Tab 5
action-tab_6 = Zu Tab 6
action-tab_7 = Zu Tab 7
action-tab_8 = Zu Tab 8
action-tab_9 = Zu Tab 9
action-show_git = Git anzeigen
action-commit = Committen
action-stage_file = Diese Datei stagen
action-unstage_file = Diese Datei unstagen
action-next_change = Nächste Änderung
action-previous_change = Vorherige Änderung
action-show_change = Änderung anzeigen
action-switch_branch = Branch wechseln …
action-fetch = Fetch
action-pull = Pull
action-push = Push
action-publish_branch = Branch veröffentlichen
action-about = Über Rivet Edit
action-toggle_terminal = Terminal
action-new_terminal = Neues Terminal
action-close_terminal = Terminal schließen
action-terminal_copy = Kopieren
action-terminal_paste = Einfügen

## The Keyboard page's groups, and the rows on it that can't change.

group-find = Suchen
group-cursors-and-lines = Cursor und Zeilen
group-code = Code
group-git = Git
group-terminal = Terminal
group-vim-keys-when-on = Vim-Tasten (wenn an)
key-another-cursor = Weiterer Cursor
keys-alt-click = Alt+Klick
key-back-to-one-cursor = Zurück zu einem Cursor
key-delete-to-the-line-s-start-end = Bis Zeilenanfang / -ende löschen
key-go-to-the-definition-of-the-word-you-click = Zur Definition des angeklickten Worts
keys-ctrl-click = Ctrl+Klick
key-commit-in-the-message = Committen, in der Nachricht
key-insert-append-new-line = Einfügen / anhängen / neue Zeile
key-back-to-normal = Zurück zu Normal
keys-esc-or-ctrl = Esc  oder  Ctrl+[
key-move = Bewegen
key-to-a-character = Zu einem Zeichen
key-delete-change-copy = Löschen / ändern / kopieren
keys-d-c-y-a-motion-or-dd-cc-yy = d c y + eine Bewegung, oder dd cc yy
key-inside-around = Innerhalb / um
key-put-undo-redo = Einfügen / rückgängig / wiederholen
key-half-a-page-down-up = Halbe Seite nach unten / oben
key-repeat-the-last-change = Letzte Änderung wiederholen
key-select = Auswählen
key-fold-unfold-toggle = Einklappen, ausklappen, umschalten
key-fold-all-unfold-all = Alles einklappen, alles ausklappen
key-search = Suchen
key-definition-references-what-it-is = Definition, Verweise, was es ist
key-save-close-a-line = Speichern, schließen, eine Zeile
key-replace = Ersetzen

## The menus. Buttons and menu items are Title Case in English.

menu-file = Datei
menu-open-recent = Zuletzt geöffnet
menu-nothing-yet = Noch nichts
menu-edit = Bearbeiten
menu-view = Ansicht
menu-go = Gehe zu
menu-git = Git
menu-help = Hilfe

## The window: toolbar, sidebar, tabs and the status bar.

drop-to-open = Zum Öffnen loslassen
toolbar-menu = Menü
toolbar-sidebar = Seitenleiste
goto-file-in = Zu einer Datei in { $workspace } springen …
goto-file = Zu einer Datei springen …
side-files = Dateien
side-search = Suchen
side-git = Git
side-git-changed = Git, { $count } geändert
side-listing = Dateien werden aufgelistet …
side-files-cut = Die ersten { $count } Dateien werden angezeigt
side-space-below = Platz unter den Dateien
side-file-tip = Klicken für Vorschau · Doppelklick oder Ctrl+Klick hält sie offen
tab-not-saved = Noch nicht gespeichert
tab-preview = Eine Vorschau: Doppelklick hält sie offen
editor-name = Editor
git-changed-lines = Geänderte Zeilen
status-branch = Git-Branch { $branch }
status-branch-tip = Aktueller Git-Branch. Zum Wechseln klicken.
status-problems-tip = Fahre über eine Wellenlinie, um das Problem zu lesen
status-lang-detected = Aus der Datei erkannt. Zum Ändern klicken.
status-lang-set = Von dir festgelegt. Zum Ändern klicken.
status-indent-tip = Einrückung dieser Datei. Zum Ändern klicken.
status-line-col = Z. { $line }, Sp. { $col }
status-cursors = { $count } Cursor
status-cursors-tip = Esc kehrt zu einem Cursor zurück

## The start page, when no file is open.

start-go-to-file = Zu einer Datei springen
start-open-folder = Einen Ordner öffnen
start-open-another-folder = Einen anderen Ordner öffnen
start-open-file = Eine Datei öffnen
start-new-file = Neue Datei
start-run-command = Einen Befehl ausführen
start-preferences = Einstellungen
start-workspace = { $count ->
    [one] { $workspace } · { $count } Datei
   *[other] { $workspace } · { $count } Dateien
}
start-line = Ein schlanker Code-Editor

## Questions before something happens.

ask-save-title = Änderungen an { $name } speichern?
ask-save-line = Deine Änderungen gehen verloren, wenn du sie nicht speicherst.
ask-save = Speichern
ask-dont-save = Nicht speichern
ask-cancel = Abbrechen
ask-quit-title = Mit ungespeicherten Änderungen beenden?
ask-save-all = Alle speichern
ask-quit-anyway = Trotzdem beenden
ask-close-terminal-title = Dieses Terminal schließen, während { $what } läuft?
ask-close-terminal-line = Es wird beendet.
ask-quit-running-title = Beenden, während { $what } läuft?
ask-quit-running-line = Alles, was im Terminal läuft, wird beendet.
ask-replace-title = { $files ->
    [one] { $matches ->
        [one] { $matches } Treffer in { $files } Datei ersetzen?
       *[other] { $matches } Treffer in { $files } Datei ersetzen?
    }
   *[other] { $matches } Treffer in { $files } Dateien ersetzen?
}
ask-replace = Ersetzen
ask-replace-line = Offene Dateien ändern sich in ihren Tabs; die anderen werden jetzt gespeichert.
ask-new-file = Neue Datei
ask-create = Erstellen
ask-new-file-line = In { $folder }. Ein Pfad wie src/new.rs legt auch seine Ordner an.
ask-new-folder = Neuer Ordner
ask-new-folder-line = In { $folder }. Gib a/b ein, um beide anzulegen.
ask-folder-name = Ordnername
ask-rename = Umbenennen
ask-rename-line = Ein neuer Name für { $path }. Tabs, die ihn geöffnet haben, funktionieren weiter.
ask-new-name = Neuer Name
ask-rename-symbol-title = { $name } umbenennen
ask-rename-symbol-line = Jede Verwendung, die der Sprachserver findet, ändert sich, nachdem du sie gesehen hast.
ask-edits = { $files ->
    [one] { $changes ->
        [one] { $changes } Änderung in { $files } Datei.
       *[other] { $changes } Änderungen in { $files } Datei.
    }
   *[other] { $changes } Änderungen in { $files } Dateien.
}
ask-edits-opening = { $count ->
    [one] { $count } davon öffnet sich ungespeichert in einem neuen Tab.
   *[other] { $count } davon öffnen sich ungespeichert in neuen Tabs.
}
ask-discard-one-title = Änderungen an { $name } verwerfen?
ask-discard-one-line = Sie kehrt zu ihrer gestagten Fassung zurück. Das lässt sich nicht rückgängig machen.
ask-discard-changes = Änderungen verwerfen
ask-delete-untracked-title = { $name } löschen?
ask-delete-untracked-line = Git verfolgt sie noch nicht, deshalb lässt sie sich nicht wiederherstellen.
ask-delete-file = Datei löschen
ask-discard-many-title = Änderungen an { $count } Dateien verwerfen?
ask-discard-many-line = Sie kehren zu ihren gestagten Fassungen zurück. Das lässt sich nicht rückgängig machen.
ask-discard-mixed-line = { $untracked ->
    [one] { $tracked } kehren zu ihren gestagten Fassungen zurück und { $untracked } neue Datei wird gelöscht.
   *[other] { $tracked } kehren zu ihren gestagten Fassungen zurück und { $untracked } neue Dateien werden gelöscht.
}
ask-discard-all = Alle verwerfen
ask-trash-title = { $name } in den Papierkorb verschieben?
ask-trash-folder-line = Den Ordner mit allem darin. Du kannst ihn aus dem Papierkorb wiederherstellen.
ask-trash-file-line = Du kannst sie aus dem Papierkorb wiederherstellen. Ihr Tab schließt sich, außer er hat ungespeicherte Änderungen.
ask-trash = In den Papierkorb
msg-make-failed = { $path } konnte nicht angelegt werden: { $error }

## Messages at the bottom of the window, and the file chooser's titles.

untitled = Unbenannt
sync-sample = die Einstellungen dieser App
chooser-open-file = Datei öffnen
chooser-open-folder = Ordner öffnen
chooser-open-folder-new-window = Ordner in neuem Fenster öffnen
chooser-save-as = Speichern unter
msg-no-folder = Es gibt keinen Ordner { $path }
msg-open-failed = { $path } konnte nicht geöffnet werden: { $error }
msg-saved = { $name } gespeichert
msg-save-failed = { $path } konnte nicht gespeichert werden: { $error }
msg-window-failed = Ein Fenster konnte nicht geöffnet werden: { $error }
msg-changed-on-disk = { $name } wurde auf der Festplatte geändert. Speichern hier überschreibt diese Änderung.

## The language server: the program that knows a language (rust-analyzer, pyright…) and gives
## suggestions, errors, renames and fixes. $lang is a language's name, $server a program's.

lsp-rename-needs-server = Zum Umbenennen braucht diese Datei einen Sprachserver
lsp-cant-rename = Der Sprachserver für { $lang } kann nicht umbenennen
lsp-cursor-on-name = Setz den Cursor zuerst auf einen Namen
lsp-format-needs-server = Zum Formatieren braucht diese Datei einen Sprachserver oder ein Formatierer-Plugin
plugin-format-no-text = Der Formatierer hat keinen Text zurückgegeben
plugin-format-file-changed = Die Datei hat sich beim Formatieren geändert. Versuch es noch einmal.
plugin-format-already = Schon formatiert
plugin-format-done = Formatiert
plugin-format-saved-without = Ohne Formatieren gespeichert. { $reason }
lsp-cant-format = Der Sprachserver für { $lang } kann nicht formatieren
lsp-fix-needs-server = Für Schnellkorrekturen braucht diese Datei einen Sprachserver
lsp-no-fixes = Der Sprachserver für { $lang } hat keine Schnellkorrekturen
lsp-fix-no-changes = { $fix } hat nichts zu ändern
lsp-failed = Der Sprachserver konnte das nicht
lsp-failed-said = Der Sprachserver konnte das nicht: { $said }
lsp-nothing-to-rename = Nichts umzubenennen für { $name }
ask-rename-symbol-confirm = { $old } in { $new } umbenennen?
lsp-changed-formatting = Die Datei hat sich beim Formatieren geändert. Versuch es noch einmal.
lsp-already-formatted = Schon formatiert
lsp-formatted = Formatiert
lsp-no-fixes-here = Hier gibt es keine Schnellkorrekturen
lsp-changed-meantime = Die Datei hat sich inzwischen geändert. Versuch es noch einmal.
lsp-changed-files = { $count } Dateien geändert. Speichere sie, um die Änderungen zu behalten.
lsp-ready = { $server } liefert die Vorschläge und Fehler
lsp-starting = { $server } startet
lsp-none = Kein Sprachserver
lsp-failed-why = { $why }. Die Vorschläge kommen aus den Wörtern der Datei.
lsp-install = Für Vorschläge und Fehler in { $lang } installiere { $server }. Bis dahin kommen die Vorschläge aus den Wörtern der Datei.
sig-count = { $at } von { $count }
diag-errors = { $count ->
    [one] { $count } Fehler
   *[other] { $count } Fehler
}
diag-warnings = { $count ->
    [one] { $count } Warnung
   *[other] { $count } Warnungen
}

## The code's right-click menu, and going to definitions and uses.

context-show-what = Zeigen, was es ist
context-cut = Ausschneiden
context-copy = Kopieren
context-paste = Einfügen
context-select-all = Alles auswählen
context-search-folder-for = Ordner nach „{ $words }“ durchsuchen
context-search-folder = Ordner durchsuchen
msg-nothing-to-paste = Nichts zum Einfügen
nav-definitions = Definitionen von { $name }
nav-no-definition = Keine Definition für { $name } gefunden
nav-uses = Verwendungen von { $name }
nav-nothing-found = Nichts gefunden für { $name }
nav-looking = Suche nach { $name } …
nav-looking-uses = Suche nach Verwendungen von { $name } …
nav-no-server-searching = Kein Sprachserver: Der Ordner wird nach { $name } durchsucht
nav-nowhere-back = Es gibt nichts, wohin du zurückkannst
nav-nowhere-forward = Es gibt nichts, wohin du vorwärts kannst
nav-looking-folder = Suche im Ordner nach { $name } …
nav-no-server = Kein Sprachserver zum Fragen
nav-nothing-here = Hier gibt es nichts zu zeigen
fold-fold = Einklappen
fold-unfold = Ausklappen

## Find in the file (Ctrl+F) and Search in the folder (the sidebar's Search tab).

find-hint = Suchen
find-replace = Ersetzen
find-previous = Vorheriger (Shift+Enter)
find-previous-keys = Vorheriger (Shift+Enter, { $keys })
find-next = Nächster (Enter)
find-next-keys = Nächster (Enter, { $keys })
find-match-case = Groß-/Kleinschreibung beachten
find-whole-words = Ganze Wörter
find-regex = Regulärer Ausdruck
find-not-valid = Ungültig
find-no-results = Keine Ergebnisse
find-at = { $at } von { $count }
find-found = { $count } gefunden
find-close = Schließen (Esc)
find-replace-one-tip = Diesen ersetzen und zum nächsten gehen (Enter)
find-replace-all = Alle ersetzen
find-replaced = { $count } ersetzt
search-replace-in-files = In Dateien ersetzen
search-hint = Suchen
search-in-folder = In { $folder }/
search-every-folder = Alle Ordner durchsuchen
search-every-folder-tip = Alle Ordner durchsuchen
search-searching = Suche läuft …
search-type = Tippe, um jede Datei im Ordner zu durchsuchen
search-open-folder = Öffne einen Ordner, um ihn zu durchsuchen
search-summary = { $more ->
    [1] { $files ->
        [one] { $count }+ Ergebnisse in { $files } Datei
       *[other] { $count }+ Ergebnisse in { $files } Dateien
    }
   *[0] { $count ->
        [one] { $count } Ergebnis in { $files } Datei
       *[other] { $files ->
            [one] { $count } Ergebnisse in { $files } Datei
           *[other] { $count } Ergebnisse in { $files } Dateien
        }
    }
}
search-hit = Zeile { $line }: { $text }
search-replaced-failed = { $count } ersetzt; { $files } konnten nicht geändert werden

## The file tree's right-click menu.

tree-open = Öffnen
tree-new-file = Neue Datei …
tree-new-folder = Neuer Ordner …
tree-rename = Umbenennen …
tree-trash = In den Papierkorb …
tree-copy-path = Pfad kopieren
tree-copy-relative-path = Relativen Pfad kopieren
tree-search-here = In diesem Ordner suchen
tree-open-in-files = Im Dateimanager öffnen
tree-show-in-files = Im Dateimanager zeigen
tree-terminal = Terminal hier öffnen
terminal-hide = Terminal ausblenden
terminal-a-program = ein Programm
tree-new-window = In neuem Fenster öffnen
tree-collapse-all = Alle Ordner einklappen
tree-reload = Dateien neu laden
tree-would-copy = Würde { $path } kopieren
tree-would-open = Würde { $path } öffnen
tree-would-open-workspace = Würde den Arbeitsbereich öffnen
tree-files-failed = Der Dateimanager konnte nicht geöffnet werden: { $error }
tree-copied = { $text } kopiert
tree-no-slash = Ein Name darf kein / enthalten
tree-taken = Dort gibt es schon ein { $name }
tree-renamed = Umbenannt in { $name }
tree-rename-failed = Umbenennen nicht möglich: { $error }
tree-trashed = { $name } in den Papierkorb verschoben
tree-trashed-kept = { $name } in den Papierkorb verschoben. Tabs mit ungespeicherten Änderungen bleiben offen.
tree-trash-failed = Konnte nicht in den Papierkorb verschoben werden: { $error }

## Vim keys, when they're on. Normal, Insert and the keys (i, v, V, :, d, w…) are Vim's own:
## keep the keys as they are.

vim-tip = Vim-Tasten: Esc für Normal, i für Insert, v oder V zum Auswählen, : für Befehle
vim-cmd-hint = Enter führt aus · Esc bricht ab
vim-search-hint = Enter sucht · Esc bricht ab
vim-wait-count = eine Anzahl: jetzt eine Bewegung oder ein Befehl
vim-wait-delete = löschen: eine Bewegung (w, $, j …), iw, i( … oder d für die Zeile
vim-wait-change = ändern: eine Bewegung, iw, i" … oder c für die Zeile
vim-wait-copy = kopieren: eine Bewegung, iw, i( … oder y für die Zeile
vim-wait-indent = einrücken: eine Bewegung oder > für die Zeile
vim-wait-outdent = ausrücken: eine Bewegung oder < für die Zeile
vim-wait-inside = innerhalb: w, ", ', (, {"{"}, [, <
vim-wait-around = um: w, ", ', (, {"{"}, [, <
vim-wait-g = g: g für den Anfang, J zum Verbinden ohne Leerzeichen
vim-wait-find = zum nächsten Zeichen, das du tippst
vim-wait-replace = durch das Zeichen ersetzen, das du tippst
vim-wait-z = z: z holt die Zeile ins Bild
vim-wait-find-to = bis zum Zeichen, das du tippst
vim-wait-cancel = Esc bricht ab

## Git, in the status bar while it works, then what it did. $name is a file's name.

git-doing-init = Repository wird angelegt …
git-doing-stage = Wird gestagt …
git-doing-unstage = Wird ungestagt …
git-doing-discard = Änderungen werden verworfen …
git-doing-commit = Wird committet …
git-doing-undo-commit = Letzter Commit wird rückgängig gemacht …
git-doing-switch = Branch wird gewechselt …
git-doing-fetch = Fetch läuft …
git-doing-pull = Pull läuft …
git-doing-push = Push läuft …
git-doing-sync = Wird synchronisiert …
git-did-init = Git-Repository angelegt
git-did-stage = { $name } gestagt
git-did-stage-files = { $count } Dateien gestagt
git-did-unstage = { $name } ungestagt
git-did-unstage-files = { $count } Dateien ungestagt
git-did-stage-all = Alle Änderungen gestagt
git-did-unstage-all = Alles ungestagt
git-did-discard = Änderungen an { $name } verworfen
git-did-discard-files = Änderungen an { $count } Dateien verworfen
git-did-amend = Letzten Commit ergänzt: { $message }
git-did-commit = Committet: { $message }
git-did-undo-commit = Letzter Commit rückgängig gemacht. Seine Änderungen sind gestagt.
git-did-switch = Auf { $branch }
git-did-create-branch = Branch { $branch } angelegt und dorthin gewechselt
git-did-fetch = Fetch erledigt
git-did-pull = Pull erledigt
git-did-push = Push erledigt
git-did-sync = Synchronisiert

## The Git panel in the sidebar.

git-list-conflicts = MERGE-ÄNDERUNGEN
git-list-staged = GESTAGTE ÄNDERUNGEN
git-list-changes = ÄNDERUNGEN
git-looking = Suche nach einem Repository …
git-no-repo = Dieser Ordner ist noch kein Git-Repository.
git-init = Repository anlegen
git-init-tip = Führt git init in diesem Ordner aus
git-reading = Status wird gelesen …
git-branch-tip = Auf { $branch }, folgt { $upstream }. Klicken, um den Branch zu wechseln.
git-branch-tip-local = Auf { $branch }, noch nicht auf ein Remote gepusht. Klicken, um den Branch zu wechseln.
git-working = In Arbeit …
git-publish-tip = Veröffentlichen: diesen Branch auf das Remote pushen
git-sync-tip = Synchronisieren: { $behind ->
        [0] Pull
       *[other] Pull { $behind }
    }, dann { $ahead ->
        [0] Push
       *[other] Push { $ahead }
    }
git-more = Weitere Git-Befehle
git-fetch = Fetch
git-pull = Pull
git-push = Push
git-publish = Branch veröffentlichen
git-switch-branch = Branch wechseln …
git-stage-all-changes = Alle Änderungen stagen
git-unstage-all = Alles unstagen
git-discard-all-changes = Alle Änderungen verwerfen …
git-amend = Letzten Commit ergänzen
git-undo-commit = Letzten Commit rückgängig machen
git-message-amend = Nachricht (leer lassen, um die letzte zu behalten)
git-message = Nachricht (Ctrl+Enter committet auf { $branch })
git-commit = Committen
git-commit-all = Alles committen
git-resolve-first = Löse zuerst die Merge-Konflikte
git-commit-all-tip = Nichts ist gestagt, also wird jede Änderung gestagt und dann committet
git-commit-tip = Committet, was gestagt ist (Ctrl+Enter in der Nachricht)
git-no-changes = Keine Änderungen.
git-unstage-all-tip = Alles unstagen
git-stage-all-tip = Alle Änderungen stagen
git-discard-all-tip = Alle Änderungen verwerfen …
git-resolve-all-tip = Alle als gelöst markieren (stagt sie)
git-renamed-from = { $change } (von { $from })
git-unstage = Unstagen
git-stage = Stagen
git-resolve-tip = Als gelöst markieren (stagt sie)
git-delete-untracked-tip = Diese nicht verfolgte Datei löschen …
git-discard-tip = Änderungen verwerfen …
git-open-file = Datei öffnen
git-delete-file = Datei löschen …
git-discard-changes = Änderungen verwerfen …
git-and-more = und { $count } weitere
git-is-deleted = { $path } ist gelöscht
git-nothing-to-commit = Es gibt nichts zu committen
git-write-message = Schreib zuerst eine Nachricht für den Commit
git-not-repo = Dieser Ordner ist kein Git-Repository
git-not-in-repo = Diese Datei liegt nicht im Git-Repository des Ordners
git-staged-saved = Die gespeicherte Datei wurde gestagt. Ungespeicherte Änderungen sind nicht dabei.
git-no-changes-file = Keine Änderungen in dieser Datei
git-next-change = Nächste Änderung
git-previous-change = Vorherige Änderung

## The change peek: one change in the gutter, opened to compare it with the staged lines.

git-hunk-added = { $count ->
        [one] { $count } neue Zeile
       *[other] { $count } neue Zeilen
    }
git-hunk-deleted = { $count ->
        [one] { $count } Zeile gelöscht
       *[other] { $count } Zeilen gelöscht
    }
git-hunk-changed = { $count ->
        [one] { $count } Zeile geändert
       *[other] { $count } Zeilen geändert
    }
git-hunk-at = Änderung { $at } von { $count }
git-hunk-since-staged = { $what }, seit dem Stagen
git-revert = Zurücksetzen
git-revert-tip = Stellt die gestagten Zeilen wieder her. Ctrl+Z macht das rückgängig.
git-stage-hunk-tip = Stagt nur diese Änderung
git-did-stage-hunk = Änderung gestagt

## Preferences. The pages' names beside Appearance, AI Tools, Keyboard and About, which come
## from rivet-look.

page-editor = Editor
page-window = Fenster
page-appearance-about = Hell oder dunkel, die Akzentfarbe, Textgröße und Symbole
page-editor-about = Wie Code aussieht und wie Tippen und Einrücken funktionieren
page-window-about = Was das Fenster zeigt, und deine letzten Ordner
page-cloud-about = Dein Burrow und was damit synchronisiert wird
page-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
page-plugins = Plugins
page-plugins-about = Was Plugins zu Rivet Edit hinzufügen und welche an sind
page-keyboard-about = Tasten und was sie tun
about-line = Ein schlanker Code-Editor für Ordner und Dateien.
prefs-icons = Symbole
prefs-icon-theme = Symbolthema
prefs-icons-rivet = Rivets eigene
prefs-icons-desktop = Symbolthema des Desktops
prefs-file-icons = Dateien und Ordner
prefs-file-icons-typed = Nach Typ, in Farbe
prefs-file-icons-theme = Aus dem Symbolthema
prefs-file-icons-hint = Nach Typ gibt jeder Dateiart ihr eigenes farbiges Symbol, getönt in Richtung deiner Akzentfarbe.
prefs-color-theme = Farbschema
prefs-code-colors = Codefarben
prefs-code-colors-follow = Den Farben der App folgen
prefs-code-colors-hint = Ändert nur den Code, nicht die Tabs oder die Seitenleiste.
prefs-text = Text
prefs-font = Schrift
prefs-font-system = System ({ $font })
prefs-size = Größe
prefs-line-height = Zeilenhöhe
prefs-line-height-tip = 1,00× ist der eigene Abstand der Schrift; 1,50× fügt eine halbe Zeile hinzu
prefs-formatting = Formatierung
prefs-format-on-save = Beim Speichern formatieren
prefs-format-on-save-hint = Nutzt ein Formatierer-Plugin für die Sprache der Datei, von der Seite Plugins.
prefs-indentation = Einrückung
prefs-detect-indent = Der Einrückung jeder Datei folgen
prefs-detect-indent-hint = Passt Tabs oder Leerzeichen und ihre Breite an jede geöffnete Datei an.
prefs-indent-with = Sonst einrücken mit
prefs-spaces = Leerzeichen
prefs-tabs = Tabs
prefs-tab-size = Tabbreite
prefs-suggestions = Vorschläge und Fehler
prefs-autocomplete = Beim Tippen vorschlagen
prefs-autocomplete-hint = Enter oder Tab fügt einen Vorschlag ein; Esc schließt die Liste.
prefs-autocomplete-hint-keys = Drück { $keys } jederzeit für Vorschläge. Enter oder Tab fügt einen ein; Esc schließt die Liste.
prefs-lsp = Sprachserver verwenden
prefs-lsp-hint = Unterstreicht Fehler und macht klügere Vorschläge mit dem installierten Server jeder Sprache.
prefs-keys = Tasten
prefs-vim = Vim-Tasten
prefs-vim-hint = Die Modi Normal, Insert und Visual; die Seite Tastatur listet jede Taste.
prefs-layout = Layout
prefs-wrap = Lange Zeilen umbrechen
prefs-line-numbers = Zeilennummern
prefs-show = Anzeigen
prefs-menubar = Menüleiste
prefs-menubar-hint = Wenn aus, wandern die Menüs in die Menütaste oben links.
prefs-menubar-hint-keys = Wenn aus, wandern die Menüs in die Menütaste oben links. { $keys } schaltet sie ein oder aus.
prefs-sidebar = Seitenleiste (Dateien, Suche und Git)
prefs-sidebar-hint = { $keys } zeigt oder versteckt sie.
prefs-statusbar = Statusleiste
prefs-recent = Letzte Ordner und Dateien
prefs-recent-none = Noch keine.
prefs-recent-count = { $count } auf der Startseite angezeigt.
prefs-recent-clear = Liste leeren
cloud-why = Kopple diesen Computer mit deinem Burrow, damit die Einstellungen von Edit auf jedem Computer gleich sind.
cloud-settings = Hält Aussehen, Schriften und Tasten von Edit auf jedem gekoppelten Computer gleich.

## The quick panel (Ctrl+Shift+P): each command's group, then its name.

quick-group-file = Datei
quick-new-file-in-the-workspace = Neue Datei im Arbeitsbereich …
quick-new-window = Neues Fenster
quick-open-folder-by-path = Ordner per Pfad öffnen …
quick-open-file-by-path = Datei per Pfad öffnen …
quick-close-tab = Tab schließen
quick-group-go = Gehe zu
quick-show-what-it-is-hover = Zeigen, was es ist (Hover)
quick-back = Zurück
quick-forward = Vorwärts
quick-group-edit = Bearbeiten
quick-group-view = Ansicht
quick-menu-bar = Menüleiste
quick-group-theme = Thema
quick-follow-system = System folgen
quick-light = Hell
quick-dark = Dunkel
quick-group-editor = Editor
quick-color-theme = Farbschema …
quick-change-language = Sprache ändern …
quick-vim-keys = Vim-Tasten
quick-format-on-save = Beim Speichern formatieren
quick-indentation = Einrückung …
quick-convert-indentation-to-spaces = Einrückung in Leerzeichen umwandeln
quick-convert-indentation-to-tabs = Einrückung in Tabs umwandeln
quick-group-app = App
quick-group-workspace = Arbeitsbereich
quick-group-plugin = Plugin
quick-group-git = Git
quick-sync-pull-then-push = Synchronisieren (Pull, dann Push)
quick-group-recent = Zuletzt
quick-group-language = Sprache
quick-group-tab-key = Tab-Taste
quick-group-width = Breite
quick-group-remote = Remote
quick-group-branch = Branch
quick-group-new = Neu
quick-open-recent = { $path } öffnen
quick-indent-now-tabs = Einrückung jetzt mit Tabs
quick-indent-now-spaces = Einrückung jetzt mit Leerzeichen
quick-indent-matches = Die Einrückung passt schon
quick-git-busy = Git arbeitet noch. Versuch es gleich noch einmal.
quick-open-folder-first = Öffne zuerst einen Ordner
quick-open-folder-first-keys = Öffne zuerst einen Ordner ({ $keys })
quick-listing = Die Dateien des Ordners werden aufgelistet …
quick-files-none = Keine passenden Dateien
quick-files-hint = Zu einer Datei springen …
quick-commands-hint = Tippe einen Befehl oder eine Option …
quick-commands-none = Keine passenden Befehle
quick-follow-app-colors = Den Farben der App folgen
quick-themes-hint = Ein Farbschema für den Editor wählen …
quick-themes-none = Keine passenden Schemas
quick-fixes-hint = Schnellkorrekturen und Refactorings
quick-nothing-matches = Nichts passt
quick-lang-auto = Automatisch erkennen ({ $language })
quick-lang-plain = Reiner Text
quick-lang-hint = Diese Datei anzeigen als …
quick-lang-none = Keine passenden Sprachen
quick-indent-spaces = Mit Leerzeichen einrücken
quick-indent-tabs = Mit Tabs einrücken
quick-tab-size = Tabbreite: { $width }
quick-spaces = Leerzeichen: { $width }
quick-detect-tabs = Aus der Datei erkennen (Tabs)
quick-detect-spaces = Aus der Datei erkennen ({ $width } Leerzeichen)
quick-detect-none = Aus der Datei erkennen (noch nicht eingerückt)
quick-indent-hint = Einrückung für diese Datei …
quick-create-branch = Branch „{ $branch }“ hier anlegen
quick-branches-reading = Branches werden gelesen …
quick-branches-none = Keine passenden Branches. Tippe einen Namen, um einen anzulegen.
quick-branches-hint = Zu einem Branch wechseln oder den Namen eines neuen tippen …
quick-line = Zeile { $line }
quick-line-hint = Eine Zeilennummer, 1 bis { $lines } …
quick-line-none = Tippe eine Zahl
quick-as-workspace = Als Arbeitsbereich
quick-as-workspace-new-window = Als Arbeitsbereich eines neuen Fensters
quick-browse-file = Eine Datei zum Öffnen … (tippe einen Pfad)
quick-browse-folder = Ein Ordner zum Öffnen … (tippe einen Pfad)
quick-browse-folder-new-window = Ein Ordner zum Öffnen in einem neuen Fenster … (tippe einen Pfad)
quick-browse-none = Hier passt nichts

## The quick panel's key legend, as in "Up/Down choose · Enter open · Esc close". Each word
## follows its key and says what the key does; keep them short and lowercase.

legend-choose = wählen
legend-open = öffnen
legend-close = schließen
legend-run = ausführen
legend-preview = Vorschau
legend-choose-one = wählen
legend-keep-current = das aktuelle behalten
legend-apply = anwenden
legend-go-there = hinspringen
legend-switch = wechseln
legend-go = springen
legend-fill-in = ergänzen
legend-open-or-go-in = öffnen oder hinein

## How long ago a branch last changed, in the branch list.

ago-now = gerade eben
ago-minutes = { $count ->
        [one] vor { $count } Minute
       *[other] vor { $count } Minuten
    }
ago-hours = { $count ->
        [one] vor { $count } Stunde
       *[other] vor { $count } Stunden
    }
ago-days = { $count ->
        [one] vor { $count } Tag
       *[other] vor { $count } Tagen
    }
ago-months = { $count ->
        [one] vor { $count } Monat
       *[other] vor { $count } Monaten
    }
ago-years = { $count ->
        [one] vor { $count } Jahr
       *[other] vor { $count } Jahren
    }

## A quick fix's kind, under its title. These follow the language server's own kinds.

fix-kind-quickfix = Schnellkorrektur
fix-kind-extract = Extrahieren
fix-kind-inline = Inline
fix-kind-refactor = Refactoring
fix-kind-organize-imports = Imports ordnen
fix-kind-source = Quelltext

## AI Tools in Preferences: what AI assistants can do in Rivet Edit. Each tool's name, then a
## line about it.

tool-open_file = Eine Datei öffnen
tool-open_file-about = Der Text einer Textdatei, wie er auf der Festplatte steht, jedes Leerzeichen erhalten, damit ein Teil davon an edit_apply_edit gehen kann.
tool-apply_edit = Eine Änderung anwenden
tool-apply_edit-about = Ersetzt genauen Text in einer Datei und speichert sie.
tool-save = Eine Datei speichern
tool-save-about = Schreibt eine Datei vollständig mit diesem Text und legt ihre Ordner an.

## The start page's two column headings, written in capitals like the sidebar's.

start-heading = START
start-recent-heading = ZULETZT

## Odds and ends: Find's broken pattern, the language names that are words, the shell plugin.

find-bad-pattern = kein gültiger Ausdruck
lang-config = Konfiguration
lang-plain = Reiner Text
lang-text = Text
shell-no-recent-yet = Noch keine letzten Ordner: Öffne einen in Rivet Edit
shell-no-recent = Keine letzten Ordner
shell-recent = { $count ->
        [one] { $count } letzter Ordner
       *[other] { $count } letzte Ordner
    }

## Why a file can't be opened, after "Couldn't open NAME:". Lowercase, as they continue a line.

open-too-big-to-read = sie ist größer als 20 MB
open-not-text = sie ist keine Textdatei
open-not-utf8 = sie ist kein UTF-8-Text
open-too-big = sie ist größer als 8 MB, mehr als Rivet Edit bisher öffnen kann
open-too-long = sie hat über 200.000 Zeilen, mehr als Rivet Edit bisher öffnen kann
trash-other-disk = sie liegt auf einem anderen Laufwerk als der Papierkorb

## Vim keys: messages on the command line, as Vim says them.

vim-not-found = Muster nicht gefunden: { $pattern }
vim-not-found-bare = Muster nicht gefunden
vim-no-search = Keine vorherige Suche
vim-substitutions = { $count ->
        [one] { $count } Ersetzung
       *[other] { $count } Ersetzungen
    }
vim-not-command = Kein Editor-Befehl: { $command }
vim-bad-pattern = Ungültiges Muster: { $pattern }

## A language server that couldn't help. $server is its program's name, as in rust-analyzer.

lsp-not-installed = { $server } ist nicht installiert
lsp-start-failed = { $server } konnte nicht starten: { $error }
lsp-stopped = { $server } wurde beendet
lsp-couldnt-start = { $server } konnte nicht starten
lsp-refused = { $server } hat den Start verweigert
