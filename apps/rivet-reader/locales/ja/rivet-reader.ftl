# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-reader --help, and what it prints. Keep the command, its options and FILE as they are; the descriptions are lined up after them by the program.

help-title = Rivet Reader: PDFやコミックを、スクロールまたは1ページずつ読む
help-usage = 使い方:
help-desktop-entry = Rivet Readerをアプリランチャーに追加（このユーザー用）
help-help = このヘルプ
help-version = バージョン
cli-added = { $path }を追加しました
help-open-empty = ドキュメントなしで開く: ドキュメントを開くか、ドロップします
help-open-file = PDF、コミック（cbz、cbr、cb7）または画像を開く
help-resume = ファイルは前回読んでいたページで開きます。

## Errors on the command line, after "rivet-reader: ". Clauses in lower case. $error is the system's reason.

error-no-program = このプログラムが見つかりません: { $error }
error-write = { $path }を書き込めません: { $error }
error-unknown-option = 不明なオプション{ $option }（--helpを参照）
error-window = ウィンドウを開けません: { $error }
error-settings = 設定を保存できません: { $error }

## The window title.

window-title = { $name } – Rivet Reader

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = ファイル
menu-edit = 編集
menu-view = 表示
menu-help = ヘルプ
menu-button = メニュー
menu-go = 移動
menu-copy = コピー
menu-dark-pages = ダークページ
menu-zoom = ズーム
dark-with-desktop = デスクトップに合わせる
dark-always = 常に
dark-never = しない
zoom-fit-width = 幅に合わせる
zoom-fit-page = ページに合わせる
zoom-percent = { $percent }%

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = 開く…
action-print = 印刷…
action-select_all = ページのテキストを選択
action-single_page = 1ページずつ
action-status_bar = ステータスバー
action-dark_pages = ダークページ
action-fit_width = 幅に合わせる
action-actual_size = 実際のサイズ
action-fit_page = ページに合わせる
action-rotate_right = 右に回転
action-rotate_left = 左に回転
action-menu_bar = メニューバーを表示
action-first_page = 最初のページ
action-last_page = 最後のページ
action-about = Rivet Readerについて

## Keyboard page and Quick Actions: groups of Rivet Reader's own, and keys that can't be changed.

group-zoom = ズーム
group-find = 検索
key-copy-the-selected-text = 選択したテキストをコピー
key-next-or-previous-match-in-the-find-box = 検索ボックスで次または前の一致
key-close-the-find-bar-or-clear-the-selection = 検索バーを閉じるか選択を解除
key-next-or-previous-page = 次または前のページ
key-scroll = スクロール
key-scroll-a-screen = 1画面分スクロール

## Quick Actions (Ctrl+Shift+P): commands, the outline's sections and pages.

quick-hint = コマンド、セクション、ページ番号を入力…
quick-empty = 一致するものはありません
quick-legend = Up/Down 選択   ·   Enter 実行   ·   Esc 閉じる
quick-go-to-page = { $page }ページへ移動
page-number = { $page }ページ

## The toolbar and status bar.

tip-sidebar = サイドバー
tip-open = ドキュメントを開く
tip-find = 検索
tip-dark-pages = ダークページ: 暗いページに明るい文字
tip-single-page = 1ページずつ: スクロールではなく1ページずつ表示
tip-rotate = 回転
tip-zoom-in = 拡大
tip-zoom-out = 縮小
page-field = ページ番号
page-of = / { $total }

## The find bar.

find-hint = ドキュメント内を検索
find-previous = 前へ
find-next = 次へ
find-match-case = 大文字と小文字を区別
find-match-case-tip = 大文字と小文字を区別する
find-not-found = 見つかりません
find-searching = { $total }ページ中{ $page }ページ目を検索中…
find-count = { $count }
find-count-searching = { $count }、検索中…
find-at = { $at }/{ $count }
find-at-searching = { $at }/{ $count }、検索中…
find-close = 閉じる（Esc）

## The sidebar.

side-pages = ページ
side-outline = 目次

## The pages.

pages-name = ページ
scroll-name = ドキュメント内の位置
opening = { $name }を開いています…
opening-stop = 中止
empty-title = ドキュメントが開かれていません
empty-line = PDFやコミックを開くか、ここにドロップしてください。
empty-open = 開く…
failed-title = { $name }を開けませんでした
no-pdfium-title = PDFiumがインストールされていません
no-pdfium-line = パッケージマネージャーでインストールするか、Rivet ManagerからRivet Readerを入手してください。

## Messages at the bottom for a few seconds. $error is why, from the system.

said-printed = プリンターに送信しました。
error-print = ドキュメントを印刷できませんでした。
error-link = リンクを開けませんでした。

## A locked PDF: the password window.

password-title = { $name }はロックされています
password-line = 開くにはパスワードを入力してください。
password-wrong = そのパスワードでは開けませんでした。もう一度お試しください。
password-open = 開く
password-field = パスワード

## Properties: a window of the document's details. Row names are narrow; keep them short.

props-title = プロパティ
props-file = ファイル
props-folder = フォルダー
props-doc-title = タイトル
props-author = 作成者
props-subject = サブタイトル
props-made-with = 作成ソフト
props-pdf-version = PDFバージョン
props-pages = ページ数
props-page-size = ページサイズ
props-page-size-value = { $width } × { $height } mm（{ $width_in } × { $height_in } in）
props-file-size = ファイルサイズ

## The file picker, and dropping a file on the window.

picker-open = ドキュメントを開く
picker-pictures = 画像
drop-to-open = ドロップして開く

## Preferences.

prefs-appearance-about = 色、スタイル、文字サイズ
prefs-keyboard-about = キーとその操作
prefs-general-about = Rivet Readerでのドキュメントの表示方法
prefs-pages = ページ
prefs-dark-pages = ダークページ
prefs-single = 1ページずつ表示
prefs-window = ウィンドウ
prefs-menubar = メニューバーを表示
prefs-statusbar = ステータスバーを表示
about-line = PDFやコミックを読む。

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = 標準入出力で AI アシスタントにツールを提供する
prefs-tools-about = AI アシスタントが使えるものと、確認するタイミング
tool-read_document = 文書の情報を読む
tool-read_document-about = 文書のページ数、タイトル、作成者と、各見出しのページ付きのアウトライン。
tool-read_pages = ページをテキストとして読む
tool-read_pages-about = PDFのページのテキスト。ウィンドウからコピーしたときと同じ内容です。
tool-search_document = 文書を検索
tool-search_document-about = PDF内の語句を探します。見つかった場所ごとに、ページと前後の語句を示します。
tool-list_recent = 最近の文書を一覧
tool-list_recent-about = 最近開いた文書を新しい順に、それぞれ最後に開いていたページとともに。
tool-open_document = Rivet Readerで文書を開く
tool-open_document-about = Rivet Readerのウィンドウで文書を表示します。ページの指定があればそのページ、なければ前回の続きから。
