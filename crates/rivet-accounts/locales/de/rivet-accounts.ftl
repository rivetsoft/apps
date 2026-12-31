# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The apps that use an account, by their short names (Rivet Mail is "Mail")

app-mail = Mail
app-calendar = Kalender
app-contacts = Kontakte
apps-list = { $rest } und { $last }

## The Online Accounts page

section-accounts = Konten
accounts-none = Noch keine Konten. Füge hier oder in Mail, Kalender oder Kontakte eines hinzu, dann können die Rivetsoft-Apps es nutzen.
button-remove = Entfernen…
button-reconnect = Neu verbinden
button-new-password = Neues Passwort…
button-add-account = Konto hinzufügen…
link-help = Hilfe zu Konten
host-other = Andere
account-line = { $used ->
    [none] Noch von keiner App genutzt
   *[some] Genutzt von { $apps }
}, { $how ->
    [own] meldet sich mit deiner eigenen App an
    [rivet] meldet sich mit Rivets App an
   *[password] App-Passwort
}
said-reconnected = { $user } ist wieder verbunden.
error-no-email = { $provider } hat nicht gesagt, bei welchem Konto du angemeldet bist, deshalb wurde es nicht gespeichert.
said-added = { $user } hinzugefügt.

## The page's second card: the person's own Google and Microsoft apps (OAuth clients they made)

section-own-apps = Deine eigenen Apps
button-forget = Vergessen
tip-forget = Damit angemeldete Konten funktionieren weiter.
own-app-not-set-up = Nicht eingerichtet
own-apps-hint = Richte eine ein, wenn du ein Konto mit „Eigene App“ hinzufügst.

## Removing an account and a new password

remove-title = { $user } entfernen?
remove-unused = Noch nutzt keine App es. Bei { $provider } ändert sich nichts.
remove-used = { $count ->
    [one] { $apps } hört auf, es zu nutzen, und entfernt, was davon auf diesem Computer liegt.
   *[other] { $apps } hören auf, es zu nutzen, und entfernen, was davon auf diesem Computer liegt.
} Bei { $provider } ändert sich nichts.
remove-button = Konto entfernen
said-removed = { $user } entfernt.
error-remove = { $user } konnte nicht entfernt werden. { $error }
password-title = Neues Passwort für { $user }
password-save = Passwort speichern
field-app-password = App-Passwort
said-password-saved = Das neue Passwort für { $user } wurde gespeichert.

## The Add Account setup

setup-title = Konto hinzufügen
setup-title-provider = { $provider }-Konto hinzufügen
setup-waiting = Schließ die Anmeldung in deinem Browser ab.
button-stop = Stoppen
button-back = Zurück
setup-already = Schon auf diesem Computer
button-use = Nutzen
setup-add-another = Weiteres hinzufügen
button-other-server = Anderer Server
route-quick = Schnellanmeldung
route-own = Eigene App
route-app-password = App-Passwort
hint-app-password = Nutze ein App-Passwort von { $provider }, nicht dein normales Passwort.
link-make-app-password = App-Passwort erstellen
hint-quick-google = Rivets eigene Google-App: auf 100 Personen begrenzt, und Google zeigt vorher eine Warnung.
hint-quick-microsoft = Dein Browser öffnet sich, damit du dich bei Microsoft anmeldest.
field-client-id = Client-ID
field-client-secret = Client-Secret
field-accounts = Konten
hint-own-app = Deine eigene { $provider }-App wird einmal für die Rivetsoft-Apps eingerichtet.
link-own-app = So erstellst du eine { $provider }-App
hint-two-step = Erfordert die Bestätigung in zwei Schritten in deinem Google-Konto.
hint-microsoft-browser = Microsoft-Konten melden sich über den Browser an. Outlook.com nimmt keine Passwörter von Mail-Apps an.
hint-google-mail-only = Google nimmt App-Passwörter nur für Mail an.
field-use-for = Nutzen für
field-address = Adresse
field-server = Server
field-user-name = Benutzername
field-password = Passwort
check-server-settings = Servereinstellungen
field-incoming = Eingang (IMAP)
field-outgoing = Ausgang (SMTP)
field-port = Port
security-none = Keine
hint-your-address = Deine Adresse
field-calendars = Kalender
hint-optional-dav = Optional: dav.example.org
name-dav-server = Server für Kalender und Kontakte
hint-keyring = Das Passwort wird in deinem Schlüsselbund aufbewahrt.
button-adding = Wird hinzugefügt…
button-add = Konto hinzufügen
button-signing-in = Anmeldung läuft…
button-sign-in = Anmelden
audience-any = Privat und Arbeit oder Schule
audience-personal = Nur privat
audience-work = Nur Arbeit oder Schule
