# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Command line

help-title = Rivet Disk Jockey：ドライブの管理とUSBメモリーへのイメージ書き込み
help-usage = 使い方：
help-open = ウィンドウを開きます
help-image = 書き込むイメージを指定して開きます
help-device = ドライブを表示します
help-screenshot = サンプルデータでウィンドウを描いて保存します
help-desktop-entry = このユーザーのアプリランチャーにRivet Disk Jockeyを追加します
help-mcp = 標準入出力でAIアシスタントにツールを提供します
help-version = バージョンを表示します
cli-added = { $path }を追加しました
error-unknown-option = 不明なオプション{ $option }

## Menus, tooltips and keys

menu-file = ファイル
menu-edit = 編集
menu-view = 表示
menu-help = ヘルプ
action-open = イメージを選択…
action-sidebar = サイドバーを表示
action-about = Rivet Disk Jockeyについて
tip-menu = メニュー
tip-hide-sidebar = サイドバーを隠す
tip-show-sidebar = サイドバーを表示
tip-reload = ドライブを再読み込み
close-preferences-or-a-dialog = 設定やダイアログを閉じる

## Sidebar

sidebar-drives = ドライブ
sidebar-images = イメージ
empty-drives = ドライブが見つかりません
empty-drives-hint = 接続するとここに表示されます。

## A drive's page

card-drive = ドライブ
drive-model = モデル
drive-size = サイズ
drive-connection = 接続
drive-device = デバイス
drive-table = パーティションテーブル
drive-health = 状態
bus-card = メモリーカード
bus-file = イメージファイル
bus-internal = 内蔵
health-good = 良好
health-failing = 故障の兆候
health-celsius = { $n } °C
health-hours = 通電{ $count }時間
health-bad-sectors = 不良セクター{ $count }個
needs-udisks = ドライブの変更には、現在動いていないUDisksが必要です。
button-eject = 取り出す
button-power-off = 電源を切る
button-write-here = ここにイメージを書き込む
button-format-drive = ドライブをフォーマット…

## Partitions

volume-whole = ドライブ全体
volume-numbered = パーティション{ $n }
volume-used = { $size }中{ $used }使用
volume-mounted = { $path }にマウント中
volume-unmounted = 未マウント
volume-swap = スワップとして使用中
fs-none = ファイルシステムなし
fs-swap = スワップ
fs-encrypted = 暗号化
button-mount = マウント
button-unmount = マウント解除
button-rename = 名前を変更…
button-check = 検査
button-format = フォーマット…

## Writing an image

write-title = イメージの書き込み
card-image = イメージ
card-target = ドライブ
button-choose-image = イメージを選択…
picker-title = イメージを選択
picker-images = ディスクイメージ
write-sha256 = SHA-256（省略可）
write-sha256-hint = ダウンロードページのチェックサムを貼り付け
write-sha256-wrong = SHA-256チェックサムは64文字の英数字です。
write-no-drive = USBメモリーかメモリーカードを接続してください。
write-verify = 書き込み後にドライブを検証
button-write = 書き込む…
phase-checking = { $image }を確認中
phase-writing = { $image }を{ $drive }に書き込み中
phase-verifying = { $drive }を読み戻し中
write-progress = { $percent }% · { $done } · { $speed }/s
button-stop = 中止
ended-done = { $drive }の準備ができました
ended-done-verified = { $image }を書き込み、読み戻して確認しました。
ended-done-written = { $image }を書き込みました。
ended-failed = { $image }は書き込まれませんでした
button-write-another = 別のイメージを書き込む

## Questions

confirm-write-title = { $drive }（{ $size }）を消去しますか？
confirm-write-line = 中身はすべて{ $image }に置き換わります。
button-write-confirm = イメージを書き込む
confirm-format-volume = { $drive }（{ $size }）の{ $volume }をフォーマットしますか？
confirm-format-drive = { $drive }（{ $size }）をフォーマットしますか？
confirm-format-line = 中身はすべて消去されます。
button-format-confirm = フォーマット
field-name = 名前
rename-title = パーティションの名前を変更
button-rename-confirm = 名前を変更
confirm-stop-title = 書き込みを中止しますか？
confirm-stop-line = ドライブは書きかけのままになります。
button-stop-confirm = 書き込みを中止
button-keep-writing = 書き込みを続ける

## Status messages

doing-eject = { $name }を取り出しています…
done-eject = { $name }は安全に取り外せます
doing-power-off = { $name }の電源を切っています…
doing-mount = { $name }をマウントしています…
done-mount = { $path }にマウントしました
doing-unmount = { $name }のマウントを解除しています…
done-unmount = { $name }のマウントを解除しました
doing-check = { $name }を検査しています…
done-check = { $name }にエラーはありません
doing-format = { $name }をフォーマットしています…
done-format = { $name }をフォーマットしました
doing-rename = 名前を変更しています…
done-rename = 名前を変更しました

## What went wrong

fail-check = { $name }にエラーがあります
fail-gone = ドライブが入れ替わったか、取り外されました。
fail-dismissed = パスワードのウィンドウが閉じられました。
fail-not-allowed = このドライブを変更する権限がありません。
fail-busy = ドライブは使用中です。開いているものを閉じて、もう一度お試しください。
fail-checksum = イメージがSHA-256チェックサムと一致しないため、何も書き込んでいません。
fail-differs = 読み戻した内容が異なります。ドライブが劣化しているか、偽物かもしれません。
fail-too-big = イメージがドライブより大きいです。
fail-cancelled = 完了前に中止しました。
fail-corrupt = 圧縮されたイメージが壊れています。
fail-packed = 先にこのファイルを展開して、中のイメージを選んでください。
fail-image-on-target = イメージが書き込み先のドライブ上にあります。
fail-io = ドライブが応答しなくなりました。取り外されたか、故障しかけている可能性があります。
fail-changed = 書き込み中にイメージが変わりました。ダウンロードが完了しているか確認してから、もう一度書き込んでください。
fail-stopped = 理由を示さずに停止しました。

## Why a drive is never erased

refusal-system = このドライブはシステムが動いているため、表示のみです。
refusal-internal = 内蔵ドライブはここでは消去しません。
refusal-optical = 光学ドライブへはここでは書き込めません。
refusal-read-only = ドライブは読み取り専用です。
refusal-empty = ドライブに何も入っていません。
refusal-in-use = ドライブの一部がロック解除中か、別のボリュームに使われています。

## Preferences and About

prefs-general-about = Rivet Disk Jockeyの動作
prefs-appearance-about = スタイル、色、文字サイズ
prefs-tools-about = AIアシスタントが使えるものと、確認のタイミング
prefs-keyboard-about = キーとその働き
prefs-writing = イメージの書き込み
prefs-window = ウィンドウ
prefs-sidebar = サイドバーを表示
about-line = ドライブの管理とUSBメモリーへのイメージ書き込み。
tool-list_drives = ドライブの一覧
tool-list_drives-about = コンピューターのドライブとパーティション。サイズ、ファイルシステム、マウント先、状態を含みます。
