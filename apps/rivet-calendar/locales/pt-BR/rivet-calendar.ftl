# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-calendar --help, and what it prints. Keep the commands, their options and the words in capitals (DAY, UID, URL, NAME…) as they are; the descriptions are lined up after them by the program. A description of several lines keeps its line breaks.

help-title = Rivet Calendar: seus eventos por dia, semana ou mês, de pastas simples ou contas on-line
help-usage = Uso:
help-desktop-entry = Adicionar o Rivet Calendar ao lançador de apps (para este usuário)
help-help = Esta ajuda
help-version = A versão
cli-added = { $path } adicionado
help-open = Abrir a janela no dia de hoje
help-date = …nesse dia
help-event = …com esse evento aberto
help-webcal = Abrir a janela perguntando se deve assinar esse feed
help-file = Abrir a janela perguntando a qual calendário adicionar os eventos
help-list = Mostrar os eventos dos próximos DAYS dias (7 se não informado)
help-subscribe = Assinar um feed de calendário (webcal:// ou https://)
help-refresh = Ler de novo agora todos os feeds assinados
help-account-add = Adicionar uma conta CalDAV (a senha é lida da entrada)
help-account-sign-in =
    Adicionar uma conta Google ou Microsoft, entrando pelo
    navegador; com seu próprio ID de cliente (o segredo de
    cliente do Google é então lido da entrada)
help-accounts = As contas
help-account-remove = Remover uma (os calendários dela aqui vão para a Lixeira)
help-sync = Sincronizar agora todos os calendários em um servidor
help-reminders = Mostrar os lembretes dos eventos como notificações, sem janela (a janela inicia isto)
help-shell-plugin = Rodar como o plugin Calendar do Rivet Shell (o shell inicia isto)
help-mcp =
    Oferecer os calendários a assistentes de IA como ferramentas,
    pela entrada e saída padrão (MCP)
help-folders =
    Cada calendário é uma pasta de arquivos .ics em ~/.local/share/rivet-calendar (a estrutura
    que o vdirsyncer e o khal usam), com nome e cor em displayname e color.
    As assinaturas são lidas de novo a cada 6 horas enquanto a janela ou o plugin do painel estiver rodando.

## Errors on the command line, after "rivet-calendar: ". Clauses in lower case. $error is the system's reason.

error-no-program = não foi possível encontrar este programa: { $error }
error-settings = não foi possível salvar as configurações: { $error }
error-write = não foi possível gravar { $path }: { $error }
error-window = não foi possível abrir a janela: { $error }

## What the commands print. Lines after "rivet-calendar: " are lower case.

cli-subscribe-what = assinar o quê? (rivet-calendar subscribe URL [NAME])
cli-subscribed = Assinado: { $path }
cli-client-secret = Segredo do cliente
cli-password-for = Senha de { $user }
cli-sign-in = Entre no { $provider } pelo navegador que abrir.
cli-account-add-usage = account add URL USER [NAME] (a senha é lida da entrada)
cli-account-remove-usage = account remove ID (rivet-calendar account list)
cli-account-signed-in = { $id }  { $name } ({ $user } em { $provider })
cli-account-own-client = { $id }  { $name } ({ $user } em { $provider }, ID de cliente próprio)
cli-account-password = { $id }  { $name } ({ $user } em { $url })
cli-synced = { $down } recebidos, { $up } enviados, { $removed } removidos
cli-merged = { $merged } alterados em dois lugares e mesclados, { $copies } mantidos como cópias em conflito
cli-all-day = dia inteiro

## Counts.

events-count = { $count ->
    [one] { $count } evento
   *[other] { $count } eventos
}
calendars-count = { $count ->
    [one] { $count } calendário
   *[other] { $count } calendários
}
added-calendars = { $count ->
    [one] { $count } calendário adicionado
   *[other] { $count } calendários adicionados
}
ago-now = agora mesmo
ago-minutes = há { $count } min
ago-hours = há { $count } h
ago-days = { $count ->
    [one] há { $count } dia
   *[other] há { $count } dias
}

## Dates in the toolbar's title. $from and $to are days of the month (numbers), $month a month's name and $year the year. Days and months in full come from rivet-cal.

week-in-month = { $from }–{ $to } de { $month } de { $year }
week-in-month-short = { $from }–{ $to } { $month }
range = { $from } – { $to }

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Arquivo
menu-edit = Editar
menu-view = Exibir
menu-help = Ajuda
menu-button = Menu
menu-accounts = Contas
menu-add-account = Adicionar uma conta…
menu-add-google = Adicionar uma conta Google…
menu-add-microsoft = Adicionar uma conta Microsoft…
menu-add-bubble = Adicionar uma conta Burrow Bubble…

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-new_event = Novo evento
action-new_calendar = Novo calendário…
action-subscribe = Assinar um feed…
action-import = Importar eventos…
action-sync = Sincronizar agora
action-today = Hoje
action-later = Depois
action-earlier = Antes
action-view_day = Dia
action-view_week = Semana
action-view_month = Mês
action-view_agenda = Agenda
action-about = Sobre o Rivet Calendar
key-earlier-or-later = Antes ou depois
key-move-between-days-in-the-month = Mover-se entre os dias do mês
key-open-the-day-s-event-or-make-one = Abrir o evento do dia ou criar um
key-close-the-event-or-a-dialog = Fechar o evento ou uma caixa de diálogo
key-delete-the-open-event = Excluir o evento aberto
keys-left-right = Esquerda / Direita
keys-arrows = Setas
keys-delete = Delete
keys-left = Esquerda
keys-right = Direita

## The toolbar.

tip-hide-sidebar = Ocultar a barra lateral
tip-show-sidebar = Mostrar a barra lateral
tip-previous = Anterior
tip-next = Próximo
tip-view = Exibição

## The sidebar: the month, the calendars, and how syncing went.

previous-month = Mês anterior
next-month = Próximo mês
calendars = Calendários
tip-new-calendar = Novo calendário ou assinatura
calendar-read-only-name = { $name } (somente leitura)
feed-tip =
    Assinado: { $url }
    Atualizado { $when }
feed-not-yet = ainda não
synced-with = Sincronizado com { $name }
item-rename = Renomear ou mudar a cor…
item-refresh = Atualizar agora
item-change-server = Mudar o endereço do servidor…
item-move-to-bubble = Mover para o Burrow Bubble…
item-remove-account = Remover conta…
item-unsubscribe = Cancelar assinatura…
item-trash = Mover para a Lixeira…
refreshing = Atualizando { $name }…
no-calendars = Nenhum calendário ainda
no-calendars-line = Crie um com +.
reading = Lendo seus calendários…
syncing = Sincronizando…
foot-dismiss = Clique para fechar
foot-cant-sync = Não foi possível sincronizar
foot-cant-sync-tip = Não foi possível sincronizar { $names }. Clique para tentar de novo.
foot-synced = Sincronizado { $ago }
foot-not-synced = Ainda não sincronizado
sync-what = seus calendários

## The day, week, month and agenda views.

untitled = Evento sem título
all-day = Dia inteiro
all-day-event = Dia inteiro, { $title }
times-to = { $from } às { $to }
month-cell-help = As setas mudam de dia, e Enter abre o primeiro evento.
more = mais { $count }
more-on = { $count ->
    [one] mais { $count } evento em { $day }
   *[other] mais { $count } eventos em { $day }
}
agenda-empty = Nada nos { $days } dias a partir de { $day }
agenda-empty-line = Os eventos que você adicionar aparecem aqui, dia a dia.
agenda-today = Hoje · { $day }
search-hint = Pesquisar eventos
search-none = Nenhum evento corresponde a “{ $query }”
search-none-line = A pesquisa olha títulos, locais, notas e convidados.
search-upcoming = Próximos
search-earlier = Anteriores
in-calendars = Em { $names }

## The event editor.

editor-title = Evento
field-title = Título
field-all-day = Dia inteiro
field-starts = Início
field-ends = Fim
field-calendar = Calendário
calendar-all-only = Para mover a série para outro calendário, escolha “Todos”.
field-repeats = Repete
field-remind = Lembrar
remind-none = Nenhum
remind-at-start = Ao começar
remind-minutes = { $n ->
    [one] { $n } minuto antes
   *[other] { $n } minutos antes
}
remind-hours = { $n ->
    [one] { $n } hora antes
   *[other] { $n } horas antes
}
remind-days = { $n ->
    [one] { $n } dia antes
   *[other] { $n } dias antes
}
remind-on-the-day = No dia às { $time }
remind-day-before = No dia anterior às { $time }
remind-custom = Personalizado
field-place = Local
field-invite = Convidar
field-notes = Notas
field-start-date = Data de início
field-start-time = Hora de início
field-end-date = Data de término
field-end-time = Hora de término
optional = Opcional
read-only-calendar = Calendário somente leitura
repeat-never = Não se repete
repeat-daily = Todo dia
repeat-weekly = Toda semana
repeat-weekdays = Todo dia útil
repeat-monthly = Todo mês
repeat-yearly = Todo ano
repeat-custom = Personalizado
button-delete = Excluir…
button-save = Salvar
button-cancel = Cancelar
this-one = Só este
every-one = Todos
this-or-every-tip = Mudar esta ocorrência ou todas

## Why an event couldn't be saved. Sentences.

bad-start-date = A data de início não é válida: escreva como 2026-11-24.
bad-end-date = A data de término não é válida: escreva como 2026-11-24.
ends-before-starts-date = Termina antes de começar: escolha uma data de término posterior.
bad-start-time = A hora de início não é válida: escreva como 9:30 ou 14:00.
bad-end-time = A hora de término não é válida: escreva como 9:30 ou 14:00.
ends-before-starts = Termina antes de começar: escolha um término posterior.
bad-email = “{ $address }” não é um endereço de e-mail.
calendar-read-only = “{ $name }” é somente leitura: os eventos dele não podem ser alterados aqui.
all-read-only = Todos os calendários aqui são somente leitura. Crie um com + ao lado de Calendários.
cant-save-event = Não foi possível salvar o evento: { $error }
cant-delete-event = Não foi possível excluir o evento: { $error }
cant-answer = Não foi possível salvar sua resposta: { $error }

## Deleting an event.

delete-ask = Excluir este evento?
delete-titled-ask = Excluir “{ $title }”?
delete-occurrence-ask = Excluir esta ocorrência do evento?
delete-titled-occurrence-ask = Excluir esta ocorrência de “{ $title }”?
delete-occurrence-line = As outras ficam. Isso não pode ser desfeito.
delete-line = Ele sai do calendário de vez.
delete-button = Excluir evento

## An event's details.

answer-accepted = Aceito
answer-declined = Recusado
answer-maybe = Talvez
answer-waiting = Sem resposta
reply-going = Vai participar?
reply-yes = Sim
reply-maybe = Talvez
reply-no = Não
answers-accepted = { $count } aceitos
answers-declined = { $count } recusados
answers-maybe = { $count } talvez
answers-waiting = { $count } sem resposta
guests = { $count ->
    [one] { $count } convidado
   *[other] { $count } convidados
}
guest-organizer = { $name } · Organizador
guest-optional = { $name } · Opcional
show-all = Mostrar todos os { $count }
canceled = Cancelado
join = Entrar no { $service }
meeting = Reunião
copy-link = Copiar link
link-copied = Link copiado
link-refused = De um evento, só abrem links da web, de e-mail, de telefone e de mapa.
call = Ligar
pin = PIN { $pin }
joining-show = Mostrar dados para entrar
joining-hide = Ocultar dados para entrar
edit = Editar

## Calendars and subscriptions.

first-calendar = Pessoal
cal-edit-title = Calendário
subscribe-title = Assinar um feed
new-calendar-title = Novo calendário
feed-hint = endereço webcal:// ou https://
feed-address = Endereço do feed
name = Nome
name-feed-hint = Nome (o do feed se ficar vazio)
color-n = Cor { $n }
subscribing = Assinando…
subscribe = Assinar
make-calendar = Criar calendário
subscribed = Assinado: { $events }
subscriptions-updated = Assinaturas atualizadas
cant-save-calendar = Não foi possível salvar o calendário: { $error }
cant-save-read-only = Não foi possível salvar o calendário: a pasta é somente leitura.
unsubscribe-ask = Cancelar a assinatura de “{ $name }”?
unsubscribe-line = Os eventos dele saem do seu calendário. Assine de novo para tê-los de volta.
unsubscribe-button = Cancelar assinatura
trash-ask = Mover “{ $name }” para a Lixeira?
trash-line = Os eventos vão junto. Restaure-o da Lixeira para tê-los de novo.
trash-button = Mover para a Lixeira
cant-trash = Não foi possível mover “{ $name }” para a Lixeira: { $error }

## Adding events from a file.

picker-import = Importar eventos
drop-add = Solte para adicionar eventos
not-calendar-file = { $file } não é um arquivo de calendário.
no-events-in = { $file } não tem eventos.
cant-open-file = Não foi possível abrir { $file }: { $error }.
import-all-read-only = Todos os calendários aqui são somente leitura. Crie um com + ao lado de Calendários e abra o arquivo de novo.
import-ask = Adicionar { $events } de { $file }?
import-button = Adicionar eventos
import-line = Um evento que já está nesse calendário é substituído pelo do arquivo.
into = Em
added-events = Adicionados: { $events }
cant-add-events = Não foi possível adicionar os eventos: { $error }

## Accounts and syncing.

removed = Removidas: { $names }
synced = Sincronizado
synced-copies = { $count ->
    [one] Sincronizado. 1 evento mudou em dois lugares: a versão deste computador fica como cópia.
   *[other] Sincronizado. { $count } eventos mudaram em dois lugares: as versões deste computador ficam como cópias.
}
sign-in-finish = Termine de entrar pelo navegador.
signed-in = Conectado
sign-in-failed = O Calendar não conseguiu entrar. Tente de novo.
fix-sign-in = Entrar de novo
fix-retry = Tentar de novo
fix-stop = Parar
notice-no-client = Esta cópia do Calendar não consegue entrar no { $provider }. Remova a conta e adicione-a de novo com seu próprio ID de cliente.
notice-sign-in = { $count ->
    [one] O { $provider } não aceitou o login do Calendar. Entre de novo para manter este calendário em dia.
   *[other] O { $provider } não aceitou o login do Calendar, então { $count } calendários não sincronizaram. Entre de novo para mantê-los em dia.
}
notice-password = O Calendar não conseguiu entrar com a senha desta conta. Remova a conta e adicione-a de novo.
notice-retry = { $count ->
    [one] { $count } calendário não sincronizou. O Calendar tenta de novo em 5 minutos.
   *[other] { $count } calendários não sincronizaram. O Calendar tenta de novo em 5 minutos.
}
adding-account = Adicionando a conta…
waiting-browser = Aguardando o navegador…
adding-bubble = Adicionando o Burrow Bubble…
moving-to-bubble = Movendo para o Burrow Bubble…
bubble-add-title = Adicionar uma conta Burrow Bubble
bubble-syncs = O Rivet Calendar sincroniza nos dois sentidos os calendários em { $server }.
bubble-app-password = Celulares e outros apps de calendário usam uma senha de app, criada na página do servidor.
adding = Adicionando…
add-account = Adicionar conta
server-address-title = Endereço do servidor
paired-with = Pareado com { $url }
not-paired = Este computador não está pareado com um servidor Burrow Bubble.
remove-ask = Remover “{ $name }”?
remove-button = Remover conta
remove-line = Os calendários dela aqui vão para a Lixeira. No servidor ficam como estão.
cant-remove = Não foi possível remover “{ $name }”: { $error }
move-ask = Mover “{ $name }” para o Burrow Bubble?
move-button = Mover conta
move-line = Ela sincroniza pelo servidor, mesmo com o Rivet Calendar fechado, e sai deste computador.
keep-here = Manter aqui
pair-button = Parear…
pair-first = Pareie primeiro este computador com um servidor Burrow Bubble.
now-syncs = “{ $name }” agora sincroniza pelo Burrow Bubble.

## Preferences.

page-accounts = Contas
prefs-general-about = Como o calendário mostra dias e horários
prefs-appearance-about = O estilo, as cores e o tamanho do texto
prefs-accounts-about = Calendários on-line mantidos em sintonia com este computador
prefs-cloud-about = Seu Burrow e o que sincroniza com ele
prefs-tools-about = O que os assistentes de IA podem usar e quando perguntam
prefs-keyboard-about = As teclas e o que elas fazem
about-line = Um calendário guardado em pastas .ics simples.
days-and-times = Dias e horários
weeks-start-on = As semanas começam
times = Horários
show-sidebar = Mostrar a barra lateral
show-menu-bar = Mostrar a barra de menus
reminders = Lembretes
show-reminders = Mostrar lembretes
show-reminders-hint = Eles aparecem como notificações, mesmo com o Calendário fechado.
reminder-open = Abrir
reminder-snooze = Adiar 10 minutos
reminder-dismiss = Dispensar
your-accounts = Suas contas
no-accounts = Nenhuma conta ainda. Adicione uma abaixo para sincronizar os calendários dela.
user-at = { $user } em { $server }
remove = Remover…
remove-named = Remover { $name }
add-an-account = Adicionar uma conta
add-account-button = Adicionar conta…
add-bubble-button = Burrow Bubble…
add-bubble-named = Adicionar uma conta Burrow Bubble
accounts-hint = Uma conta adicionada uma vez, aqui ou em outro app da Rivetsoft, fica disponível nos apps da Rivetsoft.
cloud-why = Pareie este computador com seu Burrow para manter seus calendários iguais em todos os dispositivos.
cloud-not-added = Os calendários do servidor ainda não estão no Calendar.
cloud-add = Adicionar os calendários dele
cloud-add-hint = O Calendar os adiciona e sincroniza nos dois sentidos. Seus outros calendários ficam como estão.
cloud-switch-hint = Todos os calendários da conta Burrow Bubble. Suas outras contas continuam sincronizando.

## Its tools for AI assistants, as the AI Tools page shows them.

tool-list_events = Listar eventos
tool-list_events-about = Os eventos a partir de um dia, os mais cedo primeiro, um evento repetido uma vez para cada ocorrência, e os calendários que existem.
tool-add_event = Adicionar um evento
tool-add_event-about = Criar um evento.
tool-change_event = Alterar um evento
tool-change_event-about = Altera o que for informado de um evento, pelo uid de calendar_list_events; o resto fica.
