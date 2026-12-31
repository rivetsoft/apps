### The accounts interface every Rivet app shares (crates/rivet-accounts, its ui feature): the
### Online Accounts page in Rivet Manager's Settings and Rivet Shell's Settings, and the Add
### Account setup Rivet Mail, Rivet Calendar and Rivet Contacts show when they add an account.
### Provider names (Google, Microsoft, iCloud, Yahoo, Fastmail, AOL), Outlook.com, IMAP, SMTP,
### TLS and STARTTLS are names and stay as they are.

## The apps that use an account, by their short names (Rivet Mail is "Mail")

# The app Rivet Mail, without "Rivet". Shown on checkboxes and in lists like "Mail and Calendar".
app-mail = Mail
# The app Rivet Calendar, without "Rivet".
app-calendar = Calendar
# The app Rivet Contacts, without "Rivet".
app-contacts = Contacts
# Joins the apps that use an account into a list: "Mail, Calendar and Contacts". $rest is the
# names before the last already joined with ", " ("Mail, Calendar"), $last the last one.
apps-list = { $rest } and { $last }

## The Online Accounts page

# The card that lists every account on this computer.
section-accounts = Accounts
# Shown in the Accounts card when there are no accounts yet. Mail, Calendar and Contacts are the apps.
accounts-none = No accounts yet. Add one here or in Mail, Calendar or Contacts, and Rivetsoft's apps can use it.
# Button on an account's row; it asks before removing.
button-remove = Remove…
# Button on a browser sign-in account's row: signs in to it again.
button-reconnect = Reconnect
# Button on a password account's row: asks for its new app password.
button-new-password = New Password…
# Button under the accounts: opens the Add Account setup.
button-add-account = Add Account…
# A link that opens the accounts help page in the browser.
link-help = Help with Accounts
# The tag on an account that isn't at one of the known providers but at a server of its own.
host-other = Other
# An account's second line. $used is "none" when no app uses it yet, else "some"; $apps the apps
# using it ("Mail and Calendar", from apps-list) and $count how many, for languages whose verb
# follows the number (English's has one form). $how is how it signs in:
# "own" (in the browser, with the person's own Google or Microsoft app), "rivet" (in the browser,
# with Rivet's app) or "password" (an app password).
account-line = { $used ->
    [none] Not used by an app yet
   *[some] { $count ->
       *[other] Used by { $apps }
    }
}, { $how ->
    [own] signs in with your own app
    [rivet] signs in with Rivet's app
   *[password] app password
}
# Shown after Reconnect worked. $user is the account's address.
said-reconnected = { $user } is connected again.
# An error after signing in, when the provider didn't give the account's address. $provider is
# Google or Microsoft.
error-no-email = { $provider } didn't say which account was signed in to, so it wasn't kept.
# Shown after an account was added. $user is its address.
said-added = Added { $user }.

## The page's second card: the person's own Google and Microsoft apps (OAuth clients they made)

# The card's title.
section-own-apps = Your own apps
# Button beside an own app's client ID: forgets it.
button-forget = Forget
# Tooltip on Forget.
tip-forget = Accounts signed in with it keep working.
# Shown beside Google or Microsoft when no own app is set up for it.
own-app-not-set-up = Not set up
# The hint under the card. "Your Own App" is the name of a way to sign in in the Add Account
# setup (route-own); use the same words.
own-apps-hint = Set one up when you add an account with Your Own App.

## Removing an account and a new password

# The question's title. $user is the account's address.
remove-title = Remove { $user }?
# The question's body when no app uses the account. $provider is where the account is (Google, iCloud…).
remove-unused = No app uses it yet. Nothing changes at { $provider }.
# The question's body. $apps are the apps using the account ("Mail and Calendar", from apps-list),
# $count how many there are, which picks the branch, $provider where the account is (Google,
# iCloud…).
remove-used = { $count ->
    [one] { $apps } stops using it and removes what it keeps of it on this computer.
   *[other] { $apps } stop using it and remove what they keep of it on this computer.
} Nothing changes at { $provider }.
# The question's button that removes the account.
remove-button = Remove Account
# Shown after removing. $user is the account's address.
said-removed = Removed { $user }.
# Shown when removing failed. $user is the account's address, $error the system's own words.
error-remove = Couldn't remove { $user }. { $error }
# The title of the window that asks for a new app password. $user is the account's address.
password-title = New Password for { $user }
# Its button.
password-save = Save Password
# A field's label: the password made for one app in the account's security settings.
field-app-password = App password
# Shown after the new password was checked and saved. $user is the account's address.
said-password-saved = Saved the new password for { $user }.

## The Add Account setup

# The setup window's title before a provider is chosen.
setup-title = Add an Account
# The setup window's title once a provider is chosen: "Add a Google Account", "Add an iCloud
# Account". $provider is the provider's name; $article is "an" or "a" for English, which other
# languages can leave out.
setup-title-provider = { $article ->
    [an] Add an { $provider } Account
   *[a] Add a { $provider } Account
}
# Shown while the browser is open to sign in.
setup-waiting = Finish signing in with your browser.
# Button that stops waiting for the browser.
button-stop = Stop
# Button that goes back to the list of providers.
button-back = Back
# A small heading over accounts another app already added.
setup-already = Already on this computer
# Button beside an account already on this computer: uses it in this app.
button-use = Use
# A small heading over the providers, after the accounts already here.
setup-add-another = Add another
# Button among the providers (Google, iCloud…) for any other mail, calendar or contacts server.
button-other-server = Other Server
# The ways into a Google or Microsoft account, as a segmented control. Quick Sign-In uses
# Rivet's own app in the browser.
route-quick = Quick Sign-In
# Signing in with an app the person made in Google's or Microsoft's console.
route-own = Your Own App
# Signing in with an app password.
route-app-password = App Password
# The hint under the password fields. $provider is iCloud, Yahoo, Fastmail or AOL.
hint-app-password = Use an app password from { $provider }, not your usual one.
# A link to the provider's page where app passwords are made.
link-make-app-password = Make an App Password
# The hint for Quick Sign-In with Google: Rivet's Google app is unverified, so Google warns first.
# "Rivet's own Google app" names the option; after the colon come its two limits. A full sentence
# is fine if your language needs one.
hint-quick-google = Rivet's own Google app: limited to 100 people, and Google shows a warning first.
hint-quick-microsoft = Your browser opens to sign in with Microsoft.
# A field's label: the OAuth client ID of the person's own app.
field-client-id = Client ID
# A field's label: the OAuth client secret of the person's own app.
field-client-secret = Client secret
# A field's label for a Microsoft app: which kinds of Microsoft account it lets in (audience-*).
field-accounts = Accounts
# $provider is Google or Microsoft.
hint-own-app = Your own { $provider } app is set up once for Rivetsoft's apps.
# A link to the help page on making the app. $provider is Google or Microsoft.
link-own-app = How to Make a { $provider } App
hint-two-step = Needs 2-Step Verification on your Google Account.
hint-microsoft-browser = Microsoft accounts sign in through the browser. Outlook.com doesn't take passwords from mail apps.
hint-google-mail-only = Google takes app passwords for mail only.
# A label before the checkboxes Mail, Calendar and Contacts: which apps the account is for.
field-use-for = Use it for
# A field's label: an email address.
field-address = Address
# A field's label: a calendar and contacts server's address.
field-server = Server
field-user-name = User name
field-password = Password
# A checkbox that shows a mail server's settings.
check-server-settings = Server settings
# A row's label: the mail server mail is read from.
field-incoming = Incoming (IMAP)
# A row's label: the mail server mail is sent through.
field-outgoing = Outgoing (SMTP)
# A field's name for screen readers: the server's port number.
field-port = Port
# In the menu of a mail server's connection security, beside TLS and STARTTLS: no encryption.
security-none = None
# Placeholder in the mail user name field: when empty, the address is used.
hint-your-address = Your address
# A field's label: the server for calendars and contacts. Keep it short; the field is beside it.
field-calendars = Calendars
# Placeholder in that field. Keep dav.example.org as it is.
hint-optional-dav = Optional: dav.example.org
# That field's name for screen readers.
name-dav-server = Calendars and contacts server
hint-keyring = The password is kept in your keyring.
# The setup's main button while the account is checked and added.
button-adding = Adding…
# The setup's main button for an account with a password.
button-add = Add Account
# The setup's main button while the browser is open.
button-signing-in = Signing In…
# The setup's main button for signing in in the browser.
button-sign-in = Sign In
# Which Microsoft accounts the person's own app lets in, in a menu.
audience-any = Personal and work or school
audience-personal = Personal only
audience-work = Work or school only
