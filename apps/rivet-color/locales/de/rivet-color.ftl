# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-color --help, and what it prints. Keep the commands, their options and COLOR as they are; the descriptions are lined up after them by the program.

help-title = Rivet Color: Farben vom Bildschirm aufnehmen und in Paletten sammeln
help-usage = Aufruf:
help-desktop-entry = Rivet Color zum App-Starter hinzufügen (für diesen Benutzer)
help-help = Diese Hilfe
help-version = Die Version
cli-added = { $path } hinzugefügt
help-open = Das Fenster mit der zuletzt aufgenommenen Farbe öffnen
help-open-color = Das Fenster mit einer Farbe öffnen (#d53f8c, rgb(213, 63, 140) …)
help-pick =
    Eine Farbe ohne Fenster vom Bildschirm aufnehmen: kopieren,
    im Verlauf behalten und ausgeben
help-convert = Eine Farbe in einem anderen Format ausgeben
help-shell-plugin = Das Color-Plugin von Rivet Shell (die Shell startet es)
help-notes =
    Kopien werden so geschrieben, wie im Fenster gewählt (Kopieren als), außer --format sagt etwas anderes.
    Zum Aufnehmen dient unter niri dessen eigene Farbauswahl, sonst hyprpicker, wo es installiert ist,
    grim und slurp auf anderen Compositors, die Programme den Bildschirm lesen lassen, und die
    Farbauswahl des Desktops unter GNOME und KDE.

## Errors on the command line, after "rivet-color: ". Clauses in lower case. $error is the system's reason.

error-no-program = dieses Programm wurde nicht gefunden: { $error }
error-write = { $path } konnte nicht geschrieben werden: { $error }
error-unknown-option = unbekannte Option { $option } (siehe --help)
error-window = das Fenster konnte nicht geöffnet werden: { $error }
error-settings = die Einstellungen konnten nicht gespeichert werden: { $error }
error-format = --format nimmt hex, rgb, hsl oder oklch
error-not-color = { $text } ist keine Farbe (versuche #d53f8c, rgb(213, 63, 140) oder hsl(329, 64%, 54%))
error-unknown-option-or-color = unbekannte Option oder Farbe { $option } (siehe --help)
error-copy = konnte nicht kopiert werden (installiere wl-clipboard)

## Notices after picking with no window (rivet-color pick, often on a key), and in the panel. $code is the color in the format chosen, such as "#d53f8c".

notice-copied = { $code } kopiert
notice-picked = { $code } aufgenommen
notice-install-clipboard = Installiere wl-clipboard, um sie auch zu kopieren.
notice-cant-pick = Farbe konnte nicht aufgenommen werden

## Why a color couldn't be picked. Sentences; keep the program names.

pick-cant-run = { $program } konnte nicht ausgeführt werden: { $error }.
pick-cant-read = Der Bildschirm konnte dort nicht gelesen werden.
pick-needs-tools = Zum Aufnehmen braucht dieser Desktop hyprpicker oder grim und slurp. Installiere eins davon, um Farben vom Bildschirm aufzunehmen.
pick-unsupported = Dieser Desktop kann keine Farbe vom Bildschirm aufnehmen.

## The menus. Menu items are Title Case in English; use your language's convention.

menu-edit = Bearbeiten
menu-view = Ansicht
menu-help = Hilfe
menu-button = Menü
menu-color = Farbe
menu-add-to-palette = Zur Palette hinzufügen
menu-remove-from-history = Aus dem Verlauf entfernen
menu-remove-from-palette = Aus der Palette entfernen

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-pick = Vom Bildschirm aufnehmen
action-copy = Kopieren
action-new_palette = Neue Palette
action-rename_palette = Palette umbenennen …
action-delete_palette = Palette löschen …
action-clear_history = Verlauf leeren …
action-about = Über Rivet Color
group-color = Farbe
group-help = Hilfe

## Keyboard page: keys that can't be changed.

key-show-a-color-code-pasted-in = Einen eingefügten Farbcode zeigen
key-move-a-slider = Einen Schieberegler bewegen
key-stop-picking = Aufnehmen beenden
keys-arrow-keys = Pfeiltasten

## The toolbar.

toolbar-picking = Wird aufgenommen …
tip-pick = Klicke irgendwo auf den Bildschirm, um seine Farbe aufzunehmen
field-code = Farbcode
copy = Kopieren
copy-as = Kopieren als

## The left side: the color being looked at.

current-color = Aktuelle Farbe { $code }
copy-format = { $format } { $code } kopieren
heading-contrast = Kontrast
contrast-on-white = Auf Weiß
contrast-on-black = Auf Schwarz
grade-aa-large = AA großer Text
grade-too-faint = Zu blass für Text
contrast-row = Kontrast { $name }: { $ratio }  { $grade }
heading-adjust = Anpassen
slider-hue = Farbton
slider-saturation = Sättigung
slider-lightness = Helligkeit
slider-degrees = { $n } Grad
slider-percent = { $n } Prozent

## The right side: what goes with the color, the palettes and the history.

heading-shades = Abstufungen
heading-harmonies = Harmonien
heading-palettes = Paletten
heading-history = Verlauf
harmony-complementary = Komplementär
harmony-analogous = Analog
harmony-triadic = Triadisch
harmony-split = Geteilt komplementär
harmony-square = Quadrat
history-clear = Verlauf leeren
history-empty = Hier erscheinen Farben, die du aufnimmst oder kopierst.
palette-desktop = Desktop-Farben
palette-none = Keine Paletten
palette-choice = Palette
palette-empty = Diese Palette ist leer. Farbe hinzufügen legt die Farbe links hinein.
palettes-none-yet = Noch keine Paletten. Neue Palette beginnt eine mit dieser Farbe.
palette-new = Neue Palette
tip-palette-new = Eine Palette mit dieser Farbe beginnen
palette-delete = Löschen
palette-rename = Umbenennen
palette-add = Farbe hinzufügen
tip-palette-add = Diese Farbe zur Palette hinzufügen
palette-default = Palette
palette-numbered = Palette { $n }

## Questions.

clear-title = { $count ->
    [one] Die Farbe im Verlauf löschen?
   *[other] Die { $count } Farben im Verlauf löschen?
}
delete-title = Die Palette „{ $name }“ löschen?
delete-button = Palette löschen
delete-line = Ihre Datei wird auch entfernt.
rename-title = Palette umbenennen
rename-hint = Name der Palette

## The status bar. $code is a color, such as "#d53f8c"; $palette a palette's name; $error the system's reason.

said-picking = Klicke irgendwo auf dem Bildschirm auf eine Farbe. Escape bricht ab.
said-already = { $code } ist schon in { $palette }
said-added = { $code } zu { $palette } hinzugefügt
said-cant-save = { $palette } konnte nicht gespeichert werden: { $error }
said-cant-save-new = Die Palette konnte nicht gespeichert werden: { $error }
said-cant-rename = Die Palette konnte nicht umbenannt werden: { $error }
status-kept = { $colors ->
    [one] { $colors } Farbe
   *[other] { $colors } Farben
} im Verlauf · { $palettes ->
    [one] { $palettes } Palette
   *[other] { $palettes } Paletten
}

## Preferences.

prefs-appearance-about = Farben, Stil und Textgröße
prefs-keyboard-about = Tasten und was sie tun
about-line = Farben vom Bildschirm aufnehmen und in Paletten sammeln

## Rivet Shell's Color plugin: the panel item, its menu and @color in the launcher.

shell-pick = Farbe aufnehmen
shell-open = Rivet Color öffnen
shell-recent = Zuletzt
shell-recent-empty = Hier erscheinen Farben, die du aufnimmst
shell-copy-as = Als { $format } kopieren
shell-tooltip = Zuletzt aufgenommen: { $code }. Mittelklick zum Aufnehmen.
shell-tooltip-none = Eine Farbe vom Bildschirm aufnehmen
shell-cant-copy = { $code } konnte nicht kopiert werden
shell-install-clipboard = Installiere wl-clipboard, um aus der Leiste zu kopieren.
shell-not-color = Das ist keine Farbe
shell-not-color-line = Tippe eine wie #d53f8c, rgb(213, 63, 140) oder hsl(329, 64%, 54%).

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Seine Werkzeuge für KI-Assistenten über Standardein- und -ausgabe anbieten
prefs-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
tool-convert = Farbe umwandeln
tool-convert-about = Eine Farbe als Hex, RGB, HSL und OKLCH schreiben.
tool-check_contrast = Kontrast prüfen
tool-check_contrast-about = Messen, wie gut sich Text in einer Farbe von einer anderen abhebt, von 1 bis 21, und ob er WCAG AA und AAA für normalen und großen Text erfüllt.
tool-list_shades = Abstufungen einer Farbe auflisten
tool-list_shades-about = Hellere und dunklere Abstufungen einer Farbe in gleichmäßigen Schritten ansehen, die hellste zuerst.
tool-list_harmony = Passende Farben auflisten
tool-list_harmony-about = Die Farben ansehen, die zu einer Farbe passen, als komplementäre, analoge, triadische, geteilte oder quadratische Harmonie, beginnend mit der Farbe selbst.
tool-list_history = Aufgenommene Farben auflisten
tool-list_history-about = Die zuletzt aufgenommenen und kopierten Farben ansehen, die neuesten zuerst.
tool-list_palettes = Paletten auflisten
tool-list_palettes-about = Die gespeicherten Paletten mit ihren Farben und deren Namen ansehen.
tool-add_to_palette = Farbe zu einer Palette hinzufügen
tool-add_to_palette-about = Eine Farbe in einer Palette speichern, mit Namen, falls einer angegeben ist.
tool-pick_color = Farbwähler für den Bildschirm starten
tool-pick_color-about = Den Farbwähler starten, damit die Person eine Farbe von ihrem Bildschirm aufnehmen kann.
