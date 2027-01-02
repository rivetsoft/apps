# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-vice --help, and what it prints. Keep the command, its options and ARCHIVE, FILE, FOLDER as they are; the descriptions are lined up after them by the program.

help-title = Rivet Vice: アーカイブを開き、展開し、新しく作る
help-usage = 使い方:
help-desktop-entry = Rivet Viceをアプリランチャーに追加（このユーザー用）
help-help = このヘルプ
help-version = バージョン
cli-added = { $path }を追加しました
help-open-empty = アーカイブなしで開く: 開くか、ファイルをドロップします
help-open-archive = アーカイブを開いて中身を表示
help-open-files = 圧縮する準備をして開く
help-extract-here = 各アーカイブをその横に展開（ウィンドウなし）
help-extract-to = 各アーカイブをFOLDERに展開（ウィンドウなし）
help-no-limit = どちらでも、展開後の大きさにかかわらず展開
help-compress =
    ファイルを1つのアーカイブにまとめて最初のファイルの横に作成し、
    ウィンドウなしで、その場所を表示
help-names =
    最上位に1つだけ入っているアーカイブはそのまま展開され、複数入っているものは
    アーカイブ名のフォルダーに展開されます。既存のものは上書きされません。
    使われている名前には番号が付きます。

## Errors on the command line, after "rivet-vice: ". Clauses in lower case. $error is the system's reason.

error-no-program = このプログラムが見つかりません: { $error }
error-write = { $path }を書き込めません: { $error }
error-unknown-option = 不明なオプション{ $option }（--helpを参照）
error-window = ウィンドウを開けません: { $error }
error-settings = 設定を保存できません: { $error }
error-nothing-named = 何も指定されていません（--helpを参照）
error-no-tool = { $kind }アーカイブを作るツールがインストールされていません
error-no-file = { $path }: そのようなファイルはありません
error-extract-to = --extract-toにはフォルダーを指定します
error-past-limit = { $path }: 展開すると{ $size }または{ $files }ファイルを超えるため、展開しませんでした。それでも展開するには--no-limitを付けてください。
error-format = --formatにはzip、tar.gz、tar.xz、tar.zstまたは7zを指定します

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = ファイル
menu-edit = 編集
menu-view = 表示
menu-help = ヘルプ
menu-button = メニュー
menu-go = 移動
menu-sort = 並べ替え
sort-name = 名前順
sort-size = サイズ順
sort-type = 種類順
sort-changed = 変更日順
sort-reversed = 逆順
menu-open = 開く
menu-extract = 展開…
menu-extract-many = { $count }項目を展開…

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = アーカイブを開く…
action-compress_files = ファイルを圧縮…
action-compress_folder = フォルダーを圧縮…
action-add_files = ファイルを追加…
action-extract_all = すべて展開…
action-extract_selected = 選択項目を展開…
action-show_in_files = Filesで表示
action-clear_selection = 選択を解除
action-menu_bar = メニューバーを表示
action-up = 上のフォルダーへ
action-about = Rivet Viceについて
group-help = ヘルプ

## Keyboard page: keys that can't be changed. Keep "click" in the keys as your language says it.

key-close-find = 検索を閉じる
key-add-to-the-selection = 選択に追加
key-select-a-run = 範囲を選択
key-open-a-folder = フォルダーを開く
keys-ctrl-click = Ctrl+クリック
keys-shift-click = Shift+クリック

## The toolbar.

toolbar-name = ツールバー
tip-up = 上のフォルダーへ
tip-open = アーカイブを開く
toolbar-new = 新規
tip-new = 新しいアーカイブ
tip-add-closed = 追加するにはアーカイブを開いてください
tip-add = { $place }にファイルを追加（またはここにドロップ）
tip-add-cant = Viceはまだ{ $kind }アーカイブに追加できません。zip、7z、tarのみ対応しています
toolbar-extract = 展開
tip-extract = すべて展開
toolbar-some = 一部
tip-some-none = 選択した項目だけを展開するには、項目を選択してください
tip-some = 選択した{ $count }項目を展開
tip-find = このアーカイブ内を検索
find-hint = このアーカイブ内を検索
no-archive = アーカイブが開かれていません

## The list of what is in the archive.

reading = アーカイブを読み込んでいます…
column-name = 名前
column-size = サイズ
column-type = 種類
column-folder = フォルダー
column-changed = 変更日
list-no-match = このアーカイブには「{ $find }」に一致するものがありません
list-type-to-find = 入力すると、このアーカイブ全体から名前を検索します
list-empty-folder = このフォルダーは空です
list-name = アーカイブの内容
row-folder = フォルダー、{ $files }個のファイル
row-file = { $size }、{ $date }
files = { $count }個のファイル

## With nothing open.

welcome-title = アーカイブを開くか、ここにドロップしてください
welcome-line = ほかのファイルやフォルダーをドロップすると、新しいアーカイブを作れます。
welcome-open = アーカイブを開く…

## Dropping files on the window.

drop-add = ドロップして{ $place }に追加
drop-add-line = { $archive }の中身は上書きされません。
drop-open = ドロップしてアーカイブを開くか作成
drop-cant-add = Viceは{ $archive }に追加できないため、ほかのファイルは新しいアーカイブになります。
drop-open-line = アーカイブは開かれ、ほかのファイルは新しいアーカイブになります。

## The status bar along the bottom.

status-selected = { $files }個のファイルを選択、{ $size }
status-found = { $count }項目が見つかりました
status-total = { $files }個のファイル、展開後{ $size }
status-stop = 停止
show-in-files = Filesで表示

## Work under way, and what happened. $name is an archive's file name; $place a folder; $error the archive tool's own words.

work-extracting-from = { $name }から展開しています…
work-extracting = { $name }を展開しています…
work-adding = { $name }に追加しています…
work-making = { $name }を作成しています…
said-extracted-some = { $count }項目を{ $place }に展開しました。
said-extracted = { $place }に展開しました。
said-added = { $count }項目を{ $place }に追加しました。
said-made = { $place }を作成しました。
said-stopped = 停止しました。
error-extract = 展開できませんでした。
error-add = アーカイブに追加できませんでした。
error-make = アーカイブを作成できませんでした。
error-open = { $name }を開けませんでした。

## The file picker's titles.

picker-archive = アーカイブを開く
picker-extract = 展開先
picker-folder = 圧縮するフォルダー
picker-files = 圧縮するファイル
picker-add = アーカイブに追加

## New Archive: the window that names a new archive and picks its kind.

making-title = 新しいアーカイブ
making-button = アーカイブを作成
making-line-one = { $name }を圧縮
making-name = アーカイブ名
items = { $count }項目

## Preferences.

prefs-appearance-about = 色、スタイル、文字サイズ
prefs-keyboard-about = キーとその操作
prefs-general-about = Rivet Viceの動作
prefs-window = ウィンドウ
prefs-menubar = メニューバーを表示
about-line = アーカイブを開き、展開し、新しく作る。

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = 標準入出力で AI アシスタントにツールを提供する
prefs-tools-about = AI アシスタントが使えるものと、確認するタイミング
tool-list_archive = アーカイブの中身を一覧
tool-list_archive-about = アーカイブ内のファイルとフォルダーを、展開後のサイズとともに、展開せずに表示します。
tool-extract = アーカイブを展開
tool-extract-about = アーカイブの全部または一部をフォルダーに取り出します。
tool-compress = アーカイブを作成
tool-compress-about = ファイルやフォルダーから新しいアーカイブを作り、最初のものと同じ場所に保存します。
