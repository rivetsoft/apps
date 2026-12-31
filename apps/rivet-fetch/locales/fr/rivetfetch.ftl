# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## rivetfetch --help and what it prints. Keep the options, NAME, FILE, LIST, WHEN, $1 to $9 and the settings lines as they are.

help =
    rivetfetch : cet ordinateur en un coup d’œil dans le terminal, à côté de Rivet, la mascotte

    Utilisation : rivetfetch [OPTIONS]

      -l, --logo NAME|FILE   L’image : mascot, none ou un fichier de logo
                             (les fichiers de logo de fastfetch marchent, avec $1 à $9 pour les couleurs)
      -m, --modules LIST     Quoi afficher et dans quel ordre, en liste séparée par des virgules
          --color WHEN       Colorer la sortie : auto, always ou never
          --pipe             Texte brut sans couleur, pour les scripts
          --list-modules     Lister les modules
          --list-logos       Lister les logos intégrés
      -h, --help             Afficher cette aide
      -V, --version          Afficher la version

    Réglages dans ~/.config/rivet-fetch/settings, un par ligne :
      logo=none
      modules=title,separator,os,kernel,uptime,memory,rivet
      color=auto

## What --list-modules says of each module, after its name. Lower case.

module-title = nom d’utilisateur et de la machine
module-separator = une ligne sous le titre
module-os = le nom et la version du système
module-host = le modèle de l’ordinateur
module-kernel = la version du noyau
module-uptime = depuis combien de temps l’ordinateur tourne
module-packages = paquets installés, par gestionnaire de paquets
module-shell = le shell dans lequel tourne rivetfetch
module-display = la taille et la fréquence de chaque écran
module-wm = le gestionnaire de fenêtres ou le bureau
module-theme = le thème GTK
module-icons = le thème d’icônes
module-font = la police de l’interface
module-cursor = le thème du curseur
module-terminal = le terminal dans lequel tourne rivetfetch
module-cpu = le processeur
module-gpu = les cartes graphiques
module-memory = la mémoire utilisée
module-swap = le swap utilisé
module-disk = l’espace utilisé sur le disque racine
module-battery = la charge de la batterie
module-locale = le réglage de langue
module-rivet = quelles apps Rivetsoft sont installées
module-rivet-memory = la mémoire utilisée par chaque app Rivetsoft ouverte
module-colors = les 16 couleurs du terminal
module-break = une ligne vide

## Errors. Sentences; keep the options and module names.

error-color = --color accepte auto, always ou never, pas « { $value } ».
error-needs-value = { $option } attend une valeur. Lancez rivetfetch --help pour les voir.
error-unknown = rivetfetch ne connaît pas « { $option } ». Lancez rivetfetch --help pour voir ce qu’il accepte.
error-no-module = rivetfetch n’a pas de module nommé { $names }. Lancez rivetfetch --list-modules pour les voir.
error-logo = Impossible de lire le logo { $path } : { $error }. Utilisez un fichier ou l’un de : { $names }.

## The labels down the side, before ": ". Keep them short; OS, CPU, GPU and WM are kept as they are in most languages.

key-os = OS
key-host = Hôte
key-kernel = Noyau
key-uptime = Allumé depuis
key-packages = Paquets
key-shell = Shell
key-display = Écran
key-display-named = Écran ({ $name })
key-wm = WM
key-theme = Thème
key-icons = Icônes
key-font = Police
key-cursor = Curseur
key-terminal = Terminal
key-cpu = CPU
key-gpu = GPU
key-memory = Mémoire
key-swap = Swap
key-disk = Disque ({ $path })
key-battery = Batterie
key-battery-named = Batterie ({ $model })
key-locale = Langue
key-rivet = Rivet
key-rivet-memory = Mémoire Rivet

## The values.

uptime-separator = {", "}
uptime-days = { $count ->
    [one] { $count } jour
   *[other] { $count } jours
}
uptime-hours = { $count ->
    [one] { $count } heure
   *[other] { $count } heures
}
uptime-minutes = { $count ->
    [one] { $count } min
   *[other] { $count } min
}
display-inches = { $size } en { $inches }"
display-builtin = Intégré
display-external = Externe
battery-charging = En charge
battery-discharging = En décharge
battery-ac = Sur secteur
shell-running = { $apps } (Shell lancé)
terminal-ssh = Session SSH
terminal-console = console
