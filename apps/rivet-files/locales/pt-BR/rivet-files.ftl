# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Preferences pages: the sidebar names, each page's title and the line under it.

prefs-views = Visualizações
prefs-behavior = Comportamento
prefs-menu = Menu
prefs-modules = Módulos
prefs-system = Sistema
prefs-plugins = Plugins
prefs-menu-title = Menu e barra de ferramentas
prefs-appearance-about = A aparência do Rivet Files: estilo, cores, ícones e fontes
prefs-views-about = Como as pastas mostram seus arquivos
prefs-behavior-about = Como funcionam os cliques, a exclusão e o teclado
prefs-menu-about = Se a barra de menus aparece, e os botões da barra de ferramentas
prefs-modules-about = Ferramentas extras que você pode ativar ou desativar
prefs-system-about = Como o Rivet Files se integra à área de trabalho e ao terminal
prefs-ai-tools-about = O que os assistentes de IA podem usar, e quando eles perguntam
prefs-plugins-about = O que os plugins adicionam ao Rivet Files, e quais estão ativados
prefs-keyboard-about = As teclas e o que elas fazem

## Messages after an action: short lines in the status bar.

flash-opening = Abrindo “{ $name }”…
flash-restore-to-open = Restaure o item da Lixeira para abri-lo.
flash-cut = { $count ->
    [one] { $count } item recortado. Cole para movê-lo.
   *[other] { $count } itens recortados. Cole para movê-los.
}
flash-copied = { $count ->
    [one] { $count } item copiado. Cole para copiá-lo.
   *[other] { $count } itens copiados. Cole para copiá-los.
}
flash-undo = Desfeito: { $what }
flash-redo = Refeito: { $what }
flash-nothing-to-undo = Nada para desfazer
flash-nothing-to-redo = Nada para refazer
flash-bookmarked = “{ $name }” adicionado aos favoritos
flash-location-copied = Local copiado
flash-safe-to-remove = { $name } já pode ser removido com segurança
flash-window-failed = Não foi possível abrir uma janela: { $error }
flash-vim-keys-on = As teclas do Vim estão ativadas: pressione / para pesquisar, ou desative-as em Preferências, Comportamento
flash-menu-bar-hidden = Barra de menus oculta.
flash-menu-bar-hidden-key = Barra de menus oculta. Pressione { $key } para mostrá-la de novo.
flash-desktop-colors = As cores da área de trabalho mudaram. O Rivet agora usa as novas cores.

## Names for new items, before the person renames them.

new-folder-name = Pasta sem título
new-file-name = Documento sem título

## Error windows: a title, and a line saying what happened.

error-open-title = Não foi possível abrir
error-open-file-title = Não foi possível abrir o arquivo
error-open-edit-title = Não foi possível abrir o Rivet Edit
error-open-diskjockey-title = Não foi possível abrir o Rivet Disk Jockey
error-open-longshot-title = Não foi possível abrir o Rivet Long Shot
error-terminal-title = Não foi possível abrir um terminal
error-eject-title = Não foi possível ejetar
error-run-title = Não foi possível executar
error-undo-rename-title = Não é possível desfazer a renomeação
error-gone = { $path } não existe mais.
error-eject = { $name } está em uso ou você não tem permissão para desmontá-lo.
error-already-exists = “{ $name }” já existe.

## Status bar

status-vim-visual = -- VISUAL --

## The menu bar. Menu names are short; the bar is narrow.

menu-file = Arquivo
menu-edit = Editar
menu-view = Exibir
menu-go = Ir
menu-bookmarks = Favoritos
menu-help = Ajuda
menu-empty-trash = Esvaziar Lixeira
menu-undo-what = Desfazer { $what }
menu-redo-what = Refazer { $what }
menu-cut = Recortar
menu-copy = Copiar
menu-paste = Colar
menu-bulk-rename = Renomear em lote…
menu-restore = Restaurar
menu-thumbnails = Miniaturas de imagens
menu-sort = Ordenar itens
menu-connect-to-server = Conectar a servidor…
menu-about = Sobre o Rivet Files
menu-leave-zen = Sair do modo Zen
menu-show-menu-bar = Mostrar barra de menus
menu-customize-toolbar = Personalizar barra de ferramentas…
menu-reset-toolbar = Restaurar barra de ferramentas
menu-edit-location = Editar local
menu-open-in-new-tab = Abrir em nova aba
menu-open = Abrir
menu-rename-bookmark = Renomear…
menu-remove-bookmark = Remover
menu-unmount = Desmontar
menu-open-in-diskjockey = Abrir no Rivet Disk Jockey

## Sorting, in the View menu and the column headers' menu.

sort-by-name = Por nome
sort-by-size = Por tamanho
sort-by-type = Por tipo
sort-by-modified = Por data de modificação
sort-reversed = Ordem inversa
sort-folders-first = Pastas primeiro

## What an action undoes, after "Undo" or "Redo" in the Edit menu and the status bar.
## $count is the number of items; $name is a file's name.

undo-copy = { $count ->
    [one] cópia
   *[other] cópia ({ $count } itens)
}
undo-move = { $count ->
    [one] movimentação
   *[other] movimentação ({ $count } itens)
}
undo-trash = { $count ->
    [one] envio para a Lixeira
   *[other] envio para a Lixeira ({ $count } itens)
}
undo-restore = { $count ->
    [one] restauração
   *[other] restauração ({ $count } itens)
}
undo-rename = { $count ->
    [one] renomeação
   *[other] renomeação ({ $count } itens)
}
undo-rename-to = renomeação para “{ $name }”
undo-create = criação de “{ $name }”

## What an action did, shown in the status bar with an Undo button.
## $count is the number of items; $name is the file's name when there is one.

done-copied = { $count ->
    [one] “{ $name }” copiado.
   *[other] { $count } itens copiados.
}
done-moved = { $count ->
    [one] “{ $name }” movido.
   *[other] { $count } itens movidos.
}
done-trashed = { $count ->
    [one] “{ $name }” movido para a Lixeira.
   *[other] { $count } itens movidos para a Lixeira.
}
done-restored = { $count ->
    [one] “{ $name }” restaurado.
   *[other] { $count } itens restaurados.
}
done-renamed-many = { $count ->
    [one] { $count } item renomeado.
   *[other] { $count } itens renomeados.
}
done-renamed = Renomeado para “{ $name }”.

## Window buttons, for screen readers.

window-minimize = Minimizar
window-restore = Restaurar
window-maximize = Maximizar
window-close = Fechar

## Tooltips on the toolbar and status bar buttons.

tip-back = Voltar
tip-forward = Avançar
tip-up = Abrir a pasta acima
tip-type-location = Digitar um local
tip-search = Pesquisar
tip-icon-view = Visualização em ícones
tip-list-view = Visualização em lista
tip-compact-view = Visualização compacta
tip-column-view = Visualização em colunas
tip-show-hidden = Mostrar arquivos ocultos
tip-sidebar = Mostrar ou ocultar a barra lateral
tip-peek = Mostrar ou ocultar o painel Peek
tip-filters = Filtros
tip-menu = Menu
tip-menu-key = Menu ({ $key } mostra a barra de menus de novo)
tip-new-tab = Nova aba
tip-show-places = Mostrar locais
tip-show-tree = Mostrar a árvore de pastas
tip-hide-sidebar = Ocultar a barra lateral (F9)
tip-show-sidebar = Mostrar a barra lateral (F9)
tip-hide-peek = Ocultar o painel Peek (F11)
tip-show-peek = Mostrar o painel Peek (F11)
tip-zoom-out = Diminuir zoom
tip-zoom-in = Aumentar zoom
tip-eject = Ejetar

## For screen readers.

a11y-toolbar = Barra de ferramentas
a11y-zoom = Zoom
a11y-disk-full = { $percent }% ocupado

## The location bar and search.

location-hint = Digite um caminho, por exemplo /home ou ~/Documentos
error-location-title = Local não encontrado
error-location = “{ $location }” não existe.
search-hint = Filtrar esta pasta
search-tip = Enter pesquisa também nas subpastas
search-subfolders = Pesquisar subpastas
crumb-search = Pesquisa por “{ $query }” em { $folder }

## The status bar at the bottom of the window.

status-searching = Pesquisando… { $count } encontrados
status-items = { $count ->
    [one] { $count } item
   *[other] { $count } itens
}
status-folder-selected = { $count ->
    [one] “{ $name }” selecionada (com { $count } item)
   *[other] “{ $name }” selecionada (com { $count } itens)
}
status-file-selected = “{ $name }” selecionado ({ $size })
status-folders-selected = { $count ->
    [one] { $count } pasta selecionada
   *[other] { $count } pastas selecionadas
}
status-items-selected = { $count ->
    [one] { $count } item selecionado ({ $size })
   *[other] { $count } itens selecionados ({ $size })
}
status-folders-and-items-selected = { $folders ->
    [one] { $folders } pasta selecionada
   *[other] { $folders } pastas selecionadas
}, { $count ->
    [one] { $count } outro item selecionado ({ $size })
   *[other] { $count } outros itens selecionados ({ $size })
}
status-op = { $verb } “{ $name }”…
status-op-count = { $verb } “{ $name }”… ({ $at } de { $total })

## The sidebar.

sidebar-my-computer = Meu computador
sidebar-bookmarks = Favoritos
sidebar-devices = Dispositivos
sidebar-network = Rede
sidebar-places = Locais
sidebar-folders = Pastas

## Places: names of folders and locations. The user folders (Desktop, Documents…) show their real names when they have one.

place-home = Pasta pessoal
place-file-system = Sistema de arquivos
place-recent = Recentes
place-trash = Lixeira
place-network = Rede
place-network-tip = Compartilhamentos de rede montados
place-desktop = Área de trabalho
place-documents = Documentos
place-music = Músicas
place-pictures = Imagens
place-videos = Vídeos
place-downloads = Downloads
place-host-files = Arquivos do sistema hospedeiro
place-host-files-tip = As pastas de sistema do próprio computador, não as cópias do Flatpak

## Buttons used in several windows.

button-create = Criar
button-rename = Renomear
button-open = Abrir
button-remove = Remover
button-delete-permanently = Excluir permanentemente
button-move-to-trash = Mover para a Lixeira

## The Compress window: makes an archive (zip, tar…) of the selected items.

compress-title = Compactar
compress-what = { $count ->
    [one] Criar um arquivo compactado de “{ $name }”
   *[other] Criar um arquivo compactado de { $count } itens
}
compress-name = Nome do arquivo compactado
compress-format = Formato
compress-not-installed = Não instalado neste sistema

## Rename and New Folder / New Document windows.

rename-title = Renomear
new-folder-title = Nova pasta
new-document-title = Novo documento
new-in-folder = em “{ $folder }”
new-folder-hint = Nome da pasta
new-file-hint = Nome do arquivo
new-problem-slash = Nomes não podem conter “/”.
new-problem-dots = Esse nome é reservado pelo sistema.
new-problem-exists = “{ $name }” já existe aqui.
new-hidden-note = Começa com um ponto, então ficará oculto.
error-invalid-name-title = Nome inválido
error-name-slash = Nomes não podem conter “/”.
error-name-empty-or-slash = Nomes não podem ser vazios nem conter “/”.
error-name-used-title = Nome já usado
error-name-used-folder = “{ $name }” já existe nesta pasta.
error-rename-title = Não foi possível renomear
error-could-not-rename-title = Não foi possível renomear
error-rename = Não foi renomeado para “{ $name }”: { $error }.
error-create-title = Não foi possível criar
error-create = “{ $name }” não foi criado: { $error }.
error-permissions-title = Não foi possível alterar as permissões
error-file-picker-title = Não foi possível alterar o seletor de arquivos
error-command-title = Não foi possível criar o comando rivet-files

## Confirmations.

empty-trash-title = Esvaziar a Lixeira?
empty-trash-line = { $count ->
    [one] { $count } item será excluído para sempre. Isso não pode ser desfeito.
   *[other] { $count } itens serão excluídos para sempre. Isso não pode ser desfeito.
}
close-title = Parar e fechar?
close-yes = Parar e fechar
close-no = Continuar
close-line = Ainda em andamento: { $action }. Fechar agora interrompe pela metade.
bookmark-rename-title = Renomear favorito
bookmark-rename-hint = Nome

## The Delete window.

delete-title = { $count ->
    [one] Excluir “{ $name }”?
   *[other] Excluir { $count } itens?
}
delete-summary = { $kind ->
    [folders] { $folders ->
        [one] { $folders } pasta
       *[other] { $folders } pastas
    }
    [files] { $files ->
        [one] { $files } arquivo
       *[other] { $files } arquivos
    }
   *[both] { $folders ->
        [one] { $folders } pasta
       *[other] { $folders } pastas
    }, { $files ->
        [one] { $files } arquivo
       *[other] { $files } arquivos
    }
} · { $size }
delete-size-at-least = pelo menos { $size }
delete-more = …e mais { $count }
delete-trash-line = Mover para a Lixeira permite recuperá-los. Excluir permanentemente não pode ser desfeito.
delete-permanent-line = Estes itens serão excluídos permanentemente. Isso não pode ser desfeito.

## The Open With window.

open-with-title = { $count ->
    [one] Abrir “{ $name }”
   *[other] Abrir { $count } arquivos
}
open-with-search = Pesquisar aplicativos
open-with-none = Nenhum aplicativo correspondente
open-with-recommended = Recomendados
open-with-other = Outros aplicativos
open-with-default = Padrão
open-with-remember = Sempre usar para este tipo de arquivo
open-with-show-recommended = Mostrar só os recomendados
open-with-show-all = Mostrar todos os aplicativos
flash-default-app = { $app } agora é o padrão para { $kind }

## The Properties window.

props-title = Propriedades
props-summary-folder = { $count ->
    [one] { $kind } · { $count } item · { $size }
   *[other] { $kind } · { $count } itens · { $size }
}
props-summary-file = { $kind } · { $size }
props-basic = Básico
props-permissions = Permissões
props-general = Geral
props-type = Tipo
props-contents-label = Conteúdo
props-contents = { $count ->
    [one] { $count } item, { $size }
   *[other] { $count } itens, { $size }
}
props-contents-more = { $count ->
    [one] { $count } item, { $size } ou mais
   *[other] { $count } itens, { $size } ou mais
}
props-counting = Contando…
props-size = Tamanho
props-bytes = { $count ->
    [one] { $count } byte
   *[other] { $count } bytes
}
props-link-to = Link para
props-location = Local
props-dates = Datas
props-modified = Modificado
props-created = Criado
props-last-opened = Último acesso
props-ownership = Propriedade
props-owner = Dono
props-group = Grupo
props-others = Outros
props-access = Acesso
props-read = Ler
props-write = Gravar
props-open = Abrir
props-run = Executar

## Preferences: Appearance.

prefs-style = Estilo
prefs-desktop-colors = Cores da área de trabalho
prefs-follow-desktop-colors = Seguir as cores da área de trabalho
prefs-no-color-file = Nenhum arquivo de cores da área de trabalho encontrado
prefs-add-matugen = Adicionar modelo ao matugen
prefs-add-matugen-tip = Assim os apps da Rivetsoft mudam de cor com o papel de parede.
prefs-matugen-failed = Não foi possível atualizar a configuração do matugen: { $error }
prefs-copy-template = Copiar modelo
prefs-copy-template-tip = Copiar o texto do modelo do matugen
prefs-template-copied = Modelo copiado.
prefs-colors = Cores
prefs-light-or-dark = Claro ou escuro
prefs-follow-system = Seguir o sistema
prefs-light = Claro
prefs-dark = Escuro
prefs-mode = Modo
prefs-mode-standard = Padrão
prefs-mode-terminal = Terminal
prefs-nerd-font-hint = Instale uma Nerd Font, ou escolha uma como fonte monoespaçada, para ter ícones no estilo do terminal.
prefs-accent = Destaque
prefs-icons = Ícones
prefs-icon-theme = Tema de ícones
prefs-system-named = Sistema ({ $name })
prefs-rivet-icons = Do próprio Rivet
prefs-rivet-icons-tip = Os ícones do Rivet, nas cores da sua área de trabalho
prefs-icon-color = Cor dos ícones
prefs-typography = Tipografia
prefs-font = Fonte
prefs-mono-font = Fonte monoespaçada
prefs-text-size = Tamanho do texto
prefs-use-system-size = Usar tamanho do sistema
prefs-window = Janela
prefs-title-bar = Barra de título
prefs-title-bar-system = Sistema
prefs-title-bar-app = App
prefs-toolbar = Barra de ferramentas
prefs-status-bar = Barra de status
prefs-sidebar = Barra lateral
prefs-peek-panel = Painel Peek
prefs-top = Em cima
prefs-bottom = Embaixo
prefs-left = Esquerda
prefs-right = Direita
prefs-off = Desativado

## Preferences: Views and Behavior.

prefs-folders = Pastas
prefs-default-view = Visualização padrão
prefs-show-hidden = Mostrar arquivos ocultos
prefs-folders-first = Ordenar pastas antes dos arquivos
prefs-show-thumbnails = Mostrar miniaturas de imagens
prefs-sidebar-icons = Ícones da barra lateral
prefs-small = Pequenos
prefs-medium = Médios
prefs-large = Grandes
prefs-opening-deleting = Abrir e excluir
prefs-single-click = Clique único para abrir itens
prefs-confirm-trash = Perguntar antes de mover arquivos para a Lixeira
prefs-keyboard-card = Teclado
prefs-vim-keys = Teclas do Vim
prefs-show-keys = Mostrar as teclas
prefs-menu-bar = Barra de menus
prefs-show-menu-bar = Mostrar a barra de menus

## Preferences: Modules, extra tools that can be turned on or off.

module-bulk-rename = Renomear em lote
module-bulk-rename-about = Renomeie vários itens de uma vez. Pressione F2 com vários selecionados.
module-media = Converter e redimensionar
module-media-about = Converta imagens, vídeos e áudio, e redimensione imagens. Usa o ffmpeg.
module-media-missing = Precisa do ffmpeg, que não está instalado. Instale-o pelos pacotes da sua distribuição.
module-actions = Ações personalizadas
module-actions-about = Seus próprios comandos no menu do botão direito. Cada um é um arquivo separado.
module-actions-count = { $count ->
    [one] { $count } ação: seus próprios comandos no menu do botão direito.
   *[other] { $count } ações: seus próprios comandos no menu do botão direito.
}
module-actions-folder = Abrir pasta de ações
module-actions-example = Adicionar um exemplo
module-actions-example-tip = Uma pequena ação para copiar e alterar: Make Executable

## Preferences: System. Each row is a narrow name, a status and buttons.

system-desktop = Área de trabalho
system-launcher = Lançador de apps
system-added = Adicionado
system-not-added = Não adicionado
system-launcher-removed = Removido do lançador de apps.
system-update = Atualizar
system-update-tip = Apontar o lançador para esta cópia do Rivet
system-launcher-updated = Entrada do lançador atualizada.
system-add = Adicionar
system-launcher-added = O Rivet agora está no seu lançador de apps.
system-default-manager = Gerenciador de arquivos padrão
system-another-app = Outro app
system-another-app-named = Outro app ({ $name })
system-make-default = Tornar padrão
system-default-done = O Rivet agora é seu gerenciador de arquivos padrão.
system-terminal-command = Comando do terminal
system-this-account = Esta conta
system-everyone = Todos
system-link = Vincular
system-linked = Vinculado
system-by-package = Instalado por um pacote
system-other-copy = Aponta para outra cópia
system-not-linked = Não vinculado
system-unlinked = { $path } removido
system-needs-password = Pede sua senha de administrador
system-no-password = Sem senha
system-file-picker = Seletor de arquivos
system-open-save = Janelas Abrir e Salvar
system-stop-rivet = Parar de usar o Rivet
system-stop-rivet-tip = Volta ao seletor de arquivos usado antes
system-use-rivet = Usar o Rivet
system-use-rivet-tip = Outros apps abrem e salvam arquivos no Rivet Files
system-crash-reports = Relatórios de falhas
system-crash-saved-here = Salvos neste computador
system-crash-none = Nenhum
system-crash-saved = { $count ->
    [one] { $count } salvo
   *[other] { $count } salvos
}
system-show-latest = Mostrar o mais recente
system-open-folder = Abrir pasta

## Preferences: About.

about-line = Organize e abra seus arquivos.
about-icon-theme = Tema de ícones em uso: { $name }

## Quick Actions (Ctrl+Shift+P): a searchable list of commands and options, under small group headings.

qa-hint = Digite um comando ou opção…
qa-none = Nenhum comando correspondente
qa-footer = Up/Down escolher   ·   Enter executar   ·   Esc fechar
qa-group-view = Exibir
qa-group-sort = Ordenar
qa-group-layout = Layout
qa-group-theme = Tema
qa-group-rivet = Rivet
qa-group-go = Ir
qa-group-file = Arquivo
qa-group-edit = Editar
qa-group-help = Ajuda
qa-icon-view = Visualização em ícones
qa-list-view = Visualização em lista
qa-compact-view = Visualização compacta
qa-column-view = Visualização em colunas
qa-show-hidden-files = Mostrar arquivos ocultos
qa-picture-thumbnails = Miniaturas de imagens
qa-sidebar = Barra lateral
qa-folder-tree-in-the-sidebar = Árvore de pastas na barra lateral
qa-peek = Peek
qa-status-bar = Barra de status
qa-menu-bar = Barra de menus
qa-split-view = Visualização dividida
qa-other-pane = Outro painel
qa-zen-mode = Modo Zen
qa-terminal-mode = Modo terminal
qa-filters = Filtros
qa-reload = Recarregar
qa-zoom-in = Aumentar zoom
qa-zoom-out = Diminuir zoom
qa-usual-size = Tamanho normal
qa-reversed-order = Ordem inversa
qa-folders-first = Pastas primeiro
qa-sidebar-on-the-right = Barra lateral à direita
qa-peek-on-the-left = Peek à esquerda
qa-toolbar-at-the-bottom = Barra de ferramentas embaixo
qa-status-bar-at-the-top = Barra de status em cima
qa-app-title-bar = Barra de título do app
qa-follow-system = Seguir o sistema
qa-light = Claro
qa-dark = Escuro
qa-preferences = Preferências
qa-quick-open = Abertura rápida
qa-back = Voltar
qa-forward = Avançar
qa-open-parent = Abrir pasta acima
qa-home = Pasta pessoal
qa-file-system = Sistema de arquivos
qa-recent = Recentes
qa-trash = Lixeira
qa-network = Rede
qa-connect-to-server = Conectar a servidor
qa-type-a-location = Digitar um local
qa-search-for-files = Pesquisar arquivos
qa-create-new-folder = Criar nova pasta
qa-create-new-document = Criar novo documento
qa-new-window = Nova janela
qa-new-tab = Nova aba
qa-close-tab = Fechar aba
qa-open-in-terminal = Abrir no terminal
qa-properties = Propriedades
qa-add-to-bookmarks = Adicionar aos favoritos
qa-undo = Desfazer
qa-redo = Refazer
qa-select-all = Selecionar tudo
qa-copy-location = Copiar local
qa-move-to-trash = Mover para a Lixeira
qa-empty-trash = Esvaziar Lixeira
qa-keyboard-shortcuts = Atalhos de teclado
qa-about-rivet-files = Sobre o Rivet Files
qa-close-window = Fechar janela
qa-sort-by-name = Ordenar por nome
qa-sort-by-size = Ordenar por tamanho
qa-sort-by-type = Ordenar por tipo
qa-sort-by-modification-date = Ordenar por data de modificação
qa-bulk-rename = Renomear em lote
qa-rename = Renomear

## The file list.

a11y-folder = Pasta
a11y-files = Arquivos
trash-restore-selected = Restaurar itens selecionados
empty-cant-open = Não é possível abrir esta pasta
empty-trash = A Lixeira está vazia
empty-network = Nenhum local de rede montado
empty-searching = Pesquisando…
empty-search = Nenhum arquivo correspondente
empty-filter = Nenhum item corresponde ao filtro
empty-folder = A pasta está vazia
column-name = Nome
column-size = Tamanho
column-type = Tipo
column-original-location = Local original
column-deleted = Excluído em
column-location = Local
column-modified = Modificado em

## The right-click menu on files and folders.

menu-open-in-edit = Abrir no Rivet Edit
menu-open-with-app = Abrir com { $app }
menu-open-in-longshot = Abrir no Rivet Long Shot
menu-run = Executar
menu-open-with = Abrir com
menu-other-app = Outro aplicativo…
menu-extract-here = Extrair aqui
menu-open-in-vice = Abrir no Rivet Vice
menu-convert = Converter para…
menu-resize = Redimensionar…
menu-compress = Compactar…
menu-copy-to-pane = Copiar para o outro painel
menu-move-to-pane = Mover para o outro painel
menu-paste-into = Colar na pasta
menu-open-containing = Abrir pasta que contém
menu-empty-document = Documento vazio
error-run-action-title = Não foi possível executar “{ $name }”

## Peek: the panel beside the files with a preview and details of the selected item.
## Row labels in its cards are narrow; keep them short.

peek-title = Peek
peek-nothing = Selecione um item para ver os detalhes
peek-play-video = Reproduzir o vídeo
peek-folder = Pasta
peek-summary-items = { $count ->
    [one] { $kind } · { $count } item
   *[other] { $kind } · { $count } itens
}
peek-summary-size = { $kind } · { $size }
peek-contents = { $folders ->
    [one] { $folders } pasta
   *[other] { $folders } pastas
}, { $files ->
    [one] { $files } arquivo
   *[other] { $files } arquivos
}
{ $inside }
peek-inside = { $count ->
    [one] { $count } item dentro, { $size }
   *[other] { $count } itens dentro, { $size }
}
peek-inside-more = { $count ->
    [one] { $count } item dentro, { $size } ou mais
   *[other] { $count } itens dentro, { $size } ou mais
}
peek-counting-items = { $count ->
    [one] { $count } item, contando…
   *[other] { $count } itens, contando…
}
peek-opens-with = Abre com
peek-deleted-from = Excluído de
peek-picture = Imagem
peek-video = Vídeo
peek-audio = Áudio
peek-text = Texto
peek-document = Documento
peek-details = Detalhes
peek-read-write = Leitura e gravação
peek-read-only = Só leitura
peek-write-only = Só gravação
peek-no-access = Sem acesso
peek-owner-can = Dono pode
peek-others-can = Outros podem
peek-mode = Modo
peek-mode-runs = { $mode }, executa como programa
peek-disk = Disco
peek-space-used = Espaço usado
peek-free-of = { $free } livres de { $total }
peek-resize = Redimensionar a prévia
sidebar-width = Largura da barra lateral
peek-width = Largura do Peek
peek-resize-tip = Arraste para redimensionar a prévia · clique duplo para restaurar
peek-open-folder = Abrir pasta
peek-open-with = Abrir com { $app }
peek-other-app = Abrir com outro aplicativo
peek-other-app-tip = Abrir com outro aplicativo…
peek-pause = Pausar
peek-play = Reproduzir
peek-play-muted = Reproduzir (sem som)
peek-position = Posição
peek-today = Hoje, { $time }
peek-yesterday = Ontem, { $time }
peek-date-time = { $weekday } { $date }, { $time }
peek-many-title = { $count ->
    [one] { $count } item selecionado
   *[other] { $count } itens selecionados
}
peek-many-summary = { $kind ->
    [folders] { $folders ->
        [one] { $folders } pasta
       *[other] { $folders } pastas
    }
    [files] { $files ->
        [one] { $files } arquivo
       *[other] { $files } arquivos
    }
    [both] { $folders ->
        [one] { $folders } pasta
       *[other] { $folders } pastas
    }, { $files ->
        [one] { $files } arquivo
       *[other] { $files } arquivos
    }
   *[none] {""}
}
peek-size-files-only = { $size }
    só arquivos
peek-kinds = Tipos
peek-newest = Mais recente
peek-oldest = Mais antigo
peek-selection = Seleção
tip-trash-origin = De: { $folder }
    Excluído: { $date }
drag-copy = { $count ->
    [one] + Copiar { $name }
   *[other] + Copiar { $count } itens
}
drag-move = { $count ->
    [one] Mover { $name }
   *[other] Mover { $count } itens
}

## Zen Mode: the window shows only the files; the toolbar and sidebar slide in from an edge.

zen-hint = Modo Zen · vá até a borda { $toolbar ->
    [left] esquerda
    [right] direita
    [top] superior
   *[bottom] inferior
} para a barra de ferramentas
zen-hint-both = Modo Zen · vá até a borda { $toolbar ->
    [left] esquerda
    [right] direita
    [top] superior
   *[bottom] inferior
} para a barra de ferramentas, a borda { $sidebar ->
    [left] esquerda
    [right] direita
    [top] superior
   *[bottom] inferior
} para a barra lateral
zen-hint-open = { $key } para abrir qualquer pasta
zen-hint-leave = { $key } para sair

## Quick Open (Ctrl+P): jump to a folder by typing part of its name.

spot-hint = Ir para uma pasta…  (ou digite um caminho: / ou ~)
spot-none = Nenhuma pasta correspondente
spot-footer = Up/Down escolher   ·   Enter abrir   ·   Tab completar   ·   Esc fechar
spot-trash = Itens excluídos
spot-recent = Arquivos usados recentemente

## The Network page and Connect to Server. $server is a server's name.

net-not-ready = Conectado, mas a pasta ainda não está disponível.
net-shares-on = Compartilhamentos em { $server }
net-all-servers = Todos os servidores
net-refresh = Atualizar
net-shares = Compartilhamentos
net-no-shares = Este servidor não tem pastas compartilhadas visíveis para você.
net-shared-folder = Pasta compartilhada
net-on-this-network = Nesta rede
net-looking = Procurando servidores…
net-none-found = Nenhum servidor encontrado. Use “Conectar a servidor…” para digitar um endereço.
net-kind-smb = Compartilhamento de arquivos (SMB)
net-kind-sftp = Login remoto (SFTP)
net-connected = Conectado
net-disconnect = Desconectar
net-nothing-connected = Nada conectado ainda.
net-disconnected = Desconectado
net-disconnect-failed = Não foi possível desconectar
net-log-in-to = Entrar em { $server }
net-connect-title = Conectar a servidor
net-needs-login = Este servidor precisa de nome de usuário e senha.
net-address-example = Por exemplo smb://nas.local/share, sftp://server, ftp://host ou dav://host/path
net-address = Endereço do servidor
net-guest = Conectar como convidado (sem senha)
net-user = Nome de usuário
net-domain = Domínio (opcional)
net-password = Senha
net-connect = Conectar
net-bad-address = Comece o endereço com smb://, sftp://, ftp:// ou dav://
net-looking-at = Verificando { $server }…
net-connecting = Conectando a { $server }…
tip-close-esc = Fechar (Esc)

## Filters: show only some files in a folder, by type, name and date.

filters-show = Mostrar os filtros
filters-strip = { $scope } — { $rule }
filters-strip-instead = { $scope } — { $rule } (em vez de { $others })
filters-turn-off = Desativar
filters-turn-off-tip = Desativar este filtro (as configurações são mantidas)
filters-edit = Editar
filters-hidden = { $count ->
    [one] { $count } oculto
   *[other] { $count } ocultos
}
filters-no-folder = Abra uma pasta para filtrá-la.
filters-global = Global
filters-this-folder = Esta pasta
filters-this-folder-below = Esta pasta e subpastas
filters-folder-below = “{ $name }” e subpastas
filters-global-tip = Global: para toda pasta que não tem filtro próprio
filters-this-folder-tip = Esta pasta: só “{ $name }”
filters-below-tip = Esta pasta e subpastas: “{ $name }” e todas as pastas dentro dela
filters-in-use-here = Em uso aqui
filters-in-use = Em uso: { $name }
filters-parent-tip = Um filtro definido numa pasta acima desta; clique para editá-lo
filters-use = Usar estes filtros
filters-on = Ativado
filters-type = Tipo
filters-name = Nome
filters-modified = Modificado
filters-types-note = Só os tipos escolhidos aparecem
filters-contains = Contém
filters-excludes = Exclui
filters-includes = Inclui
filters-excludes-hint = Ocultar nomes com…
filters-contains-hint = Mostrar nomes com…
filters-reset = Redefinir
filters-reset-tip = Remover este filtro
filters-note = Só um filtro é usado por vez. Primeiro vem o filtro da própria pasta, depois um definido numa pasta acima dela, depois o Global.
filter-type-folders = Pastas
filter-type-pictures = Imagens
filter-type-videos = Vídeos
filter-type-audio = Áudio
filter-type-documents = Documentos
filter-type-archives = Compactados
filter-type-text = Código e texto
filter-type-other = Outros
filter-date-any = Qualquer data
filter-date-today = Hoje
filter-date-week = Última semana
filter-date-month = Último mês
filter-date-year = Último ano
filter-date-older = Mais de um ano
filter-name-contains = nome contém “{ $text }”
filter-name-excludes = nome sem “{ $text }”
filter-name-includes = nomes como { $text }
filter-date-summary = { $range ->
    [today] hoje
    [week] última semana
    [month] último mês
    [year] último ano
    [older] mais de um ano
   *[any] qualquer data
}
filter-everything = tudo

## Bulk Rename: renames several items at once, with a preview.

bulk-title = { $count ->
    [one] Renomear { $count } item
   *[other] Renomear { $count } itens
}
bulk-preview = Prévia
bulk-mode-insert = Inserir / sobrescrever
bulk-mode-date = Data / hora
bulk-mode-number = Numeração
bulk-mode-remove = Remover caracteres
bulk-mode-replace = Localizar e substituir
bulk-mode-case = Maiúsculas / minúsculas
bulk-text = Texto
bulk-position = Posição
bulk-mode = Modo
bulk-format = Formato
bulk-date-of = Data de
bulk-start-at = Começar em
bulk-text-between = Texto entre
bulk-number-goes = Colocar o número
bulk-remove = Remover
bulk-starting-at = A partir de
bulk-find = Localizar
bulk-replace-with = Substituir por
bulk-change-to = Mudar para
bulk-apply-to = Aplicar a
bulk-hint-text-to-insert = Texto a inserir
bulk-hint-between = por exemplo “ - ” ou “_”
bulk-hint-text-to-look-for = Texto a procurar
bulk-hint-leave-empty-to-remove-it = Deixe vazio para removê-lo
bulk-start = Início
bulk-end = Fim
bulk-insert = Inserir
bulk-overwrite = Sobrescrever
bulk-last-modified = Última modificação
bulk-now = Agora
bulk-before-the-name = Antes do nome
bulk-after-the-name = Depois do nome
bulk-lowercase = minúsculas
bulk-uppercase = MAIÚSCULAS
bulk-title-case = Iniciais Maiúsculas
bulk-sentence-case = Só a primeira maiúscula
bulk-name = Nome
bulk-extension = Extensão
bulk-name-and-extension = Nome e extensão
bulk-characters-suffix = {" "}caracteres
bulk-from = a partir de
bulk-step = passo
bulk-digits = dígitos
bulk-match-case = Diferenciar maiúsculas
bulk-problems = { $count ->
    [one] { $count } não pode ser renomeado. { $problem }
   *[other] { $count } não podem ser renomeados. { $problem }
}
bulk-changes = { $count } de { $total } serão renomeados
bulk-done = { $count ->
    [one] { $count } item renomeado
   *[other] { $count } itens renomeados
}
bulk-failed-title = Alguns itens não puderam ser renomeados
bulk-problem-empty = Nome vazio
bulk-problem-slash = Nomes não podem conter “/”
bulk-problem-invalid = Nome inválido
bulk-problem-same = Mesmo nome de outro item
bulk-problem-exists = Já existe um arquivo com este nome
bulk-kept-as = { $path }: { $error } (mantido como { $temp })

## Convert and Resize (with ffmpeg).

convert-title = { $count ->
    [one] Converter “{ $name }”
   *[other] Converter { $count } arquivos
}
convert-to = Converter para
convert-quality = Qualidade
media-originals = Originais
media-keep = Manter
convert-replace = Substituir
convert-replace-note = Os originais vão para a Lixeira à medida que cada um é convertido.
convert-note = Salvos ao lado dos originais como .{ $ext }
convert-button = Converter
resize-one = Redimensionar “{ $name }”
resize-many = { $count ->
    [one] Redimensionar { $count } imagem
   *[other] Redimensionar { $count } imagens
}
resize-by = Redimensionar por
resize-percentage = Porcentagem
resize-fit = Caber em
resize-scale = Escala
resize-box = Caixa
resize-overwrite = Sobrescrever
resize-note-replace = As imagens são sobrescritas no lugar
resize-note-copies = As novas cópias levam o tamanho no nome
resize-button = Redimensionar

## The file picker: the Open and Save window Rivet Files shows for other apps.

picker-name = Nome
picker-all-files = Todos os arquivos
picker-open-folder = Abrir pasta
picker-use-name = Usar este nome
picker-choose-files = Escolha um ou mais arquivos
picker-choose-file = Escolha um arquivo
picker-files-selected = { $count ->
    [one] { $count } arquivo selecionado
   *[other] { $count } arquivos selecionados
}
picker-save-into = { $count ->
    [one] Salvar { $count } arquivo em “{ $folder }”
   *[other] Salvar { $count } arquivos em “{ $folder }”
}
picker-folder = Pasta: { $folder }
picker-replace-one = Substituir “{ $name }”?
picker-replace-one-body = Já existe um arquivo com este nome aqui. Substituí-lo sobrescreve o conteúdo dele.
picker-replace-many = Substituir { $count } arquivos?
picker-replace-many-body = { $names } e outros já existem aqui. Substituí-los sobrescreve o conteúdo deles.
picker-replace = Substituir
picker-select = Selecionar
picker-save = Salvar
picker-title-folder = Selecionar uma pasta
picker-title-open-files = Abrir arquivos
picker-title-open-file = Abrir arquivo
picker-title-save-file = Salvar arquivo
picker-title-save-files = Salvar arquivos
column-no-permission = Sem permissão
column-unreadable = Não pode ser lido

## Toolbar buttons, as the toolbar editor in Preferences names them.

tool-item-back = Voltar
tool-item-forward = Avançar
tool-item-up = Pasta acima
tool-item-reload = Recarregar
tool-item-home = Pasta pessoal
tool-item-computer = Sistema de arquivos
tool-item-editlocation = Digitar um local
tool-item-pathbar = Barra de local
tool-item-search = Pesquisar
tool-item-viewicons = Visualização em ícones
tool-item-viewlist = Visualização em lista
tool-item-viewcompact = Visualização compacta
tool-item-viewcolumns = Visualização em colunas
tool-item-newfolder = Nova pasta
tool-item-newtab = Nova aba
tool-item-terminal = Abrir no terminal
tool-item-showhidden = Mostrar arquivos ocultos
tool-item-trash = Lixeira
tool-item-properties = Propriedades
tool-item-bookmark = Adicionar esta pasta aos favoritos
tool-item-sidebar = Mostrar/ocultar barra lateral
tool-item-peek = Mostrar/ocultar painel Peek
tool-item-filters = Filtros
tool-item-separator = Espaço
tool-item-flexspace = Espaço flexível
tool-item-menu = Menu (quando a barra de menus está oculta)
icon-color-primary = Primária
icon-color-secondary = Secundária
icon-color-tertiary = Terciária

## What a running action is doing, in the status bar: "Copying “photo.jpg”…".

op-copy = Copiando
op-move = Movendo
op-trash = Movendo para a Lixeira
op-delete = Excluindo
op-restore = Restaurando
op-emptytrash = Esvaziando a Lixeira
op-compress = Compactando
op-extract = Extraindo
op-convert = Convertendo
op-resize = Redimensionando
op-error-copy-into-itself = Não é possível copiar uma pasta para dentro dela mesma
op-error-move-into-itself = Não é possível mover uma pasta para dentro dela mesma
op-error-cancelled = Cancelado
op-error-no-restore-info = Sem informações de restauração
copy-suffix = {" "}(cópia)
copy-suffix-n = {" "}(cópia { $n })

## Errors from connecting to network places.

net-error-no-gio = O gio não está disponível: { $error }
net-error-network-timeout = A rede não respondeu a tempo.
net-share-on = { $share } em { $server }
net-error-login-loop = O servidor continua pedindo login. Verifique o nome de usuário e a senha.
net-error-connect = Não foi possível conectar.
net-error-server-timeout = O servidor não respondeu a tempo.
net-error-disconnect = Não foi possível desconectar (algo ainda está usando?)

## Making Rivet Files the file picker (Preferences, System).

picker-unavailable-flatpak = Não disponível dentro do Flatpak
picker-unavailable-system = O sistema define onde ficam os portais
picker-error-path = O caminho do Rivet tem um espaço ou aspas, e o barramento de sessão não consegue iniciá-lo. Vincule o comando do terminal (Preferências → Sistema) ou mova o Rivet para um caminho mais simples.
picker-error-link = { $path } é um link; defina o seletor de arquivos onde esse arquivo é gerado
convert-mp3-sound-only = MP3 (só som)
media-error-start = Não foi possível iniciar o ffmpeg: { $error }
media-error-trash = Convertido, mas não foi possível mover o original para a Lixeira: { $error }
media-error-picture = Não é uma imagem legível: { $error }
vice-not-installed = O Rivet Vice não está instalado
vice-error-start = Não foi possível iniciar o Rivet Vice: { $error }

## Tabs and folders.

tab-search = Pesquisa: { $query }
folder-error-permission = Você não tem permissão para ver esta pasta.
folder-error-gone = Esta pasta não existe mais.
folder-error-other = Não foi possível abrir esta pasta: { $error }

## Adding Rivet Files to the desktop (Preferences, System).

desktop-error-no-exe = Não foi possível encontrar o local deste programa.
desktop-error-default = Não foi possível atualizar a lista de aplicativos padrão.
desktop-error-real-file = { $path } é um arquivo de programa de verdade (provavelmente de um pacote), então foi deixado como está.
desktop-error-real-file-short = Esse é um arquivo de programa de verdade, então foi deixado como está.
desktop-linked = O comando rivet-files agora abre esta versão ({ $path }).
desktop-linked-everyone = O comando rivet-files agora abre esta versão para todos ({ $path }).
desktop-error-password-command = A solicitação de senha foi cancelada ou não está disponível. Você pode executar isto num terminal (já está na sua área de transferência):

    { $command }
desktop-error-password = A solicitação de senha foi cancelada ou não está disponível.
desktop-dev-launcher = uma entrada no lançador
desktop-dev-picker = o seletor de arquivos

## AI Tools in Preferences: what AI assistants can do in Rivet Files. Each tool's name, then a line about it.

tool-list = Listar uma pasta
tool-list-about = O que há numa pasta, pastas primeiro: o nome de cada entrada, o tipo (pasta, arquivo ou link), o tamanho em bytes, quando mudou pela última vez e o tipo de arquivo.
tool-move = Mover ou renomear
tool-move-about = Move um arquivo ou pasta para outra pasta, ou para um novo caminho, o que o renomeia.
tool-copy = Copiar
tool-copy-about = Copia um arquivo, ou uma pasta com tudo o que há nela, para outra pasta ou para um novo caminho.
tool-trash = Mover para a Lixeira
tool-trash-about = Move um arquivo ou pasta para a Lixeira, de onde a pessoa pode restaurá-lo pelo Rivet Files ou outro gerenciador de arquivos.
tool-open_with = Abrir com um app
tool-open_with-about = Lista os apps que podem abrir um arquivo, o padrão primeiro, com seus ids. Com um app indicado, abre o arquivo nele.

## The command line: rivet-files --help, and messages it prints. Keep option names (--home), the command name and MODE, FOLDER, FILE, SECS, DIR as they are.

cli-help = Rivet Files { $version }: o gerenciador de arquivos que seus amigos vão querer

    Usage: rivet-files [OPTIONS] [FOLDER]
           rivet-files mcp

    Sem FOLDER, o Rivet abre o último lugar onde você esteve. Um caminho, ~ ou uma URL file:// abre essa pasta.
    `rivet-files mcp` dá a assistentes de IA ferramentas para listar, mover, copiar, enviar à Lixeira e abrir
    arquivos, pela entrada e saída padrão (MCP), sem janela. Para abrir uma pasta chamada mcp, use rivet-files ./mcp.
cli-options = Opções:
cli-opt-help = Mostrar esta ajuda e sair
cli-opt-version = Mostrar a versão e sair
cli-opt-home = Abrir a pasta pessoal
cli-opt-view = Iniciar na visualização icons, list, compact or columns
cli-opt-tree = Mostrar a barra lateral como árvore de pastas
cli-opt-hide-menubar = Iniciar com a barra de menus oculta
cli-opt-decorations = Usar a barra de título da área de trabalho
cli-opt-no-decorations = Usar a barra de título do próprio Rivet
cli-opt-csd = O mesmo que --no-decorations
cli-opt-screenshot = Salvar uma imagem da janela e sair
    (--screenshot=FILE.png também funciona)
cli-opt-measure = Abrir uma janela e sair após SECS segundos (padrão 15)
cli-opt-bench = Medir o tempo de leitura de pastas sem janela, depois sair
cli-opt-export-icons = Gravar os ícones do logo e sair (padrão: data/icons)
cli-opt-install-desktop-entry = Adicionar o Rivet ao lançador de apps e sair
cli-opt-file-picker = Tornar o Rivet o seletor de arquivos dos outros apps, deixar de ser, ou mostrar qual é
cli-opt-portal = Executar o serviço do seletor de arquivos (o barramento de sessão o inicia)
cli-opt-pick = Mostrar uma janela de seleção para um pedido lido do stdin
cli-picker-on = O Rivet agora é o seletor de arquivos.
cli-picker-off = O Rivet não é mais o seletor de arquivos.
cli-picker-status = Seletor de arquivos: { $app }
cli-picker-status-other = Seletor de arquivos: outro app
cli-picker-status-unavailable = Seletor de arquivos: indisponível ({ $why })
cli-picker-unknown = Opção desconhecida “{ $choice }”: use on, off ou status
cli-installed = { $path } instalado
cli-install-failed = Não foi possível instalar a entrada da área de trabalho: { $error }

## Keyboard actions: menu items and rows on the Keyboard page.

action-new_folder = Criar nova pasta
action-new_document = Criar novo documento
action-preview = Prévia
action-open_in_terminal = Abrir no terminal
action-add_bookmark = Adicionar aos favoritos
action-copy_location = Copiar local
action-rename = Renomear…
action-view_icons = Ícones
action-view_list = Lista
action-view_compact = Compacta
action-view_columns = Colunas
action-hidden_files = Mostrar arquivos ocultos
action-peek = Peek
action-status_bar = Barra de status
action-split_view = Visualização dividida
action-next_pane = Outro painel
action-terminal_mode = Modo terminal
action-filters = Filtros
action-home = Pasta pessoal
action-location = Local…
action-find = Pesquisar arquivos…

## Keyboard page: groups, and keys that can't be changed.

group-vim-keys = Teclas do Vim
key-step-through-the-preview = Percorrer a prévia
key-copy-cut-paste = Copiar / recortar / colar
key-clear-the-selection = Limpar a seleção
key-move-between-items = Mover entre os itens
key-extend-the-selection = Estender a seleção
key-first-last-item = Primeiro / último item
key-open = Abrir
key-complete-the-suggested-folder = Completar a pasta sugerida
key-search-subfolders-too-from-the-search-box = Pesquisar também nas subpastas, a partir da caixa de pesquisa
key-go-to-a-tab = Ir para uma aba
key-open-the-menus-on-the-panel = Abrir os menus no painel
key-move-down-up = Descer / subir
key-left-right-in-the-list-parent-open = Esquerda / direita (na lista: pasta acima / abrir)
key-parent-folder-open = Pasta acima / abrir
key-counts-move-5-go-to-item-10 = Contagens: mover 5, ir ao item 10
key-visual-select-as-you-move-esc-ends = Visual: seleciona enquanto você se move (Esc termina)
key-copy = Copiar
key-cut = Recortar
key-paste = Colar
key-rename = Renomear
key-move-to-trash = Mover para a Lixeira
key-hidden-files = Arquivos ocultos
key-back-forward = Voltar / avançar
key-search-this-folder = Pesquisar nesta pasta
key-quick-actions = Ações rápidas
key-home = Pasta pessoal
keys-arrows = Setas
keys-alt-1-to-alt-9 = Alt+1 a Alt+9
keys-d-d-or-x = d d ou x
keys-or-z-h = . ou z h
error-some-items-title = Alguns itens não puderam ser processados
