# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The Plugins page in Preferences

installed = インストール済み
no-plugins = { $app } のプラグインはまだありません
needs = { $what } が必要です
tag-changes = 変更
tag-reads = 読み取り
tag-network = ネットワーク
tag-no-sandbox = サンドボックスなし
no-sandbox-hint = ここにはサンドボックスがありません。bubblewrap をインストールするか、サンドボックスなしで実行してください
run-unsandboxed = サンドボックスなしで実行
plugins-go-in = プラグインの場所: { $path }
newer-app = このアプリの新しいバージョン

## Problems running a plugin

plugin-off = そのプラグインはオフです
keeps-stopping = { $name } が何度も停止したため、1分間一時停止しています
plugin-api-newer = { $name } にはこのアプリの新しいバージョンが必要です
plugin-api-mismatch = { $name } はこのバージョンのアプリでは動作しません
plugin-stopped = プラグインが停止しました
plugin-too-long = プラグインの応答が { $seconds } 秒を超えました
plugin-no-program = プラグインにプログラムがありません
plugin-failed = プラグインはその操作を実行できませんでした
not-installed = { $program } がインストールされていません
cant-start = { $program } を起動できませんでした: { $error }
no-pipe = プラグインと通信できませんでした

## Problems running a formatter

formatter-cant-start = フォーマッターを起動できませんでした
formatter-no-program = フォーマッターにプログラムがありません
formatter-too-long = { $program } の処理が { $seconds } 秒を超えました
cant-format = { $program } はこのファイルを整形できませんでした
formatter-said = { $program }: { $why }
not-text = { $program } がテキストではないものを出力しました

## Installing plugins from the plugin list

revoked-hint = プラグイン一覧によってオフにされました: { $reason }
list-unreadable = プラグイン一覧を今は読み込めません
revoked-unreadable = 取り下げられたプラグインの一覧を今は読み込めません
cant-read = { $path } を読み込めませんでした: { $error }
no-list = プラグイン一覧を取得できませんでした。接続を確認して、もう一度お試しください。
no-release = { $name } には、このバージョンの { $app } 向けのリリースがありません。
no-release-apps = { $name } には、まだ Rivetsoft のアプリ向けのリリースがありません。
not-matching = ダウンロードがプラグイン一覧と一致しないため、何もインストールしませんでした。後でもう一度お試しください。
not-a-source = { $source } はファイルでもフォルダでもアドレスでもありません
download-failed = ダウンロードに失敗しました。接続を確認して、もう一度お試しください。
install-curl = プラグインをダウンロードするには curl をインストールしてください。
cant-run = { $program } を実行できませんでした: { $error }
not-a-plugin = そのファイルはプラグインではありません。plugin.conf を含む .tar.gz である必要があります。
bad-id = 「{ $id }」はプラグインのフォルダ名にできません。小文字、数字、ダッシュを使ってください。
no-conf = そのフォルダには plugin.conf がありません。
needs-newer = { $name } には、新しいバージョンの { $app } が必要です。
adds-nothing = plugin.conf がアプリに何も追加しないため、インストールできません。
link-outside = そのプラグインには自身のフォルダの外を指すリンクがあるため、インストールしませんでした。
not-a-file = そのプラグインにはファイルでもフォルダでもないものが含まれているため、インストールしませんでした。
cant-make = { $path } を作成できませんでした: { $error }
cant-replace = { $path } を置き換えられませんでした: { $error }
cant-place = プラグインを { $path } に配置できませんでした: { $error }
cant-copy = { $path } をコピーできませんでした: { $error }
cant-remove = { $path } を削除できませんでした: { $error }
not-here = { $id } という名前のプラグインはインストールされていません

## Get Plugins, the second tab of the Plugins page: the plugins in the list for this app

get-plugins = プラグインを入手
get-for = { $app } のプラグイン
getting-list = プラグイン一覧を取得しています…
none-listed = { $app } のプラグインはまだ一覧にありません
try-again = 再試行
install = インストール
installing = インストールしています…
update-to = { $version }にアップデート
is-installed = インストール済み
tag-official = 公式
get-by = バージョン { $version }、作者: { $author }
get-also-for = { $apps } にも対応
get-source = ソース
couldnt-install = { $name } をインストールできませんでした: { $why }
get-foot = インストールしたプラグインは、「インストール済み」でオンにするまでオフのままです。
