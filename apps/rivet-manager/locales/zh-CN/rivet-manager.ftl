# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The window's views, in the toolbar and the View menu.

view-apps = 应用
view-plugins = 插件
view-doctor = 诊断
view-cloud = Burrow Bubble
view-settings = 设置
view-switch = 视图

## The menus. Buttons and menu items are Title Case in English.

menu-file = 文件
menu-view = 视图
menu-help = 帮助
menu-button = 菜单

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page.

action-check_for_updates = 检查更新
action-update_all = 全部更新
action-preferences = 设置
action-introduction = 介绍
action-releases_page = 发布页面
action-about = 关于 Rivet Manager

## The Keyboard page: keys that can't be changed, in the introduction tour.

group-introduction = 介绍
key-next-step = 下一步
key-step-back = 上一步
key-skip-it = 跳过

## The toolbar and the status bar along the window's bottom.

search-apps = 搜索应用
doctor-check-again = 重新检查
status-looking = 正在查找 Rivetsoft 应用…
status-check-failed = 无法检查更新：{ $error }
status-up-to-date = 全部已是最新
status-pick-apps = 选择你想要的应用
status-updates-ready = { $count } 个更新可用
status-checking = 正在检查…
status-checked = 检查于 { $ago }

## The Apps view.

apps-looking = 正在查看已安装的内容…
filter-show = 显示
filter-all = 全部
filter-installed = 已安装
filter-updates = 更新
filter-updates-count = 更新 ({ $count })
apps-check-tip = 检查更新 ({ $keys })
apps-update-all = 全部更新
apps-update = 更新
group-desktop = 桌面
group-installed = 已安装
group-get-more = 获取更多应用
group-coming-soon = 即将推出
group-build = 从源代码构建
group-utilities = 实用工具
# What each utility is, under its name on its card.
utility-fetch = 在终端中一眼看清这台电脑，吉祥物 Rivet 陪在旁边
utility-icons = 让应用图标换上统一的底板，颜色跟随你的桌面
utility-cursors = 适用于任何桌面的 Modern、Retro、Glass 和 Beige 光标主题
utility-build = 创建、运行、检查、截图、打包和发布 Rivetsoft 应用
apps-no-match = 没有与“{ $query }”匹配的应用
apps-none-installed = 尚未安装任何应用。请在“全部”中选择一个。
apps-desktop-elsewhere = Softcore 和 Rivet Shell 请通过 Rivetsoft 桌面的软件包、Rivet Mixtape 或 rivet-tui 获取。

## An app's card: its "…" menu.

card-remove-welcome = 卸载 Rivet Welcome
card-whats-new = 新功能
card-install-here = 安装到这台电脑
card-allow-updates = 允许更新
card-keep-version = 保持此版本
card-remove = 卸载…
card-more = { $app } 的更多选项
card-action = { $action }，{ $app }
card-icon = { $app } 图标

## An app's card: the tag after its name, when its version isn't from the channel the person picked.

tag-edge = Edge
tag-alpha = Alpha
tag-stable = Stable

## An app's card: the line under its description (left end), and the notes that replace it.

card-not-on-login = 尚未加入登录界面
card-login-other = 登录界面启动的是另一个 { $app }
card-still-on-login = 仍在登录界面中
card-remove-ask = 卸载 { $app }？其设置和你的文件会保留。
card-running-appimage = 正从 AppImage 运行
card-running-from = 正从 { $folder } 运行
card-left-alone = { $origin }，保持原样
card-updated-there = { $origin }，在那里更新
card-shadows-package = 系统软件包里也有这个应用。删除这个副本即可使用系统的。
card-kept = 保持在此版本
card-kept-new = 保持在此版本 · { $version } 已发布
card-new-out = { $version } 已发布
card-newer = 比最新发布版本更新
card-built-here = 在此系统上从源代码构建
card-interrupted = { $version } 的安装没有完成
card-released = 发布于 { $day } · { $size }
card-no-download = 没有适用于此系统的下载
card-not-released = 尚未发布

## An app's card: the version at the line's right end.

card-installed = 已安装
card-available = 可用
edge-build-day = { $day }构建
month-short = { $month ->
    [1] 1月
    [2] 2月
    [3] 3月
    [4] 4月
    [5] 5月
    [6] 6月
    [7] 7月
    [8] 8月
    [9] 9月
    [10] 10月
    [11] 11月
   *[12] 12月
}
short-day = { $month }{ $day }日
short-day-year = { $year }年{ $month }{ $day }日

## An app's card: the buttons and lines along its bottom. Buttons share a card's width, so keep them short.

card-working = 正在处理…
card-cancel = 取消
card-remove-button = 卸载
card-add-to-login = 加入登录界面
card-use-installed = 使用已安装的
card-take-off-login = 从登录界面移除
card-settings = 设置
card-open = 打开
card-run-in-terminal = 在终端中运行 { $program }
card-choose-on-login = 在登录界面选择 { $app }
card-switch-to = 切换到 { $version }
card-update = 更新
card-update-to = 更新到 { $version }
card-install = 安装
card-reinstall = 重新安装
card-build-with = 使用 rivet-tui build { $id } 构建
card-build-readme = 目前请从源代码构建（参见 README）
card-using-it = 正在使用

## Notes under a card after something happened. $app is the app's name; $error is why, as a clause in lower case.

note-installed = { $app } { $version } 已安装
note-installed-restart = { $app } { $version } 已安装（重新打开以使用新版本）
note-install-failed = 无法安装 { $app }：{ $error }
note-open-failed = 无法打开 { $app }：{ $error }
note-removed-settings = { $app } 已卸载（其设置仍保留）
note-removed = { $app } 已卸载（其设置和你的文件仍保留）
note-remove-failed = 无法卸载 { $app }：{ $error }
note-welcome-removed = Rivet Welcome 已卸载。其设置现归 Rivet Manager 使用。
note-welcome-failed = 无法卸载 Rivet Welcome：{ $error }
note-on-login = { $app } 已加入登录界面
note-off-login = { $app } 已从登录界面移除
note-still-on-login = 登录界面仍列出 { $app }：{ $reason }。
note-kept = { $app } 将保持在 { $version }，直到你再次允许更新
note-no-version = 它没有说明自己的版本
note-updates-again = { $app } 将再次更新
note-keep-failed = 无法将 { $app } 保持在此版本：{ $error }
note-allow-failed = 无法允许 { $app } 更新：{ $error }
note-picker-on = 其他应用重新使用 Rivet Files 打开和保存文件
note-picker-failed = Rivet Files 无法设置文件选择器。请在 Rivet Files 偏好设置的“系统”下重试。

## The Plugins view

plugins-lead = 插件为 Rivet Notes、Edit 和 Files 添加功能。安装一次，即可用于该插件支持的所有应用；每个插件在你开启前都保持关闭。
plugins-looking = 正在读取插件列表…
plugins-here = 已安装
plugins-none-here = 还没有插件
plugins-in-list = 插件列表中
plugins-list-unread = 读取插件列表后会显示在这里
plugins-all-here = 列表中的插件都已安装
plugins-foot = Rivetsoft 会在收录前审核每个插件及其更新。开启的插件以你的身份运行。
plugin-revoked = 已被插件列表关闭：{ $reason }
plugin-needs = 需要 { $what }
plugin-came-with = 随 Rivet { $app } 提供
plugin-by-version = { $author } · { $version }
plugin-by = { $author }
plugin-install = 安装
plugin-remove = 移除
plugin-update = 更新到 { $version }
plugin-updated = { $name } 已更新到 { $version }。
plugin-installed = { $name } 已安装。开启后即可使用。
plugin-installed-on = { $name } 已安装并开启，与你移除它之前一样。
plugin-removed = { $name } 已移除。

## The Doctor view.

doctor-looking = 正在查看应用使用的组件…
doctor-all-here = 已安装应用使用的组件都已齐全
doctor-missing = 缺少 { $count } 个组件
doctor-to-fix = { $count } 个问题待修复
doctor-missing-to-fix = { $missing }，{ $problems }
doctor-line-missing = 应用缺少它们也能工作。安装其中一个即可获得下方所列功能。
doctor-line-problems = 下方每一项都说明了该怎么做。
doctor-line-fine = 安装更多应用后，它们使用的组件会添加到此页面。
doctor-all-command = 一条命令全部安装
doctor-unknown-system = Rivet 不知道此系统的软件包管理器，因此会列出每个组件的名称供你安装。
doctor-install-again = 重新安装
doctor-add-to-login = 加入登录界面
doctor-use-installed = 使用已安装的
doctor-set-up-again = 重新设置
doctor-copy-tip = 粘贴到终端中：终端会要求输入密码

## Settings: the pages down the sidebar, and the line under each page's title.

page-updates = 更新
page-apps = 应用位置
page-accounts = 在线账户
page-updates-about = 获取哪些版本，以及 Manager 何时检查
page-appearance-about = Rivet Manager 的外观
page-apps-about = 安装的应用存放在哪里
page-accounts-about = Rivetsoft 应用都能使用的账户
page-tools-about = AI 助手可以对 Rivetsoft 应用做什么
page-keyboard-about = 按键及其功能

## Settings: Updates.

settings-tray = 托盘
settings-keep-in-tray = 将 Rivet Manager 保留在托盘中
settings-tray-hint = 登录时自动启动，有可用更新时显示圆点。
settings-notify = 有可用更新时发送通知
settings-look-for = 检查更新
settings-only-at-sign-in = 仅在登录时
settings-every-day = 每天
settings-every-hours = 每 { $count } 小时
settings-versions = 版本
channel-stable = Stable
channel-alpha = Alpha
channel-edge = Edge
channel-stable-hint = 尚无稳定版本的应用将获取其 Alpha 版本。
channel-alpha-hint = 所有应用的 Alpha 版本，一经发布即可获取。
channel-edge-hint = 每个应用的最新代码，每晚构建。可能会出问题。

## Settings: Where apps go.

settings-programs = 程序
settings-programs-go = 程序安装在 { $folder } 中，每个应用都会添加到应用启动器。
settings-not-on-path = 请从启动器打开：终端不会在该文件夹中查找。
settings-others-left = 以其他方式（如软件包或 Flatpak）安装的应用由其自行管理。

## Settings: About.

about-line = 安装和更新 Rivetsoft 应用。
about-intro = 显示介绍
about-releases = 打开发布页面

## The introduction, shown the first time the window opens. Rivet, the mascot, says hello and shows
## the app in five short steps. Each heading has room for about 32 characters, each body for about 160.

intro-welcome-heading = 你好，我是 Rivet
intro-welcome-body = Rivet Manager 用来安装 Rivetsoft 应用并保持更新。下面带你快速看一遍。
intro-files-heading = 安装和更新
intro-files-body = 在“应用”页面选择一个应用，然后选择“安装”。有新版本时，卡片上会出现“更新”，托盘图标也会提醒你。
intro-docs-heading = 问问诊断
intro-docs-body = 有些应用借助系统中的一两个程序能做更多事。“诊断”页面会列出缺少的组件和安装它们的命令。
intro-island-heading = Burrow Bubble，按需使用
intro-island-body = Burrow Bubble 是你自己托管的服务器，让你的应用在每台电脑上保持一致。没有它，每个应用也都能正常使用。
intro-hello-heading = 以后都能找到
intro-hello-body = 托盘、更新和外观都在“设置”中。这个介绍也在那里，位于“显示介绍”。
intro-skip = 跳过
intro-back = 上一步
intro-next = 下一步
intro-get-started = 开始使用

## The Burrow Bubble view.

cloud-why = Burrow Bubble 是你自己托管的服务器。将这台电脑与它配对，让你的应用在每台设备上保持一致。
cloud-looking = 正在查找可同步的应用…
cloud-apps = 应用
cloud-install-to-sync = 在“应用”页面安装 Notes、Calendar、Bookmarks、Edit 或 Terminal 即可同步。
cloud-update-app = 更新 { $app } 并打开一次，即可在此开启或关闭。
cloud-sync-settings = 同步设置
cloud-sync-settings-hint = 外观、字体和按键。开启后将采用服务器上已有的设置。
cloud-switches-too = 每个应用也有这些开关。已打开的应用会在下次同步时应用更改。
cloud-checking = 正在检查服务器…
cloud-connected = 已连接。
cloud-connected-as = 已以 { $person } 的身份连接。
cloud-unreachable = { $unreachable }连接恢复后，应用会发送各自的更改。
cloud-check-again = 重新检查

## The tray icon: its tooltip, its menu and its notifications.

tray-looking = 正在检查更新…
tray-check-failed = 无法检查更新：{ $error }
tray-up-to-date = Rivetsoft 应用已是最新
tray-one-ready = 有 1 个更新可用：{ $apps }
tray-many-ready = { $count } 个更新可用：{ $apps }
tray-install-one = 安装更新
tray-install-many = 安装 { $count } 个更新
tray-looking-menu = 正在检查更新…
tray-check = 检查更新
tray-open = 打开 Rivet Manager
tray-quit = 退出
tray-updating = 正在更新 { $app }…
notify-updated = 已更新
notify-apps-updated = 已更新 { $count } 个应用
notify-some-failed = 部分更新未能安装
notify-one-update = 有 1 个 Rivetsoft 应用更新
notify-many-updates = 有 { $count } 个 Rivetsoft 应用更新
notify-open = 打开

## The command line: rivet-manager --help. Keep the commands and options as they are; the
## descriptions are lined up after them by the program.

help-title = Rivet Manager：安装和更新 Rivetsoft 应用，并用托盘图标提示新内容
help-usage = 用法：
help-open = 打开窗口（开启托盘时也启动托盘）
help-tray =
    仅显示托盘图标：启动时及每隔几小时检查更新，
    点击时打开窗口
help-check = 检查更新并列出（有更新时退出码为 2）
help-list = 所有应用，以及已安装和已发布的版本
help-install = 按名称安装或更新应用（files、notes、edit 等）
help-update = 安装所有更新
help-remove = 卸载由它安装的应用（设置和文件会保留）
help-remove-welcome = 卸载改名前遗留的 Rivet Welcome
help-desktop-entry = 将 Rivet Manager 添加到应用启动器（仅当前用户）
help-help = 显示此帮助
help-version = 显示版本
help-old-name = 改名为 Rivet Manager 之前的名称 rivet-welcome 也可以运行它。
help-where =
    应用只为你一个人安装（无需密码）：程序安装在 ~/.local/bin，应用添加到启动器，
    来源是 { $url } 上的压缩包。

## The command line: what the commands print. $app is an app's name.

cli-not-released = 未发布
cli-no-download = 没有适用于此系统的下载
cli-mark-update = ← 可更新
cli-mark-update-kept = ← 可更新，保持在此版本
cli-mark-kept = 保持在此版本
cli-running-from = { $version }（从 { $path } 运行）
cli-from = { $version }（{ $origin }：{ $path }）
cli-list-line = { $id } { $title } 已安装 { $have } 已发布 { $out }{ $mark }
cli-up-to-date = Rivetsoft 应用已是最新。
cli-no-app = rivet-manager：没有名为 { $name } 的应用（参见 rivet-manager list）
cli-nothing-to-update = 没有需要更新的内容。
cli-not-updated-here = { $app }：不在此处更新，{ $why }
cli-kept-waits = { $app } 保持在 { $version }，因此其更新暂缓。
cli-not-released-yet = { $app }：尚未发布
cli-no-download-build = { $app }：没有适用于此系统的下载（请用 rivet-tui build 从源代码构建）
cli-already-installed = { $app } { $version } 已安装。
cli-installing = 正在安装 { $app } { $version }…
cli-installed = 已安装 { $app } { $version }。
cli-remove-which = rivet-manager：要卸载哪个应用？（参见 rivet-manager list）
cli-install-which = rivet-manager：要安装哪个应用？（参见 rivet-manager list）
cli-not-installed-here = { $app }：未安装在此处（{ $folder } 中）
cli-removed = 已卸载 { $app }。
cli-added = 已添加 { $path }
cli-no-welcome = 这里没有可卸载的 Rivet Welcome。
cli-welcome-removed = 已卸载 Rivet Welcome。其设置现归 Rivet Manager 使用。
cli-unknown-option = rivet-manager：未知选项 { $option }（参见 --help）
cli-already-open = Rivet Manager 已打开。
cli-window-failed = rivet-manager：无法打开窗口：{ $error }
cli-tray-running = Rivet Manager 的托盘已在运行。
cli-tray-off = rivet-manager：托盘已关闭（在窗口的“设置”中）
cli-no-tray = rivet-manager：还没有可显示图标的托盘（面板启动后才会出现）

## Errors from setting up the launcher entry and the tray's sign-in entry. Clauses in lower case, after "rivet-manager: ".

error-no-program = 找不到此程序
error-settings = 无法保存设置：{ $error }
error-write = 无法写入 { $path }：{ $error }
error-remove = 无法删除 { $path }：{ $error }
error-make = 无法创建 { $path }：{ $error }

## The AI Tools page: what AI assistants can do through rivet-tui, one row per tool.

tool-list_apps = 列出 Rivetsoft 应用
tool-list_apps-about = 所有 Rivetsoft 应用，包括已安装的内容、各通道（stable、alpha、edge）提供的版本，以及哪些有更新。
tool-app_status = 单个应用的状态
tool-app_status-about = 一个 Rivetsoft 应用：已安装的内容和位置、其通道、各通道提供的版本，以及是否有更新。
tool-install_app = 安装应用
tool-install_app-about = 从发布版本安装 Rivetsoft 应用；如已安装，则更新它。
tool-update_apps = 安装更新
tool-update_apps-about = 安装一个 Rivetsoft 应用的更新；省略 app 时安装所有应用的更新。
tool-pin_app = 将应用保持在某个版本
tool-pin_app-about = 将 Rivetsoft 应用保持在当前版本或 version 指定的版本（如非此处安装的版本则先安装），使更新不再改动它；使用 unpin: true 可让它重新更新。
tool-remove_app = 卸载应用
tool-remove_app-about = 卸载这台电脑当前用户安装的 Rivetsoft 应用：其程序、启动器条目和图标。
tool-doctor = 检查这台电脑
tool-doctor-about = 对每个已安装的 Rivetsoft 应用，列出它在此缺少的程序和库（如 Rivet Cinema 的 libmpv）及各自的作用，以及 PATH、登录界面、文件选择器和托盘的情况，并附上适用于此系统的安装命令或处理方法。
tool-list_plugins = 列出插件
tool-list_plugins-about = Rivet Notes、Rivet Edit 和 Rivet Files 的插件：已安装或随应用提供的插件，以及插件列表中的插件，包括各自支持的应用、版本、是否开启以及是否有更新。
tool-install_plugin = 安装插件
tool-install_plugin-about = 从插件列表安装插件；如已安装则更新。开启前保持关闭。
tool-turn_plugin = 开启或关闭插件
tool-turn_plugin-about = 在已安装插件支持的所有应用中开启或关闭它。
tool-remove_plugin = 移除插件
tool-remove_plugin-about = 移除此人安装的插件。其设置会保留。

## Keyboard page groups of Rivet Manager's own.

group-help = 帮助

## Building from source

card-build-source = 从源代码构建…
card-download-instead = 改为下载
card-builds = 从源代码构建
card-show-build = 查看
note-downloads = { $app } 从下次更新起改为下载
note-build-failed = 无法构建 { $app }：{ $error }
note-build-stopped = 已停止构建 { $app }
build-title = 从源代码构建 { $app }
build-line = 版本 { $version } 将在这台电脑上编译，可能需要一段时间。
build-looking = 正在检查所需组件…
build-need-rust = Rust { $version } 或更高版本
build-need-compiler = C 编译器
build-found = 已找到
build-missing = 缺少
build-copy = 复制
build-keep = 以后的更新也从源代码构建
build-start = 构建
build-meta = 版本 { $version } · { $time } · 同时编译 { $count } 个 crate
build-back = 返回应用
build-stop = 取消构建
build-done = { $app } { $version } 已构建并安装
build-stopped = 已停止构建。已编译的内容会保留到下次使用。
build-couldnt = 无法构建 { $app }
build-again = 重试
build-log = 打开日志
build-close-title = 停止构建并关闭？
build-close-line = 关闭 Rivet Manager 会停止构建。
build-close-yes = 停止并关闭
build-close-no = 继续构建
install-close-title = 完成后关闭？
install-close-line = Rivet Manager 仍在安装或更新应用。完成后就会关闭。
install-close-yes = 完成后关闭
install-close-no = 保持打开
system-close-title = 更新完成后关闭？
system-close-line = 系统更新仍在进行。完成后 Rivet Manager 就会关闭。
system-close-yes = 完成后关闭
system-close-no = 保持打开
settings-source = 构建
settings-build-source = 从源代码构建应用
settings-build-hint = 比下载耗时更长，并且需要 Rust、C 编译器和 git。
settings-build-files = 构建文件占用 { $size }
settings-build-remove = 删除
tray-building = 正在构建 { $app }…

## System updates.

view-system = 系统
system-update = 立即更新
system-check-again = 重新检查
system-restart = 立即重启
system-updated = 系统已更新。
system-looking = 正在检查系统更新…
system-on-checked = { $system }，{ $ago }检查
system-check-failed = 无法检查系统更新：{ $error }。
system-flatpak-check-failed = 无法检查 Flatpak 更新：{ $error }
settings-system = 系统更新
settings-system-other = 此系统由 { $updater } 更新。
settings-system-open = 打开 { $updater }
settings-system-open-failed = 无法打开 { $updater }：{ $error }
settings-system-on = 用 Rivet Manager 更新系统
settings-system-mixtape = 一次更新涵盖系统的软件包、Rivet 桌面和 Flatpak 应用。
settings-system-through = 更新通过 { $program } 进行，Flatpak 应用也一起更新。
settings-system-needs-packagekit = 需要 PackageKit，但这里没有安装。
settings-system-image = 此系统以整个映像的方式更新，所以 Rivet Manager 把更新留给它。
settings-system-live = Live 会话不会更新。安装之后才开始系统更新。
tray-system-ready = 有系统更新：{ $summary }
tray-system-update = 更新系统…
notify-system = 有系统更新
notify-system-update = 更新
help-system = 打开窗口并显示系统视图
settings-in-shell = 更新在 Rivet Shell 的设置中调整。
settings-in-shell-open = 打开设置
