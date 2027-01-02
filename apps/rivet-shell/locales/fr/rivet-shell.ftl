# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## What screen readers say

access-launcher = Lanceur
access-calendar = Calendrier
access-power = Alimentation
access-quick-settings = Réglages rapides
access-widgets = Widgets
access-arrange-widgets = Disposer les widgets
access-dock-menu = Menu du dock
access-downloads = Téléchargements
access-trash = Corbeille
access-wi-fi = Wi-Fi
access-ai-usage = Utilisation de l’IA
access-weather = Météo
access-notifications = Notifications
access-sound = Son
access-battery = Batterie
access-plugin-menu = Menu du plugin
access-tray-menu = Menu de la zone de notification
access-menu = Menu
access-about-this-computer = À propos de cet ordinateur
access-now-playing = En cours de lecture
access-authentication = Authentification
access-clipboard-history = Historique du presse-papiers

## The AI Usage pop-up

ai-pop-ai-usage = Utilisation de l’IA
ai-pop-claude-code-no-sessions-running = Claude Code : aucune session en cours
ai-pop-claude-code-isnt-installed = Claude Code n’est pas installé
ai-pop-claude-running = Claude Code : { $count ->
        [one] 1 session
       *[other] { $count } sessions
    } en cours
ai-pop-claude-busy = Claude Code : { $count ->
        [one] 1 session
       *[other] { $count } sessions
    } en cours · au travail
ai-pop-refresh-now = Actualiser maintenant
ai-pop-no-providers-turned-on-choose-them-in-settings-p = Aucun fournisseur activé. Choisissez-les dans Réglages › Panneaux.
ai-pop-none-of-the-providers-turned-on-is-set-up-on-thi = Aucun des fournisseurs activés n’est configuré sur cet ordinateur.
ai-pop-pin-to-the-panel = Épingler au panneau
ai-pop-take-off-the-panel = Retirer du panneau
ai-pop-no-sessions-in-the-last-7-days = Aucune session ces 7 derniers jours.
ai-pop-no-limits-to-show = Aucune limite à afficher.
ai-pop-reading = Lecture…
ai-pop-resets = Réinitialisation { $when }
ai-pop-percent-used = { $percent } % utilisés
ai-pop-percent-left = { $percent } % restants

## The App Menu item and the Rivet menu

appmenu-no-menu-for-that-window = pas de menu pour cette fenêtre
appmenu-create-new-folder = Créer un dossier
appmenu-create-new-document = Créer un document
appmenu-new-window = Nouvelle fenêtre
appmenu-new-tab = Nouvel onglet
appmenu-open-in-terminal = Ouvrir dans le terminal
appmenu-properties = Propriétés
appmenu-close-tab = Fermer l’onglet
appmenu-close-window = Fermer la fenêtre
appmenu-undo-rename = Annuler le renommage
appmenu-redo = Rétablir
appmenu-cut = Couper
appmenu-copy = Copier
appmenu-paste = Coller
appmenu-select-all = Tout sélectionner
appmenu-copy-location = Copier l’emplacement
appmenu-rename = Renommer…
appmenu-move-to-trash = Mettre à la Corbeille
appmenu-delete-permanently = Supprimer définitivement
appmenu-preferences = Préférences
appmenu-reload = Actualiser
appmenu-icons = Icônes
appmenu-list = Liste
appmenu-compact = Compact
appmenu-columns = Colonnes
appmenu-show-hidden-files = Afficher les fichiers cachés
appmenu-picture-thumbnails = Miniatures des images
appmenu-sidebar = Barre latérale
appmenu-peek = Peek
appmenu-statusbar = Barre d’état
appmenu-split-view = Vue scindée
appmenu-quick-open = Ouverture rapide
appmenu-quick-actions = Actions rapides
appmenu-back = Précédent
appmenu-forward = Suivant
appmenu-open-parent = Ouvrir le dossier parent
appmenu-home = Dossier personnel
appmenu-file-system = Système de fichiers
appmenu-recent = Récents
appmenu-trash = Corbeille
appmenu-location = Emplacement…
appmenu-search-for-files = Rechercher des fichiers…
appmenu-add-to-bookmarks = Ajouter aux signets
appmenu-documents = Documents
appmenu-projects = Projets
appmenu-photos = Photos
appmenu-keyboard-shortcuts = Raccourcis clavier
appmenu-about-rivet = À propos de Rivet
appmenu-file = Fichier
appmenu-edit = Édition
appmenu-view = Affichage
appmenu-go = Aller
appmenu-bookmarks = Signets
appmenu-help = Aide

## About This Computer

appmenu-ui-about-this-computer = À propos de cet ordinateur
appmenu-ui-settings = Réglages…
appmenu-ui-lock = Verrouiller
appmenu-ui-suspend = Mettre en veille
appmenu-ui-log-out = Se déconnecter…
appmenu-ui-restart = Redémarrer…
appmenu-ui-shut-down = Éteindre…
appmenu-ui-no-menu = Pas de menu
appmenu-ui-back = Retour
appmenu-ui-computer = Ordinateur
appmenu-ui-processor = Processeur
appmenu-ui-memory = Mémoire
appmenu-ui-desktop = Bureau
appmenu-ui-kernel = Noyau
appmenu-ui-up = Allumé depuis
appmenu-ui-force-quit = Forcer { $name } à quitter
appmenu-ui-desktop-on = Rivet Shell { $version } sur { $compositor }
appmenu-ui-up-minutes = { $minutes ->
        [one] 1 minute
       *[other] { $minutes } minutes
    }
appmenu-ui-up-hours = { $hours ->
        [one] 1 heure
       *[other] { $hours } heures
    }, { $minutes ->
        [one] 1 minute
       *[other] { $minutes } minutes
    }
appmenu-ui-up-days = { $days ->
        [one] 1 jour
       *[other] { $days } jours
    }, { $hours ->
        [one] 1 heure
       *[other] { $hours } heures
    }
appmenu-ui-threads = { $threads } threads
appmenu-ui-model-threads = { $model }, { $threads } threads
appmenu-ui-gb = { $size } Go

## Sound devices

audio-over-the-network = Par le réseau
audio-couldnt-read-the-sound-devices-is-pactl-installe = Impossible de lire les périphériques audio (pactl est-il installé ?)
audio-an-app = Une app
audio-speaker = Haut-parleur
audio-built-in-audio = Audio intégré
audio-living-room-tv = Télé du salon
audio-digital-microphone = Microphone numérique
audio-headset-microphone = Microphone du casque

## Passwords

auth-the-lock-screen-cant-check-passwords-on-this-sys = L’écran de verrouillage ne peut pas encore vérifier les mots de passe sur ce système.
auth-the-lock-screen-cant-find-this-systems-password = L’écran de verrouillage ne trouve pas la vérification des mots de passe de ce système.
auth-this-systems-password-check-lets-wrong-passwords = La vérification des mots de passe de ce système laisse passer de mauvais mots de passe.

## The password window for administrator rights

auth-pop-enter-your-password = Saisissez votre mot de passe
auth-pop-enter-users-password = Saisissez le mot de passe de { $user }
auth-pop-password = Mot de passe
auth-pop-allow = Autoriser
auth-pop-cancel = Annuler
auth-couldnt-check-the-password-try-again = Impossible de vérifier le mot de passe. Réessayez.

## The panel

bar-more-items = Plus d’éléments
bar-muted = Muet
bar-next = Suivant
bar-previous = Précédent
bar-playing = Lecture en cours
bar-right-click-for-the-next-player = Clic droit pour le lecteur suivant
bar-show-fewer = Afficher moins
bar-show-the-rest = Afficher le reste
bar-right-click-to-let-it-roll-up-by-itself = Clic droit pour qu’il se replie tout seul.
bar-right-click-to-keep-it-open = Clic droit pour le garder ouvert.
bar-more-menus = Plus de menus
bar-apps = Apps
bar-processor-use-memory-in-use = Utilisation du processeur · mémoire utilisée
bar-click-to-open = Cliquer pour ouvrir { $app }
bar-weather = Météo
bar-wi-fi = Wi-Fi
bar-wi-fi-network = Wi-Fi : { $name }
bar-wired = Filaire
bar-not-connected = Non connecté
bar-ai-usage = Utilisation de l’IA
bar-ai-left-tip = Restant · cliquez pour les détails
bar-ai-used-tip = Utilisé · cliquez pour les détails
bar-bluetooth-on-click-for-devices = Bluetooth activé · cliquez pour les appareils
bar-bluetooth-off-click-for-devices = Bluetooth désactivé · cliquez pour les appareils
bar-do-not-disturb = Ne pas déranger
bar-no-notifications = Aucune notification
bar-clipboard-history = Historique du presse-papiers
bar-floating-windows = Fenêtres flottantes
bar-windows-in-rows = Fenêtres en lignes
bar-windows-in-columns = Fenêtres en colonnes
bar-quick-settings = Réglages rapides
bar-lock-suspend-restart-shut-down = Verrouiller, mettre en veille, redémarrer, éteindre
bar-claude-running = Claude Code : { $count ->
        [one] 1 session
       *[other] { $count } sessions
    } en cours
bar-claude-busy = Claude Code : { $count ->
        [one] 1 session
       *[other] { $count } sessions
    } en cours, au travail
bar-workspace = Espace de travail { $name }
bar-workspace-on = Espace de travail { $name } ({ $compositor })
bar-workspace-named-on = Espace de travail { $name } · { $label } ({ $compositor })
bar-scroll-to-switch = { $name } · faites défiler pour changer
bar-weather-tip =
    { $place }
    { $temp }, { $sky }{ $today }
    Cliquez pour les prévisions
bar-volume-tip-scroll = { $now } · cliquez pour les périphériques audio · clic du milieu pour { $click } · faites défiler pour régler
bar-volume-tip = { $now } · cliquez pour les périphériques audio · clic du milieu pour { $click }
bar-network-tip = { $tip } · cliquez pour les réseaux
bar-battery-tip = { $tip } · cliquez pour la batterie et le mode d’alimentation
bar-softcore-tip =
    { $tip }
    Disposition, barres de titre, espacements et écran
bar-user-tip =
    { $user }
    Verrouiller, se déconnecter, redémarrer, éteindre
bar-high-low = max. { $high } min. { $low }
bar-volume-percent = Volume { $percent } %
bar-unmute = réactiver le son
bar-mute = couper le son
bar-brightness = Luminosité { $percent } %
bar-brightness-scroll = Luminosité { $percent } % · faites défiler pour régler
bar-notifications-count = { $count ->
        [one] 1 notification
       *[other] { $count } notifications
    }
bar-plugin-stopped = { $name } s’est arrêté
bar-battery = Batterie { $percent } %
bar-battery-charging = Batterie { $percent } %, en charge
bar-battery-state = Batterie { $percent } %, { $state }
bar-rivet-menu = Menu Rivet
bar-cpu-memory = { $cpu } %  ·  { $memory } Go

## The battery pop-up

battery-pop-charging = En charge
battery-pop-on-battery = Sur batterie
battery-pop-fully-charged = Chargée
battery-pop-plugged-in-not-charging = Branché, pas en charge
battery-pop-power-saver = Économie d’énergie
battery-pop-performance = Performances
battery-pop-balanced = Équilibré
battery-pop-battery = Batterie
battery-pop-no-battery = Pas de batterie
battery-pop-battery-health = État de la batterie
battery-pop-power-mode = Mode d’alimentation
battery-pop-devices = Appareils
battery-pop-full-in = Pleine dans { $time }
battery-pop-time-left = { $time } restantes
battery-pop-percent-charging = { $percent } %, en charge
battery-pop-idle-lock-settings = Réglages Inactivité et verrouillage

## Widgets on the desktop and the HUD

board-system = Système
board-open-app = Ouvrir { $app }
board-processor = Processeur
board-memory = Mémoire
board-battery = Batterie
board-up-for = Allumé depuis
board-coming-up = À venir
board-nothing-coming-up = Rien à venir
board-turn-on-a-calendar-plugin-to-see-events-here = Activez un plugin de calendrier pour voir les événements ici
board-today = Aujourd’hui
board-tomorrow = Demain
board-all-day = Toute la journée
board-search-apps = Rechercher des apps…
board-no-app-has-that-in-its-name = Aucune app n’a ceci dans son nom.
board-choose-a-place-in-settings = Choisissez un lieu dans les réglages
board-nothing-is-playing = Aucune lecture en cours
board-now-playing = En cours de lecture
board-widget = Widget
board-resize-widget = Redimensionner le widget
board-on-every-display = Sur chaque écran
board-remove = Retirer
board-its-own-size = Sa propre taille
board-editing-the-hud = Modification du HUD
board-editing-the-desktops-widgets = Modification des widgets du bureau
board-done = Terminé
board-lock-to-grid = Aligner sur la grille
board-desktop = Bureau
board-memory-of = { $used } sur { $total } Go
board-percent-charging = { $percent } %, en charge
board-only-on = Seulement sur { $display }
board-add = Ajouter { $widget }
board-edit = Modifier
board-uptime-days = { $days } j { $hours } h
board-uptime-hours = { $hours } h { $minutes } min

## Browser colors

browser-pkexec-isnt-installed = pkexec n’est pas installé
browser-the-password-wasnt-given = le mot de passe n’a pas été saisi
browser-it-didnt-work = ça n’a pas marché

## Quick settings sliders

cc-notification = Notification
cc-dismiss = Ignorer
cc-remove = Retirer
cc-hide = Masquer
cc-caps-lock = Verr. Maj
cc-num-lock = Verr. Num
cc-on = Activé
cc-off = Désactivé
cc-muted = Muet

## The clipboard

clip-the-panels-items-can-be-dragged-between-zones-an = Les éléments du panneau peuvent être glissés d’une zone à l’autre, et chaque zone garde son ordre quand le panneau passe sur un autre bord.

## The clipboard pop-up

clip-pop-clipboard = Presse-papiers
clip-pop-nothing-copied-yet = Rien n’a encore été copié
clip-pop-1-copy = 1 copie
clip-pop-clear-all = Tout effacer
clip-pop-pinned-copies-stay = Les copies épinglées restent
clip-pop-pinned-when = Épinglé · { $when }
clip-pop-text-and-pictures-you-copy-appear-here = Le texte et les images que vous copiez apparaissent ici
clip-pop-pinned = Épinglées
clip-pop-unpin = Désépingler
clip-pop-pin = Épingler
clip-pop-remove = Retirer
clip-pop-edit-image = Modifier l’image
clip-pop-put-back-on-the-clipboard = Remettre dans le presse-papiers
clip-picture-size = Image, { $width } × { $height }
clip-pop-copies = { $count } copies
clip-pop-copies-pinned = { $count } copies · { $pinned } épinglées

## Settings' choices

config-top = Haut
config-bottom = Bas
config-left = Gauche
config-right = Droite
config-none = Aucun
config-fade = Fondu
config-wipe = Balayage
config-slide = Glissement
config-spring = Ressort
config-spring-soft = Douce
config-spring-medium = Moyenne
config-spring-bouncy = Rebondissante
config-unfold = Dépliage
config-soft-focus = Mise au point douce
config-grow = Agrandissement
config-menu = Menu
config-dialog = Dialogue
config-row = Ligne
config-pills = Pastilles
config-dots = Points
config-numbers = Chiffres
config-squares = Carrés
config-sliders = Curseurs
config-switches = Interrupteurs
config-tiles = Tuiles
config-gear = Engrenage
config-grid = Grille
config-system = Système
config-custom = Personnalisé
config-their-colors = Leurs couleurs
config-like-the-panel = Comme le panneau
config-highlight = Surbrillance
config-title-artist = Titre · Artiste
config-artist-title = Artiste · Titre
config-title = Titre
config-no-text = Pas de texte
config-volume = Volume
config-seek = Position
config-track = Piste
config-nothing = Rien
config-icon-percent = Icône et pourcentage
config-icon = Icône
config-percent = Pourcentage
config-clock = Horloge
config-weather = Météo
config-now-playing = En cours de lecture
config-calendar = Calendrier
config-events = Événements
config-apps = Apps

## Network and Bluetooth pop-ups

conn-turn-off = Désactiver
conn-turn-on = Activer
conn-open-settings = Ouvrir les réglages
conn-wi-fi-isnt-available = Le Wi-Fi n’est pas disponible
conn-wired-wi-fi-off = Filaire · Wi-Fi désactivé
conn-off = Désactivé
conn-wired = Filaire
conn-not-connected = Non connecté
conn-wi-fi = Wi-Fi
conn-look-for-networks-again = Rechercher à nouveau les réseaux
conn-connected = Connecté
conn-network-settings = Réglages réseau…
conn-turn-wi-fi-on-to-see-networks = Activez le Wi-Fi pour voir les réseaux
conn-no-networks-found = Aucun réseau trouvé
conn-looking-for-networks = Recherche de réseaux…
conn-connecting = Connexion…
conn-saved = Enregistré
conn-secured = Sécurisé
conn-open = Ouvert
conn-disconnect = Déconnecter
conn-forget = Oublier
conn-password = Mot de passe
conn-join = Rejoindre
conn-no-bluetooth-adapter = Aucun adaptateur Bluetooth
conn-looking-for-devices = Recherche d’appareils…
conn-a-device = un appareil
conn-on = Activé
conn-look-for-devices = Rechercher des appareils
conn-turn-bluetooth-on-to-see-devices = Activez le Bluetooth pour voir les appareils
conn-my-devices = Mes appareils
conn-none-paired-yet = Aucun appareil associé pour l’instant
conn-other-devices = Autres appareils
conn-looking = Recherche…
conn-none-found-make-the-device-discoverable-then-loo = Aucun trouvé · rendez l’appareil détectable, puis cherchez à nouveau
conn-bluetooth-settings = Réglages Bluetooth…
conn-disconnecting = Déconnexion…
conn-pairing = Association…
conn-click-to-pair = Cliquez pour associer
conn-connected-to = Connecté à { $name }
conn-devices-connected = { $count ->
        [one] 1 appareil connecté
       *[other] { $count } appareils connectés
    }

## Screens

displays-niris-outputs-couldnt-be-read = Impossible de lire les sorties de niri
displays-niris-outputs-couldnt-be-read-why = Impossible de lire les sorties de niri : { $why }
displays-hyprlands-monitors-couldnt-be-read = Impossible de lire les écrans de Hyprland
displays-cant-be-read-from = Impossible de lire les écrans depuis { $compositor }.
displays-hyprlands-monitors-couldnt-be-read-why = Impossible de lire les écrans de Hyprland : { $why }
comp-couldnt-keep-a-copy = impossible de garder une copie sous { $file } : { $e }

## Restarts

guard-a-panic = un plantage (panic)

## Idle

## The launcher

launcher-search-apps-type-a-sum-or-for-commands = Rechercher des apps, saisir un calcul, ou @ pour les commandes…
launcher-search-apps-or-type-a-sum = Rechercher des apps, ou saisir un calcul…
launcher-search-apps-or-for-commands = Rechercher des apps, ou @ pour les commandes…
launcher-search-apps = Rechercher des apps…
launcher-search-apps-and-files-type-a-sum-or-for-commands = Rechercher des apps et des fichiers, saisir un calcul, ou @ pour les commandes…
launcher-search-apps-and-files-or-type-a-sum = Rechercher des apps et des fichiers, ou saisir un calcul…
launcher-search-apps-and-files-or-for-commands = Rechercher des apps et des fichiers, ou @ pour les commandes…
launcher-search-apps-and-files = Rechercher des apps et des fichiers…
launcher-search-in = Rechercher dans { $name }…
launcher-enter-to-copy = Enter pour copier
launcher-favorites-go-here-right-click-an-app-below-to-ad = Les favoris s’affichent ici : faites un clic droit sur une app ci-dessous pour l’ajouter.
launcher-favorite = Favori
launcher-enter = Enter
launcher-text-and-pictures-you-copy-appear-here = Le texte et les images que vous copiez apparaissent ici
launcher-no-matches = Aucun résultat
launcher-no-commands-yet-plugins-add-them = Pas encore de commandes : les plugins en ajoutent
launcher-no-command-by-that-name = Aucune commande de ce nom
launcher-no-apps-match = Aucune app ne correspond
launcher-favorites = Favoris
launcher-all-apps = Toutes les apps
launcher-open = Ouvrir
launcher-remove = Retirer
launcher-arrows = Flèches
launcher-move = Déplacer
launcher-add-to-favorites = Ajouter aux favoris
launcher-remove-from-favorites = Retirer des favoris
launcher-remove-from-favorites-ctrl-d = Retirer des favoris (Ctrl+D)
launcher-add-to-favorites-ctrl-d = Ajouter aux favoris (Ctrl+D)
launcher-remove-from-favorites-2 = Retirer des favoris
launcher-add-to-favorites-2 = Ajouter aux favoris
launcher-unpin-from-dock = Désépingler du dock
launcher-pin-to-dock = Épingler au dock
launcher-hide-from-launcher = Masquer du lanceur
launcher-pinned-when = Épinglé · { $when }
launcher-ctrl-d-or-right-click = Ctrl+D ou clic droit
launcher-clipboard-history = Historique du presse-papiers
launcher-plugin-row-words = { $label } « { $words } »
launcher-files = Fichiers
launcher-show-in-files = Afficher dans Fichiers
launcher-ctrl-enter = Ctrl+Enter

## The lock screen

lock-cant-lock-the-screen = Impossible de verrouiller l’écran

## Messages

## The media player pop-up

media-pop-nothing-is-playing = Aucune lecture en cours
media-pop-music-and-videos-from-any-app-show-here = La musique et les vidéos de toutes les apps s’affichent ici.
media-pop-playing = Lecture en cours
media-pop-shuffle-on = Lecture aléatoire : activée
media-pop-shuffle-off = Lecture aléatoire : désactivée
media-pop-previous = Précédent
media-pop-next = Suivant
media-pop-pause = Pause
media-pop-play = Lecture
media-pop-position = Position
media-pop-player-volume = Volume du lecteur
media-pop-open-app = Ouvrir { $app }
media-pop-show-player = Afficher { $player }
media-pop-position-of = { $at } sur { $length }

## Media players

mpris-repeat-off = Répétition : désactivée
mpris-repeat-all = Répétition : tout
mpris-repeat-this-track = Répétition : ce morceau

## Notifications

notes-edit-image-2 = Modifier l’image
notes-another-notification-service-is-running-mako-dun = un autre service de notifications est actif (mako, dunst ou un autre shell), donc Rivet Shell lui laisse les notifications

## The notifications pop-up

notes-pop-other = Autres
notes-pop-notifications = Notifications
notes-pop-do-not-disturb-is-on-new-ones-wait-here = Ne pas déranger est activé · les nouvelles attendent ici
notes-pop-nothing-new = Rien de nouveau
notes-pop-1-notification = 1 notification
notes-pop-clear-all = Tout effacer
notes-pop-clear-app = Effacer { $app }
notes-pop-turn-off-do-not-disturb = Désactiver Ne pas déranger
notes-pop-do-not-disturb-is-on-notifications-skip-the-card = Ne pas déranger est activé : les notifications ne s’affichent pas en carte et attendent ici
notes-pop-youre-all-caught-up = Vous êtes à jour
notes-pop-clear = Effacer
notes-pop-remove = Retirer
notes-pop-notifications-n = { $count } notifications

## Panels

panels-spacer = Espace
panels-start = Début
panels-center = Centre
panels-end = Fin
panels-top = Haut
panels-middle = Milieu
panels-bottom = Bas
panels-compact = Compact
panels-normal = Normal
panels-large = Grand
panels-sub-panel = Sous-panneau
panels-left = Gauche
panels-right = Droite
panels-bar = Barre
panels-line = Ligne
panels-arrow = Flèche
panels-dots = Points
panels-plugin-id = { $id } (plugin)
panels-unknown-id = { $id } (inconnu)

## Places and the trash

places-pop-downloads = Téléchargements
places-pop-nothing-downloaded-yet = Rien n’a encore été téléchargé
places-pop-this-account-has-no-downloads-folder = Ce compte n’a pas de dossier Téléchargements
places-pop-open-downloads = Ouvrir Téléchargements
places-pop-empty-the-trash = Vider la Corbeille ?
places-pop-keep-them = Les garder
places-pop-empty-trash = Vider la Corbeille
places-pop-trash-is-empty = La Corbeille est vide
places-pop-trash-1-item = Corbeille · 1 élément
places-pop-trash-items = Corbeille · { $count ->
        [one] 1 élément
       *[other] { $count } éléments
    }
places-pop-open = Ouvrir
places-pop-empty-trash-2 = Vider la Corbeille…
places-pop-items-deleted-for-good = { $count ->
        [one] L’élément qu’elle contient sera supprimé définitivement.
       *[other] Les { $count } éléments qu’elle contient seront supprimés définitivement.
    }
places-pop-now = maintenant
places-pop-minutes-short = { $minutes } min
places-pop-hours-short = { $hours } h
places-pop-day-month = { $day } { $month }

## Installing plugins

plugin-store-the-plugin-didnt-install = le plugin ne s’est pas installé
plugin-store-its-plugin-conf-doesnt-say-which-program-to-run = Son plugin.conf n’indique pas quel programme lancer, donc il ne peut pas être installé.
plugin-store-weather = Météo
plugin-store-todays-forecast-on-the-panel-and-the-week-in-its = Les prévisions du jour sur le panneau, et la semaine dans son menu.
plugin-store-pomodoro = Pomodoro
plugin-store-a-work-timer-on-the-panel-that-tells-you-when-to = Un minuteur de travail sur le panneau qui vous dit quand faire une pause.
plugin-store-already-here = { $name } est déjà présent sous ce nom ({ $folder }), donc celui-ci ne serait jamais lancé.
plugin-disk-name = Espace disque
plugin-disk-description = L’espace libre sur votre disque ; cliquez pour voir chaque disque et en ouvrir un

## Plugins

## Administrator rights

polkit-couldnt-tell-which-login-session-this-is = impossible de savoir de quelle session il s’agit
polkit-that-password-wasnt-right-try-again = Ce mot de passe est incorrect. Réessayez.
polkit-couldnt-check-the-password-try-again = Impossible de vérifier le mot de passe. Réessayez.
polkit-polkits-helper-program-isnt-installed = le programme d’assistance de polkit n’est pas installé
polkit-no-way-to-answer-the-helper = aucun moyen de répondre au programme d’assistance
polkit-no-way-to-hear-the-helper = aucun moyen d’entendre le programme d’assistance
polkit-authentication-is-required-to-install-software = Une authentification est requise pour installer des logiciels
polkit-password = Mot de passe

## The power menu

power-ui-click-again = Cliquez à nouveau
power-ui-click-again-to = { $action } ? Cliquez à nouveau
power-ui-power = Alimentation
power-ui-lock = Verrouiller
power-ui-suspend = Mettre en veille
power-ui-log-out = Se déconnecter
power-ui-restart = Redémarrer
power-ui-shut-down = Éteindre
power-ui-up-hours = Allumé depuis { $hours } h { $minutes } min
power-ui-lock-hint = Vos applications restent ouvertes, sous mot de passe.
power-ui-suspend-hint = L’ordinateur dort jusqu’à ce que vous le réveilliez.
power-ui-log-out-hint = Ferme vos applications et votre session.
power-ui-restart-hint = Ferme vos applications et relance l’ordinateur.
power-ui-shut-down-hint = Ferme vos applications et éteint l’ordinateur.

## The power dialog

power-dialog-question = Que voulez-vous que l’ordinateur fasse ?
power-dialog-turn-off = Éteindre l’ordinateur
power-dialog-shutting-down-in =
    { $seconds ->
        [one] Extinction dans { $seconds } seconde
       *[other] Extinction dans { $seconds } secondes
    }
power-dialog-restarting-in =
    { $seconds ->
        [one] Redémarrage dans { $seconds } seconde
       *[other] Redémarrage dans { $seconds } secondes
    }
power-dialog-unsaved = Le travail non enregistré des applications ouvertes peut être perdu.
power-dialog-cancel = Annuler
power-dialog-shut-down-now = Éteindre maintenant
power-dialog-restart-now = Redémarrer maintenant
power-dialog-key-lock = V
power-dialog-key-suspend = M
power-dialog-key-log-out = D
power-dialog-key-restart = R
power-dialog-key-shut-down = E

## Profiles

profile-this-isnt-a-rivet-shell-profile = Ce n’est pas un fichier de configuration Rivet Shell.
profile-this-profile-is-from-a-newer-rivet-shell-update = Cette configuration vient d’un Rivet Shell plus récent. Mettez Rivet Shell à jour pour l’utiliser.
profile-this-profiles-settings-are-too-long = Les réglages de cette configuration sont trop longs.
profile-this-file-is-too-big-to-be-a-rivet-shell-profile = Ce fichier est trop gros pour être une configuration Rivet Shell.
profile-couldnt-open-the-file = Impossible d’ouvrir le fichier : { $why }
profile-couldnt-save = Impossible d’enregistrer la configuration : { $why }
profile-couldnt-save-pictures = Impossible d’enregistrer les images de la configuration : { $why }
profile-couldnt-keep-a-copy = Impossible de garder une copie de votre configuration actuelle, donc rien n’a changé : { $why }
profile-this-computer = Cet ordinateur

## Quick settings

quick-off = Désactivé
quick-on-wired-in-use = Activé · filaire utilisé
quick-on = Activé
quick-wi-fi = Wi-Fi
quick-night-light = Éclairage nocturne
quick-night-light-other = { $program } est lancé
quick-night-light-cant = Pas sur cet écran
quick-do-not-disturb = Ne pas déranger
quick-keep-awake = Rester éveillé
quick-screen-stays-on = L’écran reste allumé
quick-power-saver = Économie d’énergie
quick-performance = Performances
quick-balanced = Équilibré
quick-power-mode = Mode d’alimentation
quick-microphone = Microphone
quick-muted = Muet
quick-floating-windows = Fenêtres flottantes
quick-on-for-this-workspace = Activé pour cet espace de travail
quick-dark-style = Style sombre
quick-sound-and-display = Son et affichage
quick-toggles = Bascules
quick-now-playing = En cours de lecture
quick-volume = Volume
quick-brightness = Luminosité
quick-level = Niveau
quick-lock-suspend-restart-shut-down = Verrouiller, mettre en veille, redémarrer, éteindre
quick-settings = Réglages
quick-unmute = Réactiver le son
quick-mute = Couper le son
quick-networks = Réseaux
quick-devices = Appareils
quick-vpn-settings = Réglages VPN
quick-playing = Lecture en cours
quick-previous = Précédent
quick-pause = Pause
quick-play = Lecture
quick-next = Suivant
quick-up-days = Allumé depuis { $days } j { $hours } h
quick-up-hours = Allumé depuis { $hours } h { $minutes } min
quick-back = Retour
quick-outputs = Sorties audio
quick-command-hint = Tapez un réglage : wifi off, vol 30, dark
quick-command-turn-on = Activer { $what }
quick-command-turn-off = Désactiver { $what }
quick-command-volume = Régler le volume à { $level } %
quick-command-brightness = Régler la luminosité à { $level } %
quick-command-nothing = Rien ne correspond à « { $query } »

## Wi-Fi and Bluetooth radios

radio-it-didnt-work = ça n’a pas marché
radio-wrong-password = Impossible de rejoindre { $name } : mauvais mot de passe ?
radio-couldnt-join = Impossible de rejoindre { $name } : { $why }
radio-couldnt-connect = Connexion impossible : { $why }
radio-couldnt-pair = Impossible d'associer : { $why }
bt-pairing-was-turned-down = l'association a été refusée
bt-the-code-didnt-match = le code ne correspondait pas
bt-the-device-didnt-answer = l'appareil n'a pas répondu
bt-the-device-is-no-longer-in-range = l'appareil n'est plus à portée
bt-the-device-didnt-take-the-file = L'appareil n'a pas accepté le fichier : { $why }
bt-the-file-wasnt-sent = Le fichier n'a pas été envoyé
bt-sound-music = Musique
bt-sound-calls = Appels, avec son micro
bt-sound-le-audio = LE Audio
bt-sound-off = Désactivé
net-couldnt-start-the-hotspot = Impossible de démarrer le point d'accès : { $why }
net-install-networkmanager-openvpn-to-import-ovpn-files = Installez networkmanager-openvpn pour importer des fichiers OpenVPN.
net-manual-needs-an-address = Saisissez une adresse pour utiliser Manuel.
net-that-address-doesnt-look-right = Une adresse ressemble à 192.168.1.24/24 ou fd00::24/64.
net-that-gateway-doesnt-look-right = La passerelle est une seule adresse, comme 192.168.1.1.
net-that-dns-server-doesnt-look-right = Les serveurs DNS sont des adresses séparées par des virgules, comme 1.1.1.1, 9.9.9.9.
net-this-connection-isnt-saved = Cette connexion n'est pas enregistrée sur cet ordinateur
net-this-network-cant-be-shared-as-a-code = Le mot de passe du réseau n'a pas pu être lu, il n'y a donc pas de code à afficher
net-vpn-files-end-in-conf-or-ovpn = Choisissez un fichier WireGuard .conf ou OpenVPN .ovpn

## Sample words in screenshots

shot-wireless-mouse = Souris sans fil
shot-headphones = Casque
shot-last-7-days = 7 derniers jours
shot-sessions = Sessions
shot-messages = Messages
shot-tool-calls = Appels d’outils
shot-tokens = Jetons
shot-active = Actif
shot-cost = Coût
shot-home = Maison
shot-home-5g = Maison 5G
shot-corner-caf = Café du coin
shot-neighbours = Voisins
shot-library-guest = Bibliothèque invités
shot-wired-connection-1 = Connexion filaire 1
shot-keyboard = Clavier
shot-speaker-in-the-kitchen = Enceinte de la cuisine
shot-lighthouse-keeping-explained = Le métier de gardien de phare expliqué
shot-copy-finished = Copie terminée
shot-42-files-copied-to-backups = 42 fichiers copiés dans Sauvegardes
shot-open-folder = Ouvrir le dossier
shot-calendar = Calendrier
shot-team-check-in-in-10-minutes = Point d’équipe dans 10 minutes
shot-updates = Mises à jour
shot-updates-are-ready = Les mises à jour sont prêtes
shot-restart-when-it-suits-you-to-finish-installing-t = Redémarrez quand cela vous convient pour terminer leur installation.
shot-screenshot-saved = Capture d’écran enregistrée
shot-shortcuts = Raccourcis
shot-couldnt-reach-the-weather-service = Impossible de joindre le service météo.
shot-standup = Point quotidien
shot-lunch-with-sam = Déjeuner avec Sam
shot-design-review = Revue de design
shot-gym = Salle de sport
shot-release-planning = Planification de la version
shot-bins-out = Sortir les poubelles
shot-dentist = Dentiste
shot-trip-to-the-coast = Escapade sur la côte
shot-mums-birthday = Anniversaire de maman
shot-open-the-start-page = Ouvrir la page d’accueil
shot-groups = Groupes
shot-daily = Quotidien
shot-mail = Mail
shot-news = Actualités
shot-work = Travail
shot-tickets = Tickets
shot-docs = Docs
shot-staging = Préproduction
shot-analytics = Statistiques
shot-projects = Projets
shot-crates = Crates
shot-bookmarks = Signets
shot-bookmarks-9-links = Signets : 9 liens
shot-notes = Notes
shot-3-open-todos = 3 tâches en cours
shot-reply-to-sam = Répondre à Sam
shot-today = Aujourd’hui
shot-ship-the-shell = Publier le shell
shot-new-note = Nouvelle note
shot-2-connections = 2 connexions
shot-photos = Photos
shot-edit = Modifier
shot-3-recent-folders = 3 dossiers récents
shot-disk-space = Espace disque
shot-212-gb-free-of-476-gb = 212 Go libres sur 476 Go
shot-410-mb-free-of-1-gb = 410 Mo libres sur 1 Go

## Softcore

softcore-no-settings-in-the-description = aucun réglage dans la description

## Softcore's workspaces

softcore-live-columns = Colonnes
softcore-live-rows = Lignes
softcore-live-floating = Flottant
softcore-live-no-display-has-the-focus = Aucun écran n’a le focus.
softcore-live-the-focused-display-wasnt-found = L’écran qui a le focus est introuvable.

## The Softcore pop-up

softcore-pop-gaps-between-windows = Espacement entre les fenêtres
softcore-pop-display = Écran
softcore-pop-set-this-display-up-on-the-displays-page-first = Configurez d’abord cet écran sur la page Écrans.
softcore-pop-scale = Échelle
softcore-pop-smaller = Plus petit
softcore-pop-larger = Plus grand
softcore-pop-resolution = Résolution
softcore-pop-higher = Plus haute
softcore-pop-lower = Plus basse
softcore-pop-refresh-rate = Fréquence de rafraîchissement
softcore-pop-faster = Plus rapide
softcore-pop-slower = Plus lente
softcore-pop-go-back = Revenir
softcore-pop-keep = Garder
softcore-pop-reading = Lecture…
softcore-pop-layout-of-this-workspace = Disposition de cet espace de travail
softcore-pop-back-to-the-displays-layout = Revenir à la disposition de l’écran
softcore-pop-back-to-px = Revenir à { $px } px
softcore-pop-title-bars = Barres de titre
softcore-pop-display-settings = Réglages de l’écran…
softcore-pop-displays = Écrans
softcore-pop-off = Désactivé
softcore-pop-floating-windows = Fenêtres flottantes
softcore-pop-all-windows = Toutes les fenêtres
softcore-pop-goes-back-in = Retour dans { $seconds } s
softcore-pop-workspace-on = Espace de travail { $name } sur { $display }
softcore-pop-workspace = Espace de travail { $name }
softcore-pop-softcore-settings = Réglages de Softcore…
softcore-program-couldnt-be-run = Le programme de Softcore n’a pas pu être lancé ({ $e })

## The sound pop-up

sound-pop-volume = Volume
sound-pop-mute = Couper le son
sound-pop-mute-the-microphone = Couper le microphone
sound-pop-unmute = Réactiver le son
sound-pop-muted = Muet
sound-pop-in-use = Utilisé
sound-pop-use-this-microphone = Utiliser ce microphone
sound-pop-play-sound-here = Lire le son ici
sound-pop-no-output = Aucune sortie
sound-pop-sound = Son
sound-pop-sound-settings = Réglages du son
sound-pop-reading = Lecture…
sound-pop-no-sound-devices = Aucun périphérique audio
sound-pop-output = Sortie
sound-pop-input = Entrée
sound-pop-apps = Apps
sound-pop-plays-on = Joue sur { $device }
sound-pop-plays-on-move = Joue sur { $device } · cliquez pour le passer sur { $next }
sound-pop-muted-device = { $device } · muet

## Panel styles

style-surface = Surface
style-primary = Primaire
style-secondary = Secondaire
style-tertiary = Tertiaire
style-primary-container = Conteneur primaire
style-secondary-container = Conteneur secondaire
style-tertiary-container = Conteneur tertiaire
style-surface-low = Surface basse
style-surface-high = Surface haute
style-surface-highest = Surface la plus haute
style-error = Erreur
style-outline = Contour

## The session

sys-your-compositor = votre compositeur

## The system tray

tray-status = Statut
tray-chat = Discussion
tray-sync = Synchronisation
tray-games = Jeux
tray-open-chat = Ouvrir la discussion
tray-start-with-the-computer = Lancer au démarrage de l’ordinateur
tray-online = En ligne
tray-away = Absent
tray-check-for-updates = Rechercher des mises à jour
tray-quit = Quitter

## Tray menus

tray-ui-no-menu = Pas de menu
tray-ui-open-folder = Ouvrir le dossier
tray-ui-back = Retour

## Shared pieces: dates, calendars, lists

ui-join = Rejoindre
ui-join-meeting = Rejoindre la réunion
ui-join-service = Rejoindre sur { $service }
ui-downloads = Téléchargements
ui-trash = Corbeille
ui-back = Retour
ui-nothing-to-show = Rien à afficher
ui-close = Fermer
ui-back-to-this-month = Revenir à ce mois-ci
ui-today = Aujourd’hui
ui-nothing-on-this-day = Rien ce jour-là
ui-all-day = Toute la journée
ui-open = Ouvrir
ui-move-left = Déplacer à gauche
ui-move-right = Déplacer à droite
ui-unpin-from-dock = Désépingler du dock
ui-pin-to-dock = Épingler au dock
# The panel clock's weekday, month and day: a strftime pattern, keep the % codes.
clock-weekday-month-day = %a %-d %b
clock-weekday-day-month = %A %-d %B
ui-now = maintenant
ui-minutes-short = { $minutes } min
ui-hours-short = { $hours } h
ui-weekday-month-day = { $weekday } { $day } { $month }
ui-weekday-day-month = { $weekday } { $day } { $month }
ui-month-year = { $month } { $year }
ui-weekday-letters = { $day ->
        [1] Lu
        [2] Ma
        [3] Me
        [4] Je
        [5] Ve
        [6] Sa
       *[7] Di
    }
ui-more = { $count } de plus

## Power modes

upower-under-a-minute = moins d’une minute
upower-minutes = { $minutes } min
upower-hours = { $hours } h
upower-hours-minutes = { $hours } h { $minutes } min

## Your picture

user-the-picture-is-empty = l’image est vide

## VPNs

vpn-it-didnt-work = ça n’a pas marché
vpn-not-signed-in = Non connecté au compte
vpn-connected = Connecté
vpn-waiting-to-be-let-in-by-the-networks-owner = En attente de l’accord du propriétaire du réseau
vpn-no-network-has-this-id = Aucun réseau n’a cet ID
vpn-connecting = Connexion…
vpn-this-users-home-folder-isnt-known = le dossier personnel de cet utilisateur est inconnu
vpn-the-home-folders-name-has-a-quote-in-it = le nom du dossier personnel contient un guillemet
vpn-pkexec-isnt-installed = pkexec n’est pas installé
vpn-the-password-wasnt-given = le mot de passe n’a pas été saisi
vpn-no-such-vpn = ce VPN n’existe pas
vpn-office = Bureau
vpn-travel = Voyage
vpn-connected-example-com-100-64-0-12 = Connecté · example.com · 100.64.0.12
vpn-connected-10-147-20-5 = Connecté · 10.147.20.5
vpn-connected-by-another = Connecté · { $label } · activé par un autre programme
vpn-connected-label = Connecté · { $label }
vpn-tailscale-needs-your-permission-first = Tailscale a d’abord besoin de votre autorisation

## Wallpaper

wall-matugen-isnt-installed = matugen n’est pas installé
wall-matugen-failed = matugen a échoué

## The wallpaper picker

wall-pick-folder = Dossier
wall-pick-open = Ouvrir
wall-pick-open-the-folder-in-the-file-manager = Ouvrir le dossier dans le gestionnaire de fichiers
wall-pick-choose = Choisir…
wall-pick-pick-the-folder-with-the-file-picker = Choisir le dossier avec le sélecteur de fichiers
wall-pick-wallpaper-folder = Dossier des fonds d’écran
wall-pick-a-folder-used-before = Un dossier déjà utilisé
wall-pick-a-usual-place-for-wallpapers = Un emplacement habituel pour les fonds d’écran
wall-pick-this-folder-doesnt-exist = Ce dossier n’existe pas.
wall-pick-looking-for-pictures = Recherche d’images…
wall-pick-no-jpeg-png-or-webp-pictures-here-or-in-its-subf = Aucune image JPEG, PNG ou WebP ici ni dans ses sous-dossiers directs.
wall-pick-find-by-name = Rechercher par nom…
wall-pick-pictures = { $count ->
        [one] 1 image
       *[other] { $count } images
    }
wall-pick-pictures-inside = { $count ->
        [one] 1 image
       *[other] { $count } images
    }, dont certaines dans { $folders ->
        [one] un sous-dossier
       *[other] { $folders } sous-dossiers
    }

## Weather

weather-clear = Dégagé
weather-mostly-clear = Plutôt dégagé
weather-partly-cloudy = Partiellement nuageux
weather-overcast = Couvert
weather-fog = Brouillard
weather-drizzle = Bruine
weather-freezing-drizzle = Bruine verglaçante
weather-light-rain = Pluie légère
weather-rain = Pluie
weather-heavy-rain = Forte pluie
weather-freezing-rain = Pluie verglaçante
weather-light-snow = Neige légère
weather-snow = Neige
weather-heavy-snow = Forte neige
weather-snow-grains = Neige en grains
weather-showers = Averses
weather-heavy-showers = Fortes averses
weather-snow-showers = Averses de neige
weather-thunderstorm = Orage
weather-thunderstorm-with-hail = Orage avec grêle
weather-cloudy = Nuageux
weather-today = Aujourd’hui
weather-choose-a-place-in-settings = Choisissez un lieu dans les réglages.
weather-reading-the-weather = Lecture de la météo…
weather-install-curl-to-look-up-places = Installez curl pour rechercher des lieux.
weather-couldnt-reach-the-weather-service-check-the-conn = Impossible de joindre le service météo. Vérifiez la connexion et réessayez.
weather-couldnt-reach-the-weather-service = Impossible de joindre le service météo.
weather-install-curl-to-read-the-weather = Installez curl pour lire la météo.

## The weather pop-up

weather-ui-now = Maintenant
weather-ui-weather = Météo
weather-ui-no-place-chosen = Aucun lieu choisi
weather-ui-refresh-now = Actualiser
weather-ui-weather-from-open-meteo = Météo fournie par Open-Meteo
weather-ui-feels-like = Ressenti { $temp }
weather-ui-wind = Vent { $speed }
weather-ui-humidity = Humidité { $percent } %
weather-ui-couldnt-update = Mise à jour impossible · dernière lecture { $ago }
weather-ui-read-ago = Lu { $ago } · Open-Meteo
weather-ui-rain = Pluie { $percent } %

## Starting up

wl-desktop = Bureau
wl-panel = Panneau
wl-dock = Dock
wl-pop-up = Fenêtre surgissante
wl-notifications = Notifications
wl-level = Niveau
wl-screen-dimming = Assombrissement de l’écran
wl-screen-corner = Coin de l’écran

## Settings

settings-system-user = Profil
settings-online-accounts = Comptes en ligne
settings-import-export = Importer / Exporter
settings-wallpaper = Fond d’écran
settings-appearance = Apparence
settings-appearance-style-and-colors = Style et couleurs
settings-appearance-windows = Fenêtres
settings-applications = Couleurs des apps
settings-network = Réseau
settings-sound = Son
settings-panels = Panneaux
settings-dock = Dock
settings-widgets = Widgets
settings-launcher = Lanceur
settings-notifications = Notifications
settings-clipboard = Presse-papiers
settings-default-apps = Apps par défaut
settings-displays = Écrans
settings-idle-lock = Inactivité et verrouillage
settings-plugins = Plugins
settings-about = À propos
settings-about-docs = Documentation
settings-about-report-a-problem = Signaler un problème
set-shortcuts-softcore-has-these-keys = Ce sont les touches de Softcore. Changez-les ici.
set-shortcuts-change = Changer
set-shortcuts-press-the-new-keys = Appuyez sur les nouvelles touches
set-shortcuts-with-key = Avec { $key }
set-shortcuts-hold-a-key-with-it = Maintenez { $key }, Ctrl ou Alt en appuyant sur la touche.
set-shortcuts-no-keys = Aucune touche
set-shortcuts-keys-already-do = { $keys } sert déjà à : { $what }
set-shortcuts-use-them-here = Les utiliser ici
set-shortcuts-keyboard-key = Touche du clavier
settings-shortcuts = Raccourcis
settings-simple = Simple
settings-advanced = Avancé
settings-simple-folds-fine-controls-into-presets-advanced = Simple regroupe les réglages fins en préréglages. Avancé montre tous les réglages.
settings-all-settings = Tous les réglages
settings-search-settings = Rechercher dans les réglages
settings-pictures-and-drawings = Photos et dessins
settings-launcher-icon = Icône du lanceur
settings-a-new-picture = Une nouvelle image
settings-speed = Vitesse
settings-takes = Durée
settings-the-new-picture-replaces-the-old-at-once = La nouvelle image remplace l’ancienne d’un coup.
settings-the-new-picture-fades-in-over-the-old = La nouvelle image apparaît en fondu sur l’ancienne.
settings-a-soft-edge-sweeps-across-left-to-right = Un bord adouci balaie l’écran de gauche à droite.
settings-the-new-picture-comes-in-from-the-right-pushing = La nouvelle image arrive par la droite et pousse l’ancienne.
settings-the-new-picture-opens-from-the-middle-in-a-circl = La nouvelle image s’ouvre en cercle depuis le centre.
settings-style = Style
settings-retro = Rétro
settings-glass-draws-the-shell-and-every-rivet-app-on-see = Verre dessine le shell et les apps Rivetsoft sur des surfaces transparentes, au-dessus d’un flou de ce qui se trouve derrière.
settings-warm-beige-with-beveled-buttons-and-title-bars = Beige chaud avec des boutons biseautés et des barres de titre qui passent du bleu au bleu canard, comme les bureaux de la fin des années 90.
settings-glass = Verre
settings-tint = Teinte
settings-reduce-transparency = Réduire la transparence
settings-glowing-buttons = Boutons lumineux
settings-glowing-buttons-about = Les boutons principaux s’illuminent de votre accent quand vous les pointez, et Supprimer et Retirer en rouge.
settings-retro-draws-the-shell-and-every-rivet-app-with-q = Rétro dessine le shell et les apps Rivetsoft avec des contours discrets, des ombres nettes et des titres sur étiquettes.
settings-retro-draws-the-shell-and-every-rivet-app-with-i = Rétro dessine le shell et les apps Rivetsoft avec des contours à l’encre, des ombres nettes et des titres sur étiquettes.
settings-other-theme-colors = Autres couleurs du thème
settings-accent-only = Accent seul
settings-some = Un peu
settings-a-lot = Beaucoup
settings-accent = Accent
settings-everything-highlighted = Tout ce qui est mis en évidence
settings-everything-else-highlighted = Tout le reste mis en évidence
settings-secondary = Secondaire
settings-switches-and-quick-settings-that-are-on-the-memo = Interrupteurs et réglages rapides activés, la barre de mémoire
settings-switches-and-quick-settings-that-are-on-the-memo-2 = Interrupteurs et réglages rapides activés, la barre de mémoire, les curseurs, l’élément sélectionné d’une liste
settings-tertiary = Tertiaire
settings-notifications-the-battery-bar = Notifications, la barre de batterie
settings-notifications-the-battery-bar-running-app-dots-n = Notifications, la barre de batterie, les points des apps ouvertes, En cours de lecture
settings-not-used = Non utilisée
settings-not-on-a-panel = { $item } n’est sur aucun panneau. Ajoutez-le avec « Ajouter un élément » pour changer son affichage.
settings-not-installed = { $name } (non installé)
settings-install-in-rivet-manager = Installer dans Rivet Manager
settings-update-rivets-colors = Mettre à jour les couleurs de Rivet
settings-updates-rivets-colors-in-matugen-and-recolors-th = Met à jour les couleurs de Rivet dans matugen et recolore le bureau tout de suite
settings-template-updated-remaking-the-colors-now = Modèle mis à jour. Les couleurs sont recalculées.
settings-template-updated-the-colors-change-the-next-time = Modèle mis à jour. Les couleurs changeront à la prochaine exécution de matugen.
settings-this-theme-has-no-secondary-or-tertiary-color-so = Ce thème n’a pas de couleur secondaire ni tertiaire, alors Rivet les tire de l’accent.
settings-font = Police
settings-text-size = Taille du texte
settings-like-the-desktop = Comme le bureau
settings-like-the-desktop-name = Comme le bureau ({ $name })
settings-small = Petit
settings-medium = Moyen
settings-large = Grand
settings-keep-a-history-of-what-you-copy = Garder un historique de ce que vous copiez
settings-turning-this-off-forgets-every-copy-pinned-ones = Désactiver cette option efface toutes les copies, même épinglées.
settings-copies-to-keep = Copies à garder
settings-pinned-copies-dont-count-toward-this = Les copies épinglées ne comptent pas.
settings-keep-the-history-after-a-restart = Garder l’historique après un redémarrage
settings-its-saved-on-this-computer-readable-only-by-your = Il est enregistré sur cet ordinateur, lisible uniquement par votre compte.
settings-add-the-clipboard-item-on-the-panels-page-or-typ = Ajoutez l’élément Presse-papiers sur la page Panneaux, ou saisissez @clip dans le lanceur.
settings-after-a-screenshot = Après une capture d’écran
settings-show-a-notification = Afficher une notification
settings-this-works-while-the-shell-shows-apps-notificati = Cela fonctionne tant que le shell affiche les notifications des apps.
settings-install-rivet-snip-to-edit-screenshots = Installez Rivet Snip pour modifier les captures d’écran.
settings-the-notification-goes-to-the-history-in-quick-se = La notification va dans l’historique des réglages rapides.
settings-show-apps-notifications = Afficher les notifications des apps
settings-past-notifications-stay-in-quick-settings = Les anciennes notifications restent dans les réglages rapides.
settings-where = Emplacement
settings-by-the-panel = Près du panneau
settings-top-left = En haut à gauche
settings-top-right = En haut à droite
settings-bottom-left = En bas à gauche
settings-bottom-right = En bas à droite
settings-width = Largeur
settings-narrow = Étroite
settings-wide = Large
settings-stays = Reste
settings-stays-for = Reste
settings-at-most = Au plus
settings-on-screen =  à l’écran
settings-apps-that-ask-for-their-own-time-keep-it-and-urg = Les apps qui demandent leur propre durée la gardent, et les urgentes restent jusqu’à ce que vous les fermiez.
settings-show-volume-and-brightness-as-they-change = Afficher le volume et la luminosité quand ils changent
settings-show-caps-lock-and-num-lock-turning-on-and-off = Afficher l’activation et la désactivation de Verr. Maj et Verr. Num
settings-top = Haut
settings-middle = Milieu
settings-bottom = Bas
settings-size = Taille
settings-bar-color = Couleur de la barre
settings-like-sliders = Comme les curseurs
settings-primary = Primaire
settings-warmth = Chaleur
settings-turn-night-light-on-in-quick-settings = Activez l’éclairage nocturne dans les réglages rapides.
settings-bind-these-in-your-compositors-settings = Associez-les à des touches dans les réglages de votre compositeur.
settings-the-launcher = Le lanceur
settings-quick-settings = Réglages rapides
settings-volume = Volume
settings-brightness = Luminosité
settings-music-and-video = Musique et vidéo
settings-do-not-disturb = Ne pas déranger
settings-the-clipboard-history = L’historique du presse-papiers
settings-another-wallpaper = Un autre fond d’écran
settings-volume-up = Augmenter le volume
settings-volume-down = Baisser le volume
settings-mute = Couper le son
settings-brightness-up = Augmenter la luminosité
settings-brightness-down = Baisser la luminosité
settings-play-pause = Lecture ou pause
settings-next-track = Piste suivante
settings-previous-track = Piste précédente
settings-random-wallpaper = Fond d’écran au hasard
settings-next-wallpaper = Fond d’écran suivant
settings-previous-wallpaper = Fond d’écran précédent
settings-the-power-menu = Le menu d’alimentation
settings-lock-the-screen = Verrouiller l’écran
settings-show-the-dock = Afficher le dock
settings-icon-size = Taille des icônes
settings-pt =  pt
settings-hide = Masquer
settings-never = Jamais
settings-auto-hide = Masquage auto
settings-smart-hide = Masquage intelligent
settings-the-dock-slides-away-until-you-move-the-pointer = Le dock se retire jusqu’à ce que vous ameniez le pointeur au bord inférieur.
settings-the-dock-shows-on-an-empty-workspace-and-slides = Le dock s’affiche sur un espace de travail vide et se retire quand une fenêtre s’ouvre.
settings-smart-hide-needs-niri-hyprland-or-mango-here-it = Le masquage intelligent nécessite niri, Hyprland ou mango ; ici, il fonctionne comme le masquage auto.
settings-keep-windows-clear-of-the-dock = Garder les fenêtres à l’écart du dock
settings-a-dot-under-apps-with-windows-open = Un point sous les apps aux fenêtres ouvertes
settings-show-open-apps-that-arent-pinned = Afficher les apps ouvertes non épinglées
settings-downloads-and-trash-at-the-end = Téléchargements et Corbeille à la fin
settings-unpin = Désépingler
settings-move-right = Déplacer à droite
settings-move-right-2 = Déplacer à droite
settings-move-left = Déplacer à gauche
settings-move-left-2 = Déplacer à gauche
settings-find-an-app-to-pin = Trouver une app à épingler…
settings-pin = Épingler…
settings-pin-an-app = Épingler une app
settings-none-yet = Aucune pour l’instant
settings-side = Côté
settings-left = Gauche
settings-right = Droite
settings-editing-shows-the-desktop-over-your-windows-drag = La modification affiche le bureau par-dessus vos fenêtres. Faites glisser un widget pour le déplacer, et son coin pour le redimensionner.
settings-edit-widgets = Modifier les widgets
settings-reset-positions = Réinitialiser les positions
settings-puts-the-widgets-back-at-their-own-sizes-on-the = Remet les widgets à leur taille d’origine, du côté choisi plus haut
settings-a-screen-of-widgets-that-opens-over-your-windows = Un écran de widgets qui s’ouvre par-dessus vos fenêtres : apps, calendrier, lecture en cours et plus encore.
settings-open-from-a-corner = Ouvrir depuis un coin
settings-off = Désactivé
settings-edit-the-hud = Modifier le HUD
settings-edit-image-opens-in = Le bouton Modifier l’image de la notification ouvre l’image dans { $name }.
settings-reset-the-hud = Réinitialiser le HUD
settings-puts-back-the-widgets-a-new-setup-has-where-it-h = Remet les widgets d’une nouvelle installation, à leur place d’origine
settings-to-open-it-with-a-key-bind-this-in-your-composit = Pour l’ouvrir avec une touche, associez ceci dans les réglages de votre compositeur.
settings-open-the-hud = Ouvrir le HUD
settings-open-in = Ouvrir dans { $name }
settings-the-weather-widget-has-no-place-yet = Le widget météo n’a pas encore de lieu.
settings-weather-place-and-units = Lieu et unités de la météo
settings-a-panel-dock-widgets-and-wallpaper-for-wayland-d = Un panneau, un dock, des widgets et un fond d’écran pour les bureaux Wayland.
settings-couldnt-save-the-style = Impossible d’enregistrer le style : { $e }
# The Cursor card on Appearance: the choice that gives the cursors of the style chosen above.
settings-cursor-match-style = Selon le style
# Under a cursor theme that came with the computer rather than with Rivet or a plugin.
settings-cursor-system = Système
# The cursor's size, beside a slider in pixels.
settings-cursor-size = Taille
settings-matugen-out-of-date = Les couleurs de Rivet dans matugen ne sont plus à jour. Mettez-les à jour pour obtenir toute la palette.
settings-couldnt-update-matugens-template = Impossible de mettre à jour le modèle de matugen : { $e }
settings-that-picture-couldnt-be-used = Cette image n’a pas pu être utilisée : { $e }
settings-rivet-menu-icon = Icône du menu Rivet

## Settings: browser colors

set-browser-colors-chromium-chrome-brave-edge-and-helium-can-take-t = Chromium, Chrome, Brave, Edge et Helium peuvent prendre la couleur du thème. Aucun n’est installé.
set-browser-colors-the-browser-changes-with-the-wallpaper-and-its-m = Le navigateur change avec le fond d’écran, et son menu indique qu’il est géré par votre organisation.
set-browser-colors-allow = Autoriser
set-browser-colors-color = Couleur
set-browser-colors-windows = Fenêtres
set-browser-colors-accent = Accent
set-browser-colors-shade = Nuance
set-browser-colors-as-it-is = Telle quelle
set-browser-colors-darker = Plus sombre
set-browser-colors-the-browser-draws-its-toolbar-a-step-lighter-tha = Le navigateur dessine sa barre d’outils un cran plus clair que sa fenêtre, donc la barre reste gris foncé.
set-browser-colors-the-whole-browser-window-takes-the-accent-which = Toute la fenêtre du navigateur prend l’accent, qui est vif avec la plupart des thèmes.
set-browser-colors-the-browser-takes-the-color-of-the-desktops-wind = Le navigateur prend la couleur des fenêtres du bureau : il est sombre quand elles le sont, avec l’accent sur ses boutons.
set-browser-colors-helium-keeps = Helium garde la couleur des fenêtres du bureau, pour que ses onglets sur le côté ne virent pas au noir.
set-browser-colors-in-the-themes-color = { $browsers } aux couleurs du thème
set-browser-colors-password-once = Rivet demande votre mot de passe une fois, pour pouvoir régler la couleur du navigateur.
set-browser-colors-that-didnt-work = Cela n’a pas marché : { $why }.
set-browser-colors-percent-darker = { $percent } % plus sombre
set-browser-colors-percent-lighter = { $percent } % plus clair

## Settings: Burrow Bubble

set-burrow-page-burrow-bubble-is-a-server-you-host-yourself-pair = Burrow Bubble est un serveur que vous hébergez vous-même. Associez-y cet ordinateur pour garder vos apps Rivetsoft identiques sur tous vos appareils.
set-burrow-page-save-your-desktop-setup-to-burrow-bubble-then-pu = Enregistrez votre configuration du bureau sur Burrow Bubble, puis récupérez-la sur un autre ordinateur.
set-burrow-page-open-import-export = Ouvrir Importer / Exporter
set-burrow-page-notes-calendar-bookmarks-edit-and-terminal-sync = Notes, Calendar, Bookmarks, Edit et Terminal se synchronisent une fois installées.
set-burrow-page-sync-is-off = La synchronisation est désactivée.
set-burrow-page-turn-each-apps-sync-on-or-off-in-its-preferences = Activez ou désactivez la synchronisation de chaque app dans ses Préférences ou dans Rivet Manager.

## Settings: colors

set-colors-from-the-wallpaper = Depuis le fond d’écran
set-colors-a-palette = Une palette
set-colors-an-accent = Un accent
set-colors-colors-come-from-the-wallpaper-in-the-shell-and = Les couleurs viennent du fond d’écran, dans le shell et toutes les apps qui lisent les couleurs du bureau.
set-colors-a-ready-made-color-set-for-the-shell-and-every-r = Un jeu de couleurs tout prêt pour le shell et les apps Rivetsoft.
set-colors-light-or-dark-an-accent-and-a-surface-color-for = Clair ou sombre, un accent et une couleur de surface, pour le shell et les apps Rivetsoft.
set-colors-base = Base
set-colors-card = Carte
set-colors-panel = Panneau
set-colors-pop-up = Fenêtre surgissante
set-colors-text = Texte
set-colors-muted = Atténué
set-colors-primary = Primaire
set-colors-secondary = Secondaire
set-colors-tertiary = Tertiaire
set-colors-button = Bouton
set-colors-make-colors-with-matugen-when-the-wallpaper-chan = Créer les couleurs avec matugen quand le fond d’écran change
set-colors-make-colors-from-the-wallpaper = Créer les couleurs à partir du fond d’écran
set-colors-the-shell-follows-the-colors-another-theme-tool = Le shell suit les couleurs qu’un autre outil de thème règle pour le bureau.
set-colors-matugen-isnt-installed-so-no-colors-are-made-pic = Installez matugen pour créer les couleurs à partir du fond d’écran, ou choisissez une palette.
set-colors-light-or-dark = Clair ou sombre
set-colors-dark = Sombre
set-colors-light = Clair
set-colors-color-style = Style de couleurs
set-colors-scheme = Jeu de couleurs
set-colors-contrast = Contraste
set-colors-lower-for-softer-colors-higher-for-stronger-ones = Plus bas pour des couleurs douces, plus haut pour des couleurs franches
set-colors-made-from = Créées à partir de
set-colors-the-shared-picture = L’image partagée
set-colors-add-rivets-colors-to-matugen = Ajouter les couleurs de Rivet à matugen
set-colors-follow-system = Comme le système
set-colors-accent = Accent
set-colors-surface = Surface
set-colors-tint-the-surface-with-the-accent = Teinter la surface avec l’accent
set-colors-any-color = N’importe quelle couleur
set-colors-from-the-accent = Depuis l’accent
set-colors-screens-picture = Image de { $screen }
set-colors-screen-shows-the-shared-picture = { $screen } (affiche l’image partagée)
set-colors-rivet-apps = Apps Rivetsoft
set-colors-rivet-apps-then-change-color = Les apps Rivetsoft changent alors de couleur avec le fond d’écran, comme le reste du bureau
set-colors-couldnt-update-matugens-config = Impossible de mettre à jour la configuration de matugen : { $e }

## Settings: network and Bluetooth

set-connect-wi-fi = Wi-Fi
set-connect-wi-fi-isnt-available-on-this-computer = Le Wi-Fi n’est pas disponible sur cet ordinateur.
set-connect-turn-wi-fi-on-to-see-networks = Activez le Wi-Fi pour voir les réseaux.
set-connect-no-networks-found = Aucun réseau trouvé.
set-connect-looking-for-networks = Recherche de réseaux…
set-connect-look-again = Rechercher à nouveau
set-connect-disconnecting = Déconnexion…
set-connect-connected = Connecté
set-connect-connecting = Connexion…
set-connect-not-connected = Non connecté
set-connect-no-cable-plugged-in = Aucun câble branché
set-connect-ethernet = Ethernet
set-connect-disconnect = Déconnecter
set-connect-connect = Connecter
set-connect-saved = Enregistré
set-connect-secured = Sécurisé
set-connect-open = Ouvert
set-connect-join = Rejoindre
set-connect-forget = Oublier
set-connect-forgets-the-password-so-joining-asks-for-it-agai = Oublie le mot de passe : il sera redemandé pour rejoindre le réseau.
set-connect-password = Mot de passe
set-connect-cancel = Annuler
set-connect-no-bluetooth-adapter-was-found-on-this-computer = Aucun adaptateur Bluetooth n’a été trouvé sur cet ordinateur.
set-connect-turn-bluetooth-on-to-see-devices = Activez le Bluetooth pour voir les appareils.
set-connect-none-paired-yet-pair-one-from-the-devices-nearby = Aucun appareil associé. Associez-en un parmi les appareils à proximité.
set-connect-looking-for-devices = Recherche d’appareils…
set-connect-none-found-make-the-device-discoverable-then-loo = Aucun appareil trouvé. Rendez l’appareil détectable, puis relancez la recherche.
set-connect-looking = Recherche…
set-connect-pairing = Association…
set-connect-pair = Associer
set-connect-removes-the-pairing-so-the-device-has-to-be-pair = Supprime l’association : l’appareil devra être associé à nouveau.
set-connect-gbps = { $speed } Gb/s
set-connect-mbps = { $speed } Mb/s
set-connect-ethernet-device = Ethernet ({ $device })
set-net-details = Détails
set-net-join-by-itself = Se connecter automatiquement
set-net-metered = Connexion limitée
set-net-apps-that-check-hold-back-big-downloads-on-a-metered = Les applications qui le vérifient reportent les gros téléchargements sur une connexion limitée.
set-net-automatic = Automatique
set-net-automatic-dhcp = Automatique (DHCP)
set-net-manual = Manuel
set-net-off = Désactivé
set-net-yes = Oui
set-net-no = Non
set-net-none = Aucun
set-net-address = Adresse
set-net-gateway = Passerelle
set-net-dns-servers = Serveurs DNS
set-net-from-the-network = Ceux du réseau
set-net-proxy = Proxy
set-net-setup-address = Adresse de configuration
set-net-where-the-proxys-setup-file-is-empty-the-network-s = L'adresse du fichier de configuration du proxy. Laissez-la vide pour utiliser celle du réseau.
set-net-apply = Appliquer
set-net-share = Partager
set-net-close = Fermer
set-net-shows-a-code-a-phones-camera-reads-to-join = Affiche un code que l'appareil photo d'un téléphone lit pour rejoindre le réseau.
set-net-code-to-join = Code pour rejoindre { $name }
set-net-point-a-phones-camera-at-the-code-to-join = Pointez l'appareil photo d'un téléphone vers le code pour rejoindre { $name }.
set-net-join-another-network = Rejoindre un autre réseau
set-net-for-a-network-that-hides-its-name-or-signs-you-in = Pour un réseau qui masque son nom ou vous connecte avec un nom d'utilisateur.
set-net-network-name = Nom du réseau
set-net-security = Sécurité
set-net-password-wpa3-only = Mot de passe, WPA3 uniquement
set-net-enterprise = Entreprise
set-net-sign-in-with = Se connecter avec
set-net-a-certificate-tls = Un certificat (TLS)
set-net-password-sent-as = Mot de passe envoyé en
set-net-username = Nom d'utilisateur
set-net-your-certificate = Votre certificat
set-net-your-key = Votre clé
set-net-keys-password = Mot de passe de la clé
set-net-networks-certificate = Certificat du réseau
set-net-choose-a-file = Choisir un fichier
set-net-without-its-certificate-the-network-isnt-checked-bef = Sans son certificat, le réseau n'est pas vérifié avant l'envoi de votre mot de passe.
set-net-hotspot = Point d'accès
set-net-8-characters-or-more = 8 caractères ou plus
set-net-shares-this-computers-connection-wi-fi-leaves-its-ow = Partage la connexion de cet ordinateur. Le Wi-Fi quitte son propre réseau tant que le point d'accès est activé.
set-bt-battery = Batterie { $pct } %
set-bt-connect-by-itself = Se connecter automatiquement
set-bt-the-device-connects-when-its-on-and-in-range = L'appareil se connecte sans demander quand il est allumé et à portée.
set-bt-does-name-show-code = { $name } affiche-t-il { $code } ?
set-bt-dont-pair = Ne pas associer
set-bt-type-code-on-name-then-press-enter = Saisissez { $code } sur { $name }, puis appuyez sur Entrée sur l'appareil.
set-bt-the-devices-pin = Le code PIN de l'appareil, souvent 0000
set-bt-the-code-the-device-shows = Le code affiché par l'appareil
set-bt-sound = Son
set-bt-send-a-file = Envoyer un fichier
set-bt-install-bluez-obex-to-send-files = Installez bluez-obex (bluez-obexd sur certains systèmes) pour envoyer des fichiers.
set-bt-sending = Envoi…
set-bt-sending-pct = Envoi… { $pct } %
set-bt-sent = Envoyé.

## Settings: controls

set-controls-reset = Réinitialiser
set-controls-copy = Copier

## Settings: default apps

set-default-apps-none-chosen = Aucune choisie
set-default-apps-every-app-that-opens-links-and-files-follows-the = Toutes les apps qui ouvrent des liens et des fichiers suivent ces choix, pas seulement celles de Rivet.
set-default-apps-no-app-installed = Aucune app installée pour ce rôle ({ $lower })
set-default-apps-couldnt-change = Impossible de changer l’app par défaut ({ $lower }) : { $e }.

## Settings: screens

set-displays-changes-not-kept-the-screens-are-back-as-they-we = Modifications annulées. Les écrans sont revenus comme avant.
set-displays-keep-these-display-settings = Garder ces réglages d’affichage ?
set-displays-keep-within = Après avoir appliqué, gardez les modifications dans les { $n } secondes, sinon elles sont annulées.
set-displays-go-back = Revenir
set-displays-keep = Garder
set-displays-kept = Gardé.
set-displays-no-screens-found = Aucun écran trouvé.
set-displays-arrangement = Disposition
set-displays-off = Éteint
set-displays-two-screens-overlap-drag-them-apart-then-apply = Deux écrans se chevauchent. Écartez-les, puis appliquez.
set-displays-drag-each-screen-to-where-it-sits-on-your-desk-o = Faites glisser chaque écran là où il se trouve sur votre bureau, ou déplacez-le avec Alt et les flèches.
set-displays-use-this-screen = Utiliser cet écran
set-displays-your-only-active-screen-cant-be-turned-off = Votre seul écran actif ne peut pas être éteint
set-displays-resolution = Résolution
set-displays-its-own = {"  "}(native)
set-displays-refresh-rate = Fréquence de rafraîchissement
set-displays-scale = Échelle
set-displays-rotation = Rotation
set-displays-none = Aucune
set-displays-variable-refresh-rate = Fréquence de rafraîchissement variable
set-displays-matches-the-screen-to-the-apps-frame-rate-freesy = Aligne l’écran sur la fréquence d’images de l’app (FreeSync, G-Sync)
set-displays-apply = Appliquer
set-displays-reset = Réinitialiser
set-displays-discard-unapplied-changes = Abandonner les modifications non appliquées
set-displays-set-them-in = Les écrans se règlent ici sous niri et Hyprland. Cette session utilise { $comp } : réglez-les dans les réglages de { $comp }.
set-displays-goes-back-in = Retour en arrière dans { $n } { $n ->
    [one] seconde
   *[other] secondes
}.
set-displays-screen-n = Écran { $n }
set-displays-alt-and-arrows-move-it = Alt et les flèches le déplacent
set-displays-looks-like = Équivaut à { $w } × { $h }
set-displays-doesnt-include = { $file } n’inclut pas encore { $ours }, donc rien de ce qui est réglé ici ne s’appliquerait.
set-displays-add-the-include = Ajouter l’inclusion à { $file }
set-displays-added-original-saved = Ajouté. L’original est enregistré sous { $file }.rivet-backup.
set-displays-adds-one-line = Ajoute une ligne à la fin de { $file }, après en avoir enregistré une copie.
set-displays-leave-the-screens-to = Laisser les écrans à { $comp }
set-displays-stop-setting-screens-here = Ne plus régler les écrans ici et laisser { $comp } les gérer à nouveau
set-displays-sets-the-screens-again = { $comp } règle à nouveau les écrans.
set-displays-hz = { $hz } Hz
set-displays-hdr = HDR
set-displays-show-hdr = Afficher cet écran en HDR
set-displays-hdr-unavailable = Le HDR n’est pas disponible : { $why }
set-displays-sdr-white = Blanc SDR
set-displays-sdr-white-help = La luminosité du blanc, en nits, dans les fenêtres non HDR. 203 est la valeur habituelle.
set-displays-color-profile = Profil colorimétrique
set-displays-color-profiles = Profils colorimétriques
set-displays-no-profile = Aucun
set-displays-choose-profile = Choisir un profil
set-displays-clear-profile = Retirer
set-displays-profile-unused = Le profil n’est pas utilisé : { $why }
set-displays-profile-path = Un profil dont le chemin contient un guillemet ne peut pas être utilisé. Renommez-le.
set-displays-turn-off = Éteindre les écrans
set-displays-turn-off-help = Une touche ou le pointeur les rallume.
set-night-schedule = S’active
set-night-by-hand = À la main
set-night-sunset-to-sunrise = Du coucher au lever du soleil
set-night-set-times = Heures fixes
set-night-place = Lieu
set-night-choose-place = Choisir un lieu
set-night-change-place = Changer de lieu
set-night-from = De
set-night-until = À
set-night-other-program = { $program } est en cours d’exécution : l’éclairage nocturne lui laisse les écrans.

## Settings: icons

set-icon-pick-icon-theme = Thème d’icônes
set-icon-pick-used-for-apps-in-the-dock-launcher-panels-and-tr = Utilisé pour les apps du dock, du lanceur, des panneaux et de la zone de notification.
set-dynamic-icons-on = Icônes sur des tuiles assorties, à vos couleurs
set-dynamic-icons-hint = Devient le thème d’icônes des apps Rivetsoft et des apps GTK et Qt, et change avec le fond d’écran et la couleur d’accent.
set-dynamic-icons-shape = Forme
set-dynamic-icons-finish = Finition
set-dynamic-icons-strength = Intensité
set-dynamic-icons-tile-color = Couleur de la tuile
set-dynamic-icons-app-icons = Icônes des apps
set-dynamic-icons-folders-and-files = Dossiers et fichiers
set-dynamic-icons-match-style = Comme le style
set-dynamic-icons-squircle = Squircle
set-dynamic-icons-circle = Cercle
set-dynamic-icons-rounded = Arrondi
set-dynamic-icons-square = Carré
set-dynamic-icons-block = Bloc
set-dynamic-icons-flat = Plat
set-dynamic-icons-shaded = Ombré
set-dynamic-icons-lit-edge = Bord éclairé
set-dynamic-icons-raised = En relief
set-dynamic-icons-ink = Encre
set-dynamic-icons-bevel = Biseauté
set-dynamic-icons-accent = Accent
set-dynamic-icons-apps-own-color = Couleur propre de l’app
set-dynamic-icons-ring = Anneau
set-dynamic-icons-full-color = En couleurs
set-dynamic-icons-tinted = Teinté
set-dynamic-icons-on-tiles = Sur tuiles
set-dynamic-icons-in-color = En couleur

## Settings: Idle & Lock

set-idle-lock-never = Jamais
set-idle-lock-1-minute = 1 minute
set-idle-lock-1-hour = 1 heure
set-idle-lock-dim-the-screen = Assombrir l’écran
set-idle-lock-lock = Verrouiller
set-idle-lock-turn-the-screens-off = Éteindre les écrans
set-idle-lock-suspend = Mettre en veille
set-idle-lock-nothing-happens-when-idle = Rien ne se passe en cas d’inactivité.
set-idle-lock-let-rivet-shell-handle-idle = Laisser Rivet Shell gérer l’inactivité
set-idle-lock-each-step-counts-from-your-last-key-press-or-mou = Chaque étape compte à partir de votre dernière frappe ou du dernier mouvement de souris. Une vidéo en lecture et Rester éveillé les retardent.
set-idle-lock-timing = Délais
set-idle-lock-not-while-music-or-a-video-plays = Pas pendant la lecture de musique ou de vidéo
set-idle-lock-any-player-that-shows-in-now-playing-counts = Tout lecteur affiché dans En cours de lecture compte.
set-idle-lock-lock-before-the-computer-sleeps = Verrouiller avant la mise en veille
set-idle-lock-lock-with = Verrouiller avec
set-idle-lock-another-program = Un autre programme
set-idle-lock-layout = Disposition
set-idle-lock-shows = Affiche
set-idle-lock-wallpaper = Fond d’écran
set-idle-lock-message = Message
set-idle-lock-back-at-2 = De retour à 14 h
set-idle-lock-these-follow-the-style-chosen-on-the-appearance = Ces options suivent le style choisi sur la page Apparence.
set-idle-lock-show-the-date = Afficher la date
set-idle-lock-show-your-picture-and-name = Afficher votre image et votre nom
set-idle-lock-show-the-battery = Afficher la batterie
set-idle-lock-show-whats-playing = Afficher la lecture en cours
set-idle-lock-anyone-at-the-computer-can-pause-or-skip-it-with = Toute personne devant l’ordinateur peut la mettre en pause ou passer au suivant sans déverrouiller.
set-idle-lock-show-suspend-restart-and-shut-down-buttons = Afficher les boutons Mettre en veille, Redémarrer et Éteindre
set-idle-lock-blur-the-wallpaper = Flouter le fond d’écran
set-idle-lock-darken-the-wallpaper = Assombrir le fond d’écran
set-idle-lock-shown-on-the-lock-screen-and-the-login-screen-su = Affiché sur l’écran de verrouillage et l’écran de connexion, par exemple qui appeler si cet ordinateur est retrouvé.
set-idle-lock-try-it = Essayer
set-idle-lock-shows-the-lock-screen-without-locking-anything-p = Affiche l’écran de verrouillage sans rien verrouiller. Appuyez sur Esc pour quitter.
set-idle-lock-command = Commande
set-idle-lock-use-a-locker-that-stays-open-until-you-unlock-sw = Utilisez un verrouilleur qui reste ouvert jusqu’au déverrouillage (swaylock sans -f).
set-idle-lock-ask-for-the-password-when-an-app-needs-administr = Demander le mot de passe quand une app a besoin des droits d’administrateur
set-idle-lock-if-another-password-prompt-is-already-running-it = Si une autre invite de mot de passe tourne déjà, c’est elle qui le demande.
set-idle-lock-bind-this-in-your-compositors-settings = Associez ceci à une touche dans les réglages de votre compositeur.
set-idle-lock-lock-the-screen = Verrouiller l’écran
set-idle-lock-loginctl-lock-session-does-the-same-while-the-sh = loginctl lock-session fait de même tant que le shell tourne.
set-idle-lock-also-running = { $d } tourne aussi, donc chaque étape aurait lieu deux fois. Arrêtez { $d }, ou désactivez cette option et laissez { $d } gérer l’inactivité.
set-idle-lock-seconds = { $n } secondes
set-idle-lock-min-s = { $min } min { $s } s
set-idle-lock-minutes = { $n } minutes
set-idle-lock-hours = { $n } heures
set-idle-lock-at-min = { $n } min
set-idle-lock-at-s = { $n } s
set-idle-lock-step-at = { $step ->
    [dim] assombrit
    [lock] verrouille
    [off] éteint l’écran
   *[suspend] met en veille
} au bout de { $time }
set-idle-lock-timing-sentence = { $steps }.

## Settings: panel items' options

set-item-opts-the-launchers-symbol = Le symbole du lanceur
set-item-opts-the-rivet-menus-symbol-and-the-items-width = Le symbole du menu Rivet et la largeur de l’élément
set-item-opts-how-the-clock-shows = L’affichage de l’horloge
set-item-opts-how-the-workspaces-show = L’affichage des espaces de travail
set-item-opts-what-the-ai-item-reads-and-shows = Ce que l’élément IA lit et affiche
set-item-opts-the-weathers-place-and-units = Le lieu et les unités de la météo
set-item-opts-how-apps-tray-icons-show = L’affichage des icônes des apps dans la zone de notification
set-item-opts-what-the-dock-item-shows = Ce qu’affiche l’élément Dock
set-item-opts-what-now-playing-shows-and-does = Ce qu’affiche et fait En cours de lecture
set-item-opts-how-the-volume-shows = L’affichage du volume
set-item-opts-how-the-brightness-shows = L’affichage de la luminosité
set-item-opts-how-the-battery-shows = L’affichage de la batterie
set-item-opts-how-the-power-menu-shows = L’affichage du menu d’alimentation
set-item-opts-the-quick-settings-symbol = Le symbole des réglages rapides
set-item-opts-options = Options
set-item-opts-item-options = Options de l’élément
set-item-opts-icon = Icône
set-item-opts-colored = En couleur
set-item-opts-solid = Uni
set-item-opts-highlight = Surbrillance
set-item-opts-solid-draws-the-icon-in-the-panels-text-color-hi = Uni dessine l’icône dans la couleur du texte du panneau. Surbrillance la dessine dans la couleur d’accent.
set-item-opts-icons = Icônes
set-item-opts-solid-draws-icons-in-the-panels-text-color-highl = Uni dessine les icônes dans la couleur du texte du panneau. Surbrillance les dessine dans la couleur d’accent.
set-item-opts-shows = Affiche
set-item-opts-show-passive-icons = Afficher les icônes passives
set-item-opts-icons-for-apps-with-nothing-to-tell-you-right-no = Icônes des apps qui n’ont rien à vous signaler pour l’instant
set-item-opts-some-older-apps-icons-only-show-if-xembed-sni-pr = Les icônes de certaines anciennes apps n’apparaissent que si xembed-sni-proxy est installé.
set-item-opts-open-apps-too = Les apps ouvertes aussi
set-item-opts-after-the-pinned-ones = Après les apps épinglées
set-item-opts-a-dot-under-open-apps = Un point sous les apps ouvertes
set-item-opts-shows-the-docks-apps-pinning-or-moving-one-here = Affiche les apps du dock. En épingler ou en déplacer une ici modifie aussi le dock.
set-item-opts-behavior = Comportement
set-item-opts-scroll-to-change-the-volume = Faire défiler pour changer le volume
set-item-opts-over-the-item-in-steps-of-5 = Sur l’élément, par pas de 5 %
set-item-opts-click-to-mute-or-unmute-the-volume-slider-is-in = Cliquez pour couper ou rétablir le son. Le curseur de volume est dans les réglages rapides.
set-item-opts-scroll-to-change-the-brightness = Faire défiler pour changer la luminosité
set-item-opts-over-the-item = Sur l’élément
set-item-opts-shows-only-on-screens-with-adjustable-brightness = Ne s’affiche que sur les écrans à luminosité réglable, comme celui d’un portable.
set-item-opts-shows-as = S’affiche ainsi  { $text }
set-item-opts-hide-while-charged = Masquer une fois chargée
set-item-opts-hidden-when-plugged-in-and-full = Masquée quand elle est branchée et pleine
set-item-opts-turns-red-at-15-when-not-charging = Passe au rouge à 15 % hors charge.
set-item-opts-symbol = Symbole
set-item-opts-panel-item-options = Options de l’élément du panneau
set-item-opts-your-systems-logo-or-the-grid-if-the-icon-theme = Le logo de votre système, ou la grille si le thème d’icônes n’en a pas.
set-item-opts-choose = Choisir…
set-item-opts-icon-name-or-picture = Nom d’icône ou image
set-item-opts-an-icon-name-such-as-start-here-or-a-picture-it = Un nom d’icône comme start-here, ou une image. Elle garde ses propres couleurs.
set-item-opts-your-systems-logo-or-the-rivet-if-the-icon-theme = Le logo de votre système, ou le rivet si le thème d’icônes n’en a pas.
set-item-opts-widest = Largeur max.
set-item-opts-pt =  pt
set-item-opts-menus-that-dont-fit-go-under = Les menus qui ne tiennent pas passent sous ».
set-item-opts-format = Format
set-item-opts-custom = Personnalisé
set-item-opts-clock-format = Format de l’horloge
set-item-opts-h-hour-i-m-p-12-hour-m-minute-a-day-b-month-d-da = %H heure  ·  %-I:%M %p sur 12 h  ·  %M minute  ·  %a jour  ·  %b mois  ·  %-d date  ·  %Y année
set-item-opts-not-a-pattern-the-clock-can-show = L’horloge ne peut pas afficher ce modèle
set-item-opts-cover = Pochette
set-item-opts-the-players-icon-when-a-track-has-none = L’icône du lecteur quand un morceau n’en a pas
set-item-opts-progress-line = Barre de progression
set-item-opts-previous-and-next-buttons = Boutons précédent et suivant
set-item-opts-visualizer = Visualiseur
set-item-opts-bars-that-move-with-the-sound = Des barres qui bougent avec le son
set-item-opts-install-pw-record-part-of-pipewire-to-show-a-vis = Installez pw-record (fourni avec PipeWire) pour afficher un visualiseur.
set-item-opts-hide-while-paused = Masquer pendant la pause
set-item-opts-click = Clic
set-item-opts-opens-the-player = Ouvre le lecteur
set-item-opts-plays-or-pauses = Lit ou met en pause
set-item-opts-a-middle-click-always-plays-or-pauses = Un clic du milieu lit ou met toujours en pause.
set-item-opts-scroll = Défilement
set-item-opts-indicator = Indicateur
set-item-opts-each-shows-its = Chacun affiche son
set-item-opts-name = Nom
set-item-opts-number = Numéro
set-item-opts-workspaces-without-a-name-show-their-number = Les espaces de travail sans nom affichent leur numéro.
set-item-opts-hide-empty-workspaces = Masquer les espaces de travail vides
set-item-opts-the-one-youre-on-always-shows = Celui où vous êtes s’affiche toujours
set-item-opts-scroll-to-switch = Faire défiler pour changer
set-item-opts-one-workspace-per-step = Un espace de travail par cran
set-item-opts-menu-layout = Disposition du menu
set-item-opts-a-list-under-the-item = Une liste sous l’élément.
set-item-opts-a-dialog-in-the-middle-of-the-screen = Un dialogue au milieu de l’écran, avec votre nom et une ligne sur chaque action.
set-item-opts-restart-and-shut-down-count-down = Se déconnecter demande d’abord. Redémarrer et Éteindre comptent 30 secondes.
set-item-opts-a-compact-row-of-symbols-under-the-item = Une rangée compacte de symboles sous l’élément.
set-item-opts-ask-before-leaving = Demander avant de quitter
set-item-opts-log-out-restart-and-shut-down-need-a-second-clic = Se déconnecter, Redémarrer et Éteindre demandent un second clic
set-item-opts-read-the-usage-of = Lire l’utilisation de
set-item-opts-hermes-agent = Hermes Agent
set-item-opts-its-last-7-days-when-its-installed = Ses 7 derniers jours, s’il est installé.
set-item-opts-the-panel-shows = Le panneau affiche
set-item-opts-used = Utilisé
set-item-opts-left = Restant
set-item-opts-unpin-all = Tout désépingler
set-item-opts-with-none-pinned-show = Sans rien d’épinglé, afficher :
set-item-opts-pin-limits-from-the-items-popup-with-none-pinned = Épinglez des limites depuis la fenêtre surgissante de l’élément. Sans rien d’épinglé, afficher :
set-item-opts-the-most-used-limit = La limite la plus utilisée
set-item-opts-with-none-pinned-show-2 = Sans rien d’épinglé, afficher
set-item-opts-pinned-limits-first = { $n } { $n ->
    [one] limite épinglée
   *[other] limites épinglées
} d’abord
set-item-opts-keys-go-in = Les clés OpenRouter et DeepSeek vont dans { $file }.
set-item-opts-most-used-limit = Limite la plus utilisée de { $provider }

## Settings: the launcher

set-launcher-apps-as = Apps en
set-launcher-grid = Grille
set-launcher-list = Liste
set-launcher-opens = S’ouvre
set-launcher-in-the-middle = Au milieu
set-launcher-from-the-panel = Depuis le panneau
set-launcher-size = Taille
set-launcher-small = Petit
set-launcher-medium = Moyen
set-launcher-large = Grand
set-launcher-icons = Icônes
set-launcher-pt =  pt
set-launcher-from-the-size = Selon la taille
set-launcher-rows = Lignes
set-launcher-fewer-show-when-the-screen-is-too-short-for-them = Moins de lignes s’affichent si l’écran n’est pas assez haut.
set-launcher-columns = Colonnes
set-launcher-mark-flatpak-snap-and-appimage-apps = Signaler les apps Flatpak, Snap et AppImage
set-launcher-opens-from-the-panel-you-clicked-opened-with-a-k = S’ouvre depuis le panneau cliqué. Ouvert avec une touche, il part du premier panneau.
set-launcher-font = Police
set-launcher-the-rest-of-the-shell-uses-the-font-set-in-appea = Le reste du shell utilise la police réglée dans Apparence.
set-launcher-show-favorites-above-the-apps = Afficher les favoris au-dessus des apps
set-launcher-in-the-launcher-press-ctrl-d-on-an-app-right-cli = Dans le lanceur, appuyez sur Ctrl+D sur une app, faites un clic droit dessus ou cliquez sur son étoile pour l’ajouter.
set-launcher-answer-sums = Calculer les opérations
set-launcher-type-12-4-or-3-5-2-then-press-enter-to-copy-the = Saisissez 12*4 ou (3+5)/2, puis appuyez sur Enter pour copier le résultat.
set-launcher-dim-the-screen = Assombrir l’écran
set-launcher-only-when-the-launcher-opens-in-the-middle = Seulement quand le lanceur s’ouvre au milieu.
set-launcher-bind-this-in-your-compositors-settings = Associez ceci à une touche dans les réglages de votre compositeur.
set-launcher-open-the-launcher = Ouvrir le lanceur
set-launcher-show = Afficher
set-launcher-show-app = Afficher { $name }
set-launcher-find-an-app-to-hide = Trouver une app à masquer…
set-launcher-hide = Masquer…
set-launcher-hide-an-app = Masquer une app
set-launcher-or-right-click-an-app-in-the-launcher = Ou faites un clic droit sur une app dans le lanceur.
set-launcher-find-files = Trouver les fichiers par leur nom et leur contenu
set-launcher-find-looks-in = Cherche dans Documents, Bureau, Téléchargements et vos coffres Rivet Notes ; ce qui est lu reste sur cet ordinateur.
set-launcher-find-also = Chercher aussi dans
set-launcher-find-leave-out = Laisser de côté
set-launcher-find-add-folder = Ajouter un dossier…
set-launcher-find-leave-out-folder = Laisser un dossier de côté…
set-launcher-find-remove-folder = Retirer { $folder }
set-launcher-find-add-folder-title = Dossier où chercher
set-launcher-find-leave-out-title = Dossier à laisser de côté
set-launcher-find-rebuild = Reconstruire l’index
set-launcher-find-reading = Lecture des fichiers : encore { $left }
set-launcher-find-on-battery = En pause sur batterie
set-launcher-find-busy = En pause tant que l’ordinateur est occupé
set-launcher-find-full = L’index est plein ({ $size }) : les nouveaux fichiers ne sont trouvés que par leur nom.
set-launcher-find-ready = { $files ->
        [one] 1 fichier indexé
       *[other] { $files } fichiers indexés
    }, { $size }

## Settings: panel and dock look

set-look-opts-accents = Accents
set-look-opts-containers = Conteneurs
set-look-opts-surfaces = Surfaces
set-look-opts-other = Autre
set-look-opts-shape = Forme
set-look-opts-corners = Coins
set-look-opts-pt =  pt
set-look-opts-opacity = Opacité
set-look-opts-outline = Contour
set-look-opts-turned-off-under-borders = Désactivé dans Bordures.
set-look-opts-always-on-in-retro = Toujours activé en Rétro.
set-look-opts-on = Activé
set-look-opts-off = Désactivé
set-look-opts-popups = Fenêtres surgissantes
set-look-opts-float = Flottantes
set-look-opts-attached = Attachées
set-look-opts-whether-menus-and-popups-float-off-the-panel-or = Si les menus et fenêtres surgissantes flottent à l’écart du panneau ou s’y rattachent
set-look-opts-color = Couleur
set-look-opts-background = Arrière-plan
set-look-opts-tint = Teinte
set-look-opts-how-much-of-the-background-color-the-surface-tak = Quelle part de la couleur d’arrière-plan la surface prend
set-look-opts-highlight = Surbrillance
set-look-opts-reset-all = Tout réinitialiser
set-look-opts-look = Aspect
set-look-opts-every-panel-and-the-dock-use-this-look-unless-yo = Tous les panneaux et le dock utilisent cet aspect, sauf si vous donnez à l’un d’eux le sien sur sa page.
set-look-opts-every-row-back-to = Toutes les lignes reviennent à { $parent }
set-look-opts-colors = Couleurs
set-look-opts-default = Par défaut
set-look-opts-blur-whats-behind-them = Flouter ce qui se trouve derrière
set-look-opts-when-theyre-see-through-on-compositors-that-can = Quand ils sont transparents, sur les compositeurs qui savent flouter, comme Softcore.
set-look-opts-outlines = Contours
set-look-opts-panels-and-the-dock-pop-ups-and-menus-and-window = Les panneaux et le dock, les fenêtres surgissantes et les menus, et les fenêtres sous Softcore.
set-look-opts-panels = Panneaux
set-look-opts-panels-and-the-dock = Les panneaux et le dock.
set-look-opts-popups-and-menus = Fenêtres surgissantes et menus
set-look-opts-quick-settings-the-launcher-notifications-and-th = Les réglages rapides, le lanceur, les notifications ainsi que l’affichage du volume et de la luminosité.
set-look-opts-windows = Fenêtres
set-look-opts-light-that-follows-the-pointer = Lumière qui suit le pointeur
set-look-opts-on-the-panels = Sur les barres
set-look-opts-a-sweep-now-and-then = Un balayage de temps en temps
set-look-opts-rests-on-battery-and-in-full-screen = Se repose sur batterie et en plein écran
set-look-opts-popups-open = Ouverture des fenêtres surgissantes
set-look-opts-spring-strength = Force du ressort
set-look-opts-still-with-animations-off = Immobile quand les animations sont désactivées
set-look-opts-in-retro-the-ink-line-round-each-window-modern-w = En Rétro, le trait d’encre autour de chaque fenêtre. Les fenêtres en Moderne gardent leur bordure.
set-look-opts-starts-from-appearance-what-you-change-here-appl = Part d’Apparence. Ce que vous modifiez ici ne s’applique qu’au dock.
set-look-opts-appearance = Apparence
set-look-opts-starts-from-appearance-what-you-change-here-appl-2 = Part d’Apparence. Ce que vous modifiez ici ne s’applique qu’aux notifications.
set-look-opts-size = Taille
set-look-opts-edge-to-edge-panels-have-square-corners = Les panneaux bord à bord ont des coins carrés.
set-look-opts-size-and-spacing = Taille et espacement
set-look-opts-font = Police
set-look-opts-width = Largeur
set-look-opts-height = Hauteur
set-look-opts-width-or-height = Largeur ou hauteur
set-look-opts-symbols-and-text-keep-their-size = Les symboles et le texte gardent leur taille.
set-look-opts-between-items = Entre les éléments
set-look-opts-from-the-screens-edge = Depuis le bord de l’écran
set-look-opts-how-far-the-panel-floats-from-the-screens-edges = La distance entre le panneau flottant et les bords de l’écran
set-look-opts-edge-to-edge-panels-sit-on-the-edge = Les panneaux bord à bord sont collés au bord
set-look-opts-space-before-windows = Espace avant les fenêtres
set-look-opts-starts-from-appearance-what-you-change-here-appl-3 = Part d’Apparence. Ce que vous modifiez ici ne s’applique qu’à ce panneau.
set-look-opts-back-to = Revenir à { $parent } : { $shows }
set-look-opts-float-under = Flottantes sous { $pct } % d’opacité.
set-look-opts-radius-pt = { $n } pt

## Settings: pages

set-nav-your-picture-and-the-place-the-weather-is-for = Votre compte et votre lieu météo
set-nav-accounts-every-rivet-app-can-use = Les comptes que les apps Rivetsoft peuvent utiliser
set-nav-your-own-server-and-what-the-apps-sync-with-it = Votre propre serveur, et ce que les apps y synchronisent
set-nav-your-setup-as-a-profile-export-it-import-one-or = Votre configuration, enregistrée dans un fichier : exportez-la, importez-en une ou gardez-la sur Burrow Bubble
set-nav-the-desktop-picture-and-how-a-new-one-appears = L’image du bureau et la façon dont une nouvelle apparaît
set-nav-colors-text-and-the-look-of-panels-and-windows = Les couleurs, le texte et l’aspect des panneaux et des fenêtres
set-nav-other-apps-that-take-the-themes-colors = D’autres apps qui prennent les couleurs du thème
set-nav-wired-connections-and-wi-fi-networks-to-join-or = Les connexions filaires, et les réseaux Wi-Fi à rejoindre ou à oublier
set-nav-devices-to-pair-connect-and-forget = Les appareils à associer, connecter et oublier
set-nav-vpn-connections-tailscale-and-zerotier = Les connexions VPN, Tailscale et ZeroTier
set-nav-where-sound-plays-and-records-and-how-loud-each = Où le son est lu et enregistré, et le volume de chaque app
set-nav-the-bars-along-the-screens-edges-and-the-items-o = Les barres le long des bords de l’écran et leurs éléments
set-nav-pinned-and-open-apps-along-the-bottom = Les apps épinglées et ouvertes en bas de l’écran
set-nav-widgets-on-the-desktop = Widgets sur le bureau
set-nav-how-the-launcher-looks-and-what-it-answers-as-yo = L’aspect du lanceur et ce qu’il répond pendant que vous saisissez
set-nav-notifications-on-screen-volume-and-brightness-an = Notifications, et volume et luminosité à l’écran
set-nav-resolution-scale-rotation-and-arrangement-of-eac = Résolution, échelle, disposition et éclairage nocturne
set-nav-what-happens-when-the-computer-is-idle-and-the-l = Ce qui se passe quand l’ordinateur est inactif, et l’écran de verrouillage
set-nav-what-you-copied-lately-to-copy-again = Ce que vous avez copié récemment, à copier de nouveau
set-nav-the-apps-that-open-links-folders-and-each-kind-o = Les apps qui ouvrent les liens, les dossiers et chaque type de fichier
set-nav-plugins-that-add-to-the-shell-and-commands-that = Les plugins qui enrichissent le shell, et les commandes lancées sur des événements
set-nav-the-compositors-windows-columns-keyboard-pointer = Comment Softcore dispose les fenêtres, avec son clavier, son pointeur et ses touches
set-nav-settings = Réglages
settings-window-title = Réglages de Rivet Shell

## Settings: palettes

set-palette-pick-all = Toutes
set-palette-pick-dark = Sombres
set-palette-pick-light = Claires
set-palette-pick-none = Aucune
set-palette-pick-the-accent-above = L’accent ci-dessus

## Settings: the panel editor

set-panel-editor-not-attached = Non rattaché
set-panel-editor-every-screen = tous les écrans
set-panel-editor-new-panel = Nouveau panneau
set-panel-editor-new-panel-2 = +  Nouveau panneau
set-panel-editor-adds-a-panel-along-the-bottom-of-the-screen = Ajoute un panneau le long du bas de l’écran
set-panel-editor-close = Fermer
set-panel-editor-no-panels-add-one-to-put-the-clock-the-launcher = Aucun panneau. Ajoutez-en un pour placer l’horloge, le lanceur et le reste le long d’un bord de l’écran.
set-panel-editor-show-the-handle = Afficher la poignée
set-panel-editor-shows-past-the-panel-while-the-sub-panel-is-roll = Apparaît au-delà du panneau quand le sous-panneau est replié, pour indiquer où arrêter le pointeur pour l’ouvrir.
set-panel-editor-shape = Forme
set-panel-editor-length = Longueur
set-panel-editor-pt =  pt
set-panel-editor-thickness = Épaisseur
set-panel-editor-placed = Placement
set-panel-editor-top = Haut
set-panel-editor-middle = Milieu
set-panel-editor-bottom = Bas
set-panel-editor-left = Gauche
set-panel-editor-center = Centre
set-panel-editor-right = Droite
set-panel-editor-from-the-panel = Depuis le panneau
set-panel-editor-how-far-from-the-panels-bar-it-sits-below-zero-i = Sa distance à la barre du panneau. Sous zéro, il chevauche le bord de la barre.
set-panel-editor-opacity = Opacité
set-panel-editor-color = Couleur
set-panel-editor-name = Nom
set-panel-editor-attached-to = Rattaché à
set-panel-editor-position = Position
set-panel-editor-floating = Flottant
set-panel-editor-edge-to-edge = Bord à bord
set-panel-editor-islands = Îlots
set-panel-editor-each-group-floats-as-its-own-pill-and-clicks-bet = Chaque groupe flotte dans sa propre pastille, et les clics entre elles atteignent vos fenêtres.
set-panel-editor-screen = Écran
set-panel-editor-every-screen-2 = Tous les écrans
set-panel-editor-fit = Ajusté
set-panel-editor-as-long-as-its-items-need = Aussi long que ses éléments l’exigent
set-panel-editor-hide = Masquer
set-panel-editor-never = Jamais
set-panel-editor-auto-hide = Masquage auto
set-panel-editor-smart-hide = Masquage intelligent
set-panel-editor-this-sub-panel-isnt-attached-to-a-panel-so-it-do = Ce sous-panneau n’est rattaché à aucun panneau, il ne s’affiche donc pas. Choisissez-en un pour le faire réapparaître.
set-panel-editor-opening = Ouverture
set-panel-editor-when-opened = Une fois ouvert
set-panel-editor-rolls-back-up = Se replie
set-panel-editor-stays-open = Reste ouvert
set-panel-editor-rolls-up-after = Se replie après
set-panel-editor-how-long-it-stays-once-the-pointer-leaves-it = Combien de temps il reste une fois que le pointeur le quitte
set-panel-editor-how-much-of = Part de { $side ->
    [height] la hauteur de l’écran
   *[width] la largeur de l’écran
} occupée par le panneau
set-panel-editor-it-stays-open-keeping-its-room-from-windows-unti = Il reste ouvert, en gardant sa place libre de fenêtres, jusqu’à ce que son bouton ou sa touche le ferme.
set-panel-editor-pause-on-that-edge-of-the-panel-or-on-the-small = Arrêtez le pointeur sur ce bord du panneau, ou sur la petite poignée au-delà
set-panel-editor-join-it-to-the-panel-like-a-drawer-pulled-out-of = Le rattacher au panneau, comme un tiroir qu’on en sort
set-panel-editor-match-the-panels-length-and-place = Reprendre la longueur et la position du panneau
set-panel-editor-key = Touche
set-panel-editor-bind-this-in-your-compositors-settings = Associez ceci à une touche dans les réglages de votre compositeur.
set-panel-editor-open-or-close-it = L’ouvrir ou le fermer
set-panel-editor-open-when-the-pointer-pauses = Ouvrir quand le pointeur s’arrête { $edge ->
    [top] sous le panneau
    [bottom] au-dessus du panneau
    [left] à droite du panneau
   *[right] à gauche du panneau
}
set-panel-editor-smart-hide-needs-niri-hyprland-or-mango-here-it = Le masquage intelligent nécessite niri, Hyprland ou mango ; ici, il fonctionne comme le masquage auto.
set-panel-editor-smart-hide-about = Le panneau s’affiche sur un espace de travail vide et se retire quand une fenêtre s’ouvre. Le bord { $edge ->
    [top] supérieur
    [bottom] inférieur
    [left] gauche
   *[right] droit
} le fait revenir.
set-panel-editor-add-sub-panel = Ajouter un sous-panneau
set-panel-editor-a-panel-that-rolls-out-from-under-this-one-when = Un panneau qui se déplie sous celui-ci quand vous le demandez
set-panel-editor-duplicate = Dupliquer
set-panel-editor-move-earlier = Avancer
set-panel-editor-panels-on-the-same-edge-stack-earlier-ones-sit-c = Les panneaux d’un même bord s’empilent ; les premiers sont les plus proches du bord
set-panel-editor-move-later = Reculer
set-panel-editor-remove-sub-panel = Retirer le sous-panneau
set-panel-editor-remove-panel = Retirer le panneau
set-panel-editor-items = Éléments
set-panel-editor-drag-to-reorder-or-move-between-zones = Faites glisser pour réordonner ou changer de zone
set-panel-editor-opens-this-sub-panel = Ouvre ce sous-panneau
set-panel-editor-not-part-of-the-shell-yet = Pas encore intégré au shell
set-panel-editor-remove-from-the-panel = Retirer du panneau
set-panel-editor-width-drag-or-click-to-type-a-value = Largeur : faites glisser, ou cliquez pour saisir une valeur
set-panel-editor-put-in-a-group = Mettre dans un groupe
set-panel-editor-anchored-in-the-middle = Ancré au milieu
set-panel-editor-anchor-in-the-middle = Ancrer au milieu
set-panel-editor-anchor-item = Ancrer { $item }
set-panel-editor-new-group = Nouveau groupe
set-panel-editor-remove-from-group = Retirer du groupe
set-panel-editor-remove-item = Retirer { $item } du panneau
set-panel-editor-empty-drop-items-here = Vide · Déposez des éléments ici
set-panel-editor-add-item = +  Ajouter un élément
set-panel-editor-added = Ajouté
set-panel-editor-opens-this-sub-panel-right-click-it-to-keep-the = Ouvre ce sous-panneau. Faites un clic droit pour le garder ouvert.
set-panel-editor-a-plugin = Un plugin
set-panel-editor-items-that-dont-fit-are-hidden-from-the-middle-o = Les éléments qui ne tiennent pas sont masqués en partant du milieu.
set-panel-editor-none = Aucun
set-panel-editor-shade = Nuance
set-panel-editor-hue = Teinte
set-panel-editor-hex-code = Code hexadécimal
set-panel-editor-to-make-a-group-point-at-an-item-above-and-click = Pour créer un groupe, pointez un élément ci-dessus et cliquez sur son anneau.
set-panel-editor-to-move-an-item-to-another-group-click-its-numbe = Pour déplacer un élément vers un autre groupe, cliquez sur son numéro dans la liste ci-dessus.
set-panel-editor-groups-that-touch-fuse-into-one-shape = Les groupes qui se touchent fusionnent en une seule forme
set-panel-editor-background = Arrière-plan
set-panel-editor-soft = Doux
set-panel-editor-fade = Dégradé
set-panel-editor-fades-the-background-to-a-darker-shade-along-the = Fait passer l’arrière-plan à une nuance plus sombre le long du panneau
set-panel-editor-group-background-opacity = Opacité de l’arrière-plan des groupes
set-panel-editor-text = Texte
set-panel-editor-automatic = Automatique
set-panel-editor-width = Largeur
set-panel-editor-height = Hauteur
set-panel-editor-the-panels = Celle du panneau
set-panel-editor-its-own = La sienne
set-panel-editor-group-height = Hauteur du groupe
set-panel-editor-at-the-panels-height-the-group-fills-the-panel-e = À la hauteur du panneau, le groupe remplit le panneau d’un bord à l’autre
set-panel-editor-size = Taille
set-panel-editor-min-height = Hauteur min.
set-panel-editor-min-width = Largeur min.
set-panel-editor-off = Désactivé
set-panel-editor-group-min-length = Longueur min. du groupe
set-panel-editor-keeps-the-group-at-least-this-long = Garde au groupe au moins cette longueur
set-panel-editor-align = Aligner
set-panel-editor-shows = Affiche
set-panel-editor-all-its-items = Tous ses éléments
set-panel-editor-its-first-item = Son premier élément
set-panel-editor-its-first-items = Ses { $n } premiers éléments
set-panel-editor-group-shows = Le groupe affiche
set-panel-editor-group-of = Groupe de { $item }
set-panel-editor-group-n = Groupe { $n }
set-panel-editor-group-n-names = Groupe { $n } · { $names }
set-panel-editor-group-n-colon-names = Groupe { $n } : { $names }
set-panel-editor-the-rest-fold-behind-an-arrow = le reste se replie derrière une flèche
set-panel-editor-its-items-stay-on-the-panel = Ses éléments restent sur le panneau
set-panel-editor-panel-n = Panneau { $n }
set-panel-editor-list-sep = {", "}
set-panel-editor-and = { $first } et { $last }
set-panel-editor-shares-a-row = Partage une rangée avec { $panels }.
set-panel-editor-overlaps = Chevauche { $panels }, il passe donc à la rangée suivante.
set-panel-editor-slides-away = Le panneau se retire jusqu’à ce que vous ameniez le pointeur au bord { $edge ->
    [top] supérieur
    [bottom] inférieur
    [left] gauche
   *[right] droit
} de l’écran.
set-panel-editor-in-group = Dans le groupe { $n }
set-panel-editor-under-panel = Sous le panneau { $n }
set-panel-editor-panel-n-edge = Panneau { $n } ({ $edge })
set-panel-editor-on-this-panel = SUR CE PANNEAU
set-panel-editor-ungroup-n = Dégrouper { $n }

## Settings: plugins

set-plugins-couldnt-get-the-plugin-list = Impossible d’obtenir la liste des plugins.
set-plugins-get-plugins = Obtenir des plugins
set-plugins-all = Tous
set-plugins-official = Officiels
set-plugins-third-party = Tiers
set-plugins-third-party-2 = Tiers
set-plugins-on = Activé
set-plugins-turn-on = Activer
set-plugins-installing = Installation…
set-plugins-revoked = Révoqué
set-plugins-install = Installer
set-plugins-view-source = Voir le code source
set-plugins-getting-the-plugins-other-people-have-shared = Récupération des plugins partagés par d’autres…
set-plugins-try-again = Réessayer
set-plugins-plugins-other-people-share-will-be-listed-here = Les plugins partagés par d’autres apparaîtront ici.
set-plugins-a-plugin-can-do-anything-you-can-so-turn-on-only = Un plugin peut faire tout ce que vous pouvez faire : n’activez que ceux en qui vous avez confiance.
set-plugins-no-plugins-yet-put-one-in-your-plugins-folder-an = Aucun plugin pour l’instant. Trouvez-en avec Obtenir des plugins.
set-plugins-working = En cours…
set-plugins-remove-name = Retirer { $name }
set-plugins-settings = Réglages
set-plugins-on-a-panel = Sur un panneau
set-plugins-add-to-panel = Ajouter au panneau
set-plugins-puts-its-item-on-the-first-panel-move-it-on-the = Place son élément sur le premier panneau. Déplacez-le depuis la page Panneaux.
set-plugins-remove-plugin = Retirer le plugin
set-plugins-remove-q = Retirer { $name } ?
set-plugins-your-settings-for-it-are-kept = Vos réglages pour ce plugin sont conservés.
set-plugins-your-command-can-read = Votre commande peut lire { $vars }{ $values }
set-plugins-choose = Choisir…
set-plugins-get-plugins-2 = Obtenir des plugins…
set-plugins-open-plugins-folder = Ouvrir le dossier des plugins
set-plugins-run-a-command-of-your-own-when-one-of-these-happ = Lancez une commande de votre choix quand l’un de ces événements se produit.
set-plugins-a-command = une commande
set-plugins-command = Commande
set-plugins-update-to = Mettre à jour vers { $version }
set-plugins-is-updated = { $name } est mis à jour vers la version { $version }.
set-plugins-is-installed = { $name } est installé. Activez-le pour l’utiliser.
set-plugins-is-removed = { $name } est retiré.
set-plugins-needs = Nécessite { $app }
set-plugins-by = par { $author }
set-plugins-version = version { $version }
set-plugins-revoked-why = Révoqué : { $why }

## Settings: presets

set-presets-custom = Personnalisé
set-presets-changed-in-advanced-pick-one-to-use-it-instead = Modifié dans Avancé. Choisissez-en un pour l’utiliser à la place.

## Settings: Import & Export

set-profiles-page-studio = Studio
set-profiles-page-laptop = Ordinateur portable
set-profiles-page-living-room = Salon
set-profiles-page-reading-the-servers-profiles = Lecture des configurations du serveur…
set-profiles-page-exporting = Exportation…
set-profiles-page-opening = Ouverture…
set-profiles-page-looking-for-burrow-bubble = Recherche de Burrow Bubble…
set-profiles-page-profile-name = Nom de la configuration
set-profiles-page-export = Exporter…
set-profiles-page-import = Importer…
set-profiles-page-screens-network-and-idle-times-stay-with-each-co = Les écrans, le réseau et les délais d’inactivité restent propres à chaque ordinateur.
set-profiles-page-export-profile = Exporter la configuration
set-profiles-page-import-profile = Importer une configuration
set-profiles-page-undo = Annuler
set-profiles-page-its-the-same-as-your-setup-now = Identique à votre configuration actuelle.
set-profiles-page-its-wallpaper-didnt-come-with-it-so-yours-stays = Son fond d’écran n’a pas suivi, le vôtre est donc conservé.
set-profiles-page-apply = Appliquer
set-profiles-page-cancel = Annuler
set-profiles-page-your-setup-now-is-kept-so-you-can-undo-this = Votre configuration actuelle est conservée, vous pourrez donc revenir en arrière.
set-profiles-page-pair-this-computer-on-the-burrow-bubble-page-to = Associez cet ordinateur pour garder vos configurations sur votre serveur.
set-profiles-page-open-burrow-bubble = Ouvrir Burrow Bubble
set-profiles-page-save-to-burrow-bubble = Enregistrer dans Burrow Bubble
set-profiles-page-reading = Lecture…
set-profiles-page-no-profiles-on-the-server-yet = Aucune configuration sur le serveur pour l’instant.
set-profiles-page-delete-profile = Supprimer la configuration
set-profiles-page-keep-it = Le garder
set-profiles-page-delete = Supprimer
set-profiles-page-preview = Aperçu
set-profiles-page-saving-to-burrow-bubble = Enregistrement dans Burrow Bubble…
set-profiles-page-downloading = Téléchargement…
set-profiles-page-deleting = Suppression…
set-profiles-page-applied-but-style = { $name } appliqué, mais impossible de changer le style : { $e }
set-profiles-page-put-back = Configuration d’avant { $name } rétablie.
set-profiles-page-rivet-shell-profiles = Configurations Rivet Shell
set-profiles-page-puts-back-from-before = Rétablit votre configuration d’avant l’application de { $name } le { $day }.
set-profiles-page-settings-change = { $n ->
    [one] { $n } réglage change
   *[other] { $n } réglages changent
}
set-profiles-page-day = { $day } { $month } { $year }
set-profiles-page-exported = { $name } exporté.
set-profiles-page-saved-to-burrow = { $name } enregistré dans Burrow Bubble.
set-profiles-page-applied = { $name } appliqué.
set-profiles-page-from = De { $computer } · { $day }
set-profiles-page-apply-q = Appliquer { $name } ?

## Settings: Softcore

set-softcore-page-remove = Retirer
set-softcore-page-add = Ajouter
set-softcore-page-no-other-bars-or-docks-are-open-type-ones-name = Aucune autre barre ni aucun autre dock n’est ouvert. Saisissez un nom.
set-softcore-page-a-surfaces-name-then-enter = Le nom d’une surface, puis Enter
set-softcore-page-surface-name = Nom de la surface
set-softcore-page-surface-panels = Panneaux
set-softcore-page-surface-dock = Dock
set-softcore-page-surface-popups = Menus et fenêtres surgissantes
set-softcore-page-surface-notifications = Notifications
set-softcore-page-surface-osd = Indicateur de volume et de luminosité
set-softcore-page-follows = Suit
set-softcore-page-set = Défini
set-softcore-page-automatic = Automatique
set-softcore-page-custom = Personnalisé
set-softcore-page-not-set = Non défini
set-softcore-page-back-to-softcores-own-value = Revenir à la valeur de Softcore
set-softcore-page-try-again = Réessayer
set-softcore-page-reading-softcores-settings = Lecture des réglages de Softcore…
set-softcore-page-accent = Accent
set-softcore-page-secondary = Secondaire
set-softcore-page-tertiary = Tertiaire
set-softcore-page-key-bindings = Raccourcis
set-softcore-page-close-all = Tout fermer
set-softcore-page-open-all = Tout ouvrir
set-softcore-page-gaps-border-width-corners-and-shadows-are-set-un = Les espacements, l’épaisseur des bordures, les coins et les ombres se règlent sous Aspect des fenêtres, sur la page Apparence.
set-softcore-page-one-color = Une couleur
set-softcore-page-two-colors = Deux couleurs
set-softcore-page-automatic-follows-the-theme-accent-secondary-and = Automatique suit le thème. Accent, Secondaire et Tertiaire restent tels quels.
set-softcore-page-leave-rivets-surfaces-out-rivet-shell-blurs-behi = Laissez de côté les surfaces de Rivet : Rivet Shell floute lui-même ce qu’il y a derrière.
set-softcore-page-for-other-bars-and-docks-all-of-a-surfaces-recta = Pour les autres barres et docks. Tout le rectangle d’une surface est flouté : choisissez celles qui remplissent le leur.
set-softcore-page-of-your-own-n = { $count } à vous
set-softcore-page-no-action = Aucune action
set-softcore-page-action = Action
set-softcore-page-remove-this-binding = Retirer ce raccourci
set-softcore-page-remove-label = Retirer { $label }
set-softcore-page-no-bindings-of-your-own-yet = Aucun raccourci à vous pour l’instant.
set-softcore-page-keys = Touches
set-softcore-page-window-rules-named-workspaces-and-startup-progra = Les règles de fenêtres, les espaces de travail nommés et les programmes au démarrage se trouvent dans le fichier de réglages de Softcore.
set-softcore-page-settings-couldnt-be-read = Impossible de lire les réglages de Softcore.
set-softcore-page-didnt-take-that = Softcore n’a pas accepté cela : { $why }.
set-softcore-page-own-bindings-stay = Les raccourcis propres à Softcore restent aussi, sauf s’ils sont désactivés sous Clavier.
set-softcore-page-settings-n = { $count ->
    [one] { $count } réglage
   *[other] { $count } réglages
}
set-softcore-page-settings-changed = { $count ->
    [one] { $count } réglage
   *[other] { $count } réglages
} · modifiés : { $changed }

## Settings: sound

set-sound-volume = Volume
set-sound-reading = Lecture…
set-sound-no-microphones-found = Aucun microphone trouvé.
set-sound-no-sound-devices-found = Aucun périphérique audio trouvé.
set-sound-in-use = Utilisé
set-sound-in-use-on = Utilisé · { $sub }
set-sound-use = Utiliser
set-sound-records-from-this-microphone = Enregistre depuis ce microphone
set-sound-plays-sound-here-and-moves-the-apps-playing-to-i = Joue le son ici et y déplace les apps en cours de lecture
set-sound-mute = Couper le son
set-sound-plays-on = Joue sur
set-sound-couldnt-be-read = Impossible de lire le son : { $e }.

## Settings: apps in the theme's colors

set-themed-apps-none-of-kitty-ghostty-alacritty-foot-zed-or-btop = Ni kitty, ni Ghostty, ni Alacritty, ni foot, ni Zed n’est installé.
set-themed-apps-each-one-turned-on-changes-with-the-wallpaper = Chacun de ceux activés change avec le fond d’écran.
set-themed-apps-it-shows-in-windows-opened-after-a-change = {" "}Visible dans les fenêtres ouvertes après un changement.
set-themed-apps-add-the-line = Ajouter la ligne
set-themed-apps-install-qt6ct-to-give-qt-apps-such-as-ladybird-t = Installez qt6ct pour donner les couleurs du thème aux apps Qt comme Ladybird.
set-themed-apps-qt-apps-in-the-themes-colors = Apps conçues avec Qt aux couleurs du thème
set-themed-apps-use-these-colors = Utiliser ces couleurs
set-themed-apps-sets-the-color-scheme-in-qt6ct-everything-else-i = Définit le jeu de couleurs dans qt6ct. Le reste de ses réglages ne change pas.
set-themed-apps-qt6ct-has-colors-of-its-own-chosen = qt6ct a ses propres couleurs choisies.
set-themed-apps-open-qt-apps-change-within-a-few-seconds-older-o = Les apps Qt ouvertes changent en quelques secondes ; les plus anciennes à leur prochain démarrage.
set-themed-apps-adds-line-to = Ajoute « { $line } » à { $file }. Le reste du fichier ne change pas.
set-themed-apps-couldnt-add-the-line = Impossible d’ajouter la ligne à { $file } : { $e }
set-themed-apps-reads-the-colors-once = { $app } lit les couleurs dès que { $file } contient la ligne « { $line } ».
set-themed-apps-session-names-qt-theme = Cette session définit { $theme } comme thème de plateforme de Qt, les apps Qt utilisent donc celui-ci.
set-themed-apps-couldnt-set-qt6ct = Impossible de définir le jeu de couleurs de qt6ct : { $e }

## Settings: you

set-user-page-choose-a-picture = Choisir une image…
set-user-page-your-picture = Votre image
set-user-page-remove = Retirer
set-user-page-your-picture-shows-on-the-lock-screen-the-login = Votre image apparaît sur l’écran de verrouillage, l’écran de connexion et l’élément Utilisateur du panneau.
set-user-page-picture-couldnt-be-removed = Impossible de retirer l’image : { $e }

## Settings: VPNs

set-vpn-page-disconnecting = Déconnexion…
set-vpn-page-connecting = Connexion…
set-vpn-page-reading = Lecture…
set-vpn-page-no-vpns-yet-add-a-wireguard-or-openvpn-connectio = Aucun VPN pour l’instant. Ajoutez une connexion WireGuard ou OpenVPN à NetworkManager, ou installez Tailscale ou ZeroTier.
set-vpn-page-connect = Connecter
set-vpn-page-disconnect = Déconnecter
set-vpn-page-allow = Autoriser
set-vpn-page-exit-node = Nœud de sortie
set-vpn-page-sends-all-of-this-computers-traffic-through-anot = Fait passer tout le trafic de cet ordinateur par un autre ordinateur de votre tailnet.
set-vpn-page-none = Aucun
set-vpn-page-join = Rejoindre
set-vpn-page-leave = Quitter
set-vpn-page-not-joined = Non rejoint
set-vpn-page-joining = Connexion au réseau…
set-vpn-page-forget = Oublier
set-vpn-page-takes-the-network-off-this-list = Retire le réseau de cette liste.
set-vpn-page-import-a-file = Importer un fichier
set-vpn-page-a-wireguard-conf-or-openvpn-ovpn-file = Un fichier WireGuard .conf ou OpenVPN .ovpn.
set-vpn-page-a-wireguard-conf-file = Un fichier WireGuard .conf.
set-vpn-page-none-yet-import-a-wireguard-or-openvpn-file = Aucune pour l'instant. Importez un fichier WireGuard ou OpenVPN.
set-vpn-page-removes-the-connection-from-this-computer = Supprime la connexion de cet ordinateur.
set-vpn-page-vpn-files = Fichiers VPN
set-vpn-page-network-id = ID du réseau
set-vpn-page-join-network = Rejoindre le réseau
set-vpn-page-a-networks-id-is-16-letters-and-digits-from-whoe = L’ID d’un réseau compte 16 lettres et chiffres ; il vous est donné par la personne qui gère le réseau.
set-vpn-page-the-vpn-block-switches = Le VPN que la tuile active
set-vpn-page-tailscale-login = Connectez-vous en lançant « tailscale login » dans un terminal.
set-vpn-page-password-once-tailscale = Rivet vous demande votre mot de passe une seule fois, pour pouvoir activer et désactiver Tailscale.
set-vpn-page-password-once-zerotier = Rivet vous demande votre mot de passe une seule fois, pour pouvoir voir et rejoindre les réseaux ZeroTier.

## Settings: wallpaper

set-wallpaper-wallpaper-folder = Dossier des fonds d’écran
set-wallpaper-wallpaper = Fond d’écran
set-wallpaper-all-screens = Tous les écrans
set-wallpaper-use-the-shared-picture = Utiliser l’image partagée
set-wallpaper-show-the-shared-wallpaper-on-this-screen = Afficher le fond d’écran partagé sur cet écran
set-wallpaper-shows-on-every-screen-that-doesnt-have-its-own-p = S’affiche sur chaque écran qui n’a pas sa propre image (marqués •).
set-wallpaper-shows-the-shared-picture = { $screen } affiche l’image partagée. Changez-la pour lui donner la sienne.
set-wallpaper-no-wallpaper = Aucun fond d’écran
set-wallpaper-picture-not-found = Image introuvable
set-wallpaper-a-plain-background = Un fond uni
set-wallpaper-in-the-themes-colors = Aux couleurs du thème
set-wallpaper-change = Changer…
set-wallpaper-pictures-from-the-wallpaper-folder = Images du dossier des fonds d’écran
set-wallpaper-choose-a-file = Choisir un fichier…
set-wallpaper-a-picture-from-anywhere-with-the-file-picker = Une image de n’importe où, avec le sélecteur de fichiers
set-wallpaper-no-wallpaper-2 = Aucun fond d’écran
set-wallpaper-a-plain-background-in-the-themes-colors = Un fond uni aux couleurs du thème
set-wallpaper-has-its-own-picture = { $screen } a sa propre image.

## Settings: weather

set-weather-opts-place = Lieu
set-weather-opts-no-place-chosen-yet = Aucun lieu choisi pour l’instant
set-weather-opts-city-or-town = Ville
set-weather-opts-find = Chercher
set-weather-opts-looking = Recherche…
set-weather-opts-no-place-by-that-name-check-the-spelling-or-try = Aucun lieu de ce nom. Vérifiez l’orthographe ou essayez une ville plus grande à proximité.
set-weather-opts-units = Unités
set-weather-opts-f-mph = °F, mph
set-weather-opts-open-meteo-is-asked-for-the-weather-here-every-1 = La météo d’ici est demandée à Open-Meteo toutes les 15 minutes.

## Settings: window look

set-window-look-borders-can-follow-the-accent-and-change-with-th = Les bordures peuvent suivre l’accent et changer avec le fond d’écran.
set-window-look-windows = Fenêtres
set-window-look-focused-windows-border-in-the-accent-color = Bordure de la fenêtre active dans la couleur d’accent
set-window-look-gaps-between-windows = Espacement entre les fenêtres
set-window-look-px =  px
set-window-look-gaps-at-the-screens-edges = Espacement aux bords de l’écran
set-window-look-border = Bordure
set-window-look-rounded-corners = Coins arrondis
set-window-look-unfocused-windows = Fenêtres inactives
set-window-look-opaque = % d’opacité
set-window-look-border-colors-are-on-the-softcore-page = Les couleurs des bordures se trouvent sur la page Softcore.
set-window-look-shadows-under-windows = Ombres sous les fenêtres
set-window-look-set-in-own-settings = Réglez les espacements, les bordures et les coins dans les réglages de { $comp }.
set-window-look-set-here = Régler ici les espacements, les bordures et les coins de { $comp }
set-window-look-doesnt-include = { $file } ne l’inclut pas encore, ces réglages ne s’appliquent donc pas.
set-window-look-adds-one-line = Ajoute une ligne à la fin de { $file } pour que ces réglages s’appliquent. Une copie de l’original est d’abord enregistrée.{ $niri ->
    [yes] {" "}Nécessite niri 25.11 ou plus récent.
   *[no] {""}
}
set-font-pick-like-appearance = Comme Apparence ({ $name })

## The items a panel can show (Settings > Panels): item-ID is its name, item-ID-about what it is.

item-launcher = Apps
item-launcher-about = Ouvre le lanceur
item-workspaces = Espaces de travail
item-workspaces-about = Les espaces de travail de niri, Hyprland ou Sway
item-window-title = Titre de la fenêtre
item-window-title-about = Le titre de la fenêtre active
item-app-menu = Menu de l’app
item-app-menu-about = Le menu Rivet, puis les menus de l’app active
item-clock = Horloge
item-clock-about = Cliquez pour afficher un calendrier
item-media = En cours de lecture
item-media-about = Ce qui est en cours de lecture, avec sa pochette. Cliquez pour le lecteur.
item-system = Processeur et mémoire
item-system-about = La charge de l’ordinateur
item-volume = Volume
item-volume-about = Cliquez pour couper le son, faites défiler pour régler le volume
item-brightness = Luminosité
item-brightness-about = Faites défiler pour régler la luminosité (ordinateurs portables)
item-network = Réseau
item-network-about = Wi-Fi ou filaire. Cliquez pour choisir un réseau.
item-bluetooth-about = Cliquez pour connecter ou associer des appareils
item-battery = Batterie
item-battery-about = Cliquez pour la charge, le temps restant et le mode d’alimentation
item-ai = Utilisation de l’IA
item-ai-about = Les limites des forfaits Claude, Codex et autres
item-softcore-about = La disposition, les barres de titre, les espacements et l’écran de cet espace de travail. Uniquement sur Softcore.
item-weather = Météo
item-weather-about = Le ciel et la température. Cliquez pour les prévisions.
item-user = Utilisateur
item-user-about = Votre image. Cliquez pour verrouiller, vous déconnecter ou éteindre.
item-dock = Dock
item-dock-about = Les apps épinglées et ouvertes, comme dans le dock
item-tray = Zone de notification
item-tray-about = Les icônes d’état des apps (messagerie, synchronisation, jeux…)
item-notifications = Notifications
item-notifications-about = Une cloche, avec un point quand il y a de nouvelles notifications
item-clipboard = Presse-papiers
item-clipboard-about = Ce que vous avez copié récemment. Cliquez pour recopier quelque chose.
item-quick-settings = Réglages rapides
item-quick-settings-about = Curseurs, interrupteurs et l’historique des notifications
item-power = Menu d’alimentation
item-power-about = Verrouiller, mettre en veille, se déconnecter, redémarrer, éteindre
item-spacer = Espace
item-spacer-about = Un espace vide entre les éléments. Ajoutez-en autant que vous voulez, chacun avec sa propre largeur.

## The shell's events, as Settings > Plugins lists them for hooks (event-NAME).

event-start = Le shell a démarré
event-lock = L’écran est en cours de verrouillage
event-unlock = L’écran a été déverrouillé
event-idle = Une étape d’inactivité a été atteinte
event-active = Quelqu’un est revenu après une inactivité
event-wallpaper = Le fond d’écran a changé
event-colors = Les couleurs du bureau ont été recalculées
event-style = Le style est passé de sombre à clair ou l’inverse
event-notification = Une notification est arrivée
event-dnd = Ne pas déranger a été activé ou désactivé
event-workspace = L’espace de travail actif a changé
event-media = Ce qui est en cours de lecture a changé
event-month = Le calendrier affiche un mois (il s’est ouvert ou est passé à un autre)

## The parts of the shell a profile holds, as Import / Export's preview lists them (area-NAME).

area-panels = Panneaux
area-dock = Dock
area-widgets = Widgets
area-launcher = Lanceur
area-look = Aspect
area-wallpaper = Fond d’écran
area-lock-screen = Écran de verrouillage
area-notifications = Notifications
area-plugins = Plugins

## Apps Rivet colors (Settings > Appearance), where the name or the step to take is words.

themed-betterdiscord = Discord avec BetterDiscord
themed-vencord = Discord avec Vencord
themed-zed-tell = Dans Zed, choisissez le thème nommé Rivet.
themed-btop-tell = Dans btop, appuyez sur Esc, ouvrez Options et réglez Color theme sur rivet.
themed-betterdiscord-tell = Dans ses réglages, ouvrez Thèmes et activez Rivet.
themed-vencord-tell = Dans ses réglages, ouvrez Thèmes et activez Rivet.
themed-vesktop-tell = Dans ses réglages, ouvrez Thèmes et activez Rivet.
themed-equibop-tell = Dans ses réglages, ouvrez Thèmes et activez Rivet.
themed-alacritty-tell = Dans alacritty.toml, sous [general], ajoutez : import = ["rivet-colors.toml"]

## The cards on Settings' pages, by their titles (section-TITLE). Search finds them by these words too.

section-rivet-menu-symbol = Symbole du menu Rivet
section-transition = Transition
section-style = Style
section-cursor = Curseur
section-dynamic-icons = Icônes dynamiques
section-color-use = Usage des couleurs
section-text = Texte
section-clipboard-history = Historique du presse-papiers
section-screenshots = Captures d’écran
section-notifications = Notifications
section-volume-and-brightness-pop-up = Indicateur de volume et de luminosité
section-night-light = Éclairage nocturne
section-keys = Touches
section-dock = Dock
section-pinned-apps = Apps épinglées
section-on-the-desktop = Sur le bureau
section-hud = HUD
section-browser-colors = Couleurs du navigateur
section-your-setup = Votre configuration
section-apps = Apps
section-colors = Couleurs
section-wired = Filaire
section-wi-fi = Wi-Fi
section-my-devices = Mes appareils
section-devices-nearby = Appareils à proximité
section-hotspot = Point d'accès
section-default-apps = Apps par défaut
section-displays = Écrans
section-icons = Icônes
section-when-idle = En cas d’inactivité
section-lock-screen = Écran de verrouillage
section-passwords = Mots de passe
section-layout = Disposition
section-favorites = Favoris
section-hidden-apps = Apps masquées
section-as-you-type = Pendant la saisie
section-files = Fichiers
section-behind-the-launcher = Derrière le lanceur
section-panels-and-dock = Panneaux et dock
section-borders = Bordures
section-light-and-motion = Lumière et mouvement
section-look = Aspect
section-notification-look = Aspect des notifications
section-handle = Poignée
section-groups = Groupes
section-installed = Installés
section-hooks = Déclencheurs
section-this-computer = Cet ordinateur
section-undo = Annuler
section-softcore = Softcore
section-output = Sortie
section-input = Entrée
section-terminals-and-editors = Terminaux et éditeurs
section-other-apps = Autres apps
section-apps-built-with-qt = Apps conçues avec Qt
section-you = Vous
section-weather = Météo
section-connections = Connexions
section-quick-settings = Réglages rapides
section-wallpaper = Fond d’écran
section-window-look = Aspect des fenêtres

## The Simple view's presets: a row of named choices for a group of settings (preset-WORDS).

preset-default = Par défaut
preset-solid = Opaque
preset-glassy = Vitré
preset-flat = Plat
preset-plain = Sobre
preset-tinted = Teinté
preset-bold = Marqué
preset-on = Activé
preset-pop-ups-only = Fenêtres surgissantes seulement
preset-off = Désactivé
preset-snug = Serré
preset-comfy = Confortable
preset-roomy = Aéré
preset-no-gaps = Sans espacement
preset-gentle = Doux
preset-vivid = Vif
preset-expressive = Expressif
preset-muted = Atténué
preset-mono = Mono
preset-frosted = Givré
preset-clear = Transparent
preset-misty = Brumeux
preset-compact = Compact
preset-regular = Normal
preset-full = Complet
preset-fit = Ajusté
preset-half = Moitié
preset-battery-saver = Économie d’énergie
preset-balanced = Équilibré
preset-relaxed = Détendu
preset-lock-only = Verrouillage seul
preset-everything = Tout
preset-essentials = L’essentiel
preset-clock-only = Horloge seule
preset-sharp = Net
preset-blurred = Flou
preset-dark = Sombre
preset-slow = Lent
preset-smooth = Fluide
preset-snappy = Vif
preset-small = Petit
preset-medium = Moyen
preset-large = Grand
preset-brief = Bref
preset-usual = Habituel
preset-long = Long
preset-as-it-is = Tel quel
preset-lighter = Plus clair
preset-darker = Plus sombre
preset-like-appearance = Comme Apparence
preset-shadows = Ombres
preset-blur = Flou
preset-a-new-column = Une nouvelle colonne
preset-animations = Animations
preset-key-repeat = Répétition des touches
preset-cursor-size = Taille du curseur
preset-subtle = Discret
preset-soft = Doux
preset-deep = Profond
preset-light = Léger
preset-heavy = Prononcé
preset-a-third = Un tiers
preset-two-thirds = Deux tiers
preset-fast = Rapide

## The headings over Settings' sidebar (nav-NAME).

nav-account = Compte
nav-connections = Connexions
nav-look = Aspect
nav-desktop = Bureau
nav-system = Système

## What Settings' search finds. find-SLUG is a setting's name as the results list it;

find-wi-fi = Wi-Fi
find-wi-fi-words = wifi sans fil réseau internet rejoindre connecter mot de passe ssid oublier
find-wired-connection = Connexion filaire
find-wired-connection-words = ethernet câble lan réseau adresse ip vitesse connecter déconnecter
find-bluetooth = Bluetooth
find-bluetooth-words = sans fil activer désactiver adaptateur
find-paired-devices = Appareils associés
find-paired-devices-words = bluetooth casque écouteurs clavier souris connecter déconnecter oublier batterie confiance son profil envoyer fichier
find-pair-a-device = Associer un appareil
find-pair-a-device-words = bluetooth nouveau découvrir rechercher scanner appairer pin code
find-vpn-connections = Connexions VPN
find-vpn-connections-words = wireguard openvpn networkmanager connecter déconnecter privé tunnel importer conf ovpn fichier oublier
find-join-another-network = Rejoindre un autre réseau
find-join-another-network-words = masqué caché entreprise wpa2 wpa3 peap ttls tls certificat eduroam utilisateur
find-network-details = Détails du réseau
find-network-details-words = ipv4 ipv6 dhcp manuel statique adresse passerelle dns proxy limitée automatique partager code qr
find-hotspot = Point d'accès
find-hotspot-words = partager internet connexion partage hotspot wifi code qr
find-tailscale = Tailscale
find-tailscale-words = vpn tailnet nœud de sortie exit node connecter
find-zerotier-networks = Réseaux ZeroTier
find-zerotier-networks-words = vpn rejoindre quitter réseau id identifiant
find-the-vpn-in-quick-settings = Le VPN dans les réglages rapides
find-the-vpn-in-quick-settings-words = tuile bouton interrupteur bascule lequel
find-sound-output-and-volume = Sortie audio et volume
find-sound-output-and-volume-words = son haut-parleur enceinte casque audio fort muet couper périphérique hdmi
find-microphone = Microphone
find-microphone-words = son entrée enregistrer micro audio muet niveau
find-volume-of-each-app = Volume de chaque app
find-volume-of-each-app-words = son mélangeur mixeur audio par application déplacer sortie
find-wallpaper = Fond d’écran
find-wallpaper-words = arrière-plan image photo bureau papier peint
find-wallpaper-folder = Dossier des fonds d’écran
find-wallpaper-folder-words = répertoire images chemin choisir sélecteur parcourir récent
find-choose-a-picture = Choisir une image
find-choose-a-picture-words = sélecteur de fichiers parcourir n’importe quelle image
find-no-wallpaper = Aucun fond d’écran
find-no-wallpaper-words = fond uni couleur unie aucun rien
find-borders-panels-popups-and-menus-windows = Bordures : panneaux, fenêtres surgissantes et menus, fenêtres
find-borders-panels-popups-and-menus-windows-words = contour encre ligne bord cadre trait bordure panneau dock popup menu fenêtre softcore rétro
find-light-on-the-panels = Lumière sur les barres
find-how-pop-ups-open = Comment s’ouvrent les fenêtres surgissantes
find-light-on-the-panels-words = lueur pointeur lumière suivi balayage reflet barre effet
find-how-pop-ups-open-words = animation mouvement ressort dépliage flou ouvrir fermer fenêtres surgissantes notifications lanceur réglages rapides calendrier force rebond
find-style-modern-or-retro = Style : moderne ou rétro
find-style-modern-or-retro-words = aspect rétro moderne autocollant sticker encre contour ombre étiquette site classique plat calme vif discret marqué bordure
find-cursor-theme-and-size = Thème et taille du curseur
find-icons-drawn-in-your-colors = Icônes dessinées à vos couleurs
find-icons-drawn-in-your-colors-words = icônes tuiles forme cercle finition verre encre anneau dossiers fichiers couleurs fond accent thème dynamique
find-cursor-theme-and-size-words = pointeur souris flèche main thème taille plus grand plus petit rétro moderne verre xcursor
find-colors-from-the-wallpaper = Couleurs tirées du fond d’écran
find-colors-from-the-wallpaper-words = matugen couleurs dynamiques material you jeu de couleurs générer
find-color-scheme-dark-or-light = Jeu de couleurs : sombre ou clair
find-color-scheme-dark-or-light-words = matugen couleurs mode thème
find-color-scheme-style = Style du jeu de couleurs
find-color-scheme-style-words = matugen tonal spot vibrant expressif monochrome arc-en-ciel fidelity fidélité neutre content fruit salad
find-wallpaper-per-screen = Fond d’écran par écran
find-wallpaper-per-screen-words = moniteur sortie affichage chaque différent propre image multi écrans
find-wallpaper-transition = Transition du fond d’écran
find-wallpaper-transition-words = animation fondu balayage glissement agrandissement durée changement effet
find-color-contrast = Contraste des couleurs
find-color-contrast-words = matugen couleurs plus fort plus doux contraste
find-screen-the-colors-are-made-from = Écran d’où viennent les couleurs
find-screen-the-colors-are-made-from-words = matugen couleurs principal moniteur sortie extraire source
find-add-rivet-s-colors-to-matugen = Ajouter les couleurs de Rivet à matugen
find-add-rivet-s-colors-to-matugen-words = modèle template configuration installer
find-where-the-colors-come-from = D’où viennent les couleurs
find-where-the-colors-come-from-words = fond d’écran palette accent suivre bureau couleurs matugen système source thème
find-light-or-dark = Clair ou sombre
find-light-or-dark-words = thème mode sombre clair système apparence style
find-accent-color = Couleur d’accent
find-accent-color-words = couleur surbrillance teinte accentuation
find-color-palette = Palette de couleurs
find-color-palette-words = couleurs jeu thème préréglage intégré nord dracula gruvbox catppuccin solarized tokyo night one dark sans matugen
find-surface-color = Couleur des surfaces
find-surface-color-words = fond couleur surface noir ardoise marine papier personnalisé propre teinte base
find-icon-theme = Thème d’icônes
find-icon-theme-words = icônes apps zone de notification papirus adwaita breeze système installé jeu
find-terminals-and-editors-in-the-theme-s-colors = Terminaux et éditeurs aux couleurs du thème
find-terminals-and-editors-in-the-theme-s-colors-words = applications apps kitty ghostty alacritty foot zed btop terminal éditeur jeu de couleurs assortir fond d’écran
find-discord-and-btop-in-the-theme-s-colors = Discord et btop aux couleurs du thème
find-discord-and-btop-in-the-theme-s-colors-words = applications apps discord betterdiscord vencord vesktop equibop btop chat moniteur système couleurs fond écran
find-apps-built-with-qt-in-the-theme-s-colors = Apps conçues avec Qt aux couleurs du thème
find-apps-built-with-qt-in-the-theme-s-colors-words = applications apps qt qt6ct qt5ct kde vlc keepassxc couleurs fond écran
find-browsers-in-the-theme-s-color = Navigateurs à la couleur du thème
find-browsers-in-the-theme-s-color-words = applications apps chromium chrome brave edge helium web navigateur thème couleur assortir fond d’écran
find-secondary-and-tertiary-colors = Couleurs secondaire et tertiaire
find-secondary-and-tertiary-colors-words = autres coloré palette combien accent seulement un peu beaucoup
find-font = Police
find-font-words = police de caractères famille texte typographie
find-text-size = Taille du texte
find-text-size-words = police échelle plus grand plus petit grand petit zoom
find-panel-and-dock-look = Aspect du panneau et du dock
find-panel-and-dock-look-words = coins rayon arrondis opacité transparence contour bordure
find-panel-popups-float-or-attach = Fenêtres surgissantes du panneau flottantes ou attachées
find-panel-popups-float-or-attach-words = popup widget flottant attaché collé joint tiroir calendrier réglages rapides menu
find-panel-and-dock-colors = Couleurs du panneau et du dock
find-panel-and-dock-colors-words = fond teinte principale secondaire tertiaire surbrillance couleur
find-panels = Panneaux
find-panels-words = barre haut bas barre des tâches état
find-softcore = Softcore
find-softcore-words = compositeur gestionnaire de fenêtres fenêtres pavage tiling défilement colonnes réglages
find-key-bindings = Raccourcis
find-key-bindings-words = softcore clavier raccourcis touches associer spawn mod super
find-keyboard-layout-and-key-repeat = Disposition du clavier et répétition des touches
find-keyboard-layout-and-key-repeat-words = softcore xkb langue variante azerty options répétition délai vitesse
find-touchpad-tap-to-click-and-natural-scrolling = Pavé tactile : toucher pour cliquer et défilement naturel
find-touchpad-tap-to-click-and-natural-scrolling-words = softcore pointeur souris touchpad trackpad curseur taille thème
find-columns-and-the-overview = Colonnes et vue d’ensemble
find-columns-and-the-overview-words = softcore largeur des colonnes défilement vertical horizontal onglets scratchpad
find-blur-and-animations = Flou et animations
find-blur-and-animations-words = softcore mouvement vitesse transparent translucide ombre
find-displays = Écrans
find-displays-words = écrans moniteurs sorties affichage disposition position
find-resolution-and-refresh-rate = Résolution et fréquence de rafraîchissement
find-resolution-and-refresh-rate-words = écran moniteur mode hz hertz taille
find-display-scale = Mise à l’échelle de l’écran
find-display-scale-words = moniteur échelle hidpi fractionnaire zoom pourcentage
find-rotate-a-screen = Faire pivoter un écran
find-rotate-a-screen-words = affichage moniteur rotation portrait tourner vrr fréquence variable
find-hdr-and-color-profile = HDR et profil colorimétrique
find-hdr-and-color-profile-words = grande plage dynamique blanc sdr luminosité nits icc icm étalonnage softcore
find-turn-screens-off = Éteindre les écrans
find-turn-screens-off-words = noir moniteur veille énergie dpms maintenant
find-panel-position = Position du panneau
find-panel-position-words = bord haut bas gauche droite côté vertical déplacer
find-panel-offset-and-room-before-windows = Décalage du panneau et espace avant les fenêtres
find-panel-offset-and-room-before-windows-words = marge distance bord de l’écran espace réservé écart zone exclusive
find-spacer = Espace
find-spacer-words = élément du panneau écart vide espace entre les éléments séparateur
find-panel-length = Longueur du panneau
find-panel-length-words = pourcentage largeur hauteur court étroit partie de l’écran placé début centre fin
find-hide-the-panel = Masquer le panneau
find-hide-the-panel-words = masquage automatique intelligent glisser cacher panneau
find-panel-shape-floating-edge-to-edge-or-islands = Forme du panneau : flottant, bord à bord ou îlots
find-panel-shape-floating-edge-to-edge-or-islands-words = panneau forme style arrondi marge pleine largeur îlots pastilles
find-panel-screen = Écran du panneau
find-panel-screen-words = moniteur sortie affichage chaque écran
find-add-or-remove-a-panel = Ajouter ou retirer un panneau
find-add-or-remove-a-panel-words = nouveau dupliquer second deuxième panneau supprimer
find-sub-panels = Sous-panneaux
find-sub-panels-words = sous-panneau tiroir étagère supplémentaire caché panneau dérouler révéler rester ouvert attacher raccourci
find-panel-items = Éléments du panneau
find-panel-items-words = zones gauche centre droite glisser réordonner widgets ajouter lanceur réseau bluetooth média notifications alimentation
find-launcher-icon = Icône du lanceur
find-launcher-icon-words = apps menu démarrer bouton symbole logo distribution distro grille personnalisé image
find-clock-format = Format de l’horloge
find-clock-format-words = heure date 24 heures 12 heures am pm strftime personnalisé secondes
find-workspace-indicator = Indicateur des espaces de travail
find-workspace-indicator-words = style aspect pastilles points numéros noms masquer vides défiler changer
find-ai-usage = Utilisation de l’IA
find-ai-usage-words = claude codex grok openrouter deepseek limites quota utilisation consommation épingler clés
find-weather-in-the-panel = Météo dans le panneau
find-weather-in-the-panel-words = prévisions température lieu ville localisation celsius fahrenheit unités pluie
find-volume-in-the-panel = Volume dans le panneau
find-volume-in-the-panel-words = son audio haut-parleur icône pourcentage défiler muet couper
find-brightness-in-the-panel = Luminosité dans le panneau
find-brightness-in-the-panel-words = écran rétroéclairage icône pourcentage défiler
find-battery-in-the-panel = Batterie dans le panneau
find-battery-in-the-panel-words = alimentation charge icône pourcentage masquer chargée pleine
find-power-menu-layout = Disposition du menu d’alimentation
find-power-menu-layout-words = style éteindre arrêter redémarrer se déconnecter verrouiller veille menu grille ligne confirmer demander
find-dock-in-the-panel = Dock dans le panneau
find-dock-in-the-panel-words = apps épinglées barre des tâches lanceur favoris ouvertes en cours élément du panneau
find-system-tray = Zone de notification
find-system-tray-words = icônes d’état systray tray appindicator barre système recolorer monochrome passif inactif
find-show-the-dock = Afficher le dock
find-show-the-dock-words = dock activer désactiver barre des tâches
find-dock-icon-size = Taille des icônes du dock
find-dock-icon-size-words = plus grand plus petit échelle
find-hide-the-dock = Masquer le dock
find-hide-the-dock-words = masquage automatique intelligent cacher
find-keep-windows-clear-of-the-dock = Garder les fenêtres à l’écart du dock
find-keep-windows-clear-of-the-dock-words = réserver espace zone exclusive chevauchement
find-dots-under-running-apps = Points sous les apps ouvertes
find-dots-under-running-apps-words = indicateur fenêtres ouvertes en cours
find-show-open-apps-in-the-dock = Afficher les apps ouvertes dans le dock
find-show-open-apps-in-the-dock-words = en cours non épinglées fenêtres
find-dock-look = Aspect du dock
find-dock-look-words = coins rayon opacité fond teinte surbrillance contour couleur principale secondaire tertiaire
find-pinned-apps = Apps épinglées
find-pinned-apps-words = favoris ajouter retirer réordonner épingler désépingler
find-hidden-apps = Apps masquées
find-hidden-apps-words = masquer afficher cacher retirer visible lanceur
find-launcher-as-a-grid-or-a-list = Lanceur en grille ou en liste
find-launcher-as-a-grid-or-a-list-words = apps menu vue lignes icônes tuiles
find-launcher-in-the-middle-or-from-the-panel = Lanceur au milieu ou depuis le panneau
find-launcher-in-the-middle-or-from-the-panel-words = centre milieu attacher accrocher panneau position emplacement où s’ouvre
find-quick-settings-symbol = Symbole des réglages rapides
find-quick-settings-symbol-words = icône curseurs interrupteurs bascules tuiles engrenage centre de contrôle
find-launcher-font = Police du lanceur
find-launcher-font-words = police de caractères famille texte typographie propre
find-launcher-size = Taille du lanceur
find-launcher-size-words = petit moyen grand largeur hauteur plus grand
find-launcher-icon-size = Taille des icônes du lanceur
find-launcher-icon-size-words = apps icônes plus grand plus petit
find-answer-sums-in-the-launcher = Calculs dans le lanceur
find-answer-sums-in-the-launcher-words = calculatrice calcul maths opérations
find-find-files-from-the-launcher = Trouver des fichiers depuis le lanceur
find-find-files-from-the-launcher-words = chercher recherche documents contenu texte pdf index dossiers exclure reconstruire
find-dim-the-screen-behind-the-launcher = Assombrir l’écran derrière le lanceur
find-dim-the-screen-behind-the-launcher-words = assombrir voile superposition fond
find-open-the-launcher-with-a-key = Ouvrir le lanceur avec une touche
find-open-the-launcher-with-a-key-words = associer raccourci touche msg
find-plugins = Plugins
find-plugins-words = extensions modules add-ons greffons tiers officiels élément du panneau installer activer
find-hooks = Déclencheurs
find-hooks-words = hooks lancer une commande script événement verrouillage déverrouillage inactivité fond d’écran notification espace de travail média
find-edit-the-desktop-s-widgets = Modifier les widgets du bureau
find-edit-the-desktop-s-widgets-words = widget horloge date déplacer redimensionner placer ajouter retirer écran moniteur
find-hud = HUD
find-hud-words = vue d’ensemble tableau de bord hub coin actif touche apps grille calendrier événements musique
find-open-the-hud-from-a-corner = Ouvrir le HUD depuis un coin
find-open-the-hud-from-a-corner-words = coin actif haut gauche droite bas
find-lock-screen-layout = Disposition de l’écran de verrouillage
find-lock-screen-layout-words = écran de verrouillage disposition widgets barre latérale autocollant affiche bureau moderne rétro style aspect
find-what-the-lock-screen-shows = Ce qu’affiche l’écran de verrouillage
find-what-the-lock-screen-shows-words = écran de verrouillage date image avatar nom batterie musique média lecture lecteur commandes
find-lock-screen-wallpaper = Fond de l’écran de verrouillage
find-lock-screen-wallpaper-words = écran de verrouillage fond d’écran flou assombrir arrière-plan
find-lock-screen-message = Message de l’écran de verrouillage
find-lock-screen-message-words = écran de verrouillage connexion message note texte ligne objet trouvé perdu contact propriétaire
find-lock-screen-buttons = Boutons de l’écran de verrouillage
find-lock-screen-buttons-words = écran de verrouillage veille redémarrer éteindre alimentation boutons
find-ask-for-the-password-for-administrator-rights = Demander le mot de passe pour les droits d’administrateur
find-ask-for-the-password-for-administrator-rights-words = polkit authentification agent invite pkexec sudo root admin administrateur autoriser
find-widgets-side = Côté des widgets
find-widgets-side-words = gauche droite
find-your-picture = Votre image
find-your-picture-words = avatar visage photo profil utilisateur compte nom verrouillage connexion
find-weather-place-and-units = Lieu et unités de la météo
find-weather-place-and-units-words = ville localisation celsius fahrenheit prévisions
find-online-accounts = Comptes en ligne
find-online-accounts-words = comptes google gmail microsoft outlook icloud yahoo fastmail aol se connecter mot de passe d’application mail courriel calendrier contacts
find-your-own-google-or-microsoft-app = Votre propre app Google ou Microsoft
find-your-own-google-or-microsoft-app-words = client id identifiant secret oauth propre app se connecter
find-burrow-bubble = Burrow Bubble
find-burrow-bubble-words = serveur cloud nuage synchronisation associer association code auto-hébergé oublier déconnecter appareils
find-import-export = Importer / Exporter
find-import-export-words = profils profil sauvegarde sauvegarder exporter importer restaurer annuler enregistrer configuration copier autre ordinateur burrow bubble
find-notifications = Notifications
find-notifications-words = popups bulles cartes historique mako dunst coin position emplacement largeur délai durée secondes combien
find-screenshots = Captures d’écran
find-screenshots-words = capture d’écran capturer modifier image annoter rogner découper snip satty swappy après
find-notification-look = Aspect des notifications
find-notification-look-words = cartes coins rayon opacité couleur fond contour bordure style
find-volume-and-brightness-pop-up = Indicateur de volume et de luminosité
find-volume-and-brightness-pop-up-words = osd affichage à l’écran indicateur popup position emplacement haut milieu bas taille couleur principale secondaire tertiaire durée verr maj verr num caps num lock
find-night-light = Éclairage nocturne
find-night-light-words = chaleur kelvin température lumière bleue horaire coucher lever du soleil
find-default-apps = Apps par défaut
find-default-apps-words = applications ouvrir avec types de fichiers associations mimeapps défaut choisir
find-default-web-browser = Navigateur web par défaut
find-default-web-browser-words = navigateur internet web liens http firefox chrome
find-default-email-app = App d’e-mail par défaut
find-default-email-app-words = mail courriel e-mail mailto client messagerie thunderbird
find-default-file-manager = Gestionnaire de fichiers par défaut
find-default-file-manager-words = fichiers dossiers répertoire parcourir
find-default-terminal = Terminal par défaut
find-default-terminal-words = terminal émulateur console shell ouvrir dans un terminal xdg-terminal-exec
find-default-text-editor = Éditeur de texte par défaut
find-default-text-editor-words = éditeur texte code brut source
find-default-music-and-video-players = Lecteurs de musique et de vidéo par défaut
find-default-music-and-video-players-words = audio média lecteur vidéo film chansons musique
find-default-picture-viewer = Visionneuse d’images par défaut
find-default-picture-viewer-words = image photo images visionneuse
find-default-pdf-and-document-reader = Lecteur de PDF et de documents par défaut
find-default-pdf-and-document-reader-words = pdf documents lecteur bandes dessinées bd comics epub
find-default-archive-manager = Gestionnaire d’archives par défaut
find-default-archive-manager-words = zip tar archives compresser extraire décompresser
find-default-calendar = Calendrier par défaut
find-default-calendar-words = ics calendrier agenda événements webcal
find-clipboard-history = Historique du presse-papiers
find-clipboard-history-words = copier coller copies presse-papiers gestionnaire historique épingler mémoriser garder redémarrage enregistrer mots de passe
find-keyboard-shortcuts = Raccourcis clavier
find-keyboard-shortcuts-words = touches associer raccourcis commandes msg lanceur
find-window-gaps-borders-and-corners = Espacements, bordures et coins des fenêtres
find-window-gaps-borders-and-corners-words = espacement écart bordure coins arrondis ombres inactives opacité serré confortable aéré fenêtres compositeur niri hyprland sway mango
find-panel-size-compact-regular-or-roomy = Taille du panneau : compact, normal ou aéré
find-panel-size-compact-regular-or-roomy-words = hauteur épaisseur largeur espacement entre les éléments compact aéré petit grand
find-animations-off-smooth-or-snappy = Animations : désactivées, fluides ou vives
find-animations-off-smooth-or-snappy-words = softcore mouvement vitesse rapide lent vif fluide désactivé
find-when-the-screen-dims-locks-and-sleeps = Quand l’écran s’assombrit, se verrouille et se met en veille
find-when-the-screen-dims-locks-and-sleeps-words = inactivité délai assombrir verrouiller veille écrans éteints économie d’énergie équilibré détendu minutes
find-about-rivet-shell = À propos de Rivet Shell
find-about-rivet-shell-words = version licence
search-no-settings-match = Aucun réglage ne correspond
search-results = { $count ->
        [one] { $count } résultat
       *[other] { $count } résultats
    }
search-in-advanced = { $place }, dans Avancé
ipc-not-running = Rivet Shell ne tourne pas dans cette session

## The command line

cli-help-about = Rivet Shell : panneau, dock, lanceur, widgets et fond d’écran pour les bureaux Wayland
cli-help-usage = Utilisation :
cli-help-start = Démarrer le shell dans cette session Wayland
cli-help-settings = La fenêtre des réglages
cli-help-colors = Créer les couleurs du bureau à partir d’une image avec matugen
cli-help-palette =
    Utiliser une palette intégrée pour les couleurs (sans nom :
    en afficher la liste)
cli-help-plugin =
    Les extensions d’autres personnes : celles installées, celles
    partagées, et en ajouter ou en retirer une. install accepte aussi
    le dossier d’une extension, un .tar.gz ou une adresse
cli-help-ai = L’utilisation des forfaits d’IA, telle que la lit l’élément IA du panneau
cli-help-lock =
    Verrouiller l’écran (le shell le fait seul après inactivité et
    avant la veille) ; --preview l’affiche sans verrouiller
cli-help-greeter =
    L’écran de connexion pour greetd : lance rivet-greeter avec les
    mêmes mots s’il est installé, sinon l’affiche d’ici ;
    sudo rivet-shell greeter --setup crée son dossier partagé
cli-help-msg =
    Parler au shell en cours : launcher, control-center, calendar,
    power, network, bluetooth, battery, ai, weather, sound, media, overview,
    clipboard (chacun s’ouvre ou se ferme) ; clipboard N (recopie la
    Ne copie de sa liste), clipboard clear ; volume up|down|mute|N,
    mic mute, brightness up|down|N, media play-pause|next|previous|raise,
    dnd, night-light, keep-awake (chacun s’active ou se désactive) ;
    subpanel NAME (ouvre ou ferme ce sous-panneau ; ajoutez open,
    close ou stay) ; lock, unlock, settings,
    wallpaper PATH|random|next|previous, reload, quit
cli-help-desktop-entry =
    Ajouter les réglages de Rivet Shell au lanceur d’applications
    (pour cet utilisateur)
cli-help-service =
    Démarrer le shell avec votre session comme service systemd
    (pour cet utilisateur) ; --remove-service le retire
cli-help-help = Cette aide
cli-help-version = La version
cli-help-after =
    Lancez-le depuis votre compositeur (niri : { $niri } ; Hyprland 0.57 et
    plus, dans hyprland.lua : { $lua } ;
    Hyprland avant 0.57, dans hyprland.conf : { $conf } ; Sway : { $sway }), ou comme
    service avec --install-service si le compositeur démarre la session graphique de
    systemd (niri-session, uwsm). Associez une touche à `rivet-shell msg launcher`, et
    une autre à `rivet-shell msg hud` pour le HUD. Il fonctionne sur niri, Hyprland,
    Sway, river, labwc, Wayfire et COSMIC, pas sur GNOME, et a besoin de matugen pour
    tirer les couleurs du fond d’écran.
cli-msg-what = msg quoi ? ({ $commands })
cli-unknown-command = commande inconnue : { $command } (voir --help)

# The overview, the wallpaper item and the Desktop page.
item-wallpaper = Fond d’écran
item-wallpaper-about = Cliquez pour voir les images de fond d’écran.
access-overview = Vue d’ensemble
overview-home = Accueil
overview-media = Médias
overview-customize = Personnaliser
overview-done = Terminé
overview-add = Ajouter à l’accueil
overview-remove = Retirer
overview-move-earlier = Avancer
overview-move-later = Reculer
overview-make-wide = Élargir
overview-make-narrow = Rétrécir
overview-nothing-here-yet = Rien ici pour l’instant. Choisissez Personnaliser pour ajouter un élément.
overview-turned-off-in-plugins = Désactivé dans les extensions
wall-pop-wallpaper-settings = Réglages du fond d’écran
wall-pop-previous-picture = Image précédente
wall-pop-random-picture = Image au hasard
wall-pop-next-picture = Image suivante
settings-desktop = Bureau
set-nav-the-overview-and-the-hud = La vue d’ensemble et le HUD
settings-open-the-overview-from-the-clock = Ouvrir la vue d’ensemble depuis l’horloge
settings-customize-the-overview = Personnaliser la vue d’ensemble
settings-reset-the-overview = Réinitialiser la vue d’ensemble
settings-open-the-overview = Ouvrir la vue d’ensemble
set-item-opts-open-the-overview-when-clicked = Ouvrir la vue d’ensemble au clic
section-overview = Vue d’ensemble
section-overview-tabs = Onglets de la vue d’ensemble
find-overview = Vue d’ensemble
find-overview-words = tableau de bord horloge clic onglets médias agenda réglages rapides météo fond
find-overview-tabs = Onglets de la vue d’ensemble
find-overview-tabs-words = ordre afficher masquer médias agenda réglages rapides météo fond

section-title-bars = Barres de titre
settings-title-bars-look = Aspect des boutons
settings-title-bars-side = Côté des boutons
settings-title-bars-buttons = Boutons
settings-title-bars-title = Titre
settings-title-bars-height = Hauteur
settings-title-bars-icon = Icône de l’app
settings-title-bars-unfocused = Autres fenêtres
settings-title-bars-match = Selon le style
settings-title-bars-match-is = Selon le style ({ $name })
settings-title-bars-show = Afficher
settings-title-bars-hide = Masquer
settings-title-bars-sample-focused = Fenêtre au premier plan
settings-title-bars-sample-other = Une autre fenêtre
settings-title-bars-toolkits = Les apps GTK et KDE prennent le côté et les boutons choisis ici.
find-title-bars = Barres de titre
find-title-bars-words = décorations fenêtre boutons fermer réduire agrandir feux gauche droite côté hauteur icône app inactive gtk kde cadre

section-windows = Fenêtres
section-keyboard-and-touchpad = Clavier et pavé tactile
set-softcore-page-a-softcore-setting = Un réglage de Softcore. Cliquez pour le voir sur la page Softcore.
set-softcore-page-see-setting = Voir { $setting } sur la page Softcore

## What rivet-shell prints on the command line
cli-no-own-path = programme introuvable : { $error }
cli-couldnt-write = impossible d’écrire { $path } : { $error }
cli-couldnt-remove = impossible de supprimer { $path } : { $error }
cli-no-systemctl = systemctl n’est pas installé, il n’y a donc pas de service à configurer ici
cli-systemctl-failed = systemctl --user { $args } a échoué : { $error }
cli-service-not-installed = le service n’est pas installé pour cet utilisateur
cli-added = { $path } ajouté
cli-removed = { $path } supprimé
cli-service-added = Rivet Shell démarre désormais avec votre session. Retirez sa ligne de la configuration de votre compositeur, puis reconnectez-vous ou exécutez : { $command }
cli-service-removed = Désormais, lancez Rivet Shell depuis la configuration de votre compositeur.
cli-settings-window-failed = impossible d’ouvrir la fenêtre des réglages : { $error }
cli-colors-made = Couleurs créées à partir de { $path }
cli-no-palette = aucune palette nommée « { $name } » (rivet-shell palette les liste)
cli-already-running = déjà en cours dans cette session (rivet-shell msg quit l’arrête)
cli-plugin-what = plugin quoi ? (list, available, install NAME, remove NAME)
cli-plugin-official = officiel
cli-plugin-third-party = tiers
cli-plugin-needs = { $from }, nécessite { $app }
cli-plugin-on = activé
cli-plugin-off = désactivé
cli-plugin-revoked = révoqué : { $why }
cli-plugin-needs-mark = (nécessite { $app })
cli-plugin-installed-mark = (installé)
cli-plugin-none-shared = Aucun plugin n’est encore partagé.
cli-plugin-unknown = aucun plugin partagé ne s’appelle { $name } (voir rivet-shell plugin available)
cli-plugin-installed = { $name } est installé dans { $folder }.
cli-plugin-turn-on = Activez-le dans Réglages, Plugins.
cli-greeter-fallback = Impossible de lancer { $path } ({ $error }), l’écran de connexion est donc lancé par Rivet Shell.
cli-greeter-unknown = rivet-shell greeter ne connaît pas { $word }. Lancez-le sans rien pour l’écran de connexion, ou avec --setup.
cli-greeter-no-folder = Impossible de créer { $path } ({ $error }). Lancez ceci avec sudo.
cli-greeter-made = { $path } est créé. Le Rivet Shell de chaque personne y dépose désormais son fond d’écran et son apparence.
cli-greeter-config = Pour utiliser l’écran de connexion, définissez la session par défaut de greetd dans { $file } :
cli-greeter-after = Changez ensuite de fond d’écran (ou redémarrez Rivet Shell) pour y déposer le vôtre, puis redémarrez greetd.

## Printers

printers-program-is-missing = { $program } n’est pas installé
printers-took-too-long = Le système d’impression a mis trop de temps à répondre
printers-it-didnt-work = Cela n’a pas fonctionné
printers-the-server-refused = Le serveur d’impression a refusé : votre compte doit y avoir des droits d’administrateur
printers-needs-an-administrator-without-pkexec = Ceci nécessite un administrateur, et pkexec n’est pas installé
printers-needs-an-administrators-password = Ceci nécessite le mot de passe d’un administrateur
printers-no-driver-for-it = Aucun pilote pour cette imprimante n’est installé
printers-demo-office = Laser du bureau
printers-demo-study = Atelier
printers-demo-photo = Jet d’encre photo

## Settings: printers

set-printers-ready = Prête
set-printers-printing = Impression en cours
set-printers-paused = En pause
set-printers-offline = Hors ligne
set-printers-out-of-paper = Plus de papier
set-printers-needs-attention = Intervention requise
set-printers-default = Par défaut
set-printers-waiting = En attente
set-printers-set-as-default = Définir par défaut
set-printers-pause-printer = Suspendre l’imprimante
set-printers-resume-printer = Reprendre l’imprimante
set-printers-print-test-page = Imprimer une page de test
set-printers-advanced-settings = Réglages avancés
set-printers-opens-cups-in-the-browser = Ouvre la page web de CUPS dans votre navigateur.
set-printers-remove = Supprimer
set-printers-remove-this-printer = Supprimer { $name } ?
set-printers-keep-it = La garder
set-printers-queue = File d’attente
set-printers-cancel-job = Annuler la tâche
set-printers-pause-job = Suspendre la tâche
set-printers-resume-job = Reprendre la tâche
set-printers-reading = Lecture des imprimantes…
set-printers-printing-needs-cups = CUPS, qui gère l’impression, n’est pas installé
set-printers-install-the-cups-package = Installez le paquet cups pour ajouter des imprimantes.
set-printers-cups-isnt-running = CUPS, qui gère l’impression, n’est pas lancé
set-printers-install-cups-then-start-it = Installez le paquet cups s’il manque, puis démarrez-le.
set-printers-advanced-has-the-command = Passez en Avancé pour voir la commande qui le démarre.
set-printers-start-cups = Démarrer CUPS
set-printers-no-printers-yet = Aucune imprimante pour l’instant. Ajoutez-en une ci-dessous.
set-printers-find-printers = Rechercher des imprimantes
set-printers-looking = Recherche…
set-printers-find-as-administrator = Rechercher en administrateur
set-printers-finding-printers-needs-an-administrator = Ici, la recherche d’imprimantes nécessite le mot de passe d’un administrateur.
set-printers-no-new-printers-found = Aucune nouvelle imprimante trouvée.
set-printers-add = Ajouter
set-printers-address = Adresse de l’imprimante
set-printers-a-host-name-or-a-device-address = Un nom comme printer.local, ou une adresse complète comme ipp://printer.local/ipp/print.
set-printers-adding = Ajout de l’imprimante…

## Settings: printers, in the sidebar and search

settings-printers = Imprimantes
set-nav-printers-their-queues-and-adding-one = Vos imprimantes, leurs files d’attente et l’ajout de nouvelles
section-printers = Imprimantes
section-add-a-printer = Ajouter une imprimante
find-printers = Imprimantes
find-printers-words = imprimer impression cups file tâche papier défaut page de test supprimer
find-add-a-printer = Ajouter une imprimante
find-add-a-printer-words = rechercher réseau usb wifi ipp airprint installer nouvelle

## Accessibility page
settings-accessibility = Accessibilité
set-nav-contrast-text-size-and-motion = Contraste, taille du texte et mouvement
section-seeing = Vue
section-motion = Mouvement
set-access-high-contrast = Contraste élevé
set-access-high-contrast-hint = Fonds unis, texte à pleine intensité et un bord autour de chaque contrôle.
set-access-text-size = Taille du texte
set-access-text-size-hint = Agrandit le texte dans les apps Rivetsoft, en plus de la taille propre à chaque app.
set-access-reduce-motion = Réduire les animations
set-access-reduce-motion-hint = Les panneaux, menus surgissants et fenêtres apparaissent et partent d’un coup au lieu de glisser, de fondre ou de rebondir.
find-high-contrast = Contraste élevé
find-high-contrast-words = accessibilité contraste vue malvoyance lisible contour noir blanc fort
find-larger-text = Texte plus grand
find-larger-text-words = accessibilité taille texte police échelle plus grand zoom vue
find-reduce-motion = Réduire les animations
find-reduce-motion-words = accessibilité animations mouvement nausée immobile glisser fondu rebond
section-zoom = Zoom
section-typing = Saisie
set-access-zoom-keys = Super+Alt+8 l’active ou le désactive ; Super+Alt+= et Super+Alt+- zooment et dézooment.

## The Start Menu, and plugins' own popups

plugin-start-menu-name = Menu Démarrer
plugin-start-menu-description = Vos apps, apps épinglées, fichiers récents et boutons d'alimentation dans un seul menu
start-menu-start = Démarrer
start-menu-search-hint = Rechercher des apps et des fichiers
start-menu-pinned = Épinglées
start-menu-all-apps = Toutes les Apps
start-menu-pins-go-here = Les apps épinglées s'affichent ici. Faites un clic droit sur une app pour l'épingler.
start-menu-recent = Récents
start-menu-recent-files-show-up-here = Les fichiers que vous ouvrez s'affichent ici.
start-menu-back = Retour
start-menu-by-category = Catégories
start-menu-a-to-z = De A à Z
start-menu-pin-to-start = Épingler à Démarrer
start-menu-unpin-from-start = Détacher de Démarrer
view-type-to-search = Tapez pour rechercher
view-apps = Apps
view-other-results = Autres résultats
view-drag-or-ctrl-arrows-to-move = Faites-la glisser, ou appuyez sur Ctrl et une flèche, pour la déplacer
view-category-accessories = Accessoires
view-category-development = Développement
view-category-education = Éducation
view-category-games = Jeux
view-category-graphics = Graphisme
view-category-internet = Internet
view-category-office = Bureautique
view-category-science = Sciences
view-category-sound-and-video = Son et vidéo
view-category-settings = Paramètres
view-category-system = Système
view-category-other = Autres
set-plugins-needs-a-newer-rivet-shell = Nécessite un Rivet Shell plus récent
plugin-slot-from = { $label } ({ $plugin })
set-plugins-asks-for = Demande : { $list }
set-plugins-permission-apps = vos apps
set-plugins-permission-launch = l'ouverture d'apps et de fichiers
set-plugins-permission-pins = les apps épinglées au dock
set-plugins-permission-recent = les fichiers récents
set-plugins-permission-user = votre nom et votre photo
set-plugins-permission-power = le verrouillage et les boutons d'alimentation
set-plugins-permission-keys = la touche Super
osk-name = Clavier à l’écran
osk-keys = Touches
osk-shift = Maj
osk-ctrl = Ctrl
osk-caps = Verr
osk-caps-lock = Verr Maj
osk-escape = Échap
osk-backspace = Retour arrière
osk-tab = Tabulation
osk-enter = Entrée
osk-space = Espace
osk-left = Gauche
osk-right = Droite
osk-up = Haut
osk-down = Bas
osk-home = Début
osk-end = Fin
osk-page-up = Page précédente
osk-page-down = Page suivante
osk-insert = Insertion
osk-delete = Suppression
osk-page-up-short = Pg↑
osk-page-down-short = Pg↓
osk-insert-short = Inser
osk-delete-short = Suppr
osk-letters = Lettres
osk-symbols = Symboles
osk-smaller = Touches plus petites
osk-larger = Touches plus grandes
osk-dock = Ancrer en bas
osk-float = Flotter
osk-hide = Masquer le clavier
osk-move = Déplacer le clavier
osk-no-typing = Ce bureau n’accepte pas la saisie d’un clavier à l’écran.
osk-no-layout = La disposition du clavier n’a pas pu être lue, le clavier à l’écran n’a donc aucune touche à afficher.
bar-on-screen-keyboard = Clavier à l’écran
item-keyboard = Clavier
item-keyboard-about = Affiche ou masque le clavier à l’écran.
section-on-screen-keyboard = Clavier à l’écran
find-on-screen-keyboard = Clavier à l’écran
find-on-screen-keyboard-words = accessibilité clavier virtuel tactile saisir cliquer touches pointeur souris survol rémanentes
set-access-osk = Clavier à l’écran
set-access-osk-hint = Saisissez en cliquant sur des touches à l’écran. Ajoutez l’élément Clavier sur la page Panneaux pour l’afficher et le masquer.
set-access-osk-auto = Afficher quand un champ de texte est prêt pour la saisie
set-access-osk-float = Flotter au lieu de s’ancrer en bas
set-access-osk-size = Taille des touches
set-access-osk-dwell = Saisir en laissant le pointeur sur une touche
set-access-osk-dwell-hint = Pour saisir sans appuyer sur un bouton.
set-access-osk-dwell-time = Attendre
set-access-osk-seconds = { $seconds } s
item-input-source = Source de saisie
item-input-source-about = La méthode de saisie ou la disposition de clavier utilisée. Cliquez pour changer.
section-input-methods = Méthodes de saisie
find-input-methods = Méthodes de saisie
find-input-methods-words = ime fcitx5 ibus chinois japonais coréen pinyin mozc hangul cjk langue clavier saisie xmodifiers
set-input-none = Installez fcitx5 ou IBus pour écrire en chinois, japonais ou coréen.
set-input-running = { $name } est en cours d’exécution
set-input-not-running = { $name } est installé, mais ne tourne pas
set-input-start = Démarrer { $name } avec la session
set-input-start-hint = Elle démarre à la connexion, et les apps X11 peuvent l’utiliser aussi.
set-input-configure = Configurer…

## Rivet Lockbox: the keyring's password window and the Passwords page

keyring-unlock-collection = Déverrouiller { $collection }
keyring-choose-a-password-for-collection = Choisissez un mot de passe pour { $collection }
keyring-change-the-password-for-collection = Changer le mot de passe de { $collection }
keyring-app-wants-to-use-your-saved-passwords = { $app } veut utiliser vos mots de passe enregistrés.
keyring-an-app-wants-to-use-your-saved-passwords = Une app veut utiliser vos mots de passe enregistrés.
keyring-use-your-login-password-to-unlock-it-when-you-log-in = Utilisez votre mot de passe de connexion et il se déverrouillera à la connexion.
keyring-apps-keep-their-saved-passwords = Vos mots de passe enregistrés restent tels quels.
keyring-password = Mot de passe
keyring-new-password = Nouveau mot de passe
keyring-new-password-again = Confirmez le nouveau mot de passe
keyring-wrong-password-try-again = Ce mot de passe n'était pas le bon. Réessayez.
keyring-the-passwords-didnt-match = Les mots de passe ne correspondent pas. Réessayez.
keyring-unlock = Déverrouiller
keyring-next = Suivant
keyring-create = Créer
keyring-change = Changer
settings-passwords = Mots de passe
set-nav-saved-passwords-and-when-they-lock = Mots de passe enregistrés, et quand ils se verrouillent
section-saved-passwords = Mots de passe enregistrés
section-keyring = Trousseau
find-saved-passwords = Mots de passe enregistrés
find-saved-passwords-words = trousseau secrets lockbox copier supprimer chercher déverrouiller
find-keyring-password = Mot de passe du trousseau
find-keyring-password-words = changer mot de passe verrouiller maintenant écran veille lockbox
set-passwords-reading = Lecture de vos mots de passe enregistrés…
set-passwords-the-keyring-isnt-running = Impossible de joindre Rivet Lockbox.
set-passwords-other-keyring-answers = { $other } gère maintenant les mots de passe enregistrés, les apps n'en enregistrent donc plus ici.
set-passwords-import-passwords = Importer les mots de passe
set-passwords-importing = Importation… { $other } peut demander son mot de passe dans sa propre fenêtre.
set-passwords-imported-counts = Importés : { $added }. Déjà ici : { $here }.
set-passwords-search = Chercher des mots de passe
set-passwords-none-yet = Aucun mot de passe enregistré pour l'instant. Ils apparaissent ici quand une app en enregistre un.
set-passwords-locked = Verrouillé
set-passwords-unlock = Déverrouiller
set-passwords-untitled = Sans nom
set-passwords-copy = Copier
set-passwords-delete = Supprimer
set-passwords-copy-password = Copier le mot de passe
set-passwords-keep = Garder
set-passwords-it-leaves-the-clipboard-after-30-seconds = Il quitte le presse-papiers après 30 secondes.
set-passwords-apps-will-ask-for-it-again = L'app qui l'a enregistré le redemandera.
set-passwords-copied-cleared-in-30-seconds = Copié. Il quitte le presse-papiers dans 30 secondes.
set-passwords-changed-date = Modifié le { $date }
set-passwords-that-didnt-work = Ça n'a pas marché. Réessayez.
set-passwords-change-password = Changer le mot de passe
set-passwords-lock-now = Verrouiller maintenant
set-passwords-lock-when-the-screen-locks = Verrouiller quand l'écran se verrouille
set-passwords-lock-before-the-computer-sleeps = Verrouiller avant la mise en veille de l'ordinateur

## The desktop portal's questions (src/portal)
portal-allow = Autoriser
portal-deny = Refuser
portal-open = Ouvrir
portal-open-file = Ouvrir « { $file } »
portal-open-link = Ouvrir le lien
portal-open-with = Ouvrir avec
portal-choose-app = Choisissez une app pour l'ouvrir.
portal-no-apps = Aucune app de cet ordinateur ne peut ouvrir ceci. Installez-en une qui le peut, puis réessayez.
portal-share = Partager
portal-share-details = Partager votre nom et votre photo avec { $app } ?
portal-share-details-unnamed = Partager votre nom et votre photo avec cette app ?
portal-share-details-line = Elle pourra afficher qui vous êtes, mais ne verra pas votre mot de passe.
portal-add = Ajouter
portal-add-launcher = Ajouter « { $name } » à vos apps ?
portal-launcher-web = Une app web pour { $target }.
portal-launcher-app = { $app } l'ajoute au lanceur.
portal-launcher-unnamed = Une app l’ajoute au lanceur.
portal-launcher-name = Nom
portal-print = Imprimer
portal-print-title = Imprimer
portal-print-named = Imprimer « { $title } »
portal-print-no-printers = Aucune imprimante pour l'instant. Ajoutez-en une dans les Réglages, page Imprimantes.
portal-print-printer = Imprimante
portal-print-copies = Copies
portal-print-pages = Pages
portal-print-all = Toutes
portal-print-some = Certaines
portal-print-paper = Papier
portal-print-orientation = Orientation
portal-print-portrait = Portrait
portal-print-landscape = Paysage
portal-print-color = Couleur
portal-print-in-color = Couleur
portal-print-black-and-white = Noir et Blanc
portal-print-two-sided = Recto verso
portal-print-one-sided = Non
portal-print-long-edge = Bord Long
portal-print-short-edge = Bord Court
settings-privacy = Confidentialité
set-nav-what-apps-may-do-and-the-apps-they-added = Ce que les apps peuvent faire, et les apps qu’elles ont ajoutées
section-app-permissions = Autorisations des apps
section-added-apps = Apps ajoutées
find-app-permissions = Autorisations des apps
find-app-permissions-words = confidentialité portail flatpak bac à sable autoriser refuser capture fond d’écran caméra micro position arrière-plan redemander réinitialiser
find-added-apps = Apps ajoutées
find-added-apps-words = app web lanceur raccourci portail navigateur installer retirer
find-notifications-from-each-app = Notifications de chaque app
find-notifications-from-each-app-words = portail flatpak app muet bloquer autoriser désactiver
set-privacy-screenshots = Faire des captures sans demander
set-privacy-wallpaper = Changer le fond d’écran
set-privacy-notifications = Afficher des notifications
set-privacy-background = Tourner en arrière-plan
set-privacy-location = Voir votre position
set-privacy-camera = Utiliser la caméra
set-privacy-microphone = Utiliser le micro
set-privacy-speakers = Jouer du son
set-privacy-unsandboxed = Apps hors bac à sable
set-privacy-none-asked = Aucune app n’a encore demandé.
set-privacy-ask-again = Redemander
set-privacy-ask-again-hint = Oublier cette réponse, pour que l’app demande la prochaine fois.
set-privacy-allowed = Autorisé
set-privacy-not-allowed = Non autorisé
set-privacy-couldnt = Impossible de lire ou de changer les autorisations des apps : { $e }
set-privacy-no-launchers = Aucune app n’en a encore ajouté.
set-privacy-remove-launcher = Retirer { $name }
set-privacy-launchers-hint = Les apps web et raccourcis que votre navigateur et d’autres apps ont ajoutés au lanceur.
set-privacy-no-notifying-apps = Les apps qui envoient des notifications par le bureau apparaissent ici.
portal-always-files = Toujours ouvrir ce type de fichier avec elle
portal-always-links = Toujours ouvrir les liens de ce genre avec elle



## Settings: system services

sysbus-not-allowed = Aucun changement : le mot de passe n'a pas été saisi.
set-search-menu-search = Rechercher
set-search-menu-nothing-matches = Aucun résultat.

## Settings: Date & Time

settings-date-time = Date et heure
set-nav-the-clock-and-time-zone = L'horloge et le fuseau horaire
section-clock = Horloge
section-time = Heure
section-time-zone = Fuseau horaire
set-datetime-time = Format horaire
set-datetime-24-hour = 24 heures
set-datetime-12-hour = 12 heures
set-datetime-date = Date
set-datetime-no-date = Sans date
set-datetime-custom = Personnalisé
set-datetime-shows-as = Affichage
set-datetime-automatic-time = Régler l'heure automatiquement
set-datetime-no-time-service = Aucun service d'heure n'est installé.
set-datetime-automatic-zone = Régler le fuseau horaire automatiquement
set-datetime-automatic-zone-about = Envoie votre position approximative à Open-Meteo pour trouver le fuseau.
set-datetime-zone = Fuseau horaire
set-datetime-reading = Lecture…
set-datetime-manual = Date et heure
set-datetime-year = Année
set-datetime-month = Mois
set-datetime-day = Jour
set-datetime-hour = Heure
set-datetime-minute = Minute
set-datetime-set-time = Régler l’heure
find-time-and-date-format = Format de l'heure et de la date
find-time-and-date-format-words = 24 heures 12 heures am pm horloge panneau
find-set-the-time-automatically = Régler l'heure automatiquement
find-set-the-time-automatically-words = horloge réseau ntp synchroniser
find-time-zone = Fuseau horaire
find-time-zone-words = ville région position heure d'été

## Settings: Region & Language

settings-region-language = Région et langue
set-nav-language-and-formats = Votre langue et vos formats
section-language = Langue
section-whole-computer = Tout l'ordinateur
set-region-language = Langue
set-region-formats = Formats
set-region-computers = Comme l'ordinateur
set-region-same-as-language = Comme la langue
set-region-next-sign-in = S'applique à la prochaine connexion.
set-region-installed-only = Seules les langues installées sur cet ordinateur sont proposées.
set-region-not-set = Non défini
set-region-use-for-everyone = Utiliser pour tous
set-region-everyone-about = Sert aussi aux nouveaux comptes et à l'écran de connexion.
set-region-reading = Lecture…
find-language = Langue
find-language-words = région traduction anglais allemand français espagnol japonais chinois
find-formats = Formats
find-formats-words = nombres dates monnaie argent papier unités région

## Settings: your account and other users

accounts-wrong-password = Le mot de passe actuel est incorrect.
accounts-password-not-changed = Le mot de passe n'a pas été modifié.
set-user-page-name = Nom
set-user-page-save = Enregistrer
section-password = Mot de passe
set-user-page-current-password = Mot de passe actuel
set-user-page-new-password = Mot de passe
set-user-page-change-to = Nouveau mot de passe
set-user-page-new-password-again = Répétez le mot de passe
set-user-page-passwords-differ = Les mots de passe ne correspondent pas.
set-user-page-change-password = Changer le mot de passe
set-user-page-password-changed = Mot de passe modifié.
section-other-users = Autres utilisateurs
set-user-page-no-other-users = Pas encore d'autres utilisateurs.
set-user-page-administrator = Administrateur
set-user-page-remove-user = Supprimer { $name }
set-user-page-remove-question = Supprimer { $name } ? Vous pouvez garder ses fichiers ou les supprimer. Les fichiers supprimés sont irrécupérables.
set-user-page-keep-files = Supprimer et garder les fichiers
set-user-page-delete-files = Supprimer avec les fichiers
set-user-page-cancel = Annuler
set-user-page-add-user = Ajouter un utilisateur
set-user-page-username = Identifiant
set-user-page-username-taken = Cet identifiant est déjà pris.
set-user-page-username-rule = Minuscules, chiffres, - et _, en commençant par une lettre.
set-user-page-add = Ajouter
find-change-your-password = Changer votre mot de passe
find-change-your-password-words = connexion compte
find-other-users = Autres utilisateurs
find-other-users-words = ajouter supprimer compte administrateur personnes

## Settings: keyboard, mouse, touchpad, pen and touch

nav-input = Saisie
settings-keyboard = Clavier
settings-mouse = Souris
settings-touchpad = Pavé tactile
settings-pen-touch = Stylet et tactile
set-nav-layouts-typing-and-input-methods = Dispositions, saisie et méthodes d’entrée
set-nav-pointer-buttons-and-scrolling = Pointeur, boutons et défilement
set-nav-taps-scrolling-and-gestures = Appuis, défilement et gestes
set-nav-which-screen-pens-and-touch-work-on = Sur quel écran agissent le stylet et le tactile
section-layouts = Dispositions
section-special-keys = Touches spéciales
section-pointer = Pointeur
section-scrolling = Défilement
section-clicking = Clics
section-gestures = Gestes
section-pen-tablet = Tablette graphique
section-touchscreen = Écran tactile
set-inputs-add-layout = Ajouter une disposition…
set-inputs-remove-layout = Supprimer { $name }
set-inputs-up = Monter
set-inputs-down = Descendre
set-inputs-switch-with = Changer de disposition avec
set-inputs-no-shortcut = Aucun raccourci
set-inputs-both-shifts = Les deux touches Maj
set-inputs-per-window = Retenir la disposition de chaque fenêtre
set-inputs-repeat-delay = Délai avant répétition
set-inputs-repeat-speed = Vitesse de répétition
set-inputs-try-it = Essayez
set-inputs-hold-a-key = Maintenez une touche enfoncée
set-inputs-numlock = Verr. num. activé à la connexion
set-inputs-compose = Touche Compose
set-inputs-caps-usual = Verr. maj.
set-inputs-caps-escape = Échap
set-inputs-caps-control = Ctrl
set-inputs-caps-swap = Échanger avec Échap
set-inputs-caps-off = Désactivée
set-inputs-none = Aucune
set-inputs-custom = Personnalisé
set-inputs-right-alt = Alt droite
set-inputs-right-ctrl = Ctrl droite
set-inputs-menu-key = Touche Menu
set-inputs-right-super = Super droite
set-inputs-speed = Vitesse
set-inputs-acceleration = Accélération
set-inputs-default = Par défaut
set-inputs-adaptive = Adaptative
set-inputs-flat = Constante
set-inputs-primary-button = Bouton principal
set-inputs-left = Gauche
set-inputs-right = Droit
set-inputs-middle-paste = Coller avec le clic du milieu
set-inputs-natural-scrolling = Défilement naturel
set-inputs-wheel-speed = Vitesse de la molette
set-inputs-off-while-typing = Ignorer pendant la saisie
set-inputs-tap-to-click = Toucher pour cliquer
set-inputs-tap-and-drag = Toucher et glisser
set-inputs-right-click = Clic droit
set-inputs-by-corner = Coin inférieur droit
set-inputs-two-fingers = Deux doigts
set-inputs-scroll-with = Faire défiler avec
set-inputs-the-edge = Le bord
set-inputs-gestures = Gestes
set-inputs-three-fingers = Trois doigts vers le haut et le bas
set-inputs-workspaces = Changer d’espace de travail
set-inputs-overview = Ouvrir la vue d’ensemble
set-inputs-gesture-speed = Vitesse des gestes
set-inputs-display = Écran
set-inputs-automatic = Automatique
set-inputs-middle-click = Clic du milieu
set-inputs-back = Précédent
set-inputs-forward = Suivant
set-inputs-nothing = Rien
set-inputs-lower-button = Bouton inférieur du stylet
set-inputs-upper-button = Bouton supérieur du stylet
find-keyboard-layouts = Dispositions de clavier
find-keyboard-layouts-words = langue variante changer
find-key-repeat = Répétition des touches
find-key-repeat-words = délai vitesse maintenir verr num
find-caps-lock-and-compose-key = Verr. maj. et touche Compose
find-caps-lock-and-compose-key-words = accents caractères spéciaux
find-mouse-speed = Vitesse de la souris
find-mouse-speed-words = pointeur sensibilité accélération gaucher coller
find-mouse-scrolling = Défilement de la souris
find-mouse-scrolling-words = molette sens inverser
find-tap-to-click = Toucher pour cliquer
find-tap-to-click-words = pavé tactile glisser clic droit
find-touchpad-scrolling = Défilement du pavé tactile
find-touchpad-scrolling-words = deux doigts bord
find-touchpad-gestures = Gestes du pavé tactile
find-touchpad-gestures-words = balayer trois doigts
find-pen-tablet = Tablette graphique
find-pen-tablet-words = dessin stylet boutons écran
find-touchscreen = Écran tactile
find-touchscreen-words = tactile écran
settings-startup-apps = Applications au démarrage
set-nav-apps-that-open-when-you-sign-in = Les applications qui s’ouvrent à la connexion
set-startup-none = Rien ne s’ouvre à la connexion.
set-startup-remove = Retirer { $name }
set-startup-add-app = Ajouter une application
set-startup-add-command = Ajouter une commande
set-startup-name = Nom
set-startup-command = Commande
set-startup-add = Ajouter
section-startup-apps = Applications au démarrage
section-add = Ajouter
find-startup-apps = Applications au démarrage
find-startup-apps-words = démarrage automatique connexion ouverture de session lancer ouvrir
find-add-a-startup-app = Ajouter une application au démarrage
find-add-a-startup-app-words = démarrage automatique commande script exécuter à la connexion
settings-login-screen = Écran de connexion
set-nav-what-you-see-before-you-sign-in = Ce que vous voyez avant de vous connecter
set-login-update = Mettez Rivet Greeter à jour pour modifier ces réglages.
set-login-set-up = Configurer
set-login-use = Utiliser Rivet Greeter
set-login-on = Rivet Greeter est votre écran de connexion.
set-login-other = Un autre écran de connexion démarre avec cet ordinateur.
set-login-undo = Annuler la dernière modification
set-login-follow = Utiliser mon fond d’écran et mes couleurs
set-login-desktop = Bureau
set-login-last-used = Le dernier utilisé
set-login-auto = Ouvrir la session automatiquement
set-login-auto-other = Ouvre automatiquement la session de { $name }
set-login-show = Afficher { $name }
login-not-installed = Rivet Greeter n’est pas installé.
section-login-screen = Écran de connexion
section-signing-in = Connexion
section-people = Personnes
find-login-screen = Écran de connexion
find-login-screen-words = greeter connexion greetd gestionnaire d’affichage login
find-login-screen-wallpaper = Fond de l’écran de connexion
find-login-screen-wallpaper-words = greeter arrière-plan couleurs thème avant la connexion
find-automatic-login = Connexion automatique
find-automatic-login-words = autologin sans mot de passe session par défaut bureau
find-users-on-the-login-screen = Utilisateurs sur l’écran de connexion
find-users-on-the-login-screen-words = masquer compte liste afficher personnes
set-updates-tray = Garder Rivet Manager dans la zone de notification
set-updates-tray-hint = Il démarre à la connexion et affiche un point quand des mises à jour sont prêtes.
set-updates-notify = Envoyer une notification quand des mises à jour sont prêtes
set-updates-look-for = Rechercher des mises à jour
set-updates-only-at-sign-in = seulement à la connexion
set-updates-every-day = chaque jour
set-updates-every-hours = toutes les { $count } heures
set-updates-stable = Stable
set-updates-alpha = Alpha
set-updates-edge = Edge
set-updates-stable-hint = Les apps sans version stable reçoivent leurs versions alpha.
set-updates-alpha-hint = Les versions alpha de chaque app, dès leur sortie.
set-updates-edge-hint = Le code le plus récent de chaque app, compilé chaque nuit. Il peut casser.
set-updates-other = { $updater } met ce système à jour.
set-updates-open = Ouvrir { $updater }
set-updates-system-on = Mettre le système à jour depuis Rivet Manager
set-updates-mixtape = Une seule mise à jour couvre les paquets du système, le bureau Rivetsoft et les applications Flatpak.
set-updates-through = Les mises à jour passent par { $program }, et les applications Flatpak sont mises à jour avec elles.
set-updates-needs-packagekit = Demande PackageKit, qui n'est pas installé ici.
set-updates-image = Ce système se met à jour comme une image entière, donc Rivet Manager lui laisse les mises à jour.
set-updates-live = Une session live n'est pas mise à jour. Les mises à jour du système commencent une fois qu'il est installé.
settings-updates = Mises à jour
section-system-updates = Mises à jour du système
section-tray = Zone de notification
section-versions = Versions
set-updates-manager = Ouvrir Rivet Manager
set-nav-how-updates-arrive-and-which-versions-you-get = Comment arrivent les mises à jour et quelles versions vous recevez
find-system-updates = Mises à jour du système
find-system-updates-words = mettre à niveau paquets flatpak pacman rivet manager
find-update-tray-icon = Icône de mise à jour dans la zone de notification
find-update-tray-icon-words = notification rechercher fréquence rivet manager
find-update-channel = Canal de mise à jour
find-update-channel-words = stable alpha edge nocturne préversion versions
cli-help-settings-updates = Ouvrir les paramètres sur la page Mises à jour

## AI tools

help-mcp = Servir ses outils aux assistants IA, sur l’entrée et la sortie standard
prefs-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
settings-ai-tools = Outils d’IA
find-ai-tools = Outils d’IA
find-ai-tools-words = assistant mcp claude codex chatgpt agent automatisation autoriser demander permission copier configuration
tool-status = Voir l’état du bureau
tool-status-about = Voir le volume, la luminosité, ce qui est en lecture, le réseau, la batterie, et si Ne pas déranger, l’éclairage nocturne et le maintien en éveil sont activés.
tool-set_volume = Régler le volume
tool-set_volume-about = Régler le niveau sonore de l’ordinateur, ou couper le son.
tool-set_brightness = Régler la luminosité
tool-set_brightness-about = Régler la luminosité de l’écran de l’ordinateur.
tool-control_media = Contrôler la lecture
tool-control_media-about = Lire, mettre en pause, arrêter ou passer dans le lecteur affiché par le panneau.
tool-turn = Activer ou désactiver un réglage rapide
tool-turn-about = Activer ou désactiver Ne pas déranger, l’éclairage nocturne ou le maintien en éveil.
tool-set_wallpaper = Changer le fond d’écran
tool-set_wallpaper-about = Mettre une image sur le bureau et mettre à jour les couleurs tirées du fond d’écran.
tool-lock_screen = Verrouiller l’écran
tool-lock_screen-about = Verrouiller l’écran, de la même façon que la touche de verrouillage de la personne.

## AI tools: notifications

tool-list_notifications = Lire les notifications
tool-list_notifications-about = Lire les notifications de la liste du panneau, les dernières d’abord.
