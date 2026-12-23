# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Facts under a preview

fact-format = 形式
fact-dimensions = サイズ
fact-color = 色
fact-megapixels = 画素数
fact-lines = 行数
fact-words = 単語数
fact-characters = 文字数
fact-encoding = エンコード
fact-line-endings = 改行コード
fact-title = タイトル
fact-author = 作成者
fact-pages = ページ数
fact-artist = アーティスト
fact-album = アルバム
fact-duration = 長さ
fact-resolution = 解像度
fact-frame-rate = フレームレート
fact-sample-rate = サンプリングレート
fact-codec = コーデック
format-scalable = スケーラブルベクター
dimensions-pixels = { $width } × { $height }ピクセル
megapixels = { $n } MP
encoding-other = その他（UTF-8以外）
too-large = 大きすぎてプレビューできません
needs-ffmpeg-video = ビデオをプレビューするにはffmpegをインストールしてください
needs-ffmpeg-details = 詳細を表示するにはffmpegをインストールしてください
document-locked = パスワードで保護されています

## The light box

close-esc = 閉じる (Esc)
open-with-other = 別のアプリケーションで開く…
open-return = { $action } (Return)
pause = 一時停止
play-muted = 再生（ミュート）
no-preview = このファイルのプレビューはありません
previous-arrow = 前へ（左矢印キー）
next-arrow = 次へ（右矢印キー）

## Pictures

color-depth = { $colors }、{ $bits }ビット
color-gray = グレースケール
color-gray-alpha = 透明度付きグレースケール
color-rgb = RGB
color-rgb-alpha = 透明度付きRGB
format-picture = 画像
format-svg = SVG図形
format-raw = カメラRAW（内蔵プレビュー）
picture-too-big = このファイルは大きすぎて画像として開けません。
picture-gone = この画像はもう存在しません。
picture-no-permission = この画像を開く権限がありません。
picture-unreadable = この画像を読み込めませんでした（{ $error }）。
picture-damaged = この画像は破損しているか、不完全です（{ $error }）。
picture-unknown-kind = この種類の画像は開けません。
picture-needs-tools = { $format }画像を開くには、libheifのツール、ImageMagick、またはffmpegをインストールしてください。
picture-kind-unreadable = この{ $format }画像を読み込めませんでした。
drawing-unreadable = この図形を読み込めませんでした（{ $error }）。
drawing-too-big = この図形は大きすぎて表示できません。
raw-no-picture = このRAWファイルには表示できる画像が含まれていません。
raw-unreadable = このRAWファイル内の画像を読み込めませんでした。
picture-shrunk = 実際より小さく表示しています。グラフィックカードが一度に表示できるサイズを超えています。
picture-frames-cut = 最初の{ $count }フレームのみ表示しています。アニメーションが長すぎてメモリーに保持できません。

## Camera details

exif-camera = カメラ
exif-lens = レンズ
exif-taken = 撮影日時
exif-exposure = 露出
exif-aperture = 絞り
exif-iso = ISO
exif-focal-length = 焦点距離
exif-focal-full-frame = { $focal }（35 mm換算{ $mm } mm）
exif-flash = フラッシュ
exif-flash-fired = 発光
exif-flash-off = 発光なし
exif-location = 場所
exif-software = ソフトウェア
exif-artist = 作成者
exif-copyright = 著作権

## Playback through libmpv (Rivet Cinema): when it can't play, what to install and why.

mpv-missing = 動画や音声を再生するには、mpv-libs（Fedora）、libmpv2（Debian、Ubuntu）、libmpv1（Ubuntu 22.04）またはmpv（Arch）をインストールしてください。
mpv-turned-off = RIVET_CINEMA_NO_MPVが設定されています。
mpv-player-only = mpvプレーヤーはインストールされていますが、そのライブラリのlibmpvがありません。
mpv-not-found = このコンピューターにlibmpvが見つかりませんでした。
mpv-wont-open = { $name }はインストールされていますが、開けませんでした。{ $error }
mpv-wont-start = libmpvはインストールされていますが、mpvを起動できませんでした。
mpv-too-old = このlibmpvはRivet Cinemaには古すぎます：{ $name }がありません。
