# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-calendar --help, and what it prints. Keep the commands, their options and the words in capitals (DAY, UID, URL, NAME…) as they are; the descriptions are lined up after them by the program. A description of several lines keeps its line breaks.

help-title = Rivet Calendar : vos événements par jour, semaine ou mois, depuis de simples dossiers ou des comptes en ligne
help-usage = Utilisation :
help-desktop-entry = Ajouter Rivet Calendar au lanceur d’apps (pour cet utilisateur)
help-help = Cette aide
help-version = La version
cli-added = { $path } ajouté
help-open = Ouvrir la fenêtre sur aujourd’hui
help-date = …sur ce jour
help-event = …avec cet événement ouvert
help-webcal = Ouvrir la fenêtre en proposant de s’abonner à ce flux
help-file = Ouvrir la fenêtre en demandant à quel calendrier ajouter ses événements
help-list = Afficher les événements des DAYS prochains jours (7 par défaut)
help-subscribe = S’abonner à un flux de calendrier (webcal:// ou https://)
help-refresh = Relire maintenant tous les flux abonnés
help-account-add = Ajouter un compte CalDAV (le mot de passe est lu sur l’entrée)
help-account-sign-in =
    Ajouter un compte Google ou Microsoft, avec connexion dans le
    navigateur ; avec votre propre ID client (le secret client
    Google est alors lu sur l’entrée)
help-accounts = Les comptes
help-account-remove = En supprimer un (ses calendriers ici vont à la Corbeille)
help-sync = Synchroniser maintenant tous les calendriers d’un serveur
help-reminders = Afficher les rappels des événements en notifications, sans fenêtre (la fenêtre le lance)
help-shell-plugin = Tourner comme le module Calendar de Rivet Shell (le shell le lance)
help-mcp =
    Proposer les calendriers aux assistants IA comme outils, par
    l’entrée et la sortie standard (MCP)
help-folders =
    Chaque calendrier est un dossier de fichiers .ics dans ~/.local/share/rivet-calendar (la structure
    utilisée par vdirsyncer et khal), avec son nom et sa couleur dans displayname et color.
    Les abonnements sont relus toutes les 6 heures tant que la fenêtre ou le module du panneau tourne.

## Errors on the command line, after "rivet-calendar: ". Clauses in lower case. $error is the system's reason.

error-no-program = programme introuvable : { $error }
error-settings = impossible d’enregistrer les réglages : { $error }
error-write = impossible d’écrire { $path } : { $error }
error-window = impossible d’ouvrir la fenêtre : { $error }

## What the commands print. Lines after "rivet-calendar: " are lower case.

cli-subscribe-what = s’abonner à quoi ? (rivet-calendar subscribe URL [NAME])
cli-subscribed = Abonné : { $path }
cli-client-secret = Secret client
cli-password-for = Mot de passe pour { $user }
cli-sign-in = Connectez-vous à { $provider } dans le navigateur qui s’ouvre.
cli-account-add-usage = account add URL USER [NAME] (le mot de passe est lu sur l’entrée)
cli-account-remove-usage = account remove ID (rivet-calendar account list)
cli-account-signed-in = { $id }  { $name } ({ $user } chez { $provider })
cli-account-own-client = { $id }  { $name } ({ $user } chez { $provider }, ID client personnel)
cli-account-password = { $id }  { $name } ({ $user } sur { $url })
cli-synced = { $down } reçus, { $up } envoyés, { $removed } supprimés
cli-merged = { $merged } modifiés à deux endroits et fusionnés, { $copies } gardés comme copies en conflit
cli-all-day = toute la journée

## Counts.

events-count = { $count ->
    [one] { $count } événement
   *[other] { $count } événements
}
calendars-count = { $count ->
    [one] { $count } calendrier
   *[other] { $count } calendriers
}
added-calendars = { $count ->
    [one] { $count } calendrier ajouté
   *[other] { $count } calendriers ajoutés
}
ago-now = à l’instant
ago-minutes = il y a { $count } min
ago-hours = il y a { $count } h
ago-days = { $count ->
    [one] il y a { $count } jour
   *[other] il y a { $count } jours
}

## Dates in the toolbar's title. $from and $to are days of the month (numbers), $month a month's name and $year the year. Days and months in full come from rivet-cal.

week-in-month = { $from }–{ $to } { $month } { $year }
week-in-month-short = { $from }–{ $to } { $month }
range = { $from } – { $to }

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Fichier
menu-edit = Édition
menu-view = Affichage
menu-help = Aide
menu-button = Menu
menu-accounts = Comptes
menu-add-account = Ajouter un compte…
menu-add-google = Ajouter un compte Google…
menu-add-microsoft = Ajouter un compte Microsoft…
menu-add-bubble = Ajouter un compte Burrow Bubble…

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-new_event = Nouvel événement
action-new_calendar = Nouveau calendrier…
action-subscribe = S’abonner à un flux…
action-import = Importer des événements…
action-sync = Synchroniser maintenant
action-today = Aujourd’hui
action-later = Plus tard
action-earlier = Plus tôt
action-view_day = Jour
action-view_week = Semaine
action-view_month = Mois
action-view_agenda = Agenda
action-about = À propos de Rivet Calendar
key-earlier-or-later = Plus tôt ou plus tard
key-move-between-days-in-the-month = Passer d’un jour à l’autre dans le mois
key-open-the-day-s-event-or-make-one = Ouvrir l’événement du jour, ou en créer un
key-close-the-event-or-a-dialog = Fermer l’événement ou une boîte de dialogue
key-delete-the-open-event = Supprimer l’événement ouvert
keys-left-right = Gauche / Droite
keys-arrows = Flèches
keys-delete = Suppr
keys-left = Gauche
keys-right = Droite

## The toolbar.

tip-hide-sidebar = Masquer la barre latérale
tip-show-sidebar = Afficher la barre latérale
tip-previous = Précédent
tip-next = Suivant
tip-view = Vue

## The sidebar: the month, the calendars, and how syncing went.

previous-month = Mois précédent
next-month = Mois suivant
calendars = Calendriers
tip-new-calendar = Nouveau calendrier ou abonnement
calendar-read-only-name = { $name } (lecture seule)
feed-tip =
    Abonné à { $url }
    Mis à jour { $when }
feed-not-yet = pas encore
synced-with = Synchronisé avec { $name }
item-rename = Renommer ou changer la couleur…
item-refresh = Actualiser maintenant
item-change-server = Changer l’adresse du serveur…
item-move-to-bubble = Déplacer vers Burrow Bubble…
item-remove-account = Supprimer le compte…
item-unsubscribe = Se désabonner…
item-trash = Mettre à la Corbeille…
refreshing = Actualisation de { $name }…
no-calendars = Pas encore de calendrier
no-calendars-line = Créez-en un avec +.
reading = Lecture de vos calendriers…
syncing = Synchronisation…
foot-dismiss = Cliquez pour fermer
foot-cant-sync = Échec de la synchronisation
foot-cant-sync-tip = Impossible de synchroniser { $names }. Cliquez pour réessayer.
foot-synced = Synchronisé { $ago }
foot-not-synced = Pas encore synchronisé
sync-what = vos calendriers

## The day, week, month and agenda views.

untitled = Événement sans titre
all-day = Toute la journée
all-day-event = Toute la journée, { $title }
times-to = { $from } à { $to }
month-cell-help = Les flèches passent d’un jour à l’autre, et Enter ouvre le premier événement.
more = { $count } de plus
more-on = { $count ->
    [one] { $count } événement de plus le { $day }
   *[other] { $count } événements de plus le { $day }
}
agenda-empty = Rien dans les { $days } jours à partir du { $day }
agenda-empty-line = Les événements que vous ajoutez s’affichent ici, jour par jour.
agenda-today = Aujourd’hui · { $day }
search-hint = Rechercher des événements
search-none = Aucun événement ne correspond à « { $query } »
search-none-line = La recherche porte sur les titres, les lieux, les notes et les invités.
search-upcoming = À venir
search-earlier = Passés
in-calendars = Dans { $names }

## The event editor.

editor-title = Événement
field-title = Titre
field-all-day = Toute la journée
field-starts = Début
field-ends = Fin
field-calendar = Calendrier
calendar-all-only = Pour déplacer la série dans un autre calendrier, choisissez « Tous ».
field-repeats = Répétition
field-remind = Rappel
remind-none = Aucun
remind-at-start = Au début
remind-minutes = { $n ->
    [one] { $n } minute avant
   *[other] { $n } minutes avant
}
remind-hours = { $n ->
    [one] { $n } heure avant
   *[other] { $n } heures avant
}
remind-days = { $n ->
    [one] { $n } jour avant
   *[other] { $n } jours avant
}
remind-on-the-day = Le jour même à { $time }
remind-day-before = La veille à { $time }
remind-custom = Personnalisé
field-place = Lieu
field-invite = Inviter
field-notes = Notes
field-start-date = Date de début
field-start-time = Heure de début
field-end-date = Date de fin
field-end-time = Heure de fin
optional = Facultatif
read-only-calendar = Calendrier en lecture seule
repeat-never = Ne se répète pas
repeat-daily = Tous les jours
repeat-weekly = Toutes les semaines
repeat-weekdays = Tous les jours de semaine
repeat-monthly = Tous les mois
repeat-yearly = Tous les ans
repeat-custom = Personnalisé
button-delete = Supprimer…
button-save = Enregistrer
button-cancel = Annuler
this-one = Celui-ci
every-one = Tous
this-or-every-tip = Modifier cette occurrence, ou toutes

## Why an event couldn't be saved. Sentences.

bad-start-date = La date de début n’est pas valide : écrivez-la comme 2026-11-24.
bad-end-date = La date de fin n’est pas valide : écrivez-la comme 2026-11-24.
ends-before-starts-date = Il se termine avant de commencer : choisissez une date de fin plus tardive.
bad-start-time = L’heure de début n’est pas valide : écrivez-la comme 9:30 ou 14:00.
bad-end-time = L’heure de fin n’est pas valide : écrivez-la comme 9:30 ou 14:00.
ends-before-starts = Il se termine avant de commencer : choisissez une fin plus tardive.
bad-email = « { $address } » n’est pas une adresse e-mail.
calendar-read-only = « { $name } » est en lecture seule : ses événements ne peuvent pas être modifiés ici.
all-read-only = Tous les calendriers ici sont en lecture seule. Créez-en un avec + à côté de Calendriers.
cant-save-event = Impossible d’enregistrer l’événement : { $error }
cant-delete-event = Impossible de supprimer l’événement : { $error }
cant-answer = Impossible d’enregistrer votre réponse : { $error }

## Deleting an event.

delete-ask = Supprimer cet événement ?
delete-titled-ask = Supprimer « { $title } » ?
delete-occurrence-ask = Supprimer cette occurrence de l’événement ?
delete-titled-occurrence-ask = Supprimer cette occurrence de « { $title } » ?
delete-occurrence-line = Les autres restent. Cette action est irréversible.
delete-line = Il est retiré du calendrier pour de bon.
delete-button = Supprimer l’événement

## An event's details.

answer-accepted = Accepté
answer-declined = Refusé
answer-maybe = Peut-être
answer-waiting = Pas de réponse
reply-going = Participer ?
reply-yes = Oui
reply-maybe = Peut-être
reply-no = Non
answers-accepted = { $count } acceptés
answers-declined = { $count } refusés
answers-maybe = { $count } peut-être
answers-waiting = { $count } sans réponse
guests = { $count ->
    [one] { $count } invité
   *[other] { $count } invités
}
guest-organizer = { $name } · Organisateur
guest-optional = { $name } · Facultatif
show-all = Afficher les { $count }
canceled = Annulé
join = Rejoindre { $service }
meeting = Réunion
copy-link = Copier le lien
link-copied = Lien copié
link-refused = Seuls les liens web, e-mail, téléphone et carte s’ouvrent depuis un événement.
call = Appeler
pin = Code { $pin }
joining-show = Afficher les infos de connexion
joining-hide = Masquer les infos de connexion
edit = Modifier

## Calendars and subscriptions.

first-calendar = Personnel
cal-edit-title = Calendrier
subscribe-title = S’abonner à un flux
new-calendar-title = Nouveau calendrier
feed-hint = adresse webcal:// ou https://
feed-address = Adresse du flux
name = Nom
name-feed-hint = Nom (celui du flux s’il est vide)
color-n = Couleur { $n }
subscribing = Abonnement…
subscribe = S’abonner
make-calendar = Créer le calendrier
subscribed = Abonné : { $events }
subscriptions-updated = Abonnements mis à jour
cant-save-calendar = Impossible d’enregistrer le calendrier : { $error }
cant-save-read-only = Impossible d’enregistrer le calendrier : le dossier est en lecture seule.
unsubscribe-ask = Se désabonner de « { $name } » ?
unsubscribe-line = Ses événements quittent votre calendrier. Abonnez-vous à nouveau pour les retrouver.
unsubscribe-button = Se désabonner
trash-ask = Mettre « { $name } » à la Corbeille ?
trash-line = Ses événements partent avec lui. Restaurez-le depuis la Corbeille pour les retrouver.
trash-button = Mettre à la Corbeille
cant-trash = Impossible de mettre « { $name } » à la Corbeille : { $error }

## Adding events from a file.

picker-import = Importer des événements
drop-add = Déposez pour ajouter des événements
not-calendar-file = { $file } n’est pas un fichier de calendrier.
no-events-in = { $file } ne contient aucun événement.
cant-open-file = Impossible d’ouvrir { $file } : { $error }.
import-all-read-only = Tous les calendriers ici sont en lecture seule. Créez-en un avec + à côté de Calendriers, puis rouvrez le fichier.
import-ask = Ajouter { $events } depuis { $file } ?
import-button = Ajouter les événements
import-line = Un événement déjà présent dans ce calendrier est remplacé par celui du fichier.
into = Dans
added-events = Ajouté : { $events }
cant-add-events = Impossible d’ajouter les événements : { $error }

## Accounts and syncing.

removed = Supprimés : { $names }
synced = Synchronisé
synced-copies = { $count ->
    [one] Synchronisé. 1 événement a changé à deux endroits : la version de cet ordinateur est gardée en copie.
   *[other] Synchronisé. { $count } événements ont changé à deux endroits : les versions de cet ordinateur sont gardées en copie.
}
sign-in-finish = Terminez la connexion dans votre navigateur.
signed-in = Connecté
sign-in-failed = Calendar n’a pas pu se connecter. Réessayez.
fix-sign-in = Se reconnecter
fix-retry = Réessayer
fix-stop = Arrêter
notice-no-client = Cette copie de Calendar ne peut pas se connecter à { $provider }. Supprimez le compte et ajoutez-le à nouveau avec votre propre ID client.
notice-sign-in = { $count ->
    [one] { $provider } n’a pas accepté la connexion de Calendar. Reconnectez-vous pour garder ce calendrier à jour.
   *[other] { $provider } n’a pas accepté la connexion de Calendar, donc { $count } calendriers n’ont pas pu se synchroniser. Reconnectez-vous pour les garder à jour.
}
notice-password = Calendar n’a pas pu se connecter avec le mot de passe de ce compte. Supprimez le compte et ajoutez-le à nouveau.
notice-retry = { $count ->
    [one] { $count } calendrier n’a pas pu se synchroniser. Calendar réessaie dans 5 minutes.
   *[other] { $count } calendriers n’ont pas pu se synchroniser. Calendar réessaie dans 5 minutes.
}
adding-account = Ajout du compte…
waiting-browser = En attente du navigateur…
adding-bubble = Ajout de Burrow Bubble…
moving-to-bubble = Déplacement vers Burrow Bubble…
bubble-add-title = Ajouter un compte Burrow Bubble
bubble-syncs = Rivet Calendar synchronise dans les deux sens les calendriers de { $server }.
bubble-app-password = Les téléphones et les autres apps de calendrier utilisent un mot de passe d’app, créé sur la page du serveur.
adding = Ajout…
add-account = Ajouter le compte
server-address-title = Adresse du serveur
paired-with = Appairé avec { $url }
not-paired = Cet ordinateur n’est appairé à aucun serveur Burrow Bubble.
remove-ask = Supprimer « { $name } » ?
remove-button = Supprimer le compte
remove-line = Ses calendriers ici vont à la Corbeille. Sur le serveur, ils restent tels quels.
cant-remove = Impossible de supprimer « { $name } » : { $error }
move-ask = Déplacer « { $name } » vers Burrow Bubble ?
move-button = Déplacer le compte
move-line = Il se synchronise depuis le serveur, même quand Rivet Calendar n’est pas ouvert, et quitte cet ordinateur.
keep-here = Le garder ici
pair-button = Appairer…
pair-first = Appairez d’abord cet ordinateur avec un serveur Burrow Bubble.
now-syncs = « { $name } » se synchronise maintenant depuis Burrow Bubble.

## Preferences.

page-accounts = Comptes
prefs-general-about = Comment le calendrier affiche les jours et les heures
prefs-appearance-about = Le style, les couleurs et la taille du texte
prefs-accounts-about = Les calendriers en ligne tenus à jour avec cet ordinateur
prefs-cloud-about = Votre Burrow, et ce qui s’y synchronise
prefs-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
prefs-keyboard-about = Les touches et ce qu’elles font
about-line = Un calendrier rangé dans de simples dossiers .ics.
days-and-times = Jours et heures
weeks-start-on = Les semaines commencent le
times = Heures
show-sidebar = Afficher la barre latérale
show-menu-bar = Afficher la barre de menus
reminders = Rappels
show-reminders = Afficher les rappels
show-reminders-hint = Ils s’affichent en notifications, même quand Calendrier est fermé.
reminder-open = Ouvrir
reminder-snooze = Rappeler dans 10 minutes
reminder-dismiss = Ignorer
your-accounts = Vos comptes
no-accounts = Pas encore de compte. Ajoutez-en un ci-dessous pour synchroniser ses calendriers.
user-at = { $user } sur { $server }
remove = Supprimer…
remove-named = Supprimer { $name }
add-an-account = Ajouter un compte
add-account-button = Ajouter un compte…
add-bubble-button = Burrow Bubble…
add-bubble-named = Ajouter un compte Burrow Bubble
accounts-hint = Un compte ajouté une fois, ici ou dans une autre app Rivetsoft, est disponible dans les apps Rivetsoft.
cloud-why = Appairez cet ordinateur avec votre Burrow pour garder vos calendriers identiques sur chaque appareil.
cloud-not-added = Les calendriers du serveur ne sont pas encore dans Calendar.
cloud-add = Ajouter ses calendriers
cloud-add-hint = Calendar les ajoute et les synchronise dans les deux sens. Vos autres calendriers restent tels quels.
cloud-switch-hint = Tous les calendriers du compte Burrow Bubble. Vos autres comptes continuent à se synchroniser.

## Its tools for AI assistants, as the AI Tools page shows them.

tool-list_events = Lister les événements
tool-list_events-about = Les événements à partir d’un jour, les plus proches d’abord, un événement répété une fois par occurrence, et les calendriers existants.
tool-add_event = Ajouter un événement
tool-add_event-about = Créer un événement.
tool-change_event = Modifier un événement
tool-change_event-about = Modifie ce qui est donné d’un événement, par son uid de calendar_list_events ; le reste ne change pas.
