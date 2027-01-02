# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Command line

help =
    Rivet Terminal: ein Terminal mit Tabs und geteilten Bereichen, in den Farben deines Desktops

    Aufruf:
      rivet-terminal                    Ein Fenster mit deiner Shell öffnen
      rivet-terminal -d, --directory DIR
                                        In DIR starten
      rivet-terminal -e PROGRAM [ARGS...]
                                        PROGRAM statt der Shell ausführen (alles nach -e)
      rivet-terminal --separate         Ein Fenster öffnen, das sich nicht dem laufenden Rivet Terminal
                                        anschließt (seine Tabs und Bereiche lassen sich nicht zu den anderen verschieben)
      rivet-terminal mcp                Seine Werkzeuge für KI-Assistenten über Standardein- und -ausgabe anbieten
      rivet-terminal --install-desktop-entry
                                        Rivet Terminal zum App-Starter hinzufügen (für diesen Benutzer)
      rivet-terminal -h, --help         Diese Hilfe
      rivet-terminal -V, --version      Die Version

    Im Fenster: Ctrl+Shift+T neuer Tab, Ctrl+Shift+Enter neuer Bereich, Ctrl+Shift+P alle Befehle.
cli-added = { $path } hinzugefügt
cli-unknown = unbekannte Option { $option } (siehe --help)
error-find-program = dieses Programm wurde nicht gefunden: { $error }
error-settings = die Einstellungen konnten nicht gespeichert werden: { $error }
error-write = { $path } konnte nicht geschrieben werden: { $error }
error-window = das Fenster konnte nicht geöffnet werden: { $error }

## Tabs and panes

term-fallback = Terminal
pane-name = Terminal, Bereich { $number } von { $total }
program-ended = Das Programm wurde beendet
a-program = ein Programm
move-pane = Bereich verschieben
move-pane-tip = Auf einen anderen Bereich ziehen, um beide zu tauschen, oder aus dem Fenster, um ihn zu verschieben
select-first = Markiere zuerst etwas Text
layout-flash = Anordnung: { $name }
new-tab-tip = Neuer Tab (Ctrl+Shift+T)
layout-tip = Anordnung: { $name } (Ctrl+Shift+L für die nächste)
new-pane-tip = Neuer Bereich neben diesem (Ctrl+Shift+Enter)
drop-to-paste = Loslassen, um den Pfad einzufügen
sync-failed = Die Einstellungen wurden nicht synchronisiert.
sync-fix = Einstellungen…

## Menus

menu-menu = Menü
menu-file = Datei
menu-edit = Bearbeiten
menu-view = Ansicht
menu-help = Hilfe
menu-layout = Anordnung
menu-find = Suchen …
menu-usual-size = Normale Größe
menu-hide-menu-bar = Menüleiste ausblenden
menu-show-menu-bar = Menüleiste einblenden
menu-about = Über Rivet Terminal
menu-detach-pane = Bereich abtrennen
menu-move-pane-to = Bereich verschieben nach
menu-detach-tab = Tab abtrennen
menu-move-tab-to = Tab verschieben nach

## Find bar

find-hint = Im Verlauf suchen
find-none = Nichts
find-older-tip = Älter (Enter)
find-newer-tip = Neuer (Shift+Enter)
find-close-tip = Schließen (Esc)

## Questions before closing

close-pane-title = Diesen Bereich schließen, während { $what } läuft?
close-pane-line = Es wird beendet.
close-tab-title = Diesen Tab schließen, während { $what } läuft?
close-tab-line = Alles, was in seinen Bereichen läuft, wird beendet.
close-window-title = Dieses Fenster schließen, während { $what } läuft?
close-window-line = Alles, was darin läuft, wird beendet.
quit-title = Beenden, während { $what } läuft?
quit-line = Alles, was im Fenster läuft, wird beendet.
quit-line-all = Alles, was in allen Fenstern läuft, wird beendet.

## All Commands and the theme chooser

quick-group-go = Gehe zu
quick-group-layout = Anordnung
quick-group-theme = Design
quick-group-app = App
quick-move-pane-to = Bereich verschieben nach { $name }
quick-move-pane-forward = Bereich nach vorn verschieben
quick-move-pane-back = Bereich nach hinten verschieben
quick-copy-on-select = Beim Markieren kopieren
quick-color-theme = Farbschema …
quick-follow-system = Wie das System
quick-light = Hell
quick-dark = Dunkel
quick-hint = Befehl ausführen …
quick-empty = Keine passenden Befehle
quick-legend = Auf/Ab wählen   ·   Enter ausführen   ·   Esc schließen
themes-hint = Farbschema für das Terminal wählen …
themes-empty = Keine passenden Farbschemata
themes-legend = Auf/Ab Vorschau   ·   Enter wählen   ·   Esc aktuelles behalten
theme-follow-app = Farben der App verwenden

## Keyboard page

group-tabs-and-panes = Tabs und Bereiche
group-text = Text
action-next_layout = Nächste Anordnung
action-zoom_pane = Bereich vergrößern
action-copy = Kopieren
action-paste = Einfügen
action-find = Im Verlauf suchen
action-clear_scrollback = Verlauf leeren
action-scroll_line_up = Eine Zeile nach oben
action-scroll_line_down = Eine Zeile nach unten
action-scroll_page_up = Eine Seite nach oben
action-scroll_page_down = Eine Seite nach unten
action-scroll_top = Ganz nach oben
action-scroll_bottom = Ganz nach unten
action-zoom_in = Größerer Text
action-zoom_out = Kleinerer Text
action-zoom_reset = Normale Textgröße
action-quick_actions = Alle Befehle
action-color_theme = Farbschema …
key-open-a-link = Link öffnen
keys-ctrl-click = Ctrl+Klick
key-select-a-word-a-line = Ein Wort / eine Zeile markieren
keys-double-triple-click = Doppel- / Dreifachklick

## Preferences

prefs-terminal = Terminal
prefs-behavior = Verhalten
prefs-appearance-about = Hell oder dunkel, Akzentfarbe, Textgröße und Menüleiste
prefs-terminal-about = Farben, Schrift und Cursor des Terminals
prefs-behavior-about = Was in einem neuen Tab läuft, der Verlauf und das Schließen
prefs-cloud-about = Dein Burrow und was damit synchronisiert wird
prefs-keyboard-about = Klicke auf eine Zeile, um ihre Tasten zu ändern
section-window = Fenster
menu-bar = Menüleiste
menu-bar-hint = Ist sie ausgeblendet, wandern die Menüs in den Menüknopf. Ctrl+Shift+M blendet sie ein oder aus.
section-colors = Farben
color-theme = Farbschema
follow-app-colors = Farben der App verwenden
themes-dark = DUNKEL
themes-light = HELL
bold-bright = Fetter Text in den hellen Farben
section-text = Text
font = Schriftart
font-system = System ({ $name })
size = Größe
padding = Abstand ringsum
cursor = Cursor
cursor-block = Block
cursor-beam = Strich
cursor-underline = Unterstrich
section-starting = Start
run = Ausführen
login-shell-hint = Deine Login-Shell
run-hint = Leer startet deine Login-Shell. Neue Tabs und Bereiche beginnen im aktuellen Ordner.
section-scrollback = Verlauf
lines-kept = Behaltene Zeilen
lines-hint = Für Tabs und Bereiche, die ab jetzt geöffnet werden.
section-selecting = Markieren und Signalton
copy-on-select = Text kopieren, sobald er markiert ist
flash-bell = Bereich beim Signalton aufblinken lassen
section-closing = Schließen
confirm-close = Vor dem Schließen fragen, wenn ein Programm läuft
confirm-close-hint = Nur wenn neben der Shell etwas läuft (ein Editor, ein Build, ssh …).
cloud-why = Verbinde diesen Computer mit deinem Burrow, damit die Einstellungen von Terminal auf jedem Computer gleich bleiben.
cloud-settings = Hält Aussehen, Schriften und Tasten von Terminal auf allen verbundenen Computern gleich.
keys-plain-ctrl = Ctrl und ein Buchstabe gehen an die Programme im Terminal, darum nutzen die eigenen Tasten von Terminal Ctrl+Shift.
about-line = Ein Terminal mit Tabs und geteilten Bereichen, im Look der Rivetsoft-Apps.
about-emulation = Terminal-Emulation von alacritty_terminal (Apache-2.0).

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
tool-list_sessions = Offene Terminals auflisten
tool-list_sessions-about = Die in Rivet Terminal geöffneten Terminals ansehen, jeweils mit Nummer, Fenster, Tab, Ordner und was darin läuft.
tool-read_output = Ausgabe eines Terminals lesen
tool-read_output-about = Die letzten Zeilen eines Terminals lesen, auch was aus dem Bild gescrollt ist.
tool-run_command = Befehl in einem neuen Tab ausführen
tool-run_command-about = Einen neuen Tab in Rivet Terminal öffnen und dort einen Befehl in der Shell der Person ausführen, wo sie ihn sehen kann.
