# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## How long ago something happened. These follow "Synced" in last-synced.

ago-now = agora mesmo
ago-minute = há um minuto
ago-minutes = { $count ->
    [one] há { $count } minuto
   *[other] há { $count } minutos
}
ago-hour = há uma hora
ago-hours = { $count ->
    [one] há { $count } hora
   *[other] há { $count } horas
}
ago-yesterday = ontem
ago-days = { $count ->
    [one] há { $count } dia
   *[other] há { $count } dias
}

## How an app's sync is going: the popover's heading, the icon's tooltip and the lines under them

unreachable = Não foi possível acessar o Burrow Bubble.
headline-synced = Sincronizado
headline-syncing = Sincronizando…
headline-waiting = { $count ->
    [one] { $count } alteração aguardando envio
   *[other] { $count } alterações aguardando envio
}
headline-offline = Não foi possível acessar o Burrow Bubble
headline-conflicts = { $count ->
    [one] { $count } conflito para resolver
   *[other] { $count } conflitos para resolver
}
headline-problem = Não foi possível sincronizar
headline-off = A sincronização está desligada
tooltip = { $headline }. { $last }
last-synced = Sincronizado { $ago }.
last-never = Ainda não sincronizado.
off-line = Ative nas Preferências do Burrow Bubble.
off-line-for = Ative para { $what } nas Preferências do Burrow Bubble.
offline-line = Não foi possível acessar o Burrow Bubble. As alterações feitas aqui são enviadas quando ele voltar.
waiting-line = { $count ->
    [one] { $count } alteração aguardando envio.
   *[other] { $count } alterações aguardando envio.
}
conflicts-line = Alterado em dois dispositivos, e as duas versões foram mantidas. Escolha o que manter.
line-off = A sincronização está desligada.
line-conflicts = { $count ->
    [one] { $count } conflito para resolver.
   *[other] { $count } conflitos para resolver.
}

## The status icon's popover

status-name = Burrow Bubble: { $status }
button-resolve = Resolver
button-resolve-all = Resolver tudo
tip-resolve-all = Nada seria perdido em nenhum deles.
tip-resolve-some = { $count ->
    [one] Resolve aquele em que nada seria perdido.
   *[other] Resolve os { $count } em que nada seria perdido.
}
button-sync-now = Sincronizar agora
button-preferences = Preferências do Burrow Bubble…

## The Burrow Bubble page of Preferences

page-looking = Procurando…
section-server = Servidor
section-sync = Sincronização
section-ai = Acesso de IA
page-code-hint = Para obter um código, abra a página do servidor em um dispositivo pareado e escolha Pair a Device e depois Computer.
paired-with = Pareado com { $server }.
paired-with-as = Pareado com { $server } como { $name }.
check-sync-settings = Sincronizar configurações
settings-hint = { $what } Ao ligar, as configurações que já estão no servidor passam a valer.

## What an app syncs, in Rivet Manager's list of apps

data-bookmarks-label = Sincronizar favoritos
data-bookmarks-what = Seus favoritos e grupos, e a página inicial no servidor.
data-calendars-label = Sincronizar calendários
data-calendars-what = Os calendários da conta do Burrow Bubble no Rivet Calendar.
data-vaults-label = Sincronizar cofres
data-vaults-what = Cada cofre com a própria chave ligada nas Preferências do Rivet Notes.

## Pairing this computer

field-server = Servidor
field-pairing-code = Código de pareamento
field-this-computer = Este computador
button-pairing = Pareando…
button-pair = Parear
error-not-paired = Este computador não está pareado com um servidor Burrow Bubble.
error-unknown-here = O servidor nesse endereço não conhece este computador, então é outro servidor. Confira o endereço.

## Changing the server's address and forgetting it

address-plain = Este endereço não é criptografado. O app do celular e as notificações precisam de um endereço https.
moved = O servidor agora responde em { $server }.
button-checking = Verificando…
button-use-new = Usar o novo endereço
moved-done = Este computador agora usa { $server }. Cada app passa a usar o novo endereço na próxima sincronização.
button-change-address-open = Alterar endereço…
field-new-address = Novo endereço
address-hint = Para um servidor que mudou: este computador continua pareado, e nada é enviado de novo.
button-change-address = Alterar endereço
button-forget-this = Esquecer este servidor…
forget-title = Esquecer este servidor
forget-line = Este computador deixa de sincronizar com { $server }. O que já está nele fica, e a cópia do servidor também.
button-forgetting = Esquecendo…
button-forget-server = Esquecer servidor
pair-again-offer = Para usar esse servidor, pareie este computador com ele. Este computador então deixa de usar { $server }.
button-pair-again = Parear de novo neste endereço
pair-again-hint = Para obter um código, abra { $server } em um dispositivo pareado com ele e depois Preferences, Devices e Pair a Device.

## Pairing another device from this computer

button-pair-device = Parear um dispositivo…
button-making-code = Criando um código…
pair-kind = Parear:
kind-phone = Celular
kind-computer = Computador
pair-kinds-hint = Um computador pode parear e esquecer dispositivos; um celular não.
pair-code-hint = No novo dispositivo, abra { $server } e digite este código. Ele funciona uma vez, por 2 minutos.
button-done = Concluído
error-no-code = O servidor não informou um código. Tente de novo.

## AI access

hidden-from-ai = Oculto da IA
ai-allow = Permitir que provedores de IA acessem meus dados
ai-allow-hint = Seus Rivets e os agentes de IA que você deixar entrar só leem o que estiver ligado aqui.
ai-can-read = A IA pode ler
ai-memories = Seus Rivets sempre leem as memórias deles aqui. Agentes de IA nunca.
