# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The window's views, in the toolbar and the View menu.

view-apps = Apps
view-plugins = Plugins
view-doctor = Doktor
view-cloud = Burrow Bubble
view-settings = Einstellungen
view-switch = Ansicht

## The menus. Buttons and menu items are Title Case in English.

menu-file = Datei
menu-view = Ansicht
menu-help = Hilfe
menu-button = Menü

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page.

action-check_for_updates = Nach Updates suchen
action-update_all = Alle aktualisieren
action-preferences = Einstellungen
action-introduction = Einführung
action-releases_page = Release-Seite
action-about = Über Rivet Manager

## The Keyboard page: keys that can't be changed, in the introduction tour.

group-introduction = Einführung
key-next-step = Nächster Schritt
key-step-back = Schritt zurück
key-skip-it = Überspringen

## The toolbar and the status bar along the window's bottom.

search-apps = Apps durchsuchen
doctor-check-again = Erneut prüfen
status-looking = Rivetsoft-Apps werden gesucht …
status-check-failed = Konnte nicht nach Updates suchen: { $error }
status-up-to-date = Alles ist auf dem neuesten Stand
status-pick-apps = Wähle die Apps aus, die du möchtest
status-updates-ready = { $count ->
    [one] { $count } Update ist bereit
   *[other] { $count } Updates sind bereit
}
status-checking = Wird geprüft …
status-checked = Geprüft { $ago }

## The Apps view.

apps-looking = Installierte Apps werden geprüft …
filter-show = Anzeigen
filter-all = Alle
filter-installed = Installiert
filter-updates = Updates
filter-updates-count = Updates ({ $count })
apps-check-tip = Nach Updates suchen ({ $keys })
apps-update-all = Alle aktualisieren
apps-update = Aktualisieren
group-desktop = Desktop
group-installed = Installiert
group-get-more = Weitere Apps
group-coming-soon = Demnächst
group-build = Aus dem Quellcode bauen
group-utilities = Dienstprogramme
# What each utility is, under its name on its card.
utility-fetch = Dieser Computer auf einen Blick im Terminal, neben dem Maskottchen Rivet
utility-icons = Deine Apps auf passenden Symbolkacheln, in den Farben deines Desktops
utility-cursors = Zeigerthemen in Modern, Retro, Glass und Beige für jeden Desktop
utility-build = Rivetsoft-Apps erstellen, starten, prüfen, abbilden, bündeln und veröffentlichen
apps-no-match = Keine Apps passen zu „{ $query }“
apps-none-installed = Noch nichts installiert. Wähle unter „Alle“ eine App aus.
apps-desktop-elsewhere = Softcore und Rivet Shell gibt es mit den Paketen des Rivetsoft-Desktops, Rivet Mixtape oder rivet-tui.

## An app's card: its "…" menu.

card-remove-welcome = Rivet Welcome entfernen
card-whats-new = Was ist neu
card-install-here = Auf diesem Computer installieren
card-allow-updates = Updates erlauben
card-keep-version = Diese Version behalten
card-remove = Entfernen …
card-more = Mehr zu { $app }
card-action = { $action }, { $app }
card-icon = Symbol von { $app }

## An app's card: the tag after its name, when its version isn't from the channel the person picked.

tag-edge = Edge
tag-alpha = Alpha
tag-stable = Stable

## An app's card: the line under its description (left end), and the notes that replace it.

card-not-on-login = Noch nicht auf dem Anmeldebildschirm
card-login-other = Der Anmeldebildschirm startet ein anderes { $app }
card-still-on-login = Noch auf dem Anmeldebildschirm
card-remove-ask = { $app } entfernen? Einstellungen und deine Dateien bleiben erhalten.
card-running-appimage = Läuft aus einem AppImage
card-running-from = Läuft aus { $folder }
card-left-alone = { $origin }, bleibt unverändert
card-updated-there = { $origin }, wird dort aktualisiert
card-shadows-package = Die Pakete deines Systems haben diese App auch. Entferne diese Kopie, um ihre zu nutzen.
card-kept = Bei dieser Version gehalten
card-kept-new = Bei dieser Version gehalten · { $version } ist erschienen
card-new-out = { $version } ist erschienen
card-newer = Neuer als das neueste Release
card-built-here = Auf diesem System aus dem Quellcode gebaut
card-interrupted = Die Installation von { $version } wurde nicht abgeschlossen
card-released = Erschienen am { $day } · { $size }
card-no-download = Kein Download für dieses System
card-not-released = Noch nicht erschienen

## An app's card: the version at the line's right end.

card-installed = Installiert
card-available = Verfügbar
edge-build-day = Build vom { $day }
month-short = { $month ->
    [1] Jan.
    [2] Feb.
    [3] März
    [4] Apr.
    [5] Mai
    [6] Juni
    [7] Juli
    [8] Aug.
    [9] Sep.
    [10] Okt.
    [11] Nov.
   *[12] Dez.
}
short-day = { $day }. { $month }
short-day-year = { $day }. { $month } { $year }

## An app's card: the buttons and lines along its bottom. Buttons share a card's width, so keep them short.

card-working = Läuft …
card-cancel = Abbrechen
card-remove-button = Entfernen
card-add-to-login = Zur Anmeldung hinzufügen
card-use-installed = Installierte verwenden
card-take-off-login = Von der Anmeldung entfernen
card-settings = Einstellungen
card-open = Öffnen
card-run-in-terminal = { $program } im Terminal ausführen
card-choose-on-login = { $app } beim Anmelden auswählen
card-switch-to = Zu { $version } wechseln
card-update = Aktualisieren
card-update-to = Auf { $version } aktualisieren
card-install = Installieren
card-reinstall = Neu installieren
card-build-with = Bauen mit rivet-tui build { $id }
card-build-readme = Vorerst aus dem Quellcode bauen (siehe README)
card-using-it = Du verwendest es gerade

## Notes under a card after something happened. $app is the app's name; $error is why, as a clause in lower case.

note-installed = { $app } { $version } ist installiert
note-installed-restart = { $app } { $version } ist installiert (öffne es erneut, um die neue Version zu verwenden)
note-install-failed = { $app } konnte nicht installiert werden: { $error }
note-open-failed = { $app } konnte nicht geöffnet werden: { $error }
note-removed-settings = { $app } ist entfernt (die Einstellungen sind noch da)
note-removed = { $app } ist entfernt (Einstellungen und deine Dateien sind noch da)
note-remove-failed = { $app } konnte nicht entfernt werden: { $error }
note-welcome-removed = Rivet Welcome ist entfernt. Seine Einstellungen gehören jetzt Rivet Manager.
note-welcome-failed = Rivet Welcome konnte nicht entfernt werden: { $error }
note-on-login = { $app } ist jetzt auf dem Anmeldebildschirm
note-off-login = { $app } ist jetzt nicht mehr auf dem Anmeldebildschirm
note-still-on-login = Der Anmeldebildschirm zeigt { $app } noch an: { $reason }.
note-kept = { $app } bleibt bei { $version }, bis du Updates wieder erlaubst
note-no-version = die App sagt nicht, welche Version sie hat
note-updates-again = { $app } wird wieder aktualisiert
note-keep-failed = { $app } konnte nicht bei dieser Version gehalten werden: { $error }
note-allow-failed = Updates für { $app } konnten nicht erlaubt werden: { $error }
note-picker-on = Andere Apps öffnen und speichern Dateien wieder mit Rivet Files
note-picker-failed = Rivet Files konnte die Dateiauswahl nicht einrichten. Versuche es in den Einstellungen von Rivet Files unter „System“.

## The Plugins view

plugins-lead = Plugins erweitern Rivet Notes, Edit und Files. Eine Installation erreicht jede App, die ein Plugin erweitert, und jedes ist aus, bis du es einschaltest.
plugins-looking = Plugin-Liste wird gelesen …
plugins-here = Installiert
plugins-none-here = Noch keine Plugins
plugins-in-list = In der Plugin-Liste
plugins-list-unread = Die Plugin-Liste erscheint hier, sobald sie gelesen ist
plugins-all-here = Jedes Plugin der Liste ist installiert
plugins-foot = Rivetsoft prüft jedes Plugin und jedes Update, bevor es in die Liste kommt. Ein eingeschaltetes Plugin läuft mit deinen Rechten.
plugin-revoked = Von der Plugin-Liste ausgeschaltet: { $reason }
plugin-needs = Braucht { $what }
plugin-came-with = Kommt mit Rivet { $app }
plugin-by-version = { $author } · { $version }
plugin-by = { $author }
plugin-install = Installieren
plugin-remove = Entfernen
plugin-update = Auf { $version } aktualisieren
plugin-updated = { $name } ist auf { $version } aktualisiert.
plugin-installed = { $name } ist installiert. Schalte es ein, um es zu nutzen.
plugin-installed-on = { $name } ist installiert und eingeschaltet, wie bevor du es entfernt hast.
plugin-removed = { $name } ist entfernt.

## The Doctor view.

doctor-looking = Es wird geprüft, was die Apps verwenden …
doctor-all-here = Alles, was die installierten Apps verwenden, ist da
doctor-missing = { $count ->
    [one] { $count } Teil fehlt
   *[other] { $count } Teile fehlen
}
doctor-to-fix = { $count ->
    [one] { $count } Problem zu beheben
   *[other] { $count } Probleme zu beheben
}
doctor-missing-to-fix = { $missing }, { $problems }
doctor-line-missing = Die Apps funktionieren auch ohne sie. Wenn du eins installierst, kommt hinzu, was darunter steht.
doctor-line-problems = Bei jedem Eintrag unten steht, was zu tun ist.
doctor-line-fine = Wenn du weitere Apps installierst, erscheint hier, was sie verwenden.
doctor-all-command = Alle mit einem Befehl
doctor-unknown-system = Rivet kennt die Paketverwaltung dieses Systems nicht, daher wird jedes Teil zum Installieren genannt.
doctor-install-again = Erneut installieren
doctor-add-to-login = Zur Anmeldung hinzufügen
doctor-use-installed = Installierte verwenden
doctor-set-up-again = Erneut einrichten
doctor-copy-tip = Füge es in ein Terminal ein: Dort wird nach deinem Passwort gefragt

## Settings: the pages down the sidebar, and the line under each page's title.

page-updates = Updates
page-apps = Speicherort der Apps
page-accounts = Online-Konten
page-updates-about = Welche Versionen du bekommst und wann Manager danach sucht
page-appearance-about = Wie Rivet Manager aussieht
page-apps-about = Wo die Apps liegen, die du installierst
page-accounts-about = Konten, die die Rivetsoft-Apps verwenden können
page-tools-about = Was KI-Assistenten mit den Rivetsoft-Apps tun können
page-keyboard-about = Tasten und was sie tun

## Settings: Updates.

settings-tray = Infobereich
settings-keep-in-tray = Rivet Manager im Infobereich behalten
settings-tray-hint = Er startet bei der Anmeldung und zeigt einen Punkt, wenn Updates bereit sind.
settings-notify = Eine Benachrichtigung senden, wenn Updates bereit sind
settings-look-for = Nach Updates suchen
settings-only-at-sign-in = nur bei der Anmeldung
settings-every-day = täglich
settings-every-hours = alle { $count } Stunden
settings-versions = Versionen
channel-stable = Stable
channel-alpha = Alpha
channel-edge = Edge
channel-stable-hint = Apps ohne stabile Version bekommen ihre Alpha-Versionen.
channel-alpha-hint = Alpha-Versionen jeder App, sobald sie erscheinen.
channel-edge-hint = Der neueste Code jeder App, jede Nacht gebaut. Er kann kaputt sein.

## Settings: Where apps go.

settings-programs = Programme
settings-programs-go = Programme landen in { $folder }, und jede App wird deinem App-Starter hinzugefügt.
settings-not-on-path = Öffne sie über den App-Starter: Ein Terminal sucht nicht in diesem Ordner.
settings-others-left = Apps, die anders installiert wurden, etwa als Paket oder Flatpak, bleiben dort.

## Settings: About.

about-line = Installiert und aktualisiert die Rivetsoft-Apps.
about-intro = Einführung zeigen
about-releases = Release-Seite öffnen

## The introduction, shown the first time the window opens. Rivet, the mascot, says hello and shows
## the app in five short steps. Each heading has room for about 32 characters, each body for about 160.

intro-welcome-heading = Hallo, ich bin Rivet
intro-welcome-body = Rivet Manager installiert die Rivetsoft-Apps und hält sie aktuell. Hier ist die kurze Tour.
intro-files-heading = Installieren und aktualisieren
intro-files-body = Wähle auf der Seite „Apps“ eine App und dann „Installieren“. Gibt es eine neue Version, zeigt ihre Karte „Aktualisieren“, und das Symbol im Infobereich sagt Bescheid.
intro-docs-heading = Frag den Doktor
intro-docs-body = Manche Apps können mehr mit ein, zwei Programmen deines Systems. Die Seite „Doktor“ zeigt, was fehlt, und den Befehl, der es hinzufügt.
intro-island-heading = Burrow Bubble, wenn du willst
intro-island-body = Burrow Bubble ist ein Server, den du selbst betreibst, damit deine Apps auf jedem Computer gleich sind. Jede App funktioniert auch ohne.
intro-hello-heading = Alles später wiederfinden
intro-hello-body = In den Einstellungen findest du Infobereich, Updates und Aussehen. Auch diese Tour wartet dort, unter „Einführung zeigen“.
intro-skip = Überspringen
intro-back = Zurück
intro-next = Weiter
intro-get-started = Los geht’s

## The Burrow Bubble view.

cloud-why = Burrow Bubble ist ein Server, den du selbst betreibst. Kopple diesen Computer damit, damit deine Apps auf jedem Gerät gleich sind.
cloud-looking = Apps, die synchronisieren, werden gesucht …
cloud-apps = Apps
cloud-install-to-sync = Installiere Notes, Calendar, Bookmarks, Edit oder Terminal auf der Seite „Apps“, um sie zu synchronisieren.
cloud-update-app = Aktualisiere { $app } und öffne es einmal, um dies hier ein- oder auszuschalten.
cloud-sync-settings = Einstellungen synchronisieren
cloud-sync-settings-hint = Aussehen, Schriften und Tasten. Beim Einschalten werden die Einstellungen übernommen, die schon auf dem Server sind.
cloud-switches-too = Jede App hat diese Schalter auch. Eine geöffnete App übernimmt eine Änderung bei ihrer nächsten Synchronisierung.
cloud-checking = Server wird geprüft …
cloud-connected = Verbunden.
cloud-connected-as = Verbunden als { $person }.
cloud-unreachable = { $unreachable } Die Apps senden ihre Änderungen, sobald er wieder da ist.
cloud-check-again = Erneut prüfen

## The tray icon: its tooltip, its menu and its notifications.

tray-looking = Es wird nach Updates gesucht …
tray-check-failed = Konnte nicht nach Updates suchen: { $error }
tray-up-to-date = Die Rivetsoft-Apps sind auf dem neuesten Stand
tray-one-ready = Ein Update ist bereit: { $apps }
tray-many-ready = { $count } Updates sind bereit: { $apps }
tray-install-one = Update installieren
tray-install-many = { $count } Updates installieren
tray-looking-menu = Es wird nach Updates gesucht …
tray-check = Nach Updates suchen
tray-open = Rivet Manager öffnen
tray-quit = Beenden
tray-updating = { $app } wird aktualisiert …
notify-updated = Aktualisiert
notify-apps-updated = { $count } Apps aktualisiert
notify-some-failed = Einige Updates wurden nicht installiert
notify-one-update = Ein Update für eine Rivetsoft-App
notify-many-updates = { $count } Updates für die Rivetsoft-Apps
notify-open = Öffnen

## The command line: rivet-manager --help. Keep the commands and options as they are; the
## descriptions are lined up after them by the program.

help-title = Rivet Manager: die Rivetsoft-Apps installieren und aktualisieren, mit einem Symbol im Infobereich für Neues
help-usage = Verwendung:
help-open = Das Fenster öffnen (und den Infobereich, wenn er eingeschaltet ist)
help-tray =
    Nur das Symbol im Infobereich: Es sucht beim Start und alle paar Stunden
    nach Updates und öffnet beim Anklicken das Fenster
help-check = Nach Updates suchen und sie auflisten (endet mit 2, wenn es welche gibt)
help-list = Jede App, mit dem, was installiert ist und was erschienen ist
help-install = Apps nach Namen installieren oder aktualisieren (files, notes, edit, …)
help-update = Jedes Update installieren
help-remove = Von ihm installierte Apps entfernen (Einstellungen und Dateien bleiben)
help-remove-welcome = Ein Rivet Welcome entfernen, das noch von vor der Umbenennung da ist
help-desktop-entry = Rivet Manager zum App-Starter hinzufügen (für diesen Benutzer)
help-help = Diese Hilfe
help-version = Die Version
help-old-name = rivet-welcome, sein Name vor Rivet Manager, startet es ebenfalls.
help-where =
    Apps werden nur für dich installiert (ohne Passwort): Programme in ~/.local/bin und die Apps in
    deinem App-Starter, aus den Archiven auf { $url }.

## The command line: what the commands print. $app is an app's name.

cli-not-released = nicht erschienen
cli-no-download = kein Download für dieses System
cli-mark-update = ← Update
cli-mark-update-kept = ← Update, bei dieser Version gehalten
cli-mark-kept = bei dieser Version gehalten
cli-running-from = { $version } (läuft aus { $path })
cli-from = { $version } ({ $origin }: { $path })
cli-list-line = { $id } { $title } installiert { $have } erschienen { $out }{ $mark }
cli-up-to-date = Die Rivetsoft-Apps sind auf dem neuesten Stand.
cli-no-app = rivet-manager: keine App namens { $name } (siehe rivet-manager list)
cli-nothing-to-update = Nichts zu aktualisieren.
cli-not-updated-here = { $app }: hier nicht aktualisiert, { $why }
cli-kept-waits = { $app } wird bei { $version } gehalten, daher wartet sein Update.
cli-not-released-yet = { $app }: noch nicht erschienen
cli-no-download-build = { $app }: kein Download für dieses System (aus dem Quellcode bauen mit rivet-tui build)
cli-already-installed = { $app } { $version } ist bereits installiert.
cli-installing = { $app } { $version } wird installiert …
cli-installed = { $app } { $version } installiert.
cli-remove-which = rivet-manager: welche App entfernen? (siehe rivet-manager list)
cli-install-which = rivet-manager: welche App installieren? (siehe rivet-manager list)
cli-not-installed-here = { $app }: hier nicht installiert (in { $folder })
cli-removed = { $app } entfernt.
cli-added = { $path } hinzugefügt
cli-no-welcome = Hier gibt es kein Rivet Welcome zu entfernen.
cli-welcome-removed = Rivet Welcome entfernt. Seine Einstellungen gehören jetzt Rivet Manager.
cli-unknown-option = rivet-manager: unbekannte Option { $option } (siehe --help)
cli-already-open = Rivet Manager ist bereits geöffnet.
cli-window-failed = rivet-manager: das Fenster konnte nicht geöffnet werden: { $error }
cli-tray-running = Der Infobereich von Rivet Manager läuft bereits.
cli-tray-off = rivet-manager: der Infobereich ist ausgeschaltet (in den Einstellungen des Fensters)
cli-no-tray = rivet-manager: noch kein Infobereich für das Symbol da (er erscheint, wenn die Leiste startet)

## Errors from setting up the launcher entry and the tray's sign-in entry. Clauses in lower case, after "rivet-manager: ".

error-no-program = dieses Programm wurde nicht gefunden
error-settings = die Einstellungen konnten nicht gespeichert werden: { $error }
error-write = { $path } konnte nicht geschrieben werden: { $error }
error-remove = { $path } konnte nicht entfernt werden: { $error }
error-make = { $path } konnte nicht angelegt werden: { $error }

## The AI Tools page: what AI assistants can do through rivet-tui, one row per tool.

tool-list_apps = Die Rivetsoft-Apps auflisten
tool-list_apps-about = Jede Rivetsoft-App, mit dem, was installiert ist, der Version, die jeder Kanal (stable, alpha, edge) anbietet, und welche Updates haben.
tool-app_status = Status einer App
tool-app_status-about = Eine Rivetsoft-App: was installiert ist und wo, ihr Kanal, was jeder Kanal anbietet und ob es ein Update gibt.
tool-install_app = Eine App installieren
tool-install_app-about = Eine Rivetsoft-App aus ihrem Release installieren, oder sie aktualisieren, wenn sie installiert ist.
tool-update_apps = Updates installieren
tool-update_apps-about = Die Updates einer Rivetsoft-App installieren, oder die aller Apps, wenn keine App angegeben ist.
tool-pin_app = Eine App bei einer Version halten
tool-pin_app-about = Eine Rivetsoft-App bei ihrer Version halten, oder bei einer angegebenen (die zuerst installiert wird, wenn sie nicht die hiesige ist), damit Updates sie in Ruhe lassen; mit unpin: true wird sie wieder aktualisiert.
tool-remove_app = Eine App entfernen
tool-remove_app-about = Eine Rivetsoft-App entfernen, die der Benutzer dieses Computers installiert hat: ihr Programm, ihren Starter-Eintrag und ihre Symbole.
tool-doctor = Diesen Computer prüfen
tool-doctor-about = Für jede installierte Rivetsoft-App die Programme und Bibliotheken, die ihr hier fehlen (etwa libmpv für Rivet Cinema), und was jede hinzufügt, dazu PATH, Anmeldebildschirm, Dateiauswahl und Infobereich, jeweils mit dem Installationsbefehl für dieses System oder dem, was zu tun ist.
tool-list_plugins = Plugins auflisten
tool-list_plugins-about = Die Plugins für Rivet Notes, Rivet Edit und Rivet Files: die installierten oder mit einer App gelieferten und die in der Plugin-Liste, mit den Apps, die jedes erweitert, seiner Version, ob es eingeschaltet ist und ob es ein Update gibt.
tool-install_plugin = Ein Plugin installieren
tool-install_plugin-about = Installiert ein Plugin aus der Plugin-Liste oder aktualisiert es, wenn es installiert ist. Es bleibt aus, bis es eingeschaltet wird.
tool-turn_plugin = Ein Plugin ein- oder ausschalten
tool-turn_plugin-about = Schaltet ein installiertes Plugin in jeder App, die es erweitert, ein oder aus.
tool-remove_plugin = Ein Plugin entfernen
tool-remove_plugin-about = Entfernt ein Plugin, das die Person installiert hat. Seine Einstellungen bleiben.

## Keyboard page groups of Rivet Manager's own.

group-help = Hilfe

## Building from source

card-build-source = Aus dem Quellcode bauen…
card-download-instead = Stattdessen herunterladen
card-builds = Wird aus dem Quellcode gebaut
card-show-build = Anzeigen
note-downloads = { $app } wird ab dem nächsten Update heruntergeladen
note-build-failed = { $app } konnte nicht gebaut werden: { $error }
note-build-stopped = Der Bau von { $app } wurde angehalten
build-title = { $app } aus dem Quellcode bauen
build-line = Version { $version } wird auf diesem Rechner kompiliert. Das kann dauern.
build-looking = Voraussetzungen werden geprüft…
build-need-rust = Rust { $version } oder neuer
build-need-compiler = C-Compiler
build-found = Vorhanden
build-missing = Fehlt
build-copy = Kopieren
build-keep = Auch Updates aus dem Quellcode bauen
build-start = Bauen
build-meta = { $count ->
    [one] Version { $version } · { $time } · ein Crate zur Zeit
   *[other] Version { $version } · { $time } · { $count } Crates gleichzeitig
}
build-back = Zurück zu den Apps
build-stop = Bau abbrechen
build-done = { $app } { $version } ist gebaut und installiert
build-stopped = Bau angehalten. Bereits Kompiliertes bleibt fürs nächste Mal erhalten.
build-couldnt = { $app } konnte nicht gebaut werden
build-again = Erneut versuchen
build-log = Protokoll öffnen
build-close-title = Bau anhalten und schließen?
build-close-line = Wird Rivet Manager geschlossen, hält der Bau an.
build-close-yes = Anhalten und schließen
build-close-no = Weiterbauen
install-close-title = Schließen, wenn es fertig ist?
install-close-line = Rivet Manager installiert oder aktualisiert noch Apps. Er schließt sich, sobald sie fertig sind.
install-close-yes = Schließen, wenn fertig
install-close-no = Offen lassen
system-close-title = Schließen, wenn das Update fertig ist?
system-close-line = Das Systemupdate läuft noch. Rivet Manager schließt sich, sobald es fertig ist.
system-close-yes = Schließen, wenn fertig
system-close-no = Offen lassen
settings-source = Bauen
settings-build-source = Apps aus dem Quellcode bauen
settings-build-hint = Dauert länger als Herunterladen und braucht Rust, einen C-Compiler und git.
settings-build-files = Bau-Dateien belegen { $size }
settings-build-remove = Entfernen
tray-building = { $app } wird gebaut…

## System updates.

view-system = System
system-update = Jetzt aktualisieren
system-check-again = Erneut prüfen
system-restart = Jetzt neu starten
system-updated = Das System ist aktualisiert.
system-looking = Suche nach System-Updates…
system-on-checked = { $system }, geprüft { $ago }
system-check-failed = Nach System-Updates konnte nicht gesucht werden: { $error }.
system-flatpak-check-failed = Nach Flatpak-Updates konnte nicht gesucht werden: { $error }
settings-system = System-Updates
settings-system-other = { $updater } aktualisiert dieses System.
settings-system-open = { $updater } öffnen
settings-system-open-failed = { $updater } konnte nicht geöffnet werden: { $error }
settings-system-on = Das System mit Rivet Manager aktualisieren
settings-system-mixtape = Ein Update deckt die Pakete des Systems, den Rivet-Desktop und Flatpak-Apps ab.
settings-system-through = Updates laufen über { $program }, und Flatpak-Apps werden mit aktualisiert.
settings-system-needs-packagekit = Braucht PackageKit, das hier nicht installiert ist.
settings-system-image = Dieses System wird als ganzes Abbild aktualisiert, also überlässt Rivet Manager ihm die Updates.
settings-system-live = Eine Live-Sitzung wird nicht aktualisiert. System-Updates beginnen, sobald sie installiert ist.
tray-system-ready = System-Updates sind bereit: { $summary }
tray-system-update = System aktualisieren…
notify-system = System-Updates sind bereit
notify-system-update = Aktualisieren
help-system = Öffnet das Fenster in der Ansicht System
settings-in-shell = Updates stellst du in den Einstellungen von Rivet Shell ein.
settings-in-shell-open = Einstellungen öffnen
