# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Preferences pages: the sidebar names, each page’s title and the line under it.

prefs-views = Vues
prefs-behavior = Comportement
prefs-menu = Menu
prefs-modules = Modules
prefs-system = Système
prefs-plugins = Extensions
prefs-menu-title = Menu et barre d’outils
prefs-appearance-about = L’apparence de Rivet Files : style, couleurs, icônes et polices
prefs-views-about = L’affichage des fichiers dans les dossiers
prefs-behavior-about = Le fonctionnement des clics, de la suppression et du clavier
prefs-menu-about = L’affichage de la barre de menus, et les boutons de la barre d’outils
prefs-modules-about = Des outils en plus, à activer ou désactiver
prefs-system-about = L’intégration de Rivet Files au bureau et au terminal
prefs-ai-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
prefs-plugins-about = Ce que les extensions ajoutent à Rivet Files, et lesquelles sont activées
prefs-keyboard-about = Les touches et leur rôle

## Messages after an action: short lines in the status bar.

flash-opening = Ouverture de « { $name } »…
flash-restore-to-open = Restaurez l’élément depuis la Corbeille pour l’ouvrir.
flash-cut = { $count ->
    [one] { $count } élément coupé. Collez-le pour le déplacer.
   *[other] { $count } éléments coupés. Collez-les pour les déplacer.
}
flash-copied = { $count ->
    [one] { $count } élément copié. Collez-le pour le copier.
   *[other] { $count } éléments copiés. Collez-les pour les copier.
}
flash-undo = Annulation : { $what }
flash-redo = Rétablissement : { $what }
flash-nothing-to-undo = Rien à annuler
flash-nothing-to-redo = Rien à rétablir
flash-bookmarked = « { $name } » ajouté aux signets
flash-location-copied = Emplacement copié
flash-safe-to-remove = { $name } peut être retiré en toute sécurité
flash-window-failed = Impossible d’ouvrir une fenêtre : { $error }
flash-vim-keys-on = Les touches Vim sont activées : appuyez sur / pour rechercher, ou désactivez-les dans Préférences, Comportement
flash-menu-bar-hidden = Barre de menus masquée.
flash-menu-bar-hidden-key = Barre de menus masquée. Appuyez sur { $key } pour la réafficher.
flash-desktop-colors = Les couleurs du bureau ont changé. Rivet les utilise désormais.

## Names for new items, before the person renames them.

new-folder-name = Dossier sans titre
new-file-name = Document sans titre

## Error windows: a title, and a line saying what happened.

error-open-title = Impossible d’ouvrir
error-open-file-title = Impossible d’ouvrir le fichier
error-open-edit-title = Impossible d’ouvrir Rivet Edit
error-open-diskjockey-title = Impossible d’ouvrir Rivet Disk Jockey
error-open-longshot-title = Impossible d’ouvrir Rivet Long Shot
error-terminal-title = Impossible d’ouvrir un terminal
error-eject-title = Impossible d’éjecter
error-run-title = Impossible d’exécuter
error-undo-rename-title = Impossible d’annuler le renommage
error-gone = { $path } n’existe plus.
error-eject = { $name } est occupé ou vous n’avez pas le droit de le démonter.
error-already-exists = « { $name } » existe déjà.

## Status bar

status-vim-visual = -- VISUAL --

## The menu bar. Menu names are short; the bar is narrow.

menu-file = Fichier
menu-edit = Édition
menu-view = Affichage
menu-go = Aller
menu-bookmarks = Signets
menu-help = Aide
menu-empty-trash = Vider la Corbeille
menu-undo-what = Annuler : { $what }
menu-redo-what = Rétablir : { $what }
menu-cut = Couper
menu-copy = Copier
menu-paste = Coller
menu-bulk-rename = Renommer par lot…
menu-restore = Restaurer
menu-thumbnails = Miniatures des images
menu-sort = Trier les éléments
menu-connect-to-server = Se connecter à un serveur…
menu-about = À propos de Rivet Files
menu-leave-zen = Quitter le mode Zen
menu-show-menu-bar = Afficher la barre de menus
menu-customize-toolbar = Personnaliser la barre d’outils…
menu-reset-toolbar = Réinitialiser la barre d’outils
menu-edit-location = Modifier l’emplacement
menu-open-in-new-tab = Ouvrir dans un nouvel onglet
menu-open = Ouvrir
menu-rename-bookmark = Renommer…
menu-remove-bookmark = Retirer
menu-unmount = Démonter
menu-open-in-diskjockey = Ouvrir dans Rivet Disk Jockey

## Sorting, in the View menu and the column headers’ menu.

sort-by-name = Par nom
sort-by-size = Par taille
sort-by-type = Par type
sort-by-modified = Par date de modification
sort-reversed = Ordre inversé
sort-folders-first = Dossiers en premier

## What an action undoes, after "Undo" or "Redo" in the Edit menu and the status bar.
## $count is the number of items; $name is a file’s name.

undo-copy = { $count ->
    [one] copie
   *[other] copie ({ $count } éléments)
}
undo-move = { $count ->
    [one] déplacement
   *[other] déplacement ({ $count } éléments)
}
undo-trash = { $count ->
    [one] mise à la Corbeille
   *[other] mise à la Corbeille ({ $count } éléments)
}
undo-restore = { $count ->
    [one] restauration
   *[other] restauration ({ $count } éléments)
}
undo-rename = { $count ->
    [one] renommage
   *[other] renommage ({ $count } éléments)
}
undo-rename-to = renommage en « { $name } »
undo-create = création de « { $name } »

## What an action did, shown in the status bar with an Undo button.
## $count is the number of items; $name is the file’s name when there is one.

done-copied = { $count ->
    [one] « { $name } » copié.
   *[other] { $count } éléments copiés.
}
done-moved = { $count ->
    [one] « { $name } » déplacé.
   *[other] { $count } éléments déplacés.
}
done-trashed = { $count ->
    [one] « { $name } » mis à la Corbeille.
   *[other] { $count } éléments mis à la Corbeille.
}
done-restored = { $count ->
    [one] « { $name } » restauré.
   *[other] { $count } éléments restaurés.
}
done-renamed-many = { $count ->
    [one] { $count } élément renommé.
   *[other] { $count } éléments renommés.
}
done-renamed = Renommé en « { $name } ».

## Window buttons, for screen readers.

window-minimize = Réduire
window-restore = Restaurer
window-maximize = Agrandir
window-close = Fermer

## Tooltips on the toolbar and status bar buttons.

tip-back = Revenir en arrière
tip-forward = Avancer
tip-up = Ouvrir le dossier parent
tip-type-location = Saisir un emplacement
tip-search = Rechercher
tip-icon-view = Vue en icônes
tip-list-view = Vue en liste
tip-compact-view = Vue compacte
tip-column-view = Vue en colonnes
tip-show-hidden = Afficher les fichiers cachés
tip-sidebar = Afficher ou masquer la barre latérale
tip-peek = Afficher ou masquer le volet Peek
tip-filters = Filtres
tip-menu = Menu
tip-menu-key = Menu ({ $key } réaffiche la barre de menus)
tip-new-tab = Nouvel onglet
tip-show-places = Afficher les emplacements
tip-show-tree = Afficher l’arborescence des dossiers
tip-hide-sidebar = Masquer la barre latérale (F9)
tip-show-sidebar = Afficher la barre latérale (F9)
tip-hide-peek = Masquer le volet Peek (F11)
tip-show-peek = Afficher le volet Peek (F11)
tip-zoom-out = Zoom arrière
tip-zoom-in = Zoom avant
tip-eject = Éjecter

## For screen readers.

a11y-toolbar = Barre d’outils
a11y-zoom = Zoom
a11y-disk-full = Plein à { $percent } %

## The location bar and search.

location-hint = Saisissez un chemin, par ex. /home ou ~/Documents
error-location-title = Emplacement introuvable
error-location = « { $location } » n’existe pas.
search-hint = Filtrer ce dossier
search-tip = Enter cherche aussi dans les sous-dossiers
search-subfolders = Chercher dans les sous-dossiers
crumb-search = Recherche de « { $query } » dans { $folder }

## The status bar at the bottom of the window.

status-searching = { $count ->
    [one] Recherche… { $count } trouvé
   *[other] Recherche… { $count } trouvés
}
status-items = { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}
status-folder-selected = { $count ->
    [one] « { $name } » sélectionné (contient { $count } élément)
   *[other] « { $name } » sélectionné (contient { $count } éléments)
}
status-file-selected = « { $name } » sélectionné ({ $size })
status-folders-selected = { $count ->
    [one] { $count } dossier sélectionné
   *[other] { $count } dossiers sélectionnés
}
status-items-selected = { $count ->
    [one] { $count } élément sélectionné ({ $size })
   *[other] { $count } éléments sélectionnés ({ $size })
}
status-folders-and-items-selected = { $folders ->
    [one] { $folders } dossier sélectionné
   *[other] { $folders } dossiers sélectionnés
}, { $count ->
    [one] { $count } autre élément sélectionné ({ $size })
   *[other] { $count } autres éléments sélectionnés ({ $size })
}
status-op = { $verb } : « { $name } »…
status-op-count = { $verb } : « { $name } »… ({ $at } sur { $total })

## The sidebar.

sidebar-my-computer = Mon ordinateur
sidebar-bookmarks = Signets
sidebar-devices = Périphériques
sidebar-network = Réseau
sidebar-places = Emplacements
sidebar-folders = Dossiers

## Places: names of folders and locations. The user folders (Desktop, Documents…) show their real names when they have one.

place-home = Dossier personnel
place-file-system = Système de fichiers
place-recent = Récents
place-trash = Corbeille
place-network = Réseau
place-network-tip = Partages réseau montés
place-desktop = Bureau
place-documents = Documents
place-music = Musique
place-pictures = Images
place-videos = Vidéos
place-downloads = Téléchargements
place-host-files = Fichiers du système hôte
place-host-files-tip = Les dossiers système de l’ordinateur, pas les copies du Flatpak

## Buttons used in several windows.

button-create = Créer
button-rename = Renommer
button-open = Ouvrir
button-remove = Retirer
button-delete-permanently = Supprimer définitivement
button-move-to-trash = Mettre à la Corbeille

## The Compress window: makes an archive (zip, tar…) of the selected items.

compress-title = Compresser
compress-what = { $count ->
    [one] Créer une archive de « { $name } »
   *[other] Créer une archive de { $count } éléments
}
compress-name = Nom de l’archive
compress-format = Format
compress-not-installed = Non installé sur ce système

## Rename and New Folder / New Document windows.

rename-title = Renommer
new-folder-title = Nouveau dossier
new-document-title = Nouveau document
new-in-folder = dans « { $folder } »
new-folder-hint = Nom du dossier
new-file-hint = Nom du fichier
new-problem-slash = Les noms ne peuvent pas contenir « / ».
new-problem-dots = Ce nom est réservé au système.
new-problem-exists = « { $name } » existe déjà ici.
new-hidden-note = Commence par un point, il sera donc caché.
error-invalid-name-title = Nom non valide
error-name-slash = Les noms ne peuvent pas contenir « / ».
error-name-empty-or-slash = Les noms ne peuvent pas être vides ni contenir « / ».
error-name-used-title = Nom déjà utilisé
error-name-used-folder = « { $name } » existe déjà dans ce dossier.
error-rename-title = Renommage impossible
error-could-not-rename-title = Impossible de renommer
error-rename = Le renommage en « { $name } » a échoué : { $error }.
error-create-title = Création impossible
error-create = « { $name } » n’a pas été créé : { $error }.
error-permissions-title = Impossible de modifier les permissions
error-file-picker-title = Impossible de changer le sélecteur de fichiers
error-command-title = Impossible de créer la commande rivet-files

## Confirmations.

empty-trash-title = Vider la Corbeille ?
empty-trash-line = { $count ->
    [one] { $count } élément sera supprimé définitivement. Cette action est irréversible.
   *[other] { $count } éléments seront supprimés définitivement. Cette action est irréversible.
}
close-title = Arrêter et fermer ?
close-yes = Arrêter et fermer
close-no = Continuer
close-line = L’opération « { $action } » n’est pas terminée, et fermer l’interrompt en cours de route.
bookmark-rename-title = Renommer le signet
bookmark-rename-hint = Nom

## The Delete window.

delete-title = { $count ->
    [one] Supprimer « { $name } » ?
   *[other] Supprimer { $count } éléments ?
}
delete-summary = { $kind ->
    [folders] { $folders ->
        [one] { $folders } dossier
       *[other] { $folders } dossiers
    }
    [files] { $files ->
        [one] { $files } fichier
       *[other] { $files } fichiers
    }
   *[both] { $folders ->
        [one] { $folders } dossier
       *[other] { $folders } dossiers
    }, { $files ->
        [one] { $files } fichier
       *[other] { $files } fichiers
    }
} · { $size }
delete-size-at-least = au moins { $size }
delete-more = …et { $count } de plus
delete-trash-line = La mise à la Corbeille permet de les récupérer. La suppression définitive est irréversible.
delete-permanent-line = Ces éléments seront supprimés définitivement. Cette action est irréversible.

## The Open With window.

open-with-title = { $count ->
    [one] Ouvrir « { $name } »
   *[other] Ouvrir { $count } fichiers
}
open-with-search = Rechercher des applications
open-with-none = Aucune application correspondante
open-with-recommended = Recommandées
open-with-other = Autres applications
open-with-default = Par défaut
open-with-remember = Toujours utiliser pour ce type de fichier
open-with-show-recommended = Afficher seulement les recommandées
open-with-show-all = Afficher toutes les applications
flash-default-app = { $app } est désormais l’application par défaut pour le type « { $kind } »

## The Properties window.

props-title = Propriétés
props-summary-folder = { $count ->
    [one] { $kind } · { $count } élément · { $size }
   *[other] { $kind } · { $count } éléments · { $size }
}
props-summary-file = { $kind } · { $size }
props-basic = De base
props-permissions = Permissions
props-general = Général
props-type = Type
props-contents-label = Contenu
props-contents = { $count ->
    [one] { $count } élément, { $size }
   *[other] { $count } éléments, { $size }
}
props-contents-more = { $count ->
    [one] { $count } élément, { $size } ou plus
   *[other] { $count } éléments, { $size } ou plus
}
props-counting = Comptage…
props-size = Taille
props-bytes = { $count ->
    [one] { $count } octet
   *[other] { $count } octets
}
props-link-to = Lien vers
props-location = Emplacement
props-dates = Dates
props-modified = Modifié
props-created = Créé
props-last-opened = Dernière ouverture
props-ownership = Propriété
props-owner = Propriétaire
props-group = Groupe
props-others = Autres
props-access = Accès
props-read = Lecture
props-write = Écriture
props-open = Ouverture
props-run = Exécution

## Preferences: Appearance.

prefs-style = Style
prefs-desktop-colors = Couleurs du bureau
prefs-follow-desktop-colors = Suivre les couleurs du bureau
prefs-no-color-file = Aucun fichier de couleurs du bureau trouvé
prefs-add-matugen = Ajouter le modèle à matugen
prefs-add-matugen-tip = Les apps Rivetsoft changent alors de couleur avec le fond d’écran.
prefs-matugen-failed = Impossible de mettre à jour la configuration de matugen : { $error }
prefs-copy-template = Copier le modèle
prefs-copy-template-tip = Copier le texte du modèle matugen
prefs-template-copied = Modèle copié.
prefs-colors = Couleurs
prefs-light-or-dark = Clair ou sombre
prefs-follow-system = Suivre le système
prefs-light = Clair
prefs-dark = Sombre
prefs-mode = Mode
prefs-mode-standard = Standard
prefs-mode-terminal = Terminal
prefs-nerd-font-hint = Installez une Nerd Font, ou choisissez-en une comme police à chasse fixe, pour des icônes de style terminal.
prefs-accent = Accent
prefs-icons = Icônes
prefs-icon-theme = Thème d’icônes
prefs-system-named = Système ({ $name })
prefs-rivet-icons = Celles de Rivet
prefs-rivet-icons-tip = Les icônes de Rivet, aux couleurs de votre bureau
prefs-icon-color = Couleur des icônes
prefs-typography = Typographie
prefs-font = Police
prefs-mono-font = Police à chasse fixe
prefs-text-size = Taille du texte
prefs-use-system-size = Utiliser la taille du système
prefs-window = Fenêtre
prefs-title-bar = Barre de titre
prefs-title-bar-system = Système
prefs-title-bar-app = App
prefs-toolbar = Barre d’outils
prefs-status-bar = Barre d’état
prefs-sidebar = Barre latérale
prefs-peek-panel = Volet Peek
prefs-top = En haut
prefs-bottom = En bas
prefs-left = À gauche
prefs-right = À droite
prefs-off = Désactivé

## Preferences: Views and Behavior.

prefs-folders = Dossiers
prefs-default-view = Vue par défaut
prefs-show-hidden = Afficher les fichiers cachés
prefs-folders-first = Trier les dossiers avant les fichiers
prefs-show-thumbnails = Afficher les miniatures des images
prefs-sidebar-icons = Icônes de la barre latérale
prefs-small = Petites
prefs-medium = Moyennes
prefs-large = Grandes
prefs-opening-deleting = Ouverture et suppression
prefs-single-click = Ouvrir les éléments d’un seul clic
prefs-confirm-trash = Demander avant de mettre des fichiers à la Corbeille
prefs-keyboard-card = Clavier
prefs-vim-keys = Touches Vim
prefs-show-keys = Afficher les touches
prefs-menu-bar = Barre de menus
prefs-show-menu-bar = Afficher la barre de menus

## Preferences: Modules, extra tools that can be turned on or off.

module-bulk-rename = Renommage par lot
module-bulk-rename-about = Renommer de nombreux éléments à la fois. Appuyez sur F2 avec plusieurs éléments sélectionnés.
module-media = Conversion et redimensionnement
module-media-about = Convertir images, vidéos et audio, et redimensionner les images. Utilise ffmpeg.
module-media-missing = Nécessite ffmpeg, qui n’est pas installé. Ajoutez-le depuis les paquets de votre distribution.
module-actions = Actions personnalisées
module-actions-about = Vos propres commandes dans le menu contextuel. Chacune est un fichier à part.
module-actions-count = { $count ->
    [one] { $count } action : vos propres commandes dans le menu contextuel.
   *[other] { $count } actions : vos propres commandes dans le menu contextuel.
}
module-actions-folder = Ouvrir le dossier des actions
module-actions-example = Ajouter un exemple
module-actions-example-tip = Une petite action à copier et modifier : Make Executable

## Preferences: System. Each row is a narrow name, a status and buttons.

system-desktop = Bureau
system-launcher = Lanceur d’apps
system-added = Ajouté
system-not-added = Non ajouté
system-launcher-removed = Retiré du lanceur d’apps.
system-update = Mettre à jour
system-update-tip = Faire pointer le lanceur vers cette copie de Rivet
system-launcher-updated = Entrée du lanceur mise à jour.
system-add = Ajouter
system-launcher-added = Rivet est maintenant dans votre lanceur d’apps.
system-default-manager = Gestionnaire de fichiers par défaut
system-another-app = Une autre app
system-another-app-named = Une autre app ({ $name })
system-make-default = Définir par défaut
system-default-done = Rivet est maintenant votre gestionnaire de fichiers par défaut.
system-terminal-command = Commande du terminal
system-this-account = Ce compte
system-everyone = Tout le monde
system-link = Lier
system-linked = Lié
system-by-package = Installé par un paquet
system-other-copy = Pointe vers une autre copie
system-not-linked = Non lié
system-unlinked = { $path } supprimé
system-needs-password = Demande votre mot de passe administrateur
system-no-password = Aucun mot de passe requis
system-file-picker = Sélecteur de fichiers
system-open-save = Fenêtres Ouvrir et Enregistrer
system-stop-rivet = Ne plus utiliser Rivet
system-stop-rivet-tip = Remet le sélecteur de fichiers utilisé avant
system-use-rivet = Utiliser Rivet
system-use-rivet-tip = Les autres apps ouvrent et enregistrent les fichiers dans Rivet Files
system-crash-reports = Rapports de plantage
system-crash-saved-here = Enregistrés sur cet ordinateur
system-crash-none = Aucun
system-crash-saved = { $count ->
    [one] { $count } enregistré
   *[other] { $count } enregistrés
}
system-show-latest = Afficher le dernier
system-open-folder = Ouvrir le dossier

## Preferences: About.

about-line = Organisez et ouvrez vos fichiers.
about-icon-theme = Thème d’icônes utilisé : { $name }

## Quick Actions (Ctrl+Shift+P): a searchable list of commands and options, under small group headings.

qa-hint = Saisissez une commande ou une option…
qa-none = Aucune commande correspondante
qa-footer = Up/Down choisir   ·   Enter exécuter   ·   Esc fermer
qa-group-view = Affichage
qa-group-sort = Tri
qa-group-layout = Disposition
qa-group-theme = Thème
qa-group-rivet = Rivet
qa-group-go = Aller
qa-group-file = Fichier
qa-group-edit = Édition
qa-group-help = Aide
qa-icon-view = Vue en icônes
qa-list-view = Vue en liste
qa-compact-view = Vue compacte
qa-column-view = Vue en colonnes
qa-show-hidden-files = Afficher les fichiers cachés
qa-picture-thumbnails = Miniatures des images
qa-sidebar = Barre latérale
qa-folder-tree-in-the-sidebar = Arborescence dans la barre latérale
qa-peek = Peek
qa-status-bar = Barre d’état
qa-menu-bar = Barre de menus
qa-split-view = Vue scindée
qa-other-pane = Autre volet
qa-zen-mode = Mode Zen
qa-terminal-mode = Mode terminal
qa-filters = Filtres
qa-reload = Actualiser
qa-zoom-in = Zoom avant
qa-zoom-out = Zoom arrière
qa-usual-size = Taille normale
qa-reversed-order = Ordre inversé
qa-folders-first = Dossiers en premier
qa-sidebar-on-the-right = Barre latérale à droite
qa-peek-on-the-left = Peek à gauche
qa-toolbar-at-the-bottom = Barre d’outils en bas
qa-status-bar-at-the-top = Barre d’état en haut
qa-app-title-bar = Barre de titre de l’app
qa-follow-system = Suivre le système
qa-light = Clair
qa-dark = Sombre
qa-preferences = Préférences
qa-quick-open = Ouverture rapide
qa-back = Précédent
qa-forward = Suivant
qa-open-parent = Ouvrir le dossier parent
qa-home = Dossier personnel
qa-file-system = Système de fichiers
qa-recent = Récents
qa-trash = Corbeille
qa-network = Réseau
qa-connect-to-server = Se connecter à un serveur
qa-type-a-location = Saisir un emplacement
qa-search-for-files = Rechercher des fichiers
qa-create-new-folder = Créer un dossier
qa-create-new-document = Créer un document
qa-new-window = Nouvelle fenêtre
qa-new-tab = Nouvel onglet
qa-close-tab = Fermer l’onglet
qa-open-in-terminal = Ouvrir dans le terminal
qa-properties = Propriétés
qa-add-to-bookmarks = Ajouter aux signets
qa-undo = Annuler
qa-redo = Rétablir
qa-select-all = Tout sélectionner
qa-copy-location = Copier l’emplacement
qa-move-to-trash = Mettre à la Corbeille
qa-empty-trash = Vider la Corbeille
qa-keyboard-shortcuts = Raccourcis clavier
qa-about-rivet-files = À propos de Rivet Files
qa-close-window = Fermer la fenêtre
qa-sort-by-name = Trier par nom
qa-sort-by-size = Trier par taille
qa-sort-by-type = Trier par type
qa-sort-by-modification-date = Trier par date de modification
qa-bulk-rename = Renommer par lot
qa-rename = Renommer

## The file list.

a11y-folder = Dossier
a11y-files = Fichiers
trash-restore-selected = Restaurer la sélection
empty-cant-open = Impossible d’ouvrir ce dossier
empty-trash = La Corbeille est vide
empty-network = Aucun emplacement réseau monté
empty-searching = Recherche…
empty-search = Aucun fichier correspondant
empty-filter = Aucun élément ne correspond au filtre
empty-folder = Le dossier est vide
column-name = Nom
column-size = Taille
column-type = Type
column-original-location = Emplacement d’origine
column-deleted = Supprimé le
column-location = Emplacement
column-modified = Modifié le

## The right-click menu on files and folders.

menu-open-in-edit = Ouvrir dans Rivet Edit
menu-open-with-app = Ouvrir avec { $app }
menu-open-in-longshot = Ouvrir dans Rivet Long Shot
menu-run = Exécuter
menu-open-with = Ouvrir avec
menu-other-app = Autre application…
menu-extract-here = Extraire ici
menu-open-in-vice = Ouvrir dans Rivet Vice
menu-convert = Convertir en…
menu-resize = Redimensionner…
menu-compress = Compresser…
menu-copy-to-pane = Copier dans l’autre volet
menu-move-to-pane = Déplacer dans l’autre volet
menu-paste-into = Coller dans le dossier
menu-open-containing = Ouvrir le dossier contenant
menu-empty-document = Document vide
error-run-action-title = Impossible d’exécuter « { $name } »

## Peek: the panel beside the files with a preview and details of the selected item.
## Row labels in its cards are narrow; keep them short.

peek-title = Peek
peek-nothing = Sélectionnez un élément pour voir ses détails
peek-play-video = Lire la vidéo
peek-folder = Dossier
peek-summary-items = { $count ->
    [one] { $kind } · { $count } élément
   *[other] { $kind } · { $count } éléments
}
peek-summary-size = { $kind } · { $size }
peek-contents = { $folders ->
    [one] { $folders } dossier
   *[other] { $folders } dossiers
}, { $files ->
    [one] { $files } fichier
   *[other] { $files } fichiers
}
{ $inside }
peek-inside = { $count ->
    [one] { $count } élément à l’intérieur, { $size }
   *[other] { $count } éléments à l’intérieur, { $size }
}
peek-inside-more = { $count ->
    [one] { $count } élément à l’intérieur, { $size } ou plus
   *[other] { $count } éléments à l’intérieur, { $size } ou plus
}
peek-counting-items = { $count ->
    [one] { $count } élément, comptage…
   *[other] { $count } éléments, comptage…
}
peek-opens-with = S’ouvre avec
peek-deleted-from = Supprimé de
peek-picture = Image
peek-video = Vidéo
peek-audio = Audio
peek-text = Texte
peek-document = Document
peek-details = Détails
peek-read-write = Lecture et écriture
peek-read-only = Lecture seule
peek-write-only = Écriture seule
peek-no-access = Aucun accès
peek-owner-can = Propriétaire
peek-others-can = Autres
peek-mode = Mode
peek-mode-runs = { $mode }, exécutable
peek-disk = Disque
peek-space-used = Espace utilisé
peek-free-of = { $free } libres sur { $total }
peek-resize = Redimensionner l’aperçu
sidebar-width = Largeur du panneau latéral
peek-width = Largeur de Peek
peek-resize-tip = Faites glisser pour redimensionner l’aperçu · double-cliquez pour réinitialiser
peek-open-folder = Ouvrir le dossier
peek-open-with = Ouvrir avec { $app }
peek-other-app = Ouvrir avec une autre application
peek-other-app-tip = Ouvrir avec une autre application…
peek-pause = Pause
peek-play = Lire
peek-play-muted = Lire (sans son)
peek-position = Position
peek-today = Aujourd’hui, { $time }
peek-yesterday = Hier, { $time }
peek-date-time = { $weekday } { $date }, { $time }
peek-many-title = { $count ->
    [one] { $count } élément sélectionné
   *[other] { $count } éléments sélectionnés
}
peek-many-summary = { $kind ->
    [folders] { $folders ->
        [one] { $folders } dossier
       *[other] { $folders } dossiers
    }
    [files] { $files ->
        [one] { $files } fichier
       *[other] { $files } fichiers
    }
    [both] { $folders ->
        [one] { $folders } dossier
       *[other] { $folders } dossiers
    }, { $files ->
        [one] { $files } fichier
       *[other] { $files } fichiers
    }
   *[none] {""}
}
peek-size-files-only = { $size }
    fichiers seulement
peek-kinds = Types
peek-newest = Plus récent
peek-oldest = Plus ancien
peek-selection = Sélection
tip-trash-origin = De : { $folder }
    Supprimé le : { $date }
drag-copy = { $count ->
    [one] + Copier { $name }
   *[other] + Copier { $count } éléments
}
drag-move = { $count ->
    [one] Déplacer { $name }
   *[other] Déplacer { $count } éléments
}

## Zen Mode: the window shows only the files; the toolbar and sidebar slide in from an edge.

zen-hint = Mode Zen · allez au bord { $toolbar ->
    [left] gauche
    [right] droit
    [top] supérieur
   *[bottom] inférieur
} pour la barre d’outils
zen-hint-both = Mode Zen · allez au bord { $toolbar ->
    [left] gauche
    [right] droit
    [top] supérieur
   *[bottom] inférieur
} pour la barre d’outils, au bord { $sidebar ->
    [left] gauche
    [right] droit
    [top] supérieur
   *[bottom] inférieur
} pour la barre latérale
zen-hint-open = { $key } pour ouvrir n’importe quel dossier
zen-hint-leave = { $key } pour quitter

## Quick Open (Ctrl+P): jump to a folder by typing part of its name.

spot-hint = Aller à un dossier…  (ou saisir un chemin : / ou ~)
spot-none = Aucun dossier correspondant
spot-footer = Up/Down choisir   ·   Enter ouvrir   ·   Tab compléter   ·   Esc fermer
spot-trash = Éléments supprimés
spot-recent = Fichiers utilisés récemment

## The Network page and Connect to Server. $server is a server’s name.

net-not-ready = Connecté, mais le dossier n’est pas encore disponible.
net-shares-on = Partages sur { $server }
net-all-servers = Tous les serveurs
net-refresh = Actualiser
net-shares = Partages
net-no-shares = Ce serveur n’a aucun dossier partagé visible pour vous.
net-shared-folder = Dossier partagé
net-on-this-network = Sur ce réseau
net-looking = Recherche de serveurs…
net-none-found = Aucun serveur trouvé. Utilisez « Se connecter à un serveur… » pour saisir une adresse.
net-kind-smb = Partage de fichiers (SMB)
net-kind-sftp = Connexion à distance (SFTP)
net-connected = Connecté
net-disconnect = Déconnecter
net-nothing-connected = Rien n’est encore connecté.
net-disconnected = Déconnecté
net-disconnect-failed = Impossible de déconnecter
net-log-in-to = Se connecter à { $server }
net-connect-title = Se connecter à un serveur
net-needs-login = Ce serveur demande un nom d’utilisateur et un mot de passe.
net-address-example = Par exemple smb://nas.local/share, sftp://server, ftp://host ou dav://host/path
net-address = Adresse du serveur
net-guest = Se connecter en invité (sans mot de passe)
net-user = Nom d’utilisateur
net-domain = Domaine (facultatif)
net-password = Mot de passe
net-connect = Se connecter
net-bad-address = Commencez l’adresse par smb://, sftp://, ftp:// ou dav://
net-looking-at = Consultation de { $server }…
net-connecting = Connexion à { $server }…
tip-close-esc = Fermer (Esc)

## Filters: show only some files in a folder, by type, name and date.

filters-show = Afficher les filtres
filters-strip = { $scope } — { $rule }
filters-strip-instead = { $scope } — { $rule } (au lieu de { $others })
filters-turn-off = Désactiver
filters-turn-off-tip = Désactiver ce filtre (ses réglages sont conservés)
filters-edit = Modifier
filters-hidden = { $count ->
    [one] { $count } masqué
   *[other] { $count } masqués
}
filters-no-folder = Ouvrez un dossier pour le filtrer.
filters-global = Global
filters-this-folder = Ce dossier
filters-this-folder-below = Ce dossier et sous-dossiers
filters-folder-below = « { $name } » et sous-dossiers
filters-global-tip = Global : pour chaque dossier qui n’a pas de filtre à lui
filters-this-folder-tip = Ce dossier : uniquement « { $name } »
filters-below-tip = Ce dossier et sous-dossiers : « { $name } » et tous les dossiers qu’il contient
filters-in-use-here = Utilisé ici
filters-in-use = Utilisé : { $name }
filters-parent-tip = Un filtre défini sur un dossier parent, cliquez pour le modifier
filters-use = Utiliser ces filtres
filters-on = Activé
filters-type = Type
filters-name = Nom
filters-modified = Modifié
filters-types-note = Seuls les types choisis s’affichent
filters-contains = Contient
filters-excludes = Exclut
filters-includes = Inclut
filters-excludes-hint = Masquer les noms avec…
filters-contains-hint = Afficher les noms avec…
filters-reset = Réinitialiser
filters-reset-tip = Supprimer ce filtre
filters-note = Un seul filtre s’applique à la fois. Le filtre propre au dossier passe en premier, puis celui d’un dossier parent, puis Global.
filter-type-folders = Dossiers
filter-type-pictures = Images
filter-type-videos = Vidéos
filter-type-audio = Audio
filter-type-documents = Documents
filter-type-archives = Archives
filter-type-text = Code et texte
filter-type-other = Autres
filter-date-any = N’importe quand
filter-date-today = Aujourd’hui
filter-date-week = Semaine écoulée
filter-date-month = Mois écoulé
filter-date-year = Année écoulée
filter-date-older = Plus d’un an
filter-name-contains = le nom contient « { $text } »
filter-name-excludes = nom sans « { $text } »
filter-name-includes = noms comme { $text }
filter-date-summary = { $range ->
    [today] aujourd’hui
    [week] semaine écoulée
    [month] mois écoulé
    [year] année écoulée
    [older] plus d’un an
   *[any] n’importe quand
}
filter-everything = tout

## Bulk Rename: renames several items at once, with a preview.

bulk-title = { $count ->
    [one] Renommer { $count } élément
   *[other] Renommer { $count } éléments
}
bulk-preview = Aperçu
bulk-mode-insert = Insérer / Écraser
bulk-mode-date = Date / Heure
bulk-mode-number = Numérotation
bulk-mode-remove = Supprimer des caractères
bulk-mode-replace = Rechercher et remplacer
bulk-mode-case = Majuscules / Minuscules
bulk-text = Texte
bulk-position = Position
bulk-mode = Mode
bulk-format = Format
bulk-date-of = Date de
bulk-start-at = Commencer à
bulk-text-between = Texte entre
bulk-number-goes = Placer le numéro
bulk-remove = Supprimer
bulk-starting-at = À partir de
bulk-find = Chercher
bulk-replace-with = Remplacer par
bulk-change-to = Changer en
bulk-apply-to = Appliquer à
bulk-hint-text-to-insert = Texte à insérer
bulk-hint-between = par ex. « - » ou « _ »
bulk-hint-text-to-look-for = Texte à chercher
bulk-hint-leave-empty-to-remove-it = Laisser vide pour le supprimer
bulk-start = Début
bulk-end = Fin
bulk-insert = Insérer
bulk-overwrite = Écraser
bulk-last-modified = Dernière modification
bulk-now = Maintenant
bulk-before-the-name = Avant le nom
bulk-after-the-name = Après le nom
bulk-lowercase = minuscules
bulk-uppercase = MAJUSCULES
bulk-title-case = Initiales En Majuscules
bulk-sentence-case = Comme une phrase
bulk-name = Nom
bulk-extension = Extension
bulk-name-and-extension = Nom et extension
bulk-characters-suffix = {" "}caractères
bulk-from = de
bulk-step = pas
bulk-digits = chiffres
bulk-match-case = Respecter la casse
bulk-problems = { $count ->
    [one] { $count } ne peut pas être renommé. { $problem }
   *[other] { $count } ne peuvent pas être renommés. { $problem }
}
bulk-changes = { $count ->
    [one] { $count } sur { $total } sera renommé
   *[other] { $count } sur { $total } seront renommés
}
bulk-done = { $count ->
    [one] { $count } élément renommé
   *[other] { $count } éléments renommés
}
bulk-failed-title = Certains éléments n’ont pas pu être renommés
bulk-problem-empty = Nom vide
bulk-problem-slash = Les noms ne peuvent pas contenir « / »
bulk-problem-invalid = Nom non valide
bulk-problem-same = Même nom qu’un autre élément
bulk-problem-exists = Un fichier de ce nom existe déjà
bulk-kept-as = { $path } : { $error } (conservé sous le nom { $temp })

## Convert and Resize (with ffmpeg).

convert-title = { $count ->
    [one] Convertir « { $name } »
   *[other] Convertir { $count } fichiers
}
convert-to = Convertir en
convert-quality = Qualité
media-originals = Originaux
media-keep = Les garder
convert-replace = Les remplacer
convert-replace-note = Les originaux vont à la Corbeille une fois chacun converti.
convert-note = Enregistrés à côté des originaux en .{ $ext }
convert-button = Convertir
resize-one = Redimensionner « { $name } »
resize-many = { $count ->
    [one] Redimensionner { $count } image
   *[other] Redimensionner { $count } images
}
resize-by = Redimensionner par
resize-percentage = Pourcentage
resize-fit = Ajuster dans
resize-scale = Échelle
resize-box = Cadre
resize-overwrite = Les écraser
resize-note-replace = Les images sont écrasées sur place
resize-note-copies = Les nouvelles copies portent leur taille dans leur nom
resize-button = Redimensionner

## The file picker: the Open and Save window Rivet Files shows for other apps.

picker-name = Nom
picker-all-files = Tous les fichiers
picker-open-folder = Ouvrir le dossier
picker-use-name = Utiliser ce nom
picker-choose-files = Choisissez un ou plusieurs fichiers
picker-choose-file = Choisissez un fichier
picker-files-selected = { $count ->
    [one] { $count } fichier sélectionné
   *[other] { $count } fichiers sélectionnés
}
picker-save-into = { $count ->
    [one] Enregistrer { $count } fichier dans « { $folder } »
   *[other] Enregistrer { $count } fichiers dans « { $folder } »
}
picker-folder = Dossier : { $folder }
picker-replace-one = Remplacer « { $name } » ?
picker-replace-one-body = Un fichier de ce nom existe déjà ici. Le remplacer écrase son contenu.
picker-replace-many = Remplacer { $count } fichiers ?
picker-replace-many-body = { $names } et d’autres existent déjà ici. Les remplacer écrase leur contenu.
picker-replace = Remplacer
picker-select = Sélectionner
picker-save = Enregistrer
picker-title-folder = Sélectionner un dossier
picker-title-open-files = Ouvrir des fichiers
picker-title-open-file = Ouvrir un fichier
picker-title-save-file = Enregistrer le fichier
picker-title-save-files = Enregistrer les fichiers
column-no-permission = Accès refusé
column-unreadable = Illisible

## Toolbar buttons, as the toolbar editor in Preferences names them.

tool-item-back = Précédent
tool-item-forward = Suivant
tool-item-up = Dossier parent
tool-item-reload = Actualiser
tool-item-home = Dossier personnel
tool-item-computer = Système de fichiers
tool-item-editlocation = Saisir un emplacement
tool-item-pathbar = Barre d’emplacement
tool-item-search = Rechercher
tool-item-viewicons = Vue en icônes
tool-item-viewlist = Vue en liste
tool-item-viewcompact = Vue compacte
tool-item-viewcolumns = Vue en colonnes
tool-item-newfolder = Nouveau dossier
tool-item-newtab = Nouvel onglet
tool-item-terminal = Ouvrir dans le terminal
tool-item-showhidden = Afficher les fichiers cachés
tool-item-trash = Corbeille
tool-item-properties = Propriétés
tool-item-bookmark = Ajouter ce dossier aux signets
tool-item-sidebar = Afficher/masquer la barre latérale
tool-item-peek = Afficher/masquer le volet Peek
tool-item-filters = Filtres
tool-item-separator = Espace
tool-item-flexspace = Espace flexible
tool-item-menu = Menu (quand la barre de menus est masquée)
icon-color-primary = Primaire
icon-color-secondary = Secondaire
icon-color-tertiary = Tertiaire

## What a running action is doing, in the status bar: "Copying “photo.jpg”…".

op-copy = Copie
op-move = Déplacement
op-trash = Mise à la Corbeille
op-delete = Suppression
op-restore = Restauration
op-emptytrash = Vidage de la Corbeille
op-compress = Compression
op-extract = Extraction
op-convert = Conversion
op-resize = Redimensionnement
op-error-copy-into-itself = Impossible de copier un dossier dans lui-même
op-error-move-into-itself = Impossible de déplacer un dossier dans lui-même
op-error-cancelled = Annulé
op-error-no-restore-info = Aucune information de restauration
copy-suffix = {" "}(copie)
copy-suffix-n = {" "}(copie { $n })

## Errors from connecting to network places.

net-error-no-gio = gio n’est pas disponible : { $error }
net-error-network-timeout = Le réseau n’a pas répondu à temps.
net-share-on = { $share } sur { $server }
net-error-login-loop = Le serveur redemande sans cesse une connexion. Vérifiez le nom d’utilisateur et le mot de passe.
net-error-connect = Impossible de se connecter.
net-error-server-timeout = Le serveur n’a pas répondu à temps.
net-error-disconnect = Impossible de déconnecter (est-il encore utilisé ?)

## Making Rivet Files the file picker (Preferences, System).

picker-unavailable-flatpak = Indisponible dans Flatpak
picker-unavailable-system = Le système définit l’emplacement des portails
picker-error-path = Le chemin de Rivet contient une espace ou un guillemet, que le bus de session ne peut pas lancer. Liez la commande du terminal (Préférences → Système) ou déplacez Rivet à un endroit plus simple.
picker-error-link = { $path } est un lien : définissez le sélecteur de fichiers là où ce fichier est généré
convert-mp3-sound-only = MP3 (son seul)
media-error-start = Impossible de lancer ffmpeg : { $error }
media-error-trash = Converti, mais impossible de mettre l’original à la Corbeille : { $error }
media-error-picture = Image illisible : { $error }
vice-not-installed = Rivet Vice n’est pas installé
vice-error-start = Impossible de lancer Rivet Vice : { $error }

## Tabs and folders.

tab-search = Recherche : { $query }
folder-error-permission = Vous n’avez pas la permission d’afficher ce dossier.
folder-error-gone = Ce dossier n’existe plus.
folder-error-other = Impossible d’ouvrir ce dossier : { $error }

## Adding Rivet Files to the desktop (Preferences, System).

desktop-error-no-exe = Impossible de trouver l’emplacement de ce programme.
desktop-error-default = Impossible de mettre à jour la liste des applications par défaut.
desktop-error-real-file = { $path } est un vrai fichier programme (sans doute installé par un paquet), il n’a donc pas été touché.
desktop-error-real-file-short = C’est un vrai fichier programme, il n’a donc pas été touché.
desktop-linked = La commande rivet-files ouvre maintenant cette version ({ $path }).
desktop-linked-everyone = La commande rivet-files ouvre maintenant cette version pour tout le monde ({ $path }).
desktop-error-password-command = La demande de mot de passe a été annulée ou n’est pas disponible. Vous pouvez plutôt lancer ceci dans un terminal (c’est dans votre presse-papiers) :

    { $command }
desktop-error-password = La demande de mot de passe a été annulée ou n’est pas disponible.
desktop-dev-launcher = d’entrée de lanceur
desktop-dev-picker = le sélecteur de fichiers

## AI Tools in Preferences: what AI assistants can do in Rivet Files. Each tool’s name, then a line about it.

tool-list = Lister un dossier
tool-list-about = Le contenu d’un dossier, dossiers en premier : le nom de chaque entrée, sa nature (dossier, fichier ou lien), sa taille en octets, sa dernière modification et son type de fichier.
tool-move = Déplacer ou renommer
tool-move-about = Déplacer un fichier ou un dossier dans un autre dossier, ou vers un nouveau chemin, ce qui le renomme.
tool-copy = Copier
tool-copy-about = Copier un fichier, ou un dossier avec tout son contenu, dans un autre dossier ou vers un nouveau chemin.
tool-trash = Mettre à la Corbeille
tool-trash-about = Mettre un fichier ou un dossier à la Corbeille, d’où la personne peut le restaurer depuis Rivet Files ou un autre gestionnaire de fichiers.
tool-open_with = Ouvrir avec une app
tool-open_with-about = Liste les apps qui peuvent ouvrir un fichier, celle par défaut en premier, avec leurs identifiants. Avec une app, ouvre le fichier dans celle-ci.

## The command line: rivet-files --help, and messages it prints. Keep option names (--home), the command name and MODE, FOLDER, FILE, SECS, DIR as they are.

cli-help = Rivet Files { $version } : le gestionnaire de fichiers que vos amis vont vous envier

    Usage: rivet-files [OPTIONS] [FOLDER]
           rivet-files mcp

    Sans FOLDER, Rivet ouvre le dernier endroit où vous étiez. Un chemin, ~ ou une URL file:// ouvre ce dossier.
    `rivet-files mcp` donne aux assistants IA des outils pour lister, déplacer, copier, mettre à la Corbeille et ouvrir
    des fichiers, via l’entrée et la sortie standard (MCP), sans fenêtre. Pour ouvrir un dossier nommé mcp,
    utilisez rivet-files ./mcp.
cli-options = Options :
cli-opt-help = Afficher cette aide et quitter
cli-opt-version = Afficher la version et quitter
cli-opt-home = Ouvrir le dossier personnel
cli-opt-view = Démarrer en vue icons, list, compact ou columns
cli-opt-tree = Afficher la barre latérale en arborescence
cli-opt-hide-menubar = Démarrer avec la barre de menus masquée
cli-opt-decorations = Utiliser la barre de titre du bureau
cli-opt-no-decorations = Utiliser la barre de titre de Rivet
cli-opt-csd = Identique à --no-decorations
cli-opt-screenshot = Enregistrer une image de la fenêtre et quitter
    (--screenshot=FILE.png fonctionne aussi)
cli-opt-measure = Ouvrir une fenêtre et quitter après SECS secondes (15 par défaut)
cli-opt-bench = Chronométrer la lecture des dossiers sans fenêtre, puis quitter
cli-opt-export-icons = Écrire les icônes du logo et quitter (par défaut : data/icons)
cli-opt-install-desktop-entry = Ajouter Rivet au lanceur d’apps et quitter
cli-opt-file-picker = Faire de Rivet le sélecteur de fichiers des autres apps, l’arrêter, ou afficher lequel est utilisé
cli-opt-portal = Lancer le service du sélecteur de fichiers (le bus de session le démarre)
cli-opt-pick = Afficher une fenêtre de sélection pour une requête lue sur stdin
cli-picker-on = Rivet est maintenant le sélecteur de fichiers.
cli-picker-off = Rivet n’est plus le sélecteur de fichiers.
cli-picker-status = Sélecteur de fichiers : { $app }
cli-picker-status-other = Sélecteur de fichiers : une autre app
cli-picker-status-unavailable = Sélecteur de fichiers : indisponible ({ $why })
cli-picker-unknown = Choix inconnu « { $choice } » : utilisez on, off ou status
cli-installed = { $path } installé
cli-install-failed = Impossible d’installer l’entrée de bureau : { $error }

## Keyboard actions: menu items and rows on the Keyboard page.

action-new_folder = Créer un dossier
action-new_document = Créer un document
action-preview = Aperçu
action-open_in_terminal = Ouvrir dans le terminal
action-add_bookmark = Ajouter aux signets
action-copy_location = Copier l’emplacement
action-rename = Renommer…
action-view_icons = Icônes
action-view_list = Liste
action-view_compact = Compacte
action-view_columns = Colonnes
action-hidden_files = Afficher les fichiers cachés
action-peek = Peek
action-status_bar = Barre d’état
action-split_view = Vue scindée
action-next_pane = Autre volet
action-terminal_mode = Mode terminal
action-filters = Filtres
action-home = Dossier personnel
action-location = Emplacement…
action-find = Rechercher des fichiers…

## Keyboard page: groups, and keys that can’t be changed.

group-vim-keys = Touches Vim
key-step-through-the-preview = Parcourir l’aperçu
key-copy-cut-paste = Copier / couper / coller
key-clear-the-selection = Annuler la sélection
key-move-between-items = Passer d’un élément à l’autre
key-extend-the-selection = Étendre la sélection
key-first-last-item = Premier / dernier élément
key-open = Ouvrir
key-complete-the-suggested-folder = Compléter avec le dossier suggéré
key-search-subfolders-too-from-the-search-box = Chercher aussi dans les sous-dossiers, depuis le champ de recherche
key-go-to-a-tab = Aller à un onglet
key-open-the-menus-on-the-panel = Ouvrir les menus sur le panneau
key-move-down-up = Descendre / monter
key-left-right-in-the-list-parent-open = Gauche / droite (dans la liste : parent / ouvrir)
key-parent-folder-open = Dossier parent / ouvrir
key-counts-move-5-go-to-item-10 = Répétitions : avancer de 5, aller à l’élément 10
key-visual-select-as-you-move-esc-ends = Visual : sélectionner en se déplaçant (Esc termine)
key-copy = Copier
key-cut = Couper
key-paste = Coller
key-rename = Renommer
key-move-to-trash = Mettre à la Corbeille
key-hidden-files = Fichiers cachés
key-back-forward = Précédent / suivant
key-search-this-folder = Rechercher dans ce dossier
key-quick-actions = Actions rapides
key-home = Dossier personnel
keys-arrows = Flèches
keys-alt-1-to-alt-9 = Alt+1 à Alt+9
keys-d-d-or-x = d d ou x
keys-or-z-h = . ou z h
error-some-items-title = Certains éléments n’ont pas pu être traités
