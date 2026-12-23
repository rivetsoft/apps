# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Errors about a connection, shown in Rivet FTP's window and printed by rivet-ftp. Keep SFTP, FTP, FTPS and SSH.

error-no-name = gib der Verbindung einen Namen (ohne [ oder ])
error-protocol = unbekanntes Protokoll "{ $scheme }" (nutze sftp, ftp oder ftps)
error-password-in-address = lass das Passwort aus der Adresse weg; Rivet FTP bewahrt Passwörter in deinem Schlüsselbund auf, und SSH nutzt Schlüssel
error-no-server = kein Server in "{ $address }"
error-needs-ssh = "{ $name }" ist eine { $kind }-Verbindung; { $tool } braucht eine SFTP-Verbindung (SSH)
error-taken = es gibt bereits eine Verbindung namens "{ $name }"
error-same-alias = "{ $name }" hätte denselben ssh-Namen ({ $alias }) wie "{ $other }"
error-port = "{ $port }" ist keine Portnummer
error-bracket = nicht geschlossene [ in der Adresse

## SSH keys.

key-no-name = Gib dem Schlüssel einen Dateinamen.
key-bad-name = Nutze für den Dateinamen Buchstaben, Ziffern, Punkte, Bindestriche und Unterstriche.
key-ssh-file = "{ $name }" ist eine der eigenen Dateien von ssh.
key-taken = Es gibt bereits einen Schlüssel namens "{ $name }".
key-no-keygen = ssh-keygen konnte nicht ausgeführt werden ({ $error }); ist OpenSSH installiert?
key-keygen-failed = ssh-keygen ist fehlgeschlagen

## The keyring.

keyring-password = Rivet-FTP-Passwort für { $connection }
keyring-passphrase = Rivet-FTP-Schlüssel-Passphrase für { $connection }
