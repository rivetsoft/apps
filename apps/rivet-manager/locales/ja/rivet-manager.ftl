# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The window's views, in the toolbar and the View menu.

view-apps = アプリ
view-plugins = プラグイン
view-doctor = ドクター
view-cloud = Burrow Bubble
view-settings = 設定
view-switch = 表示

## The menus. Buttons and menu items are Title Case in English.

menu-file = ファイル
menu-view = 表示
menu-help = ヘルプ
menu-button = メニュー

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page.

action-check_for_updates = アップデートを確認
action-update_all = すべて更新
action-preferences = 設定
action-introduction = はじめに
action-releases_page = リリースページ
action-about = Rivet Managerについて

## The Keyboard page: keys that can't be changed, in the introduction tour.

group-introduction = はじめに
key-next-step = 次のステップ
key-step-back = 前のステップ
key-skip-it = スキップ

## The toolbar and the status bar along the window's bottom.

search-apps = アプリを検索
doctor-check-again = 再確認
status-looking = Rivetsoftアプリを探しています…
status-check-failed = アップデートを確認できませんでした: { $error }
status-up-to-date = すべて最新です
status-pick-apps = 使いたいアプリを選んでください
status-updates-ready = { $count }件のアップデートがあります
status-checking = 確認しています…
status-checked = { $ago }に確認

## The Apps view.

apps-looking = インストール済みのものを確認しています…
filter-show = 表示
filter-all = すべて
filter-installed = インストール済み
filter-updates = アップデート
filter-updates-count = アップデート（{ $count }）
apps-check-tip = アップデートを確認 ({ $keys })
apps-update-all = すべて更新
apps-update = 更新
group-desktop = デスクトップ
group-installed = インストール済み
group-get-more = ほかのアプリ
group-coming-soon = 近日公開
group-build = ソースからビルド
group-utilities = ユーティリティ
# What each utility is, under its name on its card.
utility-fetch = このコンピューターの情報を、マスコットの Rivet と並べてターミナルに表示
utility-icons = アプリをそろいのアイコンタイルに。色はデスクトップに合わせます
utility-cursors = どのデスクトップでも使える Modern、Retro、Glass、Beige のカーソルテーマ
utility-build = Rivetsoft アプリの作成、実行、チェック、画像作成、バンドル、リリース
apps-no-match = 「{ $query }」に一致するアプリはありません
apps-none-installed = まだ何もインストールされていません。「すべて」からアプリを選んでください。
apps-desktop-elsewhere = Softcore と Rivet Shell は、Rivetsoft デスクトップのパッケージ、Rivet Mixtape、または rivet-tui で入手できます。

## An app's card: its "…" menu.

card-remove-welcome = Rivet Welcomeを削除
card-whats-new = 新機能
card-install-here = このコンピューターにインストール
card-allow-updates = アップデートを許可
card-keep-version = このバージョンを維持
card-remove = 削除…
card-more = { $app }のその他の操作
card-action = { $action }、{ $app }
card-icon = { $app }のアイコン

## An app's card: the tag after its name, when its version isn't from the channel the person picked.

tag-edge = Edge
tag-alpha = Alpha
tag-stable = Stable

## An app's card: the line under its description (left end), and the notes that replace it.

card-not-on-login = まだログイン画面にありません
card-login-other = ログイン画面は別の{ $app }を起動します
card-still-on-login = まだログイン画面にあります
card-remove-ask = { $app }を削除しますか？設定とファイルは残ります。
card-running-appimage = AppImageから実行中
card-running-from = { $folder }から実行中
card-left-alone = { $origin }、そのまま維持
card-updated-there = { $origin }、そちらで更新
card-shadows-package = システムのパッケージにもこのアプリがあります。そちらを使うには、このコピーを削除してください。
card-kept = このバージョンを維持中
card-kept-new = このバージョンを維持中 · { $version }が公開済み
card-new-out = { $version }が公開されました
card-newer = 最新リリースより新しいバージョン
card-built-here = このシステムでソースからビルド
card-interrupted = { $version }のインストールが完了しませんでした
card-released = { $day }公開 · { $size }
card-no-download = このシステム用のダウンロードはありません
card-not-released = 未公開

## An app's card: the version at the line's right end.

card-installed = インストール済み
card-available = 入手可能
edge-build-day = { $day }のビルド
month-short = { $month ->
    [1] 1月
    [2] 2月
    [3] 3月
    [4] 4月
    [5] 5月
    [6] 6月
    [7] 7月
    [8] 8月
    [9] 9月
    [10] 10月
    [11] 11月
   *[12] 12月
}
short-day = { $month }{ $day }日
short-day-year = { $year }年{ $month }{ $day }日

## An app's card: the buttons and lines along its bottom. Buttons share a card's width, so keep them short.

card-working = 処理しています…
card-cancel = キャンセル
card-remove-button = 削除
card-add-to-login = ログイン画面に追加
card-use-installed = インストール版を使う
card-take-off-login = ログイン画面から外す
card-settings = 設定
card-open = 開く
card-run-in-terminal = ターミナルで{ $program }を実行
card-choose-on-login = ログイン画面で{ $app }を選択
card-switch-to = { $version }に切り替え
card-update = 更新
card-update-to = { $version }に更新
card-install = インストール
card-reinstall = 再インストール
card-build-with = rivet-tui build { $id }でビルド
card-build-readme = 現在はソースからビルドしてください（READMEを参照）
card-using-it = 使用中

## Notes under a card after something happened. $app is the app's name; $error is why, as a clause in lower case.

note-installed = { $app } { $version }をインストールしました
note-installed-restart = { $app } { $version }をインストールしました（新しいバージョンを使うには開き直してください）
note-install-failed = { $app }をインストールできませんでした: { $error }
note-open-failed = { $app }を開けませんでした: { $error }
note-removed-settings = { $app }を削除しました（設定は残っています）
note-removed = { $app }を削除しました（設定とファイルは残っています）
note-remove-failed = { $app }を削除できませんでした: { $error }
note-welcome-removed = Rivet Welcomeを削除しました。設定はRivet Managerに引き継がれています。
note-welcome-failed = Rivet Welcomeを削除できませんでした: { $error }
note-on-login = { $app }がログイン画面に追加されました
note-off-login = { $app }がログイン画面から外れました
note-still-on-login = ログイン画面にはまだ{ $app }が表示されています: { $reason }。
note-kept = アップデートを再び許可するまで、{ $app }は{ $version }のままです
note-no-version = バージョンが示されていません
note-updates-again = { $app }は再び更新されます
note-keep-failed = { $app }をこのバージョンに維持できませんでした: { $error }
note-allow-failed = { $app }のアップデートを許可できませんでした: { $error }
note-picker-on = 他のアプリは再びRivet Filesでファイルを開き、保存します
note-picker-failed = Rivet Filesはファイル選択ウィンドウを設定できませんでした。Rivet Filesの設定の「システム」で試してください。

## The Plugins view

plugins-lead = プラグインは Rivet Notes、Edit、Files に機能を追加します。一度インストールすれば、そのプラグインが追加するすべてのアプリで使えます。オンにするまではオフのままです。
plugins-looking = プラグイン一覧を読み込んでいます…
plugins-here = インストール済み
plugins-none-here = プラグインはまだありません
plugins-in-list = プラグイン一覧
plugins-list-unread = プラグイン一覧は読み込まれるとここに表示されます
plugins-all-here = 一覧のプラグインはすべてインストール済みです
plugins-foot = Rivetsoft は一覧に載せる前に、すべてのプラグインとアップデートを確認しています。オンにしたプラグインはあなたの権限で動作します。
plugin-revoked = プラグイン一覧によってオフにされました: { $reason }
plugin-needs = { $what } が必要です
plugin-came-with = Rivet { $app } に付属
plugin-by-version = { $author } · { $version }
plugin-by = { $author }
plugin-install = インストール
plugin-remove = 削除
plugin-update = { $version } にアップデート
plugin-updated = { $name } を { $version } にアップデートしました。
plugin-installed = { $name } をインストールしました。使うにはオンにしてください。
plugin-installed-on = { $name } をインストールし、削除する前と同じくオンにしました。
plugin-removed = { $name } を削除しました。

## The Doctor view.

doctor-looking = アプリが使うものを確認しています…
doctor-all-here = インストール済みのアプリが使うものはすべて揃っています
doctor-missing = { $count }個の不足
doctor-to-fix = { $count }件の要修正
doctor-missing-to-fix = { $missing }、{ $problems }
doctor-line-missing = アプリはこれらがなくても動作します。インストールすると、下に記載の機能が追加されます。
doctor-line-problems = それぞれの対処方法を下に示します。
doctor-line-fine = アプリを追加でインストールすると、そのアプリが使うものがこのページに追加されます。
doctor-all-command = まとめてインストールするコマンド
doctor-unknown-system = Rivetはこのシステムのパッケージマネージャーを把握していないため、インストールするものを個別に示します。
doctor-install-again = 再インストール
doctor-add-to-login = ログイン画面に追加
doctor-use-installed = インストール版を使う
doctor-set-up-again = 再設定
doctor-copy-tip = ターミナルに貼り付けてください。そこでパスワードを求められます

## Settings: the pages down the sidebar, and the line under each page's title.

page-updates = アップデート
page-apps = アプリの保存場所
page-accounts = オンラインアカウント
page-updates-about = 受け取るバージョンと、Managerが確認するタイミング
page-appearance-about = Rivet Managerの見た目
page-apps-about = インストールしたアプリの保存場所
page-accounts-about = Rivetsoftのアプリで使えるアカウント
page-tools-about = AIアシスタントがRivetsoftアプリでできること
page-keyboard-about = キーとその操作

## Settings: Updates.

settings-tray = トレイ
settings-keep-in-tray = Rivet Managerをトレイに常駐
settings-tray-hint = サインイン時に起動し、アップデートがあるとドットを表示します。
settings-notify = アップデートがあるときに通知
settings-look-for = アップデートの確認
settings-only-at-sign-in = サインイン時のみ
settings-every-day = 毎日
settings-every-hours = { $count }時間ごと
settings-versions = バージョン
channel-stable = Stable
channel-alpha = Alpha
channel-edge = Edge
channel-stable-hint = 安定版がまだないアプリはアルファ版を受け取ります。
channel-alpha-hint = すべてのアプリのアルファ版を、公開と同時に受け取ります。
channel-edge-hint = 各アプリの最新のコードを毎晩ビルドしたものです。動かなくなることがあります。

## Settings: Where apps go.

settings-programs = プログラム
settings-programs-go = プログラムは{ $folder }に置かれ、各アプリはアプリランチャーに追加されます。
settings-not-on-path = ランチャーから開いてください。ターミナルはこのフォルダーを参照しません。
settings-others-left = パッケージやFlatpakなど、別の方法でインストールしたアプリはそちらに任せます。

## Settings: About.

about-line = Rivetsoftアプリをインストール、更新します。
about-intro = はじめにを表示
about-releases = リリースページを開く

## The introduction, shown the first time the window opens. Rivet, the mascot, says hello and shows
## the app in five short steps. Each heading has room for about 32 characters, each body for about 160.

intro-welcome-heading = こんにちは、Rivetです
intro-welcome-body = Rivet ManagerはRivetsoftアプリをインストールし、最新の状態に保ちます。簡単にご案内します。
intro-files-heading = インストールと更新
intro-files-body = 「アプリ」ページでアプリを選び、「インストール」を選びます。新しいバージョンが出ると、カードに「更新」が表示され、トレイアイコンでもお知らせします。
intro-docs-heading = ドクターに相談
intro-docs-body = システムのプログラムを1つか2つ追加すると、できることが増えるアプリもあります。「ドクター」ページには、足りないものと、それを追加するコマンドが表示されます。
intro-island-heading = Burrow Bubbleもお好みで
intro-island-body = Burrow Bubbleは自分でホストするサーバーで、どのコンピューターでもアプリを同じ状態に保てます。なくてもすべてのアプリは動作します。
intro-hello-heading = あとからいつでも
intro-hello-body = 「設定」には、トレイ、アップデート、外観があります。このツアーも「はじめにを表示」からいつでも見られます。
intro-skip = スキップ
intro-back = 戻る
intro-next = 次へ
intro-get-started = 始める

## The Burrow Bubble view.

cloud-why = Burrow Bubbleは自分でホストするサーバーです。このコンピューターをペアリングすると、どのデバイスでもアプリを同じ状態に保てます。
cloud-looking = 同期するアプリを探しています…
cloud-apps = アプリ
cloud-install-to-sync = 同期するには、「アプリ」ページでNotes、Calendar、Bookmarks、Edit、Terminalをインストールしてください。
cloud-update-app = ここでオン・オフを切り替えるには、{ $app }を更新して一度開いてください。
cloud-sync-settings = 設定を同期
cloud-sync-settings-hint = 外観、フォント、キー。オンにすると、サーバーにある設定を取り込みます。
cloud-switches-too = 各アプリにも同じスイッチがあります。開いているアプリは次回の同期で変更を反映します。
cloud-checking = サーバーを確認しています…
cloud-connected = 接続しました。
cloud-connected-as = { $person }として接続しました。
cloud-unreachable = { $unreachable }接続が戻ると、アプリは変更を送信します。
cloud-check-again = 再確認

## The tray icon: its tooltip, its menu and its notifications.

tray-looking = アップデートを確認しています…
tray-check-failed = アップデートを確認できませんでした: { $error }
tray-up-to-date = Rivetsoftアプリは最新です
tray-one-ready = アップデートがあります: { $apps }
tray-many-ready = { $count }件のアップデートがあります: { $apps }
tray-install-one = アップデートをインストール
tray-install-many = { $count }件のアップデートをインストール
tray-looking-menu = アップデートを確認しています…
tray-check = アップデートを確認
tray-open = Rivet Managerを開く
tray-quit = 終了
tray-updating = { $app }を更新しています…
notify-updated = 更新しました
notify-apps-updated = { $count }個のアプリを更新しました
notify-some-failed = 一部のアップデートをインストールできませんでした
notify-one-update = Rivetsoftアプリのアップデート
notify-many-updates = Rivetsoftアプリのアップデート: { $count }件
notify-open = 開く

## The command line: rivet-manager --help. Keep the commands and options as they are; the
## descriptions are lined up after them by the program.

help-title = Rivet Manager: Rivetsoftアプリのインストールと更新、新着をお知らせするトレイアイコン
help-usage = 使い方:
help-open = ウィンドウを開く（オンのときはトレイも）
help-tray =
    トレイアイコンのみ: 起動時と数時間ごとにアップデートを確認し、
    クリックするとウィンドウを開く
help-check = アップデートを確認して一覧表示（ある場合は終了コード2）
help-list = すべてのアプリと、インストール済み・公開済みのバージョン
help-install = 名前を指定してアプリをインストールまたは更新（files、notes、edit、…）
help-update = すべてのアップデートをインストール
help-remove = インストールしたアプリを削除（設定とファイルは残る）
help-remove-welcome = 名前変更前のRivet Welcomeが残っていれば削除
help-desktop-entry = Rivet Managerをアプリランチャーに追加（このユーザーのみ）
help-help = このヘルプ
help-version = バージョン
help-old-name = Rivet Managerの旧名rivet-welcomeでも起動できます。
help-where =
    アプリはあなた専用にインストールされます（パスワード不要）。プログラムは~/.local/binに、
    アプリはランチャーに、{ $url }のアーカイブからインストールされます。

## The command line: what the commands print. $app is an app's name.

cli-not-released = 未公開
cli-no-download = このシステム用のダウンロードなし
cli-mark-update = ← アップデート
cli-mark-update-kept = ← アップデート、このバージョンを維持中
cli-mark-kept = このバージョンを維持中
cli-running-from = { $version }（{ $path }から実行中）
cli-from = { $version }（{ $origin }: { $path }）
cli-list-line = { $id } { $title } インストール済み { $have } 公開 { $out }{ $mark }
cli-up-to-date = Rivetsoftアプリは最新です。
cli-no-app = rivet-manager: { $name }というアプリはありません（rivet-manager listを参照）
cli-nothing-to-update = 更新するものはありません。
cli-not-updated-here = { $app }: ここでは更新しません。{ $why }
cli-kept-waits = { $app }は{ $version }に維持されているため、アップデートは保留中です。
cli-not-released-yet = { $app }: 未公開
cli-no-download-build = { $app }: このシステム用のダウンロードはありません（rivet-tui buildでソースからビルドしてください）
cli-already-installed = { $app } { $version }はインストール済みです。
cli-installing = { $app } { $version }をインストールしています…
cli-installed = { $app } { $version }をインストールしました。
cli-remove-which = rivet-manager: 削除するアプリを指定してください（rivet-manager listを参照）
cli-install-which = rivet-manager: インストールするアプリを指定してください（rivet-manager listを参照）
cli-not-installed-here = { $app }: ここ（{ $folder }）にはインストールされていません
cli-removed = { $app }を削除しました。
cli-added = { $path }を追加しました
cli-no-welcome = 削除するRivet Welcomeはありません。
cli-welcome-removed = Rivet Welcomeを削除しました。設定はRivet Managerに引き継がれています。
cli-unknown-option = rivet-manager: 不明なオプション{ $option }（--helpを参照）
cli-already-open = Rivet Managerはすでに開いています。
cli-window-failed = rivet-manager: ウィンドウを開けませんでした: { $error }
cli-tray-running = Rivet Managerのトレイはすでに実行中です。
cli-tray-off = rivet-manager: トレイはオフになっています（ウィンドウの設定で変更できます）
cli-no-tray = rivet-manager: アイコンを表示するトレイがまだありません（パネルの起動時に表示されます）

## Errors from setting up the launcher entry and the tray's sign-in entry. Clauses in lower case, after "rivet-manager: ".

error-no-program = このプログラムが見つかりませんでした
error-settings = 設定を保存できませんでした：{ $error }
error-write = { $path }に書き込めませんでした: { $error }
error-remove = { $path }を削除できませんでした: { $error }
error-make = { $path }を作成できませんでした: { $error }

## The AI Tools page: what AI assistants can do through rivet-tui, one row per tool.

tool-list_apps = Rivetsoftアプリの一覧
tool-list_apps-about = Rivetsoftのすべてのアプリについて、インストール済みのものと各チャンネル（stable、alpha、edge）が提供するバージョン、アップデートの有無を示します。
tool-app_status = アプリの状態
tool-app_status-about = 1つのRivetsoftアプリについて、インストール済みのものとその場所、チャンネル、各チャンネルが提供するもの、アップデートの有無を示します。
tool-install_app = アプリをインストール
tool-install_app-about = Rivetsoftアプリをリリースからインストールします。インストール済みなら更新します。
tool-update_apps = アップデートをインストール
tool-update_apps-about = 1つのRivetsoftアプリのアップデートをインストールします。appを省略するとすべてのアプリが対象です。
tool-pin_app = アプリのバージョンを維持
tool-pin_app-about = Rivetsoftアプリを現在のバージョン、またはversionに維持し（ここにないバージョンなら先にインストール）、アップデートの対象から外します。unpin: trueで再び更新できるようにします。
tool-remove_app = アプリを削除
tool-remove_app-about = このコンピューターのユーザーがインストールしたRivetsoftアプリ（プログラム、ランチャーのエントリー、アイコン）を削除します。
tool-doctor = このコンピューターを確認
tool-doctor-about = インストール済みの各Rivetsoftアプリについて、ここにないプログラムやライブラリ（Rivet Cinemaのlibmpvなど）とそれぞれが追加する機能、さらにPATH、ログイン画面、ファイル選択ウィンドウ、トレイについて、このシステム用のインストールコマンドまたは対処方法を示します。
tool-list_plugins = プラグインの一覧
tool-list_plugins-about = Rivet Notes、Rivet Edit、Rivet Files のプラグイン: インストール済みのものやアプリに付属するもの、プラグイン一覧にあるもの。それぞれが追加するアプリ、バージョン、オンかどうか、アップデートがあるかどうか。
tool-install_plugin = プラグインをインストール
tool-install_plugin-about = プラグイン一覧からプラグインをインストールします。インストール済みならアップデートします。オンにするまではオフのままです。
tool-turn_plugin = プラグインをオン・オフ
tool-turn_plugin-about = インストール済みのプラグインを、それが追加するすべてのアプリでオンまたはオフにします。
tool-remove_plugin = プラグインを削除
tool-remove_plugin-about = その人がインストールしたプラグインを削除します。設定は残ります。

## Keyboard page groups of Rivet Manager's own.

group-help = ヘルプ

## Building from source

card-build-source = ソースからビルド…
card-download-instead = 代わりにダウンロード
card-builds = ソースからビルド
card-show-build = 表示
note-downloads = { $app }は次の更新からダウンロードします
note-build-failed = { $app }をビルドできませんでした：{ $error }
note-build-stopped = { $app }のビルドを停止しました
build-title = { $app }をソースからビルド
build-line = バージョン{ $version }をこのコンピューターでコンパイルします。時間がかかることがあります。
build-looking = 必要なものを確認しています…
build-need-rust = Rust { $version }以降
build-need-compiler = Cコンパイラー
build-found = あり
build-missing = なし
build-copy = コピー
build-keep = 更新もソースからビルドする
build-start = ビルド
build-meta = バージョン{ $version } · { $time } · 同時に{ $count }クレート
build-back = アプリに戻る
build-stop = ビルドを中止
build-done = { $app } { $version }をビルドしてインストールしました
build-stopped = ビルドを停止しました。コンパイル済みのものは次回のために残ります。
build-couldnt = { $app }をビルドできませんでした
build-again = 再試行
build-log = ログを開く
build-close-title = ビルドを停止して閉じますか？
build-close-line = Rivet Managerを閉じるとビルドが停止します。
build-close-yes = 停止して閉じる
build-close-no = ビルドを続ける
install-close-title = 完了したら閉じますか？
install-close-line = Rivet Managerはまだアプリをインストールまたは更新しています。完了すると閉じます。
install-close-yes = 完了したら閉じる
install-close-no = 開いたままにする
system-close-title = アップデートが完了したら閉じますか？
system-close-line = システムのアップデートはまだ実行中です。完了するとRivet Managerは閉じます。
system-close-yes = 完了したら閉じる
system-close-no = 開いたままにする
settings-source = ビルド
settings-build-source = アプリをソースからビルドする
settings-build-hint = ダウンロードより時間がかかり、Rust、Cコンパイラー、gitが必要です。
settings-build-files = ビルドファイル：{ $size }
settings-build-remove = 削除
tray-building = { $app }をビルドしています…

## System updates.

view-system = システム
system-update = 今すぐアップデート
system-check-again = もう一度確認
system-restart = 今すぐ再起動
system-updated = システムを更新しました。
system-looking = システムのアップデートを確認しています…
system-on-checked = { $system }、{ $ago }に確認
system-check-failed = システムのアップデートを確認できませんでした：{ $error }。
system-flatpak-check-failed = Flatpakのアップデートを確認できませんでした：{ $error }
settings-system = システムのアップデート
settings-system-other = このシステムは{ $updater }が更新します。
settings-system-open = { $updater }を開く
settings-system-open-failed = { $updater }を開けませんでした：{ $error }
settings-system-on = Rivet Managerでシステムを更新する
settings-system-mixtape = 1回のアップデートで、システムのパッケージ、Rivetデスクトップ、Flatpakアプリを更新します。
settings-system-through = アップデートは{ $program }を通して行われ、Flatpakアプリも一緒に更新されます。
settings-system-needs-packagekit = PackageKitが必要ですが、ここにはインストールされていません。
settings-system-image = このシステムはイメージ全体で更新されるため、Rivet Managerはアップデートをシステムに任せます。
settings-system-live = ライブセッションは更新されません。システムのアップデートはインストール後に始まります。
tray-system-ready = システムのアップデートがあります：{ $summary }
tray-system-update = システムをアップデート…
notify-system = システムのアップデートがあります
notify-system-update = アップデート
help-system = ウィンドウをシステム表示で開く
settings-in-shell = アップデートは Rivet Shell の設定で変更します。
settings-in-shell-open = 設定を開く
