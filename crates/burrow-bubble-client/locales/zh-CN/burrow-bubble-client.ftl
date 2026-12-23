# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## How long ago something happened. These follow "Synced" in last-synced.

ago-now = 刚刚
ago-minute = 1 分钟前
ago-minutes = { $count } 分钟前
ago-hour = 1 小时前
ago-hours = { $count } 小时前
ago-yesterday = 昨天
ago-days = { $count } 天前

## How an app's sync is going: the popover's heading, the icon's tooltip and the lines under them

unreachable = 无法连接 Burrow Bubble。
headline-synced = 已同步
headline-syncing = 正在同步…
headline-waiting = { $count } 项更改等待发送
headline-offline = 无法连接 Burrow Bubble
headline-conflicts = { $count } 个冲突待解决
headline-problem = 无法同步
headline-off = 同步已关闭
tooltip = { $headline }。{ $last }
last-synced = 同步于{ $ago }。
last-never = 尚未同步。
off-line = 在 Burrow Bubble 偏好设置中开启。
off-line-for = 在 Burrow Bubble 偏好设置中为{ $what }开启。
offline-line = 无法连接 Burrow Bubble。连接恢复后，这里的更改会自动发送。
waiting-line = { $count } 项更改等待发送。
conflicts-line = 两台设备上都有更改，两个版本均已保留。请选择要保留的内容。
line-off = 同步已关闭。
line-conflicts = { $count } 个冲突待解决。

## The status icon's popover

status-name = Burrow Bubble：{ $status }
button-resolve = 解决
button-resolve-all = 全部解决
tip-resolve-all = 所有冲突都不会丢失任何内容。
tip-resolve-some = 解决其中 { $count } 个不会丢失内容的冲突。
button-sync-now = 立即同步
button-preferences = Burrow Bubble 偏好设置…

## The Burrow Bubble page of Preferences

page-looking = 正在查找…
section-server = 服务器
section-sync = 同步
section-ai = AI 访问
page-code-hint = 要获取代码，请在已配对的设备上打开服务器页面，选择 Pair a Device，然后选择 Computer。
paired-with = 已与 { $server } 配对。
paired-with-as = 已以“{ $name }”的名称与 { $server } 配对。
check-sync-settings = 同步设置
settings-hint = { $what }开启后将采用服务器上已有的设置。

## What an app syncs, in Rivet Manager's list of apps

data-bookmarks-label = 同步书签
data-bookmarks-what = 你的书签和分组，以及服务器上的起始页。
data-calendars-label = 同步日历
data-calendars-what = Rivet Calendar 中 Burrow Bubble 账户的日历。
data-vaults-label = 同步笔记库
data-vaults-what = 在 Rivet Notes 偏好设置中开启了同步开关的每个笔记库。

## Pairing this computer

field-server = 服务器
field-pairing-code = 配对代码
field-this-computer = 这台电脑
button-pairing = 正在配对…
button-pair = 配对
error-not-paired = 这台电脑尚未与 Burrow Bubble 服务器配对。
error-unknown-here = 该地址的服务器不认识这台电脑，说明它是另一台服务器。请检查地址。

## Changing the server's address and forgetting it

address-plain = 此地址未加密。手机应用和通知需要 https 地址。
moved = 服务器现在使用 { $server } 应答。
button-checking = 正在检查…
button-use-new = 使用新地址
moved-done = 这台电脑现在使用 { $server }。各应用会在下次同步时改用新地址。
button-change-address-open = 更改地址…
field-new-address = 新地址
address-hint = 适用于已迁移的服务器：这台电脑保持配对，不会重新发送任何内容。
button-change-address = 更改地址
button-forget-this = 忘记此服务器…
forget-title = 忘记此服务器
forget-line = 这台电脑将停止与 { $server } 同步。这台电脑上已有的内容会保留，服务器上的副本也会保留。
button-forgetting = 正在忘记…
button-forget-server = 忘记服务器
pair-again-offer = 要改用该服务器，请将这台电脑与它配对。之后这台电脑将停止使用 { $server }。
button-pair-again = 在此地址重新配对
pair-again-hint = 要获取代码，请在已与 { $server } 配对的设备上打开它，然后依次选择 Preferences、Devices 和 Pair a Device。

## Pairing another device from this computer

button-pair-device = 配对设备…
button-making-code = 正在生成代码…
pair-kind = 配对：
kind-phone = 手机
kind-computer = 电脑
pair-kinds-hint = 电脑可以配对和忘记设备；手机不能。
pair-code-hint = 在新设备上打开 { $server } 并输入此代码。代码仅可使用一次，2 分钟内有效。
button-done = 完成
error-no-code = 服务器没有给出代码。请重试。

## AI access

hidden-from-ai = 对 AI 隐藏
ai-allow = 允许 AI 提供商访问我的数据
ai-allow-hint = 你的 Rivets 和你允许的 AI 代理只能读取此处开启的内容。
ai-can-read = AI 可读取
ai-memories = 你的 Rivets 始终会读取这里的记忆。AI 代理永远不会。
