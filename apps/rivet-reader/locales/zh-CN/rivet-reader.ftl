# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-reader --help, and what it prints. Keep the command, its options and FILE as they are; the descriptions are lined up after them by the program.

help-title = Rivet Reader：阅读 PDF 和漫画，滚动或逐页阅读
help-usage = 用法：
help-desktop-entry = 将 Rivet Reader 添加到应用启动器（仅当前用户）
help-help = 此帮助
help-version = 版本
cli-added = 已添加 { $path }
help-open-empty = 不带文档打开：打开一个，或拖入一个
help-open-file = 打开 PDF、漫画（cbz、cbr、cb7）或图片
help-resume = 文件会在上次离开的页面打开。

## Errors on the command line, after "rivet-reader: ". Clauses in lower case. $error is the system's reason.

error-no-program = 找不到此程序：{ $error }
error-write = 无法写入 { $path }：{ $error }
error-unknown-option = 未知选项 { $option }（参见 --help）
error-window = 无法打开窗口：{ $error }
error-settings = 无法保存设置：{ $error }

## The window title.

window-title = { $name } – Rivet Reader

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = 文件
menu-edit = 编辑
menu-view = 查看
menu-help = 帮助
menu-button = 菜单
menu-go = 转到
menu-copy = 复制
menu-dark-pages = 深色页面
menu-zoom = 缩放
dark-with-desktop = 跟随桌面
dark-always = 始终
dark-never = 从不
zoom-fit-width = 适应宽度
zoom-fit-page = 适应页面
zoom-percent = { $percent }%

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = 打开…
action-print = 打印…
action-select_all = 选择本页文字
action-single_page = 单页
action-status_bar = 状态栏
action-dark_pages = 深色页面
action-fit_width = 适应宽度
action-actual_size = 实际大小
action-fit_page = 适应页面
action-rotate_right = 向右旋转
action-rotate_left = 向左旋转
action-menu_bar = 显示菜单栏
action-first_page = 第一页
action-last_page = 最后一页
action-about = 关于 Rivet Reader

## Keyboard page and Quick Actions: groups of Rivet Reader's own, and keys that can't be changed.

group-zoom = 缩放
group-find = 查找
key-copy-the-selected-text = 复制所选文字
key-next-or-previous-match-in-the-find-box = 在查找框中转到下一个或上一个匹配
key-close-the-find-bar-or-clear-the-selection = 关闭查找栏或清除选择
key-next-or-previous-page = 下一页或上一页
key-scroll = 滚动
key-scroll-a-screen = 滚动一屏

## Quick Actions (Ctrl+Shift+P): commands, the outline's sections and pages.

quick-hint = 输入命令、章节或页码…
quick-empty = 没有匹配项
quick-legend = Up/Down 选择   ·   Enter 运行   ·   Esc 关闭
quick-go-to-page = 转到第 { $page } 页
page-number = 第 { $page } 页

## The toolbar and status bar.

tip-sidebar = 侧边栏
tip-open = 打开文档
tip-find = 查找
tip-dark-pages = 深色页面：深色页面上的浅色文字
tip-single-page = 单页：一次一页，而非滚动
tip-rotate = 旋转
tip-zoom-in = 放大
tip-zoom-out = 缩小
page-field = 页码
page-of = / { $total }

## The find bar.

find-hint = 在文档中查找
find-previous = 上一个
find-next = 下一个
find-match-case = 区分大小写
find-match-case-tip = 匹配大写和小写
find-not-found = 未找到
find-searching = 正在搜索第 { $page } 页，共 { $total } 页…
find-count = { $count }
find-count-searching = { $count }，搜索中…
find-at = { $at }/{ $count }
find-at-searching = { $at }/{ $count }，搜索中…
find-close = 关闭（Esc）

## The sidebar.

side-pages = 页面
side-outline = 大纲

## The pages.

pages-name = 页面
scroll-name = 文档中的位置
opening = 正在打开 { $name }…
opening-stop = 停止
empty-title = 未打开文档
empty-line = 打开 PDF 或漫画，或将其拖到这里。
empty-open = 打开…
failed-title = 无法打开 { $name }
no-pdfium-title = 未安装 PDFium
no-pdfium-line = 请用软件包管理器安装它，或从 Rivet Manager 获取 Rivet Reader。

## Messages at the bottom for a few seconds. $error is why, from the system.

said-printed = 已发送到打印机。
error-print = 文档未能打印。
error-link = 无法打开链接。

## A locked PDF: the password window.

password-title = { $name } 已加密
password-line = 输入密码以打开它。
password-wrong = 该密码无法打开它。请重试。
password-open = 打开
password-field = 密码

## Properties: a window of the document's details. Row names are narrow; keep them short.

props-title = 属性
props-file = 文件
props-folder = 文件夹
props-doc-title = 标题
props-author = 作者
props-subject = 主题
props-made-with = 制作工具
props-pdf-version = PDF 版本
props-pages = 页数
props-page-size = 页面大小
props-page-size-value = { $width } × { $height } 毫米（{ $width_in } × { $height_in } 英寸）
props-file-size = 文件大小

## The file picker, and dropping a file on the window.

picker-open = 打开文档
picker-pictures = 图片
drop-to-open = 拖放以打开

## Preferences.

prefs-appearance-about = 颜色、风格和文字大小
prefs-keyboard-about = 按键及其作用
prefs-general-about = Rivet Reader 如何显示文档
prefs-pages = 页面
prefs-dark-pages = 深色页面
prefs-single = 一次显示一页
prefs-window = 窗口
prefs-menubar = 显示菜单栏
prefs-statusbar = 显示状态栏
about-line = 阅读 PDF 和漫画。

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = 通过标准输入输出向 AI 助手提供工具
prefs-tools-about = AI 助手可以使用什么，以及何时询问
tool-read_document = 读取文档信息
tool-read_document-about = 文档的页数、标题、作者，以及带每个标题所在页码的大纲。
tool-read_pages = 以文本读取页面
tool-read_pages-about = PDF 页面的文本，与从窗口复制得到的相同。
tool-search_document = 搜索文档
tool-search_document-about = 在 PDF 中查找字词：每处位置及其页码和前后文字。
tool-list_recent = 列出最近的文档
tool-list_recent-about = 最近打开的文档，最新的在前，附带上次停留的页码。
tool-open_document = 在 Rivet Reader 中打开文档
tool-open_document-about = 在 Rivet Reader 窗口中向用户显示文档：如指定页码则打开该页，否则回到上次停留的位置。
