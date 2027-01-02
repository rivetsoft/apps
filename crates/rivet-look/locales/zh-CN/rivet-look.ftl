# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Preferences, the window every app has

prefs-title = 偏好设置
prefs-search = 搜索偏好设置
prefs-search-short = 搜索
prefs-no-pages = 没有匹配的页面
prefs-page-keyboard = 键盘
prefs-page-about = 关于
prefs-page-appearance = 外观
prefs-page-general = 通用
prefs-page-ai-tools = AI 工具

## The Appearance page

appearance-style = 风格
appearance-desktop-colors = 桌面颜色
appearance-follow-desktop-colors = 跟随桌面颜色
appearance-colors = 颜色
appearance-light-or-dark = 浅色或深色
appearance-follow-system = 跟随系统
appearance-light = 浅色
appearance-dark = 深色
appearance-accent = 强调色
appearance-text-size = 文字大小
appearance-text-like-desktop = 与桌面相同
appearance-text-small = 小
appearance-text-medium = 中
appearance-text-large = 大
appearance-desktop-in-charge = 颜色由桌面决定。关闭“跟随桌面颜色”即可在此选择。
palette-from-shell = 在 Rivet Shell 设置中选择的颜色
palette-from-file = 来自 { $file }
palette-matugen-refreshed = Rivet 模板已更新；matugen 已经知道它。
palette-matugen-added = 已向 matugen 添加 Rivet 模板。matugen 下次运行时，Rivet 会随之换色。
style-modern = 现代
style-retro = 复古
style-glass = 玻璃
style-beige = 怀旧米色
strength-calm = 素雅
strength-loud = 鲜艳
style-follow-desktop = 跟随桌面
style-chosen-in-shell = 桌面风格在 Rivet Shell 设置的“外观”页面中选择。
style-glass-everywhere = 这些设置适用于以玻璃风格显示的 Rivetsoft 应用。
style-glow = 按钮发光
style-glow-about = 指向主要按钮时，它们以你的强调色发光，删除和移除则以红色发光。
glass-clarity = 透明度
glass-blur = 模糊
glass-tint = 色调
glass-edge = 边缘
glass-tint-neutral = 中性
glass-tint-accent = 强调色
glass-tint-wallpaper = 壁纸
glass-see-through = 列表和输入框也透明
glass-sheen = 光泽
glass-sheen-about = 面板和弹出窗口顶部洒下一层柔光。
glass-reduce = 降低透明度
glass-reduce-about = 表面几乎不透明，但保留边缘和色调。
glass-no-blur = 此处玻璃基本不透明：窗口背后模糊需要 Softcore、Hyprland、niri 26.04 或 KWin 6.7 及以上版本。
accent-blue = 蓝色
accent-green = 绿色
accent-teal = 青色
accent-purple = 紫色
accent-pink = 粉色
accent-yellow = 黄色
accent-orange = 橙色
accent-red = 红色
accent-gray = 灰色

## About and AI Tools

about-version = 版本 { $version }
about-publisher = 来自 Rivetsoft
about-source = 源代码
tools-access = 访问
tools-let-use = 允许 AI 工具使用 { $app }
tools-let-use-about = 你连接的助手可以使用下列工具，无论窗口是否打开。
tools-ask = 更改前询问
tools-ask-about = 在工具更改任何内容或读取私密内容之前，AI 应用会先询问你。
tools-tools = 工具
tools-reads = 只读
tools-asks-first = 先询问
tools-changes = 会更改
tools-always-asks = 总是询问
tools-off-hint = 打开“允许 AI 工具使用 { $app }”以选择工具。
tools-connect = 连接 AI 应用
tools-copy = 复制 MCP 设置
tools-copy-about = 粘贴到 AI 应用的 MCP 设置中。
tools-copy-this = 此应用
tools-copy-all = Rivetsoft 的应用
tools-copied = 已复制。

## Dialogs and windows

dialog-cancel = 取消
dialog-keep = 保留
dialog-close = 关闭
window-unroll = 展开
window-roll-up = 卷起
window-restore = 还原
window-maximize = 最大化
window-close = 关闭
crash-closed = { $app } 意外关闭
crash-problem = { $app } 遇到问题
crash-saved = 报告已保存在这台电脑上，没有发送到任何地方。
crash-look-over = 名称、文件路径和地址已被去除，但分享前请再检查一遍。
crash-too-long = 报告太长，无法放进链接，因此已复制。请将其粘贴到问题中。
crash-copied = 已复制
crash-copy = 复制报告
crash-open-folder = 打开文件夹
crash-report = 在 GitHub 上报告
crash-report-tip = 新建一个已填好此报告的问题，供你检查后提交

## The file picker Rivet shows when the desktop has none

chooser-open = 打开
chooser-choose-folder = 选择文件夹
chooser-replace = 替换
chooser-save = 保存
chooser-own = 桌面的文件选择器不可用，因此显示 Rivet 自己的。
chooser-up = 上级
chooser-up-tip = 上级文件夹
chooser-folder = 文件夹
chooser-reading = 正在读取文件夹…
chooser-empty = 这里没有可选的内容。请返回上级，或在上方输入文件夹。
chooser-name = 名称
chooser-show = 显示
chooser-no-folder = { $path } 处没有文件夹。
chooser-pick-file = 请先选择一个文件。
chooser-type-name = 请先输入文件名。
chooser-exists = { $name } 已存在。选择“替换”可覆盖它。
chooser-cant-read = 无法读取 { $path }：{ $error }。

## The Keyboard page and Quick Actions (Ctrl+Shift+P)

keys-search = 搜索按键
keys-none-match = 没有匹配的按键
keys-reset-all = 全部重置
keys-reset-all-title = 重置所有按键？
keys-reset-all-line = 你更改过的每个按键都会恢复原样。
keys-press = 请按新按键
keys-no-key = 无按键
keys-add = 添加按键
keys-remove = 删除按键
keys-reset = 重置
keys-change = 更改
keys-used-by = 已被“{ $action }”使用。
keys-replace = 替换
keys-taken-by-desktop = 桌面正在使用这些按键。
keys-needs-ctrl-or-alt = 请加上 Ctrl 或 Alt，以免打字时误触发。
keys-needs-shift = 请加上 Shift：终端中的程序会使用 Ctrl 加字母。
keys-taken-by-softcore = Softcore 正在使用这些按键。
keys-tip = { $tip }（{ $keys }）
quick-actions-hint = 输入命令或选项…
quick-actions-none = 没有匹配的命令
quick-choose = 选择
quick-run = 运行
quick-close = 关闭

## Keyboard page groups, the cards actions are on

group-go = 转到
group-window = 窗口
group-view = 视图
group-edit = 编辑
group-file = 文件
group-tabs = 标签页
group-panes = 窗格

## Standard actions: menu items and the Keyboard page's rows. Menu items in Title Case in English; use your language's convention.

action-quick_open = 快速打开
action-quick_actions = 快速操作
action-preferences = 偏好设置
action-keyboard_shortcuts = 键盘快捷键
action-menu_bar = 菜单栏
action-sidebar = 侧边栏
action-full_screen = 全屏
action-zen = 专注模式
action-zoom_in = 放大
action-zoom_out = 缩小
action-zoom_reset = 实际大小
action-reload = 重新加载
action-find = 查找
action-find_next = 查找下一个
action-find_previous = 查找上一个
action-replace = 替换
action-undo = 撤销
action-redo = 重做
action-select_all = 全选
action-rename = 重命名
action-trash = 移到回收站
action-delete = 永久删除
action-properties = 属性
action-new_window = 新建窗口
action-new_folder = 新建文件夹
action-open = 打开
action-open_folder = 打开文件夹
action-save = 保存
action-save_as = 另存为
action-save_all = 全部保存
action-close_window = 关闭窗口
action-quit = 退出
action-new_tab = 新建标签页
action-close_tab = 关闭标签页
action-reopen_tab = 重新打开关闭的标签页
action-next_tab = 下一个标签页
action-previous_tab = 上一个标签页
action-move_tab_right = 标签页右移
action-move_tab_left = 标签页左移
action-new_pane = 新建窗格
action-next_pane = 下一个窗格
action-previous_pane = 上一个窗格
action-close_pane = 关闭窗格
action-move_pane_forward = 窗格前移
action-move_pane_back = 窗格后移
action-back = 后退
action-forward = 前进
action-up = 打开上级文件夹

## Small shared controls

move-up = 上移
move-down = 下移
remove = 移除
loading = 正在加载
picked = { $choice }，已选择
font-hint = 输入字体名称…
font-none = 没有匹配的字体
toolbar-remove = 从工具栏移除
toolbar-reset = 恢复默认
people-not-email = { $address } 不是电子邮件地址
tabs = 标签页
tabs-unsaved = 更改未保存
tabs-scroll-left = 标签页向左滚动
tabs-scroll-right = 标签页向右滚动
layout-tall = 竖排
layout-fat = 宽排
layout-grid = 网格
layout-side-by-side = 并排
layout-stacked = 堆叠
layout-one = 一次一个
search-clear = 清除搜索
status-dismiss = 忽略
status-undo = 撤销
list-collapse = 折叠
list-expand = 展开
clip-cut = 剪切
clip-copy = 复制
clip-copied = 已复制
clip-paste = 粘贴
clip-select-all = 全选

decor-left = 左
decor-right = 右
decor-center = 居中
decor-look-boxes = 方框
decor-look-circles = 圆形
decor-look-pill = 胶囊
decor-look-lights = 红绿灯
decor-look-glyphs = 仅符号
decor-look-bevels = 斜面
decor-compact = 紧凑
decor-normal = 标准
decor-tall = 较高
decor-unfocused-dim = 变暗
decor-unfocused-hide = 隐藏按钮
decor-unfocused-same = 与聚焦时相同
decor-float = 浮动
decor-tile = 放回列中
window-minimize = 最小化
