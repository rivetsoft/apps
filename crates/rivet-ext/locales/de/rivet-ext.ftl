# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The Plugins page in Preferences

installed = Installiert
no-plugins = Noch keine Plugins für { $app }
needs = Braucht { $what }
tag-changes = Ändert
tag-reads = Liest
tag-network = Netzwerk
tag-no-sandbox = Ohne Sandbox
no-sandbox-hint = Hier gibt es keine Sandbox: Installiere bubblewrap oder führe es ohne aus
run-unsandboxed = Ohne Sandbox ausführen
plugins-go-in = Plugins gehören nach { $path }
newer-app = eine neuere Version dieser App

## Problems running a plugin

plugin-off = Dieses Plugin ist aus
keeps-stopping = { $name } hält immer wieder an und pausiert deshalb eine Minute
plugin-api-newer = { $name } braucht eine neuere Version dieser App
plugin-api-mismatch = { $name } funktioniert nicht mit dieser Version der App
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

## Installing plugins from the plugin list

revoked-hint = Von der Plugin-Liste ausgeschaltet: { $reason }
list-unreadable = die Plugin-Liste ist gerade nicht lesbar
revoked-unreadable = die Liste der zurückgezogenen Plugins ist gerade nicht lesbar
cant-read = { $path } konnte nicht gelesen werden: { $error }
no-list = Die Plugin-Liste konnte nicht geladen werden. Prüfe deine Verbindung und versuche es noch einmal.
no-release = { $name } hat keine Version für diese Version von { $app }.
no-release-apps = { $name } hat noch keine Version für die Rivetsoft-Apps.
not-matching = Der Download passt nicht zur Plugin-Liste, deshalb wurde nichts installiert. Versuche es später noch einmal.
not-a-source = { $source } ist weder eine Datei noch ein Ordner noch eine Adresse
download-failed = Der Download ist fehlgeschlagen. Prüfe deine Verbindung und versuche es noch einmal.
install-curl = Installiere curl, um Plugins herunterzuladen.
cant-run = { $program } konnte nicht ausgeführt werden: { $error }
not-a-plugin = Diese Datei ist kein Plugin: Es sollte ein .tar.gz mit einer plugin.conf darin sein.
bad-id = „{ $id }“ kann nicht der Ordnername eines Plugins sein: Verwende Kleinbuchstaben, Ziffern und Bindestriche.
no-conf = In diesem Ordner ist keine plugin.conf.
needs-newer = { $name } braucht eine neuere Version von { $app }.
adds-nothing = Seine plugin.conf fügt den Apps nichts hinzu, deshalb kann es nicht installiert werden.
link-outside = Dieses Plugin enthält einen Link, der aus seinem eigenen Ordner hinauszeigt, deshalb wurde es nicht installiert.
not-a-file = Dieses Plugin enthält etwas, das weder Datei noch Ordner ist, deshalb wurde es nicht installiert.
cant-make = { $path } konnte nicht angelegt werden: { $error }
cant-replace = { $path } konnte nicht ersetzt werden: { $error }
cant-place = Das Plugin konnte nicht nach { $path } gelegt werden: { $error }
cant-copy = { $path } konnte nicht kopiert werden: { $error }
cant-remove = { $path } konnte nicht entfernt werden: { $error }
not-here = kein Plugin namens { $id } ist installiert

## Get Plugins, the second tab of the Plugins page: the plugins in the list for this app

get-plugins = Plugins holen
get-for = Plugins für { $app }
getting-list = Plugin-Liste wird geladen…
none-listed = Noch keine Plugins für { $app } in der Liste
try-again = Erneut versuchen
install = Installieren
installing = Wird installiert…
update-to = Auf { $version } aktualisieren
is-installed = Installiert
tag-official = Offiziell
get-by = Version { $version } von { $author }
get-also-for = Auch für { $apps }
get-source = Quelltext
couldnt-install = { $name } konnte nicht installiert werden: { $why }
get-foot = Ein installiertes Plugin bleibt aus, bis du es unter „Installiert“ einschaltest.
