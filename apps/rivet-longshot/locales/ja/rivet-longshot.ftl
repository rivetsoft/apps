# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-longshot --help, and what it prints. Keep the command, its options and PICTURE, FOLDER as they are; the descriptions are lined up after them by the program.

help-title = Rivet Long Shot: フォルダー内の画像を見る
help-usage = 使い方:
help-open-empty = 画像なしで開く: 画像を開くか、ドロップします
help-open-picture = 画像を開き、同じフォルダーの残りを順に見る
help-open-folder = フォルダー内の最初の画像を開く
help-sort =
    この順序でフォルダーを見る（Rivet Filesは
    フォルダーを表示している順序を渡します）
help-slideshow = この画像からスライドショーを開始
help-desktop-entry = Rivet Long Shotをアプリランチャーに追加（このユーザー用）
help-help = このヘルプ
help-version = バージョン
help-keys =
    キー: LeftとRightで移動、+と-でズーム、0で全体表示、1で100%表示、RとShift+Rで回転、HとVで
    反転、F5でスライドショー、F11で全画面、Iで詳細、Deleteで画像を
    ゴミ箱へ移動します。
cli-added = { $path }を追加しました

## Errors on the command line, after "rivet-longshot: ". Clauses in lower case.

error-no-program = このプログラムが見つかりません: { $error }
error-write = { $path }を書き込めません: { $error }
error-sort = --sortにはname、size、type、modifiedのいずれかを指定します
error-unknown-option = 不明なオプション{ $option }（--helpを参照）
error-window = ウィンドウを開けません: { $error }
error-settings = 設定を保存できません: { $error }
error-samples = サンプル画像を作成できません: { $error }

## The window title.

window-title = { $name } – Rivet Long Shot

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = ファイル
menu-edit = 編集
menu-view = 表示
menu-help = ヘルプ
menu-button = メニュー
menu-open-with = このアプリで開く
menu-copy = コピー
menu-slideshow-speed = スライドショーの速度
menu-every-seconds = { $seconds ->
    [1] 1秒ごと
   *[other] { $seconds }秒ごと
}

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = 開く…
action-open_folder = フォルダーを開く…
action-save = 回転した画像を保存
action-save_as = コピーを保存…
action-set_wallpaper = 壁紙に設定
action-turn_left = 左に回転
action-turn_right = 右に回転
action-flip_across = 左右に反転
action-flip_down = 上下に反転
action-previous = 前へ
action-next = 次へ
action-first = 最初の画像
action-last = 最後の画像
action-fit = ウィンドウに合わせる
action-actual_size = 実際のサイズ
action-details = 詳細
action-strip = 画像の一覧
action-slideshow = スライドショー
action-about = Rivet Long Shotについて

## Keyboard page: keys that can't be changed.

key-copy-the-picture = 画像をコピー
key-pause-the-slideshow = スライドショーを一時停止
key-leave-the-slideshow-or-full-screen = スライドショーまたは全画面を終了

## The toolbar: tooltips on its buttons.

tip-open = 画像を開く
tip-previous = 前へ
tip-next = 次へ
tip-details = 詳細
tip-slideshow = スライドショー
tip-turn-right = 右に回転
tip-turn-left = 左に回転
tip-zoom-in = 拡大
tip-zoom-out = 縮小
tip-flip = 左右に反転
tip-flip-key = 左右に反転（{ $across }）
tip-flip-keys = 左右に反転（{ $across }）、{ $down }で上下に反転
tip-zoom = ウィンドウに合わせるか100%で表示
tip-zoom-keys = ウィンドウに合わせる（{ $fit }）か100%で表示（{ $actual }）
tip-zoom-fit-key = ウィンドウに合わせる（{ $fit }）か100%で表示
tip-zoom-actual-key = ウィンドウに合わせるか100%で表示（{ $actual }）

## The toolbar: the picture's place in its folder and the zoom level.

count = { $place }/{ $total }
zoom-fit = 全体
zoom-percent = { $percent }%
zoom-name = ズーム、{ $level }

## Messages that show for a few seconds at the bottom. $name is a picture's file name; $error is the system's reason.

said-saved-turned = 回転した画像を保存しました。
said-trashed = 「{ $name }」をゴミ箱に移動しました。
said-copy-saved = コピーを「{ $name }」として保存しました。
said-copied = 「{ $name }」をコピーしました。
said-wallpaper = 「{ $name }」を壁紙にしました。
error-copy-save = コピーを「{ $name }」として保存できませんでした: { $error }。
error-trash = 「{ $name }」をゴミ箱に移動できませんでした（{ $error }）。
error-restore-taken = 「{ $name }」はまだゴミ箱にあります。別のファイルが同じ名前になっています。
error-restore = 「{ $name }」を元に戻せませんでした（{ $error }）。
error-wallpaper = 壁紙を変更するためにRivet Shellに接続できませんでした。
error-read = 画像を読み込めませんでした（{ $error }）。
error-read-plain = 画像を読み込めませんでした。
error-copy = 画像をコピーできませんでした。

## Saving a turned picture: why it didn't work.

error-read-again = 画像を再度読み込めませんでした（{ $error }）。
error-jpeg-layout = このJPEGの詳細情報は安全に変更できない形で配置されているため、そのままにしました。
error-write-turned = 回転した画像を書き込めませんでした（{ $error }）。
error-cant-turn-kind = この種類の画像は回転して保存できません。
error-permission = この画像を変更する権限がありません。
error-save-turned = 回転した画像を保存できませんでした（{ $error }）。

## The file picker.

picker-open-folder = フォルダーを開く
picker-open-picture = 画像を開く
picker-pictures = 画像
picker-save-copy = コピーを保存
picker-kind-pictures = { $kind }画像

## The picture.

picture-cant-show = 「{ $name }」を表示できません
picture-paused = スライドショー一時停止中
empty-title = 画像が開かれていません
empty-line = 画像を開くかここにドロップすると、そのフォルダーを見られます。
empty-open = 開く…
drop-to-open = ドロップして開く
arrow-previous = 前の画像
arrow-next = 次の画像
arrow-previous-tip = 前へ（Left）
arrow-next-tip = 次へ（Right）
strip-name = このフォルダーの画像

## A bar over the picture while it's turned or flipped.

turn-view-only = 表示用にのみ回転しました。この種類の画像は回転して保存できません。
turn-ask = 表示用に回転しました。この向きで保存しますか？
turn-save = 保存
turn-back = 元に戻す

## "Save the turned picture?", asked before moving on from a turned picture.

ask-title = 回転した画像を保存しますか？
ask-save = 回転して保存
ask-leave = そのままにする
ask-note-only = 上下の向きを示す情報だけが変わるので、画素は失われません。
ask-rewrite = 同じ画素のまま{ $kind }として書き直されます。
ask-rewrite-camera = 同じ画素のまま{ $kind }として書き直されます。カメラの詳細情報は保持されません。

## The details beside the picture. Row names are narrow; keep them short.

details-kind-size = { $kind } · { $size }
details-picture = 画像
details-camera = カメラ
details-size = サイズ
details-pixels = { $width } × { $height }ピクセル
details-kind = 種類
details-color = 色
details-frames = フレーム
details-frames-value = { $frames }、{ $seconds }秒
details-file-size = ファイルサイズ
details-changed = 更新日時
details-changed-value = { $date } { $time }
details-folder = フォルダー

## Preferences: the line under each page's title, and the About page.

prefs-appearance-about = 色、スタイル、文字サイズ
prefs-keyboard-about = キーとその操作
about-line = フォルダー内の画像を見る

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = 標準入出力で AI アシスタントにツールを提供する
prefs-tools-about = AI アシスタントが使えるものと、確認するタイミング
tool-list_pictures = フォルダーの画像を一覧
tool-list_pictures-about = フォルダー内の画像を Rivet Long Shot が表示する順に、サイズと更新日時とともに表示します。
tool-read_details = 画像の詳細を読む
tool-read_details-about = 画像のピクセルサイズ、形式、色、フレーム数と、カメラが記録した日付、カメラ、レンズ、露出、場所を表示します。
tool-turn_picture = 画像を回転または反転
tool-turn_picture-about = 画像を 90 度または 180 度回転、あるいは反転し、変更をファイルに保存します。
tool-open_picture = 画像を開く
tool-open_picture-about = 画像を Rivet Long Shot のウィンドウに表示します。同じフォルダーのほかの画像にも移動できます。
