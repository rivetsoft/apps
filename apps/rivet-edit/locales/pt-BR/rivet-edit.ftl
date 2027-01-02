# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-edit --help, and what it prints. Keep the commands, their options
## and FOLDER, FILE as they are.

help-title = Rivet Edit: um editor de código com árvore de arquivos, abertura rápida e cores de sintaxe
help-usage = Uso:
help-open =
    Abre a janela: FOLDER como espaço de trabalho, os FILEs em abas
    (sem nada, a última pasta)
help-new-window = Uma janela vazia (não a última pasta)
help-desktop-entry = Adiciona o Rivet Edit ao lançador de apps (para este usuário)
help-shell-plugin = Roda como o plugin Edit do Rivet Shell (o shell inicia isso)
help-mcp =
    Oferece arquivos de texto a assistentes de IA como ferramentas, pela
    entrada e saída padrão (MCP), sem janela
help-help = Esta ajuda
help-version = A versão
help-keys = Na janela: Ctrl+P vai a um arquivo, Shift+Ctrl+P executa um comando, Ctrl+O abre uma pasta.
cli-added = { $path } adicionado
cli-window-failed = rivet-edit: não foi possível abrir a janela: { $error }
desktop-dev-launcher = uma entrada do lançador
error-no-program = não foi possível encontrar este programa: { $error }
error-settings = não foi possível salvar as configurações: { $error }
error-write = não foi possível gravar { $path }: { $error }

## Keyboard actions: their names in the menus, the command list and the Keyboard page.
## Buttons and menu items are Title Case in English; … means the action asks for more first.

action-new_file = Novo arquivo
action-open_folder = Abrir pasta…
action-open_in_new_window = Abrir em nova janela…
action-open_file = Abrir arquivo…
action-save_as = Salvar como…
action-search_folder = Pesquisar na pasta
action-add_next_match = Adicionar próxima ocorrência
action-every_match = Selecionar todas as ocorrências
action-cursor_above = Adicionar cursor acima
action-cursor_below = Adicionar cursor abaixo
action-move_lines_up = Mover linhas para cima
action-move_lines_down = Mover linhas para baixo
action-copy_lines_up = Copiar linhas para cima
action-copy_lines_down = Copiar linhas para baixo
action-delete_lines = Excluir linhas
action-select_line = Selecionar linha
action-expand_selection = Expandir seleção
action-shrink_selection = Reduzir seleção
action-comment = Comentar
action-indent = Indentar
action-outdent = Remover indentação
action-line_below = Nova linha abaixo
action-line_above = Nova linha acima
action-suggestions = Sugestões
action-go_to_definition = Ir para a definição
action-find_references = Encontrar referências
action-rename_symbol = Renomear símbolo…
action-format_document = Formatar documento
action-quick_fix = Correção rápida…
action-word_wrap = Quebra de linha
action-line_numbers = Números de linha
action-status_bar = Barra de status
action-zoom_in = Código maior
action-zoom_out = Código menor
action-zoom_reset = Tamanho de código normal
action-fold = Recolher
action-unfold = Expandir
action-fold_all = Recolher tudo
action-unfold_all = Expandir tudo
action-quick_open = Ir para um arquivo…
action-go_to_line = Ir para a linha…
action-tab_1 = Ir para a aba 1
action-tab_2 = Ir para a aba 2
action-tab_3 = Ir para a aba 3
action-tab_4 = Ir para a aba 4
action-tab_5 = Ir para a aba 5
action-tab_6 = Ir para a aba 6
action-tab_7 = Ir para a aba 7
action-tab_8 = Ir para a aba 8
action-tab_9 = Ir para a aba 9
action-show_git = Mostrar Git
action-commit = Fazer commit
action-stage_file = Preparar este arquivo
action-unstage_file = Tirar este arquivo da preparação
action-next_change = Próxima alteração
action-previous_change = Alteração anterior
action-show_change = Mostrar alteração
action-switch_branch = Trocar de branch…
action-fetch = Fetch
action-pull = Pull
action-push = Push
action-publish_branch = Publicar branch
action-about = Sobre o Rivet Edit
action-toggle_terminal = Terminal
action-new_terminal = Novo terminal
action-close_terminal = Fechar terminal
action-terminal_copy = Copiar
action-terminal_paste = Colar

## The Keyboard page's groups, and the rows on it that can't change.

group-find = Localizar
group-cursors-and-lines = Cursores e linhas
group-code = Código
group-git = Git
group-terminal = Terminal
group-vim-keys-when-on = Teclas do Vim (quando ativadas)
key-another-cursor = Outro cursor
keys-alt-click = Alt+clique
key-back-to-one-cursor = Voltar a um cursor
key-delete-to-the-line-s-start-end = Excluir até o início / fim da linha
key-go-to-the-definition-of-the-word-you-click = Ir para a definição da palavra clicada
keys-ctrl-click = Ctrl+clique
key-commit-in-the-message = Fazer commit, na mensagem
key-insert-append-new-line = Inserir / acrescentar / nova linha
key-back-to-normal = Voltar ao Normal
keys-esc-or-ctrl = Esc  ou  Ctrl+[
key-move = Mover
key-to-a-character = Até um caractere
key-delete-change-copy = Excluir / alterar / copiar
keys-d-c-y-a-motion-or-dd-cc-yy = d c y + um movimento, ou dd cc yy
key-inside-around = Dentro / ao redor
key-put-undo-redo = Colar / desfazer / refazer
key-half-a-page-down-up = Meia página para baixo / cima
key-repeat-the-last-change = Repetir a última alteração
key-select = Selecionar
key-fold-unfold-toggle = Recolher, expandir, alternar
key-fold-all-unfold-all = Recolher tudo, expandir tudo
key-search = Pesquisar
key-definition-references-what-it-is = Definição, referências, o que é
key-save-close-a-line = Salvar, fechar, uma linha
key-replace = Substituir

## The menus. Buttons and menu items are Title Case in English.

menu-file = Arquivo
menu-open-recent = Abrir recentes
menu-nothing-yet = Nada ainda
menu-edit = Editar
menu-view = Exibir
menu-go = Ir
menu-git = Git
menu-help = Ajuda

## The window: toolbar, sidebar, tabs and the status bar.

drop-to-open = Solte para abrir
toolbar-menu = Menu
toolbar-sidebar = Barra lateral
goto-file-in = Ir para um arquivo em { $workspace }…
goto-file = Ir para um arquivo…
side-files = Arquivos
side-search = Pesquisar
side-git = Git
side-git-changed = { $count ->
    [one] Git, { $count } alterado
   *[other] Git, { $count } alterados
}
side-listing = Listando arquivos…
side-files-cut = Mostrando os primeiros { $count } arquivos
side-space-below = Espaço abaixo dos arquivos
side-file-tip = Clique para pré-visualizar · clique duplo ou Ctrl+clique para manter aberto
tab-not-saved = Ainda não salvo
tab-preview = Uma pré-visualização: clique duplo para mantê-la aberta
editor-name = Editor
git-changed-lines = Linhas alteradas
status-branch = Branch do Git { $branch }
status-branch-tip = Branch atual do Git. Clique para trocar.
status-problems-tip = Passe o ponteiro sobre um sublinhado ondulado para ler o problema
status-lang-detected = Detectado pelo arquivo. Clique para mudar.
status-lang-set = Escolhido por você. Clique para mudar.
status-indent-tip = Indentação deste arquivo. Clique para mudar.
status-line-col = Lin { $line }, Col { $col }
status-cursors = { $count } cursores
status-cursors-tip = Esc volta a um cursor

## The start page, when no file is open.

start-go-to-file = Ir para um arquivo
start-open-folder = Abrir uma pasta
start-open-another-folder = Abrir outra pasta
start-open-file = Abrir um arquivo
start-new-file = Novo arquivo
start-run-command = Executar um comando
start-preferences = Preferências
start-workspace = { $count ->
    [one] { $workspace } · { $count } arquivo
   *[other] { $workspace } · { $count } arquivos
}
start-line = Um editor de código leve

## Questions before something happens.

ask-save-title = Salvar as alterações em { $name }?
ask-save-line = Suas alterações serão perdidas se você não salvá-las.
ask-save = Salvar
ask-dont-save = Não salvar
ask-cancel = Cancelar
ask-quit-title = Sair com alterações não salvas?
ask-save-all = Salvar tudo
ask-quit-anyway = Sair mesmo assim
ask-close-terminal-title = Fechar este terminal enquanto { $what } está em execução?
ask-close-terminal-line = Ele será encerrado.
ask-quit-running-title = Sair enquanto { $what } está em execução?
ask-quit-running-line = Tudo que está em execução no terminal será encerrado.
ask-replace-title = { $files ->
    [one] { $matches ->
        [one] Substituir { $matches } ocorrência em { $files } arquivo?
       *[other] Substituir { $matches } ocorrências em { $files } arquivo?
    }
   *[other] Substituir { $matches } ocorrências em { $files } arquivos?
}
ask-replace = Substituir
ask-replace-line = Os arquivos abertos mudam nas suas abas; os outros são salvos agora.
ask-new-file = Novo arquivo
ask-create = Criar
ask-new-file-line = Em { $folder }. Um caminho como src/new.rs também cria as pastas.
ask-new-folder = Nova pasta
ask-new-folder-line = Em { $folder }. Digite a/b para criar as duas.
ask-folder-name = Nome da pasta
ask-rename = Renomear
ask-rename-line = Um novo nome para { $path }. As abas abertas nele continuam funcionando.
ask-new-name = Novo nome
ask-rename-symbol-title = Renomear { $name }
ask-rename-symbol-line = Cada uso que o servidor de linguagem encontrar muda, depois que você os vir.
ask-edits = { $files ->
    [one] { $changes ->
        [one] { $changes } alteração em { $files } arquivo.
       *[other] { $changes } alterações em { $files } arquivo.
    }
   *[other] { $changes } alterações em { $files } arquivos.
}
ask-edits-opening = { $count ->
    [one] { $count } deles abre em uma nova aba, sem salvar.
   *[other] { $count } deles abrem em novas abas, sem salvar.
}
ask-discard-one-title = Descartar as alterações em { $name }?
ask-discard-one-line = Ele volta à versão preparada. Isso não pode ser desfeito.
ask-discard-changes = Descartar alterações
ask-delete-untracked-title = Excluir { $name }?
ask-delete-untracked-line = O Git ainda não o rastreia, então não dá para recuperá-lo.
ask-delete-file = Excluir arquivo
ask-discard-many-title = Descartar as alterações em { $count } arquivos?
ask-discard-many-line = Eles voltam às versões preparadas. Isso não pode ser desfeito.
ask-discard-mixed-line = { $untracked ->
    [one] { $tracked } voltam às versões preparadas e { $untracked } arquivo novo é excluído.
   *[other] { $tracked } voltam às versões preparadas e { $untracked } arquivos novos são excluídos.
}
ask-discard-all = Descartar tudo
ask-trash-title = Mover { $name } para a lixeira?
ask-trash-folder-line = A pasta e tudo o que há nela. Você pode restaurá-la da lixeira.
ask-trash-file-line = Você pode restaurá-lo da lixeira. A aba dele fecha, a menos que tenha alterações não salvas.
ask-trash = Mover para a lixeira
msg-make-failed = Não foi possível criar { $path }: { $error }

## Messages at the bottom of the window, and the file chooser's titles.

untitled = Sem título
sync-sample = as configurações deste app
chooser-open-file = Abrir arquivo
chooser-open-folder = Abrir pasta
chooser-open-folder-new-window = Abrir pasta em nova janela
chooser-save-as = Salvar como
msg-no-folder = Não existe a pasta { $path }
msg-open-failed = Não foi possível abrir { $path }: { $error }
msg-saved = { $name } salvo
msg-save-failed = Não foi possível salvar { $path }: { $error }
msg-window-failed = Não foi possível abrir uma janela: { $error }
msg-changed-on-disk = { $name } mudou no disco. Salvar aqui vai sobrescrever essa alteração.

## The language server: the program that knows a language (rust-analyzer, pyright…) and gives
## suggestions, errors, renames and fixes. $lang is a language's name, $server a program's.

lsp-rename-needs-server = Para renomear, este arquivo precisa de um servidor de linguagem
lsp-cant-rename = O servidor de linguagem de { $lang } não consegue renomear
lsp-cursor-on-name = Primeiro coloque o cursor sobre um nome
lsp-format-needs-server = Para formatar, este arquivo precisa de um servidor de linguagem ou de um plugin formatador
plugin-format-no-text = O formatador não devolveu texto
plugin-format-file-changed = O arquivo mudou durante a formatação. Tente de novo.
plugin-format-already = Já formatado
plugin-format-done = Formatado
plugin-format-saved-without = Salvo sem formatar. { $reason }
lsp-cant-format = O servidor de linguagem de { $lang } não consegue formatar
lsp-fix-needs-server = Correções rápidas precisam de um servidor de linguagem para este arquivo
lsp-no-fixes = O servidor de linguagem de { $lang } não tem correções rápidas
lsp-fix-no-changes = { $fix } não tem nada a mudar
lsp-failed = O servidor de linguagem não conseguiu fazer isso
lsp-failed-said = O servidor de linguagem não conseguiu fazer isso: { $said }
lsp-nothing-to-rename = Nada a renomear para { $name }
ask-rename-symbol-confirm = Renomear { $old } para { $new }?
lsp-changed-formatting = O arquivo mudou durante a formatação. Tente de novo.
lsp-already-formatted = Já formatado
lsp-formatted = Formatado
lsp-no-fixes-here = Nenhuma correção rápida aqui
lsp-changed-meantime = O arquivo mudou nesse meio-tempo. Tente de novo.
lsp-changed-files = { $count } arquivos alterados. Salve-os para manter as alterações.
lsp-ready = { $server } fornece as sugestões e os erros
lsp-starting = { $server } está iniciando
lsp-none = Nenhum servidor de linguagem
lsp-failed-why = { $why }. As sugestões vêm das próprias palavras do arquivo.
lsp-install = Para sugestões e erros em { $lang }, instale { $server }. Até lá, as sugestões vêm das próprias palavras do arquivo.
sig-count = { $at } de { $count }
diag-errors = { $count ->
    [one] { $count } erro
   *[other] { $count } erros
}
diag-warnings = { $count ->
    [one] { $count } aviso
   *[other] { $count } avisos
}

## The code's right-click menu, and going to definitions and uses.

context-show-what = Mostrar o que é
context-cut = Recortar
context-copy = Copiar
context-paste = Colar
context-select-all = Selecionar tudo
context-search-folder-for = Pesquisar “{ $words }” na pasta
context-search-folder = Pesquisar na pasta
msg-nothing-to-paste = Nada para colar
nav-definitions = Definições de { $name }
nav-no-definition = Nenhuma definição encontrada para { $name }
nav-uses = Usos de { $name }
nav-nothing-found = Nada encontrado para { $name }
nav-looking = Procurando { $name }…
nav-looking-uses = Procurando usos de { $name }…
nav-no-server-searching = Sem servidor de linguagem: procurando { $name } na pasta
nav-nowhere-back = Não há para onde voltar
nav-nowhere-forward = Não há para onde avançar
nav-looking-folder = Procurando { $name } na pasta…
nav-no-server = Nenhum servidor de linguagem a quem perguntar
nav-nothing-here = Nada para mostrar aqui
fold-fold = Recolher
fold-unfold = Expandir

## Find in the file (Ctrl+F) and Search in the folder (the sidebar's Search tab).

find-hint = Localizar
find-replace = Substituir
find-previous = Anterior (Shift+Enter)
find-previous-keys = Anterior (Shift+Enter, { $keys })
find-next = Próximo (Enter)
find-next-keys = Próximo (Enter, { $keys })
find-match-case = Diferenciar maiúsculas
find-whole-words = Palavras inteiras
find-regex = Expressão regular
find-not-valid = Inválida
find-no-results = Nenhum resultado
find-at = { $at } de { $count }
find-found = { $count } encontrados
find-close = Fechar (Esc)
find-replace-one-tip = Substituir esta e ir para a próxima (Enter)
find-replace-all = Substituir tudo
find-replaced = { $count } substituídos
search-replace-in-files = Substituir nos arquivos
search-hint = Pesquisar
search-in-folder = Em { $folder }/
search-every-folder = Pesquisar em todas as pastas
search-every-folder-tip = Pesquisar em todas as pastas
search-searching = Pesquisando…
search-type = Digite para pesquisar em todos os arquivos da pasta
search-open-folder = Abra uma pasta para pesquisar nela
search-summary = { $more ->
    [1] { $files ->
        [one] { $count }+ resultados em { $files } arquivo
       *[other] { $count }+ resultados em { $files } arquivos
    }
   *[0] { $count ->
        [one] { $count } resultado em { $files } arquivo
       *[other] { $files ->
            [one] { $count } resultados em { $files } arquivo
           *[other] { $count } resultados em { $files } arquivos
        }
    }
}
search-hit = Linha { $line }: { $text }
search-replaced-failed = { $count } substituídos; não foi possível alterar { $files }

## The file tree's right-click menu.

tree-open = Abrir
tree-new-file = Novo arquivo…
tree-new-folder = Nova pasta…
tree-rename = Renomear…
tree-trash = Mover para a lixeira…
tree-copy-path = Copiar caminho
tree-copy-relative-path = Copiar caminho relativo
tree-search-here = Pesquisar nesta pasta
tree-open-in-files = Abrir no gerenciador de arquivos
tree-show-in-files = Mostrar no gerenciador de arquivos
tree-terminal = Abrir terminal aqui
terminal-hide = Ocultar terminal
terminal-a-program = um programa
tree-new-window = Abrir em nova janela
tree-collapse-all = Recolher todas as pastas
tree-reload = Recarregar arquivos
tree-would-copy = Copiaria { $path }
tree-would-open = Abriria { $path }
tree-would-open-workspace = Abriria o espaço de trabalho
tree-files-failed = Não foi possível abrir o gerenciador de arquivos: { $error }
tree-copied = { $text } copiado
tree-no-slash = Um nome não pode ter / nele
tree-taken = Já existe um { $name } aí
tree-renamed = Renomeado para { $name }
tree-rename-failed = Não foi possível renomear: { $error }
tree-trashed = { $name } movido para a lixeira
tree-trashed-kept = { $name } movido para a lixeira. Abas com alterações não salvas continuam abertas.
tree-trash-failed = Não foi possível mover para a lixeira: { $error }

## Vim keys, when they're on. Normal, Insert and the keys (i, v, V, :, d, w…) are Vim's own:
## keep the keys as they are.

vim-tip = Teclas do Vim: Esc para Normal, i para Insert, v ou V para selecionar, : para comandos
vim-cmd-hint = Enter executa · Esc cancela
vim-search-hint = Enter pesquisa · Esc cancela
vim-wait-count = um número: agora um movimento ou comando
vim-wait-delete = excluir: um movimento (w, $, j…), iw, i( …, ou d para a linha
vim-wait-change = alterar: um movimento, iw, i" …, ou c para a linha
vim-wait-copy = copiar: um movimento, iw, i( …, ou y para a linha
vim-wait-indent = indentar: um movimento, ou > para a linha
vim-wait-outdent = remover indentação: um movimento, ou < para a linha
vim-wait-inside = dentro: w, ", ', (, {"{"}, [, <
vim-wait-around = ao redor: w, ", ', (, {"{"}, [, <
vim-wait-g = g: g para o início, J para juntar sem espaço
vim-wait-find = até o próximo caractere que você digitar
vim-wait-replace = substituir pelo caractere que você digitar
vim-wait-z = z: z para trazer a linha à vista
vim-wait-find-to = até o caractere que você digitar
vim-wait-cancel = Esc cancela

## Git, in the status bar while it works, then what it did. $name is a file's name.

git-doing-init = Criando um repositório…
git-doing-stage = Preparando…
git-doing-unstage = Tirando da preparação…
git-doing-discard = Descartando alterações…
git-doing-commit = Fazendo commit…
git-doing-undo-commit = Desfazendo o último commit…
git-doing-switch = Trocando de branch…
git-doing-fetch = Fazendo fetch…
git-doing-pull = Fazendo pull…
git-doing-push = Fazendo push…
git-doing-sync = Sincronizando…
git-did-init = Repositório Git criado
git-did-stage = { $name } preparado
git-did-stage-files = { $count } arquivos preparados
git-did-unstage = { $name } tirado da preparação
git-did-unstage-files = { $count } arquivos tirados da preparação
git-did-stage-all = Todas as alterações preparadas
git-did-unstage-all = Tudo tirado da preparação
git-did-discard = Alterações em { $name } descartadas
git-did-discard-files = Alterações em { $count } arquivos descartadas
git-did-amend = Último commit corrigido: { $message }
git-did-commit = Commit feito: { $message }
git-did-undo-commit = Último commit desfeito. As alterações dele estão preparadas.
git-did-switch = Em { $branch }
git-did-create-branch = Branch { $branch } criado e ativo
git-did-fetch = Fetch feito
git-did-pull = Pull feito
git-did-push = Push feito
git-did-sync = Sincronizado

## The Git panel in the sidebar.

git-list-conflicts = ALTERAÇÕES DE MERGE
git-list-staged = ALTERAÇÕES PREPARADAS
git-list-changes = ALTERAÇÕES
git-looking = Procurando um repositório…
git-no-repo = Esta pasta ainda não é um repositório Git.
git-init = Inicializar repositório
git-init-tip = Executa git init nesta pasta
git-reading = Lendo o status…
git-branch-tip = Em { $branch }, acompanhando { $upstream }. Clique para trocar de branch.
git-branch-tip-local = Em { $branch }, ainda não enviado a um remoto. Clique para trocar de branch.
git-working = Trabalhando…
git-publish-tip = Publicar: enviar este branch para o remoto
git-sync-tip = Sincronizar: { $behind ->
        [0] pull
       *[other] pull { $behind }
    }, depois { $ahead ->
        [0] push
       *[other] push { $ahead }
    }
git-more = Mais comandos do Git
git-fetch = Fetch
git-pull = Pull
git-push = Push
git-publish = Publicar branch
git-switch-branch = Trocar de branch…
git-stage-all-changes = Preparar todas as alterações
git-unstage-all = Tirar tudo da preparação
git-discard-all-changes = Descartar todas as alterações…
git-amend = Corrigir o último commit
git-undo-commit = Desfazer o último commit
git-message-amend = Mensagem (deixe vazia para manter a anterior)
git-message = Mensagem (Ctrl+Enter para fazer commit em { $branch })
git-commit = Fazer commit
git-commit-all = Commit de tudo
git-resolve-first = Resolva primeiro os conflitos de merge
git-commit-all-tip = Nada está preparado, então isso prepara todas as alterações e depois faz o commit
git-commit-tip = Faz commit do que está preparado (Ctrl+Enter na mensagem)
git-no-changes = Nenhuma alteração.
git-unstage-all-tip = Tirar tudo da preparação
git-stage-all-tip = Preparar todas as alterações
git-discard-all-tip = Descartar todas as alterações…
git-resolve-all-tip = Marcar tudo como resolvido (prepara)
git-renamed-from = { $change } (de { $from })
git-unstage = Tirar da preparação
git-stage = Preparar
git-resolve-tip = Marcar como resolvido (prepara)
git-delete-untracked-tip = Excluir este arquivo não rastreado…
git-discard-tip = Descartar alterações…
git-open-file = Abrir arquivo
git-delete-file = Excluir arquivo…
git-discard-changes = Descartar alterações…
git-and-more = e mais { $count }
git-is-deleted = { $path } foi excluído
git-nothing-to-commit = Não há nada para o commit
git-write-message = Escreva primeiro uma mensagem para o commit
git-not-repo = Esta pasta não é um repositório Git
git-not-in-repo = Este arquivo não está no repositório Git da pasta
git-staged-saved = O arquivo salvo foi preparado. Edições não salvas não estão incluídas.
git-no-changes-file = Nenhuma alteração neste arquivo
git-next-change = Próxima alteração
git-previous-change = Alteração anterior

## The change peek: one change in the gutter, opened to compare it with the staged lines.

git-hunk-added = { $count ->
        [one] { $count } linha nova
       *[other] { $count } linhas novas
    }
git-hunk-deleted = { $count ->
        [one] { $count } linha excluída
       *[other] { $count } linhas excluídas
    }
git-hunk-changed = { $count ->
        [one] { $count } linha alterada
       *[other] { $count } linhas alteradas
    }
git-hunk-at = Alteração { $at } de { $count }
git-hunk-since-staged = { $what }, desde a preparação
git-revert = Reverter
git-revert-tip = Restaura as linhas preparadas. Ctrl+Z desfaz isso.
git-stage-hunk-tip = Prepara só esta alteração
git-did-stage-hunk = Alteração preparada

## Preferences. The pages' names beside Appearance, AI Tools, Keyboard and About, which come
## from rivet-look.

page-editor = Editor
page-window = Janela
page-appearance-about = Claro ou escuro, a cor de destaque, o tamanho do texto e os ícones
page-editor-about = Como o código aparece, e como a digitação e a indentação funcionam
page-window-about = O que a janela mostra, e suas pastas recentes
page-cloud-about = Seu Burrow, e o que sincroniza com ele
page-tools-about = O que assistentes de IA podem usar, e quando perguntam
page-plugins = Plugins
page-plugins-about = O que os plugins adicionam ao Rivet Edit e quais estão ativados
page-keyboard-about = As teclas e o que elas fazem
about-line = Um editor de código leve para pastas e arquivos.
prefs-icons = Ícones
prefs-icon-theme = Tema de ícones
prefs-icons-rivet = Os do Rivet
prefs-icons-desktop = Tema de ícones da área de trabalho
prefs-file-icons = Arquivos e pastas
prefs-file-icons-typed = Por tipo, em cores
prefs-file-icons-theme = Do tema de ícones
prefs-file-icons-hint = Por tipo dá a cada tipo de arquivo seu próprio ícone colorido, puxado para a sua cor de destaque.
prefs-color-theme = Tema de cores
prefs-code-colors = Cores do código
prefs-code-colors-follow = Seguir as cores do app
prefs-code-colors-hint = Muda só o código, não as abas nem a barra lateral.
prefs-text = Texto
prefs-font = Fonte
prefs-font-system = Do sistema ({ $font })
prefs-size = Tamanho
prefs-line-height = Altura da linha
prefs-line-height-tip = 1,00× é o espaçamento da própria fonte; 1,50× acrescenta meia linha
prefs-formatting = Formatação
prefs-format-on-save = Formatar ao salvar
prefs-format-on-save-hint = Usa um plugin formatador para a linguagem do arquivo, da página Plugins.
prefs-indentation = Indentação
prefs-detect-indent = Seguir a indentação de cada arquivo
prefs-detect-indent-hint = Ajusta tabulações ou espaços, e a largura deles, a cada arquivo que você abre.
prefs-indent-with = Senão, indentar com
prefs-spaces = Espaços
prefs-tabs = Tabulações
prefs-tab-size = Largura da tabulação
prefs-suggestions = Sugestões e erros
prefs-autocomplete = Sugerir enquanto digita
prefs-autocomplete-hint = Enter ou Tab insere uma sugestão; Esc fecha a lista.
prefs-autocomplete-hint-keys = Pressione { $keys } para ver sugestões a qualquer momento. Enter ou Tab insere uma; Esc fecha a lista.
prefs-lsp = Usar servidores de linguagem
prefs-lsp-hint = Sublinha erros e dá sugestões mais espertas com o servidor instalado de cada linguagem.
prefs-keys = Teclas
prefs-vim = Teclas do Vim
prefs-vim-hint = Modos Normal, Insert e Visual; a página Teclado lista todas as teclas.
prefs-layout = Layout
prefs-wrap = Quebrar linhas longas
prefs-line-numbers = Números de linha
prefs-show = Mostrar
prefs-menubar = Barra de menus
prefs-menubar-hint = Desativada, os menus vão para o botão de menu no canto superior esquerdo.
prefs-menubar-hint-keys = Desativada, os menus vão para o botão de menu no canto superior esquerdo. { $keys } a liga ou desliga.
prefs-sidebar = Barra lateral (arquivos, pesquisa e Git)
prefs-sidebar-hint = { $keys } a mostra ou esconde.
prefs-statusbar = Barra de status
prefs-recent = Pastas e arquivos recentes
prefs-recent-none = Nenhum ainda.
prefs-recent-count = { $count } mostrados na página inicial.
prefs-recent-clear = Limpar lista
cloud-why = Pareie este computador com o seu Burrow para manter as configurações do Edit iguais em todos os computadores.
cloud-settings = Mantém a aparência, as fontes e as teclas do Edit iguais em cada computador pareado.

## The quick panel (Ctrl+Shift+P): each command's group, then its name.

quick-group-file = Arquivo
quick-new-file-in-the-workspace = Novo arquivo no espaço de trabalho…
quick-new-window = Nova janela
quick-open-folder-by-path = Abrir pasta pelo caminho…
quick-open-file-by-path = Abrir arquivo pelo caminho…
quick-close-tab = Fechar aba
quick-group-go = Ir
quick-show-what-it-is-hover = Mostrar o que é (ao passar o ponteiro)
quick-back = Voltar
quick-forward = Avançar
quick-group-edit = Editar
quick-group-view = Exibir
quick-menu-bar = Barra de menus
quick-group-theme = Tema
quick-follow-system = Seguir o sistema
quick-light = Claro
quick-dark = Escuro
quick-group-editor = Editor
quick-color-theme = Tema de cores…
quick-change-language = Mudar a linguagem…
quick-vim-keys = Teclas do Vim
quick-format-on-save = Formatar ao salvar
quick-indentation = Indentação…
quick-convert-indentation-to-spaces = Converter indentação em espaços
quick-convert-indentation-to-tabs = Converter indentação em tabulações
quick-group-app = App
quick-group-workspace = Espaço de trabalho
quick-group-plugin = Plugin
quick-group-git = Git
quick-sync-pull-then-push = Sincronizar (pull, depois push)
quick-group-recent = Recentes
quick-group-language = Linguagem
quick-group-tab-key = Tecla Tab
quick-group-width = Largura
quick-group-remote = Remoto
quick-group-branch = Branch
quick-group-new = Novo
quick-open-recent = Abrir { $path }
quick-indent-now-tabs = A indentação agora usa tabulações
quick-indent-now-spaces = A indentação agora usa espaços
quick-indent-matches = A indentação já confere
quick-git-busy = O Git ainda está trabalhando. Tente de novo daqui a pouco.
quick-open-folder-first = Abra uma pasta primeiro
quick-open-folder-first-keys = Abra uma pasta primeiro ({ $keys })
quick-listing = Listando os arquivos da pasta…
quick-files-none = Nenhum arquivo corresponde
quick-files-hint = Ir para um arquivo…
quick-commands-hint = Digite um comando ou uma opção…
quick-commands-none = Nenhum comando corresponde
quick-follow-app-colors = Seguir as cores do app
quick-themes-hint = Escolha um tema de cores para o editor…
quick-themes-none = Nenhum tema corresponde
quick-fixes-hint = Correções rápidas e refatorações
quick-nothing-matches = Nada corresponde
quick-lang-auto = Detectar ({ $language })
quick-lang-plain = Texto simples
quick-lang-hint = Mostrar este arquivo como…
quick-lang-none = Nenhuma linguagem corresponde
quick-indent-spaces = Indentar com espaços
quick-indent-tabs = Indentar com tabulações
quick-tab-size = Largura da tabulação: { $width }
quick-spaces = Espaços: { $width }
quick-detect-tabs = Detectar pelo arquivo (tabulações)
quick-detect-spaces = Detectar pelo arquivo ({ $width } espaços)
quick-detect-none = Detectar pelo arquivo (ainda sem indentação)
quick-indent-hint = Indentação deste arquivo…
quick-create-branch = Criar o branch “{ $branch }” aqui
quick-branches-reading = Lendo os branches…
quick-branches-none = Nenhum branch corresponde. Digite um nome para criar um.
quick-branches-hint = Troque para um branch, ou digite o nome de um novo…
quick-line = Linha { $line }
quick-line-hint = Um número de linha, de 1 a { $lines }…
quick-line-none = Digite um número
quick-as-workspace = Como espaço de trabalho
quick-as-workspace-new-window = Como espaço de trabalho de uma nova janela
quick-browse-file = Um arquivo para abrir… (digite um caminho)
quick-browse-folder = Uma pasta para abrir… (digite um caminho)
quick-browse-folder-new-window = Uma pasta para abrir em uma nova janela… (digite um caminho)
quick-browse-none = Nada aqui corresponde

## The quick panel's key legend, as in "Up/Down choose · Enter open · Esc close". Each word
## follows its key and says what the key does; keep them short and lowercase.

legend-choose = escolher
legend-open = abrir
legend-close = fechar
legend-run = executar
legend-preview = pré-visualizar
legend-choose-one = escolher
legend-keep-current = manter o atual
legend-apply = aplicar
legend-go-there = ir até lá
legend-switch = trocar
legend-go = ir
legend-fill-in = completar
legend-open-or-go-in = abrir ou entrar

## How long ago a branch last changed, in the branch list.

ago-now = agora há pouco
ago-minutes = { $count ->
        [one] há { $count } minuto
       *[other] há { $count } minutos
    }
ago-hours = { $count ->
        [one] há { $count } hora
       *[other] há { $count } horas
    }
ago-days = { $count ->
        [one] há { $count } dia
       *[other] há { $count } dias
    }
ago-months = { $count ->
        [one] há { $count } mês
       *[other] há { $count } meses
    }
ago-years = { $count ->
        [one] há { $count } ano
       *[other] há { $count } anos
    }

## A quick fix's kind, under its title. These follow the language server's own kinds.

fix-kind-quickfix = Correção rápida
fix-kind-extract = Extrair
fix-kind-inline = Embutir
fix-kind-refactor = Refatorar
fix-kind-organize-imports = Organizar imports
fix-kind-source = Código-fonte

## AI Tools in Preferences: what AI assistants can do in Rivet Edit. Each tool's name, then a
## line about it.

tool-open_file = Abrir um arquivo
tool-open_file-about = O texto de um arquivo como está no disco, com cada espaço mantido, para que uma parte possa ir para edit_apply_edit.
tool-apply_edit = Aplicar uma edição
tool-apply_edit-about = Substitui um texto exato em um arquivo e o salva.
tool-save = Salvar um arquivo
tool-save-about = Grava um arquivo inteiro com este texto, criando as pastas dele.

## The start page's two column headings, written in capitals like the sidebar's.

start-heading = INÍCIO
start-recent-heading = RECENTES

## Odds and ends: Find's broken pattern, the language names that are words, the shell plugin.

find-bad-pattern = não é uma expressão válida
lang-config = Configuração
lang-plain = Texto simples
lang-text = Texto
shell-no-recent-yet = Ainda não há pastas recentes: abra uma no Rivet Edit
shell-no-recent = Nenhuma pasta recente
shell-recent = { $count ->
        [one] { $count } pasta recente
       *[other] { $count } pastas recentes
    }

## Why a file can't be opened, after "Couldn't open NAME:". Lowercase, as they continue a line.

open-too-big-to-read = tem mais de 20 MB
open-not-text = não é um arquivo de texto
open-not-utf8 = não é texto UTF-8
open-too-big = tem mais de 8 MB, mais do que o Rivet Edit consegue abrir por enquanto
open-too-long = tem mais de 200.000 linhas, mais do que o Rivet Edit consegue abrir por enquanto
trash-other-disk = está em outro disco, não no da lixeira

## Vim keys: messages on the command line, as Vim says them.

vim-not-found = Padrão não encontrado: { $pattern }
vim-not-found-bare = Padrão não encontrado
vim-no-search = Nenhuma pesquisa anterior
vim-substitutions = { $count ->
        [one] { $count } substituição
       *[other] { $count } substituições
    }
vim-not-command = Não é um comando do editor: { $command }
vim-bad-pattern = Padrão inválido: { $pattern }

## A language server that couldn't help. $server is its program's name, as in rust-analyzer.

lsp-not-installed = { $server } não está instalado
lsp-start-failed = { $server } não conseguiu iniciar: { $error }
lsp-stopped = { $server } parou
lsp-couldnt-start = { $server } não conseguiu iniciar
lsp-refused = { $server } se recusou a iniciar
