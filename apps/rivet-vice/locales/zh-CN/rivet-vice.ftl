# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-vice --help, and what it prints. Keep the command, its options and ARCHIVE, FILE, FOLDER as they are; the descriptions are lined up after them by the program.

help-title = Rivet Vice：打开压缩包、从中解压并创建新的压缩包
help-usage = 用法：
help-desktop-entry = 将 Rivet Vice 添加到应用启动器（仅当前用户）
help-help = 此帮助
help-version = 版本
cli-added = 已添加 { $path }
help-open-empty = 不带压缩包打开：打开一个，或拖入文件
help-open-archive = 打开压缩包并显示其中内容
help-open-files = 打开以准备压缩它们
help-extract-here = 将每个压缩包解压到其旁边，不打开窗口
help-extract-to = 将每个压缩包解压到 FOLDER，不打开窗口
help-no-limit = 与以上两者同用，无论解压后多大都解压
help-compress =
    将这些文件制成一个压缩包，放在第一个文件旁边，
    不打开窗口，并输出它的位置
help-names =
    顶层只有一项的压缩包会直接解压为该项；有多项的会放进
    以压缩包命名的文件夹。已有的内容不会被覆盖：
    已被占用的名称会在后面加上编号。

## Errors on the command line, after "rivet-vice: ". Clauses in lower case. $error is the system's reason.

error-no-program = 找不到此程序：{ $error }
error-write = 无法写入 { $path }：{ $error }
error-unknown-option = 未知选项 { $option }（参见 --help）
error-window = 无法打开窗口：{ $error }
error-settings = 无法保存设置：{ $error }
error-nothing-named = 未指定任何内容（参见 --help）
error-no-tool = 未安装用于制作 { $kind } 压缩包的工具
error-no-file = { $path }：没有这个文件
error-extract-to = --extract-to 需要一个文件夹
error-past-limit = { $path }：解压后超过 { $size } 或 { $files } 个文件，因此没有解压。加上 --no-limit 可仍然解压。
error-format = --format 可用 zip、tar.gz、tar.xz、tar.zst 或 7z

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = 文件
menu-edit = 编辑
menu-view = 查看
menu-help = 帮助
menu-button = 菜单
menu-go = 转到
menu-sort = 排序
sort-name = 按名称
sort-size = 按大小
sort-type = 按类型
sort-changed = 按修改日期
sort-reversed = 倒序
menu-open = 打开
menu-extract = 解压…
menu-extract-many = 解压 { $count } 项…

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = 打开压缩包…
action-compress_files = 压缩文件…
action-compress_folder = 压缩文件夹…
action-add_files = 添加文件…
action-extract_all = 全部解压…
action-extract_selected = 解压所选项…
action-show_in_files = 在 Files 中显示
action-clear_selection = 清除选择
action-menu_bar = 显示菜单栏
action-up = 上一级文件夹
action-about = 关于 Rivet Vice
group-help = 帮助

## Keyboard page: keys that can't be changed. Keep "click" in the keys as your language says it.

key-close-find = 关闭查找
key-add-to-the-selection = 添加到选择
key-select-a-run = 选择一段连续项
key-open-a-folder = 打开文件夹
keys-ctrl-click = Ctrl+单击
keys-shift-click = Shift+单击

## The toolbar.

toolbar-name = 工具栏
tip-up = 上一级文件夹
tip-open = 打开压缩包
toolbar-new = 新建
tip-new = 新建压缩包
tip-add-closed = 打开压缩包以向其中添加
tip-add = 向 { $place } 添加文件（或拖到这里）
tip-add-cant = Vice 暂时无法向 { $kind } 压缩包添加：仅支持 zip、7z 和 tar
toolbar-extract = 解压
tip-extract = 全部解压
toolbar-some = 部分
tip-some-none = 选择项目以仅解压这些项
tip-some = 解压所选的 { $count } 项
tip-find = 在此压缩包中查找
find-hint = 在此压缩包中查找
no-archive = 未打开压缩包

## The list of what is in the archive.

reading = 正在读取压缩包…
column-name = 名称
column-size = 大小
column-type = 类型
column-folder = 文件夹
column-changed = 修改日期
list-no-match = 此压缩包中没有与“{ $find }”匹配的内容
list-type-to-find = 输入以在整个压缩包中查找名称
list-empty-folder = 此文件夹为空
list-name = 压缩包内容
row-folder = 文件夹，{ $files } 个文件
row-file = { $size }，{ $date }
files = { $count } 个文件

## With nothing open.

welcome-title = 打开压缩包，或将其拖到这里
welcome-line = 拖入其他文件或文件夹以制作新的压缩包。
welcome-open = 打开压缩包…

## Dropping files on the window.

drop-add = 拖放以添加到 { $place }
drop-add-line = { $archive } 中的内容不会被覆盖。
drop-open = 拖放以打开或制作压缩包
drop-cant-add = Vice 无法向 { $archive } 添加，因此其他文件会成为新的压缩包。
drop-open-line = 压缩包会被打开；其他文件会成为新的压缩包。

## The status bar along the bottom.

status-selected = 已选择 { $files } 个文件，{ $size }
status-found = 找到 { $count } 项
status-total = { $files } 个文件，解压后 { $size }
status-stop = 停止
show-in-files = 在 Files 中显示

## Work under way, and what happened. $name is an archive's file name; $place a folder; $error the archive tool's own words.

work-extracting-from = 正在从 { $name } 解压…
work-extracting = 正在解压 { $name }…
work-adding = 正在添加到 { $name }…
work-making = 正在制作 { $name }…
said-extracted-some = 已将 { $count } 项解压到 { $place }。
said-extracted = 已解压到 { $place }。
said-added = 已向 { $place } 添加 { $count } 项。
said-made = 已制作 { $place }。
said-stopped = 已停止。
error-extract = 无法解压。
error-add = 无法添加到压缩包。
error-make = 无法制作压缩包。
error-open = 无法打开 { $name }。

## The file picker's titles.

picker-archive = 打开压缩包
picker-extract = 解压到
picker-folder = 要压缩的文件夹
picker-files = 要压缩的文件
picker-add = 添加到压缩包

## New Archive: the window that names a new archive and picks its kind.

making-title = 新建压缩包
making-button = 制作压缩包
making-line-one = 压缩 { $name }
making-name = 压缩包名称
items = { $count } 项

## Preferences.

prefs-appearance-about = 颜色、风格和文字大小
prefs-keyboard-about = 按键及其作用
prefs-general-about = Rivet Vice 的行为方式
prefs-window = 窗口
prefs-menubar = 显示菜单栏
about-line = 打开压缩包、从中解压并创建新的压缩包。

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = 通过标准输入输出向 AI 助手提供工具
prefs-tools-about = AI 助手可以使用什么，以及何时询问
tool-list_archive = 列出压缩包的内容
tool-list_archive-about = 查看压缩包中的文件和文件夹及其解压后的大小，而不解压任何内容。
tool-extract = 解压压缩包
tool-extract-about = 将压缩包的全部或部分内容取出到文件夹。
tool-compress = 创建压缩包
tool-compress-about = 用文件和文件夹创建新的压缩包，并保存在第一个文件旁边。
