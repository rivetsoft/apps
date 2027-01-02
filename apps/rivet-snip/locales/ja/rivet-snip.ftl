# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-snip --help, and what it prints. Keep the commands, their options, FILE and SECONDS as they are; the descriptions are lined up after them by the program.

help-title = Rivet Snip: スクリーンショットを切り抜いて書き込み、画面を録画する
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

## Screen recording.

help-record = 録画する対象を選ぶ
help-record-now = 画面の録画を開始
help-record-options = 音声付き、または WebM
help-record-stop = 録画を停止して保存
help-video = 録画を開く、コピー、トリミング
action-record_screen = 画面を録画…
record-what = 録画
record-sound = 音声
record-screen = 画面
record-window = ウィンドウ
record-region = 範囲
record-microphone = マイク
record-computer-sound = コンピューターの音
record-format = 形式
record-start = 録画
record-cancel = キャンセル
record-stop = 録画を停止
record-close = 閉じる
record-open = 開く
record-copy-path = パスをコピー
record-trim = トリミング…
record-save-trimmed = 切り出して保存
record-trim-start = 開始
record-trim-end = 終了
record-trim-needs = トリミングには ffmpeg が必要です。
record-trim-failed = 録画をトリミングできませんでした: { $error }
record-saved = 録画を保存しました
record-failed = 画面を録画できませんでした
record-copied-path = パスをコピーしました
record-drag = 録画する部分をドラッグします。Esc でキャンセル。
record-tray-time = 録画中 { $time }
record-file = 画面録画 { $date }
record-file-trimmed = { $name } トリミング済み
record-none-running = 録画中のものはありません
record-already = すでに録画中です
record-cant-listen = 停止の指示を待ち受けられませんでした: { $error }
record-cant-write = { $path } に書き込めませんでした: { $error }
record-didnt-start = 録画を開始できませんでした: { $error }
record-nothing = 何も録画されませんでした。{ $error }
record-no-frame = 共有画面の画像を取得できませんでした
record-sound-failed = 音声を追加できませんでした（{ $error }）。ファイルは { $path } にあります。
record-no-sound = 音声が届かなかったため、録画は無音です
record-missing-screen = PipeWire プラグイン付きの GStreamer か、wf-recorder をインストールしてください。
record-missing-encoder = GStreamer 用の映像エンコーダー（gst-plugins-good と gst-plugins-ugly）をインストールしてください。
record-missing-portal = このデスクトップでは画面共有を利用できません。xdg-desktop-portal とお使いのデスクトップ用バックエンドをインストールしてください。
record-missing-window = ウィンドウの録画には、PipeWire プラグイン付きの GStreamer か gpu-screen-recorder が必要です。
record-missing-region = 範囲の録画には wf-recorder と slurp が必要です。
record-missing-sound = 音声の録音には ffmpeg が必要です。
record-missing-pipewire = 音声の録音には PipeWire の pw-record が必要です。

## AI tools

help-mcp = 標準入出力で AI アシスタントにツールを提供する
prefs-tools-about = AI アシスタントが使えるものと、確認するタイミング
tool-list_captures = スクリーンショットと録画を一覧表示
tool-list_captures-about = このコンピューターに保存されたスクリーンショットと画面録画。新しい順です。
tool-take_screenshot = スクリーンショットを撮る
tool-take_screenshot-about = 画面全体の画像を、ほかのスクリーンショットと一緒に保存します。
tool-open_picture = Rivet Snip で画像を開く
tool-open_picture-about = Rivet Snip のウィンドウで画像を開き、切り抜きや書き込みができるようにします。
tool-start_recording = 画面を録画
tool-start_recording-about = 画面、またはユーザーが選んだウィンドウや範囲を録画します。必要なら音声も録音します。
tool-stop_recording = 画面の録画を停止
tool-stop_recording-about = Rivet Snip の録画を終了し、「ビデオ」に保存します。
