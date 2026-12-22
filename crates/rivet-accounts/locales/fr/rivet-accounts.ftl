# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The apps that use an account, by their short names (Rivet Mail is "Mail")

app-mail = Courrier
app-calendar = Calendrier
app-contacts = Contacts
apps-list = { $rest } et { $last }

## The Online Accounts page

section-accounts = Comptes
accounts-none = Aucun compte pour l’instant. Ajoutez-en un ici ou dans Courrier, Calendrier ou Contacts, et toutes les apps Rivet pourront l’utiliser.
button-remove = Supprimer…
button-reconnect = Reconnecter
button-new-password = Nouveau mot de passe…
button-add-account = Ajouter un compte…
link-help = Aide sur les comptes
host-other = Autre
account-line = { $used ->
    [none] Utilisé par aucune app pour l’instant
   *[some] Utilisé par { $apps }
}, { $how ->
    [own] se connecte avec votre propre app
    [rivet] se connecte avec l’app de Rivet
   *[password] mot de passe d’application
}
said-reconnected = { $user } est de nouveau connecté.
error-no-email = { $provider } n’a pas indiqué à quel compte vous vous êtes connecté, il n’a donc pas été conservé.
said-added = { $user } ajouté.

## The page’s second card: the person’s own Google and Microsoft apps (OAuth clients they made)

section-own-apps = Vos propres apps
button-forget = Oublier
tip-forget = Les comptes connectés avec elle continuent de fonctionner.
own-app-not-set-up = Non configurée
own-apps-hint = Configurez-en une en ajoutant un compte avec « Votre propre app ».

## Removing an account and a new password

remove-title = Supprimer { $user } ?
remove-unused = Aucune app ne l’utilise encore. Rien ne change chez { $provider }.
remove-used = { $count ->
    [one] { $apps } cesse de l’utiliser et supprime ce qu’elle en garde sur cet ordinateur.
   *[other] { $apps } cessent de l’utiliser et suppriment ce qu’elles en gardent sur cet ordinateur.
} Rien ne change chez { $provider }.
remove-button = Supprimer le compte
said-removed = { $user } supprimé.
error-remove = Impossible de supprimer { $user }. { $error }
password-title = Nouveau mot de passe pour { $user }
password-save = Enregistrer le mot de passe
field-app-password = Mot de passe d’application
said-password-saved = Nouveau mot de passe enregistré pour { $user }.

## The Add Account setup

setup-title = Ajouter un compte
setup-title-provider = Ajouter un compte { $provider }
setup-waiting = Terminez la connexion dans votre navigateur.
button-stop = Arrêter
button-back = Retour
setup-already = Déjà sur cet ordinateur
button-use = Utiliser
setup-add-another = En ajouter un autre
button-other-server = Autre serveur
route-quick = Connexion rapide
route-own = Votre propre app
route-app-password = Mot de passe d’application
hint-app-password = Utilisez un mot de passe d’application de { $provider }, pas votre mot de passe habituel.
link-make-app-password = Créer un mot de passe d’application
hint-quick-google = L’app Google de Rivet : limitée à 100 personnes, et Google affiche d’abord un avertissement.
hint-quick-microsoft = Votre navigateur s’ouvre pour vous connecter avec Microsoft.
field-client-id = ID client
field-client-secret = Secret client
field-accounts = Comptes
hint-own-app = Votre propre app { $provider } se configure une seule fois pour toutes les apps Rivet.
link-own-app = Créer une app { $provider }
hint-two-step = Nécessite la validation en deux étapes sur votre compte Google.
hint-microsoft-browser = Les comptes Microsoft se connectent dans le navigateur. Outlook.com n’accepte pas les mots de passe des apps de messagerie.
hint-google-mail-only = Google n’accepte les mots de passe d’application que pour le courrier.
field-use-for = Utiliser pour
field-address = Adresse
field-server = Serveur
field-user-name = Nom d’utilisateur
field-password = Mot de passe
check-server-settings = Paramètres du serveur
field-incoming = Entrant (IMAP)
field-outgoing = Sortant (SMTP)
field-port = Port
security-none = Aucune
hint-your-address = Votre adresse
field-calendars = Calendriers
hint-optional-dav = Facultatif : dav.example.org
name-dav-server = Serveur de calendriers et de contacts
hint-keyring = Le mot de passe est conservé dans votre trousseau.
button-adding = Ajout…
button-add = Ajouter le compte
button-signing-in = Connexion…
button-sign-in = Se connecter
audience-any = Personnels et professionnels ou scolaires
audience-personal = Personnels uniquement
audience-work = Professionnels ou scolaires uniquement
