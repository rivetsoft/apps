# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-ftp --help and what the commands print. Keep the commands, options, NAME, ADDRESS, KEY, FOLDER, TEXT and COMMAND as they are.

help =
    Rivet FTP : copiez des fichiers vers et depuis des serveurs en SFTP, FTP et FTPS, côte à côte

    Utilisation :
      rivet-ftp                          Ouvre la fenêtre
      rivet-ftp open NAME                Ouvre la fenêtre et se connecte
      rivet-ftp list                     Affiche les connexions enregistrées
      rivet-ftp add NAME ADDRESS [options]
                                         Enregistre une connexion, par exemple
                                           rivet-ftp add "Work site" sftp://me@example.com/var/www
          --key KEY                      Clé SSH pour se connecter : un nom de
                                         rivet-ftp keys (id_ed25519) ou un fichier
          --local FOLDER                 Dossier à ouvrir sur cet ordinateur
          --note TEXT                    Une note pour vous
          --category NAME                Un groupe pour elle dans la barre latérale
          --replace                      Remplace une connexion du même nom
          --implicit                     FTPS avec TLS dès le départ (port 990)
          --active                       Mode FTP actif : le serveur se reconnecte à vous
      rivet-ftp remove NAME              Oublie une connexion
      rivet-ftp show NAME                Tout ce qui est enregistré sur une connexion
      rivet-ftp url NAME                 Son adresse, pour d’autres programmes
      rivet-ftp ssh NAME [COMMAND...]    Se connecte avec ssh, dans le dossier distant enregistré
                                         (ou y exécute COMMAND)
      rivet-ftp sftp NAME                Y ouvre la ligne de commande sftp
      rivet-ftp keys                     Vos clés SSH, et les connexions qui les utilisent
      rivet-ftp shell-plugin             Fonctionne comme le module FTP de Rivet Shell (le shell le lance)
      rivet-ftp mcp                      Servir ses outils aux assistants IA, sur l’entrée et la sortie standard
      rivet-ftp --install-desktop-entry  Ajoute Rivet FTP au lanceur d’applications (pour cet utilisateur)
      rivet-ftp ssh-config               Comment joindre les connexions enregistrées par leur nom
                                         depuis ssh, scp, rsync et git

      ssh et sftp acceptent --print pour afficher la commande au lieu de l’exécuter.
      NAME peut être le nom ou sa forme ssh courte ("Work site" ou work-site).

    Les adresses ressemblent à sftp://utilisateur@serveur:port/dossier, ftp://… ou ftps://… ;
    utilisateur@serveur seul signifie SFTP. Les mots de passe ne sont jamais enregistrés dans le fichier
    des connexions (~/.config/rivet-ftp/connections.conf) ; les connexions SSH utilisent vos clés ou l’agent ssh.
cli-added = { $path } ajouté
error-no-program = impossible de trouver ce programme : { $error }
error-write = impossible d’écrire { $path } : { $error }
error-window = impossible d’ouvrir la fenêtre : { $error }
cli-cant-save = impossible d’enregistrer { $path } : { $error }
cli-removed = « { $name } » supprimée.
cli-which = quelle connexion ? (rivet-ftp { $command } NAME)
cli-one-name = rivet-ftp { $command } prend un seul nom ; mettez les noms avec des espaces entre guillemets
cli-sftp-no-command = sftp ne prend pas de commande ; utilisez rivet-ftp ssh NAME COMMAND
cli-cant-start = impossible de lancer { $command } : { $error }
cli-ssh-config-kept = { $count ->
    [one] Rivet FTP tient une configuration ssh avec votre { $count } connexion SFTP dans
   *[other] Rivet FTP tient une configuration ssh avec vos { $count } connexions SFTP dans
}
cli-ssh-config-add = Pour les joindre par leur nom depuis ssh, scp, rsync et git, ajoutez cette ligne en haut de ~/.ssh/config :
cli-ssh-config-example = Ensuite, par exemple :  { $command }
cli-unknown-command = commande inconnue « { $command } » (voir rivet-ftp --help)
cli-needs-value = { $option } a besoin d’une valeur
cli-unknown-option = option inconnue { $option }
cli-add-usage = utilisation : rivet-ftp add NAME ADDRESS (par exemple : rivet-ftp add "Work site" sftp://me@example.com/var/www)
cli-key-sftp = --key est pour les connexions SFTP (SSH)
cli-implicit-ftps = --implicit est réservé aux connexions FTPS
cli-active-ftp = --active est réservé aux connexions FTP et FTPS
cli-no-key-file = aucun fichier de clé { $path } (voir rivet-ftp keys)
cli-saved = « { $name } » enregistrée ({ $address }).
cli-log-in-with = Connectez-vous avec :  { $command }
cli-no-keys = Aucune clé SSH dans { $folder }. Créez-en une dans Rivet FTP (Préférences, Clés SSH) ou avec ssh-keygen.
cli-col-key = CLÉ
cli-col-type = TYPE
cli-col-passphrase = PHRASE SECRÈTE
cli-col-agent = AGENT
cli-col-used-by = UTILISÉE PAR
cli-yes = oui
cli-no = non
cli-none-saved = Aucune connexion enregistrée pour l’instant. Ajoutez-en une avec :
cli-col-name = NOM
cli-col-address = ADRESSE
cli-show-address = Adresse
cli-show-type = Type
cli-show-server = Serveur
cli-show-server-port = { $server }  (port { $port })
cli-show-user = Utilisateur
cli-show-key = Clé SSH
cli-show-remote = Distant
cli-show-local = Local
cli-show-category = Catégorie
cli-show-note = Note
cli-show-tls = Chiffrement
cli-show-mode = Mode
cli-show-from-terminal = Depuis un terminal : { $command }   (ou { $alias } avec la ligne Include ; voir rivet-ftp ssh-config)
cli-not-found-none = aucune connexion nommée « { $name } » (aucune enregistrée pour l’instant)
cli-not-found = aucune connexion nommée « { $name } » ; enregistrées : { $saved }

## The window: the two panes, the saved connections beside them and the transfers under them. "This computer" is the person's own computer; "the server" is the one connected to.

side-connections = Connexions
side-empty = Aucune connexion enregistrée
side-empty-line = Ajoutez-en une avec le bouton +
tip-new-connection = Nouvelle connexion
cat-collapse = Replier
cat-expand = Déplier
cat-new-here = Nouvelle connexion ici…
cat-rename = Renommer la catégorie…
cat-name =
    { $name }, { $count ->
        [one] { $count } connexion
       *[other] { $count } connexions
    }
cat-tip-open = Cliquez pour replier · clic droit pour plus
cat-tip-closed = Cliquez pour ouvrir · clic droit pour plus
conn-connect = Se connecter
conn-connect-tab = Se connecter dans un nouvel onglet
conn-edit = Modifier…
conn-copy-ssh = Copier la commande SSH
conn-move = Déplacer vers la catégorie
conn-category-none = Aucune
conn-new-category = Nouvelle catégorie…
conn-remove = Retirer
conn-tip-server = Serveur
conn-tip-type = Type
conn-tip-type-port = { $kind }, port { $port }
conn-tip-key = Clé SSH
conn-tip-remote = Dossier du serveur
conn-tip-local = Dossier local
pane-local = Cet ordinateur
pane-server = Serveur
state-connecting = Connexion…
state-connected = Connecté
state-not-connected = Non connecté
state-at = { $state } : { $address }
tip-refresh = Recharger
tip-up = Remonter d’un dossier
filter-local = Filtrer ce dossier
filter-server = Filtrer le dossier du serveur
column-name = Nom
column-size = Taille
column-modified = Modifié
pane-not-connected-line = Choisissez une connexion enregistrée, ou saisissez une adresse ci-dessus
pane-cant-open = Impossible d’ouvrir ce dossier
pane-no-match = Aucun résultat
pane-empty = Ce dossier est vide
pane-local-name = Fichiers sur cet ordinateur
pane-server-name = Fichiers sur le serveur
drop-upload = Déposez pour envoyer
drop-download = Déposez pour télécharger
pane-items = { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}
pane-selected = { $selected ->
    [one] { $selected } sur { $count } sélectionné
   *[other] { $selected } sur { $count } sélectionnés
}
send-upload = Envoyer
send-download = Télécharger
tip-connect-first = Connectez-vous d’abord à un serveur
tip-select-first = Sélectionnez d’abord des fichiers
path-name = Chemin
path-type = Saisir un chemin
crumb-home = Dossier personnel
crumb-file-system = Système de fichiers
kind-folder = Dossier
items = { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}
date-recent = { $day }/{ $month } { $time }
date-old = { $day }/{ $month }/{ $year }
date-full = { $date }, { $time }

## Right-clicking files.

item-open = Ouvrir
item-open-with = Ouvrir avec
item-no-apps = Aucune application pour ce type de fichier
item-upload-one = Envoyer « { $name } »
item-upload-many = { $count ->
    [one] Envoyer { $count } élément
   *[other] Envoyer { $count } éléments
}
item-download-one = Télécharger « { $name } »
item-download-many = { $count ->
    [one] Télécharger { $count } élément
   *[other] Télécharger { $count } éléments
}
item-properties = Propriétés
item-new-folder = Créer un dossier…
item-reload = Recharger
item-select-all = Tout sélectionner

## The transfers under the panes.

status-transfers = Transferts
status-editing = Modification
status-editing-files = { $count ->
    [one] { $count } fichier, réenregistré sur le serveur
   *[other] { $count } fichiers, réenregistrés sur le serveur
}
queue-title = Transferts
queue-to-go = { $count ->
    [one] { $count } restant
   *[other] { $count } restants
}
queue-done = { $count ->
    [one] { $count } terminé
   *[other] { $count } terminés
}
queue-failed = { $count ->
    [one] { $count } échoué
   *[other] { $count } échoués
}
queue-clear = Effacer les terminés
queue-retry-failed = Réessayer les échecs
queue-empty = Aucun transfert pour l’instant
queue-empty-line = Glissez des fichiers d’un volet à l’autre, ou utilisez Envoyer et Télécharger
job-done = Terminé
job-took = { $what } en { $time }
job-speed = { $speed }/s
job-of = { $got } sur { $total }
job-left = { $time } restant
job-uploading = Envoi · { $time }
job-downloading = Téléchargement · { $time }
job-waiting = En attente
job-to = vers { $folder }
job-from-to =
    De { $from }
    Vers { $to }
job-upload-name = Envoi de { $name }, { $status }
job-download-name = Téléchargement de { $name }, { $status }
job-retry = Réessayer
job-retry-elsewhere = Connectez-vous à { $server } pour réessayer
job-remove = Retirer de la liste
job-disconnected = Déconnecté
time-under-second = moins d’une seconde
time-s = { $s } s
time-min-s = { $min } min { $s } s
time-h-min = { $h } h { $min } min

## The toolbar and the tabs.

toolbar-name = Barre d’outils
toolbar-customize = Personnaliser la barre d’outils…
toolbar-reset = Réinitialiser la barre d’outils
quick-tip = Se connecter sans enregistrer
quick-tip-keys = Se connecter sans enregistrer ({ $keys } pour saisir une adresse)
quick-hint = utilisateur@serveur  ou  sftp://utilisateur@serveur:port/dossier
quick-name = Adresse à laquelle se connecter
tip-disconnect = Déconnecter
tip-connections = Connexions enregistrées
tip-transfers = Transferts
tip-hidden = Afficher les fichiers cachés
tip-up-active = Remonter d’un dossier dans le volet actif
tip-reload-active = Recharger le volet actif
tip-home = Votre dossier personnel
tip-server-home = Le dossier personnel du serveur
tip-new-folder = Nouveau dossier dans le volet actif
tip-upload = Envoyer la sélection
tip-download = Télécharger la sélection
tip-edit = Ouvrir le fichier du serveur dans un éditeur
tip-new-tab = Nouvel onglet
tab-connecting = Connexion à { $address }
tab-asking = En attente de votre réponse : ouvrez l’onglet
tab-waiting = { $count ->
    [one] { $count } transfert en cours
   *[other] { $count } transferts en cours
}

## The menu bar.

menu-file = Fichier
menu-edit = Édition
menu-view = Affichage
menu-go = Aller
menu-transfer = Transfert
menu-help = Aide
menu-button = Menu
menu-connect-to = Se connecter à
menu-close-tab = Fermer l’onglet
menu-close-tab-disconnect = Fermer l’onglet (déconnecter)
menu-sort = Trier les éléments
menu-sort-name = Par nom
menu-sort-size = Par taille
menu-sort-modified = Par date de modification

## The connection editor.

form-new-title = Nouvelle connexion
form-edit-title = Modifier la connexion
form-line = Enregistrée pour cette fenêtre et pour rivet-ftp dans un terminal
form-name = Nom
form-name-hint = Site du travail
form-category = Catégorie
form-categories = Catégories utilisées
form-server = Serveur
form-type = Type
form-sftp-tip = Fichiers par SSH : vos clés et l’agent ssh
form-ftps-tip = FTP sur TLS (chiffré)
form-ftp-tip = FTP simple (rien n’est chiffré)
form-tls = Chiffrement
form-tls-explicit = Explicite
form-tls-explicit-tip = Lance TLS après la connexion (AUTH TLS), en général sur le port 21
form-tls-implicit = Implicite
form-tls-implicit-tip = TLS dès le départ, en général sur le port 990
form-mode = Mode
form-mode-passive = Passif
form-mode-passive-tip = Cet ordinateur ouvre chaque connexion de données, ce qui passe la plupart des routeurs
form-mode-active = Actif
form-mode-active-tip = Le serveur se reconnecte à cet ordinateur pour les données
form-address = Adresse
form-port-hint = Port { $port }
form-user = Utilisateur
form-user-hint = Votre nom d’utilisateur là-bas
form-key = Clé SSH
form-key-auto = Automatique : agent ssh et clés habituelles
form-key-other = Autre fichier
form-key-other-pick = Autre fichier…
form-key-passphrase = phrase secrète
form-key-new = Nouvelle clé…
form-password = Mot de passe
form-password-saved = Enregistré dans votre trousseau
form-forget = Oublier
form-forget-tip = Retirer le mot de passe et la phrase secrète enregistrés
form-password-hint = Demandé à la connexion
form-folders = Dossiers
form-remote = Sur le serveur
form-remote-hint = Votre dossier personnel là-bas
form-local = Sur cet ordinateur
form-local-hint = Votre dossier personnel
form-sftp-line = Se connecte avec vos clés SSH ou l’agent ssh, comme le fait ssh.
form-save-connect = Enregistrer et se connecter
form-save = Enregistrer
form-no-name = Donnez un nom à la connexion.
form-no-address = Saisissez l’adresse du serveur.
form-bad-port = « { $port } » n’est pas un numéro de port.
form-exists = Il existe déjà une connexion nommée « { $name } ».
field-name = Nom
field-category = Catégorie
field-address = Adresse
field-port = Port
field-user = Utilisateur
field-key = Fichier de clé SSH
field-remote = Dossier sur le serveur
field-local = Dossier sur cet ordinateur
field-file-name = Nom de fichier
field-comment = Commentaire
field-password = Mot de passe
field-text = Texte

## Making an SSH key.

key-title = Nouvelle clé SSH
key-line = Enregistrée dans ~/.ssh, créée par ssh-keygen
key-file-name = Nom de fichier
key-ed25519-tip = Petite, rapide et sûre : le choix habituel
key-rsa-tip = Pour les anciens serveurs qui ne connaissent pas Ed25519
key-comment = Commentaire
key-passphrase = Phrase secrète
key-passphrase-hint = Facultative, recommandée
key-repeat = Répétez-la
key-passphrase-line = Une phrase secrète protège la clé si quelqu’un la copie.
key-create = Créer la clé
key-different = Les deux phrases secrètes sont différentes.

## Asking for a password, Properties and the other questions.

ask-password = Mot de passe pour { $target }
ask-passphrase = Phrase secrète de la clé { $key }
ask-passphrase-hint = Phrase secrète de la clé
ask-line = Pour vous connecter à { $name }
ask-wrong = Cela n’a pas fonctionné. Réessayez.
ask-remember = La mémoriser dans le trousseau
ask-no-keyring = Installez secret-tool (libsecret) pour garder les mots de passe dans votre trousseau.
info-kind-local = { $kind }, sur cet ordinateur
info-kind-server = { $kind }, sur le serveur
info-size-bytes = { $size } ({ $bytes } octets)
info-where = Emplacement
info-owner = Propriétaire
info-owner-group = { $owner } (groupe { $group })
info-permissions = Permissions
perm-read = Lire
perm-write = Écrire
perm-open = Ouvrir
perm-run = Exécuter
perm-owner = Propriétaire
perm-group = Groupe
perm-everyone = Tout le monde
perm-recursive = Aussi pour tout ce qu’il contient
perm-recursive-line = Les dossiers à l’intérieur reçoivent aussi Ouvrir là où ils peuvent être lus, pour rester utilisables.
apply = Appliquer
close = Fermer
cancel = Annuler
create = Créer
rename = Renommer
delete = Supprimer
clash-one-server = « { $name } » est déjà sur le serveur
clash-one-local = « { $name } » est déjà sur cet ordinateur
clash-many-server = { $count ->
    [one] { $count } élément est déjà sur le serveur
   *[other] { $count } éléments sont déjà sur le serveur
}
clash-many-local = { $count ->
    [one] { $count } élément est déjà sur cet ordinateur
   *[other] { $count } éléments sont déjà sur cet ordinateur
}
clash-line = Comparez-les, puis choisissez quoi faire.
clash-from-local = Depuis cet ordinateur
clash-from-server = Depuis le serveur
clash-on-server = Sur le serveur
clash-on-local = Sur cet ordinateur
clash-newer = Plus récent
clash-same = Même taille et même heure : sans doute le même fichier.
clash-same-time = Même heure, taille différente.
clash-replace = Remplacer
clash-replace-all = Tout remplacer
clash-replace-older = Remplacer les plus anciens
clash-replace-older-tip = Remplacer seulement ce qui est plus ancien que ce que vous envoyez
clash-skip = Ignorer ceux-ci
clash-keep = Garder les leurs
ask-new-folder = Nouveau dossier
ask-folder-name = Nom du dossier
ask-rename = Renommer
ask-new-name = Nouveau nom
ask-delete-one = Supprimer « { $name } » du serveur ?
ask-delete-many = { $count ->
    [one] Supprimer { $count } élément du serveur ?
   *[other] Supprimer { $count } éléments du serveur ?
}
ask-delete-line = C’est irréversible, et les dossiers partent avec tout leur contenu.
ask-new-category = Nouvelle catégorie
ask-category-for = Pour { $name }
ask-category-hint = Clients, Labo maison, …
ask-rename-category = Renommer la catégorie
ask-rename-category-line = Laissée vide, ses connexions en sortent.
ask-category-name = Nom de la catégorie
ask-conflict = « { $name } » a changé sur le serveur
ask-conflict-yes = Remplacer la copie du serveur
ask-conflict-line = Quelqu’un l’a modifié depuis que vous l’avez ouvert.
ask-conflict-no = Pas maintenant

## Editing server files in a desktop app.

edit-editing = Modification
edit-tip =
    { $path } sur { $server }
    Copie : { $copy }
edit-in-app = dans { $app } · { $server }
edit-stop = Arrêter
edit-stop-tip = Arrêter d’envoyer les enregistrements au serveur et supprimer la copie
edit-opening = Ouverture
edit-saving = Enregistrement sur le serveur
edit-open-tip = Le rouvrir dans l’éditeur
edit-saved-at = Enregistré sur le serveur à { $time }
edit-saves-go = Les enregistrements vont sur le serveur
edit-paused-dirty = Des modifications attendent : reconnectez-vous pour les enregistrer
edit-paused = Reconnectez-vous pour enregistrer les modifications
edit-try-again = Réessayer
edit-not-saved = Non enregistré
edit-cant-download = Impossible de le télécharger : { $error }
edit-cant-open = Impossible d’ouvrir { $app } : { $error }
edit-cant-save = Impossible d’enregistrer sur le serveur : { $error }
edit-cant-check = Impossible de vérifier la copie du serveur : { $error }
edit-disconnected = Déconnecté avant l’ouverture
preview-open-with = Ouvrir avec { $app }
preview-edit-in = Modifier dans { $app }

## The status bar.

said-copied-command = Copié : { $command }
said-copied = { $text } copié
said-copied-key = Clé publique de { $name } copiée
said-removed = « { $name } » retirée.
said-saved = « { $name } » enregistrée.
said-saved-no-password = « { $name } » enregistrée, mais pas son mot de passe : { $error }
said-made-key = Clé { $name } créée.
said-cant-save = Impossible d’enregistrer : { $error }
said-no-folder = Le dossier { $path } n’existe pas
said-cant-open-it = Impossible de l’ouvrir : { $error }
said-no-connection = Aucune connexion enregistrée nommée « { $name } ».
said-connecting = Connexion à { $target }…
said-connected = Connecté à { $target }.
said-connected-no-keyring = Connecté, mais impossible de l’enregistrer dans le trousseau : { $error }
said-disconnected = Déconnecté de { $name }.
said-cant-delete = Impossible de supprimer « { $name } » : { $error }
said-that-failed = Échec : { $error }
said-cant-read = Impossible de lire ce dossier. Appuyez sur F5 pour réessayer.
said-connect-first = Connectez-vous d’abord à un serveur.
said-skipped = { $count ->
    [one] { $count } élément déjà présent ignoré.
   *[other] { $count } éléments déjà présents ignorés.
}
said-bad-folder-name = Un nom de dossier ne peut pas être vide ni contenir /.
said-cant-make-folder = Impossible de créer le dossier : { $error }
said-made-folder = Dossier « { $name } » créé.
said-exists = « { $name } » existe déjà à cet endroit.
said-cant-rename = Impossible de renommer : { $error }
said-renamed = Renommé en « { $name } ».
said-deleted-one = « { $name } » supprimé.
said-deleted-many = { $count ->
    [one] { $count } élément supprimé.
   *[other] { $count } éléments supprimés.
}
said-deleting = Suppression de « { $name } »…
said-permissions = Permissions de « { $name } » modifiées.
said-cant-permissions = Impossible de modifier les permissions : { $error }
said-no-editor = Aucune application n’ouvre « { $name } ». Choisissez-en une avec Ouvrir avec, ou définissez un éditeur dans les Préférences.
said-cant-make-copy = Impossible de créer un dossier pour la copie : { $error }
said-opening = Ouverture de { $name }…
said-editing = Modification de { $name } dans { $app }. Les enregistrements retournent sur le serveur.
said-saved-edit = { $name } enregistré sur le serveur.
said-no-preview = Aucun aperçu pour « { $name } ».
said-cant-make-preview = Impossible de créer un dossier pour l’aperçu : { $error }
said-cant-open-window = Impossible d’ouvrir une fenêtre : { $error }
said-cant-open-terminal = Impossible d’ouvrir un terminal : { $error }
said-cert-not-trusted = Pas de connexion : le certificat de { $server } n’est pas approuvé.

## Preferences.

page-toolbar = Menu et barre d’outils
page-transfers = Transferts
page-connections = Connexions
page-keys = Clés SSH
prefs-appearance-about = Le style, les couleurs et la taille du texte, et ce que montre la fenêtre
prefs-toolbar-about = L’affichage de la barre de menus, et les boutons de la barre d’outils
prefs-transfers-about = Ce qui se passe quand vous envoyez, modifiez ou supprimez des fichiers
prefs-connections-about = Vos serveurs enregistrés, et comment les joindre depuis un terminal
prefs-keys-about = Les clés avec lesquelles vous vous connectez aux serveurs
prefs-keyboard-about = Cliquez sur une ligne pour changer ses touches
about-line = Transférez des fichiers vers et depuis vos serveurs, côte à côte.
prefs-window = Fenêtre
prefs-show-sidebar = Connexions enregistrées à côté des volets
prefs-show-queue = Transferts sous les volets
prefs-show-hidden = Fichiers cachés
prefs-menubar = Barre de menus
prefs-show-menubar = Afficher la barre de menus
prefs-menubar-hint = Masquée, ses menus passent dans le bouton de menu de la barre d’outils (Ctrl+M).
prefs-toolbar = Barre d’outils
prefs-toolbar-hint = Les boutons avant Connexion rapide se placent à sa gauche, les autres à sa droite.
prefs-sending = Envoi de fichiers
prefs-on-exists = S’il est déjà là
prefs-ask = Demander
prefs-skip = Ignorer
prefs-double-click = Double-clic sur un fichier
prefs-double-click-sends = L’envoie de l’autre côté
prefs-double-click-selects = Le sélectionne seulement
prefs-speed = Limite de vitesse
prefs-speed-name = Limite de vitesse en Kbit/s
prefs-speed-off = Désactivée
prefs-speed-hint = 0 laisse les transferts illimités ; une limite s’applique aux nouvelles connexions.
prefs-clear-finished = Retirer de la liste les transferts terminés
prefs-editing = Modifier les fichiers du serveur
prefs-editor = Les ouvrir avec
prefs-editor-default = L’application par défaut de chaque type
prefs-editor-hint = Ouvrez un fichier du serveur avec F4, et chaque enregistrement retourne sur le serveur.
prefs-deleting = Suppression
prefs-confirm-delete = Demander avant de supprimer des fichiers sur le serveur
prefs-delete-hint = Les fichiers supprimés sur un serveur ne peuvent pas être récupérés.
prefs-local = Cet ordinateur
prefs-start-in = Démarrer dans
prefs-start-last = Là où vous vous étiez arrêté
prefs-start-hint = Une connexion enregistrée avec son propre dossier local s’ouvre toujours là.
prefs-saved = Connexions enregistrées
prefs-saved-none = Aucune pour l’instant.
prefs-saved-key = clé { $key }
prefs-saved-usual-keys = clés habituelles
prefs-terminal = Depuis un terminal
prefs-terminal-ssh = Se connecter avec ssh
prefs-terminal-include = Utiliser ssh, scp, rsync et git tels quels
prefs-terminal-hint = Placez la ligne Include en haut de ~/.ssh/config.
prefs-kept = Où elles sont gardées
prefs-kept-hint = Du texte brut que vous seul pouvez lire, sans aucun mot de passe.
prefs-copy = Copier
prefs-copy-tip = Copier dans le presse-papiers
prefs-keys = Vos clés
prefs-keys-looking = Recherche dans ~/.ssh…
prefs-keys-none = Vous n’avez pas encore de clé SSH.
prefs-keys-none-hint = Une clé vous connecte aux serveurs sans mot de passe.
prefs-key-passphrase = Phrase secrète
prefs-key-no-passphrase = Sans phrase secrète
prefs-key-agent = Dans l’agent ssh
prefs-key-unused = Utilisée par aucune connexion enregistrée
prefs-key-used = Utilisée par { $names }
prefs-key-copy = Copier la clé publique
prefs-key-copy-tip = Sans risque à partager : collez-la dans la liste des clés d’un serveur
prefs-key-add = Ajouter au serveur
prefs-key-add-line = Ouvre un terminal : connectez-vous une fois avec votre mot de passe
prefs-key-add-off = Enregistrez d’abord une connexion SFTP
prefs-keys-again = Chercher à nouveau
prefs-keys-again-tip = Relire ~/.ssh
prefs-keys-how = Comment les clés sont utilisées
prefs-keys-how-1 = Choisissez une clé dans les réglages de chaque connexion ; sans clé, ssh essaie ses clés habituelles.
prefs-keys-how-2 = Rivet FTP n’envoie jamais une clé privée nulle part.

## The actions keys can do: in the menus, Quick Actions and on the Keyboard page. Menu items are Title Case in English; use your language's convention.

action-new_folder = Créer un dossier…
action-preview = Aperçu
action-open_in_editor = Ouvrir dans l’éditeur
action-new_connection = Nouvelle connexion…
action-quick_connect = Connexion rapide
action-edit_connection = Modifier la connexion…
action-disconnect = Déconnecter
action-copy_location = Copier l’emplacement
action-rename = Renommer…
action-delete = Supprimer du serveur…
action-hidden_files = Afficher les fichiers cachés
action-sidebar = Connexions enregistrées
action-transfers = Transferts
action-sort_name = Trier par nom
action-sort_size = Trier par taille
action-sort_modified = Trier par date de modification
action-sort_reversed = Ordre inversé
action-home = Dossier personnel
action-server_home = Dossier personnel du serveur
action-location = Emplacement…
action-other_pane = Autre volet
action-upload = Envoyer
action-download = Télécharger
action-clear_finished = Effacer les terminés
action-about = À propos de Rivet FTP

## Cards on the Keyboard page, named after the menus.

group-transfer = Transfert
group-help = Aide

## Keyboard page: keys that can't be changed.

key-move-through-the-list = Parcourir la liste
keys-up-down = Haut / Bas
key-extend-the-selection = Étendre la sélection
keys-shift-up-down = Shift+Haut / Bas
key-open-a-folder-or-send-a-file-across = Ouvrir un dossier, ou envoyer un fichier de l’autre côté

## The toolbar's buttons, as Preferences lists them on the Menu and Toolbar page.

toolbar-menu = Menu (quand la barre de menus est masquée)
toolbar-connections = Connexions enregistrées
toolbar-new-connection = Nouvelle connexion
toolbar-quick-connect = Connexion rapide
toolbar-disconnect = Déconnecter
toolbar-up = Monter
toolbar-refresh = Recharger
toolbar-home = Dossier personnel
toolbar-server-home = Dossier personnel du serveur
toolbar-new-folder = Nouveau dossier
toolbar-upload = Envoyer
toolbar-download = Télécharger
toolbar-edit = Ouvrir dans l’éditeur
toolbar-properties = Propriétés
toolbar-show-hidden = Afficher les fichiers cachés
toolbar-transfers = Transferts
toolbar-preferences = Préférences
toolbar-separator = Séparateur
error-settings = impossible d’enregistrer les réglages : { $error }

## Why a connection to the server failed or ended.

sftp-refused-login = Le serveur a refusé la connexion. Vérifiez le nom d’utilisateur, le mot de passe ou la clé, et que la clé a été ajoutée au serveur (Préférences, Clés SSH, Ajouter au serveur).
sftp-host-changed = L’identité du serveur a changé depuis votre dernière connexion, donc Rivet FTP s’est arrêté. Si vous vous y attendiez, retirez l’ancienne entrée de ~/.ssh/known_hosts.
sftp-no-server = Serveur introuvable. Vérifiez l’adresse.
sftp-refused = Le serveur a refusé la connexion. Vérifiez l’adresse et le port.
sftp-timed-out = Le serveur n’a pas répondu à temps.
sftp-closed = La connexion s’est fermée.
sftp-cant-start = impossible de lancer sftp ({ $error }) ; OpenSSH est-il installé ?
sftp-no-details = impossible de lire les détails du fichier
sftp-name-newline = SFTP n’accepte pas un nom contenant un saut de ligne. Renommez-le, puis réessayez.

## Rivet Shell's FTP plugin: the panel item's menu and tooltip.

shell-none-yet = Aucune connexion pour l’instant : ajoutez-en une dans Rivet FTP
shell-open = Ouvrir Rivet FTP
shell-no-connections = Aucune connexion
shell-connections = { $count ->
    [one] { $count } connexion
   *[other] { $count } connexions
}

ftp-refused-login = Le serveur a refusé la connexion : { $error }
ftp-wants-password = Le serveur demande un mot de passe.
ftp-no-tls = Le serveur a refusé de chiffrer la connexion : { $error }
ftp-tls-untrusted = Impossible de faire confiance au certificat du serveur : { $error }
ftp-tls-failed = Impossible d’établir une connexion sécurisée : { $error }
ftp-no-authorities = Cet ordinateur n’a aucune autorité de certification. Installez ca-certificates.
ftp-not-ftp = Le serveur n’a pas répondu comme un serveur FTP.
ftp-data = Impossible de transférer les données : { $error }
ftp-short = Le transfert s’est arrêté trop tôt : { $got } octets sur { $total } sont arrivés.
ftp-bad-name = FTP ne peut pas envoyer un nom contenant un saut de ligne.
ftp-too-deep = Ces dossiers sont trop imbriqués pour être suivis.

cert-ask = Faire confiance au certificat de { $server } ?
cert-ask-line = Aucune autorité ne s’en porte garante : vérifiez son empreinte auprès de la personne qui gère le serveur.
cert-fingerprint = Empreinte (SHA-256)
cert-trust = Faire confiance et se connecter
cert-dont-connect = Ne pas se connecter
cert-changed = Le certificat de { $server } a changé
cert-changed-line = Quelqu’un pourrait écouter. Ne faites confiance au nouveau que si la personne qui gère le serveur l’a changé.
cert-before = Approuvé avant
cert-now = Maintenant
cert-trust-new = Faire confiance au nouveau

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
tool-list_connections = Lister les connexions enregistrées
tool-list_connections-about = Voir les serveurs enregistrés dans Rivet FTP, avec le nom, l’adresse, le type et les dossiers de chacun.
tool-list_folder = Lister un dossier sur un serveur
tool-list_folder-about = Voir ce que contient un dossier d’un serveur enregistré, avec les tailles et les dates.
tool-download = Télécharger depuis un serveur
tool-download-about = Copie un fichier ou un dossier d’un serveur enregistré vers cet ordinateur.
tool-upload = Envoyer vers un serveur
tool-upload-about = Copie des fichiers ou dossiers de cet ordinateur vers un serveur enregistré, où d’autres peuvent les voir.
tool-open_connection = Ouvrir une connexion
tool-open_connection-about = Ouvrir une connexion enregistrée dans la fenêtre de Rivet FTP, pour que la personne s’en serve.
