# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## What screen readers say

access-launcher = Inicializador
access-calendar = Calendário
access-power = Energia
access-quick-settings = Configurações rápidas
access-widgets = Widgets
access-arrange-widgets = Organizar widgets
access-dock-menu = Menu do dock
access-downloads = Downloads
access-trash = Lixeira
access-wi-fi = Wi-Fi
access-ai-usage = Uso de IA
access-weather = Clima
access-notifications = Notificações
access-sound = Som
access-battery = Bateria
access-plugin-menu = Menu do plugin
access-tray-menu = Menu da bandeja
access-menu = Menu
access-about-this-computer = Sobre este computador
access-now-playing = Tocando agora
access-authentication = Autenticação
access-clipboard-history = Histórico da área de transferência

## The AI Usage pop-up

ai-pop-ai-usage = Uso de IA
ai-pop-claude-code-no-sessions-running = Claude Code: nenhuma sessão em execução
ai-pop-claude-code-isnt-installed = O Claude Code não está instalado
ai-pop-claude-running = Claude Code: { $count ->
        [one] 1 sessão
       *[other] { $count } sessões
    } em execução
ai-pop-claude-busy = Claude Code: { $count ->
        [one] 1 sessão
       *[other] { $count } sessões
    } em execução · trabalhando agora
ai-pop-refresh-now = Atualizar agora
ai-pop-no-providers-turned-on-choose-them-in-settings-p = Nenhum provedor ativado. Escolha-os em Configurações › Painéis.
ai-pop-none-of-the-providers-turned-on-is-set-up-on-thi = Nenhum dos provedores ativados está configurado neste computador.
ai-pop-pin-to-the-panel = Fixar no painel
ai-pop-take-off-the-panel = Tirar do painel
ai-pop-no-sessions-in-the-last-7-days = Nenhuma sessão nos últimos 7 dias.
ai-pop-no-limits-to-show = Nenhum limite para mostrar.
ai-pop-reading = Lendo…
ai-pop-resets = Renova { $when }
ai-pop-percent-used = { $percent }% usado
ai-pop-percent-left = { $percent }% restante

## The App Menu item and the Rivet menu

appmenu-no-menu-for-that-window = nenhum menu para essa janela
appmenu-create-new-folder = Criar nova pasta
appmenu-create-new-document = Criar novo documento
appmenu-new-window = Nova janela
appmenu-new-tab = Nova aba
appmenu-open-in-terminal = Abrir no terminal
appmenu-properties = Propriedades
appmenu-close-tab = Fechar aba
appmenu-close-window = Fechar janela
appmenu-undo-rename = Desfazer renomeação
appmenu-redo = Refazer
appmenu-cut = Recortar
appmenu-copy = Copiar
appmenu-paste = Colar
appmenu-select-all = Selecionar tudo
appmenu-copy-location = Copiar local
appmenu-rename = Renomear…
appmenu-move-to-trash = Mover para a Lixeira
appmenu-delete-permanently = Excluir permanentemente
appmenu-preferences = Preferências
appmenu-reload = Recarregar
appmenu-icons = Ícones
appmenu-list = Lista
appmenu-compact = Compacta
appmenu-columns = Colunas
appmenu-show-hidden-files = Mostrar arquivos ocultos
appmenu-picture-thumbnails = Miniaturas de imagens
appmenu-sidebar = Barra lateral
appmenu-peek = Peek
appmenu-statusbar = Barra de status
appmenu-split-view = Visualização dividida
appmenu-quick-open = Abertura rápida
appmenu-quick-actions = Ações rápidas
appmenu-back = Voltar
appmenu-forward = Avançar
appmenu-open-parent = Abrir pasta acima
appmenu-home = Pasta pessoal
appmenu-file-system = Sistema de arquivos
appmenu-recent = Recentes
appmenu-trash = Lixeira
appmenu-location = Local…
appmenu-search-for-files = Pesquisar arquivos…
appmenu-add-to-bookmarks = Adicionar aos favoritos
appmenu-documents = Documentos
appmenu-projects = Projetos
appmenu-photos = Fotos
appmenu-keyboard-shortcuts = Atalhos de teclado
appmenu-about-rivet = Sobre o Rivet
appmenu-file = Arquivo
appmenu-edit = Editar
appmenu-view = Exibir
appmenu-go = Ir
appmenu-bookmarks = Favoritos
appmenu-help = Ajuda

## About This Computer

appmenu-ui-about-this-computer = Sobre este computador
appmenu-ui-settings = Configurações…
appmenu-ui-lock = Bloquear
appmenu-ui-suspend = Suspender
appmenu-ui-log-out = Encerrar sessão…
appmenu-ui-restart = Reiniciar…
appmenu-ui-shut-down = Desligar…
appmenu-ui-no-menu = Nenhum menu
appmenu-ui-back = Voltar
appmenu-ui-computer = Computador
appmenu-ui-processor = Processador
appmenu-ui-memory = Memória
appmenu-ui-desktop = Área de trabalho
appmenu-ui-kernel = Kernel
appmenu-ui-up = Ligado há
appmenu-ui-force-quit = Forçar o encerramento de { $name }
appmenu-ui-desktop-on = Rivet Shell { $version } no { $compositor }
appmenu-ui-up-minutes = { $minutes ->
        [one] 1 minuto
       *[other] { $minutes } minutos
    }
appmenu-ui-up-hours = { $hours ->
        [one] 1 hora
       *[other] { $hours } horas
    }, { $minutes ->
        [one] 1 minuto
       *[other] { $minutes } minutos
    }
appmenu-ui-up-days = { $days ->
        [one] 1 dia
       *[other] { $days } dias
    }, { $hours ->
        [one] 1 hora
       *[other] { $hours } horas
    }
appmenu-ui-threads = { $threads } threads
appmenu-ui-model-threads = { $model }, { $threads } threads
appmenu-ui-gb = { $size } GB

## Sound devices

audio-over-the-network = Pela rede
audio-couldnt-read-the-sound-devices-is-pactl-installe = Não foi possível ler os dispositivos de som (o pactl está instalado?)
audio-an-app = Um app
audio-speaker = Alto-falante
audio-built-in-audio = Áudio interno
audio-living-room-tv = TV da sala
audio-digital-microphone = Microfone digital
audio-headset-microphone = Microfone do headset

## Passwords

auth-the-lock-screen-cant-check-passwords-on-this-sys = A tela de bloqueio ainda não consegue verificar senhas neste sistema.
auth-the-lock-screen-cant-find-this-systems-password = A tela de bloqueio não encontra a verificação de senha deste sistema.
auth-this-systems-password-check-lets-wrong-passwords = A verificação de senha deste sistema aceita senhas erradas.

## The password window for administrator rights

auth-pop-enter-your-password = Digite sua senha
auth-pop-enter-users-password = Digite a senha de { $user }
auth-pop-password = Senha
auth-pop-allow = Permitir
auth-pop-cancel = Cancelar
auth-couldnt-check-the-password-try-again = Não foi possível verificar a senha. Tente novamente.

## The panel

bar-more-items = Mais itens
bar-muted = Mudo
bar-next = Próxima
bar-previous = Anterior
bar-playing = Tocando
bar-right-click-for-the-next-player = Clique com o botão direito para o próximo player
bar-show-fewer = Mostrar menos
bar-show-the-rest = Mostrar o resto
bar-right-click-to-let-it-roll-up-by-itself = Clique com o botão direito para deixá-lo se recolher sozinho.
bar-right-click-to-keep-it-open = Clique com o botão direito para mantê-lo aberto.
bar-more-menus = Mais menus
bar-apps = Apps
bar-processor-use-memory-in-use = Uso do processador · memória em uso
bar-click-to-open = Clique para abrir { $app }
bar-weather = Clima
bar-wi-fi = Wi-Fi
bar-wi-fi-network = Wi-Fi: { $name }
bar-wired = Cabeada
bar-not-connected = Não conectado
bar-ai-usage = Uso de IA
bar-ai-left-tip = Restante · clique para detalhes
bar-ai-used-tip = Usado · clique para detalhes
bar-bluetooth-on-click-for-devices = Bluetooth ativado · clique para ver os dispositivos
bar-bluetooth-off-click-for-devices = Bluetooth desativado · clique para ver os dispositivos
bar-do-not-disturb = Não perturbe
bar-no-notifications = Nenhuma notificação
bar-clipboard-history = Histórico da área de transferência
bar-floating-windows = Janelas flutuantes
bar-windows-in-rows = Janelas em linhas
bar-windows-in-columns = Janelas em colunas
bar-quick-settings = Configurações rápidas
bar-lock-suspend-restart-shut-down = Bloquear, suspender, reiniciar, desligar
bar-claude-running = Claude Code: { $count ->
        [one] 1 sessão
       *[other] { $count } sessões
    } em execução
bar-claude-busy = Claude Code: { $count ->
        [one] 1 sessão
       *[other] { $count } sessões
    } em execução, trabalhando
bar-workspace = Espaço de trabalho { $name }
bar-workspace-on = Espaço de trabalho { $name } ({ $compositor })
bar-workspace-named-on = Espaço de trabalho { $name } · { $label } ({ $compositor })
bar-scroll-to-switch = { $name } · role para trocar
bar-weather-tip =
    { $place }
    { $temp }, { $sky }{ $today }
    Clique para ver a previsão
bar-volume-tip-scroll = { $now } · clique para os dispositivos de som · clique do meio para { $click } · role para mudar
bar-volume-tip = { $now } · clique para os dispositivos de som · clique do meio para { $click }
bar-network-tip = { $tip } · clique para ver as redes
bar-battery-tip = { $tip } · clique para bateria e modo de energia
bar-softcore-tip =
    { $tip }
    Layout, barras de título, espaços e tela
bar-user-tip =
    { $user }
    Bloquear, encerrar sessão, reiniciar, desligar
bar-high-low = máx. { $high } mín. { $low }
bar-volume-percent = Volume { $percent }%
bar-unmute = ativar o som
bar-mute = silenciar
bar-brightness = Brilho { $percent }%
bar-brightness-scroll = Brilho { $percent }% · role para mudar
bar-notifications-count = { $count ->
        [one] 1 notificação
       *[other] { $count } notificações
    }
bar-plugin-stopped = { $name } parou
bar-battery = Bateria { $percent }%
bar-battery-charging = Bateria { $percent }%, carregando
bar-battery-state = Bateria { $percent }%, { $state }
bar-rivet-menu = Menu Rivet
bar-cpu-memory = { $cpu }%  ·  { $memory } GB

## The battery pop-up

battery-pop-charging = Carregando
battery-pop-on-battery = Na bateria
battery-pop-fully-charged = Carga completa
battery-pop-plugged-in-not-charging = Na tomada, sem carregar
battery-pop-power-saver = Economia de energia
battery-pop-performance = Desempenho
battery-pop-balanced = Equilibrado
battery-pop-battery = Bateria
battery-pop-no-battery = Sem bateria
battery-pop-battery-health = Saúde da bateria
battery-pop-power-mode = Modo de energia
battery-pop-devices = Dispositivos
battery-pop-full-in = Completa em { $time }
battery-pop-time-left = { $time } restantes
battery-pop-percent-charging = { $percent }%, carregando
battery-pop-idle-lock-settings = Configurações de inatividade e bloqueio

## Widgets on the desktop and the HUD

board-system = Sistema
board-open-app = Abrir { $app }
board-processor = Processador
board-memory = Memória
board-battery = Bateria
board-up-for = Ligado há
board-coming-up = Em breve
board-nothing-coming-up = Nada em breve
board-turn-on-a-calendar-plugin-to-see-events-here = Ative um plugin de calendário para ver eventos aqui
board-today = Hoje
board-tomorrow = Amanhã
board-all-day = Dia inteiro
board-search-apps = Pesquisar apps…
board-no-app-has-that-in-its-name = Nenhum app tem isso no nome.
board-choose-a-place-in-settings = Escolha um local nas Configurações
board-nothing-is-playing = Nada tocando
board-now-playing = Tocando agora
board-widget = Widget
board-resize-widget = Redimensionar widget
board-on-every-display = Em todas as telas
board-remove = Remover
board-its-own-size = Tamanho próprio
board-editing-the-hud = Editando o HUD
board-editing-the-desktops-widgets = Editando os widgets da área de trabalho
board-done = Concluído
board-lock-to-grid = Alinhar à grade
board-desktop = Área de trabalho
board-memory-of = { $used } de { $total } GB
board-percent-charging = { $percent }%, carregando
board-only-on = Só em { $display }
board-add = Adicionar { $widget }
board-edit = Editar
board-uptime-days = { $days } d { $hours } h
board-uptime-hours = { $hours } h { $minutes } min

## Browser colors

browser-pkexec-isnt-installed = o pkexec não está instalado
browser-the-password-wasnt-given = a senha não foi informada
browser-it-didnt-work = não funcionou

## Quick settings sliders

cc-notification = Notificação
cc-dismiss = Dispensar
cc-remove = Remover
cc-hide = Ocultar
cc-caps-lock = Caps Lock
cc-num-lock = Num Lock
cc-on = Ativado
cc-off = Desativado
cc-muted = Mudo

## The clipboard

clip-the-panels-items-can-be-dragged-between-zones-an = Os itens do painel podem ser arrastados entre as zonas, e cada zona mantém sua própria ordem quando o painel vai para outra borda.

## The clipboard pop-up

clip-pop-clipboard = Área de transferência
clip-pop-nothing-copied-yet = Nada copiado ainda
clip-pop-1-copy = 1 cópia
clip-pop-clear-all = Limpar tudo
clip-pop-pinned-copies-stay = As cópias fixadas ficam
clip-pop-pinned-when = Fixada · { $when }
clip-pop-text-and-pictures-you-copy-appear-here = Os textos e imagens que você copiar aparecem aqui
clip-pop-pinned = Fixadas
clip-pop-unpin = Desafixar
clip-pop-pin = Fixar
clip-pop-remove = Remover
clip-pop-edit-image = Editar imagem
clip-pop-put-back-on-the-clipboard = Colocar de volta na área de transferência
clip-picture-size = Imagem, { $width } × { $height }
clip-pop-copies = { $count } cópias
clip-pop-copies-pinned = { $count } cópias · { $pinned } fixadas

## Settings' choices

config-top = Topo
config-bottom = Base
config-left = Esquerda
config-right = Direita
config-none = Nenhum
config-fade = Esmaecer
config-wipe = Varrer
config-slide = Deslizar
config-spring = Mola
config-spring-soft = Suave
config-spring-medium = Média
config-spring-bouncy = Saltitante
config-unfold = Desdobrar
config-soft-focus = Foco suave
config-grow = Crescer
config-menu = Menu
config-dialog = Diálogo
config-row = Linha
config-pills = Pílulas
config-dots = Pontos
config-numbers = Números
config-squares = Quadrados
config-sliders = Controles deslizantes
config-switches = Interruptores
config-tiles = Blocos
config-gear = Engrenagem
config-grid = Grade
config-system = Sistema
config-custom = Personalizado
config-their-colors = Cores próprias
config-like-the-panel = Como o painel
config-highlight = Destaque
config-title-artist = Título · Artista
config-artist-title = Artista · Título
config-title = Título
config-no-text = Sem texto
config-volume = Volume
config-seek = Posição
config-track = Faixa
config-nothing = Nada
config-icon-percent = Ícone e porcentagem
config-icon = Ícone
config-percent = Porcentagem
config-clock = Relógio
config-weather = Clima
config-now-playing = Tocando agora
config-calendar = Calendário
config-events = Eventos
config-apps = Apps

## Network and Bluetooth pop-ups

conn-turn-off = Desativar
conn-turn-on = Ativar
conn-open-settings = Abrir configurações
conn-wi-fi-isnt-available = Wi-Fi indisponível
conn-wired-wi-fi-off = Cabeada · Wi-Fi desativado
conn-off = Desativado
conn-wired = Cabeada
conn-not-connected = Não conectado
conn-wi-fi = Wi-Fi
conn-look-for-networks-again = Procurar redes de novo
conn-connected = Conectado
conn-network-settings = Configurações de rede…
conn-turn-wi-fi-on-to-see-networks = Ative o Wi-Fi para ver as redes
conn-no-networks-found = Nenhuma rede encontrada
conn-looking-for-networks = Procurando redes…
conn-connecting = Conectando…
conn-saved = Salva
conn-secured = Protegida
conn-open = Aberta
conn-disconnect = Desconectar
conn-forget = Esquecer
conn-password = Senha
conn-join = Entrar
conn-no-bluetooth-adapter = Nenhum adaptador Bluetooth
conn-looking-for-devices = Procurando dispositivos…
conn-a-device = um dispositivo
conn-on = Ativado
conn-look-for-devices = Procurar dispositivos
conn-turn-bluetooth-on-to-see-devices = Ative o Bluetooth para ver os dispositivos
conn-my-devices = Meus dispositivos
conn-none-paired-yet = Nenhum pareado ainda
conn-other-devices = Outros dispositivos
conn-looking = Procurando…
conn-none-found-make-the-device-discoverable-then-loo = Nenhum encontrado · deixe o dispositivo visível e procure de novo
conn-bluetooth-settings = Configurações de Bluetooth…
conn-disconnecting = Desconectando…
conn-pairing = Pareando…
conn-click-to-pair = Clique para parear
conn-connected-to = Conectado a { $name }
conn-devices-connected = { $count ->
        [one] 1 dispositivo conectado
       *[other] { $count } dispositivos conectados
    }

## Screens

displays-niris-outputs-couldnt-be-read = Não foi possível ler as saídas do niri
displays-niris-outputs-couldnt-be-read-why = Não foi possível ler as saídas do niri: { $why }
displays-hyprlands-monitors-couldnt-be-read = Não foi possível ler os monitores do Hyprland
displays-cant-be-read-from = Não é possível ler as telas do { $compositor }.
displays-hyprlands-monitors-couldnt-be-read-why = Não foi possível ler os monitores do Hyprland: { $why }
comp-couldnt-keep-a-copy = não foi possível guardar uma cópia como { $file }: { $e }

## Restarts

guard-a-panic = um pânico

## Idle

## The launcher

launcher-search-apps-type-a-sum-or-for-commands = Pesquise apps, digite uma conta ou @ para comandos…
launcher-search-apps-or-type-a-sum = Pesquise apps ou digite uma conta…
launcher-search-apps-or-for-commands = Pesquise apps ou @ para comandos…
launcher-search-apps = Pesquisar apps…
launcher-search-apps-and-files-type-a-sum-or-for-commands = Pesquise apps e arquivos, digite uma conta ou @ para comandos…
launcher-search-apps-and-files-or-type-a-sum = Pesquise apps e arquivos ou digite uma conta…
launcher-search-apps-and-files-or-for-commands = Pesquise apps e arquivos ou @ para comandos…
launcher-search-apps-and-files = Pesquisar apps e arquivos…
launcher-search-in = Pesquisar em { $name }…
launcher-enter-to-copy = Enter para copiar
launcher-favorites-go-here-right-click-an-app-below-to-ad = Os favoritos ficam aqui: clique com o botão direito em um app abaixo para adicioná-lo.
launcher-favorite = Favorito
launcher-enter = Enter
launcher-text-and-pictures-you-copy-appear-here = Os textos e imagens que você copiar aparecem aqui
launcher-no-matches = Nenhum resultado
launcher-no-commands-yet-plugins-add-them = Nenhum comando ainda: os plugins os adicionam
launcher-no-command-by-that-name = Nenhum comando com esse nome
launcher-no-apps-match = Nenhum app corresponde
launcher-favorites = Favoritos
launcher-all-apps = Todos os apps
launcher-open = Abrir
launcher-remove = Remover
launcher-arrows = Setas
launcher-move = Mover
launcher-add-to-favorites = Adicionar aos favoritos
launcher-remove-from-favorites = Remover dos favoritos
launcher-remove-from-favorites-ctrl-d = Remover dos favoritos (Ctrl+D)
launcher-add-to-favorites-ctrl-d = Adicionar aos favoritos (Ctrl+D)
launcher-remove-from-favorites-2 = Remover dos favoritos
launcher-add-to-favorites-2 = Adicionar aos favoritos
launcher-unpin-from-dock = Desafixar do dock
launcher-pin-to-dock = Fixar no dock
launcher-hide-from-launcher = Ocultar do lançador
launcher-pinned-when = Fixada · { $when }
launcher-ctrl-d-or-right-click = Ctrl+D ou clique com o botão direito
launcher-clipboard-history = Histórico da área de transferência
launcher-plugin-row-words = { $label } “{ $words }”
launcher-files = Arquivos
launcher-show-in-files = Mostrar em Arquivos
launcher-ctrl-enter = Ctrl+Enter

## The lock screen

lock-cant-lock-the-screen = Não é possível bloquear a tela

## Messages

## The media player pop-up

media-pop-nothing-is-playing = Nada tocando
media-pop-music-and-videos-from-any-app-show-here = Músicas e vídeos de qualquer app aparecem aqui.
media-pop-playing = Tocando
media-pop-shuffle-on = Aleatório: ativado
media-pop-shuffle-off = Aleatório: desativado
media-pop-previous = Anterior
media-pop-next = Próxima
media-pop-pause = Pausar
media-pop-play = Reproduzir
media-pop-position = Posição
media-pop-player-volume = Volume do player
media-pop-open-app = Abrir { $app }
media-pop-show-player = Mostrar { $player }
media-pop-position-of = { $at } de { $length }

## Media players

mpris-repeat-off = Repetir: desativado
mpris-repeat-all = Repetir: tudo
mpris-repeat-this-track = Repetir: esta faixa

## Notifications

notes-edit-image-2 = Editar imagem
notes-another-notification-service-is-running-mako-dun = outro serviço de notificações está rodando (mako, dunst ou outro shell), então o Rivet Shell deixa as notificações com ele

## The notifications pop-up

notes-pop-other = Outros
notes-pop-notifications = Notificações
notes-pop-do-not-disturb-is-on-new-ones-wait-here = Não perturbe está ativado · as novas esperam aqui
notes-pop-nothing-new = Nada de novo
notes-pop-1-notification = 1 notificação
notes-pop-clear-all = Limpar tudo
notes-pop-clear-app = Limpar { $app }
notes-pop-turn-off-do-not-disturb = Desativar o Não perturbe
notes-pop-do-not-disturb-is-on-notifications-skip-the-card = Não perturbe está ativado: as notificações pulam os cartões e esperam aqui
notes-pop-youre-all-caught-up = Você está em dia
notes-pop-clear = Limpar
notes-pop-remove = Remover
notes-pop-notifications-n = { $count } notificações

## Panels

panels-spacer = Espaçador
panels-start = Início
panels-center = Centro
panels-end = Fim
panels-top = Topo
panels-middle = Meio
panels-bottom = Base
panels-compact = Compacto
panels-normal = Normal
panels-large = Grande
panels-sub-panel = Subpainel
panels-left = Esquerda
panels-right = Direita
panels-bar = Barra
panels-line = Linha
panels-arrow = Seta
panels-dots = Pontos
panels-plugin-id = { $id } (plugin)
panels-unknown-id = { $id } (desconhecido)

## Places and the trash

places-pop-downloads = Downloads
places-pop-nothing-downloaded-yet = Nada baixado ainda
places-pop-this-account-has-no-downloads-folder = Esta conta não tem pasta Downloads
places-pop-open-downloads = Abrir Downloads
places-pop-empty-the-trash = Esvaziar a Lixeira?
places-pop-keep-them = Manter
places-pop-empty-trash = Esvaziar Lixeira
places-pop-trash-is-empty = A Lixeira está vazia
places-pop-trash-1-item = Lixeira · 1 item
places-pop-trash-items = Lixeira · { $count ->
        [one] 1 item
       *[other] { $count } itens
    }
places-pop-open = Abrir
places-pop-empty-trash-2 = Esvaziar Lixeira…
places-pop-items-deleted-for-good = { $count ->
        [one] O item que está nela será excluído para sempre.
       *[other] Os { $count } itens que estão nela serão excluídos para sempre.
    }
places-pop-now = agora
places-pop-minutes-short = { $minutes } min
places-pop-hours-short = { $hours } h
places-pop-day-month = { $day } de { $month }

## Installing plugins

plugin-store-the-plugin-didnt-install = o plugin não foi instalado
plugin-store-its-plugin-conf-doesnt-say-which-program-to-run = O plugin.conf dele não diz qual programa executar, então não pode ser instalado.
plugin-store-weather = Clima
plugin-store-todays-forecast-on-the-panel-and-the-week-in-its = A previsão de hoje no painel, e a da semana no menu dele.
plugin-store-pomodoro = Pomodoro
plugin-store-a-work-timer-on-the-panel-that-tells-you-when-to = Um timer de trabalho no painel que avisa quando fazer uma pausa.
plugin-store-already-here = { $name } já existe com esse nome ({ $folder }), então este nunca seria executado.
plugin-disk-name = Espaço em disco
plugin-disk-description = Espaço livre no seu disco; clique para ver todos os discos e abrir um

## Plugins

## Administrator rights

polkit-couldnt-tell-which-login-session-this-is = não foi possível saber qual é esta sessão de login
polkit-that-password-wasnt-right-try-again = Essa senha não está certa. Tente novamente.
polkit-couldnt-check-the-password-try-again = Não foi possível verificar a senha. Tente novamente.
polkit-polkits-helper-program-isnt-installed = o programa auxiliar do polkit não está instalado
polkit-no-way-to-answer-the-helper = não há como responder ao programa auxiliar
polkit-no-way-to-hear-the-helper = não há como ouvir o programa auxiliar
polkit-authentication-is-required-to-install-software = É preciso autenticação para instalar software
polkit-password = Senha

## The power menu

power-ui-click-again = Clique de novo
power-ui-click-again-to = { $action }? Clique de novo
power-ui-power = Energia
power-ui-lock = Bloquear
power-ui-suspend = Suspender
power-ui-log-out = Encerrar sessão
power-ui-restart = Reiniciar
power-ui-shut-down = Desligar
power-ui-up-hours = Ligado há { $hours } h { $minutes } min
power-ui-lock-hint = Seus aplicativos continuam abertos atrás da sua senha.
power-ui-suspend-hint = O computador dorme até você acordá-lo.
power-ui-log-out-hint = Fecha seus aplicativos e encerra sua sessão.
power-ui-restart-hint = Fecha seus aplicativos e liga o computador de novo.
power-ui-shut-down-hint = Fecha seus aplicativos e desliga o computador.

## The power dialog

power-dialog-question = O que você quer que o computador faça?
power-dialog-turn-off = Desligar o computador
power-dialog-shutting-down-in =
    { $seconds ->
        [one] Desligando em { $seconds } segundo
       *[other] Desligando em { $seconds } segundos
    }
power-dialog-restarting-in =
    { $seconds ->
        [one] Reiniciando em { $seconds } segundo
       *[other] Reiniciando em { $seconds } segundos
    }
power-dialog-unsaved = O trabalho não salvo nos aplicativos abertos pode ser perdido.
power-dialog-cancel = Cancelar
power-dialog-shut-down-now = Desligar agora
power-dialog-restart-now = Reiniciar agora
power-dialog-key-lock = B
power-dialog-key-suspend = S
power-dialog-key-log-out = E
power-dialog-key-restart = R
power-dialog-key-shut-down = D

## Profiles

profile-this-isnt-a-rivet-shell-profile = Isto não é um arquivo de configuração do Rivet Shell.
profile-this-profile-is-from-a-newer-rivet-shell-update = Esta configuração é de um Rivet Shell mais novo. Atualize o Rivet Shell para usá-la.
profile-this-profiles-settings-are-too-long = Os ajustes desta configuração são longos demais.
profile-this-file-is-too-big-to-be-a-rivet-shell-profile = Este arquivo é grande demais para ser uma configuração do Rivet Shell.
profile-couldnt-open-the-file = Não foi possível abrir o arquivo: { $why }
profile-couldnt-save = Não foi possível salvar a configuração: { $why }
profile-couldnt-save-pictures = Não foi possível salvar as imagens da configuração: { $why }
profile-couldnt-keep-a-copy = Não foi possível guardar uma cópia da sua configuração agora, então nada mudou: { $why }
profile-this-computer = Este computador

## Quick settings

quick-off = Desativado
quick-on-wired-in-use = Ativado · cabeada em uso
quick-on = Ativado
quick-wi-fi = Wi-Fi
quick-night-light = Luz noturna
quick-night-light-other = { $program } em execução
quick-night-light-cant = Não nesta tela
quick-do-not-disturb = Não perturbe
quick-keep-awake = Manter acordado
quick-screen-stays-on = A tela fica ligada
quick-power-saver = Economia de energia
quick-performance = Desempenho
quick-balanced = Equilibrado
quick-power-mode = Modo de energia
quick-microphone = Microfone
quick-muted = Mudo
quick-floating-windows = Janelas flutuantes
quick-on-for-this-workspace = Ativado neste espaço de trabalho
quick-dark-style = Estilo escuro
quick-sound-and-display = Som e tela
quick-toggles = Botões
quick-now-playing = Tocando agora
quick-volume = Volume
quick-brightness = Brilho
quick-level = Nível
quick-lock-suspend-restart-shut-down = Bloquear, suspender, reiniciar, desligar
quick-settings = Configurações
quick-unmute = Ativar o som
quick-mute = Silenciar
quick-networks = Redes
quick-devices = Dispositivos
quick-vpn-settings = Configurações de VPN
quick-playing = Tocando
quick-previous = Anterior
quick-pause = Pausar
quick-play = Reproduzir
quick-next = Próxima
quick-up-days = Ligado há { $days } d { $hours } h
quick-up-hours = Ligado há { $hours } h { $minutes } min
quick-back = Voltar
quick-outputs = Saídas de som
quick-command-hint = Digite um ajuste: wifi off, vol 30, dark
quick-command-turn-on = Ativar { $what }
quick-command-turn-off = Desativar { $what }
quick-command-volume = Definir o volume em { $level }%
quick-command-brightness = Definir o brilho em { $level }%
quick-command-nothing = Nada corresponde a “{ $query }”

## Wi-Fi and Bluetooth radios

radio-it-didnt-work = não funcionou
radio-wrong-password = Não foi possível entrar em { $name }: senha errada?
radio-couldnt-join = Não foi possível entrar em { $name }: { $why }
radio-couldnt-connect = Não foi possível conectar: { $why }
radio-couldnt-pair = Não foi possível parear: { $why }
bt-pairing-was-turned-down = o pareamento foi recusado
bt-the-code-didnt-match = o código não conferiu
bt-the-device-didnt-answer = o dispositivo não respondeu
bt-the-device-is-no-longer-in-range = o dispositivo não está mais ao alcance
bt-the-device-didnt-take-the-file = O dispositivo não aceitou o arquivo: { $why }
bt-the-file-wasnt-sent = O arquivo não foi enviado
bt-sound-music = Música
bt-sound-calls = Chamadas, com o microfone dele
bt-sound-le-audio = LE Audio
bt-sound-off = Desativado
net-couldnt-start-the-hotspot = Não foi possível iniciar o ponto de acesso: { $why }
net-install-networkmanager-openvpn-to-import-ovpn-files = Instale o networkmanager-openvpn para importar arquivos do OpenVPN.
net-manual-needs-an-address = Digite um endereço para usar Manual.
net-that-address-doesnt-look-right = Um endereço se parece com 192.168.1.24/24 ou fd00::24/64.
net-that-gateway-doesnt-look-right = O gateway é um único endereço, como 192.168.1.1.
net-that-dns-server-doesnt-look-right = Os servidores DNS são endereços separados por vírgulas, como 1.1.1.1, 9.9.9.9.
net-this-connection-isnt-saved = Esta conexão não está salva neste computador
net-this-network-cant-be-shared-as-a-code = Não foi possível ler a senha da rede, então não há código para mostrar
net-vpn-files-end-in-conf-or-ovpn = Escolha um arquivo .conf do WireGuard ou .ovpn do OpenVPN

## Sample words in screenshots

shot-wireless-mouse = Mouse sem fio
shot-headphones = Fones de ouvido
shot-last-7-days = Últimos 7 dias
shot-sessions = Sessões
shot-messages = Mensagens
shot-tool-calls = Chamadas de ferramentas
shot-tokens = Tokens
shot-active = Ativo
shot-cost = Custo
shot-home = Casa
shot-home-5g = Casa 5G
shot-corner-caf = Café da esquina
shot-neighbours = Vizinhos
shot-library-guest = Biblioteca Visitante
shot-wired-connection-1 = Conexão cabeada 1
shot-keyboard = Teclado
shot-speaker-in-the-kitchen = Alto-falante da cozinha
shot-lighthouse-keeping-explained = A vida de faroleiro, explicada
shot-copy-finished = Cópia concluída
shot-42-files-copied-to-backups = 42 arquivos copiados para Backups
shot-open-folder = Abrir pasta
shot-calendar = Calendário
shot-team-check-in-in-10-minutes = Reunião da equipe em 10 minutos
shot-updates = Atualizações
shot-updates-are-ready = As atualizações estão prontas
shot-restart-when-it-suits-you-to-finish-installing-t = Reinicie quando for conveniente para terminar de instalá-las.
shot-screenshot-saved = Captura de tela salva
shot-shortcuts = Atalhos
shot-couldnt-reach-the-weather-service = Não foi possível acessar o serviço de clima.
shot-standup = Daily
shot-lunch-with-sam = Almoço com Sam
shot-design-review = Revisão de design
shot-gym = Academia
shot-release-planning = Planejamento da versão
shot-bins-out = Pôr o lixo para fora
shot-dentist = Dentista
shot-trip-to-the-coast = Viagem para o litoral
shot-mums-birthday = Aniversário da mãe
shot-open-the-start-page = Abrir a página inicial
shot-groups = Grupos
shot-daily = Diário
shot-mail = E-mail
shot-news = Notícias
shot-work = Trabalho
shot-tickets = Tickets
shot-docs = Documentação
shot-staging = Staging
shot-analytics = Análises
shot-projects = Projetos
shot-crates = Crates
shot-bookmarks = Favoritos
shot-bookmarks-9-links = Favoritos: 9 links
shot-notes = Notas
shot-3-open-todos = 3 tarefas abertas
shot-reply-to-sam = Responder ao Sam
shot-today = Hoje
shot-ship-the-shell = Lançar o shell
shot-new-note = Nova nota
shot-2-connections = 2 conexões
shot-photos = Fotos
shot-edit = Editar
shot-3-recent-folders = 3 pastas recentes
shot-disk-space = Espaço em disco
shot-212-gb-free-of-476-gb = 212 GB livres de 476 GB
shot-410-mb-free-of-1-gb = 410 MB livres de 1 GB

## Softcore

softcore-no-settings-in-the-description = nenhuma configuração na descrição

## Softcore's workspaces

softcore-live-columns = Colunas
softcore-live-rows = Linhas
softcore-live-floating = Flutuantes
softcore-live-no-display-has-the-focus = Nenhuma tela está em foco.
softcore-live-the-focused-display-wasnt-found = A tela em foco não foi encontrada.

## The Softcore pop-up

softcore-pop-gaps-between-windows = Espaços entre as janelas
softcore-pop-display = Tela
softcore-pop-set-this-display-up-on-the-displays-page-first = Configure esta tela na página Telas primeiro.
softcore-pop-scale = Escala
softcore-pop-smaller = Menor
softcore-pop-larger = Maior
softcore-pop-resolution = Resolução
softcore-pop-higher = Maior
softcore-pop-lower = Menor
softcore-pop-refresh-rate = Taxa de atualização
softcore-pop-faster = Mais rápida
softcore-pop-slower = Mais lenta
softcore-pop-go-back = Voltar
softcore-pop-keep = Manter
softcore-pop-reading = Lendo…
softcore-pop-layout-of-this-workspace = Layout deste espaço de trabalho
softcore-pop-back-to-the-displays-layout = Voltar ao layout da tela
softcore-pop-back-to-px = Voltar para { $px } px
softcore-pop-title-bars = Barras de título
softcore-pop-display-settings = Configurações de tela…
softcore-pop-displays = Telas
softcore-pop-off = Desativado
softcore-pop-floating-windows = Janelas flutuantes
softcore-pop-all-windows = Todas as janelas
softcore-pop-goes-back-in = Volta em { $seconds } s
softcore-pop-workspace-on = Espaço de trabalho { $name } em { $display }
softcore-pop-workspace = Espaço de trabalho { $name }
softcore-pop-softcore-settings = Configurações do Softcore…
softcore-program-couldnt-be-run = Não foi possível executar o programa do Softcore ({ $e })

## The sound pop-up

sound-pop-volume = Volume
sound-pop-mute = Silenciar
sound-pop-mute-the-microphone = Silenciar o microfone
sound-pop-unmute = Ativar o som
sound-pop-muted = Mudo
sound-pop-in-use = Em uso
sound-pop-use-this-microphone = Usar este microfone
sound-pop-play-sound-here = Tocar o som aqui
sound-pop-no-output = Nenhuma saída
sound-pop-sound = Som
sound-pop-sound-settings = Configurações de som
sound-pop-reading = Lendo…
sound-pop-no-sound-devices = Nenhum dispositivo de som
sound-pop-output = Saída
sound-pop-input = Entrada
sound-pop-apps = Apps
sound-pop-plays-on = Toca em { $device }
sound-pop-plays-on-move = Toca em { $device } · clique para mover para { $next }
sound-pop-muted-device = { $device } · mudo

## Panel styles

style-surface = Superfície
style-primary = Primária
style-secondary = Secundária
style-tertiary = Terciária
style-primary-container = Contêiner primário
style-secondary-container = Contêiner secundário
style-tertiary-container = Contêiner terciário
style-surface-low = Superfície baixa
style-surface-high = Superfície alta
style-surface-highest = Superfície mais alta
style-error = Erro
style-outline = Contorno

## The session

sys-your-compositor = seu compositor

## The system tray

tray-status = Status
tray-chat = Chat
tray-sync = Sincronização
tray-games = Jogos
tray-open-chat = Abrir chat
tray-start-with-the-computer = Iniciar com o computador
tray-online = Online
tray-away = Ausente
tray-check-for-updates = Procurar atualizações
tray-quit = Sair

## Tray menus

tray-ui-no-menu = Nenhum menu
tray-ui-open-folder = Abrir pasta
tray-ui-back = Voltar

## Shared pieces: dates, calendars, lists

ui-join = Entrar
ui-join-meeting = Entrar na reunião
ui-join-service = Entrar pelo { $service }
ui-downloads = Downloads
ui-trash = Lixeira
ui-back = Voltar
ui-nothing-to-show = Nada para mostrar
ui-close = Fechar
ui-back-to-this-month = Voltar para este mês
ui-today = Hoje
ui-nothing-on-this-day = Nada neste dia
ui-all-day = Dia inteiro
ui-open = Abrir
ui-move-left = Mover para a esquerda
ui-move-right = Mover para a direita
ui-unpin-from-dock = Desafixar do dock
ui-pin-to-dock = Fixar no dock
# The panel clock's weekday, month and day: a strftime pattern, keep the % codes.
clock-weekday-month-day = %a, %-d de %b
clock-weekday-day-month = %A, %-d de %B
ui-now = agora
ui-minutes-short = { $minutes } min
ui-hours-short = { $hours } h
ui-weekday-month-day = { $weekday }, { $day } de { $month }
ui-weekday-day-month = { $weekday }, { $day } de { $month }
ui-month-year = { $month } de { $year }
ui-weekday-letters = { $day ->
        [1] Se
        [2] Te
        [3] Qa
        [4] Qi
        [5] Sx
        [6] Sá
       *[7] Do
    }
ui-more = mais { $count }

## Power modes

upower-under-a-minute = menos de um minuto
upower-minutes = { $minutes } min
upower-hours = { $hours } h
upower-hours-minutes = { $hours } h { $minutes } min

## Your picture

user-the-picture-is-empty = a imagem está vazia

## VPNs

vpn-it-didnt-work = não funcionou
vpn-not-signed-in = Sem login
vpn-connected = Conectada
vpn-waiting-to-be-let-in-by-the-networks-owner = Esperando o dono da rede liberar a entrada
vpn-no-network-has-this-id = Nenhuma rede tem este ID
vpn-connecting = Conectando…
vpn-this-users-home-folder-isnt-known = a pasta pessoal deste usuário é desconhecida
vpn-the-home-folders-name-has-a-quote-in-it = o nome da pasta pessoal tem aspas
vpn-pkexec-isnt-installed = o pkexec não está instalado
vpn-the-password-wasnt-given = a senha não foi informada
vpn-no-such-vpn = essa VPN não existe
vpn-office = Escritório
vpn-travel = Viagem
vpn-connected-example-com-100-64-0-12 = Conectada · example.com · 100.64.0.12
vpn-connected-10-147-20-5 = Conectada · 10.147.20.5
vpn-connected-by-another = Conectada · { $label } · ativada por outro programa
vpn-connected-label = Conectada · { $label }
vpn-tailscale-needs-your-permission-first = O Tailscale precisa da sua permissão primeiro

## Wallpaper

wall-matugen-isnt-installed = O matugen não está instalado
wall-matugen-failed = O matugen falhou

## The wallpaper picker

wall-pick-folder = Pasta
wall-pick-open = Abrir
wall-pick-open-the-folder-in-the-file-manager = Abrir a pasta no gerenciador de arquivos
wall-pick-choose = Escolher…
wall-pick-pick-the-folder-with-the-file-picker = Escolher a pasta com o seletor de arquivos
wall-pick-wallpaper-folder = Pasta de papéis de parede
wall-pick-a-folder-used-before = Uma pasta usada antes
wall-pick-a-usual-place-for-wallpapers = Um lugar comum para papéis de parede
wall-pick-this-folder-doesnt-exist = Esta pasta não existe.
wall-pick-looking-for-pictures = Procurando imagens…
wall-pick-no-jpeg-png-or-webp-pictures-here-or-in-its-subf = Nenhuma imagem JPEG, PNG ou WebP aqui nem nas subpastas um nível abaixo.
wall-pick-find-by-name = Procurar pelo nome…
wall-pick-pictures = { $count ->
        [one] 1 imagem
       *[other] { $count } imagens
    }
wall-pick-pictures-inside = { $count ->
        [one] 1 imagem
       *[other] { $count } imagens
    }, algumas { $folders ->
        [one] em uma pasta
       *[other] em { $folders } pastas
    } dentro

## Weather

weather-clear = Céu limpo
weather-mostly-clear = Predominantemente limpo
weather-partly-cloudy = Parcialmente nublado
weather-overcast = Encoberto
weather-fog = Neblina
weather-drizzle = Garoa
weather-freezing-drizzle = Garoa congelante
weather-light-rain = Chuva fraca
weather-rain = Chuva
weather-heavy-rain = Chuva forte
weather-freezing-rain = Chuva congelante
weather-light-snow = Neve fraca
weather-snow = Neve
weather-heavy-snow = Neve forte
weather-snow-grains = Grãos de neve
weather-showers = Pancadas de chuva
weather-heavy-showers = Pancadas fortes
weather-snow-showers = Pancadas de neve
weather-thunderstorm = Tempestade
weather-thunderstorm-with-hail = Tempestade com granizo
weather-cloudy = Nublado
weather-today = Hoje
weather-choose-a-place-in-settings = Escolha um local nas Configurações.
weather-reading-the-weather = Lendo o clima…
weather-install-curl-to-look-up-places = Instale o curl para procurar lugares.
weather-couldnt-reach-the-weather-service-check-the-conn = Não foi possível acessar o serviço de clima. Verifique a conexão e tente novamente.
weather-couldnt-reach-the-weather-service = Não foi possível acessar o serviço de clima.
weather-install-curl-to-read-the-weather = Instale o curl para ler o clima.

## The weather pop-up

weather-ui-now = Agora
weather-ui-weather = Clima
weather-ui-no-place-chosen = Nenhum local escolhido
weather-ui-refresh-now = Atualizar agora
weather-ui-weather-from-open-meteo = Clima do Open-Meteo
weather-ui-feels-like = Sensação de { $temp }
weather-ui-wind = Vento { $speed }
weather-ui-humidity = Umidade { $percent }%
weather-ui-couldnt-update = Não foi possível atualizar · última leitura { $ago }
weather-ui-read-ago = Lido { $ago } · Open-Meteo
weather-ui-rain = Chuva { $percent }%

## Starting up

wl-desktop = Área de trabalho
wl-panel = Painel
wl-dock = Dock
wl-pop-up = Pop-up
wl-notifications = Notificações
wl-level = Nível
wl-screen-dimming = Escurecimento da tela
wl-screen-corner = Canto da tela

## Settings

settings-system-user = Perfil
settings-online-accounts = Contas online
settings-import-export = Importar / exportar
settings-wallpaper = Papel de parede
settings-appearance = Aparência
settings-appearance-style-and-colors = Estilo e cores
settings-appearance-windows = Janelas
settings-applications = Cores dos apps
settings-network = Rede
settings-sound = Som
settings-panels = Painéis
settings-dock = Dock
settings-widgets = Widgets
settings-launcher = Inicializador
settings-notifications = Notificações
settings-clipboard = Área de transferência
settings-default-apps = Apps padrão
settings-displays = Telas
settings-idle-lock = Inatividade e bloqueio
settings-plugins = Plugins
settings-about = Sobre
settings-about-docs = Documentação
settings-about-report-a-problem = Relatar um problema
set-shortcuts-softcore-has-these-keys = Estas são as teclas do Softcore. Mude-as aqui.
set-shortcuts-change = Mudar
set-shortcuts-press-the-new-keys = Pressione as novas teclas
set-shortcuts-with-key = Com { $key }
set-shortcuts-hold-a-key-with-it = Segure { $key }, Ctrl ou Alt enquanto pressiona a tecla.
set-shortcuts-no-keys = Sem teclas
set-shortcuts-keys-already-do = { $keys } já é usado para: { $what }
set-shortcuts-use-them-here = Usar aqui
set-shortcuts-keyboard-key = Tecla do teclado
settings-shortcuts = Atalhos
settings-simple = Simples
settings-advanced = Avançado
settings-simple-folds-fine-controls-into-presets-advanced = Simples reúne os ajustes finos em predefinições. Avançado mostra todos os controles.
settings-all-settings = Todas as configurações
settings-search-settings = Pesquisar configurações
settings-pictures-and-drawings = Fotos e desenhos
settings-launcher-icon = Ícone do inicializador
settings-a-new-picture = Uma nova imagem
settings-speed = Velocidade
settings-takes = Dura
settings-the-new-picture-replaces-the-old-at-once = A nova imagem substitui a antiga na hora.
settings-the-new-picture-fades-in-over-the-old = A nova imagem aparece aos poucos sobre a antiga.
settings-a-soft-edge-sweeps-across-left-to-right = Uma borda suave passa pela tela, da esquerda para a direita.
settings-the-new-picture-comes-in-from-the-right-pushing = A nova imagem entra pela direita, empurrando a antiga para fora.
settings-the-new-picture-opens-from-the-middle-in-a-circl = A nova imagem se abre do centro em um círculo.
settings-style = Estilo
settings-retro = Retrô
settings-glass-draws-the-shell-and-every-rivet-app-on-see = Vidro desenha o shell e os apps da Rivetsoft em superfícies transparentes sobre um desfoque do que está atrás.
settings-warm-beige-with-beveled-buttons-and-title-bars = Bege quente com botões chanfrados e barras de título que vão do azul ao verde-azulado, como as áreas de trabalho do fim dos anos 90.
settings-glass = Vidro
settings-tint = Tonalidade
settings-reduce-transparency = Reduzir a transparência
settings-glowing-buttons = Botões que brilham
settings-glowing-buttons-about = Os botões principais brilham no seu destaque quando você aponta para eles, e Excluir e Remover brilham em vermelho.
settings-retro-draws-the-shell-and-every-rivet-app-with-q = Retrô desenha o shell e os apps da Rivetsoft com contornos discretos, sombras duras e títulos em etiquetas.
settings-retro-draws-the-shell-and-every-rivet-app-with-i = Retrô desenha o shell e os apps da Rivetsoft com contornos de tinta, sombras duras e títulos em etiquetas.
settings-other-theme-colors = Outras cores do tema
settings-accent-only = Só o destaque
settings-some = Algumas
settings-a-lot = Muitas
settings-accent = Destaque
settings-everything-highlighted = Tudo o que é destacado
settings-everything-else-highlighted = Todo o resto que é destacado
settings-secondary = Secundária
settings-switches-and-quick-settings-that-are-on-the-memo = Chaves e configurações rápidas ativadas, a barra de memória
settings-switches-and-quick-settings-that-are-on-the-memo-2 = Chaves e configurações rápidas ativadas, a barra de memória, controles deslizantes, o item selecionado em uma lista
settings-tertiary = Terciária
settings-notifications-the-battery-bar = Notificações, a barra da bateria
settings-notifications-the-battery-bar-running-app-dots-n = Notificações, a barra da bateria, os pontos de apps abertos, Tocando agora
settings-not-used = Não usada
settings-not-on-a-panel = { $item } não está em nenhum painel. Adicione-o com "Adicionar item" para mudar como ele aparece.
settings-not-installed = { $name } (não instalado)
settings-install-in-rivet-manager = Instalar no Rivet Manager
settings-update-rivets-colors = Atualizar as cores do Rivet
settings-updates-rivets-colors-in-matugen-and-recolors-th = Atualiza as cores do Rivet no matugen e recolore a área de trabalho agora
settings-template-updated-remaking-the-colors-now = Modelo atualizado. Refazendo as cores agora.
settings-template-updated-the-colors-change-the-next-time = Modelo atualizado. As cores mudam na próxima vez que o matugen rodar.
settings-this-theme-has-no-secondary-or-tertiary-color-so = Este tema não tem cor secundária nem terciária, então o Rivet as cria a partir do destaque.
settings-font = Fonte
settings-text-size = Tamanho do texto
settings-like-the-desktop = Como a área de trabalho
settings-like-the-desktop-name = Como a área de trabalho ({ $name })
settings-small = Pequeno
settings-medium = Médio
settings-large = Grande
settings-keep-a-history-of-what-you-copy = Manter um histórico do que você copia
settings-turning-this-off-forgets-every-copy-pinned-ones = Desativar isto esquece todas as cópias, inclusive as fixadas.
settings-copies-to-keep = Cópias a manter
settings-pinned-copies-dont-count-toward-this = Cópias fixadas não contam para este limite.
settings-keep-the-history-after-a-restart = Manter o histórico depois de reiniciar
settings-its-saved-on-this-computer-readable-only-by-your = Fica salvo neste computador, legível só pela sua conta.
settings-add-the-clipboard-item-on-the-panels-page-or-typ = Adicione o item Área de transferência na página Painéis, ou digite @clip no inicializador.
settings-after-a-screenshot = Depois de uma captura de tela
settings-show-a-notification = Mostrar uma notificação
settings-this-works-while-the-shell-shows-apps-notificati = Isso funciona enquanto o shell mostra as notificações dos apps.
settings-install-rivet-snip-to-edit-screenshots = Instale o Rivet Snip para editar capturas de tela.
settings-the-notification-goes-to-the-history-in-quick-se = A notificação vai para o histórico nas configurações rápidas.
settings-show-apps-notifications = Mostrar as notificações dos apps
settings-past-notifications-stay-in-quick-settings = Notificações anteriores ficam nas configurações rápidas.
settings-where = Onde
settings-by-the-panel = Junto ao painel
settings-top-left = Superior esquerdo
settings-top-right = Superior direito
settings-bottom-left = Inferior esquerdo
settings-bottom-right = Inferior direito
settings-width = Largura
settings-narrow = Estreita
settings-wide = Larga
settings-stays = Fica
settings-stays-for = Fica por
settings-at-most = No máximo
settings-on-screen =  na tela
settings-apps-that-ask-for-their-own-time-keep-it-and-urg = Apps que pedem um tempo próprio ficam com ele, e as urgentes ficam até você fechá-las.
settings-show-volume-and-brightness-as-they-change = Mostrar o volume e o brilho quando mudam
settings-show-caps-lock-and-num-lock-turning-on-and-off = Mostrar quando Caps Lock e Num Lock ligam e desligam
settings-top = Em cima
settings-middle = No meio
settings-bottom = Embaixo
settings-size = Tamanho
settings-bar-color = Cor da barra
settings-like-sliders = Como os controles deslizantes
settings-primary = Primária
settings-warmth = Temperatura
settings-turn-night-light-on-in-quick-settings = Ative a Luz noturna nas configurações rápidas.
settings-bind-these-in-your-compositors-settings = Associe estes nas configurações do seu compositor.
settings-the-launcher = O inicializador
settings-quick-settings = Configurações rápidas
settings-volume = Volume
settings-brightness = Brilho
settings-music-and-video = Música e vídeo
settings-do-not-disturb = Não perturbe
settings-the-clipboard-history = O histórico da área de transferência
settings-another-wallpaper = Outro papel de parede
settings-volume-up = Aumentar o volume
settings-volume-down = Diminuir o volume
settings-mute = Silenciar o som
settings-brightness-up = Aumentar o brilho
settings-brightness-down = Diminuir o brilho
settings-play-pause = Reproduzir ou pausar
settings-next-track = Próxima faixa
settings-previous-track = Faixa anterior
settings-random-wallpaper = Papel de parede aleatório
settings-next-wallpaper = Próximo papel de parede
settings-previous-wallpaper = Papel de parede anterior
settings-the-power-menu = O menu de energia
settings-lock-the-screen = Bloquear a tela
settings-show-the-dock = Mostrar o dock
settings-icon-size = Tamanho dos ícones
settings-pt =  pt
settings-hide = Ocultar
settings-never = Nunca
settings-auto-hide = Ocultar automaticamente
settings-smart-hide = Ocultar inteligente
settings-the-dock-slides-away-until-you-move-the-pointer = O dock se recolhe até você levar o ponteiro à borda inferior.
settings-the-dock-shows-on-an-empty-workspace-and-slides = O dock aparece em um espaço de trabalho vazio e se recolhe quando uma janela abre.
settings-smart-hide-needs-niri-hyprland-or-mango-here-it = Ocultar inteligente precisa do niri, Hyprland ou mango; aqui funciona como Ocultar automaticamente.
settings-keep-windows-clear-of-the-dock = Manter as janelas longe do dock
settings-a-dot-under-apps-with-windows-open = Um ponto sob apps com janelas abertas
settings-show-open-apps-that-arent-pinned = Mostrar apps abertos que não estão fixados
settings-downloads-and-trash-at-the-end = Downloads e Lixeira no final
settings-unpin = Desafixar
settings-move-right = Mover para a direita
settings-move-right-2 = Mover para a direita
settings-move-left = Mover para a esquerda
settings-move-left-2 = Mover para a esquerda
settings-find-an-app-to-pin = Procurar um app para fixar…
settings-pin = Fixar…
settings-pin-an-app = Fixar um app
settings-none-yet = Nenhum ainda
settings-side = Lado
settings-left = Esquerda
settings-right = Direita
settings-editing-shows-the-desktop-over-your-windows-drag = Editar mostra a área de trabalho sobre suas janelas. Arraste um widget para movê-lo e o canto dele para redimensioná-lo.
settings-edit-widgets = Editar widgets
settings-reset-positions = Redefinir posições
settings-puts-the-widgets-back-at-their-own-sizes-on-the = Devolve os widgets aos seus tamanhos originais, no lado escolhido acima
settings-a-screen-of-widgets-that-opens-over-your-windows = Uma tela de widgets que abre sobre suas janelas: apps, o calendário, o que está tocando e mais.
settings-open-from-a-corner = Abrir a partir de um canto
settings-off = Desativado
settings-edit-the-hud = Editar o HUD
settings-edit-image-opens-in = Editar imagem, na notificação, abre a imagem no { $name }.
settings-reset-the-hud = Redefinir o HUD
settings-puts-back-the-widgets-a-new-setup-has-where-it-h = Devolve os widgets de uma configuração nova, onde ela os tem
settings-to-open-it-with-a-key-bind-this-in-your-composit = Para abri-lo com uma tecla, associe isto nas configurações do seu compositor.
settings-open-the-hud = Abrir o HUD
settings-open-in = Abrir no { $name }
settings-the-weather-widget-has-no-place-yet = O widget do tempo ainda não tem um lugar.
settings-weather-place-and-units = Lugar e unidades do tempo
settings-a-panel-dock-widgets-and-wallpaper-for-wayland-d = Painel, dock, widgets e papel de parede para áreas de trabalho Wayland.
settings-couldnt-save-the-style = Não foi possível salvar o estilo: { $e }
# The Cursor card on Appearance: the choice that gives the cursors of the style chosen above.
settings-cursor-match-style = Seguir o estilo
# Under a cursor theme that came with the computer rather than with Rivet or a plugin.
settings-cursor-system = Sistema
# The cursor's size, beside a slider in pixels.
settings-cursor-size = Tamanho
settings-matugen-out-of-date = As cores do Rivet no matugen estão desatualizadas. Atualize-as para ter a gama completa.
settings-couldnt-update-matugens-template = Não foi possível atualizar o modelo do matugen: { $e }
settings-that-picture-couldnt-be-used = Não foi possível usar essa imagem: { $e }
settings-rivet-menu-icon = Ícone do menu Rivet

## Settings: browser colors

set-browser-colors-chromium-chrome-brave-edge-and-helium-can-take-t = Chromium, Chrome, Brave, Edge e Helium podem usar a cor do tema. Nenhum deles está instalado.
set-browser-colors-the-browser-changes-with-the-wallpaper-and-its-m = O navegador muda com o papel de parede, e o menu dele diz que é gerenciado pela sua organização.
set-browser-colors-allow = Permitir
set-browser-colors-color = Cor
set-browser-colors-windows = Janelas
set-browser-colors-accent = Destaque
set-browser-colors-shade = Tom
set-browser-colors-as-it-is = Como está
set-browser-colors-darker = Mais escuro
set-browser-colors-the-browser-draws-its-toolbar-a-step-lighter-tha = O navegador desenha a barra de ferramentas um tom mais claro que a janela, então a barra continua cinza-escura.
set-browser-colors-the-whole-browser-window-takes-the-accent-which = A janela inteira do navegador usa o destaque, que é vivo na maioria dos temas.
set-browser-colors-the-browser-takes-the-color-of-the-desktops-wind = O navegador usa a cor das janelas da área de trabalho, então fica escuro quando elas estão, com o destaque nos botões.
set-browser-colors-helium-keeps = O Helium mantém a cor das janelas da área de trabalho, para que as abas na lateral não fiquem pretas.
set-browser-colors-in-the-themes-color = { $browsers } na cor do tema
set-browser-colors-password-once = O Rivet pede sua senha uma vez, para poder definir a cor do navegador.
set-browser-colors-that-didnt-work = Não deu certo: { $why }.
set-browser-colors-percent-darker = { $percent }% mais escuro
set-browser-colors-percent-lighter = { $percent }% mais claro

## Settings: Burrow Bubble

set-burrow-page-burrow-bubble-is-a-server-you-host-yourself-pair = O Burrow Bubble é um servidor que você mesmo hospeda. Pareie este computador com ele para manter seus apps da Rivetsoft iguais em todos os dispositivos.
set-burrow-page-save-your-desktop-setup-to-burrow-bubble-then-pu = Salve a configuração da sua área de trabalho no Burrow Bubble e depois baixe-a em outro computador.
set-burrow-page-open-import-export = Abrir Importar / exportar
set-burrow-page-notes-calendar-bookmarks-edit-and-terminal-sync = Notes, Calendar, Bookmarks, Edit e Terminal sincronizam assim que forem instalados.
set-burrow-page-sync-is-off = A sincronização está desativada.
set-burrow-page-turn-each-apps-sync-on-or-off-in-its-preferences = Ative ou desative a sincronização de cada app nas Preferências dele ou no Rivet Manager.

## Settings: colors

set-colors-from-the-wallpaper = Do papel de parede
set-colors-a-palette = Uma paleta
set-colors-an-accent = Um destaque
set-colors-colors-come-from-the-wallpaper-in-the-shell-and = As cores vêm do papel de parede, no shell e em todo app que lê as cores da área de trabalho.
set-colors-a-ready-made-color-set-for-the-shell-and-every-r = Um conjunto de cores pronto para o shell e os apps da Rivetsoft.
set-colors-light-or-dark-an-accent-and-a-surface-color-for = Claro ou escuro, uma cor de destaque e uma de superfície, para o shell e os apps da Rivetsoft.
set-colors-base = Base
set-colors-card = Cartão
set-colors-panel = Painel
set-colors-pop-up = Pop-up
set-colors-text = Texto
set-colors-muted = Suave
set-colors-primary = Primária
set-colors-secondary = Secundária
set-colors-tertiary = Terciária
set-colors-button = Botão
set-colors-make-colors-with-matugen-when-the-wallpaper-chan = Criar cores com o matugen quando o papel de parede mudar
set-colors-make-colors-from-the-wallpaper = Criar cores a partir do papel de parede
set-colors-the-shell-follows-the-colors-another-theme-tool = O shell segue as cores que outra ferramenta de temas define para a área de trabalho.
set-colors-matugen-isnt-installed-so-no-colors-are-made-pic = Instale o matugen para criar cores a partir do papel de parede, ou escolha uma paleta.
set-colors-light-or-dark = Claro ou escuro
set-colors-dark = Escuro
set-colors-light = Claro
set-colors-color-style = Estilo de cor
set-colors-scheme = Esquema
set-colors-contrast = Contraste
set-colors-lower-for-softer-colors-higher-for-stronger-ones = Mais baixo para cores mais suaves, mais alto para cores mais fortes
set-colors-made-from = Criadas a partir de
set-colors-the-shared-picture = A imagem compartilhada
set-colors-add-rivets-colors-to-matugen = Adicionar as cores do Rivet ao matugen
set-colors-follow-system = Seguir o sistema
set-colors-accent = Destaque
set-colors-surface = Superfície
set-colors-tint-the-surface-with-the-accent = Tingir a superfície com o destaque
set-colors-any-color = Qualquer cor
set-colors-from-the-accent = A partir do destaque
set-colors-screens-picture = Imagem de { $screen }
set-colors-screen-shows-the-shared-picture = { $screen } (mostra a imagem compartilhada)
set-colors-rivet-apps = Apps da Rivetsoft
set-colors-rivet-apps-then-change-color = Os apps da Rivetsoft passam a mudar de cor com o papel de parede, como o resto da área de trabalho
set-colors-couldnt-update-matugens-config = Não foi possível atualizar a configuração do matugen: { $e }

## Settings: network and Bluetooth

set-connect-wi-fi = Wi-Fi
set-connect-wi-fi-isnt-available-on-this-computer = O Wi-Fi não está disponível neste computador.
set-connect-turn-wi-fi-on-to-see-networks = Ative o Wi-Fi para ver as redes.
set-connect-no-networks-found = Nenhuma rede encontrada.
set-connect-looking-for-networks = Procurando redes…
set-connect-look-again = Procurar de novo
set-connect-disconnecting = Desconectando…
set-connect-connected = Conectado
set-connect-connecting = Conectando…
set-connect-not-connected = Não conectado
set-connect-no-cable-plugged-in = Nenhum cabo conectado
set-connect-ethernet = Ethernet
set-connect-disconnect = Desconectar
set-connect-connect = Conectar
set-connect-saved = Salva
set-connect-secured = Protegida
set-connect-open = Aberta
set-connect-join = Entrar
set-connect-forget = Esquecer
set-connect-forgets-the-password-so-joining-asks-for-it-agai = Esquece a senha, então entrar pede a senha de novo.
set-connect-password = Senha
set-connect-cancel = Cancelar
set-connect-no-bluetooth-adapter-was-found-on-this-computer = Nenhum adaptador Bluetooth foi encontrado neste computador.
set-connect-turn-bluetooth-on-to-see-devices = Ative o Bluetooth para ver os dispositivos.
set-connect-none-paired-yet-pair-one-from-the-devices-nearby = Nenhum pareado ainda. Pareie um dos dispositivos por perto.
set-connect-looking-for-devices = Procurando dispositivos…
set-connect-none-found-make-the-device-discoverable-then-loo = Nenhum encontrado. Deixe o dispositivo visível e procure de novo.
set-connect-looking = Procurando…
set-connect-pairing = Pareando…
set-connect-pair = Parear
set-connect-removes-the-pairing-so-the-device-has-to-be-pair = Remove o pareamento, então o dispositivo terá de ser pareado de novo.
set-connect-gbps = { $speed } Gb/s
set-connect-mbps = { $speed } Mb/s
set-connect-ethernet-device = Ethernet ({ $device })
set-net-details = Detalhes
set-net-join-by-itself = Conectar automaticamente
set-net-metered = Limitada
set-net-apps-that-check-hold-back-big-downloads-on-a-metered = Os apps que verificam isso adiam downloads grandes em uma conexão limitada.
set-net-automatic = Automático
set-net-automatic-dhcp = Automático (DHCP)
set-net-manual = Manual
set-net-off = Desativado
set-net-yes = Sim
set-net-no = Não
set-net-none = Nenhum
set-net-address = Endereço
set-net-gateway = Gateway
set-net-dns-servers = Servidores DNS
set-net-from-the-network = Da rede
set-net-proxy = Proxy
set-net-setup-address = Endereço de configuração
set-net-where-the-proxys-setup-file-is-empty-the-network-s = O endereço do arquivo de configuração do proxy. Deixe vazio para usar o da rede.
set-net-apply = Aplicar
set-net-share = Compartilhar
set-net-close = Fechar
set-net-shows-a-code-a-phones-camera-reads-to-join = Mostra um código que a câmera de um celular lê para entrar na rede.
set-net-code-to-join = Código para entrar em { $name }
set-net-point-a-phones-camera-at-the-code-to-join = Aponte a câmera de um celular para o código para entrar em { $name }.
set-net-join-another-network = Entrar em outra rede
set-net-for-a-network-that-hides-its-name-or-signs-you-in = Para uma rede que oculta o nome ou pede um nome de usuário para entrar.
set-net-network-name = Nome da rede
set-net-security = Segurança
set-net-password-wpa3-only = Senha, somente WPA3
set-net-enterprise = Enterprise
set-net-sign-in-with = Entrar com
set-net-a-certificate-tls = Um certificado (TLS)
set-net-password-sent-as = Senha enviada como
set-net-username = Nome de usuário
set-net-your-certificate = Seu certificado
set-net-your-key = Sua chave
set-net-keys-password = Senha da chave
set-net-networks-certificate = Certificado da rede
set-net-choose-a-file = Escolher um arquivo
set-net-without-its-certificate-the-network-isnt-checked-bef = Sem o certificado dela, a rede não é verificada antes de sua senha ser enviada.
set-net-hotspot = Ponto de acesso
set-net-8-characters-or-more = 8 caracteres ou mais
set-net-shares-this-computers-connection-wi-fi-leaves-its-ow = Compartilha a conexão deste computador. O Wi-Fi sai da própria rede enquanto o ponto de acesso está ativado.
set-bt-battery = Bateria { $pct }%
set-bt-connect-by-itself = Conectar automaticamente
set-bt-the-device-connects-when-its-on-and-in-range = O dispositivo se conecta sem perguntar quando está ligado e ao alcance.
set-bt-does-name-show-code = { $name } mostra { $code }?
set-bt-dont-pair = Não parear
set-bt-type-code-on-name-then-press-enter = Digite { $code } em { $name } e pressione Enter nele.
set-bt-the-devices-pin = O PIN do dispositivo, geralmente 0000
set-bt-the-code-the-device-shows = O código que o dispositivo mostra
set-bt-sound = Som
set-bt-send-a-file = Enviar um arquivo
set-bt-install-bluez-obex-to-send-files = Instale o bluez-obex (bluez-obexd em alguns sistemas) para enviar arquivos.
set-bt-sending = Enviando…
set-bt-sending-pct = Enviando… { $pct }%
set-bt-sent = Enviado.

## Settings: controls

set-controls-reset = Redefinir
set-controls-copy = Copiar

## Settings: default apps

set-default-apps-none-chosen = Nenhum escolhido
set-default-apps-every-app-that-opens-links-and-files-follows-the = Todo app que abre links e arquivos segue estas escolhas, não só os do Rivet.
set-default-apps-no-app-installed = Nenhum app instalado para { $lower }
set-default-apps-couldnt-change = Não foi possível mudar o app padrão para { $lower }: { $e }.

## Settings: screens

set-displays-changes-not-kept-the-screens-are-back-as-they-we = Mudanças não mantidas. As telas voltaram a ser como eram.
set-displays-keep-these-display-settings = Manter estas configurações de tela?
set-displays-keep-within = Depois de aplicar, mantenha as mudanças em até { $n } segundos, ou elas serão desfeitas.
set-displays-go-back = Voltar
set-displays-keep = Manter
set-displays-kept = Mantidas.
set-displays-no-screens-found = Nenhuma tela encontrada.
set-displays-arrangement = Disposição
set-displays-off = Desligada
set-displays-two-screens-overlap-drag-them-apart-then-apply = Duas telas se sobrepõem. Separe-as arrastando e depois aplique.
set-displays-drag-each-screen-to-where-it-sits-on-your-desk-o = Arraste cada tela para onde ela fica na sua mesa, ou mova-a com Alt e as setas.
set-displays-use-this-screen = Usar esta tela
set-displays-your-only-active-screen-cant-be-turned-off = Sua única tela ativa não pode ser desligada
set-displays-resolution = Resolução
set-displays-its-own = {"  "}(própria)
set-displays-refresh-rate = Taxa de atualização
set-displays-scale = Escala
set-displays-rotation = Rotação
set-displays-none = Nenhuma
set-displays-variable-refresh-rate = Taxa de atualização variável
set-displays-matches-the-screen-to-the-apps-frame-rate-freesy = Ajusta a tela à taxa de quadros do app (FreeSync, G-Sync)
set-displays-apply = Aplicar
set-displays-reset = Redefinir
set-displays-discard-unapplied-changes = Descartar mudanças não aplicadas
set-displays-set-them-in = As telas podem ser configuradas aqui no niri e no Hyprland. Esta sessão roda { $comp }, então configure-as nas configurações do próprio { $comp }.
set-displays-goes-back-in = Volta em { $n } { $n ->
    [one] segundo
   *[other] segundos
}.
set-displays-screen-n = Tela { $n }
set-displays-alt-and-arrows-move-it = Alt e as setas a movem
set-displays-looks-like = Parece { $w } × { $h }
set-displays-doesnt-include = { $file } ainda não inclui { $ours }, então nada configurado aqui apareceria.
set-displays-add-the-include = Adicionar o include a { $file }
set-displays-added-original-saved = Adicionado. O original foi salvo como { $file }.rivet-backup.
set-displays-adds-one-line = Adiciona uma linha ao final de { $file }, depois de salvar uma cópia dele.
set-displays-leave-the-screens-to = Deixar as telas com { $comp }
set-displays-stop-setting-screens-here = Parar de configurar as telas aqui e deixar { $comp } gerenciá-las de novo
set-displays-sets-the-screens-again = { $comp } volta a configurar as telas.
set-displays-hz = { $hz } Hz
set-displays-hdr = HDR
set-displays-show-hdr = Mostrar esta tela em HDR
set-displays-hdr-unavailable = O HDR não está disponível: { $why }
set-displays-sdr-white = Branco SDR
set-displays-sdr-white-help = O brilho do branco, em nits, nas janelas que não são HDR. O usual é 203.
set-displays-color-profile = Perfil de cores
set-displays-color-profiles = Perfis de cores
set-displays-no-profile = Nenhum
set-displays-choose-profile = Escolher um perfil
set-displays-clear-profile = Remover
set-displays-profile-unused = O perfil não está em uso: { $why }
set-displays-profile-path = Não dá para usar um perfil com aspas no caminho. Renomeie-o.
set-displays-turn-off = Desligar telas
set-displays-turn-off-help = Uma tecla ou o ponteiro as religa.
set-night-schedule = Liga
set-night-by-hand = Manualmente
set-night-sunset-to-sunrise = Do pôr ao nascer do sol
set-night-set-times = Horários fixos
set-night-place = Local
set-night-choose-place = Escolher um local
set-night-change-place = Mudar local
set-night-from = Das
set-night-until = Até
set-night-other-program = { $program } está em execução, então a luz noturna deixa as telas com ele.

## Settings: icons

set-icon-pick-icon-theme = Tema de ícones
set-icon-pick-used-for-apps-in-the-dock-launcher-panels-and-tr = Usado para os apps no dock, no inicializador, nos painéis e na bandeja.
set-dynamic-icons-on = Ícones em blocos combinando, nas suas cores
set-dynamic-icons-hint = Vira o tema de ícones dos apps da Rivetsoft e dos apps GTK e Qt, e muda com o papel de parede e a cor de destaque.
set-dynamic-icons-shape = Forma
set-dynamic-icons-finish = Acabamento
set-dynamic-icons-strength = Intensidade
set-dynamic-icons-tile-color = Cor do bloco
set-dynamic-icons-app-icons = Ícones dos apps
set-dynamic-icons-folders-and-files = Pastas e arquivos
set-dynamic-icons-match-style = Como o estilo
set-dynamic-icons-squircle = Squircle
set-dynamic-icons-circle = Círculo
set-dynamic-icons-rounded = Arredondado
set-dynamic-icons-square = Quadrado
set-dynamic-icons-block = Bloco
set-dynamic-icons-flat = Plano
set-dynamic-icons-shaded = Sombreado
set-dynamic-icons-lit-edge = Borda iluminada
set-dynamic-icons-raised = Em relevo
set-dynamic-icons-ink = Tinta
set-dynamic-icons-bevel = Chanfrado
set-dynamic-icons-accent = Destaque
set-dynamic-icons-apps-own-color = Cor própria do app
set-dynamic-icons-ring = Anel
set-dynamic-icons-full-color = Colorido
set-dynamic-icons-tinted = Tingido
set-dynamic-icons-on-tiles = Em blocos
set-dynamic-icons-in-color = Em cores

## Settings: Idle & Lock

set-idle-lock-never = Nunca
set-idle-lock-1-minute = 1 minuto
set-idle-lock-1-hour = 1 hora
set-idle-lock-dim-the-screen = Escurecer a tela
set-idle-lock-lock = Bloquear
set-idle-lock-turn-the-screens-off = Desligar as telas
set-idle-lock-suspend = Suspender
set-idle-lock-nothing-happens-when-idle = Nada acontece quando ocioso.
set-idle-lock-let-rivet-shell-handle-idle = Deixar o Rivet Shell cuidar da inatividade
set-idle-lock-each-step-counts-from-your-last-key-press-or-mou = Cada etapa conta a partir da última tecla pressionada ou movimento do mouse. Vídeo tocando e Manter acordado os adiam.
set-idle-lock-timing = Tempos
set-idle-lock-not-while-music-or-a-video-plays = Não enquanto música ou vídeo tocam
set-idle-lock-any-player-that-shows-in-now-playing-counts = Qualquer player que aparece em Tocando agora conta.
set-idle-lock-lock-before-the-computer-sleeps = Bloquear antes de o computador dormir
set-idle-lock-lock-with = Bloquear com
set-idle-lock-another-program = Outro programa
set-idle-lock-layout = Layout
set-idle-lock-shows = Mostra
set-idle-lock-wallpaper = Papel de parede
set-idle-lock-message = Mensagem
set-idle-lock-back-at-2 = Volto às 2
set-idle-lock-these-follow-the-style-chosen-on-the-appearance = Seguem o estilo escolhido na página Aparência.
set-idle-lock-show-the-date = Mostrar a data
set-idle-lock-show-your-picture-and-name = Mostrar sua imagem e seu nome
set-idle-lock-show-the-battery = Mostrar a bateria
set-idle-lock-show-whats-playing = Mostrar o que está tocando
set-idle-lock-anyone-at-the-computer-can-pause-or-skip-it-with = Qualquer pessoa no computador pode pausar ou pular sem desbloquear.
set-idle-lock-show-suspend-restart-and-shut-down-buttons = Mostrar botões de suspender, reiniciar e desligar
set-idle-lock-blur-the-wallpaper = Desfocar o papel de parede
set-idle-lock-darken-the-wallpaper = Escurecer o papel de parede
set-idle-lock-shown-on-the-lock-screen-and-the-login-screen-su = Aparece na tela de bloqueio e na tela de login, como quem chamar se este computador for encontrado.
set-idle-lock-try-it = Experimentar
set-idle-lock-shows-the-lock-screen-without-locking-anything-p = Mostra a tela de bloqueio sem bloquear nada. Pressione Esc para sair.
set-idle-lock-command = Comando
set-idle-lock-use-a-locker-that-stays-open-until-you-unlock-sw = Use um bloqueador que fique aberto até você desbloquear (swaylock sem -f).
set-idle-lock-ask-for-the-password-when-an-app-needs-administr = Pedir a senha quando um app precisar de permissões de administrador
set-idle-lock-if-another-password-prompt-is-already-running-it = Se outro pedido de senha já estiver rodando, ele pergunta no lugar.
set-idle-lock-bind-this-in-your-compositors-settings = Associe isto nas configurações do seu compositor.
set-idle-lock-lock-the-screen = Bloquear a tela
set-idle-lock-loginctl-lock-session-does-the-same-while-the-sh = loginctl lock-session faz o mesmo, enquanto o shell está rodando.
set-idle-lock-also-running = { $d } também está rodando, então cada etapa aconteceria duas vezes. Pare o { $d }, ou desative isto e deixe o { $d } cuidar da inatividade.
set-idle-lock-seconds = { $n } segundos
set-idle-lock-min-s = { $min } min { $s } s
set-idle-lock-minutes = { $n } minutos
set-idle-lock-hours = { $n } horas
set-idle-lock-at-min = { $n } min
set-idle-lock-at-s = { $n } s
set-idle-lock-step-at = { $step ->
    [dim] escurece
    [lock] bloqueia
    [off] desliga a tela
   *[suspend] suspende
} em { $time }
set-idle-lock-timing-sentence = { $steps }.

## Settings: panel items' options

set-item-opts-the-launchers-symbol = O símbolo do inicializador
set-item-opts-the-rivet-menus-symbol-and-the-items-width = O símbolo do menu Rivet e a largura do item
set-item-opts-how-the-clock-shows = Como o relógio aparece
set-item-opts-how-the-workspaces-show = Como os espaços de trabalho aparecem
set-item-opts-what-the-ai-item-reads-and-shows = O que o item de IA lê e mostra
set-item-opts-the-weathers-place-and-units = O local e as unidades do clima
set-item-opts-how-apps-tray-icons-show = Como os ícones de bandeja dos apps aparecem
set-item-opts-what-the-dock-item-shows = O que o item do dock mostra
set-item-opts-what-now-playing-shows-and-does = O que Tocando agora mostra e faz
set-item-opts-how-the-volume-shows = Como o volume aparece
set-item-opts-how-the-brightness-shows = Como o brilho aparece
set-item-opts-how-the-battery-shows = Como a bateria aparece
set-item-opts-how-the-power-menu-shows = Como o menu de energia aparece
set-item-opts-the-quick-settings-symbol = O símbolo das configurações rápidas
set-item-opts-options = Opções
set-item-opts-item-options = Opções do item
set-item-opts-icon = Ícone
set-item-opts-colored = Colorido
set-item-opts-solid = Sólido
set-item-opts-highlight = Destaque
set-item-opts-solid-draws-the-icon-in-the-panels-text-color-hi = Sólido desenha o ícone na cor do texto do painel. Destaque o desenha na cor de destaque.
set-item-opts-icons = Ícones
set-item-opts-solid-draws-icons-in-the-panels-text-color-highl = Sólido desenha os ícones na cor do texto do painel. Destaque os desenha na cor de destaque.
set-item-opts-shows = Mostra
set-item-opts-show-passive-icons = Mostrar ícones passivos
set-item-opts-icons-for-apps-with-nothing-to-tell-you-right-no = Ícones de apps sem nada para avisar agora
set-item-opts-some-older-apps-icons-only-show-if-xembed-sni-pr = Os ícones de alguns apps mais antigos só aparecem se o xembed-sni-proxy estiver instalado.
set-item-opts-open-apps-too = Apps abertos também
set-item-opts-after-the-pinned-ones = Depois dos fixados
set-item-opts-a-dot-under-open-apps = Um ponto sob os apps abertos
set-item-opts-shows-the-docks-apps-pinning-or-moving-one-here = Mostra os apps do dock. Fixar ou mover um aqui muda o dock também.
set-item-opts-behavior = Comportamento
set-item-opts-scroll-to-change-the-volume = Rolar para mudar o volume
set-item-opts-over-the-item-in-steps-of-5 = Sobre o item, de 5% em 5%
set-item-opts-click-to-mute-or-unmute-the-volume-slider-is-in = Clique para silenciar ou reativar o som. O controle de volume fica nas configurações rápidas.
set-item-opts-scroll-to-change-the-brightness = Rolar para mudar o brilho
set-item-opts-over-the-item = Sobre o item
set-item-opts-shows-only-on-screens-with-adjustable-brightness = Só aparece em telas com brilho ajustável, como a de um notebook.
set-item-opts-shows-as = Aparece como  { $text }
set-item-opts-hide-while-charged = Ocultar quando carregada
set-item-opts-hidden-when-plugged-in-and-full = Oculta quando conectada e cheia
set-item-opts-turns-red-at-15-when-not-charging = Fica vermelha em 15% quando não está carregando.
set-item-opts-symbol = Símbolo
set-item-opts-panel-item-options = Opções do item do painel
set-item-opts-your-systems-logo-or-the-grid-if-the-icon-theme = O logotipo do seu sistema, ou a grade se o tema de ícones não tiver um.
set-item-opts-choose = Escolher…
set-item-opts-icon-name-or-picture = Nome do ícone ou imagem
set-item-opts-an-icon-name-such-as-start-here-or-a-picture-it = Um nome de ícone como start-here, ou uma imagem. Mantém as próprias cores.
set-item-opts-your-systems-logo-or-the-rivet-if-the-icon-theme = O logotipo do seu sistema, ou o rebite se o tema de ícones não tiver um.
set-item-opts-widest = Largura máxima
set-item-opts-pt =  pt
set-item-opts-menus-that-dont-fit-go-under = Menus que não cabem ficam sob ».
set-item-opts-format = Formato
set-item-opts-custom = Personalizado
set-item-opts-clock-format = Formato do relógio
set-item-opts-h-hour-i-m-p-12-hour-m-minute-a-day-b-month-d-da = %H hora  ·  %-I:%M %p 12 horas  ·  %M minuto  ·  %a dia da semana  ·  %b mês  ·  %-d dia  ·  %Y ano
set-item-opts-not-a-pattern-the-clock-can-show = Não é um padrão que o relógio consiga mostrar
set-item-opts-cover = Capa
set-item-opts-the-players-icon-when-a-track-has-none = O ícone do player quando a faixa não tem capa
set-item-opts-progress-line = Linha de progresso
set-item-opts-previous-and-next-buttons = Botões de anterior e próxima
set-item-opts-visualizer = Visualizador
set-item-opts-bars-that-move-with-the-sound = Barras que se movem com o som
set-item-opts-install-pw-record-part-of-pipewire-to-show-a-vis = Instale o pw-record (parte do PipeWire) para mostrar um visualizador.
set-item-opts-hide-while-paused = Ocultar quando pausado
set-item-opts-click = Clique
set-item-opts-opens-the-player = Abre o player
set-item-opts-plays-or-pauses = Toca ou pausa
set-item-opts-a-middle-click-always-plays-or-pauses = Um clique do meio sempre toca ou pausa.
set-item-opts-scroll = Rolagem
set-item-opts-indicator = Indicador
set-item-opts-each-shows-its = Cada um mostra seu
set-item-opts-name = Nome
set-item-opts-number = Número
set-item-opts-workspaces-without-a-name-show-their-number = Espaços de trabalho sem nome mostram seu número.
set-item-opts-hide-empty-workspaces = Ocultar espaços de trabalho vazios
set-item-opts-the-one-youre-on-always-shows = O atual sempre aparece
set-item-opts-scroll-to-switch = Rolar para trocar
set-item-opts-one-workspace-per-step = Um espaço de trabalho por passo
set-item-opts-menu-layout = Layout do menu
set-item-opts-a-list-under-the-item = Uma lista sob o item.
set-item-opts-a-dialog-in-the-middle-of-the-screen = Um diálogo no meio da tela, com seu nome e uma linha sobre cada ação.
set-item-opts-restart-and-shut-down-count-down = Encerrar sessão pergunta antes. Reiniciar e Desligar contam 30 segundos.
set-item-opts-a-compact-row-of-symbols-under-the-item = Uma fileira compacta de símbolos sob o item.
set-item-opts-ask-before-leaving = Perguntar antes de sair
set-item-opts-log-out-restart-and-shut-down-need-a-second-clic = Encerrar sessão, reiniciar e desligar precisam de um segundo clique
set-item-opts-read-the-usage-of = Ler o uso de
set-item-opts-hermes-agent = Hermes Agent
set-item-opts-its-last-7-days-when-its-installed = Os últimos 7 dias dele, quando estiver instalado.
set-item-opts-the-panel-shows = O painel mostra
set-item-opts-used = Usado
set-item-opts-left = Restante
set-item-opts-unpin-all = Desafixar tudo
set-item-opts-with-none-pinned-show = Sem nenhum fixado, mostrar:
set-item-opts-pin-limits-from-the-items-popup-with-none-pinned = Fixe limites pelo pop-up do item. Sem nenhum fixado, mostrar:
set-item-opts-the-most-used-limit = O limite mais usado
set-item-opts-with-none-pinned-show-2 = Sem nenhum fixado, mostrar
set-item-opts-pinned-limits-first = { $n } { $n ->
    [one] limite fixado
   *[other] limites fixados
} primeiro
set-item-opts-keys-go-in = As chaves do OpenRouter e do DeepSeek ficam em { $file }.
set-item-opts-most-used-limit = Limite mais usado do { $provider }

## Settings: the launcher

set-launcher-apps-as = Apps como
set-launcher-grid = Grade
set-launcher-list = Lista
set-launcher-opens = Abre
set-launcher-in-the-middle = No meio
set-launcher-from-the-panel = A partir do painel
set-launcher-size = Tamanho
set-launcher-small = Pequeno
set-launcher-medium = Médio
set-launcher-large = Grande
set-launcher-icons = Ícones
set-launcher-pt =  pt
set-launcher-from-the-size = Pelo tamanho
set-launcher-rows = Linhas
set-launcher-fewer-show-when-the-screen-is-too-short-for-them = Menos aparecem quando a tela é baixa demais para elas.
set-launcher-columns = Colunas
set-launcher-mark-flatpak-snap-and-appimage-apps = Marcar apps Flatpak, Snap e AppImage
set-launcher-opens-from-the-panel-you-clicked-opened-with-a-k = Abre a partir do painel em que você clicou. Aberto com uma tecla, vem do primeiro painel.
set-launcher-font = Fonte
set-launcher-the-rest-of-the-shell-uses-the-font-set-in-appea = O resto do shell usa a fonte definida em Aparência.
set-launcher-show-favorites-above-the-apps = Mostrar favoritos acima dos apps
set-launcher-in-the-launcher-press-ctrl-d-on-an-app-right-cli = No inicializador, pressione Ctrl+D sobre um app, clique nele com o botão direito ou clique na estrela dele para adicioná-lo.
set-launcher-answer-sums = Responder contas
set-launcher-type-12-4-or-3-5-2-then-press-enter-to-copy-the = Digite 12*4 ou (3+5)/2 e pressione Enter para copiar o resultado.
set-launcher-dim-the-screen = Escurecer a tela
set-launcher-only-when-the-launcher-opens-in-the-middle = Só quando o inicializador abre no meio.
set-launcher-bind-this-in-your-compositors-settings = Associe isto nas configurações do seu compositor.
set-launcher-open-the-launcher = Abrir o inicializador
set-launcher-show = Mostrar
set-launcher-show-app = Mostrar { $name }
set-launcher-find-an-app-to-hide = Procurar um app para ocultar…
set-launcher-hide = Ocultar…
set-launcher-hide-an-app = Ocultar um app
set-launcher-or-right-click-an-app-in-the-launcher = Ou clique com o botão direito em um app no lançador.
set-launcher-find-files = Encontrar arquivos pelo nome e pelo conteúdo
set-launcher-find-looks-in = Procura em Documentos, Área de Trabalho, Downloads e nos seus cofres do Rivet Notes, e o que é lido fica neste computador.
set-launcher-find-also = Procurar também em
set-launcher-find-leave-out = Deixar de fora
set-launcher-find-add-folder = Adicionar pasta…
set-launcher-find-leave-out-folder = Deixar uma pasta de fora…
set-launcher-find-remove-folder = Remover { $folder }
set-launcher-find-add-folder-title = Pasta onde procurar
set-launcher-find-leave-out-title = Pasta para deixar de fora
set-launcher-find-rebuild = Refazer o índice
set-launcher-find-reading = Lendo arquivos: faltam { $left }
set-launcher-find-on-battery = Em pausa na bateria
set-launcher-find-busy = Em pausa enquanto o computador está ocupado
set-launcher-find-full = O índice está cheio ({ $size }): arquivos novos são encontrados só pelo nome.
set-launcher-find-ready = { $files ->
        [one] 1 arquivo indexado
       *[other] { $files } arquivos indexados
    }, { $size }

## Settings: panel and dock look

set-look-opts-accents = Destaques
set-look-opts-containers = Contêineres
set-look-opts-surfaces = Superfícies
set-look-opts-other = Outros
set-look-opts-shape = Forma
set-look-opts-corners = Cantos
set-look-opts-pt =  pt
set-look-opts-opacity = Opacidade
set-look-opts-outline = Contorno
set-look-opts-turned-off-under-borders = Desativado em Bordas.
set-look-opts-always-on-in-retro = Sempre ativado no Retrô.
set-look-opts-on = Ativado
set-look-opts-off = Desativado
set-look-opts-popups = Pop-ups
set-look-opts-float = Flutuantes
set-look-opts-attached = Presos
set-look-opts-whether-menus-and-popups-float-off-the-panel-or = Se os menus e pop-ups flutuam separados do painel ou se juntam a ele
set-look-opts-color = Cor
set-look-opts-background = Fundo
set-look-opts-tint = Tonalidade
set-look-opts-how-much-of-the-background-color-the-surface-tak = Quanto da cor de fundo a superfície recebe
set-look-opts-highlight = Destaque
set-look-opts-reset-all = Redefinir tudo
set-look-opts-look = Aparência
set-look-opts-every-panel-and-the-dock-use-this-look-unless-yo = Todos os painéis e o dock usam este visual, a menos que você dê a um deles um visual próprio na página dele.
set-look-opts-every-row-back-to = Todas as linhas de volta a { $parent }
set-look-opts-colors = Cores
set-look-opts-default = Padrão
set-look-opts-blur-whats-behind-them = Desfocar o que está atrás
set-look-opts-when-theyre-see-through-on-compositors-that-can = Quando são transparentes, em compositores que sabem desfocar, como o Softcore.
set-look-opts-outlines = Contornos
set-look-opts-panels-and-the-dock-pop-ups-and-menus-and-window = Painéis e o dock, pop-ups e menus, e janelas no Softcore.
set-look-opts-panels = Painéis
set-look-opts-panels-and-the-dock = Painéis e o dock.
set-look-opts-popups-and-menus = Pop-ups e menus
set-look-opts-quick-settings-the-launcher-notifications-and-th = Configurações rápidas, o inicializador, as notificações e também o pop-up de volume e brilho.
set-look-opts-windows = Janelas
set-look-opts-light-that-follows-the-pointer = Luz que segue o ponteiro
set-look-opts-on-the-panels = Nos painéis
set-look-opts-a-sweep-now-and-then = Um brilho de vez em quando
set-look-opts-rests-on-battery-and-in-full-screen = Descansa na bateria e em tela cheia
set-look-opts-popups-open = Os pop-ups abrem com
set-look-opts-spring-strength = Força da mola
set-look-opts-still-with-animations-off = Parado com as animações desligadas
set-look-opts-in-retro-the-ink-line-round-each-window-modern-w = No Retrô, a linha de tinta em volta de cada janela. Janelas no Moderno mantêm sua borda.
set-look-opts-starts-from-appearance-what-you-change-here-appl = Parte de Aparência. O que você muda aqui vale só para o dock.
set-look-opts-appearance = Aparência
set-look-opts-starts-from-appearance-what-you-change-here-appl-2 = Parte de Aparência. O que você muda aqui vale só para as notificações.
set-look-opts-size = Tamanho
set-look-opts-edge-to-edge-panels-have-square-corners = Painéis de ponta a ponta têm cantos retos.
set-look-opts-size-and-spacing = Tamanho e espaçamento
set-look-opts-font = Fonte
set-look-opts-width = Largura
set-look-opts-height = Altura
set-look-opts-width-or-height = Largura ou altura
set-look-opts-symbols-and-text-keep-their-size = Símbolos e texto mantêm o tamanho.
set-look-opts-between-items = Entre itens
set-look-opts-from-the-screens-edge = Da borda da tela
set-look-opts-how-far-the-panel-floats-from-the-screens-edges = A distância entre o painel flutuante e as bordas da tela
set-look-opts-edge-to-edge-panels-sit-on-the-edge = Painéis de ponta a ponta ficam colados à borda
set-look-opts-space-before-windows = Espaço antes das janelas
set-look-opts-starts-from-appearance-what-you-change-here-appl-3 = Parte de Aparência. O que você muda aqui vale só para este painel.
set-look-opts-back-to = De volta a { $parent }: { $shows }
set-look-opts-float-under = Flutuantes abaixo de { $pct }% de opacidade.
set-look-opts-radius-pt = { $n } pt

## Settings: pages

set-nav-your-picture-and-the-place-the-weather-is-for = Sua conta e seu local do tempo
set-nav-accounts-every-rivet-app-can-use = Contas que os apps da Rivetsoft podem usar
set-nav-your-own-server-and-what-the-apps-sync-with-it = Seu próprio servidor e o que os apps sincronizam com ele
set-nav-your-setup-as-a-profile-export-it-import-one-or = Sua configuração, salva em um arquivo: exporte, importe uma ou guarde no Burrow Bubble
set-nav-the-desktop-picture-and-how-a-new-one-appears = A imagem da área de trabalho e como uma nova aparece
set-nav-colors-text-and-the-look-of-panels-and-windows = Cores, texto e o visual de painéis e janelas
set-nav-other-apps-that-take-the-themes-colors = Outros apps que usam as cores do tema
set-nav-wired-connections-and-wi-fi-networks-to-join-or = Conexões cabeadas e redes Wi-Fi para entrar ou esquecer
set-nav-devices-to-pair-connect-and-forget = Dispositivos para parear, conectar e esquecer
set-nav-vpn-connections-tailscale-and-zerotier = Conexões VPN, Tailscale e ZeroTier
set-nav-where-sound-plays-and-records-and-how-loud-each = Onde o som toca e grava, e o volume de cada app
set-nav-the-bars-along-the-screens-edges-and-the-items-o = As barras nas bordas da tela e os itens de cada uma
set-nav-pinned-and-open-apps-along-the-bottom = Apps fixados e abertos na parte de baixo
set-nav-widgets-on-the-desktop = Widgets na área de trabalho
set-nav-how-the-launcher-looks-and-what-it-answers-as-yo = A aparência do inicializador e o que ele responde enquanto você digita
set-nav-notifications-on-screen-volume-and-brightness-an = Notificações, e volume e brilho na tela
set-nav-resolution-scale-rotation-and-arrangement-of-eac = Resolução, escala, disposição e luz noturna
set-nav-what-happens-when-the-computer-is-idle-and-the-l = O que acontece quando o computador fica ocioso, e a tela de bloqueio
set-nav-what-you-copied-lately-to-copy-again = O que você copiou recentemente, para copiar de novo
set-nav-the-apps-that-open-links-folders-and-each-kind-o = Os apps que abrem links, pastas e cada tipo de arquivo
set-nav-plugins-that-add-to-the-shell-and-commands-that = Plugins que ampliam o shell e comandos que rodam em eventos
set-nav-the-compositors-windows-columns-keyboard-pointer = Como o Softcore organiza as janelas, e seu teclado, ponteiro e teclas
set-nav-settings = Configurações
settings-window-title = Configurações do Rivet Shell

## Settings: palettes

set-palette-pick-all = Todas
set-palette-pick-dark = Escuras
set-palette-pick-light = Claras
set-palette-pick-none = Nenhuma
set-palette-pick-the-accent-above = O destaque acima

## Settings: the panel editor

set-panel-editor-not-attached = Não preso
set-panel-editor-every-screen = todas as telas
set-panel-editor-new-panel = Novo painel
set-panel-editor-new-panel-2 = +  Novo painel
set-panel-editor-adds-a-panel-along-the-bottom-of-the-screen = Adiciona um painel na parte de baixo da tela
set-panel-editor-close = Fechar
set-panel-editor-no-panels-add-one-to-put-the-clock-the-launcher = Nenhum painel. Adicione um para colocar o relógio, o inicializador e o resto em uma borda da tela.
set-panel-editor-show-the-handle = Mostrar a alça
set-panel-editor-shows-past-the-panel-while-the-sub-panel-is-roll = Aparece além do painel enquanto o subpainel está recolhido, marcando onde parar o ponteiro o abre.
set-panel-editor-shape = Forma
set-panel-editor-length = Comprimento
set-panel-editor-pt =  pt
set-panel-editor-thickness = Espessura
set-panel-editor-placed = Posição
set-panel-editor-top = Em cima
set-panel-editor-middle = No meio
set-panel-editor-bottom = Embaixo
set-panel-editor-left = Esquerda
set-panel-editor-center = Centro
set-panel-editor-right = Direita
set-panel-editor-from-the-panel = Do painel
set-panel-editor-how-far-from-the-panels-bar-it-sits-below-zero-i = A distância da barra do painel. Abaixo de zero, fica sobre a borda da barra.
set-panel-editor-opacity = Opacidade
set-panel-editor-color = Cor
set-panel-editor-name = Nome
set-panel-editor-attached-to = Preso a
set-panel-editor-position = Posição
set-panel-editor-floating = Flutuante
set-panel-editor-edge-to-edge = De ponta a ponta
set-panel-editor-islands = Ilhas
set-panel-editor-each-group-floats-as-its-own-pill-and-clicks-bet = Cada grupo flutua como uma pílula própria, e cliques entre elas chegam às suas janelas.
set-panel-editor-screen = Tela
set-panel-editor-every-screen-2 = Todas as telas
set-panel-editor-fit = Ajustar
set-panel-editor-as-long-as-its-items-need = Do comprimento que os itens precisarem
set-panel-editor-hide = Ocultar
set-panel-editor-never = Nunca
set-panel-editor-auto-hide = Ocultar automaticamente
set-panel-editor-smart-hide = Ocultar inteligente
set-panel-editor-this-sub-panel-isnt-attached-to-a-panel-so-it-do = Este subpainel não está preso a nenhum painel, então não aparece. Escolha um para trazê-lo de volta.
set-panel-editor-opening = Abertura
set-panel-editor-when-opened = Quando aberto
set-panel-editor-rolls-back-up = Recolhe de novo
set-panel-editor-stays-open = Fica aberto
set-panel-editor-rolls-up-after = Recolhe depois de
set-panel-editor-how-long-it-stays-once-the-pointer-leaves-it = Quanto tempo fica depois que o ponteiro sai dele
set-panel-editor-how-much-of = Quanto { $side ->
    [height] da altura da tela
   *[width] da largura da tela
} o painel ocupa
set-panel-editor-it-stays-open-keeping-its-room-from-windows-unti = Fica aberto, reservando seu espaço das janelas, até que o botão ou a tecla dele o feche.
set-panel-editor-pause-on-that-edge-of-the-panel-or-on-the-small = Pare naquela borda do painel, ou na pequena alça além dela
set-panel-editor-join-it-to-the-panel-like-a-drawer-pulled-out-of = Junte-o ao painel, como uma gaveta puxada dele
set-panel-editor-match-the-panels-length-and-place = Igualar ao comprimento e à posição do painel
set-panel-editor-key = Tecla
set-panel-editor-bind-this-in-your-compositors-settings = Associe isto nas configurações do seu compositor.
set-panel-editor-open-or-close-it = Abrir ou fechar
set-panel-editor-open-when-the-pointer-pauses = Abrir quando o ponteiro parar { $edge ->
    [top] abaixo do
    [bottom] acima do
    [left] à direita do
   *[right] à esquerda do
} painel
set-panel-editor-smart-hide-needs-niri-hyprland-or-mango-here-it = Ocultar inteligente precisa do niri, Hyprland ou mango; aqui funciona como Ocultar automaticamente.
set-panel-editor-smart-hide-about = O painel aparece em um espaço de trabalho vazio e se recolhe quando uma janela abre. A borda { $edge ->
    [top] superior
    [bottom] inferior
    [left] esquerda
   *[right] direita
} o traz de volta.
set-panel-editor-add-sub-panel = Adicionar subpainel
set-panel-editor-a-panel-that-rolls-out-from-under-this-one-when = Um painel que se desenrola debaixo deste quando você pede
set-panel-editor-duplicate = Duplicar
set-panel-editor-move-earlier = Mover para antes
set-panel-editor-panels-on-the-same-edge-stack-earlier-ones-sit-c = Painéis na mesma borda se empilham; os anteriores ficam mais perto da borda
set-panel-editor-move-later = Mover para depois
set-panel-editor-remove-sub-panel = Remover subpainel
set-panel-editor-remove-panel = Remover painel
set-panel-editor-items = Itens
set-panel-editor-drag-to-reorder-or-move-between-zones = Arraste para reordenar ou mover entre zonas
set-panel-editor-opens-this-sub-panel = Abre este subpainel
set-panel-editor-not-part-of-the-shell-yet = Ainda não faz parte do shell
set-panel-editor-remove-from-the-panel = Remover do painel
set-panel-editor-width-drag-or-click-to-type-a-value = Largura: arraste, ou clique para digitar um valor
set-panel-editor-put-in-a-group = Colocar em um grupo
set-panel-editor-anchored-in-the-middle = Ancorado no meio
set-panel-editor-anchor-in-the-middle = Ancorar no meio
set-panel-editor-anchor-item = Ancorar { $item }
set-panel-editor-new-group = Novo grupo
set-panel-editor-remove-from-group = Remover do grupo
set-panel-editor-remove-item = Remover { $item } do painel
set-panel-editor-empty-drop-items-here = Vazio · Solte itens aqui
set-panel-editor-add-item = +  Adicionar item
set-panel-editor-added = Adicionado
set-panel-editor-opens-this-sub-panel-right-click-it-to-keep-the = Abre este subpainel. Clique com o botão direito para manter o subpainel aberto.
set-panel-editor-a-plugin = Um plugin
set-panel-editor-items-that-dont-fit-are-hidden-from-the-middle-o = Itens que não cabem são ocultados do meio para fora.
set-panel-editor-none = Nenhum
set-panel-editor-shade = Tom
set-panel-editor-hue = Matiz
set-panel-editor-hex-code = Código hex
set-panel-editor-to-make-a-group-point-at-an-item-above-and-click = Para criar um grupo, aponte para um item acima e clique no anel dele.
set-panel-editor-to-move-an-item-to-another-group-click-its-numbe = Para mover um item para outro grupo, clique no número dele na lista acima.
set-panel-editor-groups-that-touch-fuse-into-one-shape = Grupos que se tocam se fundem em uma só forma
set-panel-editor-background = Fundo
set-panel-editor-soft = Suave
set-panel-editor-fade = Degradê
set-panel-editor-fades-the-background-to-a-darker-shade-along-the = Escurece o fundo gradualmente ao longo do painel
set-panel-editor-group-background-opacity = Opacidade do fundo do grupo
set-panel-editor-text = Texto
set-panel-editor-automatic = Automático
set-panel-editor-width = Largura
set-panel-editor-height = Altura
set-panel-editor-the-panels = A do painel
set-panel-editor-its-own = Própria
set-panel-editor-group-height = Altura do grupo
set-panel-editor-at-the-panels-height-the-group-fills-the-panel-e = Na altura do painel, o grupo preenche o painel de ponta a ponta
set-panel-editor-size = Tamanho
set-panel-editor-min-height = Altura mínima
set-panel-editor-min-width = Largura mínima
set-panel-editor-off = Desativado
set-panel-editor-group-min-length = Comprimento mínimo do grupo
set-panel-editor-keeps-the-group-at-least-this-long = Mantém o grupo com pelo menos este comprimento
set-panel-editor-align = Alinhar
set-panel-editor-shows = Mostra
set-panel-editor-all-its-items = Todos os seus itens
set-panel-editor-its-first-item = Seu primeiro item
set-panel-editor-its-first-items = Seus primeiros { $n } itens
set-panel-editor-group-shows = O grupo mostra
set-panel-editor-group-of = Grupo de { $item }
set-panel-editor-group-n = Grupo { $n }
set-panel-editor-group-n-names = Grupo { $n } · { $names }
set-panel-editor-group-n-colon-names = Grupo { $n }: { $names }
set-panel-editor-the-rest-fold-behind-an-arrow = o resto fica recolhido atrás de uma seta
set-panel-editor-its-items-stay-on-the-panel = Seus itens ficam no painel
set-panel-editor-panel-n = Painel { $n }
set-panel-editor-list-sep = {", "}
set-panel-editor-and = { $first } e { $last }
set-panel-editor-shares-a-row = Divide uma fileira com { $panels }.
set-panel-editor-overlaps = Sobrepõe { $panels }, então fica na fileira seguinte.
set-panel-editor-slides-away = O painel se recolhe até você levar o ponteiro à borda { $edge ->
    [top] superior
    [bottom] inferior
    [left] esquerda
   *[right] direita
} da tela.
set-panel-editor-in-group = No grupo { $n }
set-panel-editor-under-panel = Sob o painel { $n }
set-panel-editor-panel-n-edge = Painel { $n } ({ $edge })
set-panel-editor-on-this-panel = NESTE PAINEL
set-panel-editor-ungroup-n = Desagrupar { $n }

## Settings: plugins

set-plugins-couldnt-get-the-plugin-list = Não foi possível obter a lista de plugins.
set-plugins-get-plugins = Obter plugins
set-plugins-all = Todos
set-plugins-official = Oficiais
set-plugins-third-party = De terceiros
set-plugins-third-party-2 = De terceiros
set-plugins-on = Ativado
set-plugins-turn-on = Ativar
set-plugins-installing = Instalando…
set-plugins-revoked = Revogado
set-plugins-install = Instalar
set-plugins-view-source = Ver código-fonte
set-plugins-getting-the-plugins-other-people-have-shared = Obtendo os plugins que outras pessoas compartilharam…
set-plugins-try-again = Tentar novamente
set-plugins-plugins-other-people-share-will-be-listed-here = Os plugins que outras pessoas compartilham aparecerão aqui.
set-plugins-a-plugin-can-do-anything-you-can-so-turn-on-only = Um plugin pode fazer tudo o que você pode, então ative só os que você confia.
set-plugins-no-plugins-yet-put-one-in-your-plugins-folder-an = Nenhum plugin ainda. Encontre alguns em Obter plugins.
set-plugins-working = Trabalhando…
set-plugins-remove-name = Remover { $name }
set-plugins-settings = Configurações
set-plugins-on-a-panel = Em um painel
set-plugins-add-to-panel = Adicionar ao painel
set-plugins-puts-its-item-on-the-first-panel-move-it-on-the = Coloca o item dele no primeiro painel. Mova-o na página Painéis.
set-plugins-remove-plugin = Remover plugin
set-plugins-remove-q = Remover { $name }?
set-plugins-your-settings-for-it-are-kept = Suas configurações dele são mantidas.
set-plugins-your-command-can-read = Seu comando pode ler { $vars }{ $values }
set-plugins-choose = Escolher…
set-plugins-get-plugins-2 = Obter plugins…
set-plugins-open-plugins-folder = Abrir pasta de plugins
set-plugins-run-a-command-of-your-own-when-one-of-these-happ = Execute um comando seu quando uma destas coisas acontecer.
set-plugins-a-command = um comando
set-plugins-command = Comando
set-plugins-update-to = Atualizar para { $version }
set-plugins-is-updated = { $name } foi atualizado para a versão { $version }.
set-plugins-is-installed = { $name } foi instalado. Ative-o para usá-lo.
set-plugins-is-removed = { $name } foi removido.
set-plugins-needs = Requer { $app }
set-plugins-by = por { $author }
set-plugins-version = versão { $version }
set-plugins-revoked-why = Revogado: { $why }

## Settings: presets

set-presets-custom = Personalizado
set-presets-changed-in-advanced-pick-one-to-use-it-instead = Alterado em Avançado. Escolha um para usá-lo no lugar.

## Settings: Import & Export

set-profiles-page-studio = Estúdio
set-profiles-page-laptop = Notebook
set-profiles-page-living-room = Sala de estar
set-profiles-page-reading-the-servers-profiles = Lendo as configurações do servidor…
set-profiles-page-exporting = Exportando…
set-profiles-page-opening = Abrindo…
set-profiles-page-looking-for-burrow-bubble = Procurando o Burrow Bubble…
set-profiles-page-profile-name = Nome da configuração
set-profiles-page-export = Exportar…
set-profiles-page-import = Importar…
set-profiles-page-screens-network-and-idle-times-stay-with-each-co = Telas, rede e tempos de inatividade ficam com cada computador.
set-profiles-page-export-profile = Exportar configuração
set-profiles-page-import-profile = Importar configuração
set-profiles-page-undo = Desfazer
set-profiles-page-its-the-same-as-your-setup-now = É igual à sua configuração atual.
set-profiles-page-its-wallpaper-didnt-come-with-it-so-yours-stays = O papel de parede dele não veio junto, então o seu continua.
set-profiles-page-apply = Aplicar
set-profiles-page-cancel = Cancelar
set-profiles-page-your-setup-now-is-kept-so-you-can-undo-this = Sua configuração atual é guardada, então você pode desfazer isto.
set-profiles-page-pair-this-computer-on-the-burrow-bubble-page-to = Pareie este computador para guardar configurações no seu servidor.
set-profiles-page-open-burrow-bubble = Abrir Burrow Bubble
set-profiles-page-save-to-burrow-bubble = Salvar no Burrow Bubble
set-profiles-page-reading = Lendo…
set-profiles-page-no-profiles-on-the-server-yet = Nenhuma configuração no servidor ainda.
set-profiles-page-delete-profile = Excluir configuração
set-profiles-page-keep-it = Manter
set-profiles-page-delete = Excluir
set-profiles-page-preview = Pré-visualizar
set-profiles-page-saving-to-burrow-bubble = Salvando no Burrow Bubble…
set-profiles-page-downloading = Baixando…
set-profiles-page-deleting = Excluindo…
set-profiles-page-applied-but-style = { $name } foi aplicado, mas não foi possível mudar o estilo: { $e }
set-profiles-page-put-back = Restaurar a configuração de antes de { $name }.
set-profiles-page-rivet-shell-profiles = Configurações do Rivet Shell
set-profiles-page-puts-back-from-before = Restaura sua configuração de antes de { $name } ser aplicado em { $day }.
set-profiles-page-settings-change = { $n ->
    [one] 1 configuração muda
   *[other] { $n } configurações mudam
}
set-profiles-page-day = { $day } de { $month } de { $year }
set-profiles-page-exported = { $name } exportado.
set-profiles-page-saved-to-burrow = { $name } salvo no Burrow Bubble.
set-profiles-page-applied = { $name } aplicado.
set-profiles-page-from = De { $computer } · { $day }
set-profiles-page-apply-q = Aplicar { $name }?

## Settings: Softcore

set-softcore-page-remove = Remover
set-softcore-page-add = Adicionar
set-softcore-page-no-other-bars-or-docks-are-open-type-ones-name = Nenhuma outra barra ou dock está aberto. Digite o nome de um deles.
set-softcore-page-a-surfaces-name-then-enter = O nome de uma superfície, depois Enter
set-softcore-page-surface-name = Nome da superfície
set-softcore-page-surface-panels = Painéis
set-softcore-page-surface-dock = Dock
set-softcore-page-surface-popups = Menus e pop-ups
set-softcore-page-surface-notifications = Notificações
set-softcore-page-surface-osd = Pop-up de volume e brilho
set-softcore-page-follows = Segue
set-softcore-page-set = Definido
set-softcore-page-automatic = Automático
set-softcore-page-custom = Personalizado
set-softcore-page-not-set = Não definido
set-softcore-page-back-to-softcores-own-value = Voltar ao valor do próprio Softcore
set-softcore-page-try-again = Tentar novamente
set-softcore-page-reading-softcores-settings = Lendo as configurações do Softcore…
set-softcore-page-accent = Destaque
set-softcore-page-secondary = Secundária
set-softcore-page-tertiary = Terciária
set-softcore-page-key-bindings = Atalhos de teclado
set-softcore-page-close-all = Fechar tudo
set-softcore-page-open-all = Abrir tudo
set-softcore-page-gaps-border-width-corners-and-shadows-are-set-un = Espaços, largura da borda, cantos e sombras são definidos em Aparência das janelas, na página Aparência.
set-softcore-page-one-color = Uma cor
set-softcore-page-two-colors = Duas cores
set-softcore-page-automatic-follows-the-theme-accent-secondary-and = Automático segue o tema. Destaque, Secundária e Terciária ficam como estão agora.
set-softcore-page-leave-rivets-surfaces-out-rivet-shell-blurs-behi = Deixe de fora as superfícies do Rivet: o próprio Rivet Shell desfoca atrás delas.
set-softcore-page-for-other-bars-and-docks-all-of-a-surfaces-recta = Para outras barras e docks. Todo o retângulo de uma superfície é desfocado, então escolha as que preenchem o seu.
set-softcore-page-of-your-own-n = { $count } seus
set-softcore-page-no-action = Nenhuma ação
set-softcore-page-action = Ação
set-softcore-page-remove-this-binding = Remover este atalho
set-softcore-page-remove-label = Remover { $label }
set-softcore-page-no-bindings-of-your-own-yet = Nenhum atalho seu ainda.
set-softcore-page-keys = Teclas
set-softcore-page-window-rules-named-workspaces-and-startup-progra = Regras de janelas, espaços de trabalho nomeados e programas de inicialização ficam no arquivo de configurações do Softcore.
set-softcore-page-settings-couldnt-be-read = Não foi possível ler as configurações do Softcore.
set-softcore-page-didnt-take-that = O Softcore não aceitou isso: { $why }.
set-softcore-page-own-bindings-stay = Os atalhos do próprio Softcore também continuam, a menos que sejam desativados em Teclado.
set-softcore-page-settings-n = { $count ->
    [one] 1 configuração
   *[other] { $count } configurações
}
set-softcore-page-settings-changed = { $count ->
    [one] 1 configuração
   *[other] { $count } configurações
} · { $changed } alteradas

## Settings: sound

set-sound-volume = Volume
set-sound-reading = Lendo…
set-sound-no-microphones-found = Nenhum microfone encontrado.
set-sound-no-sound-devices-found = Nenhum dispositivo de som encontrado.
set-sound-in-use = Em uso
set-sound-in-use-on = Em uso · { $sub }
set-sound-use = Usar
set-sound-records-from-this-microphone = Grava deste microfone
set-sound-plays-sound-here-and-moves-the-apps-playing-to-i = Toca o som aqui e move para cá os apps que estão tocando
set-sound-mute = Silenciar
set-sound-plays-on = Toca em
set-sound-couldnt-be-read = Não foi possível ler o som: { $e }.

## Settings: apps in the theme's colors

set-themed-apps-none-of-kitty-ghostty-alacritty-foot-zed-or-btop = Nenhum de kitty, Ghostty, Alacritty, foot ou Zed está instalado.
set-themed-apps-each-one-turned-on-changes-with-the-wallpaper = Cada um que estiver ativado muda com o papel de parede.
set-themed-apps-it-shows-in-windows-opened-after-a-change = {" "}Aparece nas janelas abertas depois de uma mudança.
set-themed-apps-add-the-line = Adicionar a linha
set-themed-apps-install-qt6ct-to-give-qt-apps-such-as-ladybird-t = Instale o qt6ct para dar as cores do tema a apps Qt como o Ladybird.
set-themed-apps-qt-apps-in-the-themes-colors = Apps feitos com Qt nas cores do tema
set-themed-apps-use-these-colors = Usar estas cores
set-themed-apps-sets-the-color-scheme-in-qt6ct-everything-else-i = Define o esquema de cores no qt6ct. Todo o resto nas configurações dele continua igual.
set-themed-apps-qt6ct-has-colors-of-its-own-chosen = O qt6ct tem cores próprias escolhidas.
set-themed-apps-open-qt-apps-change-within-a-few-seconds-older-o = Apps Qt abertos mudam em poucos segundos; os mais antigos, na próxima vez que iniciarem.
set-themed-apps-adds-line-to = Adiciona "{ $line }" a { $file }. Todo o resto no arquivo continua igual.
set-themed-apps-couldnt-add-the-line = Não foi possível adicionar a linha a { $file }: { $e }
set-themed-apps-reads-the-colors-once = { $app } lê as cores quando { $file } tiver a linha "{ $line }".
set-themed-apps-session-names-qt-theme = Esta sessão define { $theme } como tema de plataforma do Qt, então os apps Qt usam esse.
set-themed-apps-couldnt-set-qt6ct = Não foi possível definir o esquema de cores do qt6ct: { $e }

## Settings: you

set-user-page-choose-a-picture = Escolher uma imagem…
set-user-page-your-picture = Sua imagem
set-user-page-remove = Remover
set-user-page-your-picture-shows-on-the-lock-screen-the-login = Sua imagem aparece na tela de bloqueio, na tela de login e no item Usuário do painel.
set-user-page-picture-couldnt-be-removed = Não foi possível remover a imagem: { $e }

## Settings: VPNs

set-vpn-page-disconnecting = Desconectando…
set-vpn-page-connecting = Conectando…
set-vpn-page-reading = Lendo…
set-vpn-page-no-vpns-yet-add-a-wireguard-or-openvpn-connectio = Nenhuma VPN ainda. Adicione uma conexão WireGuard ou OpenVPN ao NetworkManager, ou instale o Tailscale ou o ZeroTier.
set-vpn-page-connect = Conectar
set-vpn-page-disconnect = Desconectar
set-vpn-page-allow = Permitir
set-vpn-page-exit-node = Nó de saída
set-vpn-page-sends-all-of-this-computers-traffic-through-anot = Envia todo o tráfego deste computador por outro computador da sua tailnet.
set-vpn-page-none = Nenhum
set-vpn-page-join = Entrar
set-vpn-page-leave = Sair
set-vpn-page-not-joined = Fora da rede
set-vpn-page-joining = Entrando…
set-vpn-page-forget = Esquecer
set-vpn-page-takes-the-network-off-this-list = Tira a rede desta lista.
set-vpn-page-import-a-file = Importar um arquivo
set-vpn-page-a-wireguard-conf-or-openvpn-ovpn-file = Um arquivo .conf do WireGuard ou .ovpn do OpenVPN.
set-vpn-page-a-wireguard-conf-file = Um arquivo .conf do WireGuard.
set-vpn-page-none-yet-import-a-wireguard-or-openvpn-file = Nenhuma ainda. Importe um arquivo do WireGuard ou do OpenVPN.
set-vpn-page-removes-the-connection-from-this-computer = Remove a conexão deste computador.
set-vpn-page-vpn-files = Arquivos de VPN
set-vpn-page-network-id = ID da rede
set-vpn-page-join-network = Entrar na rede
set-vpn-page-a-networks-id-is-16-letters-and-digits-from-whoe = O ID de uma rede tem 16 letras e dígitos, e vem de quem administra a rede.
set-vpn-page-the-vpn-block-switches = O que o bloco VPN alterna
set-vpn-page-tailscale-login = Entre executando "tailscale login" em um terminal.
set-vpn-page-password-once-tailscale = O Rivet pede sua senha uma vez, para poder ligar e desligar o Tailscale.
set-vpn-page-password-once-zerotier = O Rivet pede sua senha uma vez, para poder ver as redes do ZeroTier e entrar nelas.

## Settings: wallpaper

set-wallpaper-wallpaper-folder = Pasta de papéis de parede
set-wallpaper-wallpaper = Papel de parede
set-wallpaper-all-screens = Todas as telas
set-wallpaper-use-the-shared-picture = Usar a imagem compartilhada
set-wallpaper-show-the-shared-wallpaper-on-this-screen = Mostrar o papel de parede compartilhado nesta tela
set-wallpaper-shows-on-every-screen-that-doesnt-have-its-own-p = Aparece em todas as telas que não têm imagem própria (marcadas com •).
set-wallpaper-shows-the-shared-picture = { $screen } mostra a imagem compartilhada. Mude-a para dar a ela uma imagem própria.
set-wallpaper-no-wallpaper = Sem papel de parede
set-wallpaper-picture-not-found = Imagem não encontrada
set-wallpaper-a-plain-background = Um fundo liso
set-wallpaper-in-the-themes-colors = Nas cores do tema
set-wallpaper-change = Mudar…
set-wallpaper-pictures-from-the-wallpaper-folder = Imagens da pasta de papéis de parede
set-wallpaper-choose-a-file = Escolher um arquivo…
set-wallpaper-a-picture-from-anywhere-with-the-file-picker = Uma imagem de qualquer lugar, com o seletor de arquivos
set-wallpaper-no-wallpaper-2 = Sem papel de parede
set-wallpaper-a-plain-background-in-the-themes-colors = Um fundo liso nas cores do tema
set-wallpaper-has-its-own-picture = { $screen } tem imagem própria.

## Settings: weather

set-weather-opts-place = Local
set-weather-opts-no-place-chosen-yet = Nenhum local escolhido ainda
set-weather-opts-city-or-town = Cidade
set-weather-opts-find = Buscar
set-weather-opts-looking = Procurando…
set-weather-opts-no-place-by-that-name-check-the-spelling-or-try = Nenhum local com esse nome. Confira a grafia ou tente uma cidade maior por perto.
set-weather-opts-units = Unidades
set-weather-opts-f-mph = °F, mph
set-weather-opts-open-meteo-is-asked-for-the-weather-here-every-1 = O Open-Meteo é consultado sobre o clima aqui a cada 15 minutos.

## Settings: window look

set-window-look-borders-can-follow-the-accent-and-change-with-th = As bordas podem seguir a cor de destaque e mudar com o papel de parede.
set-window-look-windows = Janelas
set-window-look-focused-windows-border-in-the-accent-color = Borda da janela em foco na cor de destaque
set-window-look-gaps-between-windows = Espaços entre as janelas
set-window-look-px =  px
set-window-look-gaps-at-the-screens-edges = Espaços nas bordas da tela
set-window-look-border = Borda
set-window-look-rounded-corners = Cantos arredondados
set-window-look-unfocused-windows = Janelas fora de foco
set-window-look-opaque = % opaco
set-window-look-border-colors-are-on-the-softcore-page = As cores das bordas ficam na página Softcore.
set-window-look-shadows-under-windows = Sombras sob as janelas
set-window-look-set-in-own-settings = Defina espaços, bordas e cantos nas próprias configurações do { $comp }.
set-window-look-set-here = Definir aqui os espaços, bordas e cantos do { $comp }
set-window-look-doesnt-include = { $file } ainda não o inclui, então isto não aparece.
set-window-look-adds-one-line = Adiciona uma linha ao fim de { $file } para que estas configurações tenham efeito. Antes, uma cópia do original é salva.{ $niri ->
    [yes] {" "}Requer o niri 25.11 ou mais recente.
   *[no] {""}
}
set-font-pick-like-appearance = Como em Aparência ({ $name })

## The items a panel can show (Settings > Panels): item-ID is its name, item-ID-about what it is.

item-launcher = Apps
item-launcher-about = Abre o inicializador
item-workspaces = Espaços de trabalho
item-workspaces-about = Espaços de trabalho do niri, Hyprland ou Sway
item-window-title = Título da janela
item-window-title-about = O título da janela em foco
item-app-menu = Menu do app
item-app-menu-about = O menu Rivet e, depois, os menus do app em foco
item-clock = Relógio
item-clock-about = Clique para ver um calendário
item-media = Tocando agora
item-media-about = O que está tocando, com a capa. Clique para abrir o player.
item-system = Processador e memória
item-system-about = O quanto o computador está ocupado
item-volume = Volume
item-volume-about = Clique para silenciar, role para mudar o volume
item-brightness = Brilho
item-brightness-about = Role para mudar o brilho (notebooks)
item-network = Rede
item-network-about = Wi-Fi ou cabo. Clique para escolher uma rede.
item-bluetooth-about = Clique para conectar ou parear dispositivos
item-battery = Bateria
item-battery-about = Clique para ver a carga, o tempo restante e o modo de energia
item-ai = Uso de IA
item-ai-about = Limites dos planos do Claude, Codex e outros
item-softcore-about = O layout, as barras de título, os espaços e a tela desta área de trabalho. Só no Softcore.
item-weather = Clima
item-weather-about = O céu e a temperatura. Clique para ver a previsão.
item-user = Usuário
item-user-about = Sua imagem. Clique para bloquear, encerrar a sessão ou desligar.
item-dock = Dock
item-dock-about = Apps fixados e abertos, os mesmos do dock
item-tray = Bandeja do sistema
item-tray-about = Ícones de status dos apps (chat, sincronização, jogos…)
item-notifications = Notificações
item-notifications-about = Um sino, com um ponto quando há notificações novas
item-clipboard = Área de transferência
item-clipboard-about = O que você copiou recentemente. Clique para copiar algo de novo.
item-quick-settings = Configurações rápidas
item-quick-settings-about = Controles deslizantes, botões de alternância e o histórico de notificações
item-power = Menu de energia
item-power-about = Bloquear, suspender, encerrar sessão, reiniciar, desligar
item-spacer = Espaçador
item-spacer-about = Espaço vazio entre os itens. Adicione quantos quiser, cada um com sua largura.

## The shell's events, as Settings > Plugins lists them for hooks (event-NAME).

event-start = O shell foi iniciado
event-lock = A tela está sendo bloqueada
event-unlock = A tela foi desbloqueada
event-idle = Uma etapa de inatividade foi atingida
event-active = Alguém voltou depois da inatividade
event-wallpaper = O papel de parede mudou
event-colors = As cores da área de trabalho foram refeitas
event-style = O estilo alternou entre escuro e claro
event-notification = Chegou uma notificação
event-dnd = O Não perturbe foi ativado ou desativado
event-workspace = O espaço de trabalho ativo mudou
event-media = O que está tocando mudou
event-month = O calendário mostra um mês (foi aberto ou passou para outro)

## The parts of the shell a profile holds, as Import / Export's preview lists them (area-NAME).

area-panels = Painéis
area-dock = Dock
area-widgets = Widgets
area-launcher = Inicializador
area-look = Aparência
area-wallpaper = Papel de parede
area-lock-screen = Tela de bloqueio
area-notifications = Notificações
area-plugins = Plugins

## Apps Rivet colors (Settings > Appearance), where the name or the step to take is words.

themed-betterdiscord = Discord com BetterDiscord
themed-vencord = Discord com Vencord
themed-zed-tell = No Zed, escolha o tema chamado Rivet.
themed-btop-tell = No btop, pressione Esc, abra Options e defina Color theme como rivet.
themed-betterdiscord-tell = Nas configurações dele, abra Themes e ative o Rivet.
themed-vencord-tell = Nas configurações dele, abra Themes e ative o Rivet.
themed-vesktop-tell = Nas configurações dele, abra Themes e ative o Rivet.
themed-equibop-tell = Nas configurações dele, abra Themes e ative o Rivet.
themed-alacritty-tell = Em alacritty.toml, sob [general], adicione: import = ["rivet-colors.toml"]

## The cards on Settings' pages, by their titles (section-TITLE). Search finds them by these words too.

section-rivet-menu-symbol = Símbolo do menu Rivet
section-transition = Transição
section-style = Estilo
section-cursor = Cursor
section-dynamic-icons = Ícones dinâmicos
section-color-use = Uso das cores
section-text = Texto
section-clipboard-history = Histórico da área de transferência
section-screenshots = Capturas de tela
section-notifications = Notificações
section-volume-and-brightness-pop-up = Pop-up de volume e brilho
section-night-light = Luz noturna
section-keys = Teclas
section-dock = Dock
section-pinned-apps = Apps fixados
section-on-the-desktop = Na área de trabalho
section-hud = HUD
section-browser-colors = Cores do navegador
section-your-setup = Sua configuração
section-apps = Apps
section-colors = Cores
section-wired = Cabeada
section-wi-fi = Wi-Fi
section-my-devices = Meus dispositivos
section-devices-nearby = Dispositivos por perto
section-hotspot = Ponto de acesso
section-default-apps = Apps padrão
section-displays = Telas
section-icons = Ícones
section-when-idle = Quando inativo
section-lock-screen = Tela de bloqueio
section-passwords = Senhas
section-layout = Layout
section-favorites = Favoritos
section-hidden-apps = Apps ocultos
section-as-you-type = Enquanto você digita
section-files = Arquivos
section-behind-the-launcher = Atrás do inicializador
section-panels-and-dock = Painéis e dock
section-borders = Bordas
section-light-and-motion = Luz e movimento
section-look = Aparência
section-notification-look = Aparência das notificações
section-handle = Alça
section-groups = Grupos
section-installed = Instalados
section-hooks = Ganchos
section-this-computer = Este computador
section-undo = Desfazer
section-softcore = Softcore
section-output = Saída
section-input = Entrada
section-terminals-and-editors = Terminais e editores
section-other-apps = Outros apps
section-apps-built-with-qt = Apps feitos com Qt
section-you = Você
section-weather = Clima
section-connections = Conexões
section-quick-settings = Configurações rápidas
section-wallpaper = Papel de parede
section-window-look = Aparência das janelas

## The Simple view's presets: a row of named choices for a group of settings (preset-WORDS).

preset-default = Padrão
preset-solid = Sólido
preset-glassy = Vítreo
preset-flat = Plano
preset-plain = Simples
preset-tinted = Tingido
preset-bold = Forte
preset-on = Ativado
preset-pop-ups-only = Só pop-ups
preset-off = Desativado
preset-snug = Justo
preset-comfy = Confortável
preset-roomy = Espaçoso
preset-no-gaps = Sem espaços
preset-gentle = Suave
preset-vivid = Vívido
preset-expressive = Expressivo
preset-muted = Discreto
preset-mono = Mono
preset-frosted = Fosco
preset-clear = Transparente
preset-misty = Enevoado
preset-compact = Compacto
preset-regular = Normal
preset-full = Completo
preset-fit = Ajustado
preset-half = Metade
preset-battery-saver = Economia de bateria
preset-balanced = Equilibrado
preset-relaxed = Tranquilo
preset-lock-only = Só bloquear
preset-everything = Tudo
preset-essentials = Essenciais
preset-clock-only = Só relógio
preset-sharp = Nítido
preset-blurred = Desfocado
preset-dark = Escuro
preset-slow = Lento
preset-smooth = Fluido
preset-snappy = Ágil
preset-small = Pequeno
preset-medium = Médio
preset-large = Grande
preset-brief = Breve
preset-usual = Normal
preset-long = Longo
preset-as-it-is = Como está
preset-lighter = Mais claro
preset-darker = Mais escuro
preset-like-appearance = Como em Aparência
preset-shadows = Sombras
preset-blur = Desfoque
preset-a-new-column = Uma nova coluna
preset-animations = Animações
preset-key-repeat = Repetição de teclas
preset-cursor-size = Tamanho do cursor
preset-subtle = Sutil
preset-soft = Suave
preset-deep = Profundo
preset-light = Leve
preset-heavy = Pesado
preset-a-third = Um terço
preset-two-thirds = Dois terços
preset-fast = Rápido

## The headings over Settings' sidebar (nav-NAME).

nav-account = Conta
nav-connections = Conexões
nav-look = Aparência
nav-desktop = Área de trabalho
nav-system = Sistema

## What Settings' search finds. find-SLUG is a setting's name as the results list it;

find-wi-fi = Wi-Fi
find-wi-fi-words = wifi sem fio rede internet entrar conectar senha ssid esquecer
find-wired-connection = Conexão cabeada
find-wired-connection-words = ethernet cabo lan rede endereço ip velocidade conectar desconectar
find-bluetooth = Bluetooth
find-bluetooth-words = sem fio ligar desligar ativar desativar adaptador
find-paired-devices = Dispositivos pareados
find-paired-devices-words = bluetooth fones de ouvido teclado mouse conectar desconectar esquecer bateria confiar som perfil enviar arquivo
find-pair-a-device = Parear um dispositivo
find-pair-a-device-words = bluetooth novo descobrir procurar buscar parear emparelhar pin código
find-vpn-connections = Conexões VPN
find-vpn-connections-words = wireguard openvpn networkmanager conectar desconectar privada túnel vpn importar conf ovpn arquivo esquecer
find-join-another-network = Entrar em outra rede
find-join-another-network-words = oculta enterprise wpa2 wpa3 peap ttls tls certificado eduroam usuário
find-network-details = Detalhes da rede
find-network-details-words = ipv4 ipv6 dhcp manual estático endereço gateway dns proxy limitada automático compartilhar código qr
find-hotspot = Ponto de acesso
find-hotspot-words = compartilhar internet conexão roteador hotspot wifi código qr
find-tailscale = Tailscale
find-tailscale-words = vpn tailnet nó de saída exit node conectar
find-zerotier-networks = Redes ZeroTier
find-zerotier-networks-words = vpn entrar sair rede id
find-the-vpn-in-quick-settings = A VPN nas configurações rápidas
find-the-vpn-in-quick-settings-words = bloco alternar botão interruptor qual
find-sound-output-and-volume = Saída de som e volume
find-sound-output-and-volume-words = alto-falante caixa de som fones áudio alto silenciar mudo dispositivo hdmi
find-microphone = Microfone
find-microphone-words = som entrada gravar áudio silenciar mudo nível mic
find-volume-of-each-app = Volume de cada app
find-volume-of-each-app-words = som mixer áudio por aplicativo app mover saída
find-wallpaper = Papel de parede
find-wallpaper-words = fundo plano de fundo imagem foto área de trabalho wallpaper
find-wallpaper-folder = Pasta de papéis de parede
find-wallpaper-folder-words = diretório pasta imagens caminho escolher seletor navegar recentes
find-choose-a-picture = Escolher uma imagem
find-choose-a-picture-words = arquivo seletor navegar qualquer imagem foto
find-no-wallpaper = Sem papel de parede
find-no-wallpaper-words = fundo liso cor sólida nenhum nenhuma
find-borders-panels-popups-and-menus-windows = Bordas: painéis, pop-ups e menus, janelas
find-borders-panels-popups-and-menus-windows-words = contorno tinta linha borda moldura traço painel dock popup pop-up menu janela softcore retro retrô
find-light-on-the-panels = Luz nos painéis
find-how-pop-ups-open = Como os pop-ups abrem
find-light-on-the-panels-words = brilho ponteiro luz rastreio varredura barra painel efeito
find-how-pop-ups-open-words = animação movimento mola desdobrar desfoque abrir fechar pop-ups notificações lançador ajustes rápidos calendário força quique
find-style-modern-or-retro = Estilo: moderno ou retrô
find-style-modern-or-retro-words = aparência retrô retro moderno adesivo tinta contorno sombra etiqueta site clássico plano calmo chamativo discreto forte borda
find-cursor-theme-and-size = Tema e tamanho do cursor
find-icons-drawn-in-your-colors = Ícones desenhados nas suas cores
find-icons-drawn-in-your-colors-words = ícones blocos forma círculo acabamento vidro tinta anel pastas arquivos cores papel de parede destaque tema dinâmico
find-cursor-theme-and-size-words = ponteiro mouse seta mão tema tamanho maior menor retrô moderno vidro xcursor
find-colors-from-the-wallpaper = Cores do papel de parede
find-colors-from-the-wallpaper-words = matugen cores dinâmicas material you esquema gerar
find-color-scheme-dark-or-light = Esquema de cores: escuro ou claro
find-color-scheme-dark-or-light-words = matugen cores modo tema escuro claro
find-color-scheme-style = Estilo do esquema de cores
find-color-scheme-style-words = matugen tonal spot vibrant expressive monochrome rainbow fidelity neutral content fruit salad vibrante expressivo monocromático arco-íris fidelidade neutro conteúdo salada de frutas
find-wallpaper-per-screen = Papel de parede por tela
find-wallpaper-per-screen-words = monitor saída tela cada diferente própria imagem várias multi
find-wallpaper-transition = Transição do papel de parede
find-wallpaper-transition-words = animação esmaecer fade deslizar crescer duração mudança efeito
find-color-contrast = Contraste das cores
find-color-contrast-words = matugen cores mais forte mais suave contraste
find-screen-the-colors-are-made-from = Tela de onde vêm as cores
find-screen-the-colors-are-made-from-words = matugen cores principal monitor saída extrair origem fonte
find-add-rivet-s-colors-to-matugen = Adicionar as cores do Rivet ao matugen
find-add-rivet-s-colors-to-matugen-words = modelo template configuração config instalar
find-where-the-colors-come-from = De onde vêm as cores
find-where-the-colors-come-from-words = papel de parede paleta destaque seguir área de trabalho cores matugen sistema origem tema
find-light-or-dark = Claro ou escuro
find-light-or-dark-words = tema modo escuro claro sistema aparência estilo
find-accent-color = Cor de destaque
find-accent-color-words = cor destaque realce tom acento
find-color-palette = Paleta de cores
find-color-palette-words = cores esquema tema predefinição embutida nord dracula gruvbox catppuccin solarized tokyo night one dark sem matugen
find-surface-color = Cor da superfície
find-surface-color-words = fundo cor superfície preto ardósia azul-marinho papel personalizada própria tom base
find-icon-theme = Tema de ícones
find-icon-theme-words = ícones apps bandeja papirus adwaita breeze sistema instalado conjunto
find-terminals-and-editors-in-the-theme-s-colors = Terminais e editores nas cores do tema
find-terminals-and-editors-in-the-theme-s-colors-words = aplicativos apps kitty ghostty alacritty foot zed btop terminal editor cores esquema combinar papel de parede
find-discord-and-btop-in-the-theme-s-colors = Discord e btop nas cores do tema
find-discord-and-btop-in-the-theme-s-colors-words = aplicativos apps discord betterdiscord vencord vesktop equibop btop chat monitor sistema esquema cores papel parede
find-apps-built-with-qt-in-the-theme-s-colors = Apps feitos com Qt nas cores do tema
find-apps-built-with-qt-in-the-theme-s-colors-words = aplicativos apps qt qt6ct qt5ct kde vlc keepassxc esquema cores papel parede
find-browsers-in-the-theme-s-color = Navegadores na cor do tema
find-browsers-in-the-theme-s-color-words = aplicativos apps chromium chrome brave edge helium navegador web tema cor combinar papel de parede
find-secondary-and-tertiary-colors = Cores secundária e terciária
find-secondary-and-tertiary-colors-words = outras colorido paleta quanto destaque só algumas muito
find-font = Fonte
find-font-words = tipo de letra família texto letras tipografia
find-text-size = Tamanho do texto
find-text-size-words = fonte escala maior menor grande pequeno zoom
find-panel-and-dock-look = Aparência do painel e do dock
find-panel-and-dock-look-words = cantos raio arredondado opacidade transparência contorno borda
find-panel-popups-float-or-attach = Pop-ups do painel flutuam ou se prendem
find-panel-popups-float-or-attach-words = popup pop-up widget flutuar flutuante preso grudado junto gaveta calendário configurações rápidas menu
find-panel-and-dock-colors = Cores do painel e do dock
find-panel-and-dock-colors-words = fundo tom principal secundária terciária destaque cor
find-panels = Painéis
find-panels-words = barra topo superior inferior base barra de tarefas status
find-softcore = Softcore
find-softcore-words = compositor gerenciador de janelas janelas tiling lado a lado rolagem colunas configurações
find-key-bindings = Atalhos de teclado
find-key-bindings-words = softcore teclado atalhos teclas de atalho teclas associar spawn mod super
find-keyboard-layout-and-key-repeat = Layout do teclado e repetição de teclas
find-keyboard-layout-and-key-repeat-words = softcore xkb idioma variante opções repetição atraso taxa abnt
find-touchpad-tap-to-click-and-natural-scrolling = Touchpad: tocar para clicar e rolagem natural
find-touchpad-tap-to-click-and-natural-scrolling-words = softcore ponteiro mouse trackpad cursor tamanho tema toque
find-columns-and-the-overview = Colunas e a visão geral
find-columns-and-the-overview-words = softcore coluna larguras rolar vertical horizontal abas rascunho scratchpad
find-blur-and-animations = Desfoque e animações
find-blur-and-animations-words = softcore movimento velocidade translúcido transparente sombra blur
find-displays = Telas
find-displays-words = telas monitores saídas disposição posição
find-resolution-and-refresh-rate = Resolução e taxa de atualização
find-resolution-and-refresh-rate-words = tela monitor modo hz hertz tamanho
find-display-scale = Escala da tela
find-display-scale-words = monitor escala hidpi fracionária zoom porcentagem
find-rotate-a-screen = Girar uma tela
find-rotate-a-screen-words = tela monitor rotação retrato virar vrr taxa variável
find-hdr-and-color-profile = HDR e perfil de cores
find-hdr-and-color-profile-words = alto alcance dinâmico branco sdr brilho nits icc icm calibração softcore
find-turn-screens-off = Desligar as telas
find-turn-screens-off-words = apagar monitor suspender energia dpms agora
find-panel-position = Posição do painel
find-panel-position-words = borda topo superior inferior esquerda direita lado vertical mover
find-panel-offset-and-room-before-windows = Deslocamento do painel e espaço antes das janelas
find-panel-offset-and-room-before-windows-words = margem distância da borda da tela espaço reservado zona exclusiva
find-spacer = Espaçador
find-spacer-words = painel item espaço vazio lacuna entre itens
find-panel-length = Comprimento do painel
find-panel-length-words = porcentagem largura altura curto estreito parte da tela posição início centro fim
find-hide-the-panel = Ocultar o painel
find-hide-the-panel-words = ocultar automaticamente auto-ocultar esconder inteligente deslizar painel
find-panel-shape-floating-edge-to-edge-or-islands = Formato do painel: flutuante, de ponta a ponta ou ilhas
find-panel-shape-floating-edge-to-edge-or-islands-words = painel formato estilo arredondado margem largura total ilhas pílulas
find-panel-screen = Tela do painel
find-panel-screen-words = monitor saída tela todas as telas
find-add-or-remove-a-panel = Adicionar ou remover um painel
find-add-or-remove-a-panel-words = novo duplicar segundo painel
find-sub-panels = Subpainéis
find-sub-panels-words = subpainel gaveta prateleira extra oculto painel desenrolar revelar ficar aberto prender atalho de teclado
find-panel-items = Itens do painel
find-panel-items-words = zonas esquerda centro direita arrastar reordenar widgets adicionar inicializador rede bluetooth mídia notificações energia
find-launcher-icon = Ícone do inicializador
find-launcher-icon-words = apps menu iniciar botão símbolo logo distro distribuição grade personalizado imagem
find-clock-format = Formato do relógio
find-clock-format-words = hora data 24 horas 12 horas am pm strftime personalizado segundos
find-workspace-indicator = Indicador de espaços de trabalho
find-workspace-indicator-words = estilo aparência pílulas pontos números nomes ocultar vazias rolar alternar workspaces
find-ai-usage = Uso de IA
find-ai-usage-words = claude codex grok openrouter deepseek limites cota uso fixar chaves ia
find-weather-in-the-panel = Clima no painel
find-weather-in-the-panel-words = clima previsão temperatura local cidade localização celsius fahrenheit unidades chuva
find-volume-in-the-panel = Volume no painel
find-volume-in-the-panel-words = som áudio alto-falante ícone porcentagem rolar silenciar mudo
find-brightness-in-the-panel = Brilho no painel
find-brightness-in-the-panel-words = tela luz de fundo ícone porcentagem rolar
find-battery-in-the-panel = Bateria no painel
find-battery-in-the-panel-words = energia carga ícone porcentagem ocultar carregada cheia
find-power-menu-layout = Layout do menu de energia
find-power-menu-layout-words = estilo desligar reiniciar sair encerrar sessão bloquear suspender menu grade linha confirmar perguntar
find-dock-in-the-panel = Dock no painel
find-dock-in-the-panel-words = apps fixados barra de tarefas inicializador favoritos abertos em execução item do painel
find-system-tray = Bandeja do sistema
find-system-tray-words = ícones de status notificador appindicator bandeja recolorir monocromático passivo inativo
find-show-the-dock = Mostrar o dock
find-show-the-dock-words = dock ativar desativar barra de tarefas
find-dock-icon-size = Tamanho dos ícones do dock
find-dock-icon-size-words = maior menor escala
find-hide-the-dock = Ocultar o dock
find-hide-the-dock-words = ocultar automaticamente auto-ocultar esconder inteligente
find-keep-windows-clear-of-the-dock = Manter as janelas longe do dock
find-keep-windows-clear-of-the-dock-words = reservar espaço zona exclusiva sobrepor sobreposição
find-dots-under-running-apps = Pontos sob os apps em execução
find-dots-under-running-apps-words = indicador janelas abertas
find-show-open-apps-in-the-dock = Mostrar apps abertos no dock
find-show-open-apps-in-the-dock-words = em execução não fixados janelas
find-dock-look = Aparência do dock
find-dock-look-words = cantos raio opacidade fundo tom destaque contorno cor principal secundária terciária
find-pinned-apps = Apps fixados
find-pinned-apps-words = favoritos adicionar remover reordenar fixar desafixar
find-hidden-apps = Apps ocultos
find-hidden-apps-words = ocultar mostrar esconder remover visível lançador
find-launcher-as-a-grid-or-a-list = Inicializador em grade ou lista
find-launcher-as-a-grid-or-a-list-words = apps menu visualização linhas ícones blocos
find-launcher-in-the-middle-or-from-the-panel = Inicializador no meio ou a partir do painel
find-launcher-in-the-middle-or-from-the-panel-words = centro centralizado preso painel posição lugar onde abre
find-quick-settings-symbol = Símbolo das configurações rápidas
find-quick-settings-symbol-words = ícone controles interruptores botões blocos engrenagem central de controle
find-launcher-font = Fonte do inicializador
find-launcher-font-words = tipo de letra família texto letras própria
find-launcher-size = Tamanho do inicializador
find-launcher-size-words = pequeno médio grande largura altura maior
find-launcher-icon-size = Tamanho dos ícones do inicializador
find-launcher-icon-size-words = apps ícones maior menor
find-answer-sums-in-the-launcher = Responder contas no inicializador
find-answer-sums-in-the-launcher-words = calculadora calc matemática contas cálculo
find-find-files-from-the-launcher = Encontrar arquivos pelo inicializador
find-find-files-from-the-launcher-words = buscar procurar documentos conteúdo texto pdf índice pastas excluir refazer
find-dim-the-screen-behind-the-launcher = Escurecer a tela atrás do inicializador
find-dim-the-screen-behind-the-launcher-words = escurecer sobreposição fundo
find-open-the-launcher-with-a-key = Abrir o inicializador com uma tecla
find-open-the-launcher-with-a-key-words = associar atalho tecla de atalho msg
find-plugins = Plugins
find-plugins-words = extensões complementos add-ons addons terceiros oficiais item do painel instalar ativar
find-hooks = Ganchos
find-hooks-words = hooks executar um comando script evento ao bloquear desbloquear inatividade papel de parede notificação espaço de trabalho mídia
find-edit-the-desktop-s-widgets = Editar os widgets da área de trabalho
find-edit-the-desktop-s-widgets-words = widget relógio data mover redimensionar posicionar adicionar remover tela monitor
find-hud = HUD
find-hud-words = visão geral painel central canto ativo tecla apps grade calendário eventos música dashboard
find-open-the-hud-from-a-corner = Abrir o HUD a partir de um canto
find-open-the-hud-from-a-corner-words = canto ativo superior inferior esquerdo direito
find-lock-screen-layout = Layout da tela de bloqueio
find-lock-screen-layout-words = tela de bloqueio layout widgets barra lateral adesivo pôster mesa moderno retrô estilo aparência
find-what-the-lock-screen-shows = O que a tela de bloqueio mostra
find-what-the-lock-screen-shows-words = tela de bloqueio data imagem avatar nome bateria música mídia tocando player controles
find-lock-screen-wallpaper = Papel de parede da tela de bloqueio
find-lock-screen-wallpaper-words = tela de bloqueio papel de parede desfoque escurecer fundo
find-lock-screen-message = Mensagem da tela de bloqueio
find-lock-screen-message-words = tela de bloqueio login mensagem nota texto linha achados e perdidos contato dono
find-lock-screen-buttons = Botões da tela de bloqueio
find-lock-screen-buttons-words = tela de bloqueio suspender reiniciar desligar energia botões
find-ask-for-the-password-for-administrator-rights = Pedir a senha para permissões de administrador
find-ask-for-the-password-for-administrator-rights-words = polkit autenticação agente prompt pkexec sudo root admin autorizar
find-widgets-side = Lado dos widgets
find-widgets-side-words = esquerda direita
find-your-picture = Sua imagem
find-your-picture-words = avatar rosto foto perfil usuário conta nome bloqueio login
find-weather-place-and-units = Local e unidades do clima
find-weather-place-and-units-words = clima cidade localização celsius fahrenheit previsão
find-online-accounts = Contas online
find-online-accounts-words = contas google gmail microsoft outlook icloud yahoo fastmail aol entrar senha de app e-mail email calendário contatos
find-your-own-google-or-microsoft-app = Seu próprio app do Google ou da Microsoft
find-your-own-google-or-microsoft-app-words = client id secret segredo oauth app próprio entrar
find-burrow-bubble = Burrow Bubble
find-burrow-bubble-words = servidor nuvem sincronizar sincronização parear pareamento código auto-hospedado esquecer desconectar dispositivos
find-import-export = Importar / exportar
find-import-export-words = perfis perfil backup cópia de segurança exportar importar restaurar desfazer salvar configuração copiar outro computador burrow bubble
find-notifications = Notificações
find-notifications-words = pop-ups popups avisos cartões histórico mako dunst canto posição lugar largura tempo limite duração segundos quantas
find-screenshots = Capturas de tela
find-screenshots-words = captura de tela print screenshot capturar editar imagem marcar anotar recortar snip satty swappy depois
find-notification-look = Aparência das notificações
find-notification-look-words = cartões cantos raio opacidade cor fundo contorno borda estilo
find-volume-and-brightness-pop-up = Pop-up de volume e brilho
find-volume-and-brightness-pop-up-words = osd indicador na tela popup pop-up posição lugar topo meio inferior tamanho cor principal secundária terciária duração caps num lock
find-night-light = Luz noturna
find-night-light-words = calor kelvin temperatura luz azul horário pôr nascer do sol
find-default-apps = Apps padrão
find-default-apps-words = aplicativos abrir com tipos de arquivo associações mimeapps padrões escolher
find-default-web-browser = Navegador padrão
find-default-web-browser-words = navegador internet web links http firefox chrome
find-default-email-app = App de e-mail padrão
find-default-email-app-words = e-mail email correio mailto cliente thunderbird
find-default-file-manager = Gerenciador de arquivos padrão
find-default-file-manager-words = arquivos pastas diretório navegar
find-default-terminal = Terminal padrão
find-default-terminal-words = terminal emulador console shell abrir no terminal xdg-terminal-exec
find-default-text-editor = Editor de texto padrão
find-default-text-editor-words = editor texto código simples fonte
find-default-music-and-video-players = Players de música e vídeo padrão
find-default-music-and-video-players-words = áudio mídia player reprodutor vídeo filme músicas
find-default-picture-viewer = Visualizador de imagens padrão
find-default-picture-viewer-words = imagem foto imagens fotos visualizador
find-default-pdf-and-document-reader = Leitor de PDF e documentos padrão
find-default-pdf-and-document-reader-words = pdf documentos leitor quadrinhos gibis epub
find-default-archive-manager = Gerenciador de arquivos compactados padrão
find-default-archive-manager-words = zip tar compactados compactar descompactar extrair
find-default-calendar = Calendário padrão
find-default-calendar-words = ics calendário agenda eventos webcal
find-clipboard-history = Histórico da área de transferência
find-clipboard-history-words = copiar colar cópias gerenciador de área de transferência histórico fixar lembrar guardar reiniciar salvar senhas
find-keyboard-shortcuts = Atalhos de teclado
find-keyboard-shortcuts-words = teclas associar teclas de atalho comandos msg inicializador
find-window-gaps-borders-and-corners = Espaços, bordas e cantos das janelas
find-window-gaps-borders-and-corners-words = espaços bordas cantos arredondados sombras fora de foco opacidade justo confortável espaçoso janelas compositor niri hyprland sway mango
find-panel-size-compact-regular-or-roomy = Tamanho do painel: compacto, normal ou espaçoso
find-panel-size-compact-regular-or-roomy-words = altura espessura largura espaçamento entre itens compacto espaçoso pequeno grande
find-animations-off-smooth-or-snappy = Animações: desativadas, fluidas ou ágeis
find-animations-off-smooth-or-snappy-words = softcore movimento velocidade rápido lento ágil fluido desativado
find-when-the-screen-dims-locks-and-sleeps = Quando a tela escurece, bloqueia e dorme
find-when-the-screen-dims-locks-and-sleeps-words = inatividade tempo escurecer bloquear suspender telas desligadas economia de bateria equilibrado tranquilo minutos
find-about-rivet-shell = Sobre o Rivet Shell
find-about-rivet-shell-words = versão licença
search-no-settings-match = Nenhuma configuração encontrada
search-results = { $count ->
        [one] 1 resultado
       *[other] { $count } resultados
    }
search-in-advanced = { $place }, em Avançado
ipc-not-running = O Rivet Shell não está em execução nesta sessão

## The command line

cli-help-about = Rivet Shell: painel, dock, lançador, widgets e papel de parede para desktops Wayland
cli-help-usage = Uso:
cli-help-start = Iniciar o shell nesta sessão Wayland
cli-help-settings = A janela de configurações
cli-help-colors = Criar as cores do desktop a partir de uma imagem com o matugen
cli-help-palette =
    Usar uma paleta incluída para as cores (sem nome: mostra
    a lista)
cli-help-plugin =
    Plugins de outras pessoas: os instalados, os compartilhados,
    e como adicionar ou remover um. install também aceita a pasta
    de um plugin, um .tar.gz ou um endereço
cli-help-ai = O uso dos planos de IA, como o item de IA do painel o lê
cli-help-lock =
    Bloquear a tela (o shell faz isso sozinho quando ocioso e antes
    de suspender); --preview mostra sem bloquear
cli-help-greeter =
    A tela de login para o greetd: executa o rivet-greeter com as
    mesmas palavras se estiver instalado; senão, mostra daqui;
    sudo rivet-shell greeter --setup cria a pasta compartilhada
cli-help-msg =
    Dar um comando ao shell em execução: launcher, control-center, calendar,
    power, network, bluetooth, battery, ai, weather, sound, media, overview,
    clipboard (cada um abre ou fecha); clipboard N (copia de novo a
    N-ésima cópia da lista), clipboard clear; volume up|down|mute|N,
    mic mute, brightness up|down|N, media play-pause|next|previous|raise,
    dnd, night-light, keep-awake (cada um liga ou desliga);
    subpanel NAME (abre ou fecha esse subpainel; acrescente open,
    close ou stay); lock, unlock, settings,
    wallpaper PATH|random|next|previous, reload, quit
cli-help-desktop-entry =
    Adicionar as configurações do Rivet Shell ao lançador de
    aplicativos (para este usuário)
cli-help-service =
    Iniciar o shell com a sua sessão como serviço do systemd (para
    este usuário); --remove-service o remove
cli-help-help = Esta ajuda
cli-help-version = A versão
cli-help-after =
    Inicie pelo seu compositor (niri: { $niri }; Hyprland 0.57 ou
    mais novo, em hyprland.lua: { $lua };
    Hyprland anterior ao 0.57, em hyprland.conf: { $conf }; Sway: { $sway }), ou como
    serviço com --install-service se o compositor iniciar a sessão gráfica do systemd
    (niri-session, uwsm). Atribua uma tecla a `rivet-shell msg launcher` e outra a
    `rivet-shell msg hud` para o HUD. Funciona no niri, Hyprland, Sway, river, labwc,
    Wayfire e COSMIC, não no GNOME, e precisa do matugen para tirar as cores do papel
    de parede.
cli-msg-what = msg o quê? ({ $commands })
cli-unknown-command = comando desconhecido: { $command } (veja --help)

# The overview, the wallpaper item and the Desktop page.
item-wallpaper = Papel de parede
item-wallpaper-about = Clique para ver as imagens de papel de parede.
access-overview = Visão geral
overview-home = Início
overview-media = Mídia
overview-customize = Personalizar
overview-done = Concluir
overview-add = Adicionar ao início
overview-remove = Remover
overview-move-earlier = Mover para antes
overview-move-later = Mover para depois
overview-make-wide = Alargar
overview-make-narrow = Estreitar
overview-nothing-here-yet = Nada aqui ainda. Escolha Personalizar para adicionar algo.
overview-turned-off-in-plugins = Desativado em Plugins
wall-pop-wallpaper-settings = Ajustes do papel de parede
wall-pop-previous-picture = Imagem anterior
wall-pop-random-picture = Imagem aleatória
wall-pop-next-picture = Próxima imagem
settings-desktop = Área de trabalho
set-nav-the-overview-and-the-hud = A visão geral e o HUD
settings-open-the-overview-from-the-clock = Abrir a visão geral pelo relógio
settings-customize-the-overview = Personalizar a visão geral
settings-reset-the-overview = Redefinir a visão geral
settings-open-the-overview = Abrir a visão geral
set-item-opts-open-the-overview-when-clicked = Abrir a visão geral ao clicar
section-overview = Visão geral
section-overview-tabs = Abas da visão geral
find-overview = Visão geral
find-overview-words = painel relógio clique abas mídia calendário ajustes rápidos clima papel de parede
find-overview-tabs = Abas da visão geral
find-overview-tabs-words = ordem mostrar ocultar mídia calendário ajustes rápidos clima papel de parede

section-title-bars = Barras de título
settings-title-bars-look = Aparência dos botões
settings-title-bars-side = Lado dos botões
settings-title-bars-buttons = Botões
settings-title-bars-title = Título
settings-title-bars-height = Altura
settings-title-bars-icon = Ícone do app
settings-title-bars-unfocused = Outras janelas
settings-title-bars-match = Igual ao estilo
settings-title-bars-match-is = Igual ao estilo ({ $name })
settings-title-bars-show = Mostrar
settings-title-bars-hide = Ocultar
settings-title-bars-sample-focused = Janela em foco
settings-title-bars-sample-other = Outra janela
settings-title-bars-toolkits = Apps GTK e KDE usam o lado e os botões escolhidos aqui.
find-title-bars = Barras de título
find-title-bars-words = decorações janela botões fechar minimizar maximizar semáforo esquerda direita lado altura ícone app sem foco gtk kde moldura

section-windows = Janelas
section-keyboard-and-touchpad = Teclado e touchpad
set-softcore-page-a-softcore-setting = Uma configuração do Softcore. Clique para vê-la na página do Softcore.
set-softcore-page-see-setting = Ver { $setting } na página do Softcore

## What rivet-shell prints on the command line
cli-no-own-path = este programa não foi encontrado: { $error }
cli-couldnt-write = não foi possível gravar { $path }: { $error }
cli-couldnt-remove = não foi possível remover { $path }: { $error }
cli-no-systemctl = o systemctl não está instalado, então não há serviço para configurar aqui
cli-systemctl-failed = systemctl --user { $args } falhou: { $error }
cli-service-not-installed = o serviço não está instalado para este usuário
cli-added = { $path } adicionado
cli-removed = { $path } removido
cli-service-added = Agora o Rivet Shell inicia com a sua sessão. Tire a linha dele das configurações do seu compositor e depois entre novamente ou execute: { $command }
cli-service-removed = De agora em diante, inicie o Rivet Shell pelas configurações do seu compositor.
cli-settings-window-failed = não foi possível abrir a janela de configurações: { $error }
cli-colors-made = Cores criadas a partir de { $path }
cli-no-palette = nenhuma paleta chamada “{ $name }” (rivet-shell palette mostra a lista)
cli-already-running = já está em execução nesta sessão (rivet-shell msg quit o encerra)
cli-plugin-what = plugin o quê? (list, available, install NAME, remove NAME)
cli-plugin-official = oficial
cli-plugin-third-party = de terceiros
cli-plugin-needs = { $from }, requer { $app }
cli-plugin-on = ativado
cli-plugin-off = desativado
cli-plugin-revoked = revogado: { $why }
cli-plugin-needs-mark = (requer { $app })
cli-plugin-installed-mark = (instalado)
cli-plugin-none-shared = Nenhum plugin foi compartilhado ainda.
cli-plugin-unknown = nenhum plugin compartilhado se chama { $name } (veja rivet-shell plugin available)
cli-plugin-installed = { $name } foi instalado em { $folder }.
cli-plugin-turn-on = Ative-o em Configurações, Plugins.
cli-greeter-fallback = Não foi possível iniciar { $path } ({ $error }), então a tela de login roda pelo Rivet Shell.
cli-greeter-unknown = rivet-shell greeter não reconhece { $word }. Execute sem nada para a tela de login, ou com --setup.
cli-greeter-no-folder = Não foi possível criar { $path } ({ $error }). Execute com sudo.
cli-greeter-made = { $path } foi criado. O Rivet Shell de cada pessoa agora deixa ali o papel de parede e a aparência.
cli-greeter-config = Para usar a tela de login, defina a sessão padrão do greetd em { $file }:
cli-greeter-after = Depois troque o papel de parede (ou reinicie o Rivet Shell) para que o seu seja deixado ali, e reinicie o greetd.

## Printers

printers-program-is-missing = { $program } não está instalado
printers-took-too-long = O sistema de impressão demorou demais para responder
printers-it-didnt-work = Não funcionou
printers-the-server-refused = O servidor de impressão recusou: sua conta precisa de direitos de administrador nele
printers-needs-an-administrator-without-pkexec = Isso exige um administrador, e o pkexec não está instalado
printers-needs-an-administrators-password = Isso exige a senha de um administrador
printers-no-driver-for-it = Nenhum driver para esta impressora está instalado
printers-demo-office = Laser do escritório
printers-demo-study = Escritório de casa
printers-demo-photo = Jato de tinta para fotos

## Settings: printers

set-printers-ready = Pronta
set-printers-printing = Imprimindo
set-printers-paused = Pausada
set-printers-offline = Offline
set-printers-out-of-paper = Sem papel
set-printers-needs-attention = Requer atenção
set-printers-default = Padrão
set-printers-waiting = Na fila
set-printers-set-as-default = Definir como padrão
set-printers-pause-printer = Pausar impressora
set-printers-resume-printer = Retomar impressora
set-printers-print-test-page = Imprimir página de teste
set-printers-advanced-settings = Configurações avançadas
set-printers-opens-cups-in-the-browser = Abre a página web do CUPS no navegador.
set-printers-remove = Remover
set-printers-remove-this-printer = Remover { $name }?
set-printers-keep-it = Manter
set-printers-queue = Fila
set-printers-cancel-job = Cancelar trabalho
set-printers-pause-job = Pausar trabalho
set-printers-resume-job = Retomar trabalho
set-printers-reading = Lendo as impressoras…
set-printers-printing-needs-cups = O CUPS, que cuida da impressão, não está instalado
set-printers-install-the-cups-package = Instale o pacote cups para adicionar impressoras.
set-printers-cups-isnt-running = O CUPS, que cuida da impressão, não está em execução
set-printers-install-cups-then-start-it = Instale o pacote cups se faltar e depois inicie-o.
set-printers-advanced-has-the-command = Mude para Avançado para ver o comando que o inicia.
set-printers-start-cups = Iniciar o CUPS
set-printers-no-printers-yet = Nenhuma impressora ainda. Adicione uma abaixo.
set-printers-find-printers = Procurar impressoras
set-printers-looking = Procurando…
set-printers-find-as-administrator = Procurar como administrador
set-printers-finding-printers-needs-an-administrator = Aqui, procurar impressoras exige a senha de um administrador.
set-printers-no-new-printers-found = Nenhuma impressora nova encontrada.
set-printers-add = Adicionar
set-printers-address = Endereço da impressora
set-printers-a-host-name-or-a-device-address = Um nome como printer.local ou um endereço completo como ipp://printer.local/ipp/print.
set-printers-adding = Adicionando a impressora…

## Settings: printers, in the sidebar and search

settings-printers = Impressoras
set-nav-printers-their-queues-and-adding-one = Suas impressoras, as filas delas e como adicionar novas
section-printers = Impressoras
section-add-a-printer = Adicionar uma impressora
find-printers = Impressoras
find-printers-words = imprimir impressão cups fila trabalho papel padrão teste remover
find-add-a-printer = Adicionar uma impressora
find-add-a-printer-words = procurar rede usb wifi ipp airprint instalar nova

## Accessibility page
settings-accessibility = Acessibilidade
set-nav-contrast-text-size-and-motion = Contraste, tamanho do texto e movimento
section-seeing = Visão
section-motion = Movimento
set-access-high-contrast = Alto contraste
set-access-high-contrast-hint = Fundos lisos, texto com força total e uma borda em cada controle.
set-access-text-size = Tamanho do texto
set-access-text-size-hint = Aumenta o texto nos apps da Rivetsoft, além do tamanho próprio de cada app.
set-access-reduce-motion = Reduzir movimento
set-access-reduce-motion-hint = Painéis, pop-ups e janelas aparecem e somem na hora, em vez de deslizar, esmaecer ou quicar.
find-high-contrast = Alto contraste
find-high-contrast-words = acessibilidade contraste visão baixa legível contorno preto branco forte
find-larger-text = Texto maior
find-larger-text-words = acessibilidade tamanho texto fonte escala maior zoom visão
find-reduce-motion = Reduzir movimento
find-reduce-motion-words = acessibilidade animações movimento enjoo parado deslizar esmaecer quicar
section-zoom = Zoom
section-typing = Digitação
set-access-zoom-keys = Super+Alt+8 liga ou desliga; Super+Alt+= e Super+Alt+- aproximam e afastam.

## The Start Menu, and plugins' own popups

plugin-start-menu-name = Menu Iniciar
plugin-start-menu-description = Seus apps, apps fixados, arquivos recentes e botões de energia em um só menu
start-menu-start = Iniciar
start-menu-search-hint = Pesquisar apps e arquivos
start-menu-pinned = Fixados
start-menu-all-apps = Todos os Apps
start-menu-pins-go-here = Os apps fixados aparecem aqui. Clique com o botão direito em um app para fixá-lo.
start-menu-recent = Recentes
start-menu-recent-files-show-up-here = Os arquivos que você abrir aparecem aqui.
start-menu-back = Voltar
start-menu-by-category = Categorias
start-menu-a-to-z = De A a Z
start-menu-pin-to-start = Fixar no Iniciar
start-menu-unpin-from-start = Desafixar do Iniciar
view-type-to-search = Digite para pesquisar
view-apps = Apps
view-other-results = Outros resultados
view-drag-or-ctrl-arrows-to-move = Arraste, ou pressione Ctrl e uma seta, para movê-lo
view-category-accessories = Acessórios
view-category-development = Desenvolvimento
view-category-education = Educação
view-category-games = Jogos
view-category-graphics = Gráficos
view-category-internet = Internet
view-category-office = Escritório
view-category-science = Ciência
view-category-sound-and-video = Som e vídeo
view-category-settings = Configurações
view-category-system = Sistema
view-category-other = Outros
set-plugins-needs-a-newer-rivet-shell = Precisa de um Rivet Shell mais novo
plugin-slot-from = { $label } ({ $plugin })
set-plugins-asks-for = Pede: { $list }
set-plugins-permission-apps = seus apps
set-plugins-permission-launch = abrir apps e arquivos
set-plugins-permission-pins = os apps fixados no dock
set-plugins-permission-recent = os arquivos recentes
set-plugins-permission-user = seu nome e sua foto
set-plugins-permission-power = bloquear e os botões de energia
set-plugins-permission-keys = a tecla Super
osk-name = Teclado na tela
osk-keys = Teclas
osk-shift = Shift
osk-ctrl = Ctrl
osk-caps = Caps
osk-caps-lock = Caps Lock
osk-escape = Esc
osk-backspace = Backspace
osk-tab = Tab
osk-enter = Enter
osk-space = Espaço
osk-left = Esquerda
osk-right = Direita
osk-up = Cima
osk-down = Baixo
osk-home = Home
osk-end = End
osk-page-up = Page Up
osk-page-down = Page Down
osk-insert = Insert
osk-delete = Delete
osk-page-up-short = PgUp
osk-page-down-short = PgDn
osk-insert-short = Ins
osk-delete-short = Del
osk-letters = Letras
osk-symbols = Símbolos
osk-smaller = Teclas menores
osk-larger = Teclas maiores
osk-dock = Encaixar na parte de baixo
osk-float = Flutuar
osk-hide = Ocultar o teclado
osk-move = Mover o teclado
osk-no-typing = Esta área de trabalho não aceita digitação de um teclado na tela.
osk-no-layout = Não foi possível ler o layout do teclado, então o teclado na tela não tem teclas para mostrar.
bar-on-screen-keyboard = Teclado na tela
item-keyboard = Teclado
item-keyboard-about = Mostra ou oculta o teclado na tela.
section-on-screen-keyboard = Teclado na tela
find-on-screen-keyboard = Teclado na tela
find-on-screen-keyboard-words = acessibilidade teclado virtual toque digitar clicar teclas ponteiro mouse permanência aderência
set-access-osk = Teclado na tela
set-access-osk-hint = Digite clicando em teclas na tela. Adicione o item Teclado na página Painéis para mostrá-lo e ocultá-lo.
set-access-osk-auto = Mostrar quando um campo de texto estiver pronto para digitação
set-access-osk-float = Flutuar em vez de encaixar embaixo
set-access-osk-size = Tamanho das teclas
set-access-osk-dwell = Digitar deixando o ponteiro parado sobre uma tecla
set-access-osk-dwell-hint = Para digitar sem pressionar um botão.
set-access-osk-dwell-time = Esperar
set-access-osk-seconds = { $seconds } s
item-input-source = Fonte de entrada
item-input-source-about = O método de entrada ou layout de teclado em uso. Clique para trocar.
section-input-methods = Métodos de entrada
find-input-methods = Métodos de entrada
find-input-methods-words = ime fcitx5 ibus chinês japonês coreano pinyin mozc hangul cjk idioma teclado digitar xmodifiers
set-input-none = Instale o fcitx5 ou o IBus para digitar em chinês, japonês ou coreano.
set-input-running = { $name } está em execução
set-input-not-running = { $name } está instalado, mas não em execução
set-input-start = Iniciar { $name } com a sessão
set-input-start-hint = Ele inicia quando você entra, e apps X11 também podem usá-lo.
set-input-configure = Configurar…

## Rivet Lockbox: the keyring's password window and the Passwords page

keyring-unlock-collection = Desbloquear { $collection }
keyring-choose-a-password-for-collection = Escolha uma senha para { $collection }
keyring-change-the-password-for-collection = Alterar a senha de { $collection }
keyring-app-wants-to-use-your-saved-passwords = { $app } quer usar suas senhas salvas.
keyring-an-app-wants-to-use-your-saved-passwords = Um app quer usar suas senhas salvas.
keyring-use-your-login-password-to-unlock-it-when-you-log-in = Use sua senha de login e ele será desbloqueado quando você entrar.
keyring-apps-keep-their-saved-passwords = Suas senhas salvas continuam como estão.
keyring-password = Senha
keyring-new-password = Nova senha
keyring-new-password-again = Repita a nova senha
keyring-wrong-password-try-again = Essa senha não estava certa. Tente de novo.
keyring-the-passwords-didnt-match = As senhas não coincidem. Tente de novo.
keyring-unlock = Desbloquear
keyring-next = Próximo
keyring-create = Criar
keyring-change = Alterar
settings-passwords = Senhas
set-nav-saved-passwords-and-when-they-lock = Senhas salvas e quando elas são bloqueadas
section-saved-passwords = Senhas salvas
section-keyring = Chaveiro
find-saved-passwords = Senhas salvas
find-saved-passwords-words = chaveiro segredos lockbox copiar excluir buscar desbloquear
find-keyring-password = Senha do chaveiro
find-keyring-password-words = alterar senha bloquear agora tela suspender lockbox
set-passwords-reading = Lendo suas senhas salvas…
set-passwords-the-keyring-isnt-running = Não foi possível acessar o Rivet Lockbox.
set-passwords-other-keyring-answers = { $other } cuida das senhas salvas agora, então os apps não salvam novas aqui.
set-passwords-import-passwords = Importar senhas
set-passwords-importing = Importando… { $other } pode pedir a senha dele na própria janela.
set-passwords-imported-counts = Importadas: { $added }. Já estavam aqui: { $here }.
set-passwords-search = Buscar senhas
set-passwords-none-yet = Nenhuma senha salva ainda. Elas aparecem aqui quando um app salva uma.
set-passwords-locked = Bloqueado
set-passwords-unlock = Desbloquear
set-passwords-untitled = Sem nome
set-passwords-copy = Copiar
set-passwords-delete = Excluir
set-passwords-copy-password = Copiar senha
set-passwords-keep = Manter
set-passwords-it-leaves-the-clipboard-after-30-seconds = Ela sai da área de transferência depois de 30 segundos.
set-passwords-apps-will-ask-for-it-again = O app que a salvou vai pedi-la de novo.
set-passwords-copied-cleared-in-30-seconds = Copiada. Ela sai da área de transferência em 30 segundos.
set-passwords-changed-date = Alterada em { $date }
set-passwords-that-didnt-work = Isso não funcionou. Tente de novo.
set-passwords-change-password = Alterar senha
set-passwords-lock-now = Bloquear agora
set-passwords-lock-when-the-screen-locks = Bloquear quando a tela for bloqueada
set-passwords-lock-before-the-computer-sleeps = Bloquear antes de o computador suspender

## The desktop portal's questions (src/portal)
portal-allow = Permitir
portal-deny = Negar
portal-open = Abrir
portal-open-file = Abrir “{ $file }”
portal-open-link = Abrir link
portal-open-with = Abrir com
portal-choose-app = Escolha um app para abrir.
portal-no-apps = Nenhum app deste computador abre isto. Instale um que abra e tente de novo.
portal-share = Compartilhar
portal-share-details = Compartilhar seu nome e sua foto com { $app }?
portal-share-details-unnamed = Compartilhar seu nome e sua foto com este app?
portal-share-details-line = Ele poderá mostrar quem você é, mas não verá sua senha.
portal-add = Adicionar
portal-add-launcher = Adicionar “{ $name }” aos seus apps?
portal-launcher-web = Um app web de { $target }.
portal-launcher-app = { $app } está adicionando ao lançador.
portal-launcher-unnamed = Um app está adicionando ao lançador.
portal-launcher-name = Nome
portal-print = Imprimir
portal-print-title = Imprimir
portal-print-named = Imprimir “{ $title }”
portal-print-no-printers = Nenhuma impressora ainda. Adicione uma em Configurações, na página Impressoras.
portal-print-printer = Impressora
portal-print-copies = Cópias
portal-print-pages = Páginas
portal-print-all = Todas
portal-print-some = Algumas
portal-print-paper = Papel
portal-print-orientation = Orientação
portal-print-portrait = Retrato
portal-print-landscape = Paisagem
portal-print-color = Cor
portal-print-in-color = Colorido
portal-print-black-and-white = Preto e Branco
portal-print-two-sided = Frente e verso
portal-print-one-sided = Não
portal-print-long-edge = Borda Longa
portal-print-short-edge = Borda Curta
settings-privacy = Privacidade
set-nav-what-apps-may-do-and-the-apps-they-added = O que os apps podem fazer e os apps que eles adicionaram
section-app-permissions = Permissões dos apps
section-added-apps = Apps adicionados
find-app-permissions = Permissões dos apps
find-app-permissions-words = privacidade portal flatpak sandbox permitir negar captura papel de parede câmera microfone localização segundo plano perguntar redefinir
find-added-apps = Apps adicionados
find-added-apps-words = app web lançador atalho portal navegador instalar remover
find-notifications-from-each-app = Notificações de cada app
find-notifications-from-each-app-words = portal flatpak app silenciar bloquear permitir desligar
set-privacy-screenshots = Fazer capturas sem perguntar
set-privacy-wallpaper = Definir o papel de parede
set-privacy-notifications = Mostrar notificações
set-privacy-background = Rodar em segundo plano
set-privacy-location = Ver sua localização
set-privacy-camera = Usar a câmera
set-privacy-microphone = Usar o microfone
set-privacy-speakers = Tocar som
set-privacy-unsandboxed = Apps fora de um sandbox
set-privacy-none-asked = Nenhum app perguntou ainda.
set-privacy-ask-again = Perguntar de Novo
set-privacy-ask-again-hint = Esquecer esta resposta, para o app perguntar na próxima vez.
set-privacy-allowed = Permitido
set-privacy-not-allowed = Não permitido
set-privacy-couldnt = Não foi possível ler ou mudar as permissões dos apps: { $e }
set-privacy-no-launchers = Nenhum app adicionou um ainda.
set-privacy-remove-launcher = Remover { $name }
set-privacy-launchers-hint = Apps web e atalhos que seu navegador e outros apps adicionaram ao lançador.
set-privacy-no-notifying-apps = Apps que enviam notificações pela área de trabalho aparecem aqui.
portal-always-files = Sempre abrir este tipo de arquivo com ele
portal-always-links = Sempre abrir links como este com ele



## Settings: system services

sysbus-not-allowed = Nada mudou, porque a senha não foi informada.
set-search-menu-search = Pesquisar
set-search-menu-nothing-matches = Nada encontrado.

## Settings: Date & Time

settings-date-time = Data e hora
set-nav-the-clock-and-time-zone = O relógio e o fuso horário
section-clock = Relógio
section-time = Hora
section-time-zone = Fuso horário
set-datetime-time = Formato de hora
set-datetime-24-hour = 24 horas
set-datetime-12-hour = 12 horas
set-datetime-date = Data
set-datetime-no-date = Sem data
set-datetime-custom = Personalizado
set-datetime-shows-as = Aparece como
set-datetime-automatic-time = Ajustar a hora automaticamente
set-datetime-no-time-service = Nenhum serviço de hora está instalado.
set-datetime-automatic-zone = Ajustar o fuso horário automaticamente
set-datetime-automatic-zone-about = Envia sua localização aproximada ao Open-Meteo para achar o fuso.
set-datetime-zone = Fuso horário
set-datetime-reading = Lendo…
set-datetime-manual = Data e hora
set-datetime-year = Ano
set-datetime-month = Mês
set-datetime-day = Dia
set-datetime-hour = Hora
set-datetime-minute = Minuto
set-datetime-set-time = Ajustar hora
find-time-and-date-format = Formato de hora e data
find-time-and-date-format-words = 24 horas 12 horas am pm relógio painel
find-set-the-time-automatically = Ajustar a hora automaticamente
find-set-the-time-automatically-words = relógio rede ntp sincronizar
find-time-zone = Fuso horário
find-time-zone-words = cidade região localização horário de verão

## Settings: Region & Language

settings-region-language = Região e idioma
set-nav-language-and-formats = Seu idioma e formatos
section-language = Idioma
section-whole-computer = Computador inteiro
set-region-language = Idioma
set-region-formats = Formatos
set-region-computers = Igual ao computador
set-region-same-as-language = Igual ao idioma
set-region-next-sign-in = Vale a partir do próximo início de sessão.
set-region-installed-only = Só aparecem os idiomas instalados neste computador.
set-region-not-set = Não definido
set-region-use-for-everyone = Usar para todos
set-region-everyone-about = Também vale para contas novas e a tela de login.
set-region-reading = Lendo…
find-language = Idioma
find-language-words = região tradução inglês alemão francês espanhol japonês chinês
find-formats = Formatos
find-formats-words = números datas moeda dinheiro papel unidades região

## Settings: your account and other users

accounts-wrong-password = A senha atual não está certa.
accounts-password-not-changed = A senha não foi alterada.
set-user-page-name = Nome
set-user-page-save = Salvar
section-password = Senha
set-user-page-current-password = Senha atual
set-user-page-new-password = Senha
set-user-page-change-to = Nova senha
set-user-page-new-password-again = Repita a senha
set-user-page-passwords-differ = As senhas não coincidem.
set-user-page-change-password = Alterar senha
set-user-page-password-changed = Senha alterada.
section-other-users = Outros usuários
set-user-page-no-other-users = Ainda não há outros usuários.
set-user-page-administrator = Administrador
set-user-page-remove-user = Remover { $name }
set-user-page-remove-question = Remover { $name }? Você pode manter os arquivos ou apagá-los. Arquivos apagados não podem ser recuperados.
set-user-page-keep-files = Remover e manter arquivos
set-user-page-delete-files = Remover e apagar arquivos
set-user-page-cancel = Cancelar
set-user-page-add-user = Adicionar usuário
set-user-page-username = Nome de usuário
set-user-page-username-taken = Esse nome de usuário já existe.
set-user-page-username-rule = Use minúsculas, números, - e _, começando com letra.
set-user-page-add = Adicionar
find-change-your-password = Alterar sua senha
find-change-your-password-words = login conta
find-other-users = Outros usuários
find-other-users-words = adicionar remover conta administrador pessoas

## Settings: keyboard, mouse, touchpad, pen and touch

nav-input = Entrada
settings-keyboard = Teclado
settings-mouse = Mouse
settings-touchpad = Touchpad
settings-pen-touch = Caneta e toque
set-nav-layouts-typing-and-input-methods = Layouts, digitação e métodos de entrada
set-nav-pointer-buttons-and-scrolling = Ponteiro, botões e rolagem
set-nav-taps-scrolling-and-gestures = Toques, rolagem e gestos
set-nav-which-screen-pens-and-touch-work-on = Em qual tela a caneta e o toque funcionam
section-layouts = Layouts
section-special-keys = Teclas especiais
section-pointer = Ponteiro
section-scrolling = Rolagem
section-clicking = Cliques
section-gestures = Gestos
section-pen-tablet = Mesa digitalizadora
section-touchscreen = Tela sensível ao toque
set-inputs-add-layout = Adicionar layout…
set-inputs-remove-layout = Remover { $name }
set-inputs-up = Mover para cima
set-inputs-down = Mover para baixo
set-inputs-switch-with = Trocar de layout com
set-inputs-no-shortcut = Sem atalho
set-inputs-both-shifts = As duas teclas Shift
set-inputs-per-window = Lembrar o layout de cada janela
set-inputs-repeat-delay = Atraso antes de repetir
set-inputs-repeat-speed = Velocidade de repetição
set-inputs-try-it = Experimente
set-inputs-hold-a-key = Segure uma tecla
set-inputs-numlock = Num Lock ligado ao entrar
set-inputs-compose = Tecla Compose
set-inputs-caps-usual = Caps Lock
set-inputs-caps-escape = Esc
set-inputs-caps-control = Ctrl
set-inputs-caps-swap = Trocar com Esc
set-inputs-caps-off = Desativada
set-inputs-none = Nenhuma
set-inputs-custom = Personalizado
set-inputs-right-alt = Alt direito
set-inputs-right-ctrl = Ctrl direito
set-inputs-menu-key = Tecla Menu
set-inputs-right-super = Super direito
set-inputs-speed = Velocidade
set-inputs-acceleration = Aceleração
set-inputs-default = Padrão
set-inputs-adaptive = Adaptável
set-inputs-flat = Constante
set-inputs-primary-button = Botão principal
set-inputs-left = Esquerdo
set-inputs-right = Direito
set-inputs-middle-paste = Colar com o clique do meio
set-inputs-natural-scrolling = Rolagem natural
set-inputs-wheel-speed = Velocidade da roda
set-inputs-off-while-typing = Ignorar ao digitar
set-inputs-tap-to-click = Tocar para clicar
set-inputs-tap-and-drag = Tocar e arrastar
set-inputs-right-click = Clique direito
set-inputs-by-corner = Canto inferior direito
set-inputs-two-fingers = Dois dedos
set-inputs-scroll-with = Rolar com
set-inputs-the-edge = A borda
set-inputs-gestures = Gestos
set-inputs-three-fingers = Três dedos para cima e para baixo
set-inputs-workspaces = Trocar de área de trabalho
set-inputs-overview = Abrir a visão geral
set-inputs-gesture-speed = Velocidade dos gestos
set-inputs-display = Tela
set-inputs-automatic = Automática
set-inputs-middle-click = Clique do meio
set-inputs-back = Voltar
set-inputs-forward = Avançar
set-inputs-nothing = Nada
set-inputs-lower-button = Botão inferior da caneta
set-inputs-upper-button = Botão superior da caneta
find-keyboard-layouts = Layouts de teclado
find-keyboard-layouts-words = idioma variante trocar
find-key-repeat = Repetição de teclas
find-key-repeat-words = atraso velocidade segurar num lock
find-caps-lock-and-compose-key = Caps Lock e tecla Compose
find-caps-lock-and-compose-key-words = acentos caracteres especiais
find-mouse-speed = Velocidade do mouse
find-mouse-speed-words = ponteiro sensibilidade aceleração canhoto colar
find-mouse-scrolling = Rolagem do mouse
find-mouse-scrolling-words = roda direção inverter
find-tap-to-click = Tocar para clicar
find-tap-to-click-words = touchpad arrastar clique direito
find-touchpad-scrolling = Rolagem do touchpad
find-touchpad-scrolling-words = dois dedos borda
find-touchpad-gestures = Gestos do touchpad
find-touchpad-gestures-words = deslizar três dedos
find-pen-tablet = Mesa digitalizadora
find-pen-tablet-words = desenho caneta botões tela
find-touchscreen = Tela sensível ao toque
find-touchscreen-words = toque tela
settings-startup-apps = Apps na inicialização
set-nav-apps-that-open-when-you-sign-in = Apps que abrem quando você inicia a sessão
set-startup-none = Nada abre quando você inicia a sessão.
set-startup-remove = Remover { $name }
set-startup-add-app = Adicionar um app
set-startup-add-command = Adicionar um comando
set-startup-name = Nome
set-startup-command = Comando
set-startup-add = Adicionar
section-startup-apps = Apps na inicialização
section-add = Adicionar
find-startup-apps = Apps na inicialização
find-startup-apps-words = inicialização automática entrar login abrir sozinho
find-add-a-startup-app = Adicionar um app na inicialização
find-add-a-startup-app-words = inicialização automática comando script executar ao entrar
settings-login-screen = Tela de login
set-nav-what-you-see-before-you-sign-in = O que você vê antes de iniciar a sessão
set-login-update = Atualize o Rivet Greeter para mudar isso.
set-login-set-up = Configurar
set-login-use = Usar o Rivet Greeter
set-login-on = O Rivet Greeter é a sua tela de login.
set-login-other = Outra tela de login inicia com este computador.
set-login-undo = Desfazer a última alteração
set-login-follow = Usar meu papel de parede e minhas cores
set-login-desktop = Área de trabalho
set-login-last-used = A última usada
set-login-auto = Iniciar sessão automaticamente
set-login-auto-other = Inicia a sessão de { $name } automaticamente
set-login-show = Mostrar { $name }
login-not-installed = O Rivet Greeter não está instalado.
section-login-screen = Tela de login
section-signing-in = Início de sessão
section-people = Pessoas
find-login-screen = Tela de login
find-login-screen-words = greeter entrar greetd gerenciador de exibição login
find-login-screen-wallpaper = Papel de parede da tela de login
find-login-screen-wallpaper-words = greeter fundo cores tema antes do login
find-automatic-login = Login automático
find-automatic-login-words = autologin sem senha sessão padrão área de trabalho
find-users-on-the-login-screen = Usuários na tela de login
find-users-on-the-login-screen-words = ocultar conta lista mostrar pessoas
set-updates-tray = Manter o Rivet Manager na bandeja
set-updates-tray-hint = Ele inicia quando você entra e mostra um ponto quando há atualizações prontas.
set-updates-notify = Enviar uma notificação quando houver atualizações prontas
set-updates-look-for = Procurar atualizações
set-updates-only-at-sign-in = só quando eu entrar
set-updates-every-day = todo dia
set-updates-every-hours = a cada { $count } horas
set-updates-stable = Stable
set-updates-alpha = Alpha
set-updates-edge = Edge
set-updates-stable-hint = Apps sem versão estável ainda recebem as versões alfa.
set-updates-alpha-hint = Versões alfa de cada app, assim que saem.
set-updates-edge-hint = O código mais novo de cada app, compilado toda noite. Pode quebrar.
set-updates-other = { $updater } atualiza este sistema.
set-updates-open = Abrir { $updater }
set-updates-system-on = Atualizar o sistema pelo Rivet Manager
set-updates-mixtape = Uma só atualização cobre os pacotes do sistema, o desktop Rivetsoft e os aplicativos Flatpak.
set-updates-through = As atualizações passam pelo { $program }, e os aplicativos Flatpak são atualizados junto.
set-updates-needs-packagekit = Precisa do PackageKit, que não está instalado aqui.
set-updates-image = Este sistema é atualizado como uma imagem inteira, então o Rivet Manager deixa as atualizações com ele.
set-updates-live = Uma sessão live não é atualizada. As atualizações do sistema começam depois que ele for instalado.
settings-updates = Atualizações
section-system-updates = Atualizações do sistema
section-tray = Bandeja
section-versions = Versões
set-updates-manager = Abrir o Rivet Manager
set-nav-how-updates-arrive-and-which-versions-you-get = Como as atualizações chegam e quais versões você recebe
find-system-updates = Atualizações do sistema
find-system-updates-words = atualizar pacotes flatpak pacman rivet manager
find-update-tray-icon = Ícone de atualizações na bandeja
find-update-tray-icon-words = notificação verificar frequência rivet manager
find-update-channel = Canal de atualizações
find-update-channel-words = estável alfa edge noturna pré-lançamento versões
cli-help-settings-updates = Abrir as Configurações na página Atualizações

## AI tools

help-mcp = Oferecer suas ferramentas a assistentes de IA pela entrada e saída padrão
prefs-tools-about = O que assistentes de IA podem usar e quando perguntam
settings-ai-tools = Ferramentas de IA
find-ai-tools = Ferramentas de IA
find-ai-tools-words = assistente mcp claude codex chatgpt agente automação permitir perguntar permissão copiar configuração
tool-status = Ver o estado da área de trabalho
tool-status-about = Ver o volume, o brilho, o que está tocando, a rede, a bateria e se Não perturbe, luz noturna e manter acordado estão ativados.
tool-set_volume = Ajustar o volume
tool-set_volume-about = Ajustar a altura do som do computador ou silenciá-lo.
tool-set_brightness = Ajustar o brilho
tool-set_brightness-about = Ajustar o brilho da tela do próprio computador.
tool-control_media = Controlar o que está tocando
tool-control_media-about = Tocar, pausar, parar ou pular no player que o painel mostra.
tool-turn = Ativar ou desativar uma configuração rápida
tool-turn-about = Ativar ou desativar Não perturbe, luz noturna ou manter acordado.
tool-set_wallpaper = Mudar o papel de parede
tool-set_wallpaper-about = Colocar uma imagem na área de trabalho e atualizar as cores criadas a partir do papel de parede.
tool-lock_screen = Bloquear a tela
tool-lock_screen-about = Bloquear a tela, do mesmo jeito que a tecla de bloqueio da pessoa.

## AI tools: notifications

tool-list_notifications = Ler as notificações
tool-list_notifications-about = Ler as notificações da lista do painel, as mais novas primeiro.
