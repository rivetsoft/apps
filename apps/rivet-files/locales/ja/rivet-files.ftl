# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Preferences pages: the sidebar names, each page's title and the line under it.

prefs-views = 表示
prefs-behavior = 動作
prefs-menu = メニュー
prefs-modules = モジュール
prefs-system = システム
prefs-plugins = プラグイン
prefs-menu-title = メニューとツールバー
prefs-appearance-about = Rivet Filesの見た目: スタイル、色、アイコン、フォント
prefs-views-about = フォルダー内のファイルの表示方法
prefs-behavior-about = クリック、削除、キーボードの動作
prefs-menu-about = メニューバーの表示と、ツールバーのボタン
prefs-modules-about = オン・オフを切り替えられる追加ツール
prefs-system-about = デスクトップやターミナルとRivet Filesの連携
prefs-ai-tools-about = AIアシスタントが使えるものと、確認するタイミング
prefs-plugins-about = プラグインが Rivet Files に追加するものと、オンになっているもの
prefs-keyboard-about = キーとその操作

## Messages after an action: short lines in the status bar.

flash-opening = 「{ $name }」を開いています…
flash-restore-to-open = 開くには、項目をゴミ箱から元に戻してください。
flash-cut = { $count }個の項目を切り取りました。移動するには貼り付けてください。
flash-copied = { $count }個の項目をコピーしました。コピーするには貼り付けてください。
flash-undo = 元に戻す: { $what }
flash-redo = やり直す: { $what }
flash-nothing-to-undo = 元に戻す操作はありません
flash-nothing-to-redo = やり直す操作はありません
flash-bookmarked = 「{ $name }」をブックマークしました
flash-location-copied = 場所をコピーしました
flash-safe-to-remove = { $name }を安全に取り外せます
flash-window-failed = ウィンドウを開けませんでした: { $error }
flash-vim-keys-on = Vimキーがオンです。/で検索するか、設定の「動作」でオフにしてください
flash-menu-bar-hidden = メニューバーを非表示にしました。
flash-menu-bar-hidden-key = メニューバーを非表示にしました。{ $key }で再表示できます。
flash-desktop-colors = デスクトップの色が変わりました。Rivetにも適用されています。

## Names for new items, before the person renames them.

new-folder-name = 無題のフォルダー
new-file-name = 無題のドキュメント

## Error windows: a title, and a line saying what happened.

error-open-title = 開けませんでした
error-open-file-title = ファイルを開けませんでした
error-open-edit-title = Rivet Editを開けませんでした
error-open-diskjockey-title = Rivet Disk Jockeyを開けませんでした
error-open-longshot-title = Rivet Long Shotを開けませんでした
error-terminal-title = ターミナルを開けませんでした
error-eject-title = 取り出せませんでした
error-run-title = 実行できませんでした
error-undo-rename-title = 名前の変更を元に戻せません
error-gone = { $path }はもう存在しません。
error-eject = { $name }は使用中か、マウント解除の権限がありません。
error-already-exists = 「{ $name }」はすでに存在します。

## Status bar

status-vim-visual = -- VISUAL --

## The menu bar. Menu names are short; the bar is narrow.

menu-file = ファイル
menu-edit = 編集
menu-view = 表示
menu-go = 移動
menu-bookmarks = ブックマーク
menu-help = ヘルプ
menu-empty-trash = ゴミ箱を空にする
menu-undo-what = 元に戻す: { $what }
menu-redo-what = やり直す: { $what }
menu-cut = 切り取り
menu-copy = コピー
menu-paste = 貼り付け
menu-bulk-rename = 一括で名前を変更…
menu-restore = 元に戻す
menu-thumbnails = 画像のサムネイル
menu-sort = 並べ替え
menu-connect-to-server = サーバーに接続…
menu-about = Rivet Filesについて
menu-leave-zen = 集中モードを終了
menu-show-menu-bar = メニューバーを表示
menu-customize-toolbar = ツールバーのカスタマイズ…
menu-reset-toolbar = ツールバーをリセット
menu-edit-location = 場所を編集
menu-open-in-new-tab = 新しいタブで開く
menu-open = 開く
menu-rename-bookmark = 名前を変更…
menu-remove-bookmark = 削除
menu-unmount = マウント解除
menu-open-in-diskjockey = Rivet Disk Jockeyで開く

## Sorting, in the View menu and the column headers' menu.

sort-by-name = 名前順
sort-by-size = サイズ順
sort-by-type = 種類順
sort-by-modified = 更新日時順
sort-reversed = 逆順
sort-folders-first = フォルダーを先に表示

## What an action undoes, after "Undo" or "Redo" in the Edit menu and the status bar.
## $count is the number of items; $name is a file's name.

undo-copy = { $count ->
    [1] コピー
   *[other] コピー（{ $count }個の項目）
}
undo-move = { $count ->
    [1] 移動
   *[other] 移動（{ $count }個の項目）
}
undo-trash = { $count ->
    [1] ゴミ箱に移動
   *[other] ゴミ箱に移動（{ $count }個の項目）
}
undo-restore = { $count ->
    [1] 復元
   *[other] 復元（{ $count }個の項目）
}
undo-rename = { $count ->
    [1] 名前の変更
   *[other] 名前の変更（{ $count }個の項目）
}
undo-rename-to = 「{ $name }」への名前の変更
undo-create = 「{ $name }」の作成

## What an action did, shown in the status bar with an Undo button.
## $count is the number of items; $name is the file's name when there is one.

done-copied = { $count ->
    [1] 「{ $name }」をコピーしました。
   *[other] { $count }個の項目をコピーしました。
}
done-moved = { $count ->
    [1] 「{ $name }」を移動しました。
   *[other] { $count }個の項目を移動しました。
}
done-trashed = { $count ->
    [1] 「{ $name }」をゴミ箱に移動しました。
   *[other] { $count }個の項目をゴミ箱に移動しました。
}
done-restored = { $count ->
    [1] 「{ $name }」を復元しました。
   *[other] { $count }個の項目を復元しました。
}
done-renamed-many = { $count }個の項目の名前を変更しました。
done-renamed = 「{ $name }」に名前を変更しました。

## Window buttons, for screen readers.

window-minimize = 最小化
window-restore = 元のサイズに戻す
window-maximize = 最大化
window-close = 閉じる

## Tooltips on the toolbar and status bar buttons.

tip-back = 戻る
tip-forward = 進む
tip-up = 親フォルダーを開く
tip-type-location = 場所を入力
tip-search = 検索
tip-icon-view = アイコン表示
tip-list-view = リスト表示
tip-compact-view = コンパクト表示
tip-column-view = カラム表示
tip-show-hidden = 隠しファイルを表示
tip-sidebar = サイドバーの表示・非表示
tip-peek = Peekパネルの表示・非表示
tip-filters = フィルター
tip-menu = メニュー
tip-menu-key = メニュー（{ $key }でメニューバーを再表示）
tip-new-tab = 新しいタブ
tip-show-places = 場所を表示
tip-show-tree = フォルダーツリーを表示
tip-hide-sidebar = サイドバーを非表示 (F9)
tip-show-sidebar = サイドバーを表示 (F9)
tip-hide-peek = Peekパネルを非表示 (F11)
tip-show-peek = Peekパネルを表示 (F11)
tip-zoom-out = 縮小
tip-zoom-in = 拡大
tip-eject = 取り出し

## For screen readers.

a11y-toolbar = ツールバー
a11y-zoom = ズーム
a11y-disk-full = { $percent }%使用

## The location bar and search.

location-hint = パスを入力（例: /home、~/Documents）
error-location-title = 場所が見つかりません
error-location = 「{ $location }」は存在しません。
search-hint = このフォルダーを絞り込み
search-tip = Enterでサブフォルダーも検索します
search-subfolders = サブフォルダーを検索
crumb-search = { $folder }で「{ $query }」を検索

## The status bar at the bottom of the window.

status-searching = 検索しています… { $count }件
status-items = { $count }個の項目
status-folder-selected = 「{ $name }」を選択中（{ $count }個の項目）
status-file-selected = 「{ $name }」を選択中（{ $size }）
status-folders-selected = { $count }個のフォルダーを選択中
status-items-selected = { $count }個の項目を選択中（{ $size }）
status-folders-and-items-selected = { $folders }個のフォルダーと、ほか{ $count }個の項目を選択中（{ $size }）
status-op = 「{ $name }」を{ $verb }中…
status-op-count = 「{ $name }」を{ $verb }中…（{ $at } / { $total }）

## The sidebar.

sidebar-my-computer = マイコンピューター
sidebar-bookmarks = ブックマーク
sidebar-devices = デバイス
sidebar-network = ネットワーク
sidebar-places = 場所
sidebar-folders = フォルダー

## Places: names of folders and locations. The user folders (Desktop, Documents…) show their real names when they have one.

place-home = ホーム
place-file-system = ファイルシステム
place-recent = 最近使用したファイル
place-trash = ゴミ箱
place-network = ネットワーク
place-network-tip = マウントされたネットワーク共有
place-desktop = デスクトップ
place-documents = ドキュメント
place-music = ミュージック
place-pictures = ピクチャ
place-videos = ビデオ
place-downloads = ダウンロード
place-host-files = ホストのシステムファイル
place-host-files-tip = Flatpakのコピーではなく、コンピューター本体のシステムフォルダー

## Buttons used in several windows.

button-create = 作成
button-rename = 名前を変更
button-open = 開く
button-remove = 削除
button-delete-permanently = 完全に削除
button-move-to-trash = ゴミ箱に移動

## The Compress window: makes an archive (zip, tar…) of the selected items.

compress-title = 圧縮
compress-what = { $count ->
    [1] 「{ $name }」のアーカイブを作成
   *[other] { $count }個の項目のアーカイブを作成
}
compress-name = アーカイブ名
compress-format = 形式
compress-not-installed = このシステムにはインストールされていません

## Rename and New Folder / New Document windows.

rename-title = 名前を変更
new-folder-title = 新しいフォルダー
new-document-title = 新しいドキュメント
new-in-folder = 「{ $folder }」内
new-folder-hint = フォルダー名
new-file-hint = ファイル名
new-problem-slash = 名前に「/」は使えません。
new-problem-dots = その名前はシステムで使われています。
new-problem-exists = 「{ $name }」はここにすでに存在します。
new-hidden-note = ドットで始まるため、隠しファイルになります。
error-invalid-name-title = 無効な名前
error-name-slash = 名前に「/」は使えません。
error-name-empty-or-slash = 名前は空にできず、「/」も使えません。
error-name-used-title = 名前はすでに使われています
error-name-used-folder = 「{ $name }」はこのフォルダーにすでに存在します。
error-rename-title = 名前を変更できませんでした
error-could-not-rename-title = 名前を変更できませんでした
error-rename = 「{ $name }」に名前を変更できませんでした: { $error }。
error-create-title = 作成できませんでした
error-create = 「{ $name }」を作成できませんでした: { $error }。
error-permissions-title = アクセス権を変更できませんでした
error-file-picker-title = ファイル選択ウィンドウを変更できませんでした
error-command-title = rivet-filesコマンドを作成できませんでした

## Confirmations.

empty-trash-title = ゴミ箱を空にしますか？
empty-trash-line = { $count }個の項目が完全に削除されます。この操作は元に戻せません。
close-title = 中止して閉じますか？
close-yes = 中止して閉じる
close-no = 続ける
close-line = { $action }が完了していません。閉じると途中で中止されます。
bookmark-rename-title = ブックマークの名前を変更
bookmark-rename-hint = 名前

## The Delete window.

delete-title = { $count ->
    [1] 「{ $name }」を削除しますか？
   *[other] { $count }個の項目を削除しますか？
}
delete-summary = { $kind ->
    [folders] { $folders }個のフォルダー
    [files] { $files }個のファイル
   *[both] { $folders }個のフォルダー、{ $files }個のファイル
} · { $size }
delete-size-at-least = { $size }以上
delete-more = …ほか{ $count }個
delete-trash-line = ゴミ箱に移動すれば元に戻せます。完全に削除すると元に戻せません。
delete-permanent-line = これらは完全に削除されます。この操作は元に戻せません。

## The Open With window.

open-with-title = { $count ->
    [1] 「{ $name }」を開く
   *[other] { $count }個のファイルを開く
}
open-with-search = アプリケーションを検索
open-with-none = 一致するアプリケーションはありません
open-with-recommended = おすすめ
open-with-other = その他のアプリケーション
open-with-default = 既定
open-with-remember = この種類のファイルには常にこれを使う
open-with-show-recommended = おすすめのみ表示
open-with-show-all = すべてのアプリケーションを表示
flash-default-app = { $kind }の既定のアプリが{ $app }になりました

## The Properties window.

props-title = プロパティ
props-summary-folder = { $kind } · { $count }個の項目 · { $size }
props-summary-file = { $kind } · { $size }
props-basic = 基本
props-permissions = アクセス権
props-general = 概要
props-type = 種類
props-contents-label = 内容
props-contents = { $count }個の項目、{ $size }
props-contents-more = { $count }個の項目、{ $size }以上
props-counting = 数えています…
props-size = サイズ
props-bytes = { $count }バイト
props-link-to = リンク先
props-location = 場所
props-dates = 日時
props-modified = 更新日時
props-created = 作成日時
props-last-opened = 最終アクセス
props-ownership = 所有者
props-owner = 所有者
props-group = グループ
props-others = その他
props-access = アクセス
props-read = 読み取り
props-write = 書き込み
props-open = 開く
props-run = 実行

## Preferences: Appearance.

prefs-style = スタイル
prefs-desktop-colors = デスクトップの色
prefs-follow-desktop-colors = デスクトップの色に従う
prefs-no-color-file = デスクトップの色ファイルが見つかりません
prefs-add-matugen = matugenにテンプレートを追加
prefs-add-matugen-tip = Rivetsoftアプリの色が壁紙に合わせて変わるようになります。
prefs-matugen-failed = matugenの設定を更新できませんでした: { $error }
prefs-copy-template = テンプレートをコピー
prefs-copy-template-tip = matugenテンプレートのテキストをコピー
prefs-template-copied = テンプレートをコピーしました。
prefs-colors = 色
prefs-light-or-dark = ライトまたはダーク
prefs-follow-system = システムに従う
prefs-light = ライト
prefs-dark = ダーク
prefs-mode = モード
prefs-mode-standard = 標準
prefs-mode-terminal = ターミナル
prefs-nerd-font-hint = ターミナル風のアイコンを使うには、Nerd Fontをインストールするか、等幅フォントとして選んでください。
prefs-accent = アクセント
prefs-icons = アイコン
prefs-icon-theme = アイコンテーマ
prefs-system-named = システム（{ $name }）
prefs-rivet-icons = Rivet独自
prefs-rivet-icons-tip = デスクトップの色で表示されるRivetのアイコン
prefs-icon-color = アイコンの色
prefs-typography = 文字
prefs-font = フォント
prefs-mono-font = 等幅フォント
prefs-text-size = 文字サイズ
prefs-use-system-size = システムのサイズを使う
prefs-window = ウィンドウ
prefs-title-bar = タイトルバー
prefs-title-bar-system = システム
prefs-title-bar-app = アプリ
prefs-toolbar = ツールバー
prefs-status-bar = ステータスバー
prefs-sidebar = サイドバー
prefs-peek-panel = Peekパネル
prefs-top = 上
prefs-bottom = 下
prefs-left = 左
prefs-right = 右
prefs-off = オフ

## Preferences: Views and Behavior.

prefs-folders = フォルダー
prefs-default-view = 既定の表示
prefs-show-hidden = 隠しファイルを表示
prefs-folders-first = フォルダーをファイルより先に並べる
prefs-show-thumbnails = 画像のサムネイルを表示
prefs-sidebar-icons = サイドバーのアイコン
prefs-small = 小
prefs-medium = 中
prefs-large = 大
prefs-opening-deleting = 開くと削除
prefs-single-click = シングルクリックで項目を開く
prefs-confirm-trash = ゴミ箱に移動する前に確認
prefs-keyboard-card = キーボード
prefs-vim-keys = Vimキー
prefs-show-keys = キーを表示
prefs-menu-bar = メニューバー
prefs-show-menu-bar = メニューバーを表示

## Preferences: Modules, extra tools that can be turned on or off.

module-bulk-rename = 一括で名前を変更
module-bulk-rename-about = 複数の項目の名前を一度に変更します。複数を選択してF2を押してください。
module-media = 変換とサイズ変更
module-media-about = 画像、ビデオ、音声を変換し、画像のサイズを変更します。ffmpegを使います。
module-media-missing = ffmpegが必要ですが、インストールされていません。ディストリビューションのパッケージから追加してください。
module-actions = カスタムアクション
module-actions-about = 右クリックメニューに独自のコマンドを追加します。1つにつき1つのファイルです。
module-actions-count = { $count }個のアクション: 右クリックメニューの独自のコマンド。
module-actions-folder = アクションフォルダーを開く
module-actions-example = サンプルを追加
module-actions-example-tip = コピーして書き換えられる小さなアクション: Make Executable

## Preferences: System. Each row is a narrow name, a status and buttons.

system-desktop = デスクトップ
system-launcher = アプリランチャー
system-added = 追加済み
system-not-added = 未追加
system-launcher-removed = アプリランチャーから削除しました。
system-update = 更新
system-update-tip = ランチャーがこのRivetのコピーを指すようにします
system-launcher-updated = ランチャーのエントリーを更新しました。
system-add = 追加
system-launcher-added = Rivetをアプリランチャーに追加しました。
system-default-manager = 既定のファイルマネージャー
system-another-app = 別のアプリ
system-another-app-named = 別のアプリ（{ $name }）
system-make-default = 既定にする
system-default-done = Rivetが既定のファイルマネージャーになりました。
system-terminal-command = ターミナルコマンド
system-this-account = このアカウント
system-everyone = 全ユーザー
system-link = リンク
system-linked = リンク済み
system-by-package = パッケージでインストール済み
system-other-copy = 別のコピーを指しています
system-not-linked = 未リンク
system-unlinked = { $path }を削除しました
system-needs-password = 管理者パスワードが必要です
system-no-password = パスワード不要
system-file-picker = ファイル選択ウィンドウ
system-open-save = 開く・保存ウィンドウ
system-stop-rivet = Rivetの使用をやめる
system-stop-rivet-tip = 以前のファイル選択ウィンドウに戻します
system-use-rivet = Rivetを使う
system-use-rivet-tip = 他のアプリがRivet Filesでファイルを開き、保存します
system-crash-reports = クラッシュレポート
system-crash-saved-here = このコンピューターに保存
system-crash-none = なし
system-crash-saved = { $count }件保存済み
system-show-latest = 最新を表示
system-open-folder = フォルダーを開く

## Preferences: About.

about-line = ファイルを整理して開きます。
about-icon-theme = 使用中のアイコンテーマ: { $name }

## Quick Actions (Ctrl+Shift+P): a searchable list of commands and options, under small group headings.

qa-hint = コマンドまたはオプションを入力…
qa-none = 一致するコマンドはありません
qa-footer = Up/Down 選択   ·   Enter 実行   ·   Esc 閉じる
qa-group-view = 表示
qa-group-sort = 並べ替え
qa-group-layout = レイアウト
qa-group-theme = テーマ
qa-group-rivet = Rivet
qa-group-go = 移動
qa-group-file = ファイル
qa-group-edit = 編集
qa-group-help = ヘルプ
qa-icon-view = アイコン表示
qa-list-view = リスト表示
qa-compact-view = コンパクト表示
qa-column-view = カラム表示
qa-show-hidden-files = 隠しファイルを表示
qa-picture-thumbnails = 画像のサムネイル
qa-sidebar = サイドバー
qa-folder-tree-in-the-sidebar = サイドバーにフォルダーツリー
qa-peek = Peek
qa-status-bar = ステータスバー
qa-menu-bar = メニューバー
qa-split-view = 分割表示
qa-other-pane = もう一方のペイン
qa-zen-mode = 集中モード
qa-terminal-mode = ターミナルモード
qa-filters = フィルター
qa-reload = 再読み込み
qa-zoom-in = 拡大
qa-zoom-out = 縮小
qa-usual-size = 標準のサイズ
qa-reversed-order = 逆順
qa-folders-first = フォルダーを先に表示
qa-sidebar-on-the-right = サイドバーを右に
qa-peek-on-the-left = Peekを左に
qa-toolbar-at-the-bottom = ツールバーを下に
qa-status-bar-at-the-top = ステータスバーを上に
qa-app-title-bar = アプリのタイトルバー
qa-follow-system = システムに従う
qa-light = ライト
qa-dark = ダーク
qa-preferences = 設定
qa-quick-open = クイックオープン
qa-back = 戻る
qa-forward = 進む
qa-open-parent = 親フォルダーを開く
qa-home = ホーム
qa-file-system = ファイルシステム
qa-recent = 最近使用したファイル
qa-trash = ゴミ箱
qa-network = ネットワーク
qa-connect-to-server = サーバーに接続
qa-type-a-location = 場所を入力
qa-search-for-files = ファイルを検索
qa-create-new-folder = 新しいフォルダーを作成
qa-create-new-document = 新しいドキュメントを作成
qa-new-window = 新しいウィンドウ
qa-new-tab = 新しいタブ
qa-close-tab = タブを閉じる
qa-open-in-terminal = ターミナルで開く
qa-properties = プロパティ
qa-add-to-bookmarks = ブックマークに追加
qa-undo = 元に戻す
qa-redo = やり直す
qa-select-all = すべて選択
qa-copy-location = 場所をコピー
qa-move-to-trash = ゴミ箱に移動
qa-empty-trash = ゴミ箱を空にする
qa-keyboard-shortcuts = キーボードショートカット
qa-about-rivet-files = Rivet Filesについて
qa-close-window = ウィンドウを閉じる
qa-sort-by-name = 名前で並べ替え
qa-sort-by-size = サイズで並べ替え
qa-sort-by-type = 種類で並べ替え
qa-sort-by-modification-date = 更新日時で並べ替え
qa-bulk-rename = 一括で名前を変更
qa-rename = 名前を変更

## The file list.

a11y-folder = フォルダー
a11y-files = ファイル
trash-restore-selected = 選択した項目を元に戻す
empty-cant-open = このフォルダーを開けません
empty-trash = ゴミ箱は空です
empty-network = マウントされたネットワークの場所はありません
empty-searching = 検索しています…
empty-search = 一致するファイルはありません
empty-filter = フィルターに一致する項目はありません
empty-folder = フォルダーは空です
column-name = 名前
column-size = サイズ
column-type = 種類
column-original-location = 元の場所
column-deleted = 削除日時
column-location = 場所
column-modified = 更新日時

## The right-click menu on files and folders.

menu-open-in-edit = Rivet Editで開く
menu-open-with-app = { $app }で開く
menu-open-in-longshot = Rivet Long Shotで開く
menu-run = 実行
menu-open-with = このアプリで開く
menu-other-app = その他のアプリケーション…
menu-extract-here = ここに展開
menu-open-in-vice = Rivet Viceで開く
menu-convert = 変換…
menu-resize = サイズ変更…
menu-compress = 圧縮…
menu-copy-to-pane = もう一方のペインにコピー
menu-move-to-pane = もう一方のペインに移動
menu-paste-into = フォルダーに貼り付け
menu-open-containing = 保存先のフォルダーを開く
menu-empty-document = 空のドキュメント
error-run-action-title = 「{ $name }」を実行できませんでした

## Peek: the panel beside the files with a preview and details of the selected item.
## Row labels in its cards are narrow; keep them short.

peek-title = Peek
peek-nothing = 項目を選択すると詳細を表示します
peek-play-video = ビデオを再生
peek-folder = フォルダー
peek-summary-items = { $kind } · { $count }個の項目
peek-summary-size = { $kind } · { $size }
peek-contents = { $folders }個のフォルダー、{ $files }個のファイル
    { $inside }
peek-inside = 中に{ $count }個の項目、{ $size }
peek-inside-more = 中に{ $count }個の項目、{ $size }以上
peek-counting-items = { $count }個の項目、数えています…
peek-opens-with = 開くアプリ
peek-deleted-from = 削除元
peek-picture = 画像
peek-video = ビデオ
peek-audio = 音声
peek-text = テキスト
peek-document = 文書
peek-details = 詳細
peek-read-write = 読み取りと書き込み
peek-read-only = 読み取りのみ
peek-write-only = 書き込みのみ
peek-no-access = アクセス不可
peek-owner-can = 所有者
peek-others-can = その他
peek-mode = モード
peek-mode-runs = { $mode }、プログラムとして実行可能
peek-disk = ディスク
peek-space-used = 使用量
peek-free-of = { $total }中{ $free }空き
peek-resize = プレビューのサイズを変更
sidebar-width = サイドバーの幅
peek-width = Peek の幅
peek-resize-tip = ドラッグでプレビューのサイズを変更 · ダブルクリックでリセット
peek-open-folder = フォルダーを開く
peek-open-with = { $app }で開く
peek-other-app = 別のアプリケーションで開く
peek-other-app-tip = 別のアプリケーションで開く…
peek-pause = 一時停止
peek-play = 再生
peek-play-muted = 再生（ミュート）
peek-position = 再生位置
peek-today = 今日 { $time }
peek-yesterday = 昨日 { $time }
peek-date-time = { $date }（{ $weekday }） { $time }
peek-many-title = { $count }個の項目を選択中
peek-many-summary = { $kind ->
    [folders] { $folders }個のフォルダー
    [files] { $files }個のファイル
    [both] { $folders }個のフォルダー、{ $files }個のファイル
   *[none] {""}
}
peek-size-files-only = { $size }
    ファイルのみ
peek-kinds = 種類
peek-newest = 最新
peek-oldest = 最古
peek-selection = 選択
tip-trash-origin = 元の場所: { $folder }
    削除日時: { $date }
drag-copy = { $count ->
    [1] + { $name }をコピー
   *[other] + { $count }個の項目をコピー
}
drag-move = { $count ->
    [1] { $name }を移動
   *[other] { $count }個の項目を移動
}

## Zen Mode: the window shows only the files; the toolbar and sidebar slide in from an edge.

zen-hint = 集中モード · { $toolbar ->
    [left] 左
    [right] 右
    [top] 上
   *[bottom] 下
}端に移動するとツールバーを表示
zen-hint-both = 集中モード · { $toolbar ->
    [left] 左
    [right] 右
    [top] 上
   *[bottom] 下
}端でツールバー、{ $sidebar ->
    [left] 左
    [right] 右
    [top] 上
   *[bottom] 下
}端でサイドバーを表示
zen-hint-open = { $key }で任意のフォルダーを開く
zen-hint-leave = { $key }で終了

## Quick Open (Ctrl+P): jump to a folder by typing part of its name.

spot-hint = フォルダーに移動…（またはパスを入力: /、~）
spot-none = 一致するフォルダーはありません
spot-footer = Up/Down 選択   ·   Enter 開く   ·   Tab 補完   ·   Esc 閉じる
spot-trash = 削除した項目
spot-recent = 最近使用したファイル

## The Network page and Connect to Server. $server is a server's name.

net-not-ready = 接続しましたが、フォルダーはまだ使用できません。
net-shares-on = { $server }の共有
net-all-servers = すべてのサーバー
net-refresh = 更新
net-shares = 共有
net-no-shares = このサーバーには表示できる共有フォルダーがありません。
net-shared-folder = 共有フォルダー
net-on-this-network = このネットワーク上
net-looking = サーバーを探しています…
net-none-found = サーバーが見つかりません。「サーバーに接続…」でアドレスを入力してください。
net-kind-smb = ファイル共有 (SMB)
net-kind-sftp = リモートログイン (SFTP)
net-connected = 接続済み
net-disconnect = 切断
net-nothing-connected = まだ何も接続されていません。
net-disconnected = 切断しました
net-disconnect-failed = 切断できませんでした
net-log-in-to = { $server }にログイン
net-connect-title = サーバーに接続
net-needs-login = このサーバーにはユーザー名とパスワードが必要です。
net-address-example = 例: smb://nas.local/share、sftp://server、ftp://host、dav://host/path
net-address = サーバーのアドレス
net-guest = ゲストとして接続（パスワードなし）
net-user = ユーザー名
net-domain = ドメイン（省略可）
net-password = パスワード
net-connect = 接続
net-bad-address = アドレスはsmb://、sftp://、ftp://、dav://のいずれかで始めてください
net-looking-at = { $server }を確認しています…
net-connecting = { $server }に接続しています…
tip-close-esc = 閉じる (Esc)

## Filters: show only some files in a folder, by type, name and date.

filters-show = フィルターを表示
filters-strip = { $scope } — { $rule }
filters-strip-instead = { $scope } — { $rule }（{ $others }の代わり）
filters-turn-off = オフにする
filters-turn-off-tip = このフィルターをオフにします（設定は保持されます）
filters-edit = 編集
filters-hidden = { $count }個を非表示
filters-no-folder = フィルターをかけるにはフォルダーを開いてください。
filters-global = 全体
filters-this-folder = このフォルダー
filters-this-folder-below = このフォルダーと下位
filters-folder-below = 「{ $name }」と下位
filters-global-tip = 全体: 独自のフィルターがないすべてのフォルダー
filters-this-folder-tip = このフォルダー: 「{ $name }」のみ
filters-below-tip = このフォルダーと下位: 「{ $name }」とその中のすべてのフォルダー
filters-in-use-here = ここで使用中
filters-in-use = 使用中: { $name }
filters-parent-tip = 上位のフォルダーに設定されたフィルターです。クリックして編集します
filters-use = これらのフィルターを使う
filters-on = オン
filters-type = 種類
filters-name = 名前
filters-modified = 更新日時
filters-types-note = 選んだ種類のみ表示されます
filters-contains = 含む
filters-excludes = 除外
filters-includes = パターン
filters-excludes-hint = 非表示にする名前…
filters-contains-hint = 表示する名前…
filters-reset = リセット
filters-reset-tip = このフィルターを削除
filters-note = 一度に使われるフィルターは1つだけです。フォルダー独自のフィルターが最優先で、次に上位のフォルダーのもの、最後に全体のフィルターが使われます。
filter-type-folders = フォルダー
filter-type-pictures = 画像
filter-type-videos = ビデオ
filter-type-audio = 音声
filter-type-documents = ドキュメント
filter-type-archives = アーカイブ
filter-type-text = コードとテキスト
filter-type-other = その他
filter-date-any = すべての期間
filter-date-today = 今日
filter-date-week = 過去1週間
filter-date-month = 過去1か月
filter-date-year = 過去1年
filter-date-older = 1年以上前
filter-name-contains = 名前に「{ $text }」を含む
filter-name-excludes = 名前に「{ $text }」を含まない
filter-name-includes = { $text }に一致する名前
filter-date-summary = { $range ->
    [today] 今日
    [week] 過去1週間
    [month] 過去1か月
    [year] 過去1年
    [older] 1年以上前
   *[any] すべての期間
}
filter-everything = すべて

## Bulk Rename: renames several items at once, with a preview.

bulk-title = { $count }個の項目の名前を変更
bulk-preview = プレビュー
bulk-mode-insert = 挿入 / 上書き
bulk-mode-date = 日付 / 時刻
bulk-mode-number = 連番
bulk-mode-remove = 文字を削除
bulk-mode-replace = 検索と置換
bulk-mode-case = 大文字 / 小文字
bulk-text = テキスト
bulk-position = 位置
bulk-mode = モード
bulk-format = 形式
bulk-date-of = 日付の元
bulk-start-at = 開始番号
bulk-text-between = 間の文字
bulk-number-goes = 番号の位置
bulk-remove = 削除
bulk-starting-at = 開始位置
bulk-find = 検索
bulk-replace-with = 置換後
bulk-change-to = 変換後
bulk-apply-to = 対象
bulk-hint-text-to-insert = 挿入するテキスト
bulk-hint-between = 例: “ - ”、“_”
bulk-hint-text-to-look-for = 検索するテキスト
bulk-hint-leave-empty-to-remove-it = 空にすると削除します
bulk-start = 先頭
bulk-end = 末尾
bulk-insert = 挿入
bulk-overwrite = 上書き
bulk-last-modified = 最終更新日時
bulk-now = 現在
bulk-before-the-name = 名前の前
bulk-after-the-name = 名前の後
bulk-lowercase = 小文字
bulk-uppercase = 大文字
bulk-title-case = 単語の先頭を大文字
bulk-sentence-case = 文頭のみ大文字
bulk-name = 名前
bulk-extension = 拡張子
bulk-name-and-extension = 名前と拡張子
bulk-characters-suffix = 文字
bulk-from = から
bulk-step = 増分
bulk-digits = 桁
bulk-match-case = 大文字と小文字を区別
bulk-problems = { $count }個の名前を変更できません。{ $problem }
bulk-changes = { $total }個中{ $count }個の名前が変わります
bulk-done = { $count }個の項目の名前を変更しました
bulk-failed-title = 一部の項目の名前を変更できませんでした
bulk-problem-empty = 名前が空です
bulk-problem-slash = 名前に「/」は使えません
bulk-problem-invalid = 無効な名前です
bulk-problem-same = 他の項目と同じ名前です
bulk-problem-exists = この名前のファイルはすでに存在します
bulk-kept-as = { $path }: { $error }（{ $temp }として保持）

## Convert and Resize (with ffmpeg).

convert-title = { $count ->
    [1] 「{ $name }」を変換
   *[other] { $count }個のファイルを変換
}
convert-to = 変換先
convert-quality = 品質
media-originals = 元のファイル
media-keep = 残す
convert-replace = 置き換える
convert-replace-note = 変換が終わったものから元のファイルをゴミ箱に移動します。
convert-note = 元のファイルの隣に.{ $ext }として保存
convert-button = 変換
resize-one = 「{ $name }」のサイズを変更
resize-many = { $count }枚の画像のサイズを変更
resize-by = 変更方法
resize-percentage = パーセント
resize-fit = 枠に収める
resize-scale = 倍率
resize-box = 枠
resize-overwrite = 上書きする
resize-note-replace = 画像はその場で上書きされます
resize-note-copies = 新しいコピーの名前にはサイズが付きます
resize-button = サイズ変更

## The file picker: the Open and Save window Rivet Files shows for other apps.

picker-name = 名前
picker-all-files = すべてのファイル
picker-open-folder = フォルダーを開く
picker-use-name = この名前を使う
picker-choose-files = 1つ以上のファイルを選んでください
picker-choose-file = ファイルを選んでください
picker-files-selected = { $count }個のファイルを選択中
picker-save-into = { $count }個のファイルを「{ $folder }」に保存
picker-folder = フォルダー: { $folder }
picker-replace-one = 「{ $name }」を置き換えますか？
picker-replace-one-body = この名前のファイルはすでに存在します。置き換えると内容が上書きされます。
picker-replace-many = { $count }個のファイルを置き換えますか？
picker-replace-many-body = { $names }などはすでに存在します。置き換えると内容が上書きされます。
picker-replace = 置き換え
picker-select = 選択
picker-save = 保存
picker-title-folder = フォルダーを選択
picker-title-open-files = ファイルを開く
picker-title-open-file = ファイルを開く
picker-title-save-file = ファイルを保存
picker-title-save-files = ファイルを保存
column-no-permission = 権限がありません
column-unreadable = 読み込めません

## Toolbar buttons, as the toolbar editor in Preferences names them.

tool-item-back = 戻る
tool-item-forward = 進む
tool-item-up = 親フォルダー
tool-item-reload = 再読み込み
tool-item-home = ホーム
tool-item-computer = ファイルシステム
tool-item-editlocation = 場所を入力
tool-item-pathbar = ロケーションバー
tool-item-search = 検索
tool-item-viewicons = アイコン表示
tool-item-viewlist = リスト表示
tool-item-viewcompact = コンパクト表示
tool-item-viewcolumns = カラム表示
tool-item-newfolder = 新しいフォルダー
tool-item-newtab = 新しいタブ
tool-item-terminal = ターミナルで開く
tool-item-showhidden = 隠しファイルを表示
tool-item-trash = ゴミ箱
tool-item-properties = プロパティ
tool-item-bookmark = このフォルダーをブックマーク
tool-item-sidebar = サイドバーの表示・非表示
tool-item-peek = Peekパネルの表示・非表示
tool-item-filters = フィルター
tool-item-separator = 間隔
tool-item-flexspace = 可変スペース
tool-item-menu = メニュー（メニューバーが非表示のとき）
icon-color-primary = プライマリ
icon-color-secondary = セカンダリ
icon-color-tertiary = ターシャリ

## What a running action is doing, in the status bar: "Copying “photo.jpg”…".

op-copy = コピー
op-move = 移動
op-trash = ゴミ箱に移動
op-delete = 削除
op-restore = 復元
op-emptytrash = 消去
op-compress = 圧縮
op-extract = 展開
op-convert = 変換
op-resize = サイズ変更
op-error-copy-into-itself = フォルダーをそれ自体の中にコピーすることはできません
op-error-move-into-itself = フォルダーをそれ自体の中に移動することはできません
op-error-cancelled = キャンセルしました
op-error-no-restore-info = 復元情報がありません
copy-suffix = {" "}(コピー)
copy-suffix-n = {" "}(コピー { $n })

## Errors from connecting to network places.

net-error-no-gio = gioを使用できません: { $error }
net-error-network-timeout = ネットワークが時間内に応答しませんでした。
net-share-on = { $server }の{ $share }
net-error-login-loop = サーバーがログインを繰り返し求めています。ユーザー名とパスワードを確認してください。
net-error-connect = 接続できませんでした。
net-error-server-timeout = サーバーが時間内に応答しませんでした。
net-error-disconnect = 切断できませんでした（まだ使用中ではありませんか？）

## Making Rivet Files the file picker (Preferences, System).

picker-unavailable-flatpak = Flatpak内では使用できません
picker-unavailable-system = ポータルの場所はシステムが決めています
picker-error-path = Rivetのパスにスペースか引用符が含まれており、セッションバスから起動できません。ターミナルコマンドをリンクするか（設定 → システム）、Rivetを単純なパスに移動してください。
picker-error-link = { $path }はリンクです。そのファイルが生成される場所でファイル選択ウィンドウを設定してください
convert-mp3-sound-only = MP3（音声のみ）
media-error-start = ffmpegを起動できませんでした: { $error }
media-error-trash = 変換しましたが、元のファイルをゴミ箱に移動できませんでした: { $error }
media-error-picture = 読み込める画像ではありません: { $error }
vice-not-installed = Rivet Viceはインストールされていません
vice-error-start = Rivet Viceを起動できませんでした: { $error }

## Tabs and folders.

tab-search = 検索: { $query }
folder-error-permission = このフォルダーを表示する権限がありません。
folder-error-gone = このフォルダーはもう存在しません。
folder-error-other = このフォルダーを開けませんでした: { $error }

## Adding Rivet Files to the desktop (Preferences, System).

desktop-error-no-exe = このプログラム自体の場所が見つかりませんでした。
desktop-error-default = 既定のアプリケーションの一覧を更新できませんでした。
desktop-error-real-file = { $path }は実際のプログラムファイル（おそらくパッケージのもの）のため、変更しませんでした。
desktop-error-real-file-short = 実際のプログラムファイルのため、変更しませんでした。
desktop-linked = rivet-filesコマンドはこのビルドを開くようになりました（{ $path }）。
desktop-linked-everyone = rivet-filesコマンドは全ユーザーでこのビルドを開くようになりました（{ $path }）。
desktop-error-password-command = パスワードの入力がキャンセルされたか、使用できません。代わりにターミナルで次を実行できます（クリップボードにコピー済みです）:

    { $command }
desktop-error-password = パスワードの入力がキャンセルされたか、使用できません。
desktop-dev-launcher = ランチャーのエントリー
desktop-dev-picker = ファイル選択ウィンドウ

## AI Tools in Preferences: what AI assistants can do in Rivet Files. Each tool's name, then a line about it.

tool-list = フォルダーの内容を一覧表示
tool-list-about = フォルダーの内容をフォルダーから順に示します。各項目の名前、種類（フォルダー、ファイル、リンク）、バイト単位のサイズ、最終更新日時、ファイルの種類です。
tool-move = 移動または名前を変更
tool-move-about = ファイルやフォルダーを別のフォルダーに移動するか、新しいパスに移動して名前を変更します。
tool-copy = コピー
tool-copy-about = ファイル、またはフォルダーとその中身すべてを、別のフォルダーまたは新しいパスにコピーします。
tool-trash = ゴミ箱に移動
tool-trash-about = ファイルやフォルダーをゴミ箱に移動します。Rivet Filesや他のファイルマネージャーから元に戻せます。
tool-open_with = アプリで開く
tool-open_with-about = ファイルを開けるアプリを、既定のものから順にIDとともに一覧表示します。アプリを指定すると、そのアプリでファイルを開きます。

## The command line: rivet-files --help, and messages it prints. Keep option names (--home), the command name and MODE, FOLDER, FILE, SECS, DIR as they are.

cli-help = Rivet Files { $version }: 友だちも欲しがるファイルマネージャー

    使い方: rivet-files [OPTIONS] [FOLDER]
           rivet-files mcp

    FOLDERを指定しないと、Rivetは最後にいた場所を開きます。パス、~、file:// URLを指定するとそのフォルダーを開きます。
    `rivet-files mcp`は、AIアシスタントにファイルの一覧表示、移動、コピー、ゴミ箱への移動、開く操作のツールを
    標準入出力（MCP）で提供します。ウィンドウは開きません。mcpという名前のフォルダーを開くには、rivet-files ./mcpを使ってください。
cli-options = オプション:
cli-opt-help = このヘルプを表示して終了
cli-opt-version = バージョンを表示して終了
cli-opt-home = ホームフォルダーを開く
cli-opt-view = icons、list、compact、columnsのいずれかの表示で起動
cli-opt-tree = サイドバーをフォルダーツリーとして表示
cli-opt-hide-menubar = メニューバーを非表示にして起動
cli-opt-decorations = デスクトップのタイトルバーを使う
cli-opt-no-decorations = Rivet独自のタイトルバーを使う
cli-opt-csd = --no-decorationsと同じ
cli-opt-screenshot = ウィンドウの画像を保存して終了
    （--screenshot=FILE.pngも使えます）
cli-opt-measure = ウィンドウを開き、SECS秒後に終了（既定は15）
cli-opt-bench = ウィンドウなしでフォルダーの読み込み時間を計測して終了
cli-opt-export-icons = ロゴのアイコンを書き出して終了（既定: data/icons）
cli-opt-install-desktop-entry = Rivetをアプリランチャーに追加して終了
cli-opt-file-picker = Rivetを他のアプリが使うファイル選択ウィンドウにする、やめる、現在のものを表示する
cli-opt-portal = ファイル選択サービスを実行（セッションバスが起動します）
cli-opt-pick = 標準入力から読んだ要求に対して選択ウィンドウを1つ表示
cli-picker-on = Rivetがファイル選択ウィンドウになりました。
cli-picker-off = Rivetはファイル選択ウィンドウではなくなりました。
cli-picker-status = ファイル選択ウィンドウ: { $app }
cli-picker-status-other = ファイル選択ウィンドウ: 別のアプリ
cli-picker-status-unavailable = ファイル選択ウィンドウ: 使用不可（{ $why }）
cli-picker-unknown = 不明な選択肢「{ $choice }」: on、off、statusのいずれかを使ってください
cli-installed = { $path }をインストールしました
cli-install-failed = デスクトップエントリーをインストールできませんでした: { $error }

## Keyboard actions: menu items and rows on the Keyboard page.

action-new_folder = 新しいフォルダーを作成
action-new_document = 新しいドキュメントを作成
action-preview = プレビュー
action-open_in_terminal = ターミナルで開く
action-add_bookmark = ブックマークに追加
action-copy_location = 場所をコピー
action-rename = 名前を変更…
action-view_icons = アイコン
action-view_list = リスト
action-view_compact = コンパクト
action-view_columns = カラム
action-hidden_files = 隠しファイルを表示
action-peek = Peek
action-status_bar = ステータスバー
action-split_view = 分割表示
action-next_pane = もう一方のペイン
action-terminal_mode = ターミナルモード
action-filters = フィルター
action-home = ホーム
action-location = 場所…
action-find = ファイルを検索…

## Keyboard page: groups, and keys that can't be changed.

group-vim-keys = Vimキー
key-step-through-the-preview = プレビューを順に表示
key-copy-cut-paste = コピー / 切り取り / 貼り付け
key-clear-the-selection = 選択を解除
key-move-between-items = 項目間を移動
key-extend-the-selection = 選択範囲を広げる
key-first-last-item = 最初 / 最後の項目
key-open = 開く
key-complete-the-suggested-folder = 候補のフォルダーを補完
key-search-subfolders-too-from-the-search-box = 検索ボックスからサブフォルダーも検索
key-go-to-a-tab = タブに移動
key-open-the-menus-on-the-panel = パネルのメニューを開く
key-move-down-up = 下 / 上へ移動
key-left-right-in-the-list-parent-open = 左 / 右（リストでは親フォルダー / 開く）
key-parent-folder-open = 親フォルダー / 開く
key-counts-move-5-go-to-item-10 = 回数指定: 5つ移動、10番目の項目へ移動
key-visual-select-as-you-move-esc-ends = ビジュアル: 移動しながら選択（Escで終了）
key-copy = コピー
key-cut = 切り取り
key-paste = 貼り付け
key-rename = 名前を変更
key-move-to-trash = ゴミ箱に移動
key-hidden-files = 隠しファイル
key-back-forward = 戻る / 進む
key-search-this-folder = このフォルダーを検索
key-quick-actions = クイックアクション
key-home = ホーム
keys-arrows = 矢印キー
keys-alt-1-to-alt-9 = Alt+1～Alt+9
keys-d-d-or-x = d dまたはx
keys-or-z-h = .またはz h
error-some-items-title = 一部の項目を処理できませんでした
