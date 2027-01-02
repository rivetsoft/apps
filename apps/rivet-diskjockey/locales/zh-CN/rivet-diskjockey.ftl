# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Command line

help-title = Rivet Disk Jockey：管理磁盘，并将映像写入 U 盘
help-usage = 用法：
help-open = 打开窗口
help-image = 打开并准备写入指定映像
help-device = 显示某个磁盘
help-screenshot = 用示例数据绘制窗口并保存
help-desktop-entry = 为当前用户将 Rivet Disk Jockey 添加到应用启动器
help-mcp = 通过标准输入输出向 AI 助手提供工具
help-version = 显示版本
cli-added = 已添加 { $path }
error-unknown-option = 未知选项 { $option }

## Menus, tooltips and keys

menu-file = 文件
menu-edit = 编辑
menu-view = 查看
menu-help = 帮助
action-open = 选择映像…
action-sidebar = 显示侧边栏
action-about = 关于 Rivet Disk Jockey
tip-menu = 菜单
tip-hide-sidebar = 隐藏侧边栏
tip-show-sidebar = 显示侧边栏
tip-reload = 重新读取磁盘
close-preferences-or-a-dialog = 关闭偏好设置或对话框

## Sidebar

sidebar-drives = 磁盘
sidebar-images = 映像
empty-drives = 未找到磁盘
empty-drives-hint = 插入后会显示在这里。

## A drive's page

card-drive = 磁盘
drive-model = 型号
drive-size = 容量
drive-connection = 连接方式
drive-device = 设备
drive-table = 分区表
drive-health = 健康状况
bus-card = 存储卡
bus-file = 映像文件
bus-internal = 内置
health-good = 良好
health-failing = 即将故障
health-celsius = { $n } °C
health-hours = 已通电 { $count } 小时
health-bad-sectors = { $count } 个坏扇区
needs-udisks = 更改磁盘需要 UDisks，但它未在运行。
button-eject = 弹出
button-power-off = 断电
button-write-here = 将映像写到这里
button-format-drive = 格式化磁盘…

## Partitions

volume-whole = 整个磁盘
volume-numbered = 分区 { $n }
volume-used = 已用 { $used }，共 { $size }
volume-mounted = 挂载于 { $path }
volume-unmounted = 未挂载
volume-swap = 正用作交换空间
fs-none = 无文件系统
fs-swap = 交换空间
fs-encrypted = 已加密
button-mount = 挂载
button-unmount = 卸载
button-rename = 重命名…
button-check = 检查
button-format = 格式化…

## Writing an image

write-title = 写入映像
card-image = 映像
card-target = 磁盘
button-choose-image = 选择映像…
picker-title = 选择映像
picker-images = 磁盘映像
write-sha256 = SHA-256（可选）
write-sha256-hint = 粘贴下载页面上的校验和
write-sha256-wrong = SHA-256 校验和为 64 个字母和数字。
write-no-drive = 请插入 U 盘或存储卡。
write-verify = 写入后检查磁盘
button-write = 写入…
phase-checking = 正在检查 { $image }
phase-writing = 正在将 { $image } 写入 { $drive }
phase-verifying = 正在回读 { $drive }
write-progress = { $percent }% · { $done } · { $speed }/s
button-stop = 停止
ended-done = { $drive } 已就绪
ended-done-verified = { $image } 已写入，并已回读确认无误。
ended-done-written = { $image } 已写入。
ended-failed = { $image } 未写入
button-write-another = 再写一个

## Questions

confirm-write-title = 要抹掉 { $drive }（{ $size }）吗？
confirm-write-line = 其中的所有内容将被 { $image } 替换。
button-write-confirm = 写入映像
confirm-format-volume = 要格式化 { $drive }（{ $size }）上的 { $volume } 吗？
confirm-format-drive = 要格式化 { $drive }（{ $size }）吗？
confirm-format-line = 其中的所有内容将被抹掉。
button-format-confirm = 格式化
field-name = 名称
rename-title = 重命名分区
button-rename-confirm = 重命名
confirm-stop-title = 要停止写入吗？
confirm-stop-line = 磁盘会停留在写到一半的状态。
button-stop-confirm = 停止写入
button-keep-writing = 继续写入

## Status messages

doing-eject = 正在弹出 { $name }…
done-eject = 可以安全移除 { $name }
doing-power-off = 正在关闭 { $name } 的电源…
doing-mount = 正在挂载 { $name }…
done-mount = 已挂载于 { $path }
doing-unmount = 正在卸载 { $name }…
done-unmount = 已卸载 { $name }
doing-check = 正在检查 { $name }…
done-check = { $name } 没有错误
doing-format = 正在格式化 { $name }…
done-format = 已格式化 { $name }
doing-rename = 正在重命名…
done-rename = 已重命名

## What went wrong

fail-check = { $name } 有错误
fail-gone = 磁盘已更换或被拔出。
fail-dismissed = 密码窗口已关闭。
fail-not-allowed = 你无权更改此磁盘。
fail-busy = 磁盘正在使用中。请关闭其上打开的内容后重试。
fail-checksum = 映像与 SHA-256 校验和不符，因此未写入任何内容。
fail-differs = 回读内容不一致。磁盘可能已磨损或是假货。
fail-too-big = 映像比磁盘大。
fail-cancelled = 未完成即已停止。
fail-corrupt = 压缩映像已损坏。
fail-packed = 请先解压此文件，再选择里面的映像。
fail-image-on-target = 映像就在你要写入的磁盘上。
fail-io = 磁盘停止响应。它可能已被拔出，也可能即将故障。
fail-changed = 写入期间映像发生了变化。请确认它已下载完成，然后重新写入。
fail-stopped = 已停止，原因不明。

## Why a drive is never erased

refusal-system = 此磁盘正在运行你的系统，因此只能查看。
refusal-internal = 这里从不抹掉内置磁盘。
refusal-optical = 这里无法写入光驱。
refusal-read-only = 此磁盘为只读。
refusal-empty = 驱动器中没有任何介质。
refusal-in-use = 磁盘的一部分已解锁或正被其他卷使用。

## Preferences and About

prefs-general-about = Rivet Disk Jockey 的行为方式
prefs-appearance-about = 样式、颜色和文字大小
prefs-tools-about = AI 助手可以使用什么，以及何时询问
prefs-keyboard-about = 按键及其作用
prefs-writing = 写入映像
prefs-window = 窗口
prefs-sidebar = 显示侧边栏
about-line = 管理磁盘，并将映像写入 U 盘。
tool-list_drives = 列出磁盘
tool-list_drives-about = 计算机的磁盘和分区，包括容量、文件系统、挂载点和健康状况。
