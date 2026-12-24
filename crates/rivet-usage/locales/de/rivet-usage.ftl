# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Trouble reading a plan

couldnt-reach = { $service } ist nicht erreichbar.
turned-the-login-down = { $service } hat die Anmeldung abgelehnt.
asks-to-wait = { $service } bittet um Geduld; gleich ein neuer Versuch.
answered-http = { $service } hat mit HTTP { $code } geantwortet.
couldnt-read-usage = Die Nutzung von { $service } konnte nicht gelesen werden.
showed-no-limits = { $service } hat keine Limits gezeigt.
claude-login-expired = Die Anmeldung bei Claude ist abgelaufen. Ein Start von Claude Code erneuert sie.
claude-no-usage-yet = Noch keine Nutzung: Schick Claude Code eine Nachricht.
claude-sign-in = Melde dich an, indem du claude in einem Terminal ausführst.
sign-in-with = Melde dich mit { $command } an.
set-key = Lege { $key } fest.
couldnt-read-openrouter-credits = Das Guthaben bei OpenRouter konnte nicht gelesen werden.
couldnt-read-deepseek-balance = Das Guthaben bei DeepSeek konnte nicht gelesen werden.
install-hermes = Installiere Hermes Agent.
couldnt-run-hermes = Hermes Agent konnte nicht ausgeführt werden.
hermes-too-long = Hermes Agent hat zu lange gebraucht. Neuer Versuch in 10 Minuten.
couldnt-read-hermes = Die Antwort von Hermes Agent konnte nicht gelesen werden.

## What a plan has

dollars-left-of = ${ $left } von ${ $total } übrig
balance-left = { $balance } übrig
not-enough-balance = Nicht genug Guthaben
last-7-days = Letzte 7 Tage
fact-sessions = Sitzungen
fact-messages = Nachrichten
fact-tool-calls = Werkzeugaufrufe
fact-tokens = Tokens
fact-active = Aktiv
fact-cost = Kosten

## Limits

limit-5-hour = 5 Std.
limit-weekly = Woche
limit-code-review = Code-Review
limit-billing-period = Abrechnungszeitraum
limit-credits = Guthaben
limit-weekly-model = Woche · { $model }
short-5-hour = 5 h
short-weekly = Wo.
short-code-review = Rev.
short-billing-period = Abr.
short-credits = Guth.

## When

until-now = jetzt
in-days = in { $days } Tagen
in-1-day-hours = in 1 Tag { $hours } h
in-hours-minutes = in { $hours } h { $minutes } min
in-minutes = in { $minutes } min
ago-now = gerade eben
minutes-ago = vor { $minutes } min
hours-ago = vor { $hours } h

## The 'rivet-shell ai' report
report-claude-missing = nicht gefunden
report-sessions = { $count ->
        [one] 1 Sitzung aktiv
       *[other] { $count } Sitzungen aktiv
    }
report-working = arbeitet gerade
report-read = gelesen { $when }
report-used = { $percent } % genutzt
report-resets = Reset { $when }
