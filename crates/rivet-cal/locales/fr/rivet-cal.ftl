# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Days and dates in Rivet Calendar. $weekday and $month are names from rivet-i18n (weekday-long or -short, month-long or -short); $day is the day of the month, $year the year. English puts the day first here, as Calendar always has.

day-full = { $weekday } { $day } { $month } { $year }
day-long = { $weekday } { $day } { $month }
day-short = { $weekday } { $day } { $month }
day-month = { $day } { $month }
day-month-year = { $day } { $month } { $year }
month-year = { $month } { $year }
date-weekday = { $weekday } { $day } { $month }
date-weekday-year = { $weekday } { $day } { $month } { $year }
date-year = { $day } { $month } { $year }
list-separator = {", "}
list-and = { $rest } et { $last }

## When an event is, in its details.

span-all-day = { $date } · Toute la journée
span-at = { $date } · { $time }
span-days = { $from } – { $to }
span-date-time = { $date }, { $time }

## How an event repeats, in words: "Weekly on Thursday", "Every 2 weeks on Monday and Wednesday", "Monthly on the third Thursday", "Yearly on December 18, 10 times". $n is how many days, weeks, months or years apart (2 or more); $on is one of the on- messages below, or a weekday or a list of them.

repeat-custom = Se répète selon un rythme personnalisé
repeat-daily = Tous les jours
repeat-every-days = Tous les { $n } jours
repeat-weekdays = Tous les jours de semaine
repeat-weekly = Chaque semaine le { $on }
repeat-every-weeks-weekdays = Toutes les { $n } semaines en semaine
repeat-every-weeks = Toutes les { $n } semaines le { $on }
repeat-monthly = Chaque mois { $on }
repeat-every-months = Tous les { $n } mois { $on }
repeat-yearly = Chaque année { $on }
repeat-every-years = Tous les { $n } ans { $on }
repeat-times = { $count ->
    [one] { $head }, une fois
   *[other] { $head }, { $count } fois
}
repeat-until = { $head }, jusqu’au { $date }
nth = { $n ->
    [1] 1er
   *[other] { $n }
}
nth-last = dernier
nth-second-last = avant-dernier
nth-from-last = { $nth }e en partant de la fin
on-day = le { $nth }
on-last-day = le dernier jour
on-weekday = { $day ->
   *[other] le { $n ->
        [1] premier
        [2] deuxième
        [3] troisième
        [4] quatrième
        [5] cinquième
       *[other] { $nth }
    } { $weekday }
}
on-weekday-of = { $m ->
    [4] { $on } d’{ $month }
    [8] { $on } d’{ $month }
    [10] { $on } d’{ $month }
   *[other] { $on } de { $month }
}
on-last-day-of = { $m ->
    [4] le dernier jour d’{ $month }
    [8] le dernier jour d’{ $month }
    [10] le dernier jour d’{ $month }
   *[other] le dernier jour de { $month }
}
on-month-day =
    le { $day ->
        [1] 1er
       *[other] { $day }
    } { $month }

## Why a calendar couldn't sync, be added or be refreshed: shown in Rivet Calendar under the line that says it. Sentences. $error is the system's or the server's reason; $status a number the server answered with. Messages about signing in stay English for now: Calendar reads them to offer Sign In Again.

what-calendars = les calendriers
what-this-calendar = ce calendrier
server-forbidden = Le serveur ne laisse pas ce compte voir { $what }.
server-missing = Le serveur n’a pas { $what } à cette adresse.
server-silent = Le serveur n’a pas répondu.
server-answered = Le serveur a répondu { $status } quand on lui a demandé { $what }.
server-no-calendars = Le serveur n’a aucun calendrier pour ce compte.
server-refused-change = Le serveur n’a pas accepté une modification ({ $status }).
not-on-server = Ce calendrier n’est pas sur un serveur.
account-gone = Son compte n’existe plus : ajoutez-le à nouveau.
that-account-gone = Ce compte n’existe plus : ajoutez-le à nouveau.
syncing-already = Il est déjà en cours de synchronisation.
unpaired = Cet ordinateur n’est appairé à aucun serveur Burrow Bubble.
unpaired-any-more = Cet ordinateur n’est plus appairé à ce serveur Burrow Bubble. Appairez-le à nouveau pour synchroniser.
already-an-account = Ce serveur Burrow Bubble fait déjà partie de vos comptes.
sign-in-no-provider = Cette connexion n’a pas de fournisseur.
password-account = Ce compte se connecte avec un mot de passe, pas dans le navigateur.
google-apis-off = Google a refusé les calendriers : le projet du client doit activer Google Calendar API et CalDAV API.
google-answered = Google a répondu { $status } quand on lui a demandé les calendriers.
google-no-calendars = Google n’a aucun calendrier pour ce compte.
cant-save-account = Impossible d’enregistrer le compte : { $error }
cant-make-calendar = Impossible de créer le calendrier : { $error }
cant-save-calendar = Impossible d’enregistrer le calendrier : { $error }
synced-calendars = { $count ->
    [one] { $count } calendrier synchronisé.
   *[other] { $count } calendriers synchronisés.
}

login-refused = Le serveur n’a pas accepté le nom d’utilisateur et le mot de passe.
pairing-refused = Le serveur n’a pas accepté l’appairage de cet ordinateur. Appairez-le à nouveau pour synchroniser.
microsoft-sign-in-refused = Microsoft n’a pas accepté la connexion.
microsoft-event-refused = Microsoft n’a pas accepté le nouvel événement.
no-client-id = Cette version n’a pas d’ID client { $provider } : supprimez le compte et ajoutez-le à nouveau avec le vôtre.
password-missing = Son mot de passe n’est pas dans le trousseau : ajoutez le compte à nouveau.
password-missing-remove = Son mot de passe n’est pas dans le trousseau : supprimez le compte et ajoutez-le à nouveau.
not-signed-in = Il n’est pas connecté : supprimez le compte et ajoutez-le à nouveau.
feed-not-address = Ce n’est pas une adresse web : elle doit commencer par webcal:// ou https://.

## Subscribed calendars (feeds).

feed-needs-curl = Les flux sont lus avec curl, qui n’est pas installé. Installez curl pour vous abonner.
feed-silent = L’adresse n’a pas répondu.
feed-no-calendar = L’adresse n’a pas renvoyé de calendrier ({ $error }).
feed-not-calendar = L’adresse a répondu, mais pas avec un calendrier.
feed-not-subscription = Ce calendrier n’est pas un abonnement.
feed-refreshing-already = Il est déjà en cours d’actualisation.

## Microsoft (Outlook) calendars.

microsoft-forbidden = Microsoft ne laisse pas ce compte faire cela.
microsoft-silent = Microsoft n’a pas répondu.
microsoft-answered = Microsoft a répondu { $status } : { $message }
microsoft-answered-plain = Microsoft a répondu { $status }.
microsoft-no-calendar = Microsoft n’a plus ce calendrier.
microsoft-no-calendars = Microsoft n’a aucun calendrier pour ce compte.
outlook-cant-repeat = Outlook ne peut pas répéter un événement ainsi : changez sa répétition, ou créez-le dans un de vos propres calendriers.
event-no-start = Un événement ici n’a pas de début.

## Accounts, subscriptions and conflict copies.

added-already = { $account } est déjà ajouté.
no-client-id-add = Cette version n’a pas d’ID client { $provider } : utilisez le vôtre.
bubble-already-there = Un compte Burrow Bubble est déjà sur le serveur.
subscription-name = Abonnement
conflict-title = { $title } (conflit, { $device }, { $day })
conflict-untitled = Événement
conflict-device = cet ordinateur
