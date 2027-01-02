# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Command line

help-title = Rivet Disk Jockey : s’occupe de vos disques et écrit des images sur des clés USB
help-usage = Utilisation :
help-open = Ouvrir la fenêtre
help-image = Ouvrir avec une image prête à écrire
help-device = Afficher un disque
help-screenshot = Dessiner la fenêtre avec des données d’exemple et l’enregistrer
help-desktop-entry = Ajouter Rivet Disk Jockey au lanceur d’applications de cet utilisateur
help-mcp = Proposer ses outils aux assistants IA sur l’entrée et la sortie standard
help-version = Afficher la version
cli-added = { $path } ajouté
error-unknown-option = option inconnue { $option }

## Menus, tooltips and keys

menu-file = Fichier
menu-edit = Édition
menu-view = Affichage
menu-help = Aide
action-open = Choisir une image…
action-sidebar = Afficher la barre latérale
action-about = À propos de Rivet Disk Jockey
tip-menu = Menu
tip-hide-sidebar = Masquer la barre latérale
tip-show-sidebar = Afficher la barre latérale
tip-reload = Relire les disques
close-preferences-or-a-dialog = Fermer les Préférences ou une boîte de dialogue

## Sidebar

sidebar-drives = Disques
sidebar-images = Images
empty-drives = Aucun disque trouvé
empty-drives-hint = Branchez-en un et il apparaîtra ici.

## A drive's page

card-drive = Disque
drive-model = Modèle
drive-size = Taille
drive-connection = Connexion
drive-device = Périphérique
drive-table = Table de partitions
drive-health = État
bus-card = Carte mémoire
bus-file = Fichier image
bus-internal = Interne
health-good = Bon
health-failing = Défaillant
health-celsius = { $n } °C
health-hours = { $count ->
    [one] { $count } heure de fonctionnement
   *[other] { $count } heures de fonctionnement
}
health-bad-sectors = { $count ->
    [one] { $count } secteur défectueux
   *[other] { $count } secteurs défectueux
}
needs-udisks = Modifier les disques demande UDisks, qui ne tourne pas.
button-eject = Éjecter
button-power-off = Éteindre
button-write-here = Écrire une image ici
button-format-drive = Formater le disque…

## Partitions

volume-whole = Disque entier
volume-numbered = Partition { $n }
volume-used = { $used } utilisés sur { $size }
volume-mounted = Montée sur { $path }
volume-unmounted = Non montée
volume-swap = Utilisée comme espace d’échange
fs-none = Aucun système de fichiers
fs-swap = Échange
fs-encrypted = Chiffrée
button-mount = Monter
button-unmount = Démonter
button-rename = Renommer…
button-check = Vérifier
button-format = Formater…

## Writing an image

write-title = Écrire une image
card-image = Image
card-target = Disque
button-choose-image = Choisir une image…
picker-title = Choisir une image
picker-images = Images disque
write-sha256 = SHA-256 (facultatif)
write-sha256-hint = Collez la somme de la page de téléchargement
write-sha256-wrong = Une somme SHA-256 compte 64 lettres et chiffres.
write-no-drive = Branchez une clé USB ou une carte mémoire.
write-verify = Vérifier le disque après l’écriture
button-write = Écrire…
phase-checking = Vérification de { $image }
phase-writing = Écriture de { $image } sur { $drive }
phase-verifying = Relecture de { $drive }
write-progress = { $percent } % · { $done } · { $speed }/s
button-stop = Arrêter
ended-done = { $drive } est prêt
ended-done-verified = { $image } a été écrite et relue sans erreur.
ended-done-written = { $image } a été écrite.
ended-failed = { $image } n’a pas été écrite
button-write-another = Écrire une autre

## Questions

confirm-write-title = Effacer { $drive } ({ $size }) ?
confirm-write-line = Tout son contenu sera remplacé par { $image }.
button-write-confirm = Écrire l’image
confirm-format-volume = Formater { $volume } sur { $drive } ({ $size }) ?
confirm-format-drive = Formater { $drive } ({ $size }) ?
confirm-format-line = Tout son contenu sera effacé.
button-format-confirm = Formater
field-name = Nom
rename-title = Renommer la partition
button-rename-confirm = Renommer
confirm-stop-title = Arrêter l’écriture ?
confirm-stop-line = Le disque restera à moitié écrit.
button-stop-confirm = Arrêter l’écriture
button-keep-writing = Continuer

## Status messages

doing-eject = Éjection de { $name }…
done-eject = { $name } peut être retiré
doing-power-off = Extinction de { $name }…
doing-mount = Montage de { $name }…
done-mount = Montée sur { $path }
doing-unmount = Démontage de { $name }…
done-unmount = { $name } démontée
doing-check = Vérification de { $name }…
done-check = { $name } ne contient aucune erreur
doing-format = Formatage de { $name }…
done-format = { $name } formaté
doing-rename = Renommage…
done-rename = Renommée

## What went wrong

fail-check = { $name } contient des erreurs
fail-gone = Le disque a changé ou a été débranché.
fail-dismissed = La fenêtre du mot de passe a été fermée.
fail-not-allowed = Vous n’êtes pas autorisé à modifier ce disque.
fail-busy = Le disque est utilisé. Fermez ce qui y est ouvert et réessayez.
fail-checksum = L’image ne correspond pas à la somme SHA-256, rien n’a donc été écrit.
fail-differs = La relecture diffère. Le disque est peut-être usé ou contrefait.
fail-too-big = L’image est plus grande que le disque.
fail-cancelled = Arrêté avant la fin.
fail-corrupt = L’image compressée est endommagée.
fail-packed = Décompressez d’abord ce fichier, puis choisissez l’image qu’il contient.
fail-image-on-target = L’image se trouve sur le disque que vous voulez écrire.
fail-io = Le disque ne répond plus. Il a peut-être été débranché, ou il est peut-être défaillant.
fail-changed = L’image a changé pendant l’écriture. Vérifiez que son téléchargement est terminé, puis écrivez-la à nouveau.
fail-stopped = Arrêté sans dire pourquoi.

## Why a drive is never erased

refusal-system = Ce disque fait tourner votre système, il est donc en lecture seule ici.
refusal-internal = Les disques internes ne sont jamais effacés ici.
refusal-optical = Les lecteurs optiques ne peuvent pas être écrits ici.
refusal-read-only = Le disque est en lecture seule.
refusal-empty = Il n’y a rien dans le lecteur.
refusal-in-use = Une partie du disque est déverrouillée ou utilisée par un autre volume.

## Preferences and About

prefs-general-about = Comment Rivet Disk Jockey se comporte
prefs-appearance-about = Le style, les couleurs et la taille du texte
prefs-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
prefs-keyboard-about = Les touches et ce qu’elles font
prefs-writing = Écriture d’images
prefs-window = Fenêtre
prefs-sidebar = Afficher la barre latérale
about-line = S’occupe de vos disques et écrit des images sur des clés USB.
tool-list_drives = Lister les disques
tool-list_drives-about = Les disques et partitions de l’ordinateur, avec tailles, systèmes de fichiers, points de montage et état.
