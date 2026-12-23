# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Errors about a connection, shown in Rivet FTP's window and printed by rivet-ftp. Keep SFTP, FTP, FTPS and SSH.

error-no-name = 接続に名前を付けてください（[ と ] は使えません）
error-protocol = 不明なプロトコル「{ $scheme }」です（sftp、ftp、ftpsを使ってください）
error-password-in-address = アドレスにパスワードを含めないでください。Rivet FTPはパスワードをキーリングに保存し、SSHはキーを使います
error-no-server = 「{ $address }」にサーバーがありません
error-needs-ssh = 「{ $name }」は{ $kind }接続です。{ $tool }にはSFTP（SSH）接続が必要です
error-taken = 「{ $name }」という接続はすでにあります
error-same-alias = 「{ $name }」のssh名（{ $alias }）が「{ $other }」と同じになります
error-port = 「{ $port }」はポート番号ではありません
error-bracket = アドレスの [ が閉じていません

## SSH keys.

key-no-name = キーのファイル名を入力してください。
key-bad-name = ファイル名には英数字、ピリオド、ハイフン、アンダースコアを使ってください。
key-ssh-file = 「{ $name }」はssh自身のファイルです。
key-taken = 「{ $name }」というキーはすでにあります。
key-no-keygen = ssh-keygenを実行できませんでした（{ $error }）。OpenSSHはインストールされていますか？
key-keygen-failed = ssh-keygenが失敗しました

## The keyring.

keyring-password = { $connection }のRivet FTPパスワード
keyring-passphrase = { $connection }のRivet FTPキーパスフレーズ
