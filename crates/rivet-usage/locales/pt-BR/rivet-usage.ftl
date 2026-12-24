# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Trouble reading a plan

couldnt-reach = Não foi possível acessar { $service }.
turned-the-login-down = { $service } recusou o login.
asks-to-wait = { $service } pediu para esperar; tentando novamente em breve.
answered-http = { $service } respondeu HTTP { $code }.
couldnt-read-usage = Não foi possível ler o uso de { $service }.
showed-no-limits = { $service } não mostrou limites.
claude-login-expired = O login do Claude expirou. Iniciar o Claude Code o renova.
claude-no-usage-yet = Nenhum uso ainda: envie uma mensagem ao Claude Code.
claude-sign-in = Entre executando claude em um terminal.
sign-in-with = Entre com { $command }.
set-key = Defina { $key }.
couldnt-read-openrouter-credits = Não foi possível ler os créditos do OpenRouter.
couldnt-read-deepseek-balance = Não foi possível ler o saldo do DeepSeek.
install-hermes = Instale o Hermes Agent.
couldnt-run-hermes = Não foi possível executar o Hermes Agent.
hermes-too-long = O Hermes Agent demorou demais para responder. Tentando novamente em 10 minutos.
couldnt-read-hermes = Não foi possível ler a resposta do Hermes Agent.

## What a plan has

dollars-left-of = ${ $left } restantes de ${ $total }
balance-left = { $balance } restantes
not-enough-balance = Saldo insuficiente
last-7-days = Últimos 7 dias
fact-sessions = Sessões
fact-messages = Mensagens
fact-tool-calls = Chamadas de ferramentas
fact-tokens = Tokens
fact-active = Ativo
fact-cost = Custo

## Limits

limit-5-hour = 5 h
limit-weekly = Semana
limit-code-review = Revisão de código
limit-billing-period = Período de cobrança
limit-credits = Créditos
limit-weekly-model = Semana · { $model }
short-5-hour = 5h
short-weekly = sem
short-code-review = rev
short-billing-period = cobr
short-credits = cr

## When

until-now = agora
in-days = em { $days } dias
in-1-day-hours = em 1 dia { $hours } h
in-hours-minutes = em { $hours } h { $minutes } min
in-minutes = em { $minutes } min
ago-now = agora mesmo
minutes-ago = há { $minutes } min
hours-ago = há { $hours } h

## The 'rivet-shell ai' report
report-claude-missing = não encontrado
report-sessions = { $count ->
        [one] 1 sessão ativa
       *[other] { $count } sessões ativas
    }
report-working = trabalhando agora
report-read = lido { $when }
report-used = { $percent }% usado
report-resets = redefine { $when }
