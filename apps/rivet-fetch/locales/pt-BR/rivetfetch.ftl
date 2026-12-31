# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## rivetfetch --help and what it prints. Keep the options, NAME, FILE, LIST, WHEN, $1 to $9 and the settings lines as they are.

help =
    rivetfetch: este computador num relance no terminal, ao lado do Rivet, o mascote

    Uso: rivetfetch [OPTIONS]

      -l, --logo NAME|FILE   A imagem: mascot, none ou um arquivo de logo
                             (arquivos de logo do fastfetch funcionam, com $1 a $9 para as cores)
      -m, --modules LIST     O que mostrar e em que ordem, como lista separada por vírgulas
          --color WHEN       Colorir a saída: auto, always ou never
          --pipe             Texto simples sem cor, para scripts
          --list-modules     Listar os módulos
          --list-logos       Listar os logos embutidos
      -h, --help             Mostrar esta ajuda
      -V, --version          Mostrar a versão

    Configurações em ~/.config/rivet-fetch/settings, uma por linha:
      logo=none
      modules=title,separator,os,kernel,uptime,memory,rivet
      color=auto

## What --list-modules says of each module, after its name. Lower case.

module-title = nome de usuário e do computador
module-separator = uma linha sob o título
module-os = o nome e a versão do sistema
module-host = o modelo do computador
module-kernel = a versão do kernel
module-uptime = há quanto tempo o computador foi ligado
module-packages = pacotes instalados, por gerenciador de pacotes
module-shell = o shell em que o rivetfetch roda
module-display = o tamanho e a taxa de atualização de cada tela
module-wm = o gerenciador de janelas ou o ambiente
module-theme = o tema GTK
module-icons = o tema de ícones
module-font = a fonte da interface
module-cursor = o tema do cursor
module-terminal = o terminal em que o rivetfetch roda
module-cpu = o processador
module-gpu = as placas de vídeo
module-memory = a memória em uso
module-swap = o swap em uso
module-disk = o espaço usado na unidade raiz
module-battery = a carga da bateria
module-locale = a configuração de idioma
module-rivet = quais apps da Rivetsoft estão instalados
module-rivet-memory = a memória que cada app da Rivetsoft aberto usa
module-colors = as 16 cores do terminal
module-break = uma linha vazia

## Errors. Sentences; keep the options and module names.

error-color = --color aceita auto, always ou never, não "{ $value }".
error-needs-value = { $option } precisa de um valor. Rode rivetfetch --help para vê-los.
error-unknown = rivetfetch não conhece "{ $option }". Rode rivetfetch --help para ver o que ele aceita.
error-no-module = rivetfetch não tem módulo chamado { $names }. Rode rivetfetch --list-modules para vê-los.
error-logo = Não foi possível ler o logo { $path }: { $error }. Use um arquivo ou um destes: { $names }.

## The labels down the side, before ": ". Keep them short; OS, CPU, GPU and WM are kept as they are in most languages.

key-os = SO
key-host = Host
key-kernel = Kernel
key-uptime = Tempo ligado
key-packages = Pacotes
key-shell = Shell
key-display = Tela
key-display-named = Tela ({ $name })
key-wm = WM
key-theme = Tema
key-icons = Ícones
key-font = Fonte
key-cursor = Cursor
key-terminal = Terminal
key-cpu = CPU
key-gpu = GPU
key-memory = Memória
key-swap = Swap
key-disk = Disco ({ $path })
key-battery = Bateria
key-battery-named = Bateria ({ $model })
key-locale = Idioma
key-rivet = Rivet
key-rivet-memory = Memória do Rivet

## The values.

uptime-separator = {", "}
uptime-days = { $count ->
    [one] { $count } dia
   *[other] { $count } dias
}
uptime-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}
uptime-minutes = { $count ->
    [one] { $count } min
   *[other] { $count } min
}
display-inches = { $size } em { $inches }"
display-builtin = Integrada
display-external = Externa
battery-charging = Carregando
battery-discharging = Descarregando
battery-ac = Na tomada
shell-running = { $apps } (Shell rodando)
terminal-ssh = Sessão SSH
terminal-console = console
