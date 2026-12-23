# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-snip --help, and what it prints. Keep the commands, their options, FILE and SECONDS as they are; the descriptions are lined up after them by the program.

help-title = Rivet Snip : recadrez et annotez des captures d’écran
help-usage = Utilisation :
help-desktop-entry = Ajouter Rivet Snip au lanceur d’apps (pour cet utilisateur)
help-help = Cette aide
help-version = La version
cli-added = { $path } ajouté
help-open-file = Ouvrir une image (PNG, JPEG ou WebP) pour la recadrer et l’annoter
help-stdin = Lire l’image sur l’entrée standard
help-capture =
    Capturer l’écran et ouvrir l’image, après une attente
    si demandé
help-clipboard = Ouvrir l’image du presse-papiers
help-empty = Ouvrir sans image : en capturer, en ouvrir ou en coller une
help-options = Options :
help-replace =
    Enregistrer écrase FILE. Sans cette option, Enregistrer crée un nouveau fichier
    à côté de FILE et l’original reste tel quel.
help-compositor =
    Pour un compositeur : lancez `rivet-snip FILE --replace` sur la capture qu’il a enregistrée, ou envoyez le PNG
    à `rivet-snip -`. Dans la fenêtre : Ctrl+C copie l’image, Ctrl+S l’enregistre.

## Errors on the command line, after "rivet-snip: ". Clauses in lower case. $error is the system's reason.

error-no-program = programme introuvable : { $error }
error-write = impossible d’écrire { $path } : { $error }
error-unknown-option = option inconnue { $option } (voir --help)
error-window = impossible d’ouvrir la fenêtre : { $error }
error-settings = impossible d’enregistrer les réglages : { $error }
error-delay = --delay attend un nombre de secondes, jusqu’à 60

## Why a picture couldn't be opened or taken. $path is a file; $error the reason. Lower-case parts are put after one of the sentences.

cant-open-picture = Impossible d’ouvrir l’image : { $error }.
cant-take-screenshot = Impossible de faire la capture : { $error }.
cant-open-clipboard = Impossible d’ouvrir l’image du presse-papiers : { $error }.
cant-read-file = Impossible de lire { $path } : { $error }
cant-open-file = Impossible d’ouvrir { $path } : { $error }
cant-save-file = Impossible d’enregistrer { $path } : { $error }.
not-a-picture = ce n’est pas une image lisible ({ $error })
picture-empty = l’image est vide
cant-read-stdin = impossible de lire l’image : { $error }
no-picture-came = aucune image n’est arrivée
screenshot-refused = le bureau n’a pas autorisé la capture
clipboard-needs-wl-paste = lire le presse-papiers en ligne de commande demande wl-paste (wl-clipboard)
clipboard-no-picture = il n’y a pas d’image dans le presse-papiers

## File names.

file-screenshot = Capture d’écran du { $date }
file-marked = { $name } annoté
file-picture = Image

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Fichier
menu-edit = Édition
menu-view = Affichage
menu-help = Aide
menu-button = Menu

## Keyboard actions: menu items, Quick Actions, the Keyboard page and the tools' tooltips.

action-take_screenshot = Faire une capture
action-open = Ouvrir…
action-copy = Copier
action-save_as = Enregistrer sous…
action-close_after_copying = Fermer après la copie
action-remove_mark = Supprimer l’annotation
action-undo_crop = Annuler le recadrage
action-zoom_fit = Zoom adapté
action-actual_size = Taille réelle
action-tool_select = Sélection
action-tool_crop = Recadrer
action-tool_arrow = Flèche
action-tool_line = Ligne
action-tool_box = Rectangle
action-tool_oval = Ovale
action-tool_pen = Stylo
action-tool_highlighter = Surligneur
action-tool_text = Texte
action-tool_number = Numéro
action-tool_blur = Flou
action-about = À propos de Rivet Snip
group-tools = Outils
group-help = Aide

## Keyboard page: keys that can't be changed. Keep the key names; translate the words in them ("drag", "scroll").

key-paste-a-picture = Coller une image
key-clear-the-selection-or-stop-a-crop = Effacer la sélection ou arrêter un recadrage
key-keep-a-line-straight-or-a-shape-square = Garder une ligne droite ou une forme carrée
key-finish-the-text-start-a-new-line-in-it = Terminer le texte / y commencer une nouvelle ligne
key-zoom = Zoom
key-move-around-a-zoomed-picture = Se déplacer dans une image agrandie
keys-shift-drag = Shift+glisser
keys-ctrl-scroll = Ctrl+molette
keys-scroll-or-middle-drag = Molette, ou glisser avec le bouton du milieu

## What each tool does, after its name in its tooltip.

tip-select = Déplacer une annotation.
tip-select-remove = Déplacer une annotation, ou la supprimer avec { $keys }.
tip-crop = Glissez sur la partie à garder.
tip-blur = Glissez sur ce qui ne doit pas être lu.
tip-text = Cliquez, tapez, puis appuyez sur Entrée.
tip-number = Chaque clic place le numéro suivant.
tip-shape = Maintenez Shift pour la garder droite ou carrée.
tip-tool = { $tool }. { $what }

## The toolbar and the bar at the bottom.

tip-with-keys = { $tip } ({ $keys })
toolbar-save = Enregistrer
toolbar-copy = Copier
colors = Couleur
color-red = Rouge
color-orange = Orange
color-yellow = Jaune
color-green = Vert
color-blue = Bleu
color-pink = Rose
color-white = Blanc
color-black = Noir
widths = Épaisseur du trait
width-thin = Fin
width-medium = Moyen
width-thick = Épais
zoom-fit = Ajusté

## The picture.

empty-title = Pas encore d’image
empty-line = Faites une capture, ouvrez une image avec Ctrl+O ou collez-en une avec Ctrl+V.
canvas = Image
drop-open = Déposez pour ouvrir
sample-text = Appuyez ici

## The status bar.

said-copied = Copié dans le presse-papiers
said-saved = Enregistré sous { $path }
said-cropped = Recadré en { $width } × { $height }
said-drop-first = Copiez ou enregistrez d’abord les annotations, puis déposez l’image à nouveau.

## Questions and the file picker.

ask-close = Fermer sans copier ni enregistrer ?
ask-close-button = Fermer
ask-open = Ouvrir une autre image sans copier ni enregistrer celle-ci ?
ask-open-button = Ouvrir une autre
ask-line = Les annotations que vous avez faites seront perdues.
ask-keep = Continuer l’édition
picker-save = Enregistrer l’image
picker-open = Ouvrir une image
filter-png = Images PNG

## Preferences.

prefs-appearance-about = Couleurs, style et taille du texte
prefs-keyboard-about = Les touches et ce qu’elles font
about-line = Recadrez et annotez des captures d’écran, puis copiez-les ou enregistrez-les
