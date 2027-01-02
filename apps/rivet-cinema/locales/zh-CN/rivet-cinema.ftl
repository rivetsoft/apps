# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-cinema --help, and what it prints. Keep the command, its options and FILE, FOLDER, PLAYLIST as they are; the descriptions are lined up after them by the program.

help-title = Rivet Cinema：播放文件和文件夹中的视频和音乐
help-usage = 用法：
help-desktop-entry = 将 Rivet Cinema 添加到应用启动器（仅当前用户）
help-help = 此帮助
help-version = 版本
cli-added = 已添加 { $path }
help-open-empty = 不播放任何内容打开：打开文件，或拖入文件
help-play =
    播放这些（文件夹会播放其中所有内容）。如果
    Rivet Cinema 已经打开，会将它们加入其队列
help-new-window = 在单独的窗口中播放这些
help-libmpv =
    Rivet Cinema 通过 libmpv 播放。如果没有，请安装 mpv-libs（Fedora）、libmpv2（Debian、Ubuntu）、
    libmpv1（Ubuntu 22.04）或 mpv（Arch）。

## Errors on the command line, after "rivet-cinema: ". Clauses in lower case. $error is the system's reason.

error-no-program = 找不到此程序：{ $error }
error-write = 无法写入 { $path }：{ $error }
error-unknown-option = 未知选项 { $option }（参见 --help）
error-window = 无法打开窗口：{ $error }
error-settings = 无法保存设置：{ $error }
error-mpris = 桌面的播放器控制无法连接 Rivet Cinema：{ $error }

## The window title, and what the system is told while a video plays.

window-title = { $title } – Rivet Cinema
inhibit-reason = 正在播放视频

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = 文件
menu-edit = 编辑
menu-view = 查看
menu-help = 帮助
menu-button = 菜单
menu-playback = 播放
menu-play = 播放
menu-pause = 暂停
menu-speed = 速度
menu-repeat = 重复
repeat-off = 关闭
repeat-queue = 队列
repeat-one = 此项
menu-shuffle = 随机播放
menu-audio = 音频
menu-subtitles = 字幕
subs-off = 关闭
subs-add = 添加字幕文件…
subs-earlier = 提前
subs-later = 延后
subs-delay = 延迟 { $delay } 秒
audio-none = 无音频

## Tracks: how a menu and Details name each one.

track-number = 音轨 { $id }
track-titled = { $title }（{ $language }）
track-forced = { $track }，强制
lang-en = 英语
lang-fr = 法语
lang-de = 德语
lang-es = 西班牙语
lang-it = 意大利语
lang-pt = 葡萄牙语
lang-nl = 荷兰语
lang-sv = 瑞典语
lang-pl = 波兰语
lang-ru = 俄语
lang-ja = 日语
lang-zh = 中文
lang-ko = 韩语
lang-ar = 阿拉伯语
lang-hi = 印地语

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = 打开文件…
action-open_folder = 打开文件夹…
action-details = 详细信息
action-play_pause = 播放或暂停
action-previous = 上一个
action-next = 下一个
action-start_over = 从头开始
action-slower = 减速
action-faster = 加速
action-normal_speed = 正常速度
action-volume_up = 增大音量
action-volume_down = 减小音量
action-mute = 静音
action-back_5 = 后退 5 秒
action-forward_5 = 前进 5 秒
action-back_10 = 后退 10 秒
action-forward_10 = 前进 10 秒
action-back_1 = 后退 1 秒
action-forward_1 = 前进 1 秒
action-back_30 = 后退 30 秒
action-forward_30 = 前进 30 秒
action-frame_back = 后退一帧
action-frame_forward = 前进一帧
action-next_audio = 下一条音轨
action-next_subtitles = 下一个字幕
action-subtitles_earlier = 字幕提前
action-subtitles_later = 字幕延后
action-queue = 队列
action-on_top = 保持置顶
action-menu_bar = 显示菜单栏
action-about = 关于 Rivet Cinema

## Keyboard page: groups of Rivet Cinema's own, and keys that can't be changed.

group-playback = 播放
group-seek = 跳转
group-audio-and-subtitles = 音频和字幕
key-go-to-a-tenth-of-the-way = 跳到十分之几的位置
keys-0-to-9 = 0 到 9
key-leave-full-screen-or-the-small-window = 退出全屏或小窗口

## The controls under the video. Tooltips, and names for screen readers.

tip-play = 播放
tip-pause = 暂停
tip-play-space = 播放（Space）
tip-pause-space = 暂停（Space）
tip-previous = 上一个
tip-next = 下一个
tip-mute = 静音
tip-unmute = 取消静音
tip-full-screen = 全屏
tip-leave-full-screen = 退出全屏
tip-on-top = 在小窗口中保持置顶
tip-queue = 队列
tip-subtitles = 字幕
tip-audio = 音轨
tip-speed = 速度
tip-speed-keys = 速度（{ $keys }）
keys-and = { $first } 和 { $second }
speed-name = 速度，{ $speed }
speed = { $speed }×
volume-name = 音量
volume-tip = 音量 { $percent }%
seek-name = 跳转
seek-chapter = { $time }  ·  { $chapter }
repeat-tip-off = 重复：关闭
repeat-tip-queue = 重复：队列
repeat-tip-one = 重复：此项
repeat-tip = 重复
shuffle-on = 随机播放：开
shuffle-off = 随机播放：关
described-space = Space

## The video.

video-name = 视频
video-ended = 已播放到队列末尾
video-no-opengl = 此窗口无法显示视频：它没有 OpenGL。
pip-name = 小窗口中的视频
pip-described = Space 暂停播放。Escape 返回完整窗口。
drop-title = 拖放以播放
drop-line = 文件夹和播放列表会加入队列。
empty-title = 没有正在播放的内容
empty-line = 打开视频、音乐或文件夹，或将其拖到这里。
empty-open = 打开文件…
empty-no-mpv = Rivet Cinema 需要 libmpv 才能播放

## The queue beside the video.

queue-title = 队列
queue-files = { $count } 个文件
queue-clear = 清空
queue-clear-tip = 清空队列；正在播放的内容会停止
queue-empty-title = 队列为空
queue-empty-line = 打开文件或文件夹，或将其拖到这里。
queue-row-described = Enter 播放。Delete 移除。Alt 加 Up 或 Down 移动。

## Messages at the bottom for a few seconds. $error is why, from the player.

said-speed = 速度 { $speed }
said-subtitles = 字幕：{ $track }
said-audio = 音频：{ $track }
said-track-off = 关闭
said-sub-delay = 字幕延迟 { $delay } 秒
said-nothing = 那里没有可播放的内容。
said-resumed = 已从 { $time } 开始播放。按 Home 从头开始。
error-subtitles = 无法加载这些字幕。
error-play = 无法播放 { $name }。

## The file picker.

picker-file = 打开视频或音乐文件
picker-folder = 打开文件夹
picker-subtitles = 添加字幕文件

## Details: a window of the file's tracks, size and length. Row names are narrow.

details-title = 详细信息
details-file = 文件
details-length = 时长
details-picture = 画面
details-cover = 封面
details-video = 视频
details-audio = 音频
details-subtitles = 字幕
details-track-codec = { $track }，{ $codec }
details-track-external = { $track }，来自单独的文件
meta-title = 标题
meta-artist = 艺术家
meta-album = 专辑
meta-date = 日期
meta-genre = 流派

## Preferences.

prefs-appearance-about = 颜色、风格和文字大小
prefs-keyboard-about = 按键及其作用
prefs-playback = 播放
prefs-tracks = 音频和字幕
prefs-playback-about = 文件从哪里开始播放，以及视频如何解码
prefs-tracks-about = 播放哪些音轨，以及字幕大小
prefs-card-playback = 播放
prefs-resume = 从上次离开的地方开始
prefs-resume-hint = 适用于超过一分钟的文件。
prefs-hardware = 用显卡解码视频
prefs-hardware-hint = 如果视频出现方块、绿色画面或什么都不显示，请关闭此项。
prefs-languages = 语言
prefs-audio-langs = 音频语言
prefs-sub-langs = 字幕语言
prefs-langs-hint = 语言代码，首选在前。
prefs-subtitles = 字幕
prefs-sub-size = 字幕大小
prefs-window = 窗口
prefs-menubar = 显示菜单栏
about-line = 播放视频和音乐。

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = 通过标准输入输出向 AI 助手提供工具
prefs-tools-about = AI 助手可以使用什么，以及何时询问
tool-now_playing = 查看正在播放的内容
tool-now_playing-about = Rivet Cinema 正在播放的内容：标题、艺术家和文件，以及当前进度和时长。
tool-list_queue = 列出播放队列
tool-list_queue-about = Rivet Cinema 队列中的文件（按顺序），以及正在播放的是哪一个。
tool-play_files = 播放文件
tool-play_files-about = 在 Rivet Cinema 中播放视频或音乐文件、文件夹或播放列表，或将其添加到队列末尾。
tool-control_playback = 控制播放
tool-control_playback-about = 在已打开的 Rivet Cinema 中播放、暂停、停止、跳过或定位。
