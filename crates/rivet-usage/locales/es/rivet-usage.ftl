# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Trouble reading a plan

couldnt-reach = No se pudo contactar con { $service }.
turned-the-login-down = { $service } rechazó el inicio de sesión.
asks-to-wait = { $service } pide esperar; se reintentará pronto.
answered-http = { $service } respondió HTTP { $code }.
couldnt-read-usage = No se pudo leer el uso de { $service }.
showed-no-limits = { $service } no mostró ningún límite.
claude-login-expired = El inicio de sesión de Claude caducó. Al abrir Claude Code se renueva.
claude-no-usage-yet = Aún no hay uso: envía un mensaje a Claude Code.
claude-sign-in = Inicia sesión ejecutando claude en una terminal.
sign-in-with = Inicia sesión con { $command }.
set-key = Define { $key }.
couldnt-read-openrouter-credits = No se pudieron leer los créditos de OpenRouter.
couldnt-read-deepseek-balance = No se pudo leer el saldo de DeepSeek.
install-hermes = Instala Hermes Agent.
couldnt-run-hermes = No se pudo ejecutar Hermes Agent.
hermes-too-long = Hermes Agent tardó demasiado en responder. Se reintentará en 10 minutos.
couldnt-read-hermes = No se pudo leer lo que respondió Hermes Agent.

## What a plan has

dollars-left-of = Quedan ${ $left } de ${ $total }
balance-left = Quedan { $balance }
not-enough-balance = Saldo insuficiente
last-7-days = Últimos 7 días
fact-sessions = Sesiones
fact-messages = Mensajes
fact-tool-calls = Llamadas a herramientas
fact-tokens = Tokens
fact-active = Activo
fact-cost = Coste

## Limits

limit-5-hour = 5 h
limit-weekly = Semana
limit-code-review = Revisión de código
limit-billing-period = Periodo de facturación
limit-credits = Créditos
limit-weekly-model = Semana · { $model }
short-5-hour = 5h
short-weekly = sem
short-code-review = rev
short-billing-period = fact
short-credits = cr

## When

until-now = ahora
in-days = en { $days } días
in-1-day-hours = en 1 día { $hours } h
in-hours-minutes = en { $hours } h { $minutes } min
in-minutes = en { $minutes } min
ago-now = hace un momento
minutes-ago = hace { $minutes } min
hours-ago = hace { $hours } h

## The 'rivet-shell ai' report
report-claude-missing = no encontrado
report-sessions = { $count ->
        [one] 1 sesión activa
       *[other] { $count } sesiones activas
    }
report-working = trabajando ahora
report-read = leído { $when }
report-used = { $percent } % usado
report-resets = se restablece { $when }
