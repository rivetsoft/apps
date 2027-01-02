# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-snip --help, and what it prints. Keep the commands, their options, FILE and SECONDS as they are; the descriptions are lined up after them by the program.

help-title = Rivet Snip：裁剪并标注截图，以及录制屏幕
help-usage = 用法：
help-desktop-entry = 将 Rivet Snip 添加到应用启动器（仅当前用户）
help-help = 此帮助
help-version = 版本
cli-added = 已添加 { $path }
help-open-file = 打开图片（PNG、JPEG 或 WebP）进行裁剪和标注
help-stdin = 从标准输入读取图片
help-capture =
    截取屏幕并打开它，如有要求
    会先等待
help-clipboard = 打开剪贴板中的图片
help-empty = 不带图片打开：截取一张、打开一张或粘贴一张
help-options = 选项：
help-replace =
    保存时覆盖 FILE。不加此项时，保存会在 FILE 旁边
    新建一个文件，原文件保持不变。
help-compositor =
    用于合成器：对它保存的截图运行 `rivet-snip FILE --replace`，或将 PNG 通过管道
    传给 `rivet-snip -`。在窗口中：Ctrl+C 复制图片，Ctrl+S 保存图片。

## Errors on the command line, after "rivet-snip: ". Clauses in lower case. $error is the system's reason.

error-no-program = 找不到此程序：{ $error }
error-write = 无法写入 { $path }：{ $error }
error-unknown-option = 未知选项 { $option }（参见 --help）
error-window = 无法打开窗口：{ $error }
error-settings = 无法保存设置：{ $error }
error-delay = --delay 需要一个秒数，最多 60

## Why a picture couldn't be opened or taken. $path is a file; $error the reason. Lower-case parts are put after one of the sentences.

cant-open-picture = 无法打开图片：{ $error }。
cant-take-screenshot = 无法截图：{ $error }。
cant-open-clipboard = 无法打开剪贴板中的图片：{ $error }。
cant-read-file = 无法读取 { $path }：{ $error }
cant-open-file = 无法打开 { $path }：{ $error }
cant-save-file = 无法保存 { $path }：{ $error }。
not-a-picture = 这不是可读取的图片（{ $error }）
picture-empty = 图片是空的
cant-read-stdin = 无法读取图片：{ $error }
no-picture-came = 没有收到图片
screenshot-refused = 桌面不允许截图
clipboard-needs-wl-paste = 从命令行读取剪贴板需要 wl-paste（wl-clipboard）
clipboard-no-picture = 剪贴板中没有图片

## File names.

file-screenshot = 截图 { $date }
file-marked = { $name } 已标注
file-picture = 图片

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = 文件
menu-edit = 编辑
menu-view = 查看
menu-help = 帮助
menu-button = 菜单

## Keyboard actions: menu items, Quick Actions, the Keyboard page and the tools' tooltips.

action-take_screenshot = 截图
action-open = 打开…
action-copy = 复制
action-save_as = 另存为…
action-close_after_copying = 复制后关闭
action-remove_mark = 移除标注
action-undo_crop = 撤销裁剪
action-zoom_fit = 缩放以适应
action-actual_size = 实际大小
action-tool_select = 选择
action-tool_crop = 裁剪
action-tool_arrow = 箭头
action-tool_line = 直线
action-tool_box = 方框
action-tool_oval = 椭圆
action-tool_pen = 画笔
action-tool_highlighter = 荧光笔
action-tool_text = 文字
action-tool_number = 编号
action-tool_blur = 模糊
action-about = 关于 Rivet Snip
group-tools = 工具
group-help = 帮助

## Keyboard page: keys that can't be changed. Keep the key names; translate the words in them ("drag", "scroll").

key-paste-a-picture = 粘贴图片
key-clear-the-selection-or-stop-a-crop = 清除选择，或停止裁剪
key-keep-a-line-straight-or-a-shape-square = 保持直线水平垂直，或图形为正方形
key-finish-the-text-start-a-new-line-in-it = 完成文字 / 在其中换行
key-zoom = 缩放
key-move-around-a-zoomed-picture = 在放大的图片中移动
keys-shift-drag = Shift+拖动
keys-ctrl-scroll = Ctrl+滚动
keys-scroll-or-middle-drag = 滚动，或中键拖动

## What each tool does, after its name in its tooltip.

tip-select = 移动标注。
tip-select-remove = 移动标注，或用 { $keys } 移除。
tip-crop = 拖过要保留的部分。
tip-blur = 拖过不想让人看清的部分。
tip-text = 单击，输入，然后按 Enter。
tip-number = 每次单击放置下一个编号。
tip-shape = 按住 Shift 保持水平垂直或正方形。
tip-tool = { $tool }。{ $what }

## The toolbar and the bar at the bottom.

toolbar-save = 保存
toolbar-copy = 复制
colors = 颜色
color-red = 红色
color-orange = 橙色
color-yellow = 黄色
color-green = 绿色
color-blue = 蓝色
color-pink = 粉色
color-white = 白色
color-black = 黑色
widths = 线条粗细
width-thin = 细
width-medium = 中
width-thick = 粗
zoom-fit = 适应

## The picture.

empty-title = 还没有图片
empty-line = 截一张图，用 Ctrl+O 打开图片，或用 Ctrl+V 粘贴一张。
canvas = 图片
drop-open = 拖放以打开
sample-text = 按这个

## The status bar.

said-copied = 已复制到剪贴板
said-saved = 已保存为 { $path }
said-cropped = 已裁剪为 { $width } × { $height }
said-drop-first = 请先复制或保存标注，然后再次拖入图片。

## Questions and the file picker.

ask-close = 不复制也不保存就关闭？
ask-close-button = 关闭
ask-open = 不复制也不保存这张图片就打开另一张？
ask-open-button = 打开另一张
ask-line = 你做的标注会丢失。
ask-keep = 继续编辑
picker-save = 保存图片
picker-open = 打开图片
filter-png = PNG 图片

## Preferences.

prefs-appearance-about = 颜色、风格和文字大小
prefs-keyboard-about = 按键及其作用
about-line = 裁剪并标注截图，然后复制或保存

## Screen recording.

help-record = 选择要录制的内容
help-record-now = 开始录制屏幕
help-record-options = 带声音，或保存为 WebM
help-record-stop = 停止录制并保存
help-video = 打开、复制或裁剪录屏
action-record_screen = 录制屏幕…
record-what = 录制
record-sound = 声音
record-screen = 屏幕
record-window = 窗口
record-region = 区域
record-microphone = 麦克风
record-computer-sound = 电脑声音
record-format = 格式
record-start = 录制
record-cancel = 取消
record-stop = 停止录制
record-close = 关闭
record-open = 打开
record-copy-path = 复制路径
record-trim = 裁剪…
record-save-trimmed = 保存裁剪结果
record-trim-start = 开始
record-trim-end = 结束
record-trim-needs = 裁剪需要 ffmpeg。
record-trim-failed = 无法裁剪录屏：{ $error }
record-saved = 录屏已保存
record-failed = 无法录制屏幕
record-copied-path = 路径已复制
record-drag = 拖动选择要录制的部分。按 Esc 取消。
record-tray-time = 正在录制 { $time }
record-file = 屏幕录制 { $date }
record-file-trimmed = { $name } 裁剪版
record-none-running = 当前没有正在录制的内容
record-already = 已有录制正在进行
record-cant-listen = 无法监听停止指令：{ $error }
record-cant-write = 无法写入 { $path }：{ $error }
record-didnt-start = 录制未能开始：{ $error }
record-nothing = 什么都没有录到。{ $error }
record-no-frame = 无法获取共享屏幕的画面
record-sound-failed = 无法添加声音（{ $error }）。文件保存在 { $path }。
record-no-sound = 没有收到声音，因此录屏无声
record-missing-screen = 请安装带 PipeWire 插件的 GStreamer，或 wf-recorder。
record-missing-encoder = 请为 GStreamer 安装视频编码器（gst-plugins-good 和 gst-plugins-ugly）。
record-missing-portal = 此桌面无法共享屏幕。请安装 xdg-desktop-portal 以及适用于你桌面的后端。
record-missing-window = 录制窗口需要带 PipeWire 插件的 GStreamer，或 gpu-screen-recorder。
record-missing-region = 录制区域需要 wf-recorder 和 slurp。
record-missing-sound = 录制声音需要 ffmpeg。
record-missing-pipewire = 录制声音需要 PipeWire 的 pw-record。

## AI tools

help-mcp = 通过标准输入输出向 AI 助手提供工具
prefs-tools-about = AI 助手可以使用什么，以及何时询问
tool-list_captures = 列出截图和录屏
tool-list_captures-about = 保存在这台电脑上的截图和录屏，最新的在前。
tool-take_screenshot = 截图
tool-take_screenshot-about = 将整个屏幕的图片与其他截图保存在一起。
tool-open_picture = 在 Rivet Snip 中打开图片
tool-open_picture-about = 在 Rivet Snip 窗口中打开图片，供用户裁剪和标注。
tool-start_recording = 录制屏幕
tool-start_recording-about = 录制屏幕，或用户选择的窗口或区域；需要时可同时录音。
tool-stop_recording = 停止录制屏幕
tool-stop_recording-about = 结束 Rivet Snip 正在进行的录制，并保存到“视频”。
