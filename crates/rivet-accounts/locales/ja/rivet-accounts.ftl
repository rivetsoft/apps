# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The apps that use an account, by their short names (Rivet Mail is "Mail")

app-mail = Mail
app-calendar = Calendar
app-contacts = Contacts
apps-list = { $rest }、{ $last }

## The Online Accounts page

section-accounts = アカウント
accounts-none = アカウントはまだありません。ここかMail、Calendar、Contactsで追加すると、Rivetsoftのアプリで使えます。
button-remove = 削除…
button-reconnect = 再接続
button-new-password = 新しいパスワード…
button-add-account = アカウントを追加…
link-help = アカウントのヘルプ
host-other = その他
account-line = { $used ->
    [none] まだどのアプリも使っていません
   *[some] { $apps }で使用中
}、{ $how ->
    [own] 自分のアプリでサインイン
    [rivet] Rivetのアプリでサインイン
   *[password] アプリパスワード
}
said-reconnected = { $user }に再接続しました。
error-no-email = { $provider }がサインインしたアカウントを示さなかったため、保存しませんでした。
said-added = { $user }を追加しました。

## The page's second card: the person's own Google and Microsoft apps (OAuth clients they made)

section-own-apps = 自分のアプリ
button-forget = 削除
tip-forget = このアプリでサインインしたアカウントは引き続き使えます。
own-app-not-set-up = 未設定
own-apps-hint = 「自分のアプリ」でアカウントを追加するときに設定します。

## Removing an account and a new password

remove-title = { $user }を削除しますか？
remove-unused = このアカウントを使っているアプリはまだありません。{ $provider }側では何も変わりません。
remove-used = { $apps }はこのアカウントの使用をやめ、このコンピューターに保存しているデータを削除します。{ $provider }側では何も変わりません。
remove-button = アカウントを削除
said-removed = { $user }を削除しました。
error-remove = { $user }を削除できませんでした。{ $error }
password-title = { $user }の新しいパスワード
password-save = パスワードを保存
field-app-password = アプリパスワード
said-password-saved = { $user }の新しいパスワードを保存しました。

## The Add Account setup

setup-title = アカウントを追加
setup-title-provider = { $provider }アカウントを追加
setup-waiting = ブラウザーでサインインを完了してください。
button-stop = 中止
button-back = 戻る
setup-already = このコンピューターに追加済み
button-use = 使う
setup-add-another = 別のアカウントを追加
button-other-server = その他のサーバー
route-quick = クイックサインイン
route-own = 自分のアプリ
route-app-password = アプリパスワード
hint-app-password = 通常のパスワードではなく、{ $provider }のアプリパスワードを使ってください。
link-make-app-password = アプリパスワードを作成
hint-quick-google = Rivet独自のGoogleアプリを使います。利用は100人までで、最初にGoogleが警告を表示します。
hint-quick-microsoft = ブラウザーが開き、Microsoftでサインインします。
field-client-id = クライアントID
field-client-secret = クライアントシークレット
field-accounts = アカウント
hint-own-app = 自分の{ $provider }アプリは、一度設定すればRivetsoftのアプリで使えます。
link-own-app = { $provider }アプリの作り方
hint-two-step = Googleアカウントで2段階認証プロセスが必要です。
hint-microsoft-browser = Microsoftアカウントはブラウザーでサインインします。Outlook.comはメールアプリからのパスワードを受け付けません。
hint-google-mail-only = Googleのアプリパスワードはメールにのみ使えます。
field-use-for = 使用するアプリ
field-address = アドレス
field-server = サーバー
field-user-name = ユーザー名
field-password = パスワード
check-server-settings = サーバー設定
field-incoming = 受信 (IMAP)
field-outgoing = 送信 (SMTP)
field-port = ポート
security-none = なし
hint-your-address = メールアドレス
field-calendars = カレンダー
hint-optional-dav = 省略可: dav.example.org
name-dav-server = カレンダーと連絡先のサーバー
hint-keyring = パスワードはキーリングに保存されます。
button-adding = 追加しています…
button-add = アカウントを追加
button-signing-in = サインインしています…
button-sign-in = サインイン
audience-any = 個人用と職場または学校
audience-personal = 個人用のみ
audience-work = 職場または学校のみ
