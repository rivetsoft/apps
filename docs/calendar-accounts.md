# Calendar and mail accounts: Rivet's client IDs

> **Moved.** How people connect Google, Microsoft, iCloud, Yahoo, Fastmail, AOL and other accounts, make their own Google or Microsoft app, and which scopes each app asks for is now in [accounts.md](accounts.md), set up once in Rivet Manager → Accounts (or any Rivet app) and shared by Mail, Calendar, Contacts and Riveting. This page keeps only how a build gets Rivet's own client IDs (`keys.env` and the release secrets); its Google and Microsoft registration steps below are superseded by accounts.md.

Rivet Calendar and Rivet Mail sign in to Google and Microsoft with OAuth 2.0 for desktop programs
(RFC 8252): the browser opens the provider's sign-in page, comes back to a port on
`127.0.0.1` (`localhost` for Microsoft), and the code it brings is swapped for tokens with PKCE.
The code is in `crates/rivet-accounts/src/oauth.rs`, shared by both apps.

Rivet signs in as its own registered app. Its client IDs aren't in the source; a release build
is given them when it's compiled:

```sh
RIVET_GOOGLE_CLIENT_ID=… RIVET_GOOGLE_CLIENT_SECRET=… RIVET_MICROSOFT_CLIENT_ID=… \
  cargo build --release -p rivet-calendar -p rivet-mail
```

Or put them in `keys.env` at the top of the workspace, as `NAME=value` lines with those
names (`GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET`, or `clientID` and `clientSecret`, are read
as Google's too); `crates/rivet-accounts/build.rs`
reads it when the environment doesn't set them. **Never commit `keys.env`.** After adding it
for the first time, `touch crates/rivet-accounts/build.rs` so the next build reads it.

Release and edge builds on GitHub Actions get Google's client from the repository secrets
`RIVET_GOOGLE_CLIENT_ID` and `RIVET_GOOGLE_CLIENT_SECRET`, and only on a push or a run by hand
from this repository, never on a pull request. `RIVET_MICROSOFT_CLIENT_ID` stays unset until
Rivet has a Microsoft client. An unset or empty one still means the build has none.

A build without them still works: the Add Account dialog then asks for the person's own client
ID. Anyone can also choose their own in a build that has Rivet's ("Sign in with my own client
ID"). The steps below are the same for Rivet's registration and for someone's own.

Client IDs of desktop apps aren't secret: anyone can read them out of the program. Google's
desktop "client secret" isn't either (Google says so for installed apps). PKCE is what stops a
caught code being used by anyone else.

## Google

1. In the Google Cloud console, make a project (or pick one).
2. APIs & Services, Library: turn on the **Google Calendar API** and the **CalDAV API**.
   Rivet lists calendars with the first and syncs their events with the second.
3. OAuth consent screen (Google Auth Platform, Branding and Audience): the app's name, support
   address and logo. Audience: External.
4. Data Access: add the scopes `https://www.googleapis.com/auth/calendar` (Calendar) and
   `https://mail.google.com/`, `openid` and `email` (Mail). Mail reads and sends over IMAP and
   SMTP, which take only the full `https://mail.google.com/` scope; the Gmail API isn't used.
5. Clients: Create client, type **Desktop app**. Keep the client ID and client secret.
   A desktop client accepts the loopback address on any port, so there's no redirect address
   to enter.
6. While the app is in Testing, only the test users listed can sign in, and their sign-ins run
   out after 7 days. The calendar scope is a sensitive one, so publishing it for everyone means
   Google's verification (a privacy policy, the home page on a verified domain, a video of the
   sign-in). Someone using their own client for themselves can leave it in Testing with
   themselves as the test user, or publish it unverified and click through the warning.
7. **Mail's scope is a restricted one**, a step above sensitive. Publishing it for everyone needs
   the same verification plus a security assessment of the app (CASA, done by an assessor Google
   approves, paid by the app's owner and renewed every year). Until then the app can stay in
   Testing for up to 100 listed test users, whose sign-ins run out after 7 days, or be used
   unverified, where Google caps it at 100 people in total. Asking for Calendar and Mail in one
   client means the whole client goes through the restricted review; a second client for Mail
   alone keeps Calendar's review separate.

## Microsoft

1. In the Microsoft Entra admin center (or Azure portal), App registrations, New registration.
2. Supported account types: **Accounts in any organizational directory and personal Microsoft
   accounts** (so Outlook.com and work accounts both sign in). Someone registering for one
   organisation only can pick that instead, but Rivet signs in through `common`, so personal
   accounts need the first.
3. Redirect URI: platform **Public client/native (mobile & desktop)**, address
   `http://localhost`. Entra lets a desktop app come back to it on any port.
4. Authentication: **Allow public client flows**: Yes. There's no client secret: Rivet is a
   public client and uses PKCE.
5. API permissions, Microsoft Graph, Delegated: `Calendars.ReadWrite`, `User.Read`,
   `offline_access` (Calendar), and `IMAP.AccessAsUser.All`, `SMTP.Send`, `openid` and `email`
   (Mail; Rivet asks for the first two under `https://outlook.office.com/`). None needs an administrator's consent for a personal account; a work
   organisation may require one anyway.
6. Keep the Application (client) ID. A publisher domain and verification (Microsoft Partner
   Network) take the "unverified" mark off the consent screen. There's no paid review for the
   mail permissions, but many work organizations only let people consent to apps from verified
   publishers, so publisher verification matters more for Mail. An organization can also have
   IMAP or SMTP sign-in turned off for its people, which only its administrator can change.

## Signing in from the web app

Rivet's own clients are desktop apps. Google's comes back to `127.0.0.1` on any port, and
Microsoft's to `http://localhost` on any port. Neither lists a server's address, so a sign-in
started on Burrow Bubble's web page cannot use them. Move the account from Rivet Calendar on a
paired computer instead.

A person's own client can, if it is a web application and its redirect address is exactly
`https://SERVER/api/v1/calendar/accounts/signed-in` (or `http://`, matching how they open the
server). The Calendar page shows that address. Google also needs the client secret.

## What Rivet keeps

- Each app's accounts: `~/.config/rivet-calendar/accounts` and `~/.config/rivet-mail/accounts`
  (provider, the address it signed in as, and a client ID of the person's own).
- The sign-in, shared by both apps, in `~/.config/rivet-accounts/sign-ins`: the provider, the
  address, the client, the scopes it was given and which apps use it. Its refresh token is in the
  keyring (`service=rivet-accounts sign-in=ID kind=token`), with a client secret of the person's
  own beside it (`kind=client-secret`). Signing in to an account from the second app adds that
  app's scopes to the same grant, so the person has one sign-in per account.
- Calendar accounts signed in to before the sign-ins were shared keep their own refresh token
  (`service=rivet-calendar account=ID kind=token`) and go on using it.
- Access tokens are kept only in memory and asked for again as they run out. Microsoft gives a
  new refresh token with each; the new one replaces the old.
- Removing an account lets go of its sign-in; when no app uses it any more, its tokens are
  cleared from the keyring.
