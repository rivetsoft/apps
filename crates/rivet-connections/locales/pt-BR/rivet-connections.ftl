# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Errors about a connection, shown in Rivet FTP's window and printed by rivet-ftp. Keep SFTP, FTP, FTPS and SSH.

error-no-name = dê um nome à conexão (sem [ ou ])
error-protocol = protocolo desconhecido "{ $scheme }" (use sftp, ftp ou ftps)
error-password-in-address = deixe a senha fora do endereço; o Rivet FTP guarda as senhas no seu chaveiro, e o SSH usa chaves
error-no-server = nenhum servidor em "{ $address }"
error-needs-ssh = "{ $name }" é uma conexão { $kind }; { $tool } precisa de uma SFTP (SSH)
error-taken = já existe uma conexão chamada "{ $name }"
error-same-alias = "{ $name }" teria o mesmo nome no ssh ({ $alias }) que "{ $other }"
error-port = "{ $port }" não é um número de porta
error-bracket = [ sem fechamento no endereço

## SSH keys.

key-no-name = Dê um nome de arquivo à chave.
key-bad-name = Use letras, números, pontos, hifens e sublinhados no nome do arquivo.
key-ssh-file = "{ $name }" é um dos arquivos do próprio ssh.
key-taken = Já existe uma chave chamada "{ $name }".
key-no-keygen = não foi possível executar o ssh-keygen ({ $error }); o OpenSSH está instalado?
key-keygen-failed = o ssh-keygen falhou

## The keyring.

keyring-password = Senha do Rivet FTP para { $connection }
keyring-passphrase = Frase secreta da chave do Rivet FTP para { $connection }
