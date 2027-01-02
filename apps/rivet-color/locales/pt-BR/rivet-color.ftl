# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-color --help, and what it prints. Keep the commands, their options and COLOR as they are; the descriptions are lined up after them by the program.

help-title = Rivet Color: capture cores da tela e guarde-as em paletas
help-usage = Uso:
help-desktop-entry = Adicionar o Rivet Color ao lançador de apps (para este usuário)
help-help = Esta ajuda
help-version = A versão
cli-added = { $path } adicionado
help-open = Abrir a janela na última cor capturada
help-open-color = Abrir a janela em uma cor (#d53f8c, rgb(213, 63, 140)…)
help-pick =
    Capturar uma cor da tela sem janela: copiá-la,
    guardá-la no histórico e mostrá-la
help-convert = Mostrar uma cor em outro formato
help-shell-plugin = O plugin Color do Rivet Shell (o shell o inicia)
help-notes =
    As cópias são escritas do jeito escolhido na janela (Copiar como), a menos que --format diga outra coisa.
    A captura usa o seletor do próprio niri no niri, o hyprpicker onde estiver instalado, grim e slurp
    em outros compositores que deixam programas ler a tela, e o seletor da área de trabalho no GNOME
    e no KDE.

## Errors on the command line, after "rivet-color: ". Clauses in lower case. $error is the system's reason.

error-no-program = não foi possível encontrar este programa: { $error }
error-write = não foi possível gravar { $path }: { $error }
error-unknown-option = opção desconhecida { $option } (veja --help)
error-window = não foi possível abrir a janela: { $error }
error-settings = não foi possível salvar as configurações: { $error }
error-format = --format aceita hex, rgb, hsl ou oklch
error-not-color = { $text } não é uma cor (tente #d53f8c, rgb(213, 63, 140) ou hsl(329, 64%, 54%))
error-unknown-option-or-color = opção ou cor desconhecida { $option } (veja --help)
error-copy = não foi possível copiar (instale o wl-clipboard)

## Notices after picking with no window (rivet-color pick, often on a key), and in the panel. $code is the color in the format chosen, such as "#d53f8c".

notice-copied = { $code } copiado
notice-picked = { $code } capturado
notice-install-clipboard = Instale o wl-clipboard para copiá-la também.
notice-cant-pick = Não foi possível capturar uma cor

## Why a color couldn't be picked. Sentences; keep the program names.

pick-cant-run = Não foi possível executar { $program }: { $error }.
pick-cant-read = Não foi possível ler a tela nesse ponto.
pick-needs-tools = Neste ambiente, a captura precisa do hyprpicker, ou do grim e do slurp. Instale um deles para capturar da tela.
pick-unsupported = Este ambiente não consegue capturar uma cor da tela.

## The menus. Menu items are Title Case in English; use your language's convention.

menu-edit = Editar
menu-view = Exibir
menu-help = Ajuda
menu-button = Menu
menu-color = Cor
menu-add-to-palette = Adicionar à paleta
menu-remove-from-history = Remover do histórico
menu-remove-from-palette = Remover da paleta

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-pick = Capturar da tela
action-copy = Copiar
action-new_palette = Nova paleta
action-rename_palette = Renomear paleta…
action-delete_palette = Excluir paleta…
action-clear_history = Limpar histórico…
action-about = Sobre o Rivet Color
group-color = Cor
group-help = Ajuda

## Keyboard page: keys that can't be changed.

key-show-a-color-code-pasted-in = Mostrar um código de cor colado
key-move-a-slider = Mover um controle deslizante
key-stop-picking = Parar de capturar
keys-arrow-keys = Teclas de seta

## The toolbar.

toolbar-picking = Capturando…
tip-pick = Clique em qualquer lugar da tela para capturar a cor
field-code = Código de cor
copy = Copiar
copy-as = Copiar como

## The left side: the color being looked at.

current-color = Cor atual { $code }
copy-format = Copiar { $format } { $code }
heading-contrast = Contraste
contrast-on-white = No branco
contrast-on-black = No preto
grade-aa-large = AA texto grande
grade-too-faint = Fraca demais para texto
contrast-row = Contraste { $name }: { $ratio }  { $grade }
heading-adjust = Ajustar
slider-hue = Matiz
slider-saturation = Saturação
slider-lightness = Luminosidade
slider-degrees = { $n } graus
slider-percent = { $n } por cento

## The right side: what goes with the color, the palettes and the history.

heading-shades = Tons
heading-harmonies = Harmonias
heading-palettes = Paletas
heading-history = Histórico
harmony-complementary = Complementares
harmony-analogous = Análogas
harmony-triadic = Triádicas
harmony-split = Complementares divididas
harmony-square = Quadrado
history-clear = Limpar histórico
history-empty = As cores que você captura ou copia aparecem aqui.
palette-desktop = Cores da área de trabalho
palette-none = Nenhuma paleta
palette-choice = Paleta
palette-empty = Esta paleta está vazia. Adicionar cor coloca nela a cor da esquerda.
palettes-none-yet = Ainda não há paletas. Nova paleta cria uma com esta cor.
palette-new = Nova paleta
tip-palette-new = Criar uma paleta com esta cor
palette-delete = Excluir
palette-rename = Renomear
palette-add = Adicionar cor
tip-palette-add = Adicionar esta cor à paleta
palette-default = Paleta
palette-numbered = Paleta { $n }

## Questions.

clear-title = { $count ->
    [one] Limpar a cor do histórico?
   *[other] Limpar as { $count } cores do histórico?
}
delete-title = Excluir a paleta “{ $name }”?
delete-button = Excluir paleta
delete-line = O arquivo dela também é removido.
rename-title = Renomear paleta
rename-hint = Nome da paleta

## The status bar. $code is a color, such as "#d53f8c"; $palette a palette's name; $error the system's reason.

said-picking = Clique em uma cor em qualquer lugar da tela. Escape para.
said-already = { $code } já está em { $palette }
said-added = { $code } adicionado a { $palette }
said-cant-save = Não foi possível salvar { $palette }: { $error }
said-cant-save-new = Não foi possível salvar a paleta: { $error }
said-cant-rename = Não foi possível renomear a paleta: { $error }
status-kept = { $colors ->
    [one] { $colors } cor
   *[other] { $colors } cores
} no histórico · { $palettes ->
    [one] { $palettes } paleta
   *[other] { $palettes } paletas
}

## Preferences.

prefs-appearance-about = Cores, estilo e tamanho do texto
prefs-keyboard-about = As teclas e o que elas fazem
about-line = Capture cores da tela e guarde-as em paletas

## Rivet Shell's Color plugin: the panel item, its menu and @color in the launcher.

shell-pick = Capturar uma cor
shell-open = Abrir o Rivet Color
shell-recent = Recentes
shell-recent-empty = As cores que você captura aparecem aqui
shell-copy-as = Copiar como { $format }
shell-tooltip = Última capturada: { $code }. Clique do meio para capturar.
shell-tooltip-none = Capture uma cor da tela
shell-cant-copy = Não foi possível copiar { $code }
shell-install-clipboard = Instale o wl-clipboard para copiar do painel.
shell-not-color = Isso não é uma cor
shell-not-color-line = Digite uma como #d53f8c, rgb(213, 63, 140) ou hsl(329, 64%, 54%).

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Oferecer suas ferramentas a assistentes de IA pela entrada e saída padrão
prefs-tools-about = O que assistentes de IA podem usar e quando perguntam
tool-convert = Converter uma cor
tool-convert-about = Escreve uma cor em hex, RGB, HSL e OKLCH.
tool-check_contrast = Verificar o contraste
tool-check_contrast-about = Medir o quanto um texto de uma cor se destaca sobre outra, de 1 a 21, e se passa em WCAG AA e AAA para texto normal e grande.
tool-list_shades = Listar os tons de uma cor
tool-list_shades-about = Ver tons mais claros e mais escuros de uma cor, em passos iguais, do mais claro ao mais escuro.
tool-list_harmony = Listar cores que combinam
tool-list_harmony-about = Ver as cores que combinam com uma cor, em harmonia complementar, análoga, triádica, dividida ou quadrada, começando pela própria cor.
tool-list_history = Listar cores escolhidas
tool-list_history-about = Ver as cores escolhidas e copiadas recentemente, as mais novas primeiro.
tool-list_palettes = Listar paletas
tool-list_palettes-about = Ver as paletas salvas, com suas cores e os nomes das cores.
tool-add_to_palette = Adicionar uma cor a uma paleta
tool-add_to_palette-about = Salvar uma cor em uma paleta, com um nome se for informado.
tool-pick_color = Iniciar o seletor de cores da tela
tool-pick_color-about = Iniciar o seletor de cores para a pessoa escolher uma cor da tela.
