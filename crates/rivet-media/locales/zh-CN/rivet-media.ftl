# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Facts under a preview

fact-format = 格式
fact-dimensions = 尺寸
fact-color = 颜色
fact-megapixels = 百万像素
fact-lines = 行数
fact-words = 字数
fact-characters = 字符数
fact-encoding = 编码
fact-line-endings = 换行符
fact-title = 标题
fact-author = 作者
fact-pages = 页数
fact-artist = 艺术家
fact-album = 专辑
fact-duration = 时长
fact-resolution = 分辨率
fact-frame-rate = 帧率
fact-sample-rate = 采样率
fact-codec = 编解码器
format-scalable = 可缩放矢量图
dimensions-pixels = { $width } × { $height } 像素
megapixels = { $n } MP
encoding-other = 其他（非 UTF-8）
too-large = 太大，无法预览
needs-ffmpeg-video = 安装 ffmpeg 以预览视频
needs-ffmpeg-details = 安装 ffmpeg 以查看详细信息
document-locked = 受密码保护

## The light box

close-esc = 关闭 (Esc)
open-with-other = 用其他应用打开…
open-return = { $action } (Return)
pause = 暂停
play-muted = 播放（静音）
no-preview = 此文件无法预览
previous-arrow = 上一个（左方向键）
next-arrow = 下一个（右方向键）

## Pictures

color-depth = { $colors }，{ $bits } 位
color-gray = 灰度
color-gray-alpha = 灰度，带透明
color-rgb = RGB
color-rgb-alpha = RGB，带透明
format-picture = 图片
format-svg = SVG 矢量图
format-raw = 相机 RAW（内嵌预览）
picture-too-big = 此文件太大，无法作为图片打开。
picture-gone = 这张图片已不存在。
picture-no-permission = 你没有打开这张图片的权限。
picture-unreadable = 无法读取这张图片（{ $error }）。
picture-damaged = 这张图片已损坏或不完整（{ $error }）。
picture-unknown-kind = 无法打开这种图片。
picture-needs-tools = 安装 libheif 工具、ImageMagick 或 ffmpeg 以打开 { $format } 图片。
picture-kind-unreadable = 无法读取这张 { $format } 图片。
drawing-unreadable = 无法读取这张矢量图（{ $error }）。
drawing-too-big = 这张矢量图太大，无法显示。
raw-no-picture = 此 RAW 文件中没有可显示的图片。
raw-unreadable = 无法读取此 RAW 文件中的图片。
picture-shrunk = 以缩小尺寸显示：图片超出了显卡一次能显示的大小。
picture-frames-cut = 只显示前 { $count } 帧：动画太长，无法全部保存在内存中。

## Camera details

exif-camera = 相机
exif-lens = 镜头
exif-taken = 拍摄时间
exif-exposure = 曝光
exif-aperture = 光圈
exif-iso = ISO
exif-focal-length = 焦距
exif-focal-full-frame = { $focal }（等效全画幅 { $mm } mm）
exif-flash = 闪光灯
exif-flash-fired = 已闪光
exif-flash-off = 未闪光
exif-location = 位置
exif-software = 软件
exif-artist = 作者
exif-copyright = 版权

## Playback through libmpv (Rivet Cinema): when it can't play, what to install and why.

mpv-missing = 要播放视频和音频，请安装 mpv-libs（Fedora）、libmpv2（Debian、Ubuntu）、libmpv1（Ubuntu 22.04）或 mpv（Arch）。
mpv-turned-off = 已设置 RIVET_CINEMA_NO_MPV。
mpv-player-only = 已安装 mpv 播放器，但没有它的库 libmpv。
mpv-not-found = 这台电脑上找不到 libmpv。
mpv-wont-open = { $name } 已安装，但无法打开。{ $error }
mpv-wont-start = 已安装 libmpv，但 mpv 无法启动。
mpv-too-old = 这个 libmpv 对 Rivet Cinema 来说太旧了：它没有 { $name }。
