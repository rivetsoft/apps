# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-color --help, and what it prints. Keep the commands, their options and COLOR as they are; the descriptions are lined up after them by the program.

help-title = Rivet Color : prélevez des couleurs à l’écran et rangez-les dans des palettes
help-usage = Utilisation :
help-desktop-entry = Ajouter Rivet Color au lanceur d’apps (pour cet utilisateur)
help-help = Cette aide
help-version = La version
cli-added = { $path } ajouté
help-open = Ouvrir la fenêtre sur la dernière couleur prélevée
help-open-color = Ouvrir la fenêtre sur une couleur (#d53f8c, rgb(213, 63, 140)…)
help-pick =
    Prélever une couleur à l’écran sans fenêtre : la copier,
    la garder dans l’historique et l’afficher
help-convert = Afficher une couleur dans un autre format
help-shell-plugin = Le plugin Color de Rivet Shell (le shell le lance)
help-notes =
    Les copies sont écrites comme choisi dans la fenêtre (Copier en), sauf si --format dit autrement.
    Le prélèvement utilise le sélecteur de niri sous niri, hyprpicker là où il est installé, grim et
    slurp sur les autres compositeurs qui laissent les programmes lire l’écran, et le sélecteur du
    bureau sous GNOME et KDE.

## Errors on the command line, after "rivet-color: ". Clauses in lower case. $error is the system's reason.

error-no-program = programme introuvable : { $error }
error-write = impossible d’écrire { $path } : { $error }
error-unknown-option = option inconnue { $option } (voir --help)
error-window = impossible d’ouvrir la fenêtre : { $error }
error-settings = impossible d’enregistrer les réglages : { $error }
error-format = --format accepte hex, rgb, hsl ou oklch
error-not-color = { $text } n’est pas une couleur (essayez #d53f8c, rgb(213, 63, 140) ou hsl(329, 64%, 54%))
error-unknown-option-or-color = option ou couleur inconnue { $option } (voir --help)
error-copy = impossible de la copier (installez wl-clipboard)

## Notices after picking with no window (rivet-color pick, often on a key), and in the panel. $code is the color in the format chosen, such as "#d53f8c".

notice-copied = { $code } copié
notice-picked = { $code } prélevé
notice-install-clipboard = Installez wl-clipboard pour la copier aussi.
notice-cant-pick = Impossible de prélever une couleur

## Why a color couldn't be picked. Sentences; keep the program names.

pick-cant-run = Impossible de lancer { $program } : { $error }.
pick-cant-read = Impossible de lire l’écran à cet endroit.
pick-needs-tools = Sur ce bureau, le prélèvement a besoin de hyprpicker, ou de grim et slurp. Installez-en un pour prélever à l’écran.
pick-unsupported = Ce bureau ne peut pas prélever une couleur à l’écran.

## The menus. Menu items are Title Case in English; use your language's convention.

menu-edit = Édition
menu-view = Affichage
menu-help = Aide
menu-button = Menu
menu-color = Couleur
menu-add-to-palette = Ajouter à la palette
menu-remove-from-history = Retirer de l’historique
menu-remove-from-palette = Retirer de la palette

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-pick = Prélever à l’écran
action-copy = Copier
action-new_palette = Nouvelle palette
action-rename_palette = Renommer la palette…
action-delete_palette = Supprimer la palette…
action-clear_history = Effacer l’historique…
action-about = À propos de Rivet Color
group-color = Couleur
group-help = Aide

## Keyboard page: keys that can't be changed.

key-show-a-color-code-pasted-in = Afficher un code couleur collé
key-move-a-slider = Déplacer un curseur
key-stop-picking = Arrêter le prélèvement
keys-arrow-keys = Touches fléchées

## The toolbar.

toolbar-picking = Prélèvement…
tip-pick = Cliquez n’importe où sur l’écran pour prélever sa couleur
field-code = Code couleur
copy = Copier
copy-as = Copier en

## The left side: the color being looked at.

current-color = Couleur actuelle { $code }
copy-format = Copier { $format } { $code }
heading-contrast = Contraste
contrast-on-white = Sur blanc
contrast-on-black = Sur noir
grade-aa-large = AA grand texte
grade-too-faint = Trop pâle pour du texte
contrast-row = Contraste { $name } : { $ratio }  { $grade }
heading-adjust = Ajuster
slider-hue = Teinte
slider-saturation = Saturation
slider-lightness = Luminosité
slider-degrees = { $n } degrés
slider-percent = { $n } pour cent

## The right side: what goes with the color, the palettes and the history.

heading-shades = Nuances
heading-harmonies = Harmonies
heading-palettes = Palettes
heading-history = Historique
harmony-complementary = Complémentaires
harmony-analogous = Analogues
harmony-triadic = Triadiques
harmony-split = Complémentaires adjacentes
harmony-square = Carré
history-clear = Effacer l’historique
history-empty = Les couleurs que vous prélevez ou copiez s’affichent ici.
palette-desktop = Couleurs du bureau
palette-none = Aucune palette
palette-choice = Palette
palette-empty = Cette palette est vide. Ajouter la couleur y met la couleur de gauche.
palettes-none-yet = Pas encore de palette. Nouvelle palette en crée une avec cette couleur.
palette-new = Nouvelle palette
tip-palette-new = Créer une palette avec cette couleur
palette-delete = Supprimer
palette-rename = Renommer
palette-add = Ajouter la couleur
tip-palette-add = Ajouter cette couleur à la palette
palette-default = Palette
palette-numbered = Palette { $n }

## Questions.

clear-title = { $count ->
    [one] Effacer la couleur de l’historique ?
   *[other] Effacer les { $count } couleurs de l’historique ?
}
delete-title = Supprimer la palette « { $name } » ?
delete-button = Supprimer la palette
delete-line = Son fichier est supprimé aussi.
rename-title = Renommer la palette
rename-hint = Nom de la palette

## The status bar. $code is a color, such as "#d53f8c"; $palette a palette's name; $error the system's reason.

said-picking = Cliquez sur une couleur n’importe où à l’écran. Escape arrête.
said-already = { $code } est déjà dans { $palette }
said-added = { $code } ajouté à { $palette }
said-cant-save = Impossible d’enregistrer { $palette } : { $error }
said-cant-save-new = Impossible d’enregistrer la palette : { $error }
said-cant-rename = Impossible de renommer la palette : { $error }
status-kept = { $colors ->
    [one] { $colors } couleur
   *[other] { $colors } couleurs
} dans l’historique · { $palettes ->
    [one] { $palettes } palette
   *[other] { $palettes } palettes
}

## Preferences.

prefs-appearance-about = Couleurs, style et taille du texte
prefs-keyboard-about = Les touches et ce qu’elles font
about-line = Prélevez des couleurs à l’écran et rangez-les dans des palettes

## Rivet Shell's Color plugin: the panel item, its menu and @color in the launcher.

shell-pick = Prélever une couleur
shell-open = Ouvrir Rivet Color
shell-recent = Récentes
shell-recent-empty = Les couleurs que vous prélevez s’affichent ici
shell-copy-as = Copier en { $format }
shell-tooltip = Dernière prélevée : { $code }. Clic du milieu pour prélever.
shell-tooltip-none = Prélever une couleur à l’écran
shell-cant-copy = Impossible de copier { $code }
shell-install-clipboard = Installez wl-clipboard pour copier depuis le panneau.
shell-not-color = Ce n’est pas une couleur
shell-not-color-line = Tapez-en une comme #d53f8c, rgb(213, 63, 140) ou hsl(329, 64%, 54%).

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Servir ses outils aux assistants IA, sur l’entrée et la sortie standard
prefs-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
tool-convert = Convertir une couleur
tool-convert-about = Écrit une couleur en hex, RVB, HSL et OKLCH.
tool-check_contrast = Vérifier le contraste
tool-check_contrast-about = Mesurer à quel point un texte d’une couleur ressort sur une autre, de 1 à 21, et s’il respecte WCAG AA et AAA pour le texte normal et le grand texte.
tool-list_shades = Lister les nuances d’une couleur
tool-list_shades-about = Voir des teintes plus claires et plus foncées d’une couleur, par paliers réguliers, la plus claire d’abord.
tool-list_harmony = Lister les couleurs assorties
tool-list_harmony-about = Voir les couleurs qui vont avec une couleur, en harmonie complémentaire, analogue, triadique, divisée ou carrée, en commençant par la couleur elle-même.
tool-list_history = Lister les couleurs prélevées
tool-list_history-about = Voir les couleurs choisies et copiées récemment, les dernières d’abord.
tool-list_palettes = Lister les palettes
tool-list_palettes-about = Voir les palettes enregistrées, avec leurs couleurs et le nom de celles-ci.
tool-add_to_palette = Ajouter une couleur à une palette
tool-add_to_palette-about = Enregistrer une couleur dans une palette, avec un nom s’il est donné.
tool-pick_color = Lancer la pipette d’écran
tool-pick_color-about = Lancer la pipette, pour que la personne choisisse une couleur sur son écran.
