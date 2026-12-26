# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-notes --help, and what it prints. Keep the command, its options
## (--note, --vault) and FOLDER, PATH, NOTE.md, ID, TITLE as they are.

help-title = Rivet Notes：存放在普通文件夹中的 Markdown 笔记，支持链接、标签和待办
help-usage = 用法：
help-open = 打开窗口（以 FOLDER 作为笔记库，或上次使用的笔记库）
help-note = …并打开该笔记（PATH 从笔记库顶层算起）
help-file =
    在笔记库中打开笔记，定位到某个条目（或 #标题）；
    也可以使用 file:// 地址
help-new = 新建笔记并打开
help-tags = 列出笔记库中的标签，以及每个标签的笔记数
help-vaults = 笔记库和待办标签，供其他 Rivet 应用使用
help-shell-plugin = 作为 Rivet Shell 的笔记插件运行（由 Shell 启动）
help-mcp =
    通过标准输入和输出（MCP）将笔记库作为工具
    提供给 AI 助手，不打开窗口
help-desktop-entry = 将 Rivet Notes 添加到应用启动器（仅限当前用户）
help-help = 显示此帮助
help-version = 显示版本
help-vault =
    任何文件夹都可以作为笔记库：其中的 .md 文件就是笔记，子文件夹就是笔记的文件夹。
    以点开头的文件夹和文件（.git、.obsidian）会被忽略。
cli-new-which-vault = rivet-notes：要用哪个笔记库？(rivet-notes new --vault FOLDER TITLE)
cli-tags-which-vault = rivet-notes：要用哪个笔记库？(rivet-notes tags FOLDER)
cli-new-failed = rivet-notes：无法新建笔记：{ $error }
cli-added = 已添加 { $path }
cli-window-failed = rivet-notes：无法打开窗口：{ $error }
error-no-program = 找不到此程序：{ $error }
error-write = 无法写入 { $path }：{ $error }
desktop-dev-launcher = 启动器条目
untitled = 未命名
duplicate-name = { $name } 副本

## Dates. $us is 1 in American English, which puts the month first. $month and $weekday are
## rivet-i18n's names for them (short or in full, as each note says).

date-day-month = { $month }{ $day }日
date-day-month-year = { $year }年{ $month }{ $day }日
date-weekday-day-month = { $month }{ $day }日{ $weekday }
date-full = { $year }年{ $month }{ $day }日{ $weekday }
date-month-year = { $year }年{ $month }
date-time = { $date } { $time }

## The window: menus. Menu items are Title Case in English.

menu-file = 文件
menu-edit = 编辑
menu-format = 格式
menu-view = 视图
menu-help = 帮助
menu-todos = 待办
menu-switch-vault = 切换笔记库
menu-open-vault = 将文件夹作为笔记库打开…
menu-show-vault-folder = 显示笔记库文件夹
menu-no-vaults = 尚无笔记库
menu-by-folder = 按文件夹
menu-by-tag = 按标签
menu-tags-below = 标签位于文件夹下方
menu-drag-hint = 也可以在侧边栏中拖动面板标题
menu-properties = 属性
menu-live-mode = 实时模式
menu-breadcrumbs = 路径导航
menu-center-notes = 默认居中显示笔记
menu-status-bar = 状态栏
menu-zoom-out = 退出聚焦
menu-about = 关于 Rivet Notes

## The window: messages in the status bar and over the note.

vault-open-title = 将文件夹作为笔记库打开
no-vault = 无笔记库
msg-no-folder = 没有文件夹 { $path }
msg-open-failed = 无法打开 { $path }
msg-save-failed = 无法保存：{ $error }
msg-close-again = 再次关闭将退出且不保存。
msg-merged = 已合并在其他地方对此笔记所做的更改。
msg-copied = 此笔记在其他地方也有更改，因此你的版本保存在“{ $name }”中。
msg-daily-made = 已创建今天的笔记：{ $date }。
msg-daily-folder-failed = 无法创建每日笔记文件夹。请检查你是否有权写入该位置。({ $error })
msg-daily-failed = 无法创建今天的笔记。请检查你是否有权写入每日笔记文件夹。({ $error })
msg-new-failed = 无法新建笔记：{ $error }
msg-exists = 该位置已存在“{ $name }”。
msg-rename-failed = 无法重命名：{ $error }
msg-taken = { $folder } 中已有“{ $name }”。
msg-taken-top = 笔记库顶层已有“{ $name }”。
msg-moved = 已将“{ $name }”移动到“{ $folder }”。
msg-moved-top = 已将“{ $name }”移动到笔记库顶层。
msg-move-failed = 无法移动：{ $error }
msg-duplicate-failed = 无法创建副本：{ $error }
msg-trashed = 已将“{ $name }”移到回收站。
msg-trash-failed = 无法移到回收站（需要 gio）。

## Rivet memories: a vault of what each Rivet (an AI helper in the Riveting app) remembers.
## Rivet memories is its name and stays as it is; Riveting and Burrow Bubble are app names.

memories-ask-title = 将 Rivet memories 添加为笔记库？
memories-ask-line = 每个 Rivet 和每个房间的记忆都是其中的一篇笔记。
memories-ask-add = 添加笔记库
memories-ask-no = 不添加
memories-now-server = 你的 Rivet 现在运行在 Burrow Bubble 上，因此 Rivet memories 显示来自那里的记忆。
memories-now-here = 你的 Rivet 重新在这台电脑上运行，因此 Rivet memories 显示这里的记忆。
memories-stopped = 你的 Rivet 不再运行在 Burrow Bubble 上，因此 Rivet memories 已停止同步。其笔记仍保留在这台电脑上。
memories-added = { $name } 已加入你的笔记库。可从“文件 → 切换笔记库”切换到它。
msg-location-copied = 已复制位置
msg-open-folder-failed = 无法打开文件夹：{ $error }
msg-folder-failed = 无法创建文件夹：{ $error }
msg-bullet-gone = 该条目已不在此笔记中。
msg-block-moved = 该块已移到 { $note }。
msg-no-block = 这里没有可链接的块。
msg-block-id-failed = 无法为该笔记添加块 ID。请检查你是否有权写入。
msg-hide = 隐藏消息
msg-hide-tip = 点击隐藏
tip-keys = { $words } ({ $keys })
top-of-vault = 笔记库顶层

## The toolbar and the status bar.

toolbar-menu = 菜单
toolbar-sidebar = 侧边栏
toolbar-new-or-daily = 新建笔记或每日笔记
toolbar-new-or-daily-keys = 新建笔记 ({ $new }) 或每日笔记 ({ $daily })
toolbar-new-note = 新建笔记
toolbar-daily-note = 每日笔记
toolbar-new-note-tip = 新建笔记
toolbar-peek = Peek：此笔记的详细信息和显示方式
toolbar-graph = 关系图
toolbar-todos = 待办：笔记库中的所有超级待办
toolbar-search = 搜索笔记或 #标签
status-vault-tip =
    { $path }
    从“文件 → 切换笔记库”切换笔记库
status-words = { $count } 个字词

## The window when nothing is open.

empty-title = 尚无笔记
empty-line = 新建一篇笔记，或将 Markdown 文件添加到此文件夹。
empty-new = 新建笔记
empty-pick-left = 从左侧选择一篇笔记
empty-pick-quick = 按 Ctrl+P 选择笔记
empty-or-new = 或按 Ctrl+N 新建笔记
welcome-line = 笔记库就是存放 Markdown 笔记的文件夹。打开一个即可开始。
welcome-recent = 最近的笔记库

## The sidebar: folders and tags, each a panel. Menu items are Title Case.

side-open = 打开
side-new-note = 新建笔记…
side-new-folder = 新建文件夹…
side-rename = 重命名…
side-duplicate = 创建副本
side-trash = 移到回收站…
side-share = 共享…
side-copy-location = 复制位置
side-show-in-folder = 在文件夹中显示
side-open-in-files = 在文件管理器中打开
side-collapse = 折叠
side-expand = 展开
side-collapse-all = 全部折叠
side-expand-all = 全部展开
side-only-tag = 仅显示 #{ $tag }
side-untagged = 无标签
side-no-tags = 尚无标签。可在笔记属性中添加，或在正文中写 #标签。
side-found = 找到 { $count } 个
side-splitter = 在面板之间分配空间
side-splitter-tip = 拖动以分配空间
side-drop-tab = { $panel }（作为标签页）
side-drop-above = { $panel }（上方）
side-drop-below = { $panel }（下方）
side-drop-top = 移到笔记库顶层
side-fold-panel = 折叠此面板
side-panel-bar = 面板标题栏
side-move-panel = 移动{ $panel }
side-tabs = 标签页
side-stacked = 堆叠
side-panel-options = 面板选项
side-panel-options-tip = 面板选项
side-edited = 编辑于 { $date }
panel-folders = 文件夹
panel-tags = 标签

## The note: its header, title and text.

note-reading-view = 阅读视图
note-read = 阅读
note-mode-live = 实时
note-mode-live-tip = 实时模式：除当前行外均渲染显示。点击切换到源码模式
note-mode-source-tip = 源码模式：按原样显示 Markdown。点击切换到实时模式
note-title = 笔记标题
note-title-tip = 点击重命名笔记
note-placeholder = 用 Markdown 书写…
note-text = 笔记
crumb-whole-note = 退出聚焦，显示整篇笔记
crumb-bullet = 退回到此条目
crumb-zoom-out = 退出聚焦
crumb-zoom-out-tip = 退出聚焦 (Esc)
grip-line = 移动此行
grip-lines = 移动这些行
grip-line-tip = 拖动以移动此行
grip-lines-tip = 拖动以移动这些行
memories-not-read = 你的 Rivet 不会读取此笔记：每个 Rivet 只读取自己的记忆、所在房间的记忆和共享记忆。
memories-too-long = 此记忆已超过 { $kb } KB，在删去一些行之前，它的 Rivet 不会再向其中添加内容。

## The note's right-click menus. Menu items are Title Case.

text-undo = 撤销
text-redo = 重做
text-cut = 剪切
text-copy = 复制
text-paste = 粘贴
text-delete = 删除
text-select-all = 全选
text-copy-heading-link = 复制标题链接
text-copy-block-link = 复制块链接
bullet-zoom-in = 聚焦
bullet-fold = 折叠
bullet-unfold = 展开
bullet-copy-link = 复制条目链接
bullet-copy-file-link = 复制文件链接
bullet-move-up = 上移
bullet-move-down = 下移
bullet-indent = 增加缩进
bullet-outdent = 减少缩进
bullet-signifier = 标记符号
bullet-migrate = 迁移到今天
bullet-delete = 删除
signifier-todo = 待办
signifier-done = 已完成
signifier-event = 事件
signifier-note = 笔记
signifier-migrated = 已迁移
signifier-scheduled = 已安排
signifier-cancelled = 已取消

## The format bar over selected text: tooltips and the words shown when an icon is missing.

fmt-code = 代码
fmt-list = 列表
fmt-bulleted-list = 项目符号列表
fmt-numbered-list = 编号列表

## Lists under the cursor (slash commands, links): the keys line at their foot, such as
## "Up/Down choose · Enter add · Esc close". Each word follows its key.

legend-choose = 选择
legend-add = 添加
legend-link = 链接
legend-close = 关闭
legend-open = 打开
legend-create = 创建
legend-insert = 插入
legend-run = 运行
legend-enter-or-tab = Enter 或 Tab

## Questions.

prompt-new-note = 新建笔记
prompt-new-folder = 新建文件夹
prompt-create = 创建
prompt-title = 标题
prompt-folder-name = 文件夹名称
prompt-in = 位于“{ $folder }”
prompt-at-top = 位于笔记库顶层
prompt-rename = 重命名
prompt-new-name = 新名称
prompt-trash-title = 将“{ $name }”移到回收站？
prompt-trash-folder = 该文件夹及其中的笔记将移到回收站。
prompt-trash-note = 你可以从回收站中恢复它。
prompt-trash = 移到回收站
prompt-changed-title = 磁盘上的笔记已更改
prompt-changed-line = 在你有未保存的更改时，另一个程序更改了它。
prompt-changed-load = 加载对方版本
prompt-changed-keep = 保留我的版本

## Peek: the panel on the right about the open note. Card titles are shown in capitals. The
## names in its rows have a narrow column (about 12 letters) before they're cut off.

peek-display = 显示
peek-full-width = 全宽
peek-centered = 居中
peek-reset = 重置
peek-reset-centered = 恢复默认（居中）
peek-reset-full = 恢复默认（全宽）
peek-show-properties = 显示属性
peek-no-note = 打开笔记以查看其详细信息
peek-backlinks = 反向链接  { $count }
peek-links = 链接  { $count }
peek-open-note = 打开此笔记
peek-not-made = 尚未创建
peek-file = 文件
peek-name = 名称
peek-folder = 文件夹
peek-size = 大小
peek-words = 字词
peek-characters = 字符
peek-lines = 行数
peek-reading-time = 阅读时间
peek-minutes = 约 { $count } 分钟
peek-location = 位置
peek-dates = 日期
peek-edited = 编辑时间
peek-created = 创建时间
peek-saved = 保存时间
peek-saving = 尚未保存（正在保存…）
peek-today-at = 今天 { $time }
peek-yesterday-at = 昨天 { $time }
peek-unchanged = 打开后未更改
peek-properties = 属性
peek-no-properties = 无属性
peek-todos = 待办
peek-due = 到期
peek-where = 位置
peek-notes = 笔记
peek-todo-tags = 待办标签

## The Todos page: every super todo in the vault, as a list or a board of three columns.

todos-list = 列表
todos-board = 看板
todos-to-do = 待办
todos-in-progress = 进行中
todos-done = 已完成
todos-no-text = （无文本）
todos-todo = 待办
todos-none = 尚无待办。为待办添加 #{ $tag } 标签即可显示在这里
todos-nothing-matches = 没有匹配项
todos-nothing-here = 这里没有内容
todos-search = 搜索待办
todos-card-described = 打开其所在笔记。左右方向键将其移动一列，空格键勾选
todos-card-tip = 点击打开所在笔记 · 拖动到其他列
todos-row-described = { $note }。空格键勾选
todos-row-described-done = 已完成。{ $note }。空格键勾选
todos-row-tip = 打开 { $note }
todos-open-count = { $count } 项未完成
todos-open = 未完成
todos-all = 全部
todos-by-due = 按到期日期
todos-by-priority = 按优先级
todos-by-note = 按笔记
todos-any-time = 任何时间
todos-overdue = 已逾期
todos-due-today = 今天到期
todos-next-7-days = 未来 7 天
todos-no-date = 无日期
todos-today = 今天
todos-later = 以后
todos-no-priority = 无优先级
todos-low-priority = 低优先级
todos-medium-priority = 中优先级
todos-high-priority = 高优先级
todos-tag = 标签 { $tag }
todos-every-tag = 显示所有标签
todos-only-tag = 仅此标签
todos-changed = 该待办已更改，重新显示。
todos-progress = 进度
todos-priority = 优先级
todos-tags = 标签
todos-mark-done = 标记为已完成
todos-mark-not-done = 标记为未完成
todos-close = 关闭
todos-close-tip = 关闭 (Esc)
todos-remove-due = 移除到期日期
todos-remove-due-tip = 无到期日期
todos-date = 日期…
todos-remove-tag = 移除标签 { $tag }
todos-remove-tag-tip = 移除此标签
todos-add-tag-hint = 添加标签
todos-add-tag = 添加标签
todos-make-plain = 设为普通待办
todos-make-plain-described = 移除其待办标签、到期日期和优先级
todos-make-plain-tip = 恢复为普通待办：移除其待办标签、到期日期和优先级
todos-edit-text = 编辑文本
todos-edit-text-tip = 将光标置于该待办所在行的末尾
due-tomorrow = 明天
due-yesterday = 昨天
due-next-week = 下周
due-late = 逾期 { $count } 天
priority-none = 无
priority-low = 低
priority-medium = 中
priority-high = 高

## Properties: a note's frontmatter, as names and values. Each value has a type.

prop-type-text = 文本
prop-type-number = 数字
prop-type-checkbox = 复选框
prop-type-date = 日期
prop-type-list = 列表
prop-type-tags = 标签
prop-type-link = 链接
prop-type-raw = 原样

## Linking to a heading or block: the kind of each block in the list of suggestions.

target-heading = 标题
target-bullet = 条目
target-paragraph = 段落
target-quote = 引用
target-code = 代码
target-table = 表格
props-add-block = +  添加属性
props-add-block-name = 添加属性
props-add-block-tip = 为此笔记创建 frontmatter 块
props-fold = 折叠属性
props-show = 显示属性
props-add-one = +  添加属性
props-type-is = 类型：{ $kind }
props-type-tip = 类型：{ $kind }（点击更改）
props-type = 类型
props-name = 属性名称
props-add = 添加
props-cancel = 取消
props-property = 属性 { $name }
props-property-described = { $kind }。打开菜单以更改类型、重命名或移除
props-property-tip =
    { $name } · { $kind }
    点击以更改类型、重命名或移除
props-nested = 嵌套 YAML：请在文件中编辑
props-nested-tip = 嵌套 YAML，按原样保留。请在文件文本中编辑。
props-rename = 重命名…
props-remove = 移除
props-remove-property = 移除属性
props-remove-property-tip = 移除此属性
props-remove-item = 移除 { $item }
props-empty = 空
props-value = 值
props-add-item = 添加项目
props-not-a-number = 不是数字
props-date-format = 日期格式为 YYYY-MM-DD
props-pick-date = 选择日期
props-pick-date-tip = 选择日期
props-open-link = 打开链接
props-open-link-tip = 打开链接
props-previous-month = 上个月
props-next-month = 下个月
picker-weekday = { $day ->
    [1] 一
    [2] 二
    [3] 三
    [4] 四
    [5] 五
    [6] 六
   *[7] 日
}

## Quick Open (Ctrl+P), Quick Actions and the template lists: a box to type in over a list.
## Actions are Title Case in English; their groups are shown beside them.

quick-open-hint = 转到笔记…
quick-open-none = 没有匹配的笔记
quick-template-new-hint = 从模板新建笔记…
quick-template-insert-hint = 插入模板…
quick-template-none = 没有匹配的模板
quick-no-templates = 尚无模板。{ $folder } 文件夹中的笔记就是模板。
quick-actions-hint = 输入命令或选项…
quick-actions-none = 没有匹配的命令
qa-group-note = 笔记
qa-group-todos = 待办
qa-group-view = 视图
qa-group-editor = 编辑器
qa-group-theme = 主题
qa-group-app = 应用
qa-group-vault = 笔记库
qa-group-plugin = 插件
qa-new-note = 新建笔记
qa-new-folder = 新建文件夹
qa-new-from-template = 从模板新建笔记…
qa-insert-template = 插入模板…
qa-daily-note = 每日笔记
qa-todos-page = 待办页面
qa-super-todo = 设为超级待办
qa-reading-view = 阅读视图
qa-graph = 关系图
qa-graph-note = 此笔记的关系图
qa-switch-panels = 切换文件夹和标签
qa-sidebar = 侧边栏
qa-peek = Peek
qa-menu-bar = 菜单栏
qa-colored-headings = 彩色标题
qa-zen = 禅模式
qa-zen-dim = 禅模式下淡化其他段落
qa-follow-system = 跟随系统
qa-light = 浅色
qa-dark = 深色
qa-preferences = 偏好设置
qa-keyboard = 键盘快捷键
qa-reload = 重新加载笔记库
qa-switch-to = 切换到 { $name }

## Preferences: its pages (in a sidebar, each with a line under its title) and their cards.
## Keywords are more words the sidebar's search finds a page by: translate them as search
## words, and keep app names (claude, codex) as they are.

page-editor = 编辑器
page-sidebar = 侧边栏
page-vaults = 笔记库
page-modules = 模块
page-plugins = 插件
page-appearance-about = 浅色或深色、强调色、图标和笔记宽度
page-editor-about = 实时或源码编辑、字体、拼写和附件
page-sidebar-about = 文件夹和标签如何共用侧边栏
page-vaults-about = 你的笔记库，以及与你共享的笔记库
page-modules-about = 超级待办、日志块、每日笔记和模板
page-cloud-about = 你的 Burrow 以及与其同步的内容
page-tools-about = AI 助手可以使用什么，以及何时询问
page-plugins-about = 插件为 Rivet Notes 添加了什么，以及启用了哪些
page-keyboard-about = 按键及其作用
page-appearance-keywords = 主题 深色 浅色 颜色 菜单栏 标题
page-editor-keywords = markdown 字体 间距 属性 frontmatter 保存 禅 专注 淡化 拼写 拼写检查 词典 语言
page-sidebar-keywords = 文件夹 标签 面板
page-vaults-keywords = 文件夹 打开 添加 共享
page-modules-keywords = 待办 每日 日志 模板
page-cloud-keywords = 同步 服务器 配对
page-tools-keywords = ai 助手 代理 工具 claude codex
page-plugins-keywords = 插件 扩展 附加组件 面板 模板 命令 plugins
page-keyboard-keywords = 快捷键 按键
page-about-keywords = 版本
about-line = 存放在普通文件夹中的 Markdown 笔记，支持链接、标签和待办。

prefs-icons = 图标
prefs-icon-set = 图标集
prefs-icons-rivet = Rivet 自带
prefs-icons-rivet-tip = Rivet 的图标套件，按你的主题着色
prefs-icons-desktop = 桌面图标主题
prefs-note-width = 默认笔记宽度
prefs-full-width-tip = 文本占满整个窗口
prefs-centered-tip = 文本保持在中间便于阅读的一栏内
prefs-width-hint = 在 Peek 中为某篇笔记选择的宽度会被保留。
prefs-headings = 标题
prefs-colored-headings = 彩色标题
prefs-colored-headings-hint = 在实时模式和阅读视图中，每级标题都使用主题中的一种颜色。
prefs-window = 窗口
prefs-menu-bar = 菜单栏
prefs-status-bar = 状态栏
prefs-breadcrumbs = 在笔记标题上方显示路径导航
prefs-editing-mode = 编辑模式
prefs-source = 源码
prefs-source-tip = 按原样显示 Markdown，带语法颜色
prefs-live-tip = 渲染显示，正在编辑的行除外
prefs-live-hint = 实时：你仍然书写 Markdown，但离开某行后该行会渲染显示。
prefs-attachments = 附件
prefs-attachments-folder = 附件文件夹
prefs-attachments-hint = 拖放到笔记上的文件会复制到这里，并在光标处插入链接；图片会显示在笔记中。
prefs-fonts = 字体
prefs-font-interface = 界面
prefs-font-editor = 编辑器
prefs-font-mono = 等宽
prefs-font-desktop = 与桌面相同 ({ $name })
prefs-font-system = 系统 ({ $name })
prefs-font-same = 与界面相同
prefs-line-spacing = 行距
prefs-compact = 紧凑
prefs-comfortable = 舒适
prefs-roomy = 宽松
prefs-editor-size = 编辑器字号
prefs-small = 小
prefs-medium = 中
prefs-large = 大
prefs-larger = 更大
prefs-font-sample = 笔记使用此字体书写。
prefs-font-sample-code = let code = "in this one";
prefs-mono-hint = 等宽字体用于代码块、`行内代码`和其他嵌入文本。
prefs-show-properties = 在正文上方显示属性（frontmatter）
prefs-autosave = 停止输入一秒后，笔记会自动保存。
prefs-spelling = 拼写
prefs-spell-check = 为拼写错误的单词添加下划线
prefs-spell-none = 安装你所用语言的 Hunspell 词典即可检查拼写。
prefs-spell-language = 语言
prefs-spell-system = 跟随系统
prefs-spell-system-named = 跟随系统：{ $name }
prefs-spell-no-system = 没有适用于系统语言的词典。请选择一个以检查拼写。
prefs-spell-hint = 右键单击带下划线的单词可查看建议。
prefs-zen = 禅模式
prefs-zen-dim = 淡化正在书写的段落以外的内容
prefs-zen-hint = 禅模式只显示笔记。按 Esc 退出。
prefs-zen-hint-keys = 禅模式 ({ $keys }) 只显示笔记。按 Esc 或 { $keys } 退出。
prefs-panels = 面板
prefs-tabs-tip = 文件夹和标签共用侧边栏
prefs-tabs-tip-keys = 文件夹和标签共用侧边栏（按 { $keys } 切换）
prefs-stacked-tip = 标签位于文件夹下方
prefs-super-todos = 超级待办
prefs-super-todos-hint = 带有待办标签的待办会获得到期日期、优先级和标签，并显示在待办页面上。
prefs-journal = 日志块
prefs-journal-hint = 可以折叠、移动、选择和聚焦的条目。无论是否启用，你的列表都保持为普通 Markdown。
prefs-daily = 每日笔记
prefs-daily-hint = 每天一篇笔记，以日期命名。Ctrl+D（或 + 按钮）打开今天的笔记，必要时会自动创建。
prefs-daily-folder = 每日笔记文件夹
prefs-choose = 选择…
prefs-daily-today = 今天的笔记：{ $path }
prefs-daily-today-fresh = 今天的笔记：{ $path }（需要时会创建该文件夹）
prefs-daily-template = 模板
prefs-none = 无
prefs-templates = 模板
prefs-templates-hint = 此文件夹中的笔记都是模板。它们不会出现在搜索、标签和待办页面中。
prefs-templates-folder = 模板文件夹
prefs-templates-none = 尚无模板。向此文件夹添加一篇笔记即可创建模板。
prefs-templates-count = { $count } 个模板。按 Ctrl+Alt+N 可用模板新建笔记。
prefs-your-vaults = 你的笔记库
prefs-none-yet = 尚无。
prefs-forget = 移除
prefs-forget-tip = 从此列表中移除（文件夹保持不变）
prefs-vault-open = 打开
prefs-vault-switch = 切换
prefs-add-memories = 添加 Rivet memories
prefs-add-memories-tip = Riveting 保存每个 Rivet 和房间记忆的位置
prefs-shared = 与我共享
prefs-shared-read = 由 { $name } 共享，可阅读
prefs-shared-change = 由 { $name } 共享，可阅读和更改
prefs-add-shared = 添加到笔记
prefs-add-shared-tip = 在这台电脑上保留一份副本，并与服务器同步

## Burrow Bubble: syncing vaults with a server the person hosts. "Your Burrow" is their server.

cloud-why = 将这台电脑与你的 Burrow 配对，让你的笔记库在每台设备上保持一致。
cloud-settings = 让笔记的外观、字体和编辑器选项在每台已配对的电脑上保持一致。
cloud-sync-vaults = 同步笔记库
cloud-sync-vaults-on = 让在此处开启同步的每个笔记库在每台已配对的设备上保持一致。
cloud-sync-vaults-off = 关闭时，所有笔记库都不会同步。重新开启后，每个笔记库仍按各自的开关同步。
cloud-not-paired-again = 这台电脑已不再与 Burrow Bubble 服务器配对。请重新配对。
cloud-stopped = { $name } 已停止同步。其笔记仍保留在这里和服务器上。
sync-this-vault = 此笔记库
sync-not-paired = 这台电脑已不再与 Burrow Bubble 服务器配对。请在偏好设置中配对。
sync-memories-refused = 你的 Rivet 的记忆会随 Rivet 一起转到 Burrow Bubble：请在 Riveting 中使用 Move My Rivets。
sync-on = { $name } 现在与 Burrow Bubble 同步。
sync-on-again = { $name } 重新与 Burrow Bubble 同步。
sync-bad-folder = 此文件夹无法作为服务器上的笔记库。
sync-folder-failed = 无法为 { $name } 创建文件夹：{ $error }
sync-keep-failed = 无法保存已同步的内容：{ $error }
sync-read-failed = 无法读取 { $path }：{ $error }
sync-trash-failed = 无法将 { $path } 移到回收站：{ $error }
sync-shared-added = { $name } 现已加入笔记，由 { $by } 共享。
sync-other-server = 此笔记库与另一台服务器同步。关闭再重新开启其同步即可改用此服务器。
sync-off = 此笔记库的同步已关闭。
sync-share-ended = { $name } 不再与你共享。其笔记仍保留在这台电脑上。
sync-server-answered = 服务器返回 { $status }。
sync-up-to-date = 已是最新。
sync-sent = 已发送 { $count } 项更改。
sync-got = 已收到 { $count } 项更改。
sync-sent-got = 已发送 { $sent } 项更改，收到 { $got } 项更改。
sync-merged = 已将来自其他设备的更改合并到 { $count } 篇笔记中。
sync-kept-both = 有 { $count } 篇笔记在其他设备上也有更改，已保留两个版本。请通过云图标选择要保留的内容。
sync-synced-vaults = 已同步 { $count } 个笔记库。
sync-ago = 同步于{ $ago }。
sync-just-now = 刚刚同步。
share-ended = { $name } 已不再与你共享此笔记库。其笔记仍保留在这台电脑上。
share-read-only = 由 { $name } 共享，可阅读。你在这里更改的笔记只保留在这台电脑上。
share-by = 由 { $name } 共享。

## Rivet Shell's Notes plugin: an item on the desktop's panel with a menu, and entries in the
## launcher. Plugins and Notes in "Plugins, Notes" are the shell's Settings page and its card.

shell-no-vault = 未选择笔记库
shell-choose-vault = 选择笔记库…
shell-choose-vault-sub = 打开设置，位于“插件 > 笔记”
shell-todos-count = 待办 · { $count }
shell-no-todos = 没有未完成的待办
shell-more = 笔记中还有 { $count } 项…
shell-latest = 最新笔记
shell-open = 打开 { $name }
shell-in = 位于 { $name }
shell-tooltip-due = { $name } · { $count } 项待办到期
shell-due-today = 今天有 { $count } 项待办到期
shell-new-failed = 无法新建笔记
shell-just-now = 刚刚
shell-minutes-ago = { $count } 分钟前
shell-hours-ago = { $count } 小时前
shell-yesterday = 昨天
shell-days-ago = { $count } 天前

## Resolving a note changed on two devices: both versions were kept, the second as a
## "conflict copy". The person keeps one, both, or parts of each.

resolve-this-computer = 这台电脑
resolve-another-device = 其他设备
resolve-whose-mine = 这台电脑的版本
resolve-whose-other = 其他设备的版本
resolve-whose-device = { $device } 的版本
resolve-set-aside = 已将 { $device } 于{ $day }的版本另存。
resolve-same = 两个版本相同，因此副本已移到回收站。
resolve-note-has-all = 笔记已包含副本中的全部内容，因此副本已移到回收站。
resolve-copy-has-all = 副本包含笔记的全部内容且更多，因此副本现在成为笔记。
resolve-note-gone = 笔记已不存在，因此其副本现在成为笔记。
resolve-all-done = 已解决 { $count } 个不会丢失内容的冲突。
resolve-all-left = { $count } 个需要你选择。
resolve-undone = 已恢复两个版本。
resolve-kept-both = 已保留两者。另一个版本现在是一篇独立的笔记。
resolve-kept-both-named = 已保留两者。另一个版本现在是笔记 { $name }。
resolve-kept = 已保留{ $whose }。另一个版本在回收站中。
resolve-kept-parts = 已保留你选择的部分。之前的两个版本都在回收站中。
resolve-banner-copy = 这是{ $whose }，在笔记于两台设备上更改时保留。
resolve-banner-note = 此笔记在两台设备上都有更改，两个版本都已保留。
resolve-resolve = 解决
resolve-not-now = 以后再说
resolve-title = { $name } 的两个版本
resolve-line = 保留一个版本、保留两者，或从每个版本中勾选要保留的部分。
resolve-keep-this = 保留此版本
resolve-keep-whose = 保留{ $whose }
resolve-not-in-version = 此版本中没有
resolve-all-chosen = 每个不同的部分都已选择。
resolve-parts-differ = { $count } 个部分不同。请为每个部分勾选要保留的一方，或两者都选。
resolve-parts-left = { $count } 个不同的部分中还有 { $left } 个需要选择。
resolve-keep-parts = 保留所选部分
resolve-keep-parts-tip = 请先为每个不同的部分勾选一方。
resolve-keep-both = 保留两者
resolve-keep-both-tip = 将{ $whose }保留为一篇独立的笔记。

## Journal blocks, links and the reading view.

journal-links-updated = 已更新指向此标题的 { $count } 个链接。
journal-links-undone = 已恢复该标题及其链接。
msg-block-gone = 该块已不在此笔记中。
msg-heading-gone = 该标题已不在此笔记中。
msg-today-already = 这已经是今天的笔记。
msg-today-open-failed = 无法打开今天的笔记。
msg-today-add-failed = 无法将其添加到今天的笔记。
msg-migrated = 已迁移到今天的笔记。
bullet-links = { $count } 个链接
link-block-gone = 该块已不在 { $note } 中。
link-heading-gone = 该标题已不在 { $note } 中。
drop-to-top = 放下以添加到笔记库顶层
drop-to-folder = 放下以添加到“{ $folder }”
drop-add-failed = 无法添加 { $path }：{ $error }
pasted-name = 粘贴于 { $stamp }
pasted-failed = 无法保存粘贴的图片：{ $error }
read-open-link = 打开 { $name }
read-tag-tip = 显示带有此标签的笔记
read-picture = 图片：{ $name }
read-copy-code = 复制代码
read-code-copied = 已复制代码
read-back = ‹ 返回
read-back-tip = 返回 (Backspace)
read-empty = 此笔记为空。
read-no-note = 此笔记库中没有笔记“{ $name }”。
read-link-refused = Notes 不会打开这种链接。
read-link-ask-title = 在其他应用中打开此链接？
read-link-ask-open = 打开
read-link-ask-always = 始终打开 { $kind }: 链接
read-file-refused = Notes 不会打开 { $name }。它在此笔记库之外，或者打开它可能会运行它。
spell-looking = 正在查找建议…
spell-none = 无建议
spell-add = 添加到词典
spell-ignore = 忽略
zen-leave = 退出禅模式
zen-leave-tip = F12 或 Esc
template-read-failed = 无法读取模板。它可能已被移动或删除。
template-new-failed = 无法新建笔记。请检查你是否有权写入此文件夹。({ $error })

## Share Note: a link anyone can read the note at, made by Burrow Bubble.

share-title = 共享笔记
share-asking = 正在询问 Burrow Bubble…
share-not-paired = 这台电脑已不再与 Burrow Bubble 配对。请在偏好设置中配对。
share-by-link = 通过链接共享
share-by-link-line = 任何拥有链接的人都可以阅读
share-here-only = 只有这台电脑能打开此服务器的地址
share-copy-link = 复制链接
share-copied = 已复制
share-expires = 链接到期
share-never = 永不
share-in-days = { $count } 天后
share-expires-on = { $date } { $time }
share-new-link = 新建链接
share-new-link-tip = 旧链接将失效
share-done = 完成

## The graph: notes as dots, links as lines between them.

graph-image = 笔记及其链接的关系图
graph-vault = 笔记库
graph-this-note = 此笔记
graph-one-link = 1 层链接
graph-two-links = 2 层链接
graph-close = 关闭关系图 (Esc)
graph-filters = 关系图显示的内容
graph-tags = 将标签显示为节点
graph-orphans = 无链接的笔记
graph-templates = 模板
graph-daily = 每日笔记
graph-folder-colors = 按文件夹着色
graph-find = 查找笔记
graph-none = 在这些筛选条件下没有可显示的笔记
graph-open-page = 在关系图页面中打开
graph-no-links = 尚无链接

## The / menu: typing / in a note offers blocks to add, each with a short line under it.

slash-h1 = 标题 1
slash-h1-hint = 大节标题
slash-h2 = 标题 2
slash-h2-hint = 中标题
slash-h3 = 标题 3
slash-h3-hint = 小标题
slash-bullet = 项目符号列表
slash-bullet-hint = 简单列表
slash-numbered = 编号列表
slash-numbered-hint = 带编号的列表
slash-journal = 日志块
slash-journal-hint = 可折叠、移动和链接的条目
slash-todo = 待办
slash-todo-hint = 可勾选的方框
slash-super-todo = 超级待办
slash-super-todo-hint = 带到期日期和优先级的待办
slash-quote = 引用
slash-quote-hint = 单独突出一段文字
slash-code = 代码块
slash-code-hint = 按语言着色的代码
slash-divider = 分隔线
slash-divider-hint = 横跨页面的一条线
slash-link = 链接到笔记
slash-link-hint = 链接另一篇笔记
slash-date = 今天的日期
slash-date-hint = 插入今天的日期
slash-paragraph = 段落
slash-paragraph-hint = 在此条目下写更多内容
slash-table = 表格
slash-table-hint = 行和列
cli-settings-failed = { $program }：无法保存设置：{ $error }

## AI Tools in Preferences: what AI assistants can do in Rivet Notes. Each tool's name, then a
## line about it. A vault is a folder of notes.

tool-list_vaults = 列出笔记库
tool-list_vaults-about = Rivet Notes 已知的笔记库，最近使用的在前，附带每个笔记库的文件夹和笔记数。
tool-search = 搜索笔记
tool-search-about = 按标题、路径或正文中的字词、按标签或两者结合，在笔记库中查找笔记。
tool-open_note = 读取笔记
tool-open_note-about = 笔记的原始 Markdown（包括 frontmatter），以及其标题、标签和待办（各附行号）。
tool-write_note = 写入笔记
tool-write_note-about = 用这段 Markdown 新建笔记，或替换笔记的全部文本。
tool-tick_todo = 勾选或取消勾选待办
tool-tick_todo-about = 将笔记中的某个待办标记为已完成或未完成。

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page. Title Case.

action-new_note = 新建笔记…
action-new_from_template = 从模板新建笔记…
action-daily_note = 每日笔记
action-new_folder = 新建文件夹…
action-rename = 重命名笔记…
action-trash = 将笔记移到回收站…
action-super_todo = 设为超级待办
action-insert_template = 插入模板…
action-copy_block_link = 复制块链接
action-bold = 粗体
action-italic = 斜体
action-strikethrough = 删除线
action-inline_code = 行内代码
action-link = 链接
action-heading_1 = 标题 1
action-heading_2 = 标题 2
action-heading_3 = 标题 3
action-plain_text = 纯文本
action-bulleted_list = 项目符号列表
action-numbered_list = 编号列表
action-todo_list = 待办列表
action-tick_todo = 勾选待办
action-quote = 引用
action-code_block = 代码块
action-journal_block = 日志块
action-reading_view = 阅读视图
action-graph = 关系图
action-switch_panels = 切换文件夹和标签
action-peek = Peek
action-reload = 重新加载笔记库

## The Keyboard page: group headings, and keys that can't be changed.

group-note = 笔记
group-format = 格式
group-journal-blocks = 日志块
group-reading-view = 阅读视图
key-back-forward = 后退 / 前进
keys-mouse-side-buttons = 鼠标侧键
key-close-the-reading-view = 关闭阅读视图
key-back = 返回
key-scroll = 滚动
key-scroll-a-page = 滚动一页
key-top-bottom = 顶部 / 底部
key-indent-outdent-a-bullet = 增加 / 减少条目缩进
key-move-a-bullet-up-down = 上移 / 下移条目
key-fold-unfold-a-bullet = 折叠 / 展开条目
key-select-a-bullet = 选择条目
keys-click-its-dot = 点击其圆点
key-select-the-bullet-above-below = 选择上方 / 下方的条目
key-open-the-selected-bullet-s-menu = 打开所选条目的菜单
keys-shift-f10-or-menu = Shift+F10 或 Menu
key-let-go-of-the-selected-bullet = 取消选择条目
key-zoom-into-a-bullet = 聚焦到条目
keys-ctrl-click-its-dot = Ctrl+点击其圆点
key-zoom-into-out-of-a-bullet = 聚焦到条目 / 退出聚焦
key-zoom-out-one-level = 退出一级
key-zoom-all-the-way-out = 完全退出聚焦
keys-ctrl-esc-or-shift-esc = Ctrl+Esc（或 Shift+Esc）
slash-blocks = 块
read-picture-shown = [图片：{ $name }]
resolve-keep-part = 保留{ $who }的这一部分

## Putting a conflict copy away, when a file can't be changed. $name is a note's file name.

conflict-put-back-failed = 无法恢复 { $name }：{ $error }
conflict-trash-failed = 无法将 { $name } 移到回收站：{ $error }
conflict-save-failed = 无法保存 { $name }：{ $error }
conflict-read-failed = 无法读取 { $name }：{ $error }
conflict-rename-failed = 无法重命名 { $name }：{ $error }
resolve-same-lines = 还有 { $count } 行相同
journal-copied-bullet-link = 已复制指向此条目的链接。
journal-copied-heading-link = 已复制指向此标题的链接。
journal-copied-block-link = 已复制指向此块的链接。
