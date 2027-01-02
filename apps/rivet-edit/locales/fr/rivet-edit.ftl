# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-edit --help, and what it prints. Keep the commands, their options
## and FOLDER, FILE as they are.

help-title = Rivet Edit : un éditeur de code avec arborescence de fichiers, ouverture rapide et coloration syntaxique
help-usage = Utilisation :
help-open =
    Ouvre la fenêtre : FOLDER comme espace de travail, les FILEs en onglets
    (sans rien, le dernier dossier)
help-new-window = Une fenêtre vide (pas le dernier dossier)
help-desktop-entry = Ajoute Rivet Edit au lanceur d’applications (pour cet utilisateur)
help-shell-plugin = Fonctionne comme le plugin Edit de Rivet Shell (le shell le lance)
help-mcp =
    Fournit des fichiers texte aux assistants IA comme outils, par
    l’entrée et la sortie standard (MCP), sans fenêtre
help-help = Cette aide
help-version = La version
help-keys = Dans la fenêtre : Ctrl+P va à un fichier, Shift+Ctrl+P lance une commande, Ctrl+O ouvre un dossier.
cli-added = { $path } ajouté
cli-window-failed = rivet-edit : impossible d’ouvrir la fenêtre : { $error }
desktop-dev-launcher = une entrée du lanceur
error-no-program = impossible de trouver ce programme : { $error }
error-settings = impossible d’enregistrer les réglages : { $error }
error-write = impossible d’écrire { $path } : { $error }

## Keyboard actions: their names in the menus, the command list and the Keyboard page.
## Buttons and menu items are Title Case in English; … means the action asks for more first.

action-new_file = Nouveau fichier
action-open_folder = Ouvrir un dossier…
action-open_in_new_window = Ouvrir dans une nouvelle fenêtre…
action-open_file = Ouvrir un fichier…
action-save_as = Enregistrer sous…
action-search_folder = Rechercher dans le dossier
action-add_next_match = Ajouter l’occurrence suivante
action-every_match = Sélectionner toutes les occurrences
action-cursor_above = Ajouter un curseur au-dessus
action-cursor_below = Ajouter un curseur en dessous
action-move_lines_up = Monter les lignes
action-move_lines_down = Descendre les lignes
action-copy_lines_up = Copier les lignes au-dessus
action-copy_lines_down = Copier les lignes en dessous
action-delete_lines = Supprimer les lignes
action-select_line = Sélectionner la ligne
action-expand_selection = Étendre la sélection
action-shrink_selection = Réduire la sélection
action-comment = Commenter
action-indent = Indenter
action-outdent = Désindenter
action-line_below = Nouvelle ligne en dessous
action-line_above = Nouvelle ligne au-dessus
action-suggestions = Suggestions
action-go_to_definition = Aller à la définition
action-find_references = Trouver les références
action-rename_symbol = Renommer le symbole…
action-format_document = Formater le document
action-quick_fix = Correction rapide…
action-word_wrap = Retour à la ligne
action-line_numbers = Numéros de ligne
action-status_bar = Barre d’état
action-zoom_in = Code plus grand
action-zoom_out = Code plus petit
action-zoom_reset = Taille de code habituelle
action-fold = Replier
action-unfold = Déplier
action-fold_all = Tout replier
action-unfold_all = Tout déplier
action-quick_open = Aller à un fichier…
action-go_to_line = Aller à la ligne…
action-tab_1 = Aller à l’onglet 1
action-tab_2 = Aller à l’onglet 2
action-tab_3 = Aller à l’onglet 3
action-tab_4 = Aller à l’onglet 4
action-tab_5 = Aller à l’onglet 5
action-tab_6 = Aller à l’onglet 6
action-tab_7 = Aller à l’onglet 7
action-tab_8 = Aller à l’onglet 8
action-tab_9 = Aller à l’onglet 9
action-show_git = Afficher Git
action-commit = Commiter
action-stage_file = Indexer ce fichier
action-unstage_file = Désindexer ce fichier
action-next_change = Modification suivante
action-previous_change = Modification précédente
action-show_change = Afficher la modification
action-switch_branch = Changer de branche…
action-fetch = Fetch
action-pull = Pull
action-push = Push
action-publish_branch = Publier la branche
action-about = À propos de Rivet Edit
action-toggle_terminal = Terminal
action-new_terminal = Nouveau terminal
action-close_terminal = Fermer le terminal
action-terminal_copy = Copier
action-terminal_paste = Coller

## The Keyboard page's groups, and the rows on it that can't change.

group-find = Rechercher
group-cursors-and-lines = Curseurs et lignes
group-code = Code
group-git = Git
group-terminal = Terminal
group-vim-keys-when-on = Touches Vim (si activées)
key-another-cursor = Un autre curseur
keys-alt-click = Alt+clic
key-back-to-one-cursor = Revenir à un seul curseur
key-delete-to-the-line-s-start-end = Supprimer jusqu’au début / à la fin de la ligne
key-go-to-the-definition-of-the-word-you-click = Aller à la définition du mot cliqué
keys-ctrl-click = Ctrl+clic
key-commit-in-the-message = Commiter, dans le message
key-insert-append-new-line = Insérer / ajouter / nouvelle ligne
key-back-to-normal = Revenir en Normal
keys-esc-or-ctrl = Esc  ou  Ctrl+[
key-move = Se déplacer
key-to-a-character = Jusqu’à un caractère
key-delete-change-copy = Supprimer / modifier / copier
keys-d-c-y-a-motion-or-dd-cc-yy = d c y + un mouvement, ou dd cc yy
key-inside-around = À l’intérieur / autour
key-put-undo-redo = Coller / annuler / rétablir
key-half-a-page-down-up = Une demi-page vers le bas / le haut
key-repeat-the-last-change = Répéter la dernière modification
key-select = Sélectionner
key-fold-unfold-toggle = Replier, déplier, basculer
key-fold-all-unfold-all = Tout replier, tout déplier
key-search = Rechercher
key-definition-references-what-it-is = Définition, références, ce que c’est
key-save-close-a-line = Enregistrer, fermer, une ligne
key-replace = Remplacer

## The menus. Buttons and menu items are Title Case in English.

menu-file = Fichier
menu-open-recent = Ouvrir un récent
menu-nothing-yet = Rien pour l’instant
menu-edit = Édition
menu-view = Affichage
menu-go = Aller
menu-git = Git
menu-help = Aide

## The window: toolbar, sidebar, tabs and the status bar.

drop-to-open = Déposez pour ouvrir
toolbar-menu = Menu
toolbar-sidebar = Barre latérale
goto-file-in = Aller à un fichier dans { $workspace }…
goto-file = Aller à un fichier…
side-files = Fichiers
side-search = Rechercher
side-git = Git
side-git-changed = { $count ->
    [one] Git, { $count } modifié
   *[other] Git, { $count } modifiés
}
side-listing = Liste des fichiers…
side-files-cut = Les { $count } premiers fichiers sont affichés
side-space-below = Espace sous les fichiers
side-file-tip = Clic pour un aperçu · double-clic ou Ctrl+clic pour le garder ouvert
tab-not-saved = Pas encore enregistré
tab-preview = Un aperçu : double-cliquez pour le garder ouvert
editor-name = Éditeur
git-changed-lines = Lignes modifiées
status-branch = Branche Git { $branch }
status-branch-tip = Branche Git actuelle. Cliquez pour en changer.
status-problems-tip = Survolez un soulignement ondulé pour lire le problème
status-lang-detected = Détecté à partir du fichier. Cliquez pour changer.
status-lang-set = Choisi par vous. Cliquez pour changer.
status-indent-tip = Indentation de ce fichier. Cliquez pour changer.
status-line-col = Ln { $line }, Col { $col }
status-cursors = { $count } curseurs
status-cursors-tip = Esc revient à un seul curseur

## The start page, when no file is open.

start-go-to-file = Aller à un fichier
start-open-folder = Ouvrir un dossier
start-open-another-folder = Ouvrir un autre dossier
start-open-file = Ouvrir un fichier
start-new-file = Nouveau fichier
start-run-command = Lancer une commande
start-preferences = Préférences
start-workspace = { $count ->
    [one] { $workspace } · { $count } fichier
   *[other] { $workspace } · { $count } fichiers
}
start-line = Un éditeur de code léger

## Questions before something happens.

ask-save-title = Enregistrer les modifications de { $name } ?
ask-save-line = Vos modifications seront perdues si vous ne les enregistrez pas.
ask-save = Enregistrer
ask-dont-save = Ne pas enregistrer
ask-cancel = Annuler
ask-quit-title = Quitter sans enregistrer les modifications ?
ask-save-all = Tout enregistrer
ask-quit-anyway = Quitter quand même
ask-close-terminal-title = Fermer ce terminal pendant que { $what } est en cours ?
ask-close-terminal-line = Il sera arrêté.
ask-quit-running-title = Quitter pendant que { $what } est en cours ?
ask-quit-running-line = Tout ce qui tourne dans le terminal sera arrêté.
ask-replace-title = { $files ->
    [one] { $matches ->
        [one] Remplacer { $matches } occurrence dans { $files } fichier ?
       *[other] Remplacer { $matches } occurrences dans { $files } fichier ?
    }
   *[other] Remplacer { $matches } occurrences dans { $files } fichiers ?
}
ask-replace = Remplacer
ask-replace-line = Les fichiers ouverts changent dans leurs onglets ; les autres sont enregistrés tout de suite.
ask-new-file = Nouveau fichier
ask-create = Créer
ask-new-file-line = Dans { $folder }. Un chemin comme src/new.rs crée aussi ses dossiers.
ask-new-folder = Nouveau dossier
ask-new-folder-line = Dans { $folder }. Tapez a/b pour créer les deux.
ask-folder-name = Nom du dossier
ask-rename = Renommer
ask-rename-line = Un nouveau nom pour { $path }. Les onglets qui l’ont ouvert continuent de fonctionner.
ask-new-name = Nouveau nom
ask-rename-symbol-title = Renommer { $name }
ask-rename-symbol-line = Chaque usage trouvé par le serveur de langage change, une fois que vous les avez vus.
ask-edits = { $files ->
    [one] { $changes ->
        [one] { $changes } modification dans { $files } fichier.
       *[other] { $changes } modifications dans { $files } fichier.
    }
   *[other] { $changes } modifications dans { $files } fichiers.
}
ask-edits-opening = { $count ->
    [one] { $count } d’entre eux s’ouvre dans un nouvel onglet, non enregistré.
   *[other] { $count } d’entre eux s’ouvrent dans de nouveaux onglets, non enregistrés.
}
ask-discard-one-title = Abandonner les modifications de { $name } ?
ask-discard-one-line = Il revient à sa version indexée. C’est irréversible.
ask-discard-changes = Abandonner les modifications
ask-delete-untracked-title = Supprimer { $name } ?
ask-delete-untracked-line = Git ne le suit pas encore, il ne pourra donc pas être récupéré.
ask-delete-file = Supprimer le fichier
ask-discard-many-title = Abandonner les modifications de { $count } fichiers ?
ask-discard-many-line = Ils reviennent à leurs versions indexées. C’est irréversible.
ask-discard-mixed-line = { $untracked ->
    [one] { $tracked } reviennent à leurs versions indexées et { $untracked } nouveau fichier est supprimé.
   *[other] { $tracked } reviennent à leurs versions indexées et { $untracked } nouveaux fichiers sont supprimés.
}
ask-discard-all = Tout abandonner
ask-trash-title = Mettre { $name } à la corbeille ?
ask-trash-folder-line = Le dossier et tout son contenu. Vous pouvez le restaurer depuis la corbeille.
ask-trash-file-line = Vous pouvez le restaurer depuis la corbeille. Son onglet se ferme, sauf s’il a des modifications non enregistrées.
ask-trash = Mettre à la corbeille
msg-make-failed = Impossible de créer { $path } : { $error }

## Messages at the bottom of the window, and the file chooser's titles.

untitled = Sans titre
sync-sample = les réglages de cette app
chooser-open-file = Ouvrir un fichier
chooser-open-folder = Ouvrir un dossier
chooser-open-folder-new-window = Ouvrir un dossier dans une nouvelle fenêtre
chooser-save-as = Enregistrer sous
msg-no-folder = Le dossier { $path } n’existe pas
msg-open-failed = Impossible d’ouvrir { $path } : { $error }
msg-saved = { $name } enregistré
msg-save-failed = Impossible d’enregistrer { $path } : { $error }
msg-window-failed = Impossible d’ouvrir une fenêtre : { $error }
msg-changed-on-disk = { $name } a changé sur le disque. Enregistrer ici écrasera cette modification.

## The language server: the program that knows a language (rust-analyzer, pyright…) and gives
## suggestions, errors, renames and fixes. $lang is a language's name, $server a program's.

lsp-rename-needs-server = Pour renommer, ce fichier a besoin d’un serveur de langage
lsp-cant-rename = Le serveur de langage pour { $lang } ne sait pas renommer
lsp-cursor-on-name = Placez d’abord le curseur sur un nom
lsp-format-needs-server = Pour formater, ce fichier a besoin d’un serveur de langage ou d’un plugin de formatage
plugin-format-no-text = Le formateur n’a renvoyé aucun texte
plugin-format-file-changed = Le fichier a changé pendant le formatage. Réessayez.
plugin-format-already = Déjà formaté
plugin-format-done = Formaté
plugin-format-saved-without = Enregistré sans formatage. { $reason }
lsp-cant-format = Le serveur de langage pour { $lang } ne sait pas formater
lsp-fix-needs-server = Les corrections rapides demandent un serveur de langage pour ce fichier
lsp-no-fixes = Le serveur de langage pour { $lang } n’a pas de corrections rapides
lsp-fix-no-changes = { $fix } n’a rien à modifier
lsp-failed = Le serveur de langage n’a pas pu le faire
lsp-failed-said = Le serveur de langage n’a pas pu le faire : { $said }
lsp-nothing-to-rename = Rien à renommer pour { $name }
ask-rename-symbol-confirm = Renommer { $old } en { $new } ?
lsp-changed-formatting = Le fichier a changé pendant le formatage. Réessayez.
lsp-already-formatted = Déjà formaté
lsp-formatted = Formaté
lsp-no-fixes-here = Pas de correction rapide ici
lsp-changed-meantime = Le fichier a changé entre-temps. Réessayez.
lsp-changed-files = { $count } fichiers modifiés. Enregistrez-les pour garder les modifications.
lsp-ready = { $server } fournit les suggestions et les erreurs
lsp-starting = { $server } démarre
lsp-none = Pas de serveur de langage
lsp-failed-why = { $why }. Les suggestions viennent des mots du fichier lui-même.
lsp-install = Pour les suggestions et les erreurs en { $lang }, installez { $server }. En attendant, les suggestions viennent des mots du fichier lui-même.
sig-count = { $at } sur { $count }
diag-errors = { $count ->
    [one] { $count } erreur
   *[other] { $count } erreurs
}
diag-warnings = { $count ->
    [one] { $count } avertissement
   *[other] { $count } avertissements
}

## The code's right-click menu, and going to definitions and uses.

context-show-what = Afficher ce que c’est
context-cut = Couper
context-copy = Copier
context-paste = Coller
context-select-all = Tout sélectionner
context-search-folder-for = Rechercher « { $words } » dans le dossier
context-search-folder = Rechercher dans le dossier
msg-nothing-to-paste = Rien à coller
nav-definitions = Définitions de { $name }
nav-no-definition = Aucune définition trouvée pour { $name }
nav-uses = Usages de { $name }
nav-nothing-found = Rien trouvé pour { $name }
nav-looking = Recherche de { $name }…
nav-looking-uses = Recherche des usages de { $name }…
nav-no-server-searching = Pas de serveur de langage : recherche de { $name } dans le dossier
nav-nowhere-back = Rien où revenir
nav-nowhere-forward = Rien où avancer
nav-looking-folder = Recherche de { $name } dans le dossier…
nav-no-server = Aucun serveur de langage à interroger
nav-nothing-here = Rien à afficher ici
fold-fold = Replier
fold-unfold = Déplier

## Find in the file (Ctrl+F) and Search in the folder (the sidebar's Search tab).

find-hint = Rechercher
find-replace = Remplacer
find-previous = Précédent (Shift+Enter)
find-previous-keys = Précédent (Shift+Enter, { $keys })
find-next = Suivant (Enter)
find-next-keys = Suivant (Enter, { $keys })
find-match-case = Respecter la casse
find-whole-words = Mots entiers
find-regex = Expression régulière
find-not-valid = Non valide
find-no-results = Aucun résultat
find-at = { $at } sur { $count }
find-found = { $count } trouvés
find-close = Fermer (Esc)
find-replace-one-tip = Remplacer celle-ci et passer à la suivante (Enter)
find-replace-all = Tout remplacer
find-replaced = { $count } remplacés
search-replace-in-files = Remplacer dans les fichiers
search-hint = Rechercher
search-in-folder = Dans { $folder }/
search-every-folder = Rechercher dans tous les dossiers
search-every-folder-tip = Rechercher dans tous les dossiers
search-searching = Recherche…
search-type = Tapez pour rechercher dans tous les fichiers du dossier
search-open-folder = Ouvrez un dossier pour y rechercher
search-summary = { $more ->
    [1] { $files ->
        [one] { $count }+ résultats dans { $files } fichier
       *[other] { $count }+ résultats dans { $files } fichiers
    }
   *[0] { $count ->
        [one] { $count } résultat dans { $files } fichier
       *[other] { $files ->
            [one] { $count } résultats dans { $files } fichier
           *[other] { $count } résultats dans { $files } fichiers
        }
    }
}
search-hit = Ligne { $line } : { $text }
search-replaced-failed = { $count } remplacés ; impossible de modifier { $files }

## The file tree's right-click menu.

tree-open = Ouvrir
tree-new-file = Nouveau fichier…
tree-new-folder = Nouveau dossier…
tree-rename = Renommer…
tree-trash = Mettre à la corbeille…
tree-copy-path = Copier le chemin
tree-copy-relative-path = Copier le chemin relatif
tree-search-here = Rechercher dans ce dossier
tree-open-in-files = Ouvrir dans le gestionnaire de fichiers
tree-show-in-files = Afficher dans le gestionnaire de fichiers
tree-terminal = Ouvrir un terminal ici
terminal-hide = Masquer le terminal
terminal-a-program = un programme
tree-new-window = Ouvrir dans une nouvelle fenêtre
tree-collapse-all = Replier tous les dossiers
tree-reload = Recharger les fichiers
tree-would-copy = Copierait { $path }
tree-would-open = Ouvrirait { $path }
tree-would-open-workspace = Ouvrirait l’espace de travail
tree-files-failed = Impossible d’ouvrir le gestionnaire de fichiers : { $error }
tree-copied = { $text } copié
tree-no-slash = Un nom ne peut pas contenir de /
tree-taken = Il y a déjà un { $name } ici
tree-renamed = Renommé en { $name }
tree-rename-failed = Impossible de renommer : { $error }
tree-trashed = { $name } mis à la corbeille
tree-trashed-kept = { $name } mis à la corbeille. Les onglets avec des modifications non enregistrées restent ouverts.
tree-trash-failed = Impossible de le mettre à la corbeille : { $error }

## Vim keys, when they're on. Normal, Insert and the keys (i, v, V, :, d, w…) are Vim's own:
## keep the keys as they are.

vim-tip = Touches Vim : Esc pour Normal, i pour Insert, v ou V pour sélectionner, : pour les commandes
vim-cmd-hint = Enter l’exécute · Esc annule
vim-search-hint = Enter recherche · Esc annule
vim-wait-count = un nombre : maintenant un mouvement ou une commande
vim-wait-delete = supprimer : un mouvement (w, $, j…), iw, i( …, ou d pour la ligne
vim-wait-change = modifier : un mouvement, iw, i" …, ou c pour la ligne
vim-wait-copy = copier : un mouvement, iw, i( …, ou y pour la ligne
vim-wait-indent = indenter : un mouvement, ou > pour la ligne
vim-wait-outdent = désindenter : un mouvement, ou < pour la ligne
vim-wait-inside = à l’intérieur : w, ", ', (, {"{"}, [, <
vim-wait-around = autour : w, ", ', (, {"{"}, [, <
vim-wait-g = g : g pour le début, J pour joindre sans espace
vim-wait-find = jusqu’au prochain caractère tapé
vim-wait-replace = remplacer par le caractère tapé
vim-wait-z = z : z pour amener la ligne à l’écran
vim-wait-find-to = jusqu’au caractère tapé
vim-wait-cancel = Esc annule

## Git, in the status bar while it works, then what it did. $name is a file's name.

git-doing-init = Création d’un dépôt…
git-doing-stage = Indexation…
git-doing-unstage = Désindexation…
git-doing-discard = Abandon des modifications…
git-doing-commit = Commit en cours…
git-doing-undo-commit = Annulation du dernier commit…
git-doing-switch = Changement de branche…
git-doing-fetch = Fetch en cours…
git-doing-pull = Pull en cours…
git-doing-push = Push en cours…
git-doing-sync = Synchronisation…
git-did-init = Dépôt Git créé
git-did-stage = { $name } indexé
git-did-stage-files = { $count } fichiers indexés
git-did-unstage = { $name } désindexé
git-did-unstage-files = { $count } fichiers désindexés
git-did-stage-all = Toutes les modifications indexées
git-did-unstage-all = Tout désindexé
git-did-discard = Modifications de { $name } abandonnées
git-did-discard-files = Modifications de { $count } fichiers abandonnées
git-did-amend = Dernier commit modifié : { $message }
git-did-commit = Commit effectué : { $message }
git-did-undo-commit = Dernier commit annulé. Ses modifications sont indexées.
git-did-switch = Sur { $branch }
git-did-create-branch = Branche { $branch } créée, et vous y êtes
git-did-fetch = Fetch effectué
git-did-pull = Pull effectué
git-did-push = Push effectué
git-did-sync = Synchronisé

## The Git panel in the sidebar.

git-list-conflicts = MODIFICATIONS DE FUSION
git-list-staged = MODIFICATIONS INDEXÉES
git-list-changes = MODIFICATIONS
git-looking = Recherche d’un dépôt…
git-no-repo = Ce dossier n’est pas encore un dépôt Git.
git-init = Initialiser le dépôt
git-init-tip = Lance git init dans ce dossier
git-reading = Lecture de l’état…
git-branch-tip = Sur { $branch }, qui suit { $upstream }. Cliquez pour changer de branche.
git-branch-tip-local = Sur { $branch }, pas encore poussée vers un dépôt distant. Cliquez pour changer de branche.
git-working = En cours…
git-publish-tip = Publier : pousser cette branche vers le dépôt distant
git-sync-tip = Synchroniser : { $behind ->
        [0] pull
       *[other] pull { $behind }
    }, puis { $ahead ->
        [0] push
       *[other] push { $ahead }
    }
git-more = Autres commandes Git
git-fetch = Fetch
git-pull = Pull
git-push = Push
git-publish = Publier la branche
git-switch-branch = Changer de branche…
git-stage-all-changes = Indexer toutes les modifications
git-unstage-all = Tout désindexer
git-discard-all-changes = Abandonner toutes les modifications…
git-amend = Modifier le dernier commit
git-undo-commit = Annuler le dernier commit
git-message-amend = Message (laissez vide pour garder le précédent)
git-message = Message (Ctrl+Enter pour commiter sur { $branch })
git-commit = Commiter
git-commit-all = Tout commiter
git-resolve-first = Résolvez d’abord les conflits de fusion
git-commit-all-tip = Rien n’est indexé : toutes les modifications sont indexées, puis commitées
git-commit-tip = Commite ce qui est indexé (Ctrl+Enter dans le message)
git-no-changes = Aucune modification.
git-unstage-all-tip = Tout désindexer
git-stage-all-tip = Indexer toutes les modifications
git-discard-all-tip = Abandonner toutes les modifications…
git-resolve-all-tip = Tout marquer comme résolu (les indexe)
git-renamed-from = { $change } (depuis { $from })
git-unstage = Désindexer
git-stage = Indexer
git-resolve-tip = Marquer comme résolu (l’indexe)
git-delete-untracked-tip = Supprimer ce fichier non suivi…
git-discard-tip = Abandonner les modifications…
git-open-file = Ouvrir le fichier
git-delete-file = Supprimer le fichier…
git-discard-changes = Abandonner les modifications…
git-and-more = et { $count } de plus
git-is-deleted = { $path } est supprimé
git-nothing-to-commit = Il n’y a rien à commiter
git-write-message = Écrivez d’abord un message pour le commit
git-not-repo = Ce dossier n’est pas un dépôt Git
git-not-in-repo = Ce fichier n’est pas dans le dépôt Git du dossier
git-staged-saved = Le fichier enregistré a été indexé. Les modifications non enregistrées n’y sont pas.
git-no-changes-file = Aucune modification dans ce fichier
git-next-change = Modification suivante
git-previous-change = Modification précédente

## The change peek: one change in the gutter, opened to compare it with the staged lines.

git-hunk-added = { $count ->
        [one] { $count } nouvelle ligne
       *[other] { $count } nouvelles lignes
    }
git-hunk-deleted = { $count ->
        [one] { $count } ligne supprimée
       *[other] { $count } lignes supprimées
    }
git-hunk-changed = { $count ->
        [one] { $count } ligne modifiée
       *[other] { $count } lignes modifiées
    }
git-hunk-at = Modification { $at } sur { $count }
git-hunk-since-staged = { $what }, depuis l’indexation
git-revert = Rétablir
git-revert-tip = Rétablit les lignes indexées. Ctrl+Z annule cela.
git-stage-hunk-tip = Indexe seulement cette modification
git-did-stage-hunk = Modification indexée

## Preferences. The pages' names beside Appearance, AI Tools, Keyboard and About, which come
## from rivet-look.

page-editor = Éditeur
page-window = Fenêtre
page-appearance-about = Clair ou sombre, la couleur d’accent, la taille du texte et les icônes
page-editor-about = L’aspect du code, la saisie et l’indentation
page-window-about = Ce que montre la fenêtre, et vos dossiers récents
page-cloud-about = Votre Burrow, et ce qui s’y synchronise
page-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
page-plugins = Plugins
page-plugins-about = Ce que les plugins ajoutent à Rivet Edit, et lesquels sont activés
page-keyboard-about = Les touches et ce qu’elles font
about-line = Un éditeur de code léger pour dossiers et fichiers.
prefs-icons = Icônes
prefs-icon-theme = Thème d’icônes
prefs-icons-rivet = Celles de Rivet
prefs-icons-desktop = Thème d’icônes du bureau
prefs-file-icons = Fichiers et dossiers
prefs-file-icons-typed = Par type, en couleur
prefs-file-icons-theme = Du thème d’icônes
prefs-file-icons-hint = Par type donne à chaque sorte de fichier sa propre icône colorée, teintée vers votre couleur d’accent.
prefs-color-theme = Thème de couleurs
prefs-code-colors = Couleurs du code
prefs-code-colors-follow = Suivre les couleurs de l’app
prefs-code-colors-hint = Change seulement le code, pas les onglets ni la barre latérale.
prefs-text = Texte
prefs-font = Police
prefs-font-system = Système ({ $font })
prefs-size = Taille
prefs-line-height = Hauteur de ligne
prefs-line-height-tip = 1,00× est l’interligne propre à la police ; 1,50× ajoute une demi-ligne
prefs-formatting = Formatage
prefs-format-on-save = Formater à l’enregistrement
prefs-format-on-save-hint = Utilise un plugin de formatage pour le langage du fichier, depuis la page Plugins.
prefs-indentation = Indentation
prefs-detect-indent = Suivre l’indentation de chaque fichier
prefs-detect-indent-hint = Adapte tabulations ou espaces, et leur largeur, à chaque fichier ouvert.
prefs-indent-with = Sinon, indenter avec
prefs-spaces = Espaces
prefs-tabs = Tabulations
prefs-tab-size = Largeur de tabulation
prefs-suggestions = Suggestions et erreurs
prefs-autocomplete = Suggérer pendant la saisie
prefs-autocomplete-hint = Enter ou Tab insère une suggestion ; Esc ferme la liste.
prefs-autocomplete-hint-keys = Appuyez sur { $keys } pour des suggestions à tout moment. Enter ou Tab en insère une ; Esc ferme la liste.
prefs-lsp = Utiliser les serveurs de langage
prefs-lsp-hint = Souligne les erreurs et donne de meilleures suggestions avec le serveur installé de chaque langage.
prefs-keys = Touches
prefs-vim = Touches Vim
prefs-vim-hint = Modes Normal, Insert et Visual ; la page Clavier liste toutes les touches.
prefs-layout = Disposition
prefs-wrap = Renvoyer les longues lignes à la ligne
prefs-line-numbers = Numéros de ligne
prefs-show = Afficher
prefs-menubar = Barre de menus
prefs-menubar-hint = Désactivée, les menus passent dans le bouton de menu en haut à gauche.
prefs-menubar-hint-keys = Désactivée, les menus passent dans le bouton de menu en haut à gauche. { $keys } l’active ou la désactive.
prefs-sidebar = Barre latérale (fichiers, recherche et Git)
prefs-sidebar-hint = { $keys } l’affiche ou la masque.
prefs-statusbar = Barre d’état
prefs-recent = Dossiers et fichiers récents
prefs-recent-none = Aucun pour l’instant.
prefs-recent-count = { $count } affichés sur la page d’accueil.
prefs-recent-clear = Vider la liste
cloud-why = Associez cet ordinateur à votre Burrow pour garder les mêmes réglages d’Edit sur chaque ordinateur.
cloud-settings = Garde l’apparence, les polices et les touches d’Edit identiques sur chaque ordinateur associé.

## The quick panel (Ctrl+Shift+P): each command's group, then its name.

quick-group-file = Fichier
quick-new-file-in-the-workspace = Nouveau fichier dans l’espace de travail…
quick-new-window = Nouvelle fenêtre
quick-open-folder-by-path = Ouvrir un dossier par son chemin…
quick-open-file-by-path = Ouvrir un fichier par son chemin…
quick-close-tab = Fermer l’onglet
quick-group-go = Aller
quick-show-what-it-is-hover = Afficher ce que c’est (survol)
quick-back = Retour
quick-forward = Avancer
quick-group-edit = Édition
quick-group-view = Affichage
quick-menu-bar = Barre de menus
quick-group-theme = Thème
quick-follow-system = Suivre le système
quick-light = Clair
quick-dark = Sombre
quick-group-editor = Éditeur
quick-color-theme = Thème de couleurs…
quick-change-language = Changer de langage…
quick-vim-keys = Touches Vim
quick-format-on-save = Formater à l’enregistrement
quick-indentation = Indentation…
quick-convert-indentation-to-spaces = Convertir l’indentation en espaces
quick-convert-indentation-to-tabs = Convertir l’indentation en tabulations
quick-group-app = App
quick-group-workspace = Espace de travail
quick-group-plugin = Plugin
quick-group-git = Git
quick-sync-pull-then-push = Synchroniser (pull, puis push)
quick-group-recent = Récents
quick-group-language = Langage
quick-group-tab-key = Touche Tab
quick-group-width = Largeur
quick-group-remote = Distante
quick-group-branch = Branche
quick-group-new = Nouvelle
quick-open-recent = Ouvrir { $path }
quick-indent-now-tabs = L’indentation utilise maintenant des tabulations
quick-indent-now-spaces = L’indentation utilise maintenant des espaces
quick-indent-matches = L’indentation correspond déjà
quick-git-busy = Git travaille encore. Réessayez dans un instant.
quick-open-folder-first = Ouvrez d’abord un dossier
quick-open-folder-first-keys = Ouvrez d’abord un dossier ({ $keys })
quick-listing = Liste des fichiers du dossier…
quick-files-none = Aucun fichier correspondant
quick-files-hint = Aller à un fichier…
quick-commands-hint = Tapez une commande ou une option…
quick-commands-none = Aucune commande correspondante
quick-follow-app-colors = Suivre les couleurs de l’app
quick-themes-hint = Choisissez un thème de couleurs pour l’éditeur…
quick-themes-none = Aucun thème correspondant
quick-fixes-hint = Corrections rapides et refactorisations
quick-nothing-matches = Rien ne correspond
quick-lang-auto = Détection automatique ({ $language })
quick-lang-plain = Texte brut
quick-lang-hint = Afficher ce fichier comme…
quick-lang-none = Aucun langage correspondant
quick-indent-spaces = Indenter avec des espaces
quick-indent-tabs = Indenter avec des tabulations
quick-tab-size = Largeur de tabulation : { $width }
quick-spaces = Espaces : { $width }
quick-detect-tabs = Détecter à partir du fichier (tabulations)
quick-detect-spaces = Détecter à partir du fichier ({ $width } espaces)
quick-detect-none = Détecter à partir du fichier (pas encore indenté)
quick-indent-hint = Indentation de ce fichier…
quick-create-branch = Créer la branche « { $branch } » ici
quick-branches-reading = Lecture des branches…
quick-branches-none = Aucune branche correspondante. Tapez un nom pour en créer une.
quick-branches-hint = Passer à une branche, ou taper le nom d’une nouvelle…
quick-line = Ligne { $line }
quick-line-hint = Un numéro de ligne, de 1 à { $lines }…
quick-line-none = Tapez un nombre
quick-as-workspace = Comme espace de travail
quick-as-workspace-new-window = Comme espace de travail d’une nouvelle fenêtre
quick-browse-file = Un fichier à ouvrir… (tapez un chemin)
quick-browse-folder = Un dossier à ouvrir… (tapez un chemin)
quick-browse-folder-new-window = Un dossier à ouvrir dans une nouvelle fenêtre… (tapez un chemin)
quick-browse-none = Rien ne correspond ici

## The quick panel's key legend, as in "Up/Down choose · Enter open · Esc close". Each word
## follows its key and says what the key does; keep them short and lowercase.

legend-choose = choisir
legend-open = ouvrir
legend-close = fermer
legend-run = lancer
legend-preview = aperçu
legend-choose-one = choisir
legend-keep-current = garder l’actuel
legend-apply = appliquer
legend-go-there = y aller
legend-switch = changer
legend-go = aller
legend-fill-in = compléter
legend-open-or-go-in = ouvrir ou entrer

## How long ago a branch last changed, in the branch list.

ago-now = à l’instant
ago-minutes = { $count ->
        [one] il y a { $count } minute
       *[other] il y a { $count } minutes
    }
ago-hours = { $count ->
        [one] il y a { $count } heure
       *[other] il y a { $count } heures
    }
ago-days = { $count ->
        [one] il y a { $count } jour
       *[other] il y a { $count } jours
    }
ago-months = { $count ->
        [one] il y a { $count } mois
       *[other] il y a { $count } mois
    }
ago-years = { $count ->
        [one] il y a { $count } an
       *[other] il y a { $count } ans
    }

## A quick fix's kind, under its title. These follow the language server's own kinds.

fix-kind-quickfix = Correction rapide
fix-kind-extract = Extraire
fix-kind-inline = Intégrer
fix-kind-refactor = Refactoriser
fix-kind-organize-imports = Organiser les imports
fix-kind-source = Source

## AI Tools in Preferences: what AI assistants can do in Rivet Edit. Each tool's name, then a
## line about it.

tool-open_file = Ouvrir un fichier
tool-open_file-about = Le texte d’un fichier tel qu’il est sur le disque, chaque espace conservé, pour qu’une partie puisse être passée à edit_apply_edit.
tool-apply_edit = Appliquer une modification
tool-apply_edit-about = Remplace un texte exact dans un fichier et l’enregistre.
tool-save = Enregistrer un fichier
tool-save-about = Écrit un fichier entier avec ce texte, en créant ses dossiers.

## The start page's two column headings, written in capitals like the sidebar's.

start-heading = DÉMARRER
start-recent-heading = RÉCENTS

## Odds and ends: Find's broken pattern, the language names that are words, the shell plugin.

find-bad-pattern = expression non valide
lang-config = Configuration
lang-plain = Texte brut
lang-text = Texte
shell-no-recent-yet = Pas encore de dossier récent : ouvrez-en un dans Rivet Edit
shell-no-recent = Aucun dossier récent
shell-recent = { $count ->
        [one] { $count } dossier récent
       *[other] { $count } dossiers récents
    }

## Why a file can't be opened, after "Couldn't open NAME:". Lowercase, as they continue a line.

open-too-big-to-read = il dépasse 20 Mo
open-not-text = ce n’est pas un fichier texte
open-not-utf8 = ce n’est pas du texte UTF-8
open-too-big = il dépasse 8 Mo, plus que ce que Rivet Edit peut ouvrir pour l’instant
open-too-long = il a plus de 200 000 lignes, plus que ce que Rivet Edit peut ouvrir pour l’instant
trash-other-disk = il est sur un autre disque que la corbeille

## Vim keys: messages on the command line, as Vim says them.

vim-not-found = Motif introuvable : { $pattern }
vim-not-found-bare = Motif introuvable
vim-no-search = Pas de recherche précédente
vim-substitutions = { $count ->
        [one] { $count } substitution
       *[other] { $count } substitutions
    }
vim-not-command = Pas une commande de l’éditeur : { $command }
vim-bad-pattern = Motif non valide : { $pattern }

## A language server that couldn't help. $server is its program's name, as in rust-analyzer.

lsp-not-installed = { $server } n’est pas installé
lsp-start-failed = { $server } n’a pas pu démarrer : { $error }
lsp-stopped = { $server } s’est arrêté
lsp-couldnt-start = { $server } n’a pas pu démarrer
lsp-refused = { $server } a refusé de démarrer
