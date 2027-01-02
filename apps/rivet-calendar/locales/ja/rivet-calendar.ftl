# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-calendar --help, and what it prints. Keep the commands, their options and the words in capitals (DAY, UID, URL, NAME…) as they are; the descriptions are lined up after them by the program. A description of several lines keeps its line breaks.

help-title = Rivet Calendar: 予定を日・週・月で表示。プレーンなフォルダーやオンラインアカウントから
help-usage = 使い方:
help-desktop-entry = Rivet Calendarをアプリランチャーに追加（このユーザー用）
help-help = このヘルプ
help-version = バージョン
cli-added = { $path }を追加しました
help-open = 今日でウィンドウを開く
help-date = …その日で
help-event = …その予定を開いて
help-webcal = ウィンドウを開き、そのフィードを購読するか確認
help-file = ウィンドウを開き、予定を追加するカレンダーを確認
help-list = 今後DAYS日間の予定を表示（指定がなければ7日）
help-subscribe = カレンダーフィードを購読（webcal://またはhttps://）
help-refresh = 購読中のフィードをすべて今すぐ読み込み直す
help-account-add = CalDAVアカウントを追加（パスワードは入力から読み込みます）
help-account-sign-in =
    GoogleまたはMicrosoftアカウントを追加し、
    ブラウザーでサインイン。独自のクライアントIDを使う場合
    （Googleのクライアントシークレットは入力から読み込みます）
help-accounts = アカウント一覧
help-account-remove = アカウントを削除（ここにあるそのカレンダーはゴミ箱へ）
help-sync = サーバー上のすべてのカレンダーを今すぐ同期
help-reminders = 予定のリマインダーを通知で表示します。ウィンドウはありません（ウィンドウが起動します）
help-shell-plugin = Rivet ShellのCalendarプラグインとして実行（シェルが起動します）
help-mcp =
    カレンダーをツールとしてAIアシスタントに提供（標準入出力、
    MCP経由）
help-folders =
    各カレンダーは~/.local/share/rivet-calendarにある.icsファイルのフォルダーで（vdirsyncerとkhalが
    使う構成）、名前と色はdisplaynameとcolorに入っています。
    購読は、ウィンドウまたはパネルのプラグインの実行中、6時間ごとに読み込み直されます。

## Errors on the command line, after "rivet-calendar: ". Clauses in lower case. $error is the system's reason.

error-no-program = このプログラムが見つかりません: { $error }
error-settings = 設定を保存できませんでした：{ $error }
error-write = { $path }を書き込めません: { $error }
error-window = ウィンドウを開けません: { $error }

## What the commands print. Lines after "rivet-calendar: " are lower case.

cli-subscribe-what = 何を購読しますか？（rivet-calendar subscribe URL [NAME]）
cli-subscribed = 購読しました: { $path }
cli-client-secret = クライアントシークレット
cli-password-for = { $user }のパスワード
cli-sign-in = 開いたブラウザーで{ $provider }にサインインしてください。
cli-account-add-usage = account add URL USER [NAME]（パスワードは入力から読み込みます）
cli-account-remove-usage = account remove ID（rivet-calendar account list）
cli-account-signed-in = { $id }  { $name }（{ $provider }の{ $user }）
cli-account-own-client = { $id }  { $name }（{ $provider }の{ $user }、独自のクライアントID）
cli-account-password = { $id }  { $name }（{ $url }の{ $user }）
cli-synced = ダウンロード{ $down }件、アップロード{ $up }件、削除{ $removed }件
cli-merged = 2か所で変更されて統合{ $merged }件、競合コピーとして保持{ $copies }件
cli-all-day = 終日

## Counts.

events-count = { $count }件の予定
calendars-count = { $count }個のカレンダー
added-calendars = { $count }個のカレンダーを追加しました
ago-now = たった今
ago-minutes = { $count }分前
ago-hours = { $count }時間前
ago-days = { $count }日前

## Dates in the toolbar's title. $from and $to are days of the month (numbers), $month a month's name and $year the year. Days and months in full come from rivet-cal.

week-in-month = { $year }年{ $month }{ $from }日–{ $to }日
week-in-month-short = { $month }{ $from }日–{ $to }日
range = { $from } – { $to }

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = ファイル
menu-edit = 編集
menu-view = 表示
menu-help = ヘルプ
menu-button = メニュー
menu-accounts = アカウント
menu-add-account = アカウントを追加…
menu-add-google = Googleアカウントを追加…
menu-add-microsoft = Microsoftアカウントを追加…
menu-add-bubble = Burrow Bubbleアカウントを追加…

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-new_event = 新しい予定
action-new_calendar = 新しいカレンダー…
action-subscribe = フィードを購読…
action-import = 予定を読み込む…
action-sync = 今すぐ同期
action-today = 今日
action-later = 次
action-earlier = 前
action-view_day = 日
action-view_week = 週
action-view_month = 月
action-view_agenda = 予定リスト
action-about = Rivet Calendarについて
key-earlier-or-later = 前または次
key-move-between-days-in-the-month = 月表示で日を移動
key-open-the-day-s-event-or-make-one = その日の予定を開く、または作成
key-close-the-event-or-a-dialog = 予定またはダイアログを閉じる
key-delete-the-open-event = 開いている予定を削除
keys-left-right = 左 / 右
keys-arrows = 矢印キー
keys-delete = Delete
keys-left = 左
keys-right = 右

## The toolbar.

tip-hide-sidebar = サイドバーを隠す
tip-show-sidebar = サイドバーを表示
tip-previous = 前へ
tip-next = 次へ
tip-view = 表示

## The sidebar: the month, the calendars, and how syncing went.

previous-month = 前の月
next-month = 次の月
calendars = カレンダー
tip-new-calendar = 新しいカレンダーまたは購読
calendar-read-only-name = { $name }（読み取り専用）
feed-tip =
    { $url }を購読中
    更新: { $when }
feed-not-yet = まだ
synced-with = { $name }と同期
item-rename = 名前または色を変更…
item-refresh = 今すぐ更新
item-change-server = サーバーアドレスを変更…
item-move-to-bubble = Burrow Bubbleに移動…
item-remove-account = アカウントを削除…
item-unsubscribe = 購読を解除…
item-trash = ゴミ箱に移動…
refreshing = { $name }を更新しています…
no-calendars = まだカレンダーがありません
no-calendars-line = +で作成します。
reading = カレンダーを読み込んでいます…
syncing = 同期中…
foot-dismiss = クリックして閉じる
foot-cant-sync = 同期できませんでした
foot-cant-sync-tip = { $names }を同期できませんでした。クリックして再試行します。
foot-synced = 同期: { $ago }
foot-not-synced = まだ同期していません
sync-what = カレンダー

## The day, week, month and agenda views.

untitled = 無題の予定
all-day = 終日
all-day-event = 終日、{ $title }
times-to = { $from }から{ $to }まで
month-cell-help = 矢印キーで日を移動し、Enterで最初の予定を開きます。
more = 他{ $count }件
more-on = { $day }にさらに{ $count }件の予定
agenda-empty = { $day }から{ $days }日間、予定はありません
agenda-empty-line = 追加した予定が日ごとにここに表示されます。
agenda-today = 今日 · { $day }
search-hint = 予定を検索
search-none = 「{ $query }」に一致する予定はありません
search-none-line = タイトル、場所、メモ、招待した人から検索します。
search-upcoming = 今後
search-earlier = 過去
in-calendars = { $names }内

## The event editor.

editor-title = 予定
field-title = タイトル
field-all-day = 終日
field-starts = 開始
field-ends = 終了
field-calendar = カレンダー
calendar-all-only = シリーズを別のカレンダーに移すには「すべて」を選んでください。
field-repeats = 繰り返し
field-remind = 通知
remind-none = なし
remind-at-start = 開始時
remind-minutes = { $n }分前
remind-hours = { $n }時間前
remind-days = { $n }日前
remind-on-the-day = 当日の{ $time }
remind-day-before = 前日の{ $time }
remind-custom = カスタム
field-place = 場所
field-invite = 招待
field-notes = メモ
field-start-date = 開始日
field-start-time = 開始時刻
field-end-date = 終了日
field-end-time = 終了時刻
optional = 任意
read-only-calendar = 読み取り専用のカレンダー
repeat-never = 繰り返さない
repeat-daily = 毎日
repeat-weekly = 毎週
repeat-weekdays = 毎週平日
repeat-monthly = 毎月
repeat-yearly = 毎年
repeat-custom = カスタム
button-delete = 削除…
button-save = 保存
button-cancel = キャンセル
this-one = この予定
every-one = すべて
this-or-every-tip = この回だけ、またはすべてを変更

## Why an event couldn't be saved. Sentences.

bad-start-date = 開始日が正しくありません。2026-11-24のように入力してください。
bad-end-date = 終了日が正しくありません。2026-11-24のように入力してください。
ends-before-starts-date = 開始より前に終了しています。もっと後の終了日を選んでください。
bad-start-time = 開始時刻が正しくありません。9:30や14:00のように入力してください。
bad-end-time = 終了時刻が正しくありません。9:30や14:00のように入力してください。
ends-before-starts = 開始より前に終了しています。もっと後の終了を選んでください。
bad-email = 「{ $address }」はメールアドレスではありません。
calendar-read-only = 「{ $name }」は読み取り専用です。ここでは予定を変更できません。
all-read-only = ここにあるカレンダーはすべて読み取り専用です。カレンダーの横の+で作成してください。
cant-save-event = 予定を保存できませんでした: { $error }
cant-delete-event = 予定を削除できませんでした: { $error }
cant-answer = 回答を保存できませんでした: { $error }

## Deleting an event.

delete-ask = この予定を削除しますか？
delete-titled-ask = 「{ $title }」を削除しますか？
delete-occurrence-ask = この予定のこの回を削除しますか？
delete-titled-occurrence-ask = 「{ $title }」のこの回を削除しますか？
delete-occurrence-line = ほかの回は残ります。元に戻せません。
delete-line = カレンダーから完全に削除されます。
delete-button = 予定を削除

## An event's details.

answer-accepted = 承諾
answer-declined = 辞退
answer-maybe = 未定
answer-waiting = 未回答
reply-going = 参加しますか?
reply-yes = はい
reply-maybe = 未定
reply-no = いいえ
answers-accepted = 承諾 { $count }
answers-declined = 辞退 { $count }
answers-maybe = 未定 { $count }
answers-waiting = 未回答 { $count }
guests = { $count }人のゲスト
guest-organizer = { $name } · 主催者
guest-optional = { $name } · 任意
show-all = { $count }人すべて表示
canceled = キャンセル済み
join = { $service }に参加
meeting = 会議
copy-link = リンクをコピー
link-copied = リンクをコピーしました
link-refused = 予定から開けるのは、ウェブ、メール、電話、地図のリンクだけです。
call = 発信
pin = PIN { $pin }
joining-show = 参加情報を表示
joining-hide = 参加情報を隠す
edit = 編集

## Calendars and subscriptions.

first-calendar = 個人
cal-edit-title = カレンダー
subscribe-title = フィードを購読
new-calendar-title = 新しいカレンダー
feed-hint = webcal://またはhttps://のアドレス
feed-address = フィードのアドレス
name = 名前
name-feed-hint = 名前（空欄ならフィード自身の名前）
color-n = 色{ $n }
subscribing = 購読しています…
subscribe = 購読
make-calendar = カレンダーを作成
subscribed = 購読しました: { $events }
subscriptions-updated = 購読を更新しました
cant-save-calendar = カレンダーを保存できませんでした: { $error }
cant-save-read-only = カレンダーを保存できませんでした。フォルダーは読み取り専用です。
unsubscribe-ask = 「{ $name }」の購読を解除しますか？
unsubscribe-line = その予定はカレンダーから消えます。もう一度購読すれば戻ります。
unsubscribe-button = 購読を解除
trash-ask = 「{ $name }」をゴミ箱に移動しますか？
trash-line = その予定も一緒に移動します。ゴミ箱から戻せば予定も戻ります。
trash-button = ゴミ箱に移動
cant-trash = 「{ $name }」をゴミ箱に移動できませんでした: { $error }

## Adding events from a file.

picker-import = 予定を読み込む
drop-add = ドロップして予定を追加
not-calendar-file = { $file }はカレンダーファイルではありません。
no-events-in = { $file }には予定がありません。
cant-open-file = { $file }を開けませんでした: { $error }。
import-all-read-only = ここにあるカレンダーはすべて読み取り専用です。カレンダーの横の+で作成してから、もう一度ファイルを開いてください。
import-ask = { $file }から{ $events }を追加しますか？
import-button = 予定を追加
import-line = そのカレンダーにすでにある予定は、ファイルの予定に置き換えられます。
into = 追加先
added-events = { $events }を追加しました
cant-add-events = 予定を追加できませんでした: { $error }

## Accounts and syncing.

removed = { $names }を削除しました
synced = 同期しました
synced-copies = 同期しました。{ $count }件の予定が2か所で変更されたため、このコンピューターの版をコピーとして保持しました。
sign-in-finish = ブラウザーでサインインを完了してください。
signed-in = サインインしました
sign-in-failed = Calendarはサインインできませんでした。もう一度お試しください。
fix-sign-in = もう一度サインイン
fix-retry = 再試行
fix-stop = 停止
notice-no-client = このCalendarは{ $provider }にサインインできません。アカウントを削除し、自分のクライアントIDで追加し直してください。
notice-sign-in = { $count ->
    [1] { $provider }がCalendarのサインインを受け付けませんでした。このカレンダーを最新に保つには、もう一度サインインしてください。
   *[other] { $provider }がCalendarのサインインを受け付けなかったため、{ $count }個のカレンダーを同期できませんでした。最新に保つには、もう一度サインインしてください。
}
notice-password = Calendarはこのアカウントのパスワードでサインインできませんでした。アカウントを削除して追加し直してください。
notice-retry = { $count }個のカレンダーを同期できませんでした。Calendarは5分後に再試行します。
adding-account = アカウントを追加しています…
waiting-browser = ブラウザーを待っています…
adding-bubble = Burrow Bubbleを追加しています…
moving-to-bubble = Burrow Bubbleに移動しています…
bubble-add-title = Burrow Bubbleアカウントを追加
bubble-syncs = Rivet Calendarは{ $server }上のカレンダーを双方向に同期します。
bubble-app-password = スマートフォンやほかのカレンダーアプリは、サーバーのページで作成するアプリパスワードを使います。
adding = 追加しています…
add-account = アカウントを追加
server-address-title = サーバーアドレス
paired-with = { $url }とペアリング済み
not-paired = このコンピューターはBurrow Bubbleサーバーとペアリングされていません。
remove-ask = 「{ $name }」を削除しますか？
remove-button = アカウントを削除
remove-line = ここにあるそのカレンダーはゴミ箱に移動します。サーバー上ではそのまま残ります。
cant-remove = 「{ $name }」を削除できませんでした: { $error }
move-ask = 「{ $name }」をBurrow Bubbleに移動しますか？
move-button = アカウントを移動
move-line = Rivet Calendarが開いていなくてもサーバーから同期され、このコンピューターからは外れます。
keep-here = ここに残す
pair-button = ペアリング…
pair-first = 先にこのコンピューターをBurrow Bubbleサーバーとペアリングしてください。
now-syncs = 「{ $name }」はBurrow Bubbleから同期されるようになりました。

## Preferences.

page-accounts = アカウント
prefs-general-about = カレンダーでの日付と時刻の表示方法
prefs-appearance-about = スタイル、色、文字サイズ
prefs-accounts-about = このコンピューターと同期するオンラインカレンダー
prefs-cloud-about = あなたのBurrowと、同期する内容
prefs-tools-about = AIアシスタントが使えるものと、確認するタイミング
prefs-keyboard-about = キーとその操作
about-line = プレーンな.icsフォルダーに保存するカレンダー。
days-and-times = 日付と時刻
weeks-start-on = 週の始まり
times = 時刻
show-sidebar = サイドバーを表示
show-menu-bar = メニューバーを表示
reminders = リマインダー
show-reminders = リマインダーを表示
show-reminders-hint = カレンダーを閉じていても、通知で表示されます。
reminder-open = 開く
reminder-snooze = 10分後に再通知
reminder-dismiss = 閉じる
your-accounts = アカウント
no-accounts = まだアカウントがありません。下で追加すると、そのカレンダーを同期します。
user-at = { $server }の{ $user }
remove = 削除…
remove-named = { $name }を削除
add-an-account = アカウントを追加
add-account-button = アカウントを追加…
add-bubble-button = Burrow Bubble…
add-bubble-named = Burrow Bubbleアカウントを追加
accounts-hint = ここやほかのRivetsoftアプリで一度追加したアカウントは、Rivetsoftのアプリで使えます。
cloud-why = このコンピューターをBurrowとペアリングすると、カレンダーをすべてのデバイスでそろえられます。
cloud-not-added = サーバーのカレンダーはまだCalendarに追加されていません。
cloud-add = そのカレンダーを追加
cloud-add-hint = Calendarが追加して双方向に同期します。ほかのカレンダーはそのままです。
cloud-switch-hint = Burrow Bubbleアカウントのすべてのカレンダー。ほかのアカウントは引き続き同期します。

## Its tools for AI assistants, as the AI Tools page shows them.

tool-list_events = 予定を一覧表示
tool-list_events-about = ある日以降の予定を早い順に返します。繰り返す予定は各回ごとに1件ずつ、あわせてカレンダーの一覧も返します。
tool-add_event = 予定を追加
tool-add_event-about = 予定を作成します。
tool-change_event = 予定を変更
tool-change_event-about = calendar_list_eventsのuidで指定した予定の、渡された項目を変更します。ほかはそのままです。
