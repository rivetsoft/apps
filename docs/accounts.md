# Connect your accounts

Add your account once in Rivet Manager → Online Accounts (or in another of Rivetsoft's apps), and Rivetsoft's apps can use it.

This is the people's guide, also on the site at [rivetsoft.org/docs/accounts](https://rivetsoft.org/docs/accounts/), which the setup's **Help with Accounts** link opens. The code is [`crates/rivet-accounts`](../crates/rivet-accounts); [Where it is in the code](#where-it-is-in-the-code) maps each part.

There are three ways in, and they all lead to the same list:

- **Rivet Manager:** Settings, Online Accounts.
- **Rivet Shell:** Settings, Online Accounts, in the Account group beside System User.
- **Any app that uses accounts:** the account setup in Rivet Mail, Rivet Calendar, Rivet Contacts and Riveting.

Most providers take an app password and you're done in a minute. Google and Microsoft want a little more paperwork, and most of this page is that paperwork.

## Which way to pick

| Provider | Mail | Calendar | Contacts |
| --- | --- | --- | --- |
| Gmail and Google | App password, or a sign-in | Sign-in: Quick Sign-In or Your Own App | Sign-in: Quick Sign-In or Your Own App |
| iCloud | App password | App password | App password |
| Yahoo | App password | App password | Not offered |
| Fastmail | App password | App password | App password |
| AOL | App password | Not offered | Not offered |
| Outlook.com and Microsoft | Sign-in: Your Own App | Sign-in: Your Own App | Sign-in: Your Own App |
| Any other server | Password (IMAP and SMTP) | Password (CalDAV) | Password (CardDAV) |

Riveting reads Google Calendar for your Rivets, so it uses a Google sign-in.

Why the gaps:

- **Google takes app passwords for Gmail only.** Google no longer lets other apps sign in with your Google password, only with an app password or a sign-in. But Google's calendar and contacts servers take only a sign-in: "The CalDAV server refuses to authenticate a request unless it arrives over HTTPS with OAuth 2.0 authentication of a Google Account", and for contacts, "Google does not support any other authentication method". So an app password works in Rivet Mail, and Calendar and Contacts need a sign-in.
- **Microsoft takes no passwords at all.** Outlook.com, Hotmail and Live stopped taking passwords from other apps on September 16, 2024. Every Microsoft account signs in through the browser.
- **Yahoo has no documented contacts server**, so Rivet doesn't offer Yahoo in Contacts. AOL's app passwords are for mail apps, so Rivet offers AOL in Mail only.

## Add an account

Open the account setup from any of the three places above. It's called **Add an Account**.

1. If you've already added the account somewhere else, it's under **Already on this computer**. Click its **Use**. A Google or Microsoft sign-in that doesn't reach this app yet opens your browser once, to add this app to the same sign-in.
2. Otherwise, pick the provider under **Add another**: **Google**, **Microsoft**, **iCloud**, **Yahoo**, **Fastmail**, **AOL** or **Other Server**. An app shows only the providers it can use, and Rivet Calendar adds **Burrow Bubble**, for [your own server](https://rivetsoft.org/docs/burrow-bubble/).
3. Fill in what it asks for, below, and click **Add Account** or **Sign In**.

Rivet checks an app password with the server before it keeps it, so a typo tells you right away.

On the Online Accounts page, **Add Account…** opens the same setup. For Google and Microsoft it also asks **Use it for**: tick **Mail**, **Calendar** and **Contacts**, and one sign-in in the browser covers all of them.

### Google

Google has up to three choices across the top:

- **Quick Sign-In:** Rivet's own Google app. It's limited to 100 people, and Google shows a warning before you sign in. See [Why isn't Rivet's own sign-in enough?](#why-isnt-rivets-own-sign-in-enough) Builds without Rivet's app don't show it.
- **Your Own App:** paste your app's **Client ID** and **Client secret**. Paste the text of the JSON file Google gives you into **Client ID**, and both fields fill in. You set it up once, and every Rivet app uses it. See [Make your own Google app](#make-your-own-google-app).
- **App Password:** Mail only. Enter your Gmail **Address** and the **App password**. It needs 2-Step Verification on your Google Account. See [Gmail app passwords](#gmail).

### Microsoft

- **Quick Sign-In:** only in builds that have Rivet's own Microsoft app. The current releases don't have one yet.
- **Your Own App:** paste your app's **Client ID**, and set **Accounts** to match your registration: **Personal and work or school**, **Personal only** or **Work or school only**. See [Make your own Microsoft app](#make-your-own-microsoft-app).

Microsoft accounts sign in through the browser. Outlook.com doesn't take passwords from mail apps.

### iCloud, Yahoo, Fastmail and AOL

Enter your **Address** and an **App password**: one you made for Rivet at the provider, not your usual password. **Make an App Password** opens the provider's page for it. The steps for each are under [App passwords](#app-passwords).

### Other Server

- **In Rivet Mail:** your **Address** and **Password**. Rivet looks up the servers from your address. Tick **Server settings** to check or change them: **Incoming (IMAP)** and **Outgoing (SMTP)**, each with its port and **TLS**, **STARTTLS** or **None**.
- **In Rivet Calendar and Rivet Contacts:** the **Server** (your CalDAV or CardDAV address), **User name** and **Password**.
- **On the Online Accounts page:** the mail fields and both servers, and an optional **Calendars** server for calendars and contacts.

## App passwords

An app password is a separate password you make at your provider for one app. Rivet keeps it in your keyring, and you can delete it at the provider any time without changing your real password.

### Gmail

1. Turn on 2-Step Verification on your Google Account, if it isn't on.
2. Go to [myaccount.google.com/apppasswords](https://myaccount.google.com/apppasswords).
3. Give it a name, such as Rivet Mail, and create it.
4. Copy the 16-character code into **App password** in Rivet.

Google app passwords aren't available when your 2-Step Verification uses only security keys, or with Advanced Protection. They're revoked when you change your Google password, so make a new one then and enter it with **New Password…** on the Online Accounts page.

A Google app password works in Rivet Mail only. Calendar and Contacts need a sign-in.

### iCloud

1. Turn on two-factor authentication for your Apple Account, if it isn't on.
2. Sign in at [account.apple.com](https://account.apple.com/account/manage/section/security).
3. In **Sign-In and Security**, choose **App-Specific Passwords**, and make one.
4. Copy it into **App password** in Rivet.

You can have up to 25. All of them are revoked when you change your Apple Account password.

One app-specific password covers Mail (`imap.mail.me.com` and `smtp.mail.me.com`), Calendar (`caldav.icloud.com`) and Contacts (`contacts.icloud.com`).

### Yahoo

1. Go to Yahoo's [Account Security page](https://login.yahoo.com/account/security).
2. Under **External connections**, choose **Create app password**, and make one.
3. Copy it into **App password** in Rivet.

Not every Yahoo account can make app passwords. A Yahoo app password keeps working after you change your Yahoo password, until you delete it.

It covers Mail and Calendar (`https://caldav.calendar.yahoo.com`).

### Fastmail

1. In Fastmail, open **Settings**, **Privacy & Security**, **Connected apps & API tokens**.
2. Choose **Manage app passwords and access**, then **New app password**.
3. For access, choose **Mail, Contacts & Calendars**.
4. Copy it into **App password** in Rivet.

Fastmail's Basic plan has no IMAP, SMTP, CalDAV or CardDAV, so it can't connect to other apps. On other plans, Rivet uses `imap.fastmail.com` (993), `smtp.fastmail.com` (465), `https://caldav.fastmail.com/` and `https://carddav.fastmail.com/`.

### AOL

1. Follow AOL's [Create and manage an app password](https://help.aol.com/articles/Create-and-manage-app-password) steps.
2. Copy the password into **App password** in Rivet Mail.

## Make your own Google app

Your own Google app is a sign-in client in your own Google Cloud project. You make it once, paste it into **Your Own App**, and every Rivet app signs in with it.

### For you alone: Personal mode

Personal mode is the quickest, and the one to pick if you're the only person who'll sign in with it.

1. Sign in to Google with the account you'll use in Rivet, and go to [console.cloud.google.com/auth/overview/personal?clientType=desktop](https://console.cloud.google.com/auth/overview/personal?clientType=desktop). The address picks **Desktop app** for you.
2. Follow the steps. Google makes a project and a client in one go.
3. Copy the **Client ID** and **Client secret**, or choose **Download JSON**. Do it now: the secret is shown only once.
4. If Google says some APIs couldn't be turned on, turn them on in the API Library (see [Which APIs to turn on](#which-apis-to-turn-on)).
5. In Rivet, choose **Your Own App** and paste the Client ID and Client secret, or paste the whole text of the JSON file into **Client ID**.

A Personal mode app has no verification, no unverified-app warning, no 100-user cap and no 7-day expiry. The catch: only the Google Account that made it can sign in. Any other account gets a `client_user_mismatch` error, and a Personal mode app can't be switched to External or Internal later. For a family, make an External app instead.

### For a family: External and In production

1. In the [Google Cloud console](https://console.cloud.google.com/), make a project.
2. Turn on the APIs in [Which APIs to turn on](#which-apis-to-turn-on).
3. In **Google Auth Platform**, fill in **Branding** (the app's name and a support address), and set **Audience** to **External**.
4. Under **Audience**, publish the app, so its status is **In production**.
5. In **Clients**, choose **Create client**, with the type **Desktop app**. A desktop client takes the loopback address on any port, so there's no redirect address to enter.
6. Copy the Client ID and Client secret, or download the JSON, and paste them into **Your Own App** in Rivet. Each person in the family does this on their own computer.

Because your app isn't verified by Google, everyone who signs in with it sees **Google hasn't verified this app**. It's your own app, so click **Advanced**, then **Go to** followed by your app's name. An unverified app can sign in up to 100 new people in its lifetime, which is plenty for a family.

You could leave the app in **Testing** instead and list each person as a test user (up to 100). But in Testing, Google ends each sign-in 7 days after it was given, so everyone would have to click **Reconnect** every week. In production is less hassle.

### Which APIs to turn on

In the Google Cloud console's API Library, turn on what your Rivet apps use:

| App | APIs |
| --- | --- |
| Rivet Calendar | **Google Calendar API** (to list your calendars) and **CalDAV API** (to sync them) |
| Rivet Contacts | **People API** |
| Riveting | **Google Calendar API** |
| Rivet Mail | None. Mail uses IMAP and SMTP. |

## Make your own Microsoft app

A Microsoft app is a registration in Microsoft Entra. It needs a Microsoft Entra tenant: Microsoft's guide asks for an Azure account and links to making one for free, which is how someone with a personal Outlook.com account gets one.

1. Sign in to the [Microsoft Entra admin center](https://entra.microsoft.com/).
2. Go to **Entra ID**, **App registrations**, and choose **New registration**.
3. Give it a name, such as Rivet.
4. Under **Supported account types**, choose **Any Entra ID Tenant + Personal Microsoft accounts** for personal and work accounts, or **Personal accounts only** for Outlook.com, Hotmail and Live alone.
5. Under **Redirect URI**, choose the platform **Public client/native (mobile & desktop)** and enter `http://localhost`. Microsoft lets a desktop app come back to it on any port.
6. Choose **Register**.
7. In **Authentication**, set **Allow public client flows** to **Yes**, and save.
8. In **API permissions**, choose **Add a permission**, **Microsoft Graph**, **Delegated permissions**, and add the ones for the apps you use: `offline_access`, `openid`, `email`, `User.Read`, `Calendars.ReadWrite` (Calendar), `Contacts.ReadWrite` (Contacts), `IMAP.AccessAsUser.All` and `SMTP.Send` (Mail).
9. Copy the **Application (client) ID** from the registration's **Overview**.

There's no client secret: Rivet doesn't need one.

In Rivet, choose **Your Own App**, paste the Client ID, and set **Accounts** to match step 4:

| You chose in Entra | Accounts in Rivet |
| --- | --- |
| Any Entra ID Tenant + Personal Microsoft accounts | **Personal and work or school** |
| Personal accounts only | **Personal only** |

Pick **Work or school only** for a registration that takes only work or school accounts.

A personal-only registration has to sign in at Microsoft's address for personal accounts, and Rivet does that when you pick **Personal only**.

Signing in to IMAP and SMTP with Microsoft works for Outlook.com and Microsoft 365. A work or school organization can turn IMAP, SMTP or user consent off for its people, and only its administrator can turn them back on.

## What each app asks for

When you sign in, Google or Microsoft lists what the app asks to reach. These are the scopes, straight from Rivet's code:

| App | Google | Microsoft |
| --- | --- | --- |
| Rivet Mail | `openid email https://mail.google.com/` | `offline_access openid email https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send` |
| Rivet Calendar | `https://www.googleapis.com/auth/calendar` | `offline_access Calendars.ReadWrite User.Read` |
| Rivet Contacts | `openid email https://www.googleapis.com/auth/contacts` | `offline_access Contacts.ReadWrite User.Read` |
| Riveting | `openid email https://www.googleapis.com/auth/calendar.readonly` | `offline_access openid email Calendars.Read User.Read` |

Why each one:

- **Mail** reads and sends over IMAP and SMTP, and Gmail lets those in only with the full `https://mail.google.com/` scope. `openid email` tells Rivet which address you signed in as, which IMAP and SMTP need.
- **Calendar** reads and changes your events, so it asks for read and write.
- **Contacts** reads and changes your contacts. When Calendar or Mail already signed in to the account, Contacts adds its scope to that sign-in with one more consent, never a second sign-in.
- **Riveting** only reads your calendar, so your Rivets can see what's coming up.
- `offline_access` lets Rivet stay signed in to Microsoft without asking you again.

## Why isn't Rivet's own sign-in enough?

Because Google wants a paid security audit for it, and we haven't bought one.

Gmail's `https://mail.google.com/` scope is one Google calls restricted. Before an app with it can sign in anyone who asks, Google wants a verification and a yearly security assessment (CASA), paid for by the app's maker. Rivet isn't paying for those, so Rivet's own Google app, **Quick Sign-In**, shows Google's unverified-app warning and can sign in only 100 people in total. When those are used up, they're used up.

Your own app is just as private as ours would be:

- Rivet runs on your computer. The sign-in goes from your browser to Google or Microsoft and back to Rivet on your computer, over the loopback address with PKCE.
- Tokens, passwords and client secrets are kept in your desktop's keyring.
- Nothing passes through Rivetsoft.

A desktop app's client ID isn't really a secret, and neither is the "secret" Google gives a desktop app: anyone can read them out of the program. PKCE is what protects the sign-in.

## The Online Accounts page

Rivet Manager's and Rivet Shell's Online Accounts pages list every account on this computer, each with a line such as "Used by Mail and Calendar, signs in with your own app".

- **Reconnect** signs a Google or Microsoft account in again, when it stopped working or after a Testing app's 7 days.
- **New Password…** replaces an account's app password, after you changed your real one or made a new one.
- **Remove…** asks first, naming the apps that use the account. It removes the account for every app, and each app drops its copy of that account's mail, calendars or contacts on this computer. Nothing changes at the provider.
- **Add Account…** opens the account setup.

The **Your own apps** card shows the Client ID of your own Google app and your own Microsoft app. **Forget** stops using one for new sign-ins; accounts already signed in with it keep working.

## Where things are kept

| What | Where |
| --- | --- |
| Sign-ins (which account, which apps) | `~/.config/rivet-accounts/sign-ins` |
| Password accounts (address and servers) | `~/.config/rivet-accounts/passwords` |
| Your own apps' client IDs | `~/.config/rivet-accounts/clients` |
| Passwords, sign-in tokens and client secrets | Your desktop's keyring |

## Where it is in the code

| What | Where |
| --- | --- |
| The providers: address domains, where an app password is made, what it reaches, their servers | [`hosts.rs`](../crates/rivet-accounts/src/hosts.rs) |
| Your own Google or Microsoft app, one per provider | [`clients.rs`](../crates/rivet-accounts/src/clients.rs) |
| Password accounts | [`passwords.rs`](../crates/rivet-accounts/src/passwords.rs), checked with the server by [`verify.rs`](../crates/rivet-accounts/src/verify.rs) |
| Browser sign-ins, shared and grown between apps | [`signins.rs`](../crates/rivet-accounts/src/signins.rs) |
| The sign-in itself (loopback, PKCE) and each app's scopes (`Service::scope`) | [`oauth.rs`](../crates/rivet-accounts/src/oauth.rs) |
| Every account as one list, and removing one for every app | [`store.rs`](../crates/rivet-accounts/src/store.rs) |
| The Add an Account window | [`ui/setup.rs`](../crates/rivet-accounts/src/ui/setup.rs) |
| The Online Accounts page in Rivet Manager and Rivet Shell | [`ui/page.rs`](../crates/rivet-accounts/src/ui/page.rs) |

Rivet's own client IDs, for builds that have Quick Sign-In, and how a build gets them are in [calendar-accounts.md](calendar-accounts.md).

## Sources

Checked against the providers' pages on December 15, 2026.

- Google: [app passwords](https://support.google.com/accounts/answer/185833)
- Google: [the end of password sign-in for CalDAV, CardDAV, IMAP, SMTP and POP](https://support.google.com/a/answer/14114704)
- Google: [the CalDAV guide](https://developers.google.com/workspace/calendar/caldav/v2/guide)
- Google: [CardDAV](https://developers.google.com/people/carddav)
- Google: [quick setup for personal use](https://support.google.com/cloud/answer/15544987)
- Google: [Personal, publishing status and the user cap](https://support.google.com/cloud/answer/15549945)
- Google: [unverified apps](https://support.google.com/cloud/answer/7454865)
- Google: [OAuth for desktop apps](https://developers.google.com/identity/protocols/oauth2/native-app)
- Apple: [app-specific passwords](https://support.apple.com/en-us/102654)
- Apple: [iCloud Mail server settings](https://support.apple.com/en-us/102525)
- Yahoo: [app passwords](https://help.yahoo.com/kb/SLN15241.html)
- Yahoo: [Yahoo Calendar over CalDAV](https://help.yahoo.com/kb/SLN4707.html)
- AOL: [app passwords](https://help.aol.com/articles/Create-and-manage-app-password)
- Fastmail: [app passwords](https://www.fastmail.help/hc/en-us/articles/360058752854-App-passwords)
- Fastmail: [server names and ports](https://www.fastmail.help/hc/en-us/articles/1500000278342-Server-names-and-ports)
- Microsoft: [modern authentication for Outlook.com in other mail apps](https://support.microsoft.com/en-us/office/modern-authentication-methods-now-needed-to-continue-syncing-outlook-email-in-non-microsoft-email-apps-c5d65390-9676-4763-b41f-d7986499a90d)
- Microsoft: [OAuth for IMAP and SMTP](https://learn.microsoft.com/en-us/exchange/client-developer/legacy-protocols/how-to-authenticate-an-imap-pop-smtp-application-by-using-oauth)
- Microsoft: [registering an app in Microsoft Entra](https://learn.microsoft.com/en-us/entra/identity-platform/quickstart-register-app)
