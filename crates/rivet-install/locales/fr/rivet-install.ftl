# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Progress while installing, under the app’s row. One line each.

stage-downloading-of = Téléchargement… { $got } sur { $total }
stage-downloading = Téléchargement…
stage-retrying = La connexion a été coupée. Nouvel essai ({ $attempt } sur { $of })…
stage-checking = Vérification du téléchargement…
stage-installing = Installation…
stage-rolling-back = Ça n’a pas marché. Remise en place de la version précédente…
stage-listing = Ajout à l’écran de connexion, qui demande votre mot de passe…
stage-installed = { $version } installée

## Another program has the app’s lock.

lock-busy-same = un autre { $program } est en train de l’installer ou de le retirer ; réessayez quand ce sera fini
lock-busy = { $program } est en train de l’installer ou de le retirer ; réessayez quand ce sera fini

## Errors while installing. Each is a clause after "Couldn’t install Rivet Files: " (lowercase, no period).

error-make-folder = impossible de créer { $path } : { $error }
error-lock-file = impossible de créer son fichier de verrou : { $error }
error-kept-at = elle est gardée en { $version }, donc rien n’a été installé
error-newer-installed = { $version }, plus récente, a été installée entre-temps, donc rien n’a été installé
error-needs-client = { $app } a besoin de { $program } { $version } ou plus récent pour s’installer : mettez d’abord { $program } à jour, puis réessayez
error-not-this-apps-release = cette version n’appartient pas à cette app
error-yanked = { $app } { $version } a été retirée à cause d’un problème. Choisissez une version plus récente.
error-no-download = { $release } n’a pas de téléchargement pour cet ordinateur ({ $os } { $arch }), donc rien n’a été installé
error-no-checksum = { $release } n’a pas de somme de contrôle pour vérifier le téléchargement, donc rien n’a été installé
error-no-installer = le téléchargement ne contient pas d’installateur (install.sh)
error-no-program-in-download = le téléchargement ne contient pas le programme { $program }
error-wrong-version = l’installation a eu lieu, mais le programme indique { $got } au lieu de { $want }
error-doesnt-start = l’installation a eu lieu, mais { $path } ne démarre pas
error-missing-libraries = { $app } a besoin de { $libraries }, qui { $count ->
    [one] n’est pas installée
   *[other] ne sont pas installées
} ici, donc rien n’a été installé. Installez-{ $count ->
    [one] la
   *[other] les
} avec les paquets de votre système, puis réessayez
error-put-program = impossible de placer le programme dans { $path } : { $error }
error-not-yours = vous ne pouvez pas modifier { $path }, donc rien n’a été installé. { $program } installe les apps pour vous seul, dans un dossier qui vous appartient
error-no-space = il n’y a pas assez d’espace libre dans { $path }, donc rien n’a été installé : il faut environ { $need } et { $free } sont libres
error-keep-download = impossible de conserver le téléchargement : { $error }
error-download-kept-stopping = le téléchargement s’arrête sans cesse ({ $reason }) ; réessayez plus tard, il reprendra là où il s’est arrêté
error-disk-filled = le disque s’est rempli pendant le téléchargement, donc rien n’a été installé : libérez de l’espace dans { $path } et réessayez
error-download-missing = le téléchargement manque dans la version publiée, donc rien n’a été installé
error-server-refused = le serveur a refusé le téléchargement ({ $code }), donc rien n’a été installé
error-bad-checksum-file = la somme de contrôle publiée avec n’est pas valide, donc rien n’a été installé
error-run-sha256sum = impossible d’exécuter sha256sum : { $error }
error-checksum-mismatch = le téléchargement ne correspond pas à sa somme de contrôle, donc rien n’a été installé. Il a peut-être été abîmé en route : réessayez
error-signature-missing = { $app } { $version } n’est pas signée, donc rien n’a été installé. Si elle vient de sortir, réessayez dans quelques minutes
error-signature-bad = la signature du téléchargement n’était pas valide, donc rien n’a été installé
error-install = impossible de l’installer : { $error }
error-start-installer = impossible de lancer son installateur : { $error }
error-installer-timeout = son installateur n’a pas fini en 5 minutes
error-disk-full = le disque est plein, donc l’installation a échoué
error-installer-failed = son installateur s’est arrêté sur une erreur
error-installer-failed-said = son installateur s’est arrêté sur une erreur ({ $line })
error-unpack = impossible de décompresser le téléchargement
error-unpack-full = impossible de décompresser le téléchargement : le disque est plein
error-unpack-said = impossible de décompresser le téléchargement : { $line }
error-session-files = impossible de mettre en place les fichiers de la session
error-session-files-full = impossible de mettre en place les fichiers de la session : le disque est plein
error-session-files-said = impossible de mettre en place les fichiers de la session : { $line }
error-backup-file = impossible de garder une copie de { $path } pour revenir en arrière, donc rien n’a été modifié : { $error }
error-backup = impossible de garder une copie : { $error }

## Why one try at a download stopped, shown inside error-download-kept-stopping’s parentheses.

retry-from-start = reprise depuis le début
retry-server-answered = le serveur a répondu { $code }
retry-wrong-size = { $got } reçus au lieu de { $total }

## After an install failed and the app was put back. $error is the error clause before it.

restore-nothing-left = { $error }. Rien n’est resté installé
restore-some-left = { $error }. Une partie est encore là ({ $detail })
restore-back = { $error }. { $app } est revenu tel qu’il était
restore-failed = { $error }. La remise en place de { $app } a échoué elle aussi ({ $detail }) : réinstallez-le
interrupted-note = L’installation de { $app } { $version } ne s’est pas terminée. Réinstallez-le pour corriger cela.

## Installing a compositor (Softcore), which also goes on the login screen.

error-unlisted = { $app } est installé, mais n’apparaîtra pas encore à la connexion : { $reason }
error-still-listed = { $app } est retiré, mais l’écran de connexion l’affiche encore : { $reason }
refusal-declined = le mot de passe n’a pas été saisi
refusal-cant-ask = rien ici ne peut demander votre mot de passe, alors exécutez { $command } dans un terminal
session-write = impossible d’écrire { $path } : { $error }
session-run = impossible d’exécuter { $program } : { $error }
session-folders = les dossiers du système n’ont pas pu être modifiés
session-folders-said = les dossiers du système n’ont pas pu être modifiés ({ $detail })
session-unchanged = le dossier de l’écran de connexion n’a pas changé comme prévu

## Joining names into a list: "libseat, libinput and libgbm". $rest is the names before the last, already joined with ", ".

list-and = { $rest } et { $last }

## The releases list from GitHub. Clauses after "Couldn’t check for updates: ".

version-edge = build edge { $commit } du { $day }
releases-garbled-why = la liste des versions était incompréhensible ({ $error })
releases-garbled = la liste des versions était incompréhensible
github-said = GitHub a répondu : { $message }
github-not-a-list = pas une liste
github-no-releases = GitHub n’a aucune version pour { $repo }
github-answered-said = GitHub a répondu { $status } : { $message }
github-answered = GitHub a répondu { $status } ; réessayez dans un moment
github-limit-minute = La limite de vérifications GitHub depuis cet ordinateur est atteinte pour l’instant ; réessayez dans une minute
github-limit-minutes = La limite de vérifications GitHub depuis cet ordinateur est atteinte pour l’instant ; réessayez dans { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}
github-limit-hour = La limite de vérifications GitHub depuis cet ordinateur est atteinte pour l’instant ; réessayez dans une heure
github-limit-hours = La limite de vérifications GitHub depuis cet ordinateur est atteinte pour l’instant ; réessayez dans { $count ->
    [one] { $count } heure
   *[other] { $count } heures
}
error-read-file = impossible de lire { $path } : { $error }

## A server couldn’t be reached. Clauses after "Couldn’t check for updates: " or "Couldn’t install Rivet Files: ".
## $server says which one: github (GitHub), catalog (the catalog of apps), download (the server downloads come from), or anything else, written out in $what.

curl-offline = impossible de joindre { $server ->
    [github] GitHub
    [catalog] le catalogue
    [download] le serveur de téléchargement
   *[other] { $what }
} : cet ordinateur semble hors ligne
curl-refused = impossible de se connecter { $server ->
    [github] à GitHub
    [catalog] au catalogue
    [download] au serveur de téléchargement
   *[other] à { $what }
} ; réessayez dans un moment
curl-slow = { $server ->
    [github] GitHub
    [catalog] le catalogue
    [download] le serveur de téléchargement
   *[other] { $what }
} a mis trop de temps à répondre ; réessayez dans un moment
curl-insecure = impossible d’établir une connexion sécurisée avec { $server ->
    [github] GitHub
    [catalog] le catalogue
    [download] le serveur de téléchargement
   *[other] { $what }
}
curl-failed = impossible de joindre { $server ->
    [github] GitHub
    [catalog] le catalogue
    [download] le serveur de téléchargement
   *[other] { $what }
}
curl-failed-said = impossible de joindre { $server ->
    [github] GitHub
    [catalog] le catalogue
    [download] le serveur de téléchargement
   *[other] { $what }
} ({ $detail })
no-curl = curl n’est pas installé, et { $program } en a besoin pour télécharger : installez curl
no-curl-run = impossible d’exécuter curl : { $error }

## How long ago the list was checked, after "Checked ".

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

## Where an app that Rivet Manager didn’t install came from, and why it’s left alone.

origin-flatpak = depuis Flatpak
origin-packages = depuis les paquets de votre système
origin-folder = dans { $folder }
left-alone-flatpak = elle vient de Flatpak, mettez-la donc à jour là-bas
left-alone-packages = elle vient des paquets de votre système, mettez-la donc à jour là-bas
left-alone-folder = elle a été installée dans { $folder } d’une autre façon, donc { $program } la laisse telle quelle
error-name-taken = { $path } est { $app } d’avant le renommage de son programme, donc rien n’a été installé. Mettez d’abord { $app } à jour, puis réessayez
error-start = impossible de la lancer : { $error }
error-remove = impossible de supprimer { $path } : { $error }
needs-client = Nécessite { $program } { $version } ou plus récent
withdrawn = { $version } a été retirée à cause d’un problème

## Settings files written by Rivet Manager and rivet-tui. Clauses after "Couldn’t save: ".

error-write = impossible d’écrire { $path } : { $error }
error-pin-lock = impossible de créer le verrou de { $path } : { $error }

## The catalog: the list of apps Rivet Manager and rivet-tui fetch. Shown by `rivet-tui catalog` and in errors.

catalog-fetched-made = téléchargé depuis { $url } (créé le { $made }, { $signed ->
    [yes] signé
   *[no] non signé
}), { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
catalog-fetched = téléchargé depuis { $url } ({ $signed ->
    [yes] signé
   *[no] non signé
}), { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
catalog-built-in = la copie intégrée à ce programme, { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
catalog-too-big = l’adresse du catalogue a envoyé plus qu’un catalogue
catalog-answered = l’adresse du catalogue a répondu { $status }
catalog-not-text = le catalogue n’est pas du texte
catalog-sig-unfetched = la signature du catalogue n’a pas pu être téléchargée (réponse { $status })
catalog-sig-bad = la signature du catalogue n’était pas valide, il n’a donc pas été utilisé
catalog-older = le catalogue proposé date du { $made }, avant celui conservé ici ({ $kept }), il n’a donc pas été utilisé
catalog-cant-keep = impossible de conserver le catalogue dans { $path }
catalog-newer = le catalogue est dans un format plus récent ({ $format }) que celui que lit { $program } ({ $reads })
catalog-garbled = le catalogue était incompréhensible ({ $detail })
catalog-update-note = Mettez { $program } à jour pour voir les dernières apps
catalog-new-blurb = Nouveau dans les apps Rivetsoft.

## The Doctor: what the installed apps do without on this computer. Rivet Manager’s Doctor page and `rivet-tui doctor`.
## Each finding has a name (a program, a library or a short label), one line on what it adds or what’s wrong, and a fix.

doctor-system-debian = Debian ou Ubuntu
doctor-after-ostree = Redémarrez l’ordinateur ensuite pour que les nouveaux paquets soient là.
doctor-install-with-manager = Installez { $what } avec le gestionnaire de paquets de votre système.
doctor-unknown-package = Rivet ne connaît pas de paquet { $system } pour { $what } : cherchez-le dans les logiciels de votre système.
doctor-base-about = Rien ne peut être téléchargé ni installé sans cela
doctor-path-what = { $folder } dans le PATH
doctor-path-here = Les apps se lancent par leur nom dans un terminal
doctor-path-missing = Les apps s’ouvrent depuis le lanceur, mais pas par leur nom dans un terminal
doctor-path-fix = Ajoutez { $folder } au PATH dans le fichier de démarrage de votre shell, puis ouvrez un nouveau terminal.
doctor-library-about = Les fenêtres des apps ne s’ouvrent pas sans cela
doctor-login-what = { $app } sur l’écran de connexion
doctor-running-what = Le { $app } en cours d’exécution
doctor-sign-out = Déconnectez-vous puis reconnectez-vous.
doctor-remove-package = Retirez le paquet qui a installé { $app } pour tout le monde pour vous connecter à celui-ci.
doctor-login-bypassed = L’écran de connexion lance une autre copie de { $app }, pas celle installée ici
doctor-login-listed = Vous pouvez choisir { $app } à la connexion
doctor-login-missing = L’écran de connexion n’affiche pas { $app }, vous ne pouvez donc pas vous y connecter
doctor-login-changed = L’écran de connexion affiche { $app }, mais ne peut pas le lancer en l’état
doctor-session-runs-other = Votre session { $app } lance { $program }, pas le { $ours } installé
doctor-session-runs-other-version = Votre session { $app } lance { $program } { $version }, pas le { $ours } installé
doctor-running-other = Cette session tourne avec { $program } { $version }, pas le { $installed } installé, jusqu’à votre prochaine connexion
doctor-picker-what = Rivet Files comme sélecteur de fichiers
doctor-picker-broken = Rivet Files est réglé comme fenêtre Ouvrir et Enregistrer, mais les autres apps ne peuvent pas le joindre
doctor-picker-here = Les autres apps ouvrent et enregistrent des fichiers avec Rivet Files
doctor-picker-fix = Réinstallez Rivet Files ou désactivez son sélecteur de fichiers.
doctor-tray-what = Une zone de notification
doctor-tray-here = L’icône de Rivet Manager s’y affiche
doctor-tray-missing = Rien sur ce bureau n’affiche d’icônes de notification, donc l’icône de Rivet Manager est cachée
doctor-tray-fix = Rivet Shell et KDE affichent les icônes de notification ; sous GNOME, c’est l’extension AppIndicator qui le fait.
doctor-cjk-what = Polices pour le chinois, le japonais et le coréen
doctor-cjk-here = Les apps affichent le texte en chinois, japonais et coréen
doctor-cjk-missing = Sans elles, le texte en chinois, japonais et coréen s’affiche en carrés vides
doctor-computer = Cet ordinateur
doctor-wont-start = { $app } ne démarre pas sans cela
doctor-install-package-with = Installez le paquet qui contient { $libraries } avec le gestionnaire de paquets de votre système.
doctor-launcher-what = Dans le lanceur d’apps
doctor-launcher-about = { $app } n’est pas dans votre lanceur d’apps
doctor-launcher-fix = Exécutez { $command }, ou réinstallez-la.
doctor-keyring = Un trousseau de clés

## What a missing program or library adds to an app: a short phrase with no period, beside the program’s name in the Doctor.
## Ids are doctor-gives-APP-PROGRAM.

doctor-gives-files-ffmpeg = Miniatures et aperçus des vidéos, et Convertir pour les images, la vidéo et l’audio
doctor-gives-files-7-zip = Créer des archives 7z, et ouvrir les rar, iso et autres archives
doctor-gives-files-zip = Créer des archives zip
doctor-gives-files-xz = Créer des archives tar.xz
doctor-gives-files-zstd = Créer des archives tar.zst
doctor-gives-edit-git = Le panneau Git : modifications, commits et branches
doctor-gives-ftp-sftp = Connexions SFTP
doctor-gives-ftp-secret-tool = Retenir les mots de passe des connexions
doctor-gives-ftp-a-keyring = Retenir les mots de passe des connexions
doctor-gives-snip-grim = Prendre la capture elle-même sous Sway, Hyprland, niri et Softcore
doctor-gives-snip-wl-clipboard = Une image copiée reste dans le presse-papiers après la fermeture de la fenêtre
doctor-gives-color-grim = Sa propre pipette avec loupe, sous Sway, Hyprland, niri et Softcore
doctor-gives-color-wl-clipboard = Copier les couleurs
doctor-gives-vice-7-zip = Ouvrir et créer des archives 7z, et ouvrir les rar, iso et autres archives
doctor-gives-vice-zip = Créer des archives zip et y ajouter des fichiers
doctor-gives-vice-xz = Créer des archives tar.xz
doctor-gives-vice-zstd = Créer des archives tar.zst
doctor-gives-cinema-libmpv = Lire quoi que ce soit : Rivet Cinema lit tout par elle
doctor-gives-cinema-ffmpeg = Images sur la barre de lecture
doctor-gives-calendar-curl = Calendriers abonnés et comptes en ligne
doctor-gives-calendar-secret-tool = Rester connecté aux calendriers en ligne
doctor-gives-calendar-a-keyring = Rester connecté aux calendriers en ligne
doctor-gives-longshot-libheif = Ouvrir les images HEIC et AVIF
doctor-gives-longshot-libjxl = Ouvrir les images JPEG XL
doctor-gives-longshot-wl-clipboard = Copier les images
doctor-gives-reader-pdfium = Ouvrir les PDF
doctor-gives-greeter-greetd = Afficher l’écran de connexion tout court
doctor-gives-greeter-cage = De quoi afficher l’écran de connexion : cage, Sway ou Softcore
doctor-gives-mail-curl = Se connecter aux comptes Google et Microsoft
doctor-gives-mail-secret-tool = Rester connecté à vos comptes
doctor-gives-mail-a-keyring = Rester connecté à vos comptes
doctor-gives-riveting-podman = Un ordinateur à soi pour chaque Rivet
doctor-gives-riveting-secret-tool = Retenir les clés d’API
doctor-gives-riveting-a-keyring = Retenir les clés d’API
doctor-gives-tui-git = Compiler les apps depuis les sources avec rivet-tui build
doctor-gives-shell-matugen = Les couleurs du bureau tirées de votre fond d’écran
doctor-gives-shell-playerctl = Les commandes de musique sur le panneau et l’écran de verrouillage
doctor-gives-shell-wireplumber = Le volume
doctor-gives-shell-pactl = Choisir les appareils audio dans les Réglages
doctor-gives-shell-pw-record = Le visualiseur de musique
doctor-gives-shell-brightnessctl = La luminosité de l’écran
doctor-gives-shell-networkmanager = Le Wi-Fi et les réglages réseau
doctor-gives-shell-bluez = Le Bluetooth
doctor-gives-shell-power-profiles-daemon = Les modes d’énergie

## A build from source (rivet-tui build) stopped because something isn’t installed. $command is the install command.

build-needs-compiler-command = La compilation nécessite un compilateur C : { $command }
build-needs-compiler = La compilation nécessite un compilateur C. Installez-le depuis les paquets de votre système.
build-needs-tool-command = La compilation nécessite { $tool } : { $command }
build-needs-tool = La compilation nécessite { $tool }. Installez-le depuis les paquets de votre système.
build-needs-files-command = La compilation nécessite les fichiers de développement de { $library } : { $command }
build-needs-files = La compilation nécessite les fichiers de développement de { $library }. Installez-les depuis les paquets de votre système.

## Building from source

stage-building = Compilation depuis les sources…
stage-building-of = Compilation… { $done } sur { $total }
stage-waiting = En attente d'une autre compilation…
stage-queued = En attente de son tour…
build-cancelled = la compilation a été annulée
build-needs-git = compiler depuis les sources demande git : installez-le, puis réessayez
build-needs-rust = compiler depuis les sources demande cargo, de Rust : installez-le depuis rustup.rs, puis réessayez
build-start = impossible de lancer la compilation : { $error }
build-no-source = impossible de récupérer les sources depuis { $url }
build-no-ref = { $reference } n'est ni une branche, ni une étiquette, ni un commit de { $repo }
build-failed = { $app } n'a pas pu être compilée depuis { $reference } ({ $commit })
build-session-files = la compilation a réussi, mais { $app } n'a pas pu mettre en place les fichiers de la session
build-busy = une autre compilation utilise les sources en ce moment ; réessayez quand elle sera finie
build-failed-above = { $app } n'a pas pu être compilée depuis { $reference } ({ $commit }) ; les lignes ci-dessus disent pourquoi
build-doesnt-start = la compilation a réussi, mais { $path } ne démarre pas
build-wrong-version = la compilation a réussi, mais le programme indique { $got } au lieu de { $want }
build-needs-newer-rust = compiler depuis les sources demande Rust { $version } ou plus récent : mettez-le à jour, puis réessayez

## System updates.

system-summary-size = { $count ->
    [one] 1 mise à jour, { $size } à télécharger
   *[other] { $count } mises à jour, { $size } à télécharger
}
system-summary = { $count ->
    [one] 1 mise à jour
   *[other] { $count } mises à jour
}
system-up-to-date = Le système est à jour.
system-step-keyring = Mise à jour du trousseau de clés d'abord…
system-step-packages = Mise à jour du système…
system-step-flatpak = Mise à jour des applications Flatpak…
system-reboot-ahead-kernel = Cette mise à jour apporte un nouveau noyau. Redémarrez quand elle est terminée.
system-reboot-ahead-core = Cette mise à jour change des éléments centraux du système. Redémarrez quand elle est terminée.
system-reboot-kernel = Redémarrez pour utiliser le nouveau noyau.
system-reboot-core = Redémarrez pour terminer la mise à jour.
system-snapshots = { $program } garde des instantanés ici. Si cette mise à jour se passe mal, revenez à l'un d'avant.
system-pacnew = { $count ->
    [one] Un fichier de réglages que vous avez modifié a une nouvelle version à côté de lui, à fusionner : { $files }
   *[other] { $count } fichiers de réglages que vous avez modifiés ont de nouvelles versions à côté d'eux, à fusionner : { $files }
}
system-locked-by = { $program } utilise le gestionnaire de paquets. Réessayez quand il a terminé.
system-lock-stale = Un gestionnaire de paquets a laissé son verrou. Si rien ne s'installe, exécutez { $command } dans un terminal, puis réessayez.
system-declined = Le mot de passe n'a pas été donné, donc rien n'a été mis à jour.
system-declined-partway = Seul le trousseau de clés a été mis à jour, car le second mot de passe n'a pas été donné. Exécutez { $command } dans un terminal pour terminer le reste.
system-cant-ask = { $program } ne peut pas demander votre mot de passe ici. Exécutez { $command } dans un terminal.
system-failed = La mise à jour s'est arrêtée : { $detail }. Exécutez { $command } dans un terminal pour la terminer.
system-failed-plain = La mise à jour s'est arrêtée. Exécutez { $command } dans un terminal pour voir pourquoi.
system-flatpak-failed = Les applications Flatpak n'ont pas été mises à jour : { $detail }
system-restart-failed = Impossible de redémarrer d'ici. Exécutez { $command } dans un terminal.
system-missing-program = { $program } n'est pas installé
system-no-repos = pacman ne liste aucun dépôt
system-download-failed = impossible de télécharger la liste des paquets de { $repo }
system-run = impossible d'exécuter { $program } : { $error }
system-run-failed = { $program } n'a pas dit pourquoi
error-no-program = impossible de trouver ce programme
