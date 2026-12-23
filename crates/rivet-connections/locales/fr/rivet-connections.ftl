# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Errors about a connection, shown in Rivet FTP's window and printed by rivet-ftp. Keep SFTP, FTP, FTPS and SSH.

error-no-name = donnez un nom à la connexion (sans [ ni ])
error-protocol = protocole inconnu « { $scheme } » (utilisez sftp, ftp ou ftps)
error-password-in-address = retirez le mot de passe de l’adresse ; Rivet FTP garde les mots de passe dans votre trousseau, et SSH utilise des clés
error-no-server = aucun serveur dans « { $address } »
error-needs-ssh = « { $name } » est une connexion { $kind } ; { $tool } a besoin d’une connexion SFTP (SSH)
error-taken = il existe déjà une connexion nommée « { $name } »
error-same-alias = « { $name } » aurait le même nom ssh ({ $alias }) que « { $other } »
error-port = « { $port } » n’est pas un numéro de port
error-bracket = [ non fermé dans l’adresse

## SSH keys.

key-no-name = Donnez un nom de fichier à la clé.
key-bad-name = Utilisez des lettres, chiffres, points, tirets et traits de soulignement pour le nom de fichier.
key-ssh-file = « { $name } » est l’un des fichiers propres à ssh.
key-taken = Il existe déjà une clé nommée « { $name } ».
key-no-keygen = impossible de lancer ssh-keygen ({ $error }) ; OpenSSH est-il installé ?
key-keygen-failed = ssh-keygen a échoué

## The keyring.

keyring-password = Mot de passe Rivet FTP pour { $connection }
keyring-passphrase = Phrase secrète de clé Rivet FTP pour { $connection }
