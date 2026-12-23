# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Errors about a connection, shown in Rivet FTP's window and printed by rivet-ftp. Keep SFTP, FTP, FTPS and SSH.

error-no-name = 请给连接起个名称（不含 [ 或 ]）
error-protocol = 未知协议“{ $scheme }”（请使用 sftp、ftp 或 ftps）
error-password-in-address = 请不要在地址中包含密码；Rivet FTP 将密码保存在你的密钥环中，SSH 使用密钥
error-no-server = “{ $address }”中没有服务器
error-needs-ssh = “{ $name }”是 { $kind } 连接；{ $tool } 需要 SFTP（SSH）连接
error-taken = 已有名为“{ $name }”的连接
error-same-alias = “{ $name }”的 ssh 名称（{ $alias }）会与“{ $other }”相同
error-port = “{ $port }”不是端口号
error-bracket = 地址中的 [ 未闭合

## SSH keys.

key-no-name = 请为密钥指定文件名。
key-bad-name = 文件名请使用字母、数字、点、连字符和下划线。
key-ssh-file = “{ $name }”是 ssh 自己的文件。
key-taken = 已有名为“{ $name }”的密钥。
key-no-keygen = 无法运行 ssh-keygen（{ $error }）；是否已安装 OpenSSH？
key-keygen-failed = ssh-keygen 失败

## The keyring.

keyring-password = { $connection } 的 Rivet FTP 密码
keyring-passphrase = { $connection } 的 Rivet FTP 密钥口令
