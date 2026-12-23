# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The Plugins page in Preferences

installed = Installées
no-plugins = Pas encore d’extension pour { $app }
needs = Nécessite { $what }
tag-changes = Modifie
tag-reads = Lit
tag-network = Réseau
plugins-go-in = Les extensions vont dans { $path }
newer-app = une version plus récente de cette application

## Problems running a plugin

plugin-off = Cette extension est désactivée
keeps-stopping = { $name } s’arrête sans cesse, elle est donc en pause pendant une minute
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
