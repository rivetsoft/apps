# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

help-title = Rivet Gauge: veja com o que o computador está ocupado e encerre o que o sobrecarrega
help-usage = Uso:
help-open = Abrir a janela
help-screenshot = Desenhar a janela com dados de exemplo e salvá-la
help-desktop-entry = Adicionar o Rivet Gauge ao lançador de apps deste usuário
help-mcp = Oferecer suas ferramentas a assistentes de IA pela entrada e saída padrão
help-version = Mostrar a versão
help-pages =
    A janela tem quatro páginas: Processos (ordenar, buscar, encerrar, pausar ou mudar a
    prioridade, em lista ou árvore), Recursos (processador, memória, discos, rede e gráficos no
    último minuto), Sistemas de arquivos (o espaço de cada um) e Apps de inicialização.
cli-added = { $path } adicionado
error-unknown-option = opção desconhecida { $option }
heading-this-computer = Este computador
section-processes = Processos
section-resources = Recursos
section-file-systems = Sistemas de arquivos
section-startup = Apps de inicialização
menu-file = Arquivo
menu-edit = Editar
menu-view = Exibir
menu-process = Processo
menu-help = Ajuda
menu-priority = Prioridade
priority-very-high = Muito alta
priority-high = Alta
priority-normal = Normal
priority-low = Baixa
priority-very-low = Muito baixa
tip-show-sidebar = Mostrar a barra lateral
tip-hide-sidebar = Ocultar a barra lateral
tip-menu = Menu
tip-end = Pedir ao processo escolhido que encerre
tip-tree = Mostrar cada processo sob o que o iniciou
tip-properties = Detalhes e arquivos abertos do processo escolhido
button-end-process = Encerrar processo
find-a-process = Buscar um processo
mine = Meus
every-users = De todos
col-name = Nome
col-cpu = CPU
col-memory = Memória
col-disk = Disco
col-pid = PID
col-user = Usuário
name-paused = { $name } · Pausado
row-described = { $cpu } de CPU, { $memory }
no-processes = Nenhum processo para mostrar
no-match = Nenhum processo corresponde a “{ $query }”
ask-end = Encerrar “{ $name }”?
ask-end-yes = Encerrar processo
ask-end-line = O que não foi salvo pode se perder.
ask-force-quit = Forçar o encerramento de “{ $name }”?
ask-force-quit-yes = Forçar encerramento
ask-force-quit-line = Ele termina na hora, sem salvar nada.
ask-end-tree = Encerrar “{ $name }” e seus filhos?
ask-end-tree-yes = Encerrar todos
ask-end-tree-line = Todo processo que ele iniciou também termina, e o que não foi salvo pode se perder.
done-asked-to-end = Pedido a { $name } que encerre
done-force-quit = Encerramento de { $name } forçado
done-ended-tree = { $count ->
    [one] Pedido a { $name } que encerre
   *[other] Pedido a { $name } e a { $count } processos abaixo dele que encerrem
}
done-paused = { $name } pausado
done-continued = { $name } continua
done-priority = Prioridade de { $name } alterada
problem-couldnt-reach = Não foi possível alcançar { $name }
problem-couldnt-raise = Não foi possível aumentar a prioridade de { $name }
why-another-user = Pertence a outro usuário.
why-gone = Já terminou.
why-raise = Aumentar uma prioridade exige um administrador.
problem-startup = Não foi possível alterar { $name }
props-title = { $name }
props-process = Processo
props-command = Comando
props-app = App
props-flatpak = { $id } (Flatpak)
props-ids = ID do processo
props-ids-value = { $pid }, iniciado por { $ppid }
props-state = Estado
props-cpu = Processador
props-disk-value = { $read } lidos, { $written } gravados
props-threads = Threads
props-nice = Valor nice
props-running-for = Rodando há
duration-hours = { $hours } h { $minutes } min
duration-minutes = { $minutes } min
props-open = { $count ->
    [one] 1 arquivo aberto
   *[other] { $count } arquivos abertos
}
props-open-none = Nada do que ele tem aberto pode ser lido.
props-pipe = Pipe
state-running = Rodando
state-sleeping = Dormindo
state-waiting = Esperando um disco
state-paused = Pausado
state-zombie = Terminado, ainda não recolhido
state-idle = Ocioso
card-processor = Processador
card-memory = Memória
card-disk = Atividade de disco
card-network = Rede
card-graphics = Gráficos
card-temperatures = Temperaturas
card-battery = Bateria
cores = { $count ->
    [one] 1 núcleo
   *[other] { $count } núcleos
}
cores-model = { $count ->
    [one] 1 núcleo · { $model }
   *[other] { $count } núcleos · { $model }
}
core-tip = Núcleo { $core }: { $share }
core-tip-mhz = Núcleo { $core }: { $share } a { $mhz } GHz
load = Carga: { $one }, { $five }, { $fifteen }
size-of = { $used } de { $total }
swap-of = Swap: { $used } de { $total }
no-swap = Sem swap
cant-read = Não dá para ler aqui
not-known = Desconhecido
vram-of = { $name } · { $used } de { $total } de memória de vídeo
read = Lido
written = Gravado
received = Recebido
sent = Enviado
graph-processor = O processador no último minuto
graph-memory = Memória e swap no último minuto
graph-disk = Atividade de disco no último minuto
graph-network = A rede no último minuto
graph-graphics = Gráficos no último minuto
battery-charging = Carregando
battery-charging-watts = Carregando a { $watts } W
battery-using-watts = Usando { $watts } W
celsius = { $n } °C
rpm = { $n } RPM
up-hours = Ligado há { $hours } h { $minutes } min
up-minutes = Ligado há { $minutes } min
percent = { $n }%
per-second = { $size }/s
no-file-systems = Nenhum sistema de arquivos para mostrar
free-of = { $free } livres de { $total }
used-share = { $share } usado
card-startup = Ao entrar
no-startup = Nenhum app de inicialização
no-startup-line = Os apps que você define para abrir ao entrar aparecem aqui.
page-general = Geral
page-appearance = Aparência
page-tools = Ferramentas de IA
page-keyboard = Teclado
page-about = Sobre
page-general-about = Como o Rivet Gauge se comporta
page-appearance-about = Cores, estilo e tamanho do texto
page-tools-about = O que assistentes de IA podem usar e quando perguntam
page-keyboard-about = Teclas e o que fazem
prefs-readings = Leituras
prefs-every = Ler de novo a cada
prefs-seconds = { $count ->
    [one] Segundo
   *[other] { $count } segundos
}
prefs-everyone = Mostrar os processos de todos os usuários
prefs-tree = Mostrar os processos em árvore
prefs-ask-first = Perguntar antes de encerrar um processo
prefs-window = Janela
prefs-sidebar = Mostrar a barra lateral
about-line = Mostra com o que o computador está ocupado e encerra os programas que o sobrecarregam.
action-find = Buscar um processo
action-processes = Processos
action-resources = Recursos
action-file_systems = Sistemas de arquivos
action-startup = Apps de inicialização
action-tree = Mostrar em árvore
action-everyone = Processos de todos os usuários
action-refresh = Atualizar
action-sidebar = Mostrar barra lateral
action-end_process = Encerrar processo
action-force_quit = Forçar encerramento
action-end_tree = Encerrar árvore de processos
action-pause = Pausar
action-continue = Continuar
action-properties = Propriedades
action-about = Sobre o Rivet Gauge
group-process = Processo
group-help = Ajuda
key-close-preferences-or-a-dialog = Fechar as Preferências ou um diálogo
key-choose-the-process-above-or-below = Escolher o processo acima ou abaixo
keys-up-down = Cima, Baixo
