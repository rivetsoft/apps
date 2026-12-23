# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-snip --help, and what it prints. Keep the commands, their options, FILE and SECONDS as they are; the descriptions are lined up after them by the program.

help-title = Rivet Snip: スクリーンショットを切り抜いて書き込む
help-usage = 使い方:
help-desktop-entry = Rivet Snipをアプリランチャーに追加（このユーザー用）
help-help = このヘルプ
help-version = バージョン
cli-added = { $path }を追加しました
help-open-file = 画像（PNG、JPEGまたはWebP）を開いて切り抜き、書き込む
help-stdin = 標準入力から画像を読み込む
help-capture =
    画面を撮影して開く（指定があれば
    待ってから）
help-clipboard = クリップボードの画像を開く
help-empty = 画像なしで開く: 撮影するか、開くか、貼り付けます
help-options = オプション:
help-replace =
    保存するとFILEを上書きします。指定しない場合、保存すると
    FILEの横に新しいファイルを作り、元のファイルはそのまま残ります。
help-compositor =
    コンポジター向け: 保存したスクリーンショットに対して`rivet-snip FILE --replace`を実行するか、PNGを
    `rivet-snip -`にパイプします。ウィンドウでは、Ctrl+Cで画像をコピー、Ctrl+Sで保存します。

## Errors on the command line, after "rivet-snip: ". Clauses in lower case. $error is the system's reason.

error-no-program = このプログラムが見つかりません: { $error }
error-write = { $path }を書き込めません: { $error }
error-unknown-option = 不明なオプション{ $option }（--helpを参照）
error-window = ウィンドウを開けません: { $error }
error-settings = 設定を保存できません: { $error }
error-delay = --delayには60までの秒数を指定します

## Why a picture couldn't be opened or taken. $path is a file; $error the reason. Lower-case parts are put after one of the sentences.

cant-open-picture = 画像を開けませんでした: { $error }。
cant-take-screenshot = スクリーンショットを撮れませんでした: { $error }。
cant-open-clipboard = クリップボードの画像を開けませんでした: { $error }。
cant-read-file = { $path }を読み込めません: { $error }
cant-open-file = { $path }を開けません: { $error }
cant-save-file = { $path }を保存できませんでした: { $error }。
not-a-picture = 読み込める画像ではありません（{ $error }）
picture-empty = 画像が空です
cant-read-stdin = 画像を読み込めません: { $error }
no-picture-came = 画像が届きませんでした
screenshot-refused = デスクトップがスクリーンショットを許可しませんでした
clipboard-needs-wl-paste = コマンドラインからクリップボードを読むにはwl-paste（wl-clipboard）が必要です
clipboard-no-picture = クリップボードに画像がありません

## File names.

file-screenshot = スクリーンショット { $date }
file-marked = { $name } 書き込み済み
file-picture = 画像

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = ファイル
menu-edit = 編集
menu-view = 表示
menu-help = ヘルプ
menu-button = メニュー

## Keyboard actions: menu items, Quick Actions, the Keyboard page and the tools' tooltips.

action-take_screenshot = スクリーンショットを撮る
action-open = 開く…
action-copy = コピー
action-save_as = 名前を付けて保存…
action-close_after_copying = コピー後に閉じる
action-remove_mark = 書き込みを削除
action-undo_crop = 切り抜きを元に戻す
action-zoom_fit = 全体を表示
action-actual_size = 実際のサイズ
action-tool_select = 選択
action-tool_crop = 切り抜き
action-tool_arrow = 矢印
action-tool_line = 線
action-tool_box = 四角形
action-tool_oval = 楕円
action-tool_pen = ペン
action-tool_highlighter = 蛍光ペン
action-tool_text = テキスト
action-tool_number = 番号
action-tool_blur = ぼかし
action-about = Rivet Snipについて
group-tools = ツール
group-help = ヘルプ

## Keyboard page: keys that can't be changed. Keep the key names; translate the words in them ("drag", "scroll").

key-paste-a-picture = 画像を貼り付け
key-clear-the-selection-or-stop-a-crop = 選択を解除、または切り抜きをやめる
key-keep-a-line-straight-or-a-shape-square = 線をまっすぐ、図形を正方形に保つ
key-finish-the-text-start-a-new-line-in-it = テキストを確定 / テキスト内で改行
key-zoom = ズーム
key-move-around-a-zoomed-picture = 拡大した画像内を移動
keys-shift-drag = Shift+ドラッグ
keys-ctrl-scroll = Ctrl+スクロール
keys-scroll-or-middle-drag = スクロール、または中ボタンでドラッグ

## What each tool does, after its name in its tooltip.

tip-select = 書き込みを移動します。
tip-select-remove = 書き込みを移動するか、{ $keys }で削除します。
tip-crop = 残したい部分をドラッグします。
tip-blur = 読まれたくない部分をドラッグします。
tip-text = クリックして入力し、Enterを押します。
tip-number = クリックするたびに次の番号を置きます。
tip-shape = Shiftを押したままにすると、まっすぐまたは正方形になります。
tip-tool = { $tool }。{ $what }

## The toolbar and the bar at the bottom.

tip-with-keys = { $tip }（{ $keys }）
toolbar-save = 保存
toolbar-copy = コピー
colors = 色
color-red = 赤
color-orange = オレンジ
color-yellow = 黄
color-green = 緑
color-blue = 青
color-pink = ピンク
color-white = 白
color-black = 黒
widths = 線の太さ
width-thin = 細い
width-medium = 中
width-thick = 太い
zoom-fit = 全体

## The picture.

empty-title = まだ画像がありません
empty-line = スクリーンショットを撮るか、Ctrl+Oで画像を開くか、Ctrl+Vで貼り付けてください。
canvas = 画像
drop-open = ドロップして開く
sample-text = ここを押す

## The status bar.

said-copied = クリップボードにコピーしました
said-saved = { $path }として保存しました
said-cropped = { $width } × { $height }に切り抜きました
said-drop-first = 先に書き込みをコピーまたは保存してから、もう一度画像をドロップしてください。

## Questions and the file picker.

ask-close = コピーも保存もせずに閉じますか？
ask-close-button = 閉じる
ask-open = この画像をコピーも保存もせずに別の画像を開きますか？
ask-open-button = 別の画像を開く
ask-line = 書き込んだ内容は失われます。
ask-keep = 編集を続ける
picker-save = 画像を保存
picker-open = 画像を開く
filter-png = PNG画像

## Preferences.

prefs-appearance-about = 色、スタイル、文字サイズ
prefs-keyboard-about = キーとその操作
about-line = スクリーンショットを切り抜いて書き込み、コピーまたは保存
