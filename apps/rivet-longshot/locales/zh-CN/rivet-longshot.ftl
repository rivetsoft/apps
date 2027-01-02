# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-longshot --help, and what it prints. Keep the command, its options and PICTURE, FOLDER as they are; the descriptions are lined up after them by the program.

help-title = Rivet Long Shot：浏览文件夹中的图片
help-usage = 用法：
help-open-empty = 不带图片打开：打开一张，或拖入一张
help-open-picture = 打开一张图片，并逐张浏览其文件夹中的其余图片
help-open-folder = 打开文件夹中的第一张图片
help-sort =
    按此顺序浏览文件夹（Rivet Files
    会传入它显示该文件夹的顺序）
help-slideshow = 从这张图片开始幻灯片放映
help-desktop-entry = 将 Rivet Long Shot 添加到应用启动器（仅当前用户）
help-help = 此帮助
help-version = 版本
help-keys =
    按键：Left 和 Right 切换，+ 和 - 缩放，0 适应窗口，1 显示 100%，R 和 Shift+R 旋转，H 和 V
    翻转，F5 开始幻灯片放映，F11 全屏，I 显示详细信息，Delete 将图片
    移到回收站。
cli-added = 已添加 { $path }

## Errors on the command line, after "rivet-longshot: ". Clauses in lower case.

error-no-program = 找不到此程序：{ $error }
error-write = 无法写入 { $path }：{ $error }
error-sort = --sort 只接受 name、size、type 或 modified
error-unknown-option = 未知选项 { $option }（参见 --help）
error-window = 无法打开窗口：{ $error }
error-settings = 无法保存设置：{ $error }
error-samples = 无法生成示例图片：{ $error }

## The window title.

window-title = { $name } – Rivet Long Shot

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = 文件
menu-edit = 编辑
menu-view = 查看
menu-help = 帮助
menu-button = 菜单
menu-open-with = 打开方式
menu-copy = 复制
menu-slideshow-speed = 幻灯片放映速度
menu-every-seconds = { $seconds ->
    [1] 每秒
   *[other] 每 { $seconds } 秒
}

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = 打开…
action-open_folder = 打开文件夹…
action-save = 保存旋转后的图片
action-save_as = 保存副本…
action-set_wallpaper = 设为壁纸
action-turn_left = 向左旋转
action-turn_right = 向右旋转
action-flip_across = 水平翻转
action-flip_down = 垂直翻转
action-previous = 上一张
action-next = 下一张
action-first = 第一张图片
action-last = 最后一张图片
action-fit = 适应窗口
action-actual_size = 实际大小
action-details = 详细信息
action-strip = 图片条
action-slideshow = 幻灯片放映
action-about = 关于 Rivet Long Shot

## Keyboard page: keys that can't be changed.

key-copy-the-picture = 复制图片
key-pause-the-slideshow = 暂停幻灯片放映
key-leave-the-slideshow-or-full-screen = 退出幻灯片放映或全屏

## The toolbar: tooltips on its buttons.

tip-open = 打开图片
tip-previous = 上一张
tip-next = 下一张
tip-details = 详细信息
tip-slideshow = 幻灯片放映
tip-turn-right = 向右旋转
tip-turn-left = 向左旋转
tip-zoom-in = 放大
tip-zoom-out = 缩小
tip-flip = 水平翻转
tip-flip-key = 水平翻转（{ $across }）
tip-flip-keys = 水平翻转（{ $across }）；{ $down } 垂直翻转
tip-zoom = 适应窗口或以 100% 显示
tip-zoom-keys = 适应窗口（{ $fit }）或以 100% 显示（{ $actual }）
tip-zoom-fit-key = 适应窗口（{ $fit }）或以 100% 显示
tip-zoom-actual-key = 适应窗口或以 100% 显示（{ $actual }）

## The toolbar: the picture's place in its folder and the zoom level.

count = 第 { $place } 张，共 { $total } 张
zoom-fit = 适应
zoom-percent = { $percent }%
zoom-name = 缩放，{ $level }

## Messages that show for a few seconds at the bottom. $name is a picture's file name; $error is the system's reason.

said-saved-turned = 已保存旋转后的图片。
said-trashed = 已将“{ $name }”移到回收站。
said-copy-saved = 已将副本保存为“{ $name }”。
said-copied = 已复制“{ $name }”。
said-wallpaper = “{ $name }”现在是壁纸。
error-copy-save = 无法将副本保存为“{ $name }”：{ $error }。
error-trash = 无法将“{ $name }”移到回收站（{ $error }）。
error-restore-taken = “{ $name }”仍在回收站中：另一个文件已使用它的名称。
error-restore = 无法还原“{ $name }”（{ $error }）。
error-wallpaper = 无法连接 Rivet Shell 来更改壁纸。
error-read = 无法读取图片（{ $error }）。
error-read-plain = 无法读取图片。
error-copy = 无法复制图片。

## Saving a turned picture: why it didn't work.

error-read-again = 无法再次读取图片（{ $error }）。
error-jpeg-layout = 这个 JPEG 的详细信息排列方式无法安全修改，因此保持原样。
error-write-turned = 无法写入旋转后的图片（{ $error }）。
error-cant-turn-kind = 这种图片无法旋转后保存。
error-permission = 你没有更改这张图片的权限。
error-save-turned = 无法保存旋转后的图片（{ $error }）。

## The file picker.

picker-open-folder = 打开文件夹
picker-open-picture = 打开图片
picker-pictures = 图片
picker-save-copy = 保存副本
picker-kind-pictures = { $kind } 图片

## The picture.

picture-cant-show = 无法显示“{ $name }”
picture-paused = 幻灯片放映已暂停
empty-title = 未打开图片
empty-line = 打开一张图片或将其拖到这里，即可浏览其文件夹。
empty-open = 打开…
drop-to-open = 拖放以打开
arrow-previous = 上一张图片
arrow-next = 下一张图片
arrow-previous-tip = 上一张（Left）
arrow-next-tip = 下一张（Right）
strip-name = 此文件夹中的图片

## A bar over the picture while it's turned or flipped.

turn-view-only = 仅为查看而旋转：这种图片无法旋转后保存。
turn-ask = 已为查看而旋转。要按此方向保存吗？
turn-save = 保存
turn-back = 转回去

## "Save the turned picture?", asked before moving on from a turned picture.

ask-title = 保存旋转后的图片？
ask-save = 旋转后保存
ask-leave = 保持原样
ask-note-only = 只更改标明哪边朝上的信息，因此不会丢失任何像素。
ask-rewrite = 将以相同像素重新写入为 { $kind }。
ask-rewrite-camera = 将以相同像素重新写入为 { $kind }。相机详细信息不会保留。

## The details beside the picture. Row names are narrow; keep them short.

details-kind-size = { $kind } · { $size }
details-picture = 图片
details-camera = 相机
details-size = 尺寸
details-pixels = { $width } × { $height } 像素
details-kind = 类型
details-color = 颜色
details-frames = 帧
details-frames-value = { $frames }，{ $seconds } 秒
details-file-size = 文件大小
details-changed = 修改时间
details-changed-value = { $date } { $time }
details-folder = 文件夹

## Preferences: the line under each page's title, and the About page.

prefs-appearance-about = 颜色、风格和文字大小
prefs-keyboard-about = 按键及其作用
about-line = 浏览文件夹中的图片

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = 通过标准输入输出向 AI 助手提供工具
prefs-tools-about = AI 助手可以使用什么，以及何时询问
tool-list_pictures = 列出文件夹中的图片
tool-list_pictures-about = 文件夹中的图片，按查看器浏览的顺序，附带大小和修改时间。
tool-read_details = 读取图片详情
tool-read_details-about = 图片的像素尺寸、格式、颜色、帧数，以及相机记录的信息：时间、相机、镜头、曝光和地点。
tool-turn_picture = 旋转或翻转图片
tool-turn_picture-about = 将图片旋转四分之一圈、上下颠倒或翻转，并按此保存到文件。
tool-open_picture = 在 Rivet Long Shot 中打开图片
tool-open_picture-about = 在 Rivet Long Shot 窗口中向用户显示图片，并可浏览同一文件夹中的其他图片。
