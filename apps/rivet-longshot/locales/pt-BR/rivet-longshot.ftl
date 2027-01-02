# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-longshot --help, and what it prints. Keep the command, its options and PICTURE, FOLDER as they are; the descriptions are lined up after them by the program.

help-title = Rivet Long Shot: veja as imagens de uma pasta
help-usage = Uso:
help-open-empty = Abrir sem imagem: abra uma ou solte uma aqui
help-open-picture = Abrir uma imagem e percorrer o resto da pasta
help-open-folder = Abrir a primeira imagem de uma pasta
help-sort =
    Percorrer a pasta nesta ordem (o Rivet Files
    passa a ordem em que mostra a pasta)
help-slideshow = Começar uma apresentação a partir desta imagem
help-desktop-entry = Adicionar o Rivet Long Shot ao lançador de apps (para este usuário)
help-help = Esta ajuda
help-version = A versão
help-keys =
    Teclas: Left e Right avançam, + e - dão zoom, 0 ajusta, 1 mostra em 100%, R e Shift+R giram,
    H e V espelham, F5 começa uma apresentação, F11 preenche a tela, I mostra os detalhes,
    Delete move a imagem para a lixeira.
cli-added = { $path } adicionado

## Errors on the command line, after "rivet-longshot: ". Clauses in lower case.

error-no-program = não foi possível encontrar este programa: { $error }
error-write = não foi possível gravar { $path }: { $error }
error-sort = --sort aceita name, size, type ou modified
error-unknown-option = opção desconhecida { $option } (veja --help)
error-window = não foi possível abrir a janela: { $error }
error-settings = não foi possível salvar as configurações: { $error }
error-samples = não foi possível criar as imagens de exemplo: { $error }

## The window title.

window-title = { $name } – Rivet Long Shot

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Arquivo
menu-edit = Editar
menu-view = Exibir
menu-help = Ajuda
menu-button = Menu
menu-open-with = Abrir com
menu-copy = Copiar
menu-slideshow-speed = Velocidade da apresentação
menu-every-seconds = { $seconds ->
    [one] A cada segundo
   *[other] A cada { $seconds } segundos
}

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Abrir…
action-open_folder = Abrir pasta…
action-save = Salvar a imagem girada
action-save_as = Salvar uma cópia…
action-set_wallpaper = Definir como papel de parede
action-turn_left = Girar para a esquerda
action-turn_right = Girar para a direita
action-flip_across = Espelhar na horizontal
action-flip_down = Espelhar na vertical
action-previous = Anterior
action-next = Próxima
action-first = Primeira imagem
action-last = Última imagem
action-fit = Ajustar à janela
action-actual_size = Tamanho real
action-details = Detalhes
action-strip = Faixa de imagens
action-slideshow = Apresentação
action-about = Sobre o Rivet Long Shot

## Keyboard page: keys that can't be changed.

key-copy-the-picture = Copiar a imagem
key-pause-the-slideshow = Pausar a apresentação
key-leave-the-slideshow-or-full-screen = Sair da apresentação ou da tela cheia

## The toolbar: tooltips on its buttons.

tip-open = Abrir uma imagem
tip-previous = Anterior
tip-next = Próxima
tip-details = Detalhes
tip-slideshow = Apresentação
tip-turn-right = Girar para a direita
tip-turn-left = Girar para a esquerda
tip-zoom-in = Aumentar zoom
tip-zoom-out = Diminuir zoom
tip-flip = Espelhar na horizontal
tip-flip-key = Espelhar na horizontal ({ $across })
tip-flip-keys = Espelhar na horizontal ({ $across }); { $down } espelha na vertical
tip-zoom = Ajustar à janela ou mostrar em 100%
tip-zoom-keys = Ajustar à janela ({ $fit }) ou mostrar em 100% ({ $actual })
tip-zoom-fit-key = Ajustar à janela ({ $fit }) ou mostrar em 100%
tip-zoom-actual-key = Ajustar à janela ou mostrar em 100% ({ $actual })

## The toolbar: the picture's place in its folder and the zoom level.

count = { $place } de { $total }
zoom-fit = Ajust.
zoom-percent = { $percent }%
zoom-name = Zoom, { $level }

## Messages that show for a few seconds at the bottom. $name is a picture's file name; $error is the system's reason.

said-saved-turned = Salva girada.
said-trashed = “{ $name }” foi movido para a lixeira.
said-copy-saved = Cópia salva como “{ $name }”.
said-copied = “{ $name }” copiada.
said-wallpaper = “{ $name }” agora é o papel de parede.
error-copy-save = Não foi possível salvar uma cópia como “{ $name }”: { $error }.
error-trash = “{ $name }” não pôde ser movido para a lixeira ({ $error }).
error-restore-taken = “{ $name }” continua na lixeira: outro arquivo tem o nome dele agora.
error-restore = “{ $name }” não pôde ser devolvido ({ $error }).
error-wallpaper = Não foi possível falar com o Rivet Shell para trocar o papel de parede.
error-read = Não foi possível ler a imagem ({ $error }).
error-read-plain = Não foi possível ler a imagem.
error-copy = Não foi possível copiar a imagem.

## Saving a turned picture: why it didn't work.

error-read-again = Não foi possível ler a imagem de novo ({ $error }).
error-jpeg-layout = Os detalhes deste JPEG estão organizados de um jeito que não dá para mudar com segurança, então ele ficou como estava.
error-write-turned = Não foi possível gravar a imagem girada ({ $error }).
error-cant-turn-kind = Este tipo de imagem não pode ser salvo girado.
error-permission = Você não tem permissão para alterar esta imagem.
error-save-turned = Não foi possível salvar a imagem girada ({ $error }).

## The file picker.

picker-open-folder = Abrir uma pasta
picker-open-picture = Abrir uma imagem
picker-pictures = Imagens
picker-save-copy = Salvar uma cópia
picker-kind-pictures = Imagens { $kind }

## The picture.

picture-cant-show = “{ $name }” não pode ser mostrada
picture-paused = Apresentação pausada
empty-title = Nenhuma imagem aberta
empty-line = Abra uma ou solte uma aqui para ver a pasta dela.
empty-open = Abrir…
drop-to-open = Solte para abrir
arrow-previous = Imagem anterior
arrow-next = Próxima imagem
arrow-previous-tip = Anterior (Left)
arrow-next-tip = Próxima (Right)
strip-name = Imagens desta pasta

## A bar over the picture while it's turned or flipped.

turn-view-only = Girada só para ver: este tipo de imagem não pode ser salvo girado.
turn-ask = Girada para ver. Salvar assim?
turn-save = Salvar
turn-back = Desfazer o giro

## "Save the turned picture?", asked before moving on from a turned picture.

ask-title = Salvar a imagem girada?
ask-save = Salvar girada
ask-leave = Deixar como estava
ask-note-only = Só muda a anotação que diz qual lado fica para cima, então nenhum pixel se perde.
ask-rewrite = Ela é gravada de novo como { $kind } com os mesmos pixels.
ask-rewrite-camera = Ela é gravada de novo como { $kind } com os mesmos pixels. Os dados da câmera não são mantidos.

## The details beside the picture. Row names are narrow; keep them short.

details-kind-size = { $kind } · { $size }
details-picture = Imagem
details-camera = Câmera
details-size = Tamanho
details-pixels = { $width } × { $height } pixels
details-kind = Tipo
details-color = Cor
details-frames = Quadros
details-frames-value = { $frames }, { $seconds } segundos
details-file-size = Tamanho do arquivo
details-changed = Alterado
details-changed-value = { $date }, { $time }
details-folder = Pasta

## Preferences: the line under each page's title, and the About page.

prefs-appearance-about = Cores, estilo e tamanho do texto
prefs-keyboard-about = As teclas e o que elas fazem
about-line = Veja as imagens de uma pasta

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Oferecer suas ferramentas a assistentes de IA pela entrada e saída padrão
prefs-tools-about = O que assistentes de IA podem usar e quando perguntam
tool-list_pictures = Listar as imagens de uma pasta
tool-list_pictures-about = As imagens de uma pasta, na ordem em que o visualizador passa por elas, cada uma com seu tamanho e quando foi alterada.
tool-read_details = Ler os detalhes de uma imagem
tool-read_details-about = O tamanho em pixels, o formato, as cores, os quadros e o que a câmera anotou: quando, a câmera, a lente, a exposição e o lugar.
tool-turn_picture = Girar ou espelhar uma imagem
tool-turn_picture-about = Gira uma imagem um quarto de volta, vira de cabeça para baixo ou espelha, e salva assim no arquivo.
tool-open_picture = Abrir uma imagem no Rivet Long Shot
tool-open_picture-about = Mostra uma imagem à pessoa em uma janela do Rivet Long Shot, com o resto da pasta para percorrer.
