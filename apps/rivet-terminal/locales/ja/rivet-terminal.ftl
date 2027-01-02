# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Command line

help =
    Rivet Terminal: タブと分割ペインを備えた、デスクトップの色に合わせたターミナル

    使い方:
      rivet-terminal                    シェルでウィンドウを開く
      rivet-terminal -d, --directory DIR
                                        DIRで開始
      rivet-terminal -e PROGRAM [ARGS...]
                                        シェルの代わりにPROGRAMを実行（-e以降すべて）
      rivet-terminal --separate         実行中のRivet Terminalに加わらないウィンドウを開く
                                        （そのタブとペインはほかのウィンドウに移動できません）
      rivet-terminal mcp                標準入出力で AI アシスタントにツールを提供する
      rivet-terminal --install-desktop-entry
                                        Rivet Terminalをアプリランチャーに追加（このユーザー用）
      rivet-terminal -h, --help         このヘルプ
      rivet-terminal -V, --version      バージョン

    ウィンドウでは: Ctrl+Shift+Tで新しいタブ、Ctrl+Shift+Enterで新しいペイン、Ctrl+Shift+Pですべてのコマンド。
cli-added = { $path }を追加しました
cli-unknown = 不明なオプション{ $option }（--helpを参照）
error-find-program = このプログラムが見つかりません: { $error }
error-settings = 設定を保存できませんでした：{ $error }
error-write = { $path }を書き込めません: { $error }
error-window = ウィンドウを開けません: { $error }

## Tabs and panes

term-fallback = ターミナル
pane-name = ターミナル、ペイン{ $number }/{ $total }
program-ended = プログラムが終了しました
a-program = プログラム
move-pane = ペインを移動
move-pane-tip = ほかのペインにドラッグすると入れ替え、ウィンドウの外にドラッグすると移動します
select-first = 先にテキストを選択してください
layout-flash = レイアウト: { $name }
new-tab-tip = 新しいタブ（Ctrl+Shift+T）
layout-tip = レイアウト: { $name }（Ctrl+Shift+Lで次へ）
new-pane-tip = このペインの横に新しいペイン（Ctrl+Shift+Enter）
drop-to-paste = ドロップしてパスを貼り付け
sync-failed = 設定を同期できませんでした。
sync-fix = 設定…

## Menus

menu-menu = メニュー
menu-file = ファイル
menu-edit = 編集
menu-view = 表示
menu-help = ヘルプ
menu-layout = レイアウト
menu-find = 検索…
menu-usual-size = 標準のサイズ
menu-hide-menu-bar = メニューバーを隠す
menu-show-menu-bar = メニューバーを表示
menu-about = Rivet Terminalについて
menu-detach-pane = ペインを切り離す
menu-move-pane-to = ペインの移動先
menu-detach-tab = タブを切り離す
menu-move-tab-to = タブの移動先

## Find bar

find-hint = スクロールバック内を検索
find-none = なし
find-older-tip = 前へ（Enter）
find-newer-tip = 次へ（Shift+Enter）
find-close-tip = 閉じる（Esc）

## Questions before closing

close-pane-title = { $what }の実行中にこのペインを閉じますか？
close-pane-line = 実行中のものは停止されます。
close-tab-title = { $what }の実行中にこのタブを閉じますか？
close-tab-line = そのペインで実行中のものはすべて停止されます。
close-window-title = { $what }の実行中にこのウィンドウを閉じますか？
close-window-line = その中で実行中のものはすべて停止されます。
quit-title = { $what }の実行中に終了しますか？
quit-line = ウィンドウで実行中のものはすべて停止されます。
quit-line-all = すべてのウィンドウで実行中のものが停止されます。

## All Commands and the theme chooser

quick-group-go = 移動
quick-group-layout = レイアウト
quick-group-theme = テーマ
quick-group-app = アプリ
quick-move-pane-to = ペインを{ $name }に移動
quick-move-pane-forward = ペインを前に移動
quick-move-pane-back = ペインを後ろに移動
quick-copy-on-select = 選択時にコピー
quick-color-theme = カラーテーマ…
quick-follow-system = システムに合わせる
quick-light = ライト
quick-dark = ダーク
quick-hint = コマンドを実行…
quick-empty = 一致するコマンドはありません
quick-legend = Up/Down 選択   ·   Enter 実行   ·   Esc 閉じる
themes-hint = ターミナルのカラーテーマを選択…
themes-empty = 一致するテーマはありません
themes-legend = Up/Down プレビュー   ·   Enter 選択   ·   Esc 現在のまま
theme-follow-app = アプリの色に合わせる

## Keyboard page

group-tabs-and-panes = タブとペイン
group-text = テキスト
action-next_layout = 次のレイアウト
action-zoom_pane = ペインを拡大
action-copy = コピー
action-paste = 貼り付け
action-find = スクロールバック内を検索
action-clear_scrollback = スクロールバックを消去
action-scroll_line_up = 1行上にスクロール
action-scroll_line_down = 1行下にスクロール
action-scroll_page_up = 1ページ上にスクロール
action-scroll_page_down = 1ページ下にスクロール
action-scroll_top = 先頭までスクロール
action-scroll_bottom = 末尾までスクロール
action-zoom_in = 文字を大きく
action-zoom_out = 文字を小さく
action-zoom_reset = 標準の文字サイズ
action-quick_actions = すべてのコマンド
action-color_theme = カラーテーマ…
key-open-a-link = リンクを開く
keys-ctrl-click = Ctrl+クリック
key-select-a-word-a-line = 単語 / 行を選択
keys-double-triple-click = ダブル / トリプルクリック

## Preferences

prefs-terminal = ターミナル
prefs-behavior = 動作
prefs-appearance-about = 色、スタイル、文字サイズ
prefs-terminal-about = ターミナルの色、フォント、カーソル
prefs-behavior-about = 新しいタブで実行するもの、スクロールバック、閉じるとき
prefs-cloud-about = あなたのBurrowと、同期する内容
prefs-keyboard-about = キーとその操作
section-window = ウィンドウ
menu-bar = メニューバー
menu-bar-hint = 隠すと、メニューはメニューボタンにまとめられます。Ctrl+Shift+Mで表示/非表示を切り替えます。
section-colors = 色
color-theme = カラーテーマ
follow-app-colors = アプリの色に合わせる
themes-dark = ダーク
themes-light = ライト
bold-bright = 太字を明るい色で表示
section-text = テキスト
font = フォント
font-system = システム（{ $name }）
size = サイズ
padding = 周囲の余白
cursor = カーソル
cursor-block = ブロック
cursor-beam = 縦線
cursor-underline = 下線
section-starting = 起動
run = 実行
login-shell-hint = ログインシェル
run-hint = 空欄ならログインシェルを実行します。新しいタブとペインは今いるフォルダーで開始します。
section-scrollback = スクロールバック
lines-kept = 保持する行数
lines-hint = これから開くタブとペインに適用されます。
section-selecting = 選択とベル
copy-on-select = 選択したらすぐにテキストをコピー
flash-bell = ベルでペインを点滅
section-closing = 閉じるとき
confirm-close = プログラムの実行中に閉じる前に確認
confirm-close-hint = シェル以外のもの（エディター、ビルド、ssh…）が実行中のときだけです。
cloud-why = このコンピューターをBurrowとペアリングすると、Terminalの設定をすべてのコンピューターでそろえられます。
cloud-settings = Terminalの見た目、フォント、キーをペアリングしたすべてのコンピューターでそろえます。
keys-plain-ctrl = Ctrl+文字キーはターミナル内のプログラムに送られるため、Terminal自身のキーはCtrl+Shiftを使います。
about-line = タブと分割ペインを備えた、Rivetsoftアプリの見た目のターミナル。
about-emulation = ターミナルエミュレーションはalacritty_terminal（Apache-2.0）によるものです。

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = AI アシスタントが使えるものと、確認するタイミング
tool-list_sessions = 開いているターミナルを一覧
tool-list_sessions-about = Rivet Terminal で開いているターミナルを、番号、ウィンドウ、タブ、フォルダー、実行中のものとともに表示します。
tool-read_output = ターミナルの出力を読む
tool-read_output-about = ターミナルの最後の行を読みます。スクロールして見えなくなった部分も含みます。
tool-run_command = 新しいタブでコマンドを実行
tool-run_command-about = Rivet Terminal で新しいタブを開き、ユーザーのシェルで見える形でコマンドを実行します。
