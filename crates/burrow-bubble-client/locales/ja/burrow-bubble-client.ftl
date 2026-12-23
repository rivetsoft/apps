# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## How long ago something happened. These follow "Synced" in last-synced.

ago-now = たった今
ago-minute = 1分前
ago-minutes = { $count }分前
ago-hour = 1時間前
ago-hours = { $count }時間前
ago-yesterday = 昨日
ago-days = { $count }日前

## How an app's sync is going: the popover's heading, the icon's tooltip and the lines under them

unreachable = Burrow Bubbleに接続できません。
headline-synced = 同期済み
headline-syncing = 同期しています…
headline-waiting = 送信待ちの変更: { $count }件
headline-offline = Burrow Bubbleに接続できません
headline-conflicts = 解決が必要な競合: { $count }件
headline-problem = 同期できませんでした
headline-off = 同期はオフです
tooltip = { $headline }。{ $last }
last-synced = { $ago }に同期しました。
last-never = まだ同期していません。
off-line = Burrow Bubbleの設定でオンにしてください。
off-line-for = Burrow Bubbleの設定で{ $what }の同期をオンにしてください。
offline-line = Burrow Bubbleに接続できません。ここでの変更は接続が戻ったときに送信されます。
waiting-line = { $count }件の変更が送信を待っています。
conflicts-line = 2台のデバイスで変更されたため、両方のバージョンを残しました。残すほうを選んでください。
line-off = 同期はオフです。
line-conflicts = 解決が必要な競合が{ $count }件あります。

## The status icon's popover

status-name = Burrow Bubble: { $status }
button-resolve = 解決
button-resolve-all = すべて解決
tip-resolve-all = どれも失われるものはありません。
tip-resolve-some = 失われるものがない{ $count }件を解決します。
button-sync-now = 今すぐ同期
button-preferences = Burrow Bubbleの設定…

## The Burrow Bubble page of Preferences

page-looking = 確認しています…
section-server = サーバー
section-sync = 同期
section-ai = AIのアクセス
page-code-hint = コードを取得するには、ペアリング済みのデバイスでサーバーのページを開き、Pair a Device、Computerの順に選んでください。
paired-with = { $server }とペアリングしています。
paired-with-as = { $server }と{ $name }としてペアリングしています。
check-sync-settings = 設定を同期
settings-hint = { $what }オンにすると、サーバーにある設定を取り込みます。

## What an app syncs, in Rivet Manager's list of apps

data-bookmarks-label = ブックマークを同期
data-bookmarks-what = ブックマークとグループ、サーバー上のスタートページ。
data-calendars-label = カレンダーを同期
data-calendars-what = Rivet CalendarのBurrow Bubbleアカウントのカレンダー。
data-vaults-label = 保管庫を同期
data-vaults-what = Rivet Notesの設定で個別のスイッチがオンになっている各保管庫。

## Pairing this computer

field-server = サーバー
field-pairing-code = ペアリングコード
field-this-computer = このコンピューター
button-pairing = ペアリングしています…
button-pair = ペアリング
error-not-paired = このコンピューターはBurrow Bubbleサーバーとペアリングされていません。
error-unknown-here = そのアドレスのサーバーはこのコンピューターを認識していないため、別のサーバーです。アドレスを確認してください。

## Changing the server's address and forgetting it

address-plain = このアドレスは暗号化されていません。スマートフォンアプリと通知にはhttpsのアドレスが必要です。
moved = サーバーは現在{ $server }で応答しています。
button-checking = 確認しています…
button-use-new = 新しいアドレスを使う
moved-done = このコンピューターは{ $server }を使うようになりました。各アプリは次回の同期から新しいアドレスを使います。
button-change-address-open = アドレスを変更…
field-new-address = 新しいアドレス
address-hint = 移転したサーバー用です。このコンピューターのペアリングは維持され、何も再送信されません。
button-change-address = アドレスを変更
button-forget-this = このサーバーを削除…
forget-title = このサーバーを削除
forget-line = このコンピューターは{ $server }との同期をやめます。すでにあるデータも、サーバー上のコピーもそのまま残ります。
button-forgetting = 削除しています…
button-forget-server = サーバーを削除
pair-again-offer = 代わりにそのサーバーを使うには、このコンピューターをそのサーバーとペアリングしてください。その後、このコンピューターは{ $server }を使わなくなります。
button-pair-again = このアドレスで再ペアリング
pair-again-hint = コードを取得するには、{ $server }とペアリング済みのデバイスでそのサーバーを開き、Preferences、Devices、Pair a Deviceの順に選んでください。

## Pairing another device from this computer

button-pair-device = デバイスをペアリング…
button-making-code = コードを作成しています…
pair-kind = ペアリング:
kind-phone = スマートフォン
kind-computer = コンピューター
pair-kinds-hint = コンピューターはデバイスのペアリングと削除ができますが、スマートフォンはできません。
pair-code-hint = 新しいデバイスで{ $server }を開き、このコードを入力してください。1回だけ、2分間有効です。
button-done = 完了
error-no-code = サーバーからコードが返されませんでした。もう一度お試しください。

## AI access

hidden-from-ai = AIから非表示
ai-allow = AIプロバイダーにデータへのアクセスを許可
ai-allow-hint = Rivetと、許可したAIエージェントは、ここでオンにしたものだけを読み取ります。
ai-can-read = AIが読み取り可
ai-memories = Rivetは常にここで自分の記憶を読み取ります。AIエージェントは読み取りません。
