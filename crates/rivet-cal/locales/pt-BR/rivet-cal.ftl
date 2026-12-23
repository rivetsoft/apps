# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Days and dates in Rivet Calendar. $weekday and $month are names from rivet-i18n (weekday-long or -short, month-long or -short); $day is the day of the month, $year the year. English puts the day first here, as Calendar always has.

day-full = { $weekday }, { $day } de { $month } de { $year }
day-long = { $weekday }, { $day } de { $month }
day-short = { $weekday }, { $day } { $month }
day-month = { $day } de { $month }
day-month-year = { $day } de { $month } de { $year }
month-year = { $month } de { $year }
date-weekday = { $weekday }, { $day } de { $month }
date-weekday-year = { $weekday }, { $day } de { $month } de { $year }
date-year = { $day } de { $month } de { $year }
list-separator = {", "}
list-and = { $rest } e { $last }

## When an event is, in its details.

span-all-day = { $date } · Dia inteiro
span-at = { $date } · { $time }
span-days = { $from } – { $to }
span-date-time = { $date }, { $time }

## How an event repeats, in words: "Weekly on Thursday", "Every 2 weeks on Monday and Wednesday", "Monthly on the third Thursday", "Yearly on December 18, 10 times". $n is how many days, weeks, months or years apart (2 or more); $on is one of the on- messages below, or a weekday or a list of them.

repeat-custom = Repete em um padrão personalizado
repeat-daily = Todo dia
repeat-every-days = A cada { $n } dias
repeat-weekdays = Todo dia útil
repeat-weekly = Toda semana: { $on }
repeat-every-weeks-weekdays = A cada { $n } semanas, em dias úteis
repeat-every-weeks = A cada { $n } semanas: { $on }
repeat-monthly = Todo mês { $on }
repeat-every-months = A cada { $n } meses { $on }
repeat-yearly = Todo ano { $on }
repeat-every-years = A cada { $n } anos { $on }
repeat-times = { $count ->
    [one] { $head }, uma vez
   *[other] { $head }, { $count } vezes
}
repeat-until = { $head }, até { $date }
nth = { $n }
nth-last = último
nth-second-last = penúltimo
nth-from-last = { $nth }º a partir do fim
on-day = no dia { $n }
on-last-day = no último dia
on-weekday = { $day ->
    [6] { $n ->
        [1] no primeiro
        [2] no segundo
        [3] no terceiro
        [4] no quarto
        [5] no quinto
        [-1] no último
        [-2] no penúltimo
       *[other] no { $nth }
    } { $weekday }
    [7] { $n ->
        [1] no primeiro
        [2] no segundo
        [3] no terceiro
        [4] no quarto
        [5] no quinto
        [-1] no último
        [-2] no penúltimo
       *[other] no { $nth }
    } { $weekday }
   *[other] { $n ->
        [1] na primeira
        [2] na segunda
        [3] na terceira
        [4] na quarta
        [5] na quinta
        [-1] na última
        [-2] na penúltima
       *[other] na { $nth }
    } { $weekday }
}
on-weekday-of = { $m ->
   *[other] { $on } de { $month }
}
on-last-day-of = { $m ->
   *[other] no último dia de { $month }
}
on-month-day = em { $day } de { $month }

## Why a calendar couldn't sync, be added or be refreshed: shown in Rivet Calendar under the line that says it. Sentences. $error is the system's or the server's reason; $status a number the server answered with. Messages about signing in stay English for now: Calendar reads them to offer Sign In Again.

what-calendars = os calendários
what-this-calendar = este calendário
server-forbidden = O servidor não deixa esta conta ver { $what }.
server-missing = O servidor não tem { $what } nesse endereço.
server-silent = O servidor não respondeu.
server-answered = O servidor respondeu { $status } ao pedir { $what }.
server-no-calendars = O servidor não tem calendários para esta conta.
server-refused-change = O servidor não aceitou uma alteração ({ $status }).
not-on-server = Este calendário não está em um servidor.
account-gone = A conta dele não existe mais: adicione-a de novo.
that-account-gone = Essa conta não existe mais: adicione-a de novo.
syncing-already = Já está sendo sincronizado.
unpaired = Este computador não está pareado com um servidor Burrow Bubble.
unpaired-any-more = Este computador não está mais pareado com esse servidor Burrow Bubble. Pareie de novo para sincronizar.
already-an-account = Esse servidor Burrow Bubble já é uma das suas contas.
sign-in-no-provider = Este login não tem provedor.
password-account = Esta conta entra com senha, não no navegador.
google-apis-off = O Google recusou os calendários: o projeto do cliente precisa da Google Calendar API e da CalDAV API ativadas.
google-answered = O Google respondeu { $status } ao pedir os calendários.
google-no-calendars = O Google não tem calendários para esta conta.
cant-save-account = Não foi possível salvar a conta: { $error }
cant-make-calendar = Não foi possível criar o calendário: { $error }
cant-save-calendar = Não foi possível salvar o calendário: { $error }
synced-calendars = { $count ->
    [one] { $count } calendário sincronizado.
   *[other] { $count } calendários sincronizados.
}

login-refused = O servidor não aceitou o nome de usuário e a senha.
pairing-refused = O servidor não aceitou o pareamento deste computador. Pareie de novo para sincronizar.
microsoft-sign-in-refused = A Microsoft não aceitou o login.
microsoft-event-refused = A Microsoft não aceitou o evento novo.
no-client-id = Esta versão não tem ID de cliente do { $provider }: remova a conta e adicione-a de novo com o seu.
password-missing = A senha dela não está no chaveiro: adicione a conta de novo.
password-missing-remove = A senha dela não está no chaveiro: remova a conta e adicione-a de novo.
not-signed-in = Ela não está conectada: remova a conta e adicione-a de novo.
feed-not-address = Isso não é um endereço web: ele deve começar com webcal:// ou https://.

## Subscribed calendars (feeds).

feed-needs-curl = Os feeds são lidos com o curl, que não está instalado. Instale o curl para assinar.
feed-silent = O endereço não respondeu.
feed-no-calendar = O endereço não devolveu um calendário ({ $error }).
feed-not-calendar = O endereço respondeu, mas não com um calendário.
feed-not-subscription = Este calendário não é uma assinatura.
feed-refreshing-already = Já está sendo atualizado.

## Microsoft (Outlook) calendars.

microsoft-forbidden = A Microsoft não deixa esta conta fazer isso.
microsoft-silent = A Microsoft não respondeu.
microsoft-answered = A Microsoft respondeu { $status }: { $message }
microsoft-answered-plain = A Microsoft respondeu { $status }.
microsoft-no-calendar = A Microsoft não tem mais esse calendário.
microsoft-no-calendars = A Microsoft não tem calendários para esta conta.
outlook-cant-repeat = O Outlook não repete um evento desse jeito: mude como ele se repete ou crie-o em um calendário seu.
event-no-start = Um evento aqui não tem início.

## Accounts, subscriptions and conflict copies.

added-already = { $account } já foi adicionada.
no-client-id-add = Esta versão não tem ID de cliente do { $provider }: use o seu.
bubble-already-there = Uma conta do Burrow Bubble já fica no servidor.
subscription-name = Assinatura
conflict-title = { $title } (conflito, { $device }, { $day })
conflict-untitled = Evento
conflict-device = este computador
