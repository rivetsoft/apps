# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The window’s views, in the toolbar and the View menu.

view-apps = Apps
view-plugins = Extensions
view-doctor = Docteur
view-cloud = Burrow Bubble
view-settings = Réglages
view-switch = Affichage

## The menus. Buttons and menu items are Title Case in English.

menu-file = Fichier
menu-view = Affichage
menu-help = Aide
menu-button = Menu

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page.

action-check_for_updates = Rechercher des mises à jour
action-update_all = Tout mettre à jour
action-preferences = Réglages
action-introduction = Introduction
action-releases_page = Page des versions
action-about = À propos de Rivet Manager

## The Keyboard page: keys that can’t be changed, in the introduction tour.

group-introduction = Introduction
key-next-step = Étape suivante
key-step-back = Étape précédente
key-skip-it = Passer

## The toolbar and the status bar along the window’s bottom.

search-apps = Rechercher des apps
doctor-check-again = Vérifier à nouveau
status-looking = Recherche des apps Rivetsoft…
status-check-failed = Impossible de rechercher des mises à jour : { $error }
status-up-to-date = Tout est à jour
status-pick-apps = Choisissez les apps qui vous plaisent
status-updates-ready = { $count ->
    [one] { $count } mise à jour est prête
   *[other] { $count } mises à jour sont prêtes
}
status-checking = Vérification…
status-checked = Vérifié { $ago }

## The Apps view.

apps-looking = Examen de ce qui est installé…
filter-show = Afficher
filter-all = Toutes
filter-installed = Installées
filter-updates = Mises à jour
filter-updates-count = Mises à jour ({ $count })
apps-check-tip = Rechercher des mises à jour ({ $keys })
apps-update-all = Tout mettre à jour
apps-update = Mettre à jour
group-desktop = Bureau
group-installed = Installées
group-get-more = Plus d’apps
group-coming-soon = Bientôt
group-build = Compiler depuis les sources
group-utilities = Utilitaires
# What each utility is, under its name on its card.
utility-fetch = Cet ordinateur en un coup d’œil dans le terminal, à côté de la mascotte Rivet
utility-icons = Vos applis sur des tuiles d’icônes assorties, aux couleurs de votre bureau
utility-cursors = Thèmes de curseur Modern, Retro, Glass et Beige pour tout bureau
utility-build = Créer, lancer, vérifier, illustrer, empaqueter et publier des apps Rivetsoft
apps-no-match = Aucune app ne correspond à « { $query } »
apps-none-installed = Rien d’installé pour l’instant. Choisissez une app dans Toutes.
apps-desktop-elsewhere = Pour Softcore et Rivet Shell, utilisez les paquets du bureau Rivetsoft, Rivet Mixtape ou rivet-tui.

## An app’s card: its "…" menu.

card-remove-welcome = Supprimer Rivet Welcome
card-whats-new = Nouveautés
card-install-here = Installer sur cet ordinateur
card-allow-updates = Autoriser les mises à jour
card-keep-version = Garder cette version
card-remove = Supprimer…
card-more = Plus pour { $app }
card-action = { $action }, { $app }
card-icon = Icône de { $app }

## An app’s card: the tag after its name, when its version isn’t from the channel the person picked.

tag-edge = Edge
tag-alpha = Alpha
tag-stable = Stable

## An app’s card: the line under its description (left end), and the notes that replace it.

card-not-on-login = Pas encore sur l’écran de connexion
card-login-other = L’écran de connexion lance un autre { $app }
card-still-on-login = Toujours sur l’écran de connexion
card-remove-ask = Supprimer { $app } ? Ses réglages et vos fichiers restent.
card-running-appimage = Lancé depuis un AppImage
card-running-from = Lancé depuis { $folder }
card-left-alone = { $origin }, laissé tel quel
card-updated-there = { $origin }, mis à jour là-bas
card-shadows-package = Les paquets de votre système ont aussi cette app. Supprimez cette copie pour utiliser la leur.
card-kept = Gardé à cette version
card-kept-new = Gardé à cette version · { $version } est sortie
card-new-out = { $version } est sortie
card-newer = Plus récent que la dernière version publiée
card-built-here = Compilé depuis les sources sur ce système
card-interrupted = L’installation de { $version } ne s’est pas terminée
card-released = Publiée le { $day } · { $size }
card-no-download = Aucun téléchargement pour ce système
card-not-released = Pas encore publiée

## An app’s card: the version at the line’s right end.

card-installed = Installée
card-available = Disponible
edge-build-day = Build du { $day }
month-short = { $month ->
    [1] janv.
    [2] févr.
    [3] mars
    [4] avr.
    [5] mai
    [6] juin
    [7] juil.
    [8] août
    [9] sept.
    [10] oct.
    [11] nov.
   *[12] déc.
}
short-day = { $day } { $month }
short-day-year = { $day } { $month } { $year }

## An app’s card: the buttons and lines along its bottom. Buttons share a card’s width, so keep them short.

card-working = En cours…
card-cancel = Annuler
card-remove-button = Supprimer
card-add-to-login = Ajouter à la connexion
card-use-installed = Utiliser celle installée
card-take-off-login = Retirer de la connexion
card-settings = Réglages
card-open = Ouvrir
card-run-in-terminal = Lancez { $program } dans un terminal
card-choose-on-login = Choisissez { $app } sur l’écran de connexion
card-switch-to = Passer à { $version }
card-update = Mettre à jour
card-update-to = Mettre à jour vers { $version }
card-install = Installer
card-reinstall = Réinstaller
card-build-with = Compilez-la avec rivet-tui build { $id }
card-build-readme = À compiler depuis les sources pour l’instant (voir le README)
card-using-it = Vous l’utilisez

## Notes under a card after something happened. $app is the app’s name; $error is why, as a clause in lower case.

note-installed = { $app } { $version } est installé
note-installed-restart = { $app } { $version } est installé (rouvrez-le pour utiliser la nouvelle version)
note-install-failed = Impossible d’installer { $app } : { $error }
note-open-failed = Impossible d’ouvrir { $app } : { $error }
note-removed-settings = { $app } est supprimé (ses réglages sont toujours là)
note-removed = { $app } est supprimé (ses réglages et vos fichiers sont toujours là)
note-remove-failed = Impossible de supprimer { $app } : { $error }
note-welcome-removed = Rivet Welcome est supprimé. Ses réglages appartiennent désormais à Rivet Manager.
note-welcome-failed = Impossible de supprimer Rivet Welcome : { $error }
note-on-login = { $app } est maintenant sur l’écran de connexion
note-off-login = { $app } n’est plus sur l’écran de connexion
note-still-on-login = L’écran de connexion affiche toujours { $app } : { $reason }.
note-kept = { $app } reste à { $version } jusqu’à ce que vous autorisiez à nouveau les mises à jour
note-no-version = elle n’indique pas sa version
note-updates-again = { $app } se met de nouveau à jour
note-keep-failed = Impossible de garder { $app } à cette version : { $error }
note-allow-failed = Impossible d’autoriser les mises à jour de { $app } : { $error }
note-picker-on = Les autres apps ouvrent et enregistrent de nouveau les fichiers avec Rivet Files
note-picker-failed = Rivet Files n’a pas pu configurer le sélecteur de fichiers. Essayez dans les Préférences de Rivet Files, sous Système.

## The Plugins view

plugins-lead = Les extensions enrichissent Rivet Notes, Edit et Files. Une seule installation atteint chaque app qu’une extension enrichit, et chacune est désactivée jusqu’à ce que vous l’activiez.
plugins-looking = Lecture de la liste des extensions…
plugins-here = Installées
plugins-none-here = Pas encore d’extension
plugins-in-list = Dans la liste des extensions
plugins-list-unread = La liste des extensions s’affiche ici une fois lue
plugins-all-here = Toutes les extensions de la liste sont installées
plugins-foot = Rivetsoft examine chaque extension et chaque mise à jour avant de l’ajouter à la liste. Une extension activée s’exécute avec vos droits.
plugin-revoked = Désactivée par la liste des extensions : { $reason }
plugin-needs = Nécessite { $what }
plugin-came-with = Fournie avec Rivet { $app }
plugin-by-version = { $author } · { $version }
plugin-by = { $author }
plugin-install = Installer
plugin-remove = Supprimer
plugin-update = Mettre à jour vers { $version }
plugin-updated = { $name } est mise à jour vers { $version }.
plugin-installed = { $name } est installée. Activez-la pour l’utiliser.
plugin-installed-on = { $name } est installée et activée, comme avant que vous la supprimiez.
plugin-removed = { $name } est supprimée.

## The Doctor view.

doctor-looking = Examen de ce que les apps utilisent…
doctor-all-here = Tout ce qu’utilisent les apps installées est là
doctor-missing = { $count ->
    [one] { $count } élément manquant
   *[other] { $count } éléments manquants
}
doctor-to-fix = { $count ->
    [one] { $count } problème à régler
   *[other] { $count } problèmes à régler
}
doctor-missing-to-fix = { $missing }, { $problems }
doctor-line-missing = Les apps fonctionnent sans eux. En installer un ajoute ce qu’il indique ci-dessous.
doctor-line-problems = Chacun indique ci-dessous ce qu’il faut faire.
doctor-line-fine = Installer d’autres apps ajoute ici ce qu’elles utilisent.
doctor-all-command = Tous en une seule commande
doctor-unknown-system = Rivet ne connaît pas le gestionnaire de paquets de ce système : chaque élément est donc nommé pour que vous l’installiez.
doctor-install-again = Réinstaller
doctor-add-to-login = Ajouter à la connexion
doctor-use-installed = Utiliser celle installée
doctor-set-up-again = Reconfigurer
doctor-copy-tip = Collez-la dans un terminal : votre mot de passe y sera demandé

## Settings: the pages down the sidebar, and the line under each page’s title.

page-updates = Mises à jour
page-apps = Emplacement des apps
page-accounts = Comptes en ligne
page-updates-about = Les versions que vous recevez, et quand Manager les recherche
page-appearance-about = L’apparence de Rivet Manager
page-apps-about = Où sont rangées les apps que vous installez
page-accounts-about = Des comptes que les apps Rivetsoft peuvent utiliser
page-tools-about = Ce que les assistants d’IA peuvent faire avec les apps Rivetsoft
page-keyboard-about = Les touches et ce qu’elles font

## Settings: Updates.

settings-tray = Zone de notification
settings-keep-in-tray = Garder Rivet Manager dans la zone de notification
settings-tray-hint = Il démarre à la connexion et affiche un point quand des mises à jour sont prêtes.
settings-notify = Envoyer une notification quand des mises à jour sont prêtes
settings-look-for = Rechercher des mises à jour
settings-only-at-sign-in = seulement à la connexion
settings-every-day = chaque jour
settings-every-hours = toutes les { $count } heures
settings-versions = Versions
channel-stable = Stable
channel-alpha = Alpha
channel-edge = Edge
channel-stable-hint = Les apps sans version stable reçoivent leurs versions alpha.
channel-alpha-hint = Les versions alpha de chaque app, dès leur sortie.
channel-edge-hint = Le code le plus récent de chaque app, compilé chaque nuit. Il peut casser.

## Settings: Where apps go.

settings-programs = Programmes
settings-programs-go = Les programmes vont dans { $folder }, et chaque app est ajoutée à votre lanceur d’apps.
settings-not-on-path = Ouvrez-les depuis le lanceur : un terminal ne cherche pas dans ce dossier.
settings-others-left = Les apps installées autrement, par exemple par un paquet ou Flatpak, sont laissées à ce dernier.

## Settings: About.

about-line = Installe et met à jour les apps Rivetsoft.
about-intro = Revoir l’introduction
about-releases = Ouvrir la page des versions

## The introduction, shown the first time the window opens. Rivet, the mascot, says hello and shows
## the app in five short steps. Each heading has room for about 32 characters, each body for about 160.

intro-welcome-heading = Bonjour, je suis Rivet
intro-welcome-body = Rivet Manager installe les apps Rivetsoft et les garde à jour. Voici la visite rapide.
intro-files-heading = Installer et mettre à jour
intro-files-body = Choisissez une app sur la page Apps, puis Installer. Quand une nouvelle version sort, Mettre à jour apparaît sur sa carte, et l’icône de notification vous prévient.
intro-docs-heading = Demandez au Docteur
intro-docs-body = Certaines apps en font plus avec un ou deux programmes de votre système. La page Docteur liste ce qui manque et la commande qui l’ajoute.
intro-island-heading = Burrow Bubble, si vous voulez
intro-island-body = Burrow Bubble est un serveur que vous hébergez vous-même, pour que vos apps soient pareilles sur chaque ordinateur. Toutes les apps marchent sans lui.
intro-hello-heading = Tout retrouver plus tard
intro-hello-body = Les Réglages regroupent la zone de notification, les mises à jour et l’apparence. Cette visite vous y attend aussi, sous Revoir l’introduction.
intro-skip = Passer
intro-back = Retour
intro-next = Suivant
intro-get-started = C’est parti

## The Burrow Bubble view.

cloud-why = Burrow Bubble est un serveur que vous hébergez vous-même. Associez-y cet ordinateur pour que vos apps soient pareilles sur chaque appareil.
cloud-looking = Recherche des apps qui se synchronisent…
cloud-apps = Apps
cloud-install-to-sync = Installez Notes, Calendar, Bookmarks, Edit ou Terminal sur la page Apps pour les synchroniser.
cloud-update-app = Mettez à jour { $app } et ouvrez-le une fois pour pouvoir activer ou désactiver ceci ici.
cloud-sync-settings = Synchroniser les réglages
cloud-sync-settings-hint = Son apparence, ses polices et ses touches. L’activer reprend les réglages déjà présents sur le serveur.
cloud-switches-too = Chaque app a aussi ces interrupteurs. Une app ouverte prend en compte un changement à sa prochaine synchronisation.
cloud-checking = Vérification du serveur…
cloud-connected = Connecté.
cloud-connected-as = Connecté en tant que { $person }.
cloud-unreachable = { $unreachable } Les apps enverront leurs changements à son retour.
cloud-check-again = Vérifier à nouveau

## The tray icon: its tooltip, its menu and its notifications.

tray-looking = Recherche de mises à jour…
tray-check-failed = Impossible de rechercher des mises à jour : { $error }
tray-up-to-date = Les apps Rivetsoft sont à jour
tray-one-ready = Une mise à jour est prête : { $apps }
tray-many-ready = { $count } mises à jour sont prêtes : { $apps }
tray-install-one = Installer la mise à jour
tray-install-many = Installer { $count } mises à jour
tray-looking-menu = Recherche de mises à jour…
tray-check = Rechercher des mises à jour
tray-open = Ouvrir Rivet Manager
tray-quit = Quitter
tray-updating = Mise à jour de { $app }…
notify-updated = Mis à jour
notify-apps-updated = { $count } apps mises à jour
notify-some-failed = Certaines mises à jour ne se sont pas installées
notify-one-update = Une mise à jour pour une app Rivetsoft
notify-many-updates = { $count } mises à jour pour les apps Rivetsoft
notify-open = Ouvrir

## The command line: rivet-manager --help. Keep the commands and options as they are; the
## descriptions are lined up after them by the program.

help-title = Rivet Manager : installer et mettre à jour les apps Rivetsoft, avec une icône de notification pour les nouveautés
help-usage = Utilisation :
help-open = Ouvrir la fenêtre (et l’icône de notification, si elle est activée)
help-tray =
    Seulement l’icône de notification : elle recherche des mises à jour au démarrage
    puis toutes les quelques heures, et ouvre la fenêtre quand on clique dessus
help-check = Rechercher des mises à jour et les lister (se termine avec 2 s’il y en a)
help-list = Chaque app, avec ce qui est installé et ce qui est publié
help-install = Installer ou mettre à jour des apps par leur nom (files, notes, edit, …)
help-update = Installer toutes les mises à jour
help-remove = Supprimer des apps qu’il a installées (leurs réglages et fichiers restent)
help-remove-welcome = Supprimer un Rivet Welcome resté là depuis avant le changement de nom
help-desktop-entry = Ajouter Rivet Manager au lanceur d’apps (pour cet utilisateur)
help-help = Cette aide
help-version = La version
help-old-name = rivet-welcome, son nom avant Rivet Manager, le lance aussi.
help-where =
    Les apps sont installées pour vous seul (sans mot de passe) : les programmes dans ~/.local/bin, et les apps dans
    votre lanceur, depuis les archives sur { $url }.

## The command line: what the commands print. $app is an app’s name.

cli-not-released = pas publiée
cli-no-download = aucun téléchargement pour ce système
cli-mark-update = ← mise à jour
cli-mark-update-kept = ← mise à jour, gardée à cette version
cli-mark-kept = gardée à cette version
cli-running-from = { $version } (lancée depuis { $path })
cli-from = { $version } ({ $origin } : { $path })
cli-list-line = { $id } { $title } installée { $have } publiée { $out }{ $mark }
cli-up-to-date = Les apps Rivetsoft sont à jour.
cli-no-app = rivet-manager : aucune app nommée { $name } (voir rivet-manager list)
cli-nothing-to-update = Rien à mettre à jour.
cli-not-updated-here = { $app } : pas mise à jour ici, { $why }
cli-kept-waits = { $app } est gardée à { $version }, sa mise à jour attend donc.
cli-not-released-yet = { $app } : pas encore publiée
cli-no-download-build = { $app } : aucun téléchargement pour ce système (compilez-la depuis les sources avec rivet-tui build)
cli-already-installed = { $app } { $version } est déjà installée.
cli-installing = Installation de { $app } { $version }…
cli-installed = { $app } { $version } installée.
cli-remove-which = rivet-manager : supprimer quelle app ? (voir rivet-manager list)
cli-install-which = rivet-manager : installer quelle app ? (voir rivet-manager list)
cli-not-installed-here = { $app } : pas installée ici (dans { $folder })
cli-removed = { $app } supprimée.
cli-added = { $path } ajouté
cli-no-welcome = Il n’y a pas de Rivet Welcome à supprimer ici.
cli-welcome-removed = Rivet Welcome supprimé. Ses réglages appartiennent désormais à Rivet Manager.
cli-unknown-option = rivet-manager : option inconnue { $option } (voir --help)
cli-already-open = Rivet Manager est déjà ouvert.
cli-window-failed = rivet-manager : impossible d’ouvrir la fenêtre : { $error }
cli-tray-running = L’icône de notification de Rivet Manager est déjà lancée.
cli-tray-off = rivet-manager : l’icône de notification est désactivée (dans les Réglages de la fenêtre)
cli-no-tray = rivet-manager : pas encore de zone de notification pour afficher l’icône (elle apparaît au démarrage du panneau)

## Errors from setting up the launcher entry and the tray’s sign-in entry. Clauses in lower case, after "rivet-manager: ".

error-no-program = impossible de trouver ce programme
error-settings = impossible d’enregistrer les réglages : { $error }
error-write = impossible d’écrire { $path } : { $error }
error-remove = impossible de supprimer { $path } : { $error }
error-make = impossible de créer { $path } : { $error }

## The AI Tools page: what AI assistants can do through rivet-tui, one row per tool.

tool-list_apps = Lister les apps Rivetsoft
tool-list_apps-about = Chaque app Rivetsoft, avec ce qui est installé, la version proposée par chaque canal (stable, alpha, edge) et celles qui ont des mises à jour.
tool-app_status = L’état d’une app
tool-app_status-about = Une app Rivetsoft : ce qui est installé et où, son canal, ce que propose chaque canal et s’il y a une mise à jour.
tool-install_app = Installer une app
tool-install_app-about = Installer une app Rivetsoft depuis sa version publiée, ou la mettre à jour si elle est installée.
tool-update_apps = Installer les mises à jour
tool-update_apps-about = Installer les mises à jour d’une app Rivetsoft, ou de toutes les apps si aucune n’est indiquée.
tool-pin_app = Garder une app à une version
tool-pin_app-about = Garder une app Rivetsoft à sa version, ou à une version donnée (installée d’abord si ce n’est pas celle présente), pour que les mises à jour la laissent tranquille ; avec unpin: true, la laisser de nouveau se mettre à jour.
tool-remove_app = Supprimer une app
tool-remove_app-about = Supprimer une app Rivetsoft installée par l’utilisateur de cet ordinateur : son programme, son entrée dans le lanceur et ses icônes.
tool-doctor = Vérifier cet ordinateur
tool-doctor-about = Pour chaque app Rivetsoft installée, les programmes et bibliothèques qui lui manquent ici (comme libmpv pour Rivet Cinema) et ce que chacun ajoute, plus le PATH, l’écran de connexion, le sélecteur de fichiers et la zone de notification, chacun avec la commande d’installation pour ce système ou ce qu’il faut faire.
tool-list_plugins = Lister les extensions
tool-list_plugins-about = Les extensions de Rivet Notes, Rivet Edit et Rivet Files : celles installées ou fournies avec une app, et celles de la liste des extensions, avec les apps que chacune enrichit, sa version, si elle est activée et s’il existe une mise à jour.
tool-install_plugin = Installer une extension
tool-install_plugin-about = Installe une extension de la liste des extensions, ou la met à jour si elle est installée. Elle reste désactivée jusqu’à ce qu’on l’active.
tool-turn_plugin = Activer ou désactiver une extension
tool-turn_plugin-about = Active ou désactive une extension installée, dans chaque app qu’elle enrichit.
tool-remove_plugin = Supprimer une extension
tool-remove_plugin-about = Supprime une extension que la personne a installée. Ses réglages sont conservés.

## Keyboard page groups of Rivet Manager’s own.

group-help = Aide

## Building from source

card-build-source = Compiler depuis les sources…
card-download-instead = Télécharger à la place
card-builds = Compilée depuis les sources
card-show-build = Afficher
note-downloads = { $app } sera téléchargée à partir de sa prochaine mise à jour
note-build-failed = Impossible de compiler { $app } : { $error }
note-build-stopped = La compilation de { $app } est arrêtée
build-title = Compiler { $app } depuis les sources
build-line = La version { $version } se compile sur cet ordinateur. Cela peut prendre un moment.
build-looking = Vérification de ce qu'il faut…
build-need-rust = Rust { $version } ou plus récent
build-need-compiler = Compilateur C
build-found = Présent
build-missing = Manquant
build-copy = Copier
build-keep = Compiler aussi les mises à jour
build-start = Compiler
build-meta = { $count ->
    [one] Version { $version } · { $time } · un crate à la fois
   *[other] Version { $version } · { $time } · { $count } crates à la fois
}
build-back = Retour aux applications
build-stop = Annuler la compilation
build-done = { $app } { $version } est compilée et installée
build-stopped = Compilation arrêtée. Ce qui est déjà compilé est gardé pour la prochaine fois.
build-couldnt = Impossible de compiler { $app }
build-again = Réessayer
build-log = Ouvrir le journal
build-close-title = Arrêter la compilation et fermer ?
build-close-line = Fermer Rivet Manager arrête la compilation.
build-close-yes = Arrêter et fermer
build-close-no = Continuer la compilation
install-close-title = Fermer une fois terminé ?
install-close-line = Rivet Manager installe ou met encore à jour des applications. Il se ferme dès qu’elles sont prêtes.
install-close-yes = Fermer une fois terminé
install-close-no = Laisser ouvert
system-close-title = Fermer une fois la mise à jour terminée ?
system-close-line = La mise à jour du système est encore en cours. Rivet Manager se ferme dès qu’elle est terminée.
system-close-yes = Fermer une fois terminé
system-close-no = Laisser ouvert
settings-source = Compilation
settings-build-source = Compiler les applications depuis les sources
settings-build-hint = Plus long qu'un téléchargement, et demande Rust, un compilateur C et git.
settings-build-files = Les fichiers de compilation occupent { $size }
settings-build-remove = Supprimer
tray-building = Compilation de { $app }…

## System updates.

view-system = Système
system-update = Mettre à jour maintenant
system-check-again = Vérifier à nouveau
system-restart = Redémarrer maintenant
system-updated = Le système est mis à jour.
system-looking = Recherche des mises à jour du système…
system-on-checked = { $system }, vérifié { $ago }
system-check-failed = Impossible de rechercher les mises à jour du système : { $error }.
system-flatpak-check-failed = Impossible de rechercher les mises à jour Flatpak : { $error }
settings-system = Mises à jour du système
settings-system-other = { $updater } met ce système à jour.
settings-system-open = Ouvrir { $updater }
settings-system-open-failed = Impossible d'ouvrir { $updater } : { $error }
settings-system-on = Mettre le système à jour depuis Rivet Manager
settings-system-mixtape = Une seule mise à jour couvre les paquets du système, le bureau Rivet et les applications Flatpak.
settings-system-through = Les mises à jour passent par { $program }, et les applications Flatpak sont mises à jour avec elles.
settings-system-needs-packagekit = Demande PackageKit, qui n'est pas installé ici.
settings-system-image = Ce système se met à jour comme une image entière, donc Rivet Manager lui laisse les mises à jour.
settings-system-live = Une session live n'est pas mise à jour. Les mises à jour du système commencent une fois qu'il est installé.
tray-system-ready = Des mises à jour du système sont prêtes : { $summary }
tray-system-update = Mettre le système à jour…
notify-system = Des mises à jour du système sont prêtes
notify-system-update = Mettre à jour
help-system = Ouvre la fenêtre sur la vue Système
settings-in-shell = Les mises à jour se règlent dans les Paramètres de Rivet Shell.
settings-in-shell-open = Ouvrir les paramètres
