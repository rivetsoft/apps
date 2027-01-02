# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Command line

help =
    Rivet Terminal: un terminal avec des onglets et des volets, aux couleurs de votre bureau

    Utilisation :
      rivet-terminal                    Ouvrir une fenêtre avec votre shell
      rivet-terminal -d, --directory DIR
                                        Démarrer dans DIR
      rivet-terminal -e PROGRAM [ARGS...]
                                        Lancer PROGRAM à la place du shell (tout ce qui suit -e)
      rivet-terminal --separate         Ouvrir une fenêtre qui ne rejoint pas le Rivet Terminal déjà
                                        lancé (ses onglets et volets ne peuvent pas aller dans les autres)
      rivet-terminal mcp                Servir ses outils aux assistants IA, sur l’entrée et la sortie standard
      rivet-terminal --install-desktop-entry
                                        Ajouter Rivet Terminal au lanceur d’applications (pour cet utilisateur)
      rivet-terminal -h, --help         Cette aide
      rivet-terminal -V, --version      La version

    Dans la fenêtre : Ctrl+Shift+T un nouvel onglet, Ctrl+Shift+Enter un nouveau volet, Ctrl+Shift+P toutes les commandes.
cli-added = { $path } ajouté
cli-unknown = option inconnue { $option } (voir --help)
error-find-program = impossible de trouver ce programme : { $error }
error-settings = impossible d’enregistrer les réglages : { $error }
error-write = impossible d’écrire { $path } : { $error }
error-window = impossible d’ouvrir la fenêtre : { $error }

## Tabs and panes

term-fallback = Terminal
pane-name = Terminal, volet { $number } sur { $total }
program-ended = Le programme est terminé
a-program = un programme
move-pane = Déplacer le volet
move-pane-tip = Faites-le glisser sur un autre volet pour les échanger, ou hors de la fenêtre pour le déplacer
select-first = Sélectionnez d’abord du texte
layout-flash = Disposition : { $name }
new-tab-tip = Nouvel onglet (Ctrl+Shift+T)
layout-tip = Disposition : { $name } (Ctrl+Shift+L pour la suivante)
new-pane-tip = Nouveau volet à côté de celui-ci (Ctrl+Shift+Enter)
drop-to-paste = Déposez pour coller le chemin
sync-failed = Les réglages n’ont pas été synchronisés.
sync-fix = Préférences…

## Menus

menu-menu = Menu
menu-file = Fichier
menu-edit = Édition
menu-view = Affichage
menu-help = Aide
menu-layout = Disposition
menu-find = Rechercher…
menu-usual-size = Taille normale
menu-hide-menu-bar = Masquer la barre de menus
menu-show-menu-bar = Afficher la barre de menus
menu-about = À propos de Rivet Terminal
menu-detach-pane = Détacher le volet
menu-move-pane-to = Déplacer le volet vers
menu-detach-tab = Détacher l’onglet
menu-move-tab-to = Déplacer l’onglet vers

## Find bar

find-hint = Rechercher dans l’historique
find-none = Aucun
find-older-tip = Plus ancien (Enter)
find-newer-tip = Plus récent (Shift+Enter)
find-close-tip = Fermer (Esc)

## Questions before closing

close-pane-title = Fermer ce volet pendant que { $what } est en cours ?
close-pane-line = Il sera arrêté.
close-tab-title = Fermer cet onglet pendant que { $what } est en cours ?
close-tab-line = Tout ce qui tourne dans ses volets sera arrêté.
close-window-title = Fermer cette fenêtre pendant que { $what } est en cours ?
close-window-line = Tout ce qui y tourne sera arrêté.
quit-title = Quitter pendant que { $what } est en cours ?
quit-line = Tout ce qui tourne dans la fenêtre sera arrêté.
quit-line-all = Tout ce qui tourne dans toutes les fenêtres sera arrêté.

## All Commands and the theme chooser

quick-group-go = Aller
quick-group-layout = Disposition
quick-group-theme = Thème
quick-group-app = Appli
quick-move-pane-to = Déplacer le volet vers { $name }
quick-move-pane-forward = Avancer le volet
quick-move-pane-back = Reculer le volet
quick-copy-on-select = Copier à la sélection
quick-color-theme = Thème de couleurs…
quick-follow-system = Suivre le système
quick-light = Clair
quick-dark = Sombre
quick-hint = Lancer une commande…
quick-empty = Aucune commande correspondante
quick-legend = Haut/Bas choisir   ·   Enter lancer   ·   Esc fermer
themes-hint = Choisissez un thème de couleurs pour le terminal…
themes-empty = Aucun thème correspondant
themes-legend = Haut/Bas aperçu   ·   Enter choisir   ·   Esc garder l’actuel
theme-follow-app = Suivre les couleurs de l’application

## Keyboard page

group-tabs-and-panes = Onglets et volets
group-text = Texte
action-next_layout = Disposition suivante
action-zoom_pane = Agrandir le volet
action-copy = Copier
action-paste = Coller
action-find = Rechercher dans l’historique
action-clear_scrollback = Effacer l’historique
action-scroll_line_up = Monter d’une ligne
action-scroll_line_down = Descendre d’une ligne
action-scroll_page_up = Monter d’une page
action-scroll_page_down = Descendre d’une page
action-scroll_top = Aller tout en haut
action-scroll_bottom = Aller tout en bas
action-zoom_in = Texte plus grand
action-zoom_out = Texte plus petit
action-zoom_reset = Taille de texte normale
action-quick_actions = Toutes les commandes
action-color_theme = Thème de couleurs…
key-open-a-link = Ouvrir un lien
keys-ctrl-click = Ctrl+clic
key-select-a-word-a-line = Sélectionner un mot / une ligne
keys-double-triple-click = Double / triple clic

## Preferences

prefs-terminal = Terminal
prefs-behavior = Comportement
prefs-appearance-about = Clair ou sombre, couleur d’accent, taille du texte et barre de menus
prefs-terminal-about = Couleurs, police et curseur du terminal
prefs-behavior-about = Ce qui se lance dans un nouvel onglet, l’historique et la fermeture
prefs-cloud-about = Votre Burrow et ce qui se synchronise avec lui
prefs-keyboard-about = Cliquez sur une ligne pour changer ses touches
section-window = Fenêtre
menu-bar = Barre de menus
menu-bar-hint = Quand elle est masquée, ses menus passent dans le bouton de menu. Ctrl+Shift+M l’affiche ou la masque.
section-colors = Couleurs
color-theme = Thème de couleurs
follow-app-colors = Suivre les couleurs de l’application
themes-dark = SOMBRES
themes-light = CLAIRS
bold-bright = Texte en gras avec les couleurs vives
section-text = Texte
font = Police
font-system = Système ({ $name })
size = Taille
padding = Marge autour
cursor = Curseur
cursor-block = Bloc
cursor-beam = Barre
cursor-underline = Souligné
section-starting = Démarrage
run = Lancer
login-shell-hint = Votre shell de connexion
run-hint = Vide, votre shell de connexion est lancé. Les nouveaux onglets et volets démarrent dans le dossier où vous êtes.
section-scrollback = Historique
lines-kept = Lignes conservées
lines-hint = Pour les onglets et volets ouverts à partir de maintenant.
section-selecting = Sélection et sonnerie
copy-on-select = Copier le texte dès qu’il est sélectionné
flash-bell = Faire clignoter le volet à la sonnerie
section-closing = Fermeture
confirm-close = Demander avant de fermer si un programme est en cours
confirm-close-hint = Seulement quand autre chose que le shell tourne (un éditeur, une compilation, ssh…).
cloud-why = Associez cet ordinateur à votre Burrow pour garder les mêmes réglages de Terminal sur tous vos ordinateurs.
cloud-settings = Garde l’apparence, les polices et les touches de Terminal identiques sur tous les ordinateurs associés.
keys-plain-ctrl = Ctrl et une lettre vont aux programmes du terminal, les touches de Terminal utilisent donc Ctrl+Shift.
about-line = Un terminal avec des onglets et des volets, dans le style des apps Rivetsoft.
about-emulation = Émulation de terminal par alacritty_terminal (Apache-2.0).

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
tool-list_sessions = Lister les terminaux ouverts
tool-list_sessions-about = Voir les terminaux ouverts dans Rivet Terminal, avec le numéro, la fenêtre, l’onglet et le dossier de chacun, et ce qui y tourne.
tool-read_output = Lire la sortie d’un terminal
tool-read_output-about = Lire les dernières lignes d’un terminal, y compris ce qui a défilé hors de la vue.
tool-run_command = Exécuter une commande dans un nouvel onglet
tool-run_command-about = Ouvrir un nouvel onglet dans Rivet Terminal et y exécuter une commande dans le shell de la personne, où elle peut la voir.
