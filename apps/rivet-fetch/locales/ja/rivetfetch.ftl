# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## rivetfetch --help and what it prints. Keep the options, NAME, FILE, LIST, WHEN, $1 to $9 and the settings lines as they are.

help =
    rivetfetch: このコンピューターの概要をターミナルに、マスコットのRivetと並べて表示
    使い方: rivetfetch [OPTIONS]
      -l, --logo NAME|FILE   画像: mascot、none、またはロゴファイル
                             （fastfetchのロゴファイルも使えます。色は$1～$9）
      -m, --modules LIST     表示する項目とその順序（カンマ区切り）
          --color WHEN       出力の色: auto、alwaysまたはnever
          --pipe             スクリプト向けの色なしプレーンテキスト
          --list-modules     モジュールを一覧表示
          --list-logos       内蔵ロゴを一覧表示
      -h, --help             このヘルプを表示
      -V, --version          バージョンを表示
    設定は~/.config/rivet-fetch/settingsに1行に1つずつ:
      logo=none
      modules=title,separator,os,kernel,uptime,memory,rivet
      color=auto

## What --list-modules says of each module, after its name. Lower case.

module-title = ユーザー名とホスト名
module-separator = タイトルの下の線
module-os = システムの名前とバージョン
module-host = コンピューターの機種
module-kernel = カーネルのバージョン
module-uptime = コンピューターの起動からの時間
module-packages = インストール済みパッケージ（パッケージマネージャー別）
module-shell = rivetfetchを実行しているシェル
module-display = 各画面のサイズとリフレッシュレート
module-wm = ウィンドウマネージャーまたはデスクトップ
module-theme = GTKテーマ
module-icons = アイコンテーマ
module-font = インターフェイスのフォント
module-cursor = カーソルテーマ
module-terminal = rivetfetchを実行しているターミナル
module-cpu = プロセッサー
module-gpu = グラフィックカード
module-memory = 使用中のメモリ
module-swap = 使用中のスワップ
module-disk = ルートドライブの使用容量
module-battery = バッテリーの残量
module-locale = 言語の設定
module-rivet = インストール済みのRivetsoftアプリ
module-rivet-memory = 実行中の各Rivetsoftアプリのメモリ使用量
module-colors = ターミナルの16色
module-break = 空行

## Errors. Sentences; keep the options and module names.

error-color = --colorにはauto、alwaysまたはneverを指定します。「{ $value }」は使えません。
error-needs-value = { $option }には値が必要です。rivetfetch --helpで確認してください。
error-unknown = rivetfetchは「{ $option }」を知りません。使えるものはrivetfetch --helpで確認してください。
error-no-module = rivetfetchに{ $names }というモジュールはありません。rivetfetch --list-modulesで確認してください。
error-logo = ロゴ{ $path }を読み込めませんでした: { $error }。ファイルか、次のいずれかを使ってください: { $names }。

## The labels down the side, before ": ". Keep them short; OS, CPU, GPU and WM are kept as they are in most languages.

key-os = OS
key-host = ホスト
key-kernel = カーネル
key-uptime = 稼働時間
key-packages = パッケージ
key-shell = シェル
key-display = ディスプレイ
key-display-named = ディスプレイ（{ $name }）
key-wm = WM
key-theme = テーマ
key-icons = アイコン
key-font = フォント
key-cursor = カーソル
key-terminal = ターミナル
key-cpu = CPU
key-gpu = GPU
key-memory = メモリ
key-swap = スワップ
key-disk = ディスク（{ $path }）
key-battery = バッテリー
key-battery-named = バッテリー（{ $model }）
key-locale = ロケール
key-rivet = Rivet
key-rivet-memory = Rivetのメモリ

## The values.

uptime-separator = {""}
uptime-days = { $count }日
uptime-hours = { $count }時間
uptime-minutes = { $count }分
display-inches = { $size }（{ $inches }インチ）
display-builtin = 内蔵
display-external = 外部
battery-charging = 充電中
battery-discharging = 放電中
battery-ac = AC接続
shell-running = { $apps }（Shell実行中）
terminal-ssh = SSHセッション
terminal-console = コンソール
