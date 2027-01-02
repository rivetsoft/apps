# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-reader --help, and what it prints. Keep the command, its options and FILE as they are; the descriptions are lined up after them by the program.

help-title = Rivet Reader : lisez des PDF et des bandes dessinées, en défilement ou page par page
help-usage = Utilisation :
help-desktop-entry = Ajouter Rivet Reader au lanceur d’apps (pour cet utilisateur)
help-help = Cette aide
help-version = La version
cli-added = { $path } ajouté
help-open-empty = Ouvrir sans document : ouvrez-en un ou déposez-le
help-open-file = Ouvrir un PDF, une BD (cbz, cbr, cb7) ou une image
help-resume = Un fichier s’ouvre à la page où on l’a laissé.

## Errors on the command line, after "rivet-reader: ". Clauses in lower case. $error is the system's reason.

error-no-program = programme introuvable : { $error }
error-write = impossible d’écrire { $path } : { $error }
error-unknown-option = option inconnue { $option } (voir --help)
error-window = impossible d’ouvrir la fenêtre : { $error }
error-settings = impossible d’enregistrer les réglages : { $error }

## The window title.

window-title = { $name } – Rivet Reader

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Fichier
menu-edit = Édition
menu-view = Affichage
menu-help = Aide
menu-button = Menu
menu-go = Aller
menu-copy = Copier
menu-dark-pages = Pages sombres
menu-zoom = Zoom
dark-with-desktop = Comme le bureau
dark-always = Toujours
dark-never = Jamais
zoom-fit-width = Ajuster à la largeur
zoom-fit-page = Ajuster à la page
zoom-percent = { $percent } %

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Ouvrir…
action-print = Imprimer…
action-select_all = Sélectionner le texte de la page
action-single_page = Page unique
action-status_bar = Barre d’état
action-dark_pages = Pages sombres
action-fit_width = Ajuster à la largeur
action-actual_size = Taille réelle
action-fit_page = Ajuster à la page
action-rotate_right = Pivoter à droite
action-rotate_left = Pivoter à gauche
action-menu_bar = Afficher la barre de menus
action-first_page = Première page
action-last_page = Dernière page
action-about = À propos de Rivet Reader

## Keyboard page and Quick Actions: groups of Rivet Reader's own, and keys that can't be changed.

group-zoom = Zoom
group-find = Rechercher
key-copy-the-selected-text = Copier le texte sélectionné
key-next-or-previous-match-in-the-find-box = Résultat suivant ou précédent, dans la recherche
key-close-the-find-bar-or-clear-the-selection = Fermer la barre de recherche ou effacer la sélection
key-next-or-previous-page = Page suivante ou précédente
key-scroll = Défiler
key-scroll-a-screen = Défiler d’un écran

## Quick Actions (Ctrl+Shift+P): commands, the outline's sections and pages.

quick-hint = Tapez une commande, une section ou un numéro de page…
quick-empty = Aucun résultat
quick-legend = Up/Down choisir   ·   Enter exécuter   ·   Esc fermer
quick-go-to-page = Aller à la page { $page }
page-number = Page { $page }

## The toolbar and status bar.

tip-sidebar = Barre latérale
tip-open = Ouvrir un document
tip-find = Rechercher
tip-dark-pages = Pages sombres : texte clair sur pages sombres
tip-single-page = Page unique : une page à la fois, au lieu d’un défilement
tip-rotate = Pivoter
tip-zoom-in = Zoom avant
tip-zoom-out = Zoom arrière
page-field = Numéro de page
page-of = sur { $total }

## The find bar.

find-hint = Rechercher dans le document
find-previous = Précédent
find-next = Suivant
find-match-case = Respecter la casse
find-match-case-tip = Respecter les majuscules et minuscules
find-not-found = Introuvable
find-searching = Recherche page { $page } sur { $total }…
find-count = { $count }
find-count-searching = { $count }, recherche…
find-at = { $at } sur { $count }
find-at-searching = { $at } sur { $count }, recherche…
find-close = Fermer (Esc)

## The sidebar.

side-pages = Pages
side-outline = Plan

## The pages.

pages-name = Pages
scroll-name = Position dans le document
opening = Ouverture de { $name }…
opening-stop = Arrêter
empty-title = Aucun document ouvert
empty-line = Ouvrez un PDF ou une BD, ou déposez-le ici.
empty-open = Ouvrir…
failed-title = Impossible d’ouvrir { $name }
no-pdfium-title = PDFium n’est pas installé
no-pdfium-line = Installez-le avec votre gestionnaire de paquets, ou obtenez Rivet Reader depuis Rivet Manager.

## Messages at the bottom for a few seconds. $error is why, from the system.

said-printed = Envoyé à l’imprimante.
error-print = Le document n’a pas été imprimé.
error-link = Le lien ne s’est pas ouvert.

## A locked PDF: the password window.

password-title = { $name } est verrouillé
password-line = Tapez son mot de passe pour l’ouvrir.
password-wrong = Ce mot de passe ne l’a pas ouvert. Réessayez.
password-open = Ouvrir
password-field = Mot de passe

## Properties: a window of the document's details. Row names are narrow; keep them short.

props-title = Propriétés
props-file = Fichier
props-folder = Dossier
props-doc-title = Titre
props-author = Auteur
props-subject = Sujet
props-made-with = Créé avec
props-pdf-version = Version PDF
props-pages = Pages
props-page-size = Format de page
props-page-size-value = { $width } × { $height } mm ({ $width_in } × { $height_in } po)
props-file-size = Taille du fichier

## The file picker, and dropping a file on the window.

picker-open = Ouvrir un document
picker-pictures = Images
drop-to-open = Déposez pour ouvrir

## Preferences.

prefs-appearance-about = Couleurs, style et taille du texte
prefs-keyboard-about = Les touches et ce qu’elles font
prefs-general-about = Comment Rivet Reader affiche les documents
prefs-pages = Pages
prefs-dark-pages = Pages sombres
prefs-single = Afficher une page à la fois
prefs-window = Fenêtre
prefs-menubar = Afficher la barre de menus
prefs-statusbar = Afficher la barre d’état
about-line = Lisez des PDF et des BD.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Servir ses outils aux assistants IA, sur l’entrée et la sortie standard
prefs-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
tool-read_document = Lire les informations d’un document
tool-read_document-about = Le nombre de pages d’un document, son titre et son auteur, et son plan avec la page de chaque titre.
tool-read_pages = Lire des pages en texte
tool-read_pages-about = Le texte des pages d’un PDF, tel que le donne une copie depuis la fenêtre.
tool-search_document = Rechercher dans un document
tool-search_document-about = Trouve des mots dans un PDF : chaque endroit où ils sont, avec sa page et les mots autour.
tool-list_recent = Lister les documents récents
tool-list_recent-about = Les documents ouverts récemment, le plus récent d’abord, avec la page où chacun a été laissé.
tool-open_document = Ouvrir un document dans Rivet Reader
tool-open_document-about = Montre un document à la personne dans une fenêtre de Rivet Reader, à la page indiquée ou là où elle l’a laissé.
