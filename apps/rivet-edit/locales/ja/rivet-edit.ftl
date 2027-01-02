# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-edit --help, and what it prints. Keep the commands, their options
## and FOLDER, FILE as they are.

help-title = Rivet Edit: ファイルツリー、クイックオープン、構文の色分けを備えたコードエディター
help-usage = 使い方:
help-open =
    ウィンドウを開きます: FOLDERをワークスペースとして、FILEをタブで開きます
    （何も指定しない場合は最後のフォルダー）
help-new-window = 空のウィンドウ（最後のフォルダーは開きません）
help-desktop-entry = Rivet Editをアプリランチャーに追加します（このユーザーのみ）
help-shell-plugin = Rivet ShellのEditプラグインとして実行します（シェルが起動します）
help-mcp =
    テキストファイルをツールとしてAIアシスタントに提供します。
    標準入出力（MCP）を使い、ウィンドウは開きません
help-help = このヘルプ
help-version = バージョン
help-keys = ウィンドウ内: Ctrl+Pでファイルに移動、Shift+Ctrl+Pでコマンドを実行、Ctrl+Oでフォルダーを開きます。
cli-added = { $path }を追加しました
cli-window-failed = rivet-edit: ウィンドウを開けませんでした: { $error }
desktop-dev-launcher = ランチャーの項目
error-no-program = このプログラムが見つかりませんでした: { $error }
error-settings = 設定を保存できませんでした：{ $error }
error-write = { $path }に書き込めませんでした: { $error }

## Keyboard actions: their names in the menus, the command list and the Keyboard page.
## Buttons and menu items are Title Case in English; … means the action asks for more first.

action-new_file = 新しいファイル
action-open_folder = フォルダーを開く…
action-open_in_new_window = 新しいウィンドウで開く…
action-open_file = ファイルを開く…
action-save_as = 名前を付けて保存…
action-search_folder = フォルダー内を検索
action-add_next_match = 次の一致を追加
action-every_match = すべての一致を選択
action-cursor_above = 上にカーソルを追加
action-cursor_below = 下にカーソルを追加
action-move_lines_up = 行を上に移動
action-move_lines_down = 行を下に移動
action-copy_lines_up = 行を上にコピー
action-copy_lines_down = 行を下にコピー
action-delete_lines = 行を削除
action-select_line = 行を選択
action-expand_selection = 選択範囲を拡大
action-shrink_selection = 選択範囲を縮小
action-comment = コメントアウト
action-indent = インデント
action-outdent = インデント解除
action-line_below = 下に新しい行
action-line_above = 上に新しい行
action-suggestions = 候補
action-go_to_definition = 定義へ移動
action-find_references = 参照を検索
action-rename_symbol = シンボルの名前を変更…
action-format_document = ドキュメントをフォーマット
action-quick_fix = クイックフィックス…
action-word_wrap = 折り返し
action-line_numbers = 行番号
action-status_bar = ステータスバー
action-zoom_in = コードを大きく
action-zoom_out = コードを小さく
action-zoom_reset = コードを標準サイズに
action-fold = 折りたたむ
action-unfold = 展開
action-fold_all = すべて折りたたむ
action-unfold_all = すべて展開
action-quick_open = ファイルへ移動…
action-go_to_line = 行へ移動…
action-tab_1 = タブ1へ移動
action-tab_2 = タブ2へ移動
action-tab_3 = タブ3へ移動
action-tab_4 = タブ4へ移動
action-tab_5 = タブ5へ移動
action-tab_6 = タブ6へ移動
action-tab_7 = タブ7へ移動
action-tab_8 = タブ8へ移動
action-tab_9 = タブ9へ移動
action-show_git = Gitを表示
action-commit = コミット
action-stage_file = このファイルをステージ
action-unstage_file = このファイルのステージを解除
action-next_change = 次の変更
action-previous_change = 前の変更
action-show_change = 変更を表示
action-switch_branch = ブランチを切り替え…
action-fetch = フェッチ
action-pull = プル
action-push = プッシュ
action-publish_branch = ブランチを公開
action-about = Rivet Editについて
action-toggle_terminal = ターミナル
action-new_terminal = 新しいターミナル
action-close_terminal = ターミナルを閉じる
action-terminal_copy = コピー
action-terminal_paste = 貼り付け

## The Keyboard page's groups, and the rows on it that can't change.

group-find = 検索
group-cursors-and-lines = カーソルと行
group-code = コード
group-git = Git
group-terminal = ターミナル
group-vim-keys-when-on = Vimキー（オンのとき）
key-another-cursor = カーソルを追加
keys-alt-click = Alt+クリック
key-back-to-one-cursor = カーソルを1つに戻す
key-delete-to-the-line-s-start-end = 行頭 / 行末まで削除
key-go-to-the-definition-of-the-word-you-click = クリックした語の定義へ移動
keys-ctrl-click = Ctrl+クリック
key-commit-in-the-message = コミット（メッセージ内で）
key-insert-append-new-line = 挿入 / 追加 / 新しい行
key-back-to-normal = Normalに戻る
keys-esc-or-ctrl = Esc  または  Ctrl+[
key-move = 移動
key-to-a-character = 文字まで
key-delete-change-copy = 削除 / 変更 / コピー
keys-d-c-y-a-motion-or-dd-cc-yy = d c y + モーション、または dd cc yy
key-inside-around = 内側 / 周囲
key-put-undo-redo = 貼り付け / 元に戻す / やり直す
key-half-a-page-down-up = 半ページ下 / 上
key-repeat-the-last-change = 最後の変更を繰り返す
key-select = 選択
key-fold-unfold-toggle = 折りたたむ、展開、切り替え
key-fold-all-unfold-all = すべて折りたたむ、すべて展開
key-search = 検索
key-definition-references-what-it-is = 定義、参照、説明
key-save-close-a-line = 保存、閉じる、行
key-replace = 置換

## The menus. Buttons and menu items are Title Case in English.

menu-file = ファイル
menu-open-recent = 最近使った項目を開く
menu-nothing-yet = まだありません
menu-edit = 編集
menu-view = 表示
menu-go = 移動
menu-git = Git
menu-help = ヘルプ

## The window: toolbar, sidebar, tabs and the status bar.

drop-to-open = ドロップして開く
toolbar-menu = メニュー
toolbar-sidebar = サイドバー
goto-file-in = { $workspace }内のファイルへ移動…
goto-file = ファイルへ移動…
side-files = ファイル
side-search = 検索
side-git = Git
side-git-changed = Git、{ $count }件の変更
side-listing = ファイルを一覧表示しています…
side-files-cut = 最初の{ $count }個のファイルを表示しています
side-space-below = ファイルの下の空白
side-file-tip = クリックでプレビュー · ダブルクリックまたはCtrl+クリックで開いたままにする
tab-not-saved = 未保存
tab-preview = プレビュー: ダブルクリックで開いたままにします
editor-name = エディター
git-changed-lines = 変更された行
status-branch = Gitブランチ{ $branch }
status-branch-tip = 現在のGitブランチです。クリックして切り替えます。
status-problems-tip = 波線にポインターを合わせると問題を確認できます
status-lang-detected = ファイルから検出しました。クリックして変更します。
status-lang-set = 手動で設定しました。クリックして変更します。
status-indent-tip = このファイルのインデントです。クリックして変更します。
status-line-col = 行 { $line }、列 { $col }
status-cursors = { $count }個のカーソル
status-cursors-tip = Escでカーソルを1つに戻します

## The start page, when no file is open.

start-go-to-file = ファイルへ移動
start-open-folder = フォルダーを開く
start-open-another-folder = 別のフォルダーを開く
start-open-file = ファイルを開く
start-new-file = 新しいファイル
start-run-command = コマンドを実行
start-preferences = 設定
start-workspace = { $workspace } · { $count }個のファイル
start-line = 軽量なコードエディター

## Questions before something happens.

ask-save-title = { $name }の変更を保存しますか？
ask-save-line = 保存しないと変更は失われます。
ask-save = 保存
ask-dont-save = 保存しない
ask-cancel = キャンセル
ask-quit-title = 変更を保存せずに終了しますか？
ask-save-all = すべて保存
ask-quit-anyway = 終了する
ask-close-terminal-title = { $what }の実行中にこのターミナルを閉じますか？
ask-close-terminal-line = 実行中のものは停止されます。
ask-quit-running-title = { $what }の実行中に終了しますか？
ask-quit-running-line = ターミナルで実行中のものはすべて停止されます。
ask-replace-title = { $files }個のファイル内の{ $matches }件の一致を置換しますか？
ask-replace = 置換
ask-replace-line = 開いているファイルはタブ内で変更され、それ以外はすぐに保存されます。
ask-new-file = 新しいファイル
ask-create = 作成
ask-new-file-line = { $folder }内に作成します。src/new.rsのようなパスを指定すると、フォルダーも作成されます。
ask-new-folder = 新しいフォルダー
ask-new-folder-line = { $folder }内に作成します。a/bと入力すると両方を作成します。
ask-folder-name = フォルダー名
ask-rename = 名前を変更
ask-rename-line = { $path }の新しい名前です。開いているタブはそのまま使えます。
ask-new-name = 新しい名前
ask-rename-symbol-title = { $name }の名前を変更
ask-rename-symbol-line = 言語サーバーが見つけたすべての使用箇所が、確認後に変更されます。
ask-edits = { $files }個のファイルで{ $changes }件の変更があります。
ask-edits-opening = そのうち{ $count }個は未保存のまま新しいタブで開きます。
ask-discard-one-title = { $name }の変更を破棄しますか？
ask-discard-one-line = ステージされたバージョンに戻ります。この操作は元に戻せません。
ask-discard-changes = 変更を破棄
ask-delete-untracked-title = { $name }を削除しますか？
ask-delete-untracked-line = Gitでまだ追跡されていないため、復元できません。
ask-delete-file = ファイルを削除
ask-discard-many-title = { $count }個のファイルの変更を破棄しますか？
ask-discard-many-line = ステージされたバージョンに戻ります。この操作は元に戻せません。
ask-discard-mixed-line = { $tracked }個のファイルはステージされたバージョンに戻り、{ $untracked }個の新しいファイルは削除されます。
ask-discard-all = すべて破棄
ask-trash-title = { $name }をゴミ箱に移動しますか？
ask-trash-folder-line = フォルダーとその中身すべてが対象です。ゴミ箱から復元できます。
ask-trash-file-line = ゴミ箱から復元できます。未保存の変更がなければ、そのタブは閉じます。
ask-trash = ゴミ箱に移動
msg-make-failed = { $path }を作成できませんでした: { $error }

## Messages at the bottom of the window, and the file chooser's titles.

untitled = 無題
sync-sample = このアプリの設定
chooser-open-file = ファイルを開く
chooser-open-folder = フォルダーを開く
chooser-open-folder-new-window = 新しいウィンドウでフォルダーを開く
chooser-save-as = 名前を付けて保存
msg-no-folder = フォルダー{ $path }はありません
msg-open-failed = { $path }を開けませんでした: { $error }
msg-saved = { $name }を保存しました
msg-save-failed = { $path }を保存できませんでした: { $error }
msg-window-failed = ウィンドウを開けませんでした: { $error }
msg-changed-on-disk = { $name }がディスク上で変更されました。ここで保存すると、その変更は上書きされます。

## The language server: the program that knows a language (rust-analyzer, pyright…) and gives
## suggestions, errors, renames and fixes. $lang is a language's name, $server a program's.

lsp-rename-needs-server = 名前の変更には、このファイル用の言語サーバーが必要です
lsp-cant-rename = { $lang }の言語サーバーは名前を変更できません
lsp-cursor-on-name = 先に名前の上にカーソルを置いてください
lsp-format-needs-server = フォーマットには、このファイル用の言語サーバーかフォーマッタープラグインが必要です
plugin-format-no-text = フォーマッターがテキストを返しませんでした
plugin-format-file-changed = フォーマット中にファイルが変更されました。もう一度お試しください。
plugin-format-already = フォーマット済みです
plugin-format-done = フォーマットしました
plugin-format-saved-without = フォーマットせずに保存しました。{ $reason }
lsp-cant-format = { $lang }の言語サーバーはフォーマットできません
lsp-fix-needs-server = クイックフィックスには、このファイル用の言語サーバーが必要です
lsp-no-fixes = { $lang }の言語サーバーにはクイックフィックスがありません
lsp-fix-no-changes = { $fix }で変更される箇所はありません
lsp-failed = 言語サーバーはその操作を実行できませんでした
lsp-failed-said = 言語サーバーはその操作を実行できませんでした: { $said }
lsp-nothing-to-rename = { $name }に名前を変更する対象はありません
ask-rename-symbol-confirm = { $old }の名前を{ $new }に変更しますか？
lsp-changed-formatting = フォーマット中にファイルが変更されました。もう一度お試しください。
lsp-already-formatted = すでにフォーマット済みです
lsp-formatted = フォーマットしました
lsp-no-fixes-here = ここにはクイックフィックスがありません
lsp-changed-meantime = その間にファイルが変更されました。もう一度お試しください。
lsp-changed-files = { $count }個のファイルを変更しました。変更を残すには保存してください。
lsp-ready = { $server }が候補とエラーを提供しています
lsp-starting = { $server }を起動しています
lsp-none = 言語サーバーなし
lsp-failed-why = { $why }。候補はファイル内の語から表示されます。
lsp-install = { $lang }の候補とエラーを表示するには、{ $server }をインストールしてください。それまでは、候補はファイル内の語から表示されます。
sig-count = { $at } / { $count }
diag-errors = { $count }件のエラー
diag-warnings = { $count }件の警告

## The code's right-click menu, and going to definitions and uses.

context-show-what = 説明を表示
context-cut = 切り取り
context-copy = コピー
context-paste = 貼り付け
context-select-all = すべて選択
context-search-folder-for = フォルダー内で「{ $words }」を検索
context-search-folder = フォルダー内を検索
msg-nothing-to-paste = 貼り付けるものがありません
nav-definitions = { $name }の定義
nav-no-definition = { $name }の定義が見つかりません
nav-uses = { $name }の使用箇所
nav-nothing-found = { $name }は見つかりませんでした
nav-looking = { $name }を探しています…
nav-looking-uses = { $name }の使用箇所を探しています…
nav-no-server-searching = 言語サーバーがありません: フォルダー内で{ $name }を検索しています
nav-nowhere-back = 戻る先がありません
nav-nowhere-forward = 進む先がありません
nav-looking-folder = フォルダー内で{ $name }を探しています…
nav-no-server = 問い合わせる言語サーバーがありません
nav-nothing-here = ここに表示するものはありません
fold-fold = 折りたたむ
fold-unfold = 展開

## Find in the file (Ctrl+F) and Search in the folder (the sidebar's Search tab).

find-hint = 検索
find-replace = 置換
find-previous = 前へ (Shift+Enter)
find-previous-keys = 前へ (Shift+Enter、{ $keys })
find-next = 次へ (Enter)
find-next-keys = 次へ (Enter、{ $keys })
find-match-case = 大文字と小文字を区別
find-whole-words = 単語単位
find-regex = 正規表現
find-not-valid = 無効です
find-no-results = 結果なし
find-at = { $at } / { $count }
find-found = { $count }件見つかりました
find-close = 閉じる (Esc)
find-replace-one-tip = これを置換して次へ移動 (Enter)
find-replace-all = すべて置換
find-replaced = { $count }件を置換しました
search-replace-in-files = ファイル内で置換
search-hint = 検索
search-in-folder = { $folder }/内
search-every-folder = すべてのフォルダーを検索
search-every-folder-tip = すべてのフォルダーを検索
search-searching = 検索しています…
search-type = 入力してフォルダー内のすべてのファイルを検索
search-open-folder = 検索するにはフォルダーを開いてください
search-summary = { $more ->
    [1] { $files }個のファイルで{ $count }+件の結果
   *[0] { $files }個のファイルで{ $count }件の結果
}
search-hit = { $line }行目: { $text }
search-replaced-failed = { $count }件を置換しました。{ $files }は変更できませんでした

## The file tree's right-click menu.

tree-open = 開く
tree-new-file = 新しいファイル…
tree-new-folder = 新しいフォルダー…
tree-rename = 名前を変更…
tree-trash = ゴミ箱に移動…
tree-copy-path = パスをコピー
tree-copy-relative-path = 相対パスをコピー
tree-search-here = このフォルダー内を検索
tree-open-in-files = ファイルマネージャーで開く
tree-show-in-files = ファイルマネージャーで表示
tree-terminal = ここでターミナルを開く
terminal-hide = ターミナルを隠す
terminal-a-program = プログラム
tree-new-window = 新しいウィンドウで開く
tree-collapse-all = すべてのフォルダーを折りたたむ
tree-reload = ファイルを再読み込み
tree-would-copy = { $path }をコピーします
tree-would-open = { $path }を開きます
tree-would-open-workspace = ワークスペースを開きます
tree-files-failed = ファイルマネージャーを開けませんでした: { $error }
tree-copied = { $text }をコピーしました
tree-no-slash = 名前に/は使えません
tree-taken = そこにはすでに{ $name }があります
tree-renamed = { $name }に名前を変更しました
tree-rename-failed = 名前を変更できませんでした: { $error }
tree-trashed = { $name }をゴミ箱に移動しました
tree-trashed-kept = { $name }をゴミ箱に移動しました。未保存の変更があるタブは開いたままです。
tree-trash-failed = ゴミ箱に移動できませんでした: { $error }

## Vim keys, when they're on. Normal, Insert and the keys (i, v, V, :, d, w…) are Vim's own:
## keep the keys as they are.

vim-tip = Vimキー: EscでNormal、iでInsert、vまたはVで選択、:でコマンド
vim-cmd-hint = Enterで実行 · Escでキャンセル
vim-search-hint = Enterで検索 · Escでキャンセル
vim-wait-count = カウント: 次にモーションかコマンド
vim-wait-delete = 削除: モーション (w、$、j…)、iw、i( …、または行ならd
vim-wait-change = 変更: モーション、iw、i" …、または行ならc
vim-wait-copy = コピー: モーション、iw、i( …、または行ならy
vim-wait-indent = インデント: モーション、または行なら>
vim-wait-outdent = インデント解除: モーション、または行なら<
vim-wait-inside = 内側: w, ", ', (, {"{"}, [, <
vim-wait-around = 周囲: w, ", ', (, {"{"}, [, <
vim-wait-g = g: gで先頭へ、Jでスペースなしで結合
vim-wait-find = 次に入力する文字へ
vim-wait-replace = 入力する文字で置換
vim-wait-z = z: zで行を表示範囲に移動
vim-wait-find-to = 入力する文字の手前まで
vim-wait-cancel = Escでキャンセル

## Git, in the status bar while it works, then what it did. $name is a file's name.

git-doing-init = リポジトリを作成しています…
git-doing-stage = ステージしています…
git-doing-unstage = ステージを解除しています…
git-doing-discard = 変更を破棄しています…
git-doing-commit = コミットしています…
git-doing-undo-commit = 最後のコミットを取り消しています…
git-doing-switch = ブランチを切り替えています…
git-doing-fetch = フェッチしています…
git-doing-pull = プルしています…
git-doing-push = プッシュしています…
git-doing-sync = 同期しています…
git-did-init = Gitリポジトリを作成しました
git-did-stage = { $name }をステージしました
git-did-stage-files = { $count }個のファイルをステージしました
git-did-unstage = { $name }のステージを解除しました
git-did-unstage-files = { $count }個のファイルのステージを解除しました
git-did-stage-all = すべての変更をステージしました
git-did-unstage-all = すべてのステージを解除しました
git-did-discard = { $name }の変更を破棄しました
git-did-discard-files = { $count }個のファイルの変更を破棄しました
git-did-amend = 最後のコミットを修正しました: { $message }
git-did-commit = コミットしました: { $message }
git-did-undo-commit = 最後のコミットを取り消しました。その変更はステージされています。
git-did-switch = { $branch }に切り替えました
git-did-create-branch = ブランチ{ $branch }を作成して切り替えました
git-did-fetch = フェッチしました
git-did-pull = プルしました
git-did-push = プッシュしました
git-did-sync = 同期しました

## The Git panel in the sidebar.

git-list-conflicts = マージの変更
git-list-staged = ステージされた変更
git-list-changes = 変更
git-looking = リポジトリを探しています…
git-no-repo = このフォルダーはまだGitリポジトリではありません。
git-init = リポジトリを初期化
git-init-tip = このフォルダーでgit initを実行します
git-reading = 状態を読み込んでいます…
git-branch-tip = { $branch }で{ $upstream }を追跡しています。クリックしてブランチを切り替えます。
git-branch-tip-local = { $branch }はまだリモートにプッシュされていません。クリックしてブランチを切り替えます。
git-working = 処理しています…
git-publish-tip = 公開: このブランチをリモートにプッシュします
git-sync-tip = 同期: { $behind ->
        [0] プル
       *[other] { $behind }件をプル
    }してから{ $ahead ->
        [0] プッシュ
       *[other] { $ahead }件をプッシュ
    }
git-more = その他のGitコマンド
git-fetch = フェッチ
git-pull = プル
git-push = プッシュ
git-publish = ブランチを公開
git-switch-branch = ブランチを切り替え…
git-stage-all-changes = すべての変更をステージ
git-unstage-all = すべてのステージを解除
git-discard-all-changes = すべての変更を破棄…
git-amend = 最後のコミットを修正
git-undo-commit = 最後のコミットを取り消し
git-message-amend = メッセージ（空欄なら前回のものを使用）
git-message = メッセージ（Ctrl+Enterで{ $branch }にコミット）
git-commit = コミット
git-commit-all = すべてコミット
git-resolve-first = 先にマージの競合を解決してください
git-commit-all-tip = ステージされたものがないため、すべての変更をステージしてからコミットします
git-commit-tip = ステージされたものをコミットします（メッセージ内でCtrl+Enter）
git-no-changes = 変更はありません。
git-unstage-all-tip = すべてのステージを解除
git-stage-all-tip = すべての変更をステージ
git-discard-all-tip = すべての変更を破棄…
git-resolve-all-tip = すべて解決済みにする（ステージされます）
git-renamed-from = { $change }（{ $from }から）
git-unstage = ステージを解除
git-stage = ステージ
git-resolve-tip = 解決済みにする（ステージされます）
git-delete-untracked-tip = この追跡されていないファイルを削除…
git-discard-tip = 変更を破棄…
git-open-file = ファイルを開く
git-delete-file = ファイルを削除…
git-discard-changes = 変更を破棄…
git-and-more = ほか{ $count }件
git-is-deleted = { $path }は削除されています
git-nothing-to-commit = コミットするものがありません
git-write-message = 先にコミットのメッセージを入力してください
git-not-repo = このフォルダーはGitリポジトリではありません
git-not-in-repo = このファイルはフォルダーのGitリポジトリに含まれていません
git-staged-saved = 保存済みのファイルをステージしました。未保存の編集は含まれません。
git-no-changes-file = このファイルに変更はありません
git-next-change = 次の変更
git-previous-change = 前の変更

## The change peek: one change in the gutter, opened to compare it with the staged lines.

git-hunk-added = { $count }行を追加
git-hunk-deleted = { $count }行を削除
git-hunk-changed = { $count }行を変更
git-hunk-at = 変更 { $at } / { $count }
git-hunk-since-staged = { $what }（ステージ以降）
git-revert = 元に戻す
git-revert-tip = ステージされた行に戻します。Ctrl+Zで取り消せます。
git-stage-hunk-tip = この変更だけをステージします
git-did-stage-hunk = 変更をステージしました

## Preferences. The pages' names beside Appearance, AI Tools, Keyboard and About, which come
## from rivet-look.

page-editor = エディター
page-window = ウィンドウ
page-appearance-about = ライトまたはダーク、アクセント、文字サイズ、アイコン
page-editor-about = コードの見た目と、入力やインデントの動作
page-window-about = ウィンドウの表示内容と、最近使ったフォルダー
page-cloud-about = Burrowと、同期するもの
page-tools-about = AIアシスタントが使えるものと、確認するタイミング
page-plugins = プラグイン
page-plugins-about = プラグインがRivet Editに加えるものと、オンになっているもの
page-keyboard-about = キーとその操作
about-line = フォルダーとファイルのための軽量なコードエディターです。
prefs-icons = アイコン
prefs-icon-theme = アイコンテーマ
prefs-icons-rivet = Rivet独自
prefs-icons-desktop = デスクトップのアイコンテーマ
prefs-file-icons = ファイルとフォルダー
prefs-file-icons-typed = 種類別、カラー
prefs-file-icons-theme = アイコンテーマから
prefs-file-icons-hint = 種類別にすると、ファイルの種類ごとにアクセントに寄せた色付きのアイコンが付きます。
prefs-color-theme = カラーテーマ
prefs-code-colors = コードの色
prefs-code-colors-follow = アプリの色に従う
prefs-code-colors-hint = コードだけが変わり、タブやサイドバーは変わりません。
prefs-text = テキスト
prefs-font = フォント
prefs-font-system = システム（{ $font }）
prefs-size = サイズ
prefs-line-height = 行の高さ
prefs-line-height-tip = 1.00×はフォント本来の間隔、1.50×は半行分を追加します
prefs-formatting = フォーマット
prefs-format-on-save = 保存時にフォーマット
prefs-format-on-save-hint = 「プラグイン」ページの、ファイルの言語用フォーマッタープラグインを使います。
prefs-indentation = インデント
prefs-detect-indent = 各ファイルのインデントに従う
prefs-detect-indent-hint = 開いたファイルごとに、タブかスペースか、その幅を合わせます。
prefs-indent-with = それ以外のインデント
prefs-spaces = スペース
prefs-tabs = タブ
prefs-tab-size = タブのサイズ
prefs-suggestions = 候補とエラー
prefs-autocomplete = 入力中に候補を表示
prefs-autocomplete-hint = EnterまたはTabで候補を挿入し、Escで一覧を閉じます。
prefs-autocomplete-hint-keys = { $keys }でいつでも候補を表示できます。EnterまたはTabで挿入し、Escで一覧を閉じます。
prefs-lsp = 言語サーバーを使用
prefs-lsp-hint = 各言語のインストール済みサーバーで、エラーに下線を引き、より賢い候補を表示します。
prefs-keys = キー
prefs-vim = Vimキー
prefs-vim-hint = Normal、Insert、Visualモード。キーボードのページにすべてのキーが載っています。
prefs-layout = レイアウト
prefs-wrap = 長い行を折り返す
prefs-line-numbers = 行番号
prefs-show = 表示
prefs-menubar = メニューバー
prefs-menubar-hint = オフにすると、メニューは左上のメニューボタンに移ります。
prefs-menubar-hint-keys = オフにすると、メニューは左上のメニューボタンに移ります。{ $keys }でオン・オフを切り替えます。
prefs-sidebar = サイドバー（ファイル、検索、Git）
prefs-sidebar-hint = { $keys }で表示・非表示を切り替えます。
prefs-statusbar = ステータスバー
prefs-recent = 最近使ったフォルダーとファイル
prefs-recent-none = まだありません。
prefs-recent-count = スタートページに{ $count }件表示されます。
prefs-recent-clear = 一覧を消去
cloud-why = このコンピューターをBurrowとペアリングすると、どのコンピューターでもEditの設定を同じに保てます。
cloud-settings = ペアリングしたすべてのコンピューターで、Editの見た目、フォント、キーを同じに保ちます。

## The quick panel (Ctrl+Shift+P): each command's group, then its name.

quick-group-file = ファイル
quick-new-file-in-the-workspace = ワークスペースに新しいファイル…
quick-new-window = 新しいウィンドウ
quick-open-folder-by-path = パスでフォルダーを開く…
quick-open-file-by-path = パスでファイルを開く…
quick-close-tab = タブを閉じる
quick-group-go = 移動
quick-show-what-it-is-hover = 説明を表示（ホバー）
quick-back = 戻る
quick-forward = 進む
quick-group-edit = 編集
quick-group-view = 表示
quick-menu-bar = メニューバー
quick-group-theme = テーマ
quick-follow-system = システムに従う
quick-light = ライト
quick-dark = ダーク
quick-group-editor = エディター
quick-color-theme = カラーテーマ…
quick-change-language = 言語を変更…
quick-vim-keys = Vimキー
quick-format-on-save = 保存時にフォーマット
quick-indentation = インデント…
quick-convert-indentation-to-spaces = インデントをスペースに変換
quick-convert-indentation-to-tabs = インデントをタブに変換
quick-group-app = アプリ
quick-group-workspace = ワークスペース
quick-group-plugin = プラグイン
quick-group-git = Git
quick-sync-pull-then-push = 同期（プルしてからプッシュ）
quick-group-recent = 最近使った項目
quick-group-language = 言語
quick-group-tab-key = Tabキー
quick-group-width = 幅
quick-group-remote = リモート
quick-group-branch = ブランチ
quick-group-new = 新規
quick-open-recent = { $path }を開く
quick-indent-now-tabs = インデントをタブにしました
quick-indent-now-spaces = インデントをスペースにしました
quick-indent-matches = インデントはすでに一致しています
quick-git-busy = Gitはまだ処理中です。しばらくしてからもう一度お試しください。
quick-open-folder-first = 先にフォルダーを開いてください
quick-open-folder-first-keys = 先にフォルダーを開いてください ({ $keys })
quick-listing = フォルダーのファイルを一覧表示しています…
quick-files-none = 一致するファイルはありません
quick-files-hint = ファイルへ移動…
quick-commands-hint = コマンドまたはオプションを入力…
quick-commands-none = 一致するコマンドはありません
quick-follow-app-colors = アプリの色に従う
quick-themes-hint = エディターのカラーテーマを選択…
quick-themes-none = 一致するテーマはありません
quick-fixes-hint = クイックフィックスとリファクタリング
quick-nothing-matches = 一致するものはありません
quick-lang-auto = 自動検出（{ $language }）
quick-lang-plain = プレーンテキスト
quick-lang-hint = このファイルの表示形式…
quick-lang-none = 一致する言語はありません
quick-indent-spaces = スペースでインデント
quick-indent-tabs = タブでインデント
quick-tab-size = タブのサイズ: { $width }
quick-spaces = スペース: { $width }
quick-detect-tabs = ファイルから検出（タブ）
quick-detect-spaces = ファイルから検出（スペース{ $width }個）
quick-detect-none = ファイルから検出（まだインデントなし）
quick-indent-hint = このファイルのインデント…
quick-create-branch = ここにブランチ「{ $branch }」を作成
quick-branches-reading = ブランチを読み込んでいます…
quick-branches-none = 一致するブランチはありません。名前を入力すると作成できます。
quick-branches-hint = ブランチに切り替えるか、新しいブランチの名前を入力…
quick-line = { $line }行目
quick-line-hint = 行番号（1～{ $lines }）…
quick-line-none = 数字を入力してください
quick-as-workspace = ワークスペースとして
quick-as-workspace-new-window = 新しいウィンドウのワークスペースとして
quick-browse-file = 開くファイル…（パスを入力）
quick-browse-folder = 開くフォルダー…（パスを入力）
quick-browse-folder-new-window = 新しいウィンドウで開くフォルダー…（パスを入力）
quick-browse-none = ここに一致するものはありません

## The quick panel's key legend, as in "Up/Down choose · Enter open · Esc close". Each word
## follows its key and says what the key does; keep them short and lowercase.

legend-choose = 選択
legend-open = 開く
legend-close = 閉じる
legend-run = 実行
legend-preview = プレビュー
legend-choose-one = 選択
legend-keep-current = 現在のものを維持
legend-apply = 適用
legend-go-there = 移動
legend-switch = 切り替え
legend-go = 移動
legend-fill-in = 補完
legend-open-or-go-in = 開くか中に入る

## How long ago a branch last changed, in the branch list.

ago-now = たった今
ago-minutes = { $count }分前
ago-hours = { $count }時間前
ago-days = { $count }日前
ago-months = { $count }か月前
ago-years = { $count }年前

## A quick fix's kind, under its title. These follow the language server's own kinds.

fix-kind-quickfix = クイックフィックス
fix-kind-extract = 抽出
fix-kind-inline = インライン化
fix-kind-refactor = リファクタリング
fix-kind-organize-imports = インポートの整理
fix-kind-source = ソース

## AI Tools in Preferences: what AI assistants can do in Rivet Edit. Each tool's name, then a
## line about it.

tool-open_file = ファイルを開く
tool-open_file-about = テキストファイルのテキストを、スペースも含めてディスク上のとおりに返します。その一部をedit_apply_editに渡せます。
tool-apply_edit = 編集を適用
tool-apply_edit-about = ファイル内の完全一致するテキストを置換して保存します。
tool-save = ファイルを保存
tool-save-about = このテキストでファイル全体を書き込み、必要なフォルダーも作成します。

## The start page's two column headings, written in capitals like the sidebar's.

start-heading = 開始
start-recent-heading = 最近使った項目

## Odds and ends: Find's broken pattern, the language names that are words, the shell plugin.

find-bad-pattern = 有効な式ではありません
lang-config = 設定ファイル
lang-plain = プレーンテキスト
lang-text = テキスト
shell-no-recent-yet = 最近使ったフォルダーはまだありません: Rivet Editで開いてください
shell-no-recent = 最近使ったフォルダーはありません
shell-recent = 最近使ったフォルダー{ $count }個

## Why a file can't be opened, after "Couldn't open NAME:". Lowercase, as they continue a line.

open-too-big-to-read = 20MBを超えています
open-not-text = テキストファイルではありません
open-not-utf8 = UTF-8のテキストではありません
open-too-big = 8MBを超えており、現在のRivet Editでは開けません
open-too-long = 200,000行を超えており、現在のRivet Editでは開けません
trash-other-disk = ゴミ箱とは別のディスクにあります

## Vim keys: messages on the command line, as Vim says them.

vim-not-found = パターンが見つかりません: { $pattern }
vim-not-found-bare = パターンが見つかりません
vim-no-search = 前回の検索はありません
vim-substitutions = { $count }件を置換
vim-not-command = エディターのコマンドではありません: { $command }
vim-bad-pattern = 無効なパターン: { $pattern }

## A language server that couldn't help. $server is its program's name, as in rust-analyzer.

lsp-not-installed = { $server }はインストールされていません
lsp-start-failed = { $server }を起動できませんでした: { $error }
lsp-stopped = { $server }が停止しました
lsp-couldnt-start = { $server }を起動できませんでした
lsp-refused = { $server }は起動を拒否しました
