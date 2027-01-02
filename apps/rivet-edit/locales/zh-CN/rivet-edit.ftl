# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-edit --help, and what it prints. Keep the commands, their options
## and FOLDER, FILE as they are.

help-title = Rivet Edit：带文件树、快速打开和语法着色的代码编辑器
help-usage = 用法：
help-open =
    打开窗口：以 FOLDER 为工作区，在标签页中打开 FILE
    （未指定时打开上次的文件夹）
help-new-window = 一个空窗口（不打开上次的文件夹）
help-desktop-entry = 将 Rivet Edit 添加到应用启动器（仅限当前用户）
help-shell-plugin = 作为 Rivet Shell 的 Edit 插件运行（由 Shell 启动）
help-mcp =
    通过标准输入和输出（MCP）将文本文件作为工具
    提供给 AI 助手，不打开窗口
help-help = 显示此帮助
help-version = 显示版本
help-keys = 在窗口中：Ctrl+P 转到文件，Shift+Ctrl+P 运行命令，Ctrl+O 打开文件夹。
cli-added = 已添加 { $path }
cli-window-failed = rivet-edit：无法打开窗口：{ $error }
desktop-dev-launcher = 启动器条目
error-no-program = 找不到此程序：{ $error }
error-settings = 无法保存设置：{ $error }
error-write = 无法写入 { $path }：{ $error }

## Keyboard actions: their names in the menus, the command list and the Keyboard page.
## Buttons and menu items are Title Case in English; … means the action asks for more first.

action-new_file = 新建文件
action-open_folder = 打开文件夹…
action-open_in_new_window = 在新窗口中打开…
action-open_file = 打开文件…
action-save_as = 另存为…
action-search_folder = 在文件夹中搜索
action-add_next_match = 添加下一个匹配项
action-every_match = 选择所有匹配项
action-cursor_above = 在上方添加光标
action-cursor_below = 在下方添加光标
action-move_lines_up = 向上移动行
action-move_lines_down = 向下移动行
action-copy_lines_up = 向上复制行
action-copy_lines_down = 向下复制行
action-delete_lines = 删除行
action-select_line = 选择行
action-expand_selection = 扩大选区
action-shrink_selection = 缩小选区
action-comment = 注释
action-indent = 增加缩进
action-outdent = 减少缩进
action-line_below = 在下方插入新行
action-line_above = 在上方插入新行
action-suggestions = 建议
action-go_to_definition = 转到定义
action-find_references = 查找引用
action-rename_symbol = 重命名符号…
action-format_document = 格式化文档
action-quick_fix = 快速修复…
action-word_wrap = 自动换行
action-line_numbers = 行号
action-status_bar = 状态栏
action-zoom_in = 放大代码
action-zoom_out = 缩小代码
action-zoom_reset = 默认代码大小
action-fold = 折叠
action-unfold = 展开
action-fold_all = 全部折叠
action-unfold_all = 全部展开
action-quick_open = 转到文件…
action-go_to_line = 转到行…
action-tab_1 = 转到标签页 1
action-tab_2 = 转到标签页 2
action-tab_3 = 转到标签页 3
action-tab_4 = 转到标签页 4
action-tab_5 = 转到标签页 5
action-tab_6 = 转到标签页 6
action-tab_7 = 转到标签页 7
action-tab_8 = 转到标签页 8
action-tab_9 = 转到标签页 9
action-show_git = 显示 Git
action-commit = 提交
action-stage_file = 暂存此文件
action-unstage_file = 取消暂存此文件
action-next_change = 下一处更改
action-previous_change = 上一处更改
action-show_change = 显示更改
action-switch_branch = 切换分支…
action-fetch = 获取
action-pull = 拉取
action-push = 推送
action-publish_branch = 发布分支
action-about = 关于 Rivet Edit
action-toggle_terminal = 终端
action-new_terminal = 新建终端
action-close_terminal = 关闭终端
action-terminal_copy = 复制
action-terminal_paste = 粘贴

## The Keyboard page's groups, and the rows on it that can't change.

group-find = 查找
group-cursors-and-lines = 光标和行
group-code = 代码
group-git = Git
group-terminal = 终端
group-vim-keys-when-on = Vim 按键（开启时）
key-another-cursor = 再添加一个光标
keys-alt-click = Alt+单击
key-back-to-one-cursor = 恢复为单个光标
key-delete-to-the-line-s-start-end = 删除到行首 / 行尾
key-go-to-the-definition-of-the-word-you-click = 转到所单击词语的定义
keys-ctrl-click = Ctrl+单击
key-commit-in-the-message = 提交（在消息框中）
key-insert-append-new-line = 插入 / 追加 / 新行
key-back-to-normal = 返回 Normal
keys-esc-or-ctrl = Esc  或  Ctrl+[
key-move = 移动
key-to-a-character = 到某个字符
key-delete-change-copy = 删除 / 修改 / 复制
keys-d-c-y-a-motion-or-dd-cc-yy = d c y + 移动，或 dd cc yy
key-inside-around = 内部 / 周围
key-put-undo-redo = 粘贴 / 撤销 / 重做
key-half-a-page-down-up = 向下 / 向上半页
key-repeat-the-last-change = 重复上一次更改
key-select = 选择
key-fold-unfold-toggle = 折叠、展开、切换
key-fold-all-unfold-all = 全部折叠、全部展开
key-search = 搜索
key-definition-references-what-it-is = 定义、引用、它是什么
key-save-close-a-line = 保存、关闭、跳到某行
key-replace = 替换

## The menus. Buttons and menu items are Title Case in English.

menu-file = 文件
menu-open-recent = 最近打开
menu-nothing-yet = 暂无内容
menu-edit = 编辑
menu-view = 视图
menu-go = 转到
menu-git = Git
menu-help = 帮助

## The window: toolbar, sidebar, tabs and the status bar.

drop-to-open = 拖放到此处打开
toolbar-menu = 菜单
toolbar-sidebar = 侧边栏
goto-file-in = 转到 { $workspace } 中的文件…
goto-file = 转到文件…
side-files = 文件
side-search = 搜索
side-git = Git
side-git-changed = Git，{ $count } 个已更改
side-listing = 正在列出文件…
side-files-cut = 显示前 { $count } 个文件
side-space-below = 文件下方的空白处
side-file-tip = 单击预览 · 双击或 Ctrl+单击保持打开
tab-not-saved = 尚未保存
tab-preview = 预览：双击可保持打开
editor-name = 编辑器
git-changed-lines = 已更改的行
status-branch = Git 分支 { $branch }
status-branch-tip = 当前 Git 分支。单击可切换。
status-problems-tip = 将指针悬停在波浪下划线上可查看问题
status-lang-detected = 根据文件检测。单击可更改。
status-lang-set = 由你设置。单击可更改。
status-indent-tip = 此文件的缩进。单击可更改。
status-line-col = 行 { $line }，列 { $col }
status-cursors = { $count } 个光标
status-cursors-tip = 按 Esc 恢复为单个光标

## The start page, when no file is open.

start-go-to-file = 转到文件
start-open-folder = 打开文件夹
start-open-another-folder = 打开其他文件夹
start-open-file = 打开文件
start-new-file = 新建文件
start-run-command = 运行命令
start-preferences = 偏好设置
start-workspace = { $workspace } · { $count } 个文件
start-line = 轻量级代码编辑器

## Questions before something happens.

ask-save-title = 要保存对 { $name } 的更改吗？
ask-save-line = 如果不保存，你的更改将会丢失。
ask-save = 保存
ask-dont-save = 不保存
ask-cancel = 取消
ask-quit-title = 有未保存的更改，仍要退出吗？
ask-save-all = 全部保存
ask-quit-anyway = 仍然退出
ask-close-terminal-title = { $what } 正在运行，要关闭此终端吗？
ask-close-terminal-line = 它将被停止。
ask-quit-running-title = { $what } 正在运行，要退出吗？
ask-quit-running-line = 终端中运行的所有内容都将被停止。
ask-replace-title = 要在 { $files } 个文件中替换 { $matches } 处匹配吗？
ask-replace = 替换
ask-replace-line = 已打开的文件在其标签页中更改；其他文件会立即保存。
ask-new-file = 新建文件
ask-create = 创建
ask-new-file-line = 位于 { $folder }。像 src/new.rs 这样的路径会一并创建其中的文件夹。
ask-new-folder = 新建文件夹
ask-new-folder-line = 位于 { $folder }。输入 a/b 可同时创建两者。
ask-folder-name = 文件夹名称
ask-rename = 重命名
ask-rename-line = 为 { $path } 输入新名称。已打开它的标签页仍可继续使用。
ask-new-name = 新名称
ask-rename-symbol-title = 重命名 { $name }
ask-rename-symbol-line = 语言服务器找到的每一处使用都会更改，更改前你会先看到它们。
ask-edits = { $files } 个文件中有 { $changes } 处更改。
ask-edits-opening = 其中 { $count } 个将在新标签页中打开，尚未保存。
ask-discard-one-title = 要放弃对 { $name } 的更改吗？
ask-discard-one-line = 它将恢复为暂存的版本。此操作无法撤销。
ask-discard-changes = 放弃更改
ask-delete-untracked-title = 要删除 { $name } 吗？
ask-delete-untracked-line = Git 尚未跟踪它，因此无法恢复。
ask-delete-file = 删除文件
ask-discard-many-title = 要放弃对 { $count } 个文件的更改吗？
ask-discard-many-line = 它们将恢复为暂存的版本。此操作无法撤销。
ask-discard-mixed-line = { $tracked } 个文件将恢复为暂存的版本，{ $untracked } 个新文件将被删除。
ask-discard-all = 全部放弃
ask-trash-title = 要将 { $name } 移到回收站吗？
ask-trash-folder-line = 该文件夹及其中的所有内容。你可以从回收站还原。
ask-trash-file-line = 你可以从回收站还原。除非有未保存的更改，否则其标签页将关闭。
ask-trash = 移到回收站
msg-make-failed = 无法创建 { $path }：{ $error }

## Messages at the bottom of the window, and the file chooser's titles.

untitled = 未命名
sync-sample = 此应用的设置
chooser-open-file = 打开文件
chooser-open-folder = 打开文件夹
chooser-open-folder-new-window = 在新窗口中打开文件夹
chooser-save-as = 另存为
msg-no-folder = 没有文件夹 { $path }
msg-open-failed = 无法打开 { $path }：{ $error }
msg-saved = 已保存 { $name }
msg-save-failed = 无法保存 { $path }：{ $error }
msg-window-failed = 无法打开窗口：{ $error }
msg-changed-on-disk = { $name } 已在磁盘上更改。在此保存将覆盖该更改。

## The language server: the program that knows a language (rust-analyzer, pyright…) and gives
## suggestions, errors, renames and fixes. $lang is a language's name, $server a program's.

lsp-rename-needs-server = 重命名需要此文件的语言服务器
lsp-cant-rename = { $lang } 的语言服务器无法重命名
lsp-cursor-on-name = 请先将光标放在名称上
lsp-format-needs-server = 格式化需要此文件的语言服务器或格式化插件
plugin-format-no-text = 格式化程序没有返回文本
plugin-format-file-changed = 格式化时文件已更改。请重试。
plugin-format-already = 已经格式化
plugin-format-done = 已格式化
plugin-format-saved-without = 已保存但未格式化。{ $reason }
lsp-cant-format = { $lang } 的语言服务器无法格式化
lsp-fix-needs-server = 快速修复需要此文件的语言服务器
lsp-no-fixes = { $lang } 的语言服务器没有快速修复
lsp-fix-no-changes = { $fix } 没有要做的更改
lsp-failed = 语言服务器无法执行此操作
lsp-failed-said = 语言服务器无法执行此操作：{ $said }
lsp-nothing-to-rename = { $name } 没有可重命名的内容
ask-rename-symbol-confirm = 要将 { $old } 重命名为 { $new } 吗？
lsp-changed-formatting = 格式化时文件已更改。请重试。
lsp-already-formatted = 已经是格式化的
lsp-formatted = 已格式化
lsp-no-fixes-here = 此处没有快速修复
lsp-changed-meantime = 文件在此期间已更改。请重试。
lsp-changed-files = 已更改 { $count } 个文件。保存它们以保留更改。
lsp-ready = 建议和错误由 { $server } 提供
lsp-starting = { $server } 正在启动
lsp-none = 没有语言服务器
lsp-failed-why = { $why }。建议来自文件本身的词语。
lsp-install = 要获得 { $lang } 的建议和错误提示，请安装 { $server }。在此之前，建议来自文件本身的词语。
sig-count = 第 { $at } 个，共 { $count } 个
diag-errors = { $count } 个错误
diag-warnings = { $count } 个警告

## The code's right-click menu, and going to definitions and uses.

context-show-what = 显示它是什么
context-cut = 剪切
context-copy = 复制
context-paste = 粘贴
context-select-all = 全选
context-search-folder-for = 在文件夹中搜索“{ $words }”
context-search-folder = 在文件夹中搜索
msg-nothing-to-paste = 没有可粘贴的内容
nav-definitions = { $name } 的定义
nav-no-definition = 找不到 { $name } 的定义
nav-uses = { $name } 的使用位置
nav-nothing-found = 找不到 { $name } 的任何结果
nav-looking = 正在查找 { $name }…
nav-looking-uses = 正在查找 { $name } 的使用位置…
nav-no-server-searching = 没有语言服务器：正在文件夹中搜索 { $name }
nav-nowhere-back = 没有可后退的位置
nav-nowhere-forward = 没有可前进的位置
nav-looking-folder = 正在文件夹中查找 { $name }…
nav-no-server = 没有可询问的语言服务器
nav-nothing-here = 此处没有可显示的内容
fold-fold = 折叠
fold-unfold = 展开

## Find in the file (Ctrl+F) and Search in the folder (the sidebar's Search tab).

find-hint = 查找
find-replace = 替换
find-previous = 上一个（Shift+Enter）
find-previous-keys = 上一个（Shift+Enter、{ $keys }）
find-next = 下一个（Enter）
find-next-keys = 下一个（Enter、{ $keys }）
find-match-case = 区分大小写
find-whole-words = 全字匹配
find-regex = 正则表达式
find-not-valid = 无效
find-no-results = 无结果
find-at = 第 { $at } 个，共 { $count } 个
find-found = 找到 { $count } 个
find-close = 关闭（Esc）
find-replace-one-tip = 替换此项并转到下一个（Enter）
find-replace-all = 全部替换
find-replaced = 已替换 { $count } 处
search-replace-in-files = 在文件中替换
search-hint = 搜索
search-in-folder = 位于 { $folder }/
search-every-folder = 搜索所有文件夹
search-every-folder-tip = 搜索所有文件夹
search-searching = 正在搜索…
search-type = 输入内容以搜索文件夹中的所有文件
search-open-folder = 打开一个文件夹以进行搜索
search-summary = { $more ->
    [1] { $files } 个文件中有 { $count }+ 个结果
   *[0] { $files } 个文件中有 { $count } 个结果
}
search-hit = 第 { $line } 行：{ $text }
search-replaced-failed = 已替换 { $count } 处；无法更改 { $files }

## The file tree's right-click menu.

tree-open = 打开
tree-new-file = 新建文件…
tree-new-folder = 新建文件夹…
tree-rename = 重命名…
tree-trash = 移到回收站…
tree-copy-path = 复制路径
tree-copy-relative-path = 复制相对路径
tree-search-here = 在此文件夹中搜索
tree-open-in-files = 在文件管理器中打开
tree-show-in-files = 在文件管理器中显示
tree-terminal = 在此处打开终端
terminal-hide = 隐藏终端
terminal-a-program = 某个程序
tree-new-window = 在新窗口中打开
tree-collapse-all = 折叠所有文件夹
tree-reload = 重新加载文件
tree-would-copy = 将复制 { $path }
tree-would-open = 将打开 { $path }
tree-would-open-workspace = 将打开工作区
tree-files-failed = 无法打开文件管理器：{ $error }
tree-copied = 已复制 { $text }
tree-no-slash = 名称中不能包含 /
tree-taken = 那里已有 { $name }
tree-renamed = 已重命名为 { $name }
tree-rename-failed = 无法重命名：{ $error }
tree-trashed = 已将 { $name } 移到回收站
tree-trashed-kept = 已将 { $name } 移到回收站。有未保存更改的标签页保持打开。
tree-trash-failed = 无法将其移到回收站：{ $error }

## Vim keys, when they're on. Normal, Insert and the keys (i, v, V, :, d, w…) are Vim's own:
## keep the keys as they are.

vim-tip = Vim 按键：Esc 进入 Normal，i 进入 Insert，v 或 V 选择，: 输入命令
vim-cmd-hint = Enter 运行 · Esc 取消
vim-search-hint = Enter 搜索 · Esc 取消
vim-wait-count = 计数：接下来输入移动或命令
vim-wait-delete = 删除：一个移动（w、$、j…）、iw、i( …，或 d 删除整行
vim-wait-change = 修改：一个移动、iw、i" …，或 c 修改整行
vim-wait-copy = 复制：一个移动、iw、i( …，或 y 复制整行
vim-wait-indent = 增加缩进：一个移动，或 > 缩进整行
vim-wait-outdent = 减少缩进：一个移动，或 < 缩进整行
vim-wait-inside = 内部：w、"、'、(、{"{"}、[、<
vim-wait-around = 周围：w、"、'、(、{"{"}、[、<
vim-wait-g = g：g 到顶部，J 合并行且不加空格
vim-wait-find = 到你输入的下一个字符
vim-wait-replace = 替换为你输入的字符
vim-wait-z = z：z 将该行滚动到视图中
vim-wait-find-to = 到你输入的字符
vim-wait-cancel = Esc 取消

## Git, in the status bar while it works, then what it did. $name is a file's name.

git-doing-init = 正在创建仓库…
git-doing-stage = 正在暂存…
git-doing-unstage = 正在取消暂存…
git-doing-discard = 正在放弃更改…
git-doing-commit = 正在提交…
git-doing-undo-commit = 正在撤销上次提交…
git-doing-switch = 正在切换分支…
git-doing-fetch = 正在获取…
git-doing-pull = 正在拉取…
git-doing-push = 正在推送…
git-doing-sync = 正在同步…
git-did-init = 已创建 Git 仓库
git-did-stage = 已暂存 { $name }
git-did-stage-files = 已暂存 { $count } 个文件
git-did-unstage = 已取消暂存 { $name }
git-did-unstage-files = 已取消暂存 { $count } 个文件
git-did-stage-all = 已暂存所有更改
git-did-unstage-all = 已取消暂存所有内容
git-did-discard = 已放弃对 { $name } 的更改
git-did-discard-files = 已放弃对 { $count } 个文件的更改
git-did-amend = 已修改上次提交：{ $message }
git-did-commit = 已提交：{ $message }
git-did-undo-commit = 已撤销上次提交。其更改已暂存。
git-did-switch = 当前在 { $branch }
git-did-create-branch = 已创建分支 { $branch } 并切换到该分支
git-did-fetch = 已获取
git-did-pull = 已拉取
git-did-push = 已推送
git-did-sync = 已同步

## The Git panel in the sidebar.

git-list-conflicts = 合并更改
git-list-staged = 暂存的更改
git-list-changes = 更改
git-looking = 正在查找仓库…
git-no-repo = 此文件夹还不是 Git 仓库。
git-init = 初始化仓库
git-init-tip = 在此文件夹中运行 git init
git-reading = 正在读取状态…
git-branch-tip = 当前在 { $branch }，跟踪 { $upstream }。单击可切换分支。
git-branch-tip-local = 当前在 { $branch }，尚未推送到远程仓库。单击可切换分支。
git-working = 正在处理…
git-publish-tip = 发布：将此分支推送到远程仓库
git-sync-tip = 同步：{ $behind ->
        [0] 拉取
       *[other] 拉取 { $behind } 个提交
    }，然后{ $ahead ->
        [0] 推送
       *[other] 推送 { $ahead } 个提交
    }
git-more = 更多 Git 命令
git-fetch = 获取
git-pull = 拉取
git-push = 推送
git-publish = 发布分支
git-switch-branch = 切换分支…
git-stage-all-changes = 暂存所有更改
git-unstage-all = 全部取消暂存
git-discard-all-changes = 放弃所有更改…
git-amend = 修改上次提交
git-undo-commit = 撤销上次提交
git-message-amend = 消息（留空则保留上次的消息）
git-message = 消息（按 Ctrl+Enter 在 { $branch } 上提交）
git-commit = 提交
git-commit-all = 全部提交
git-resolve-first = 请先解决合并冲突
git-commit-all-tip = 没有暂存任何内容，因此会先暂存所有更改，然后提交
git-commit-tip = 提交已暂存的内容（在消息框中按 Ctrl+Enter）
git-no-changes = 没有更改。
git-unstage-all-tip = 全部取消暂存
git-stage-all-tip = 暂存所有更改
git-discard-all-tip = 放弃所有更改…
git-resolve-all-tip = 全部标记为已解决（会暂存它们）
git-renamed-from = { $change }（原为 { $from }）
git-unstage = 取消暂存
git-stage = 暂存
git-resolve-tip = 标记为已解决（会暂存它）
git-delete-untracked-tip = 删除此未跟踪的文件…
git-discard-tip = 放弃更改…
git-open-file = 打开文件
git-delete-file = 删除文件…
git-discard-changes = 放弃更改…
git-and-more = 以及另外 { $count } 个
git-is-deleted = { $path } 已删除
git-nothing-to-commit = 没有可提交的内容
git-write-message = 请先为提交写一条消息
git-not-repo = 此文件夹不是 Git 仓库
git-not-in-repo = 此文件不在该文件夹的 Git 仓库中
git-staged-saved = 已暂存保存的文件。未保存的编辑不包含在内。
git-no-changes-file = 此文件中没有更改
git-next-change = 下一处更改
git-previous-change = 上一处更改

## The change peek: one change in the gutter, opened to compare it with the staged lines.

git-hunk-added = 新增 { $count } 行
git-hunk-deleted = 删除了 { $count } 行
git-hunk-changed = 更改了 { $count } 行
git-hunk-at = 第 { $at } 处更改，共 { $count } 处
git-hunk-since-staged = { $what }（相对于暂存版本）
git-revert = 还原
git-revert-tip = 恢复暂存的行。按 Ctrl+Z 可撤销。
git-stage-hunk-tip = 仅暂存此处更改
git-did-stage-hunk = 已暂存该更改

## Preferences. The pages' names beside Appearance, AI Tools, Keyboard and About, which come
## from rivet-look.

page-editor = 编辑器
page-window = 窗口
page-appearance-about = 浅色或深色、强调色、文字大小和图标
page-editor-about = 代码的外观，以及输入和缩进的方式
page-window-about = 窗口显示的内容，以及最近的文件夹
page-cloud-about = 你的 Burrow，以及与它同步的内容
page-tools-about = AI 助手可以使用什么，以及何时询问
page-plugins = 插件
page-plugins-about = 插件为 Rivet Edit 添加了什么，以及启用了哪些
page-keyboard-about = 按键及其作用
about-line = 用于文件夹和文件的轻量级代码编辑器。
prefs-icons = 图标
prefs-icon-theme = 图标主题
prefs-icons-rivet = Rivet 自带
prefs-icons-desktop = 桌面图标主题
prefs-file-icons = 文件和文件夹
prefs-file-icons-typed = 按类型，彩色
prefs-file-icons-theme = 来自图标主题
prefs-file-icons-hint = “按类型”为每种文件提供各自的彩色图标，并向强调色着色。
prefs-color-theme = 颜色主题
prefs-code-colors = 代码颜色
prefs-code-colors-follow = 跟随应用颜色
prefs-code-colors-hint = 只更改代码，不影响标签页或侧边栏。
prefs-text = 文字
prefs-font = 字体
prefs-font-system = 系统（{ $font }）
prefs-size = 大小
prefs-line-height = 行高
prefs-line-height-tip = 1.00× 为字体本身的间距；1.50× 增加半行
prefs-formatting = 格式化
prefs-format-on-save = 保存时格式化
prefs-format-on-save-hint = 使用“插件”页面中适用于该文件语言的格式化插件。
prefs-indentation = 缩进
prefs-detect-indent = 跟随每个文件自己的缩进
prefs-detect-indent-hint = 按你打开的每个文件匹配制表符或空格及其宽度。
prefs-indent-with = 否则缩进使用
prefs-spaces = 空格
prefs-tabs = 制表符
prefs-tab-size = 制表符宽度
prefs-suggestions = 建议和错误
prefs-autocomplete = 输入时显示建议
prefs-autocomplete-hint = Enter 或 Tab 插入建议；Esc 关闭列表。
prefs-autocomplete-hint-keys = 随时按 { $keys } 显示建议。Enter 或 Tab 插入；Esc 关闭列表。
prefs-lsp = 使用语言服务器
prefs-lsp-hint = 借助每种语言已安装的服务器，为错误添加下划线并提供更智能的建议。
prefs-keys = 按键
prefs-vim = Vim 按键
prefs-vim-hint = Normal、Insert 和 Visual 模式；“键盘”页面列出了所有按键。
prefs-layout = 布局
prefs-wrap = 自动换行长行
prefs-line-numbers = 行号
prefs-show = 显示
prefs-menubar = 菜单栏
prefs-menubar-hint = 关闭后，菜单将移到左上角的菜单按钮中。
prefs-menubar-hint-keys = 关闭后，菜单将移到左上角的菜单按钮中。按 { $keys } 可打开或关闭。
prefs-sidebar = 侧边栏（文件、搜索和 Git）
prefs-sidebar-hint = 按 { $keys } 可显示或隐藏。
prefs-statusbar = 状态栏
prefs-recent = 最近的文件夹和文件
prefs-recent-none = 暂无。
prefs-recent-count = 在开始页面上显示 { $count } 个。
prefs-recent-clear = 清除列表
cloud-why = 将这台电脑与你的 Burrow 配对，让 Edit 的设置在每台电脑上保持一致。
cloud-settings = 让 Edit 的外观、字体和按键在每台已配对的电脑上保持一致。

## The quick panel (Ctrl+Shift+P): each command's group, then its name.

quick-group-file = 文件
quick-new-file-in-the-workspace = 在工作区中新建文件…
quick-new-window = 新建窗口
quick-open-folder-by-path = 按路径打开文件夹…
quick-open-file-by-path = 按路径打开文件…
quick-close-tab = 关闭标签页
quick-group-go = 转到
quick-show-what-it-is-hover = 显示它是什么（悬停）
quick-back = 后退
quick-forward = 前进
quick-group-edit = 编辑
quick-group-view = 视图
quick-menu-bar = 菜单栏
quick-group-theme = 主题
quick-follow-system = 跟随系统
quick-light = 浅色
quick-dark = 深色
quick-group-editor = 编辑器
quick-color-theme = 颜色主题…
quick-change-language = 更改语言…
quick-vim-keys = Vim 按键
quick-format-on-save = 保存时格式化
quick-indentation = 缩进…
quick-convert-indentation-to-spaces = 将缩进转换为空格
quick-convert-indentation-to-tabs = 将缩进转换为制表符
quick-group-app = 应用
quick-group-workspace = 工作区
quick-group-plugin = 插件
quick-group-git = Git
quick-sync-pull-then-push = 同步（先拉取，再推送）
quick-group-recent = 最近
quick-group-language = 语言
quick-group-tab-key = Tab 键
quick-group-width = 宽度
quick-group-remote = 远程
quick-group-branch = 分支
quick-group-new = 新建
quick-open-recent = 打开 { $path }
quick-indent-now-tabs = 缩进现在使用制表符
quick-indent-now-spaces = 缩进现在使用空格
quick-indent-matches = 缩进已经一致
quick-git-busy = Git 仍在处理中。请稍后再试。
quick-open-folder-first = 请先打开一个文件夹
quick-open-folder-first-keys = 请先打开一个文件夹（{ $keys }）
quick-listing = 正在列出文件夹中的文件…
quick-files-none = 没有匹配的文件
quick-files-hint = 转到文件…
quick-commands-hint = 输入命令或选项…
quick-commands-none = 没有匹配的命令
quick-follow-app-colors = 跟随应用颜色
quick-themes-hint = 选择编辑器颜色主题…
quick-themes-none = 没有匹配的主题
quick-fixes-hint = 快速修复和重构
quick-nothing-matches = 没有匹配项
quick-lang-auto = 自动检测（{ $language }）
quick-lang-plain = 纯文本
quick-lang-hint = 将此文件显示为…
quick-lang-none = 没有匹配的语言
quick-indent-spaces = 使用空格缩进
quick-indent-tabs = 使用制表符缩进
quick-tab-size = 制表符宽度：{ $width }
quick-spaces = 空格：{ $width }
quick-detect-tabs = 根据文件检测（制表符）
quick-detect-spaces = 根据文件检测（{ $width } 个空格）
quick-detect-none = 根据文件检测（尚未缩进）
quick-indent-hint = 此文件的缩进…
quick-create-branch = 在此处创建分支“{ $branch }”
quick-branches-reading = 正在读取分支…
quick-branches-none = 没有匹配的分支。输入名称可新建分支。
quick-branches-hint = 切换到分支，或输入新分支的名称…
quick-line = 第 { $line } 行
quick-line-hint = 行号，1 到 { $lines }…
quick-line-none = 请输入数字
quick-as-workspace = 作为工作区
quick-as-workspace-new-window = 作为新窗口的工作区
quick-browse-file = 要打开的文件…（输入路径）
quick-browse-folder = 要打开的文件夹…（输入路径）
quick-browse-folder-new-window = 要在新窗口中打开的文件夹…（输入路径）
quick-browse-none = 此处没有匹配项

## The quick panel's key legend, as in "Up/Down choose · Enter open · Esc close". Each word
## follows its key and says what the key does; keep them short and lowercase.

legend-choose = 选择
legend-open = 打开
legend-close = 关闭
legend-run = 运行
legend-preview = 预览
legend-choose-one = 选择
legend-keep-current = 保留当前项
legend-apply = 应用
legend-go-there = 前往
legend-switch = 切换
legend-go = 转到
legend-fill-in = 填入
legend-open-or-go-in = 打开或进入

## How long ago a branch last changed, in the branch list.

ago-now = 刚刚
ago-minutes = { $count } 分钟前
ago-hours = { $count } 小时前
ago-days = { $count } 天前
ago-months = { $count } 个月前
ago-years = { $count } 年前

## A quick fix's kind, under its title. These follow the language server's own kinds.

fix-kind-quickfix = 快速修复
fix-kind-extract = 提取
fix-kind-inline = 内联
fix-kind-refactor = 重构
fix-kind-organize-imports = 整理导入
fix-kind-source = 源代码

## AI Tools in Preferences: what AI assistants can do in Rivet Edit. Each tool's name, then a
## line about it.

tool-open_file = 打开文件
tool-open_file-about = 文本文件在磁盘上的原样文本，保留每个空格，以便将其中一部分交给 edit_apply_edit。
tool-apply_edit = 应用编辑
tool-apply_edit-about = 替换文件中的确切文本并保存。
tool-save = 保存文件
tool-save-about = 用此文本写入整个文件，并创建所需的文件夹。

## The start page's two column headings, written in capitals like the sidebar's.

start-heading = 开始
start-recent-heading = 最近

## Odds and ends: Find's broken pattern, the language names that are words, the shell plugin.

find-bad-pattern = 不是有效的表达式
lang-config = 配置
lang-plain = 纯文本
lang-text = 文本
shell-no-recent-yet = 还没有最近的文件夹：在 Rivet Edit 中打开一个
shell-no-recent = 没有最近的文件夹
shell-recent = { $count } 个最近的文件夹

## Why a file can't be opened, after "Couldn't open NAME:". Lowercase, as they continue a line.

open-too-big-to-read = 文件超过 20 MB
open-not-text = 不是文本文件
open-not-utf8 = 不是 UTF-8 文本
open-too-big = 文件超过 8 MB，Rivet Edit 目前无法打开这么大的文件
open-too-long = 文件超过 200,000 行，Rivet Edit 目前无法打开这么长的文件
trash-other-disk = 它与回收站不在同一磁盘上

## Vim keys: messages on the command line, as Vim says them.

vim-not-found = 找不到模式：{ $pattern }
vim-not-found-bare = 找不到模式
vim-no-search = 没有上一次的搜索
vim-substitutions = { $count } 处替换
vim-not-command = 不是编辑器命令：{ $command }
vim-bad-pattern = 无效的模式：{ $pattern }

## A language server that couldn't help. $server is its program's name, as in rust-analyzer.

lsp-not-installed = 未安装 { $server }
lsp-start-failed = { $server } 无法启动：{ $error }
lsp-stopped = { $server } 已停止
lsp-couldnt-start = { $server } 无法启动
lsp-refused = { $server } 拒绝启动
