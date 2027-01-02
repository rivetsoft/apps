# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Preferences, the window every app has

prefs-title = Préférences
prefs-search = Rechercher dans les préférences
prefs-search-short = Rechercher
prefs-no-pages = Aucune page ne correspond
prefs-page-keyboard = Clavier
prefs-page-about = À propos
prefs-page-appearance = Apparence
prefs-page-general = Général
prefs-page-ai-tools = Outils d’IA

## The Appearance page

appearance-style = Style
appearance-desktop-colors = Couleurs du bureau
appearance-follow-desktop-colors = Suivre les couleurs du bureau
appearance-colors = Couleurs
appearance-light-or-dark = Clair ou sombre
appearance-follow-system = Comme le système
appearance-light = Clair
appearance-dark = Sombre
appearance-accent = Accent
appearance-text-size = Taille du texte
appearance-text-like-desktop = Comme le bureau
appearance-text-small = Petit
appearance-text-medium = Moyen
appearance-text-large = Grand
appearance-desktop-in-charge = Les couleurs du bureau ont la main. Désactivez Suivre les couleurs du bureau pour choisir ici.
palette-from-shell = les couleurs choisies dans les réglages de Rivet Shell
palette-from-file = de { $file }
palette-matugen-refreshed = Le modèle Rivet a été actualisé ; matugen le connaissait déjà.
palette-matugen-added = Un modèle Rivet a été ajouté à matugen. À sa prochaine exécution, Rivet changera de couleurs.
style-modern = Moderne
style-retro = Rétro
style-glass = Verre
style-beige = Beige vieilli
strength-calm = Sobre
strength-loud = Vif
style-follow-desktop = Comme le bureau
style-chosen-in-shell = Le style du bureau se choisit sur la page Apparence des réglages de Rivet Shell.
style-glass-everywhere = Ces réglages s’appliquent aux apps Rivetsoft en style Verre.
style-glow = Boutons lumineux
style-glow-about = Les boutons principaux s’illuminent de votre accent quand vous les pointez, et Supprimer et Retirer en rouge.
glass-clarity = Clarté
glass-blur = Flou
glass-tint = Teinte
glass-edge = Bordure
glass-tint-neutral = Neutre
glass-tint-accent = Accent
glass-tint-wallpaper = Fond d’écran
glass-see-through = Listes et champs transparents
glass-sheen = Reflet
glass-sheen-about = Une lumière douce qui descend du haut des panneaux et des fenêtres surgissantes.
glass-reduce = Réduire la transparence
glass-reduce-about = Les surfaces restent presque opaques, avec leur bordure et leur teinte.
glass-no-blur = Verre reste presque opaque ici : le flou derrière les fenêtres demande Softcore, Hyprland, niri 26.04 ou KWin 6.7, ou plus récent.
accent-blue = Bleu
accent-green = Vert
accent-teal = Bleu canard
accent-purple = Violet
accent-pink = Rose
accent-yellow = Jaune
accent-orange = Orange
accent-red = Rouge
accent-gray = Gris

## About and AI Tools

about-version = Version { $version }
about-publisher = Par Rivetsoft
about-source = Code source
tools-access = Accès
tools-let-use = Autoriser les outils d’IA à utiliser { $app }
tools-let-use-about = Les assistants que vous connectez peuvent utiliser les outils ci-dessous, fenêtre ouverte ou fermée.
tools-ask = Demander avant une modification
tools-ask-about = Votre app d’IA vous demande avant qu’un outil ne modifie quoi que ce soit ou ne lise quelque chose de privé.
tools-tools = Outils
tools-reads = Lit
tools-asks-first = Demande d’abord
tools-changes = Modifie
tools-always-asks = Demande toujours
tools-off-hint = Activez Autoriser les outils d’IA à utiliser { $app } pour choisir des outils.
tools-connect = Connecter une appli d’IA
tools-copy = Copier la configuration MCP
tools-copy-about = Collez-la dans les réglages MCP de votre appli d’IA.
tools-copy-this = Cette appli
tools-copy-all = Applis de Rivetsoft
tools-copied = Copié.

## Dialogs and windows

dialog-cancel = Annuler
dialog-keep = Garder
dialog-close = Fermer
window-unroll = Dérouler
window-roll-up = Enrouler
window-restore = Restaurer
window-maximize = Agrandir
window-close = Fermer
crash-closed = { $app } s’est fermé de façon inattendue
crash-problem = { $app } a rencontré un problème
crash-saved = Un rapport a été enregistré sur cet ordinateur. Rien n’a été envoyé.
crash-look-over = Les noms, chemins de fichiers et adresses sont retirés, mais relisez-le avant de le partager.
crash-too-long = Le rapport était trop long pour le lien : il a été copié. Collez-le dans le ticket.
crash-copied = Copié
crash-copy = Copier le rapport
crash-open-folder = Ouvrir le dossier
crash-report = Signaler sur GitHub
crash-report-tip = Ouvre un nouveau ticket avec ce rapport, à vérifier puis envoyer

## The file picker Rivet shows when the desktop has none

chooser-open = Ouvrir
chooser-choose-folder = Choisir le dossier
chooser-replace = Remplacer
chooser-save = Enregistrer
chooser-own = Le sélecteur de fichiers du bureau n’est pas disponible : celui de Rivet le remplace.
chooser-up = Haut
chooser-up-tip = Le dossier qui contient celui-ci
chooser-folder = Dossier
chooser-reading = Lecture du dossier…
chooser-empty = Rien à choisir ici. Remontez, ou saisissez un dossier ci-dessus.
chooser-name = Nom
chooser-show = Afficher
chooser-no-folder = Il n’y a pas de dossier à { $path }.
chooser-pick-file = Choisissez d’abord un fichier.
chooser-type-name = Saisissez d’abord un nom pour le fichier.
chooser-exists = { $name } existe déjà ici. Choisissez Remplacer pour l’écraser.
chooser-cant-read = Impossible de lire { $path } : { $error }.

## The Keyboard page and Quick Actions (Ctrl+Shift+P)

keys-search = Rechercher des raccourcis
keys-none-match = Aucun raccourci ne correspond
keys-reset-all = Tout réinitialiser
keys-reset-all-title = Réinitialiser tous les raccourcis ?
keys-reset-all-line = Chaque raccourci modifié revient à son état d’origine.
keys-press = Appuyez sur les nouvelles touches
keys-no-key = Aucun raccourci
keys-add = Ajouter un raccourci
keys-remove = Retirer les raccourcis
keys-reset = Réinitialiser
keys-change = Modifier
keys-used-by = Déjà utilisé par { $action }.
keys-replace = Remplacer
keys-taken-by-desktop = Votre bureau utilise ces touches.
keys-needs-ctrl-or-alt = Ajoutez Ctrl ou Alt pour que la saisie ne le déclenche jamais.
keys-needs-shift = Ajoutez Shift : les programmes du terminal utilisent Ctrl et une lettre.
keys-taken-by-softcore = Softcore utilise ces touches.
keys-tip = { $tip } ({ $keys })
quick-actions-hint = Saisissez une commande ou une option…
quick-actions-none = Aucune commande correspondante
quick-choose = choisir
quick-run = exécuter
quick-close = fermer

## Keyboard page groups, the cards actions are on

group-go = Aller
group-window = Fenêtre
group-view = Affichage
group-edit = Édition
group-file = Fichier
group-tabs = Onglets
group-panes = Volets

## Standard actions: menu items and the Keyboard page’s rows. Menu items in Title Case in English; use your language’s convention.

action-quick_open = Ouverture rapide
action-quick_actions = Actions rapides
action-preferences = Préférences
action-keyboard_shortcuts = Raccourcis clavier
action-menu_bar = Barre de menus
action-sidebar = Barre latérale
action-full_screen = Plein écran
action-zen = Mode zen
action-zoom_in = Zoom avant
action-zoom_out = Zoom arrière
action-zoom_reset = Taille normale
action-reload = Recharger
action-find = Rechercher
action-find_next = Rechercher le suivant
action-find_previous = Rechercher le précédent
action-replace = Remplacer
action-undo = Annuler
action-redo = Rétablir
action-select_all = Tout sélectionner
action-rename = Renommer
action-trash = Mettre à la corbeille
action-delete = Supprimer définitivement
action-properties = Propriétés
action-new_window = Nouvelle fenêtre
action-new_folder = Nouveau dossier
action-open = Ouvrir
action-open_folder = Ouvrir un dossier
action-save = Enregistrer
action-save_as = Enregistrer sous
action-save_all = Tout enregistrer
action-close_window = Fermer la fenêtre
action-quit = Quitter
action-new_tab = Nouvel onglet
action-close_tab = Fermer l’onglet
action-reopen_tab = Rouvrir l’onglet fermé
action-next_tab = Onglet suivant
action-previous_tab = Onglet précédent
action-move_tab_right = Déplacer l’onglet à droite
action-move_tab_left = Déplacer l’onglet à gauche
action-new_pane = Nouveau volet
action-next_pane = Volet suivant
action-previous_pane = Volet précédent
action-close_pane = Fermer le volet
action-move_pane_forward = Avancer le volet
action-move_pane_back = Reculer le volet
action-back = Précédent
action-forward = Suivant
action-up = Ouvrir le dossier parent

## Small shared controls

move-up = Monter
move-down = Descendre
remove = Retirer
loading = Chargement
picked = { $choice }, sélectionné
font-hint = Saisissez un nom de police…
font-none = Aucune police correspondante
toolbar-remove = Retirer de la barre d’outils
toolbar-reset = Rétablir par défaut
people-not-email = { $address } n’est pas une adresse e-mail
tabs = Onglets
tabs-unsaved = Modifications non enregistrées
tabs-scroll-left = Faire défiler les onglets à gauche
tabs-scroll-right = Faire défiler les onglets à droite
layout-tall = Haut
layout-fat = Large
layout-grid = Grille
layout-side-by-side = Côte à côte
layout-stacked = Empilés
layout-one = Un à la fois
search-clear = Effacer la recherche
status-dismiss = Ignorer
status-undo = Annuler
list-collapse = Replier
list-expand = Déplier
clip-cut = Couper
clip-copy = Copier
clip-copied = Copié
clip-paste = Coller
clip-select-all = Tout sélectionner

decor-left = Gauche
decor-right = Droite
decor-center = Centre
decor-look-boxes = Boîtes
decor-look-circles = Cercles
decor-look-pill = Pilule
decor-look-lights = Feux tricolores
decor-look-glyphs = Symboles seuls
decor-look-bevels = Biseautés
decor-compact = Compacte
decor-normal = Normale
decor-tall = Haute
decor-unfocused-dim = Atténuée
decor-unfocused-hide = Boutons masqués
decor-unfocused-same = Comme au premier plan
decor-float = Flotter
decor-tile = Retour dans une colonne
window-minimize = Réduire
