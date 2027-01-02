# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-reader --help, and what it prints. Keep the command, its options and FILE as they are; the descriptions are lined up after them by the program.

help-title = Rivet Reader: leia PDFs e quadrinhos, rolando ou uma página por vez
help-usage = Uso:
help-desktop-entry = Adicionar o Rivet Reader ao lançador de apps (para este usuário)
help-help = Esta ajuda
help-version = A versão
cli-added = { $path } adicionado
help-open-empty = Abrir sem documento: abra um ou solte um aqui
help-open-file = Abrir um PDF, um quadrinho (cbz, cbr, cb7) ou uma imagem
help-resume = Um arquivo abre na página em que foi deixado.

## Errors on the command line, after "rivet-reader: ". Clauses in lower case. $error is the system's reason.

error-no-program = não foi possível encontrar este programa: { $error }
error-write = não foi possível gravar { $path }: { $error }
error-unknown-option = opção desconhecida { $option } (veja --help)
error-window = não foi possível abrir a janela: { $error }
error-settings = não foi possível salvar as configurações: { $error }

## The window title.

window-title = { $name } – Rivet Reader

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Arquivo
menu-edit = Editar
menu-view = Exibir
menu-help = Ajuda
menu-button = Menu
menu-go = Ir
menu-copy = Copiar
menu-dark-pages = Páginas escuras
menu-zoom = Zoom
dark-with-desktop = Como a área de trabalho
dark-always = Sempre
dark-never = Nunca
zoom-fit-width = Ajustar à largura
zoom-fit-page = Ajustar à página
zoom-percent = { $percent }%

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Abrir…
action-print = Imprimir…
action-select_all = Selecionar o texto da página
action-single_page = Página única
action-status_bar = Barra de status
action-dark_pages = Páginas escuras
action-fit_width = Ajustar à largura
action-actual_size = Tamanho real
action-fit_page = Ajustar à página
action-rotate_right = Girar para a direita
action-rotate_left = Girar para a esquerda
action-menu_bar = Mostrar a barra de menus
action-first_page = Primeira página
action-last_page = Última página
action-about = Sobre o Rivet Reader

## Keyboard page and Quick Actions: groups of Rivet Reader's own, and keys that can't be changed.

group-zoom = Zoom
group-find = Localizar
key-copy-the-selected-text = Copiar o texto selecionado
key-next-or-previous-match-in-the-find-box = Resultado seguinte ou anterior, na caixa de busca
key-close-the-find-bar-or-clear-the-selection = Fechar a barra de busca ou limpar a seleção
key-next-or-previous-page = Página seguinte ou anterior
key-scroll = Rolar
key-scroll-a-screen = Rolar uma tela

## Quick Actions (Ctrl+Shift+P): commands, the outline's sections and pages.

quick-hint = Digite um comando, uma seção ou um número de página…
quick-empty = Nada encontrado
quick-legend = Up/Down escolher   ·   Enter executar   ·   Esc fechar
quick-go-to-page = Ir para a página { $page }
page-number = Página { $page }

## The toolbar and status bar.

tip-sidebar = Barra lateral
tip-open = Abrir um documento
tip-find = Localizar
tip-dark-pages = Páginas escuras: texto claro em páginas escuras
tip-single-page = Página única: uma página por vez, em vez de rolar
tip-rotate = Girar
tip-zoom-in = Aumentar zoom
tip-zoom-out = Diminuir zoom
page-field = Número da página
page-of = de { $total }

## The find bar.

find-hint = Localizar no documento
find-previous = Anterior
find-next = Próximo
find-match-case = Diferenciar maiúsculas
find-match-case-tip = Diferenciar maiúsculas e minúsculas
find-not-found = Não encontrado
find-searching = Procurando na página { $page } de { $total }…
find-count = { $count }
find-count-searching = { $count }, procurando…
find-at = { $at } de { $count }
find-at-searching = { $at } de { $count }, procurando…
find-close = Fechar (Esc)

## The sidebar.

side-pages = Páginas
side-outline = Sumário

## The pages.

pages-name = Páginas
scroll-name = Posição no documento
opening = Abrindo { $name }…
opening-stop = Parar
empty-title = Nenhum documento aberto
empty-line = Abra um PDF ou um quadrinho, ou solte um aqui.
empty-open = Abrir…
failed-title = Não foi possível abrir { $name }
no-pdfium-title = O PDFium não está instalado
no-pdfium-line = Instale com seu gerenciador de pacotes ou baixe o Rivet Reader pelo Rivet Manager.

## Messages at the bottom for a few seconds. $error is why, from the system.

said-printed = Enviado para a impressora.
error-print = O documento não foi impresso.
error-link = O link não abriu.

## A locked PDF: the password window.

password-title = { $name } está bloqueado
password-line = Digite a senha para abri-lo.
password-wrong = Essa senha não abriu. Tente de novo.
password-open = Abrir
password-field = Senha

## Properties: a window of the document's details. Row names are narrow; keep them short.

props-title = Propriedades
props-file = Arquivo
props-folder = Pasta
props-doc-title = Título
props-author = Autor
props-subject = Assunto
props-made-with = Criado com
props-pdf-version = Versão do PDF
props-pages = Páginas
props-page-size = Tamanho da página
props-page-size-value = { $width } × { $height } mm ({ $width_in } × { $height_in } pol.)
props-file-size = Tamanho do arquivo

## The file picker, and dropping a file on the window.

picker-open = Abrir um documento
picker-pictures = Imagens
drop-to-open = Solte para abrir

## Preferences.

prefs-appearance-about = Cores, estilo e tamanho do texto
prefs-keyboard-about = As teclas e o que elas fazem
prefs-general-about = Como o Rivet Reader mostra documentos
prefs-pages = Páginas
prefs-dark-pages = Páginas escuras
prefs-single = Mostrar uma página por vez
prefs-window = Janela
prefs-menubar = Mostrar a barra de menus
prefs-statusbar = Mostrar a barra de status
about-line = Leia PDFs e quadrinhos.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Oferecer suas ferramentas a assistentes de IA pela entrada e saída padrão
prefs-tools-about = O que assistentes de IA podem usar e quando perguntam
tool-read_document = Ler sobre um documento
tool-read_document-about = Quantas páginas um documento tem, seu título e autor, e seu sumário com a página de cada título.
tool-read_pages = Ler páginas como texto
tool-read_pages-about = O texto das páginas de um PDF, como se obtém ao copiar da janela.
tool-search_document = Pesquisar em um documento
tool-search_document-about = Encontra palavras em um PDF: cada lugar onde estão, com a página e as palavras ao redor.
tool-list_recent = Listar documentos recentes
tool-list_recent-about = Os documentos abertos recentemente, o mais recente primeiro, com a página em que cada um foi deixado.
tool-open_document = Abrir um documento no Rivet Reader
tool-open_document-about = Mostra um documento à pessoa em uma janela do Rivet Reader, na página indicada ou onde ela parou.
