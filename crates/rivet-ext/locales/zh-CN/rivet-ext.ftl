# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The Plugins page in Preferences

installed = 已安装
no-plugins = { $app } 还没有插件
needs = 需要 { $what }
tag-changes = 修改
tag-reads = 读取
tag-network = 网络
tag-no-sandbox = 无沙盒
no-sandbox-hint = 此处没有沙盒：请安装 bubblewrap，或在无沙盒的情况下运行
run-unsandboxed = 无沙盒运行
plugins-go-in = 插件放在 { $path }
newer-app = 此应用的更新版本

## Problems running a plugin

plugin-off = 该插件已关闭
keeps-stopping = { $name } 反复停止，已暂停一分钟
plugin-api-newer = { $name } 需要更新版本的此应用
plugin-api-mismatch = { $name } 无法在此版本的应用中使用
plugin-stopped = 插件已停止
plugin-too-long = 插件用时超过 { $seconds } 秒
plugin-no-program = 插件没有程序
plugin-failed = 插件无法完成该操作
not-installed = 未安装 { $program }
cant-start = 无法启动 { $program }：{ $error }
no-pipe = 无法与插件通信

## Problems running a formatter

formatter-cant-start = 无法启动格式化工具
formatter-no-program = 格式化工具没有程序
formatter-too-long = { $program } 用时超过 { $seconds } 秒
cant-format = { $program } 无法格式化此文件
formatter-said = { $program }：{ $why }
not-text = { $program } 输出的内容不是文本

## Installing plugins from the plugin list

revoked-hint = 已被插件列表关闭：{ $reason }
list-unreadable = 暂时无法读取插件列表
revoked-unreadable = 暂时无法读取已撤回插件列表
cant-read = 无法读取 { $path }：{ $error }
no-list = 无法获取插件列表。请检查网络连接后重试。
no-release = { $name } 没有适用于此版本 { $app } 的发布版本。
no-release-apps = { $name } 还没有适用于 Rivetsoft 应用的发布版本。
not-matching = 下载内容与插件列表不符，因此未安装任何内容。请稍后重试。
not-a-source = { $source } 不是文件、文件夹或地址
download-failed = 下载失败。请检查网络连接后重试。
install-curl = 请安装 curl 以下载插件。
cant-run = 无法运行 { $program }：{ $error }
not-a-plugin = 该文件不是插件：它应是包含 plugin.conf 的 .tar.gz 文件。
bad-id = “{ $id }”不能作为插件的文件夹名：请使用小写字母、数字和短横线。
no-conf = 该文件夹中没有 plugin.conf。
needs-newer = { $name } 需要更新版本的 { $app }。
adds-nothing = 它的 plugin.conf 没有为应用添加任何内容，因此无法安装。
link-outside = 该插件包含指向其自身文件夹之外的链接，因此未安装。
not-a-file = 该插件包含既不是文件也不是文件夹的内容，因此未安装。
cant-make = 无法创建 { $path }：{ $error }
cant-replace = 无法替换 { $path }：{ $error }
cant-place = 无法将插件放入 { $path }：{ $error }
cant-copy = 无法复制 { $path }：{ $error }
cant-remove = 无法删除 { $path }：{ $error }
not-here = 未安装名为 { $id } 的插件

## Get Plugins, the second tab of the Plugins page: the plugins in the list for this app

get-plugins = 获取插件
get-for = { $app } 的插件
getting-list = 正在获取插件列表…
none-listed = 列表中还没有 { $app } 的插件
try-again = 重试
install = 安装
installing = 正在安装…
update-to = 更新到 { $version }
is-installed = 已安装
tag-official = 官方
get-by = 版本 { $version }，作者：{ $author }
get-also-for = 也适用于 { $apps }
get-source = 源代码
couldnt-install = 无法安装 { $name }：{ $why }
get-foot = 安装的插件保持关闭，直到你在“已安装”中将其打开。
