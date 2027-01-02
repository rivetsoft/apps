# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-ftp --help and what the commands print. Keep the commands, options, NAME, ADDRESS, KEY, FOLDER, TEXT and COMMAND as they are.

help =
    Rivet FTP: SFTP、FTP、FTPS でサーバーとのファイルを左右に並べてコピー

    使い方：
      rivet-ftp                          ウィンドウを開きます
      rivet-ftp open NAME                ウィンドウを開いて接続します
      rivet-ftp list                     保存した接続を表示します
      rivet-ftp add NAME ADDRESS [オプション]
                                         接続を保存します。例：
                                           rivet-ftp add "Work site" sftp://me@example.com/var/www
          --key KEY                      ログインに使うSSHキー：rivet-ftp keysの名前
                                         （id_ed25519）またはファイル
          --local FOLDER                 このコンピューターで開くフォルダー
          --note TEXT                    自分用のメモ
          --category NAME                サイドバーでのグループ
          --replace                      同じ名前の接続を置き換えます
          --implicit                     最初から TLS を使う FTPS（ポート 990）
          --active                       FTP のアクティブモード（サーバーから接続）
      rivet-ftp remove NAME              接続を削除します
      rivet-ftp show NAME                接続について保存されたすべての情報
      rivet-ftp url NAME                 ほかのプログラム用のアドレス
      rivet-ftp ssh NAME [COMMAND...]    保存したサーバーのフォルダーでsshログインします
                                         （またはそこでCOMMANDを実行します）
      rivet-ftp sftp NAME                そこでsftpのコマンドラインを開きます
      rivet-ftp keys                     SSHキーと、それを使う接続
      rivet-ftp shell-plugin             Rivet ShellのFTPプラグインとして動作します（シェルが起動します）
      rivet-ftp mcp                      標準入出力で AI アシスタントにツールを提供する
      rivet-ftp --install-desktop-entry  Rivet FTPをアプリランチャーに追加します（このユーザー用）
      rivet-ftp ssh-config               保存した接続にssh、scp、rsync、gitから
                                         名前で接続する方法

      sshとsftpに--printを付けると、実行する代わりにコマンドを表示します。
      NAMEには名前か、その短いssh名を指定できます（"Work site"またはwork-site）。

    アドレスはsftp://ユーザー@サーバー:ポート/フォルダー、ftp://…、ftps://…の形式です。
    ユーザー@サーバーだけならSFTPです。パスワードが接続ファイル
    （~/.config/rivet-ftp/connections.conf）に保存されることはありません。SSHログインにはキーかssh agentを使います。
cli-added = { $path }を追加しました
error-no-program = このプログラムが見つかりません：{ $error }
error-write = { $path }を書き込めませんでした：{ $error }
error-window = ウィンドウを開けませんでした：{ $error }
cli-cant-save = { $path }を保存できませんでした：{ $error }
cli-removed = 「{ $name }」を削除しました。
cli-which = どの接続ですか？（rivet-ftp { $command } NAME）
cli-one-name = rivet-ftp { $command }に指定できる名前は1つです。空白を含む名前は引用符で囲んでください
cli-sftp-no-command = sftpにはコマンドを指定できません。rivet-ftp ssh NAME COMMANDを使ってください
cli-cant-start = { $command }を起動できませんでした：{ $error }
cli-ssh-config-kept = Rivet FTPは{ $count }件のSFTP接続を含むssh設定を次の場所に保存しています：
cli-ssh-config-add = ssh、scp、rsync、gitから名前で接続するには、~/.ssh/configの先頭近くに次の行を追加してください：
cli-ssh-config-example = その後、例えば：  { $command }
cli-unknown-command = 不明なコマンド「{ $command }」です（rivet-ftp --helpを参照）
cli-needs-value = { $option }には値が必要です
cli-unknown-option = 不明なオプション{ $option }
cli-add-usage = 使い方：rivet-ftp add NAME ADDRESS（例：rivet-ftp add "Work site" sftp://me@example.com/var/www）
cli-key-sftp = --keyはSFTP（SSH）接続用です
cli-implicit-ftps = --implicit は FTPS 接続用です
cli-active-ftp = --active は FTP と FTPS の接続用です
cli-no-key-file = キーファイル{ $path }はありません（rivet-ftp keysを参照）
cli-saved = 「{ $name }」を保存しました（{ $address }）。
cli-log-in-with = ログイン：  { $command }
cli-no-keys = { $folder }にSSHキーがありません。Rivet FTP（設定、SSHキー）かssh-keygenで作成してください。
cli-col-key = キー
cli-col-type = 種類
cli-col-passphrase = パスフレーズ
cli-col-agent = エージェント
cli-col-used-by = 使用している接続
cli-yes = あり
cli-no = なし
cli-none-saved = 保存した接続はまだありません。次のコマンドで追加できます：
cli-col-name = 名前
cli-col-address = アドレス
cli-show-address = アドレス
cli-show-type = 種類
cli-show-server = サーバー
cli-show-server-port = { $server }  （ポート{ $port }）
cli-show-user = ユーザー
cli-show-key = SSHキー
cli-show-remote = リモート
cli-show-local = ローカル
cli-show-category = カテゴリー
cli-show-note = メモ
cli-show-tls = 暗号化
cli-show-mode = モード
cli-show-from-terminal = ターミナルから：{ $command }   （Include行があれば{ $alias }。rivet-ftp ssh-configを参照）
cli-not-found-none = 「{ $name }」という接続はありません（まだ保存されていません）
cli-not-found = 「{ $name }」という接続はありません。保存済み：{ $saved }

## The window: the two panes, the saved connections beside them and the transfers under them. "This computer" is the person's own computer; "the server" is the one connected to.

side-connections = 接続
side-empty = 保存した接続はありません
side-empty-line = ＋ボタンで追加できます
tip-new-connection = 新しい接続
cat-collapse = 折りたたむ
cat-expand = 展開
cat-new-here = ここに新しい接続…
cat-rename = カテゴリー名を変更…
cat-name = { $name }、{ $count }件の接続
cat-tip-open = クリックで折りたたみ · 右クリックでその他
cat-tip-closed = クリックで開く · 右クリックでその他
conn-connect = 接続
conn-connect-tab = 新しいタブで接続
conn-edit = 編集…
conn-copy-ssh = SSHコマンドをコピー
conn-move = カテゴリーへ移動
conn-category-none = なし
conn-new-category = 新しいカテゴリー…
conn-remove = 削除
conn-tip-server = サーバー
conn-tip-type = 種類
conn-tip-type-port = { $kind }、ポート{ $port }
conn-tip-key = SSHキー
conn-tip-remote = サーバーのフォルダー
conn-tip-local = ローカルフォルダー
pane-local = このコンピューター
pane-server = サーバー
state-connecting = 接続中…
state-connected = 接続済み
state-not-connected = 未接続
state-at = { $state }：{ $address }
tip-refresh = 再読み込み
tip-up = 1つ上のフォルダーへ
filter-local = このフォルダーを絞り込む
filter-server = サーバーのフォルダーを絞り込む
column-name = 名前
column-size = サイズ
column-modified = 更新日時
pane-not-connected-line = 保存した接続を選ぶか、上にアドレスを入力してください
pane-cant-open = このフォルダーを開けませんでした
pane-no-match = 一致するものはありません
pane-empty = このフォルダーは空です
pane-local-name = このコンピューターのファイル
pane-server-name = サーバーのファイル
drop-upload = ドロップしてアップロード
drop-download = ドロップしてダウンロード
pane-items = { $count }個の項目
pane-selected = { $count }個中{ $selected }個を選択
send-upload = アップロード
send-download = ダウンロード
tip-connect-first = 先にサーバーに接続してください
tip-select-first = 先にファイルを選択してください
path-name = パス
path-type = パスを入力
crumb-home = ホーム
crumb-file-system = ファイルシステム
kind-folder = フォルダー
items = { $count }個の項目
date-recent = { $month }月{ $day }日 { $time }
date-old = { $year }年{ $month }月{ $day }日
date-full = { $date } { $time }

## Right-clicking files.

item-open = 開く
item-open-with = アプリで開く
item-no-apps = この種類のファイルを開くアプリはありません
item-upload-one = 「{ $name }」をアップロード
item-upload-many = { $count }個の項目をアップロード
item-download-one = 「{ $name }」をダウンロード
item-download-many = { $count }個の項目をダウンロード
item-properties = プロパティ
item-new-folder = 新しいフォルダーを作成…
item-reload = 再読み込み
item-select-all = すべて選択

## The transfers under the panes.

status-transfers = 転送
status-editing = 編集中
status-editing-files = { $count }個のファイル（サーバーに保存し直します）
queue-title = 転送
queue-to-go = 残り{ $count }件
queue-done = { $count }件完了
queue-failed = { $count }件失敗
queue-clear = 完了を消去
queue-retry-failed = 失敗を再試行
queue-empty = 転送はまだありません
queue-empty-line = ペイン間でファイルをドラッグするか、アップロードとダウンロードを使ってください
job-done = 完了
job-took = { $what }（{ $time }）
job-speed = { $speed }/秒
job-of = { $got } / { $total }
job-left = 残り{ $time }
job-uploading = アップロード中 · { $time }
job-downloading = ダウンロード中 · { $time }
job-waiting = 待機中
job-to = → { $folder }
job-from-to =
    送信元：{ $from }
    送信先：{ $to }
job-upload-name = { $name }をアップロード、{ $status }
job-download-name = { $name }をダウンロード、{ $status }
job-retry = 再試行
job-retry-elsewhere = 再試行するには { $server } に接続してください
job-remove = リストから削除
job-disconnected = 切断されました
time-under-second = 1秒未満
time-s = { $s }秒
time-min-s = { $min }分{ $s }秒
time-h-min = { $h }時間{ $min }分

## The toolbar and the tabs.

toolbar-name = ツールバー
toolbar-customize = ツールバーをカスタマイズ…
toolbar-reset = ツールバーをリセット
quick-tip = 保存せずに接続
quick-tip-keys = 保存せずに接続（{ $keys }でアドレスを入力）
quick-hint = user@server  または  sftp://user@server:port/folder
quick-name = 接続先のアドレス
tip-disconnect = 切断
tip-connections = 保存した接続
tip-transfers = 転送
tip-hidden = 隠しファイルを表示
tip-up-active = アクティブなペインで1つ上のフォルダーへ
tip-reload-active = アクティブなペインを再読み込み
tip-home = ホームフォルダー
tip-server-home = サーバーのホームフォルダー
tip-new-folder = アクティブなペインに新しいフォルダー
tip-upload = 選択した項目をアップロード
tip-download = 選択した項目をダウンロード
tip-edit = サーバーのファイルをエディターで開く
tip-new-tab = 新しいタブ
tab-connecting = { $address }に接続中
tab-asking = 応答を待っています：タブを開いてください
tab-waiting = { $count }件の転送が進行中

## The menu bar.

menu-file = ファイル
menu-edit = 編集
menu-view = 表示
menu-go = 移動
menu-transfer = 転送
menu-help = ヘルプ
menu-button = メニュー
menu-connect-to = 接続先
menu-close-tab = タブを閉じる
menu-close-tab-disconnect = タブを閉じる（切断）
menu-sort = 項目の並べ替え
menu-sort-name = 名前順
menu-sort-size = サイズ順
menu-sort-modified = 更新日時順

## The connection editor.

form-new-title = 新しい接続
form-edit-title = 接続を編集
form-line = このウィンドウとターミナルのrivet-ftp用に保存されます
form-name = 名前
form-name-hint = 仕事用サイト
form-category = カテゴリー
form-categories = 使用中のカテゴリー
form-server = サーバー
form-type = 種類
form-sftp-tip = SSH経由のファイル：キーとssh agent
form-ftps-tip = TLS経由のFTP（暗号化）
form-ftp-tip = 通常のFTP（暗号化されません）
form-tls = 暗号化
form-tls-explicit = 明示的
form-tls-explicit-tip = 接続後に TLS を開始します（AUTH TLS）。通常はポート 21
form-tls-implicit = 暗黙的
form-tls-implicit-tip = 最初から TLS を使います。通常はポート 990
form-mode = モード
form-mode-passive = パッシブ
form-mode-passive-tip = このコンピューターがデータ接続を開くため、ほとんどのルーターで使えます
form-mode-active = アクティブ
form-mode-active-tip = データ用にサーバーがこのコンピューターへ接続します
form-address = アドレス
form-port-hint = ポート{ $port }
form-user = ユーザー
form-user-hint = サーバーでのユーザー名
form-key = SSHキー
form-key-auto = 自動：ssh agentといつものキー
form-key-other = ほかのファイル
form-key-other-pick = ほかのファイル…
form-key-passphrase = パスフレーズ
form-key-new = 新しいキー…
form-password = パスワード
form-password-saved = キーリングに保存済み
form-forget = 削除
form-forget-tip = 保存したパスワードとパスフレーズを削除
form-password-hint = 接続時に入力します
form-folders = フォルダー
form-remote = サーバー
form-remote-hint = サーバーのホームフォルダー
form-local = このコンピューター
form-local-hint = ホームフォルダー
form-sftp-line = sshと同じように、SSHキーかssh agentでログインします。
form-save-connect = 保存して接続
form-save = 保存
form-no-name = 接続に名前を付けてください。
form-no-address = サーバーのアドレスを入力してください。
form-bad-port = 「{ $port }」はポート番号ではありません。
form-exists = 「{ $name }」という接続はすでにあります。
field-name = 名前
field-category = カテゴリー
field-address = アドレス
field-port = ポート
field-user = ユーザー
field-key = SSHキーファイル
field-remote = サーバーのフォルダー
field-local = このコンピューターのフォルダー
field-file-name = ファイル名
field-comment = コメント
field-password = パスワード
field-text = テキスト

## Making an SSH key.

key-title = 新しいSSHキー
key-line = ~/.sshに保存、ssh-keygenで作成
key-file-name = ファイル名
key-ed25519-tip = 小さく速く安全：通常はこちら
key-rsa-tip = Ed25519に対応していない古いサーバー用
key-comment = コメント
key-passphrase = パスフレーズ
key-passphrase-hint = 任意（推奨）
key-repeat = もう一度入力
key-passphrase-line = パスフレーズを設定すると、キーをコピーされても安全です。
key-create = キーを作成
key-different = 2つのパスフレーズが一致しません。

## Asking for a password, Properties and the other questions.

ask-password = { $target }のパスワード
ask-passphrase = キー{ $key }のパスフレーズ
ask-passphrase-hint = キーのパスフレーズ
ask-line = { $name }に接続するため
ask-wrong = うまくいきませんでした。もう一度お試しください。
ask-remember = キーリングに記憶する
ask-no-keyring = パスワードをキーリングに保存するには、secret-tool（libsecret）をインストールしてください。
info-kind-local = { $kind }、このコンピューター
info-kind-server = { $kind }、サーバー
info-size-bytes = { $size }（{ $bytes }バイト）
info-where = 場所
info-owner = 所有者
info-owner-group = { $owner }（グループ{ $group }）
info-permissions = アクセス権
perm-read = 読み取り
perm-write = 書き込み
perm-open = 開く
perm-run = 実行
perm-owner = 所有者
perm-group = グループ
perm-everyone = 全員
perm-recursive = 中身すべてにも適用
perm-recursive-line = 中のフォルダーは、読み取れる場合は「開く」も付き、使える状態に保たれます。
apply = 適用
close = 閉じる
cancel = キャンセル
create = 作成
rename = 名前を変更
delete = 削除
clash-one-server = 「{ $name }」はすでにサーバーにあります
clash-one-local = 「{ $name }」はすでにこのコンピューターにあります
clash-many-server = { $count }個の項目はすでにサーバーにあります
clash-many-local = { $count }個の項目はすでにこのコンピューターにあります
clash-line = 比べてから、どうするか選んでください。
clash-from-local = このコンピューターから
clash-from-server = サーバーから
clash-on-server = サーバー上
clash-on-local = このコンピューター上
clash-newer = 新しい
clash-same = サイズも日時も同じです。おそらく同じファイルです。
clash-same-time = 日時は同じですが、サイズが違います。
clash-replace = 置き換え
clash-replace-all = すべて置き換え
clash-replace-older = 古いものを置き換え
clash-replace-older-tip = 送るものより古いものだけを置き換えます
clash-skip = これらをスキップ
clash-keep = 向こうのものを残す
ask-new-folder = 新しいフォルダー
ask-folder-name = フォルダー名
ask-rename = 名前を変更
ask-new-name = 新しい名前
ask-delete-one = 「{ $name }」をサーバーから削除しますか？
ask-delete-many = { $count }個の項目をサーバーから削除しますか？
ask-delete-line = 元に戻せません。フォルダーは中身ごと削除されます。
ask-new-category = 新しいカテゴリー
ask-category-for = { $name }用
ask-category-hint = クライアント、自宅ラボ、…
ask-rename-category = カテゴリー名を変更
ask-rename-category-line = 空にすると、その接続はカテゴリーから外れます。
ask-category-name = カテゴリー名
ask-conflict = 「{ $name }」はサーバー上で変更されました
ask-conflict-yes = サーバーのコピーを置き換え
ask-conflict-line = 開いてから誰かが変更しました。
ask-conflict-no = 今はしない

## Editing server files in a desktop app.

edit-editing = 編集中
edit-tip =
    { $server }の{ $path }
    コピー：{ $copy }
edit-in-app = { $app }で編集 · { $server }
edit-stop = 停止
edit-stop-tip = サーバーへの保存の送信をやめ、コピーを削除します
edit-opening = 開いています
edit-saving = サーバーに保存中
edit-open-tip = エディターでもう一度表示します
edit-saved-at = { $time }にサーバーに保存しました
edit-saves-go = 保存するとサーバーに送られます
edit-paused-dirty = 変更が保留中です：保存するには再接続してください
edit-paused = 変更を保存するには再接続してください
edit-try-again = 再試行
edit-not-saved = 未保存
edit-cant-download = ダウンロードできませんでした：{ $error }
edit-cant-open = { $app }を開けませんでした：{ $error }
edit-cant-save = サーバーに保存できませんでした：{ $error }
edit-cant-check = サーバーのコピーを確認できませんでした：{ $error }
edit-disconnected = 開く前に切断されました
preview-open-with = { $app }で開く
preview-edit-in = { $app }で編集

## The status bar.

said-copied-command = コピーしました：{ $command }
said-copied = { $text }をコピーしました
said-copied-key = { $name }の公開キーをコピーしました
said-removed = 「{ $name }」を削除しました。
said-saved = 「{ $name }」を保存しました。
said-saved-no-password = 「{ $name }」を保存しましたが、パスワードは保存できませんでした：{ $error }
said-made-key = キー{ $name }を作成しました。
said-cant-save = 保存できませんでした：{ $error }
said-no-folder = フォルダー{ $path }はありません
said-cant-open-it = 開けませんでした：{ $error }
said-no-connection = 「{ $name }」という保存した接続はありません。
said-connecting = { $target }に接続中…
said-connected = { $target }に接続しました。
said-connected-no-keyring = 接続しましたが、キーリングに保存できませんでした：{ $error }
said-disconnected = { $name }から切断しました。
said-cant-delete = 「{ $name }」を削除できませんでした：{ $error }
said-that-failed = 失敗しました：{ $error }
said-cant-read = このフォルダーを読み取れませんでした。F5キーで再試行できます。
said-connect-first = 先にサーバーに接続してください。
said-skipped = すでにあった{ $count }個の項目をスキップしました。
said-bad-folder-name = フォルダー名は空にできず、/も使えません。
said-cant-make-folder = フォルダーを作成できませんでした：{ $error }
said-made-folder = フォルダー「{ $name }」を作成しました。
said-exists = 「{ $name }」はすでにあります。
said-cant-rename = 名前を変更できませんでした：{ $error }
said-renamed = 「{ $name }」に名前を変更しました。
said-deleted-one = 「{ $name }」を削除しました。
said-deleted-many = { $count }個の項目を削除しました。
said-deleting = 「{ $name }」を削除中…
said-permissions = 「{ $name }」のアクセス権を変更しました。
said-cant-permissions = アクセス権を変更できませんでした：{ $error }
said-no-editor = 「{ $name }」を開けるアプリがありません。「アプリで開く」で選ぶか、設定でエディターを指定してください。
said-cant-make-copy = コピー用のフォルダーを作成できませんでした：{ $error }
said-opening = { $name }を開いています…
said-editing = { $app }で{ $name }を編集中です。保存するとサーバーに戻ります。
said-saved-edit = { $name }をサーバーに保存しました。
said-no-preview = 「{ $name }」のプレビューはありません。
said-cant-make-preview = プレビュー用のフォルダーを作成できませんでした：{ $error }
said-cant-open-window = ウィンドウを開けませんでした：{ $error }
said-cant-open-terminal = ターミナルを開けませんでした：{ $error }
said-cert-not-trusted = 接続しませんでした: { $server } の証明書は信頼されていません。

## Preferences.

page-toolbar = メニューとツールバー
page-transfers = 転送
page-connections = 接続
page-keys = SSHキー
prefs-appearance-about = スタイル、色、文字の大きさと、ウィンドウに表示するもの
prefs-toolbar-about = メニューバーを表示するかどうかと、ツールバーのボタン
prefs-transfers-about = ファイルを送る、編集する、削除するときの動作
prefs-connections-about = 保存したサーバーと、ターミナルからの接続
prefs-keys-about = サーバーへのログインに使うキー
prefs-keyboard-about = 行をクリックしてキーを変更します
about-line = サーバーとの間でファイルを並べて転送します。
prefs-window = ウィンドウ
prefs-show-sidebar = ペインの横に保存した接続
prefs-show-queue = ペインの下に転送
prefs-show-hidden = 隠しファイル
prefs-menubar = メニューバー
prefs-show-menubar = メニューバーを表示
prefs-menubar-hint = 隠すと、メニューはツールバーのメニューボタンにまとめられます（Ctrl+M）。
prefs-toolbar = ツールバー
prefs-toolbar-hint = クイック接続より前のボタンはその左に、残りは右に並びます。
prefs-sending = ファイルの送信
prefs-on-exists = すでにある場合
prefs-ask = 確認する
prefs-skip = スキップ
prefs-double-click = ファイルをダブルクリック
prefs-double-click-sends = 反対側へ送る
prefs-double-click-selects = 選択のみ
prefs-speed = 速度制限
prefs-speed-name = 速度制限（Kbit/s）
prefs-speed-off = オフ
prefs-speed-hint = 0で無制限です。制限は新しい接続から適用されます。
prefs-clear-finished = 完了した転送をリストから消す
prefs-editing = サーバーのファイルの編集
prefs-editor = 開くアプリ
prefs-editor-default = 種類ごとの既定のアプリ
prefs-editor-hint = F4キーでサーバーのファイルを開くと、保存するたびにサーバーに戻ります。
prefs-deleting = 削除
prefs-confirm-delete = サーバーのファイルを削除する前に確認する
prefs-delete-hint = サーバーで削除したファイルは元に戻せません。
prefs-local = このコンピューター
prefs-start-in = 開始フォルダー
prefs-start-last = 前回の場所
prefs-start-hint = ローカルフォルダーを指定した保存済みの接続は、常にそこで開きます。
prefs-saved = 保存した接続
prefs-saved-none = まだありません。
prefs-saved-key = キー{ $key }
prefs-saved-usual-keys = いつものキー
prefs-terminal = ターミナルから
prefs-terminal-ssh = sshでログイン
prefs-terminal-include = 通常のssh、scp、rsync、gitで使う
prefs-terminal-hint = Include行は~/.ssh/configの先頭近くに書いてください。
prefs-kept = 保存場所
prefs-kept-hint = 自分だけが読めるプレーンテキストで、パスワードは含みません。
prefs-copy = コピー
prefs-copy-tip = クリップボードにコピー
prefs-keys = キー
prefs-keys-looking = ~/.sshを確認中…
prefs-keys-none = SSHキーはまだありません。
prefs-keys-none-hint = キーがあれば、パスワードなしでサーバーにログインできます。
prefs-key-passphrase = パスフレーズあり
prefs-key-no-passphrase = パスフレーズなし
prefs-key-agent = ssh agentにあり
prefs-key-unused = 保存した接続では使われていません
prefs-key-used = 使用中：{ $names }
prefs-key-copy = 公開キーをコピー
prefs-key-copy-tip = 共有しても安全です：サーバーのキー一覧に貼り付けてください
prefs-key-add = サーバーに追加
prefs-key-add-line = ターミナルが開きます：一度だけパスワードでログインしてください
prefs-key-add-off = 先にSFTP接続を保存してください
prefs-keys-again = もう一度確認
prefs-keys-again-tip = ~/.sshを読み直す
prefs-keys-how = キーの使われ方
prefs-keys-how-1 = 接続ごとの設定でキーを選びます。選ばないと、sshはいつものキーを試します。
prefs-keys-how-2 = Rivet FTPが秘密キーをどこかへ送ることはありません。

## The actions keys can do: in the menus, Quick Actions and on the Keyboard page. Menu items are Title Case in English; use your language's convention.

action-new_folder = 新しいフォルダーを作成…
action-preview = プレビュー
action-open_in_editor = エディターで開く
action-new_connection = 新しい接続…
action-quick_connect = クイック接続
action-edit_connection = 接続を編集…
action-disconnect = 切断
action-copy_location = 場所をコピー
action-rename = 名前を変更…
action-delete = サーバーから削除…
action-hidden_files = 隠しファイルを表示
action-sidebar = 保存した接続
action-transfers = 転送
action-sort_name = 名前で並べ替え
action-sort_size = サイズで並べ替え
action-sort_modified = 更新日時で並べ替え
action-sort_reversed = 逆順
action-home = ホーム
action-server_home = サーバーのホーム
action-location = 場所…
action-other_pane = もう一方のペイン
action-upload = アップロード
action-download = ダウンロード
action-clear_finished = 完了した転送を消去
action-about = Rivet FTPについて

## Cards on the Keyboard page, named after the menus.

group-transfer = 転送
group-help = ヘルプ

## Keyboard page: keys that can't be changed.

key-move-through-the-list = リスト内を移動
keys-up-down = 上 / 下
key-extend-the-selection = 選択範囲を広げる
keys-shift-up-down = Shift+上 / 下
key-open-a-folder-or-send-a-file-across = フォルダーを開く、またはファイルを反対側へ送る

## The toolbar's buttons, as Preferences lists them on the Menu and Toolbar page.

toolbar-menu = メニュー（メニューバーを隠しているとき）
toolbar-connections = 保存した接続
toolbar-new-connection = 新しい接続
toolbar-quick-connect = クイック接続
toolbar-disconnect = 切断
toolbar-up = 上へ
toolbar-refresh = 再読み込み
toolbar-home = ホームフォルダー
toolbar-server-home = サーバーのホーム
toolbar-new-folder = 新しいフォルダー
toolbar-upload = アップロード
toolbar-download = ダウンロード
toolbar-edit = エディターで開く
toolbar-properties = プロパティ
toolbar-show-hidden = 隠しファイルを表示
toolbar-transfers = 転送
toolbar-preferences = 設定
toolbar-separator = 区切り線
error-settings = 設定を保存できませんでした：{ $error }

## Why a connection to the server failed or ended.

sftp-refused-login = サーバーがログインを拒否しました。ユーザー名、パスワード、キーと、キーがサーバーに追加されているか（設定、SSHキー、サーバーに追加）を確認してください。
sftp-host-changed = 前回の接続からサーバーの識別情報が変わったため、Rivet FTPは停止しました。想定どおりであれば、~/.ssh/known_hostsから古いエントリを削除してください。
sftp-no-server = そのサーバーが見つかりません。アドレスを確認してください。
sftp-refused = サーバーが接続を拒否しました。アドレスとポートを確認してください。
sftp-timed-out = サーバーが時間内に応答しませんでした。
sftp-closed = 接続が閉じられました。
sftp-cant-start = sftpを起動できませんでした（{ $error }）。OpenSSHはインストールされていますか？
sftp-no-details = ファイルの詳細を読み取れませんでした
sftp-name-newline = SFTPは改行を含む名前を扱えません。名前を変更してから、もう一度お試しください。

## Rivet Shell's FTP plugin: the panel item's menu and tooltip.

shell-none-yet = 接続はまだありません：Rivet FTPで追加してください
shell-open = Rivet FTPを開く
shell-no-connections = 接続なし
shell-connections = { $count }件の接続

ftp-refused-login = サーバーがログインを拒否しました: { $error }
ftp-wants-password = サーバーがパスワードを求めています。
ftp-no-tls = サーバーが接続の暗号化を拒否しました: { $error }
ftp-tls-untrusted = サーバーの証明書を信頼できませんでした: { $error }
ftp-tls-failed = 安全な接続を確立できませんでした: { $error }
ftp-no-authorities = このコンピューターには認証局がありません。ca-certificates をインストールしてください。
ftp-not-ftp = サーバーは FTP サーバーとして応答しませんでした。
ftp-data = データを転送できませんでした: { $error }
ftp-short = 転送が途中で止まりました: { $total } バイト中 { $got } バイトが届きました。
ftp-bad-name = 改行を含む名前は FTP で送れません。
ftp-too-deep = フォルダーの階層が深すぎてたどれません。

cert-ask = { $server } の証明書を信頼しますか？
cert-ask-line = 認証局の保証がありません。サーバーの管理者にフィンガープリントを確認してください。
cert-fingerprint = フィンガープリント (SHA-256)
cert-trust = 信頼して接続
cert-dont-connect = 接続しない
cert-changed = { $server } の証明書が変わりました
cert-changed-line = 通信を盗聴されている可能性があります。管理者が変更した場合にだけ新しい証明書を信頼してください。
cert-before = 以前に信頼した証明書
cert-now = 現在
cert-trust-new = 新しい証明書を信頼

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = AI アシスタントが使えるものと、確認するタイミング
tool-list_connections = 保存済みの接続を一覧
tool-list_connections-about = Rivet FTPに保存されたサーバー。それぞれの名前、アドレス、種類、フォルダー。
tool-list_folder = サーバー上のフォルダーを一覧
tool-list_folder-about = 保存済みサーバーのフォルダー内のファイルとフォルダー。サイズと日付付き。
tool-download = サーバーからダウンロード
tool-download-about = 保存済みサーバーからこのコンピューターへファイルやフォルダーをコピーします。
tool-upload = サーバーへアップロード
tool-upload-about = このコンピューターから保存済みサーバーへファイルやフォルダーをコピーします。ほかの人に見える場合があります。
tool-open_connection = Rivet FTPで接続を開く
tool-open_connection-about = 保存済みの接続でRivet FTPのウィンドウを開き、ユーザーが使えるようにします。
