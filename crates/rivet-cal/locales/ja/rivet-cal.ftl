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
list-and = { $rest }と{ $last }

## When an event is, in its details.

span-all-day = { $date } · 終日
span-at = { $date } · { $time }
span-days = { $from } – { $to }
span-date-time = { $date } { $time }

## How an event repeats, in words: "Weekly on Thursday", "Every 2 weeks on Monday and Wednesday", "Monthly on the third Thursday", "Yearly on December 18, 10 times". $n is how many days, weeks, months or years apart (2 or more); $on is one of the on- messages below, or a weekday or a list of them.

repeat-custom = 独自のスケジュールで繰り返し
repeat-daily = 毎日
repeat-every-days = { $n }日ごと
repeat-weekdays = 毎週平日
repeat-weekly = 毎週{ $on }
repeat-every-weeks-weekdays = { $n }週間ごとの平日
repeat-every-weeks = { $n }週間ごとの{ $on }
repeat-monthly = 毎月{ $on }
repeat-every-months = { $n }か月ごとの{ $on }
repeat-yearly = 毎年{ $on }
repeat-every-years = { $n }年ごとの{ $on }
repeat-times = { $head }、{ $count }回
repeat-until = { $head }、{ $date }まで
nth = { $n }
nth-last = 最後の
nth-second-last = 最後から2番目の
nth-from-last = 最後から{ $nth }番目の
on-day = { $nth }日
on-last-day = 最終日
on-weekday = { $n ->
    [1] 第1{ $weekday }
    [2] 第2{ $weekday }
    [3] 第3{ $weekday }
    [4] 第4{ $weekday }
    [5] 第5{ $weekday }
   *[other] { $nth }{ $weekday }
}
on-weekday-of = { $month }の{ $on }
on-last-day-of = { $month }の最終日
on-month-day = { $month }{ $day }日

## Why a calendar couldn't sync, be added or be refreshed: shown in Rivet Calendar under the line that says it. Sentences. $error is the system's or the server's reason; $status a number the server answered with. Calendar offers Sign In Again when an error is one of the sign-in messages here, compared in the person's language, so keep each whole.

what-calendars = カレンダー
what-this-calendar = このカレンダー
server-forbidden = サーバーはこのアカウントに{ $what }の閲覧を許可しませんでした。
server-missing = そのアドレスのサーバーに{ $what }はありません。
server-silent = サーバーが応答しませんでした。
server-answered = { $what }を要求したところ、サーバーは{ $status }を返しました。
server-no-calendars = サーバーにこのアカウントのカレンダーはありません。
server-refused-change = サーバーが変更を受け付けませんでした（{ $status }）。
not-on-server = このカレンダーはサーバー上にありません。
account-gone = アカウントがなくなりました。もう一度追加してください。
that-account-gone = そのアカウントはなくなりました。もう一度追加してください。
syncing-already = すでに同期中です。
unpaired = このコンピューターはBurrow Bubbleサーバーとペアリングされていません。
unpaired-any-more = このコンピューターはもうそのBurrow Bubbleサーバーとペアリングされていません。同期するには再度ペアリングしてください。
already-an-account = そのBurrow Bubbleサーバーはすでにアカウントに追加されています。
sign-in-no-provider = このサインインにはプロバイダーがありません。
password-account = このアカウントはブラウザーではなくパスワードでサインインします。
google-apis-off = Googleがカレンダーを拒否しました。クライアントのプロジェクトでGoogle Calendar APIとCalDAV APIを有効にする必要があります。
google-answered = カレンダーを要求したところ、Googleは{ $status }を返しました。
google-no-calendars = Googleにこのアカウントのカレンダーはありません。
cant-save-account = アカウントを保存できませんでした: { $error }
cant-make-calendar = カレンダーを作成できませんでした: { $error }
cant-save-calendar = カレンダーを保存できませんでした: { $error }
synced-calendars = { $count }個のカレンダーを同期しました。
login-refused = サーバーがユーザー名とパスワードを受け付けませんでした。
pairing-refused = サーバーがこのコンピューターのペアリングを受け付けませんでした。同期するには再度ペアリングしてください。
microsoft-sign-in-refused = Microsoftがサインインを受け付けませんでした。
microsoft-event-refused = Microsoftが新しい予定を受け付けませんでした。
no-client-id = このビルドには{ $provider }のクライアントIDがありません。アカウントを削除し、自分のクライアントIDで追加し直してください。
password-missing = パスワードがキーリングにありません。アカウントをもう一度追加してください。
password-missing-remove = パスワードがキーリングにありません。アカウントを削除して追加し直してください。
not-signed-in = サインインしていません。アカウントを削除して追加し直してください。
feed-not-address = Webアドレスではありません。webcal://またはhttps://で始まる必要があります。

## Subscribed calendars (feeds).

feed-needs-curl = フィードはcurlで読み込みますが、インストールされていません。購読するにはcurlをインストールしてください。
feed-silent = そのアドレスは応答しませんでした。
feed-no-calendar = そのアドレスからカレンダーを取得できませんでした（{ $error }）。
feed-not-calendar = そのアドレスは応答しましたが、カレンダーではありませんでした。
feed-not-subscription = このカレンダーは購読ではありません。
feed-refreshing-already = すでに更新中です。

## Microsoft (Outlook) calendars.

microsoft-forbidden = Microsoftはこのアカウントにその操作を許可しませんでした。
microsoft-silent = Microsoftが応答しませんでした。
microsoft-answered = Microsoftは{ $status }を返しました: { $message }
microsoft-answered-plain = Microsoftは{ $status }を返しました。
microsoft-no-calendar = Microsoftにそのカレンダーはもうありません。
microsoft-no-calendars = Microsoftにこのアカウントのカレンダーはありません。
outlook-cant-repeat = Outlookではその方法で予定を繰り返せません。繰り返し方を変えるか、自分のカレンダーで作成してください。
event-no-start = ここにある予定に開始日時がありません。

## Accounts, subscriptions and conflict copies.

added-already = { $account } はすでに追加されています。
no-client-id-add = このビルドには { $provider } のクライアントIDがありません。ご自身のものを使ってください。
bubble-already-there = Burrow Bubble のアカウントは、もともとサーバーにあります。
subscription-name = 購読
conflict-title = { $title } (競合、{ $device }、{ $day })
conflict-untitled = 予定
conflict-device = このコンピューター
