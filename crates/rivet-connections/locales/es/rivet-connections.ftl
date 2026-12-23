# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Errors about a connection, shown in Rivet FTP's window and printed by rivet-ftp. Keep SFTP, FTP, FTPS and SSH.

error-no-name = ponle un nombre a la conexión (sin [ ni ])
error-protocol = protocolo desconocido "{ $scheme }" (usa sftp, ftp o ftps)
error-password-in-address = deja la contraseña fuera de la dirección; Rivet FTP guarda las contraseñas en tu llavero y SSH usa claves
error-no-server = no hay ningún servidor en "{ $address }"
error-needs-ssh = "{ $name }" es una conexión { $kind }; { $tool } necesita una SFTP (SSH)
error-taken = ya hay una conexión llamada "{ $name }"
error-same-alias = "{ $name }" tendría el mismo nombre de ssh ({ $alias }) que "{ $other }"
error-port = "{ $port }" no es un número de puerto
error-bracket = falta cerrar un [ en la dirección

## SSH keys.

key-no-name = Ponle un nombre de archivo a la clave.
key-bad-name = Usa letras, números, puntos, guiones y guiones bajos para el nombre de archivo.
key-ssh-file = "{ $name }" es uno de los archivos propios de ssh.
key-taken = Ya hay una clave llamada "{ $name }".
key-no-keygen = no se pudo ejecutar ssh-keygen ({ $error }); ¿está instalado OpenSSH?
key-keygen-failed = ssh-keygen falló

## The keyring.

keyring-password = Contraseña de Rivet FTP para { $connection }
keyring-passphrase = Frase de paso de clave de Rivet FTP para { $connection }
