# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-snip --help, and what it prints. Keep the commands, their options, FILE and SECONDS as they are; the descriptions are lined up after them by the program.

help-title = Rivet Snip : recadrez et annotez des captures d’écran, et enregistrez l’écran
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
tip-text = Cliquez, tapez, puis appuyez sur Enter.
tip-number = Chaque clic place le numéro suivant.
tip-shape = Maintenez Shift pour la garder droite ou carrée.
tip-tool = { $tool }. { $what }

## The toolbar and the bar at the bottom.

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

## Screen recording.

help-record = Choisir quoi enregistrer
help-record-now = Commencer à enregistrer l’écran
help-record-options = Avec le son, ou en WebM
help-record-stop = Arrêter l’enregistrement et le sauvegarder
help-video = Ouvrir, copier ou rogner un enregistrement
action-record_screen = Enregistrer l’écran…
record-what = Enregistrer
record-sound = Son
record-screen = Écran
record-window = Fenêtre
record-region = Zone
record-microphone = Microphone
record-computer-sound = Son de l’ordinateur
record-format = Format
record-start = Enregistrer
record-cancel = Annuler
record-stop = Arrêter l’enregistrement
record-close = Fermer
record-open = Ouvrir
record-copy-path = Copier le chemin
record-trim = Rogner…
record-save-trimmed = Enregistrer la coupe
record-trim-start = Début
record-trim-end = Fin
record-trim-needs = Il faut ffmpeg pour rogner.
record-trim-failed = Impossible de rogner l’enregistrement : { $error }
record-saved = Enregistrement sauvegardé
record-failed = Impossible d’enregistrer l’écran
record-copied-path = Chemin copié
record-drag = Faites glisser sur la partie à enregistrer. Appuyez sur Échap pour annuler.
record-tray-time = Enregistrement { $time }
record-file = Enregistrement d’écran du { $date }
record-file-trimmed = { $name } rogné
record-none-running = aucun enregistrement en cours
record-already = un enregistrement est déjà en cours
record-cant-listen = impossible d’attendre l’ordre d’arrêt : { $error }
record-cant-write = impossible d’écrire { $path } : { $error }
record-didnt-start = L’enregistrement n’a pas démarré : { $error }
record-nothing = Rien n’a été enregistré. { $error }
record-no-frame = impossible d’obtenir une image de l’écran partagé
record-sound-failed = Impossible d’ajouter le son ({ $error }). Les fichiers sont dans { $path }.
record-no-sound = aucun son n’est arrivé, l’enregistrement est donc muet
record-missing-screen = Installez GStreamer avec son greffon PipeWire, ou wf-recorder.
record-missing-encoder = Installez un encodeur vidéo pour GStreamer (gst-plugins-good et gst-plugins-ugly).
record-missing-portal = Le partage d’écran n’est pas disponible sur ce bureau. Installez xdg-desktop-portal et le backend de votre bureau.
record-missing-window = Pour enregistrer une fenêtre, il faut GStreamer avec son greffon PipeWire, ou gpu-screen-recorder.
record-missing-region = Pour enregistrer une zone, il faut wf-recorder et slurp.
record-missing-sound = Il faut ffmpeg pour enregistrer le son.
record-missing-pipewire = Il faut pw-record, de PipeWire, pour enregistrer le son.

## AI tools

help-mcp = Servir ses outils aux assistants IA, sur l’entrée et la sortie standard
prefs-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
tool-list_captures = Lister les captures et les enregistrements
tool-list_captures-about = Les captures et enregistrements d’écran gardés sur cet ordinateur, les plus récents d’abord.
tool-take_screenshot = Prendre une capture d’écran
tool-take_screenshot-about = Enregistrer une image de tout l’écran avec les autres captures.
tool-open_picture = Ouvrir une image dans Rivet Snip
tool-open_picture-about = Ouvrir une image dans la fenêtre de Rivet Snip, pour que la personne la recadre et l’annote.
tool-start_recording = Enregistrer l’écran
tool-start_recording-about = Enregistrer l’écran, ou une fenêtre ou une zone choisie par la personne, avec le son si demandé.
tool-stop_recording = Arrêter l’enregistrement de l’écran
tool-stop_recording-about = Terminer l’enregistrement en cours de Rivet Snip et le garder dans Vidéos.
