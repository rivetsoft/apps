# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## rivetfetch --help and what it prints. Keep the options, NAME, FILE, LIST, WHEN, $1 to $9 and the settings lines as they are.

help =
    rivetfetch：在终端中一览这台电脑，旁边是吉祥物 Rivet
    用法：rivetfetch [OPTIONS]
      -l, --logo NAME|FILE   图片：mascot、none 或一个 logo 文件
                             （可用 fastfetch 的 logo 文件，颜色用 $1 到 $9）
      -m, --modules LIST     显示什么以及顺序，用逗号分隔
          --color WHEN       输出颜色：auto、always 或 never
          --pipe             无颜色的纯文本，供脚本使用
          --list-modules     列出模块
          --list-logos       列出内置 logo
      -h, --help             显示此帮助
      -V, --version          显示版本
    设置在 ~/.config/rivet-fetch/settings 中，每行一项：
      logo=none
      modules=title,separator,os,kernel,uptime,memory,rivet
      color=auto

## What --list-modules says of each module, after its name. Lower case.

module-title = 用户名和主机名
module-separator = 标题下的线
module-os = 系统的名称和版本
module-host = 电脑型号
module-kernel = 内核版本
module-uptime = 电脑启动以来的时间
module-packages = 已安装的软件包，按包管理器
module-shell = 运行 rivetfetch 的 shell
module-display = 每个屏幕的尺寸和刷新率
module-wm = 窗口管理器或桌面
module-theme = GTK 主题
module-icons = 图标主题
module-font = 界面字体
module-cursor = 光标主题
module-terminal = 运行 rivetfetch 的终端
module-cpu = 处理器
module-gpu = 显卡
module-memory = 已用内存
module-swap = 已用交换空间
module-disk = 根驱动器的已用空间
module-battery = 电池电量
module-locale = 语言设置
module-rivet = 已安装的 Rivetsoft 应用
module-rivet-memory = 每个运行中的 Rivetsoft 应用所用内存
module-colors = 终端的 16 种颜色
module-break = 空行

## Errors. Sentences; keep the options and module names.

error-color = --color 可用 auto、always 或 never，不能是“{ $value }”。
error-needs-value = { $option } 需要一个值。运行 rivetfetch --help 查看。
error-unknown = rivetfetch 不认识“{ $option }”。运行 rivetfetch --help 查看它接受什么。
error-no-module = rivetfetch 没有名为 { $names } 的模块。运行 rivetfetch --list-modules 查看。
error-logo = 无法读取 logo { $path }：{ $error }。请使用文件或以下之一：{ $names }。

## The labels down the side, before ": ". Keep them short; OS, CPU, GPU and WM are kept as they are in most languages.

key-os = 操作系统
key-host = 主机
key-kernel = 内核
key-uptime = 运行时间
key-packages = 软件包
key-shell = Shell
key-display = 显示器
key-display-named = 显示器（{ $name }）
key-wm = 窗口管理器
key-theme = 主题
key-icons = 图标
key-font = 字体
key-cursor = 光标
key-terminal = 终端
key-cpu = CPU
key-gpu = GPU
key-memory = 内存
key-swap = 交换空间
key-disk = 磁盘（{ $path }）
key-battery = 电池
key-battery-named = 电池（{ $model }）
key-locale = 区域设置
key-rivet = Rivet
key-rivet-memory = Rivet 内存

## The values.

uptime-separator = {" "}
uptime-days = { $count } 天
uptime-hours = { $count } 小时
uptime-minutes = { $count } 分钟
display-inches = { $size }（{ $inches } 英寸）
display-builtin = 内置
display-external = 外接
battery-charging = 充电中
battery-discharging = 放电中
battery-ac = 已接通电源
shell-running = { $apps }（Shell 运行中）
terminal-ssh = SSH 会话
terminal-console = 控制台
