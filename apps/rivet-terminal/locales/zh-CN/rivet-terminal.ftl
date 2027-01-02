# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Command line

help =
    Rivet Terminal：带标签页和分屏窗格的终端，使用你桌面的颜色

    用法：
      rivet-terminal                    打开一个运行你的 shell 的窗口
      rivet-terminal -d, --directory DIR
                                        在 DIR 中启动
      rivet-terminal -e PROGRAM [ARGS...]
                                        运行 PROGRAM 而不是 shell（-e 之后的全部内容）
      rivet-terminal --separate         打开一个不加入已运行的 Rivet Terminal 的窗口
                                        （其标签页和窗格无法移到其他窗口）
      rivet-terminal mcp                通过标准输入输出向 AI 助手提供工具
      rivet-terminal --install-desktop-entry
                                        将 Rivet Terminal 添加到应用启动器（仅当前用户）
      rivet-terminal -h, --help         此帮助
      rivet-terminal -V, --version      版本

    在窗口中：Ctrl+Shift+T 新建标签页，Ctrl+Shift+Enter 新建窗格，Ctrl+Shift+P 所有命令。
cli-added = 已添加 { $path }
cli-unknown = 未知选项 { $option }（参见 --help）
error-find-program = 找不到此程序：{ $error }
error-settings = 无法保存设置：{ $error }
error-write = 无法写入 { $path }：{ $error }
error-window = 无法打开窗口：{ $error }

## Tabs and panes

term-fallback = 终端
pane-name = 终端，第 { $number } 个窗格，共 { $total } 个
program-ended = 程序已结束
a-program = 某个程序
move-pane = 移动窗格
move-pane-tip = 拖到另一个窗格上可交换，拖出窗口可移动它
select-first = 请先选择一些文字
layout-flash = 布局：{ $name }
new-tab-tip = 新建标签页（Ctrl+Shift+T）
layout-tip = 布局：{ $name }（Ctrl+Shift+L 切换下一个）
new-pane-tip = 在此窗格旁新建窗格（Ctrl+Shift+Enter）
drop-to-paste = 拖放以粘贴路径
sync-failed = 设置未能同步。
sync-fix = 偏好设置…

## Menus

menu-menu = 菜单
menu-file = 文件
menu-edit = 编辑
menu-view = 查看
menu-help = 帮助
menu-layout = 布局
menu-find = 查找…
menu-usual-size = 常规大小
menu-hide-menu-bar = 隐藏菜单栏
menu-show-menu-bar = 显示菜单栏
menu-about = 关于 Rivet Terminal
menu-detach-pane = 分离窗格
menu-move-pane-to = 将窗格移到
menu-detach-tab = 分离标签页
menu-move-tab-to = 将标签页移到

## Find bar

find-hint = 在回滚内容中查找
find-none = 无
find-older-tip = 更早（Enter）
find-newer-tip = 更新（Shift+Enter）
find-close-tip = 关闭（Esc）

## Questions before closing

close-pane-title = { $what } 正在运行，要关闭此窗格吗？
close-pane-line = 它将被停止。
close-tab-title = { $what } 正在运行，要关闭此标签页吗？
close-tab-line = 其窗格中运行的所有内容都将被停止。
close-window-title = { $what } 正在运行，要关闭此窗口吗？
close-window-line = 其中运行的所有内容都将被停止。
quit-title = { $what } 正在运行，要退出吗？
quit-line = 窗口中运行的所有内容都将被停止。
quit-line-all = 所有窗口中运行的所有内容都将被停止。

## All Commands and the theme chooser

quick-group-go = 转到
quick-group-layout = 布局
quick-group-theme = 主题
quick-group-app = 应用
quick-move-pane-to = 将窗格移到 { $name }
quick-move-pane-forward = 将窗格向前移
quick-move-pane-back = 将窗格向后移
quick-copy-on-select = 选中即复制
quick-color-theme = 颜色主题…
quick-follow-system = 跟随系统
quick-light = 浅色
quick-dark = 深色
quick-hint = 运行命令…
quick-empty = 没有匹配的命令
quick-legend = Up/Down 选择   ·   Enter 运行   ·   Esc 关闭
themes-hint = 为终端选择颜色主题…
themes-empty = 没有匹配的主题
themes-legend = Up/Down 预览   ·   Enter 选择   ·   Esc 保留当前主题
theme-follow-app = 跟随应用颜色

## Keyboard page

group-tabs-and-panes = 标签页和窗格
group-text = 文字
action-next_layout = 下一个布局
action-zoom_pane = 放大窗格
action-copy = 复制
action-paste = 粘贴
action-find = 在回滚内容中查找
action-clear_scrollback = 清除回滚内容
action-scroll_line_up = 向上滚动一行
action-scroll_line_down = 向下滚动一行
action-scroll_page_up = 向上滚动一页
action-scroll_page_down = 向下滚动一页
action-scroll_top = 滚动到顶部
action-scroll_bottom = 滚动到底部
action-zoom_in = 放大文字
action-zoom_out = 缩小文字
action-zoom_reset = 常规文字大小
action-quick_actions = 所有命令
action-color_theme = 颜色主题…
key-open-a-link = 打开链接
keys-ctrl-click = Ctrl+单击
key-select-a-word-a-line = 选择一个词 / 一行
keys-double-triple-click = 双击 / 三击

## Preferences

prefs-terminal = 终端
prefs-behavior = 行为
prefs-appearance-about = 颜色、风格和文字大小
prefs-terminal-about = 终端的颜色、字体和光标
prefs-behavior-about = 新标签页运行什么、回滚内容和关闭
prefs-cloud-about = 你的 Burrow，以及与它同步的内容
prefs-keyboard-about = 按键及其作用
section-window = 窗口
menu-bar = 菜单栏
menu-bar-hint = 隐藏时，其菜单会收进菜单按钮。Ctrl+Shift+M 显示或隐藏它。
section-colors = 颜色
color-theme = 颜色主题
follow-app-colors = 跟随应用颜色
themes-dark = 深色
themes-light = 浅色
bold-bright = 粗体文字使用亮色
section-text = 文字
font = 字体
font-system = 系统（{ $name }）
size = 大小
padding = 周围留白
cursor = 光标
cursor-block = 方块
cursor-beam = 竖线
cursor-underline = 下划线
section-starting = 启动
run = 运行
login-shell-hint = 你的登录 shell
run-hint = 留空则运行你的登录 shell。新标签页和窗格会在你当前所在的文件夹中启动。
section-scrollback = 回滚
lines-kept = 保留行数
lines-hint = 适用于从现在起打开的标签页和窗格。
section-selecting = 选择和响铃
copy-on-select = 选中文字后立即复制
flash-bell = 响铃时闪烁窗格
section-closing = 关闭
confirm-close = 程序运行时关闭前先询问
confirm-close-hint = 仅当 shell 以外的程序（编辑器、构建、ssh…）在运行时。
cloud-why = 将这台电脑与你的 Burrow 配对，让 Terminal 的设置在每台电脑上保持一致。
cloud-settings = 让 Terminal 的外观、字体和按键在每台已配对的电脑上保持一致。
keys-plain-ctrl = 普通的 Ctrl+字母会发送给终端中的程序，所以 Terminal 自己的按键使用 Ctrl+Shift。
about-line = 带标签页和分屏窗格的终端，采用 Rivetsoft 应用的外观。
about-emulation = 终端模拟由 alacritty_terminal（Apache-2.0）提供。

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = AI 助手可以使用什么，以及何时询问
tool-list_sessions = 列出打开的终端
tool-list_sessions-about = 查看 Rivet Terminal 中打开的终端，包括每个终端的编号、窗口、标签页、文件夹和正在运行的内容。
tool-read_output = 读取终端输出
tool-read_output-about = 读取终端的最后几行，包括已滚出视野的内容。
tool-run_command = 在新标签页中运行命令
tool-run_command-about = 在 Rivet Terminal 中打开新标签页，并在用户的 shell 中运行命令，用户可以看到。
