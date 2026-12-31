# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## rivetfetch --help and what it prints. Keep the options, NAME, FILE, LIST, WHEN, $1 to $9 and the settings lines as they are.

help =
    rivetfetch: dieser Computer auf einen Blick im Terminal, neben Rivet, dem Maskottchen

    Aufruf: rivetfetch [OPTIONS]

      -l, --logo NAME|FILE   Das Bild: mascot, none oder eine Logo-Datei
                             (Logo-Dateien von fastfetch gehen, mit $1 bis $9 für Farben)
      -m, --modules LIST     Was gezeigt wird und in welcher Reihenfolge, als Liste mit Kommas
          --color WHEN       Ausgabe färben: auto, always oder never
          --pipe             Einfacher Text ohne Farbe, für Skripte
          --list-modules     Die Module auflisten
          --list-logos       Die eingebauten Logos auflisten
      -h, --help             Diese Hilfe zeigen
      -V, --version          Die Version zeigen

    Einstellungen in ~/.config/rivet-fetch/settings, eine pro Zeile:
      logo=none
      modules=title,separator,os,kernel,uptime,memory,rivet
      color=auto

## What --list-modules says of each module, after its name. Lower case.

module-title = Benutzer- und Rechnername
module-separator = eine Linie unter dem Titel
module-os = Name und Version des Systems
module-host = das Modell des Computers
module-kernel = die Version des Kernels
module-uptime = wie lange der Computer schon läuft
module-packages = installierte Pakete, nach Paketverwaltung
module-shell = die Shell, in der rivetfetch läuft
module-display = Größe und Bildwiederholrate jedes Bildschirms
module-wm = der Fenstermanager oder Desktop
module-theme = das GTK-Thema
module-icons = das Symbolthema
module-font = die Schrift der Oberfläche
module-cursor = das Zeigerthema
module-terminal = das Terminal, in dem rivetfetch läuft
module-cpu = der Prozessor
module-gpu = die Grafikkarten
module-memory = belegter Arbeitsspeicher
module-swap = belegter Auslagerungsspeicher
module-disk = belegter Platz auf dem Wurzellaufwerk
module-battery = der Ladestand des Akkus
module-locale = die Spracheinstellung
module-rivet = welche Rivetsoft-Apps installiert sind
module-rivet-memory = der Speicher, den jede laufende Rivetsoft-App nutzt
module-colors = die 16 Farben des Terminals
module-break = eine leere Zeile

## Errors. Sentences; keep the options and module names.

error-color = --color nimmt auto, always oder never, nicht „{ $value }“.
error-needs-value = { $option } braucht einen Wert. Führe rivetfetch --help aus, um sie zu sehen.
error-unknown = rivetfetch kennt „{ $option }“ nicht. Führe rivetfetch --help aus, um zu sehen, was es nimmt.
error-no-module = rivetfetch hat kein Modul namens { $names }. Führe rivetfetch --list-modules aus, um sie zu sehen.
error-logo = Das Logo { $path } konnte nicht gelesen werden: { $error }. Nimm eine Datei oder eines von: { $names }.

## The labels down the side, before ": ". Keep them short; OS, CPU, GPU and WM are kept as they are in most languages.

key-os = OS
key-host = Host
key-kernel = Kernel
key-uptime = Laufzeit
key-packages = Pakete
key-shell = Shell
key-display = Bildschirm
key-display-named = Bildschirm ({ $name })
key-wm = WM
key-theme = Thema
key-icons = Symbole
key-font = Schrift
key-cursor = Zeiger
key-terminal = Terminal
key-cpu = CPU
key-gpu = GPU
key-memory = Speicher
key-swap = Swap
key-disk = Datenträger ({ $path })
key-battery = Akku
key-battery-named = Akku ({ $model })
key-locale = Sprache
key-rivet = Rivet
key-rivet-memory = Rivet-Speicher

## The values.

uptime-separator = {", "}
uptime-days = { $count ->
    [one] { $count } Tag
   *[other] { $count } Tage
}
uptime-hours = { $count ->
    [one] { $count } Stunde
   *[other] { $count } Stunden
}
uptime-minutes = { $count ->
    [one] { $count } Min.
   *[other] { $count } Min.
}
display-inches = { $size } in { $inches }"
display-builtin = Eingebaut
display-external = Extern
battery-charging = Lädt
battery-discharging = Entlädt
battery-ac = Am Netz
shell-running = { $apps } (Shell läuft)
terminal-ssh = SSH-Sitzung
terminal-console = Konsole
