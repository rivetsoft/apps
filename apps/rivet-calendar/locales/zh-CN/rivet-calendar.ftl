# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-calendar --help, and what it prints. Keep the commands, their options and the words in capitals (DAY, UID, URL, NAME…) as they are; the descriptions are lined up after them by the program. A description of several lines keeps its line breaks.

help-title = Rivet Calendar：按日、周或月查看你的日程，来自普通文件夹或在线账户
help-usage = 用法：
help-desktop-entry = 将 Rivet Calendar 添加到应用启动器（仅当前用户）
help-help = 此帮助
help-version = 版本
cli-added = 已添加 { $path }
help-open = 打开窗口并显示今天
help-date = …显示那一天
help-event = …并打开那个日程
help-webcal = 打开窗口，询问是否订阅该订阅源
help-file = 打开窗口，询问要将其日程添加到哪个日历
help-list = 输出接下来 DAYS 天的日程（未指定则为 7 天）
help-subscribe = 订阅日历订阅源（webcal:// 或 https://）
help-refresh = 立即重新读取所有已订阅的订阅源
help-account-add = 添加 CalDAV 账户（密码从输入读取）
help-account-sign-in =
    添加 Google 或 Microsoft 账户，在浏览器中
    登录；可使用你自己的客户端 ID（此时 Google 客户端
    密钥从输入读取）
help-accounts = 账户列表
help-account-remove = 移除一个账户（它在这里的日历会移到回收站）
help-sync = 立即同步服务器上的所有日历
help-reminders = 以通知显示日程提醒，不打开窗口（由窗口启动）
help-shell-plugin = 作为 Rivet Shell 的 Calendar 插件运行（由桌面外壳启动）
help-mcp =
    通过标准输入和输出（MCP），将日历作为工具
    提供给 AI 助手
help-folders =
    每个日历都是 ~/.local/share/rivet-calendar 中的一个 .ics 文件夹（vdirsyncer 和 khal
    使用的布局），其名称和颜色保存在 displayname 和 color 中。
    窗口或面板插件运行时，订阅每 6 小时重新读取一次。

## Errors on the command line, after "rivet-calendar: ". Clauses in lower case. $error is the system's reason.

error-no-program = 找不到此程序：{ $error }
error-settings = 无法保存设置：{ $error }
error-write = 无法写入 { $path }：{ $error }
error-window = 无法打开窗口：{ $error }

## What the commands print. Lines after "rivet-calendar: " are lower case.

cli-subscribe-what = 订阅什么？（rivet-calendar subscribe URL [NAME]）
cli-subscribed = 已订阅：{ $path }
cli-client-secret = 客户端密钥
cli-password-for = { $user } 的密码
cli-sign-in = 请在打开的浏览器中登录 { $provider }。
cli-account-add-usage = account add URL USER [NAME]（密码从输入读取）
cli-account-remove-usage = account remove ID（rivet-calendar account list）
cli-account-signed-in = { $id }  { $name }（{ $provider } 上的 { $user }）
cli-account-own-client = { $id }  { $name }（{ $provider } 上的 { $user }，自有客户端 ID）
cli-account-password = { $id }  { $name }（{ $url } 上的 { $user }）
cli-synced = 下载 { $down } 个，上传 { $up } 个，删除 { $removed } 个
cli-merged = { $merged } 个在两处被更改并已合并，{ $copies } 个保留为冲突副本
cli-all-day = 全天

## Counts.

events-count = { $count } 个日程
calendars-count = { $count } 个日历
added-calendars = 已添加 { $count } 个日历
ago-now = 刚刚
ago-minutes = { $count } 分钟前
ago-hours = { $count } 小时前
ago-days = { $count } 天前

## Dates in the toolbar's title. $from and $to are days of the month (numbers), $month a month's name and $year the year. Days and months in full come from rivet-cal.

week-in-month = { $year }年{ $month }{ $from }日–{ $to }日
week-in-month-short = { $month }{ $from }日–{ $to }日
range = { $from } – { $to }

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = 文件
menu-edit = 编辑
menu-view = 查看
menu-help = 帮助
menu-button = 菜单
menu-accounts = 账户
menu-add-account = 添加账户…
menu-add-google = 添加 Google 账户…
menu-add-microsoft = 添加 Microsoft 账户…
menu-add-bubble = 添加 Burrow Bubble 账户…

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-new_event = 新建日程
action-new_calendar = 新建日历…
action-subscribe = 订阅订阅源…
action-import = 导入日程…
action-sync = 立即同步
action-today = 今天
action-later = 往后
action-earlier = 往前
action-view_day = 日
action-view_week = 周
action-view_month = 月
action-view_agenda = 日程列表
action-about = 关于 Rivet Calendar
key-earlier-or-later = 往前或往后
key-move-between-days-in-the-month = 在月视图中切换日期
key-open-the-day-s-event-or-make-one = 打开当天的日程，或新建一个
key-close-the-event-or-a-dialog = 关闭日程或对话框
key-delete-the-open-event = 删除打开的日程
keys-left-right = 左 / 右
keys-arrows = 方向键
keys-delete = Delete
keys-left = 左
keys-right = 右

## The toolbar.

tip-hide-sidebar = 隐藏侧边栏
tip-show-sidebar = 显示侧边栏
tip-previous = 上一个
tip-next = 下一个
tip-view = 视图

## The sidebar: the month, the calendars, and how syncing went.

previous-month = 上个月
next-month = 下个月
calendars = 日历
tip-new-calendar = 新建日历或订阅
calendar-read-only-name = { $name }（只读）
feed-tip =
    已订阅 { $url }
    更新于：{ $when }
feed-not-yet = 尚未
synced-with = 与 { $name } 同步
item-rename = 重命名或更改颜色…
item-refresh = 立即刷新
item-change-server = 更改服务器地址…
item-move-to-bubble = 移到 Burrow Bubble…
item-remove-account = 移除账户…
item-unsubscribe = 取消订阅…
item-trash = 移到回收站…
refreshing = 正在刷新 { $name }…
no-calendars = 还没有日历
no-calendars-line = 用 + 新建一个。
reading = 正在读取你的日历…
syncing = 正在同步…
foot-dismiss = 单击以关闭
foot-cant-sync = 无法同步
foot-cant-sync-tip = 无法同步 { $names }。单击重试。
foot-synced = 同步于 { $ago }
foot-not-synced = 尚未同步
sync-what = 你的日历

## The day, week, month and agenda views.

untitled = 无标题日程
all-day = 全天
all-day-event = 全天，{ $title }
times-to = { $from } 至 { $to }
month-cell-help = 方向键在日期间移动，Enter 打开第一个日程。
more = 还有 { $count } 个
more-on = { $day } 还有 { $count } 个日程
agenda-empty = 从 { $day } 起的 { $days } 天内没有日程
agenda-empty-line = 你添加的日程会按天显示在这里。
agenda-today = 今天 · { $day }
search-hint = 搜索日程
search-none = 没有与“{ $query }”匹配的日程
search-none-line = 搜索范围包括标题、地点、备注和受邀者。
search-upcoming = 即将到来
search-earlier = 更早
in-calendars = 在 { $names } 中

## The event editor.

editor-title = 日程
field-title = 标题
field-all-day = 全天
field-starts = 开始
field-ends = 结束
field-calendar = 日历
calendar-all-only = 要将整个系列移到另一个日历，请选择“全部”。
field-repeats = 重复
field-remind = 提醒
remind-none = 无
remind-at-start = 开始时
remind-minutes = 提前 { $n } 分钟
remind-hours = 提前 { $n } 小时
remind-days = 提前 { $n } 天
remind-on-the-day = 当天 { $time }
remind-day-before = 前一天 { $time }
remind-custom = 自定义
field-place = 地点
field-invite = 邀请
field-notes = 备注
field-start-date = 开始日期
field-start-time = 开始时间
field-end-date = 结束日期
field-end-time = 结束时间
optional = 可选
read-only-calendar = 只读日历
repeat-never = 不重复
repeat-daily = 每天
repeat-weekly = 每周
repeat-weekdays = 每个工作日
repeat-monthly = 每月
repeat-yearly = 每年
repeat-custom = 自定义
button-delete = 删除…
button-save = 保存
button-cancel = 取消
this-one = 仅此一次
every-one = 全部
this-or-every-tip = 更改这一次，或全部

## Why an event couldn't be saved. Sentences.

bad-start-date = 开始日期无效：请写成 2026-11-24。
bad-end-date = 结束日期无效：请写成 2026-11-24。
ends-before-starts-date = 它在开始之前就结束了：请选择更晚的结束日期。
bad-start-time = 开始时间无效：请写成 9:30 或 14:00。
bad-end-time = 结束时间无效：请写成 9:30 或 14:00。
ends-before-starts = 它在开始之前就结束了：请选择更晚的结束时间。
bad-email = “{ $address }”不是电子邮件地址。
calendar-read-only = “{ $name }”只读：无法在这里更改其日程。
all-read-only = 这里的所有日历都是只读的。请用“日历”旁的 + 新建一个。
cant-save-event = 无法保存日程：{ $error }
cant-delete-event = 无法删除日程：{ $error }
cant-answer = 无法保存你的回复：{ $error }

## Deleting an event.

delete-ask = 删除此日程？
delete-titled-ask = 删除“{ $title }”？
delete-occurrence-ask = 删除此日程的这一次？
delete-titled-occurrence-ask = 删除“{ $title }”的这一次？
delete-occurrence-line = 其他各次保留。此操作无法撤销。
delete-line = 它会从日历中永久移除。
delete-button = 删除日程

## An event's details.

answer-accepted = 已接受
answer-declined = 已拒绝
answer-maybe = 待定
answer-waiting = 未回复
reply-going = 是否参加？
reply-yes = 是
reply-maybe = 待定
reply-no = 否
answers-accepted = { $count } 人接受
answers-declined = { $count } 人拒绝
answers-maybe = { $count } 人待定
answers-waiting = { $count } 人未回复
guests = { $count } 位来宾
guest-organizer = { $name } · 组织者
guest-optional = { $name } · 可选
show-all = 显示全部 { $count } 位
canceled = 已取消
join = 加入 { $service }
meeting = 会议
copy-link = 复制链接
link-copied = 已复制链接
link-refused = 日程中只能打开网页、邮件、电话和地图链接。
call = 拨打
pin = PIN { $pin }
joining-show = 显示加入详情
joining-hide = 隐藏加入详情
edit = 编辑

## Calendars and subscriptions.

first-calendar = 个人
cal-edit-title = 日历
subscribe-title = 订阅订阅源
new-calendar-title = 新建日历
feed-hint = webcal:// 或 https:// 地址
feed-address = 订阅源地址
name = 名称
name-feed-hint = 名称（留空则使用订阅源自己的名称）
color-n = 颜色 { $n }
subscribing = 正在订阅…
subscribe = 订阅
make-calendar = 创建日历
subscribed = 已订阅：{ $events }
subscriptions-updated = 订阅已更新
cant-save-calendar = 无法保存日历：{ $error }
cant-save-read-only = 无法保存日历：该文件夹只读。
unsubscribe-ask = 取消订阅“{ $name }”？
unsubscribe-line = 其日程会从你的日历中消失。重新订阅即可找回。
unsubscribe-button = 取消订阅
trash-ask = 将“{ $name }”移到回收站？
trash-line = 其日程也会一起移走。从回收站还原即可找回。
trash-button = 移到回收站
cant-trash = 无法将“{ $name }”移到回收站：{ $error }

## Adding events from a file.

picker-import = 导入日程
drop-add = 拖放以添加日程
not-calendar-file = { $file } 不是日历文件。
no-events-in = { $file } 中没有日程。
cant-open-file = 无法打开 { $file }：{ $error }。
import-all-read-only = 这里的所有日历都是只读的。请用“日历”旁的 + 新建一个，然后再次打开该文件。
import-ask = 从 { $file } 添加 { $events }？
import-button = 添加日程
import-line = 该日历中已有的日程会被文件中的替换。
into = 添加到
added-events = 已添加 { $events }
cant-add-events = 无法添加日程：{ $error }

## Accounts and syncing.

removed = 已移除 { $names }
synced = 已同步
synced-copies = 已同步。{ $count } 个日程在两处被更改：这台电脑上的版本已保留为副本。
sign-in-finish = 请在浏览器中完成登录。
signed-in = 已登录
sign-in-failed = Calendar 无法登录。请重试。
fix-sign-in = 重新登录
fix-retry = 重试
fix-stop = 停止
notice-no-client = 此 Calendar 无法登录 { $provider }。请移除该账户，并用你自己的客户端 ID 重新添加。
notice-sign-in = { $count ->
    [1] { $provider } 未接受 Calendar 的登录。请重新登录以使此日历保持最新。
   *[other] { $provider } 未接受 Calendar 的登录，因此 { $count } 个日历无法同步。请重新登录以使它们保持最新。
}
notice-password = Calendar 无法用此账户的密码登录。请移除该账户并重新添加。
notice-retry = { $count } 个日历无法同步。Calendar 会在 5 分钟后重试。
adding-account = 正在添加账户…
waiting-browser = 正在等待浏览器…
adding-bubble = 正在添加 Burrow Bubble…
moving-to-bubble = 正在移到 Burrow Bubble…
bubble-add-title = 添加 Burrow Bubble 账户
bubble-syncs = Rivet Calendar 会双向同步 { $server } 上的日历。
bubble-app-password = 手机和其他日历应用使用应用密码，可在服务器页面上创建。
adding = 正在添加…
add-account = 添加账户
server-address-title = 服务器地址
paired-with = 已与 { $url } 配对
not-paired = 这台电脑未与 Burrow Bubble 服务器配对。
remove-ask = 移除“{ $name }”？
remove-button = 移除账户
remove-line = 它在这里的日历会移到回收站。服务器上的保持不变。
cant-remove = 无法移除“{ $name }”：{ $error }
move-ask = 将“{ $name }”移到 Burrow Bubble？
move-button = 移动账户
move-line = 它会从服务器同步，即使 Rivet Calendar 没有打开，并离开这台电脑。
keep-here = 保留在这里
pair-button = 配对…
pair-first = 请先将这台电脑与 Burrow Bubble 服务器配对。
now-syncs = “{ $name }”现在从 Burrow Bubble 同步。

## Preferences.

page-accounts = 账户
prefs-general-about = 日历如何显示日期和时间
prefs-appearance-about = 风格、颜色和文字大小
prefs-accounts-about = 与这台电脑保持同步的在线日历
prefs-cloud-about = 你的 Burrow，以及与它同步的内容
prefs-tools-about = AI 助手可以使用什么，以及何时询问
prefs-keyboard-about = 按键及其作用
about-line = 保存在普通 .ics 文件夹中的日历。
days-and-times = 日期和时间
weeks-start-on = 每周开始于
times = 时间
show-sidebar = 显示侧边栏
show-menu-bar = 显示菜单栏
reminders = 提醒
show-reminders = 显示提醒
show-reminders-hint = 即使日历已关闭，也会以通知显示。
reminder-open = 打开
reminder-snooze = 10 分钟后提醒
reminder-dismiss = 关闭
your-accounts = 你的账户
no-accounts = 还没有账户。在下方添加一个以同步其日历。
user-at = { $server } 上的 { $user }
remove = 移除…
remove-named = 移除 { $name }
add-an-account = 添加账户
add-account-button = 添加账户…
add-bubble-button = Burrow Bubble…
add-bubble-named = 添加 Burrow Bubble 账户
accounts-hint = 在这里或其他 Rivetsoft 应用中添加过一次的账户，Rivetsoft 应用都能使用。
cloud-why = 将这台电脑与你的 Burrow 配对，让你的日历在每台设备上保持一致。
cloud-not-added = 服务器的日历尚未添加到 Calendar。
cloud-add = 添加其日历
cloud-add-hint = Calendar 会添加它们并双向同步。你的其他日历保持不变。
cloud-switch-hint = Burrow Bubble 账户的所有日历。你的其他账户会继续同步。

## Its tools for AI assistants, as the AI Tools page shows them.

tool-list_events = 列出日程
tool-list_events-about = 从某天起的日程，最早的在前，重复日程每发生一次列出一次，并列出现有的日历。
tool-add_event = 添加日程
tool-add_event-about = 创建一个日程。
tool-change_event = 更改日程
tool-change_event-about = 按 calendar_list_events 给出的 uid，更改日程中给定的部分；其余保持不变。
