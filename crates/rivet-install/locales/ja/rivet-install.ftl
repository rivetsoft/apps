# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Progress while installing, under the app's row. One line each.

stage-downloading-of = ダウンロードしています… { $got } / { $total }
stage-downloading = ダウンロードしています…
stage-retrying = 接続が切れました。再試行しています（{ $attempt } / { $of }）…
stage-checking = ダウンロードを確認しています…
stage-installing = インストールしています…
stage-rolling-back = うまくいきませんでした。以前のバージョンに戻しています…
stage-listing = ログイン画面に追加しています。パスワードが必要です…
stage-installed = { $version }をインストールしました

## Another program has the app's lock.

lock-busy-same = 別の{ $program }が現在インストールまたは削除を行っています。完了してから再試行してください
lock-busy = { $program }が現在インストールまたは削除を行っています。完了してから再試行してください

## Errors while installing. Each is a clause after "Couldn't install Rivet Files: " (lowercase, no period).

error-make-folder = { $path }を作成できませんでした: { $error }
error-lock-file = ロックファイルを作成できませんでした: { $error }
error-kept-at = { $version }に固定されているため、何もインストールしませんでした
error-newer-installed = その間により新しい{ $version }がインストールされたため、何もインストールしませんでした
error-needs-client = { $app }のインストールには{ $program } { $version }以降が必要です。先に{ $program }を更新してから再試行してください
error-not-this-apps-release = このアプリのリリースではありません
error-yanked = { $app } { $version } は問題があったため取り下げられました。新しいバージョンを選んでください。
error-no-download = { $release }にはこのコンピューター（{ $os } { $arch }）用のダウンロードがないため、何もインストールしませんでした
error-no-checksum = { $release }にはダウンロードを確認するチェックサムがないため、何もインストールしませんでした
error-no-installer = ダウンロードにインストーラー（install.sh）が含まれていません
error-no-program-in-download = ダウンロードに{ $program }プログラムが含まれていません
error-wrong-version = インストールしましたが、プログラムのバージョンが{ $want }ではなく{ $got }です
error-doesnt-start = インストールしましたが、{ $path }が起動しません
error-missing-libraries = { $app }には{ $libraries }が必要ですが、ここにはインストールされていないため、何もインストールしませんでした。システムのパッケージでインストールしてから再試行してください
error-put-program = { $path }にプログラムを配置できませんでした: { $error }
error-not-yours = { $path }は変更できる場所ではないため、何もインストールしませんでした。{ $program }はアプリをあなた専用に、あなたが所有するフォルダーにインストールします
error-no-space = { $path }の空き容量が足りないため、何もインストールしませんでした。約{ $need }必要ですが、空きは{ $free }です
error-keep-download = ダウンロードを保存できませんでした: { $error }
error-download-kept-stopping = ダウンロードが何度も止まりました（{ $reason }）。後で再試行すると、止まったところから続けます
error-disk-filled = ダウンロード中にディスクがいっぱいになったため、何もインストールしませんでした。{ $path }の空き容量を増やしてから再試行してください
error-download-missing = リリースにダウンロードがないため、何もインストールしませんでした
error-server-refused = サーバーがダウンロードを拒否したため（{ $code }）、何もインストールしませんでした
error-bad-checksum-file = 公開されているチェックサムが無効なため、何もインストールしませんでした
error-run-sha256sum = sha256sumを実行できませんでした: { $error }
error-checksum-mismatch = ダウンロードがチェックサムと一致しないため、何もインストールしませんでした。転送中に破損した可能性があります。再試行してください
error-signature-missing = { $app } { $version }は署名されていないため、何もインストールしませんでした。公開されたばかりの場合は、数分後に再試行してください
error-signature-bad = ダウンロードの署名を確認できなかったため、何もインストールしませんでした
error-install = インストールできませんでした: { $error }
error-start-installer = インストーラーを起動できませんでした: { $error }
error-installer-timeout = インストーラーが5分以内に完了しませんでした
error-disk-full = ディスクがいっぱいのため、インストールできませんでした
error-installer-failed = インストーラーがエラーで停止しました
error-installer-failed-said = インストーラーがエラーで停止しました（{ $line }）
error-unpack = ダウンロードを展開できませんでした
error-unpack-full = ダウンロードを展開できませんでした: ディスクがいっぱいです
error-unpack-said = ダウンロードを展開できませんでした: { $line }
error-session-files = セッションのファイルを配置できませんでした
error-session-files-full = セッションのファイルを配置できませんでした: ディスクがいっぱいです
error-session-files-said = セッションのファイルを配置できませんでした: { $line }
error-backup-file = 元に戻すための{ $path }のコピーを保存できなかったため、何も変更しませんでした: { $error }
error-backup = コピーを保存できませんでした: { $error }

## Why one try at a download stopped, shown inside error-download-kept-stopping's parentheses.

retry-from-start = 最初からやり直しました
retry-server-answered = サーバーの応答: { $code }
retry-wrong-size = サイズが{ $total }ではなく{ $got }でした

## After an install failed and the app was put back. $error is the error clause before it.

restore-nothing-left = { $error }。何もインストールされていません
restore-some-left = { $error }。一部が残っています（{ $detail }）
restore-back = { $error }。{ $app }は元の状態に戻りました
restore-failed = { $error }。{ $app }を元に戻すこともできませんでした（{ $detail }）。もう一度インストールしてください
interrupted-note = { $app } { $version }のインストールが完了しませんでした。もう一度インストールして直してください。

## Installing a compositor (Softcore), which also goes on the login screen.

error-unlisted = { $app }はインストールされましたが、まだログイン画面に表示されません: { $reason }
error-still-listed = { $app }は削除されましたが、ログイン画面にまだ表示されています: { $reason }
refusal-declined = パスワードが入力されませんでした
refusal-cant-ask = ここではパスワードを求められないため、ターミナルで{ $command }を実行してください
session-write = { $path }に書き込めませんでした: { $error }
session-run = { $program }を実行できませんでした: { $error }
session-folders = システムのフォルダーを変更できませんでした
session-folders-said = システムのフォルダーを変更できませんでした（{ $detail }）
session-unchanged = ログイン画面のフォルダーが正しく変更されませんでした

## Joining names into a list: "libseat, libinput and libgbm". $rest is the names before the last, already joined with ", ".

list-and = { $rest }、{ $last }

## The releases list from GitHub. Clauses after "Couldn't check for updates: ".

version-edge = Edgeビルド{ $commit }（{ $day }）
releases-garbled-why = リリース一覧を解釈できませんでした（{ $error }）
releases-garbled = リリース一覧を解釈できませんでした
github-said = GitHubの応答: { $message }
github-not-a-list = 一覧ではありません
github-no-releases = GitHubに{ $repo }のリリースがありません
github-answered-said = GitHubの応答: { $status }: { $message }
github-answered = GitHubの応答: { $status }。しばらくしてから再試行してください
github-limit-minute = このコンピューターからのGitHubへの確認回数が上限に達しました。1分後に再試行してください
github-limit-minutes = このコンピューターからのGitHubへの確認回数が上限に達しました。{ $count }分後に再試行してください
github-limit-hour = このコンピューターからのGitHubへの確認回数が上限に達しました。1時間後に再試行してください
github-limit-hours = このコンピューターからのGitHubへの確認回数が上限に達しました。{ $count }時間後に再試行してください
error-read-file = { $path }を読み込めませんでした: { $error }

## A server couldn't be reached. Clauses after "Couldn't check for updates: " or "Couldn't install Rivet Files: ".
## $server says which one: github (GitHub), catalog (the catalog of apps), download (the server downloads come from), or anything else, written out in $what.

curl-offline = { $server ->
    [github] GitHub
    [catalog] カタログ
    [download] ダウンロードサーバー
   *[other] { $what }
}に接続できませんでした: このコンピューターはオフラインのようです
curl-refused = { $server ->
    [github] GitHub
    [catalog] カタログ
    [download] ダウンロードサーバー
   *[other] { $what }
}に接続できませんでした。しばらくしてから再試行してください
curl-slow = { $server ->
    [github] GitHub
    [catalog] カタログ
    [download] ダウンロードサーバー
   *[other] { $what }
}の応答に時間がかかりすぎました。しばらくしてから再試行してください
curl-insecure = { $server ->
    [github] GitHub
    [catalog] カタログ
    [download] ダウンロードサーバー
   *[other] { $what }
}と安全な接続を確立できませんでした
curl-failed = { $server ->
    [github] GitHub
    [catalog] カタログ
    [download] ダウンロードサーバー
   *[other] { $what }
}に接続できませんでした
curl-failed-said = { $server ->
    [github] GitHub
    [catalog] カタログ
    [download] ダウンロードサーバー
   *[other] { $what }
}に接続できませんでした（{ $detail }）
no-curl = curlがインストールされていません。{ $program }はダウンロードにcurlを使います。curlをインストールしてください
no-curl-run = curlを実行できませんでした: { $error }

## How long ago the list was checked, after "Checked ".

ago-now = たった今
ago-minutes = { $count }分前
ago-hours = { $count }時間前
ago-days = { $count }日前

## Where an app that Rivet Manager didn't install came from, and why it's left alone.

origin-flatpak = Flatpakから
origin-packages = システムのパッケージから
origin-folder = { $folder }内
left-alone-flatpak = Flatpakからインストールされているため、そちらで更新してください
left-alone-packages = システムのパッケージからインストールされているため、そちらで更新してください
left-alone-folder = 別の方法で{ $folder }にインストールされているため、{ $program }はそのままにします
error-name-taken = { $path }はプログラム名が変わる前の{ $app }のため、何もインストールしませんでした。先に{ $app }を更新してから再試行してください
error-start = 起動できませんでした: { $error }
error-remove = { $path }を削除できませんでした: { $error }
needs-client = { $program } { $version }以降が必要です
withdrawn = { $version } は問題があったため取り下げられました

## Settings files written by Rivet Manager and rivet-tui. Clauses after "Couldn't save: ".

error-write = { $path }に書き込めませんでした: { $error }
error-pin-lock = { $path }のロックを作成できませんでした: { $error }

## The catalog: the list of apps Rivet Manager and rivet-tui fetch. Shown by `rivet-tui catalog` and in errors.

catalog-fetched-made = { $url }から取得（作成: { $made }、{ $signed ->
    [yes] 署名あり
   *[no] 署名なし
}）、{ $count }個のアプリ
catalog-fetched = { $url }から取得（{ $signed ->
    [yes] 署名あり
   *[no] 署名なし
}）、{ $count }個のアプリ
catalog-built-in = このプログラムに組み込まれたコピー、{ $count }個のアプリ
catalog-too-big = カタログのアドレスから、カタログより大きなデータが送られてきました
catalog-answered = カタログのアドレスの応答: { $status }
catalog-not-text = カタログがテキストではありません
catalog-sig-unfetched = カタログの署名を取得できませんでした（応答: { $status }）
catalog-sig-bad = カタログの署名を確認できなかったため、使用しませんでした
catalog-older = 提供されたカタログ（{ $made }作成）は、保存済みのもの（{ $kept }）より古いため、使用しませんでした
catalog-cant-keep = カタログを{ $path }に保存できませんでした
catalog-newer = カタログの形式（{ $format }）が、{ $program }が読める形式（{ $reads }）より新しいです
catalog-garbled = カタログを解釈できませんでした（{ $detail }）
catalog-update-note = 最新のアプリを表示するには{ $program }を更新してください
catalog-new-blurb = Rivetsoftアプリに新しく追加されました。

## The Doctor: what the installed apps do without on this computer. Rivet Manager's Doctor page and `rivet-tui doctor`.
## Each finding has a name (a program, a library or a short label), one line on what it adds or what's wrong, and a fix.

doctor-system-debian = DebianまたはUbuntu
doctor-after-ostree = 新しいパッケージを使えるようにするため、その後コンピューターを再起動してください。
doctor-install-with-manager = システムのパッケージマネージャーで{ $what }をインストールしてください。
doctor-unknown-package = Rivetは{ $what }の{ $system }パッケージを把握していません。システムのソフトウェアで探してください。
doctor-base-about = これがないと何もダウンロード、インストールできません
doctor-path-what = PATH上の{ $folder }
doctor-path-here = ターミナルでアプリを名前で起動できます
doctor-path-missing = ランチャーからアプリを開けますが、ターミナルで名前では起動できません
doctor-path-fix = シェルの起動ファイルで{ $folder }をPATHに追加し、新しいターミナルを開いてください。
doctor-library-about = これがないとアプリのウィンドウが開きません
doctor-login-what = ログイン画面の{ $app }
doctor-running-what = 現在実行中の{ $app }
doctor-sign-out = サインアウトして、もう一度サインインしてください。
doctor-remove-package = こちらにサインインするには、全ユーザー向けに{ $app }をインストールしたパッケージを削除してください。
doctor-login-bypassed = ログイン画面は、ここにインストールされたものではなく、別の{ $app }を起動します
doctor-login-listed = サインイン時に{ $app }を選べます
doctor-login-missing = ログイン画面に{ $app }が表示されないため、サインインできません
doctor-login-changed = ログイン画面に{ $app }は表示されますが、今の状態では起動できません
doctor-session-runs-other = { $app }セッションは、インストール済みの{ $ours }ではなく{ $program }を実行しています
doctor-session-runs-other-version = { $app }セッションは、インストール済みの{ $ours }ではなく{ $program } { $version }を実行しています
doctor-running-other = もう一度サインインするまで、このセッションはインストール済みの{ $installed }ではなく{ $program } { $version }を実行します
doctor-picker-what = ファイル選択ウィンドウとしてのRivet Files
doctor-picker-broken = Rivet Filesが開く・保存ウィンドウに設定されていますが、他のアプリから利用できません
doctor-picker-here = 他のアプリはRivet Filesでファイルを開き、保存します
doctor-picker-fix = Rivet Filesをもう一度インストールするか、ファイル選択ウィンドウをオフにしてください。
doctor-tray-what = トレイ
doctor-tray-here = Rivet Managerのアイコンがそこに表示されます
doctor-tray-missing = このデスクトップにはトレイアイコンを表示するものがないため、Rivet Managerのアイコンは表示されません
doctor-tray-fix = Rivet ShellとKDEはトレイアイコンを表示します。GNOMEではAppIndicator拡張機能が表示します。
doctor-cjk-what = 中国語・日本語・韓国語フォント
doctor-cjk-here = アプリで中国語・日本語・韓国語のテキストを表示できます
doctor-cjk-missing = これがないと、中国語・日本語・韓国語のテキストが空の四角で表示されます
doctor-computer = このコンピューター
doctor-wont-start = これがないと{ $app }は起動しません
doctor-install-package-with = { $libraries }を含むパッケージをシステムのパッケージマネージャーでインストールしてください。
doctor-launcher-what = アプリランチャー
doctor-launcher-about = { $app }がアプリランチャーにありません
doctor-launcher-fix = { $command }を実行するか、もう一度インストールしてください。
doctor-keyring = キーリング

## What a missing program or library adds to an app: a short phrase with no period, beside the program's name in the Doctor.
## Ids are doctor-gives-APP-PROGRAM.

doctor-gives-files-ffmpeg = ビデオのサムネイルとプレビュー、画像・ビデオ・音声の変換
doctor-gives-files-7-zip = 7zアーカイブの作成と、rar、isoなどのアーカイブを開く機能
doctor-gives-files-zip = zipアーカイブの作成
doctor-gives-files-xz = tar.xzアーカイブの作成
doctor-gives-files-zstd = tar.zstアーカイブの作成
doctor-gives-edit-git = Gitパネル: 変更、コミット、ブランチ
doctor-gives-ftp-sftp = SFTP接続
doctor-gives-ftp-secret-tool = 接続パスワードの保存
doctor-gives-ftp-a-keyring = 接続パスワードの保存
doctor-gives-snip-grim = Sway、Hyprland、niri、Softcoreでの単独のスクリーンショット撮影
doctor-gives-snip-wl-clipboard = ウィンドウを閉じた後もコピーした画像をクリップボードに保持
doctor-gives-color-grim = Sway、Hyprland、niri、Softcoreでのルーペ付きの独自のピッカー
doctor-gives-color-wl-clipboard = 色のコピー
doctor-gives-vice-7-zip = 7zアーカイブの作成と展開、rar、isoなどのアーカイブを開く機能
doctor-gives-vice-zip = zipアーカイブの作成と追加
doctor-gives-vice-xz = tar.xzアーカイブの作成
doctor-gives-vice-zstd = tar.zstアーカイブの作成
doctor-gives-cinema-libmpv = すべての再生: Rivet Cinemaはこれを使って再生します
doctor-gives-cinema-ffmpeg = シークバーのフレーム
doctor-gives-calendar-curl = 購読カレンダーとオンラインアカウント
doctor-gives-calendar-secret-tool = オンラインカレンダーへのサインインの維持
doctor-gives-calendar-a-keyring = オンラインカレンダーへのサインインの維持
doctor-gives-longshot-libheif = HEIC、AVIF画像を開く機能
doctor-gives-longshot-libjxl = JPEG XL画像を開く機能
doctor-gives-longshot-wl-clipboard = 画像のコピー
doctor-gives-reader-pdfium = PDFを開く機能
doctor-gives-greeter-greetd = ログイン画面の表示そのもの
doctor-gives-greeter-cage = ログイン画面を表示する環境: cage、Sway、Softcore
doctor-gives-mail-curl = GoogleとMicrosoftアカウントへのサインイン
doctor-gives-mail-secret-tool = アカウントへのサインインの維持
doctor-gives-mail-a-keyring = アカウントへのサインインの維持
doctor-gives-riveting-podman = Rivetごとの専用コンピューター
doctor-gives-riveting-secret-tool = APIキーの保存
doctor-gives-riveting-a-keyring = APIキーの保存
doctor-gives-tui-git = rivet-tui buildによるソースからのアプリのビルド
doctor-gives-shell-matugen = 壁紙から作るデスクトップの色
doctor-gives-shell-playerctl = パネルとロック画面の音楽コントロール
doctor-gives-shell-wireplumber = 音量
doctor-gives-shell-pactl = 設定でのサウンドデバイスの選択
doctor-gives-shell-pw-record = 音楽ビジュアライザー
doctor-gives-shell-brightnessctl = 画面の明るさ
doctor-gives-shell-networkmanager = Wi-Fiとネットワークの設定
doctor-gives-shell-bluez = Bluetooth
doctor-gives-shell-power-profiles-daemon = 電源モード

## A build from source (rivet-tui build) stopped because something isn't installed. $command is the install command.

build-needs-compiler-command = ビルドにはCコンパイラーが必要です: { $command }
build-needs-compiler = ビルドにはCコンパイラーが必要です。システムのパッケージからインストールしてください。
build-needs-tool-command = ビルドには{ $tool }が必要です: { $command }
build-needs-tool = ビルドには{ $tool }が必要です。システムのパッケージからインストールしてください。
build-needs-files-command = ビルドには{ $library }の開発用ファイルが必要です: { $command }
build-needs-files = ビルドには{ $library }の開発用ファイルが必要です。システムのパッケージからインストールしてください。

## Building from source

stage-building = ソースからビルドしています…
stage-building-of = ビルドしています… { $done }/{ $total }
stage-waiting = 別のビルドを待っています…
stage-queued = 順番を待っています…
build-cancelled = ビルドは中止されました
build-needs-git = ソースからのビルドにはgitが必要です。インストールしてからもう一度お試しください
build-needs-rust = ソースからのビルドにはRustのcargoが必要です。rustup.rsからインストールしてもう一度お試しください
build-start = ビルドを開始できませんでした：{ $error }
build-no-source = { $url }からソースを取得できませんでした
build-no-ref = { $reference }は{ $repo }のブランチ、タグ、コミットのいずれでもありません
build-failed = { $app }を{ $reference }（{ $commit }）からビルドできませんでした
build-session-files = ビルドできましたが、{ $app }がセッションのファイルを配置できませんでした
build-busy = 別のビルドが今ソースを使っています。終わってからもう一度お試しください
build-failed-above = { $app }を{ $reference }（{ $commit }）からビルドできませんでした。理由は上の行を参照してください
build-doesnt-start = ビルドできましたが、{ $path }が起動しません
build-wrong-version = ビルドできましたが、プログラムのバージョンが{ $want }ではなく{ $got }です
build-needs-newer-rust = ソースからのビルドにはRust { $version }以降が必要です。更新してからもう一度お試しください

## System updates.

system-summary-size = { $count }件のアップデート、ダウンロード{ $size }
system-summary = { $count }件のアップデート
system-up-to-date = システムは最新です。
system-step-keyring = 先にキーリングを更新しています…
system-step-packages = システムを更新しています…
system-step-flatpak = Flatpakアプリを更新しています…
system-reboot-ahead-kernel = このアップデートには新しいカーネルが含まれます。完了したら再起動してください。
system-reboot-ahead-core = このアップデートはシステムの中核部分を変更します。完了したら再起動してください。
system-reboot-kernel = 新しいカーネルを使うには再起動してください。
system-reboot-core = アップデートを完了するには再起動してください。
system-snapshots = { $program }がここでスナップショットを保存しています。このアップデートで問題が起きたら、前のスナップショットに戻せます。
system-pacnew = 変更した設定ファイル{ $count }件の横に、マージ用の新しいバージョンがあります：{ $files }
system-locked-by = { $program }がパッケージマネージャーを使用中です。終わってからもう一度お試しください。
system-lock-stale = パッケージマネージャーのロックが残っています。何もインストールしていなければ、ターミナルで{ $command }を実行してから、もう一度お試しください。
system-declined = パスワードが入力されなかったため、何も更新されませんでした。
system-declined-partway = 2回目のパスワードが入力されなかったため、キーリングだけが更新されました。残りを完了するには、ターミナルで{ $command }を実行してください。
system-cant-ask = ここでは{ $program }からパスワードを求められません。ターミナルで{ $command }を実行してください。
system-failed = アップデートが止まりました：{ $detail }。完了するには、ターミナルで{ $command }を実行してください。
system-failed-plain = アップデートが止まりました。理由を確認するには、ターミナルで{ $command }を実行してください。
system-flatpak-failed = Flatpakアプリを更新できませんでした：{ $detail }
system-restart-failed = ここからは再起動できませんでした。ターミナルで{ $command }を実行してください。
system-missing-program = { $program }がインストールされていません
system-no-repos = pacmanにリポジトリがありません
system-download-failed = { $repo }のパッケージ一覧をダウンロードできませんでした
system-run = { $program }を実行できませんでした：{ $error }
system-run-failed = { $program }は理由を示しませんでした
error-no-program = このプログラムが見つかりませんでした
