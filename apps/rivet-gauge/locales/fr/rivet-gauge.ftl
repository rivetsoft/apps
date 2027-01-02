# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

help-title = Rivet Gauge : voyez ce qui occupe l’ordinateur, et arrêtez ce qui l’accapare
help-usage = Utilisation :
help-open = Ouvrir la fenêtre
help-screenshot = Dessiner la fenêtre avec des données d’exemple et l’enregistrer
help-desktop-entry = Ajouter Rivet Gauge au lanceur d’apps pour cet utilisateur
help-mcp = Servir ses outils aux assistants IA, sur l’entrée et la sortie standard
help-version = Afficher la version
help-pages =
    La fenêtre a quatre pages : Processus (les trier, les chercher, les arrêter, les mettre en
    pause ou changer leur priorité, en liste ou en arbre), Ressources (processeur, mémoire,
    disques, réseau et graphismes sur la dernière minute), Systèmes de fichiers (l’espace de chacun) et Apps au démarrage.
cli-added = { $path } ajouté
error-unknown-option = option inconnue { $option }
heading-this-computer = Cet ordinateur
section-processes = Processus
section-resources = Ressources
section-file-systems = Systèmes de fichiers
section-startup = Apps au démarrage
menu-file = Fichier
menu-edit = Édition
menu-view = Affichage
menu-process = Processus
menu-help = Aide
menu-priority = Priorité
priority-very-high = Très haute
priority-high = Haute
priority-normal = Normale
priority-low = Basse
priority-very-low = Très basse
tip-show-sidebar = Afficher la barre latérale
tip-hide-sidebar = Masquer la barre latérale
tip-menu = Menu
tip-end = Demander au processus choisi de s’arrêter
tip-tree = Afficher chaque processus sous celui qui l’a lancé
tip-properties = Les détails et fichiers ouverts du processus choisi
button-end-process = Arrêter le processus
find-a-process = Chercher un processus
mine = Les miens
every-users = Tous les utilisateurs
col-name = Nom
col-cpu = CPU
col-memory = Mémoire
col-disk = Disque
col-pid = PID
col-user = Utilisateur
name-paused = { $name } · En pause
row-described = { $cpu } de CPU, { $memory }
no-processes = Aucun processus à afficher
no-match = Aucun processus ne correspond à « { $query } »
ask-end = Arrêter « { $name } » ?
ask-end-yes = Arrêter le processus
ask-end-line = Ce qu’il n’a pas enregistré peut être perdu.
ask-force-quit = Forcer l’arrêt de « { $name } » ?
ask-force-quit-yes = Forcer l’arrêt
ask-force-quit-line = Il s’arrête tout de suite, sans rien enregistrer.
ask-end-tree = Arrêter « { $name } » et ses enfants ?
ask-end-tree-yes = Les arrêter
ask-end-tree-line = Chaque processus qu’il a lancé s’arrête aussi, et ce qu’ils n’ont pas enregistré peut être perdu.
done-asked-to-end = { $name } a été prié de s’arrêter
done-force-quit = Arrêt forcé de { $name }
done-ended-tree = { $count ->
    [one] { $name } a été prié de s’arrêter
   *[other] { $name } et { $count } processus sous lui ont été priés de s’arrêter
}
done-paused = { $name } en pause
done-continued = { $name } reprend
done-priority = Priorité de { $name } changée
problem-couldnt-reach = Impossible d’atteindre { $name }
problem-couldnt-raise = Impossible d’augmenter la priorité de { $name }
why-another-user = Il appartient à un autre utilisateur.
why-gone = Il s’est déjà arrêté.
why-raise = Augmenter une priorité demande un administrateur.
problem-startup = Impossible de changer { $name }
props-title = { $name }
props-process = Processus
props-command = Commande
props-app = App
props-flatpak = { $id } (Flatpak)
props-ids = ID du processus
props-ids-value = { $pid }, lancé par { $ppid }
props-state = État
props-cpu = Processeur
props-disk-value = { $read } lus, { $written } écrits
props-threads = Threads
props-nice = Valeur nice
props-running-for = En marche depuis
duration-hours = { $hours } h { $minutes } min
duration-minutes = { $minutes } min
props-open = { $count ->
    [one] 1 fichier ouvert
   *[other] { $count } fichiers ouverts
}
props-open-none = Rien de ce qu’il a ouvert ne peut être lu.
props-pipe = Tube
state-running = En marche
state-sleeping = Endormi
state-waiting = Attend un disque
state-paused = En pause
state-zombie = Arrêté, pas encore nettoyé
state-idle = Inactif
card-processor = Processeur
card-memory = Mémoire
card-disk = Activité des disques
card-network = Réseau
card-graphics = Graphismes
card-temperatures = Températures
card-battery = Batterie
cores = { $count ->
    [one] 1 cœur
   *[other] { $count } cœurs
}
cores-model = { $count ->
    [one] 1 cœur · { $model }
   *[other] { $count } cœurs · { $model }
}
core-tip = Cœur { $core } : { $share }
core-tip-mhz = Cœur { $core } : { $share } à { $mhz } GHz
load = Charge : { $one }, { $five }, { $fifteen }
size-of = { $used } sur { $total }
swap-of = Swap : { $used } sur { $total }
no-swap = Pas de swap
cant-read = Illisible ici
not-known = Inconnu
vram-of = { $name } · { $used } sur { $total } de mémoire vidéo
read = Lu
written = Écrit
received = Reçu
sent = Envoyé
graph-processor = Le processeur sur la dernière minute
graph-memory = Mémoire et swap sur la dernière minute
graph-disk = Activité des disques sur la dernière minute
graph-network = Le réseau sur la dernière minute
graph-graphics = Graphismes sur la dernière minute
battery-charging = En charge
battery-charging-watts = En charge à { $watts } W
battery-using-watts = Consomme { $watts } W
celsius = { $n } °C
rpm = { $n } tr/min
up-hours = Allumé depuis { $hours } h { $minutes } min
up-minutes = Allumé depuis { $minutes } min
percent = { $n } %
per-second = { $size }/s
no-file-systems = Aucun système de fichiers à afficher
free-of = { $free } libres sur { $total }
used-share = { $share } utilisé
card-startup = À l’ouverture de session
no-startup = Aucune app au démarrage
no-startup-line = Les apps que vous lancez à l’ouverture de session s’affichent ici.
page-general = Général
page-appearance = Apparence
page-tools = Outils IA
page-keyboard = Clavier
page-about = À propos
page-general-about = Le comportement de Rivet Gauge
page-appearance-about = Couleurs, style et taille du texte
page-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
page-keyboard-about = Les touches et ce qu’elles font
prefs-readings = Relevés
prefs-every = Relever toutes les
prefs-seconds = { $count ->
    [one] Seconde
   *[other] { $count } secondes
}
prefs-everyone = Afficher les processus de tous les utilisateurs
prefs-tree = Afficher les processus en arbre
prefs-ask-first = Demander avant d’arrêter un processus
prefs-window = Fenêtre
prefs-sidebar = Afficher la barre latérale
about-line = Montre ce qui occupe l’ordinateur, et arrête les programmes qui l’accaparent.
action-find = Chercher un processus
action-processes = Processus
action-resources = Ressources
action-file_systems = Systèmes de fichiers
action-startup = Apps au démarrage
action-tree = Afficher en arbre
action-everyone = Processus de tous les utilisateurs
action-refresh = Actualiser
action-sidebar = Afficher la barre latérale
action-end_process = Arrêter le processus
action-force_quit = Forcer l’arrêt
action-end_tree = Arrêter l’arborescence
action-pause = Mettre en pause
action-continue = Reprendre
action-properties = Propriétés
action-about = À propos de Rivet Gauge
group-process = Processus
group-help = Aide
key-close-preferences-or-a-dialog = Fermer les Préférences ou une boîte de dialogue
key-choose-the-process-above-or-below = Choisir le processus au-dessus ou en dessous
keys-up-down = Haut, Bas
