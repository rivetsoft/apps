# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-ftp --help and what the commands print. Keep the commands, options, NAME, ADDRESS, KEY, FOLDER, TEXT and COMMAND as they are.

help =
    Rivet FTP: Dateien per SFTP, FTP und FTPS zu Servern und zurück kopieren, nebeneinander

    Verwendung:
      rivet-ftp                          Öffnet das Fenster
      rivet-ftp open NAME                Öffnet das Fenster und verbindet
      rivet-ftp list                     Zeigt die gespeicherten Verbindungen
      rivet-ftp add NAME ADDRESS [Optionen]
                                         Speichert eine Verbindung, zum Beispiel
                                           rivet-ftp add "Work site" sftp://me@example.com/var/www
          --key KEY                      SSH-Schlüssel zum Anmelden: ein Name aus
                                         rivet-ftp keys (id_ed25519) oder eine Datei
          --local FOLDER                 Ordner, der auf diesem Computer geöffnet wird
          --note TEXT                    Eine Notiz für dich
          --category NAME                Eine Gruppe für sie in der Seitenleiste
          --replace                      Ersetzt eine Verbindung mit demselben Namen
          --implicit                     FTPS mit TLS von Anfang an (Port 990)
          --active                       Aktiver FTP-Modus: der Server verbindet zurück
      rivet-ftp remove NAME              Vergisst eine Verbindung
      rivet-ftp show NAME                Alles, was zu einer Verbindung gespeichert ist
      rivet-ftp url NAME                 Ihre Adresse, für andere Programme
      rivet-ftp ssh NAME [COMMAND...]    Meldet sich mit ssh an, im gespeicherten Serverordner
                                         (oder führt COMMAND dort aus)
      rivet-ftp sftp NAME                Öffnet dort die sftp-Befehlszeile
      rivet-ftp keys                     Deine SSH-Schlüssel und welche Verbindungen sie nutzen
      rivet-ftp shell-plugin             Läuft als FTP-Plugin von Rivet Shell (die Shell startet das)
      rivet-ftp mcp                      Seine Werkzeuge für KI-Assistenten über Standardein- und -ausgabe anbieten
      rivet-ftp --install-desktop-entry  Fügt Rivet FTP dem App-Starter hinzu (für diesen Benutzer)
      rivet-ftp ssh-config               Wie man gespeicherte Verbindungen per Name aus ssh,
                                         scp, rsync und git erreicht

      ssh und sftp nehmen --print, um den Befehl zu zeigen, statt ihn auszuführen.
      NAME kann der Name oder seine kurze ssh-Form sein ("Work site" oder work-site).

    Adressen sehen aus wie sftp://benutzer@server:port/ordner, ftp://… oder ftps://…;
    benutzer@server allein bedeutet SFTP. Passwörter werden nie in der Verbindungsdatei gespeichert
    (~/.config/rivet-ftp/connections.conf); SSH-Anmeldungen nutzen deine Schlüssel oder den ssh-agent.
cli-added = { $path } hinzugefügt
error-no-program = dieses Programm wurde nicht gefunden: { $error }
error-write = { $path } konnte nicht geschrieben werden: { $error }
error-window = das Fenster konnte nicht geöffnet werden: { $error }
cli-cant-save = { $path } konnte nicht gespeichert werden: { $error }
cli-removed = "{ $name }" entfernt.
cli-which = welche Verbindung? (rivet-ftp { $command } NAME)
cli-one-name = rivet-ftp { $command } nimmt einen Namen; setze Namen mit Leerzeichen in Anführungszeichen
cli-sftp-no-command = sftp nimmt keinen Befehl; nutze rivet-ftp ssh NAME COMMAND
cli-cant-start = { $command } konnte nicht gestartet werden: { $error }
cli-ssh-config-kept = { $count ->
    [one] Rivet FTP führt eine ssh-Konfiguration mit deiner { $count } SFTP-Verbindung unter
   *[other] Rivet FTP führt eine ssh-Konfiguration mit deinen { $count } SFTP-Verbindungen unter
}
cli-ssh-config-add = Um sie per Name aus ssh, scp, rsync und git zu erreichen, füge diese Zeile oben in ~/.ssh/config ein:
cli-ssh-config-example = Dann zum Beispiel:  { $command }
cli-unknown-command = unbekannter Befehl "{ $command }" (siehe rivet-ftp --help)
cli-needs-value = { $option } braucht einen Wert
cli-unknown-option = unbekannte Option { $option }
cli-add-usage = Verwendung: rivet-ftp add NAME ADDRESS (zum Beispiel: rivet-ftp add "Work site" sftp://me@example.com/var/www)
cli-key-sftp = --key ist für SFTP-Verbindungen (SSH)
cli-implicit-ftps = --implicit ist für FTPS-Verbindungen
cli-active-ftp = --active ist für FTP- und FTPS-Verbindungen
cli-no-key-file = es gibt keine Schlüsseldatei { $path } (siehe rivet-ftp keys)
cli-saved = "{ $name }" gespeichert ({ $address }).
cli-log-in-with = Anmelden mit:  { $command }
cli-no-keys = Keine SSH-Schlüssel in { $folder }. Erstelle einen in Rivet FTP (Einstellungen, SSH-Schlüssel) oder mit ssh-keygen.
cli-col-key = SCHLÜSSEL
cli-col-type = TYP
cli-col-passphrase = PASSPHRASE
cli-col-agent = AGENT
cli-col-used-by = GENUTZT VON
cli-yes = ja
cli-no = nein
cli-none-saved = Noch keine gespeicherten Verbindungen. Füge eine hinzu mit:
cli-col-name = NAME
cli-col-address = ADRESSE
cli-show-address = Adresse
cli-show-type = Typ
cli-show-server = Server
cli-show-server-port = { $server }  (Port { $port })
cli-show-user = Benutzer
cli-show-key = SSH-Schlüssel
cli-show-remote = Server
cli-show-local = Lokal
cli-show-category = Kategorie
cli-show-note = Notiz
cli-show-tls = Verschlüsselung
cli-show-mode = Modus
cli-show-from-terminal = Aus einem Terminal: { $command }   (oder { $alias } mit der Include-Zeile; siehe rivet-ftp ssh-config)
cli-not-found-none = keine Verbindung namens "{ $name }" (noch keine gespeichert)
cli-not-found = keine Verbindung namens "{ $name }"; gespeichert: { $saved }

## The window: the two panes, the saved connections beside them and the transfers under them. "This computer" is the person's own computer; "the server" is the one connected to.

side-connections = Verbindungen
side-empty = Keine gespeicherten Verbindungen
side-empty-line = Füge eine mit der Taste + hinzu
tip-new-connection = Neue Verbindung
cat-collapse = Einklappen
cat-expand = Ausklappen
cat-new-here = Neue Verbindung hier…
cat-rename = Kategorie umbenennen…
cat-name =
    { $name }, { $count ->
        [one] { $count } Verbindung
       *[other] { $count } Verbindungen
    }
cat-tip-open = Klicken zum Einklappen · Rechtsklick für mehr
cat-tip-closed = Klicken zum Öffnen · Rechtsklick für mehr
conn-connect = Verbinden
conn-connect-tab = In neuem Tab verbinden
conn-edit = Bearbeiten…
conn-copy-ssh = SSH-Befehl kopieren
conn-move = In Kategorie verschieben
conn-category-none = Keine
conn-new-category = Neue Kategorie…
conn-remove = Entfernen
conn-tip-server = Server
conn-tip-type = Typ
conn-tip-type-port = { $kind }, Port { $port }
conn-tip-key = SSH-Schlüssel
conn-tip-remote = Serverordner
conn-tip-local = Lokaler Ordner
pane-local = Dieser Computer
pane-server = Server
state-connecting = Verbinde…
state-connected = Verbunden
state-not-connected = Nicht verbunden
state-at = { $state }: { $address }
tip-refresh = Neu laden
tip-up = Einen Ordner hoch
filter-local = Diesen Ordner filtern
filter-server = Serverordner filtern
column-name = Name
column-size = Größe
column-modified = Geändert
pane-not-connected-line = Wähle eine gespeicherte Verbindung oder gib oben eine Adresse ein
pane-cant-open = Dieser Ordner konnte nicht geöffnet werden
pane-no-match = Keine Treffer
pane-empty = Dieser Ordner ist leer
pane-local-name = Dateien auf diesem Computer
pane-server-name = Dateien auf dem Server
drop-upload = Zum Hochladen ablegen
drop-download = Zum Herunterladen ablegen
pane-items = { $count ->
    [one] { $count } Element
   *[other] { $count } Elemente
}
pane-selected = { $selected } von { $count } ausgewählt
send-upload = Hochladen
send-download = Herunterladen
tip-connect-first = Verbinde dich zuerst mit einem Server
tip-select-first = Wähle zuerst Dateien aus
path-name = Pfad
path-type = Pfad eingeben
crumb-home = Persönlicher Ordner
crumb-file-system = Dateisystem
kind-folder = Ordner
items = { $count ->
    [one] { $count } Element
   *[other] { $count } Elemente
}
date-recent = { $day }.{ $month }. { $time }
date-old = { $day }.{ $month }.{ $year }
date-full = { $date }, { $time }

## Right-clicking files.

item-open = Öffnen
item-open-with = Öffnen mit
item-no-apps = Keine Apps für diese Dateiart
item-upload-one = "{ $name }" hochladen
item-upload-many = { $count ->
    [one] { $count } Element hochladen
   *[other] { $count } Elemente hochladen
}
item-download-one = "{ $name }" herunterladen
item-download-many = { $count ->
    [one] { $count } Element herunterladen
   *[other] { $count } Elemente herunterladen
}
item-properties = Eigenschaften
item-new-folder = Neuen Ordner erstellen…
item-reload = Neu laden
item-select-all = Alles auswählen

## The transfers under the panes.

status-transfers = Übertragungen
status-editing = Bearbeitung
status-editing-files = { $count ->
    [one] { $count } Datei, wird zurück auf den Server gespeichert
   *[other] { $count } Dateien, werden zurück auf den Server gespeichert
}
queue-title = Übertragungen
queue-to-go = noch { $count }
queue-done = { $count } fertig
queue-failed = { $count } fehlgeschlagen
queue-clear = Abgeschlossene entfernen
queue-retry-failed = Fehlgeschlagene wiederholen
queue-empty = Noch keine Übertragungen
queue-empty-line = Ziehe Dateien zwischen den Bereichen oder nutze Hochladen und Herunterladen
job-done = Fertig
job-took = { $what } in { $time }
job-speed = { $speed }/s
job-of = { $got } von { $total }
job-left = noch { $time }
job-uploading = Wird hochgeladen · { $time }
job-downloading = Wird heruntergeladen · { $time }
job-waiting = Wartet
job-to = nach { $folder }
job-from-to =
    Von { $from }
    Nach { $to }
job-upload-name = { $name } hochladen, { $status }
job-download-name = { $name } herunterladen, { $status }
job-retry = Wiederholen
job-retry-elsewhere = Verbinde dich mit { $server }, um es zu wiederholen
job-remove = Aus der Liste entfernen
job-disconnected = Getrennt
time-under-second = unter einer Sekunde
time-s = { $s } s
time-min-s = { $min } min { $s } s
time-h-min = { $h } Std. { $min } min

## The toolbar and the tabs.

toolbar-name = Werkzeugleiste
toolbar-customize = Werkzeugleiste anpassen…
toolbar-reset = Werkzeugleiste zurücksetzen
quick-tip = Ohne Speichern verbinden
quick-tip-keys = Ohne Speichern verbinden ({ $keys }, um eine Adresse einzugeben)
quick-hint = benutzer@server  oder  sftp://benutzer@server:port/ordner
quick-name = Adresse zum Verbinden
tip-disconnect = Trennen
tip-connections = Gespeicherte Verbindungen
tip-transfers = Übertragungen
tip-hidden = Versteckte Dateien anzeigen
tip-up-active = Im aktiven Bereich einen Ordner hoch
tip-reload-active = Aktiven Bereich neu laden
tip-home = Dein persönlicher Ordner
tip-server-home = Der persönliche Ordner auf dem Server
tip-new-folder = Neuer Ordner im aktiven Bereich
tip-upload = Auswahl hochladen
tip-download = Auswahl herunterladen
tip-edit = Serverdatei in einem Editor öffnen
tip-new-tab = Neuer Tab
tab-connecting = Verbinde mit { $address }
tab-asking = Wartet auf deine Antwort: öffne den Tab
tab-waiting = { $count ->
    [one] { $count } Übertragung läuft noch
   *[other] { $count } Übertragungen laufen noch
}

## The menu bar.

menu-file = Datei
menu-edit = Bearbeiten
menu-view = Ansicht
menu-go = Gehe zu
menu-transfer = Übertragen
menu-help = Hilfe
menu-button = Menü
menu-connect-to = Verbinden mit
menu-close-tab = Tab schließen
menu-close-tab-disconnect = Tab schließen (trennen)
menu-sort = Elemente sortieren
menu-sort-name = Nach Name
menu-sort-size = Nach Größe
menu-sort-modified = Nach Änderungsdatum

## The connection editor.

form-new-title = Neue Verbindung
form-edit-title = Verbindung bearbeiten
form-line = Gespeichert für dieses Fenster und für rivet-ftp im Terminal
form-name = Name
form-name-hint = Arbeitsseite
form-category = Kategorie
form-categories = Verwendete Kategorien
form-server = Server
form-type = Typ
form-sftp-tip = Dateien über SSH: deine Schlüssel und der ssh-agent
form-ftps-tip = FTP über TLS (verschlüsselt)
form-ftp-tip = Einfaches FTP (nichts ist verschlüsselt)
form-tls = Verschlüsselung
form-tls-explicit = Explizit
form-tls-explicit-tip = Startet TLS nach dem Verbinden (AUTH TLS), meist auf Port 21
form-tls-implicit = Implizit
form-tls-implicit-tip = TLS von Anfang an, meist auf Port 990
form-mode = Modus
form-mode-passive = Passiv
form-mode-passive-tip = Dieser Computer öffnet jede Datenverbindung, das klappt durch die meisten Router
form-mode-active = Aktiv
form-mode-active-tip = Der Server verbindet sich für Daten zurück zu diesem Computer
form-address = Adresse
form-port-hint = Port { $port }
form-user = Benutzer
form-user-hint = Dein Benutzername dort
form-key = SSH-Schlüssel
form-key-auto = Automatisch: ssh-agent und übliche Schlüssel
form-key-other = Andere Datei
form-key-other-pick = Andere Datei…
form-key-passphrase = Passphrase
form-key-new = Neuer Schlüssel…
form-password = Passwort
form-password-saved = In deinem Schlüsselbund gespeichert
form-forget = Vergessen
form-forget-tip = Gespeichertes Passwort und Passphrase entfernen
form-password-hint = Wird beim Verbinden abgefragt
form-folders = Ordner
form-remote = Auf dem Server
form-remote-hint = Dein persönlicher Ordner dort
form-local = Auf diesem Computer
form-local-hint = Dein persönlicher Ordner
form-sftp-line = Meldet sich mit deinen SSH-Schlüsseln oder dem ssh-agent an, wie ssh es tut.
form-save-connect = Speichern und verbinden
form-save = Speichern
form-no-name = Gib der Verbindung einen Namen.
form-no-address = Gib die Adresse des Servers ein.
form-bad-port = "{ $port }" ist keine Portnummer.
form-exists = Es gibt bereits eine Verbindung namens "{ $name }".
field-name = Name
field-category = Kategorie
field-address = Adresse
field-port = Port
field-user = Benutzer
field-key = SSH-Schlüsseldatei
field-remote = Ordner auf dem Server
field-local = Ordner auf diesem Computer
field-file-name = Dateiname
field-comment = Kommentar
field-password = Passwort
field-text = Text

## Making an SSH key.

key-title = Neuer SSH-Schlüssel
key-line = In ~/.ssh gespeichert, mit ssh-keygen erstellt
key-file-name = Dateiname
key-ed25519-tip = Klein, schnell und sicher: die übliche Wahl
key-rsa-tip = Für alte Server, die Ed25519 nicht kennen
key-comment = Kommentar
key-passphrase = Passphrase
key-passphrase-hint = Optional, empfohlen
key-repeat = Wiederholen
key-passphrase-line = Eine Passphrase schützt den Schlüssel, falls ihn jemand kopiert.
key-create = Schlüssel erstellen
key-different = Die beiden Passphrasen sind verschieden.

## Asking for a password, Properties and the other questions.

ask-password = Passwort für { $target }
ask-passphrase = Passphrase für den Schlüssel { $key }
ask-passphrase-hint = Schlüssel-Passphrase
ask-line = Zum Verbinden mit { $name }
ask-wrong = Das hat nicht geklappt. Versuch es noch einmal.
ask-remember = Im Schlüsselbund merken
ask-no-keyring = Installiere secret-tool (libsecret), um Passwörter in deinem Schlüsselbund zu speichern.
info-kind-local = { $kind }, auf diesem Computer
info-kind-server = { $kind }, auf dem Server
info-size-bytes = { $size } ({ $bytes } Byte)
info-where = Ort
info-owner = Besitzer
info-owner-group = { $owner } (Gruppe { $group })
info-permissions = Berechtigungen
perm-read = Lesen
perm-write = Schreiben
perm-open = Öffnen
perm-run = Ausführen
perm-owner = Besitzer
perm-group = Gruppe
perm-everyone = Alle
perm-recursive = Auch für alles darin
perm-recursive-line = Ordner darin bekommen auch Öffnen, wo sie gelesen werden können, damit sie nutzbar bleiben.
apply = Anwenden
close = Schließen
cancel = Abbrechen
create = Erstellen
rename = Umbenennen
delete = Löschen
clash-one-server = "{ $name }" ist schon auf dem Server
clash-one-local = "{ $name }" ist schon auf diesem Computer
clash-many-server = { $count ->
    [one] { $count } Element ist schon auf dem Server
   *[other] { $count } Elemente sind schon auf dem Server
}
clash-many-local = { $count ->
    [one] { $count } Element ist schon auf diesem Computer
   *[other] { $count } Elemente sind schon auf diesem Computer
}
clash-line = Vergleiche sie und entscheide dann.
clash-from-local = Von diesem Computer
clash-from-server = Vom Server
clash-on-server = Auf dem Server
clash-on-local = Auf diesem Computer
clash-newer = Neuer
clash-same = Gleiche Größe und Zeit: wahrscheinlich dieselbe Datei.
clash-same-time = Gleiche Zeit, andere Größe.
clash-replace = Ersetzen
clash-replace-all = Alle ersetzen
clash-replace-older = Ältere ersetzen
clash-replace-older-tip = Nur ersetzen, was älter ist als das, was du sendest
clash-skip = Diese überspringen
clash-keep = Ihre behalten
ask-new-folder = Neuer Ordner
ask-folder-name = Ordnername
ask-rename = Umbenennen
ask-new-name = Neuer Name
ask-delete-one = "{ $name }" vom Server löschen?
ask-delete-many = { $count ->
    [one] { $count } Element vom Server löschen?
   *[other] { $count } Elemente vom Server löschen?
}
ask-delete-line = Das lässt sich nicht rückgängig machen, und Ordner gehen mit allem darin.
ask-new-category = Neue Kategorie
ask-category-for = Für { $name }
ask-category-hint = Kunden, Heimlabor, …
ask-rename-category = Kategorie umbenennen
ask-rename-category-line = Leer gelassen, verlassen ihre Verbindungen die Kategorie.
ask-category-name = Kategoriename
ask-conflict = "{ $name }" wurde auf dem Server geändert
ask-conflict-yes = Kopie auf dem Server ersetzen
ask-conflict-line = Jemand hat sie geändert, seit du sie geöffnet hast.
ask-conflict-no = Nicht jetzt

## Editing server files in a desktop app.

edit-editing = Bearbeitung
edit-tip =
    { $path } auf { $server }
    Kopie: { $copy }
edit-in-app = in { $app } · { $server }
edit-stop = Beenden
edit-stop-tip = Keine Speicherungen mehr an den Server senden und die Kopie löschen
edit-opening = Wird geöffnet
edit-saving = Wird auf dem Server gespeichert
edit-open-tip = Wieder im Editor zeigen
edit-saved-at = Um { $time } auf dem Server gespeichert
edit-saves-go = Speicherungen gehen an den Server
edit-paused-dirty = Änderungen warten: verbinde dich erneut, um sie zu speichern
edit-paused = Verbinde dich erneut, um Änderungen zu speichern
edit-try-again = Erneut versuchen
edit-not-saved = Nicht gespeichert
edit-cant-download = Konnte nicht heruntergeladen werden: { $error }
edit-cant-open = { $app } konnte nicht geöffnet werden: { $error }
edit-cant-save = Konnte nicht auf dem Server gespeichert werden: { $error }
edit-cant-check = Die Kopie auf dem Server konnte nicht geprüft werden: { $error }
edit-disconnected = Getrennt, bevor sie sich öffnete
preview-open-with = Mit { $app } öffnen
preview-edit-in = In { $app } bearbeiten

## The status bar.

said-copied-command = Kopiert: { $command }
said-copied = { $text } kopiert
said-copied-key = Öffentlicher Schlüssel von { $name } kopiert
said-removed = "{ $name }" entfernt.
said-saved = "{ $name }" gespeichert.
said-saved-no-password = "{ $name }" gespeichert, aber nicht das Passwort: { $error }
said-made-key = Schlüssel { $name } erstellt.
said-cant-save = Konnte nicht gespeichert werden: { $error }
said-no-folder = Es gibt keinen Ordner { $path }
said-cant-open-it = Konnte nicht geöffnet werden: { $error }
said-no-connection = Keine gespeicherte Verbindung namens "{ $name }".
said-connecting = Verbinde mit { $target }…
said-connected = Mit { $target } verbunden.
said-connected-no-keyring = Verbunden, aber konnte nicht im Schlüsselbund gespeichert werden: { $error }
said-disconnected = Von { $name } getrennt.
said-cant-delete = "{ $name }" konnte nicht gelöscht werden: { $error }
said-that-failed = Das ist fehlgeschlagen: { $error }
said-cant-read = Dieser Ordner konnte nicht gelesen werden. Drücke F5, um es erneut zu versuchen.
said-connect-first = Verbinde dich zuerst mit einem Server.
said-skipped = { $count ->
    [one] { $count } Element übersprungen, das schon dort war.
   *[other] { $count } Elemente übersprungen, die schon dort waren.
}
said-bad-folder-name = Ein Ordnername darf nicht leer sein oder / enthalten.
said-cant-make-folder = Der Ordner konnte nicht erstellt werden: { $error }
said-made-folder = Ordner "{ $name }" erstellt.
said-exists = "{ $name }" gibt es dort schon.
said-cant-rename = Konnte nicht umbenannt werden: { $error }
said-renamed = Umbenannt in "{ $name }".
said-deleted-one = "{ $name }" gelöscht.
said-deleted-many = { $count ->
    [one] { $count } Element gelöscht.
   *[other] { $count } Elemente gelöscht.
}
said-deleting = "{ $name }" wird gelöscht…
said-permissions = Berechtigungen von "{ $name }" geändert.
said-cant-permissions = Die Berechtigungen konnten nicht geändert werden: { $error }
said-no-editor = Keine App öffnet "{ $name }". Wähle eine mit Öffnen mit oder lege in den Einstellungen einen Editor fest.
said-cant-make-copy = Für die Kopie konnte kein Ordner erstellt werden: { $error }
said-opening = { $name } wird geöffnet…
said-editing = { $name } wird in { $app } bearbeitet. Speicherungen gehen zurück an den Server.
said-saved-edit = { $name } auf dem Server gespeichert.
said-no-preview = Für "{ $name }" gibt es keine Vorschau.
said-cant-make-preview = Für die Vorschau konnte kein Ordner erstellt werden: { $error }
said-cant-open-window = Es konnte kein Fenster geöffnet werden: { $error }
said-cant-open-terminal = Es konnte kein Terminal geöffnet werden: { $error }
said-cert-not-trusted = Nicht verbunden: Dem Zertifikat von { $server } wird nicht vertraut.

## Preferences.

page-toolbar = Menü und Werkzeugleiste
page-transfers = Übertragungen
page-connections = Verbindungen
page-keys = SSH-Schlüssel
prefs-appearance-about = Stil, Farben und Textgröße und was das Fenster zeigt
prefs-toolbar-about = Ob die Menüleiste erscheint, und die Tasten der Werkzeugleiste
prefs-transfers-about = Was beim Senden, Bearbeiten oder Löschen von Dateien passiert
prefs-connections-about = Deine gespeicherten Server und wie du sie aus einem Terminal erreichst
prefs-keys-about = Die Schlüssel, mit denen du dich bei Servern anmeldest
prefs-keyboard-about = Klicke auf eine Zeile, um ihre Tasten zu ändern
about-line = Dateien auf deine Server und von dort übertragen, Seite an Seite.
prefs-window = Fenster
prefs-show-sidebar = Gespeicherte Verbindungen neben den Bereichen
prefs-show-queue = Übertragungen unter den Bereichen
prefs-show-hidden = Versteckte Dateien
prefs-menubar = Menüleiste
prefs-show-menubar = Menüleiste anzeigen
prefs-menubar-hint = Ausgeblendet wandern ihre Menüs in die Menütaste der Werkzeugleiste (Ctrl+M).
prefs-toolbar = Werkzeugleiste
prefs-toolbar-hint = Tasten vor der Schnellverbindung stehen links davon, der Rest rechts.
prefs-sending = Dateien senden
prefs-on-exists = Wenn sie schon dort ist
prefs-ask = Fragen
prefs-skip = Überspringen
prefs-double-click = Doppelklick auf eine Datei
prefs-double-click-sends = Sendet sie hinüber
prefs-double-click-selects = Wählt sie nur aus
prefs-speed = Geschwindigkeitslimit
prefs-speed-name = Geschwindigkeitslimit in Kbit/s
prefs-speed-off = Aus
prefs-speed-hint = 0 lässt Übertragungen unbegrenzt; ein Limit gilt für neue Verbindungen.
prefs-clear-finished = Abgeschlossene Übertragungen aus der Liste entfernen
prefs-editing = Serverdateien bearbeiten
prefs-editor = Öffnen mit
prefs-editor-default = Die Standard-App für jede Art
prefs-editor-hint = Öffne eine Serverdatei mit F4, und jedes Speichern geht zurück auf den Server.
prefs-deleting = Löschen
prefs-confirm-delete = Vor dem Löschen von Dateien auf dem Server fragen
prefs-delete-hint = Auf einem Server gelöschte Dateien lassen sich nicht zurückholen.
prefs-local = Dieser Computer
prefs-start-in = Starten in
prefs-start-last = Wo du aufgehört hast
prefs-start-hint = Eine gespeicherte Verbindung mit eigenem lokalem Ordner öffnet immer dort.
prefs-saved = Gespeicherte Verbindungen
prefs-saved-none = Noch keine.
prefs-saved-key = Schlüssel { $key }
prefs-saved-usual-keys = übliche Schlüssel
prefs-terminal = Aus einem Terminal
prefs-terminal-ssh = Mit ssh anmelden
prefs-terminal-include = Einfaches ssh, scp, rsync und git nutzen
prefs-terminal-hint = Setze die Include-Zeile oben in ~/.ssh/config.
prefs-kept = Wo sie liegen
prefs-kept-hint = Klartext, den nur du lesen kannst, ohne Passwörter.
prefs-copy = Kopieren
prefs-copy-tip = In die Zwischenablage kopieren
prefs-keys = Deine Schlüssel
prefs-keys-looking = Suche in ~/.ssh…
prefs-keys-none = Du hast noch keine SSH-Schlüssel.
prefs-keys-none-hint = Mit einem Schlüssel meldest du dich ohne Passwort bei Servern an.
prefs-key-passphrase = Passphrase
prefs-key-no-passphrase = Keine Passphrase
prefs-key-agent = Im ssh-agent
prefs-key-unused = Von keiner gespeicherten Verbindung genutzt
prefs-key-used = Genutzt von { $names }
prefs-key-copy = Öffentlichen Schlüssel kopieren
prefs-key-copy-tip = Kann bedenkenlos geteilt werden: füge ihn in die Schlüsselliste eines Servers ein
prefs-key-add = Zum Server hinzufügen
prefs-key-add-line = Öffnet ein Terminal: melde dich einmal mit deinem Passwort an
prefs-key-add-off = Speichere zuerst eine SFTP-Verbindung
prefs-keys-again = Erneut suchen
prefs-keys-again-tip = ~/.ssh erneut lesen
prefs-keys-how = Wie Schlüssel genutzt werden
prefs-keys-how-1 = Wähle in den Einstellungen jeder Verbindung einen Schlüssel; ohne einen probiert ssh seine üblichen Schlüssel.
prefs-keys-how-2 = Rivet FTP sendet nie einen privaten Schlüssel irgendwohin.

## The actions keys can do: in the menus, Quick Actions and on the Keyboard page. Menu items are Title Case in English; use your language's convention.

action-new_folder = Neuen Ordner erstellen…
action-preview = Vorschau
action-open_in_editor = Im Editor öffnen
action-new_connection = Neue Verbindung…
action-quick_connect = Schnellverbindung
action-edit_connection = Verbindung bearbeiten…
action-disconnect = Trennen
action-copy_location = Ort kopieren
action-rename = Umbenennen…
action-delete = Vom Server löschen…
action-hidden_files = Versteckte Dateien anzeigen
action-sidebar = Gespeicherte Verbindungen
action-transfers = Übertragungen
action-sort_name = Nach Name sortieren
action-sort_size = Nach Größe sortieren
action-sort_modified = Nach Änderungsdatum sortieren
action-sort_reversed = Umgekehrte Reihenfolge
action-home = Persönlicher Ordner
action-server_home = Server-Startordner
action-location = Ort…
action-other_pane = Anderer Bereich
action-upload = Hochladen
action-download = Herunterladen
action-clear_finished = Abgeschlossene entfernen
action-about = Über Rivet FTP

## Cards on the Keyboard page, named after the menus.

group-transfer = Übertragen
group-help = Hilfe

## Keyboard page: keys that can't be changed.

key-move-through-the-list = Durch die Liste bewegen
keys-up-down = Hoch / Runter
key-extend-the-selection = Auswahl erweitern
keys-shift-up-down = Shift+Hoch / Runter
key-open-a-folder-or-send-a-file-across = Ordner öffnen oder Datei auf die andere Seite senden

## The toolbar's buttons, as Preferences lists them on the Menu and Toolbar page.

toolbar-menu = Menü (wenn die Menüleiste ausgeblendet ist)
toolbar-connections = Gespeicherte Verbindungen
toolbar-new-connection = Neue Verbindung
toolbar-quick-connect = Schnellverbindung
toolbar-disconnect = Trennen
toolbar-up = Hoch
toolbar-refresh = Neu laden
toolbar-home = Persönlicher Ordner
toolbar-server-home = Server-Startordner
toolbar-new-folder = Neuer Ordner
toolbar-upload = Hochladen
toolbar-download = Herunterladen
toolbar-edit = Im Editor öffnen
toolbar-properties = Eigenschaften
toolbar-show-hidden = Versteckte Dateien anzeigen
toolbar-transfers = Übertragungen
toolbar-preferences = Einstellungen
toolbar-separator = Trennlinie
error-settings = die Einstellungen konnten nicht gespeichert werden: { $error }

## Why a connection to the server failed or ended.

sftp-refused-login = Der Server hat die Anmeldung abgelehnt. Prüfe Benutzername, Passwort oder Schlüssel und ob der Schlüssel auf dem Server hinzugefügt wurde (Einstellungen, SSH-Schlüssel, Zum Server hinzufügen).
sftp-host-changed = Die Identität des Servers hat sich seit der letzten Verbindung geändert, deshalb hat Rivet FTP angehalten. Wenn du das erwartet hast, entferne den alten Eintrag aus ~/.ssh/known_hosts.
sftp-no-server = Dieser Server wurde nicht gefunden. Prüfe die Adresse.
sftp-refused = Der Server hat die Verbindung abgelehnt. Prüfe Adresse und Port.
sftp-timed-out = Der Server hat nicht rechtzeitig geantwortet.
sftp-closed = Die Verbindung wurde geschlossen.
sftp-cant-start = sftp konnte nicht gestartet werden ({ $error }); ist OpenSSH installiert?
sftp-no-details = die Details der Datei konnten nicht gelesen werden
sftp-name-newline = SFTP kann keinen Namen mit Zeilenumbruch verarbeiten. Benenne die Datei um und versuche es erneut.

## Rivet Shell's FTP plugin: the panel item's menu and tooltip.

shell-none-yet = Noch keine Verbindungen: füge eine in Rivet FTP hinzu
shell-open = Rivet FTP öffnen
shell-no-connections = Keine Verbindungen
shell-connections = { $count ->
    [one] { $count } Verbindung
   *[other] { $count } Verbindungen
}

ftp-refused-login = Der Server hat die Anmeldung abgelehnt: { $error }
ftp-wants-password = Der Server möchte ein Passwort.
ftp-no-tls = Der Server wollte die Verbindung nicht verschlüsseln: { $error }
ftp-tls-untrusted = Dem Zertifikat des Servers konnte nicht vertraut werden: { $error }
ftp-tls-failed = Es konnte keine sichere Verbindung aufgebaut werden: { $error }
ftp-no-authorities = Dieser Computer hat keine Zertifizierungsstellen. Installiere ca-certificates.
ftp-not-ftp = Der Server hat nicht wie ein FTP-Server geantwortet.
ftp-data = Die Daten konnten nicht übertragen werden: { $error }
ftp-short = Die Übertragung endete zu früh: { $got } von { $total } Byte sind angekommen.
ftp-bad-name = FTP kann keinen Namen mit Zeilenumbruch senden.
ftp-too-deep = Diese Ordner sind zu tief verschachtelt.

cert-ask = Dem Zertifikat von { $server } vertrauen?
cert-ask-line = Keine Zertifizierungsstelle bürgt dafür. Prüfe den Fingerabdruck mit dem Betreiber des Servers.
cert-fingerprint = Fingerabdruck (SHA-256)
cert-trust = Vertrauen und verbinden
cert-dont-connect = Nicht verbinden
cert-changed = Das Zertifikat von { $server } hat sich geändert
cert-changed-line = Jemand könnte mithören. Vertraue dem neuen nur, wenn der Betreiber des Servers es geändert hat.
cert-before = Bisher vertraut
cert-now = Jetzt
cert-trust-new = Dem neuen vertrauen

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
tool-list_connections = Gespeicherte Verbindungen auflisten
tool-list_connections-about = Die in Rivet FTP gespeicherten Server: Name, Adresse, Typ und Ordner.
tool-list_folder = Ordner auf einem Server auflisten
tool-list_folder-about = Die Dateien und Ordner in einem Ordner auf einem gespeicherten Server, mit Größe und Datum.
tool-download = Von einem Server herunterladen
tool-download-about = Eine Datei oder einen Ordner von einem gespeicherten Server auf diesen Computer kopieren.
tool-upload = Auf einen Server hochladen
tool-upload-about = Dateien oder Ordner von diesem Computer auf einen gespeicherten Server kopieren, wo andere sie sehen können.
tool-open_connection = Verbindung in Rivet FTP öffnen
tool-open_connection-about = Das Fenster von Rivet FTP mit einer gespeicherten Verbindung öffnen, damit die Person sie nutzen kann.
