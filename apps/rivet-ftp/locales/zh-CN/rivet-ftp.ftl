# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-ftp --help and what the commands print. Keep the commands, options, NAME, ADDRESS, KEY, FOLDER, TEXT and COMMAND as they are.

help =
    Rivet FTP：通过 SFTP、FTP 和 FTPS 在本机与服务器之间左右对照复制文件

    用法：
      rivet-ftp                          打开窗口
      rivet-ftp open NAME                打开窗口并连接
      rivet-ftp list                     显示已保存的连接
      rivet-ftp add NAME ADDRESS [选项]
                                         保存一个连接，例如
                                           rivet-ftp add "Work site" sftp://me@example.com/var/www
          --key KEY                      用于登录的 SSH 密钥：rivet-ftp keys 中的名称
                                         （id_ed25519）或一个文件
          --local FOLDER                 在这台电脑上打开的文件夹
          --note TEXT                    写给自己的备注
          --category NAME                它在侧边栏中的分组
          --replace                      替换同名的连接
          --implicit                     从一开始就用 TLS 的 FTPS（端口 990）
          --active                       FTP 主动模式：由服务器连回本机
      rivet-ftp remove NAME              删除一个连接
      rivet-ftp show NAME                一个连接保存的全部信息
      rivet-ftp url NAME                 它的地址，供其他程序使用
      rivet-ftp ssh NAME [COMMAND...]    用 ssh 登录，进入保存的服务器文件夹
                                         （或在那里运行 COMMAND）
      rivet-ftp sftp NAME                在那里打开 sftp 命令行
      rivet-ftp keys                     你的 SSH 密钥，以及哪些连接在使用它们
      rivet-ftp shell-plugin             作为 Rivet Shell 的 FTP 插件运行（由 shell 启动）
      rivet-ftp mcp                      通过标准输入输出向 AI 助手提供工具
      rivet-ftp --install-desktop-entry  将 Rivet FTP 添加到应用启动器（仅当前用户）
      rivet-ftp ssh-config               如何从 ssh、scp、rsync 和 git
                                         按名称访问已保存的连接

      ssh 和 sftp 加上 --print 会显示命令而不运行。
      NAME 可以是名称，也可以是它的 ssh 简称（"Work site" 或 work-site）。

    地址形如 sftp://用户@服务器:端口/文件夹、ftp://… 或 ftps://…；
    只写 用户@服务器 表示 SFTP。密码从不保存在连接文件
    （~/.config/rivet-ftp/connections.conf）中；SSH 登录使用你的密钥或 ssh agent。
cli-added = 已添加 { $path }
error-no-program = 找不到此程序：{ $error }
error-write = 无法写入 { $path }：{ $error }
error-window = 无法打开窗口：{ $error }
cli-cant-save = 无法保存 { $path }：{ $error }
cli-removed = 已删除“{ $name }”。
cli-which = 哪个连接？（rivet-ftp { $command } NAME）
cli-one-name = rivet-ftp { $command } 只接受一个名称；包含空格的名称请加引号
cli-sftp-no-command = sftp 不接受命令；请使用 rivet-ftp ssh NAME COMMAND
cli-cant-start = 无法启动 { $command }：{ $error }
cli-ssh-config-kept = Rivet FTP 将包含你的 { $count } 个 SFTP 连接的 ssh 配置保存在
cli-ssh-config-add = 要从 ssh、scp、rsync 和 git 按名称访问它们，请在 ~/.ssh/config 的开头附近添加这一行：
cli-ssh-config-example = 然后，例如：  { $command }
cli-unknown-command = 未知命令“{ $command }”（请参阅 rivet-ftp --help）
cli-needs-value = { $option } 需要一个值
cli-unknown-option = 未知选项 { $option }
cli-add-usage = 用法：rivet-ftp add NAME ADDRESS（例如：rivet-ftp add "Work site" sftp://me@example.com/var/www）
cli-key-sftp = --key 用于 SFTP（SSH）连接
cli-implicit-ftps = --implicit 仅用于 FTPS 连接
cli-active-ftp = --active 仅用于 FTP 和 FTPS 连接
cli-no-key-file = 没有密钥文件 { $path }（请参阅 rivet-ftp keys）
cli-saved = 已保存“{ $name }”（{ $address }）。
cli-log-in-with = 登录：  { $command }
cli-no-keys = { $folder } 中没有 SSH 密钥。请在 Rivet FTP（偏好设置 › SSH 密钥）中或用 ssh-keygen 创建一个。
cli-col-key = 密钥
cli-col-type = 类型
cli-col-passphrase = 口令
cli-col-agent = 代理
cli-col-used-by = 使用者
cli-yes = 是
cli-no = 否
cli-none-saved = 还没有已保存的连接。可用以下命令添加：
cli-col-name = 名称
cli-col-address = 地址
cli-show-address = 地址
cli-show-type = 类型
cli-show-server = 服务器
cli-show-server-port = { $server }  （端口 { $port }）
cli-show-user = 用户
cli-show-key = SSH 密钥
cli-show-remote = 远程
cli-show-local = 本地
cli-show-category = 类别
cli-show-note = 备注
cli-show-tls = 加密
cli-show-mode = 模式
cli-show-from-terminal = 从终端：{ $command }   （有 Include 行时可用 { $alias }；请参阅 rivet-ftp ssh-config）
cli-not-found-none = 没有名为“{ $name }”的连接（还没有保存任何连接）
cli-not-found = 没有名为“{ $name }”的连接；已保存：{ $saved }

## The window: the two panes, the saved connections beside them and the transfers under them. "This computer" is the person's own computer; "the server" is the one connected to.

side-connections = 连接
side-empty = 没有已保存的连接
side-empty-line = 用 + 按钮添加一个
tip-new-connection = 新建连接
cat-collapse = 折叠
cat-expand = 展开
cat-new-here = 在此新建连接…
cat-rename = 重命名类别…
cat-name = { $name }，{ $count } 个连接
cat-tip-open = 点击折叠 · 右键查看更多
cat-tip-closed = 点击展开 · 右键查看更多
conn-connect = 连接
conn-connect-tab = 在新标签页中连接
conn-edit = 编辑…
conn-copy-ssh = 复制 SSH 命令
conn-move = 移到类别
conn-category-none = 无
conn-new-category = 新建类别…
conn-remove = 移除
conn-tip-server = 服务器
conn-tip-type = 类型
conn-tip-type-port = { $kind }，端口 { $port }
conn-tip-key = SSH 密钥
conn-tip-remote = 服务器文件夹
conn-tip-local = 本地文件夹
pane-local = 这台电脑
pane-server = 服务器
state-connecting = 正在连接…
state-connected = 已连接
state-not-connected = 未连接
state-at = { $state }：{ $address }
tip-refresh = 重新加载
tip-up = 向上一级文件夹
filter-local = 筛选此文件夹
filter-server = 筛选服务器文件夹
column-name = 名称
column-size = 大小
column-modified = 修改时间
pane-not-connected-line = 选择一个已保存的连接，或在上方输入地址
pane-cant-open = 无法打开此文件夹
pane-no-match = 没有匹配项
pane-empty = 此文件夹为空
pane-local-name = 这台电脑上的文件
pane-server-name = 服务器上的文件
drop-upload = 放下以上传
drop-download = 放下以下载
pane-items = { $count } 项
pane-selected = 已选择 { $selected } 项，共 { $count } 项
send-upload = 上传
send-download = 下载
tip-connect-first = 请先连接到服务器
tip-select-first = 请先选择文件
path-name = 路径
path-type = 输入路径
crumb-home = 主文件夹
crumb-file-system = 文件系统
kind-folder = 文件夹
items = { $count } 项
date-recent = { $month }月{ $day }日 { $time }
date-old = { $year }年{ $month }月{ $day }日
date-full = { $date } { $time }

## Right-clicking files.

item-open = 打开
item-open-with = 打开方式
item-no-apps = 没有可打开此类文件的应用
item-upload-one = 上传“{ $name }”
item-upload-many = 上传 { $count } 项
item-download-one = 下载“{ $name }”
item-download-many = 下载 { $count } 项
item-properties = 属性
item-new-folder = 新建文件夹…
item-reload = 重新加载
item-select-all = 全选

## The transfers under the panes.

status-transfers = 传输
status-editing = 正在编辑
status-editing-files = { $count } 个文件，保存回服务器
queue-title = 传输
queue-to-go = 还剩 { $count } 个
queue-done = { $count } 个已完成
queue-failed = { $count } 个失败
queue-clear = 清除已完成
queue-retry-failed = 重试失败项
queue-empty = 还没有传输
queue-empty-line = 在窗格之间拖动文件，或使用“上传”和“下载”
job-done = 完成
job-took = { $what }，用时 { $time }
job-speed = { $speed }/秒
job-of = { $got } / { $total }
job-left = 剩余 { $time }
job-uploading = 正在上传 · { $time }
job-downloading = 正在下载 · { $time }
job-waiting = 等待中
job-to = 到 { $folder }
job-from-to =
    从 { $from }
    到 { $to }
job-upload-name = 上传 { $name }，{ $status }
job-download-name = 下载 { $name }，{ $status }
job-retry = 重试
job-retry-elsewhere = 连接到 { $server } 后即可重试
job-remove = 从列表中移除
job-disconnected = 已断开连接
time-under-second = 不到一秒
time-s = { $s } 秒
time-min-s = { $min } 分 { $s } 秒
time-h-min = { $h } 小时 { $min } 分

## The toolbar and the tabs.

toolbar-name = 工具栏
toolbar-customize = 自定义工具栏…
toolbar-reset = 重置工具栏
quick-tip = 不保存直接连接
quick-tip-keys = 不保存直接连接（按 { $keys } 输入地址）
quick-hint = user@server  或  sftp://user@server:port/folder
quick-name = 要连接的地址
tip-disconnect = 断开连接
tip-connections = 已保存的连接
tip-transfers = 传输
tip-hidden = 显示隐藏文件
tip-up-active = 在当前窗格中向上一级
tip-reload-active = 重新加载当前窗格
tip-home = 你的主文件夹
tip-server-home = 服务器上的主文件夹
tip-new-folder = 在当前窗格中新建文件夹
tip-upload = 上传所选项
tip-download = 下载所选项
tip-edit = 在编辑器中打开服务器文件
tip-new-tab = 新建标签页
tab-connecting = 正在连接到 { $address }
tab-asking = 正在等待你的回应：请打开该标签页
tab-waiting = { $count } 个传输仍在进行

## The menu bar.

menu-file = 文件
menu-edit = 编辑
menu-view = 视图
menu-go = 转到
menu-transfer = 传输
menu-help = 帮助
menu-button = 菜单
menu-connect-to = 连接到
menu-close-tab = 关闭标签页
menu-close-tab-disconnect = 关闭标签页（断开连接）
menu-sort = 排序项目
menu-sort-name = 按名称
menu-sort-size = 按大小
menu-sort-modified = 按修改日期

## The connection editor.

form-new-title = 新建连接
form-edit-title = 编辑连接
form-line = 保存后可在此窗口和终端里的 rivet-ftp 中使用
form-name = 名称
form-name-hint = 工作网站
form-category = 类别
form-categories = 已使用的类别
form-server = 服务器
form-type = 类型
form-sftp-tip = 通过 SSH 传输文件：使用你的密钥和 ssh agent
form-ftps-tip = 基于 TLS 的 FTP（加密）
form-ftp-tip = 普通 FTP（不加密）
form-tls = 加密
form-tls-explicit = 显式
form-tls-explicit-tip = 连接后启动 TLS（AUTH TLS），通常使用端口 21
form-tls-implicit = 隐式
form-tls-implicit-tip = 从一开始就使用 TLS，通常使用端口 990
form-mode = 模式
form-mode-passive = 被动
form-mode-passive-tip = 由本机打开每个数据连接，大多数路由器都能通过
form-mode-active = 主动
form-mode-active-tip = 由服务器连回本机传输数据
form-address = 地址
form-port-hint = 端口 { $port }
form-user = 用户
form-user-hint = 你在那里的用户名
form-key = SSH 密钥
form-key-auto = 自动：ssh agent 和常用密钥
form-key-other = 其他文件
form-key-other-pick = 其他文件…
form-key-passphrase = 口令
form-key-new = 新建密钥…
form-password = 密码
form-password-saved = 已保存在你的密钥环中
form-forget = 忘记
form-forget-tip = 删除已保存的密码和口令
form-password-hint = 连接时询问
form-folders = 文件夹
form-remote = 服务器上
form-remote-hint = 你在那里的主文件夹
form-local = 这台电脑上
form-local-hint = 你的主文件夹
form-sftp-line = 像 ssh 一样，使用你的 SSH 密钥或 ssh agent 登录。
form-save-connect = 保存并连接
form-save = 保存
form-no-name = 请给连接起个名称。
form-no-address = 请输入服务器地址。
form-bad-port = “{ $port }”不是端口号。
form-exists = 已有名为“{ $name }”的连接。
field-name = 名称
field-category = 类别
field-address = 地址
field-port = 端口
field-user = 用户
field-key = SSH 密钥文件
field-remote = 服务器上的文件夹
field-local = 这台电脑上的文件夹
field-file-name = 文件名
field-comment = 注释
field-password = 密码
field-text = 文本

## Making an SSH key.

key-title = 新建 SSH 密钥
key-line = 保存在 ~/.ssh，由 ssh-keygen 创建
key-file-name = 文件名
key-ed25519-tip = 小巧、快速、安全：通常的选择
key-rsa-tip = 用于不支持 Ed25519 的旧服务器
key-comment = 注释
key-passphrase = 口令
key-passphrase-hint = 可选，推荐
key-repeat = 再输入一次
key-passphrase-line = 设置口令后，即使有人复制了密钥也无法使用。
key-create = 创建密钥
key-different = 两次输入的口令不一致。

## Asking for a password, Properties and the other questions.

ask-password = { $target } 的密码
ask-passphrase = 密钥 { $key } 的口令
ask-passphrase-hint = 密钥口令
ask-line = 用于连接 { $name }
ask-wrong = 没有成功，请重试。
ask-remember = 记在密钥环中
ask-no-keyring = 安装 secret-tool（libsecret）即可将密码保存在密钥环中。
info-kind-local = { $kind }，在这台电脑上
info-kind-server = { $kind }，在服务器上
info-size-bytes = { $size }（{ $bytes } 字节）
info-where = 位置
info-owner = 所有者
info-owner-group = { $owner }（组 { $group }）
info-permissions = 权限
perm-read = 读取
perm-write = 写入
perm-open = 打开
perm-run = 运行
perm-owner = 所有者
perm-group = 组
perm-everyone = 所有人
perm-recursive = 也应用于其中的所有内容
perm-recursive-line = 其中可读取的文件夹也会获得“打开”权限，以保持可用。
apply = 应用
close = 关闭
cancel = 取消
create = 创建
rename = 重命名
delete = 删除
clash-one-server = “{ $name }”已在服务器上
clash-one-local = “{ $name }”已在这台电脑上
clash-many-server = { $count } 项已在服务器上
clash-many-local = { $count } 项已在这台电脑上
clash-line = 比较一下，然后选择怎么做。
clash-from-local = 来自这台电脑
clash-from-server = 来自服务器
clash-on-server = 服务器上
clash-on-local = 这台电脑上
clash-newer = 较新
clash-same = 大小和时间相同：可能是同一个文件。
clash-same-time = 时间相同，大小不同。
clash-replace = 替换
clash-replace-all = 全部替换
clash-replace-older = 替换较旧的
clash-replace-older-tip = 只替换比你要发送的文件更旧的
clash-skip = 跳过这些
clash-keep = 保留对方的
ask-new-folder = 新建文件夹
ask-folder-name = 文件夹名称
ask-rename = 重命名
ask-new-name = 新名称
ask-delete-one = 要从服务器删除“{ $name }”吗？
ask-delete-many = 要从服务器删除 { $count } 项吗？
ask-delete-line = 此操作无法撤销，文件夹会连同其中所有内容一起删除。
ask-new-category = 新建类别
ask-category-for = 用于 { $name }
ask-category-hint = 客户、家庭实验室、…
ask-rename-category = 重命名类别
ask-rename-category-line = 留空则其中的连接会移出该类别。
ask-category-name = 类别名称
ask-conflict = “{ $name }”已在服务器上被更改
ask-conflict-yes = 替换服务器上的副本
ask-conflict-line = 自你打开后有人更改了它。
ask-conflict-no = 暂不

## Editing server files in a desktop app.

edit-editing = 正在编辑
edit-tip =
    { $server } 上的 { $path }
    副本：{ $copy }
edit-in-app = 在 { $app } 中 · { $server }
edit-stop = 停止
edit-stop-tip = 停止向服务器发送保存内容并删除副本
edit-opening = 正在打开
edit-saving = 正在保存到服务器
edit-open-tip = 在编辑器中再次显示
edit-saved-at = 已于 { $time } 保存到服务器
edit-saves-go = 保存的内容会发送到服务器
edit-paused-dirty = 有更改在等待：重新连接以保存
edit-paused = 重新连接以保存更改
edit-try-again = 重试
edit-not-saved = 未保存
edit-cant-download = 无法下载：{ $error }
edit-cant-open = 无法打开 { $app }：{ $error }
edit-cant-save = 无法保存到服务器：{ $error }
edit-cant-check = 无法检查服务器上的副本：{ $error }
edit-disconnected = 打开前连接已断开
preview-open-with = 用 { $app } 打开
preview-edit-in = 在 { $app } 中编辑

## The status bar.

said-copied-command = 已复制：{ $command }
said-copied = 已复制 { $text }
said-copied-key = 已复制 { $name } 的公钥
said-removed = 已移除“{ $name }”。
said-saved = 已保存“{ $name }”。
said-saved-no-password = 已保存“{ $name }”，但未保存其密码：{ $error }
said-made-key = 已创建密钥 { $name }。
said-cant-save = 无法保存：{ $error }
said-no-folder = 没有文件夹 { $path }
said-cant-open-it = 无法打开：{ $error }
said-no-connection = 没有名为“{ $name }”的已保存连接。
said-connecting = 正在连接到 { $target }…
said-connected = 已连接到 { $target }。
said-connected-no-keyring = 已连接，但无法保存到密钥环：{ $error }
said-disconnected = 已断开与 { $name } 的连接。
said-cant-delete = 无法删除“{ $name }”：{ $error }
said-that-failed = 操作失败：{ $error }
said-cant-read = 无法读取此文件夹。按 F5 重试。
said-connect-first = 请先连接到服务器。
said-skipped = 已跳过 { $count } 个已存在的项目。
said-bad-folder-name = 文件夹名称不能为空，也不能包含 /。
said-cant-make-folder = 无法创建文件夹：{ $error }
said-made-folder = 已创建文件夹“{ $name }”。
said-exists = “{ $name }”已存在。
said-cant-rename = 无法重命名：{ $error }
said-renamed = 已重命名为“{ $name }”。
said-deleted-one = 已删除“{ $name }”。
said-deleted-many = 已删除 { $count } 项。
said-deleting = 正在删除“{ $name }”…
said-permissions = 已更改“{ $name }”的权限。
said-cant-permissions = 无法更改权限：{ $error }
said-no-editor = 没有应用能打开“{ $name }”。请用“打开方式”选择一个，或在偏好设置中设置编辑器。
said-cant-make-copy = 无法为副本创建文件夹：{ $error }
said-opening = 正在打开 { $name }…
said-editing = 正在用 { $app } 编辑 { $name }。保存的内容会回到服务器。
said-saved-edit = 已将 { $name } 保存到服务器。
said-no-preview = “{ $name }”没有预览。
said-cant-make-preview = 无法为预览创建文件夹：{ $error }
said-cant-open-window = 无法打开窗口：{ $error }
said-cant-open-terminal = 无法打开终端：{ $error }
said-cert-not-trusted = 未连接：{ $server } 的证书不受信任。

## Preferences.

page-toolbar = 菜单和工具栏
page-transfers = 传输
page-connections = 连接
page-keys = SSH 密钥
prefs-appearance-about = 样式、颜色、文字大小，以及窗口显示的内容
prefs-toolbar-about = 是否显示菜单栏，以及工具栏上的按钮
prefs-transfers-about = 发送、编辑或删除文件时会发生什么
prefs-connections-about = 你保存的服务器，以及如何从终端访问它们
prefs-keys-about = 用于登录服务器的密钥
prefs-keyboard-about = 点击一行以更改其按键
about-line = 在你的服务器之间并排传输文件。
prefs-window = 窗口
prefs-show-sidebar = 在窗格旁显示已保存的连接
prefs-show-queue = 在窗格下方显示传输
prefs-show-hidden = 隐藏文件
prefs-menubar = 菜单栏
prefs-show-menubar = 显示菜单栏
prefs-menubar-hint = 隐藏后，其菜单会收进工具栏的菜单按钮（Ctrl+M）。
prefs-toolbar = 工具栏
prefs-toolbar-hint = “快速连接”之前的按钮位于其左侧，其余位于右侧。
prefs-sending = 发送文件
prefs-on-exists = 如果已存在
prefs-ask = 询问
prefs-skip = 跳过
prefs-double-click = 双击文件
prefs-double-click-sends = 发送到另一侧
prefs-double-click-selects = 仅选中
prefs-speed = 速度限制
prefs-speed-name = 速度限制（Kbit/s）
prefs-speed-off = 关闭
prefs-speed-hint = 0 表示不限速；限速对新连接生效。
prefs-clear-finished = 从列表中移除已完成的传输
prefs-editing = 编辑服务器文件
prefs-editor = 打开方式
prefs-editor-default = 各类型的默认应用
prefs-editor-hint = 按 F4 打开服务器文件，每次保存都会回到服务器。
prefs-deleting = 删除
prefs-confirm-delete = 删除服务器上的文件前询问
prefs-delete-hint = 在服务器上删除的文件无法恢复。
prefs-local = 这台电脑
prefs-start-in = 启动时打开
prefs-start-last = 上次离开的位置
prefs-start-hint = 设置了本地文件夹的已保存连接总是在那里打开。
prefs-saved = 已保存的连接
prefs-saved-none = 还没有。
prefs-saved-key = 密钥 { $key }
prefs-saved-usual-keys = 常用密钥
prefs-terminal = 从终端
prefs-terminal-ssh = 用 ssh 登录
prefs-terminal-include = 使用普通的 ssh、scp、rsync 和 git
prefs-terminal-hint = 请将 Include 行放在 ~/.ssh/config 的开头附近。
prefs-kept = 保存位置
prefs-kept-hint = 只有你能读取的纯文本，不含密码。
prefs-copy = 复制
prefs-copy-tip = 复制到剪贴板
prefs-keys = 你的密钥
prefs-keys-looking = 正在查找 ~/.ssh…
prefs-keys-none = 你还没有 SSH 密钥。
prefs-keys-none-hint = 有了密钥，无需密码即可登录服务器。
prefs-key-passphrase = 有口令
prefs-key-no-passphrase = 无口令
prefs-key-agent = 在 ssh agent 中
prefs-key-unused = 未被已保存的连接使用
prefs-key-used = 使用者：{ $names }
prefs-key-copy = 复制公钥
prefs-key-copy-tip = 可以放心分享：将它粘贴到服务器的密钥列表中
prefs-key-add = 添加到服务器
prefs-key-add-line = 会打开终端：用你的密码登录一次
prefs-key-add-off = 请先保存一个 SFTP 连接
prefs-keys-again = 重新查找
prefs-keys-again-tip = 重新读取 ~/.ssh
prefs-keys-how = 密钥的使用方式
prefs-keys-how-1 = 在每个连接的设置中选择密钥；未选择时，ssh 会尝试常用密钥。
prefs-keys-how-2 = Rivet FTP 从不将私钥发送到任何地方。

## The actions keys can do: in the menus, Quick Actions and on the Keyboard page. Menu items are Title Case in English; use your language's convention.

action-new_folder = 新建文件夹…
action-preview = 预览
action-open_in_editor = 在编辑器中打开
action-new_connection = 新建连接…
action-quick_connect = 快速连接
action-edit_connection = 编辑连接…
action-disconnect = 断开连接
action-copy_location = 复制位置
action-rename = 重命名…
action-delete = 从服务器删除…
action-hidden_files = 显示隐藏文件
action-sidebar = 已保存的连接
action-transfers = 传输
action-sort_name = 按名称排序
action-sort_size = 按大小排序
action-sort_modified = 按修改日期排序
action-sort_reversed = 倒序
action-home = 主文件夹
action-server_home = 服务器主目录
action-location = 位置…
action-other_pane = 另一个窗格
action-upload = 上传
action-download = 下载
action-clear_finished = 清除已完成
action-about = 关于 Rivet FTP

## Cards on the Keyboard page, named after the menus.

group-transfer = 传输
group-help = 帮助

## Keyboard page: keys that can't be changed.

key-move-through-the-list = 在列表中移动
keys-up-down = 上 / 下
key-extend-the-selection = 扩展选择
keys-shift-up-down = Shift+上 / 下
key-open-a-folder-or-send-a-file-across = 打开文件夹，或将文件发送到另一侧

## The toolbar's buttons, as Preferences lists them on the Menu and Toolbar page.

toolbar-menu = 菜单（菜单栏隐藏时）
toolbar-connections = 已保存的连接
toolbar-new-connection = 新建连接
toolbar-quick-connect = 快速连接
toolbar-disconnect = 断开连接
toolbar-up = 向上
toolbar-refresh = 重新加载
toolbar-home = 主文件夹
toolbar-server-home = 服务器主目录
toolbar-new-folder = 新建文件夹
toolbar-upload = 上传
toolbar-download = 下载
toolbar-edit = 在编辑器中打开
toolbar-properties = 属性
toolbar-show-hidden = 显示隐藏文件
toolbar-transfers = 传输
toolbar-preferences = 偏好设置
toolbar-separator = 分隔线
error-settings = 无法保存设置：{ $error }

## Why a connection to the server failed or ended.

sftp-refused-login = 服务器拒绝了登录。请检查用户名、密码或密钥，并确认密钥已添加到服务器（偏好设置 › SSH 密钥 › 添加到服务器）。
sftp-host-changed = 服务器的身份自上次连接以来已改变，因此 Rivet FTP 已停止。如果这在意料之中，请从 ~/.ssh/known_hosts 中删除旧条目。
sftp-no-server = 找不到该服务器。请检查地址。
sftp-refused = 服务器拒绝了连接。请检查地址和端口。
sftp-timed-out = 服务器未及时响应。
sftp-closed = 连接已关闭。
sftp-cant-start = 无法启动 sftp（{ $error }）；是否已安装 OpenSSH？
sftp-no-details = 无法读取文件的详细信息
sftp-name-newline = SFTP 无法处理含有换行的名称。请重命名后再试。

## Rivet Shell's FTP plugin: the panel item's menu and tooltip.

shell-none-yet = 还没有连接：请在 Rivet FTP 中添加
shell-open = 打开 Rivet FTP
shell-no-connections = 没有连接
shell-connections = { $count } 个连接

ftp-refused-login = 服务器拒绝了登录：{ $error }
ftp-wants-password = 服务器需要密码。
ftp-no-tls = 服务器不肯加密连接：{ $error }
ftp-tls-untrusted = 无法信任服务器的证书：{ $error }
ftp-tls-failed = 无法建立安全连接：{ $error }
ftp-no-authorities = 本机没有证书颁发机构。请安装 ca-certificates。
ftp-not-ftp = 服务器的回应不像 FTP 服务器。
ftp-data = 无法传输数据：{ $error }
ftp-short = 传输提前中断：{ $total } 字节中只到达了 { $got } 字节。
ftp-bad-name = FTP 无法发送带换行符的名称。
ftp-too-deep = 这些文件夹层级太深，无法继续。

cert-ask = 信任 { $server } 的证书吗？
cert-ask-line = 没有证书颁发机构为它担保，请向服务器的管理者核对指纹。
cert-fingerprint = 指纹 (SHA-256)
cert-trust = 信任并连接
cert-dont-connect = 不连接
cert-changed = { $server } 的证书已更改
cert-changed-line = 可能有人在窃听。只有在服务器管理者更换了证书时才信任新证书。
cert-before = 之前信任的
cert-now = 现在
cert-trust-new = 信任新证书

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = AI 助手可以使用什么，以及何时询问
tool-list_connections = 列出已保存的连接
tool-list_connections-about = Rivet FTP 中保存的服务器：名称、地址、类型和文件夹。
tool-list_folder = 列出服务器上的文件夹
tool-list_folder-about = 已保存服务器上某个文件夹中的文件和文件夹，附带大小和日期。
tool-download = 从服务器下载
tool-download-about = 将文件或文件夹从已保存的服务器复制到此电脑。
tool-upload = 上传到服务器
tool-upload-about = 将文件或文件夹从此电脑复制到已保存的服务器，其他人可能会看到。
tool-open_connection = 在 Rivet FTP 中打开连接
tool-open_connection-about = 打开 Rivet FTP 窗口并连接到已保存的连接，供用户使用。
