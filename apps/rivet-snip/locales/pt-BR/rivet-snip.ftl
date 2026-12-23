# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-snip --help, and what it prints. Keep the commands, their options, FILE and SECONDS as they are; the descriptions are lined up after them by the program.

help-title = Rivet Snip: recorte e marque capturas de tela
help-usage = Uso:
help-desktop-entry = Adicionar o Rivet Snip ao lançador de apps (para este usuário)
help-help = Esta ajuda
help-version = A versão
cli-added = { $path } adicionado
help-open-file = Abrir uma imagem (PNG, JPEG ou WebP) para recortar e marcar
help-stdin = Ler a imagem da entrada padrão
help-capture =
    Capturar a tela e abrir a imagem, depois de uma espera
    se pedido
help-clipboard = Abrir a imagem da área de transferência
help-empty = Abrir sem imagem: capture, abra ou cole uma
help-options = Opções:
help-replace =
    Salvar grava por cima de FILE. Sem isso, Salvar cria um arquivo novo
    ao lado de FILE e o original fica como estava.
help-compositor =
    Para um compositor: execute `rivet-snip FILE --replace` na captura que ele salvou, ou envie o PNG
    para `rivet-snip -`. Na janela: Ctrl+C copia a imagem, Ctrl+S a salva.

## Errors on the command line, after "rivet-snip: ". Clauses in lower case. $error is the system's reason.

error-no-program = não foi possível encontrar este programa: { $error }
error-write = não foi possível gravar { $path }: { $error }
error-unknown-option = opção desconhecida { $option } (veja --help)
error-window = não foi possível abrir a janela: { $error }
error-settings = não foi possível salvar as configurações: { $error }
error-delay = --delay precisa de um número de segundos, até 60

## Why a picture couldn't be opened or taken. $path is a file; $error the reason. Lower-case parts are put after one of the sentences.

cant-open-picture = Não foi possível abrir a imagem: { $error }.
cant-take-screenshot = Não foi possível capturar a tela: { $error }.
cant-open-clipboard = Não foi possível abrir a imagem da área de transferência: { $error }.
cant-read-file = Não foi possível ler { $path }: { $error }
cant-open-file = Não foi possível abrir { $path }: { $error }
cant-save-file = Não foi possível salvar { $path }: { $error }.
not-a-picture = não é uma imagem que dê para ler ({ $error })
picture-empty = a imagem está vazia
cant-read-stdin = não foi possível ler a imagem: { $error }
no-picture-came = nenhuma imagem chegou
screenshot-refused = o ambiente não permitiu a captura
clipboard-needs-wl-paste = ler a área de transferência pela linha de comando precisa do wl-paste (wl-clipboard)
clipboard-no-picture = não há imagem na área de transferência

## File names.

file-screenshot = Captura de tela de { $date }
file-marked = { $name } marcado
file-picture = Imagem

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Arquivo
menu-edit = Editar
menu-view = Exibir
menu-help = Ajuda
menu-button = Menu

## Keyboard actions: menu items, Quick Actions, the Keyboard page and the tools' tooltips.

action-take_screenshot = Capturar a tela
action-open = Abrir…
action-copy = Copiar
action-save_as = Salvar como…
action-close_after_copying = Fechar depois de copiar
action-remove_mark = Remover marca
action-undo_crop = Desfazer recorte
action-zoom_fit = Ajustar à janela
action-actual_size = Tamanho real
action-tool_select = Selecionar
action-tool_crop = Recortar
action-tool_arrow = Seta
action-tool_line = Linha
action-tool_box = Retângulo
action-tool_oval = Oval
action-tool_pen = Caneta
action-tool_highlighter = Marca-texto
action-tool_text = Texto
action-tool_number = Número
action-tool_blur = Desfoque
action-about = Sobre o Rivet Snip
group-tools = Ferramentas
group-help = Ajuda

## Keyboard page: keys that can't be changed. Keep the key names; translate the words in them ("drag", "scroll").

key-paste-a-picture = Colar uma imagem
key-clear-the-selection-or-stop-a-crop = Limpar a seleção ou parar um recorte
key-keep-a-line-straight-or-a-shape-square = Manter uma linha reta ou uma forma quadrada
key-finish-the-text-start-a-new-line-in-it = Terminar o texto / começar uma linha nova nele
key-zoom = Zoom
key-move-around-a-zoomed-picture = Mover-se por uma imagem ampliada
keys-shift-drag = Shift+arrastar
keys-ctrl-scroll = Ctrl+rolagem
keys-scroll-or-middle-drag = Rolagem, ou arrastar com o botão do meio

## What each tool does, after its name in its tooltip.

tip-select = Mover uma marca.
tip-select-remove = Mover uma marca, ou removê-la com { $keys }.
tip-crop = Arraste sobre a parte que fica.
tip-blur = Arraste sobre o que não deve ser lido.
tip-text = Clique, digite e pressione Enter.
tip-number = Cada clique coloca o próximo número.
tip-shape = Segure Shift para manter reto ou quadrado.
tip-tool = { $tool }. { $what }

## The toolbar and the bar at the bottom.

tip-with-keys = { $tip } ({ $keys })
toolbar-save = Salvar
toolbar-copy = Copiar
colors = Cor
color-red = Vermelho
color-orange = Laranja
color-yellow = Amarelo
color-green = Verde
color-blue = Azul
color-pink = Rosa
color-white = Branco
color-black = Preto
widths = Espessura da linha
width-thin = Fina
width-medium = Média
width-thick = Grossa
zoom-fit = Ajustado

## The picture.

empty-title = Nenhuma imagem ainda
empty-line = Capture a tela, abra uma imagem com Ctrl+O ou cole uma com Ctrl+V.
canvas = Imagem
drop-open = Solte para abrir
sample-text = Aperte este

## The status bar.

said-copied = Copiado para a área de transferência
said-saved = Salvo como { $path }
said-cropped = Recortado para { $width } × { $height }
said-drop-first = Copie ou salve as marcas primeiro e depois solte a imagem de novo.

## Questions and the file picker.

ask-close = Fechar sem copiar nem salvar?
ask-close-button = Fechar
ask-open = Abrir outra imagem sem copiar nem salvar esta?
ask-open-button = Abrir outra
ask-line = As marcas que você fez serão perdidas.
ask-keep = Continuar editando
picker-save = Salvar imagem
picker-open = Abrir imagem
filter-png = Imagens PNG

## Preferences.

prefs-appearance-about = Cores, estilo e tamanho do texto
prefs-keyboard-about = As teclas e o que elas fazem
about-line = Recorte e marque capturas de tela e depois copie ou salve
