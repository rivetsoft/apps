# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-vice --help, and what it prints. Keep the command, its options and ARCHIVE, FILE, FOLDER as they are; the descriptions are lined up after them by the program.

help-title = Rivet Vice: abra arquivos compactados, extraia deles e crie novos
help-usage = Uso:
help-desktop-entry = Adicionar o Rivet Vice ao lançador de apps (para este usuário)
help-help = Esta ajuda
help-version = A versão
cli-added = { $path } adicionado
help-open-empty = Abrir sem arquivo compactado: abra um ou solte arquivos
help-open-archive = Abrir um arquivo compactado e mostrar o que há nele
help-open-files = Abrir pronto para compactá-los
help-extract-here = Extrair cada arquivo compactado ao lado dele, sem janela
help-extract-to = Extrair cada arquivo compactado em FOLDER, sem janela
help-no-limit = Com qualquer uma das duas, extrair um arquivo compactado seja qual for o tamanho
help-compress =
    Criar um arquivo compactado com os arquivos, ao lado do primeiro,
    sem janela, e mostrar onde ele está
help-names =
    Um arquivo compactado com uma só coisa no topo é extraído como essa coisa; um com várias
    ganha uma pasta com o nome do arquivo. Nada que já existe é sobrescrito: um nome já
    usado ganha um número depois.

## Errors on the command line, after "rivet-vice: ". Clauses in lower case. $error is the system's reason.

error-no-program = não foi possível encontrar este programa: { $error }
error-write = não foi possível gravar { $path }: { $error }
error-unknown-option = opção desconhecida { $option } (veja --help)
error-window = não foi possível abrir a janela: { $error }
error-settings = não foi possível salvar as configurações: { $error }
error-nothing-named = nada foi indicado (veja --help)
error-no-tool = a ferramenta que cria arquivos { $kind } não está instalada
error-no-file = { $path }: esse arquivo não existe
error-extract-to = --extract-to precisa de uma pasta
error-past-limit = { $path }: extraído, passa de { $size } ou { $files } arquivos, por isso não foi extraído. Adicione --no-limit para extrair mesmo assim.
error-format = --format aceita zip, tar.gz, tar.xz, tar.zst ou 7z

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Arquivo
menu-edit = Editar
menu-view = Exibir
menu-help = Ajuda
menu-button = Menu
menu-go = Ir
menu-sort = Ordenar
sort-name = Por nome
sort-size = Por tamanho
sort-type = Por tipo
sort-changed = Por data de modificação
sort-reversed = Ordem inversa
menu-open = Abrir
menu-extract = Extrair…
menu-extract-many = { $count ->
    [one] Extrair { $count } item…
   *[other] Extrair { $count } itens…
}

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Abrir arquivo compactado…
action-compress_files = Compactar arquivos…
action-compress_folder = Compactar uma pasta…
action-add_files = Adicionar arquivos…
action-extract_all = Extrair tudo…
action-extract_selected = Extrair seleção…
action-show_in_files = Mostrar no Files
action-clear_selection = Limpar seleção
action-menu_bar = Mostrar a barra de menus
action-up = Subir uma pasta
action-about = Sobre o Rivet Vice
group-help = Ajuda

## Keyboard page: keys that can't be changed. Keep "click" in the keys as your language says it.

key-close-find = Fechar a busca
key-add-to-the-selection = Adicionar à seleção
key-select-a-run = Selecionar um intervalo
key-open-a-folder = Abrir uma pasta
keys-ctrl-click = Ctrl+clique
keys-shift-click = Shift+clique

## The toolbar.

toolbar-name = Barra de ferramentas
tip-up = Subir uma pasta
tip-open = Abrir um arquivo compactado
toolbar-new = Novo
tip-new = Novo arquivo compactado
tip-add-closed = Abra um arquivo compactado para adicionar a ele
tip-add = Adicionar arquivos a { $place } (ou solte-os aqui)
tip-add-cant = O Vice ainda não adiciona a arquivos { $kind }: só zip, 7z e tar
toolbar-extract = Extrair
tip-extract = Extrair tudo
toolbar-some = Alguns
tip-some-none = Selecione itens para extrair só eles
tip-some = { $count ->
    [one] Extrair o { $count } item selecionado
   *[other] Extrair os { $count } itens selecionados
}
tip-find = Localizar neste arquivo compactado
find-hint = Localizar neste arquivo compactado
no-archive = Nenhum arquivo compactado aberto

## The list of what is in the archive.

reading = Lendo o arquivo compactado…
column-name = Nome
column-size = Tamanho
column-type = Tipo
column-folder = Pasta
column-changed = Data de modificação
list-no-match = Nada neste arquivo compactado corresponde a “{ $find }”
list-type-to-find = Digite para achar nomes em todo o arquivo compactado
list-empty-folder = Esta pasta está vazia
list-name = Conteúdo do arquivo compactado
row-folder = { $files ->
    [one] Pasta, { $files } arquivo
   *[other] Pasta, { $files } arquivos
}
row-file = { $size }, { $date }
files = { $count ->
    [one] { $count } arquivo
   *[other] { $count } arquivos
}

## With nothing open.

welcome-title = Abra um arquivo compactado ou solte um aqui
welcome-line = Solte outros arquivos ou uma pasta para criar um novo.
welcome-open = Abrir arquivo compactado…

## Dropping files on the window.

drop-add = Solte para adicionar a { $place }
drop-add-line = Nada em { $archive } é sobrescrito.
drop-open = Solte para abrir ou criar um arquivo compactado
drop-cant-add = O Vice não adiciona a { $archive }, então outros arquivos viram um novo.
drop-open-line = Um arquivo compactado abre; outros arquivos viram um novo.

## The status bar along the bottom.

status-selected = { $files ->
    [one] { $files } arquivo selecionado, { $size }
   *[other] { $files } arquivos selecionados, { $size }
}
status-found = { $count ->
    [one] { $count } item encontrado
   *[other] { $count } itens encontrados
}
status-total = { $files ->
    [one] { $files } arquivo, { $size } descompactado
   *[other] { $files } arquivos, { $size } descompactados
}
status-stop = Parar
show-in-files = Mostrar no Files

## Work under way, and what happened. $name is an archive's file name; $place a folder; $error the archive tool's own words.

work-extracting-from = Extraindo de { $name }…
work-extracting = Extraindo { $name }…
work-adding = Adicionando a { $name }…
work-making = Criando { $name }…
said-extracted-some = { $count ->
    [one] { $count } item extraído em { $place }.
   *[other] { $count } itens extraídos em { $place }.
}
said-extracted = Extraído em { $place }.
said-added = { $count ->
    [one] { $count } item adicionado a { $place }.
   *[other] { $count } itens adicionados a { $place }.
}
said-made = { $place } criado.
said-stopped = Parado.
error-extract = Não foi possível extrair.
error-add = Não foi possível adicionar ao arquivo compactado.
error-make = Não foi possível criar o arquivo compactado.
error-open = Não foi possível abrir { $name }.

## The file picker's titles.

picker-archive = Abrir um arquivo compactado
picker-extract = Extrair em
picker-folder = Pasta para compactar
picker-files = Arquivos para compactar
picker-add = Adicionar ao arquivo compactado

## New Archive: the window that names a new archive and picks its kind.

making-title = Novo arquivo compactado
making-button = Criar
making-line-one = Compactar { $name }
making-name = Nome do arquivo compactado
items = { $count ->
    [one] { $count } item
   *[other] { $count } itens
}

## Preferences.

prefs-appearance-about = Cores, estilo e tamanho do texto
prefs-keyboard-about = As teclas e o que elas fazem
prefs-general-about = Como o Rivet Vice se comporta
prefs-window = Janela
prefs-menubar = Mostrar a barra de menus
about-line = Abra arquivos compactados, extraia deles e crie novos.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Oferecer suas ferramentas a assistentes de IA pela entrada e saída padrão
prefs-tools-about = O que assistentes de IA podem usar e quando perguntam
tool-list_archive = Listar o que há em um arquivo compactado
tool-list_archive-about = Ver os arquivos e pastas de um arquivo compactado, com o tamanho descompactado, sem extrair nada.
tool-extract = Extrair um arquivo compactado
tool-extract-about = Tira tudo de um arquivo compactado, ou só uma parte, para uma pasta.
tool-compress = Criar um arquivo compactado
tool-compress-about = Criar um arquivo compactado com arquivos e pastas, e salvá-lo ao lado do primeiro deles.
