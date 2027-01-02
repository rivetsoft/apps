# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Preferences, the window every app has

prefs-title = 設定
prefs-search = 設定を検索
prefs-search-short = 検索
prefs-no-pages = 一致するページはありません
prefs-page-keyboard = キーボード
prefs-page-about = 情報
prefs-page-appearance = 外観
prefs-page-general = 一般
prefs-page-ai-tools = AIツール

## The Appearance page

appearance-style = スタイル
appearance-desktop-colors = デスクトップの色
appearance-follow-desktop-colors = デスクトップの色に従う
appearance-colors = 色
appearance-light-or-dark = ライトまたはダーク
appearance-follow-system = システムに従う
appearance-light = ライト
appearance-dark = ダーク
appearance-accent = アクセント
appearance-text-size = 文字サイズ
appearance-text-like-desktop = デスクトップと同じ
appearance-text-small = 小
appearance-text-medium = 中
appearance-text-large = 大
appearance-desktop-in-charge = デスクトップの色が適用されています。ここで選ぶには「デスクトップの色に従う」をオフにしてください。
palette-from-shell = Rivet Shellの設定で選んだ色
palette-from-file = { $file }から
palette-matugen-refreshed = Rivetテンプレートを更新しました。matugenにはすでに登録されています。
palette-matugen-added = matugenにRivetテンプレートを追加しました。次にmatugenを実行すると、Rivetの色が変わります。
style-modern = モダン
style-retro = レトロ
style-glass = グラス
style-beige = エイジドベージュ
strength-calm = 控えめ
strength-loud = 派手
style-follow-desktop = デスクトップに従う
style-chosen-in-shell = デスクトップのスタイルは、Rivet Shellの設定の「外観」ページで選びます。
style-glass-everywhere = これらはグラスで表示されるRivetsoftのアプリに適用されます。
style-glow = ボタンを光らせる
style-glow-about = ポインターを重ねると、主なボタンはあなたのアクセントで、削除と取り除くは赤で光ります。
glass-clarity = 透明度
glass-blur = ぼかし
glass-tint = 色合い
glass-edge = 縁
glass-tint-neutral = ニュートラル
glass-tint-accent = アクセント
glass-tint-wallpaper = 壁紙
glass-see-through = リストと入力欄を透過
glass-sheen = 光沢
glass-sheen-about = パネルとポップアップの上部から柔らかな光を当てます。
glass-reduce = 透明度を下げる
glass-reduce-about = 縁と色合いを保ったまま、面をほぼ不透明にします。
glass-no-blur = ここではグラスはほぼ不透明になります。ウィンドウ背後のぼかしには、Softcore、Hyprland、niri 26.04以降、またはKWin 6.7以降が必要です。
accent-blue = 青
accent-green = 緑
accent-teal = ティール
accent-purple = 紫
accent-pink = ピンク
accent-yellow = 黄
accent-orange = オレンジ
accent-red = 赤
accent-gray = グレー

## About and AI Tools

about-version = バージョン{ $version }
about-publisher = 提供: Rivetsoft
about-source = ソースコード
tools-access = アクセス
tools-let-use = AIツールに{ $app }の使用を許可
tools-let-use-about = 接続したアシスタントは、ウィンドウが開いていても閉じていても、以下のツールを使えます。
tools-ask = 変更の前に確認
tools-ask-about = ツールが何かを変更したり、非公開の内容を読んだりする前に、AI アプリが確認します。
tools-tools = ツール
tools-reads = 読み取り
tools-asks-first = 事前に確認
tools-changes = 変更
tools-always-asks = 常に確認
tools-off-hint = ツールを選ぶには「AIツールに{ $app }の使用を許可」をオンにしてください。
tools-connect = AIアプリを接続
tools-copy = MCP設定をコピー
tools-copy-about = AIアプリのMCP設定に貼り付けてください。
tools-copy-this = このアプリ
tools-copy-all = Rivetsoftのアプリ
tools-copied = コピーしました。

## Dialogs and windows

dialog-cancel = キャンセル
dialog-keep = そのままにする
dialog-close = 閉じる
window-unroll = 展開
window-roll-up = 巻き上げ
window-restore = 元のサイズに戻す
window-maximize = 最大化
window-close = 閉じる
crash-closed = { $app }が予期せず終了しました
crash-problem = { $app }で問題が発生しました
crash-saved = レポートをこのコンピューターに保存しました。どこにも送信されていません。
crash-look-over = 名前、ファイルパス、アドレスは除外されていますが、共有する前に内容を確認してください。
crash-too-long = レポートがリンクには長すぎるため、コピーしました。Issueに貼り付けてください。
crash-copied = コピーしました
crash-copy = レポートをコピー
crash-open-folder = フォルダーを開く
crash-report = GitHubで報告
crash-report-tip = このレポートを記入した新しいIssueを開きます。確認してから送信してください

## The file picker Rivet shows when the desktop has none

chooser-open = 開く
chooser-choose-folder = フォルダーを選択
chooser-replace = 置き換え
chooser-save = 保存
chooser-own = デスクトップのファイル選択ウィンドウを使えないため、Rivet独自のものを表示しています。
chooser-up = 上へ
chooser-up-tip = このフォルダーを含むフォルダー
chooser-folder = フォルダー
chooser-reading = フォルダーを読み込んでいます…
chooser-empty = 選べるものがありません。上の階層へ移動するか、上にフォルダーを入力してください。
chooser-name = 名前
chooser-show = 表示
chooser-no-folder = { $path }にフォルダーはありません。
chooser-pick-file = 先にファイルを選んでください。
chooser-type-name = 先にファイル名を入力してください。
chooser-exists = { $name }はすでにあります。上書きするには「置き換え」を選んでください。
chooser-cant-read = { $path }を読み込めませんでした: { $error }。

## The Keyboard page and Quick Actions (Ctrl+Shift+P)

keys-search = キーを検索
keys-none-match = 一致するキーはありません
keys-reset-all = すべてリセット
keys-reset-all-title = すべてのキーをリセットしますか？
keys-reset-all-line = 変更したキーはすべて元に戻ります。
keys-press = 新しいキーを押してください
keys-no-key = キーなし
keys-add = キーを追加
keys-remove = キーを削除
keys-reset = リセット
keys-change = 変更
keys-used-by = すでに「{ $action }」で使われています。
keys-replace = 置き換え
keys-taken-by-desktop = このキーはデスクトップで使われています。
keys-needs-ctrl-or-alt = 入力中に誤って実行されないよう、CtrlかAltを加えてください。
keys-needs-shift = Shiftを加えてください。ターミナルのプログラムはCtrlと文字キーを使います。
keys-taken-by-softcore = このキーはSoftcoreで使われています。
keys-tip = { $tip }（{ $keys }）
quick-actions-hint = コマンドまたはオプションを入力…
quick-actions-none = 一致するコマンドはありません
quick-choose = 選択
quick-run = 実行
quick-close = 閉じる

## Keyboard page groups, the cards actions are on

group-go = 移動
group-window = ウィンドウ
group-view = 表示
group-edit = 編集
group-file = ファイル
group-tabs = タブ
group-panes = ペイン

## Standard actions: menu items and the Keyboard page's rows. Menu items in Title Case in English; use your language's convention.

action-quick_open = クイックオープン
action-quick_actions = クイックアクション
action-preferences = 設定
action-keyboard_shortcuts = キーボードショートカット
action-menu_bar = メニューバー
action-sidebar = サイドバー
action-full_screen = 全画面表示
action-zen = 集中モード
action-zoom_in = 拡大
action-zoom_out = 縮小
action-zoom_reset = 標準のサイズ
action-reload = 再読み込み
action-find = 検索
action-find_next = 次を検索
action-find_previous = 前を検索
action-replace = 置換
action-undo = 元に戻す
action-redo = やり直す
action-select_all = すべて選択
action-rename = 名前を変更
action-trash = ゴミ箱に移動
action-delete = 完全に削除
action-properties = プロパティ
action-new_window = 新しいウィンドウ
action-new_folder = 新しいフォルダー
action-open = 開く
action-open_folder = フォルダーを開く
action-save = 保存
action-save_as = 名前を付けて保存
action-save_all = すべて保存
action-close_window = ウィンドウを閉じる
action-quit = 終了
action-new_tab = 新しいタブ
action-close_tab = タブを閉じる
action-reopen_tab = 閉じたタブを開き直す
action-next_tab = 次のタブ
action-previous_tab = 前のタブ
action-move_tab_right = タブを右へ移動
action-move_tab_left = タブを左へ移動
action-new_pane = 新しいペイン
action-next_pane = 次のペイン
action-previous_pane = 前のペイン
action-close_pane = ペインを閉じる
action-move_pane_forward = ペインを前へ移動
action-move_pane_back = ペインを後ろへ移動
action-back = 戻る
action-forward = 進む
action-up = 親フォルダーを開く

## Small shared controls

move-up = 上へ移動
move-down = 下へ移動
remove = 削除
loading = 読み込み中
picked = { $choice }、選択済み
font-hint = フォント名を入力…
font-none = 一致するフォントはありません
toolbar-remove = ツールバーから削除
toolbar-reset = 既定に戻す
people-not-email = { $address }はメールアドレスではありません
tabs = タブ
tabs-unsaved = 変更は保存されていません
tabs-scroll-left = タブを左へスクロール
tabs-scroll-right = タブを右へスクロール
layout-tall = 縦長
layout-fat = 横長
layout-grid = グリッド
layout-side-by-side = 左右に並べる
layout-stacked = 上下に重ねる
layout-one = 1つずつ
search-clear = 検索をクリア
status-dismiss = 閉じる
status-undo = 元に戻す
list-collapse = 折りたたむ
list-expand = 展開
clip-cut = 切り取り
clip-copy = コピー
clip-copied = コピーしました
clip-paste = 貼り付け
clip-select-all = すべて選択

decor-left = 左
decor-right = 右
decor-center = 中央
decor-look-boxes = ボックス
decor-look-circles = 円
decor-look-pill = ピル
decor-look-lights = 信号
decor-look-glyphs = 記号のみ
decor-look-bevels = ベベル
decor-compact = コンパクト
decor-normal = 標準
decor-tall = 高め
decor-unfocused-dim = 薄く
decor-unfocused-hide = ボタンを隠す
decor-unfocused-same = フォーカス時と同じ
decor-float = フロート
decor-tile = 列に戻す
window-minimize = 最小化
