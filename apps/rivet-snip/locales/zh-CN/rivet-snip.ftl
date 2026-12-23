# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-snip --help, and what it prints. Keep the commands, their options, FILE and SECONDS as they are; the descriptions are lined up after them by the program.

help-title = Rivet Snip：裁剪并标注截图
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

tip-with-keys = { $tip }（{ $keys }）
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
