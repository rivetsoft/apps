# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-color --help, and what it prints. Keep the commands, their options and COLOR as they are; the descriptions are lined up after them by the program.

help-title = Rivet Color: 画面から色を取り、パレットに保存
help-usage = 使い方:
help-desktop-entry = Rivet Colorをアプリランチャーに追加（このユーザー用）
help-help = このヘルプ
help-version = バージョン
cli-added = { $path }を追加しました
help-open = 最後に取った色でウィンドウを開く
help-open-color = 指定した色でウィンドウを開く（#d53f8c、rgb(213, 63, 140)…）
help-pick =
    ウィンドウなしで画面から色を取る: コピーして
    履歴に残し、表示します
help-convert = 色を別の形式で表示
help-shell-plugin = Rivet ShellのColorプラグイン（シェルが起動します）
help-notes =
    --formatで指定しない限り、コピーはウィンドウで選んだ形式（コピー形式）で書き出されます。
    色の取得には、niriではniri自身のピッカー、インストールされていればhyprpicker、
    画面の読み取りを許すほかのコンポジターではgrimとslurp、GNOMEとKDEでは
    デスクトップのピッカーを使います。

## Errors on the command line, after "rivet-color: ". Clauses in lower case. $error is the system's reason.

error-no-program = このプログラムが見つかりません: { $error }
error-write = { $path }を書き込めません: { $error }
error-unknown-option = 不明なオプション{ $option }（--helpを参照）
error-window = ウィンドウを開けません: { $error }
error-settings = 設定を保存できません: { $error }
error-format = --formatにはhex、rgb、hslまたはoklchを指定します
error-not-color = { $text }は色ではありません（#d53f8c、rgb(213, 63, 140)またはhsl(329, 64%, 54%)をお試しください）
error-unknown-option-or-color = 不明なオプションまたは色{ $option }（--helpを参照）
error-copy = コピーできません（wl-clipboardをインストールしてください）

## Notices after picking with no window (rivet-color pick, often on a key), and in the panel. $code is the color in the format chosen, such as "#d53f8c".

notice-copied = { $code }をコピーしました
notice-picked = { $code }を取得しました
notice-install-clipboard = コピーもするにはwl-clipboardをインストールしてください。
notice-cant-pick = 色を取得できませんでした

## Why a color couldn't be picked. Sentences; keep the program names.

pick-cant-run = { $program }を実行できませんでした: { $error }。
pick-cant-read = そこの画面を読み取れませんでした。
pick-needs-tools = このデスクトップで色を取るには、hyprpicker、またはgrimとslurpが必要です。画面から色を取るにはどちらかをインストールしてください。
pick-unsupported = このデスクトップでは画面から色を取れません。

## The menus. Menu items are Title Case in English; use your language's convention.

menu-edit = 編集
menu-view = 表示
menu-help = ヘルプ
menu-button = メニュー
menu-color = 色
menu-add-to-palette = パレットに追加
menu-remove-from-history = 履歴から削除
menu-remove-from-palette = パレットから削除

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-pick = 画面から取得
action-copy = コピー
action-new_palette = 新しいパレット
action-rename_palette = パレット名を変更…
action-delete_palette = パレットを削除…
action-clear_history = 履歴を消去…
action-about = Rivet Colorについて
group-color = 色
group-help = ヘルプ

## Keyboard page: keys that can't be changed.

key-show-a-color-code-pasted-in = 貼り付けたカラーコードを表示
key-move-a-slider = スライダーを動かす
key-stop-picking = 取得をやめる
keys-arrow-keys = 矢印キー

## The toolbar.

toolbar-picking = 取得中…
tip-pick = 画面のどこかをクリックして色を取得
field-code = カラーコード
copy = コピー
copy-as = コピー形式

## The left side: the color being looked at.

current-color = 現在の色 { $code }
copy-format = { $format } { $code }をコピー
heading-contrast = コントラスト
contrast-on-white = 白の上
contrast-on-black = 黒の上
grade-aa-large = AA 大きい文字
grade-too-faint = 文字には薄すぎます
contrast-row = コントラスト { $name }: { $ratio }  { $grade }
heading-adjust = 調整
slider-hue = 色相
slider-saturation = 彩度
slider-lightness = 明度
slider-degrees = { $n }度
slider-percent = { $n }パーセント

## The right side: what goes with the color, the palettes and the history.

heading-shades = 濃淡
heading-harmonies = 配色
heading-palettes = パレット
heading-history = 履歴
harmony-complementary = 補色
harmony-analogous = 類似色
harmony-triadic = トライアド
harmony-split = スプリットコンプリメンタリー
harmony-square = テトラード
history-clear = 履歴を消去
history-empty = 取得またはコピーした色がここに表示されます。
palette-desktop = デスクトップの色
palette-none = パレットなし
palette-choice = パレット
palette-empty = このパレットは空です。「色を追加」で左の色を追加します。
palettes-none-yet = まだパレットがありません。「新しいパレット」でこの色から始めます。
palette-new = 新しいパレット
tip-palette-new = この色でパレットを始める
palette-delete = 削除
palette-rename = 名前を変更
palette-add = 色を追加
tip-palette-add = この色をパレットに追加
palette-default = パレット
palette-numbered = パレット{ $n }

## Questions.

clear-title = 履歴の{ $count }色を消去しますか？
delete-title = パレット「{ $name }」を削除しますか？
delete-button = パレットを削除
delete-line = ファイルも削除されます。
rename-title = パレット名を変更
rename-hint = パレット名

## The status bar. $code is a color, such as "#d53f8c"; $palette a palette's name; $error the system's reason.

said-picking = 画面のどこかで色をクリックしてください。Escapeでやめます。
said-already = { $code }はすでに{ $palette }にあります
said-added = { $code }を{ $palette }に追加しました
said-cant-save = { $palette }を保存できませんでした: { $error }
said-cant-save-new = パレットを保存できませんでした: { $error }
said-cant-rename = パレット名を変更できませんでした: { $error }
status-kept = 履歴に{ $colors }色 · パレット{ $palettes }個

## Preferences.

prefs-appearance-about = 色、スタイル、文字サイズ
prefs-keyboard-about = キーとその操作
about-line = 画面から色を取り、パレットに保存

## Rivet Shell's Color plugin: the panel item, its menu and @color in the launcher.

shell-pick = 色を取得
shell-open = Rivet Colorを開く
shell-recent = 最近
shell-recent-empty = 取得した色がここに表示されます
shell-copy-as = { $format }としてコピー
shell-tooltip = 最後に取得: { $code }。中クリックで取得します。
shell-tooltip-none = 画面から色を取得
shell-cant-copy = { $code }をコピーできませんでした
shell-install-clipboard = パネルからコピーするにはwl-clipboardをインストールしてください。
shell-not-color = それは色ではありません
shell-not-color-line = #d53f8c、rgb(213, 63, 140)、hsl(329, 64%, 54%)のように入力してください。

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = 標準入出力で AI アシスタントにツールを提供する
prefs-tools-about = AI アシスタントが使えるものと、確認するタイミング
tool-convert = 色を変換
tool-convert-about = 色を16進数、RGB、HSL、OKLCHで書き出します。
tool-check_contrast = コントラストを確認
tool-check_contrast-about = ある色の文字が別の色の上でどれだけ見やすいかを 1 から 21 で測り、通常の文字と大きな文字で WCAG AA と AAA を満たすか調べます。
tool-list_shades = 色の濃淡を一覧
tool-list_shades-about = 色の明るい段階と暗い段階を、等間隔で明るい順に表示します。
tool-list_harmony = 合う色を一覧表示
tool-list_harmony-about = ある色に合う色を、補色、類似色、三色、分裂補色、四色の配色で表示します。最初は元の色です。
tool-list_history = 選んだ色を一覧
tool-list_history-about = 最近選んだ色やコピーした色を、新しい順に表示します。
tool-list_palettes = パレットを一覧
tool-list_palettes-about = 保存したパレットを、色と色の名前とともに表示します。
tool-add_to_palette = パレットに色を追加
tool-add_to_palette-about = 色をパレットに保存します。名前を付けることもできます。
tool-pick_color = 画面のカラーピッカーを起動
tool-pick_color-about = カラーピッカーを起動し、ユーザーが画面から色を選べるようにします。
