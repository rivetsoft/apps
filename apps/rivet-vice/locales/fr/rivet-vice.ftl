# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-vice --help, and what it prints. Keep the command, its options and ARCHIVE, FILE, FOLDER as they are; the descriptions are lined up after them by the program.

help-title = Rivet Vice : ouvrez des archives, extrayez-en le contenu et créez-en de nouvelles
help-usage = Utilisation :
help-desktop-entry = Ajouter Rivet Vice au lanceur d’apps (pour cet utilisateur)
help-help = Cette aide
help-version = La version
cli-added = { $path } ajouté
help-open-empty = Ouvrir sans archive : ouvrez-en une ou déposez des fichiers
help-open-archive = Ouvrir une archive et afficher son contenu
help-open-files = Ouvrir, prêt à les compresser
help-extract-here = Extraire chaque archive à côté d’elle-même, sans fenêtre
help-extract-to = Extraire chaque archive dans FOLDER, sans fenêtre
help-no-limit = Avec l’une ou l’autre, extraire une archive quelle que soit sa taille une fois extraite
help-compress =
    Créer une archive des fichiers, à côté du premier,
    sans fenêtre, et afficher où elle se trouve
help-names =
    Une archive qui ne contient qu’un élément à sa racine est extraite tel quel ; une archive qui
    en contient plusieurs reçoit un dossier à son nom. Rien d’existant n’est écrasé : un nom
    déjà pris reçoit un numéro.

## Errors on the command line, after "rivet-vice: ". Clauses in lower case. $error is the system's reason.

error-no-program = programme introuvable : { $error }
error-write = impossible d’écrire { $path } : { $error }
error-unknown-option = option inconnue { $option } (voir --help)
error-window = impossible d’ouvrir la fenêtre : { $error }
error-settings = impossible d’enregistrer les réglages : { $error }
error-nothing-named = rien n’a été indiqué (voir --help)
error-no-tool = l’outil qui crée les archives { $kind } n’est pas installé
error-no-file = { $path } : ce fichier n’existe pas
error-extract-to = --extract-to attend un dossier
error-past-limit = { $path } : une fois extraite, elle dépasse { $size } ou { $files } fichiers, elle n’a donc pas été extraite. Ajoutez --no-limit pour l’extraire quand même.
error-format = --format accepte zip, tar.gz, tar.xz, tar.zst ou 7z

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Fichier
menu-edit = Édition
menu-view = Affichage
menu-help = Aide
menu-button = Menu
menu-go = Aller
menu-sort = Trier
sort-name = Par nom
sort-size = Par taille
sort-type = Par type
sort-changed = Par date de modification
sort-reversed = Ordre inversé
menu-open = Ouvrir
menu-extract = Extraire…
menu-extract-many = { $count ->
    [one] Extraire { $count } élément…
   *[other] Extraire { $count } éléments…
}

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Ouvrir une archive…
action-compress_files = Compresser des fichiers…
action-compress_folder = Compresser un dossier…
action-add_files = Ajouter des fichiers…
action-extract_all = Tout extraire…
action-extract_selected = Extraire la sélection…
action-show_in_files = Afficher dans Files
action-clear_selection = Effacer la sélection
action-menu_bar = Afficher la barre de menus
action-up = Dossier parent
action-about = À propos de Rivet Vice
group-help = Aide

## Keyboard page: keys that can't be changed. Keep "click" in the keys as your language says it.

key-close-find = Fermer la recherche
key-add-to-the-selection = Ajouter à la sélection
key-select-a-run = Sélectionner une plage
key-open-a-folder = Ouvrir un dossier
keys-ctrl-click = Ctrl+clic
keys-shift-click = Shift+clic

## The toolbar.

toolbar-name = Barre d’outils
tip-up = Dossier parent
tip-open = Ouvrir une archive
toolbar-new = Nouveau
tip-new = Nouvelle archive
tip-add-closed = Ouvrez une archive pour y ajouter des fichiers
tip-add = Ajouter des fichiers à { $place } (ou déposez-les ici)
tip-add-cant = Vice ne peut pas encore ajouter aux archives { $kind } : seulement zip, 7z et tar
toolbar-extract = Extraire
tip-extract = Tout extraire
toolbar-some = Sélection
tip-some-none = Sélectionnez des éléments pour n’extraire qu’eux
tip-some = { $count ->
    [one] Extraire l’élément sélectionné
   *[other] Extraire les { $count } éléments sélectionnés
}
tip-find = Rechercher dans cette archive
find-hint = Rechercher dans cette archive
no-archive = Aucune archive ouverte

## The list of what is in the archive.

reading = Lecture de l’archive…
column-name = Nom
column-size = Taille
column-type = Type
column-folder = Dossier
column-changed = Date de modification
list-no-match = Rien dans cette archive ne correspond à « { $find } »
list-type-to-find = Tapez pour trouver des noms dans toute l’archive
list-empty-folder = Ce dossier est vide
list-name = Contenu de l’archive
row-folder = { $files ->
    [one] Dossier, { $files } fichier
   *[other] Dossier, { $files } fichiers
}
row-file = { $size }, { $date }
files = { $count ->
    [one] { $count } fichier
   *[other] { $count } fichiers
}

## With nothing open.

welcome-title = Ouvrez une archive ou déposez-la ici
welcome-line = Déposez d’autres fichiers ou un dossier pour créer une nouvelle archive.
welcome-open = Ouvrir une archive…

## Dropping files on the window.

drop-add = Déposez pour ajouter à { $place }
drop-add-line = Rien dans { $archive } n’est écrasé.
drop-open = Déposez pour ouvrir ou créer une archive
drop-cant-add = Vice ne peut pas ajouter à { $archive }, donc les autres fichiers deviennent une nouvelle archive.
drop-open-line = Une archive s’ouvre ; les autres fichiers en forment une nouvelle.

## The status bar along the bottom.

status-selected = { $files ->
    [one] { $files } fichier sélectionné, { $size }
   *[other] { $files } fichiers sélectionnés, { $size }
}
status-found = { $count ->
    [one] { $count } élément trouvé
   *[other] { $count } éléments trouvés
}
status-total = { $files ->
    [one] { $files } fichier, { $size } décompressé
   *[other] { $files } fichiers, { $size } décompressés
}
status-stop = Arrêter
show-in-files = Afficher dans Files

## Work under way, and what happened. $name is an archive's file name; $place a folder; $error the archive tool's own words.

work-extracting-from = Extraction depuis { $name }…
work-extracting = Extraction de { $name }…
work-adding = Ajout à { $name }…
work-making = Création de { $name }…
said-extracted-some = { $count ->
    [one] { $count } élément extrait dans { $place }.
   *[other] { $count } éléments extraits dans { $place }.
}
said-extracted = Extrait dans { $place }.
said-added = { $count ->
    [one] { $count } élément ajouté à { $place }.
   *[other] { $count } éléments ajoutés à { $place }.
}
said-made = { $place } créée.
said-stopped = Arrêté.
error-extract = Impossible d’extraire.
error-add = Impossible d’ajouter à l’archive.
error-make = Impossible de créer l’archive.
error-open = Impossible d’ouvrir { $name }.

## The file picker's titles.

picker-archive = Ouvrir une archive
picker-extract = Extraire dans
picker-folder = Dossier à compresser
picker-files = Fichiers à compresser
picker-add = Ajouter à l’archive

## New Archive: the window that names a new archive and picks its kind.

making-title = Nouvelle archive
making-button = Créer l’archive
making-line-one = Compresser { $name }
making-name = Nom de l’archive
items = { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}

## Preferences.

prefs-appearance-about = Couleurs, style et taille du texte
prefs-keyboard-about = Les touches et ce qu’elles font
prefs-general-about = Le comportement de Rivet Vice
prefs-window = Fenêtre
prefs-menubar = Afficher la barre de menus
about-line = Ouvrez des archives, extrayez-en le contenu et créez-en de nouvelles.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Servir ses outils aux assistants IA, sur l’entrée et la sortie standard
prefs-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
tool-list_archive = Lister le contenu d’une archive
tool-list_archive-about = Les fichiers et dossiers d’une archive, chacun avec sa taille décompressée, sans rien extraire.
tool-extract = Extraire une archive
tool-extract-about = Sort tout le contenu d’une archive, ou seulement une partie, dans un dossier.
tool-compress = Créer une archive
tool-compress-about = Crée une nouvelle archive à partir de fichiers et de dossiers, à côté du premier d’entre eux.
