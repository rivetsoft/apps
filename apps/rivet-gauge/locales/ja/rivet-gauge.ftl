# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

help-title = Rivet Gauge: コンピューターが何で忙しいかを見て、重いものを終了します
help-usage = 使い方:
help-open = ウィンドウを開く
help-screenshot = サンプルデータでウィンドウを描いて保存する
help-desktop-entry = このユーザーのアプランチャーに Rivet Gauge を追加する
help-mcp = 標準入出力で AI アシスタントにツールを提供する
help-version = バージョンを表示する
help-pages =
    ウィンドウには 4 つのページがあります: プロセス (並べ替え、検索、終了、一時停止、優先度の変更。
    リストまたはツリー)、リソース (直近 1 分のプロセッサー、メモリ、ディスク、ネットワーク、グラフィックス)、
    ファイルシステム (それぞれの容量)、スタートアップアプリ。
cli-added = { $path } を追加しました
error-unknown-option = 不明なオプション { $option }
heading-this-computer = このコンピューター
section-processes = プロセス
section-resources = リソース
section-file-systems = ファイルシステム
section-startup = スタートアップアプリ
menu-file = ファイル
menu-edit = 編集
menu-view = 表示
menu-process = プロセス
menu-help = ヘルプ
menu-priority = 優先度
priority-very-high = 非常に高い
priority-high = 高い
priority-normal = 普通
priority-low = 低い
priority-very-low = 非常に低い
tip-show-sidebar = サイドバーを表示
tip-hide-sidebar = サイドバーを隠す
tip-menu = メニュー
tip-end = 選んだプロセスに終了を求める
tip-tree = 各プロセスを起動元の下に表示
tip-properties = 選んだプロセスの詳細と開いているファイル
button-end-process = プロセスを終了
find-a-process = プロセスを検索
mine = 自分
every-users = 全ユーザー
col-name = 名前
col-cpu = CPU
col-memory = メモリ
col-disk = ディスク
col-pid = PID
col-user = ユーザー
name-paused = { $name } · 一時停止中
row-described = CPU { $cpu }、{ $memory }
no-processes = 表示するプロセスはありません
no-match = 「{ $query }」に一致するプロセスはありません
ask-end = 「{ $name }」を終了しますか?
ask-end-yes = プロセスを終了
ask-end-line = 保存していない内容は失われることがあります。
ask-force-quit = 「{ $name }」を強制終了しますか?
ask-force-quit-yes = 強制終了
ask-force-quit-line = 何も保存せず、すぐに終了します。
ask-end-tree = 「{ $name }」とその子プロセスを終了しますか?
ask-end-tree-yes = 終了する
ask-end-tree-line = 起動したプロセスもすべて終了し、保存していない内容は失われることがあります。
done-asked-to-end = { $name } に終了を求めました
done-force-quit = { $name } を強制終了しました
done-ended-tree = { $count ->
    [one] { $name } に終了を求めました
   *[other] { $name } とその下の { $count } 個のプロセスに終了を求めました
}
done-paused = { $name } を一時停止しました
done-continued = { $name } を再開しました
done-priority = { $name } の優先度を変更しました
problem-couldnt-reach = { $name } に届きませんでした
problem-couldnt-raise = { $name } の優先度を上げられませんでした
why-another-user = 別のユーザーのものです。
why-gone = すでに終了しています。
why-raise = 優先度を上げるには管理者が必要です。
problem-startup = { $name } を変更できませんでした
props-title = { $name }
props-process = プロセス
props-command = コマンド
props-app = アプリ
props-flatpak = { $id } (Flatpak)
props-ids = プロセス ID
props-ids-value = { $pid }、{ $ppid } が起動
props-state = 状態
props-cpu = プロセッサー
props-disk-value = 読み込み { $read }、書き込み { $written }
props-threads = スレッド
props-nice = nice 値
props-running-for = 実行時間
duration-hours = { $hours } 時間 { $minutes } 分
duration-minutes = { $minutes } 分
props-open = { $count ->
    [one] 開いているファイル 1 個
   *[other] 開いているファイル { $count } 個
}
props-open-none = 開いているものを読み取れません。
props-pipe = パイプ
state-running = 実行中
state-sleeping = スリープ中
state-waiting = ディスク待ち
state-paused = 一時停止中
state-zombie = 終了済み、未回収
state-idle = アイドル
card-processor = プロセッサー
card-memory = メモリ
card-disk = ディスクの動き
card-network = ネットワーク
card-graphics = グラフィックス
card-temperatures = 温度
card-battery = バッテリー
cores = { $count ->
    [one] 1 コア
   *[other] { $count } コア
}
cores-model = { $count ->
    [one] 1 コア · { $model }
   *[other] { $count } コア · { $model }
}
core-tip = コア { $core }: { $share }
core-tip-mhz = コア { $core }: { $share } ({ $mhz } GHz)
load = 負荷: { $one }、{ $five }、{ $fifteen }
size-of = { $used } / { $total }
swap-of = スワップ: { $used } / { $total }
no-swap = スワップなし
cant-read = ここでは読み取れません
not-known = 不明
vram-of = { $name } · ビデオメモリ { $used } / { $total }
read = 読み込み
written = 書き込み
received = 受信
sent = 送信
graph-processor = 直近 1 分のプロセッサー
graph-memory = 直近 1 分のメモリとスワップ
graph-disk = 直近 1 分のディスクの動き
graph-network = 直近 1 分のネットワーク
graph-graphics = 直近 1 分のグラフィックス
battery-charging = 充電中
battery-charging-watts = { $watts } W で充電中
battery-using-watts = { $watts } W を使用中
celsius = { $n } °C
rpm = { $n } RPM
up-hours = 起動から { $hours } 時間 { $minutes } 分
up-minutes = 起動から { $minutes } 分
percent = { $n }%
per-second = { $size }/秒
no-file-systems = 表示するファイルシステムはありません
free-of = { $total } 中 { $free } 空き
used-share = { $share } 使用
card-startup = ログイン時
no-startup = スタートアップアプリはありません
no-startup-line = ログイン時に起動するよう設定したアプリがここに表示されます。
page-general = 一般
page-appearance = 外観
page-tools = AI ツール
page-keyboard = キーボード
page-about = 情報
page-general-about = Rivet Gauge の動作
page-appearance-about = 色、スタイル、文字の大きさ
page-tools-about = AI アシスタントが使えるものと、確認するタイミング
page-keyboard-about = キーとその働き
prefs-readings = 計測
prefs-every = 計測の間隔
prefs-seconds = { $count ->
    [one] 1 秒
   *[other] { $count } 秒
}
prefs-everyone = 全ユーザーのプロセスを表示
prefs-tree = プロセスをツリーで表示
prefs-ask-first = プロセスを終了する前に確認する
prefs-window = ウィンドウ
prefs-sidebar = サイドバーを表示
about-line = コンピューターが何で忙しいかを表示し、重いプログラムを終了します。
action-find = プロセスを検索
action-processes = プロセス
action-resources = リソース
action-file_systems = ファイルシステム
action-startup = スタートアップアプリ
action-tree = ツリーで表示
action-everyone = 全ユーザーのプロセス
action-refresh = 更新
action-sidebar = サイドバーを表示
action-end_process = プロセスを終了
action-force_quit = 強制終了
action-end_tree = プロセスツリーを終了
action-pause = 一時停止
action-continue = 再開
action-properties = プロパティ
action-about = Rivet Gauge について
group-process = プロセス
group-help = ヘルプ
key-close-preferences-or-a-dialog = 設定やダイアログを閉じる
key-choose-the-process-above-or-below = 上下のプロセスを選ぶ
keys-up-down = 上、下
