# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The Plugins page in Preferences

installed = Installiert
no-plugins = Noch keine Plugins für { $app }
needs = Braucht { $what }
tag-changes = Ändert
tag-reads = Liest
tag-network = Netzwerk
plugins-go-in = Plugins gehören nach { $path }
newer-app = eine neuere Version dieser App

## Problems running a plugin

plugin-off = Dieses Plugin ist aus
keeps-stopping = { $name } hält immer wieder an und pausiert deshalb eine Minute
plugin-stopped = Das Plugin wurde beendet
plugin-too-long = { $seconds ->
    [one] Das Plugin hat länger als { $seconds } Sekunde gebraucht
   *[other] Das Plugin hat länger als { $seconds } Sekunden gebraucht
}
plugin-no-program = Das Plugin hat kein Programm
plugin-failed = Das Plugin konnte das nicht
not-installed = { $program } ist nicht installiert
cant-start = { $program } konnte nicht gestartet werden: { $error }
no-pipe = Keine Verbindung zum Plugin

## Problems running a formatter

formatter-cant-start = Der Formatierer konnte nicht gestartet werden
formatter-no-program = Der Formatierer hat kein Programm
formatter-too-long = { $seconds ->
    [one] { $program } hat länger als { $seconds } Sekunde gebraucht
   *[other] { $program } hat länger als { $seconds } Sekunden gebraucht
}
cant-format = { $program } konnte diese Datei nicht formatieren
formatter-said = { $program }: { $why }
not-text = { $program } hat etwas ausgegeben, das kein Text ist
