# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Trouble reading a plan

couldnt-reach = Impossible de joindre { $service }.
turned-the-login-down = { $service } a refusé la connexion.
asks-to-wait = { $service } demande de patienter ; nouvel essai bientôt.
answered-http = { $service } a répondu HTTP { $code }.
couldnt-read-usage = Impossible de lire l’utilisation de { $service }.
showed-no-limits = { $service } n’a indiqué aucune limite.
claude-login-expired = La connexion à Claude a expiré. Lancer Claude Code la renouvelle.
claude-no-usage-yet = Aucune utilisation pour l’instant : envoyez un message à Claude Code.
claude-sign-in = Connectez-vous en lançant claude dans un terminal.
sign-in-with = Connectez-vous avec { $command }.
set-key = Définissez { $key }.
couldnt-read-openrouter-credits = Impossible de lire les crédits OpenRouter.
couldnt-read-deepseek-balance = Impossible de lire le solde DeepSeek.
install-hermes = Installez Hermes Agent.
couldnt-run-hermes = Impossible de lancer Hermes Agent.
hermes-too-long = Hermes Agent a mis trop de temps à répondre. Nouvel essai dans 10 minutes.
couldnt-read-hermes = Impossible de lire la réponse de Hermes Agent.

## What a plan has

dollars-left-of = ${ $left } restants sur ${ $total }
balance-left = { $balance } restants
not-enough-balance = Solde insuffisant
last-7-days = 7 derniers jours
fact-sessions = Sessions
fact-messages = Messages
fact-tool-calls = Appels d’outils
fact-tokens = Jetons
fact-active = Actif
fact-cost = Coût

## Limits

limit-5-hour = 5 h
limit-weekly = Semaine
limit-code-review = Revue de code
limit-billing-period = Période de facturation
limit-credits = Crédits
limit-weekly-model = Semaine · { $model }
short-5-hour = 5 h
short-weekly = sem.
short-code-review = rev.
short-billing-period = fact.
short-credits = cr.

## When

until-now = maintenant
in-days = dans { $days } jours
in-1-day-hours = dans 1 jour { $hours } h
in-hours-minutes = dans { $hours } h { $minutes } min
in-minutes = dans { $minutes } min
ago-now = à l’instant
minutes-ago = il y a { $minutes } min
hours-ago = il y a { $hours } h

## The 'rivet-shell ai' report
report-claude-missing = introuvable
report-sessions = { $count ->
        [one] 1 session en cours
       *[other] { $count } sessions en cours
    }
report-working = en plein travail
report-read = lu { $when }
report-used = { $percent } % utilisés
report-resets = réinitialisation { $when }
