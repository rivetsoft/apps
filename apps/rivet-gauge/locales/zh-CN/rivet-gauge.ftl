# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

help-title = Rivet Gauge：看看电脑在忙什么，结束占用资源的程序
help-usage = 用法：
help-open = 打开窗口
help-screenshot = 用示例数据绘制窗口并保存
help-desktop-entry = 为此用户把 Rivet Gauge 添加到应用启动器
help-mcp = 通过标准输入输出向 AI 助手提供工具
help-version = 显示版本
help-pages =
    窗口有四个页面：进程（排序、搜索、结束、暂停或调整优先级，以列表或树显示）、
    资源（最近一分钟的处理器、内存、磁盘、网络和显卡）、文件系统（各自的空间）和开机启动应用。
cli-added = 已添加 { $path }
error-unknown-option = 未知选项 { $option }
heading-this-computer = 这台电脑
section-processes = 进程
section-resources = 资源
section-file-systems = 文件系统
section-startup = 开机启动应用
menu-file = 文件
menu-edit = 编辑
menu-view = 查看
menu-process = 进程
menu-help = 帮助
menu-priority = 优先级
priority-very-high = 非常高
priority-high = 高
priority-normal = 普通
priority-low = 低
priority-very-low = 非常低
tip-show-sidebar = 显示侧边栏
tip-hide-sidebar = 隐藏侧边栏
tip-menu = 菜单
tip-end = 请所选进程结束
tip-tree = 在启动它的进程下显示每个进程
tip-properties = 所选进程的详情和打开的文件
button-end-process = 结束进程
find-a-process = 查找进程
mine = 我的
every-users = 所有用户
col-name = 名称
col-cpu = CPU
col-memory = 内存
col-disk = 磁盘
col-pid = PID
col-user = 用户
name-paused = { $name } · 已暂停
row-described = CPU { $cpu }，{ $memory }
no-processes = 没有可显示的进程
no-match = 没有进程匹配“{ $query }”
ask-end = 结束“{ $name }”？
ask-end-yes = 结束进程
ask-end-line = 未保存的内容可能会丢失。
ask-force-quit = 强制退出“{ $name }”？
ask-force-quit-yes = 强制退出
ask-force-quit-line = 它会立即结束，不保存任何内容。
ask-end-tree = 结束“{ $name }”及其子进程？
ask-end-tree-yes = 全部结束
ask-end-tree-line = 它启动的每个进程也会结束，未保存的内容可能会丢失。
done-asked-to-end = 已请 { $name } 结束
done-force-quit = 已强制退出 { $name }
done-ended-tree = { $count ->
    [one] 已请 { $name } 结束
   *[other] 已请 { $name } 及其下的 { $count } 个进程结束
}
done-paused = 已暂停 { $name }
done-continued = { $name } 已继续
done-priority = 已更改 { $name } 的优先级
problem-couldnt-reach = 无法联系 { $name }
problem-couldnt-raise = 无法提高 { $name } 的优先级
why-another-user = 它属于另一个用户。
why-gone = 它已经结束。
why-raise = 提高优先级需要管理员。
problem-startup = 无法更改 { $name }
props-title = { $name }
props-process = 进程
props-command = 命令
props-app = 应用
props-flatpak = { $id }（Flatpak）
props-ids = 进程 ID
props-ids-value = { $pid }，由 { $ppid } 启动
props-state = 状态
props-cpu = 处理器
props-disk-value = 读取 { $read }，写入 { $written }
props-threads = 线程
props-nice = nice 值
props-running-for = 已运行
duration-hours = { $hours } 小时 { $minutes } 分钟
duration-minutes = { $minutes } 分钟
props-open = { $count ->
    [one] 1 个打开的文件
   *[other] { $count } 个打开的文件
}
props-open-none = 无法读取它打开的内容。
props-pipe = 管道
state-running = 运行中
state-sleeping = 睡眠中
state-waiting = 等待磁盘
state-paused = 已暂停
state-zombie = 已结束，尚未清理
state-idle = 空闲
card-processor = 处理器
card-memory = 内存
card-disk = 磁盘活动
card-network = 网络
card-graphics = 显卡
card-temperatures = 温度
card-battery = 电池
cores = { $count ->
    [one] 1 个核心
   *[other] { $count } 个核心
}
cores-model = { $count ->
    [one] 1 个核心 · { $model }
   *[other] { $count } 个核心 · { $model }
}
core-tip = 核心 { $core }：{ $share }
core-tip-mhz = 核心 { $core }：{ $share }，{ $mhz } GHz
load = 负载：{ $one }，{ $five }，{ $fifteen }
size-of = { $used } / { $total }
swap-of = 交换：{ $used } / { $total }
no-swap = 无交换空间
cant-read = 此处无法读取
not-known = 未知
vram-of = { $name } · 显存 { $used } / { $total }
read = 读取
written = 写入
received = 接收
sent = 发送
graph-processor = 最近一分钟的处理器
graph-memory = 最近一分钟的内存和交换
graph-disk = 最近一分钟的磁盘活动
graph-network = 最近一分钟的网络
graph-graphics = 最近一分钟的显卡
battery-charging = 正在充电
battery-charging-watts = 正以 { $watts } W 充电
battery-using-watts = 正在使用 { $watts } W
celsius = { $n } °C
rpm = { $n } 转/分
up-hours = 已开机 { $hours } 小时 { $minutes } 分钟
up-minutes = 已开机 { $minutes } 分钟
percent = { $n }%
per-second = { $size }/秒
no-file-systems = 没有可显示的文件系统
free-of = { $total } 中可用 { $free }
used-share = 已用 { $share }
card-startup = 登录时
no-startup = 没有开机启动应用
no-startup-line = 设置为登录时启动的应用会显示在这里。
page-general = 常规
page-appearance = 外观
page-tools = AI 工具
page-keyboard = 键盘
page-about = 关于
page-general-about = Rivet Gauge 的行为
page-appearance-about = 颜色、风格和文字大小
page-tools-about = AI 助手可以使用什么，以及何时询问
page-keyboard-about = 按键及其作用
prefs-readings = 读数
prefs-every = 重新读取间隔
prefs-seconds = { $count ->
    [one] 1 秒
   *[other] { $count } 秒
}
prefs-everyone = 显示所有用户的进程
prefs-tree = 以树显示进程
prefs-ask-first = 结束进程前先询问
prefs-window = 窗口
prefs-sidebar = 显示侧边栏
about-line = 显示电脑在忙什么，并结束占用资源的程序。
action-find = 查找进程
action-processes = 进程
action-resources = 资源
action-file_systems = 文件系统
action-startup = 开机启动应用
action-tree = 以树显示
action-everyone = 所有用户的进程
action-refresh = 刷新
action-sidebar = 显示侧边栏
action-end_process = 结束进程
action-force_quit = 强制退出
action-end_tree = 结束进程树
action-pause = 暂停
action-continue = 继续
action-properties = 属性
action-about = 关于 Rivet Gauge
group-process = 进程
group-help = 帮助
key-close-preferences-or-a-dialog = 关闭偏好设置或对话框
key-choose-the-process-above-or-below = 选择上方或下方的进程
keys-up-down = 上，下
