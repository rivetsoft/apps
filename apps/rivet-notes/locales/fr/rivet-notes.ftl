# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-notes --help, and what it prints. Keep the command, its options
## (--note, --vault) and FOLDER, PATH, NOTE.md, ID, TITLE as they are.

help-title = Rivet Notes : des notes Markdown dans de simples dossiers, avec liens, étiquettes et tâches
help-usage = Utilisation :
help-open = Ouvrir la fenêtre (avec FOLDER comme coffre, ou le dernier utilisé)
help-note = …sur cette note (PATH depuis la racine du coffre)
help-file =
    Ouvrir une note dans son coffre, sur une puce (ou #Titre) ;
    une adresse file:// fonctionne aussi
help-new = Créer une note et l’ouvrir
help-tags = Lister les étiquettes d’un coffre, avec le nombre de notes pour chacune
help-vaults = Les coffres et l’étiquette des tâches, pour les autres apps Rivet
help-shell-plugin = S’exécuter comme module Notes de Rivet Shell (c’est le shell qui le lance)
help-mcp =
    Proposer les coffres aux assistants IA comme outils, sur l’entrée
    et la sortie standard (MCP), sans fenêtre
help-desktop-entry = Ajouter Rivet Notes au lanceur d’apps (pour cet utilisateur)
help-help = Cette aide
help-version = La version
help-vault =
    Un coffre est un dossier quelconque : ses fichiers .md sont les notes, ses sous-dossiers leurs dossiers.
    Les dossiers et fichiers commençant par un point (.git, .obsidian) sont ignorés.
cli-new-which-vault = rivet-notes : quel coffre ? (rivet-notes new --vault FOLDER TITLE)
cli-tags-which-vault = rivet-notes : quel coffre ? (rivet-notes tags FOLDER)
cli-new-failed = rivet-notes : impossible de créer la note : { $error }
cli-added = { $path } ajouté
cli-window-failed = rivet-notes : impossible d’ouvrir la fenêtre : { $error }
error-no-program = programme introuvable : { $error }
error-write = impossible d’écrire { $path } : { $error }
desktop-dev-launcher = une entrée de lanceur
untitled = Sans titre
duplicate-name = { $name } copie

## Dates. $us is 1 in American English, which puts the month first. $month and $weekday are
## rivet-i18n's names for them (short or in full, as each note says).

date-day-month = { $day } { $month }
date-day-month-year = { $day } { $month } { $year }
date-weekday-day-month = { $weekday } { $day } { $month }
date-full = { $weekday } { $day } { $month } { $year }
date-month-year = { $month } { $year }
date-time = { $date }, { $time }

## The window: menus. Menu items are Title Case in English.

menu-file = Fichier
menu-edit = Édition
menu-format = Format
menu-view = Affichage
menu-help = Aide
menu-todos = Tâches
menu-switch-vault = Changer de coffre
menu-open-vault = Ouvrir un dossier comme coffre…
menu-show-vault-folder = Afficher le dossier du coffre
menu-no-vaults = Aucun coffre pour l’instant
menu-by-folder = Par dossier
menu-by-tag = Par étiquette
menu-tags-below = Étiquettes sous les dossiers
menu-drag-hint = Ou faites glisser le titre d’un panneau dans la barre latérale
menu-properties = Propriétés
menu-live-mode = Mode direct
menu-breadcrumbs = Fil d’Ariane
menu-center-notes = Centrer les notes par défaut
menu-status-bar = Barre d’état
menu-zoom-out = Zoom arrière
menu-about = À propos de Rivet Notes

## The window: messages in the status bar and over the note.

vault-open-title = Ouvrir un dossier comme coffre
no-vault = Aucun coffre
msg-no-folder = Le dossier { $path } n’existe pas
msg-open-failed = Impossible d’ouvrir { $path }
msg-save-failed = Impossible d’enregistrer : { $error }
msg-close-again = Fermez à nouveau pour quitter sans l’enregistrer.
msg-merged = Les modifications faites ailleurs sur cette note ont été fusionnées.
msg-copied = Cette note a aussi changé ailleurs, votre version est donc dans « { $name } ».
msg-daily-made = Note du jour créée, { $date }.
msg-daily-folder-failed = Impossible de créer le dossier des notes du jour. Vérifiez que vous pouvez écrire à son emplacement. ({ $error })
msg-daily-failed = Impossible de créer la note du jour. Vérifiez que vous pouvez écrire dans le dossier des notes du jour. ({ $error })
msg-new-failed = Impossible de créer la note : { $error }
msg-exists = « { $name } » existe déjà à cet endroit.
msg-rename-failed = Impossible de renommer : { $error }
msg-taken = Il y a déjà « { $name } » dans { $folder }.
msg-taken-top = Il y a déjà « { $name } » à la racine du coffre.
msg-moved = « { $name } » déplacé vers « { $folder } ».
msg-moved-top = « { $name } » déplacé à la racine du coffre.
msg-move-failed = Impossible de le déplacer : { $error }
msg-duplicate-failed = Impossible de dupliquer : { $error }
msg-trashed = « { $name } » mis à la Corbeille.
msg-trash-failed = Impossible de le mettre à la Corbeille (gio est nécessaire).

## Rivet memories: a vault of what each Rivet (an AI helper in the Riveting app) remembers.
## Rivet memories is its name and stays as it is; Riveting and Burrow Bubble are app names.

memories-ask-title = Ajouter Rivet memories comme coffre ?
memories-ask-line = La mémoire de chaque Rivet et de chaque salon y est une note.
memories-ask-add = Ajouter le coffre
memories-ask-no = Ne pas ajouter
memories-now-server = Vos Rivets tournent maintenant sur Burrow Bubble, donc Rivet memories affiche leurs mémoires depuis là-bas.
memories-now-here = Vos Rivets tournent de nouveau sur cet ordinateur, donc Rivet memories affiche leurs mémoires d’ici.
memories-stopped = Vos Rivets ne tournent plus sur Burrow Bubble, donc Rivet memories ne se synchronise plus. Ses notes restent sur cet ordinateur.
memories-added = { $name } fait maintenant partie de vos coffres. Passez-y depuis Fichier → Changer de coffre.
msg-location-copied = Emplacement copié
msg-open-folder-failed = Impossible d’ouvrir le dossier : { $error }
msg-folder-failed = Impossible de créer le dossier : { $error }
msg-bullet-gone = Cette puce n’est plus dans cette note.
msg-block-moved = Ce bloc a été déplacé vers { $note }.
msg-no-block = Il n’y a ici aucun bloc vers lequel créer un lien.
msg-block-id-failed = Impossible d’ajouter un identifiant de bloc à cette note. Vérifiez que vous pouvez y écrire.
msg-hide = Masquer le message
msg-hide-tip = Cliquez pour masquer
tip-keys = { $words } ({ $keys })
top-of-vault = Racine du coffre

## The toolbar and the status bar.

toolbar-menu = Menu
toolbar-sidebar = Barre latérale
toolbar-new-or-daily = Nouvelle note ou note du jour
toolbar-new-or-daily-keys = Nouvelle note ({ $new }) ou note du jour ({ $daily })
toolbar-new-note = Nouvelle note
toolbar-daily-note = Note du jour
toolbar-new-note-tip = Nouvelle note
toolbar-peek = Peek : les détails et l’affichage de cette note
toolbar-graph = Graphe
toolbar-todos = Tâches : toutes les super-tâches du coffre
toolbar-search = Rechercher des notes, ou #étiquette
status-vault-tip =
    { $path }
    Changez de coffre depuis Fichier → Changer de coffre
status-words = { $count ->
    [one] { $count } mot
   *[other] { $count } mots
    }

## The window when nothing is open.

empty-title = Aucune note pour l’instant
empty-line = Créez-en une, ou ajoutez des fichiers Markdown à ce dossier.
empty-new = Nouvelle note
empty-pick-left = Choisissez une note à gauche
empty-pick-quick = Choisissez une note avec Ctrl+P
empty-or-new = ou créez-en une avec Ctrl+N
welcome-line = Un coffre est un dossier de notes Markdown. Ouvrez-en un pour commencer.
welcome-recent = Coffres récents

## The sidebar: folders and tags, each a panel. Menu items are Title Case.

side-open = Ouvrir
side-new-note = Nouvelle note…
side-new-folder = Créer un dossier…
side-rename = Renommer…
side-duplicate = Dupliquer
side-trash = Mettre à la Corbeille…
side-share = Partager…
side-copy-location = Copier l’emplacement
side-show-in-folder = Afficher dans le dossier
side-open-in-files = Ouvrir dans le gestionnaire de fichiers
side-collapse = Replier
side-expand = Déplier
side-collapse-all = Tout replier
side-expand-all = Tout déplier
side-only-tag = Afficher seulement #{ $tag }
side-untagged = Sans étiquette
side-no-tags = Aucune étiquette pour l’instant. Ajoutez-en dans les propriétés d’une note, ou écrivez #étiquette dans son texte.
side-found = { $count ->
    [one] { $count } trouvée
   *[other] { $count } trouvées
    }
side-splitter = Répartir la place entre les panneaux
side-splitter-tip = Faites glisser pour répartir la place
side-drop-tab = { $panel } (en onglet)
side-drop-above = { $panel } (au-dessus)
side-drop-below = { $panel } (en dessous)
side-drop-top = Déplacer à la racine du coffre
side-fold-panel = Replier ce panneau
side-panel-bar = Barre de titre du panneau
side-move-panel = Déplacer { $panel }
side-tabs = Onglets
side-stacked = Empilés
side-panel-options = Options du panneau
side-panel-options-tip = Options du panneau
side-edited = Modifiée { $date }
panel-folders = Dossiers
panel-tags = Étiquettes

## The note: its header, title and text.

note-reading-view = Mode lecture
note-read = Lire
note-mode-live = Direct
note-mode-live-tip = Mode direct : mis en forme sauf la ligne où vous êtes. Cliquez pour le mode source
note-mode-source-tip = Mode source : le Markdown tel qu’écrit. Cliquez pour le mode direct
note-title = Titre de la note
note-title-tip = Cliquez pour renommer la note
note-placeholder = Écrivez en Markdown…
note-text = Note
crumb-whole-note = Revenir à la note entière
crumb-bullet = Revenir à cette puce
crumb-zoom-out = Zoom arrière
crumb-zoom-out-tip = Zoom arrière (Esc)
grip-line = Déplacer cette ligne
grip-lines = Déplacer ces lignes
grip-line-tip = Faites glisser pour déplacer cette ligne
grip-lines-tip = Faites glisser pour déplacer ces lignes
memories-not-read = Vos Rivets ne lisent pas cette note : chacun lit sa propre mémoire, celle de son salon et la mémoire partagée.
memories-too-long = Cette mémoire dépasse { $kb } Ko, donc son Rivet n’y ajoute plus rien tant que des lignes n’en sont pas retirées.

## The note's right-click menus. Menu items are Title Case.

text-undo = Annuler
text-redo = Rétablir
text-cut = Couper
text-copy = Copier
text-paste = Coller
text-delete = Supprimer
text-select-all = Tout sélectionner
text-copy-heading-link = Copier le lien du titre
text-copy-block-link = Copier le lien du bloc
bullet-zoom-in = Zoomer
bullet-fold = Replier
bullet-unfold = Déplier
bullet-copy-link = Copier le lien de la puce
bullet-copy-file-link = Copier le lien du fichier
bullet-move-up = Monter
bullet-move-down = Descendre
bullet-indent = Augmenter le retrait
bullet-outdent = Diminuer le retrait
bullet-signifier = Signe
bullet-migrate = Reporter à aujourd’hui
bullet-delete = Supprimer
signifier-todo = À faire
signifier-done = Fait
signifier-event = Événement
signifier-note = Note
signifier-migrated = Reporté
signifier-scheduled = Planifié
signifier-cancelled = Annulé

## The format bar over selected text: tooltips and the words shown when an icon is missing.

fmt-code = Code
fmt-list = Liste
fmt-bulleted-list = Liste à puces
fmt-numbered-list = Liste numérotée

## Lists under the cursor (slash commands, links): the keys line at their foot, such as
## "Up/Down choose · Enter add · Esc close". Each word follows its key.

legend-choose = choisir
legend-add = ajouter
legend-link = lier
legend-close = fermer
legend-open = ouvrir
legend-create = créer
legend-insert = insérer
legend-run = lancer
legend-enter-or-tab = Enter ou Tab

## Questions.

prompt-new-note = Nouvelle note
prompt-new-folder = Nouveau dossier
prompt-create = Créer
prompt-title = Titre
prompt-folder-name = Nom du dossier
prompt-in = Dans « { $folder } »
prompt-at-top = À la racine du coffre
prompt-rename = Renommer
prompt-new-name = Nouveau nom
prompt-trash-title = Mettre « { $name } » à la Corbeille ?
prompt-trash-folder = Le dossier et ses notes vont à la Corbeille.
prompt-trash-note = Vous pourrez la récupérer dans la Corbeille.
prompt-trash = Mettre à la Corbeille
prompt-changed-title = La note a changé sur le disque
prompt-changed-line = Un autre programme l’a modifiée alors que vous aviez des modifications non enregistrées.
prompt-changed-load = Charger la leur
prompt-changed-keep = Garder la mienne

## Peek: the panel on the right about the open note. Card titles are shown in capitals. The
## names in its rows have a narrow column (about 12 letters) before they're cut off.

peek-display = Affichage
peek-full-width = Pleine largeur
peek-centered = Centrée
peek-reset = Réinitialiser
peek-reset-centered = Revenir au réglage par défaut (centrée)
peek-reset-full = Revenir au réglage par défaut (pleine largeur)
peek-show-properties = Afficher les propriétés
peek-no-note = Ouvrez une note pour voir ses détails
peek-backlinks = Rétroliens  { $count }
peek-links = Liens  { $count }
peek-open-note = Ouvrir cette note
peek-not-made = Pas encore créée
peek-file = Fichier
peek-name = Nom
peek-folder = Dossier
peek-size = Taille
peek-words = Mots
peek-characters = Caractères
peek-lines = Lignes
peek-reading-time = Temps de lecture
peek-minutes = Environ { $count } min
peek-location = Emplacement
peek-dates = Dates
peek-edited = Modifiée
peek-created = Créée
peek-saved = Enregistrée
peek-saving = Pas encore (enregistrement…)
peek-today-at = Aujourd’hui à { $time }
peek-yesterday-at = Hier à { $time }
peek-unchanged = Inchangée depuis l’ouverture
peek-properties = Propriétés
peek-no-properties = Aucune propriété
peek-todos = Tâches
peek-due = Échéance
peek-where = Où
peek-notes = Notes
peek-todo-tags = Étiquettes de tâches

## The Todos page: every super todo in the vault, as a list or a board of three columns.

todos-list = Liste
todos-board = Tableau
todos-to-do = À faire
todos-in-progress = En cours
todos-done = Fait
todos-no-text = (sans texte)
todos-todo = Tâche
todos-none = Aucune tâche pour l’instant. Étiquetez une tâche avec #{ $tag } pour l’ajouter ici
todos-nothing-matches = Aucun résultat
todos-nothing-here = Rien ici
todos-search = Rechercher des tâches
todos-card-described = Ouvre sa note. Gauche et Droite la changent de colonne, Espace la coche
todos-card-tip = Cliquez pour ouvrir sa note · faites-la glisser vers une autre colonne
todos-row-described = { $note }. Espace la coche
todos-row-described-done = Faite. { $note }. Espace la coche
todos-row-tip = Ouvrir { $note }
todos-open-count = { $count ->
    [one] { $count } en cours
   *[other] { $count } en cours
    }
todos-open = En cours
todos-all = Toutes
todos-by-due = Par échéance
todos-by-priority = Par priorité
todos-by-note = Par note
todos-any-time = N’importe quand
todos-overdue = En retard
todos-due-today = Pour aujourd’hui
todos-next-7-days = 7 prochains jours
todos-no-date = Sans date
todos-today = Aujourd’hui
todos-later = Plus tard
todos-no-priority = Sans priorité
todos-low-priority = Priorité basse
todos-medium-priority = Priorité moyenne
todos-high-priority = Priorité haute
todos-tag = Étiquette { $tag }
todos-every-tag = Afficher toutes les étiquettes
todos-only-tag = Seulement cette étiquette
todos-changed = Cette tâche a changé ; elle est affichée à nouveau.
todos-progress = Avancement
todos-priority = Priorité
todos-tags = Étiquettes
todos-mark-done = Marquer comme faite
todos-mark-not-done = Marquer comme non faite
todos-close = Fermer
todos-close-tip = Fermer (Esc)
todos-remove-due = Retirer l’échéance
todos-remove-due-tip = Sans échéance
todos-date = Date…
todos-remove-tag = Retirer l’étiquette { $tag }
todos-remove-tag-tip = Retirer cette étiquette
todos-add-tag-hint = ajouter une étiquette
todos-add-tag = Ajouter une étiquette
todos-make-plain = En faire une tâche simple
todos-make-plain-described = Retire son étiquette de tâche, son échéance et sa priorité
todos-make-plain-tip = En refaire une tâche simple : retire son étiquette de tâche, son échéance et sa priorité
todos-edit-text = Modifier le texte
todos-edit-text-tip = Placer le curseur à la fin de la ligne de la tâche
due-tomorrow = Demain
due-yesterday = Hier
due-next-week = La semaine prochaine
due-late = { $count ->
    [one] { $count } jour de retard
   *[other] { $count } jours de retard
    }
priority-none = Aucune
priority-low = Basse
priority-medium = Moyenne
priority-high = Haute

## Properties: a note's frontmatter, as names and values. Each value has a type.

prop-type-text = Texte
prop-type-number = Nombre
prop-type-checkbox = Case à cocher
prop-type-date = Date
prop-type-list = Liste
prop-type-tags = Étiquettes
prop-type-link = Lien
prop-type-raw = Tel qu’écrit

## Linking to a heading or block: the kind of each block in the list of suggestions.

target-heading = Titre
target-bullet = Puce
target-paragraph = Paragraphe
target-quote = Citation
target-code = Code
target-table = Tableau
props-add-block = +  Ajouter des propriétés
props-add-block-name = Ajouter des propriétés
props-add-block-tip = Commencer un bloc de frontmatter pour cette note
props-fold = Replier les propriétés
props-show = Afficher les propriétés
props-add-one = +  Ajouter une propriété
props-type-is = Type : { $kind }
props-type-tip = Type : { $kind } (cliquez pour le changer)
props-type = Type
props-name = Nom de la propriété
props-add = Ajouter
props-cancel = Annuler
props-property = Propriété { $name }
props-property-described = { $kind }. Ouvre son menu pour changer son type, la renommer ou la retirer
props-property-tip =
    { $name } · { $kind }
    Cliquez pour changer son type, la renommer ou la retirer
props-nested = YAML imbriqué : modifiez-le dans le fichier
props-nested-tip = YAML imbriqué, conservé tel qu’écrit. Modifiez-le dans le texte du fichier.
props-rename = Renommer…
props-remove = Retirer
props-remove-property = Retirer la propriété
props-remove-property-tip = Retirer cette propriété
props-remove-item = Retirer { $item }
props-empty = Vide
props-value = Valeur
props-add-item = Ajouter un élément
props-not-a-number = Pas un nombre
props-date-format = Les dates s’écrivent YYYY-MM-DD
props-pick-date = Choisir une date
props-pick-date-tip = Choisir une date
props-open-link = Ouvrir le lien
props-open-link-tip = Ouvrir le lien
props-previous-month = Mois précédent
props-next-month = Mois suivant
picker-weekday = { $day ->
    [1] Lu
    [2] Ma
    [3] Me
    [4] Je
    [5] Ve
    [6] Sa
   *[7] Di
    }

## Quick Open (Ctrl+P), Quick Actions and the template lists: a box to type in over a list.
## Actions are Title Case in English; their groups are shown beside them.

quick-open-hint = Aller à une note…
quick-open-none = Aucune note correspondante
quick-template-new-hint = Nouvelle note depuis un modèle…
quick-template-insert-hint = Insérer un modèle…
quick-template-none = Aucun modèle correspondant
quick-no-templates = Aucun modèle pour l’instant. Les notes du dossier { $folder } sont des modèles.
quick-actions-hint = Tapez une commande ou une option…
quick-actions-none = Aucune commande correspondante
qa-group-note = Note
qa-group-todos = Tâches
qa-group-view = Affichage
qa-group-editor = Éditeur
qa-group-theme = Thème
qa-group-app = App
qa-group-vault = Coffre
qa-group-plugin = Plugin
qa-new-note = Nouvelle note
qa-new-folder = Nouveau dossier
qa-new-from-template = Nouvelle note depuis un modèle…
qa-insert-template = Insérer un modèle…
qa-daily-note = Note du jour
qa-todos-page = Page des tâches
qa-super-todo = En faire une super-tâche
qa-reading-view = Mode lecture
qa-graph = Graphe
qa-graph-note = Graphe de cette note
qa-switch-panels = Échanger dossiers et étiquettes
qa-sidebar = Barre latérale
qa-peek = Peek
qa-menu-bar = Barre de menus
qa-colored-headings = Titres en couleur
qa-zen = Mode zen
qa-zen-dim = Atténuer les autres paragraphes en mode zen
qa-follow-system = Comme le système
qa-light = Clair
qa-dark = Sombre
qa-preferences = Préférences
qa-keyboard = Raccourcis clavier
qa-reload = Recharger le coffre
qa-switch-to = Passer à { $name }

## Preferences: its pages (in a sidebar, each with a line under its title) and their cards.
## Keywords are more words the sidebar's search finds a page by: translate them as search
## words, and keep app names (claude, codex) as they are.

page-editor = Éditeur
page-sidebar = Barre latérale
page-vaults = Coffres
page-modules = Modules
page-plugins = Plugins
page-appearance-about = Clair ou sombre, la couleur d’accent, les icônes et la largeur de la note
page-editor-about = Édition directe ou source, polices, orthographe et pièces jointes
page-sidebar-about = Comment dossiers et étiquettes se partagent la barre latérale
page-vaults-about = Vos coffres, et ceux partagés avec vous
page-modules-about = Super-tâches, blocs de journal, notes du jour et modèles
page-cloud-about = Votre Burrow, et ce qui s’y synchronise
page-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
page-plugins-about = Ce que les plugins ajoutent à Rivet Notes, et lesquels sont activés
page-keyboard-about = Les touches et ce qu’elles font
page-appearance-keywords = thème sombre clair couleurs barre de menus titres theme dark light
page-editor-keywords = markdown police interligne propriétés frontmatter enregistrer zen concentration atténuer orthographe correcteur dictionnaire langue
page-sidebar-keywords = dossiers étiquettes panneaux
page-vaults-keywords = dossiers ouvrir ajouter partagés
page-modules-keywords = tâches jour journal modèles
page-cloud-keywords = synchroniser serveur associer sync
page-tools-keywords = ia assistant agent outils ai claude codex
page-plugins-keywords = plugins extensions modules panneaux modèles commandes
page-keyboard-keywords = raccourcis touches
page-about-keywords = version
about-line = Des notes Markdown dans de simples dossiers, avec liens, étiquettes et tâches.
prefs-icons = Icônes
prefs-icon-set = Jeu d’icônes
prefs-icons-rivet = Celles de Rivet
prefs-icons-rivet-tip = Le jeu d’icônes de Rivet, aux couleurs de votre thème
prefs-icons-desktop = Thème d’icônes du bureau
prefs-note-width = Largeur des notes par défaut
prefs-full-width-tip = Le texte occupe toute la fenêtre
prefs-centered-tip = Le texte reste dans une colonne lisible au centre
prefs-width-hint = Une largeur choisie dans Peek est gardée pour cette note.
prefs-headings = Titres
prefs-colored-headings = Titres en couleur
prefs-colored-headings-hint = Chaque niveau reçoit une couleur de votre thème, en mode direct et en mode lecture.
prefs-window = Fenêtre
prefs-menu-bar = Barre de menus
prefs-status-bar = Barre d’état
prefs-breadcrumbs = Fil d’Ariane au-dessus du titre de la note
prefs-editing-mode = Mode d’édition
prefs-source = Source
prefs-source-tip = Le Markdown tel qu’écrit, en couleurs
prefs-live-tip = Mis en forme, sauf la ligne que vous modifiez
prefs-live-hint = Direct : vous écrivez toujours du Markdown, mais chaque ligne s’affiche mise en forme dès que vous la quittez.
prefs-attachments = Pièces jointes
prefs-attachments-folder = Dossier des pièces jointes
prefs-attachments-hint = Les fichiers déposés sur une note sont copiés ici et liés à l’emplacement du curseur ; les images s’affichent dans la note.
prefs-fonts = Polices
prefs-font-interface = Interface
prefs-font-editor = Éditeur
prefs-font-mono = Chasse fixe
prefs-font-desktop = Comme le bureau ({ $name })
prefs-font-system = Système ({ $name })
prefs-font-same = Comme l’interface
prefs-line-spacing = Interligne
prefs-compact = Compact
prefs-comfortable = Confortable
prefs-roomy = Aéré
prefs-editor-size = Taille de l’éditeur
prefs-small = Petite
prefs-medium = Moyenne
prefs-large = Grande
prefs-larger = Plus grande
prefs-font-sample = Les notes s’écrivent dans cette police.
prefs-font-sample-code = let code = "dans celle-ci";
prefs-mono-hint = La chasse fixe sert aux blocs de code, au `code en ligne` et aux autres textes intégrés.
prefs-show-properties = Afficher les propriétés (le frontmatter) au-dessus du texte
prefs-autosave = Les notes s’enregistrent une seconde après que vous arrêtez de taper.
prefs-spelling = Orthographe
prefs-spell-check = Souligner les mots mal orthographiés
prefs-spell-none = Installez un dictionnaire Hunspell pour votre langue pour vérifier l’orthographe.
prefs-spell-language = Langue
prefs-spell-system = Comme le système
prefs-spell-system-named = Comme le système : { $name }
prefs-spell-no-system = Il n’y a pas de dictionnaire pour la langue du système. Choisissez-en un pour vérifier l’orthographe.
prefs-spell-hint = Faites un clic droit sur un mot souligné pour voir des suggestions.
prefs-zen = Mode zen
prefs-zen-dim = Atténuer tout sauf le paragraphe que vous écrivez
prefs-zen-hint = Le mode zen n’affiche que la note. Esc le quitte.
prefs-zen-hint-keys = Le mode zen ({ $keys }) n’affiche que la note. Esc ou { $keys } le quitte.
prefs-panels = Panneaux
prefs-tabs-tip = Dossiers et étiquettes se partagent la barre latérale
prefs-tabs-tip-keys = Dossiers et étiquettes se partagent la barre latérale ({ $keys } bascule)
prefs-stacked-tip = Étiquettes sous les dossiers
prefs-super-todos = Super-tâches
prefs-super-todos-hint = Une tâche avec une étiquette de tâche reçoit une échéance, une priorité et des étiquettes, et apparaît sur la page des tâches.
prefs-journal = Blocs de journal
prefs-journal-hint = Des puces que vous pouvez replier, déplacer, sélectionner et agrandir. Vos listes restent du Markdown ordinaire dans tous les cas.
prefs-daily = Notes du jour
prefs-daily-hint = Une note par jour, nommée d’après sa date. Ctrl+D (ou le bouton +) ouvre celle d’aujourd’hui, en la créant si besoin.
prefs-daily-folder = Dossier des notes du jour
prefs-choose = Choisir…
prefs-daily-today = Note du jour : { $path }
prefs-daily-today-fresh = Note du jour : { $path } (le dossier est créé si besoin)
prefs-daily-template = Modèle
prefs-none = Aucun
prefs-templates = Modèles
prefs-templates-hint = Les notes de ce dossier sont des modèles. Elles restent hors de la recherche, des étiquettes et de la page des tâches.
prefs-templates-folder = Dossier des modèles
prefs-templates-none = Aucun modèle pour l’instant. Ajoutez une note à ce dossier pour en créer un.
prefs-templates-count = { $count ->
    [one] { $count } modèle. Ctrl+Alt+N crée une note à partir de lui.
   *[other] { $count } modèles. Ctrl+Alt+N crée une note à partir de l’un d’eux.
    }
prefs-your-vaults = Vos coffres
prefs-none-yet = Aucun pour l’instant.
prefs-forget = Oublier
prefs-forget-tip = Le retirer de cette liste (le dossier reste tel quel)
prefs-vault-open = Ouvert
prefs-vault-switch = Basculer
prefs-add-memories = Ajouter Rivet memories
prefs-add-memories-tip = Là où Riveting garde ce dont se souvient chaque Rivet et chaque salon
prefs-shared = Partagés avec moi
prefs-shared-read = Partagé par { $name }, en lecture
prefs-shared-change = Partagé par { $name }, en lecture et modification
prefs-add-shared = Ajouter à Notes
prefs-add-shared-tip = Garde une copie sur cet ordinateur, synchronisée avec le serveur

## Burrow Bubble: syncing vaults with a server the person hosts. "Your Burrow" is their server.

cloud-why = Associez cet ordinateur à votre Burrow pour garder les mêmes coffres sur tous vos appareils.
cloud-settings = Garde l’apparence, les polices et les choix d’éditeur de Notes identiques sur chaque ordinateur associé.
cloud-sync-vaults = Synchroniser les coffres
cloud-sync-vaults-on = Garde chaque coffre activé ici identique sur chaque appareil associé.
cloud-sync-vaults-off = Aucun coffre ne se synchronise tant que ceci est désactivé. Chaque coffre garde son propre interrupteur pour quand ce sera réactivé.
cloud-not-paired-again = Cet ordinateur n’est plus associé à un serveur Burrow Bubble. Associez-le de nouveau.
cloud-stopped = { $name } ne se synchronise plus. Ses notes restent ici et sur le serveur.
sync-this-vault = ce coffre
sync-not-paired = Cet ordinateur n’est plus associé à un serveur Burrow Bubble. Associez-le dans les Préférences.
sync-memories-refused = Les mémoires de vos Rivets vont sur Burrow Bubble avec vos Rivets : utilisez « Move My Rivets » dans Riveting.
sync-on = { $name } se synchronise maintenant avec Burrow Bubble.
sync-on-again = { $name } se synchronise de nouveau avec Burrow Bubble.
sync-bad-folder = Ce dossier ne peut pas être un coffre sur le serveur.
sync-folder-failed = Impossible de créer un dossier pour { $name } : { $error }
sync-keep-failed = Impossible de garder ce qui a été synchronisé : { $error }
sync-read-failed = Impossible de lire { $path } : { $error }
sync-trash-failed = Impossible de mettre { $path } à la Corbeille : { $error }
sync-shared-added = { $name } est maintenant dans Notes, partagé par { $by }.
sync-other-server = Ce coffre se synchronise avec un autre serveur. Désactivez puis réactivez sa synchronisation pour utiliser celui-ci.
sync-off = La synchronisation est désactivée pour ce coffre.
sync-share-ended = { $name } n’est plus partagé avec vous. Ses notes restent sur cet ordinateur.
sync-server-answered = Le serveur a répondu { $status }.
sync-up-to-date = À jour.
sync-sent = { $count ->
    [one] { $count } modification envoyée.
   *[other] { $count } modifications envoyées.
    }
sync-got = { $count ->
    [one] { $count } modification reçue.
   *[other] { $count } modifications reçues.
    }
sync-sent-got = { $sent } modifications envoyées et { $got } reçues.
sync-merged = { $count ->
    [one] Modifications d’un autre appareil fusionnées dans { $count } note.
   *[other] Modifications d’un autre appareil fusionnées dans { $count } notes.
    }
sync-kept-both = { $count ->
    [one] Les deux versions de { $count } note modifiée aussi sur un autre appareil ont été gardées. Choisissez quoi garder depuis l’icône du nuage.
   *[other] Les deux versions de { $count } notes modifiées aussi sur d’autres appareils ont été gardées. Choisissez quoi garder depuis l’icône du nuage.
    }
sync-synced-vaults = { $count ->
    [one] { $count } coffre synchronisé.
   *[other] { $count } coffres synchronisés.
    }
sync-ago = Synchronisé { $ago }.
sync-just-now = Synchronisé à l’instant.
share-ended = { $name } ne partage plus ce coffre avec vous. Ses notes restent sur cet ordinateur.
share-read-only = Partagé par { $name }, en lecture. Une note modifiée ici reste sur cet ordinateur.
share-by = Partagé par { $name }.

## Rivet Shell's Notes plugin: an item on the desktop's panel with a menu, and entries in the
## launcher. Plugins and Notes in "Plugins, Notes" are the shell's Settings page and its card.

shell-no-vault = Aucun coffre choisi
shell-choose-vault = Choisir un coffre…
shell-choose-vault-sub = Ouvre les Paramètres ; c’est sous Modules, Notes
shell-todos-count = Tâches · { $count }
shell-no-todos = Aucune tâche en cours
shell-more = { $count } de plus dans Notes…
shell-latest = Dernières notes
shell-open = Ouvrir { $name }
shell-in = Dans { $name }
shell-tooltip-due = { $count ->
    [one] { $name } · { $count } tâche à échéance
   *[other] { $name } · { $count } tâches à échéance
    }
shell-due-today = { $count ->
    [one] { $count } tâche arrive à échéance aujourd’hui
   *[other] { $count } tâches arrivent à échéance aujourd’hui
    }
shell-new-failed = Impossible de créer la note
shell-just-now = à l’instant
shell-minutes-ago = il y a { $count } min
shell-hours-ago = il y a { $count } h
shell-yesterday = hier
shell-days-ago = { $count ->
    [one] il y a { $count } jour
   *[other] il y a { $count } jours
    }

## Resolving a note changed on two devices: both versions were kept, the second as a
## "conflict copy". The person keeps one, both, or parts of each.

resolve-this-computer = Cet ordinateur
resolve-another-device = Un autre appareil
resolve-whose-mine = la version de cet ordinateur
resolve-whose-other = la version de l’autre appareil
resolve-whose-device = la version de { $device }
resolve-set-aside = La version de { $device } du { $day } a été mise de côté.
resolve-same = Les deux versions étaient identiques, la copie est donc allée à la Corbeille.
resolve-note-has-all = La note contenait déjà tout ce qu’il y avait dans la copie, la copie est donc allée à la Corbeille.
resolve-copy-has-all = La copie contenait tout ce qu’il y avait dans la note et plus, c’est donc maintenant la note.
resolve-note-gone = La note avait disparu, sa copie est donc maintenant la note.
resolve-all-done = { $count ->
    [one] { $count } conflit résolu sans rien perdre.
   *[other] { $count } conflits résolus sans rien perdre.
    }
resolve-all-left = { $count ->
    [one] { $count } attend votre choix.
   *[other] { $count } attendent votre choix.
    }
resolve-undone = Les deux versions ont été remises.
resolve-kept-both = Les deux ont été gardées. L’autre version est maintenant une note à part.
resolve-kept-both-named = Les deux ont été gardées. L’autre version est maintenant la note { $name }.
resolve-kept = { $whose } a été gardée. L’autre est dans la Corbeille.
resolve-kept-parts = Les parties choisies ont été gardées. Les deux versions précédentes sont dans la Corbeille.
resolve-banner-copy = Voici { $whose }, gardée quand la note a changé sur deux appareils.
resolve-banner-note = Cette note a changé sur deux appareils, et les deux versions ont été gardées.
resolve-resolve = Résoudre
resolve-not-now = Pas maintenant
resolve-title = Deux versions de { $name }
resolve-line = Gardez une version, les deux, ou cochez les parties à garder de chacune.
resolve-keep-this = Garder celle-ci
resolve-keep-whose = Garder { $whose }
resolve-not-in-version = Absent de cette version
resolve-all-chosen = Chaque partie différente a un choix.
resolve-parts-differ = { $count ->
    [one] { $count } partie diffère. Cochez le côté à garder, ou les deux.
   *[other] { $count } parties diffèrent. Cochez pour chacune le côté à garder, ou les deux.
    }
resolve-parts-left = { $left } des { $count } parties différentes attendent encore un choix.
resolve-keep-parts = Garder les parties choisies
resolve-keep-parts-tip = Cochez d’abord un côté pour chaque partie différente.
resolve-keep-both = Garder les deux
resolve-keep-both-tip = Garde { $whose } comme une note à part.

## Journal blocks, links and the reading view.

journal-links-updated = { $count ->
    [one] { $count } lien vers ce titre mis à jour.
   *[other] { $count } liens vers ce titre mis à jour.
    }
journal-links-undone = Le titre et ses liens ont été remis.
msg-block-gone = Ce bloc n’est plus dans cette note.
msg-heading-gone = Ce titre n’est plus dans cette note.
msg-today-already = C’est déjà la note du jour.
msg-today-open-failed = Impossible d’ouvrir la note du jour.
msg-today-add-failed = Impossible de l’ajouter à la note du jour.
msg-migrated = Reporté à la note du jour.
bullet-links = { $count ->
    [one] { $count } lien
   *[other] { $count } liens
    }
link-block-gone = Ce bloc n’est plus dans { $note }.
link-heading-gone = Ce titre n’est plus dans { $note }.
drop-to-top = Déposez pour ajouter à la racine du coffre
drop-to-folder = Déposez pour ajouter à « { $folder } »
drop-add-failed = Impossible d’ajouter { $path } : { $error }
pasted-name = Collé { $stamp }
pasted-failed = Impossible d’enregistrer l’image collée : { $error }
read-open-link = Ouvrir { $name }
read-tag-tip = Afficher les notes avec cette étiquette
read-picture = Image : { $name }
read-copy-code = Copier le code
read-code-copied = Code copié
read-back = ‹ Retour
read-back-tip = Retour (Retour arrière)
read-empty = Cette note est vide.
read-no-note = Il n’y a pas de note « { $name } » dans ce coffre.
read-link-refused = Notes n’ouvre pas ce type de lien.
read-link-ask-title = Ouvrir ce lien dans une autre application ?
read-link-ask-open = Ouvrir
read-link-ask-always = Toujours ouvrir les liens { $kind }:
read-file-refused = Notes n’ouvre pas { $name }. Il est hors de ce coffre, ou l’ouvrir pourrait l’exécuter.
spell-looking = Recherche de suggestions…
spell-none = Aucune suggestion
spell-add = Ajouter au dictionnaire
spell-ignore = Ignorer
zen-leave = Quitter le mode zen
zen-leave-tip = F12 ou Esc
template-read-failed = Impossible de lire le modèle. Il a peut-être été déplacé ou supprimé.
template-new-failed = Impossible de créer la note. Vérifiez que vous pouvez écrire dans ce dossier. ({ $error })

## Share Note: a link anyone can read the note at, made by Burrow Bubble.

share-title = Partager la note
share-asking = Demande à Burrow Bubble…
share-not-paired = Cet ordinateur n’est plus associé à Burrow Bubble. Associez-le dans les Préférences.
share-by-link = Partager par lien
share-by-link-line = Toute personne ayant le lien peut la lire
share-here-only = Seul cet ordinateur peut ouvrir l’adresse de ce serveur
share-copy-link = Copier le lien
share-copied = Copié
share-expires = Le lien expire
share-never = Jamais
share-in-days = { $count ->
    [one] Dans { $count } jour
   *[other] Dans { $count } jours
    }
share-expires-on = Le { $date }, { $time }
share-new-link = Nouveau lien
share-new-link-tip = L’ancien lien cesse de fonctionner
share-done = Terminé

## The graph: notes as dots, links as lines between them.

graph-image = Graphe des notes et de leurs liens
graph-vault = Coffre
graph-this-note = Cette note
graph-one-link = 1 lien
graph-two-links = 2 liens
graph-close = Fermer le graphe (Esc)
graph-filters = Ce que montre le graphe
graph-tags = Étiquettes comme nœuds
graph-orphans = Notes sans liens
graph-templates = Modèles
graph-daily = Notes du jour
graph-folder-colors = Couleur par dossier
graph-find = Trouver une note
graph-none = Aucune note à montrer avec ces filtres
graph-open-page = Ouvrir sur la page du graphe
graph-no-links = Aucun lien pour l’instant

## The / menu: typing / in a note offers blocks to add, each with a short line under it.

slash-h1 = Titre 1
slash-h1-hint = Grand titre de section
slash-h2 = Titre 2
slash-h2-hint = Titre moyen
slash-h3 = Titre 3
slash-h3-hint = Petit titre
slash-bullet = Liste à puces
slash-bullet-hint = Une liste simple
slash-numbered = Liste numérotée
slash-numbered-hint = Une liste avec des numéros
slash-journal = Bloc de journal
slash-journal-hint = Des puces qui se replient, se déplacent et se lient
slash-todo = Tâche
slash-todo-hint = Une case à cocher
slash-super-todo = Super-tâche
slash-super-todo-hint = Une tâche avec une échéance et une priorité
slash-quote = Citation
slash-quote-hint = Mettre un passage à part
slash-code = Bloc de code
slash-code-hint = Du code, coloré selon son langage
slash-divider = Séparateur
slash-divider-hint = Une ligne en travers de la page
slash-link = Lien vers une note
slash-link-hint = Lier une autre note
slash-date = Date du jour
slash-date-hint = Insérer la date du jour
slash-paragraph = Paragraphe
slash-paragraph-hint = Plus de texte sous cette puce
slash-table = Tableau
slash-table-hint = Lignes et colonnes
cli-settings-failed = { $program } : impossible d’enregistrer les réglages : { $error }

## AI Tools in Preferences: what AI assistants can do in Rivet Notes. Each tool's name, then a
## line about it. A vault is a folder of notes.

tool-list_vaults = Lister les coffres
tool-list_vaults-about = Les coffres que Rivet Notes connaît, les plus récents d’abord, avec le dossier de chacun et son nombre de notes.
tool-search = Rechercher des notes
tool-search-about = Trouver des notes dans un coffre par des mots de leur titre, chemin ou texte, par étiquette, ou les deux.
tool-open_note = Lire une note
tool-open_note-about = Le Markdown d’une note tel qu’écrit, frontmatter compris, avec son titre, ses étiquettes et ses tâches (chacune avec son numéro de ligne).
tool-write_note = Écrire une note
tool-write_note-about = Créer une note, ou remplacer tout le texte d’une note, avec ce Markdown.
tool-tick_todo = Cocher ou décocher une tâche
tool-tick_todo-about = Marquer une tâche d’une note comme faite, ou comme non faite.

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page. Title Case.

action-new_note = Nouvelle note…
action-new_from_template = Nouvelle note depuis un modèle…
action-daily_note = Note du jour
action-new_folder = Créer un dossier…
action-rename = Renommer la note…
action-trash = Mettre la note à la Corbeille…
action-super_todo = En faire une super-tâche
action-insert_template = Insérer un modèle…
action-copy_block_link = Copier le lien du bloc
action-bold = Gras
action-italic = Italique
action-strikethrough = Barré
action-inline_code = Code en ligne
action-link = Lien
action-heading_1 = Titre 1
action-heading_2 = Titre 2
action-heading_3 = Titre 3
action-plain_text = Texte normal
action-bulleted_list = Liste à puces
action-numbered_list = Liste numérotée
action-todo_list = Liste de tâches
action-tick_todo = Cocher la tâche
action-quote = Citation
action-code_block = Bloc de code
action-journal_block = Bloc de journal
action-reading_view = Mode lecture
action-graph = Graphe
action-switch_panels = Échanger dossiers et étiquettes
action-peek = Peek
action-reload = Recharger le coffre

## The Keyboard page: group headings, and keys that can't be changed.

group-note = Note
group-format = Format
group-journal-blocks = Blocs de journal
group-reading-view = Mode lecture
key-back-forward = Précédent / suivant
keys-mouse-side-buttons = Boutons latéraux de la souris
key-close-the-reading-view = Fermer le mode lecture
key-back = Retour
key-scroll = Faire défiler
key-scroll-a-page = Défiler d’une page
key-top-bottom = Début / fin
key-indent-outdent-a-bullet = Augmenter / diminuer le retrait d’une puce
key-move-a-bullet-up-down = Monter / descendre une puce
key-fold-unfold-a-bullet = Replier / déplier une puce
key-select-a-bullet = Sélectionner une puce
keys-click-its-dot = Clic sur son point
key-select-the-bullet-above-below = Sélectionner la puce au-dessus / en dessous
key-open-the-selected-bullet-s-menu = Ouvrir le menu de la puce sélectionnée
keys-shift-f10-or-menu = Shift+F10 ou Menu
key-let-go-of-the-selected-bullet = Relâcher la puce sélectionnée
key-zoom-into-a-bullet = Zoomer sur une puce
keys-ctrl-click-its-dot = Ctrl+clic sur son point
key-zoom-into-out-of-a-bullet = Zoomer sur une puce / en sortir
key-zoom-out-one-level = Dézoomer d’un niveau
key-zoom-all-the-way-out = Dézoomer complètement
keys-ctrl-esc-or-shift-esc = Ctrl+Esc (ou Shift+Esc)
slash-blocks = Blocs
read-picture-shown = [image : { $name }]
resolve-keep-part = Garder cette partie de { $who }

## Putting a conflict copy away, when a file can't be changed. $name is a note's file name.

conflict-put-back-failed = Impossible de remettre { $name } : { $error }
conflict-trash-failed = Impossible de mettre { $name } à la Corbeille : { $error }
conflict-save-failed = Impossible d’enregistrer { $name } : { $error }
conflict-read-failed = Impossible de lire { $name } : { $error }
conflict-rename-failed = Impossible de renommer { $name } : { $error }
resolve-same-lines = { $count ->
    [one] { $count } ligne identique de plus
   *[other] { $count } lignes identiques de plus
    }
journal-copied-bullet-link = Lien vers cette puce copié.
journal-copied-heading-link = Lien vers ce titre copié.
journal-copied-block-link = Lien vers ce bloc copié.
