### rivet-connections: saved server connections for Rivet FTP, with no interface (crates/rivet-connections). English is the source.

## Errors about a connection, shown in Rivet FTP's window and printed by rivet-ftp. Keep SFTP, FTP, FTPS and SSH.

error-no-name = give the connection a name (without [ or ])
# $scheme is what was typed before "://". Keep sftp, ftp and ftps.
error-protocol = unknown protocol "{ $scheme }" (use sftp, ftp or ftps)
error-password-in-address = leave the password out of the address; Rivet FTP keeps passwords in your keyring, and SSH uses keys
# $address is what was typed.
error-no-server = no server in "{ $address }"
# $kind is FTP or FTPS; $tool is ssh or sftp.
error-needs-ssh = "{ $name }" is an { $kind } connection; { $tool } needs an SFTP (SSH) one
error-taken = there is already a connection called "{ $name }"
# $alias is the short name ssh uses, such as "work-site".
error-same-alias = "{ $name }" would have the same ssh name ({ $alias }) as "{ $other }"
# $port is what was typed.
error-port = "{ $port }" isn't a port number
# An IPv6 address is written in [ ].
error-bracket = unclosed [ in the address

## SSH keys.

key-no-name = Give the key a file name.
key-bad-name = Use letters, numbers, dots, dashes and underscores for the file name.
# $name is like "known_hosts".
key-ssh-file = "{ $name }" is one of ssh's own files.
key-taken = There's already a key called "{ $name }".
# $error is the system's reason. Keep ssh-keygen and OpenSSH.
key-no-keygen = couldn't run ssh-keygen ({ $error }); is OpenSSH installed?
key-keygen-failed = ssh-keygen failed

## The keyring.

# The name a saved password has in the keyring (shown in Passwords and Keys). $connection is the connection's name.
keyring-password = Rivet FTP password for { $connection }
keyring-passphrase = Rivet FTP key passphrase for { $connection }
