# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Progress while installing, under the app's row. One line each.

stage-downloading-of = 正在下载… { $got } / { $total }
stage-downloading = 正在下载…
stage-retrying = 连接中断。正在重试（第 { $attempt } 次，共 { $of } 次）…
stage-checking = 正在校验下载内容…
stage-installing = 正在安装…
stage-rolling-back = 没有成功。正在恢复之前的版本…
stage-listing = 正在添加到登录界面，需要你的密码…
stage-installed = 已安装 { $version }

## Another program has the app's lock.

lock-busy-same = 另一个 { $program } 正在安装或卸载它；请等其完成后重试
lock-busy = { $program } 正在安装或卸载它；请等其完成后重试

## Errors while installing. Each is a clause after "Couldn't install Rivet Files: " (lowercase, no period).

error-make-folder = 无法创建 { $path }：{ $error }
error-lock-file = 无法创建锁文件：{ $error }
error-kept-at = 它被固定在 { $version }，因此未安装任何内容
error-newer-installed = 期间已安装了更新的 { $version }，因此未安装任何内容
error-needs-client = { $app } 需要 { $program } { $version } 或更高版本才能安装：请先更新 { $program }，然后重试
error-not-this-apps-release = 该发布版本不属于此应用
error-yanked = { $app } { $version } 因存在问题已撤回。请选择更新的版本。
error-no-download = { $release } 没有适用于这台电脑（{ $os } { $arch }）的下载，因此未安装任何内容
error-no-checksum = { $release } 没有可用于校验下载的校验和，因此未安装任何内容
error-no-installer = 下载内容中没有安装程序 (install.sh)
error-no-program-in-download = 下载内容中没有 { $program } 程序
error-wrong-version = 已安装，但程序显示版本为 { $got }，而不是 { $want }
error-doesnt-start = 已安装，但 { $path } 无法启动
error-missing-libraries = { $app } 需要 { $libraries }，但这台电脑没有安装，因此未安装任何内容。请用系统的软件包安装它们，然后重试
error-put-program = 无法将程序放入 { $path }：{ $error }
error-not-yours = 你无权更改 { $path }，因此未安装任何内容。{ $program } 只为你一个人安装应用，安装到你拥有的文件夹中
error-no-space = { $path } 中可用空间不足，因此未安装任何内容：需要约 { $need }，可用 { $free }
error-keep-download = 无法保存下载内容：{ $error }
error-download-kept-stopping = 下载不断中断（{ $reason }）；请稍后重试，下载会从中断处继续
error-disk-filled = 下载时磁盘已满，因此未安装任何内容：请在 { $path } 中腾出空间后重试
error-download-missing = 发布版本中缺少下载文件，因此未安装任何内容
error-server-refused = 服务器拒绝了下载（{ $code }），因此未安装任何内容
error-bad-checksum-file = 随附发布的校验和无效，因此未安装任何内容
error-run-sha256sum = 无法运行 sha256sum：{ $error }
error-checksum-mismatch = 下载内容与校验和不符，因此未安装任何内容。可能在传输中损坏：请重试
error-signature-missing = { $app } { $version } 未签名，因此未安装任何内容。如果它刚刚发布，请过几分钟再试
error-signature-bad = 下载内容的签名校验失败，因此未安装任何内容
error-install = 无法安装：{ $error }
error-start-installer = 无法启动安装程序：{ $error }
error-installer-timeout = 安装程序未在 5 分钟内完成
error-disk-full = 磁盘已满，因此无法安装
error-installer-failed = 安装程序出错停止
error-installer-failed-said = 安装程序出错停止（{ $line }）
error-unpack = 无法解压下载内容
error-unpack-full = 无法解压下载内容：磁盘已满
error-unpack-said = 无法解压下载内容：{ $line }
error-session-files = 无法放置会话文件
error-session-files-full = 无法放置会话文件：磁盘已满
error-session-files-said = 无法放置会话文件：{ $line }
error-backup-file = 无法保留 { $path } 的副本以便恢复，因此未做任何更改：{ $error }
error-backup = 无法保留副本：{ $error }

## Why one try at a download stopped, shown inside error-download-kept-stopping's parentheses.

retry-from-start = 从头重新开始
retry-server-answered = 服务器返回 { $code }
retry-wrong-size = 大小为 { $got }，而不是 { $total }

## After an install failed and the app was put back. $error is the error clause before it.

restore-nothing-left = { $error }。没有留下任何已安装的内容
restore-some-left = { $error }。仍有部分内容残留（{ $detail }）
restore-back = { $error }。{ $app } 已恢复原样
restore-failed = { $error }。恢复 { $app } 也失败了（{ $detail }）：请重新安装
interrupted-note = { $app } { $version } 的安装没有完成。请重新安装来修复。

## Installing a compositor (Softcore), which also goes on the login screen.

error-unlisted = { $app } 已安装，但暂时不会出现在登录界面：{ $reason }
error-still-listed = { $app } 已卸载，但登录界面仍列出它：{ $reason }
refusal-declined = 未提供密码
refusal-cant-ask = 这里无法询问你的密码，请在终端中运行 { $command }
session-write = 无法写入 { $path }：{ $error }
session-run = 无法运行 { $program }：{ $error }
session-folders = 无法更改系统文件夹
session-folders-said = 无法更改系统文件夹（{ $detail }）
session-unchanged = 登录界面的文件夹未按预期更改

## Joining names into a list: "libseat, libinput and libgbm". $rest is the names before the last, already joined with ", ".

list-and = { $rest } 和 { $last }

## The releases list from GitHub. Clauses after "Couldn't check for updates: ".

version-edge = { $day } 的 Edge 构建 { $commit }
releases-garbled-why = 无法解析发布列表（{ $error }）
releases-garbled = 无法解析发布列表
github-said = GitHub 返回：{ $message }
github-not-a-list = 不是列表
github-no-releases = GitHub 上没有 { $repo } 的发布版本
github-answered-said = GitHub 返回 { $status }：{ $message }
github-answered = GitHub 返回 { $status }；请稍后重试
github-limit-minute = 这台电脑的 GitHub 检查次数暂时用完；请 1 分钟后重试
github-limit-minutes = 这台电脑的 GitHub 检查次数暂时用完；请 { $count } 分钟后重试
github-limit-hour = 这台电脑的 GitHub 检查次数暂时用完；请 1 小时后重试
github-limit-hours = 这台电脑的 GitHub 检查次数暂时用完；请 { $count } 小时后重试
error-read-file = 无法读取 { $path }：{ $error }

## A server couldn't be reached. Clauses after "Couldn't check for updates: " or "Couldn't install Rivet Files: ".
## $server says which one: github (GitHub), catalog (the catalog of apps), download (the server downloads come from), or anything else, written out in $what.

curl-offline = { $server ->
    [github] 无法访问 GitHub：这台电脑似乎已离线
    [catalog] 无法访问应用目录：这台电脑似乎已离线
    [download] 无法访问下载服务器：这台电脑似乎已离线
   *[other] 无法访问 { $what }：这台电脑似乎已离线
}
curl-refused = { $server ->
    [github] 无法连接到 GitHub；请稍后重试
    [catalog] 无法连接到应用目录；请稍后重试
    [download] 无法连接到下载服务器；请稍后重试
   *[other] 无法连接到 { $what }；请稍后重试
}
curl-slow = { $server ->
    [github] GitHub 响应时间过长；请稍后重试
    [catalog] 应用目录响应时间过长；请稍后重试
    [download] 下载服务器响应时间过长；请稍后重试
   *[other] { $what } 响应时间过长；请稍后重试
}
curl-insecure = { $server ->
    [github] 无法与 GitHub 建立安全连接
    [catalog] 无法与应用目录建立安全连接
    [download] 无法与下载服务器建立安全连接
   *[other] 无法与 { $what } 建立安全连接
}
curl-failed = { $server ->
    [github] 无法访问 GitHub
    [catalog] 无法访问应用目录
    [download] 无法访问下载服务器
   *[other] 无法访问 { $what }
}
curl-failed-said = { $server ->
    [github] 无法访问 GitHub（{ $detail }）
    [catalog] 无法访问应用目录（{ $detail }）
    [download] 无法访问下载服务器（{ $detail }）
   *[other] 无法访问 { $what }（{ $detail }）
}
no-curl = 未安装 curl，{ $program } 需要它来下载：请安装 curl
no-curl-run = 无法运行 curl：{ $error }

## How long ago the list was checked, after "Checked ".

ago-now = 刚刚
ago-minutes = { $count } 分钟前
ago-hours = { $count } 小时前
ago-days = { $count } 天前

## Where an app that Rivet Manager didn't install came from, and why it's left alone.

origin-flatpak = 来自 Flatpak
origin-packages = 来自系统软件包
origin-folder = 位于 { $folder }
left-alone-flatpak = 它来自 Flatpak，请在那里更新
left-alone-packages = 它来自系统软件包，请在那里更新
left-alone-folder = 它通过其他方式安装在 { $folder } 中，因此 { $program } 不会改动它
error-name-taken = { $path } 是程序改名前的 { $app }，因此未安装任何内容。请先更新 { $app }，然后重试
error-start = 无法启动：{ $error }
error-remove = 无法删除 { $path }：{ $error }
needs-client = 需要 { $program } { $version } 或更高版本
withdrawn = { $version } 因存在问题已撤回

## Settings files written by Rivet Manager and rivet-tui. Clauses after "Couldn't save: ".

error-write = 无法写入 { $path }：{ $error }
error-pin-lock = 无法为 { $path } 创建锁：{ $error }

## The catalog: the list of apps Rivet Manager and rivet-tui fetch. Shown by `rivet-tui catalog` and in errors.

catalog-fetched-made = 获取自 { $url }（生成于 { $made }，{ $signed ->
    [yes] 已签名
   *[no] 未签名
}），{ $count } 个应用
catalog-fetched = 获取自 { $url }（{ $signed ->
    [yes] 已签名
   *[no] 未签名
}），{ $count } 个应用
catalog-built-in = 此程序内置的副本，{ $count } 个应用
catalog-too-big = 应用目录地址发送的内容超出了目录大小
catalog-answered = 应用目录地址返回 { $status }
catalog-not-text = 应用目录不是文本
catalog-sig-unfetched = 无法获取应用目录的签名（返回 { $status }）
catalog-sig-bad = 应用目录的签名校验失败，因此未使用
catalog-older = 提供的应用目录生成于 { $made }，早于本机保存的目录（{ $kept }），因此未使用
catalog-cant-keep = 无法将应用目录保存到 { $path }
catalog-newer = 应用目录的格式（{ $format }）比 { $program } 能读取的格式（{ $reads }）更新
catalog-garbled = 无法解析应用目录（{ $detail }）
catalog-update-note = 更新 { $program } 以查看最新应用
catalog-new-blurb = Rivetsoft 应用新成员。

## The Doctor: what the installed apps do without on this computer. Rivet Manager's Doctor page and `rivet-tui doctor`.
## Each finding has a name (a program, a library or a short label), one line on what it adds or what's wrong, and a fix.

doctor-system-debian = Debian 或 Ubuntu
doctor-after-ostree = 之后请重启电脑，新软件包才会生效。
doctor-install-with-manager = 使用系统的软件包管理器安装 { $what }。
doctor-unknown-package = Rivet 不知道 { $what } 对应的 { $system } 软件包：请在系统的软件中心中查找。
doctor-base-about = 缺少它就无法下载和安装任何内容
doctor-path-what = PATH 中的 { $folder }
doctor-path-here = 可在终端中按名称启动应用
doctor-path-missing = 应用可从启动器打开，但无法在终端中按名称启动
doctor-path-fix = 在 shell 的启动文件中将 { $folder } 添加到 PATH，然后打开新终端。
doctor-library-about = 缺少它，应用窗口无法打开
doctor-login-what = 登录界面中的 { $app }
doctor-running-what = 当前运行的 { $app }
doctor-sign-out = 请注销后重新登录。
doctor-remove-package = 卸载为所有用户安装 { $app } 的软件包，即可登录到这一个。
doctor-login-bypassed = 登录界面启动的是 { $app } 的另一个副本，而不是这里安装的
doctor-login-listed = 登录时可以选择 { $app }
doctor-login-missing = 登录界面没有列出 { $app }，因此无法登录到它
doctor-login-changed = 登录界面列出了 { $app }，但按现状无法启动它
doctor-session-runs-other = 你的 { $app } 会话运行的是 { $program }，而不是已安装的 { $ours }
doctor-session-runs-other-version = 你的 { $app } 会话运行的是 { $program } { $version }，而不是已安装的 { $ours }
doctor-running-other = 在你重新登录前，此会话运行的是 { $program } { $version }，而不是已安装的 { $installed }
doctor-picker-what = 以 Rivet Files 作为文件选择器
doctor-picker-broken = Rivet Files 已设为“打开”和“保存”窗口，但其他应用无法访问它
doctor-picker-here = 其他应用使用 Rivet Files 打开和保存文件
doctor-picker-fix = 重新安装 Rivet Files，或关闭其文件选择器。
doctor-tray-what = 系统托盘
doctor-tray-here = Rivet Manager 的图标显示在那里
doctor-tray-missing = 此桌面不显示托盘图标，因此 Rivet Manager 的图标被隐藏
doctor-tray-fix = Rivet Shell 和 KDE 会显示托盘图标；在 GNOME 上需要 AppIndicator 扩展。
doctor-cjk-what = 中文、日文和韩文字体
doctor-cjk-here = 应用可显示中文、日文和韩文
doctor-cjk-missing = 缺少这些字体时，中文、日文和韩文会显示为空白方框
doctor-computer = 这台电脑
doctor-wont-start = 缺少它，{ $app } 无法启动
doctor-install-package-with = 使用系统的软件包管理器安装包含 { $libraries } 的软件包。
doctor-launcher-what = 应用启动器中
doctor-launcher-about = { $app } 不在应用启动器中
doctor-launcher-fix = 运行 { $command }，或重新安装。
doctor-keyring = 密钥环

## What a missing program or library adds to an app: a short phrase with no period, beside the program's name in the Doctor.
## Ids are doctor-gives-APP-PROGRAM.

doctor-gives-files-ffmpeg = 视频缩略图和预览，以及图片、视频和音频的转换
doctor-gives-files-7-zip = 创建 7z 压缩文件，以及打开 rar、iso 等压缩文件
doctor-gives-files-zip = 创建 zip 压缩文件
doctor-gives-files-xz = 创建 tar.xz 压缩文件
doctor-gives-files-zstd = 创建 tar.zst 压缩文件
doctor-gives-edit-git = Git 面板：更改、提交和分支
doctor-gives-ftp-sftp = SFTP 连接
doctor-gives-ftp-secret-tool = 记住连接密码
doctor-gives-ftp-a-keyring = 记住连接密码
doctor-gives-snip-grim = 在 Sway、Hyprland、niri 和 Softcore 上自行截图
doctor-gives-snip-wl-clipboard = 窗口关闭后，复制的图片仍保留在剪贴板中
doctor-gives-color-grim = 在 Sway、Hyprland、niri 和 Softcore 上使用自带的放大镜取色
doctor-gives-color-wl-clipboard = 复制颜色
doctor-gives-vice-7-zip = 打开和创建 7z 压缩文件，以及打开 rar、iso 等压缩文件
doctor-gives-vice-zip = 创建 zip 压缩文件并向其中添加内容
doctor-gives-vice-xz = 创建 tar.xz 压缩文件
doctor-gives-vice-zstd = 创建 tar.zst 压缩文件
doctor-gives-cinema-libmpv = 播放任何内容：Rivet Cinema 通过它播放
doctor-gives-cinema-ffmpeg = 进度条上的画面预览
doctor-gives-calendar-curl = 订阅的日历和在线账户
doctor-gives-calendar-secret-tool = 保持在线日历的登录状态
doctor-gives-calendar-a-keyring = 保持在线日历的登录状态
doctor-gives-longshot-libheif = 打开 HEIC 和 AVIF 图片
doctor-gives-longshot-libjxl = 打开 JPEG XL 图片
doctor-gives-longshot-wl-clipboard = 复制图片
doctor-gives-reader-pdfium = 打开 PDF
doctor-gives-greeter-greetd = 显示登录界面本身
doctor-gives-greeter-cage = 用于显示登录界面的程序：cage、Sway 或 Softcore
doctor-gives-mail-curl = 登录 Google 和 Microsoft 账户
doctor-gives-mail-secret-tool = 保持账户的登录状态
doctor-gives-mail-a-keyring = 保持账户的登录状态
doctor-gives-riveting-podman = 为每个 Rivet 提供专属电脑
doctor-gives-riveting-secret-tool = 记住 API 密钥
doctor-gives-riveting-a-keyring = 记住 API 密钥
doctor-gives-tui-git = 使用 rivet-tui build 从源代码构建应用
doctor-gives-shell-matugen = 根据壁纸生成桌面颜色
doctor-gives-shell-playerctl = 面板和锁屏上的音乐控制
doctor-gives-shell-wireplumber = 音量
doctor-gives-shell-pactl = 在设置中选择音频设备
doctor-gives-shell-pw-record = 音乐可视化效果
doctor-gives-shell-brightnessctl = 屏幕亮度
doctor-gives-shell-networkmanager = Wi-Fi 和网络设置
doctor-gives-shell-bluez = 蓝牙
doctor-gives-shell-power-profiles-daemon = 电源模式

## A build from source (rivet-tui build) stopped because something isn't installed. $command is the install command.

build-needs-compiler-command = 构建需要 C 编译器：{ $command }
build-needs-compiler = 构建需要 C 编译器。请从系统软件包中安装。
build-needs-tool-command = 构建需要 { $tool }：{ $command }
build-needs-tool = 构建需要 { $tool }。请从系统软件包中安装。
build-needs-files-command = 构建需要 { $library } 的开发文件：{ $command }
build-needs-files = 构建需要 { $library } 的开发文件。请从系统软件包中安装。

## Building from source

stage-building = 正在从源代码构建…
stage-building-of = 正在构建… { $done }/{ $total }
stage-waiting = 正在等待另一个构建…
stage-queued = 正在等待轮到它…
build-cancelled = 构建已取消
build-needs-git = 从源代码构建需要 git：请安装后重试
build-needs-rust = 从源代码构建需要 Rust 的 cargo：请从 rustup.rs 安装后重试
build-start = 无法开始构建：{ $error }
build-no-source = 无法从 { $url } 获取源代码
build-no-ref = { $reference } 不是 { $repo } 的分支、标签或提交
build-failed = { $app } 无法从 { $reference }（{ $commit }）构建
build-session-files = 构建成功，但 { $app } 无法放置会话文件
build-busy = 另一个构建正在使用源代码，请在它完成后重试
build-failed-above = { $app } 无法从 { $reference }（{ $commit }）构建，原因见上方的输出
build-doesnt-start = 构建成功，但 { $path } 无法启动
build-wrong-version = 构建成功，但程序显示版本为 { $got }，而不是 { $want }
build-needs-newer-rust = 从源代码构建需要 Rust { $version } 或更高版本：请更新后重试

## System updates.

system-summary-size = { $count } 个更新，需下载 { $size }
system-summary = { $count } 个更新
system-up-to-date = 系统已是最新。
system-step-keyring = 正在先更新密钥环…
system-step-packages = 正在更新系统…
system-step-flatpak = 正在更新 Flatpak 应用…
system-reboot-ahead-kernel = 此更新包含新内核。完成后请重启。
system-reboot-ahead-core = 此更新会更改系统的核心部分。完成后请重启。
system-reboot-kernel = 重启后使用新内核。
system-reboot-core = 重启以完成更新。
system-snapshots = { $program } 在这里保存快照。如果此更新出了问题，可以回到更新前的快照。
system-pacnew = 你改过的 { $count } 个设置文件旁边有待合并的新版本：{ $files }
system-locked-by = { $program } 正在使用软件包管理器。等它完成后再试。
system-lock-stale = 软件包管理器留下了锁。如果没有在安装任何东西，请在终端中运行 { $command }，然后再试。
system-declined = 没有输入密码，所以没有更新任何内容。
system-declined-partway = 没有输入第二次密码，所以只更新了密钥环。请在终端中运行 { $command } 来完成其余的更新。
system-cant-ask = { $program } 无法在这里询问你的密码。请在终端中运行 { $command }。
system-failed = 更新已停止：{ $detail }。请在终端中运行 { $command } 来完成更新。
system-failed-plain = 更新已停止。请在终端中运行 { $command } 查看原因。
system-flatpak-failed = Flatpak 应用未更新：{ $detail }
system-restart-failed = 无法从这里重启。请在终端中运行 { $command }。
system-missing-program = 未安装 { $program }
system-no-repos = pacman 没有列出任何软件仓库
system-download-failed = 无法下载 { $repo } 的软件包列表
system-run = 无法运行 { $program }：{ $error }
system-run-failed = { $program } 没有说明原因
error-no-program = 找不到此程序
