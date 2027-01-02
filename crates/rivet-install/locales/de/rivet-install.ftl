# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Progress while installing, under the app's row. One line each.

stage-downloading-of = Wird heruntergeladen… { $got } von { $total }
stage-downloading = Wird heruntergeladen…
stage-retrying = Die Verbindung ist abgebrochen. Neuer Versuch ({ $attempt } von { $of })…
stage-checking = Download wird geprüft…
stage-installing = Wird installiert…
stage-rolling-back = Das hat nicht geklappt. Die vorherige Version wird wiederhergestellt…
stage-listing = Wird zum Anmeldebildschirm hinzugefügt, dafür ist dein Passwort nötig…
stage-installed = { $version } installiert

## Another program has the app's lock.

lock-busy-same = ein anderer { $program } installiert oder entfernt es gerade; versuch es noch einmal, wenn das fertig ist
lock-busy = { $program } installiert oder entfernt es gerade; versuch es noch einmal, wenn das fertig ist

## Errors while installing. Each is a clause after "Couldn't install Rivet Files: " (lowercase, no period).

error-make-folder = { $path } konnte nicht angelegt werden: { $error }
error-lock-file = die Sperrdatei konnte nicht angelegt werden: { $error }
error-kept-at = es wird auf { $version } gehalten, daher wurde nichts installiert
error-newer-installed = in der Zwischenzeit wurde das neuere { $version } installiert, daher wurde nichts installiert
error-needs-client = { $app } braucht { $program } { $version } oder neuer zum Installieren: aktualisiere zuerst { $program } und versuch es dann noch einmal
error-not-this-apps-release = diese Veröffentlichung gehört nicht zu dieser App
error-yanked = { $app } { $version } wurde wegen eines Problems zurückgezogen. Wähle eine neuere Version.
error-no-download = { $release } hat keinen Download für diesen Computer ({ $os } { $arch }), daher wurde nichts installiert
error-no-checksum = { $release } hat keine Prüfsumme, mit der der Download geprüft werden kann, daher wurde nichts installiert
error-no-installer = im Download ist kein Installationsprogramm (install.sh)
error-no-program-in-download = im Download ist kein Programm { $program }
error-wrong-version = es wurde installiert, aber das Programm meldet { $got } statt { $want }
error-doesnt-start = es wurde installiert, aber { $path } startet nicht
error-missing-libraries = { $app } braucht { $libraries }, { $count ->
    [one] das
   *[other] die
} hier nicht installiert { $count ->
    [one] ist
   *[other] sind
}, daher wurde nichts installiert. Installiere { $count ->
    [one] es
   *[other] sie
} über die Pakete deines Systems und versuch es dann noch einmal
error-put-program = das Programm konnte nicht nach { $path } gelegt werden: { $error }
error-not-yours = { $path } darfst du nicht ändern, daher wurde nichts installiert. { $program } installiert Apps nur für dich, in einem Ordner, der dir gehört
error-no-space = in { $path } ist nicht genug Platz frei, daher wurde nichts installiert: nötig sind etwa { $need }, frei sind { $free }
error-keep-download = der Download konnte nicht gespeichert werden: { $error }
error-download-kept-stopping = der Download bricht immer wieder ab ({ $reason }); versuch es später noch einmal, er macht dann dort weiter, wo er aufgehört hat
error-disk-filled = beim Herunterladen ist der Datenträger voll geworden, daher wurde nichts installiert: mach in { $path } Platz frei und versuch es noch einmal
error-download-missing = der Download fehlt in der Veröffentlichung, daher wurde nichts installiert
error-server-refused = der Server hat den Download abgelehnt ({ $code }), daher wurde nichts installiert
error-bad-checksum-file = die mitveröffentlichte Prüfsumme ist ungültig, daher wurde nichts installiert
error-run-sha256sum = sha256sum konnte nicht ausgeführt werden: { $error }
error-checksum-mismatch = der Download passt nicht zu seiner Prüfsumme, daher wurde nichts installiert. Vielleicht wurde er unterwegs beschädigt: versuch es noch einmal
error-signature-missing = { $app } { $version } ist nicht signiert, daher wurde nichts installiert. Wenn die Version gerade erst erschienen ist, versuch es in ein paar Minuten noch einmal
error-signature-bad = die Signatur des Downloads stimmte nicht, daher wurde nichts installiert
error-install = es konnte nicht installiert werden: { $error }
error-start-installer = das Installationsprogramm konnte nicht gestartet werden: { $error }
error-installer-timeout = das Installationsprogramm ist nicht innerhalb von 5 Minuten fertig geworden
error-disk-full = der Datenträger ist voll, daher konnte es nicht installiert werden
error-installer-failed = das Installationsprogramm ist mit einem Fehler beendet worden
error-installer-failed-said = das Installationsprogramm ist mit einem Fehler beendet worden ({ $line })
error-unpack = der Download konnte nicht entpackt werden
error-unpack-full = der Download konnte nicht entpackt werden: der Datenträger ist voll
error-unpack-said = der Download konnte nicht entpackt werden: { $line }
error-session-files = die Dateien der Sitzung konnten nicht abgelegt werden
error-session-files-full = die Dateien der Sitzung konnten nicht abgelegt werden: der Datenträger ist voll
error-session-files-said = die Dateien der Sitzung konnten nicht abgelegt werden: { $line }
error-backup-file = von { $path } konnte keine Kopie zum Zurückgehen behalten werden, daher wurde nichts geändert: { $error }
error-backup = es konnte keine Kopie behalten werden: { $error }

## Why one try at a download stopped, shown inside error-download-kept-stopping's parentheses.

retry-from-start = es wird von vorn begonnen
retry-server-answered = der Server hat { $code } geantwortet
retry-wrong-size = es kamen { $got } statt { $total } an

## After an install failed and the app was put back. $error is the error clause before it.

restore-nothing-left = { $error }. Es ist nichts installiert geblieben
restore-some-left = { $error }. Ein Teil davon ist noch da ({ $detail })
restore-back = { $error }. { $app } ist wieder wie vorher
restore-failed = { $error }. Auch das Wiederherstellen von { $app } hat nicht geklappt ({ $detail }): installiere es noch einmal
interrupted-note = Die Installation von { $app } { $version } wurde nicht abgeschlossen. Installiere es noch einmal, um das zu beheben.

## Installing a compositor (Softcore), which also goes on the login screen.

error-unlisted = { $app } ist installiert, erscheint aber noch nicht bei der Anmeldung: { $reason }
error-still-listed = { $app } ist entfernt, aber der Anmeldebildschirm zeigt es noch an: { $reason }
refusal-declined = das Passwort wurde nicht eingegeben
refusal-cant-ask = hier kann nichts nach deinem Passwort fragen, also führe { $command } in einem Terminal aus
session-write = { $path } konnte nicht geschrieben werden: { $error }
session-run = { $program } konnte nicht ausgeführt werden: { $error }
session-folders = die Systemordner konnten nicht geändert werden
session-folders-said = die Systemordner konnten nicht geändert werden ({ $detail })
session-unchanged = der Ordner des Anmeldebildschirms hat sich nicht wie erwartet geändert

## Joining names into a list: "libseat, libinput and libgbm". $rest is the names before the last, already joined with ", ".

list-and = { $rest } und { $last }

## The releases list from GitHub. Clauses after "Couldn't check for updates: ".

version-edge = Edge-Build { $commit } vom { $day }
releases-garbled-why = die Liste der Veröffentlichungen ergab keinen Sinn ({ $error })
releases-garbled = die Liste der Veröffentlichungen ergab keinen Sinn
github-said = GitHub meldet: { $message }
github-not-a-list = keine Liste
github-no-releases = GitHub hat keine Veröffentlichungen für { $repo }
github-answered-said = GitHub hat { $status } geantwortet: { $message }
github-answered = GitHub hat { $status } geantwortet; versuch es später noch einmal
github-limit-minute = Das GitHub-Limit für Abfragen von diesem Computer ist vorerst aufgebraucht; versuch es in einer Minute noch einmal
github-limit-minutes = Das GitHub-Limit für Abfragen von diesem Computer ist vorerst aufgebraucht; versuch es in { $count ->
    [one] { $count } Minute
   *[other] { $count } Minuten
} noch einmal
github-limit-hour = Das GitHub-Limit für Abfragen von diesem Computer ist vorerst aufgebraucht; versuch es in einer Stunde noch einmal
github-limit-hours = Das GitHub-Limit für Abfragen von diesem Computer ist vorerst aufgebraucht; versuch es in { $count ->
    [one] { $count } Stunde
   *[other] { $count } Stunden
} noch einmal
error-read-file = { $path } konnte nicht gelesen werden: { $error }

## A server couldn't be reached. Clauses after "Couldn't check for updates: " or "Couldn't install Rivet Files: ".
## $server says which one: github (GitHub), catalog (the catalog of apps), download (the server downloads come from), or anything else, written out in $what.

curl-offline = { $server ->
    [github] GitHub
    [catalog] der Katalog
    [download] der Download-Server
   *[other] { $what }
} war nicht erreichbar: dieser Computer scheint offline zu sein
curl-refused = keine Verbindung { $server ->
    [github] zu GitHub
    [catalog] zum Katalog
    [download] zum Download-Server
   *[other] zu { $what }
}; versuch es später noch einmal
curl-slow = { $server ->
    [github] GitHub
    [catalog] der Katalog
    [download] der Download-Server
   *[other] { $what }
} hat zu lange nicht geantwortet; versuch es später noch einmal
curl-insecure = keine sichere Verbindung { $server ->
    [github] zu GitHub
    [catalog] zum Katalog
    [download] zum Download-Server
   *[other] zu { $what }
} möglich
curl-failed = { $server ->
    [github] GitHub
    [catalog] der Katalog
    [download] der Download-Server
   *[other] { $what }
} war nicht erreichbar
curl-failed-said = { $server ->
    [github] GitHub
    [catalog] der Katalog
    [download] der Download-Server
   *[other] { $what }
} war nicht erreichbar ({ $detail })
no-curl = curl ist nicht installiert, und { $program } braucht es zum Herunterladen: installiere curl
no-curl-run = curl konnte nicht ausgeführt werden: { $error }

## How long ago the list was checked, after "Checked ".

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

## Where an app that Rivet Manager didn't install came from, and why it's left alone.

origin-flatpak = von Flatpak
origin-packages = aus den Paketen deines Systems
origin-folder = in { $folder }
left-alone-flatpak = es kommt von Flatpak, also aktualisiere es dort
left-alone-packages = es kommt aus den Paketen deines Systems, also aktualisiere es dort
left-alone-folder = es wurde auf anderem Weg in { $folder } installiert, daher lässt { $program } es, wie es ist
error-name-taken = { $path } ist { $app } aus der Zeit vor der Umbenennung seines Programms, daher wurde nichts installiert. Aktualisiere zuerst { $app } und versuch es dann noch einmal
error-start = es konnte nicht gestartet werden: { $error }
error-remove = { $path } konnte nicht entfernt werden: { $error }
needs-client = Braucht { $program } { $version } oder neuer
withdrawn = { $version } wurde wegen eines Problems zurückgezogen

## Settings files written by Rivet Manager and rivet-tui. Clauses after "Couldn't save: ".

error-write = { $path } konnte nicht geschrieben werden: { $error }
error-pin-lock = die Sperre für { $path } konnte nicht angelegt werden: { $error }

## The catalog: the list of apps Rivet Manager and rivet-tui fetch. Shown by `rivet-tui catalog` and in errors.

catalog-fetched-made = geladen von { $url } (erstellt { $made }, { $signed ->
    [yes] signiert
   *[no] nicht signiert
}), { $count ->
    [one] { $count } App
   *[other] { $count } Apps
}
catalog-fetched = geladen von { $url } ({ $signed ->
    [yes] signiert
   *[no] nicht signiert
}), { $count ->
    [one] { $count } App
   *[other] { $count } Apps
}
catalog-built-in = die in dieses Programm eingebaute Kopie, { $count ->
    [one] { $count } App
   *[other] { $count } Apps
}
catalog-too-big = die Adresse des Katalogs hat mehr als einen Katalog geschickt
catalog-answered = die Adresse des Katalogs hat { $status } geantwortet
catalog-not-text = der Katalog ist kein Text
catalog-sig-unfetched = die Signatur des Katalogs konnte nicht geladen werden (Antwort: { $status })
catalog-sig-bad = die Signatur des Katalogs stimmte nicht, daher wurde er nicht verwendet
catalog-older = der angebotene Katalog wurde um { $made } erstellt, vor dem hier gespeicherten ({ $kept }), daher wurde er nicht verwendet
catalog-cant-keep = der Katalog konnte nicht in { $path } gespeichert werden
catalog-newer = der Katalog hat ein neueres Format ({ $format }), als { $program } lesen kann ({ $reads })
catalog-garbled = der Katalog ergab keinen Sinn ({ $detail })
catalog-update-note = Aktualisiere { $program }, um die neuesten Apps zu sehen
catalog-new-blurb = Neu bei den Rivetsoft-Apps.

## The Doctor: what the installed apps do without on this computer. Rivet Manager's Doctor page and `rivet-tui doctor`.
## Each finding has a name (a program, a library or a short label), one line on what it adds or what's wrong, and a fix.

doctor-system-debian = Debian oder Ubuntu
doctor-after-ostree = Starte den Computer danach neu, damit die neuen Pakete da sind.
doctor-install-with-manager = Installiere { $what } mit der Paketverwaltung deines Systems.
doctor-unknown-package = Rivet kennt kein Paket von { $system } für { $what }: such es in der Software deines Systems.
doctor-base-about = Ohne das kann nichts heruntergeladen und installiert werden
doctor-path-what = { $folder } im PATH
doctor-path-here = Die Apps starten im Terminal über ihren Namen
doctor-path-missing = Die Apps öffnen sich aus dem Starter, aber nicht über ihren Namen im Terminal
doctor-path-fix = Füge { $folder } in der Startdatei deiner Shell zum PATH hinzu und öffne dann ein neues Terminal.
doctor-library-about = Ohne das öffnen sich die Fenster der Apps nicht
doctor-login-what = { $app } auf dem Anmeldebildschirm
doctor-running-what = Das laufende { $app }
doctor-sign-out = Melde dich ab und wieder an.
doctor-remove-package = Entferne das Paket, das { $app } für alle installiert hat, um dich bei diesem anzumelden.
doctor-login-bypassed = Der Anmeldebildschirm startet eine andere Kopie von { $app }, nicht die hier installierte
doctor-login-listed = Du kannst { $app } bei der Anmeldung auswählen
doctor-login-missing = Der Anmeldebildschirm zeigt { $app } nicht an, daher kannst du dich nicht damit anmelden
doctor-login-changed = Der Anmeldebildschirm zeigt { $app } an, kann es so aber nicht starten
doctor-session-runs-other = Deine { $app }-Sitzung startet { $program }, nicht das installierte { $ours }
doctor-session-runs-other-version = Deine { $app }-Sitzung startet { $program } { $version }, nicht das installierte { $ours }
doctor-running-other = Diese Sitzung läuft mit { $program } { $version }, nicht mit dem installierten { $installed }, bis du dich neu anmeldest
doctor-picker-what = Rivet Files als Dateiauswahl
doctor-picker-broken = Rivet Files ist als Fenster zum Öffnen und Speichern eingestellt, aber andere Apps erreichen es nicht
doctor-picker-here = Andere Apps öffnen und speichern Dateien mit Rivet Files
doctor-picker-fix = Installiere Rivet Files noch einmal oder schalte seine Dateiauswahl aus.
doctor-tray-what = Ein Infobereich
doctor-tray-here = Das Symbol von Rivet Manager erscheint dort
doctor-tray-missing = Nichts auf diesem Desktop zeigt Symbole im Infobereich, daher ist das Symbol von Rivet Manager versteckt
doctor-tray-fix = Rivet Shell und KDE zeigen Symbole im Infobereich; unter GNOME macht das die Erweiterung AppIndicator.
doctor-cjk-what = Schriften für Chinesisch, Japanisch und Koreanisch
doctor-cjk-here = Apps zeigen chinesischen, japanischen und koreanischen Text
doctor-cjk-missing = Ohne sie erscheint chinesischer, japanischer und koreanischer Text als leere Kästchen
doctor-computer = Dieser Computer
doctor-wont-start = { $app } startet ohne das nicht
doctor-install-package-with = Installiere das Paket mit { $libraries } über die Paketverwaltung deines Systems.
doctor-launcher-what = Im App-Starter
doctor-launcher-about = { $app } ist nicht in deinem App-Starter
doctor-launcher-fix = Führe { $command } aus oder installiere es noch einmal.
doctor-keyring = Ein Schlüsselbund

## What a missing program or library adds to an app: a short phrase with no period, beside the program's name in the Doctor.
## Ids are doctor-gives-APP-PROGRAM.

doctor-gives-files-ffmpeg = Vorschaubilder und Vorschau für Videos, und Konvertieren für Bilder, Videos und Audio
doctor-gives-files-7-zip = 7z-Archive erstellen, und rar, iso und andere Archive öffnen
doctor-gives-files-zip = zip-Archive erstellen
doctor-gives-files-xz = tar.xz-Archive erstellen
doctor-gives-files-zstd = tar.zst-Archive erstellen
doctor-gives-edit-git = Das Git-Panel: Änderungen, Commits und Branches
doctor-gives-ftp-sftp = SFTP-Verbindungen
doctor-gives-ftp-secret-tool = Passwörter von Verbindungen merken
doctor-gives-ftp-a-keyring = Passwörter von Verbindungen merken
doctor-gives-snip-grim = Den Screenshot selbst aufnehmen, unter Sway, Hyprland, niri und Softcore
doctor-gives-snip-wl-clipboard = Ein kopiertes Bild bleibt in der Zwischenablage, nachdem das Fenster geschlossen ist
doctor-gives-color-grim = Eine eigene Pipette mit Lupe, unter Sway, Hyprland, niri und Softcore
doctor-gives-color-wl-clipboard = Farben kopieren
doctor-gives-vice-7-zip = 7z-Archive öffnen und erstellen, und rar, iso und andere Archive öffnen
doctor-gives-vice-zip = zip-Archive erstellen und erweitern
doctor-gives-vice-xz = tar.xz-Archive erstellen
doctor-gives-vice-zstd = tar.zst-Archive erstellen
doctor-gives-cinema-libmpv = Überhaupt etwas abspielen: Rivet Cinema spielt darüber ab
doctor-gives-cinema-ffmpeg = Bilder auf der Zeitleiste
doctor-gives-calendar-curl = Abonnierte Kalender und Online-Konten
doctor-gives-calendar-secret-tool = Bei Online-Kalendern angemeldet bleiben
doctor-gives-calendar-a-keyring = Bei Online-Kalendern angemeldet bleiben
doctor-gives-longshot-libheif = HEIC- und AVIF-Bilder öffnen
doctor-gives-longshot-libjxl = JPEG-XL-Bilder öffnen
doctor-gives-longshot-wl-clipboard = Bilder kopieren
doctor-gives-reader-pdfium = PDFs öffnen
doctor-gives-greeter-greetd = Den Anmeldebildschirm überhaupt anzeigen
doctor-gives-greeter-cage = Etwas, worin der Anmeldebildschirm läuft: cage, Sway oder Softcore
doctor-gives-mail-curl = Anmelden bei Google- und Microsoft-Konten
doctor-gives-mail-secret-tool = Bei deinen Konten angemeldet bleiben
doctor-gives-mail-a-keyring = Bei deinen Konten angemeldet bleiben
doctor-gives-riveting-podman = Ein eigener Computer für jeden Rivet
doctor-gives-riveting-secret-tool = API-Schlüssel merken
doctor-gives-riveting-a-keyring = API-Schlüssel merken
doctor-gives-tui-git = Apps mit rivet-tui build aus dem Quellcode bauen
doctor-gives-shell-matugen = Desktopfarben aus deinem Hintergrundbild
doctor-gives-shell-playerctl = Musiksteuerung im Panel und auf dem Sperrbildschirm
doctor-gives-shell-wireplumber = Lautstärke
doctor-gives-shell-pactl = Audiogeräte in den Einstellungen wählen
doctor-gives-shell-pw-record = Die Musikvisualisierung
doctor-gives-shell-brightnessctl = Bildschirmhelligkeit
doctor-gives-shell-networkmanager = WLAN und Netzwerkeinstellungen
doctor-gives-shell-bluez = Bluetooth
doctor-gives-shell-power-profiles-daemon = Energiemodi

## A build from source (rivet-tui build) stopped because something isn't installed. $command is the install command.

build-needs-compiler-command = Zum Bauen ist ein C-Compiler nötig: { $command }
build-needs-compiler = Zum Bauen ist ein C-Compiler nötig. Installiere ihn über die Pakete deines Systems.
build-needs-tool-command = Zum Bauen ist { $tool } nötig: { $command }
build-needs-tool = Zum Bauen ist { $tool } nötig. Installiere es über die Pakete deines Systems.
build-needs-files-command = Zum Bauen sind die Entwicklerdateien von { $library } nötig: { $command }
build-needs-files = Zum Bauen sind die Entwicklerdateien von { $library } nötig. Installiere sie über die Pakete deines Systems.

## Building from source

stage-building = Wird aus dem Quellcode gebaut…
stage-building-of = Wird gebaut… { $done } von { $total }
stage-waiting = Wartet auf einen anderen Bau…
stage-queued = Wartet, bis es an der Reihe ist…
build-cancelled = der Bau wurde abgebrochen
build-needs-git = zum Bauen aus dem Quellcode wird git gebraucht: installiere es und versuche es erneut
build-needs-rust = zum Bauen aus dem Quellcode wird Rusts cargo gebraucht: installiere es von rustup.rs und versuche es erneut
build-start = der Bau ließ sich nicht starten: { $error }
build-no-source = der Quellcode ließ sich nicht von { $url } holen
build-no-ref = { $reference } ist weder Branch noch Tag noch Commit von { $repo }
build-failed = { $app } ließ sich nicht aus { $reference } ({ $commit }) bauen
build-session-files = es wurde gebaut, aber { $app } konnte die Dateien der Sitzung nicht ablegen
build-busy = ein anderer Bau verwendet gerade den Quellcode; versuche es erneut, wenn er fertig ist
build-failed-above = { $app } ließ sich nicht aus { $reference } ({ $commit }) bauen; die Zeilen darüber sagen, warum
build-doesnt-start = es wurde gebaut, aber { $path } startet nicht
build-wrong-version = es wurde gebaut, aber das Programm meldet { $got } statt { $want }
build-needs-newer-rust = zum Bauen aus dem Quellcode wird Rust { $version } oder neuer gebraucht: aktualisiere es und versuche es erneut

## System updates.

system-summary-size = { $count ->
    [one] 1 Update, { $size } herunterzuladen
   *[other] { $count } Updates, { $size } herunterzuladen
}
system-summary = { $count ->
    [one] 1 Update
   *[other] { $count } Updates
}
system-up-to-date = Das System ist aktuell.
system-step-keyring = Zuerst wird der Schlüsselbund aktualisiert…
system-step-packages = Das System wird aktualisiert…
system-step-flatpak = Flatpak-Apps werden aktualisiert…
system-reboot-ahead-kernel = Dieses Update bringt einen neuen Kernel. Starte neu, wenn es fertig ist.
system-reboot-ahead-core = Dieses Update ändert Kernteile des Systems. Starte neu, wenn es fertig ist.
system-reboot-kernel = Starte neu, um den neuen Kernel zu nutzen.
system-reboot-core = Starte neu, um das Update abzuschließen.
system-snapshots = { $program } legt hier Schnappschüsse an. Geht bei diesem Update etwas schief, kehre zu einem von davor zurück.
system-pacnew = { $count ->
    [one] Neben einer von dir geänderten Einstellungsdatei liegt eine neue Version zum Zusammenführen: { $files }
   *[other] Neben { $count } von dir geänderten Einstellungsdateien liegen neue Versionen zum Zusammenführen: { $files }
}
system-locked-by = { $program } verwendet gerade die Paketverwaltung. Versuch es noch einmal, wenn es fertig ist.
system-lock-stale = Eine Paketverwaltung hat ihre Sperre zurückgelassen. Wenn gerade nichts installiert wird, führe { $command } in einem Terminal aus und versuch es dann noch einmal.
system-declined = Das Passwort wurde nicht eingegeben, also wurde nichts aktualisiert.
system-declined-partway = Nur der Schlüsselbund wurde aktualisiert, weil das zweite Passwort nicht eingegeben wurde. Führe { $command } in einem Terminal aus, um den Rest abzuschließen.
system-cant-ask = { $program } kann hier nicht nach deinem Passwort fragen. Führe { $command } in einem Terminal aus.
system-failed = Das Update wurde abgebrochen: { $detail }. Führe { $command } in einem Terminal aus, um es abzuschließen.
system-failed-plain = Das Update wurde abgebrochen. Führe { $command } in einem Terminal aus, um den Grund zu sehen.
system-flatpak-failed = Flatpak-Apps wurden nicht aktualisiert: { $detail }
system-restart-failed = Der Neustart ging von hier aus nicht. Führe { $command } in einem Terminal aus.
system-missing-program = { $program } ist nicht installiert
system-no-repos = pacman nennt keine Paketquellen
system-download-failed = die Paketliste von { $repo } konnte nicht heruntergeladen werden
system-run = { $program } konnte nicht ausgeführt werden: { $error }
system-run-failed = { $program } hat keinen Grund genannt
error-no-program = dieses Programm wurde nicht gefunden
