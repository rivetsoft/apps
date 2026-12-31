# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The apps that use an account, by their short names (Rivet Mail is "Mail")

app-mail = 邮件
app-calendar = 日历
app-contacts = 联系人
apps-list = { $rest }和{ $last }

## The Online Accounts page

section-accounts = 账户
accounts-none = 还没有账户。在此处或在邮件、日历、联系人中添加一个，Rivetsoft 应用都能使用。
button-remove = 移除…
button-reconnect = 重新连接
button-new-password = 新密码…
button-add-account = 添加账户…
link-help = 账户帮助
host-other = 其他
account-line = { $used ->
    [none] 尚未被应用使用
   *[some] 由{ $apps }使用
}，{ $how ->
    [own] 用你自己的应用登录
    [rivet] 用 Rivet 的应用登录
   *[password] 应用专用密码
}
said-reconnected = { $user } 已重新连接。
error-no-email = { $provider } 没有告知登录的是哪个账户，因此未保留。
said-added = 已添加 { $user }。

## The page's second card: the person's own Google and Microsoft apps (OAuth clients they made)

section-own-apps = 你自己的应用
button-forget = 忘记
tip-forget = 用它登录的账户仍可继续使用。
own-app-not-set-up = 未设置
own-apps-hint = 使用“你自己的应用”添加账户时进行设置。

## Removing an account and a new password

remove-title = 移除 { $user }？
remove-unused = 还没有应用使用它。{ $provider } 上的内容不会改变。
remove-used = { $apps }将停止使用它，并删除在这台电脑上保存的相关数据。{ $provider } 上的内容不会改变。
remove-button = 移除账户
said-removed = 已移除 { $user }。
error-remove = 无法移除 { $user }。{ $error }
password-title = { $user } 的新密码
password-save = 保存密码
field-app-password = 应用专用密码
said-password-saved = 已保存 { $user } 的新密码。

## The Add Account setup

setup-title = 添加账户
setup-title-provider = { $article ->
    [an] 添加 { $provider } 账户
   *[a] 添加 { $provider } 账户
}
setup-waiting = 请在浏览器中完成登录。
button-stop = 停止
button-back = 返回
setup-already = 已在这台电脑上
button-use = 使用
setup-add-another = 添加其他账户
button-other-server = 其他服务器
route-quick = 快速登录
route-own = 你自己的应用
route-app-password = 应用专用密码
hint-app-password = 请使用 { $provider } 的应用专用密码，而不是平时的密码。
link-make-app-password = 创建应用专用密码
hint-quick-google = Rivet 自己的 Google 应用：限 100 人使用，Google 会先显示警告。
hint-quick-microsoft = 浏览器会打开，用 Microsoft 登录。
field-client-id = 客户端 ID
field-client-secret = 客户端密钥
field-accounts = 账户
hint-own-app = 你自己的 { $provider } 应用只需设置一次，Rivetsoft 应用通用。
link-own-app = 如何创建 { $provider } 应用
hint-two-step = 需要在 Google 账户上开启两步验证。
hint-microsoft-browser = Microsoft 账户通过浏览器登录。Outlook.com 不接受邮件应用的密码。
hint-google-mail-only = Google 的应用专用密码仅可用于邮件。
field-use-for = 用于
field-address = 地址
field-server = 服务器
field-user-name = 用户名
field-password = 密码
check-server-settings = 服务器设置
field-incoming = 收件 (IMAP)
field-outgoing = 发件 (SMTP)
field-port = 端口
security-none = 无
hint-your-address = 你的地址
field-calendars = 日历
hint-optional-dav = 可选：dav.example.org
name-dav-server = 日历和联系人服务器
hint-keyring = 密码保存在你的密钥环中。
button-adding = 正在添加…
button-add = 添加账户
button-signing-in = 正在登录…
button-sign-in = 登录
audience-any = 个人账户及工作或学校账户
audience-personal = 仅限个人账户
audience-work = 仅限工作或学校账户
