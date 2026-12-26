# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-notes --help, and what it prints. Keep the command, its options
## (--note, --vault) and FOLDER, PATH, NOTE.md, ID, TITLE as they are.

help-title = Rivet Notes: 普通のフォルダーに置くMarkdownノート。リンク、タグ、ToDo付き
help-usage = 使い方:
help-open = ウィンドウを開きます（FOLDERを保管庫として、または前回の保管庫で）
help-note = …そのノートで（PATHは保管庫の最上位から）
help-file =
    ノートを保管庫の中で開きます。箇条（または#見出し）の位置で開きます。
    file://アドレスも使えます
help-new = ノートを作成して開きます
help-tags = 保管庫のタグを、各タグが付いたノートの数とともに一覧表示します
help-vaults = ほかのRivetアプリ向けに、保管庫とToDoタグを出力します
help-shell-plugin = Rivet ShellのNotesプラグインとして実行します（シェルが起動します）
help-mcp =
    保管庫をツールとしてAIアシスタントに提供します。ウィンドウなしで、
    標準入出力（MCP）を使います
help-desktop-entry = Rivet Notesをアプリランチャーに追加します（このユーザーのみ）
help-help = このヘルプ
help-version = バージョン
help-vault =
    保管庫は任意のフォルダーです。その中の.mdファイルがノートで、サブフォルダーがノートのフォルダーになります。
    ドットで始まるフォルダーとファイル（.git、.obsidian）は除外されます。
cli-new-which-vault = rivet-notes: どの保管庫ですか？（rivet-notes new --vault FOLDER TITLE）
cli-tags-which-vault = rivet-notes: どの保管庫ですか？（rivet-notes tags FOLDER）
cli-new-failed = rivet-notes: ノートを作成できませんでした: { $error }
cli-added = { $path }を追加しました
cli-window-failed = rivet-notes: ウィンドウを開けませんでした: { $error }
error-no-program = このプログラムが見つかりませんでした: { $error }
error-write = { $path }に書き込めませんでした: { $error }
desktop-dev-launcher = ランチャーのエントリー
untitled = 無題
duplicate-name = { $name }のコピー

## Dates. $us is 1 in American English, which puts the month first. $month and $weekday are
## rivet-i18n's names for them (short or in full, as each note says).

date-day-month = { $month }{ $day }日
date-day-month-year = { $year }年{ $month }{ $day }日
date-weekday-day-month = { $month }{ $day }日{ $weekday }
date-full = { $year }年{ $month }{ $day }日{ $weekday }
date-month-year = { $year }年{ $month }
date-time = { $date } { $time }

## The window: menus. Menu items are Title Case in English.

menu-file = ファイル
menu-edit = 編集
menu-format = 書式
menu-view = 表示
menu-help = ヘルプ
menu-todos = ToDo
menu-switch-vault = 保管庫を切り替え
menu-open-vault = フォルダーを保管庫として開く…
menu-show-vault-folder = 保管庫のフォルダーを表示
menu-no-vaults = 保管庫はまだありません
menu-by-folder = フォルダー別
menu-by-tag = タグ別
menu-tags-below = フォルダーの下にタグ
menu-drag-hint = サイドバーでパネルのタイトルをドラッグしても変更できます
menu-properties = プロパティ
menu-live-mode = ライブモード
menu-breadcrumbs = パンくずリスト
menu-center-notes = ノートを既定で中央に表示
menu-status-bar = ステータスバー
menu-zoom-out = ズームアウト
menu-about = Rivet Notesについて

## The window: messages in the status bar and over the note.

vault-open-title = フォルダーを保管庫として開く
no-vault = 保管庫なし
msg-no-folder = フォルダー{ $path }はありません
msg-open-failed = { $path }を開けませんでした
msg-save-failed = 保存できませんでした: { $error }
msg-close-again = 保存せずに終了するには、もう一度閉じてください。
msg-merged = ほかの場所でこのノートに加えられた変更を統合しました。
msg-copied = このノートはほかの場所でも変更されたため、あなたのバージョンは「{ $name }」にあります。
msg-daily-made = 今日のノート（{ $date }）を作成しました。
msg-daily-folder-failed = デイリーノートのフォルダーを作成できませんでした。作成先に書き込めるか確認してください。（{ $error }）
msg-daily-failed = 今日のノートを作成できませんでした。デイリーノートのフォルダーに書き込めるか確認してください。（{ $error }）
msg-new-failed = ノートを作成できませんでした: { $error }
msg-exists = 「{ $name }」はすでに存在します。
msg-rename-failed = 名前を変更できませんでした: { $error }
msg-taken = { $folder }にはすでに「{ $name }」があります。
msg-taken-top = 保管庫の最上位にはすでに「{ $name }」があります。
msg-moved = 「{ $name }」を「{ $folder }」に移動しました。
msg-moved-top = 「{ $name }」を保管庫の最上位に移動しました。
msg-move-failed = 移動できませんでした: { $error }
msg-duplicate-failed = 複製できませんでした: { $error }
msg-trashed = 「{ $name }」をゴミ箱に移動しました。
msg-trash-failed = ゴミ箱に移動できませんでした（gioが必要です）。

## Rivet memories: a vault of what each Rivet (an AI helper in the Riveting app) remembers.
## Rivet memories is its name and stays as it is; Riveting and Burrow Bubble are app names.

memories-ask-title = Rivet memoriesを保管庫として追加しますか？
memories-ask-line = 各Rivetと各ルームのメモリーが、それぞれノートとして入っています。
memories-ask-add = 保管庫を追加
memories-ask-no = 追加しない
memories-now-server = RivetsがBurrow Bubbleで動作するようになったため、Rivet memoriesはそこにあるメモリーを表示します。
memories-now-here = Rivetsが再びこのコンピューターで動作するようになったため、Rivet memoriesはここにあるメモリーを表示します。
memories-stopped = RivetsがBurrow Bubbleで動作しなくなったため、Rivet memoriesの同期を停止しました。ノートはこのコンピューターに残ります。
memories-added = { $name }を保管庫に追加しました。「ファイル」→「保管庫を切り替え」から切り替えられます。
msg-location-copied = 場所をコピーしました
msg-open-folder-failed = フォルダーを開けませんでした: { $error }
msg-folder-failed = フォルダーを作成できませんでした: { $error }
msg-bullet-gone = その箇条はもうこのノートにありません。
msg-block-moved = そのブロックは { $note } に移動しました。
msg-no-block = ここにはリンクできるブロックがありません。
msg-block-id-failed = そのノートにブロックIDを追加できませんでした。書き込めるか確認してください。
msg-hide = メッセージを非表示
msg-hide-tip = クリックして非表示
tip-keys = { $words }（{ $keys }）
top-of-vault = 保管庫の最上位

## The toolbar and the status bar.

toolbar-menu = メニュー
toolbar-sidebar = サイドバー
toolbar-new-or-daily = 新しいノートまたはデイリーノート
toolbar-new-or-daily-keys = 新しいノート（{ $new }）またはデイリーノート（{ $daily }）
toolbar-new-note = 新しいノート
toolbar-daily-note = デイリーノート
toolbar-new-note-tip = 新しいノート
toolbar-peek = Peek: このノートの詳細と表示
toolbar-graph = グラフ
toolbar-todos = ToDo: 保管庫のすべてのスーパーToDo
toolbar-search = ノートまたは#タグを検索
status-vault-tip =
    { $path }
    「ファイル」→「保管庫を切り替え」から保管庫を切り替えられます
status-words = { $count }語

## The window when nothing is open.

empty-title = ノートはまだありません
empty-line = ノートを作成するか、このフォルダーにMarkdownファイルを追加してください。
empty-new = 新しいノート
empty-pick-left = 左からノートを選んでください
empty-pick-quick = Ctrl+Pでノートを選んでください
empty-or-new = またはCtrl+Nで新しいノートを作成します
welcome-line = 保管庫はMarkdownノートのフォルダーです。開いて始めましょう。
welcome-recent = 最近の保管庫

## The sidebar: folders and tags, each a panel. Menu items are Title Case.

side-open = 開く
side-new-note = 新しいノート…
side-new-folder = 新しいフォルダーを作成…
side-rename = 名前を変更…
side-duplicate = 複製
side-trash = ゴミ箱に移動…
side-share = 共有…
side-copy-location = 場所をコピー
side-show-in-folder = フォルダーに表示
side-open-in-files = ファイルマネージャーで開く
side-collapse = 折りたたむ
side-expand = 展開
side-collapse-all = すべて折りたたむ
side-expand-all = すべて展開
side-only-tag = #{ $tag }のみ表示
side-untagged = タグなし
side-no-tags = タグはまだありません。ノートのプロパティで追加するか、本文に#タグと書いてください。
side-found = { $count }件
side-splitter = パネル間でスペースを分ける
side-splitter-tip = ドラッグしてスペースを分ける
side-drop-tab = { $panel }（タブとして）
side-drop-above = { $panel }（上）
side-drop-below = { $panel }（下）
side-drop-top = 保管庫の最上位に移動
side-fold-panel = このパネルを折りたたむ
side-panel-bar = パネルのタイトルバー
side-move-panel = { $panel }を移動
side-tabs = タブ
side-stacked = 縦に並べる
side-panel-options = パネルのオプション
side-panel-options-tip = パネルのオプション
side-edited = 編集日時: { $date }
panel-folders = フォルダー
panel-tags = タグ

## The note: its header, title and text.

note-reading-view = 閲覧ビュー
note-read = 閲覧
note-mode-live = ライブ
note-mode-live-tip = ライブモード: 編集中の行以外を表示形式で表示します。クリックでソースモード
note-mode-source-tip = ソースモード: Markdownを書いたとおりに表示します。クリックでライブモード
note-title = ノートのタイトル
note-title-tip = クリックしてノートの名前を変更
note-placeholder = Markdownで書きます…
note-text = ノート
crumb-whole-note = ノート全体にズームアウト
crumb-bullet = この箇条にズームアウト
crumb-zoom-out = ズームアウト
crumb-zoom-out-tip = ズームアウト（Esc）
grip-line = この行を移動
grip-lines = これらの行を移動
grip-line-tip = ドラッグしてこの行を移動
grip-lines-tip = ドラッグしてこれらの行を移動
memories-not-read = Rivetsはこのノートを読みません。各Rivetが読むのは、自分のメモリー、自分のルームのメモリー、共有メモリーです。
memories-too-long = このメモリーは{ $kb } KBを超えているため、いくつかの行が削除されるまで、Rivetは書き足しません。

## The note's right-click menus. Menu items are Title Case.

text-undo = 元に戻す
text-redo = やり直す
text-cut = 切り取り
text-copy = コピー
text-paste = 貼り付け
text-delete = 削除
text-select-all = すべて選択
text-copy-heading-link = 見出しのリンクをコピー
text-copy-block-link = ブロックのリンクをコピー
bullet-zoom-in = ズームイン
bullet-fold = 折りたたむ
bullet-unfold = 展開
bullet-copy-link = 箇条のリンクをコピー
bullet-copy-file-link = ファイルリンクをコピー
bullet-move-up = 上へ移動
bullet-move-down = 下へ移動
bullet-indent = インデント
bullet-outdent = インデント解除
bullet-signifier = 記号
bullet-migrate = 今日に移行
bullet-delete = 削除
signifier-todo = ToDo
signifier-done = 完了
signifier-event = イベント
signifier-note = メモ
signifier-migrated = 移行済み
signifier-scheduled = 予定済み
signifier-cancelled = キャンセル済み

## The format bar over selected text: tooltips and the words shown when an icon is missing.

fmt-code = コード
fmt-list = リスト
fmt-bulleted-list = 箇条書きリスト
fmt-numbered-list = 番号付きリスト

## Lists under the cursor (slash commands, links): the keys line at their foot, such as
## "Up/Down choose · Enter add · Esc close". Each word follows its key.

legend-choose = 選択
legend-add = 追加
legend-link = リンク
legend-close = 閉じる
legend-open = 開く
legend-create = 作成
legend-insert = 挿入
legend-run = 実行
legend-enter-or-tab = EnterまたはTab

## Questions.

prompt-new-note = 新しいノート
prompt-new-folder = 新しいフォルダー
prompt-create = 作成
prompt-title = タイトル
prompt-folder-name = フォルダー名
prompt-in = 「{ $folder }」内
prompt-at-top = 保管庫の最上位
prompt-rename = 名前の変更
prompt-new-name = 新しい名前
prompt-trash-title = 「{ $name }」をゴミ箱に移動しますか？
prompt-trash-folder = フォルダーとその中のノートがゴミ箱に移動します。
prompt-trash-note = ゴミ箱から元に戻せます。
prompt-trash = ゴミ箱に移動
prompt-changed-title = ディスク上のノートが変更されました
prompt-changed-line = 未保存の変更がある間に、別のプログラムがこのノートを変更しました。
prompt-changed-load = 相手の版を読み込む
prompt-changed-keep = 自分の版を保持

## Peek: the panel on the right about the open note. Card titles are shown in capitals. The
## names in its rows have a narrow column (about 12 letters) before they're cut off.

peek-display = 表示
peek-full-width = 全幅
peek-centered = 中央
peek-reset = リセット
peek-reset-centered = 既定に戻す（中央）
peek-reset-full = 既定に戻す（全幅）
peek-show-properties = プロパティを表示
peek-no-note = 詳細を見るにはノートを開いてください
peek-backlinks = バックリンク  { $count }
peek-links = リンク  { $count }
peek-open-note = このノートを開く
peek-not-made = 未作成
peek-file = ファイル
peek-name = 名前
peek-folder = フォルダー
peek-size = サイズ
peek-words = 語数
peek-characters = 文字数
peek-lines = 行数
peek-reading-time = 読了時間
peek-minutes = 約{ $count }分
peek-location = 場所
peek-dates = 日付
peek-edited = 編集日時
peek-created = 作成日時
peek-saved = 保存日時
peek-saving = まだ（保存中…）
peek-today-at = 今日 { $time }
peek-yesterday-at = 昨日 { $time }
peek-unchanged = 開いてから変更なし
peek-properties = プロパティ
peek-no-properties = プロパティなし
peek-todos = ToDo
peek-due = 期限
peek-where = 場所
peek-notes = ノート
peek-todo-tags = ToDoタグ

## The Todos page: every super todo in the vault, as a list or a board of three columns.

todos-list = リスト
todos-board = ボード
todos-to-do = 未着手
todos-in-progress = 進行中
todos-done = 完了
todos-no-text = （テキストなし）
todos-todo = ToDo
todos-none = ToDoはまだありません。ここに追加するには、ToDoに#{ $tag }タグを付けてください
todos-nothing-matches = 一致するものはありません
todos-nothing-here = 何もありません
todos-search = ToDoを検索
todos-card-described = ノートを開きます。左右キーで列を移動し、Spaceでチェックします
todos-card-tip = クリックでノートを開く · ドラッグで別の列へ
todos-row-described = { $note }。Spaceでチェックします
todos-row-described-done = 完了。{ $note }。Spaceでチェックします
todos-row-tip = { $note }を開く
todos-open-count = 未完了{ $count }件
todos-open = 未完了
todos-all = すべて
todos-by-due = 期限順
todos-by-priority = 優先度順
todos-by-note = ノート別
todos-any-time = すべての期間
todos-overdue = 期限切れ
todos-due-today = 今日が期限
todos-next-7-days = 今後7日間
todos-no-date = 日付なし
todos-today = 今日
todos-later = 後で
todos-no-priority = 優先度なし
todos-low-priority = 優先度: 低
todos-medium-priority = 優先度: 中
todos-high-priority = 優先度: 高
todos-tag = タグ{ $tag }
todos-every-tag = すべてのタグを表示
todos-only-tag = このタグのみ
todos-changed = ToDoが変更されたため、再表示しています。
todos-progress = 進捗
todos-priority = 優先度
todos-tags = タグ
todos-mark-done = 完了にする
todos-mark-not-done = 未完了にする
todos-close = 閉じる
todos-close-tip = 閉じる（Esc）
todos-remove-due = 期限を削除
todos-remove-due-tip = 期限なし
todos-date = 日付…
todos-remove-tag = タグ{ $tag }を削除
todos-remove-tag-tip = このタグを削除
todos-add-tag-hint = タグを追加
todos-add-tag = タグを追加
todos-make-plain = 通常のToDoにする
todos-make-plain-described = ToDoタグ、期限、優先度を外します
todos-make-plain-tip = 通常のToDoに戻します。ToDoタグ、期限、優先度を外します
todos-edit-text = テキストを編集
todos-edit-text-tip = ToDoの行末にカーソルを置きます
due-tomorrow = 明日
due-yesterday = 昨日
due-next-week = 来週
due-late = { $count }日超過
priority-none = なし
priority-low = 低
priority-medium = 中
priority-high = 高

## Properties: a note's frontmatter, as names and values. Each value has a type.

prop-type-text = テキスト
prop-type-number = 数値
prop-type-checkbox = チェックボックス
prop-type-date = 日付
prop-type-list = リスト
prop-type-tags = タグ
prop-type-link = リンク
prop-type-raw = 記述どおり

## Linking to a heading or block: the kind of each block in the list of suggestions.

target-heading = 見出し
target-bullet = 箇条
target-paragraph = 段落
target-quote = 引用
target-code = コード
target-table = 表
props-add-block = +  プロパティを追加
props-add-block-name = プロパティを追加
props-add-block-tip = このノートにフロントマターのブロックを作成します
props-fold = プロパティを折りたたむ
props-show = プロパティを表示
props-add-one = +  プロパティを追加
props-type-is = 種類: { $kind }
props-type-tip = 種類: { $kind }（クリックして変更）
props-type = 種類
props-name = プロパティ名
props-add = 追加
props-cancel = キャンセル
props-property = プロパティ{ $name }
props-property-described = { $kind }。メニューを開いて、種類の変更、名前の変更、削除ができます
props-property-tip =
    { $name } · { $kind }
    クリックして種類の変更、名前の変更、削除
props-nested = 入れ子のYAML: ファイルで編集してください
props-nested-tip = 入れ子のYAMLは記述どおりに保持されます。ファイルのテキストで編集してください。
props-rename = 名前を変更…
props-remove = 削除
props-remove-property = プロパティを削除
props-remove-property-tip = このプロパティを削除
props-remove-item = { $item }を削除
props-empty = 空
props-value = 値
props-add-item = 項目を追加
props-not-a-number = 数値ではありません
props-date-format = 日付はYYYY-MM-DDの形式で書きます
props-pick-date = 日付を選択
props-pick-date-tip = 日付を選択
props-open-link = リンクを開く
props-open-link-tip = リンクを開く
props-previous-month = 前の月
props-next-month = 次の月
picker-weekday = { $day ->
    [1] 月
    [2] 火
    [3] 水
    [4] 木
    [5] 金
    [6] 土
   *[7] 日
}

## Quick Open (Ctrl+P), Quick Actions and the template lists: a box to type in over a list.
## Actions are Title Case in English; their groups are shown beside them.

quick-open-hint = ノートへ移動…
quick-open-none = 一致するノートはありません
quick-template-new-hint = テンプレートから新しいノート…
quick-template-insert-hint = テンプレートを挿入…
quick-template-none = 一致するテンプレートはありません
quick-no-templates = テンプレートはまだありません。{ $folder }フォルダー内のノートがテンプレートになります。
quick-actions-hint = コマンドまたはオプションを入力…
quick-actions-none = 一致するコマンドはありません
qa-group-note = ノート
qa-group-todos = ToDo
qa-group-view = 表示
qa-group-editor = エディター
qa-group-theme = テーマ
qa-group-app = アプリ
qa-group-vault = 保管庫
qa-group-plugin = プラグイン
qa-new-note = 新しいノート
qa-new-folder = 新しいフォルダー
qa-new-from-template = テンプレートから新しいノート…
qa-insert-template = テンプレートを挿入…
qa-daily-note = デイリーノート
qa-todos-page = ToDoページ
qa-super-todo = スーパーToDoにする
qa-reading-view = 閲覧ビュー
qa-graph = グラフ
qa-graph-note = このノートのグラフ
qa-switch-panels = フォルダーとタグを切り替え
qa-sidebar = サイドバー
qa-peek = Peek
qa-menu-bar = メニューバー
qa-colored-headings = 色付きの見出し
qa-zen = Zenモード
qa-zen-dim = Zenモードでほかの段落を暗くする
qa-follow-system = システムに従う
qa-light = ライト
qa-dark = ダーク
qa-preferences = 設定
qa-keyboard = キーボードショートカット
qa-reload = 保管庫を再読み込み
qa-switch-to = { $name }に切り替え

## Preferences: its pages (in a sidebar, each with a line under its title) and their cards.
## Keywords are more words the sidebar's search finds a page by: translate them as search
## words, and keep app names (claude, codex) as they are.

page-editor = エディター
page-sidebar = サイドバー
page-vaults = 保管庫
page-modules = モジュール
page-plugins = プラグイン
page-appearance-about = ライトまたはダーク、アクセント、アイコン、ノートの幅
page-editor-about = ライブ編集またはソース編集、フォント、スペルチェック、添付ファイル
page-sidebar-about = サイドバーでのフォルダーとタグの表示方法
page-vaults-about = あなたの保管庫と、共有された保管庫
page-modules-about = スーパーToDo、ジャーナルブロック、デイリーノート、テンプレート
page-cloud-about = あなたのBurrowと、同期する内容
page-tools-about = AIアシスタントが使えるものと、確認するタイミング
page-plugins-about = プラグインがRivet Notesに加えるものと、オンになっているもの
page-keyboard-about = キーとその操作
page-appearance-keywords = テーマ ダーク ライト 色 メニューバー 見出し theme dark light
page-editor-keywords = markdown フォント 行間 プロパティ フロントマター 保存 zen 集中 暗く スペル スペルチェック 辞書 言語
page-sidebar-keywords = フォルダー タグ パネル
page-vaults-keywords = フォルダー 開く 追加 共有
page-modules-keywords = todo ToDo デイリー ジャーナル テンプレート
page-cloud-keywords = 同期 サーバー ペアリング sync
page-tools-keywords = ai アシスタント エージェント ツール claude codex
page-plugins-keywords = プラグイン 拡張機能 アドオン パネル テンプレート コマンド plugins
page-keyboard-keywords = ショートカット キー
page-about-keywords = バージョン
about-line = 普通のフォルダーに置くMarkdownノート。リンク、タグ、ToDo付き。

prefs-icons = アイコン
prefs-icon-set = アイコンセット
prefs-icons-rivet = Rivet独自
prefs-icons-rivet-tip = テーマの色で彩色されるRivetのアイコンキット
prefs-icons-desktop = デスクトップのアイコンテーマ
prefs-note-width = ノートの既定の幅
prefs-full-width-tip = テキストがウィンドウ全体を使います
prefs-centered-tip = テキストを中央の読みやすい幅に収めます
prefs-width-hint = Peekで選んだ幅は、そのノートに保持されます。
prefs-headings = 見出し
prefs-colored-headings = 色付きの見出し
prefs-colored-headings-hint = ライブモードと閲覧ビューで、見出しのレベルごとにテーマの色が付きます。
prefs-window = ウィンドウ
prefs-menu-bar = メニューバー
prefs-status-bar = ステータスバー
prefs-breadcrumbs = ノートのタイトルの上にパンくずリスト
prefs-editing-mode = 編集モード
prefs-source = ソース
prefs-source-tip = 書いたとおりのMarkdownを色付きで表示
prefs-live-tip = 編集中の行以外を表示形式で表示
prefs-live-hint = ライブ: Markdownで書くのは同じですが、行を離れるとその行が表示形式になります。
prefs-attachments = 添付ファイル
prefs-attachments-folder = 添付ファイルのフォルダー
prefs-attachments-hint = ノートにドロップしたファイルはここにコピーされ、カーソル位置にリンクされます。画像はノート内に表示されます。
prefs-fonts = フォント
prefs-font-interface = インターフェイス
prefs-font-editor = エディター
prefs-font-mono = 等幅
prefs-font-desktop = デスクトップと同じ（{ $name }）
prefs-font-system = システム（{ $name }）
prefs-font-same = インターフェイスと同じ
prefs-line-spacing = 行間
prefs-compact = 狭い
prefs-comfortable = 標準
prefs-roomy = 広い
prefs-editor-size = エディターの文字サイズ
prefs-small = 小
prefs-medium = 中
prefs-large = 大
prefs-larger = 特大
prefs-font-sample = ノートはこのフォントで書かれます。
prefs-font-sample-code = let code = "こちらはこのフォント";
prefs-mono-hint = 等幅フォントは、コードブロック、`インラインコード`などの埋め込みテキストに使われます。
prefs-show-properties = テキストの上にプロパティ（フロントマター）を表示
prefs-autosave = ノートは入力を止めてから1秒後に保存されます。
prefs-spelling = スペル
prefs-spell-check = スペルミスの単語に下線を引く
prefs-spell-none = スペルチェックするには、使用する言語のHunspell辞書をインストールしてください。
prefs-spell-language = 言語
prefs-spell-system = システムと同じ
prefs-spell-system-named = システムと同じ: { $name }
prefs-spell-no-system = システムの言語の辞書がありません。スペルチェックするには辞書を選んでください。
prefs-spell-hint = 下線の付いた単語を右クリックすると候補が表示されます。
prefs-zen = Zenモード
prefs-zen-dim = 書いている段落以外を暗くする
prefs-zen-hint = Zenモードではノートだけが表示されます。Escで終了します。
prefs-zen-hint-keys = Zenモード（{ $keys }）ではノートだけが表示されます。Escまたは{ $keys }で終了します。
prefs-panels = パネル
prefs-tabs-tip = フォルダーとタグでサイドバーを共有します
prefs-tabs-tip-keys = フォルダーとタグでサイドバーを共有します（{ $keys }で切り替え）
prefs-stacked-tip = フォルダーの下にタグ
prefs-super-todos = スーパーToDo
prefs-super-todos-hint = ToDoタグの付いたToDoには期限、優先度、タグが付き、ToDoページに表示されます。
prefs-journal = ジャーナルブロック
prefs-journal-hint = 折りたたみ、移動、選択、ズームインができる箇条です。どちらの場合もリストは普通のMarkdownのままです。
prefs-daily = デイリーノート
prefs-daily-hint = 日付を名前にした、1日ごとのノートです。Ctrl+D（または+ボタン）で今日のノートを開き、必要なら作成します。
prefs-daily-folder = デイリーノートのフォルダー
prefs-choose = 選択…
prefs-daily-today = 今日のノート: { $path }
prefs-daily-today-fresh = 今日のノート: { $path }（フォルダーは必要なときに作成されます）
prefs-daily-template = テンプレート
prefs-none = なし
prefs-templates = テンプレート
prefs-templates-hint = このフォルダー内のノートはテンプレートです。検索、タグ、ToDoページには含まれません。
prefs-templates-folder = テンプレートのフォルダー
prefs-templates-none = テンプレートはまだありません。作成するには、このフォルダーにノートを追加してください。
prefs-templates-count = テンプレート{ $count }個。Ctrl+Alt+Nでテンプレートからノートを作成します。
prefs-your-vaults = あなたの保管庫
prefs-none-yet = まだありません。
prefs-forget = 削除
prefs-forget-tip = この一覧から外します（フォルダーはそのまま残ります）
prefs-vault-open = 開いています
prefs-vault-switch = 切り替え
prefs-add-memories = Rivet Memoriesを追加
prefs-add-memories-tip = 各Rivetとルームが覚えていることをRivetingが保存する場所
prefs-shared = 共有されたもの
prefs-shared-read = { $name }が共有（閲覧のみ）
prefs-shared-change = { $name }が共有（閲覧と変更）
prefs-add-shared = Notesに追加
prefs-add-shared-tip = サーバーと同期したコピーをこのコンピューターに保持します

## Burrow Bubble: syncing vaults with a server the person hosts. "Your Burrow" is their server.

cloud-why = このコンピューターをあなたのBurrowとペアリングすると、すべてのデバイスで保管庫を同じに保てます。
cloud-settings = Notesの見た目、フォント、エディターの設定を、ペアリングしたすべてのコンピューターで同じに保ちます。
cloud-sync-vaults = 保管庫を同期
cloud-sync-vaults-on = ここでオンにした各保管庫を、ペアリングしたすべてのデバイスで同じに保ちます。
cloud-sync-vaults-off = これがオフの間は、どの保管庫も同期されません。各保管庫のスイッチは、再びオンにしたときのために保持されます。
cloud-not-paired-again = このコンピューターはBurrow Bubbleサーバーとペアリングされていません。もう一度ペアリングしてください。
cloud-stopped = { $name }の同期を停止しました。ノートはここにもサーバーにも残ります。
sync-this-vault = この保管庫
sync-not-paired = このコンピューターはBurrow Bubbleサーバーとペアリングされていません。設定でペアリングしてください。
sync-memories-refused = RivetsのメモリーはRivetsと一緒にBurrow Bubbleへ移動します。Rivetingの「Rivetsを移動」を使ってください。
sync-on = { $name }はBurrow Bubbleと同期するようになりました。
sync-on-again = { $name }は再びBurrow Bubbleと同期するようになりました。
sync-bad-folder = このフォルダーはサーバー上の保管庫にできません。
sync-folder-failed = { $name }のフォルダーを作成できませんでした: { $error }
sync-keep-failed = 同期した内容を保持できませんでした: { $error }
sync-read-failed = { $path }を読み取れませんでした: { $error }
sync-trash-failed = { $path }をゴミ箱に移動できませんでした: { $error }
sync-shared-added = { $by }が共有した{ $name }をNotesに追加しました。
sync-other-server = この保管庫は別のサーバーと同期しています。このサーバーを使うには、同期をオフにしてから再びオンにしてください。
sync-off = この保管庫の同期はオフです。
sync-share-ended = { $name }の共有は終了しました。ノートはこのコンピューターに残ります。
sync-server-answered = サーバーの応答: { $status }
sync-up-to-date = 最新の状態です。
sync-sent = { $count }件の変更を送信しました。
sync-got = { $count }件の変更を受信しました。
sync-sent-got = { $sent }件の変更を送信し、{ $got }件を受信しました。
sync-merged = 別のデバイスからの変更を{ $count }件のノートに統合しました。
sync-kept-both = 別のデバイスでも変更された{ $count }件のノートについて、両方のバージョンを保持しました。雲のアイコンから残す方を選んでください。
sync-synced-vaults = { $count }個の保管庫を同期しました。
sync-ago = { $ago }に同期しました。
sync-just-now = 先ほど同期しました。
share-ended = { $name }はこの保管庫の共有を終了しました。ノートはこのコンピューターに残ります。
share-read-only = { $name }が共有（閲覧のみ）。ここで変更したノートは、このコンピューターにのみ保存されます。
share-by = { $name }が共有しました。

## Rivet Shell's Notes plugin: an item on the desktop's panel with a menu, and entries in the
## launcher. Plugins and Notes in "Plugins, Notes" are the shell's Settings page and its card.

shell-no-vault = 保管庫が選択されていません
shell-choose-vault = 保管庫を選択…
shell-choose-vault-sub = 設定を開きます。「プラグイン」の「Notes」にあります
shell-todos-count = ToDo · { $count }
shell-no-todos = 未完了のToDoはありません
shell-more = Notesにあと{ $count }件…
shell-latest = 最近のノート
shell-open = { $name }を開く
shell-in = { $name }内
shell-tooltip-due = { $name } · 期限のToDo{ $count }件
shell-due-today = 今日が期限のToDoが{ $count }件あります
shell-new-failed = ノートを作成できませんでした
shell-just-now = たった今
shell-minutes-ago = { $count }分前
shell-hours-ago = { $count }時間前
shell-yesterday = 昨日
shell-days-ago = { $count }日前

## Resolving a note changed on two devices: both versions were kept, the second as a
## "conflict copy". The person keeps one, both, or parts of each.

resolve-this-computer = このコンピューター
resolve-another-device = 別のデバイス
resolve-whose-mine = このコンピューターのバージョン
resolve-whose-other = 別のデバイスのバージョン
resolve-whose-device = { $device }のバージョン
resolve-set-aside = { $day }の{ $device }のバージョンは別に保存されました。
resolve-same = 両方のバージョンが同じだったため、コピーはゴミ箱に移動しました。
resolve-note-has-all = コピーの内容はすべてノートにあったため、コピーはゴミ箱に移動しました。
resolve-copy-has-all = コピーにはノートの内容がすべて含まれ、さらに追加があったため、コピーをノートにしました。
resolve-note-gone = ノートがなくなっていたため、コピーをノートにしました。
resolve-all-done = 何も失われない競合を{ $count }件解決しました。
resolve-all-left = { $count }件は選択が必要です。
resolve-undone = 両方のバージョンを元に戻しました。
resolve-kept-both = 両方を保持しました。もう一方のバージョンは独立したノートになりました。
resolve-kept-both-named = 両方を保持しました。もう一方のバージョンはノート{ $name }になりました。
resolve-kept = { $whose }を保持しました。もう一方はゴミ箱にあります。
resolve-kept-parts = 選んだ部分を保持しました。以前の両方のバージョンはゴミ箱にあります。
resolve-banner-copy = これは{ $whose }です。ノートが2台のデバイスで変更されたときに保持されました。
resolve-banner-note = このノートは2台のデバイスで変更され、両方のバージョンが保持されました。
resolve-resolve = 解決
resolve-not-now = 後で
resolve-title = { $name }の2つのバージョン
resolve-line = 一方のバージョンを残すか、両方を残すか、それぞれから残す部分にチェックを付けてください。
resolve-keep-this = こちらを保持
resolve-keep-whose = { $whose }を保持
resolve-not-in-version = このバージョンにはありません
resolve-all-chosen = 異なる部分すべてが選択されています。
resolve-parts-differ = 異なる部分が{ $count }か所あります。それぞれ残す側、または両方にチェックを付けてください。
resolve-parts-left = 異なる{ $count }か所のうち、{ $left }か所はまだ選択が必要です。
resolve-keep-parts = 選んだ部分を保持
resolve-keep-parts-tip = まず、異なる部分すべてについて一方の側にチェックを付けてください。
resolve-keep-both = 両方を保持
resolve-keep-both-tip = { $whose }を独立したノートとして保持します。

## Journal blocks, links and the reading view.

journal-links-updated = この見出しへのリンクを{ $count }件更新しました。
journal-links-undone = 見出しとそのリンクを元に戻しました。
msg-block-gone = そのブロックはもうこのノートにありません。
msg-heading-gone = その見出しはもうこのノートにありません。
msg-today-already = これはすでに今日のノートです。
msg-today-open-failed = 今日のノートを開けませんでした。
msg-today-add-failed = 今日のノートに追加できませんでした。
msg-migrated = 今日のノートに移行しました。
bullet-links = リンク{ $count }件
link-block-gone = そのブロックはもう{ $note }にありません。
link-heading-gone = その見出しはもう{ $note }にありません。
drop-to-top = ドロップして保管庫の最上位に追加
drop-to-folder = ドロップして「{ $folder }」に追加
drop-add-failed = { $path }を追加できませんでした: { $error }
pasted-name = 貼り付け { $stamp }
pasted-failed = 貼り付けた画像を保存できませんでした: { $error }
read-open-link = { $name }を開く
read-tag-tip = このタグの付いたノートを表示
read-picture = 画像: { $name }
read-copy-code = コードをコピー
read-code-copied = コードをコピーしました
read-back = ‹ 戻る
read-back-tip = 戻る（Backspace）
read-empty = このノートは空です。
read-no-note = この保管庫に「{ $name }」というノートはありません。
read-link-refused = Notesはこの種類のリンクを開きません。
read-link-ask-title = このリンクを別のアプリで開きますか？
read-link-ask-open = 開く
read-link-ask-always = { $kind }: のリンクを常に開く
read-file-refused = Notesは{ $name }を開きません。この保管庫の外にあるか、開くと実行されるおそれがあります。
spell-looking = 候補を検索中…
spell-none = 候補なし
spell-add = 辞書に追加
spell-ignore = 無視
zen-leave = Zenモードを終了
zen-leave-tip = F12またはEsc
template-read-failed = テンプレートを読み取れませんでした。移動または削除された可能性があります。
template-new-failed = ノートを作成できませんでした。このフォルダーに書き込めるか確認してください。（{ $error }）

## Share Note: a link anyone can read the note at, made by Burrow Bubble.

share-title = ノートを共有
share-asking = Burrow Bubbleに問い合わせています…
share-not-paired = このコンピューターはBurrow Bubbleとペアリングされていません。設定でペアリングしてください。
share-by-link = リンクで共有
share-by-link-line = リンクを知っている人なら誰でも閲覧できます
share-here-only = このサーバーのアドレスは、このコンピューターからしか開けません
share-copy-link = リンクをコピー
share-copied = コピーしました
share-expires = リンクの有効期限
share-never = なし
share-in-days = { $count }日後
share-expires-on = { $date } { $time }
share-new-link = 新しいリンク
share-new-link-tip = 古いリンクは使えなくなります
share-done = 完了

## The graph: notes as dots, links as lines between them.

graph-image = ノートとそのリンクのグラフ
graph-vault = 保管庫
graph-this-note = このノート
graph-one-link = 1リンク
graph-two-links = 2リンク
graph-close = グラフを閉じる（Esc）
graph-filters = グラフに表示するもの
graph-tags = タグをノードとして表示
graph-orphans = リンクのないノート
graph-templates = テンプレート
graph-daily = デイリーノート
graph-folder-colors = フォルダーごとに色分け
graph-find = ノートを検索
graph-none = このフィルターで表示できるノートはありません
graph-open-page = グラフページで開く
graph-no-links = リンクはまだありません

## The / menu: typing / in a note offers blocks to add, each with a short line under it.

slash-h1 = 見出し1
slash-h1-hint = 大きなセクション見出し
slash-h2 = 見出し2
slash-h2-hint = 中くらいの見出し
slash-h3 = 見出し3
slash-h3-hint = 小さな見出し
slash-bullet = 箇条書きリスト
slash-bullet-hint = シンプルなリスト
slash-numbered = 番号付きリスト
slash-numbered-hint = 番号の付いたリスト
slash-journal = ジャーナルブロック
slash-journal-hint = 折りたたみ、移動、リンクができる箇条
slash-todo = ToDo
slash-todo-hint = チェックボックス
slash-super-todo = スーパーToDo
slash-super-todo-hint = 期限と優先度の付いたToDo
slash-quote = 引用
slash-quote-hint = 文章を区別して示す
slash-code = コードブロック
slash-code-hint = 言語に合わせて色付けされたコード
slash-divider = 区切り線
slash-divider-hint = ページを横切る線
slash-link = ノートへのリンク
slash-link-hint = 別のノートにリンク
slash-date = 今日の日付
slash-date-hint = 今日の日付を挿入
slash-paragraph = 段落
slash-paragraph-hint = この箇条の下に文章を追加
slash-table = 表
slash-table-hint = 行と列
cli-settings-failed = { $program }: 設定を保存できませんでした: { $error }

## AI Tools in Preferences: what AI assistants can do in Rivet Notes. Each tool's name, then a
## line about it. A vault is a folder of notes.

tool-list_vaults = 保管庫の一覧
tool-list_vaults-about = Rivet Notesが把握している保管庫を新しい順に、それぞれのフォルダーとノートの数とともに返します。
tool-search = ノートを検索
tool-search-about = タイトル、パス、本文の語句やタグ、またはその両方で、保管庫内のノートを検索します。
tool-open_note = ノートを読む
tool-open_note-about = フロントマターを含む、書かれたままのノートのMarkdownを、タイトル、タグ、ToDo（それぞれ行番号付き）とともに返します。
tool-write_note = ノートを書く
tool-write_note-about = このMarkdownでノートを作成するか、ノートのテキスト全体を置き換えます。
tool-tick_todo = ToDoのチェックを切り替え
tool-tick_todo-about = ノート内のToDoを1つ、完了または未完了にします。

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page. Title Case.

action-new_note = 新しいノート…
action-new_from_template = テンプレートから新しいノート…
action-daily_note = デイリーノート
action-new_folder = 新しいフォルダーを作成…
action-rename = ノートの名前を変更…
action-trash = ノートをゴミ箱に移動…
action-super_todo = スーパーToDoにする
action-insert_template = テンプレートを挿入…
action-copy_block_link = ブロックのリンクをコピー
action-bold = 太字
action-italic = 斜体
action-strikethrough = 取り消し線
action-inline_code = インラインコード
action-link = リンク
action-heading_1 = 見出し1
action-heading_2 = 見出し2
action-heading_3 = 見出し3
action-plain_text = 標準テキスト
action-bulleted_list = 箇条書きリスト
action-numbered_list = 番号付きリスト
action-todo_list = ToDoリスト
action-tick_todo = ToDoをチェック
action-quote = 引用
action-code_block = コードブロック
action-journal_block = ジャーナルブロック
action-reading_view = 閲覧ビュー
action-graph = グラフ
action-switch_panels = フォルダーとタグを切り替え
action-peek = Peek
action-reload = 保管庫を再読み込み

## The Keyboard page: group headings, and keys that can't be changed.

group-note = ノート
group-format = 書式
group-journal-blocks = ジャーナルブロック
group-reading-view = 閲覧ビュー
key-back-forward = 戻る / 進む
keys-mouse-side-buttons = マウスのサイドボタン
key-close-the-reading-view = 閲覧ビューを閉じる
key-back = 戻る
key-scroll = スクロール
key-scroll-a-page = 1ページスクロール
key-top-bottom = 先頭 / 末尾
key-indent-outdent-a-bullet = 箇条をインデント / インデント解除
key-move-a-bullet-up-down = 箇条を上 / 下へ移動
key-fold-unfold-a-bullet = 箇条を折りたたむ / 展開
key-select-a-bullet = 箇条を選択
keys-click-its-dot = 点をクリック
key-select-the-bullet-above-below = 上 / 下の箇条を選択
key-open-the-selected-bullet-s-menu = 選択した箇条のメニューを開く
keys-shift-f10-or-menu = Shift+F10またはMenu
key-let-go-of-the-selected-bullet = 箇条の選択を解除
key-zoom-into-a-bullet = 箇条にズームイン
keys-ctrl-click-its-dot = 点をCtrl+クリック
key-zoom-into-out-of-a-bullet = 箇条にズームイン / ズームアウト
key-zoom-out-one-level = 1レベルズームアウト
key-zoom-all-the-way-out = 一番外までズームアウト
keys-ctrl-esc-or-shift-esc = Ctrl+Esc（またはShift+Esc）
slash-blocks = ブロック
read-picture-shown = [画像: { $name }]
resolve-keep-part = { $who }のこの部分を保持

## Putting a conflict copy away, when a file can't be changed. $name is a note's file name.

conflict-put-back-failed = { $name }を元に戻せませんでした: { $error }
conflict-trash-failed = { $name }をゴミ箱に移動できませんでした: { $error }
conflict-save-failed = { $name }を保存できませんでした: { $error }
conflict-read-failed = { $name }を読み取れませんでした: { $error }
conflict-rename-failed = { $name }の名前を変更できませんでした: { $error }
resolve-same-lines = 同じ行があと{ $count }行
journal-copied-bullet-link = この箇条へのリンクをコピーしました。
journal-copied-heading-link = この見出しへのリンクをコピーしました。
journal-copied-block-link = このブロックへのリンクをコピーしました。
