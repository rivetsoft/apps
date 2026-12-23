# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Days and dates in Rivet Calendar. $weekday and $month are names from rivet-i18n (weekday-long or -short, month-long or -short); $day is the day of the month, $year the year. English puts the day first here, as Calendar always has.

day-full = { $year }年{ $month }{ $day }日{ $weekday }
day-long = { $month }{ $day }日{ $weekday }
day-short = { $month }{ $day }日{ $weekday }
day-month = { $month }{ $day }日
day-month-year = { $year }年{ $month }{ $day }日
month-year = { $year }年{ $month }
date-weekday = { $month }{ $day }日{ $weekday }
date-weekday-year = { $year }年{ $month }{ $day }日{ $weekday }
date-year = { $year }年{ $month }{ $day }日
list-separator = 、
list-and = { $rest }和{ $last }

## When an event is, in its details.

span-all-day = { $date } · 全天
span-at = { $date } · { $time }
span-days = { $from } – { $to }
span-date-time = { $date } { $time }

## How an event repeats, in words: "Weekly on Thursday", "Every 2 weeks on Monday and Wednesday", "Monthly on the third Thursday", "Yearly on December 18, 10 times". $n is how many days, weeks, months or years apart (2 or more); $on is one of the on- messages below, or a weekday or a list of them.

repeat-custom = 按自定义日程重复
repeat-daily = 每天
repeat-every-days = 每 { $n } 天
repeat-weekdays = 每个工作日
repeat-weekly = 每周{ $on }
repeat-every-weeks-weekdays = 每 { $n } 周的工作日
repeat-every-weeks = 每 { $n } 周的{ $on }
repeat-monthly = 每月{ $on }
repeat-every-months = 每 { $n } 个月的{ $on }
repeat-yearly = 每年{ $on }
repeat-every-years = 每 { $n } 年的{ $on }
repeat-times = { $head }，共 { $count } 次
repeat-until = { $head }，直到 { $date }
nth = { $n }
nth-last = 最后一个
nth-second-last = 倒数第二个
nth-from-last = 倒数第 { $nth } 个
on-day = { $nth }日
on-last-day = 最后一天
on-weekday = { $n ->
    [1] 第一个{ $weekday }
    [2] 第二个{ $weekday }
    [3] 第三个{ $weekday }
    [4] 第四个{ $weekday }
    [5] 第五个{ $weekday }
   *[other] { $nth }{ $weekday }
}
on-weekday-of = { $month }{ $on }
on-last-day-of = { $month }最后一天
on-month-day = { $month }{ $day }日

## Why a calendar couldn't sync, be added or be refreshed: shown in Rivet Calendar under the line that says it. Sentences. $error is the system's or the server's reason; $status a number the server answered with. Calendar offers Sign In Again when an error is one of the sign-in messages here, compared in the person's language, so keep each whole.

what-calendars = 日历
what-this-calendar = 此日历
server-forbidden = 服务器不允许此账户查看{ $what }。
server-missing = 该地址的服务器上没有{ $what }。
server-silent = 服务器没有响应。
server-answered = 请求{ $what }时，服务器返回了 { $status }。
server-no-calendars = 服务器上没有此账户的日历。
server-refused-change = 服务器未接受更改（{ $status }）。
not-on-server = 此日历不在服务器上。
account-gone = 它的账户已不存在：请重新添加。
that-account-gone = 该账户已不存在：请重新添加。
syncing-already = 已在同步中。
unpaired = 这台电脑未与 Burrow Bubble 服务器配对。
unpaired-any-more = 这台电脑已不再与该 Burrow Bubble 服务器配对。请重新配对以同步。
already-an-account = 该 Burrow Bubble 服务器已是你的账户之一。
sign-in-no-provider = 此登录没有提供方。
password-account = 此账户用密码登录，而不是在浏览器中登录。
google-apis-off = Google 拒绝了日历请求：客户端的项目需要启用 Google Calendar API 和 CalDAV API。
google-answered = 请求日历时，Google 返回了 { $status }。
google-no-calendars = Google 上没有此账户的日历。
cant-save-account = 无法保存账户：{ $error }
cant-make-calendar = 无法创建日历：{ $error }
cant-save-calendar = 无法保存日历：{ $error }
synced-calendars = 已同步 { $count } 个日历。
login-refused = 服务器未接受用户名和密码。
pairing-refused = 服务器未接受这台电脑的配对。请重新配对以同步。
microsoft-sign-in-refused = Microsoft 未接受登录。
microsoft-event-refused = Microsoft 未接受新日程。
no-client-id = 此版本没有 { $provider } 客户端 ID：请移除该账户，并用你自己的客户端 ID 重新添加。
password-missing = 它的密码不在密钥环中：请重新添加该账户。
password-missing-remove = 它的密码不在密钥环中：请移除该账户并重新添加。
not-signed-in = 它未登录：请移除该账户并重新添加。
feed-not-address = 这不是网址：它应以 webcal:// 或 https:// 开头。

## Subscribed calendars (feeds).

feed-needs-curl = 订阅源通过 curl 读取，但未安装 curl。请安装 curl 以订阅。
feed-silent = 该地址没有响应。
feed-no-calendar = 该地址没有提供日历（{ $error }）。
feed-not-calendar = 该地址有响应，但返回的不是日历。
feed-not-subscription = 此日历不是订阅。
feed-refreshing-already = 已在刷新中。

## Microsoft (Outlook) calendars.

microsoft-forbidden = Microsoft 不允许此账户执行该操作。
microsoft-silent = Microsoft 没有响应。
microsoft-answered = Microsoft 返回了 { $status }：{ $message }
microsoft-answered-plain = Microsoft 返回了 { $status }。
microsoft-no-calendar = Microsoft 上已没有这个日历。
microsoft-no-calendars = Microsoft 上没有此账户的日历。
outlook-cant-repeat = Outlook 无法以这种方式重复日程：请更改重复方式，或在你自己的日历中创建。
event-no-start = 这里有一个日程没有开始时间。

## Accounts, subscriptions and conflict copies.

added-already = { $account } 已经添加过了。
no-client-id-add = 此版本没有 { $provider } 客户端 ID：请使用你自己的。
bubble-already-there = Burrow Bubble 账户本来就在服务器上。
subscription-name = 订阅
conflict-title = { $title }（冲突，{ $device }，{ $day }）
conflict-untitled = 日程
conflict-device = 这台电脑
