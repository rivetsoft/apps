# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The Plugins page in Preferences

installed = Installées
no-plugins = Pas encore d’extension pour { $app }
needs = Nécessite { $what }
tag-changes = Modifie
tag-reads = Lit
tag-network = Réseau
tag-no-sandbox = Sans bac à sable
no-sandbox-hint = Pas de bac à sable ici : installez bubblewrap, ou lancez-la sans
run-unsandboxed = Lancer sans bac à sable
plugins-go-in = Les extensions vont dans { $path }
newer-app = une version plus récente de cette application

## Problems running a plugin

plugin-off = Cette extension est désactivée
keeps-stopping = { $name } s’arrête sans cesse, elle est donc en pause pendant une minute
plugin-api-newer = { $name } a besoin d’une version plus récente de cette app
plugin-api-mismatch = { $name } ne fonctionne pas avec cette version de l’app
plugin-stopped = L’extension s’est arrêtée
plugin-too-long = { $seconds ->
    [one] L’extension a mis plus de { $seconds } seconde
   *[other] L’extension a mis plus de { $seconds } secondes
}
plugin-no-program = L’extension n’a pas de programme
plugin-failed = L’extension n’a pas pu faire cela
not-installed = { $program } n’est pas installé
cant-start = Impossible de lancer { $program } : { $error }
no-pipe = Impossible de communiquer avec l’extension

## Problems running a formatter

formatter-cant-start = Impossible de lancer le formateur
formatter-no-program = Le formateur n’a pas de programme
formatter-too-long = { $seconds ->
    [one] { $program } a mis plus de { $seconds } seconde
   *[other] { $program } a mis plus de { $seconds } secondes
}
cant-format = { $program } n’a pas pu formater ce fichier
formatter-said = { $program } : { $why }
not-text = { $program } a renvoyé quelque chose qui n’est pas du texte

## Installing plugins from the plugin list

revoked-hint = Désactivée par la liste des extensions : { $reason }
list-unreadable = la liste des extensions est illisible pour le moment
revoked-unreadable = la liste des extensions retirées est illisible pour le moment
cant-read = impossible de lire { $path } : { $error }
no-list = Impossible d’obtenir la liste des extensions. Vérifiez votre connexion et réessayez.
no-release = { $name } n’a pas de version pour cette version de { $app }.
no-release-apps = { $name } n’a pas encore de version pour les apps Rivetsoft.
not-matching = Le téléchargement ne correspond pas à la liste des extensions, rien n’a donc été installé. Réessayez plus tard.
not-a-source = { $source } n’est ni un fichier, ni un dossier, ni une adresse
download-failed = Le téléchargement a échoué. Vérifiez votre connexion et réessayez.
install-curl = Installez curl pour télécharger des extensions.
cant-run = impossible d’exécuter { $program } : { $error }
not-a-plugin = Ce fichier n’est pas une extension : il devrait s’agir d’un .tar.gz contenant un plugin.conf.
bad-id = « { $id } » ne peut pas être le nom du dossier d’une extension : utilisez des minuscules, des chiffres et des tirets.
no-conf = Ce dossier ne contient pas de plugin.conf.
needs-newer = { $name } nécessite une version plus récente de { $app }.
adds-nothing = Son plugin.conf n’ajoute rien aux apps, elle ne peut donc pas être installée.
link-outside = Cette extension contient un lien vers un emplacement hors de son propre dossier, elle n’a donc pas été installée.
not-a-file = Cette extension contient quelque chose qui n’est ni un fichier ni un dossier, elle n’a donc pas été installée.
cant-make = impossible de créer { $path } : { $error }
cant-replace = impossible de remplacer { $path } : { $error }
cant-place = impossible de placer l’extension dans { $path } : { $error }
cant-copy = impossible de copier { $path } : { $error }
cant-remove = impossible de supprimer { $path } : { $error }
not-here = aucune extension nommée { $id } n’est installée

## Get Plugins, the second tab of the Plugins page: the plugins in the list for this app

get-plugins = Obtenir des extensions
get-for = Extensions pour { $app }
getting-list = Récupération de la liste des extensions…
none-listed = Pas encore d’extension pour { $app } dans la liste
try-again = Réessayer
install = Installer
installing = Installation…
update-to = Mettre à jour vers { $version }
is-installed = Installée
tag-official = Officielle
get-by = Version { $version } par { $author }
get-also-for = Aussi pour { $apps }
get-source = Code source
couldnt-install = Impossible d’installer { $name } : { $why }
get-foot = Une extension installée reste désactivée jusqu’à ce que vous l’activiez dans Installées.
