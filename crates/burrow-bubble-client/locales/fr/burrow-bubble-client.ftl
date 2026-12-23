# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## How long ago something happened. These follow "Synced" in last-synced.

ago-now = à l’instant
ago-minute = il y a une minute
ago-minutes = { $count ->
    [one] il y a { $count } minute
   *[other] il y a { $count } minutes
}
ago-hour = il y a une heure
ago-hours = { $count ->
    [one] il y a { $count } heure
   *[other] il y a { $count } heures
}
ago-yesterday = hier
ago-days = { $count ->
    [one] il y a { $count } jour
   *[other] il y a { $count } jours
}

## How an app’s sync is going: the popover’s heading, the icon’s tooltip and the lines under them

unreachable = Burrow Bubble est injoignable.
headline-synced = Synchronisé
headline-syncing = Synchronisation…
headline-waiting = { $count ->
    [one] { $count } modification en attente d’envoi
   *[other] { $count } modifications en attente d’envoi
}
headline-offline = Burrow Bubble injoignable
headline-conflicts = { $count ->
    [one] { $count } conflit à résoudre
   *[other] { $count } conflits à résoudre
}
headline-problem = Échec de la synchronisation
headline-off = La synchronisation est désactivée
tooltip = { $headline }. { $last }
last-synced = Synchronisé { $ago }.
last-never = Pas encore synchronisé.
off-line = Activez-la dans les Préférences Burrow Bubble.
off-line-for = Activez-la pour { $what } dans les Préférences Burrow Bubble.
offline-line = Burrow Bubble est injoignable. Les modifications faites ici seront envoyées à son retour.
waiting-line = { $count ->
    [one] { $count } modification en attente d’envoi.
   *[other] { $count } modifications en attente d’envoi.
}
conflicts-line = Modifié sur deux appareils, et les deux versions ont été gardées. Choisissez quoi garder.
line-off = La synchronisation est désactivée.
line-conflicts = { $count ->
    [one] { $count } conflit à résoudre.
   *[other] { $count } conflits à résoudre.
}

## The status icon’s popover

status-name = Burrow Bubble : { $status }
button-resolve = Résoudre
button-resolve-all = Tout résoudre
tip-resolve-all = Rien ne serait perdu dans aucun d’eux.
tip-resolve-some = { $count ->
    [one] Règle celui où rien ne serait perdu.
   *[other] Règle les { $count } où rien ne serait perdu.
}
button-sync-now = Synchroniser maintenant
button-preferences = Préférences Burrow Bubble…

## The Burrow Bubble page of Preferences

page-looking = Recherche…
section-server = Serveur
section-sync = Synchronisation
section-ai = Accès de l’IA
page-code-hint = Pour obtenir un code, ouvrez la page du serveur sur un appareil associé et choisissez Pair a Device, puis Computer.
paired-with = Associé à { $server }.
paired-with-as = Associé à { $server } sous le nom { $name }.
check-sync-settings = Synchroniser les paramètres
settings-hint = { $what } L’activer reprend les paramètres déjà présents sur le serveur.

## What an app syncs, in Rivet Manager’s list of apps

data-bookmarks-label = Synchroniser les signets
data-bookmarks-what = Vos signets et groupes, et la page d’accueil sur le serveur.
data-calendars-label = Synchroniser les calendriers
data-calendars-what = Les calendriers du compte Burrow Bubble dans Rivet Calendar.
data-vaults-label = Synchroniser les coffres
data-vaults-what = Chaque coffre dont l’interrupteur est activé dans les Préférences de Rivet Notes.

## Pairing this computer

field-server = Serveur
field-pairing-code = Code d’association
field-this-computer = Cet ordinateur
button-pairing = Association…
button-pair = Associer
error-not-paired = Cet ordinateur n’est associé à aucun serveur Burrow Bubble.
error-unknown-here = Le serveur à cette adresse ne connaît pas cet ordinateur : c’est donc un autre serveur. Vérifiez l’adresse.

## Changing the server’s address and forgetting it

address-plain = Cette adresse n’est pas chiffrée. L’app mobile et les notifications ont besoin d’une adresse https.
moved = Le serveur répond désormais à { $server }.
button-checking = Vérification…
button-use-new = Utiliser la nouvelle adresse
moved-done = Cet ordinateur utilise désormais { $server }. Chaque app prend la nouvelle adresse à sa prochaine synchronisation.
button-change-address-open = Changer d’adresse…
field-new-address = Nouvelle adresse
address-hint = Pour un serveur qui a déménagé : cet ordinateur reste associé, et rien n’est renvoyé.
button-change-address = Changer d’adresse
button-forget-this = Oublier ce serveur…
forget-title = Oublier ce serveur
forget-line = Cet ordinateur cesse de se synchroniser avec { $server }. Ce qui s’y trouve déjà reste, tout comme la copie du serveur.
button-forgetting = Oubli…
button-forget-server = Oublier le serveur
pair-again-offer = Pour utiliser ce serveur à la place, associez-lui cet ordinateur. Cet ordinateur cessera alors d’utiliser { $server }.
button-pair-again = Associer à nouveau à cette adresse
pair-again-hint = Pour obtenir un code, ouvrez { $server } sur un appareil qui lui est associé, puis Preferences, Devices et Pair a Device.

## Pairing another device from this computer

button-pair-device = Associer un appareil…
button-making-code = Création d’un code…
pair-kind = Associer :
kind-phone = Téléphone
kind-computer = Ordinateur
pair-kinds-hint = Un ordinateur peut associer et oublier des appareils ; un téléphone, non.
pair-code-hint = Sur le nouvel appareil, ouvrez { $server } et saisissez ce code. Il fonctionne une fois, pendant 2 minutes.
button-done = Terminé
error-no-code = Le serveur n’a pas donné de code. Réessayez.

## AI access

hidden-from-ai = Masqué pour l’IA
ai-allow = Autoriser les fournisseurs d’IA à accéder à mes données
ai-allow-hint = Vos Rivets et les agents d’IA que vous autorisez ne lisent que ce qui est activé ici.
ai-can-read = L’IA peut le lire
ai-memories = Vos Rivets lisent toujours leurs souvenirs ici. Les agents d’IA, jamais.
