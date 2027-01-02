# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## What screen readers say

access-launcher = App-Starter
access-calendar = Kalender
access-power = Ein/Aus
access-quick-settings = Schnelleinstellungen
access-widgets = Widgets
access-arrange-widgets = Widgets anordnen
access-dock-menu = Dock-Menü
access-downloads = Downloads
access-trash = Papierkorb
access-wi-fi = WLAN
access-ai-usage = KI-Nutzung
access-weather = Wetter
access-notifications = Benachrichtigungen
access-sound = Ton
access-battery = Akku
access-plugin-menu = Plugin-Menü
access-tray-menu = Menü im Infobereich
access-menu = Menü
access-about-this-computer = Über diesen Computer
access-now-playing = Aktuelle Wiedergabe
access-authentication = Authentifizierung
access-clipboard-history = Verlauf der Zwischenablage

## The AI Usage pop-up

ai-pop-ai-usage = KI-Nutzung
ai-pop-claude-code-no-sessions-running = Claude Code: keine Sitzung aktiv
ai-pop-claude-code-isnt-installed = Claude Code ist nicht installiert
ai-pop-claude-running = Claude Code: { $count ->
        [one] 1 Sitzung aktiv
       *[other] { $count } Sitzungen aktiv
    }
ai-pop-claude-busy = Claude Code: { $count ->
        [one] 1 Sitzung aktiv
       *[other] { $count } Sitzungen aktiv
    } · arbeitet gerade
ai-pop-refresh-now = Jetzt aktualisieren
ai-pop-no-providers-turned-on-choose-them-in-settings-p = Keine Anbieter eingeschaltet. Wähle sie in Einstellungen › Leisten.
ai-pop-none-of-the-providers-turned-on-is-set-up-on-thi = Keiner der eingeschalteten Anbieter ist auf diesem Computer eingerichtet.
ai-pop-pin-to-the-panel = An die Leiste anheften
ai-pop-take-off-the-panel = Von der Leiste nehmen
ai-pop-no-sessions-in-the-last-7-days = Keine Sitzungen in den letzten 7 Tagen.
ai-pop-no-limits-to-show = Keine Limits anzuzeigen.
ai-pop-reading = Wird gelesen…
ai-pop-resets = Reset { $when }
ai-pop-percent-used = { $percent } % genutzt
ai-pop-percent-left = { $percent } % übrig

## The App Menu item and the Rivet menu

appmenu-no-menu-for-that-window = kein Menü für dieses Fenster
appmenu-create-new-folder = Neuen Ordner anlegen
appmenu-create-new-document = Neues Dokument anlegen
appmenu-new-window = Neues Fenster
appmenu-new-tab = Neuer Tab
appmenu-open-in-terminal = Im Terminal öffnen
appmenu-properties = Eigenschaften
appmenu-close-tab = Tab schließen
appmenu-close-window = Fenster schließen
appmenu-undo-rename = Umbenennen rückgängig
appmenu-redo = Wiederholen
appmenu-cut = Ausschneiden
appmenu-copy = Kopieren
appmenu-paste = Einfügen
appmenu-select-all = Alles auswählen
appmenu-copy-location = Ort kopieren
appmenu-rename = Umbenennen…
appmenu-move-to-trash = In den Papierkorb verschieben
appmenu-delete-permanently = Endgültig löschen
appmenu-preferences = Einstellungen
appmenu-reload = Neu laden
appmenu-icons = Symbole
appmenu-list = Liste
appmenu-compact = Kompakt
appmenu-columns = Spalten
appmenu-show-hidden-files = Versteckte Dateien anzeigen
appmenu-picture-thumbnails = Bildvorschauen
appmenu-sidebar = Seitenleiste
appmenu-peek = Peek
appmenu-statusbar = Statusleiste
appmenu-split-view = Geteilte Ansicht
appmenu-quick-open = Schnell öffnen
appmenu-quick-actions = Schnellaktionen
appmenu-back = Zurück
appmenu-forward = Vorwärts
appmenu-open-parent = Übergeordneten Ordner öffnen
appmenu-home = Persönlicher Ordner
appmenu-file-system = Dateisystem
appmenu-recent = Zuletzt verwendet
appmenu-trash = Papierkorb
appmenu-location = Ort…
appmenu-search-for-files = Dateien suchen…
appmenu-add-to-bookmarks = Zu Lesezeichen hinzufügen
appmenu-documents = Dokumente
appmenu-projects = Projekte
appmenu-photos = Fotos
appmenu-keyboard-shortcuts = Tastenkürzel
appmenu-about-rivet = Über Rivet
appmenu-file = Datei
appmenu-edit = Bearbeiten
appmenu-view = Ansicht
appmenu-go = Gehe zu
appmenu-bookmarks = Lesezeichen
appmenu-help = Hilfe

## About This Computer

appmenu-ui-about-this-computer = Über diesen Computer
appmenu-ui-settings = Einstellungen…
appmenu-ui-lock = Sperren
appmenu-ui-suspend = Bereitschaft
appmenu-ui-log-out = Abmelden…
appmenu-ui-restart = Neu starten…
appmenu-ui-shut-down = Ausschalten…
appmenu-ui-no-menu = Kein Menü
appmenu-ui-back = Zurück
appmenu-ui-computer = Computer
appmenu-ui-processor = Prozessor
appmenu-ui-memory = Arbeitsspeicher
appmenu-ui-desktop = Desktop
appmenu-ui-kernel = Kernel
appmenu-ui-up = Laufzeit
appmenu-ui-force-quit = { $name } sofort beenden
appmenu-ui-desktop-on = Rivet Shell { $version } auf { $compositor }
appmenu-ui-up-minutes = { $minutes ->
        [one] 1 Minute
       *[other] { $minutes } Minuten
    }
appmenu-ui-up-hours = { $hours ->
        [one] 1 Stunde
       *[other] { $hours } Stunden
    }, { $minutes ->
        [one] 1 Minute
       *[other] { $minutes } Minuten
    }
appmenu-ui-up-days = { $days ->
        [one] 1 Tag
       *[other] { $days } Tage
    }, { $hours ->
        [one] 1 Stunde
       *[other] { $hours } Stunden
    }
appmenu-ui-threads = { $threads } Threads
appmenu-ui-model-threads = { $model }, { $threads } Threads
appmenu-ui-gb = { $size } GB

## Sound devices

audio-over-the-network = Über das Netzwerk
audio-couldnt-read-the-sound-devices-is-pactl-installe = Die Audiogeräte konnten nicht gelesen werden (ist pactl installiert?)
audio-an-app = Eine App
audio-speaker = Lautsprecher
audio-built-in-audio = Internes Audio
audio-living-room-tv = Fernseher im Wohnzimmer
audio-digital-microphone = Digitales Mikrofon
audio-headset-microphone = Headset-Mikrofon

## Passwords

auth-the-lock-screen-cant-check-passwords-on-this-sys = Der Sperrbildschirm kann auf diesem System noch keine Passwörter prüfen.
auth-the-lock-screen-cant-find-this-systems-password = Der Sperrbildschirm findet die Passwortprüfung dieses Systems nicht.
auth-this-systems-password-check-lets-wrong-passwords = Die Passwortprüfung dieses Systems lässt falsche Passwörter durch.

## The password window for administrator rights

auth-pop-enter-your-password = Gib dein Passwort ein
auth-pop-enter-users-password = Gib das Passwort von { $user } ein
auth-pop-password = Passwort
auth-pop-allow = Erlauben
auth-pop-cancel = Abbrechen
auth-couldnt-check-the-password-try-again = Das Passwort konnte nicht geprüft werden. Versuch es noch einmal.

## The panel

bar-more-items = Weitere Elemente
bar-muted = Stumm
bar-next = Weiter
bar-previous = Zurück
bar-playing = Läuft
bar-right-click-for-the-next-player = Rechtsklick für den nächsten Player
bar-show-fewer = Weniger zeigen
bar-show-the-rest = Den Rest zeigen
bar-right-click-to-let-it-roll-up-by-itself = Rechtsklick, damit es sich von selbst einrollt.
bar-right-click-to-keep-it-open = Rechtsklick, um es offen zu halten.
bar-more-menus = Weitere Menüs
bar-apps = Apps
bar-processor-use-memory-in-use = Prozessorlast · belegter Arbeitsspeicher
bar-click-to-open = Klicken, um { $app } zu öffnen
bar-weather = Wetter
bar-wi-fi = WLAN
bar-wi-fi-network = WLAN: { $name }
bar-wired = Kabel
bar-not-connected = Nicht verbunden
bar-ai-usage = KI-Nutzung
bar-ai-left-tip = Übrig · klicken für Details
bar-ai-used-tip = Verbraucht · klicken für Details
bar-bluetooth-on-click-for-devices = Bluetooth an · klicken für Geräte
bar-bluetooth-off-click-for-devices = Bluetooth aus · klicken für Geräte
bar-do-not-disturb = Nicht stören
bar-no-notifications = Keine Benachrichtigungen
bar-clipboard-history = Verlauf der Zwischenablage
bar-floating-windows = Schwebende Fenster
bar-windows-in-rows = Fenster in Zeilen
bar-windows-in-columns = Fenster in Spalten
bar-quick-settings = Schnelleinstellungen
bar-lock-suspend-restart-shut-down = Sperren, Bereitschaft, neu starten, ausschalten
bar-claude-running = Claude Code: { $count ->
        [one] 1 Sitzung aktiv
       *[other] { $count } Sitzungen aktiv
    }
bar-claude-busy = Claude Code: { $count ->
        [one] 1 Sitzung aktiv
       *[other] { $count } Sitzungen aktiv
    }, arbeitet
bar-workspace = Arbeitsfläche { $name }
bar-workspace-on = Arbeitsfläche { $name } ({ $compositor })
bar-workspace-named-on = Arbeitsfläche { $name } · { $label } ({ $compositor })
bar-scroll-to-switch = { $name } · scrollen zum Wechseln
bar-weather-tip =
    { $place }
    { $temp }, { $sky }{ $today }
    Klicken für die Vorhersage
bar-volume-tip-scroll = { $now } · klicken für Audiogeräte · Mittelklick zum { $click } · scrollen zum Ändern
bar-volume-tip = { $now } · klicken für Audiogeräte · Mittelklick zum { $click }
bar-network-tip = { $tip } · klicken für Netzwerke
bar-battery-tip = { $tip } · klicken für Akku und Energiemodus
bar-softcore-tip =
    { $tip }
    Layout, Titelleisten, Abstände und Bildschirm
bar-user-tip =
    { $user }
    Sperren, abmelden, neu starten, ausschalten
bar-high-low = Höchst { $high } Tiefst { $low }
bar-volume-percent = Lautstärke { $percent } %
bar-unmute = Ton einschalten
bar-mute = Stummschalten
bar-brightness = Helligkeit { $percent } %
bar-brightness-scroll = Helligkeit { $percent } % · scrollen zum Ändern
bar-notifications-count = { $count ->
        [one] 1 Benachrichtigung
       *[other] { $count } Benachrichtigungen
    }
bar-plugin-stopped = { $name } ist angehalten
bar-battery = Akku { $percent } %
bar-battery-charging = Akku { $percent } %, lädt
bar-battery-state = Akku { $percent } %, { $state }
bar-rivet-menu = Rivet-Menü
bar-cpu-memory = { $cpu } %  ·  { $memory } GB

## The battery pop-up

battery-pop-charging = Lädt
battery-pop-on-battery = Akkubetrieb
battery-pop-fully-charged = Voll geladen
battery-pop-plugged-in-not-charging = Angeschlossen, lädt nicht
battery-pop-power-saver = Energiesparen
battery-pop-performance = Leistung
battery-pop-balanced = Ausgewogen
battery-pop-battery = Akku
battery-pop-no-battery = Kein Akku
battery-pop-battery-health = Akkuzustand
battery-pop-power-mode = Energiemodus
battery-pop-devices = Geräte
battery-pop-full-in = Voll in { $time }
battery-pop-time-left = Noch { $time }
battery-pop-percent-charging = { $percent } %, lädt
battery-pop-idle-lock-settings = Einstellungen für Leerlauf und Sperre

## Widgets on the desktop and the HUD

board-system = System
board-open-app = { $app } öffnen
board-processor = Prozessor
board-memory = Arbeitsspeicher
board-battery = Akku
board-up-for = Läuft seit
board-coming-up = Demnächst
board-nothing-coming-up = Nichts steht an
board-turn-on-a-calendar-plugin-to-see-events-here = Schalte ein Kalender-Plugin ein, um hier Termine zu sehen
board-today = Heute
board-tomorrow = Morgen
board-all-day = Ganztägig
board-search-apps = Apps suchen…
board-no-app-has-that-in-its-name = Keine App hat das im Namen.
board-choose-a-place-in-settings = Wähle einen Ort in den Einstellungen
board-nothing-is-playing = Es läuft nichts
board-now-playing = Aktuelle Wiedergabe
board-widget = Widget
board-resize-widget = Widgetgröße ändern
board-on-every-display = Auf jedem Bildschirm
board-remove = Entfernen
board-its-own-size = Eigene Größe
board-editing-the-hud = HUD bearbeiten
board-editing-the-desktops-widgets = Widgets des Desktops bearbeiten
board-done = Fertig
board-lock-to-grid = Am Raster einrasten
board-desktop = Desktop
board-memory-of = { $used } von { $total } GB
board-percent-charging = { $percent } %, lädt
board-only-on = Nur auf { $display }
board-add = { $widget } hinzufügen
board-edit = Bearbeiten
board-uptime-days = { $days } T. { $hours } Std.
board-uptime-hours = { $hours } Std. { $minutes } Min.

## Browser colors

browser-pkexec-isnt-installed = pkexec ist nicht installiert
browser-the-password-wasnt-given = das Passwort wurde nicht eingegeben
browser-it-didnt-work = es hat nicht geklappt

## Quick settings sliders

cc-notification = Benachrichtigung
cc-dismiss = Verwerfen
cc-remove = Entfernen
cc-hide = Ausblenden
cc-caps-lock = Feststelltaste
cc-num-lock = Num-Taste
cc-on = An
cc-off = Aus
cc-muted = Stumm

## The clipboard

clip-the-panels-items-can-be-dragged-between-zones-an = Die Elemente der Leiste lassen sich zwischen Bereichen ziehen, und jeder Bereich behält seine Reihenfolge, wenn die Leiste an einen anderen Rand wandert.

## The clipboard pop-up

clip-pop-clipboard = Zwischenablage
clip-pop-nothing-copied-yet = Noch nichts kopiert
clip-pop-1-copy = 1 Kopie
clip-pop-clear-all = Alle löschen
clip-pop-pinned-copies-stay = Angeheftete Kopien bleiben
clip-pop-pinned-when = Angeheftet · { $when }
clip-pop-text-and-pictures-you-copy-appear-here = Text und Bilder, die du kopierst, erscheinen hier
clip-pop-pinned = Angeheftet
clip-pop-unpin = Lösen
clip-pop-pin = Anheften
clip-pop-remove = Entfernen
clip-pop-edit-image = Bild bearbeiten
clip-pop-put-back-on-the-clipboard = Zurück in die Zwischenablage
clip-picture-size = Bild, { $width } × { $height }
clip-pop-copies = { $count } Kopien
clip-pop-copies-pinned = { $count } Kopien · { $pinned } angeheftet

## Settings' choices

config-top = Oben
config-bottom = Unten
config-left = Links
config-right = Rechts
config-none = Keine
config-fade = Überblenden
config-wipe = Wischen
config-slide = Schieben
config-spring = Federn
config-spring-soft = Weich
config-spring-medium = Mittel
config-spring-bouncy = Hüpfend
config-unfold = Entfalten
config-soft-focus = Weicher Fokus
config-grow = Wachsen
config-menu = Menü
config-dialog = Dialog
config-row = Zeile
config-pills = Pillen
config-dots = Punkte
config-numbers = Zahlen
config-squares = Quadrate
config-sliders = Schieberegler
config-switches = Schalter
config-tiles = Kacheln
config-gear = Zahnrad
config-grid = Raster
config-system = System
config-custom = Eigene
config-their-colors = Ihre eigenen Farben
config-like-the-panel = Wie die Leiste
config-highlight = Hervorhebung
config-title-artist = Titel · Interpret
config-artist-title = Interpret · Titel
config-title = Titel
config-no-text = Kein Text
config-volume = Lautstärke
config-seek = Spulen
config-track = Titelwechsel
config-nothing = Nichts
config-icon-percent = Symbol & Prozent
config-icon = Symbol
config-percent = Prozent
config-clock = Uhr
config-weather = Wetter
config-now-playing = Aktuelle Wiedergabe
config-calendar = Kalender
config-events = Termine
config-apps = Apps

## Network and Bluetooth pop-ups

conn-turn-off = Ausschalten
conn-turn-on = Einschalten
conn-open-settings = Einstellungen öffnen
conn-wi-fi-isnt-available = WLAN ist nicht verfügbar
conn-wired-wi-fi-off = Kabel · WLAN aus
conn-off = Aus
conn-wired = Kabel
conn-not-connected = Nicht verbunden
conn-wi-fi = WLAN
conn-look-for-networks-again = Erneut nach Netzwerken suchen
conn-connected = Verbunden
conn-network-settings = Netzwerkeinstellungen…
conn-turn-wi-fi-on-to-see-networks = Schalte WLAN ein, um Netzwerke zu sehen
conn-no-networks-found = Keine Netzwerke gefunden
conn-looking-for-networks = Suche nach Netzwerken…
conn-connecting = Verbinde…
conn-saved = Gespeichert
conn-secured = Gesichert
conn-open = Offen
conn-disconnect = Trennen
conn-forget = Vergessen
conn-password = Passwort
conn-join = Verbinden
conn-no-bluetooth-adapter = Kein Bluetooth-Adapter
conn-looking-for-devices = Suche nach Geräten…
conn-a-device = ein Gerät
conn-on = An
conn-look-for-devices = Nach Geräten suchen
conn-turn-bluetooth-on-to-see-devices = Schalte Bluetooth ein, um Geräte zu sehen
conn-my-devices = Meine Geräte
conn-none-paired-yet = Noch keine gekoppelt
conn-other-devices = Andere Geräte
conn-looking = Suche…
conn-none-found-make-the-device-discoverable-then-loo = Keine gefunden · mach das Gerät sichtbar und suche erneut
conn-bluetooth-settings = Bluetooth-Einstellungen…
conn-disconnecting = Trenne…
conn-pairing = Kopple…
conn-click-to-pair = Klicken zum Koppeln
conn-connected-to = Verbunden mit { $name }
conn-devices-connected = { $count ->
        [one] 1 Gerät verbunden
       *[other] { $count } Geräte verbunden
    }

## Screens

displays-niris-outputs-couldnt-be-read = Die Ausgänge von niri konnten nicht gelesen werden
displays-niris-outputs-couldnt-be-read-why = Die Ausgänge von niri konnten nicht gelesen werden: { $why }
displays-hyprlands-monitors-couldnt-be-read = Die Monitore von Hyprland konnten nicht gelesen werden
displays-cant-be-read-from = Bildschirme können nicht von { $compositor } gelesen werden.
displays-hyprlands-monitors-couldnt-be-read-why = Die Monitore von Hyprland konnten nicht gelesen werden: { $why }
comp-couldnt-keep-a-copy = konnte keine Kopie als { $file } behalten: { $e }

## Restarts

guard-a-panic = ein Absturz

## Idle

## The launcher

launcher-search-apps-type-a-sum-or-for-commands = Apps suchen, eine Rechnung tippen oder @ für Befehle…
launcher-search-apps-or-type-a-sum = Apps suchen oder eine Rechnung tippen…
launcher-search-apps-or-for-commands = Apps suchen oder @ für Befehle…
launcher-search-apps = Apps suchen…
launcher-search-apps-and-files-type-a-sum-or-for-commands = Apps und Dateien suchen, eine Rechnung tippen oder @ für Befehle…
launcher-search-apps-and-files-or-type-a-sum = Apps und Dateien suchen oder eine Rechnung tippen…
launcher-search-apps-and-files-or-for-commands = Apps und Dateien suchen oder @ für Befehle…
launcher-search-apps-and-files = Apps und Dateien suchen…
launcher-search-in = { $name } durchsuchen…
launcher-enter-to-copy = Enter zum Kopieren
launcher-favorites-go-here-right-click-an-app-below-to-ad = Hier landen Favoriten: Rechtsklick auf eine App unten fügt sie hinzu.
launcher-favorite = Favorit
launcher-enter = Enter
launcher-text-and-pictures-you-copy-appear-here = Text und Bilder, die du kopierst, erscheinen hier
launcher-no-matches = Keine Treffer
launcher-no-commands-yet-plugins-add-them = Noch keine Befehle: Plugins fügen sie hinzu
launcher-no-command-by-that-name = Kein Befehl mit diesem Namen
launcher-no-apps-match = Keine passenden Apps
launcher-favorites = Favoriten
launcher-all-apps = Alle Apps
launcher-open = Öffnen
launcher-remove = Entfernen
launcher-arrows = Pfeiltasten
launcher-move = Bewegen
launcher-add-to-favorites = Zu Favoriten hinzufügen
launcher-remove-from-favorites = Aus Favoriten entfernen
launcher-remove-from-favorites-ctrl-d = Aus Favoriten entfernen (Ctrl+D)
launcher-add-to-favorites-ctrl-d = Zu Favoriten hinzufügen (Ctrl+D)
launcher-remove-from-favorites-2 = Aus Favoriten entfernen
launcher-add-to-favorites-2 = Zu Favoriten hinzufügen
launcher-unpin-from-dock = Vom Dock lösen
launcher-pin-to-dock = Ans Dock anheften
launcher-hide-from-launcher = Im Starter ausblenden
launcher-pinned-when = Angeheftet · { $when }
launcher-ctrl-d-or-right-click = Ctrl+D oder Rechtsklick
launcher-clipboard-history = Verlauf der Zwischenablage
launcher-plugin-row-words = { $label } „{ $words }“
launcher-files = Dateien
launcher-show-in-files = In Dateien anzeigen
launcher-ctrl-enter = Ctrl+Enter

## The lock screen

lock-cant-lock-the-screen = Der Bildschirm kann nicht gesperrt werden

## Messages

## The media player pop-up

media-pop-nothing-is-playing = Es läuft nichts
media-pop-music-and-videos-from-any-app-show-here = Musik und Videos aus jeder App erscheinen hier.
media-pop-playing = Läuft
media-pop-shuffle-on = Zufallswiedergabe: an
media-pop-shuffle-off = Zufallswiedergabe: aus
media-pop-previous = Zurück
media-pop-next = Weiter
media-pop-pause = Pause
media-pop-play = Abspielen
media-pop-position = Position
media-pop-player-volume = Lautstärke des Players
media-pop-open-app = { $app } öffnen
media-pop-show-player = { $player } zeigen
media-pop-position-of = { $at } von { $length }

## Media players

mpris-repeat-off = Wiederholen: aus
mpris-repeat-all = Wiederholen: alle
mpris-repeat-this-track = Wiederholen: dieser Titel

## Notifications

notes-edit-image-2 = Bild bearbeiten
notes-another-notification-service-is-running-mako-dun = ein anderer Benachrichtigungsdienst läuft (mako, dunst oder eine andere Shell), daher überlässt Rivet Shell ihm die Benachrichtigungen

## The notifications pop-up

notes-pop-other = Andere
notes-pop-notifications = Benachrichtigungen
notes-pop-do-not-disturb-is-on-new-ones-wait-here = Nicht stören ist an · neue warten hier
notes-pop-nothing-new = Nichts Neues
notes-pop-1-notification = 1 Benachrichtigung
notes-pop-clear-all = Alle löschen
notes-pop-clear-app = { $app } löschen
notes-pop-turn-off-do-not-disturb = Nicht stören ausschalten
notes-pop-do-not-disturb-is-on-notifications-skip-the-card = Nicht stören ist an: Benachrichtigungen überspringen die Karten und warten hier
notes-pop-youre-all-caught-up = Du bist auf dem neuesten Stand
notes-pop-clear = Löschen
notes-pop-remove = Entfernen
notes-pop-notifications-n = { $count } Benachrichtigungen

## Panels

panels-spacer = Abstandhalter
panels-start = Anfang
panels-center = Mitte
panels-end = Ende
panels-top = Oben
panels-middle = Mitte
panels-bottom = Unten
panels-compact = Kompakt
panels-normal = Normal
panels-large = Groß
panels-sub-panel = Unterleiste
panels-left = Links
panels-right = Rechts
panels-bar = Balken
panels-line = Linie
panels-arrow = Pfeil
panels-dots = Punkte
panels-plugin-id = { $id } (Plugin)
panels-unknown-id = { $id } (unbekannt)

## Places and the trash

places-pop-downloads = Downloads
places-pop-nothing-downloaded-yet = Noch nichts heruntergeladen
places-pop-this-account-has-no-downloads-folder = Dieses Konto hat keinen Ordner Downloads
places-pop-open-downloads = Downloads öffnen
places-pop-empty-the-trash = Papierkorb leeren?
places-pop-keep-them = Behalten
places-pop-empty-trash = Papierkorb leeren
places-pop-trash-is-empty = Der Papierkorb ist leer
places-pop-trash-1-item = Papierkorb · 1 Element
places-pop-trash-items = Papierkorb · { $count ->
        [one] 1 Element
       *[other] { $count } Elemente
    }
places-pop-open = Öffnen
places-pop-empty-trash-2 = Papierkorb leeren…
places-pop-items-deleted-for-good = { $count ->
        [one] Das 1 Element darin wird endgültig gelöscht.
       *[other] Die { $count } Elemente darin werden endgültig gelöscht.
    }
places-pop-now = jetzt
places-pop-minutes-short = { $minutes } Min.
places-pop-hours-short = { $hours } Std.
places-pop-day-month = { $day }. { $month }

## Installing plugins

plugin-store-the-plugin-didnt-install = das Plugin wurde nicht installiert
plugin-store-its-plugin-conf-doesnt-say-which-program-to-run = Seine plugin.conf sagt nicht, welches Programm laufen soll, daher kann es nicht installiert werden.
plugin-store-weather = Wetter
plugin-store-todays-forecast-on-the-panel-and-the-week-in-its = Die heutige Vorhersage in der Leiste und die Woche in ihrem Menü.
plugin-store-pomodoro = Pomodoro
plugin-store-a-work-timer-on-the-panel-that-tells-you-when-to = Ein Arbeitstimer in der Leiste, der dir sagt, wann du eine Pause machen solltest.
plugin-store-already-here = { $name } ist unter diesem Namen schon vorhanden ({ $folder }), daher würde dieses nie laufen.
plugin-disk-name = Speicherplatz
plugin-disk-description = Freier Platz auf deinem Datenträger; klicke für alle Datenträger und öffne einen

## Plugins

## Administrator rights

polkit-couldnt-tell-which-login-session-this-is = konnte nicht erkennen, welche Anmeldesitzung das ist
polkit-that-password-wasnt-right-try-again = Das Passwort war nicht richtig. Versuch es noch einmal.
polkit-couldnt-check-the-password-try-again = Das Passwort konnte nicht geprüft werden. Versuch es noch einmal.
polkit-polkits-helper-program-isnt-installed = das Hilfsprogramm von polkit ist nicht installiert
polkit-no-way-to-answer-the-helper = keine Möglichkeit, dem Hilfsprogramm zu antworten
polkit-no-way-to-hear-the-helper = keine Möglichkeit, das Hilfsprogramm zu hören
polkit-authentication-is-required-to-install-software = Zum Installieren von Software ist eine Authentifizierung nötig
polkit-password = Passwort

## The power menu

power-ui-click-again = Noch einmal klicken
power-ui-click-again-to = { $action }? Noch einmal klicken
power-ui-power = Ein/Aus
power-ui-lock = Sperren
power-ui-suspend = Bereitschaft
power-ui-log-out = Abmelden
power-ui-restart = Neu starten
power-ui-shut-down = Ausschalten
power-ui-up-hours = Läuft seit { $hours } Std. { $minutes } Min.
power-ui-lock-hint = Deine Apps bleiben hinter deinem Passwort geöffnet.
power-ui-suspend-hint = Der Computer schläft, bis du ihn weckst.
power-ui-log-out-hint = Schließt deine Apps und meldet dich ab.
power-ui-restart-hint = Schließt deine Apps und startet den Computer neu.
power-ui-shut-down-hint = Schließt deine Apps und schaltet den Computer aus.

## The power dialog

power-dialog-question = Was soll der Computer tun?
power-dialog-turn-off = Computer ausschalten
power-dialog-shutting-down-in =
    { $seconds ->
        [one] Schaltet sich in { $seconds } Sekunde aus
       *[other] Schaltet sich in { $seconds } Sekunden aus
    }
power-dialog-restarting-in =
    { $seconds ->
        [one] Startet in { $seconds } Sekunde neu
       *[other] Startet in { $seconds } Sekunden neu
    }
power-dialog-unsaved = Ungespeicherte Arbeit in geöffneten Apps kann verloren gehen.
power-dialog-cancel = Abbrechen
power-dialog-shut-down-now = Jetzt ausschalten
power-dialog-restart-now = Jetzt neu starten
power-dialog-key-lock = S
power-dialog-key-suspend = B
power-dialog-key-log-out = A
power-dialog-key-restart = N
power-dialog-key-shut-down = U

## Profiles

profile-this-isnt-a-rivet-shell-profile = Das ist keine Rivet-Shell-Einrichtungsdatei.
profile-this-profile-is-from-a-newer-rivet-shell-update = Diese Einrichtung stammt von einer neueren Rivet Shell. Aktualisiere Rivet Shell, um sie zu verwenden.
profile-this-profiles-settings-are-too-long = Die Einstellungen dieser Einrichtung sind zu lang.
profile-this-file-is-too-big-to-be-a-rivet-shell-profile = Diese Datei ist zu groß für eine Rivet-Shell-Einrichtung.
profile-couldnt-open-the-file = Die Datei konnte nicht geöffnet werden: { $why }
profile-couldnt-save = Die Einrichtung konnte nicht gespeichert werden: { $why }
profile-couldnt-save-pictures = Die Bilder der Einrichtung konnten nicht gespeichert werden: { $why }
profile-couldnt-keep-a-copy = Von deiner Einrichtung konnte gerade keine Kopie behalten werden, daher hat sich nichts geändert: { $why }
profile-this-computer = Dieser Computer

## Quick settings

quick-off = Aus
quick-on-wired-in-use = An · Kabel in Gebrauch
quick-on = An
quick-wi-fi = WLAN
quick-night-light = Nachtlicht
quick-night-light-other = { $program } läuft
quick-night-light-cant = Nicht auf diesem Bildschirm
quick-do-not-disturb = Nicht stören
quick-keep-awake = Wach halten
quick-screen-stays-on = Bildschirm bleibt an
quick-power-saver = Energiesparen
quick-performance = Leistung
quick-balanced = Ausgewogen
quick-power-mode = Energiemodus
quick-microphone = Mikrofon
quick-muted = Stumm
quick-floating-windows = Schwebende Fenster
quick-on-for-this-workspace = An für diese Arbeitsfläche
quick-dark-style = Dunkler Stil
quick-sound-and-display = Ton und Bildschirm
quick-toggles = Schalter
quick-now-playing = Aktuelle Wiedergabe
quick-volume = Lautstärke
quick-brightness = Helligkeit
quick-level = Stufe
quick-lock-suspend-restart-shut-down = Sperren, Bereitschaft, neu starten, ausschalten
quick-settings = Einstellungen
quick-unmute = Ton einschalten
quick-mute = Stummschalten
quick-networks = Netzwerke
quick-devices = Geräte
quick-vpn-settings = VPN-Einstellungen
quick-playing = Läuft
quick-previous = Zurück
quick-pause = Pause
quick-play = Abspielen
quick-next = Weiter
quick-up-days = Läuft seit { $days } T. { $hours } Std.
quick-up-hours = Läuft seit { $hours } Std. { $minutes } Min.
quick-back = Zurück
quick-outputs = Tonausgänge
quick-command-hint = Einstellung tippen: wifi off, vol 30, dark
quick-command-turn-on = { $what } einschalten
quick-command-turn-off = { $what } ausschalten
quick-command-volume = Lautstärke auf { $level } % stellen
quick-command-brightness = Helligkeit auf { $level } % stellen
quick-command-nothing = Nichts passt zu „{ $query }“

## Wi-Fi and Bluetooth radios

radio-it-didnt-work = es hat nicht geklappt
radio-wrong-password = Verbindung mit { $name } fehlgeschlagen: falsches Passwort?
radio-couldnt-join = Verbindung mit { $name } fehlgeschlagen: { $why }
radio-couldnt-connect = Verbindung fehlgeschlagen: { $why }
radio-couldnt-pair = Koppeln fehlgeschlagen: { $why }
bt-pairing-was-turned-down = das Koppeln wurde abgelehnt
bt-the-code-didnt-match = der Code stimmte nicht überein
bt-the-device-didnt-answer = das Gerät hat nicht geantwortet
bt-the-device-is-no-longer-in-range = das Gerät ist nicht mehr in Reichweite
bt-the-device-didnt-take-the-file = Das Gerät hat die Datei nicht angenommen: { $why }
bt-the-file-wasnt-sent = Die Datei wurde nicht gesendet
bt-sound-music = Musik
bt-sound-calls = Anrufe, mit seinem Mikrofon
bt-sound-le-audio = LE Audio
bt-sound-off = Aus
net-couldnt-start-the-hotspot = Der Hotspot konnte nicht gestartet werden: { $why }
net-install-networkmanager-openvpn-to-import-ovpn-files = Installiere networkmanager-openvpn, um OpenVPN-Dateien zu importieren.
net-manual-needs-an-address = Gib für „Manuell“ eine Adresse ein.
net-that-address-doesnt-look-right = Eine Adresse sieht aus wie 192.168.1.24/24 oder fd00::24/64.
net-that-gateway-doesnt-look-right = Das Gateway ist eine einzelne Adresse, etwa 192.168.1.1.
net-that-dns-server-doesnt-look-right = DNS-Server sind Adressen, durch Kommas getrennt, etwa 1.1.1.1, 9.9.9.9.
net-this-connection-isnt-saved = Diese Verbindung ist auf diesem Computer nicht gespeichert
net-this-network-cant-be-shared-as-a-code = Das Passwort des Netzwerks konnte nicht gelesen werden, daher gibt es keinen Code
net-vpn-files-end-in-conf-or-ovpn = Wähle eine WireGuard-Datei (.conf) oder eine OpenVPN-Datei (.ovpn)

## Sample words in screenshots

shot-wireless-mouse = Kabellose Maus
shot-headphones = Kopfhörer
shot-last-7-days = Letzte 7 Tage
shot-sessions = Sitzungen
shot-messages = Nachrichten
shot-tool-calls = Werkzeugaufrufe
shot-tokens = Tokens
shot-active = Aktiv
shot-cost = Kosten
shot-home = Zuhause
shot-home-5g = Zuhause 5G
shot-corner-caf = Eckcafé
shot-neighbours = Nachbarn
shot-library-guest = Bibliothek Gast
shot-wired-connection-1 = Kabelverbindung 1
shot-keyboard = Tastatur
shot-speaker-in-the-kitchen = Lautsprecher in der Küche
shot-lighthouse-keeping-explained = Leuchtturmwärter, erklärt
shot-copy-finished = Kopieren abgeschlossen
shot-42-files-copied-to-backups = 42 Dateien nach Backups kopiert
shot-open-folder = Ordner öffnen
shot-calendar = Kalender
shot-team-check-in-in-10-minutes = Team-Abstimmung in 10 Minuten
shot-updates = Updates
shot-updates-are-ready = Updates sind bereit
shot-restart-when-it-suits-you-to-finish-installing-t = Starte neu, wann es dir passt, um die Installation abzuschließen.
shot-screenshot-saved = Bildschirmfoto gespeichert
shot-shortcuts = Verknüpfungen
shot-couldnt-reach-the-weather-service = Der Wetterdienst ist nicht erreichbar.
shot-standup = Standup
shot-lunch-with-sam = Mittagessen mit Sam
shot-design-review = Design-Review
shot-gym = Fitnessstudio
shot-release-planning = Release-Planung
shot-bins-out = Mülltonnen raus
shot-dentist = Zahnarzt
shot-trip-to-the-coast = Ausflug an die Küste
shot-mums-birthday = Mamas Geburtstag
shot-open-the-start-page = Startseite öffnen
shot-groups = Gruppen
shot-daily = Täglich
shot-mail = Mail
shot-news = Nachrichten
shot-work = Arbeit
shot-tickets = Tickets
shot-docs = Doku
shot-staging = Staging
shot-analytics = Analysen
shot-projects = Projekte
shot-crates = Crates
shot-bookmarks = Lesezeichen
shot-bookmarks-9-links = Lesezeichen: 9 Links
shot-notes = Notizen
shot-3-open-todos = 3 offene Aufgaben
shot-reply-to-sam = Sam antworten
shot-today = Heute
shot-ship-the-shell = Die Shell ausliefern
shot-new-note = Neue Notiz
shot-2-connections = 2 Verbindungen
shot-photos = Fotos
shot-edit = Bearbeiten
shot-3-recent-folders = 3 zuletzt verwendete Ordner
shot-disk-space = Speicherplatz
shot-212-gb-free-of-476-gb = 212 GB von 476 GB frei
shot-410-mb-free-of-1-gb = 410 MB von 1 GB frei

## Softcore

softcore-no-settings-in-the-description = keine Einstellungen in der Beschreibung

## Softcore's workspaces

softcore-live-columns = Spalten
softcore-live-rows = Zeilen
softcore-live-floating = Schwebend
softcore-live-no-display-has-the-focus = Kein Bildschirm hat den Fokus.
softcore-live-the-focused-display-wasnt-found = Der fokussierte Bildschirm wurde nicht gefunden.

## The Softcore pop-up

softcore-pop-gaps-between-windows = Abstände zwischen Fenstern
softcore-pop-display = Bildschirm
softcore-pop-set-this-display-up-on-the-displays-page-first = Richte diesen Bildschirm zuerst auf der Seite Bildschirme ein.
softcore-pop-scale = Skalierung
softcore-pop-smaller = Kleiner
softcore-pop-larger = Größer
softcore-pop-resolution = Auflösung
softcore-pop-higher = Höher
softcore-pop-lower = Niedriger
softcore-pop-refresh-rate = Bildwiederholrate
softcore-pop-faster = Schneller
softcore-pop-slower = Langsamer
softcore-pop-go-back = Zurück
softcore-pop-keep = Behalten
softcore-pop-reading = Wird gelesen…
softcore-pop-layout-of-this-workspace = Layout dieser Arbeitsfläche
softcore-pop-back-to-the-displays-layout = Zurück zum Layout des Bildschirms
softcore-pop-back-to-px = Zurück auf { $px } px
softcore-pop-title-bars = Titelleisten
softcore-pop-display-settings = Bildschirmeinstellungen…
softcore-pop-displays = Bildschirme
softcore-pop-off = Aus
softcore-pop-floating-windows = Schwebende Fenster
softcore-pop-all-windows = Alle Fenster
softcore-pop-goes-back-in = Zurück in { $seconds } s
softcore-pop-workspace-on = Arbeitsfläche { $name } auf { $display }
softcore-pop-workspace = Arbeitsfläche { $name }
softcore-pop-softcore-settings = Softcore-Einstellungen…
softcore-program-couldnt-be-run = Das Programm von Softcore konnte nicht ausgeführt werden ({ $e })

## The sound pop-up

sound-pop-volume = Lautstärke
sound-pop-mute = Stummschalten
sound-pop-mute-the-microphone = Mikrofon stummschalten
sound-pop-unmute = Ton einschalten
sound-pop-muted = Stumm
sound-pop-in-use = In Gebrauch
sound-pop-use-this-microphone = Dieses Mikrofon verwenden
sound-pop-play-sound-here = Ton hier abspielen
sound-pop-no-output = Keine Ausgabe
sound-pop-sound = Ton
sound-pop-sound-settings = Toneinstellungen
sound-pop-reading = Wird gelesen…
sound-pop-no-sound-devices = Keine Audiogeräte
sound-pop-output = Ausgabe
sound-pop-input = Eingabe
sound-pop-apps = Apps
sound-pop-plays-on = Spielt auf { $device }
sound-pop-plays-on-move = Spielt auf { $device } · klicken, um zu { $next } zu wechseln
sound-pop-muted-device = { $device } · stumm

## Panel styles

style-surface = Fläche
style-primary = Primär
style-secondary = Sekundär
style-tertiary = Tertiär
style-primary-container = Primärer Container
style-secondary-container = Sekundärer Container
style-tertiary-container = Tertiärer Container
style-surface-low = Fläche niedrig
style-surface-high = Fläche hoch
style-surface-highest = Fläche am höchsten
style-error = Fehler
style-outline = Umriss

## The session

sys-your-compositor = dein Compositor

## The system tray

tray-status = Status
tray-chat = Chat
tray-sync = Sync
tray-games = Spiele
tray-open-chat = Chat öffnen
tray-start-with-the-computer = Mit dem Computer starten
tray-online = Online
tray-away = Abwesend
tray-check-for-updates = Nach Updates suchen
tray-quit = Beenden

## Tray menus

tray-ui-no-menu = Kein Menü
tray-ui-open-folder = Ordner öffnen
tray-ui-back = Zurück

## Shared pieces: dates, calendars, lists

ui-join = Beitreten
ui-join-meeting = Besprechung beitreten
ui-join-service = { $service } beitreten
ui-downloads = Downloads
ui-trash = Papierkorb
ui-back = Zurück
ui-nothing-to-show = Nichts anzuzeigen
ui-close = Schließen
ui-back-to-this-month = Zurück zu diesem Monat
ui-today = Heute
ui-nothing-on-this-day = Nichts an diesem Tag
ui-all-day = Ganztägig
ui-open = Öffnen
ui-move-left = Nach links
ui-move-right = Nach rechts
ui-unpin-from-dock = Vom Dock lösen
ui-pin-to-dock = Ans Dock anheften
# The panel clock's weekday, month and day: a strftime pattern, keep the % codes.
clock-weekday-month-day = %a %-d. %b
clock-weekday-day-month = %A, %-d. %B
ui-now = jetzt
ui-minutes-short = { $minutes } Min.
ui-hours-short = { $hours } Std.
ui-weekday-month-day = { $weekday }, { $day }. { $month }
ui-weekday-day-month = { $weekday }, { $day }. { $month }
ui-month-year = { $month } { $year }
ui-weekday-letters = { $day ->
        [1] Mo
        [2] Di
        [3] Mi
        [4] Do
        [5] Fr
        [6] Sa
       *[7] So
    }
ui-more = { $count } weitere

## Power modes

upower-under-a-minute = unter einer Minute
upower-minutes = { $minutes } Min.
upower-hours = { $hours } Std.
upower-hours-minutes = { $hours } Std. { $minutes } Min.

## Your picture

user-the-picture-is-empty = das Bild ist leer

## VPNs

vpn-it-didnt-work = es hat nicht geklappt
vpn-not-signed-in = Nicht angemeldet
vpn-connected = Verbunden
vpn-waiting-to-be-let-in-by-the-networks-owner = Warte auf Freigabe durch den Besitzer des Netzwerks
vpn-no-network-has-this-id = Kein Netzwerk hat diese ID
vpn-connecting = Verbinde…
vpn-this-users-home-folder-isnt-known = der persönliche Ordner dieses Benutzers ist unbekannt
vpn-the-home-folders-name-has-a-quote-in-it = der Name des persönlichen Ordners enthält ein Anführungszeichen
vpn-pkexec-isnt-installed = pkexec ist nicht installiert
vpn-the-password-wasnt-given = das Passwort wurde nicht eingegeben
vpn-no-such-vpn = kein solches VPN
vpn-office = Büro
vpn-travel = Reise
vpn-connected-example-com-100-64-0-12 = Verbunden · example.com · 100.64.0.12
vpn-connected-10-147-20-5 = Verbunden · 10.147.20.5
vpn-connected-by-another = Verbunden · { $label } · von einem anderen Programm eingeschaltet
vpn-connected-label = Verbunden · { $label }
vpn-tailscale-needs-your-permission-first = Tailscale braucht zuerst deine Erlaubnis

## Wallpaper

wall-matugen-isnt-installed = matugen ist nicht installiert
wall-matugen-failed = matugen ist fehlgeschlagen

## The wallpaper picker

wall-pick-folder = Ordner
wall-pick-open = Öffnen
wall-pick-open-the-folder-in-the-file-manager = Den Ordner im Dateimanager öffnen
wall-pick-choose = Wählen…
wall-pick-pick-the-folder-with-the-file-picker = Den Ordner mit der Dateiauswahl wählen
wall-pick-wallpaper-folder = Ordner mit Hintergrundbildern
wall-pick-a-folder-used-before = Ein schon benutzter Ordner
wall-pick-a-usual-place-for-wallpapers = Ein üblicher Ort für Hintergrundbilder
wall-pick-this-folder-doesnt-exist = Diesen Ordner gibt es nicht.
wall-pick-looking-for-pictures = Bilder werden gesucht…
wall-pick-no-jpeg-png-or-webp-pictures-here-or-in-its-subf = Keine JPEG-, PNG- oder WebP-Bilder hier oder eine Ebene tiefer in den Unterordnern.
wall-pick-find-by-name = Nach Name suchen…
wall-pick-pictures = { $count ->
        [one] 1 Bild
       *[other] { $count } Bilder
    }
wall-pick-pictures-inside = { $count ->
        [one] 1 Bild
       *[other] { $count } Bilder
    }, manche in { $folders ->
        [one] einem Ordner
       *[other] { $folders } Ordnern
    } darin

## Weather

weather-clear = Klar
weather-mostly-clear = Überwiegend klar
weather-partly-cloudy = Teilweise bewölkt
weather-overcast = Bedeckt
weather-fog = Nebel
weather-drizzle = Nieselregen
weather-freezing-drizzle = Gefrierender Nieselregen
weather-light-rain = Leichter Regen
weather-rain = Regen
weather-heavy-rain = Starker Regen
weather-freezing-rain = Gefrierender Regen
weather-light-snow = Leichter Schneefall
weather-snow = Schnee
weather-heavy-snow = Starker Schneefall
weather-snow-grains = Schneegriesel
weather-showers = Schauer
weather-heavy-showers = Starke Schauer
weather-snow-showers = Schneeschauer
weather-thunderstorm = Gewitter
weather-thunderstorm-with-hail = Gewitter mit Hagel
weather-cloudy = Bewölkt
weather-today = Heute
weather-choose-a-place-in-settings = Wähle einen Ort in den Einstellungen.
weather-reading-the-weather = Wetter wird gelesen…
weather-install-curl-to-look-up-places = Installiere curl, um Orte zu suchen.
weather-couldnt-reach-the-weather-service-check-the-conn = Der Wetterdienst war nicht erreichbar. Prüfe die Verbindung und versuche es noch einmal.
weather-couldnt-reach-the-weather-service = Der Wetterdienst war nicht erreichbar.
weather-install-curl-to-read-the-weather = Installiere curl, um das Wetter zu lesen.

## The weather pop-up

weather-ui-now = Jetzt
weather-ui-weather = Wetter
weather-ui-no-place-chosen = Kein Ort gewählt
weather-ui-refresh-now = Jetzt aktualisieren
weather-ui-weather-from-open-meteo = Wetter von Open-Meteo
weather-ui-feels-like = Gefühlt { $temp }
weather-ui-wind = Wind { $speed }
weather-ui-humidity = Luftfeuchte { $percent } %
weather-ui-couldnt-update = Aktualisieren fehlgeschlagen · zuletzt gelesen { $ago }
weather-ui-read-ago = Gelesen { $ago } · Open-Meteo
weather-ui-rain = Regen { $percent } %

## Starting up

wl-desktop = Desktop
wl-panel = Leiste
wl-dock = Dock
wl-pop-up = Pop-up
wl-notifications = Benachrichtigungen
wl-level = Pegel
wl-screen-dimming = Bildschirmabdunklung
wl-screen-corner = Bildschirmecke

## Settings

settings-system-user = Profil
settings-online-accounts = Online-Konten
settings-import-export = Import / Export
settings-wallpaper = Hintergrundbild
settings-appearance = Darstellung
settings-appearance-style-and-colors = Stil und Farben
settings-appearance-windows = Fenster
settings-applications = App-Farben
settings-network = Netzwerk
settings-sound = Ton
settings-panels = Leisten
settings-dock = Dock
settings-widgets = Widgets
settings-launcher = App-Starter
settings-notifications = Benachrichtigungen
settings-clipboard = Zwischenablage
settings-default-apps = Standard-Apps
settings-displays = Bildschirme
settings-idle-lock = Leerlauf und Sperre
settings-plugins = Plugins
settings-about = Über
settings-about-docs = Dokumentation
settings-about-report-a-problem = Problem melden
set-shortcuts-softcore-has-these-keys = Das sind die Tasten von Softcore. Ändere sie hier.
set-shortcuts-change = Ändern
set-shortcuts-press-the-new-keys = Drücke die neuen Tasten
set-shortcuts-with-key = Mit { $key }
set-shortcuts-hold-a-key-with-it = Halte { $key }, Strg oder Alt, während du die Taste drückst.
set-shortcuts-no-keys = Keine Tasten
set-shortcuts-keys-already-do = { $keys } wird schon verwendet für: { $what }
set-shortcuts-use-them-here = Hier verwenden
set-shortcuts-keyboard-key = Taste der Tastatur
settings-shortcuts = Tastenkürzel
settings-simple = Einfach
settings-advanced = Erweitert
settings-simple-folds-fine-controls-into-presets-advanced = Einfach fasst feine Regler zu Vorgaben zusammen. Erweitert zeigt jeden Regler.
settings-all-settings = Alle Einstellungen
settings-search-settings = Einstellungen durchsuchen
settings-pictures-and-drawings = Bilder und Zeichnungen
settings-launcher-icon = Symbol des App-Starters
settings-a-new-picture = Ein neues Bild
settings-speed = Geschwindigkeit
settings-takes = Dauer
settings-the-new-picture-replaces-the-old-at-once = Das neue Bild ersetzt das alte sofort.
settings-the-new-picture-fades-in-over-the-old = Das neue Bild blendet über dem alten ein.
settings-a-soft-edge-sweeps-across-left-to-right = Eine weiche Kante wischt von links nach rechts darüber.
settings-the-new-picture-comes-in-from-the-right-pushing = Das neue Bild kommt von rechts und schiebt das alte hinaus.
settings-the-new-picture-opens-from-the-middle-in-a-circl = Das neue Bild öffnet sich kreisförmig aus der Mitte.
settings-style = Stil
settings-retro = Retro
settings-glass-draws-the-shell-and-every-rivet-app-on-see = Glas zeichnet die Shell und die Rivetsoft-Apps auf durchsichtige Flächen über einer Unschärfe dessen, was dahinter liegt.
settings-warm-beige-with-beveled-buttons-and-title-bars = Warmes Beige mit abgeschrägten Schaltflächen und Titelleisten, die von Blau zu Petrol verlaufen, nach den Desktops der späten 90er.
settings-glass = Glas
settings-tint = Tönung
settings-reduce-transparency = Transparenz verringern
settings-glowing-buttons = Leuchtende Schaltflächen
settings-glowing-buttons-about = Hauptschaltflächen leuchten in deinem Akzent, wenn du auf sie zeigst, Löschen und Entfernen in Rot.
settings-retro-draws-the-shell-and-every-rivet-app-with-q = Retro zeichnet die Shell und die Rivetsoft-Apps mit dezenten Umrissen, harten Schatten und Überschriften auf Schildchen.
settings-retro-draws-the-shell-and-every-rivet-app-with-i = Retro zeichnet die Shell und die Rivetsoft-Apps mit Tintenumrissen, harten Schatten und Überschriften auf Schildchen.
settings-other-theme-colors = Weitere Themenfarben
settings-accent-only = Nur Akzent
settings-some = Etwas
settings-a-lot = Viel
settings-accent = Akzent
settings-everything-highlighted = Alles Hervorgehobene
settings-everything-else-highlighted = Alles andere Hervorgehobene
settings-secondary = Sekundär
settings-switches-and-quick-settings-that-are-on-the-memo = Eingeschaltete Schalter und Schnelleinstellungen, die Speicherleiste
settings-switches-and-quick-settings-that-are-on-the-memo-2 = Eingeschaltete Schalter und Schnelleinstellungen, die Speicherleiste, Schieberegler, das gewählte Element einer Liste
settings-tertiary = Tertiär
settings-notifications-the-battery-bar = Benachrichtigungen, die Akkuleiste
settings-notifications-the-battery-bar-running-app-dots-n = Benachrichtigungen, die Akkuleiste, Punkte laufender Apps, Aktuelle Wiedergabe
settings-not-used = Nicht verwendet
settings-not-on-a-panel = { $item } ist auf keiner Leiste. Füge es mit „Element hinzufügen“ hinzu, um seine Anzeige zu ändern.
settings-not-installed = { $name } (nicht installiert)
settings-install-in-rivet-manager = In Rivet Manager installieren
settings-update-rivets-colors = Rivets Farben aktualisieren
settings-updates-rivets-colors-in-matugen-and-recolors-th = Aktualisiert Rivets Farben in matugen und färbt den Desktop jetzt neu ein
settings-template-updated-remaking-the-colors-now = Vorlage aktualisiert. Die Farben werden jetzt neu erstellt.
settings-template-updated-the-colors-change-the-next-time = Vorlage aktualisiert. Die Farben ändern sich beim nächsten Lauf von matugen.
settings-this-theme-has-no-secondary-or-tertiary-color-so = Dieses Thema hat keine Sekundär- oder Tertiärfarbe, deshalb leitet Rivet sie vom Akzent ab.
settings-font = Schrift
settings-text-size = Textgröße
settings-like-the-desktop = Wie der Desktop
settings-like-the-desktop-name = Wie der Desktop ({ $name })
settings-small = Klein
settings-medium = Mittel
settings-large = Groß
settings-keep-a-history-of-what-you-copy = Einen Verlauf deiner Kopien behalten
settings-turning-this-off-forgets-every-copy-pinned-ones = Ausschalten vergisst jede Kopie, auch angeheftete.
settings-copies-to-keep = Behaltene Kopien
settings-pinned-copies-dont-count-toward-this = Angeheftete Kopien zählen nicht mit.
settings-keep-the-history-after-a-restart = Verlauf nach einem Neustart behalten
settings-its-saved-on-this-computer-readable-only-by-your = Er wird auf diesem Computer gespeichert und ist nur für dein Konto lesbar.
settings-add-the-clipboard-item-on-the-panels-page-or-typ = Füge das Element Zwischenablage auf der Seite Leisten hinzu oder tippe @clip im App-Starter.
settings-after-a-screenshot = Nach einem Bildschirmfoto
settings-show-a-notification = Benachrichtigung zeigen
settings-this-works-while-the-shell-shows-apps-notificati = Das funktioniert, solange die Shell die Benachrichtigungen der Apps zeigt.
settings-install-rivet-snip-to-edit-screenshots = Installiere Rivet Snip, um Bildschirmfotos zu bearbeiten.
settings-the-notification-goes-to-the-history-in-quick-se = Die Benachrichtigung landet im Verlauf der Schnelleinstellungen.
settings-show-apps-notifications = Benachrichtigungen der Apps zeigen
settings-past-notifications-stay-in-quick-settings = Frühere Benachrichtigungen bleiben in den Schnelleinstellungen.
settings-where = Wo
settings-by-the-panel = An der Leiste
settings-top-left = Oben links
settings-top-right = Oben rechts
settings-bottom-left = Unten links
settings-bottom-right = Unten rechts
settings-width = Breite
settings-narrow = Schmal
settings-wide = Breit
settings-stays = Bleibt
settings-stays-for = Bleibt für
settings-at-most = Höchstens
settings-on-screen =  auf dem Bildschirm
settings-apps-that-ask-for-their-own-time-keep-it-and-urg = Apps, die eine eigene Dauer wünschen, behalten sie, und dringende bleiben, bis du sie schließt.
settings-show-volume-and-brightness-as-they-change = Lautstärke und Helligkeit beim Ändern zeigen
settings-show-caps-lock-and-num-lock-turning-on-and-off = Ein- und Ausschalten von Caps Lock und Num Lock zeigen
settings-top = Oben
settings-middle = Mitte
settings-bottom = Unten
settings-size = Größe
settings-bar-color = Balkenfarbe
settings-like-sliders = Wie Schieberegler
settings-primary = Primär
settings-warmth = Wärme
settings-turn-night-light-on-in-quick-settings = Schalte das Nachtlicht in den Schnelleinstellungen ein.
settings-bind-these-in-your-compositors-settings = Belege diese in den Einstellungen deines Compositors.
settings-the-launcher = Der App-Starter
settings-quick-settings = Schnelleinstellungen
settings-volume = Lautstärke
settings-brightness = Helligkeit
settings-music-and-video = Musik und Video
settings-do-not-disturb = Nicht stören
settings-the-clipboard-history = Der Verlauf der Zwischenablage
settings-another-wallpaper = Ein anderes Hintergrundbild
settings-volume-up = Lauter
settings-volume-down = Leiser
settings-mute = Ton stummschalten
settings-brightness-up = Heller
settings-brightness-down = Dunkler
settings-play-pause = Abspielen oder pausieren
settings-next-track = Nächster Titel
settings-previous-track = Vorheriger Titel
settings-random-wallpaper = Zufälliges Hintergrundbild
settings-next-wallpaper = Nächstes Hintergrundbild
settings-previous-wallpaper = Vorheriges Hintergrundbild
settings-the-power-menu = Das Ein/Aus-Menü
settings-lock-the-screen = Bildschirm sperren
settings-show-the-dock = Das Dock zeigen
settings-icon-size = Symbolgröße
settings-pt =  pt
settings-hide = Ausblenden
settings-never = Nie
settings-auto-hide = Automatisch ausblenden
settings-smart-hide = Intelligent ausblenden
settings-the-dock-slides-away-until-you-move-the-pointer = Das Dock gleitet weg, bis du den Zeiger an den unteren Rand bewegst.
settings-the-dock-shows-on-an-empty-workspace-and-slides = Das Dock zeigt sich auf einer leeren Arbeitsfläche und gleitet weg, sobald sich ein Fenster öffnet.
settings-smart-hide-needs-niri-hyprland-or-mango-here-it = Intelligent ausblenden braucht niri, Hyprland oder mango; hier verhält es sich wie Automatisch ausblenden.
settings-keep-windows-clear-of-the-dock = Fenster vom Dock fernhalten
settings-a-dot-under-apps-with-windows-open = Ein Punkt unter Apps mit offenen Fenstern
settings-show-open-apps-that-arent-pinned = Offene, nicht angeheftete Apps zeigen
settings-downloads-and-trash-at-the-end = Downloads und Papierkorb am Ende
settings-unpin = Lösen
settings-move-right = Nach rechts verschieben
settings-move-right-2 = Nach rechts verschieben
settings-move-left = Nach links verschieben
settings-move-left-2 = Nach links verschieben
settings-find-an-app-to-pin = App zum Anheften suchen…
settings-pin = Anheften…
settings-pin-an-app = Eine App anheften
settings-none-yet = Noch keine
settings-side = Seite
settings-left = Links
settings-right = Rechts
settings-editing-shows-the-desktop-over-your-windows-drag = Beim Bearbeiten liegt der Desktop über deinen Fenstern. Zieh ein Widget, um es zu verschieben, und seine Ecke, um die Größe zu ändern.
settings-edit-widgets = Widgets bearbeiten
settings-reset-positions = Positionen zurücksetzen
settings-puts-the-widgets-back-at-their-own-sizes-on-the = Setzt die Widgets in ihrer eigenen Größe zurück, auf der oben gewählten Seite
settings-a-screen-of-widgets-that-opens-over-your-windows = Eine Fläche voller Widgets, die sich über deinen Fenstern öffnet: Apps, der Kalender, was gerade läuft und mehr.
settings-open-from-a-corner = Aus einer Ecke öffnen
settings-off = Aus
settings-edit-the-hud = HUD bearbeiten
settings-edit-image-opens-in = „Bild bearbeiten“ in der Benachrichtigung öffnet das Bild in { $name }.
settings-reset-the-hud = HUD zurücksetzen
settings-puts-back-the-widgets-a-new-setup-has-where-it-h = Stellt die Widgets einer neuen Einrichtung wieder her, an ihren Plätzen
settings-to-open-it-with-a-key-bind-this-in-your-composit = Um es mit einer Taste zu öffnen, belege dies in den Einstellungen deines Compositors.
settings-open-the-hud = HUD öffnen
settings-open-in = In { $name } öffnen
settings-the-weather-widget-has-no-place-yet = Das Wetter-Widget hat noch keinen Ort.
settings-weather-place-and-units = Ort und Einheiten für das Wetter
settings-a-panel-dock-widgets-and-wallpaper-for-wayland-d = Leiste, Dock, Widgets und Hintergrundbild für Wayland-Desktops.
settings-couldnt-save-the-style = Der Stil konnte nicht gespeichert werden: { $e }
# The Cursor card on Appearance: the choice that gives the cursors of the style chosen above.
settings-cursor-match-style = Wie der Stil
# Under a cursor theme that came with the computer rather than with Rivet or a plugin.
settings-cursor-system = System
# The cursor's size, beside a slider in pixels.
settings-cursor-size = Größe
settings-matugen-out-of-date = Rivets Farben in matugen sind veraltet. Aktualisiere sie, um alle Farben zu bekommen.
settings-couldnt-update-matugens-template = Die Vorlage von matugen konnte nicht aktualisiert werden: { $e }
settings-that-picture-couldnt-be-used = Dieses Bild ließ sich nicht verwenden: { $e }
settings-rivet-menu-icon = Symbol des Rivet-Menüs

## Settings: browser colors

set-browser-colors-chromium-chrome-brave-edge-and-helium-can-take-t = Chromium, Chrome, Brave, Edge und Helium können die Farbe des Themas übernehmen. Keiner davon ist installiert.
set-browser-colors-the-browser-changes-with-the-wallpaper-and-its-m = Der Browser ändert sich mit dem Hintergrundbild, und sein Menü sagt, dass er von deiner Organisation verwaltet wird.
set-browser-colors-allow = Erlauben
set-browser-colors-color = Farbe
set-browser-colors-windows = Fenster
set-browser-colors-accent = Akzent
set-browser-colors-shade = Abstufung
set-browser-colors-as-it-is = Unverändert
set-browser-colors-darker = Dunkler
set-browser-colors-the-browser-draws-its-toolbar-a-step-lighter-tha = Der Browser zeichnet seine Werkzeugleiste eine Stufe heller als sein Fenster, so bleibt die Werkzeugleiste dunkelgrau.
set-browser-colors-the-whole-browser-window-takes-the-accent-which = Das ganze Browserfenster nimmt den Akzent an, der bei den meisten Themen hell ist.
set-browser-colors-the-browser-takes-the-color-of-the-desktops-wind = Der Browser nimmt die Farbe der Fenster des Desktops an, ist also dunkel, wenn sie es sind, mit dem Akzent auf seinen Schaltflächen.
set-browser-colors-helium-keeps = Helium behält die Farbe der Fenster des Desktops, damit seine Tabs an der Seite nicht schwarz werden.
set-browser-colors-in-the-themes-color = { $browsers } in der Farbe des Themas
set-browser-colors-password-once = Rivet fragt einmal nach deinem Passwort, um die Farbe des Browsers setzen zu dürfen.
set-browser-colors-that-didnt-work = Das hat nicht geklappt: { $why }.
set-browser-colors-percent-darker = { $percent } % dunkler
set-browser-colors-percent-lighter = { $percent } % heller

## Settings: Burrow Bubble

set-burrow-page-burrow-bubble-is-a-server-you-host-yourself-pair = Burrow Bubble ist ein Server, den du selbst betreibst. Kopple diesen Computer damit, damit deine Rivetsoft-Apps auf jedem Gerät gleich sind.
set-burrow-page-save-your-desktop-setup-to-burrow-bubble-then-pu = Speichere deine Desktop-Einrichtung in Burrow Bubble und hol sie dir dann auf einen anderen Computer.
set-burrow-page-open-import-export = Import / Export öffnen
set-burrow-page-notes-calendar-bookmarks-edit-and-terminal-sync = Notes, Calendar, Bookmarks, Edit und Terminal synchronisieren, sobald sie installiert sind.
set-burrow-page-sync-is-off = Die Synchronisierung ist aus.
set-burrow-page-turn-each-apps-sync-on-or-off-in-its-preferences = Schalte die Synchronisierung jeder App in ihren Einstellungen oder in Rivet Manager ein oder aus.

## Settings: colors

set-colors-from-the-wallpaper = Aus dem Hintergrundbild
set-colors-a-palette = Eine Palette
set-colors-an-accent = Ein Akzent
set-colors-colors-come-from-the-wallpaper-in-the-shell-and = Die Farben kommen aus dem Hintergrundbild, in der Shell und in jeder App, die die Desktopfarben liest.
set-colors-a-ready-made-color-set-for-the-shell-and-every-r = Ein fertiger Farbsatz für die Shell und die Rivetsoft-Apps.
set-colors-light-or-dark-an-accent-and-a-surface-color-for = Hell oder dunkel, ein Akzent und eine Flächenfarbe, für die Shell und die Rivetsoft-Apps.
set-colors-base = Basis
set-colors-card = Karte
set-colors-panel = Leiste
set-colors-pop-up = Pop-up
set-colors-text = Text
set-colors-muted = Gedämpft
set-colors-primary = Primär
set-colors-secondary = Sekundär
set-colors-tertiary = Tertiär
set-colors-button = Schaltfläche
set-colors-make-colors-with-matugen-when-the-wallpaper-chan = Farben mit matugen erstellen, wenn sich das Hintergrundbild ändert
set-colors-make-colors-from-the-wallpaper = Farben aus dem Hintergrundbild erstellen
set-colors-the-shell-follows-the-colors-another-theme-tool = Die Shell folgt den Farben, die ein anderes Themenwerkzeug für den Desktop setzt.
set-colors-matugen-isnt-installed-so-no-colors-are-made-pic = Installiere matugen, um Farben aus dem Hintergrundbild zu erstellen, oder wähle eine Palette.
set-colors-light-or-dark = Hell oder dunkel
set-colors-dark = Dunkel
set-colors-light = Hell
set-colors-color-style = Farbstil
set-colors-scheme = Schema
set-colors-contrast = Kontrast
set-colors-lower-for-softer-colors-higher-for-stronger-ones = Niedriger für sanftere Farben, höher für kräftigere
set-colors-made-from = Erstellt aus
set-colors-the-shared-picture = Dem gemeinsamen Bild
set-colors-add-rivets-colors-to-matugen = Rivets Farben zu matugen hinzufügen
set-colors-follow-system = Wie das System
set-colors-accent = Akzent
set-colors-surface = Fläche
set-colors-tint-the-surface-with-the-accent = Die Fläche mit dem Akzent tönen
set-colors-any-color = Beliebige Farbe
set-colors-from-the-accent = Aus dem Akzent
set-colors-screens-picture = Bild von { $screen }
set-colors-screen-shows-the-shared-picture = { $screen } (zeigt das gemeinsame Bild)
set-colors-rivet-apps = Rivetsoft-Apps
set-colors-rivet-apps-then-change-color = Rivetsoft-Apps ändern dann ihre Farbe mit dem Hintergrundbild, wie der Rest des Desktops
set-colors-couldnt-update-matugens-config = Die Konfiguration von matugen konnte nicht aktualisiert werden: { $e }

## Settings: network and Bluetooth

set-connect-wi-fi = WLAN
set-connect-wi-fi-isnt-available-on-this-computer = WLAN ist auf diesem Computer nicht verfügbar.
set-connect-turn-wi-fi-on-to-see-networks = Schalte WLAN ein, um Netzwerke zu sehen.
set-connect-no-networks-found = Keine Netzwerke gefunden.
set-connect-looking-for-networks = Netzwerke werden gesucht…
set-connect-look-again = Erneut suchen
set-connect-disconnecting = Verbindung wird getrennt…
set-connect-connected = Verbunden
set-connect-connecting = Verbindung wird hergestellt…
set-connect-not-connected = Nicht verbunden
set-connect-no-cable-plugged-in = Kein Kabel eingesteckt
set-connect-ethernet = Ethernet
set-connect-disconnect = Trennen
set-connect-connect = Verbinden
set-connect-saved = Gespeichert
set-connect-secured = Gesichert
set-connect-open = Offen
set-connect-join = Beitreten
set-connect-forget = Vergessen
set-connect-forgets-the-password-so-joining-asks-for-it-agai = Vergisst das Passwort, beim Beitreten wird also wieder danach gefragt.
set-connect-password = Passwort
set-connect-cancel = Abbrechen
set-connect-no-bluetooth-adapter-was-found-on-this-computer = Auf diesem Computer wurde kein Bluetooth-Adapter gefunden.
set-connect-turn-bluetooth-on-to-see-devices = Schalte Bluetooth ein, um Geräte zu sehen.
set-connect-none-paired-yet-pair-one-from-the-devices-nearby = Noch keins gekoppelt. Kopple eins der Geräte in der Nähe.
set-connect-looking-for-devices = Geräte werden gesucht…
set-connect-none-found-make-the-device-discoverable-then-loo = Keins gefunden. Mach das Gerät sichtbar und suche dann noch einmal.
set-connect-looking = Suche läuft…
set-connect-pairing = Wird gekoppelt…
set-connect-pair = Koppeln
set-connect-removes-the-pairing-so-the-device-has-to-be-pair = Entfernt die Kopplung, das Gerät muss also neu gekoppelt werden.
set-connect-gbps = { $speed } Gb/s
set-connect-mbps = { $speed } Mb/s
set-connect-ethernet-device = Ethernet ({ $device })
set-net-details = Details
set-net-join-by-itself = Automatisch verbinden
set-net-metered = Getaktet
set-net-apps-that-check-hold-back-big-downloads-on-a-metered = Apps, die darauf achten, verschieben große Downloads bei einer getakteten Verbindung.
set-net-automatic = Automatisch
set-net-automatic-dhcp = Automatisch (DHCP)
set-net-manual = Manuell
set-net-off = Aus
set-net-yes = Ja
set-net-no = Nein
set-net-none = Keine
set-net-address = Adresse
set-net-gateway = Gateway
set-net-dns-servers = DNS-Server
set-net-from-the-network = Vom Netzwerk
set-net-proxy = Proxy
set-net-setup-address = Einrichtungsadresse
set-net-where-the-proxys-setup-file-is-empty-the-network-s = Die Adresse der Einrichtungsdatei des Proxys. Leer lassen, um die des Netzwerks zu verwenden.
set-net-apply = Anwenden
set-net-share = Teilen
set-net-close = Schließen
set-net-shows-a-code-a-phones-camera-reads-to-join = Zeigt einen Code, den die Kamera eines Telefons liest, um beizutreten.
set-net-code-to-join = Code zum Beitreten zu { $name }
set-net-point-a-phones-camera-at-the-code-to-join = Richte die Kamera eines Telefons auf den Code, um { $name } beizutreten.
set-net-join-another-network = Anderem Netzwerk beitreten
set-net-for-a-network-that-hides-its-name-or-signs-you-in = Für ein Netzwerk, das seinen Namen verbirgt oder dich mit einem Benutzernamen anmeldet.
set-net-network-name = Netzwerkname
set-net-security = Sicherheit
set-net-password-wpa3-only = Passwort, nur WPA3
set-net-enterprise = Enterprise
set-net-sign-in-with = Anmelden mit
set-net-a-certificate-tls = Einem Zertifikat (TLS)
set-net-password-sent-as = Passwort gesendet als
set-net-username = Benutzername
set-net-your-certificate = Dein Zertifikat
set-net-your-key = Dein Schlüssel
set-net-keys-password = Passwort des Schlüssels
set-net-networks-certificate = Zertifikat des Netzwerks
set-net-choose-a-file = Datei wählen
set-net-without-its-certificate-the-network-isnt-checked-bef = Ohne sein Zertifikat wird das Netzwerk nicht geprüft, bevor dein Passwort gesendet wird.
set-net-hotspot = Hotspot
set-net-8-characters-or-more = 8 Zeichen oder mehr
set-net-shares-this-computers-connection-wi-fi-leaves-its-ow = Teilt die Verbindung dieses Computers. WLAN verlässt sein eigenes Netzwerk, solange der Hotspot an ist.
set-bt-battery = Akku { $pct } %
set-bt-connect-by-itself = Automatisch verbinden
set-bt-the-device-connects-when-its-on-and-in-range = Das Gerät verbindet sich ohne Nachfrage, wenn es an und in Reichweite ist.
set-bt-does-name-show-code = Zeigt { $name } { $code }?
set-bt-dont-pair = Nicht koppeln
set-bt-type-code-on-name-then-press-enter = Gib { $code } auf { $name } ein und drücke dort die Eingabetaste.
set-bt-the-devices-pin = Die PIN des Geräts, oft 0000
set-bt-the-code-the-device-shows = Der Code, den das Gerät zeigt
set-bt-sound = Ton
set-bt-send-a-file = Datei senden
set-bt-install-bluez-obex-to-send-files = Installiere bluez-obex (auf manchen Systemen bluez-obexd), um Dateien zu senden.
set-bt-sending = Wird gesendet …
set-bt-sending-pct = Wird gesendet … { $pct } %
set-bt-sent = Gesendet.

## Settings: controls

set-controls-reset = Zurücksetzen
set-controls-copy = Kopieren

## Settings: default apps

set-default-apps-none-chosen = Keine gewählt
set-default-apps-every-app-that-opens-links-and-files-follows-the = Jede App, die Links und Dateien öffnet, folgt diesen, nicht nur die von Rivet.
set-default-apps-no-app-installed = Keine passende App installiert
set-default-apps-couldnt-change = Die Standard-App ({ $lower }) konnte nicht geändert werden: { $e }.

## Settings: screens

set-displays-changes-not-kept-the-screens-are-back-as-they-we = Änderungen nicht behalten. Die Bildschirme sind wieder wie vorher.
set-displays-keep-these-display-settings = Diese Bildschirmeinstellungen behalten?
set-displays-keep-within = Behalte die Änderungen nach dem Anwenden innerhalb von { $n } Sekunden, sonst werden sie rückgängig gemacht.
set-displays-go-back = Zurück
set-displays-keep = Behalten
set-displays-kept = Behalten.
set-displays-no-screens-found = Keine Bildschirme gefunden.
set-displays-arrangement = Anordnung
set-displays-off = Aus
set-displays-two-screens-overlap-drag-them-apart-then-apply = Zwei Bildschirme überlappen sich. Zieh sie auseinander und wende dann an.
set-displays-drag-each-screen-to-where-it-sits-on-your-desk-o = Zieh jeden Bildschirm dorthin, wo er auf deinem Schreibtisch steht, oder verschiebe ihn mit Alt und den Pfeiltasten.
set-displays-use-this-screen = Diesen Bildschirm verwenden
set-displays-your-only-active-screen-cant-be-turned-off = Dein einziger aktiver Bildschirm kann nicht ausgeschaltet werden
set-displays-resolution = Auflösung
set-displays-its-own = {"  "}(eigene)
set-displays-refresh-rate = Bildwiederholrate
set-displays-scale = Skalierung
set-displays-rotation = Drehung
set-displays-none = Keine
set-displays-variable-refresh-rate = Variable Bildwiederholrate
set-displays-matches-the-screen-to-the-apps-frame-rate-freesy = Passt den Bildschirm an die Bildrate der App an (FreeSync, G-Sync)
set-displays-apply = Anwenden
set-displays-reset = Zurücksetzen
set-displays-discard-unapplied-changes = Nicht angewendete Änderungen verwerfen
set-displays-set-them-in = Bildschirme lassen sich hier unter niri und Hyprland einstellen. Diese Sitzung läuft mit { $comp }, also stelle sie in den Einstellungen von { $comp } ein.
set-displays-goes-back-in = Wird in { $n } { $n ->
    [one] Sekunde
   *[other] Sekunden
} zurückgesetzt.
set-displays-screen-n = Bildschirm { $n }
set-displays-alt-and-arrows-move-it = Alt und die Pfeiltasten verschieben ihn
set-displays-looks-like = Wirkt wie { $w } × { $h }
set-displays-doesnt-include = { $file } bindet { $ours } noch nicht ein, also würde nichts von hier Eingestellte wirken.
set-displays-add-the-include = Das Include zu { $file } hinzufügen
set-displays-added-original-saved = Hinzugefügt. Das Original ist als { $file }.rivet-backup gespeichert.
set-displays-adds-one-line = Fügt am Ende von { $file } eine Zeile hinzu, nachdem eine Kopie davon gespeichert wurde.
set-displays-leave-the-screens-to = Bildschirme { $comp } überlassen
set-displays-stop-setting-screens-here = Bildschirme nicht mehr hier einstellen und sie wieder { $comp } überlassen
set-displays-sets-the-screens-again = { $comp } stellt die Bildschirme wieder ein.
set-displays-hz = { $hz } Hz
set-displays-hdr = HDR
set-displays-show-hdr = Diesen Bildschirm in HDR anzeigen
set-displays-hdr-unavailable = HDR ist nicht verfügbar: { $why }
set-displays-sdr-white = SDR-Weiß
set-displays-sdr-white-help = Wie hell Weiß, in Nits, in Fenstern ohne HDR ist. Üblich ist 203.
set-displays-color-profile = Farbprofil
set-displays-color-profiles = Farbprofile
set-displays-no-profile = Keines
set-displays-choose-profile = Profil wählen
set-displays-clear-profile = Entfernen
set-displays-profile-unused = Das Profil wird nicht verwendet: { $why }
set-displays-profile-path = Ein Profil mit Anführungszeichen im Pfad kann nicht verwendet werden. Benenne es um.
set-displays-turn-off = Bildschirme ausschalten
set-displays-turn-off-help = Eine Taste oder der Zeiger schaltet sie wieder ein.
set-night-schedule = Schaltet sich ein
set-night-by-hand = Von Hand
set-night-sunset-to-sunrise = Von Sonnenuntergang bis -aufgang
set-night-set-times = Feste Zeiten
set-night-place = Ort
set-night-choose-place = Ort wählen
set-night-change-place = Ort ändern
set-night-from = Von
set-night-until = Bis
set-night-other-program = { $program } läuft, deshalb überlässt das Nachtlicht ihm die Bildschirme.

## Settings: icons

set-icon-pick-icon-theme = Symbolthema
set-icon-pick-used-for-apps-in-the-dock-launcher-panels-and-tr = Wird für Apps im Dock, im App-Starter, in den Leisten und im Infobereich verwendet.
set-dynamic-icons-on = Symbole auf passenden Kacheln, in deinen Farben
set-dynamic-icons-hint = Wird zum Symbolthema für Rivetsoft-Apps sowie GTK- und Qt-Apps und ändert sich mit Hintergrundbild und Akzentfarbe.
set-dynamic-icons-shape = Form
set-dynamic-icons-finish = Oberfläche
set-dynamic-icons-strength = Stärke
set-dynamic-icons-tile-color = Kachelfarbe
set-dynamic-icons-app-icons = App-Symbole
set-dynamic-icons-folders-and-files = Ordner und Dateien
set-dynamic-icons-match-style = Wie der Stil
set-dynamic-icons-squircle = Superellipse
set-dynamic-icons-circle = Kreis
set-dynamic-icons-rounded = Abgerundet
set-dynamic-icons-square = Quadrat
set-dynamic-icons-block = Block
set-dynamic-icons-flat = Flach
set-dynamic-icons-shaded = Schattiert
set-dynamic-icons-lit-edge = Leuchtende Kante
set-dynamic-icons-raised = Erhaben
set-dynamic-icons-ink = Tinte
set-dynamic-icons-bevel = Abgeschrägt
set-dynamic-icons-accent = Akzentfarbe
set-dynamic-icons-apps-own-color = Eigene Farbe der App
set-dynamic-icons-ring = Ring
set-dynamic-icons-full-color = Vollfarbig
set-dynamic-icons-tinted = Getönt
set-dynamic-icons-on-tiles = Auf Kacheln
set-dynamic-icons-in-color = In Farbe

## Settings: Idle & Lock

set-idle-lock-never = Nie
set-idle-lock-1-minute = 1 Minute
set-idle-lock-1-hour = 1 Stunde
set-idle-lock-dim-the-screen = Bildschirm abdunkeln
set-idle-lock-lock = Sperren
set-idle-lock-turn-the-screens-off = Bildschirme ausschalten
set-idle-lock-suspend = Bereitschaft
set-idle-lock-nothing-happens-when-idle = Im Leerlauf passiert nichts.
set-idle-lock-let-rivet-shell-handle-idle = Rivet Shell den Leerlauf regeln lassen
set-idle-lock-each-step-counts-from-your-last-key-press-or-mou = Jeder Schritt zählt ab deinem letzten Tastendruck oder deiner letzten Mausbewegung. Laufende Videos und Wach bleiben halten sie auf.
set-idle-lock-timing = Zeitplan
set-idle-lock-not-while-music-or-a-video-plays = Nicht, während Musik oder ein Video läuft
set-idle-lock-any-player-that-shows-in-now-playing-counts = Jeder Player, der unter Aktuelle Wiedergabe erscheint, zählt.
set-idle-lock-lock-before-the-computer-sleeps = Sperren, bevor der Computer schläft
set-idle-lock-lock-with = Sperren mit
set-idle-lock-another-program = Anderem Programm
set-idle-lock-layout = Layout
set-idle-lock-shows = Zeigt
set-idle-lock-wallpaper = Hintergrundbild
set-idle-lock-message = Nachricht
set-idle-lock-back-at-2 = Um 2 zurück
set-idle-lock-these-follow-the-style-chosen-on-the-appearance = Diese folgen dem auf der Seite Darstellung gewählten Stil.
set-idle-lock-show-the-date = Datum zeigen
set-idle-lock-show-your-picture-and-name = Dein Bild und deinen Namen zeigen
set-idle-lock-show-the-battery = Akku zeigen
set-idle-lock-show-whats-playing = Zeigen, was gerade läuft
set-idle-lock-anyone-at-the-computer-can-pause-or-skip-it-with = Jeder am Computer kann es ohne Entsperren anhalten oder überspringen.
set-idle-lock-show-suspend-restart-and-shut-down-buttons = Schaltflächen für Bereitschaft, Neu starten und Ausschalten zeigen
set-idle-lock-blur-the-wallpaper = Hintergrundbild weichzeichnen
set-idle-lock-darken-the-wallpaper = Hintergrundbild abdunkeln
set-idle-lock-shown-on-the-lock-screen-and-the-login-screen-su = Wird auf dem Sperrbildschirm und dem Anmeldebildschirm gezeigt, etwa wen man anrufen soll, wenn dieser Computer gefunden wird.
set-idle-lock-try-it = Ausprobieren
set-idle-lock-shows-the-lock-screen-without-locking-anything-p = Zeigt den Sperrbildschirm, ohne etwas zu sperren. Drücke Esc zum Verlassen.
set-idle-lock-command = Befehl
set-idle-lock-use-a-locker-that-stays-open-until-you-unlock-sw = Nimm ein Sperrprogramm, das offen bleibt, bis du entsperrst (swaylock ohne -f).
set-idle-lock-ask-for-the-password-when-an-app-needs-administr = Nach dem Passwort fragen, wenn eine App Administratorrechte braucht
set-idle-lock-if-another-password-prompt-is-already-running-it = Läuft schon eine andere Passwortabfrage, fragt stattdessen diese.
set-idle-lock-bind-this-in-your-compositors-settings = Belege dies in den Einstellungen deines Compositors.
set-idle-lock-lock-the-screen = Bildschirm sperren
set-idle-lock-loginctl-lock-session-does-the-same-while-the-sh = loginctl lock-session tut dasselbe, solange die Shell läuft.
set-idle-lock-also-running = { $d } läuft auch, also würde jeder Schritt doppelt passieren. Beende { $d } oder schalte dies aus und lass { $d } den Leerlauf regeln.
set-idle-lock-seconds = { $n } Sekunden
set-idle-lock-min-s = { $min } min { $s } s
set-idle-lock-minutes = { $n } Minuten
set-idle-lock-hours = { $n } Stunden
set-idle-lock-at-min = { $n } min
set-idle-lock-at-s = { $n } s
set-idle-lock-step-at = nach { $time } { $step ->
    [dim] abdunkeln
    [lock] sperren
    [off] den Bildschirm ausschalten
   *[suspend] in Bereitschaft gehen
}
set-idle-lock-timing-sentence = { $steps }.

## Settings: panel items' options

set-item-opts-the-launchers-symbol = Das Symbol des App-Starters
set-item-opts-the-rivet-menus-symbol-and-the-items-width = Das Symbol des Rivet-Menüs und die Breite des Elements
set-item-opts-how-the-clock-shows = Wie die Uhr angezeigt wird
set-item-opts-how-the-workspaces-show = Wie die Arbeitsflächen angezeigt werden
set-item-opts-what-the-ai-item-reads-and-shows = Was das KI-Element liest und zeigt
set-item-opts-the-weathers-place-and-units = Ort und Einheiten für das Wetter
set-item-opts-how-apps-tray-icons-show = Wie die Symbole der Apps im Infobereich angezeigt werden
set-item-opts-what-the-dock-item-shows = Was das Dock-Element zeigt
set-item-opts-what-now-playing-shows-and-does = Was Aktuelle Wiedergabe zeigt und tut
set-item-opts-how-the-volume-shows = Wie die Lautstärke angezeigt wird
set-item-opts-how-the-brightness-shows = Wie die Helligkeit angezeigt wird
set-item-opts-how-the-battery-shows = Wie der Akku angezeigt wird
set-item-opts-how-the-power-menu-shows = Wie das Ein/Aus-Menü angezeigt wird
set-item-opts-the-quick-settings-symbol = Das Symbol der Schnelleinstellungen
set-item-opts-options = Optionen
set-item-opts-item-options = Elementoptionen
set-item-opts-icon = Symbol
set-item-opts-colored = Farbig
set-item-opts-solid = Einfarbig
set-item-opts-highlight = Hervorhebung
set-item-opts-solid-draws-the-icon-in-the-panels-text-color-hi = Einfarbig zeichnet das Symbol in der Textfarbe der Leiste. Hervorhebung zeichnet es in der Akzentfarbe.
set-item-opts-icons = Symbole
set-item-opts-solid-draws-icons-in-the-panels-text-color-highl = Einfarbig zeichnet Symbole in der Textfarbe der Leiste. Hervorhebung zeichnet sie in der Akzentfarbe.
set-item-opts-shows = Zeigt
set-item-opts-show-passive-icons = Passive Symbole zeigen
set-item-opts-icons-for-apps-with-nothing-to-tell-you-right-no = Symbole von Apps, die dir gerade nichts mitzuteilen haben
set-item-opts-some-older-apps-icons-only-show-if-xembed-sni-pr = Die Symbole mancher älterer Apps erscheinen nur, wenn xembed-sni-proxy installiert ist.
set-item-opts-open-apps-too = Auch offene Apps
set-item-opts-after-the-pinned-ones = Nach den angehefteten
set-item-opts-a-dot-under-open-apps = Ein Punkt unter offenen Apps
set-item-opts-shows-the-docks-apps-pinning-or-moving-one-here = Zeigt die Apps des Docks. Hier eine anzuheften oder zu verschieben ändert auch das Dock.
set-item-opts-behavior = Verhalten
set-item-opts-scroll-to-change-the-volume = Scrollen ändert die Lautstärke
set-item-opts-over-the-item-in-steps-of-5 = Über dem Element, in 5-%-Schritten
set-item-opts-click-to-mute-or-unmute-the-volume-slider-is-in = Klicken schaltet stumm oder laut. Der Lautstärkeregler ist in den Schnelleinstellungen.
set-item-opts-scroll-to-change-the-brightness = Scrollen ändert die Helligkeit
set-item-opts-over-the-item = Über dem Element
set-item-opts-shows-only-on-screens-with-adjustable-brightness = Erscheint nur auf Bildschirmen mit einstellbarer Helligkeit, etwa dem eines Laptops.
set-item-opts-shows-as = Sieht so aus:  { $text }
set-item-opts-hide-while-charged = Ausblenden, wenn geladen
set-item-opts-hidden-when-plugged-in-and-full = Ausgeblendet, wenn eingesteckt und voll
set-item-opts-turns-red-at-15-when-not-charging = Wird bei 15 % rot, wenn nicht geladen wird.
set-item-opts-symbol = Symbol
set-item-opts-panel-item-options = Optionen des Leistenelements
set-item-opts-your-systems-logo-or-the-grid-if-the-icon-theme = Das Logo deines Systems oder das Raster, wenn das Symbolthema keins hat.
set-item-opts-choose = Wählen…
set-item-opts-icon-name-or-picture = Symbolname oder Bild
set-item-opts-an-icon-name-such-as-start-here-or-a-picture-it = Ein Symbolname wie start-here oder ein Bild. Es behält seine eigenen Farben.
set-item-opts-your-systems-logo-or-the-rivet-if-the-icon-theme = Das Logo deines Systems oder die Niete, wenn das Symbolthema keins hat.
set-item-opts-widest = Höchstbreite
set-item-opts-pt =  pt
set-item-opts-menus-that-dont-fit-go-under = Menüs, die nicht passen, kommen unter ».
set-item-opts-format = Format
set-item-opts-custom = Eigenes
set-item-opts-clock-format = Uhrformat
set-item-opts-h-hour-i-m-p-12-hour-m-minute-a-day-b-month-d-da = %H Stunde  ·  %-I:%M %p 12 Stunden  ·  %M Minute  ·  %a Tag  ·  %b Monat  ·  %-d Datum  ·  %Y Jahr
set-item-opts-not-a-pattern-the-clock-can-show = Kein Muster, das die Uhr anzeigen kann
set-item-opts-cover = Cover
set-item-opts-the-players-icon-when-a-track-has-none = Das Symbol des Players, wenn ein Titel keins hat
set-item-opts-progress-line = Fortschrittslinie
set-item-opts-previous-and-next-buttons = Schaltflächen für vorherigen und nächsten Titel
set-item-opts-visualizer = Visualisierung
set-item-opts-bars-that-move-with-the-sound = Balken, die sich mit dem Ton bewegen
set-item-opts-install-pw-record-part-of-pipewire-to-show-a-vis = Installiere pw-record (Teil von PipeWire), um eine Visualisierung zu zeigen.
set-item-opts-hide-while-paused = Ausblenden, wenn angehalten
set-item-opts-click = Klick
set-item-opts-opens-the-player = Öffnet den Player
set-item-opts-plays-or-pauses = Spielt ab oder hält an
set-item-opts-a-middle-click-always-plays-or-pauses = Ein Mittelklick spielt immer ab oder hält an.
set-item-opts-scroll = Scrollen
set-item-opts-indicator = Anzeige
set-item-opts-each-shows-its = Jede zeigt ihren
set-item-opts-name = Namen
set-item-opts-number = Nummer
set-item-opts-workspaces-without-a-name-show-their-number = Arbeitsflächen ohne Namen zeigen ihre Nummer.
set-item-opts-hide-empty-workspaces = Leere Arbeitsflächen ausblenden
set-item-opts-the-one-youre-on-always-shows = Die, auf der du bist, wird immer gezeigt
set-item-opts-scroll-to-switch = Scrollen zum Wechseln
set-item-opts-one-workspace-per-step = Eine Arbeitsfläche pro Schritt
set-item-opts-menu-layout = Menülayout
set-item-opts-a-list-under-the-item = Eine Liste unter dem Element.
set-item-opts-a-dialog-in-the-middle-of-the-screen = Ein Dialog in der Mitte des Bildschirms, mit deinem Namen und einer Zeile zu jeder Aktion.
set-item-opts-restart-and-shut-down-count-down = Abmelden fragt vorher. Neu starten und Ausschalten zählen 30 Sekunden herunter.
set-item-opts-a-compact-row-of-symbols-under-the-item = Eine kompakte Reihe von Symbolen unter dem Element.
set-item-opts-ask-before-leaving = Vor dem Verlassen fragen
set-item-opts-log-out-restart-and-shut-down-need-a-second-clic = Abmelden, Neu starten und Ausschalten brauchen einen zweiten Klick
set-item-opts-read-the-usage-of = Nutzung lesen von
set-item-opts-hermes-agent = Hermes Agent
set-item-opts-its-last-7-days-when-its-installed = Seine letzten 7 Tage, wenn er installiert ist.
set-item-opts-the-panel-shows = Die Leiste zeigt
set-item-opts-used = Verbraucht
set-item-opts-left = Übrig
set-item-opts-unpin-all = Alle lösen
set-item-opts-with-none-pinned-show = Wenn keins angeheftet ist, zeigen:
set-item-opts-pin-limits-from-the-items-popup-with-none-pinned = Hefte Limits im Pop-up des Elements an. Wenn keins angeheftet ist, zeigen:
set-item-opts-the-most-used-limit = Das am meisten genutzte Limit
set-item-opts-with-none-pinned-show-2 = Wenn keins angeheftet ist, zeigen
set-item-opts-pinned-limits-first = Zuerst { $n } { $n ->
    [one] angeheftetes Limit
   *[other] angeheftete Limits
}
set-item-opts-keys-go-in = Schlüssel für OpenRouter und DeepSeek gehören in { $file }.
set-item-opts-most-used-limit = Das am meisten genutzte Limit von { $provider }

## Settings: the launcher

set-launcher-apps-as = Apps als
set-launcher-grid = Raster
set-launcher-list = Liste
set-launcher-opens = Öffnet
set-launcher-in-the-middle = In der Mitte
set-launcher-from-the-panel = Von der Leiste
set-launcher-size = Größe
set-launcher-small = Klein
set-launcher-medium = Mittel
set-launcher-large = Groß
set-launcher-icons = Symbole
set-launcher-pt =  pt
set-launcher-from-the-size = Aus der Größe
set-launcher-rows = Zeilen
set-launcher-fewer-show-when-the-screen-is-too-short-for-them = Ist der Bildschirm zu niedrig, werden weniger gezeigt.
set-launcher-columns = Spalten
set-launcher-mark-flatpak-snap-and-appimage-apps = Flatpak-, Snap- und AppImage-Apps kennzeichnen
set-launcher-opens-from-the-panel-you-clicked-opened-with-a-k = Öffnet sich an der Leiste, auf die du geklickt hast. Mit einer Taste geöffnet, kommt er von der ersten Leiste.
set-launcher-font = Schrift
set-launcher-the-rest-of-the-shell-uses-the-font-set-in-appea = Der Rest der Shell nutzt die unter Darstellung eingestellte Schrift.
set-launcher-show-favorites-above-the-apps = Favoriten über den Apps zeigen
set-launcher-in-the-launcher-press-ctrl-d-on-an-app-right-cli = Drücke im App-Starter Ctrl+D auf einer App, klicke sie mit rechts an oder klicke ihren Stern, um sie hinzuzufügen.
set-launcher-answer-sums = Rechnungen beantworten
set-launcher-type-12-4-or-3-5-2-then-press-enter-to-copy-the = Tippe 12*4 oder (3+5)/2 und drücke dann Enter, um das Ergebnis zu kopieren.
set-launcher-dim-the-screen = Bildschirm abdunkeln
set-launcher-only-when-the-launcher-opens-in-the-middle = Nur wenn sich der App-Starter in der Mitte öffnet.
set-launcher-bind-this-in-your-compositors-settings = Belege dies in den Einstellungen deines Compositors.
set-launcher-open-the-launcher = App-Starter öffnen
set-launcher-show = Einblenden
set-launcher-show-app = { $name } einblenden
set-launcher-find-an-app-to-hide = App zum Ausblenden suchen…
set-launcher-hide = Ausblenden…
set-launcher-hide-an-app = Eine App ausblenden
set-launcher-or-right-click-an-app-in-the-launcher = Oder im Starter mit rechts auf eine App klicken.
set-launcher-find-files = Dateien nach Name und Inhalt finden
set-launcher-find-looks-in = Sucht in Dokumente, Schreibtisch, Downloads und deinen Rivet-Notes-Vaults; was dabei gelesen wird, bleibt auf diesem Computer.
set-launcher-find-also = Auch suchen in
set-launcher-find-leave-out = Auslassen
set-launcher-find-add-folder = Ordner hinzufügen…
set-launcher-find-leave-out-folder = Ordner auslassen…
set-launcher-find-remove-folder = { $folder } entfernen
set-launcher-find-add-folder-title = Ordner zum Durchsuchen
set-launcher-find-leave-out-title = Ordner zum Auslassen
set-launcher-find-rebuild = Index neu aufbauen
set-launcher-find-reading = Dateien werden gelesen: noch { $left }
set-launcher-find-on-battery = Pausiert im Akkubetrieb
set-launcher-find-busy = Pausiert, solange der Computer ausgelastet ist
set-launcher-find-full = Der Index ist voll ({ $size }): Neue Dateien werden nur nach Name gefunden.
set-launcher-find-ready = { $files ->
        [one] 1 Datei
       *[other] { $files } Dateien
    } im Index, { $size }

## Settings: panel and dock look

set-look-opts-accents = Akzente
set-look-opts-containers = Container
set-look-opts-surfaces = Flächen
set-look-opts-other = Sonstiges
set-look-opts-shape = Form
set-look-opts-corners = Ecken
set-look-opts-pt =  pt
set-look-opts-opacity = Deckkraft
set-look-opts-outline = Umriss
set-look-opts-turned-off-under-borders = Unter Rahmen ausgeschaltet.
set-look-opts-always-on-in-retro = In Retro immer an.
set-look-opts-on = An
set-look-opts-off = Aus
set-look-opts-popups = Pop-ups
set-look-opts-float = Schwebend
set-look-opts-attached = Angedockt
set-look-opts-whether-menus-and-popups-float-off-the-panel-or = Ob Menüs und Pop-ups frei neben der Leiste schweben oder an ihr hängen
set-look-opts-color = Farbe
set-look-opts-background = Hintergrund
set-look-opts-tint = Tönung
set-look-opts-how-much-of-the-background-color-the-surface-tak = Wie viel von der Hintergrundfarbe die Fläche annimmt
set-look-opts-highlight = Hervorhebung
set-look-opts-reset-all = Alle zurücksetzen
set-look-opts-look = Aussehen
set-look-opts-every-panel-and-the-dock-use-this-look-unless-yo = Jede Leiste und das Dock nutzen dieses Aussehen, außer du gibst einer auf ihrer Seite ein eigenes.
set-look-opts-every-row-back-to = Jede Zeile zurück auf { $parent }
set-look-opts-colors = Farben
set-look-opts-default = Standard
set-look-opts-blur-whats-behind-them = Weichzeichnen, was dahinter liegt
set-look-opts-when-theyre-see-through-on-compositors-that-can = Wenn sie durchsichtig sind, auf Compositoren, die weichzeichnen können, etwa Softcore.
set-look-opts-outlines = Umrisse
set-look-opts-panels-and-the-dock-pop-ups-and-menus-and-window = Leisten und das Dock, Pop-ups und Menüs sowie Fenster unter Softcore.
set-look-opts-panels = Leisten
set-look-opts-panels-and-the-dock = Leisten und das Dock.
set-look-opts-popups-and-menus = Pop-ups und Menüs
set-look-opts-quick-settings-the-launcher-notifications-and-th = Auch Schnelleinstellungen, der App-Starter, Benachrichtigungen und die Anzeige von Lautstärke und Helligkeit.
set-look-opts-windows = Fenster
set-look-opts-light-that-follows-the-pointer = Licht, das dem Zeiger folgt
set-look-opts-on-the-panels = Auf den Leisten
set-look-opts-a-sweep-now-and-then = Ab und zu ein Lichtstreif
set-look-opts-rests-on-battery-and-in-full-screen = Ruht im Akkubetrieb und im Vollbild
set-look-opts-popups-open = Pop-ups öffnen sich
set-look-opts-spring-strength = Stärke der Federung
set-look-opts-still-with-animations-off = Ruhig, wenn Animationen aus sind
set-look-opts-in-retro-the-ink-line-round-each-window-modern-w = In Retro die Tintenlinie um jedes Fenster. Fenster in Modern behalten ihren Rahmen.
set-look-opts-starts-from-appearance-what-you-change-here-appl = Geht von Darstellung aus. Was du hier änderst, gilt nur für das Dock.
set-look-opts-appearance = Darstellung
set-look-opts-starts-from-appearance-what-you-change-here-appl-2 = Geht von Darstellung aus. Was du hier änderst, gilt nur für Benachrichtigungen.
set-look-opts-size = Größe
set-look-opts-edge-to-edge-panels-have-square-corners = Randlose Leisten haben eckige Ecken.
set-look-opts-size-and-spacing = Größe und Abstände
set-look-opts-font = Schrift
set-look-opts-width = Breite
set-look-opts-height = Höhe
set-look-opts-width-or-height = Breite oder Höhe
set-look-opts-symbols-and-text-keep-their-size = Symbole und Text behalten ihre Größe.
set-look-opts-between-items = Zwischen Elementen
set-look-opts-from-the-screens-edge = Vom Bildschirmrand
set-look-opts-how-far-the-panel-floats-from-the-screens-edges = Wie weit die Leiste von den Bildschirmrändern entfernt schwebt
set-look-opts-edge-to-edge-panels-sit-on-the-edge = Randlose Leisten liegen direkt am Rand
set-look-opts-space-before-windows = Abstand zu Fenstern
set-look-opts-starts-from-appearance-what-you-change-here-appl-3 = Geht von Darstellung aus. Was du hier änderst, gilt nur für diese Leiste.
set-look-opts-back-to = Zurück auf { $parent }: { $shows }
set-look-opts-float-under = Unter { $pct } % Deckkraft schwebend.
set-look-opts-radius-pt = { $n } pt

## Settings: pages

set-nav-your-picture-and-the-place-the-weather-is-for = Dein Konto und dein Wetterstandort
set-nav-accounts-every-rivet-app-can-use = Konten, die die Rivetsoft-Apps nutzen können
set-nav-your-own-server-and-what-the-apps-sync-with-it = Dein eigener Server und was die Apps damit synchronisieren
set-nav-your-setup-as-a-profile-export-it-import-one-or = Deine Einrichtung als Datei: exportieren, eine importieren oder auf Burrow Bubble aufbewahren
set-nav-the-desktop-picture-and-how-a-new-one-appears = Das Desktopbild und wie ein neues erscheint
set-nav-colors-text-and-the-look-of-panels-and-windows = Farben, Text und das Aussehen von Leisten und Fenstern
set-nav-other-apps-that-take-the-themes-colors = Andere Apps, die die Farben des Themas übernehmen
set-nav-wired-connections-and-wi-fi-networks-to-join-or = Kabelverbindungen und WLAN-Netzwerke zum Beitreten oder Vergessen
set-nav-devices-to-pair-connect-and-forget = Geräte zum Koppeln, Verbinden und Vergessen
set-nav-vpn-connections-tailscale-and-zerotier = VPN-Verbindungen, Tailscale und ZeroTier
set-nav-where-sound-plays-and-records-and-how-loud-each = Wo Ton spielt und aufnimmt und wie laut jede App ist
set-nav-the-bars-along-the-screens-edges-and-the-items-o = Die Leisten an den Bildschirmrändern und die Elemente darauf
set-nav-pinned-and-open-apps-along-the-bottom = Angeheftete und offene Apps am unteren Rand
set-nav-widgets-on-the-desktop = Widgets auf dem Desktop
set-nav-how-the-launcher-looks-and-what-it-answers-as-yo = Wie der App-Starter aussieht und was er beim Tippen beantwortet
set-nav-notifications-on-screen-volume-and-brightness-an = Benachrichtigungen sowie Lautstärke und Helligkeit auf dem Bildschirm
set-nav-resolution-scale-rotation-and-arrangement-of-eac = Auflösung, Skalierung, Anordnung und Nachtlicht
set-nav-what-happens-when-the-computer-is-idle-and-the-l = Was im Leerlauf des Computers passiert, und der Sperrbildschirm
set-nav-what-you-copied-lately-to-copy-again = Was du zuletzt kopiert hast, zum erneuten Kopieren
set-nav-the-apps-that-open-links-folders-and-each-kind-o = Die Apps, die Links, Ordner und jede Dateiart öffnen
set-nav-plugins-that-add-to-the-shell-and-commands-that = Plugins, die die Shell erweitern, und Befehle, die bei Ereignissen laufen
set-nav-the-compositors-windows-columns-keyboard-pointer = Wie Softcore Fenster anordnet, dazu Tastatur, Zeiger und Tasten
set-nav-settings = Einstellungen
settings-window-title = Einstellungen von Rivet Shell

## Settings: palettes

set-palette-pick-all = Alle
set-palette-pick-dark = Dunkel
set-palette-pick-light = Hell
set-palette-pick-none = Keine
set-palette-pick-the-accent-above = Der Akzent oben

## Settings: the panel editor

set-panel-editor-not-attached = Nicht angehängt
set-panel-editor-every-screen = jeder Bildschirm
set-panel-editor-new-panel = Neue Leiste
set-panel-editor-new-panel-2 = +  Neue Leiste
set-panel-editor-adds-a-panel-along-the-bottom-of-the-screen = Fügt eine Leiste am unteren Bildschirmrand hinzu
set-panel-editor-close = Schließen
set-panel-editor-no-panels-add-one-to-put-the-clock-the-launcher = Keine Leisten. Füge eine hinzu, um die Uhr, den App-Starter und den Rest an einen Bildschirmrand zu setzen.
set-panel-editor-show-the-handle = Griff zeigen
set-panel-editor-shows-past-the-panel-while-the-sub-panel-is-roll = Erscheint neben der Leiste, solange die Unterleiste eingerollt ist, und markiert, wo der ruhende Zeiger sie öffnet.
set-panel-editor-shape = Form
set-panel-editor-length = Länge
set-panel-editor-pt =  pt
set-panel-editor-thickness = Stärke
set-panel-editor-placed = Platziert
set-panel-editor-top = Oben
set-panel-editor-middle = Mitte
set-panel-editor-bottom = Unten
set-panel-editor-left = Links
set-panel-editor-center = Mitte
set-panel-editor-right = Rechts
set-panel-editor-from-the-panel = Von der Leiste
set-panel-editor-how-far-from-the-panels-bar-it-sits-below-zero-i = Wie weit sie von der Leiste entfernt sitzt. Unter null liegt sie über dem Rand der Leiste.
set-panel-editor-opacity = Deckkraft
set-panel-editor-color = Farbe
set-panel-editor-name = Name
set-panel-editor-attached-to = Angehängt an
set-panel-editor-position = Position
set-panel-editor-floating = Schwebend
set-panel-editor-edge-to-edge = Randlos
set-panel-editor-islands = Inseln
set-panel-editor-each-group-floats-as-its-own-pill-and-clicks-bet = Jede Gruppe schwebt als eigene Pille, und Klicks dazwischen erreichen deine Fenster.
set-panel-editor-screen = Bildschirm
set-panel-editor-every-screen-2 = Jeder Bildschirm
set-panel-editor-fit = Anpassen
set-panel-editor-as-long-as-its-items-need = So lang, wie ihre Elemente brauchen
set-panel-editor-hide = Ausblenden
set-panel-editor-never = Nie
set-panel-editor-auto-hide = Automatisch ausblenden
set-panel-editor-smart-hide = Intelligent ausblenden
set-panel-editor-this-sub-panel-isnt-attached-to-a-panel-so-it-do = Diese Unterleiste hängt an keiner Leiste und wird daher nicht gezeigt. Wähle eine, um sie zurückzuholen.
set-panel-editor-opening = Öffnen
set-panel-editor-when-opened = Nach dem Öffnen
set-panel-editor-rolls-back-up = Rollt sich wieder ein
set-panel-editor-stays-open = Bleibt offen
set-panel-editor-rolls-up-after = Rollt sich ein nach
set-panel-editor-how-long-it-stays-once-the-pointer-leaves-it = Wie lange sie bleibt, wenn der Zeiger sie verlässt
set-panel-editor-how-much-of = Wie viel { $side ->
    [height] der Bildschirmhöhe
   *[width] der Bildschirmbreite
} die Leiste einnimmt
set-panel-editor-it-stays-open-keeping-its-room-from-windows-unti = Sie bleibt offen und hält ihren Platz von Fenstern frei, bis ihre Schaltfläche oder ihre Taste sie schließt.
set-panel-editor-pause-on-that-edge-of-the-panel-or-on-the-small = Verweile an diesem Rand der Leiste oder auf dem kleinen Griff daneben
set-panel-editor-join-it-to-the-panel-like-a-drawer-pulled-out-of = An die Leiste hängen, wie eine aus ihr gezogene Schublade
set-panel-editor-match-the-panels-length-and-place = Länge und Platz der Leiste übernehmen
set-panel-editor-key = Taste
set-panel-editor-bind-this-in-your-compositors-settings = Belege dies in den Einstellungen deines Compositors.
set-panel-editor-open-or-close-it = Öffnen oder schließen
set-panel-editor-open-when-the-pointer-pauses = Öffnen, wenn der Zeiger { $edge ->
    [top] unter
    [bottom] über
    [left] rechts neben
   *[right] links neben
} der Leiste verweilt
set-panel-editor-smart-hide-needs-niri-hyprland-or-mango-here-it = Intelligent ausblenden braucht niri, Hyprland oder mango; hier verhält es sich wie Automatisch ausblenden.
set-panel-editor-smart-hide-about = Die Leiste zeigt sich auf einer leeren Arbeitsfläche und gleitet weg, sobald sich ein Fenster öffnet. Der { $edge ->
    [top] obere
    [bottom] untere
    [left] linke
   *[right] rechte
} Rand holt sie zurück.
set-panel-editor-add-sub-panel = Unterleiste hinzufügen
set-panel-editor-a-panel-that-rolls-out-from-under-this-one-when = Eine Leiste, die unter dieser hervorrollt, wenn du sie brauchst
set-panel-editor-duplicate = Duplizieren
set-panel-editor-move-earlier = Nach vorn
set-panel-editor-panels-on-the-same-edge-stack-earlier-ones-sit-c = Leisten am selben Rand stapeln sich; frühere liegen näher am Rand
set-panel-editor-move-later = Nach hinten
set-panel-editor-remove-sub-panel = Unterleiste entfernen
set-panel-editor-remove-panel = Leiste entfernen
set-panel-editor-items = Elemente
set-panel-editor-drag-to-reorder-or-move-between-zones = Ziehen zum Umsortieren oder Verschieben zwischen Bereichen
set-panel-editor-opens-this-sub-panel = Öffnet diese Unterleiste
set-panel-editor-not-part-of-the-shell-yet = Noch nicht Teil der Shell
set-panel-editor-remove-from-the-panel = Von der Leiste entfernen
set-panel-editor-width-drag-or-click-to-type-a-value = Breite: ziehen oder klicken, um einen Wert einzugeben
set-panel-editor-put-in-a-group = In eine Gruppe legen
set-panel-editor-anchored-in-the-middle = In der Mitte verankert
set-panel-editor-anchor-in-the-middle = In der Mitte verankern
set-panel-editor-anchor-item = { $item } verankern
set-panel-editor-new-group = Neue Gruppe
set-panel-editor-remove-from-group = Aus Gruppe entfernen
set-panel-editor-remove-item = { $item } von der Leiste entfernen
set-panel-editor-empty-drop-items-here = Leer · Elemente hierher ziehen
set-panel-editor-add-item = +  Element hinzufügen
set-panel-editor-added = Hinzugefügt
set-panel-editor-opens-this-sub-panel-right-click-it-to-keep-the = Öffnet diese Unterleiste. Klicke mit rechts, damit die Unterleiste offen bleibt.
set-panel-editor-a-plugin = Ein Plugin
set-panel-editor-items-that-dont-fit-are-hidden-from-the-middle-o = Elemente, die nicht passen, werden von der Mitte nach außen ausgeblendet.
set-panel-editor-none = Keine
set-panel-editor-shade = Abstufung
set-panel-editor-hue = Farbton
set-panel-editor-hex-code = Hex-Code
set-panel-editor-to-make-a-group-point-at-an-item-above-and-click = Um eine Gruppe zu bilden, zeige oben auf ein Element und klicke seinen Ring an.
set-panel-editor-to-move-an-item-to-another-group-click-its-numbe = Um ein Element in eine andere Gruppe zu verschieben, klicke seine Nummer in der Liste oben an.
set-panel-editor-groups-that-touch-fuse-into-one-shape = Gruppen, die sich berühren, verschmelzen zu einer Form
set-panel-editor-background = Hintergrund
set-panel-editor-soft = Weich
set-panel-editor-fade = Verlauf
set-panel-editor-fades-the-background-to-a-darker-shade-along-the = Lässt den Hintergrund entlang der Leiste in einen dunkleren Ton verlaufen
set-panel-editor-group-background-opacity = Deckkraft des Gruppenhintergrunds
set-panel-editor-text = Text
set-panel-editor-automatic = Automatisch
set-panel-editor-width = Breite
set-panel-editor-height = Höhe
set-panel-editor-the-panels = Die der Leiste
set-panel-editor-its-own = Eigene
set-panel-editor-group-height = Gruppenhöhe
set-panel-editor-at-the-panels-height-the-group-fills-the-panel-e = Bei der Höhe der Leiste füllt die Gruppe die Leiste von Rand zu Rand
set-panel-editor-size = Größe
set-panel-editor-min-height = Mindesthöhe
set-panel-editor-min-width = Mindestbreite
set-panel-editor-off = Aus
set-panel-editor-group-min-length = Mindestlänge der Gruppe
set-panel-editor-keeps-the-group-at-least-this-long = Hält die Gruppe mindestens so lang
set-panel-editor-align = Ausrichten
set-panel-editor-shows = Zeigt
set-panel-editor-all-its-items = Alle ihre Elemente
set-panel-editor-its-first-item = Ihr erstes Element
set-panel-editor-its-first-items = Ihre ersten { $n } Elemente
set-panel-editor-group-shows = Gruppe zeigt
set-panel-editor-group-of = Gruppe von { $item }
set-panel-editor-group-n = Gruppe { $n }
set-panel-editor-group-n-names = Gruppe { $n } · { $names }
set-panel-editor-group-n-colon-names = Gruppe { $n }: { $names }
set-panel-editor-the-rest-fold-behind-an-arrow = der Rest verschwindet hinter einem Pfeil
set-panel-editor-its-items-stay-on-the-panel = Ihre Elemente bleiben auf der Leiste
set-panel-editor-panel-n = Leiste { $n }
set-panel-editor-list-sep = {", "}
set-panel-editor-and = { $first } und { $last }
set-panel-editor-shares-a-row = Teilt eine Reihe mit { $panels }.
set-panel-editor-overlaps = Überlappt { $panels } und sitzt daher in der nächsten Reihe.
set-panel-editor-slides-away = Die Leiste gleitet weg, bis du den Zeiger an den { $edge ->
    [top] oberen
    [bottom] unteren
    [left] linken
   *[right] rechten
} Bildschirmrand bewegst.
set-panel-editor-in-group = In Gruppe { $n }
set-panel-editor-under-panel = Unter Leiste { $n }
set-panel-editor-panel-n-edge = Leiste { $n } ({ $edge })
set-panel-editor-on-this-panel = AUF DIESER LEISTE
set-panel-editor-ungroup-n = Gruppe { $n } auflösen

## Settings: plugins

set-plugins-couldnt-get-the-plugin-list = Die Plugin-Liste konnte nicht geladen werden.
set-plugins-get-plugins = Plugins holen
set-plugins-all = Alle
set-plugins-official = Offiziell
set-plugins-third-party = Von Dritten
set-plugins-third-party-2 = Von Dritten
set-plugins-on = An
set-plugins-turn-on = Einschalten
set-plugins-installing = Wird installiert…
set-plugins-revoked = Zurückgezogen
set-plugins-install = Installieren
set-plugins-view-source = Quelltext ansehen
set-plugins-getting-the-plugins-other-people-have-shared = Plugins, die andere geteilt haben, werden geladen…
set-plugins-try-again = Erneut versuchen
set-plugins-plugins-other-people-share-will-be-listed-here = Plugins, die andere teilen, erscheinen hier.
set-plugins-a-plugin-can-do-anything-you-can-so-turn-on-only = Ein Plugin kann alles, was du kannst. Schalte also nur Plugins ein, denen du vertraust.
set-plugins-no-plugins-yet-put-one-in-your-plugins-folder-an = Noch keine Plugins. Mit „Plugins holen“ findest du welche.
set-plugins-working = Wird ausgeführt…
set-plugins-remove-name = { $name } entfernen
set-plugins-settings = Einstellungen
set-plugins-on-a-panel = Auf einer Leiste
set-plugins-add-to-panel = Zur Leiste hinzufügen
set-plugins-puts-its-item-on-the-first-panel-move-it-on-the = Setzt sein Element auf die erste Leiste. Verschieben kannst du es auf der Seite Leisten.
set-plugins-remove-plugin = Plugin entfernen
set-plugins-remove-q = { $name } entfernen?
set-plugins-your-settings-for-it-are-kept = Deine Einstellungen dafür bleiben erhalten.
set-plugins-your-command-can-read = Dein Befehl kann { $vars }{ $values } lesen
set-plugins-choose = Wählen…
set-plugins-get-plugins-2 = Plugins holen…
set-plugins-open-plugins-folder = Plugin-Ordner öffnen
set-plugins-run-a-command-of-your-own-when-one-of-these-happ = Führe einen eigenen Befehl aus, wenn eines davon passiert.
set-plugins-a-command = ein Befehl
set-plugins-command = Befehl
set-plugins-update-to = Auf { $version } aktualisieren
set-plugins-is-updated = { $name } ist auf Version { $version } aktualisiert.
set-plugins-is-installed = { $name } ist installiert. Schalte es ein, um es zu nutzen.
set-plugins-is-removed = { $name } ist entfernt.
set-plugins-needs = Braucht { $app }
set-plugins-by = von { $author }
set-plugins-version = Version { $version }
set-plugins-revoked-why = Zurückgezogen: { $why }

## Settings: presets

set-presets-custom = Eigene
set-presets-changed-in-advanced-pick-one-to-use-it-instead = Unter Erweitert geändert. Wähle eine Vorgabe, um stattdessen sie zu nutzen.

## Settings: Import & Export

set-profiles-page-studio = Studio
set-profiles-page-laptop = Laptop
set-profiles-page-living-room = Wohnzimmer
set-profiles-page-reading-the-servers-profiles = Einrichtungen des Servers werden gelesen…
set-profiles-page-exporting = Wird exportiert…
set-profiles-page-opening = Wird geöffnet…
set-profiles-page-looking-for-burrow-bubble = Burrow Bubble wird gesucht…
set-profiles-page-profile-name = Name der Einrichtung
set-profiles-page-export = Exportieren…
set-profiles-page-import = Importieren…
set-profiles-page-screens-network-and-idle-times-stay-with-each-co = Bildschirme, Netzwerk und Leerlaufzeiten bleiben bei jedem Computer.
set-profiles-page-export-profile = Einrichtung exportieren
set-profiles-page-import-profile = Einrichtung importieren
set-profiles-page-undo = Rückgängig
set-profiles-page-its-the-same-as-your-setup-now = Es entspricht deiner jetzigen Einrichtung.
set-profiles-page-its-wallpaper-didnt-come-with-it-so-yours-stays = Sein Hintergrundbild ist nicht dabei, deshalb bleibt deines.
set-profiles-page-apply = Anwenden
set-profiles-page-cancel = Abbrechen
set-profiles-page-your-setup-now-is-kept-so-you-can-undo-this = Deine jetzige Einrichtung wird aufbewahrt, du kannst das also rückgängig machen.
set-profiles-page-pair-this-computer-on-the-burrow-bubble-page-to = Kopple diesen Computer, um Einrichtungen auf deinem Server aufzubewahren.
set-profiles-page-open-burrow-bubble = Burrow Bubble öffnen
set-profiles-page-save-to-burrow-bubble = In Burrow Bubble speichern
set-profiles-page-reading = Wird gelesen…
set-profiles-page-no-profiles-on-the-server-yet = Noch keine Einrichtungen auf dem Server.
set-profiles-page-delete-profile = Einrichtung löschen
set-profiles-page-keep-it = Behalten
set-profiles-page-delete = Löschen
set-profiles-page-preview = Vorschau
set-profiles-page-saving-to-burrow-bubble = Wird in Burrow Bubble gespeichert…
set-profiles-page-downloading = Wird heruntergeladen…
set-profiles-page-deleting = Wird gelöscht…
set-profiles-page-applied-but-style = { $name } angewendet, aber der Stil konnte nicht geändert werden: { $e }
set-profiles-page-put-back = Die Einrichtung von vor { $name } wiederhergestellt.
set-profiles-page-rivet-shell-profiles = Rivet-Shell-Einrichtungen
set-profiles-page-puts-back-from-before = Stellt deine Einrichtung von vor { $name } wieder her, angewendet am { $day }.
set-profiles-page-settings-change = { $n ->
    [one] 1 Einstellung ändert sich
   *[other] { $n } Einstellungen ändern sich
}
set-profiles-page-day = { $day }. { $month } { $year }
set-profiles-page-exported = { $name } exportiert.
set-profiles-page-saved-to-burrow = { $name } in Burrow Bubble gespeichert.
set-profiles-page-applied = { $name } angewendet.
set-profiles-page-from = Von { $computer } · { $day }
set-profiles-page-apply-q = { $name } anwenden?

## Settings: Softcore

set-softcore-page-remove = Entfernen
set-softcore-page-add = Hinzufügen
set-softcore-page-no-other-bars-or-docks-are-open-type-ones-name = Keine anderen Leisten oder Docks sind offen. Gib einen Namen ein.
set-softcore-page-a-surfaces-name-then-enter = Name einer Fläche, dann Enter
set-softcore-page-surface-name = Name der Fläche
set-softcore-page-surface-panels = Leisten
set-softcore-page-surface-dock = Dock
set-softcore-page-surface-popups = Menüs und Pop-ups
set-softcore-page-surface-notifications = Benachrichtigungen
set-softcore-page-surface-osd = Pop-up für Lautstärke und Helligkeit
set-softcore-page-follows = Folgt
set-softcore-page-set = Festgelegt
set-softcore-page-automatic = Automatisch
set-softcore-page-custom = Eigene
set-softcore-page-not-set = Nicht festgelegt
set-softcore-page-back-to-softcores-own-value = Zurück zum eigenen Wert von Softcore
set-softcore-page-try-again = Erneut versuchen
set-softcore-page-reading-softcores-settings = Einstellungen von Softcore werden gelesen…
set-softcore-page-accent = Akzent
set-softcore-page-secondary = Sekundär
set-softcore-page-tertiary = Tertiär
set-softcore-page-key-bindings = Tastenbelegungen
set-softcore-page-close-all = Alle schließen
set-softcore-page-open-all = Alle öffnen
set-softcore-page-gaps-border-width-corners-and-shadows-are-set-un = Abstände, Rahmenbreite, Ecken und Schatten stellst du unter Fensteraussehen auf der Seite Darstellung ein.
set-softcore-page-one-color = Eine Farbe
set-softcore-page-two-colors = Zwei Farben
set-softcore-page-automatic-follows-the-theme-accent-secondary-and = Automatisch folgt dem Thema. Akzent, Sekundär und Tertiär bleiben, wie sie jetzt sind.
set-softcore-page-leave-rivets-surfaces-out-rivet-shell-blurs-behi = Lass die Flächen von Rivet weg: Rivet Shell zeichnet die Unschärfe dahinter selbst.
set-softcore-page-for-other-bars-and-docks-all-of-a-surfaces-recta = Für andere Leisten und Docks. Das ganze Rechteck einer Fläche wird unscharf, wähle also solche, die ihres ausfüllen.
set-softcore-page-of-your-own-n = { $count } eigene
set-softcore-page-no-action = Keine Aktion
set-softcore-page-action = Aktion
set-softcore-page-remove-this-binding = Diese Belegung entfernen
set-softcore-page-remove-label = { $label } entfernen
set-softcore-page-no-bindings-of-your-own-yet = Noch keine eigenen Belegungen.
set-softcore-page-keys = Tasten
set-softcore-page-window-rules-named-workspaces-and-startup-progra = Fensterregeln, benannte Arbeitsflächen und Startprogramme stehen in der Einstellungsdatei von Softcore.
set-softcore-page-settings-couldnt-be-read = Die Einstellungen von Softcore konnten nicht gelesen werden.
set-softcore-page-didnt-take-that = Softcore hat das nicht übernommen: { $why }.
set-softcore-page-own-bindings-stay = Die eigenen Belegungen von Softcore bleiben ebenfalls, außer sie sind unter Tastatur ausgeschaltet.
set-softcore-page-settings-n = { $count ->
    [one] 1 Einstellung
   *[other] { $count } Einstellungen
}
set-softcore-page-settings-changed = { $count ->
    [one] 1 Einstellung
   *[other] { $count } Einstellungen
} · { $changed } geändert

## Settings: sound

set-sound-volume = Lautstärke
set-sound-reading = Wird gelesen…
set-sound-no-microphones-found = Keine Mikrofone gefunden.
set-sound-no-sound-devices-found = Keine Audiogeräte gefunden.
set-sound-in-use = In Gebrauch
set-sound-in-use-on = In Gebrauch · { $sub }
set-sound-use = Verwenden
set-sound-records-from-this-microphone = Nimmt mit diesem Mikrofon auf
set-sound-plays-sound-here-and-moves-the-apps-playing-to-i = Gibt den Ton hier wieder und verschiebt die spielenden Apps hierher
set-sound-mute = Stumm
set-sound-plays-on = Spielt auf
set-sound-couldnt-be-read = Ton konnte nicht gelesen werden: { $e }.

## Settings: apps in the theme's colors

set-themed-apps-none-of-kitty-ghostty-alacritty-foot-zed-or-btop = Weder kitty, Ghostty, Alacritty, foot noch Zed ist installiert.
set-themed-apps-each-one-turned-on-changes-with-the-wallpaper = Jede eingeschaltete App wechselt mit dem Hintergrundbild.
set-themed-apps-it-shows-in-windows-opened-after-a-change = {" "}Es zeigt sich in Fenstern, die nach einer Änderung geöffnet werden.
set-themed-apps-add-the-line = Zeile hinzufügen
set-themed-apps-install-qt6ct-to-give-qt-apps-such-as-ladybird-t = Installiere qt6ct, um Qt-Apps wie Ladybird die Farben des Themas zu geben.
set-themed-apps-qt-apps-in-the-themes-colors = Mit Qt gebaute Apps in den Farben des Themas
set-themed-apps-use-these-colors = Diese Farben verwenden
set-themed-apps-sets-the-color-scheme-in-qt6ct-everything-else-i = Legt das Farbschema in qt6ct fest. Alles andere in seinen Einstellungen bleibt.
set-themed-apps-qt6ct-has-colors-of-its-own-chosen = In qt6ct sind eigene Farben gewählt.
set-themed-apps-open-qt-apps-change-within-a-few-seconds-older-o = Offene Qt-Apps wechseln innerhalb weniger Sekunden, ältere beim nächsten Start.
set-themed-apps-adds-line-to = Fügt „{ $line }“ zu { $file } hinzu. Alles andere in der Datei bleibt.
set-themed-apps-couldnt-add-the-line = Die Zeile konnte nicht zu { $file } hinzugefügt werden: { $e }
set-themed-apps-reads-the-colors-once = { $app } liest die Farben, sobald { $file } die Zeile „{ $line }“ enthält.
set-themed-apps-session-names-qt-theme = Diese Sitzung nennt { $theme } als Plattformthema von Qt, deshalb nutzen Qt-Apps stattdessen dieses.
set-themed-apps-couldnt-set-qt6ct = Das Farbschema von qt6ct konnte nicht festgelegt werden: { $e }

## Settings: you

set-user-page-choose-a-picture = Bild auswählen…
set-user-page-your-picture = Dein Bild
set-user-page-remove = Entfernen
set-user-page-your-picture-shows-on-the-lock-screen-the-login = Dein Bild erscheint auf dem Sperrbildschirm, dem Anmeldebildschirm und im Element Benutzer der Leiste.
set-user-page-picture-couldnt-be-removed = Das Bild konnte nicht entfernt werden: { $e }

## Settings: VPNs

set-vpn-page-disconnecting = Wird getrennt…
set-vpn-page-connecting = Wird verbunden…
set-vpn-page-reading = Wird gelesen…
set-vpn-page-no-vpns-yet-add-a-wireguard-or-openvpn-connectio = Noch keine VPNs. Füge in NetworkManager eine WireGuard- oder OpenVPN-Verbindung hinzu, oder installiere Tailscale oder ZeroTier.
set-vpn-page-connect = Verbinden
set-vpn-page-disconnect = Trennen
set-vpn-page-allow = Erlauben
set-vpn-page-exit-node = Exit-Node
set-vpn-page-sends-all-of-this-computers-traffic-through-anot = Leitet den gesamten Datenverkehr dieses Computers über einen anderen Computer in deinem Tailnet.
set-vpn-page-none = Keiner
set-vpn-page-join = Beitreten
set-vpn-page-leave = Verlassen
set-vpn-page-not-joined = Nicht beigetreten
set-vpn-page-joining = Wird beigetreten…
set-vpn-page-forget = Vergessen
set-vpn-page-takes-the-network-off-this-list = Nimmt das Netzwerk von dieser Liste.
set-vpn-page-import-a-file = Datei importieren
set-vpn-page-a-wireguard-conf-or-openvpn-ovpn-file = Eine WireGuard-Datei (.conf) oder OpenVPN-Datei (.ovpn).
set-vpn-page-a-wireguard-conf-file = Eine WireGuard-Datei (.conf).
set-vpn-page-none-yet-import-a-wireguard-or-openvpn-file = Noch keine. Importiere eine WireGuard- oder OpenVPN-Datei.
set-vpn-page-removes-the-connection-from-this-computer = Entfernt die Verbindung von diesem Computer.
set-vpn-page-vpn-files = VPN-Dateien
set-vpn-page-network-id = Netzwerk-ID
set-vpn-page-join-network = Netzwerk beitreten
set-vpn-page-a-networks-id-is-16-letters-and-digits-from-whoe = Die ID eines Netzwerks besteht aus 16 Buchstaben und Ziffern und kommt von dem, der das Netzwerk betreibt.
set-vpn-page-the-vpn-block-switches = Der VPN-Block schaltet
set-vpn-page-tailscale-login = Melde dich an, indem du „tailscale login“ in einem Terminal ausführst.
set-vpn-page-password-once-tailscale = Rivet fragt einmal nach deinem Passwort, um Tailscale ein- und ausschalten zu dürfen.
set-vpn-page-password-once-zerotier = Rivet fragt einmal nach deinem Passwort, um die Netzwerke von ZeroTier sehen und ihnen beitreten zu dürfen.

## Settings: wallpaper

set-wallpaper-wallpaper-folder = Ordner für Hintergrundbilder
set-wallpaper-wallpaper = Hintergrundbild
set-wallpaper-all-screens = Alle Bildschirme
set-wallpaper-use-the-shared-picture = Gemeinsames Bild verwenden
set-wallpaper-show-the-shared-wallpaper-on-this-screen = Das gemeinsame Hintergrundbild auf diesem Bildschirm zeigen
set-wallpaper-shows-on-every-screen-that-doesnt-have-its-own-p = Erscheint auf jedem Bildschirm ohne eigenes Bild (markiert mit •).
set-wallpaper-shows-the-shared-picture = { $screen } zeigt das gemeinsame Bild. Ändere es, um ihm ein eigenes zu geben.
set-wallpaper-no-wallpaper = Kein Hintergrundbild
set-wallpaper-picture-not-found = Bild nicht gefunden
set-wallpaper-a-plain-background = Ein schlichter Hintergrund
set-wallpaper-in-the-themes-colors = In den Farben des Themas
set-wallpaper-change = Ändern…
set-wallpaper-pictures-from-the-wallpaper-folder = Bilder aus dem Ordner für Hintergrundbilder
set-wallpaper-choose-a-file = Datei auswählen…
set-wallpaper-a-picture-from-anywhere-with-the-file-picker = Ein Bild von irgendwo, mit der Dateiauswahl
set-wallpaper-no-wallpaper-2 = Kein Hintergrundbild
set-wallpaper-a-plain-background-in-the-themes-colors = Ein schlichter Hintergrund in den Farben des Themas
set-wallpaper-has-its-own-picture = { $screen } hat ein eigenes Bild.

## Settings: weather

set-weather-opts-place = Ort
set-weather-opts-no-place-chosen-yet = Noch kein Ort gewählt
set-weather-opts-city-or-town = Stadt oder Ort
set-weather-opts-find = Suchen
set-weather-opts-looking = Wird gesucht…
set-weather-opts-no-place-by-that-name-check-the-spelling-or-try = Kein Ort mit diesem Namen. Prüfe die Schreibweise oder versuch es mit einer größeren Stadt in der Nähe.
set-weather-opts-units = Einheiten
set-weather-opts-f-mph = °F, mph
set-weather-opts-open-meteo-is-asked-for-the-weather-here-every-1 = Open-Meteo wird alle 15 Minuten nach dem Wetter hier gefragt.

## Settings: window look

set-window-look-borders-can-follow-the-accent-and-change-with-th = Rahmen können dem Akzent folgen und mit dem Hintergrundbild wechseln.
set-window-look-windows = Fenster
set-window-look-focused-windows-border-in-the-accent-color = Rahmen des fokussierten Fensters in der Akzentfarbe
set-window-look-gaps-between-windows = Abstände zwischen Fenstern
set-window-look-px =  px
set-window-look-gaps-at-the-screens-edges = Abstände an den Bildschirmrändern
set-window-look-border = Rahmen
set-window-look-rounded-corners = Abgerundete Ecken
set-window-look-unfocused-windows = Nicht fokussierte Fenster
set-window-look-opaque = % deckend
set-window-look-border-colors-are-on-the-softcore-page = Rahmenfarben findest du auf der Seite Softcore.
set-window-look-shadows-under-windows = Schatten unter Fenstern
set-window-look-set-in-own-settings = Abstände, Rahmen und Ecken stellst du in den eigenen Einstellungen von { $comp } ein.
set-window-look-set-here = Abstände, Rahmen und Ecken von { $comp } hier einstellen
set-window-look-doesnt-include = { $file } bindet es noch nicht ein, daher wirken diese nicht.
set-window-look-adds-one-line = Fügt am Ende von { $file } eine Zeile hinzu, damit diese Einstellungen wirken. Vorher wird eine Kopie des Originals gespeichert.{ $niri ->
    [yes] {" "}Braucht niri 25.11 oder neuer.
   *[no] {""}
}
set-font-pick-like-appearance = Wie Darstellung ({ $name })

## The items a panel can show (Settings > Panels): item-ID is its name, item-ID-about what it is.

item-launcher = Apps
item-launcher-about = Öffnet den App-Starter
item-workspaces = Arbeitsflächen
item-workspaces-about = Arbeitsflächen von niri, Hyprland oder Sway
item-window-title = Fenstertitel
item-window-title-about = Der Titel des fokussierten Fensters
item-app-menu = App-Menü
item-app-menu-about = Das Rivet-Menü, dann die Menüs der fokussierten App
item-clock = Uhr
item-clock-about = Klick für einen Kalender
item-media = Aktuelle Wiedergabe
item-media-about = Was gerade läuft, mit Cover. Klick für den Player.
item-system = Prozessor und Arbeitsspeicher
item-system-about = Wie ausgelastet der Computer ist
item-volume = Lautstärke
item-volume-about = Klick zum Stummschalten, Scrollen ändert die Lautstärke
item-brightness = Helligkeit
item-brightness-about = Scrollen ändert die Helligkeit (Laptops)
item-network = Netzwerk
item-network-about = WLAN oder Kabel. Klick, um ein Netzwerk zu wählen.
item-bluetooth-about = Klick, um Geräte zu verbinden oder zu koppeln
item-battery = Akku
item-battery-about = Klick für Ladestand, Restzeit und Energiemodus
item-ai = KI-Nutzung
item-ai-about = Limits von Claude, Codex und anderen Plänen
item-softcore-about = Layout, Titelleisten, Abstände und Bildschirm dieser Arbeitsfläche. Nur unter Softcore.
item-weather = Wetter
item-weather-about = Himmel und Temperatur. Klick für die Vorhersage.
item-user = Benutzer
item-user-about = Dein Bild. Klick zum Sperren, Abmelden oder Ausschalten.
item-dock = Dock
item-dock-about = Angeheftete und offene Apps, wie im Dock
item-tray = Infobereich
item-tray-about = Statussymbole von Apps (Chat, Sync, Spiele…)
item-notifications = Benachrichtigungen
item-notifications-about = Eine Glocke, mit einem Punkt bei neuen Benachrichtigungen
item-clipboard = Zwischenablage
item-clipboard-about = Was du zuletzt kopiert hast. Klick, um etwas erneut zu kopieren.
item-quick-settings = Schnelleinstellungen
item-quick-settings-about = Regler, Schalter und der Benachrichtigungsverlauf
item-power = Ein/Aus-Menü
item-power-about = Sperren, Bereitschaft, Abmelden, Neu starten, Ausschalten
item-spacer = Abstandhalter
item-spacer-about = Leerer Raum zwischen Elementen. Füge so viele hinzu, wie du willst, jeden mit eigener Breite.

## The shell's events, as Settings > Plugins lists them for hooks (event-NAME).

event-start = Die Shell wurde gestartet
event-lock = Der Bildschirm wird gesperrt
event-unlock = Der Bildschirm wurde entsperrt
event-idle = Eine Leerlaufstufe wurde erreicht
event-active = Jemand ist nach dem Leerlauf zurück
event-wallpaper = Das Hintergrundbild hat sich geändert
event-colors = Die Desktopfarben wurden neu erzeugt
event-style = Der Stil wechselte zwischen dunkel und hell
event-notification = Eine Benachrichtigung ist eingegangen
event-dnd = Nicht stören wurde ein- oder ausgeschaltet
event-workspace = Die aktive Arbeitsfläche hat sich geändert
event-media = Was gerade läuft, hat sich geändert
event-month = Der Kalender zeigt einen Monat (er wurde geöffnet oder zu einem anderen gewechselt)

## The parts of the shell a profile holds, as Import / Export's preview lists them (area-NAME).

area-panels = Leisten
area-dock = Dock
area-widgets = Widgets
area-launcher = App-Starter
area-look = Aussehen
area-wallpaper = Hintergrundbild
area-lock-screen = Sperrbildschirm
area-notifications = Benachrichtigungen
area-plugins = Plugins

## Apps Rivet colors (Settings > Appearance), where the name or the step to take is words.

themed-betterdiscord = Discord mit BetterDiscord
themed-vencord = Discord mit Vencord
themed-zed-tell = Wähle in Zed das Thema namens Rivet.
themed-btop-tell = Drücke in btop Esc, öffne Options und setze Color theme auf rivet.
themed-betterdiscord-tell = Öffne in seinen Einstellungen Themes und schalte Rivet ein.
themed-vencord-tell = Öffne in seinen Einstellungen Themes und schalte Rivet ein.
themed-vesktop-tell = Öffne in seinen Einstellungen Themes und schalte Rivet ein.
themed-equibop-tell = Öffne in seinen Einstellungen Themes und schalte Rivet ein.
themed-alacritty-tell = Füge in alacritty.toml unter [general] hinzu: import = ["rivet-colors.toml"]

## The cards on Settings' pages, by their titles (section-TITLE). Search finds them by these words too.

section-rivet-menu-symbol = Symbol des Rivet-Menüs
section-transition = Übergang
section-style = Stil
section-cursor = Mauszeiger
section-dynamic-icons = Dynamische Symbole
section-color-use = Farbeinsatz
section-text = Text
section-clipboard-history = Verlauf der Zwischenablage
section-screenshots = Bildschirmfotos
section-notifications = Benachrichtigungen
section-volume-and-brightness-pop-up = Pop-up für Lautstärke und Helligkeit
section-night-light = Nachtlicht
section-keys = Tasten
section-dock = Dock
section-pinned-apps = Angeheftete Apps
section-on-the-desktop = Auf dem Desktop
section-hud = HUD
section-browser-colors = Browserfarben
section-your-setup = Deine Einrichtung
section-apps = Apps
section-colors = Farben
section-wired = Kabel
section-wi-fi = WLAN
section-my-devices = Meine Geräte
section-devices-nearby = Geräte in der Nähe
section-hotspot = Hotspot
section-default-apps = Standard-Apps
section-displays = Bildschirme
section-icons = Symbole
section-when-idle = Im Leerlauf
section-lock-screen = Sperrbildschirm
section-passwords = Passwörter
section-layout = Layout
section-favorites = Favoriten
section-hidden-apps = Ausgeblendete Apps
section-as-you-type = Beim Tippen
section-files = Dateien
section-behind-the-launcher = Hinter dem App-Starter
section-panels-and-dock = Leisten und Dock
section-borders = Rahmen
section-light-and-motion = Licht und Bewegung
section-look = Aussehen
section-notification-look = Aussehen der Benachrichtigungen
section-handle = Griff
section-groups = Gruppen
section-installed = Installiert
section-hooks = Hooks
section-this-computer = Dieser Computer
section-undo = Rückgängig
section-softcore = Softcore
section-output = Ausgabe
section-input = Eingabe
section-terminals-and-editors = Terminals und Editoren
section-other-apps = Weitere Apps
section-apps-built-with-qt = Mit Qt gebaute Apps
section-you = Du
section-weather = Wetter
section-connections = Verbindungen
section-quick-settings = Schnelleinstellungen
section-wallpaper = Hintergrundbild
section-window-look = Fensteraussehen

## The Simple view's presets: a row of named choices for a group of settings (preset-WORDS).

preset-default = Standard
preset-solid = Deckend
preset-glassy = Gläsern
preset-flat = Flach
preset-plain = Schlicht
preset-tinted = Getönt
preset-bold = Kräftig
preset-on = An
preset-pop-ups-only = Nur Pop-ups
preset-off = Aus
preset-snug = Eng
preset-comfy = Bequem
preset-roomy = Geräumig
preset-no-gaps = Keine Abstände
preset-gentle = Sanft
preset-vivid = Lebhaft
preset-expressive = Ausdrucksstark
preset-muted = Gedämpft
preset-mono = Mono
preset-frosted = Mattiert
preset-clear = Klar
preset-misty = Dunstig
preset-compact = Kompakt
preset-regular = Normal
preset-full = Voll
preset-fit = Passend
preset-half = Halb
preset-battery-saver = Akku sparen
preset-balanced = Ausgewogen
preset-relaxed = Entspannt
preset-lock-only = Nur sperren
preset-everything = Alles
preset-essentials = Das Nötigste
preset-clock-only = Nur Uhr
preset-sharp = Scharf
preset-blurred = Unscharf
preset-dark = Dunkel
preset-slow = Langsam
preset-smooth = Weich
preset-snappy = Flott
preset-small = Klein
preset-medium = Mittel
preset-large = Groß
preset-brief = Kurz
preset-usual = Üblich
preset-long = Lang
preset-as-it-is = Wie es ist
preset-lighter = Heller
preset-darker = Dunkler
preset-like-appearance = Wie Darstellung
preset-shadows = Schatten
preset-blur = Unschärfe
preset-a-new-column = Eine neue Spalte
preset-animations = Animationen
preset-key-repeat = Tastenwiederholung
preset-cursor-size = Zeigergröße
preset-subtle = Dezent
preset-soft = Weich
preset-deep = Tief
preset-light = Leicht
preset-heavy = Stark
preset-a-third = Ein Drittel
preset-two-thirds = Zwei Drittel
preset-fast = Schnell

## The headings over Settings' sidebar (nav-NAME).

nav-account = Konto
nav-connections = Verbindungen
nav-look = Aussehen
nav-desktop = Desktop
nav-system = System

## What Settings' search finds. find-SLUG is a setting's name as the results list it;

find-wi-fi = WLAN
find-wi-fi-words = wlan wifi drahtlos funk netzwerk internet beitreten verbinden passwort kennwort ssid vergessen
find-wired-connection = Kabelverbindung
find-wired-connection-words = ethernet kabel lan netzwerk adresse ip geschwindigkeit verbinden trennen
find-bluetooth = Bluetooth
find-bluetooth-words = drahtlos funk einschalten ausschalten an aus adapter
find-paired-devices = Gekoppelte Geräte
find-paired-devices-words = bluetooth kopfhörer tastatur maus verbinden trennen vergessen akku vertrauen ton profil datei senden
find-pair-a-device = Gerät koppeln
find-pair-a-device-words = bluetooth neu entdecken suchen scannen pin code
find-vpn-connections = VPN-Verbindungen
find-vpn-connections-words = wireguard openvpn networkmanager verbinden trennen privat tunnel importieren conf ovpn datei vergessen
find-join-another-network = Anderem Netzwerk beitreten
find-join-another-network-words = versteckt enterprise wpa2 wpa3 peap ttls tls zertifikat eduroam benutzername
find-network-details = Netzwerkdetails
find-network-details-words = ipv4 ipv6 dhcp manuell statisch adresse gateway dns proxy getaktet automatisch teilen qr code
find-hotspot = Hotspot
find-hotspot-words = internet verbindung teilen tethering zugangspunkt wlan qr code
find-tailscale = Tailscale
find-tailscale-words = vpn tailnet exit node ausgangsknoten verbinden
find-zerotier-networks = ZeroTier-Netzwerke
find-zerotier-networks-words = vpn beitreten verlassen netzwerk id
find-the-vpn-in-quick-settings = Das VPN in den Schnelleinstellungen
find-the-vpn-in-quick-settings-words = block schalter kachel umschalten welches
find-sound-output-and-volume = Tonausgabe und Lautstärke
find-sound-output-and-volume-words = lautsprecher kopfhörer audio ton laut stumm gerät hdmi
find-microphone = Mikrofon
find-microphone-words = ton eingabe aufnehmen aufnahme audio stumm pegel
find-volume-of-each-app = Lautstärke jeder App
find-volume-of-each-app-words = ton mixer mischpult audio pro anwendung app verschieben ausgabe
find-wallpaper = Hintergrundbild
find-wallpaper-words = hintergrund bild foto desktop wallpaper
find-wallpaper-folder = Ordner für Hintergrundbilder
find-wallpaper-folder-words = verzeichnis bilder pfad auswählen dateiauswahl durchsuchen zuletzt
find-choose-a-picture = Bild auswählen
find-choose-a-picture-words = datei dateiauswahl durchsuchen beliebig bild
find-no-wallpaper = Kein Hintergrundbild
find-no-wallpaper-words = schlicht hintergrund einfarbig farbe keins ohne
find-borders-panels-popups-and-menus-windows = Rahmen: Leisten, Pop-ups und Menüs, Fenster
find-borders-panels-popups-and-menus-windows-words = umriss kontur tinte linie kante rand strich rahmen leiste panel dock popup menü fenster softcore retro
find-light-on-the-panels = Licht auf den Leisten
find-how-pop-ups-open = Wie Pop-ups sich öffnen
find-light-on-the-panels-words = leuchten zeiger licht verfolgen lichtstreif glanz leiste effekt
find-how-pop-ups-open-words = animation bewegung federn entfalten unschärfe öffnen schließen pop-ups benachrichtigungen starter schnelleinstellungen kalender stärke hüpfend
find-style-modern-or-retro = Stil: Modern oder Retro
find-style-modern-or-retro-words = aussehen retro modern sticker aufkleber tinte umriss schatten etikett website klassisch flach ruhig laut leise kräftig rahmen
find-cursor-theme-and-size = Mauszeiger: Thema und Größe
find-icons-drawn-in-your-colors = Symbole in deinen Farben
find-icons-drawn-in-your-colors-words = symbole kacheln form kreis oberfläche glas tinte ring ordner dateien farben hintergrundbild akzent thema dynamisch
find-cursor-theme-and-size-words = zeiger maus cursor pfeil hand thema größe größer kleiner retro modern glas xcursor
find-colors-from-the-wallpaper = Farben aus dem Hintergrundbild
find-colors-from-the-wallpaper-words = matugen farben dynamisch material you schema erzeugen
find-color-scheme-dark-or-light = Farbschema: dunkel oder hell
find-color-scheme-dark-or-light-words = matugen farben modus thema dunkelmodus hellmodus
find-color-scheme-style = Stil des Farbschemas
find-color-scheme-style-words = matugen tonal spot vibrant expressive monochrome rainbow fidelity neutral content fruit salad lebhaft einfarbig regenbogen
find-wallpaper-per-screen = Hintergrundbild pro Bildschirm
find-wallpaper-per-screen-words = monitor ausgabe anzeige jeder anders eigenes bild mehrere
find-wallpaper-transition = Übergang des Hintergrundbilds
find-wallpaper-transition-words = animation überblenden wischen schieben wachsen dauer wechsel effekt
find-color-contrast = Farbkontrast
find-color-contrast-words = matugen farben stärker schwächer kontrast
find-screen-the-colors-are-made-from = Bildschirm, aus dem die Farben stammen
find-screen-the-colors-are-made-from-words = matugen farben hauptbildschirm monitor ausgabe auslesen quelle
find-add-rivet-s-colors-to-matugen = Rivets Farben zu matugen hinzufügen
find-add-rivet-s-colors-to-matugen-words = vorlage template konfiguration installieren
find-where-the-colors-come-from = Woher die Farben kommen
find-where-the-colors-come-from-words = hintergrundbild palette akzent folgen desktop farben matugen system quelle thema
find-light-or-dark = Hell oder dunkel
find-light-or-dark-words = thema modus dunkel hell system darstellung stil dunkelmodus
find-accent-color = Akzentfarbe
find-accent-color-words = farbe hervorhebung tönung akzent
find-color-palette = Farbpalette
find-color-palette-words = farben schema thema vorgabe eingebaut nord dracula gruvbox catppuccin solarized tokyo night one dark ohne matugen
find-surface-color = Flächenfarbe
find-surface-color-words = hintergrund farbe fläche schwarz schiefer marine papier eigene tönung basis
find-icon-theme = Symbolthema
find-icon-theme-words = symbole icons apps infobereich papirus adwaita breeze system installiert set
find-terminals-and-editors-in-the-theme-s-colors = Terminals und Editoren in den Farben des Themas
find-terminals-and-editors-in-the-theme-s-colors-words = anwendungen apps kitty ghostty alacritty foot zed btop terminal editor farbschema passend hintergrundbild
find-discord-and-btop-in-the-theme-s-colors = Discord und btop in den Farben des Themas
find-discord-and-btop-in-the-theme-s-colors-words = anwendungen apps discord betterdiscord vencord vesktop equibop btop chat systemmonitor farbschema hintergrundbild
find-apps-built-with-qt-in-the-theme-s-colors = Mit Qt gebaute Apps in den Farben des Themas
find-apps-built-with-qt-in-the-theme-s-colors-words = anwendungen apps qt qt6ct qt5ct kde vlc keepassxc farbschema hintergrundbild
find-browsers-in-the-theme-s-color = Browser in der Farbe des Themas
find-browsers-in-the-theme-s-color-words = anwendungen apps chromium chrome brave edge helium web browser thema farbe passend hintergrundbild
find-secondary-and-tertiary-colors = Sekundär- und Tertiärfarben
find-secondary-and-tertiary-colors-words = andere farbig bunt palette wie viel nur akzent etwas viel
find-font = Schrift
find-font-words = schriftart familie text schriftbild font
find-text-size = Textgröße
find-text-size-words = schrift skalierung größer kleiner groß klein zoom schriftgröße
find-panel-and-dock-look = Aussehen von Leiste und Dock
find-panel-and-dock-look-words = ecken radius abgerundet deckkraft transparenz umriss rahmen panel
find-panel-popups-float-or-attach = Pop-ups der Leiste schwebend oder angedockt
find-panel-popups-float-or-attach-words = popup widget schweben schwebend angedockt verbunden anhaften schublade kalender schnelleinstellungen menü
find-panel-and-dock-colors = Farben von Leiste und Dock
find-panel-and-dock-colors-words = hintergrund tönung primär sekundär tertiär hervorhebung farbe panel
find-panels = Leisten
find-panels-words = leiste panel bar oben unten taskleiste status statusleiste
find-softcore = Softcore
find-softcore-words = compositor fenstermanager fenster kacheln tiling scrollen spalten einstellungen
find-key-bindings = Tastenbelegungen
find-key-bindings-words = softcore tastatur tastenkürzel shortcuts hotkeys tasten belegen spawn mod super
find-keyboard-layout-and-key-repeat = Tastaturbelegung und Tastenwiederholung
find-keyboard-layout-and-key-repeat-words = softcore xkb sprache layout variante optionen wiederholung verzögerung rate
find-touchpad-tap-to-click-and-natural-scrolling = Touchpad: Tippen zum Klicken und natürliches Scrollen
find-touchpad-tap-to-click-and-natural-scrolling-words = softcore zeiger maus trackpad mauszeiger cursor größe thema
find-columns-and-the-overview = Spalten und die Übersicht
find-columns-and-the-overview-words = softcore spaltenbreiten scrollen vertikal horizontal tabs scratchpad übersicht
find-blur-and-animations = Unschärfe und Animationen
find-blur-and-animations-words = softcore bewegung tempo durchsichtig transparent schatten weichzeichnen
find-displays = Bildschirme
find-displays-words = bildschirme monitore anzeigen ausgaben anordnung position displays
find-resolution-and-refresh-rate = Auflösung und Bildwiederholrate
find-resolution-and-refresh-rate-words = bildschirm monitor modus hz hertz größe frequenz
find-display-scale = Bildschirmskalierung
find-display-scale-words = monitor skalierung hidpi gebrochen zoom prozent
find-rotate-a-screen = Bildschirm drehen
find-rotate-a-screen-words = anzeige monitor drehung hochformat drehen vrr variable bildwiederholrate
find-hdr-and-color-profile = HDR und Farbprofil
find-hdr-and-color-profile-words = hoher dynamikumfang sdr weiß helligkeit nits icc icm kalibrierung softcore
find-turn-screens-off = Bildschirme ausschalten
find-turn-screens-off-words = schwarz monitor ruhezustand strom dpms jetzt
find-panel-position = Position der Leiste
find-panel-position-words = rand oben unten links rechts seite vertikal verschieben panel
find-panel-offset-and-room-before-windows = Versatz der Leiste und Platz vor Fenstern
find-panel-offset-and-room-before-windows-words = rand abstand vom bildschirmrand reservierter platz lücke exklusive zone
find-spacer = Abstandhalter
find-spacer-words = leiste element lücke leer platz raum zwischen elementen
find-panel-length = Länge der Leiste
find-panel-length-words = prozent breite höhe kurz schmal teil des bildschirms platziert anfang mitte ende
find-hide-the-panel = Leiste ausblenden
find-hide-the-panel-words = automatisch ausblenden smart verstecken wegschieben leiste
find-panel-shape-floating-edge-to-edge-or-islands = Form der Leiste: schwebend, randlos oder Inseln
find-panel-shape-floating-edge-to-edge-or-islands-words = leiste form stil abgerundet rand volle breite inseln pillen
find-panel-screen = Bildschirm der Leiste
find-panel-screen-words = monitor ausgabe anzeige jeder bildschirm
find-add-or-remove-a-panel = Leiste hinzufügen oder entfernen
find-add-or-remove-a-panel-words = neu duplizieren zweite leiste panel
find-sub-panels = Unterleisten
find-sub-panels-words = unterleiste schublade ablage zusätzlich versteckt leiste ausklappen aufdecken offen bleiben andocken tastenbelegung
find-panel-items = Elemente der Leiste
find-panel-items-words = zonen links mitte rechts ziehen anordnen widgets hinzufügen app-starter netzwerk bluetooth medien benachrichtigungen ausschalten
find-launcher-icon = Symbol des App-Starters
find-launcher-icon-words = apps menü start knopf symbol logo distro distribution raster eigenes bild
find-clock-format = Uhrformat
find-clock-format-words = zeit datum 24 stunden 12 stunden am pm strftime eigenes sekunden
find-workspace-indicator = Anzeige der Arbeitsflächen
find-workspace-indicator-words = stil aussehen pillen punkte nummern namen leere ausblenden scrollen wechseln
find-ai-usage = KI-Nutzung
find-ai-usage-words = ki claude codex grok openrouter deepseek limits kontingent nutzung anheften schlüssel
find-weather-in-the-panel = Wetter in der Leiste
find-weather-in-the-panel-words = vorhersage temperatur ort stadt standort celsius fahrenheit einheiten regen
find-volume-in-the-panel = Lautstärke in der Leiste
find-volume-in-the-panel-words = ton audio lautsprecher symbol prozent scrollen stumm
find-brightness-in-the-panel = Helligkeit in der Leiste
find-brightness-in-the-panel-words = bildschirm hintergrundbeleuchtung symbol prozent scrollen
find-battery-in-the-panel = Akku in der Leiste
find-battery-in-the-panel-words = batterie energie laden ladung symbol prozent ausblenden geladen voll
find-power-menu-layout = Layout des Ein/Aus-Menüs
find-power-menu-layout-words = stil ausschalten herunterfahren ausschaltmenü neu starten neustart abmelden sperren bereitschaft menü raster reihe bestätigen fragen
find-dock-in-the-panel = Dock in der Leiste
find-dock-in-the-panel-words = angeheftete apps taskleiste starter favoriten offen laufend leiste element
find-system-tray = Infobereich
find-system-tray-words = statussymbole tray systemleiste symbole notifier appindicator umfärben einfarbig passiv leerlauf
find-show-the-dock = Dock zeigen
find-show-the-dock-words = dock aktivieren deaktivieren taskleiste
find-dock-icon-size = Symbolgröße im Dock
find-dock-icon-size-words = größer kleiner skalierung symbole
find-hide-the-dock = Dock ausblenden
find-hide-the-dock-words = automatisch ausblenden autohide smart verstecken
find-keep-windows-clear-of-the-dock = Fenster vom Dock fernhalten
find-keep-windows-clear-of-the-dock-words = platz reservieren exklusive zone überlappen
find-dots-under-running-apps = Punkte unter laufenden Apps
find-dots-under-running-apps-words = anzeige markierung offene fenster
find-show-open-apps-in-the-dock = Offene Apps im Dock zeigen
find-show-open-apps-in-the-dock-words = laufend nicht angeheftet fenster
find-dock-look = Aussehen des Docks
find-dock-look-words = ecken radius deckkraft hintergrund tönung hervorhebung umriss farbe primär sekundär tertiär
find-pinned-apps = Angeheftete Apps
find-pinned-apps-words = favoriten hinzufügen entfernen anordnen anheften lösen
find-hidden-apps = Ausgeblendete Apps
find-hidden-apps-words = ausblenden einblenden verstecken entfernen sichtbar starter
find-launcher-as-a-grid-or-a-list = App-Starter als Raster oder Liste
find-launcher-as-a-grid-or-a-list-words = apps menü ansicht zeilen symbole kacheln
find-launcher-in-the-middle-or-from-the-panel = App-Starter in der Mitte oder an der Leiste
find-launcher-in-the-middle-or-from-the-panel-words = mitte zentriert andocken leiste position ort wo öffnet
find-quick-settings-symbol = Symbol der Schnelleinstellungen
find-quick-settings-symbol-words = symbol regler schalter kacheln zahnrad kontrollzentrum
find-launcher-font = Schrift des App-Starters
find-launcher-font-words = schriftart familie text schriftbild eigene
find-launcher-size = Größe des App-Starters
find-launcher-size-words = klein mittel groß breite höhe größer
find-launcher-icon-size = Symbolgröße im App-Starter
find-launcher-icon-size-words = apps symbole größer kleiner
find-answer-sums-in-the-launcher = Rechnungen im App-Starter lösen
find-answer-sums-in-the-launcher-words = rechner taschenrechner rechnen mathe
find-find-files-from-the-launcher = Dateien im App-Starter finden
find-find-files-from-the-launcher-words = suchen dokumente inhalt text pdf index ordner ausschließen neu aufbauen
find-dim-the-screen-behind-the-launcher = Bildschirm hinter dem App-Starter abdunkeln
find-dim-the-screen-behind-the-launcher-words = abdunkeln dunkler überlagerung hintergrund
find-open-the-launcher-with-a-key = App-Starter mit einer Taste öffnen
find-open-the-launcher-with-a-key-words = belegen tastenkürzel hotkey msg
find-plugins = Plugins
find-plugins-words = erweiterungen add-ons addons drittanbieter offiziell leiste element installieren aktivieren
find-hooks = Hooks
find-hooks-words = befehl ausführen skript ereignis bei sperren entsperren leerlauf hintergrundbild benachrichtigung arbeitsfläche medien
find-edit-the-desktop-s-widgets = Widgets des Desktops bearbeiten
find-edit-the-desktop-s-widgets-words = widget uhr datum verschieben größe ändern platzieren hinzufügen entfernen anzeige monitor
find-hud = HUD
find-hud-words = übersicht dashboard hub aktive ecke taste apps raster kalender termine musik
find-open-the-hud-from-a-corner = HUD aus einer Ecke öffnen
find-open-the-hud-from-a-corner-words = aktive ecke oben links rechts unten
find-lock-screen-layout = Layout des Sperrbildschirms
find-lock-screen-layout-words = sperrbildschirm layout widgets seitenleiste sticker poster schreibtisch modern retro stil aussehen
find-what-the-lock-screen-shows = Was der Sperrbildschirm zeigt
find-what-the-lock-screen-shows-words = sperrbildschirm datum bild avatar name akku musik medien wiedergabe player steuerung
find-lock-screen-wallpaper = Hintergrundbild des Sperrbildschirms
find-lock-screen-wallpaper-words = sperrbildschirm hintergrundbild unschärfe abdunkeln dimmen hintergrund
find-lock-screen-message = Nachricht auf dem Sperrbildschirm
find-lock-screen-message-words = sperrbildschirm anmeldung nachricht notiz text zeile fundsache gefunden kontakt besitzer
find-lock-screen-buttons = Knöpfe des Sperrbildschirms
find-lock-screen-buttons-words = sperrbildschirm bereitschaft neu starten ausschalten herunterfahren energie knöpfe
find-ask-for-the-password-for-administrator-rights = Nach dem Passwort für Administratorrechte fragen
find-ask-for-the-password-for-administrator-rights-words = polkit authentifizierung agent abfrage pkexec sudo root admin autorisieren berechtigung
find-widgets-side = Seite der Widgets
find-widgets-side-words = links rechts
find-your-picture = Dein Bild
find-your-picture-words = avatar gesicht foto profil benutzer konto name sperren anmeldung
find-weather-place-and-units = Ort und Einheiten fürs Wetter
find-weather-place-and-units-words = stadt ort standort celsius fahrenheit vorhersage
find-online-accounts = Online-Konten
find-online-accounts-words = konten google gmail microsoft outlook icloud yahoo fastmail aol anmelden app-passwort mail e-mail kalender kontakte
find-your-own-google-or-microsoft-app = Deine eigene Google- oder Microsoft-App
find-your-own-google-or-microsoft-app-words = client id secret geheimnis oauth eigene app anmelden
find-burrow-bubble = Burrow Bubble
find-burrow-bubble-words = server cloud sync synchronisieren koppeln kopplung code selbst gehostet vergessen trennen geräte
find-import-export = Import / Export
find-import-export-words = profile profil sicherung backup sichern exportieren importieren wiederherstellen rückgängig speichern einrichtung kopieren anderer computer burrow bubble
find-notifications = Benachrichtigungen
find-notifications-words = popups toasts karten verlauf mako dunst ecke position ort breite zeitlimit dauer sekunden wie viele
find-screenshots = Bildschirmfotos
find-screenshots-words = bildschirmfoto screenshot aufnahme bearbeiten bild markieren beschriften zuschneiden ausschneiden satty swappy danach
find-notification-look = Aussehen der Benachrichtigungen
find-notification-look-words = karten ecken radius deckkraft farbe hintergrund umriss rahmen stil
find-volume-and-brightness-pop-up = Pop-up für Lautstärke und Helligkeit
find-volume-and-brightness-pop-up-words = osd bildschirmanzeige anzeige popup position ort oben mitte unten größe farbe primär sekundär tertiär dauer feststelltaste caps num lock
find-night-light = Nachtlicht
find-night-light-words = wärme kelvin farbtemperatur blaulicht blau licht zeitplan sonnenuntergang sonnenaufgang
find-default-apps = Standard-Apps
find-default-apps-words = anwendungen öffnen mit dateitypen zuordnungen mimeapps standard auswählen
find-default-web-browser = Standard-Webbrowser
find-default-web-browser-words = browser internet web links http firefox chrome
find-default-email-app = Standard-E-Mail-App
find-default-email-app-words = mail e-mail mailto client thunderbird
find-default-file-manager = Standard-Dateimanager
find-default-file-manager-words = dateien ordner verzeichnis durchsuchen
find-default-terminal = Standard-Terminal
find-default-terminal-words = terminal emulator konsole shell im terminal öffnen xdg-terminal-exec
find-default-text-editor = Standard-Texteditor
find-default-text-editor-words = editor text code reiner quelltext
find-default-music-and-video-players = Standard-Player für Musik und Video
find-default-music-and-video-players-words = audio medien player video film lieder musik
find-default-picture-viewer = Standard-Bildbetrachter
find-default-picture-viewer-words = bild foto bilder betrachter
find-default-pdf-and-document-reader = Standard-Reader für PDFs und Dokumente
find-default-pdf-and-document-reader-words = pdf dokumente reader leser comics epub
find-default-archive-manager = Standard-Archivmanager
find-default-archive-manager-words = zip tar archive komprimieren entpacken
find-default-calendar = Standard-Kalender
find-default-calendar-words = ics kalender termine webcal
find-clipboard-history = Verlauf der Zwischenablage
find-clipboard-history-words = kopieren einfügen kopien zwischenablage manager verlauf anheften merken behalten neustart speichern passwörter
find-keyboard-shortcuts = Tastenkürzel
find-keyboard-shortcuts-words = tasten belegen hotkeys shortcuts befehle msg app-starter
find-window-gaps-borders-and-corners = Fensterabstände, Rahmen und Ecken
find-window-gaps-borders-and-corners-words = abstände lücken rahmen ecken abgerundet schatten nicht fokussiert deckkraft eng bequem geräumig fenster compositor niri hyprland sway mango
find-panel-size-compact-regular-or-roomy = Größe der Leiste: kompakt, normal oder geräumig
find-panel-size-compact-regular-or-roomy-words = höhe dicke breite abstand zwischen elementen kompakt geräumig klein groß
find-animations-off-smooth-or-snappy = Animationen: aus, weich oder flott
find-animations-off-smooth-or-snappy-words = softcore bewegung tempo schnell langsam flott weich aus
find-when-the-screen-dims-locks-and-sleeps = Wann der Bildschirm dunkler wird, sperrt und schläft
find-when-the-screen-dims-locks-and-sleeps-words = leerlauf zeit abdunkeln sperren bereitschaft ruhezustand bildschirme aus akku sparen ausgewogen entspannt minuten
find-about-rivet-shell = Über Rivet Shell
find-about-rivet-shell-words = version lizenz
search-no-settings-match = Keine passenden Einstellungen
search-results = { $count ->
        [one] 1 Ergebnis
       *[other] { $count } Ergebnisse
    }
search-in-advanced = { $place }, unter Erweitert
ipc-not-running = Rivet Shell läuft in dieser Sitzung nicht

## The command line

cli-help-about = Rivet Shell: Leiste, Dock, App-Starter, Widgets und Hintergrundbild für Wayland-Desktops
cli-help-usage = Aufruf:
cli-help-start = Die Shell in dieser Wayland-Sitzung starten
cli-help-settings = Das Einstellungsfenster
cli-help-colors = Mit matugen die Desktop-Farben aus einem Bild erzeugen
cli-help-palette =
    Stattdessen eine mitgelieferte Palette für die Farben nehmen
    (ohne Namen: alle auflisten)
cli-help-plugin =
    Plugins von anderen: die installierten, die geteilten sowie
    eines hinzufügen oder entfernen. install nimmt auch den Ordner
    eines Plugins, ein .tar.gz oder eine Adresse
cli-help-ai = Nutzung der KI-Tarife, so wie das KI-Element der Leiste sie liest
cli-help-lock =
    Den Bildschirm sperren (bei Untätigkeit und vor dem
    Ruhezustand macht die Shell das selbst); --preview zeigt
    die Sperre, ohne zu sperren
cli-help-greeter =
    Der Anmeldebildschirm für greetd: startet rivet-greeter mit
    denselben Wörtern, wenn es installiert ist, sonst zeigt ihn
    die Shell selbst; sudo rivet-shell greeter --setup legt seinen
    gemeinsamen Ordner an
cli-help-msg =
    Der laufenden Shell etwas sagen: launcher, control-center, calendar,
    power, network, bluetooth, battery, ai, weather, sound, media, overview,
    clipboard (jedes öffnet oder schließt); clipboard N (kopiert die
    N-te Kopie der Liste erneut), clipboard clear; volume up|down|mute|N,
    mic mute, brightness up|down|N, media play-pause|next|previous|raise,
    dnd, night-light, keep-awake (jedes schaltet ein oder aus);
    subpanel NAME (öffnet oder schließt diese Unterleiste; dazu open,
    close oder stay); lock, unlock, settings,
    wallpaper PATH|random|next|previous, reload, quit
cli-help-desktop-entry =
    Die Einstellungen von Rivet Shell in den App-Starter eintragen
    (für diesen Benutzer)
cli-help-service =
    Die Shell als systemd-Dienst mit der Sitzung starten (für diesen
    Benutzer); --remove-service entfernt den Dienst wieder
cli-help-help = Diese Hilfe
cli-help-version = Die Version
cli-help-after =
    Starte sie aus deinem Compositor (niri: { $niri }; Hyprland ab 0.57,
    in hyprland.lua: { $lua };
    Hyprland vor 0.57, in hyprland.conf: { $conf }; Sway: { $sway }) oder mit
    --install-service als Dienst, wenn der Compositor die grafische Sitzung von systemd
    startet (niri-session, uwsm). Lege `rivet-shell msg launcher` auf eine Taste und
    `rivet-shell msg hud` für das HUD auf eine weitere. Die Shell läuft mit niri, Hyprland,
    Sway, river, labwc, Wayfire und COSMIC, nicht mit GNOME, und braucht matugen für Farben
    aus dem Hintergrundbild.
cli-msg-what = msg was? ({ $commands })
cli-unknown-command = Unbekannter Befehl { $command } (siehe --help)

# The overview, the wallpaper item and the Desktop page.
item-wallpaper = Hintergrundbild
item-wallpaper-about = Klicken für die Hintergrundbilder.
access-overview = Übersicht
overview-home = Start
overview-media = Medien
overview-customize = Anpassen
overview-done = Fertig
overview-add = Zur Startseite hinzufügen
overview-remove = Entfernen
overview-move-earlier = Nach vorne
overview-move-later = Nach hinten
overview-make-wide = Breiter machen
overview-make-narrow = Schmaler machen
overview-nothing-here-yet = Noch nichts hier. Wähle Anpassen, um etwas hinzuzufügen.
overview-turned-off-in-plugins = In den Plugins ausgeschaltet
wall-pop-wallpaper-settings = Hintergrundbild-Einstellungen
wall-pop-previous-picture = Vorheriges Bild
wall-pop-random-picture = Zufälliges Bild
wall-pop-next-picture = Nächstes Bild
settings-desktop = Desktop
set-nav-the-overview-and-the-hud = Die Übersicht und das HUD
settings-open-the-overview-from-the-clock = Übersicht über die Uhr öffnen
settings-customize-the-overview = Übersicht anpassen
settings-reset-the-overview = Übersicht zurücksetzen
settings-open-the-overview = Übersicht öffnen
set-item-opts-open-the-overview-when-clicked = Beim Klicken die Übersicht öffnen
section-overview = Übersicht
section-overview-tabs = Reiter der Übersicht
find-overview = Übersicht
find-overview-words = dashboard uhr klick reiter medien kalender schnelleinstellungen wetter hintergrund
find-overview-tabs = Reiter der Übersicht
find-overview-tabs-words = reihenfolge anzeigen ausblenden medien kalender schnelleinstellungen wetter hintergrund

section-title-bars = Titelleisten
settings-title-bars-look = Knopfstil
settings-title-bars-side = Knopfseite
settings-title-bars-buttons = Knöpfe
settings-title-bars-title = Titel
settings-title-bars-height = Höhe
settings-title-bars-icon = App-Symbol
settings-title-bars-unfocused = Andere Fenster
settings-title-bars-match = Wie der Stil
settings-title-bars-match-is = Wie der Stil ({ $name })
settings-title-bars-show = Zeigen
settings-title-bars-hide = Ausblenden
settings-title-bars-sample-focused = Fenster im Fokus
settings-title-bars-sample-other = Ein anderes Fenster
settings-title-bars-toolkits = GTK- und KDE-Apps übernehmen die Knopfseite und die Knöpfe, die du hier wählst.
find-title-bars = Titelleisten
find-title-bars-words = dekorationen fenster knöpfe schließen minimieren maximieren ampel links rechts seite höhe app symbol unfokussiert gtk kde rahmen

section-windows = Fenster
section-keyboard-and-touchpad = Tastatur und Touchpad
set-softcore-page-a-softcore-setting = Eine Softcore-Einstellung. Klicke, um sie auf der Softcore-Seite zu sehen.
set-softcore-page-see-setting = { $setting } auf der Softcore-Seite ansehen

## What rivet-shell prints on the command line
cli-no-own-path = Programmdatei nicht gefunden: { $error }
cli-couldnt-write = { $path } konnte nicht geschrieben werden: { $error }
cli-couldnt-remove = { $path } konnte nicht entfernt werden: { $error }
cli-no-systemctl = systemctl ist nicht installiert, daher lässt sich hier kein Dienst einrichten
cli-systemctl-failed = systemctl --user { $args } ist fehlgeschlagen: { $error }
cli-service-not-installed = der Dienst ist für diesen Benutzer nicht installiert
cli-added = { $path } hinzugefügt
cli-removed = { $path } entfernt
cli-service-added = Rivet Shell startet jetzt mit deiner Sitzung. Entferne seine Zeile aus den Einstellungen deines Compositors und melde dich dann neu an oder führe aus: { $command }
cli-service-removed = Starte Rivet Shell ab jetzt über die Einstellungen deines Compositors.
cli-settings-window-failed = das Einstellungsfenster konnte nicht geöffnet werden: { $error }
cli-colors-made = Farben aus { $path } erzeugt
cli-no-palette = keine Palette namens „{ $name }“ (rivet-shell palette listet sie auf)
cli-already-running = läuft in dieser Sitzung bereits (rivet-shell msg quit beendet es)
cli-plugin-what = plugin was? (list, available, install NAME, remove NAME)
cli-plugin-official = offiziell
cli-plugin-third-party = Drittanbieter
cli-plugin-needs = { $from }, benötigt { $app }
cli-plugin-on = an
cli-plugin-off = aus
cli-plugin-revoked = gesperrt: { $why }
cli-plugin-needs-mark = (benötigt { $app })
cli-plugin-installed-mark = (installiert)
cli-plugin-none-shared = Noch sind keine Plugins geteilt.
cli-plugin-unknown = kein geteiltes Plugin heißt { $name } (siehe rivet-shell plugin available)
cli-plugin-installed = { $name } wurde in { $folder } installiert.
cli-plugin-turn-on = Schalte es unter Einstellungen, Plugins ein.
cli-greeter-fallback = { $path } konnte nicht gestartet werden ({ $error }), daher läuft der Anmeldebildschirm über Rivet Shell.
cli-greeter-unknown = rivet-shell greeter kennt { $word } nicht. Starte es ohne Zusätze für den Anmeldebildschirm oder mit --setup.
cli-greeter-no-folder = { $path } konnte nicht angelegt werden ({ $error }). Führe dies mit sudo aus.
cli-greeter-made = { $path } wurde angelegt. Die Rivet Shell jeder Person legt nun ihr Hintergrundbild und Aussehen dort ab.
cli-greeter-config = Um den Anmeldebildschirm zu nutzen, lege in { $file } die Standardsitzung von greetd fest:
cli-greeter-after = Ändere dann dein Hintergrundbild (oder starte Rivet Shell neu), damit deines abgelegt wird, und starte greetd neu.

## Printers

printers-program-is-missing = { $program } ist nicht installiert
printers-took-too-long = Das Drucksystem hat zu lange nicht geantwortet
printers-it-didnt-work = Das hat nicht geklappt
printers-the-server-refused = Der Druckserver hat abgelehnt: Dein Konto braucht dort Administratorrechte
printers-needs-an-administrator-without-pkexec = Dafür sind Administratorrechte nötig, und pkexec ist nicht installiert
printers-needs-an-administrators-password = Dafür ist ein Administratorpasswort nötig
printers-no-driver-for-it = Für diesen Drucker ist kein Treiber installiert
printers-demo-office = Bürolaser
printers-demo-study = Arbeitszimmer
printers-demo-photo = Foto-Tintenstrahler

## Settings: printers

set-printers-ready = Bereit
set-printers-printing = Druckt
set-printers-paused = Angehalten
set-printers-offline = Offline
set-printers-out-of-paper = Kein Papier
set-printers-needs-attention = Braucht Aufmerksamkeit
set-printers-default = Standard
set-printers-waiting = Wartet
set-printers-set-as-default = Als Standard festlegen
set-printers-pause-printer = Drucker anhalten
set-printers-resume-printer = Drucker fortsetzen
set-printers-print-test-page = Testseite drucken
set-printers-advanced-settings = Erweiterte Einstellungen
set-printers-opens-cups-in-the-browser = Öffnet die CUPS-Webseite im Browser.
set-printers-remove = Entfernen
set-printers-remove-this-printer = { $name } entfernen?
set-printers-keep-it = Behalten
set-printers-queue = Warteschlange
set-printers-cancel-job = Auftrag abbrechen
set-printers-pause-job = Auftrag anhalten
set-printers-resume-job = Auftrag fortsetzen
set-printers-reading = Drucker werden gelesen…
set-printers-printing-needs-cups = CUPS, das das Drucken übernimmt, ist nicht installiert
set-printers-install-the-cups-package = Installiere das Paket cups, um Drucker hinzuzufügen.
set-printers-cups-isnt-running = CUPS, das das Drucken übernimmt, läuft nicht
set-printers-install-cups-then-start-it = Installiere das Paket cups, falls es fehlt, und starte es dann.
set-printers-advanced-has-the-command = Wechsle zu „Erweitert“, dort steht der Befehl, der es startet.
set-printers-start-cups = CUPS starten
set-printers-no-printers-yet = Noch keine Drucker. Füge unten einen hinzu.
set-printers-find-printers = Drucker suchen
set-printers-looking = Suche läuft…
set-printers-find-as-administrator = Als Administrator suchen
set-printers-finding-printers-needs-an-administrator = Die Druckersuche braucht hier ein Administratorpasswort.
set-printers-no-new-printers-found = Keine neuen Drucker gefunden.
set-printers-add = Hinzufügen
set-printers-address = Druckeradresse
set-printers-a-host-name-or-a-device-address = Ein Name wie printer.local oder eine vollständige Adresse wie ipp://printer.local/ipp/print.
set-printers-adding = Drucker wird hinzugefügt…

## Settings: printers, in the sidebar and search

settings-printers = Drucker
set-nav-printers-their-queues-and-adding-one = Deine Drucker, ihre Warteschlangen und neue hinzufügen
section-printers = Drucker
section-add-a-printer = Drucker hinzufügen
find-printers = Drucker
find-printers-words = drucken druck cups warteschlange auftrag papier standard testseite entfernen
find-add-a-printer = Drucker hinzufügen
find-add-a-printer-words = suchen netzwerk usb wlan ipp airprint installieren neu

## Accessibility page
settings-accessibility = Barrierefreiheit
set-nav-contrast-text-size-and-motion = Kontrast, Textgröße und Bewegung
section-seeing = Sehen
section-motion = Bewegung
set-access-high-contrast = Hoher Kontrast
set-access-high-contrast-hint = Schlichte Hintergründe, Text in voller Stärke und ein Rand um jedes Bedienelement.
set-access-text-size = Textgröße
set-access-text-size-hint = Macht Text in den Rivetsoft-Apps größer, zusätzlich zur eigenen Größe jeder App.
set-access-reduce-motion = Bewegung reduzieren
set-access-reduce-motion-hint = Leisten, Pop-ups und Fenster erscheinen und verschwinden sofort, statt zu gleiten, zu blenden oder zu federn.
find-high-contrast = Hoher Kontrast
find-high-contrast-words = barrierefreiheit kontrast sehen sehschwäche lesbar umriss schwarz weiß stark
find-larger-text = Größerer Text
find-larger-text-words = barrierefreiheit textgröße schrift skalierung größer groß zoom sehen
find-reduce-motion = Bewegung reduzieren
find-reduce-motion-words = barrierefreiheit animationen bewegung übelkeit still gleiten blenden federn
section-zoom = Zoom
section-typing = Tippen
set-access-zoom-keys = Super+Alt+8 schaltet ihn ein oder aus; Super+Alt+= und Super+Alt+- zoomen hinein und heraus.

## The Start Menu, and plugins' own popups

plugin-start-menu-name = Startmenü
plugin-start-menu-description = Deine Apps, angeheftete Apps, zuletzt geöffnete Dateien und die Ein/Aus-Knöpfe in einem Menü
start-menu-start = Start
start-menu-search-hint = Apps und Dateien suchen
start-menu-pinned = Angeheftet
start-menu-all-apps = Alle Apps
start-menu-pins-go-here = Angeheftete Apps erscheinen hier. Rechtsklicke auf eine App, um sie anzuheften.
start-menu-recent = Zuletzt geöffnet
start-menu-recent-files-show-up-here = Dateien, die du öffnest, erscheinen hier.
start-menu-back = Zurück
start-menu-by-category = Kategorien
start-menu-a-to-z = A bis Z
start-menu-pin-to-start = An Start anheften
start-menu-unpin-from-start = Von Start lösen
view-type-to-search = Tippe, um zu suchen
view-apps = Apps
view-other-results = Weitere Treffer
view-drag-or-ctrl-arrows-to-move = Ziehe sie oder drücke Strg und eine Pfeiltaste, um sie zu verschieben
view-category-accessories = Zubehör
view-category-development = Entwicklung
view-category-education = Bildung
view-category-games = Spiele
view-category-graphics = Grafik
view-category-internet = Internet
view-category-office = Büro
view-category-science = Wissenschaft
view-category-sound-and-video = Ton und Video
view-category-settings = Einstellungen
view-category-system = System
view-category-other = Sonstiges
set-plugins-needs-a-newer-rivet-shell = Braucht eine neuere Rivet Shell
plugin-slot-from = { $label } ({ $plugin })
set-plugins-asks-for = Fragt nach: { $list }
set-plugins-permission-apps = deinen Apps
set-plugins-permission-launch = dem Öffnen von Apps und Dateien
set-plugins-permission-pins = den angehefteten Apps im Dock
set-plugins-permission-recent = zuletzt geöffneten Dateien
set-plugins-permission-user = deinem Namen und Bild
set-plugins-permission-power = dem Sperren und den Ein/Aus-Knöpfen
set-plugins-permission-keys = der Super-Taste
osk-name = Bildschirmtastatur
osk-keys = Tasten
osk-shift = Umschalt
osk-ctrl = Strg
osk-caps = Fest
osk-caps-lock = Feststelltaste
osk-escape = Escape
osk-backspace = Rücktaste
osk-tab = Tabulator
osk-enter = Eingabe
osk-space = Leertaste
osk-left = Links
osk-right = Rechts
osk-up = Oben
osk-down = Unten
osk-home = Pos1
osk-end = Ende
osk-page-up = Bild auf
osk-page-down = Bild ab
osk-insert = Einfügen
osk-delete = Entfernen
osk-page-up-short = Bild↑
osk-page-down-short = Bild↓
osk-insert-short = Einfg
osk-delete-short = Entf
osk-letters = Buchstaben
osk-symbols = Symbole
osk-smaller = Kleinere Tasten
osk-larger = Größere Tasten
osk-dock = Am unteren Rand andocken
osk-float = Frei schweben
osk-hide = Tastatur ausblenden
osk-move = Tastatur verschieben
osk-no-typing = Dieser Desktop nimmt keine Eingaben von einer Bildschirmtastatur an.
osk-no-layout = Die Tastaturbelegung ließ sich nicht lesen, daher hat die Bildschirmtastatur keine Tasten zu zeigen.
bar-on-screen-keyboard = Bildschirmtastatur
item-keyboard = Tastatur
item-keyboard-about = Blendet die Bildschirmtastatur ein oder aus.
section-on-screen-keyboard = Bildschirmtastatur
find-on-screen-keyboard = Bildschirmtastatur
find-on-screen-keyboard-words = barrierefreiheit virtuelle tastatur touch tippen klicken tasten zeiger maus verweilen einrasten
set-access-osk = Bildschirmtastatur
set-access-osk-hint = Tippen durch Klicken auf Tasten am Bildschirm. Das Element „Tastatur“ auf der Seite „Leisten“ blendet sie ein und aus.
set-access-osk-auto = Einblenden, wenn ein Textfeld bereit zum Tippen ist
set-access-osk-float = Frei schweben, statt unten anzudocken
set-access-osk-size = Tastengröße
set-access-osk-dwell = Tippen durch Verweilen des Zeigers auf einer Taste
set-access-osk-dwell-hint = Zum Tippen, ohne eine Maustaste zu drücken.
set-access-osk-dwell-time = Verweilen für
set-access-osk-seconds = { $seconds } s
item-input-source = Eingabequelle
item-input-source-about = Die verwendete Eingabemethode oder Tastaturbelegung. Klicken zum Wechseln.
section-input-methods = Eingabemethoden
find-input-methods = Eingabemethoden
find-input-methods-words = ime fcitx5 ibus chinesisch japanisch koreanisch pinyin mozc hangul cjk sprache tastatur tippen xmodifiers
set-input-none = Installiere fcitx5 oder IBus, um Chinesisch, Japanisch oder Koreanisch zu tippen.
set-input-running = { $name } läuft
set-input-not-running = { $name } ist installiert, läuft aber nicht
set-input-start = { $name } mit der Sitzung starten
set-input-start-hint = Sie startet beim Anmelden, und auch X11-Apps können sie nutzen.
set-input-configure = Einrichten…

## Rivet Lockbox: the keyring's password window and the Passwords page

keyring-unlock-collection = { $collection } entsperren
keyring-choose-a-password-for-collection = Passwort für { $collection } wählen
keyring-change-the-password-for-collection = Passwort für { $collection } ändern
keyring-app-wants-to-use-your-saved-passwords = { $app } möchte deine gespeicherten Passwörter verwenden.
keyring-an-app-wants-to-use-your-saved-passwords = Eine App möchte deine gespeicherten Passwörter verwenden.
keyring-use-your-login-password-to-unlock-it-when-you-log-in = Nimm dein Anmeldepasswort, dann wird er beim Anmelden entsperrt.
keyring-apps-keep-their-saved-passwords = Deine gespeicherten Passwörter bleiben, wie sie sind.
keyring-password = Passwort
keyring-new-password = Neues Passwort
keyring-new-password-again = Neues Passwort wiederholen
keyring-wrong-password-try-again = Das Passwort war falsch. Versuch es noch einmal.
keyring-the-passwords-didnt-match = Die Passwörter stimmen nicht überein. Versuch es noch einmal.
keyring-unlock = Entsperren
keyring-next = Weiter
keyring-create = Erstellen
keyring-change = Ändern
settings-passwords = Passwörter
set-nav-saved-passwords-and-when-they-lock = Gespeicherte Passwörter und wann sie sperren
section-saved-passwords = Gespeicherte Passwörter
section-keyring = Schlüsselbund
find-saved-passwords = Gespeicherte Passwörter
find-saved-passwords-words = schlüsselbund geheimnisse lockbox kopieren löschen suchen entsperren
find-keyring-password = Schlüsselbund-Passwort
find-keyring-password-words = passwort ändern jetzt sperren bildschirm ruhezustand lockbox
set-passwords-reading = Gespeicherte Passwörter werden gelesen…
set-passwords-the-keyring-isnt-running = Rivet Lockbox ist nicht erreichbar.
set-passwords-other-keyring-answers = { $other } verwaltet jetzt gespeicherte Passwörter, daher speichern Apps hier keine neuen.
set-passwords-import-passwords = Passwörter übernehmen
set-passwords-importing = Wird übernommen… { $other } fragt eventuell in seinem eigenen Fenster nach seinem Passwort.
set-passwords-imported-counts = Übernommen: { $added }. Schon vorhanden: { $here }.
set-passwords-search = Passwörter suchen
set-passwords-none-yet = Noch keine gespeicherten Passwörter. Sie erscheinen hier, sobald eine App eines speichert.
set-passwords-locked = Gesperrt
set-passwords-unlock = Entsperren
set-passwords-untitled = Ohne Namen
set-passwords-copy = Kopieren
set-passwords-delete = Löschen
set-passwords-copy-password = Passwort kopieren
set-passwords-keep = Behalten
set-passwords-it-leaves-the-clipboard-after-30-seconds = Nach 30 Sekunden verschwindet es aus der Zwischenablage.
set-passwords-apps-will-ask-for-it-again = Die App, die es gespeichert hat, fragt erneut danach.
set-passwords-copied-cleared-in-30-seconds = Kopiert. In 30 Sekunden verschwindet es aus der Zwischenablage.
set-passwords-changed-date = Geändert am { $date }
set-passwords-that-didnt-work = Das hat nicht geklappt. Versuch es noch einmal.
set-passwords-change-password = Passwort ändern
set-passwords-lock-now = Jetzt sperren
set-passwords-lock-when-the-screen-locks = Sperren, wenn der Bildschirm gesperrt wird
set-passwords-lock-before-the-computer-sleeps = Sperren, bevor der Computer in den Ruhezustand geht

## The desktop portal's questions (src/portal)
portal-allow = Erlauben
portal-deny = Ablehnen
portal-open = Öffnen
portal-open-file = „{ $file }“ öffnen
portal-open-link = Link öffnen
portal-open-with = Öffnen mit
portal-choose-app = Wähle eine App zum Öffnen.
portal-no-apps = Keine App auf diesem Computer kann das öffnen. Installiere eine passende und versuche es erneut.
portal-share = Teilen
portal-share-details = Deinen Namen und dein Bild mit { $app } teilen?
portal-share-details-unnamed = Deinen Namen und dein Bild mit dieser App teilen?
portal-share-details-line = Die App kann zeigen, wer du bist, sieht aber dein Passwort nicht.
portal-add = Hinzufügen
portal-add-launcher = „{ $name }“ zu deinen Apps hinzufügen?
portal-launcher-web = Eine Web-App für { $target }.
portal-launcher-app = { $app } fügt sie dem Starter hinzu.
portal-launcher-unnamed = Eine App fügt sie dem Starter hinzu.
portal-launcher-name = Name
portal-print = Drucken
portal-print-title = Drucken
portal-print-named = „{ $title }“ drucken
portal-print-no-printers = Noch keine Drucker. Füge einen in den Einstellungen auf der Seite Drucker hinzu.
portal-print-printer = Drucker
portal-print-copies = Kopien
portal-print-pages = Seiten
portal-print-all = Alle
portal-print-some = Auswahl
portal-print-paper = Papier
portal-print-orientation = Ausrichtung
portal-print-portrait = Hochformat
portal-print-landscape = Querformat
portal-print-color = Farbe
portal-print-in-color = Farbe
portal-print-black-and-white = Schwarzweiß
portal-print-two-sided = Beidseitig
portal-print-one-sided = Aus
portal-print-long-edge = Lange Kante
portal-print-short-edge = Kurze Kante
settings-privacy = Datenschutz
set-nav-what-apps-may-do-and-the-apps-they-added = Was Apps dürfen, und die Apps, die sie hinzugefügt haben
section-app-permissions = App-Berechtigungen
section-added-apps = Hinzugefügte Apps
find-app-permissions = App-Berechtigungen
find-app-permissions-words = datenschutz portal flatpak sandbox erlauben verweigern bildschirmfoto hintergrundbild kamera mikrofon standort hintergrund erneut fragen zurücksetzen
find-added-apps = Hinzugefügte Apps
find-added-apps-words = web-app starter verknüpfung portal browser installieren entfernen
find-notifications-from-each-app = Benachrichtigungen jeder App
find-notifications-from-each-app-words = portal flatpak app stumm blockieren erlauben ausschalten
set-privacy-screenshots = Bildschirmfotos ohne Nachfrage aufnehmen
set-privacy-wallpaper = Das Hintergrundbild festlegen
set-privacy-notifications = Benachrichtigungen zeigen
set-privacy-background = Im Hintergrund laufen
set-privacy-location = Deinen Standort sehen
set-privacy-camera = Die Kamera verwenden
set-privacy-microphone = Das Mikrofon verwenden
set-privacy-speakers = Ton abspielen
set-privacy-unsandboxed = Apps außerhalb einer Sandbox
set-privacy-none-asked = Noch hat keine App gefragt.
set-privacy-ask-again = Erneut Fragen
set-privacy-ask-again-hint = Diese Antwort vergessen, damit die App beim nächsten Mal fragt.
set-privacy-allowed = Erlaubt
set-privacy-not-allowed = Nicht erlaubt
set-privacy-couldnt = App-Berechtigungen konnten nicht gelesen oder geändert werden: { $e }
set-privacy-no-launchers = Noch hat keine App eine hinzugefügt.
set-privacy-remove-launcher = { $name } entfernen
set-privacy-launchers-hint = Web-Apps und Verknüpfungen, die dein Browser und andere Apps zum Starter hinzugefügt haben.
set-privacy-no-notifying-apps = Apps, die über den Desktop Benachrichtigungen senden, erscheinen hier.
portal-always-files = Diese Art von Datei immer damit öffnen
portal-always-links = Solche Links immer damit öffnen



## Settings: system services

sysbus-not-allowed = Nicht geändert, weil das Passwort nicht eingegeben wurde.
set-search-menu-search = Suchen
set-search-menu-nothing-matches = Keine Treffer.

## Settings: Date & Time

settings-date-time = Datum & Uhrzeit
set-nav-the-clock-and-time-zone = Uhr und Zeitzone
section-clock = Uhr
section-time = Uhrzeit
section-time-zone = Zeitzone
set-datetime-time = Stundenformat
set-datetime-24-hour = 24 Stunden
set-datetime-12-hour = 12 Stunden
set-datetime-date = Datum
set-datetime-no-date = Kein Datum
set-datetime-custom = Eigenes
set-datetime-shows-as = Anzeige
set-datetime-automatic-time = Uhrzeit automatisch einstellen
set-datetime-no-time-service = Es ist kein Zeitdienst installiert.
set-datetime-automatic-zone = Zeitzone automatisch einstellen
set-datetime-automatic-zone-about = Sendet deinen ungefähren Standort an Open-Meteo, um die Zone zu finden.
set-datetime-zone = Zeitzone
set-datetime-reading = Wird gelesen …
set-datetime-manual = Datum und Uhrzeit
set-datetime-year = Jahr
set-datetime-month = Monat
set-datetime-day = Tag
set-datetime-hour = Stunde
set-datetime-minute = Minute
set-datetime-set-time = Uhrzeit stellen
find-time-and-date-format = Uhrzeit- und Datumsformat
find-time-and-date-format-words = 24 stunden 12 stunden am pm uhr leiste
find-set-the-time-automatically = Uhrzeit automatisch einstellen
find-set-the-time-automatically-words = uhr netzwerk ntp synchronisieren
find-time-zone = Zeitzone
find-time-zone-words = stadt region standort sommerzeit

## Settings: Region & Language

settings-region-language = Region & Sprache
set-nav-language-and-formats = Deine Sprache und Formate
section-language = Sprache
section-whole-computer = Ganzer Computer
set-region-language = Sprache
set-region-formats = Formate
set-region-computers = Wie der Computer
set-region-same-as-language = Wie die Sprache
set-region-next-sign-in = Gilt ab der nächsten Anmeldung.
set-region-installed-only = Nur auf diesem Computer installierte Sprachen werden angezeigt.
set-region-not-set = Nicht festgelegt
set-region-use-for-everyone = Für alle verwenden
set-region-everyone-about = Gilt auch für neue Konten und den Anmeldebildschirm.
set-region-reading = Wird gelesen …
find-language = Sprache
find-language-words = region übersetzung englisch deutsch französisch spanisch japanisch chinesisch
find-formats = Formate
find-formats-words = zahlen datum währung geld papier einheiten region

## Settings: your account and other users

accounts-wrong-password = Das aktuelle Passwort ist nicht richtig.
accounts-password-not-changed = Das Passwort wurde nicht geändert.
set-user-page-name = Name
set-user-page-save = Speichern
section-password = Passwort
set-user-page-current-password = Aktuelles Passwort
set-user-page-new-password = Passwort
set-user-page-change-to = Neues Passwort
set-user-page-new-password-again = Passwort wiederholen
set-user-page-passwords-differ = Die Passwörter stimmen nicht überein.
set-user-page-change-password = Passwort ändern
set-user-page-password-changed = Passwort geändert.
section-other-users = Andere Benutzer
set-user-page-no-other-users = Noch keine anderen Benutzer.
set-user-page-administrator = Administrator
set-user-page-remove-user = { $name } entfernen
set-user-page-remove-question = { $name } entfernen? Die Dateien kannst du behalten oder löschen. Gelöschte Dateien lassen sich nicht wiederherstellen.
set-user-page-keep-files = Entfernen, Dateien behalten
set-user-page-delete-files = Entfernen, Dateien löschen
set-user-page-cancel = Abbrechen
set-user-page-add-user = Benutzer hinzufügen
set-user-page-username = Benutzername
set-user-page-username-taken = Dieser Benutzername ist vergeben.
set-user-page-username-rule = Kleinbuchstaben, Ziffern, - und _, mit einem Buchstaben am Anfang.
set-user-page-add = Hinzufügen
find-change-your-password = Passwort ändern
find-change-your-password-words = anmeldung konto
find-other-users = Andere Benutzer
find-other-users-words = hinzufügen entfernen konto administrator personen

## Settings: keyboard, mouse, touchpad, pen and touch

nav-input = Eingabe
settings-keyboard = Tastatur
settings-mouse = Maus
settings-touchpad = Touchpad
settings-pen-touch = Stift und Touch
set-nav-layouts-typing-and-input-methods = Belegungen, Tippen und Eingabemethoden
set-nav-pointer-buttons-and-scrolling = Zeiger, Tasten und Scrollen
set-nav-taps-scrolling-and-gestures = Tippen, Scrollen und Gesten
set-nav-which-screen-pens-and-touch-work-on = Auf welchem Bildschirm Stift und Finger wirken
section-layouts = Belegungen
section-special-keys = Sondertasten
section-pointer = Zeiger
section-scrolling = Scrollen
section-clicking = Klicken
section-gestures = Gesten
section-pen-tablet = Grafiktablett
section-touchscreen = Touchscreen
set-inputs-add-layout = Belegung hinzufügen…
set-inputs-remove-layout = { $name } entfernen
set-inputs-up = Nach oben
set-inputs-down = Nach unten
set-inputs-switch-with = Belegung wechseln mit
set-inputs-no-shortcut = Kein Kürzel
set-inputs-both-shifts = Beide Umschalttasten
set-inputs-per-window = Belegung je Fenster merken
set-inputs-repeat-delay = Verzögerung vor der Wiederholung
set-inputs-repeat-speed = Wiederholrate
set-inputs-try-it = Ausprobieren
set-inputs-hold-a-key = Taste gedrückt halten
set-inputs-numlock = Num-Taste beim Anmelden einschalten
set-inputs-compose = Compose-Taste
set-inputs-caps-usual = Feststelltaste
set-inputs-caps-escape = Escape
set-inputs-caps-control = Strg
set-inputs-caps-swap = Mit Escape tauschen
set-inputs-caps-off = Aus
set-inputs-none = Keine
set-inputs-custom = Eigene
set-inputs-right-alt = Rechte Alt-Taste
set-inputs-right-ctrl = Rechte Strg-Taste
set-inputs-menu-key = Menütaste
set-inputs-right-super = Rechte Super-Taste
set-inputs-speed = Geschwindigkeit
set-inputs-acceleration = Beschleunigung
set-inputs-default = Standard
set-inputs-adaptive = Adaptiv
set-inputs-flat = Gleichmäßig
set-inputs-primary-button = Primäre Taste
set-inputs-left = Links
set-inputs-right = Rechts
set-inputs-middle-paste = Mit mittlerer Taste einfügen
set-inputs-natural-scrolling = Natürliches Scrollen
set-inputs-wheel-speed = Mausrad-Geschwindigkeit
set-inputs-off-while-typing = Beim Tippen ignorieren
set-inputs-tap-to-click = Tippen zum Klicken
set-inputs-tap-and-drag = Tippen und ziehen
set-inputs-right-click = Rechtsklick
set-inputs-by-corner = Ecke unten rechts
set-inputs-two-fingers = Zwei Finger
set-inputs-scroll-with = Scrollen mit
set-inputs-the-edge = Dem Rand
set-inputs-gestures = Gesten
set-inputs-three-fingers = Drei Finger hoch und runter
set-inputs-workspaces = Arbeitsfläche wechseln
set-inputs-overview = Übersicht öffnen
set-inputs-gesture-speed = Gestengeschwindigkeit
set-inputs-display = Bildschirm
set-inputs-automatic = Automatisch
set-inputs-middle-click = Mittelklick
set-inputs-back = Zurück
set-inputs-forward = Vorwärts
set-inputs-nothing = Nichts
set-inputs-lower-button = Untere Stifttaste
set-inputs-upper-button = Obere Stifttaste
find-keyboard-layouts = Tastaturbelegungen
find-keyboard-layouts-words = sprache variante wechseln
find-key-repeat = Tastenwiederholung
find-key-repeat-words = verzögerung rate halten num-taste
find-caps-lock-and-compose-key = Feststelltaste und Compose-Taste
find-caps-lock-and-compose-key-words = akzente sonderzeichen
find-mouse-speed = Mausgeschwindigkeit
find-mouse-speed-words = zeiger empfindlichkeit beschleunigung linkshänder einfügen
find-mouse-scrolling = Scrollen mit der Maus
find-mouse-scrolling-words = mausrad richtung umkehren
find-tap-to-click = Tippen zum Klicken
find-tap-to-click-words = touchpad ziehen rechtsklick
find-touchpad-scrolling = Scrollen mit dem Touchpad
find-touchpad-scrolling-words = zwei finger rand
find-touchpad-gestures = Touchpad-Gesten
find-touchpad-gestures-words = wischen drei finger
find-pen-tablet = Grafiktablett
find-pen-tablet-words = zeichnen stift tasten bildschirm
find-touchscreen = Touchscreen
find-touchscreen-words = berührung bildschirm
settings-startup-apps = Autostart
set-nav-apps-that-open-when-you-sign-in = Apps, die beim Anmelden geöffnet werden
set-startup-none = Beim Anmelden wird nichts geöffnet.
set-startup-remove = { $name } entfernen
set-startup-add-app = App hinzufügen
set-startup-add-command = Befehl hinzufügen
set-startup-name = Name
set-startup-command = Befehl
set-startup-add = Hinzufügen
section-startup-apps = Autostart-Apps
section-add = Hinzufügen
find-startup-apps = Autostart-Apps
find-startup-apps-words = Autostart anmelden Login hochfahren automatisch öffnen
find-add-a-startup-app = Autostart-App hinzufügen
find-add-a-startup-app-words = Autostart Befehl Skript beim Anmelden ausführen
settings-login-screen = Anmeldebildschirm
set-nav-what-you-see-before-you-sign-in = Was du vor dem Anmelden siehst
set-login-update = Aktualisiere Rivet Greeter, um das zu ändern.
set-login-set-up = Einrichten
set-login-use = Rivet Greeter verwenden
set-login-on = Rivet Greeter ist dein Anmeldebildschirm.
set-login-other = Mit diesem Computer startet ein anderer Anmeldebildschirm.
set-login-undo = Letzte Änderung rückgängig machen
set-login-follow = Mein Hintergrundbild und meine Farben verwenden
set-login-desktop = Desktop
set-login-last-used = Der zuletzt verwendete
set-login-auto = Automatisch anmelden
set-login-auto-other = Meldet { $name } automatisch an
set-login-show = { $name } anzeigen
login-not-installed = Rivet Greeter ist nicht installiert.
section-login-screen = Anmeldebildschirm
section-signing-in = Anmelden
section-people = Personen
find-login-screen = Anmeldebildschirm
find-login-screen-words = Greeter anmelden greetd Displaymanager Login
find-login-screen-wallpaper = Hintergrundbild des Anmeldebildschirms
find-login-screen-wallpaper-words = Greeter Hintergrund Farben Thema vor der Anmeldung
find-automatic-login = Automatische Anmeldung
find-automatic-login-words = Autologin ohne Passwort Standardsitzung Desktop
find-users-on-the-login-screen = Benutzer auf dem Anmeldebildschirm
find-users-on-the-login-screen-words = Konto ausblenden Liste Personen anzeigen
set-updates-tray = Rivet Manager im Infobereich behalten
set-updates-tray-hint = Er startet bei der Anmeldung und zeigt einen Punkt, wenn Updates bereit sind.
set-updates-notify = Eine Benachrichtigung senden, wenn Updates bereit sind
set-updates-look-for = Nach Updates suchen
set-updates-only-at-sign-in = nur bei der Anmeldung
set-updates-every-day = täglich
set-updates-every-hours = alle { $count } Stunden
set-updates-stable = Stable
set-updates-alpha = Alpha
set-updates-edge = Edge
set-updates-stable-hint = Apps ohne stabile Version bekommen ihre Alpha-Versionen.
set-updates-alpha-hint = Alpha-Versionen jeder App, sobald sie erscheinen.
set-updates-edge-hint = Der neueste Code jeder App, jede Nacht gebaut. Er kann kaputt sein.
set-updates-other = { $updater } aktualisiert dieses System.
set-updates-open = { $updater } öffnen
set-updates-system-on = Das System mit Rivet Manager aktualisieren
set-updates-mixtape = Ein Update deckt die Pakete des Systems, den Rivetsoft-Desktop und Flatpak-Apps ab.
set-updates-through = Updates laufen über { $program }, und Flatpak-Apps werden mit aktualisiert.
set-updates-needs-packagekit = Braucht PackageKit, das hier nicht installiert ist.
set-updates-image = Dieses System wird als ganzes Abbild aktualisiert, also überlässt Rivet Manager ihm die Updates.
set-updates-live = Eine Live-Sitzung wird nicht aktualisiert. System-Updates beginnen, sobald sie installiert ist.
settings-updates = Updates
section-system-updates = System-Updates
section-tray = Infobereich
section-versions = Versionen
set-updates-manager = Rivet Manager öffnen
set-nav-how-updates-arrive-and-which-versions-you-get = Wie Updates ankommen und welche Versionen du bekommst
find-system-updates = Systemupdates
find-system-updates-words = Upgrade Pakete Flatpak pacman Rivet Manager aktualisieren
find-update-tray-icon = Update-Symbol in der Leiste
find-update-tray-icon-words = Benachrichtigung suchen wie oft Rivet Manager
find-update-channel = Update-Kanal
find-update-channel-words = stabil Alpha Edge nächtlich Vorabversion Versionen
cli-help-settings-updates = Einstellungen auf der Seite „Updates“ öffnen

## AI tools

help-mcp = Seine Werkzeuge für KI-Assistenten über Standardein- und -ausgabe anbieten
prefs-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
settings-ai-tools = KI-Werkzeuge
find-ai-tools = KI-Werkzeuge
find-ai-tools-words = assistent mcp claude codex chatgpt agent automatisierung erlauben fragen berechtigung kopieren einrichten
tool-status = Status des Desktops ansehen
tool-status-about = Lautstärke, Helligkeit, was gerade läuft, Netzwerk und Akku ansehen und ob „Nicht stören“, Nachtlicht und Wachhalten an sind.
tool-set_volume = Lautstärke einstellen
tool-set_volume-about = Einstellen, wie laut der Computer ist, oder ihn stummschalten.
tool-set_brightness = Helligkeit einstellen
tool-set_brightness-about = Einstellen, wie hell der eingebaute Bildschirm ist.
tool-control_media = Wiedergabe steuern
tool-control_media-about = Im Player, den die Leiste zeigt, abspielen, pausieren, stoppen oder überspringen.
tool-turn = Schnelleinstellung ein- oder ausschalten
tool-turn-about = „Nicht stören“, Nachtlicht oder Wachhalten ein- oder ausschalten.
tool-set_wallpaper = Hintergrundbild ändern
tool-set_wallpaper-about = Ein Bild auf den Desktop legen und die aus dem Hintergrundbild erzeugten Farben anpassen.
tool-lock_screen = Bildschirm sperren
tool-lock_screen-about = Den Bildschirm sperren, genau wie die Sperrtaste der Person.

## AI tools: notifications

tool-list_notifications = Benachrichtigungen lesen
tool-list_notifications-about = Die Benachrichtigungen aus der Liste der Leiste lesen, die neuesten zuerst.
