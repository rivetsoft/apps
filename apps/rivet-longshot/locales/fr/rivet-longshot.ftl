# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-longshot --help, and what it prints. Keep the command, its options and PICTURE, FOLDER as they are; the descriptions are lined up after them by the program.

help-title = Rivet Long Shot : parcourir les images d’un dossier
help-usage = Utilisation :
help-open-empty = Ouvrir sans image : ouvrez-en une ou déposez-la
help-open-picture = Ouvrir une image et parcourir le reste de son dossier
help-open-folder = Ouvrir la première image d’un dossier
help-sort =
    Parcourir le dossier dans cet ordre (Rivet Files
    transmet l’ordre dans lequel il affiche le dossier)
help-slideshow = Lancer un diaporama à partir de cette image
help-desktop-entry = Ajouter Rivet Long Shot au lanceur d’apps (pour cet utilisateur)
help-help = Cette aide
help-version = La version
help-keys =
    Touches : Left et Right passent d’une image à l’autre, + et - zooment, 0 ajuste, 1 affiche à 100 %,
    R et Shift+R font pivoter, H et V retournent, F5 lance un diaporama, F11 remplit l’écran,
    I affiche les détails, Delete met l’image à la corbeille.
cli-added = { $path } ajouté

## Errors on the command line, after "rivet-longshot: ". Clauses in lower case.

error-no-program = programme introuvable : { $error }
error-write = impossible d’écrire { $path } : { $error }
error-sort = --sort accepte name, size, type ou modified
error-unknown-option = option inconnue { $option } (voir --help)
error-window = impossible d’ouvrir la fenêtre : { $error }
error-settings = impossible d’enregistrer les réglages : { $error }
error-samples = impossible de créer les images d’exemple : { $error }

## The window title.

window-title = { $name } – Rivet Long Shot

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Fichier
menu-edit = Édition
menu-view = Affichage
menu-help = Aide
menu-button = Menu
menu-open-with = Ouvrir avec
menu-copy = Copier
menu-slideshow-speed = Vitesse du diaporama
menu-every-seconds = { $seconds ->
    [one] Chaque seconde
   *[other] Toutes les { $seconds } secondes
}

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Ouvrir…
action-open_folder = Ouvrir un dossier…
action-save = Enregistrer l’image pivotée
action-save_as = Enregistrer une copie…
action-set_wallpaper = Définir comme fond d’écran
action-turn_left = Pivoter à gauche
action-turn_right = Pivoter à droite
action-flip_across = Retourner horizontalement
action-flip_down = Retourner verticalement
action-previous = Précédente
action-next = Suivante
action-first = Première image
action-last = Dernière image
action-fit = Ajuster à la fenêtre
action-actual_size = Taille réelle
action-details = Détails
action-strip = Bande d’images
action-slideshow = Diaporama
action-about = À propos de Rivet Long Shot

## Keyboard page: keys that can't be changed.

key-copy-the-picture = Copier l’image
key-pause-the-slideshow = Mettre le diaporama en pause
key-leave-the-slideshow-or-full-screen = Quitter le diaporama ou le plein écran

## The toolbar: tooltips on its buttons.

tip-open = Ouvrir une image
tip-previous = Précédente
tip-next = Suivante
tip-details = Détails
tip-slideshow = Diaporama
tip-turn-right = Pivoter à droite
tip-turn-left = Pivoter à gauche
tip-zoom-in = Zoom avant
tip-zoom-out = Zoom arrière
tip-flip = Retourner horizontalement
tip-flip-key = Retourner horizontalement ({ $across })
tip-flip-keys = Retourner horizontalement ({ $across }) ; { $down } retourne verticalement
tip-zoom = Ajuster à la fenêtre ou afficher à 100 %
tip-zoom-keys = Ajuster à la fenêtre ({ $fit }) ou afficher à 100 % ({ $actual })
tip-zoom-fit-key = Ajuster à la fenêtre ({ $fit }) ou afficher à 100 %
tip-zoom-actual-key = Ajuster à la fenêtre ou afficher à 100 % ({ $actual })

## The toolbar: the picture's place in its folder and the zoom level.

count = { $place } sur { $total }
zoom-fit = Ajusté
zoom-percent = { $percent } %
zoom-name = Zoom, { $level }

## Messages that show for a few seconds at the bottom. $name is a picture's file name; $error is the system's reason.

said-saved-turned = Enregistrée pivotée.
said-trashed = « { $name } » a été mis à la corbeille.
said-copy-saved = Copie enregistrée sous « { $name } ».
said-copied = « { $name } » copiée.
said-wallpaper = « { $name } » est maintenant le fond d’écran.
error-copy-save = Impossible d’enregistrer une copie sous « { $name } » : { $error }.
error-trash = « { $name } » n’a pas pu être mis à la corbeille ({ $error }).
error-restore-taken = « { $name } » est toujours dans la corbeille : un autre fichier porte maintenant son nom.
error-restore = « { $name } » n’a pas pu être remis en place ({ $error }).
error-wallpaper = Impossible de joindre Rivet Shell pour changer le fond d’écran.
error-read = Impossible de lire l’image ({ $error }).
error-read-plain = Impossible de lire l’image.
error-copy = Impossible de copier l’image.

## Saving a turned picture: why it didn't work.

error-read-again = Impossible de relire l’image ({ $error }).
error-jpeg-layout = Les détails de ce JPEG sont organisés d’une façon qui ne peut pas être modifiée sans risque, il a donc été laissé tel quel.
error-write-turned = Impossible d’écrire l’image pivotée ({ $error }).
error-cant-turn-kind = Ce type d’image ne peut pas être enregistré pivoté.
error-permission = Vous n’avez pas l’autorisation de modifier cette image.
error-save-turned = Impossible d’enregistrer l’image pivotée ({ $error }).

## The file picker.

picker-open-folder = Ouvrir un dossier
picker-open-picture = Ouvrir une image
picker-pictures = Images
picker-save-copy = Enregistrer une copie
picker-kind-pictures = Images { $kind }

## The picture.

picture-cant-show = « { $name } » ne peut pas être affichée
picture-paused = Diaporama en pause
empty-title = Aucune image ouverte
empty-line = Ouvrez-en une ou déposez-la ici pour parcourir son dossier.
empty-open = Ouvrir…
drop-to-open = Déposez pour ouvrir
arrow-previous = Image précédente
arrow-next = Image suivante
arrow-previous-tip = Précédente (Left)
arrow-next-tip = Suivante (Right)
strip-name = Images de ce dossier

## A bar over the picture while it's turned or flipped.

turn-view-only = Pivotée pour l’affichage seulement : ce type d’image ne peut pas être enregistré pivoté.
turn-ask = Pivotée pour l’affichage. L’enregistrer ainsi ?
turn-save = Enregistrer
turn-back = Annuler la rotation

## "Save the turned picture?", asked before moving on from a turned picture.

ask-title = Enregistrer l’image pivotée ?
ask-save = Enregistrer pivotée
ask-leave = Laisser telle quelle
ask-note-only = Seule l’indication du haut de l’image change, donc aucun pixel n’est perdu.
ask-rewrite = Elle est réécrite en { $kind } avec les mêmes pixels.
ask-rewrite-camera = Elle est réécrite en { $kind } avec les mêmes pixels. Ses données d’appareil photo ne sont pas conservées.

## The details beside the picture. Row names are narrow; keep them short.

details-kind-size = { $kind } · { $size }
details-picture = Image
details-camera = Appareil photo
details-size = Taille
details-pixels = { $width } × { $height } pixels
details-kind = Type
details-color = Couleur
details-frames = Images
details-frames-value = { $frames }, { $seconds } secondes
details-file-size = Taille du fichier
details-changed = Modifié
details-changed-value = { $date }, { $time }
details-folder = Dossier

## Preferences: the line under each page's title, and the About page.

prefs-appearance-about = Couleurs, style et taille du texte
prefs-keyboard-about = Les touches et ce qu’elles font
about-line = Parcourez les images d’un dossier

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Servir ses outils aux assistants IA, sur l’entrée et la sortie standard
prefs-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
tool-list_pictures = Lister les images d’un dossier
tool-list_pictures-about = Les images d’un dossier, dans l’ordre où la visionneuse les parcourt, chacune avec sa taille et sa date de modification.
tool-read_details = Lire les détails d’une image
tool-read_details-about = La taille en pixels, le format, les couleurs, les images et ce que l’appareil a noté : la date, l’appareil, l’objectif, l’exposition et le lieu.
tool-turn_picture = Tourner ou retourner une image
tool-turn_picture-about = Tourne une image d’un quart de tour, la met à l’envers ou la retourne, et l’enregistre ainsi dans son fichier.
tool-open_picture = Ouvrir une image dans Rivet Long Shot
tool-open_picture-about = Montre une image à la personne dans une fenêtre de Rivet Long Shot, avec le reste de son dossier à parcourir.
