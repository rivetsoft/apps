# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-cinema --help, and what it prints. Keep the command, its options and FILE, FOLDER, PLAYLIST as they are; the descriptions are lined up after them by the program.

help-title = Rivet Cinema: ファイルやフォルダーの動画と音楽を再生
help-usage = 使い方:
help-desktop-entry = Rivet Cinemaをアプリランチャーに追加（このユーザー用）
help-help = このヘルプ
help-version = バージョン
cli-added = { $path }を追加しました
help-open-empty = 何も再生せずに開く: ファイルを開くか、ドロップします
help-play =
    これらを再生（フォルダーは中身をすべて再生）。Rivet Cinemaが
    すでに開いていれば、そのキューに追加します
help-new-window = これらを専用のウィンドウで再生
help-libmpv =
    Rivet Cinemaはlibmpvで再生します。ない場合はmpv-libs（Fedora）、libmpv2（Debian、Ubuntu）、
    libmpv1（Ubuntu 22.04）またはmpv（Arch）をインストールしてください。

## Errors on the command line, after "rivet-cinema: ". Clauses in lower case. $error is the system's reason.

error-no-program = このプログラムが見つかりません: { $error }
error-write = { $path }を書き込めません: { $error }
error-unknown-option = 不明なオプション{ $option }（--helpを参照）
error-window = ウィンドウを開けません: { $error }
error-settings = 設定を保存できません: { $error }
error-mpris = デスクトップのプレーヤー操作はRivet Cinemaに届きません: { $error }

## The window title, and what the system is told while a video plays.

window-title = { $title } – Rivet Cinema
inhibit-reason = 動画を再生中

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = ファイル
menu-edit = 編集
menu-view = 表示
menu-help = ヘルプ
menu-button = メニュー
menu-playback = 再生
menu-play = 再生
menu-pause = 一時停止
menu-speed = 速度
menu-repeat = リピート
repeat-off = オフ
repeat-queue = キュー
repeat-one = この項目
menu-shuffle = シャッフル
menu-audio = 音声
menu-subtitles = 字幕
subs-off = オフ
subs-add = 字幕ファイルを追加…
subs-earlier = 早める
subs-later = 遅らせる
subs-delay = 遅延 { $delay }秒
audio-none = 音声なし

## Tracks: how a menu and Details name each one.

track-number = トラック{ $id }
track-titled = { $title }（{ $language }）
track-forced = { $track }、強制
lang-en = 英語
lang-fr = フランス語
lang-de = ドイツ語
lang-es = スペイン語
lang-it = イタリア語
lang-pt = ポルトガル語
lang-nl = オランダ語
lang-sv = スウェーデン語
lang-pl = ポーランド語
lang-ru = ロシア語
lang-ja = 日本語
lang-zh = 中国語
lang-ko = 韓国語
lang-ar = アラビア語
lang-hi = ヒンディー語

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = ファイルを開く…
action-open_folder = フォルダーを開く…
action-details = 詳細
action-play_pause = 再生または一時停止
action-previous = 前へ
action-next = 次へ
action-start_over = 最初から
action-slower = 遅く
action-faster = 速く
action-normal_speed = 通常の速度
action-volume_up = 音量を上げる
action-volume_down = 音量を下げる
action-mute = ミュート
action-back_5 = 5秒戻る
action-forward_5 = 5秒進む
action-back_10 = 10秒戻る
action-forward_10 = 10秒進む
action-back_1 = 1秒戻る
action-forward_1 = 1秒進む
action-back_30 = 30秒戻る
action-forward_30 = 30秒進む
action-frame_back = 1フレーム戻る
action-frame_forward = 1フレーム進む
action-next_audio = 次の音声トラック
action-next_subtitles = 次の字幕
action-subtitles_earlier = 字幕を早める
action-subtitles_later = 字幕を遅らせる
action-queue = キュー
action-on_top = 常に手前に表示
action-menu_bar = メニューバーを表示
action-about = Rivet Cinemaについて

## Keyboard page: groups of Rivet Cinema's own, and keys that can't be changed.

group-playback = 再生
group-seek = シーク
group-audio-and-subtitles = 音声と字幕
key-go-to-a-tenth-of-the-way = 全体の10分の1単位で移動
keys-0-to-9 = 0～9
key-leave-full-screen-or-the-small-window = 全画面または小さいウィンドウを終了

## The controls under the video. Tooltips, and names for screen readers.

tip-play = 再生
tip-pause = 一時停止
tip-play-space = 再生（Space）
tip-pause-space = 一時停止（Space）
tip-previous = 前へ
tip-next = 次へ
tip-mute = ミュート
tip-unmute = ミュート解除
tip-full-screen = 全画面
tip-leave-full-screen = 全画面を終了
tip-on-top = 小さいウィンドウで常に手前に表示
tip-queue = キュー
tip-subtitles = 字幕
tip-audio = 音声トラック
tip-speed = 速度
tip-speed-keys = 速度（{ $keys }）
keys-and = { $first }と{ $second }
speed-name = 速度、{ $speed }
speed = { $speed }×
volume-name = 音量
volume-tip = 音量 { $percent }%
seek-name = シーク
seek-chapter = { $time }  ·  { $chapter }
repeat-tip-off = リピート: オフ
repeat-tip-queue = リピート: キュー
repeat-tip-one = リピート: この項目
repeat-tip = リピート
shuffle-on = シャッフル: オン
shuffle-off = シャッフル: オフ
described-space = Space

## The video.

video-name = 動画
video-ended = キューの最後まで再生しました
video-no-opengl = このウィンドウでは動画を表示できません。OpenGLがありません。
pip-name = 小さいウィンドウの動画
pip-described = Spaceで一時停止します。Escapeで通常のウィンドウに戻ります。
drop-title = ドロップして再生
drop-line = フォルダーやプレイリストはキューに追加されます。
empty-title = 何も再生していません
empty-line = 動画、音楽、フォルダーを開くか、ここにドロップしてください。
empty-open = ファイルを開く…
empty-no-mpv = Rivet Cinemaで再生するにはlibmpvが必要です

## The queue beside the video.

queue-title = キュー
queue-files = { $count }個のファイル
queue-clear = クリア
queue-clear-tip = キューを空にします。再生中のものは停止します
queue-empty-title = キューは空です
queue-empty-line = ファイルやフォルダーを開くか、ここにドロップしてください。
queue-row-described = Enterで再生、Deleteで削除、AltとUpまたはDownで移動します。

## Messages at the bottom for a few seconds. $error is why, from the player.

said-speed = 速度 { $speed }
said-subtitles = 字幕: { $track }
said-audio = 音声: { $track }
said-track-off = オフ
said-sub-delay = 字幕の遅延 { $delay }秒
said-nothing = 再生できるものがありません。
said-resumed = { $time }から再生しました。最初から再生するにはHomeを押してください。
error-subtitles = その字幕を読み込めませんでした。
error-play = { $name }を再生できませんでした。

## The file picker.

picker-file = 動画または音楽ファイルを開く
picker-folder = フォルダーを開く
picker-subtitles = 字幕ファイルを追加

## Details: a window of the file's tracks, size and length. Row names are narrow.

details-title = 詳細
details-file = ファイル
details-length = 長さ
details-picture = 映像
details-cover = カバー
details-video = 動画
details-audio = 音声
details-subtitles = 字幕
details-track-codec = { $track }、{ $codec }
details-track-external = { $track }、専用のファイルから
meta-title = タイトル
meta-artist = アーティスト
meta-album = アルバム
meta-date = 日付
meta-genre = ジャンル

## Preferences.

prefs-appearance-about = 色、スタイル、文字サイズ
prefs-keyboard-about = キーとその操作
prefs-playback = 再生
prefs-tracks = 音声と字幕
prefs-playback-about = ファイルの再生開始位置と動画のデコード方法
prefs-tracks-about = 再生するトラックと字幕のサイズ
prefs-card-playback = 再生
prefs-resume = 前回の続きから再生
prefs-resume-hint = 1分を超えるファイルが対象です。
prefs-hardware = グラフィックカードで動画をデコード
prefs-hardware-hint = 動画にブロックノイズや緑色のフレームが出る、または何も映らない場合はオフにしてください。
prefs-languages = 言語
prefs-audio-langs = 音声の言語
prefs-sub-langs = 字幕の言語
prefs-langs-hint = 言語コードを優先順に指定します。
prefs-subtitles = 字幕
prefs-sub-size = 字幕のサイズ
prefs-window = ウィンドウ
prefs-menubar = メニューバーを表示
about-line = 動画と音楽を再生。

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = 標準入出力で AI アシスタントにツールを提供する
prefs-tools-about = AI アシスタントが使えるものと、確認するタイミング
tool-now_playing = 再生中の内容を見る
tool-now_playing-about = Rivet Cinema が再生しているタイトル、アーティスト、ファイルと、再生位置、長さを取得します。
tool-list_queue = キューを一覧
tool-list_queue-about = Rivet Cinema のキューにあるファイルを順に、再生中のものとともに表示します。
tool-play_files = ファイルを再生
tool-play_files-about = 動画や音楽のファイル、フォルダー、プレイリストをRivet Cinemaで再生するか、キューの最後に追加します。
tool-control_playback = 再生を操作
tool-control_playback-about = Rivet Cinema が開いている間に、再生、一時停止、停止、スキップ、シークをします。
