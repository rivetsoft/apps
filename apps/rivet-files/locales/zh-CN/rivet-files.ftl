# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Preferences pages: the sidebar names, each page's title and the line under it.

prefs-views = 视图
prefs-behavior = 行为
prefs-menu = 菜单
prefs-modules = 模块
prefs-system = 系统
prefs-plugins = 插件
prefs-menu-title = 菜单和工具栏
prefs-appearance-about = Rivet Files 的外观：风格、颜色、图标和字体
prefs-views-about = 文件夹如何显示其中的文件
prefs-behavior-about = 点击、删除和键盘如何工作
prefs-menu-about = 是否显示菜单栏，以及工具栏的按钮
prefs-modules-about = 可开启或关闭的额外工具
prefs-system-about = Rivet Files 如何与桌面和终端配合
prefs-ai-tools-about = AI 助手可以使用什么，以及何时询问
prefs-plugins-about = 插件为 Rivet Files 添加的功能，以及哪些已开启
prefs-keyboard-about = 按键及其功能

## Messages after an action: short lines in the status bar.

flash-opening = 正在打开“{ $name }”…
flash-restore-to-open = 请先从回收站还原该项目再打开。
flash-cut = 已剪切 { $count } 个项目。粘贴即可移动。
flash-copied = 已复制 { $count } 个项目。粘贴即可复制。
flash-undo = 撤销：{ $what }
flash-redo = 重做：{ $what }
flash-nothing-to-undo = 没有可撤销的操作
flash-nothing-to-redo = 没有可重做的操作
flash-bookmarked = 已将“{ $name }”加入书签
flash-location-copied = 位置已复制
flash-safe-to-remove = 现在可以安全移除 { $name }
flash-window-failed = 无法打开窗口：{ $error }
flash-vim-keys-on = Vim 按键已开启：按 / 搜索，或在“偏好设置”的“行为”中关闭
flash-menu-bar-hidden = 菜单栏已隐藏。
flash-menu-bar-hidden-key = 菜单栏已隐藏。按 { $key } 可重新显示。
flash-desktop-colors = 桌面颜色已更改，Rivet 现已采用新颜色。

## Names for new items, before the person renames them.

new-folder-name = 未命名文件夹
new-file-name = 未命名文档

## Error windows: a title, and a line saying what happened.

error-open-title = 无法打开
error-open-file-title = 无法打开文件
error-open-edit-title = 无法打开 Rivet Edit
error-open-diskjockey-title = 无法打开 Rivet Disk Jockey
error-open-longshot-title = 无法打开 Rivet Long Shot
error-terminal-title = 无法打开终端
error-eject-title = 无法弹出
error-run-title = 无法运行
error-undo-rename-title = 无法撤销重命名
error-gone = { $path } 已不存在。
error-eject = { $name } 正忙，或你没有卸载它的权限。
error-already-exists = “{ $name }”已存在。

## Status bar

status-vim-visual = -- VISUAL --

## The menu bar. Menu names are short; the bar is narrow.

menu-file = 文件
menu-edit = 编辑
menu-view = 视图
menu-go = 转到
menu-bookmarks = 书签
menu-help = 帮助
menu-empty-trash = 清空回收站
menu-undo-what = 撤销{ $what }
menu-redo-what = 重做{ $what }
menu-cut = 剪切
menu-copy = 复制
menu-paste = 粘贴
menu-bulk-rename = 批量重命名…
menu-restore = 还原
menu-thumbnails = 图片缩略图
menu-sort = 排序方式
menu-connect-to-server = 连接到服务器…
menu-about = 关于 Rivet Files
menu-leave-zen = 退出专注模式
menu-show-menu-bar = 显示菜单栏
menu-customize-toolbar = 自定义工具栏…
menu-reset-toolbar = 重置工具栏
menu-edit-location = 编辑位置
menu-open-in-new-tab = 在新标签页中打开
menu-open = 打开
menu-rename-bookmark = 重命名…
menu-remove-bookmark = 移除
menu-unmount = 卸载
menu-open-in-diskjockey = 在 Rivet Disk Jockey 中打开

## Sorting, in the View menu and the column headers' menu.

sort-by-name = 按名称
sort-by-size = 按大小
sort-by-type = 按类型
sort-by-modified = 按修改日期
sort-reversed = 倒序
sort-folders-first = 文件夹优先

## What an action undoes, after "Undo" or "Redo" in the Edit menu and the status bar.
## $count is the number of items; $name is a file's name.

undo-copy = { $count ->
    [1] 复制
   *[other] 复制（{ $count } 个项目）
}
undo-move = { $count ->
    [1] 移动
   *[other] 移动（{ $count } 个项目）
}
undo-trash = { $count ->
    [1] 移到回收站
   *[other] 移到回收站（{ $count } 个项目）
}
undo-restore = { $count ->
    [1] 还原
   *[other] 还原（{ $count } 个项目）
}
undo-rename = { $count ->
    [1] 重命名
   *[other] 重命名（{ $count } 个项目）
}
undo-rename-to = 重命名为“{ $name }”
undo-create = 创建“{ $name }”

## What an action did, shown in the status bar with an Undo button.
## $count is the number of items; $name is the file's name when there is one.

done-copied = { $count ->
    [1] 已复制“{ $name }”。
   *[other] 已复制 { $count } 个项目。
}
done-moved = { $count ->
    [1] 已移动“{ $name }”。
   *[other] 已移动 { $count } 个项目。
}
done-trashed = { $count ->
    [1] 已将“{ $name }”移到回收站。
   *[other] 已将 { $count } 个项目移到回收站。
}
done-restored = { $count ->
    [1] 已还原“{ $name }”。
   *[other] 已还原 { $count } 个项目。
}
done-renamed-many = 已重命名 { $count } 个项目。
done-renamed = 已重命名为“{ $name }”。

## Window buttons, for screen readers.

window-minimize = 最小化
window-restore = 还原
window-maximize = 最大化
window-close = 关闭

## Tooltips on the toolbar and status bar buttons.

tip-back = 后退
tip-forward = 前进
tip-up = 打开上级文件夹
tip-type-location = 输入位置
tip-search = 搜索
tip-icon-view = 图标视图
tip-list-view = 列表视图
tip-compact-view = 紧凑视图
tip-column-view = 分栏视图
tip-show-hidden = 显示隐藏文件
tip-sidebar = 显示或隐藏侧边栏
tip-peek = 显示或隐藏 Peek 面板
tip-filters = 筛选
tip-menu = 菜单
tip-menu-key = 菜单（按 { $key } 重新显示菜单栏）
tip-new-tab = 新建标签页
tip-show-places = 显示位置
tip-show-tree = 显示文件夹树
tip-hide-sidebar = 隐藏侧边栏 (F9)
tip-show-sidebar = 显示侧边栏 (F9)
tip-hide-peek = 隐藏 Peek 面板 (F11)
tip-show-peek = 显示 Peek 面板 (F11)
tip-zoom-out = 缩小
tip-zoom-in = 放大
tip-eject = 弹出

## For screen readers.

a11y-toolbar = 工具栏
a11y-zoom = 缩放
a11y-disk-full = 已用 { $percent }%

## The location bar and search.

location-hint = 输入路径，例如 /home 或 ~/Documents
error-location-title = 找不到位置
error-location = “{ $location }”不存在。
search-hint = 筛选此文件夹
search-tip = 按 Enter 也会搜索子文件夹
search-subfolders = 搜索子文件夹
crumb-search = 在 { $folder } 中搜索“{ $query }”

## The status bar at the bottom of the window.

status-searching = 正在搜索… 已找到 { $count } 个
status-items = { $count } 个项目
status-folder-selected = 已选择“{ $name }”（包含 { $count } 个项目）
status-file-selected = 已选择“{ $name }”（{ $size }）
status-folders-selected = 已选择 { $count } 个文件夹
status-items-selected = 已选择 { $count } 个项目（{ $size }）
status-folders-and-items-selected = 已选择 { $folders } 个文件夹，另有 { $count } 个项目（{ $size }）
status-op = { $verb }“{ $name }”…
status-op-count = { $verb }“{ $name }”…（第 { $at } 个，共 { $total } 个）

## The sidebar.

sidebar-my-computer = 我的电脑
sidebar-bookmarks = 书签
sidebar-devices = 设备
sidebar-network = 网络
sidebar-places = 位置
sidebar-folders = 文件夹

## Places: names of folders and locations. The user folders (Desktop, Documents…) show their real names when they have one.

place-home = 主文件夹
place-file-system = 文件系统
place-recent = 最近使用
place-trash = 回收站
place-network = 网络
place-network-tip = 已挂载的网络共享
place-desktop = 桌面
place-documents = 文档
place-music = 音乐
place-pictures = 图片
place-videos = 视频
place-downloads = 下载
place-host-files = 主机系统文件
place-host-files-tip = 电脑本身的系统文件夹，而不是 Flatpak 中的副本

## Buttons used in several windows.

button-create = 创建
button-rename = 重命名
button-open = 打开
button-remove = 移除
button-delete-permanently = 永久删除
button-move-to-trash = 移到回收站

## The Compress window: makes an archive (zip, tar…) of the selected items.

compress-title = 压缩
compress-what = { $count ->
    [1] 将“{ $name }”制作成压缩文件
   *[other] 将 { $count } 个项目制作成压缩文件
}
compress-name = 压缩文件名
compress-format = 格式
compress-not-installed = 此系统未安装

## Rename and New Folder / New Document windows.

rename-title = 重命名
new-folder-title = 新建文件夹
new-document-title = 新建文档
new-in-folder = 位于“{ $folder }”
new-folder-hint = 文件夹名称
new-file-hint = 文件名
new-problem-slash = 名称不能包含“/”。
new-problem-dots = 该名称已被系统占用。
new-problem-exists = 这里已有“{ $name }”。
new-hidden-note = 以点开头，因此会被隐藏。
error-invalid-name-title = 名称无效
error-name-slash = 名称不能包含“/”。
error-name-empty-or-slash = 名称不能为空，也不能包含“/”。
error-name-used-title = 名称已被使用
error-name-used-folder = 此文件夹中已有“{ $name }”。
error-rename-title = 无法重命名
error-could-not-rename-title = 无法重命名
error-rename = 未能重命名为“{ $name }”：{ $error }。
error-create-title = 无法创建
error-create = 未能创建“{ $name }”：{ $error }。
error-permissions-title = 无法更改权限
error-file-picker-title = 无法更改文件选择器
error-command-title = 无法创建 rivet-files 命令

## Confirmations.

empty-trash-title = 清空回收站？
empty-trash-line = { $count } 个项目将被永久删除。此操作无法撤销。
close-title = 停止并关闭？
close-yes = 停止并关闭
close-no = 继续进行
close-line = { $action }尚未完成，关闭会使其中途停止。
bookmark-rename-title = 重命名书签
bookmark-rename-hint = 名称

## The Delete window.

delete-title = { $count ->
    [1] 删除“{ $name }”？
   *[other] 删除 { $count } 个项目？
}
delete-summary = { $kind ->
    [folders] { $folders } 个文件夹
    [files] { $files } 个文件
   *[both] { $folders } 个文件夹，{ $files } 个文件
} · { $size }
delete-size-at-least = 至少 { $size }
delete-more = …还有 { $count } 个
delete-trash-line = 移到回收站后仍可恢复。永久删除无法撤销。
delete-permanent-line = 这些项目将被永久删除。此操作无法撤销。

## The Open With window.

open-with-title = { $count ->
    [1] 打开“{ $name }”
   *[other] 打开 { $count } 个文件
}
open-with-search = 搜索应用
open-with-none = 没有匹配的应用
open-with-recommended = 推荐
open-with-other = 其他应用
open-with-default = 默认
open-with-remember = 始终用于此类文件
open-with-show-recommended = 仅显示推荐应用
open-with-show-all = 显示所有应用
flash-default-app = { $app } 现在是{ $kind }的默认应用

## The Properties window.

props-title = 属性
props-summary-folder = { $kind } · { $count } 个项目 · { $size }
props-summary-file = { $kind } · { $size }
props-basic = 基本
props-permissions = 权限
props-general = 常规
props-type = 类型
props-contents-label = 内容
props-contents = { $count } 个项目，{ $size }
props-contents-more = { $count } 个项目，{ $size } 或更多
props-counting = 正在统计…
props-size = 大小
props-bytes = { $count } 字节
props-link-to = 链接到
props-location = 位置
props-dates = 日期
props-modified = 修改时间
props-created = 创建时间
props-last-opened = 上次打开
props-ownership = 所有权
props-owner = 所有者
props-group = 组
props-others = 其他人
props-access = 访问
props-read = 读取
props-write = 写入
props-open = 进入
props-run = 运行

## Preferences: Appearance.

prefs-style = 风格
prefs-desktop-colors = 桌面颜色
prefs-follow-desktop-colors = 跟随桌面颜色
prefs-no-color-file = 未找到桌面颜色文件
prefs-add-matugen = 向 matugen 添加模板
prefs-add-matugen-tip = 之后 Rivetsoft 应用会随壁纸换色。
prefs-matugen-failed = 无法更新 matugen 的配置：{ $error }
prefs-copy-template = 复制模板
prefs-copy-template-tip = 复制 matugen 模板文本
prefs-template-copied = 模板已复制。
prefs-colors = 颜色
prefs-light-or-dark = 浅色或深色
prefs-follow-system = 跟随系统
prefs-light = 浅色
prefs-dark = 深色
prefs-mode = 模式
prefs-mode-standard = 标准
prefs-mode-terminal = 终端
prefs-nerd-font-hint = 安装 Nerd Font，或将其选为等宽字体，即可显示终端风格的图标。
prefs-accent = 强调色
prefs-icons = 图标
prefs-icon-theme = 图标主题
prefs-system-named = 系统（{ $name }）
prefs-rivet-icons = Rivet 自带
prefs-rivet-icons-tip = Rivet 的图标，采用桌面的颜色
prefs-icon-color = 图标颜色
prefs-typography = 字体排印
prefs-font = 字体
prefs-mono-font = 等宽字体
prefs-text-size = 文字大小
prefs-use-system-size = 使用系统大小
prefs-window = 窗口
prefs-title-bar = 标题栏
prefs-title-bar-system = 系统
prefs-title-bar-app = 应用
prefs-toolbar = 工具栏
prefs-status-bar = 状态栏
prefs-sidebar = 侧边栏
prefs-peek-panel = Peek 面板
prefs-top = 顶部
prefs-bottom = 底部
prefs-left = 左侧
prefs-right = 右侧
prefs-off = 关闭

## Preferences: Views and Behavior.

prefs-folders = 文件夹
prefs-default-view = 默认视图
prefs-show-hidden = 显示隐藏文件
prefs-folders-first = 文件夹排在文件之前
prefs-show-thumbnails = 显示图片缩略图
prefs-sidebar-icons = 侧边栏图标
prefs-small = 小
prefs-medium = 中
prefs-large = 大
prefs-opening-deleting = 打开和删除
prefs-single-click = 单击打开项目
prefs-confirm-trash = 移到回收站前询问
prefs-keyboard-card = 键盘
prefs-vim-keys = Vim 按键
prefs-show-keys = 显示按键
prefs-menu-bar = 菜单栏
prefs-show-menu-bar = 显示菜单栏

## Preferences: Modules, extra tools that can be turned on or off.

module-bulk-rename = 批量重命名
module-bulk-rename-about = 一次重命名多个项目。选中多个后按 F2。
module-media = 转换和调整大小
module-media-about = 转换图片、视频和音频，并调整图片大小。使用 ffmpeg。
module-media-missing = 需要 ffmpeg，但尚未安装。请从发行版的软件包中添加。
module-actions = 自定义操作
module-actions-about = 右键菜单中你自己的命令。每个命令是一个单独的文件。
module-actions-count = { $count } 个操作：右键菜单中你自己的命令。
module-actions-folder = 打开操作文件夹
module-actions-example = 添加示例
module-actions-example-tip = 一个可复制并修改的小操作：Make Executable

## Preferences: System. Each row is a narrow name, a status and buttons.

system-desktop = 桌面
system-launcher = 应用启动器
system-added = 已添加
system-not-added = 未添加
system-launcher-removed = 已从应用启动器中移除。
system-update = 更新
system-update-tip = 让启动器指向此 Rivet 副本
system-launcher-updated = 启动器条目已更新。
system-add = 添加
system-launcher-added = Rivet 已添加到应用启动器。
system-default-manager = 默认文件管理器
system-another-app = 其他应用
system-another-app-named = 其他应用（{ $name }）
system-make-default = 设为默认
system-default-done = Rivet 现在是你的默认文件管理器。
system-terminal-command = 终端命令
system-this-account = 此账户
system-everyone = 所有人
system-link = 链接
system-linked = 已链接
system-by-package = 由软件包安装
system-other-copy = 指向另一个副本
system-not-linked = 未链接
system-unlinked = 已删除 { $path }
system-needs-password = 需要管理员密码
system-no-password = 无需密码
system-file-picker = 文件选择器
system-open-save = “打开”和“保存”窗口
system-stop-rivet = 停止使用 Rivet
system-stop-rivet-tip = 恢复之前使用的文件选择器
system-use-rivet = 使用 Rivet
system-use-rivet-tip = 其他应用将在 Rivet Files 中打开和保存文件
system-crash-reports = 崩溃报告
system-crash-saved-here = 保存在这台电脑上
system-crash-none = 无
system-crash-saved = 已保存 { $count } 个
system-show-latest = 显示最新
system-open-folder = 打开文件夹

## Preferences: About.

about-line = 整理和打开你的文件。
about-icon-theme = 当前图标主题：{ $name }

## Quick Actions (Ctrl+Shift+P): a searchable list of commands and options, under small group headings.

qa-hint = 输入命令或选项…
qa-none = 没有匹配的命令
qa-footer = Up/Down 选择   ·   Enter 运行   ·   Esc 关闭
qa-group-view = 视图
qa-group-sort = 排序
qa-group-layout = 布局
qa-group-theme = 主题
qa-group-rivet = Rivet
qa-group-go = 转到
qa-group-file = 文件
qa-group-edit = 编辑
qa-group-help = 帮助
qa-icon-view = 图标视图
qa-list-view = 列表视图
qa-compact-view = 紧凑视图
qa-column-view = 分栏视图
qa-show-hidden-files = 显示隐藏文件
qa-picture-thumbnails = 图片缩略图
qa-sidebar = 侧边栏
qa-folder-tree-in-the-sidebar = 侧边栏中的文件夹树
qa-peek = Peek
qa-status-bar = 状态栏
qa-menu-bar = 菜单栏
qa-split-view = 分屏视图
qa-other-pane = 另一个窗格
qa-zen-mode = 专注模式
qa-terminal-mode = 终端模式
qa-filters = 筛选
qa-reload = 重新加载
qa-zoom-in = 放大
qa-zoom-out = 缩小
qa-usual-size = 实际大小
qa-reversed-order = 倒序
qa-folders-first = 文件夹优先
qa-sidebar-on-the-right = 侧边栏在右侧
qa-peek-on-the-left = Peek 在左侧
qa-toolbar-at-the-bottom = 工具栏在底部
qa-status-bar-at-the-top = 状态栏在顶部
qa-app-title-bar = 应用标题栏
qa-follow-system = 跟随系统
qa-light = 浅色
qa-dark = 深色
qa-preferences = 偏好设置
qa-quick-open = 快速打开
qa-back = 后退
qa-forward = 前进
qa-open-parent = 打开上级文件夹
qa-home = 主文件夹
qa-file-system = 文件系统
qa-recent = 最近使用
qa-trash = 回收站
qa-network = 网络
qa-connect-to-server = 连接到服务器
qa-type-a-location = 输入位置
qa-search-for-files = 搜索文件
qa-create-new-folder = 新建文件夹
qa-create-new-document = 新建文档
qa-new-window = 新建窗口
qa-new-tab = 新建标签页
qa-close-tab = 关闭标签页
qa-open-in-terminal = 在终端中打开
qa-properties = 属性
qa-add-to-bookmarks = 添加到书签
qa-undo = 撤销
qa-redo = 重做
qa-select-all = 全选
qa-copy-location = 复制位置
qa-move-to-trash = 移到回收站
qa-empty-trash = 清空回收站
qa-keyboard-shortcuts = 键盘快捷键
qa-about-rivet-files = 关于 Rivet Files
qa-close-window = 关闭窗口
qa-sort-by-name = 按名称排序
qa-sort-by-size = 按大小排序
qa-sort-by-type = 按类型排序
qa-sort-by-modification-date = 按修改日期排序
qa-bulk-rename = 批量重命名
qa-rename = 重命名

## The file list.

a11y-folder = 文件夹
a11y-files = 文件
trash-restore-selected = 还原所选项目
empty-cant-open = 无法打开此文件夹
empty-trash = 回收站为空
empty-network = 未挂载任何网络位置
empty-searching = 正在搜索…
empty-search = 没有匹配的文件
empty-filter = 没有符合筛选条件的项目
empty-folder = 文件夹为空
column-name = 名称
column-size = 大小
column-type = 类型
column-original-location = 原位置
column-deleted = 删除时间
column-location = 位置
column-modified = 修改日期

## The right-click menu on files and folders.

menu-open-in-edit = 在 Rivet Edit 中打开
menu-open-with-app = 用 { $app } 打开
menu-open-in-longshot = 在 Rivet Long Shot 中打开
menu-run = 运行
menu-open-with = 打开方式
menu-other-app = 其他应用…
menu-extract-here = 解压到此处
menu-open-in-vice = 在 Rivet Vice 中打开
menu-convert = 转换为…
menu-resize = 调整大小…
menu-compress = 压缩…
menu-copy-to-pane = 复制到另一个窗格
menu-move-to-pane = 移动到另一个窗格
menu-paste-into = 粘贴到文件夹中
menu-open-containing = 打开所在文件夹
menu-empty-document = 空白文档
error-run-action-title = 无法运行“{ $name }”

## Peek: the panel beside the files with a preview and details of the selected item.
## Row labels in its cards are narrow; keep them short.

peek-title = Peek
peek-nothing = 选择一个项目以查看详细信息
peek-play-video = 播放视频
peek-folder = 文件夹
peek-summary-items = { $kind } · { $count } 个项目
peek-summary-size = { $kind } · { $size }
peek-contents = { $folders } 个文件夹，{ $files } 个文件
    { $inside }
peek-inside = 共包含 { $count } 个项目，{ $size }
peek-inside-more = 共包含 { $count } 个项目，{ $size } 或更多
peek-counting-items = { $count } 个项目，正在统计…
peek-opens-with = 打开方式
peek-deleted-from = 删除自
peek-picture = 图片
peek-video = 视频
peek-audio = 音频
peek-text = 文本
peek-document = 文档
peek-details = 详细信息
peek-read-write = 读写
peek-read-only = 只读
peek-write-only = 只写
peek-no-access = 无权访问
peek-owner-can = 所有者可以
peek-others-can = 其他人可以
peek-mode = 模式
peek-mode-runs = { $mode }，可作为程序运行
peek-disk = 磁盘
peek-space-used = 已用空间
peek-free-of = 可用 { $free }，共 { $total }
peek-resize = 调整预览大小
sidebar-width = 侧边栏宽度
peek-width = Peek 宽度
peek-resize-tip = 拖动以调整预览大小 · 双击可还原
peek-open-folder = 打开文件夹
peek-open-with = 用 { $app } 打开
peek-other-app = 用其他应用打开
peek-other-app-tip = 用其他应用打开…
peek-pause = 暂停
peek-play = 播放
peek-play-muted = 播放（静音）
peek-position = 位置
peek-today = 今天 { $time }
peek-yesterday = 昨天 { $time }
peek-date-time = { $date } { $weekday } { $time }
peek-many-title = 已选择 { $count } 个项目
peek-many-summary = { $kind ->
    [folders] { $folders } 个文件夹
    [files] { $files } 个文件
    [both] { $folders } 个文件夹，{ $files } 个文件
   *[none] {""}
}
peek-size-files-only = { $size }
    仅文件
peek-kinds = 类型
peek-newest = 最新
peek-oldest = 最旧
peek-selection = 所选内容
tip-trash-origin = 来自：{ $folder }
    删除于：{ $date }
drag-copy = { $count ->
    [1] + 复制 { $name }
   *[other] + 复制 { $count } 个项目
}
drag-move = { $count ->
    [1] 移动 { $name }
   *[other] 移动 { $count } 个项目
}

## Zen Mode: the window shows only the files; the toolbar and sidebar slide in from an edge.

zen-hint = 专注模式 · 移到{ $toolbar ->
    [left] 左
    [right] 右
    [top] 上
   *[bottom] 下
}边缘显示工具栏
zen-hint-both = 专注模式 · 移到{ $toolbar ->
    [left] 左
    [right] 右
    [top] 上
   *[bottom] 下
}边缘显示工具栏，移到{ $sidebar ->
    [left] 左
    [right] 右
    [top] 上
   *[bottom] 下
}边缘显示侧边栏
zen-hint-open = 按 { $key } 打开任意文件夹
zen-hint-leave = 按 { $key } 退出

## Quick Open (Ctrl+P): jump to a folder by typing part of its name.

spot-hint = 转到文件夹…（或输入路径：/ 或 ~）
spot-none = 没有匹配的文件夹
spot-footer = Up/Down 选择   ·   Enter 打开   ·   Tab 补全   ·   Esc 关闭
spot-trash = 已删除的项目
spot-recent = 最近使用的文件

## The Network page and Connect to Server. $server is a server's name.

net-not-ready = 已连接，但文件夹暂不可用。
net-shares-on = { $server } 上的共享
net-all-servers = 所有服务器
net-refresh = 刷新
net-shares = 共享
net-no-shares = 此服务器没有你可见的共享文件夹。
net-shared-folder = 共享文件夹
net-on-this-network = 此网络上
net-looking = 正在查找服务器…
net-none-found = 未找到服务器。使用“连接到服务器…”输入地址。
net-kind-smb = 文件共享 (SMB)
net-kind-sftp = 远程登录 (SFTP)
net-connected = 已连接
net-disconnect = 断开连接
net-nothing-connected = 尚未连接任何内容。
net-disconnected = 已断开连接
net-disconnect-failed = 无法断开连接
net-log-in-to = 登录到 { $server }
net-connect-title = 连接到服务器
net-needs-login = 此服务器需要用户名和密码。
net-address-example = 例如 smb://nas.local/share、sftp://server、ftp://host 或 dav://host/path
net-address = 服务器地址
net-guest = 以访客身份连接（无需密码）
net-user = 用户名
net-domain = 域（可选）
net-password = 密码
net-connect = 连接
net-bad-address = 地址须以 smb://、sftp://、ftp:// 或 dav:// 开头
net-looking-at = 正在查看 { $server }…
net-connecting = 正在连接到 { $server }…
tip-close-esc = 关闭 (Esc)

## Filters: show only some files in a folder, by type, name and date.

filters-show = 显示筛选器
filters-strip = { $scope } — { $rule }
filters-strip-instead = { $scope } — { $rule }（代替{ $others }）
filters-turn-off = 关闭
filters-turn-off-tip = 关闭此筛选器（保留其设置）
filters-edit = 编辑
filters-hidden = 已隐藏 { $count } 个
filters-no-folder = 打开一个文件夹即可筛选。
filters-global = 全局
filters-this-folder = 此文件夹
filters-this-folder-below = 此文件夹及子文件夹
filters-folder-below = “{ $name }”及子文件夹
filters-global-tip = 全局：用于所有没有自己筛选器的文件夹
filters-this-folder-tip = 此文件夹：仅“{ $name }”
filters-below-tip = 此文件夹及子文件夹：“{ $name }”及其中的每个文件夹
filters-in-use-here = 此处正在使用
filters-in-use = 正在使用：{ $name }
filters-parent-tip = 上级文件夹设置的筛选器；点击可编辑
filters-use = 使用这些筛选器
filters-on = 开启
filters-type = 类型
filters-name = 名称
filters-modified = 修改时间
filters-types-note = 只显示选中的类型
filters-contains = 包含
filters-excludes = 排除
filters-includes = 匹配
filters-excludes-hint = 隐藏名称含有…
filters-contains-hint = 显示名称含有…
filters-reset = 重置
filters-reset-tip = 移除此筛选器
filters-note = 一次只使用一个筛选器。优先使用文件夹自己的筛选器，其次是上级文件夹设置的，最后是全局筛选器。
filter-type-folders = 文件夹
filter-type-pictures = 图片
filter-type-videos = 视频
filter-type-audio = 音频
filter-type-documents = 文档
filter-type-archives = 压缩文件
filter-type-text = 代码和文本
filter-type-other = 其他
filter-date-any = 任何时间
filter-date-today = 今天
filter-date-week = 过去一周
filter-date-month = 过去一个月
filter-date-year = 过去一年
filter-date-older = 一年以前
filter-name-contains = 名称包含“{ $text }”
filter-name-excludes = 名称不含“{ $text }”
filter-name-includes = 名称匹配 { $text }
filter-date-summary = { $range ->
    [today] 今天
    [week] 过去一周
    [month] 过去一个月
    [year] 过去一年
    [older] 一年以前
   *[any] 任何时间
}
filter-everything = 全部

## Bulk Rename: renames several items at once, with a preview.

bulk-title = 重命名 { $count } 个项目
bulk-preview = 预览
bulk-mode-insert = 插入 / 覆盖
bulk-mode-date = 日期 / 时间
bulk-mode-number = 编号
bulk-mode-remove = 删除字符
bulk-mode-replace = 查找和替换
bulk-mode-case = 大写 / 小写
bulk-text = 文本
bulk-position = 位置
bulk-mode = 模式
bulk-format = 格式
bulk-date-of = 日期来源
bulk-start-at = 起始值
bulk-text-between = 间隔文本
bulk-number-goes = 编号位置
bulk-remove = 删除
bulk-starting-at = 起始位置
bulk-find = 查找
bulk-replace-with = 替换为
bulk-change-to = 改为
bulk-apply-to = 应用于
bulk-hint-text-to-insert = 要插入的文本
bulk-hint-between = 例如“ - ”或“_”
bulk-hint-text-to-look-for = 要查找的文本
bulk-hint-leave-empty-to-remove-it = 留空即删除
bulk-start = 开头
bulk-end = 末尾
bulk-insert = 插入
bulk-overwrite = 覆盖
bulk-last-modified = 上次修改
bulk-now = 现在
bulk-before-the-name = 名称之前
bulk-after-the-name = 名称之后
bulk-lowercase = 小写
bulk-uppercase = 大写
bulk-title-case = 词首大写
bulk-sentence-case = 句首大写
bulk-name = 名称
bulk-extension = 扩展名
bulk-name-and-extension = 名称和扩展名
bulk-characters-suffix = {" "}个字符
bulk-from = 从
bulk-step = 步长
bulk-digits = 位数
bulk-match-case = 区分大小写
bulk-problems = { $count } 个无法重命名。{ $problem }
bulk-changes = { $total } 个中的 { $count } 个将被重命名
bulk-done = 已重命名 { $count } 个项目
bulk-failed-title = 部分项目无法重命名
bulk-problem-empty = 名称为空
bulk-problem-slash = 名称不能包含“/”
bulk-problem-invalid = 名称无效
bulk-problem-same = 与另一个项目重名
bulk-problem-exists = 已存在同名文件
bulk-kept-as = { $path }：{ $error }（保留为 { $temp }）

## Convert and Resize (with ffmpeg).

convert-title = { $count ->
    [1] 转换“{ $name }”
   *[other] 转换 { $count } 个文件
}
convert-to = 转换为
convert-quality = 质量
media-originals = 原文件
media-keep = 保留
convert-replace = 替换
convert-replace-note = 每个文件转换完成后，原文件会移到回收站。
convert-note = 保存在原文件旁，扩展名为 .{ $ext }
convert-button = 转换
resize-one = 调整“{ $name }”的大小
resize-many = 调整 { $count } 张图片的大小
resize-by = 调整方式
resize-percentage = 百分比
resize-fit = 适应范围
resize-scale = 比例
resize-box = 范围
resize-overwrite = 覆盖原图
resize-note-replace = 图片将被原地覆盖
resize-note-copies = 新副本的名称会带上尺寸
resize-button = 调整大小

## The file picker: the Open and Save window Rivet Files shows for other apps.

picker-name = 名称
picker-all-files = 所有文件
picker-open-folder = 打开文件夹
picker-use-name = 使用此名称
picker-choose-files = 选择一个或多个文件
picker-choose-file = 选择一个文件
picker-files-selected = 已选择 { $count } 个文件
picker-save-into = 将 { $count } 个文件保存到“{ $folder }”
picker-folder = 文件夹：{ $folder }
picker-replace-one = 替换“{ $name }”？
picker-replace-one-body = 这里已有同名文件。替换会覆盖其中的内容。
picker-replace-many = 替换 { $count } 个文件？
picker-replace-many-body = { $names } 等文件已存在。替换会覆盖其中的内容。
picker-replace = 替换
picker-select = 选择
picker-save = 保存
picker-title-folder = 选择文件夹
picker-title-open-files = 打开文件
picker-title-open-file = 打开文件
picker-title-save-file = 保存文件
picker-title-save-files = 保存文件
column-no-permission = 无权限
column-unreadable = 无法读取

## Toolbar buttons, as the toolbar editor in Preferences names them.

tool-item-back = 后退
tool-item-forward = 前进
tool-item-up = 上级文件夹
tool-item-reload = 重新加载
tool-item-home = 主文件夹
tool-item-computer = 文件系统
tool-item-editlocation = 输入位置
tool-item-pathbar = 位置栏
tool-item-search = 搜索
tool-item-viewicons = 图标视图
tool-item-viewlist = 列表视图
tool-item-viewcompact = 紧凑视图
tool-item-viewcolumns = 分栏视图
tool-item-newfolder = 新建文件夹
tool-item-newtab = 新建标签页
tool-item-terminal = 在终端中打开
tool-item-showhidden = 显示隐藏文件
tool-item-trash = 回收站
tool-item-properties = 属性
tool-item-bookmark = 将此文件夹加入书签
tool-item-sidebar = 显示/隐藏侧边栏
tool-item-peek = 显示/隐藏 Peek 面板
tool-item-filters = 筛选
tool-item-separator = 间隔
tool-item-flexspace = 弹性空白
tool-item-menu = 菜单（菜单栏隐藏时）
icon-color-primary = 主色
icon-color-secondary = 辅助色
icon-color-tertiary = 第三色

## What a running action is doing, in the status bar: "Copying “photo.jpg”…".

op-copy = 正在复制
op-move = 正在移动
op-trash = 正在移到回收站
op-delete = 正在删除
op-restore = 正在还原
op-emptytrash = 正在清空回收站
op-compress = 正在压缩
op-extract = 正在解压
op-convert = 正在转换
op-resize = 正在调整大小
op-error-copy-into-itself = 无法将文件夹复制到其自身中
op-error-move-into-itself = 无法将文件夹移动到其自身中
op-error-cancelled = 已取消
op-error-no-restore-info = 没有还原信息
copy-suffix = {" "}(副本)
copy-suffix-n = {" "}(副本 { $n })

## Errors from connecting to network places.

net-error-no-gio = gio 不可用：{ $error }
net-error-network-timeout = 网络未及时响应。
net-share-on = { $server } 上的 { $share }
net-error-login-loop = 服务器一直要求登录。请检查用户名和密码。
net-error-connect = 无法连接。
net-error-server-timeout = 服务器未及时响应。
net-error-disconnect = 无法断开连接（是否仍有程序在使用？）

## Making Rivet Files the file picker (Preferences, System).

picker-unavailable-flatpak = 在 Flatpak 中不可用
picker-unavailable-system = 门户位置由系统决定
picker-error-path = Rivet 的路径包含空格或引号，会话总线无法启动它。请链接终端命令（偏好设置 → 系统），或将 Rivet 移到更简单的位置。
picker-error-link = { $path } 是一个链接；请在生成该文件的地方设置文件选择器
convert-mp3-sound-only = MP3（仅声音）
media-error-start = 无法启动 ffmpeg：{ $error }
media-error-trash = 已转换，但无法将原文件移到回收站：{ $error }
media-error-picture = 不是可读取的图片：{ $error }
vice-not-installed = 未安装 Rivet Vice
vice-error-start = 无法启动 Rivet Vice：{ $error }

## Tabs and folders.

tab-search = 搜索：{ $query }
folder-error-permission = 你没有查看此文件夹的权限。
folder-error-gone = 此文件夹已不存在。
folder-error-other = 无法打开此文件夹：{ $error }

## Adding Rivet Files to the desktop (Preferences, System).

desktop-error-no-exe = 找不到此程序本身的位置。
desktop-error-default = 无法更新默认应用列表。
desktop-error-real-file = { $path } 是真实的程序文件（可能来自软件包），因此未做改动。
desktop-error-real-file-short = 那是真实的程序文件，因此未做改动。
desktop-linked = rivet-files 命令现在会打开此构建（{ $path }）。
desktop-linked-everyone = rivet-files 命令现在会为所有人打开此构建（{ $path }）。
desktop-error-password-command = 密码提示已取消或不可用。你可以改为在终端中运行以下命令（已复制到剪贴板）：

    { $command }
desktop-error-password = 密码提示已取消或不可用。
desktop-dev-launcher = 启动器条目
desktop-dev-picker = 文件选择器

## AI Tools in Preferences: what AI assistants can do in Rivet Files. Each tool's name, then a line about it.

tool-list = 列出文件夹
tool-list-about = 文件夹中的内容，文件夹在前：每项的名称、种类（文件夹、文件或链接）、以字节计的大小、上次更改时间及文件类型。
tool-move = 移动或重命名
tool-move-about = 将文件或文件夹移到另一个文件夹，或移到新路径（即重命名）。
tool-copy = 复制
tool-copy-about = 将文件或文件夹（连同其中所有内容）复制到另一个文件夹或新路径。
tool-trash = 移到回收站
tool-trash-about = 将文件或文件夹移到回收站，用户可以在 Rivet Files 或其他文件管理器中还原。
tool-open_with = 用应用打开
tool-open_with-about = 列出可以打开文件的应用及其 ID，默认应用在前。指定应用时，用它打开文件。

## The command line: rivet-files --help, and messages it prints. Keep option names (--home), the command name and MODE, FOLDER, FILE, SECS, DIR as they are.

cli-help = Rivet Files { $version }：让朋友们都眼馋的文件管理器

    用法：rivet-files [OPTIONS] [FOLDER]
          rivet-files mcp

    不指定 FOLDER 时，Rivet 会打开你上次所在的位置。路径、~ 或 file:// URL 会打开对应的文件夹。
    `rivet-files mcp` 通过标准输入输出 (MCP) 为 AI 助手提供列出、移动、复制、移到回收站和打开文件的工具，
    不打开窗口。要打开名为 mcp 的文件夹，请使用 rivet-files ./mcp。
cli-options = 选项：
cli-opt-help = 显示此帮助并退出
cli-opt-version = 显示版本并退出
cli-opt-home = 打开主文件夹
cli-opt-view = 以 icons、list、compact 或 columns 视图启动
cli-opt-tree = 将侧边栏显示为文件夹树
cli-opt-hide-menubar = 启动时隐藏菜单栏
cli-opt-decorations = 使用桌面的标题栏
cli-opt-no-decorations = 使用 Rivet 自己的标题栏
cli-opt-csd = 同 --no-decorations
cli-opt-screenshot = 保存窗口截图并退出
    （也可用 --screenshot=FILE.png）
cli-opt-measure = 打开窗口，SECS 秒后退出（默认 15）
cli-opt-bench = 不打开窗口，计时读取文件夹，然后退出
cli-opt-export-icons = 写出标志图标并退出（默认：data/icons）
cli-opt-install-desktop-entry = 将 Rivet 添加到应用启动器并退出
cli-opt-file-picker = 将 Rivet 设为其他应用使用的文件选择器、停止使用，或显示当前使用的
cli-opt-portal = 运行文件选择器服务（由会话总线启动）
cli-opt-pick = 为从 stdin 读取的请求显示一个选择窗口
cli-picker-on = Rivet 现在是文件选择器。
cli-picker-off = Rivet 不再是文件选择器。
cli-picker-status = 文件选择器：{ $app }
cli-picker-status-other = 文件选择器：其他应用
cli-picker-status-unavailable = 文件选择器：不可用（{ $why }）
cli-picker-unknown = 未知选项“{ $choice }”：请使用 on、off 或 status
cli-installed = 已安装 { $path }
cli-install-failed = 无法安装桌面条目：{ $error }

## Keyboard actions: menu items and rows on the Keyboard page.

action-new_folder = 新建文件夹
action-new_document = 新建文档
action-preview = 预览
action-open_in_terminal = 在终端中打开
action-add_bookmark = 添加到书签
action-copy_location = 复制位置
action-rename = 重命名…
action-view_icons = 图标
action-view_list = 列表
action-view_compact = 紧凑
action-view_columns = 分栏
action-hidden_files = 显示隐藏文件
action-peek = Peek
action-status_bar = 状态栏
action-split_view = 分屏视图
action-next_pane = 另一个窗格
action-terminal_mode = 终端模式
action-filters = 筛选
action-home = 主文件夹
action-location = 位置…
action-find = 搜索文件…

## Keyboard page: groups, and keys that can't be changed.

group-vim-keys = Vim 按键
key-step-through-the-preview = 逐个浏览预览
key-copy-cut-paste = 复制 / 剪切 / 粘贴
key-clear-the-selection = 取消选择
key-move-between-items = 在项目间移动
key-extend-the-selection = 扩展选择
key-first-last-item = 第一个 / 最后一个项目
key-open = 打开
key-complete-the-suggested-folder = 补全建议的文件夹
key-search-subfolders-too-from-the-search-box = 在搜索框中同时搜索子文件夹
key-go-to-a-tab = 转到标签页
key-open-the-menus-on-the-panel = 打开面板上的菜单
key-move-down-up = 下移 / 上移
key-left-right-in-the-list-parent-open = 左 / 右（列表中：上级 / 打开）
key-parent-folder-open = 上级文件夹 / 打开
key-counts-move-5-go-to-item-10 = 计数：移动 5 个，转到第 10 项
key-visual-select-as-you-move-esc-ends = Visual：移动时选择（按 Esc 结束）
key-copy = 复制
key-cut = 剪切
key-paste = 粘贴
key-rename = 重命名
key-move-to-trash = 移到回收站
key-hidden-files = 隐藏文件
key-back-forward = 后退 / 前进
key-search-this-folder = 搜索此文件夹
key-quick-actions = 快速操作
key-home = 主文件夹
keys-arrows = 方向键
keys-alt-1-to-alt-9 = Alt+1 到 Alt+9
keys-d-d-or-x = d d 或 x
keys-or-z-h = . 或 z h
error-some-items-title = 部分项目无法处理
