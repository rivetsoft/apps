# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

help-title = Rivet Gauge: sehen, womit der Computer beschäftigt ist, und beenden, was ihn ausbremst
help-usage = Aufruf:
help-open = Das Fenster öffnen
help-screenshot = Das Fenster mit Beispieldaten zeichnen und speichern
help-desktop-entry = Rivet Gauge für diesen Benutzer zum App-Starter hinzufügen
help-mcp = Seine Werkzeuge für KI-Assistenten über Standardein- und -ausgabe anbieten
help-version = Die Version ausgeben
help-pages =
    Das Fenster hat vier Seiten: Prozesse (sortieren, suchen, beenden, anhalten oder ihre
    Priorität ändern, als Liste oder Baum), Ressourcen (Prozessor, Arbeitsspeicher, Datenträger,
    Netzwerk und Grafik der letzten Minute), Dateisysteme (der Platz auf jedem) und Autostart-Apps.
cli-added = { $path } hinzugefügt
error-unknown-option = unbekannte Option { $option }
heading-this-computer = Dieser Computer
section-processes = Prozesse
section-resources = Ressourcen
section-file-systems = Dateisysteme
section-startup = Autostart-Apps
menu-file = Datei
menu-edit = Bearbeiten
menu-view = Ansicht
menu-process = Prozess
menu-help = Hilfe
menu-priority = Priorität
priority-very-high = Sehr hoch
priority-high = Hoch
priority-normal = Normal
priority-low = Niedrig
priority-very-low = Sehr niedrig
tip-show-sidebar = Seitenleiste zeigen
tip-hide-sidebar = Seitenleiste ausblenden
tip-menu = Menü
tip-end = Den gewählten Prozess bitten, sich zu beenden
tip-tree = Jeden Prozess unter dem zeigen, der ihn gestartet hat
tip-properties = Details und offene Dateien des gewählten Prozesses
button-end-process = Prozess beenden
find-a-process = Prozess suchen
mine = Meine
every-users = Alle Benutzer
col-name = Name
col-cpu = CPU
col-memory = Speicher
col-disk = Datenträger
col-pid = PID
col-user = Benutzer
name-paused = { $name } · Angehalten
row-described = { $cpu } CPU, { $memory }
no-processes = Keine Prozesse
no-match = Kein Prozess passt zu „{ $query }“
ask-end = „{ $name }“ beenden?
ask-end-yes = Prozess beenden
ask-end-line = Was nicht gespeichert ist, kann verloren gehen.
ask-force-quit = „{ $name }“ sofort beenden?
ask-force-quit-yes = Sofort beenden
ask-force-quit-line = Er endet sofort, ohne etwas zu speichern.
ask-end-tree = „{ $name }“ und seine Unterprozesse beenden?
ask-end-tree-yes = Beenden
ask-end-tree-line = Jeder Prozess, den er gestartet hat, endet auch, und Ungespeichertes kann verloren gehen.
done-asked-to-end = { $name } gebeten, sich zu beenden
done-force-quit = { $name } sofort beendet
done-ended-tree = { $count ->
    [one] { $name } gebeten, sich zu beenden
   *[other] { $name } und { $count } Prozesse darunter gebeten, sich zu beenden
}
done-paused = { $name } angehalten
done-continued = { $name } läuft weiter
done-priority = Priorität von { $name } geändert
problem-couldnt-reach = { $name } nicht erreichbar
problem-couldnt-raise = Priorität von { $name } konnte nicht erhöht werden
why-another-user = Er gehört einem anderen Benutzer.
why-gone = Er ist schon beendet.
why-raise = Eine Priorität zu erhöhen braucht einen Administrator.
problem-startup = { $name } konnte nicht geändert werden
props-title = { $name }
props-process = Prozess
props-command = Befehl
props-app = App
props-flatpak = { $id } (Flatpak)
props-ids = Prozess-ID
props-ids-value = { $pid }, gestartet von { $ppid }
props-state = Zustand
props-cpu = Prozessor
props-disk-value = { $read } gelesen, { $written } geschrieben
props-threads = Threads
props-nice = Nice-Wert
props-running-for = Läuft seit
duration-hours = { $hours } h { $minutes } min
duration-minutes = { $minutes } min
props-open = { $count ->
    [one] 1 offene Datei
   *[other] { $count } offene Dateien
}
props-open-none = Was er geöffnet hat, lässt sich nicht lesen.
props-pipe = Pipe
state-running = Läuft
state-sleeping = Schläft
state-waiting = Wartet auf einen Datenträger
state-paused = Angehalten
state-zombie = Beendet, noch nicht aufgeräumt
state-idle = Untätig
card-processor = Prozessor
card-memory = Arbeitsspeicher
card-disk = Datenträgeraktivität
card-network = Netzwerk
card-graphics = Grafik
card-temperatures = Temperaturen
card-battery = Akku
cores = { $count ->
    [one] 1 Kern
   *[other] { $count } Kerne
}
cores-model = { $count ->
    [one] 1 Kern · { $model }
   *[other] { $count } Kerne · { $model }
}
core-tip = Kern { $core }: { $share }
core-tip-mhz = Kern { $core }: { $share } bei { $mhz } GHz
load = Last: { $one }, { $five }, { $fifteen }
size-of = { $used } von { $total }
swap-of = Auslagerung: { $used } von { $total }
no-swap = Keine Auslagerung
cant-read = Hier nicht lesbar
not-known = Unbekannt
vram-of = { $name } · { $used } von { $total } Grafikspeicher
read = Gelesen
written = Geschrieben
received = Empfangen
sent = Gesendet
graph-processor = Der Prozessor in der letzten Minute
graph-memory = Arbeitsspeicher und Auslagerung in der letzten Minute
graph-disk = Datenträgeraktivität in der letzten Minute
graph-network = Das Netzwerk in der letzten Minute
graph-graphics = Grafik in der letzten Minute
battery-charging = Lädt
battery-charging-watts = Lädt mit { $watts } W
battery-using-watts = Verbraucht { $watts } W
celsius = { $n } °C
rpm = { $n } U/min
up-hours = Läuft seit { $hours } h { $minutes } min
up-minutes = Läuft seit { $minutes } min
percent = { $n } %
per-second = { $size }/s
no-file-systems = Keine Dateisysteme
free-of = { $free } frei von { $total }
used-share = { $share } belegt
card-startup = Bei der Anmeldung
no-startup = Keine Autostart-Apps
no-startup-line = Apps, die bei der Anmeldung starten sollen, erscheinen hier.
page-general = Allgemein
page-appearance = Aussehen
page-tools = KI-Werkzeuge
page-keyboard = Tastatur
page-about = Über
page-general-about = Wie sich Rivet Gauge verhält
page-appearance-about = Farben, Stil und Textgröße
page-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
page-keyboard-about = Tasten und was sie tun
prefs-readings = Messungen
prefs-every = Neu messen alle
prefs-seconds = { $count ->
    [one] Sekunde
   *[other] { $count } Sekunden
}
prefs-everyone = Prozesse aller Benutzer zeigen
prefs-tree = Prozesse als Baum zeigen
prefs-ask-first = Vor dem Beenden eines Prozesses fragen
prefs-window = Fenster
prefs-sidebar = Seitenleiste zeigen
about-line = Zeigt, womit der Computer beschäftigt ist, und beendet Programme, die ihn ausbremsen.
action-find = Prozess suchen
action-processes = Prozesse
action-resources = Ressourcen
action-file_systems = Dateisysteme
action-startup = Autostart-Apps
action-tree = Als Baum zeigen
action-everyone = Prozesse aller Benutzer
action-refresh = Aktualisieren
action-sidebar = Seitenleiste zeigen
action-end_process = Prozess beenden
action-force_quit = Sofort beenden
action-end_tree = Prozessbaum beenden
action-pause = Anhalten
action-continue = Fortsetzen
action-properties = Eigenschaften
action-about = Über Rivet Gauge
group-process = Prozess
group-help = Hilfe
key-close-preferences-or-a-dialog = Einstellungen oder einen Dialog schließen
key-choose-the-process-above-or-below = Den Prozess darüber oder darunter wählen
keys-up-down = Hoch, Runter
