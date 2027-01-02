# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-color --help, and what it prints. Keep the commands, their options and COLOR as they are; the descriptions are lined up after them by the program.

help-title = Rivet Color：从屏幕上取色并保存在调色板中
help-usage = 用法：
help-desktop-entry = 将 Rivet Color 添加到应用启动器（仅当前用户）
help-help = 此帮助
help-version = 版本
cli-added = 已添加 { $path }
help-open = 打开窗口，显示上次取的颜色
help-open-color = 用一种颜色打开窗口（#d53f8c、rgb(213, 63, 140)…）
help-pick =
    不打开窗口从屏幕取色：复制它，
    保存在历史记录中并输出
help-convert = 以另一种格式输出颜色
help-shell-plugin = Rivet Shell 的 Color 插件（由桌面外壳启动）
help-notes =
    除非 --format 另有指定，复制的内容按窗口中选择的方式（复制为）写出。
    取色在 niri 上使用 niri 自带的取色器，已安装 hyprpicker 时使用它，在允许程序读取屏幕的
    其他合成器上使用 grim 和 slurp，在 GNOME 和 KDE 上使用桌面的
    取色器。

## Errors on the command line, after "rivet-color: ". Clauses in lower case. $error is the system's reason.

error-no-program = 找不到此程序：{ $error }
error-write = 无法写入 { $path }：{ $error }
error-unknown-option = 未知选项 { $option }（参见 --help）
error-window = 无法打开窗口：{ $error }
error-settings = 无法保存设置：{ $error }
error-format = --format 可用 hex、rgb、hsl 或 oklch
error-not-color = { $text } 不是颜色（试试 #d53f8c、rgb(213, 63, 140) 或 hsl(329, 64%, 54%)）
error-unknown-option-or-color = 未知选项或颜色 { $option }（参见 --help）
error-copy = 无法复制（请安装 wl-clipboard）

## Notices after picking with no window (rivet-color pick, often on a key), and in the panel. $code is the color in the format chosen, such as "#d53f8c".

notice-copied = 已复制 { $code }
notice-picked = 已取色 { $code }
notice-install-clipboard = 安装 wl-clipboard 才能同时复制。
notice-cant-pick = 无法取色

## Why a color couldn't be picked. Sentences; keep the program names.

pick-cant-run = 无法运行 { $program }：{ $error }。
pick-cant-read = 无法读取那里的屏幕。
pick-needs-tools = 在此桌面上取色需要 hyprpicker，或 grim 和 slurp。请安装其中之一以从屏幕取色。
pick-unsupported = 此桌面无法从屏幕取色。

## The menus. Menu items are Title Case in English; use your language's convention.

menu-edit = 编辑
menu-view = 查看
menu-help = 帮助
menu-button = 菜单
menu-color = 颜色
menu-add-to-palette = 添加到调色板
menu-remove-from-history = 从历史记录中移除
menu-remove-from-palette = 从调色板中移除

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-pick = 从屏幕取色
action-copy = 复制
action-new_palette = 新建调色板
action-rename_palette = 重命名调色板…
action-delete_palette = 删除调色板…
action-clear_history = 清除历史记录…
action-about = 关于 Rivet Color
group-color = 颜色
group-help = 帮助

## Keyboard page: keys that can't be changed.

key-show-a-color-code-pasted-in = 显示粘贴的颜色代码
key-move-a-slider = 移动滑块
key-stop-picking = 停止取色
keys-arrow-keys = 方向键

## The toolbar.

toolbar-picking = 取色中…
tip-pick = 单击屏幕上任意位置以获取其颜色
field-code = 颜色代码
copy = 复制
copy-as = 复制为

## The left side: the color being looked at.

current-color = 当前颜色 { $code }
copy-format = 复制 { $format } { $code }
heading-contrast = 对比度
contrast-on-white = 白底
contrast-on-black = 黑底
grade-aa-large = AA 大号文字
grade-too-faint = 对文字来说太淡
contrast-row = 对比度 { $name }：{ $ratio }  { $grade }
heading-adjust = 调整
slider-hue = 色相
slider-saturation = 饱和度
slider-lightness = 亮度
slider-degrees = { $n } 度
slider-percent = 百分之 { $n }

## The right side: what goes with the color, the palettes and the history.

heading-shades = 深浅
heading-harmonies = 配色
heading-palettes = 调色板
heading-history = 历史记录
harmony-complementary = 互补色
harmony-analogous = 类似色
harmony-triadic = 三角色
harmony-split = 分裂互补色
harmony-square = 正方形
history-clear = 清除历史记录
history-empty = 你取过或复制过的颜色会显示在这里。
palette-desktop = 桌面颜色
palette-none = 没有调色板
palette-choice = 调色板
palette-empty = 此调色板为空。“添加颜色”会把左侧的颜色放进来。
palettes-none-yet = 还没有调色板。“新建调色板”会用这个颜色开始一个。
palette-new = 新建调色板
tip-palette-new = 用这个颜色开始一个调色板
palette-delete = 删除
palette-rename = 重命名
palette-add = 添加颜色
tip-palette-add = 将此颜色添加到调色板
palette-default = 调色板
palette-numbered = 调色板 { $n }

## Questions.

clear-title = 清除历史记录中的 { $count } 种颜色？
delete-title = 删除调色板“{ $name }”？
delete-button = 删除调色板
delete-line = 它的文件也会被删除。
rename-title = 重命名调色板
rename-hint = 调色板名称

## The status bar. $code is a color, such as "#d53f8c"; $palette a palette's name; $error the system's reason.

said-picking = 单击屏幕上任意位置的颜色。Escape 停止。
said-already = { $code } 已在 { $palette } 中
said-added = 已将 { $code } 添加到 { $palette }
said-cant-save = 无法保存 { $palette }：{ $error }
said-cant-save-new = 无法保存调色板：{ $error }
said-cant-rename = 无法重命名调色板：{ $error }
status-kept = 历史记录中 { $colors } 种颜色 · { $palettes } 个调色板

## Preferences.

prefs-appearance-about = 颜色、风格和文字大小
prefs-keyboard-about = 按键及其作用
about-line = 从屏幕上取色并保存在调色板中

## Rivet Shell's Color plugin: the panel item, its menu and @color in the launcher.

shell-pick = 取色
shell-open = 打开 Rivet Color
shell-recent = 最近
shell-recent-empty = 你取过的颜色会显示在这里
shell-copy-as = 复制为 { $format }
shell-tooltip = 上次取色：{ $code }。中键单击以取色。
shell-tooltip-none = 从屏幕取色
shell-cant-copy = 无法复制 { $code }
shell-install-clipboard = 安装 wl-clipboard 才能从面板复制。
shell-not-color = 那不是颜色
shell-not-color-line = 请输入类似 #d53f8c、rgb(213, 63, 140) 或 hsl(329, 64%, 54%) 的颜色。

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = 通过标准输入输出向 AI 助手提供工具
prefs-tools-about = AI 助手可以使用什么，以及何时询问
tool-convert = 转换颜色
tool-convert-about = 将颜色写成十六进制、RGB、HSL 和 OKLCH。
tool-check_contrast = 检查对比度
tool-check_contrast-about = 测量一种颜色的文字在另一种颜色上的醒目程度（1 到 21），以及普通文字和大号文字是否达到 WCAG AA 和 AAA。
tool-list_shades = 列出颜色的深浅
tool-list_shades-about = 查看某个颜色由浅到深的均匀色阶，最浅的在前。
tool-list_harmony = 列出搭配的颜色
tool-list_harmony-about = 查看与某个颜色搭配的颜色：互补、类似、三角、分裂互补或方形配色，从该颜色本身开始。
tool-list_history = 列出选取过的颜色
tool-list_history-about = 查看最近选取和复制的颜色，最新的在前。
tool-list_palettes = 列出调色板
tool-list_palettes-about = 查看已保存的调色板，包括其中的颜色及颜色名称。
tool-add_to_palette = 将颜色添加到调色板
tool-add_to_palette-about = 将颜色保存到调色板，可附上名称。
tool-pick_color = 启动屏幕取色器
tool-pick_color-about = 启动取色器，让用户从屏幕上选取颜色。
