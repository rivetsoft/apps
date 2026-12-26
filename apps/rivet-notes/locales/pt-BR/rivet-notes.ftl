# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-notes --help, and what it prints. Keep the command, its options
## (--note, --vault) and FOLDER, PATH, NOTE.md, ID, TITLE as they are.

help-title = Rivet Notes: notas em Markdown em pastas comuns, com links, tags e tarefas
help-usage = Uso:
help-open = Abre a janela (com FOLDER como cofre, ou a última usada)
help-note = …nessa nota (PATH a partir da raiz do cofre)
help-file =
    Abre uma nota no seu cofre, num marcador (ou #Título);
    um endereço file:// também funciona
help-new = Cria uma nota e a abre
help-tags = Lista as tags de um cofre, com quantas notas têm cada uma
help-vaults = Os cofres e a tag de tarefas, para outros apps Rivet
help-shell-plugin = Roda como o plugin de notas do Rivet Shell (o shell o inicia)
help-mcp =
    Oferece os cofres a assistentes de IA como ferramentas, pela entrada
    e saída padrão (MCP), sem janela
help-desktop-entry = Adiciona o Rivet Notes ao lançador de apps (para este usuário)
help-help = Esta ajuda
help-version = A versão
help-vault =
    Um cofre é qualquer pasta: seus arquivos .md são as notas, suas subpastas, as pastas delas.
    Pastas e arquivos que começam com ponto (.git, .obsidian) ficam de fora.
cli-new-which-vault = rivet-notes: qual cofre? (rivet-notes new --vault FOLDER TITLE)
cli-tags-which-vault = rivet-notes: qual cofre? (rivet-notes tags FOLDER)
cli-new-failed = rivet-notes: não foi possível criar a nota: { $error }
cli-added = { $path } adicionado
cli-window-failed = rivet-notes: não foi possível abrir a janela: { $error }
error-no-program = não foi possível encontrar este programa: { $error }
error-write = não foi possível gravar { $path }: { $error }
desktop-dev-launcher = uma entrada no lançador
untitled = Sem título
duplicate-name = { $name } cópia

## Dates. $us is 1 in American English, which puts the month first. $month and $weekday are
## rivet-i18n's names for them (short or in full, as each note says).

date-day-month = { $day } de { $month }
date-day-month-year = { $day } de { $month } de { $year }
date-weekday-day-month = { $weekday }, { $day } de { $month }
date-full = { $weekday }, { $day } de { $month } de { $year }
date-month-year = { $month } de { $year }
date-time = { $date }, { $time }

## The window: menus. Menu items are Title Case in English.

menu-file = Arquivo
menu-edit = Editar
menu-format = Formatar
menu-view = Exibir
menu-help = Ajuda
menu-todos = Tarefas
menu-switch-vault = Trocar de cofre
menu-open-vault = Abrir pasta como cofre…
menu-show-vault-folder = Mostrar pasta do cofre
menu-no-vaults = Nenhum cofre ainda
menu-by-folder = Por pasta
menu-by-tag = Por tag
menu-tags-below = Tags abaixo das pastas
menu-drag-hint = Ou arraste o título de um painel na barra lateral
menu-properties = Propriedades
menu-live-mode = Modo ao vivo
menu-breadcrumbs = Trilha de navegação
menu-center-notes = Centralizar notas por padrão
menu-status-bar = Barra de status
menu-zoom-out = Diminuir zoom
menu-about = Sobre o Rivet Notes

## The window: messages in the status bar and over the note.

vault-open-title = Abrir pasta como cofre
no-vault = Nenhum cofre
msg-no-folder = Não existe a pasta { $path }
msg-open-failed = Não foi possível abrir { $path }
msg-save-failed = Não foi possível salvar: { $error }
msg-close-again = Feche de novo para sair sem salvá-la.
msg-merged = As alterações feitas nesta nota em outro lugar foram mescladas.
msg-copied = Esta nota também mudou em outro lugar, então sua versão está em “{ $name }”.
msg-daily-made = A nota de hoje foi criada, { $date }.
msg-daily-folder-failed = Não foi possível criar a pasta de notas diárias. Verifique se você pode gravar onde ela fica. ({ $error })
msg-daily-failed = Não foi possível criar a nota de hoje. Verifique se você pode gravar na pasta de notas diárias. ({ $error })
msg-new-failed = Não foi possível criar a nota: { $error }
msg-exists = “{ $name }” já existe aí.
msg-rename-failed = Não foi possível renomear: { $error }
msg-taken = Já existe “{ $name }” em { $folder }.
msg-taken-top = Já existe “{ $name }” na raiz do cofre.
msg-moved = “{ $name }” movido para “{ $folder }”.
msg-moved-top = “{ $name }” movido para a raiz do cofre.
msg-move-failed = Não foi possível mover: { $error }
msg-duplicate-failed = Não foi possível duplicar: { $error }
msg-trashed = “{ $name }” movido para a Lixeira.
msg-trash-failed = Não foi possível mover para a Lixeira (o gio é necessário).

## Rivet memories: a vault of what each Rivet (an AI helper in the Riveting app) remembers.
## Rivet memories is its name and stays as it is; Riveting and Burrow Bubble are app names.

memories-ask-title = Adicionar Rivet memories como cofre?
memories-ask-line = A memória de cada Rivet e de cada sala é uma nota nele.
memories-ask-add = Adicionar cofre
memories-ask-no = Não adicionar
memories-now-server = Seus Rivets agora rodam no Burrow Bubble, então o Rivet memories mostra as memórias deles de lá.
memories-now-here = Seus Rivets voltaram a rodar neste computador, então o Rivet memories mostra as memórias deles daqui.
memories-stopped = Seus Rivets não rodam mais no Burrow Bubble, então o Rivet memories parou de sincronizar. As notas ficam neste computador.
memories-added = { $name } agora está entre seus cofres. Troque para ele em Arquivo → Trocar de cofre.
msg-location-copied = Local copiado
msg-open-folder-failed = Não foi possível abrir a pasta: { $error }
msg-folder-failed = Não foi possível criar a pasta: { $error }
msg-bullet-gone = Esse marcador não está mais nesta nota.
msg-block-moved = Esse bloco foi movido para { $note }.
msg-no-block = Não há nenhum bloco aqui para criar um link.
msg-block-id-failed = Não foi possível adicionar um ID de bloco a essa nota. Verifique se você pode gravar nela.
msg-hide = Ocultar mensagem
msg-hide-tip = Clique para ocultar
tip-keys = { $words } ({ $keys })
top-of-vault = Raiz do cofre

## The toolbar and the status bar.

toolbar-menu = Menu
toolbar-sidebar = Barra lateral
toolbar-new-or-daily = Nota nova ou nota diária
toolbar-new-or-daily-keys = Nota nova ({ $new }) ou nota diária ({ $daily })
toolbar-new-note = Nota nova
toolbar-daily-note = Nota diária
toolbar-new-note-tip = Nota nova
toolbar-peek = Peek: os detalhes e a exibição desta nota
toolbar-graph = Grafo
toolbar-todos = Tarefas: todas as supertarefas do cofre
toolbar-search = Pesquisar notas, ou #tag
status-vault-tip =
    { $path }
    Troque de cofre em Arquivo → Trocar de cofre
status-words = { $count ->
    [one] { $count } palavra
   *[other] { $count } palavras
    }

## The window when nothing is open.

empty-title = Nenhuma nota ainda
empty-line = Crie uma ou adicione arquivos Markdown a esta pasta.
empty-new = Nota nova
empty-pick-left = Escolha uma nota à esquerda
empty-pick-quick = Escolha uma nota com Ctrl+P
empty-or-new = ou crie uma nova com Ctrl+N
welcome-line = Um cofre é uma pasta de notas em Markdown. Abra um para começar.
welcome-recent = Cofres recentes

## The sidebar: folders and tags, each a panel. Menu items are Title Case.

side-open = Abrir
side-new-note = Nota nova…
side-new-folder = Criar pasta nova…
side-rename = Renomear…
side-duplicate = Duplicar
side-trash = Mover para a Lixeira…
side-share = Compartilhar…
side-copy-location = Copiar local
side-show-in-folder = Mostrar na pasta
side-open-in-files = Abrir no gerenciador de arquivos
side-collapse = Recolher
side-expand = Expandir
side-collapse-all = Recolher tudo
side-expand-all = Expandir tudo
side-only-tag = Mostrar só #{ $tag }
side-untagged = Sem tag
side-no-tags = Nenhuma tag ainda. Adicione-as nas propriedades de uma nota, ou escreva #tag no texto dela.
side-found = { $count ->
    [one] { $count } encontrada
   *[other] { $count } encontradas
    }
side-splitter = Dividir o espaço entre os painéis
side-splitter-tip = Arraste para dividir o espaço
side-drop-tab = { $panel } (como aba)
side-drop-above = { $panel } (acima)
side-drop-below = { $panel } (abaixo)
side-drop-top = Mover para a raiz do cofre
side-fold-panel = Recolher este painel
side-panel-bar = Barra de título do painel
side-move-panel = Mover { $panel }
side-tabs = Abas
side-stacked = Empilhados
side-panel-options = Opções do painel
side-panel-options-tip = Opções do painel
side-edited = Editada { $date }
panel-folders = Pastas
panel-tags = Tags

## The note: its header, title and text.

note-reading-view = Modo de leitura
note-read = Ler
note-mode-live = Ao vivo
note-mode-live-tip = Modo ao vivo: formatado, menos a linha em que você está. Clique para o modo fonte
note-mode-source-tip = Modo fonte: o Markdown como está escrito. Clique para o modo ao vivo
note-title = Título da nota
note-title-tip = Clique para renomear a nota
note-placeholder = Escreva em Markdown…
note-text = Nota
crumb-whole-note = Afastar até a nota inteira
crumb-bullet = Afastar até este marcador
crumb-zoom-out = Diminuir zoom
crumb-zoom-out-tip = Diminuir zoom (Esc)
grip-line = Mover esta linha
grip-lines = Mover estas linhas
grip-line-tip = Arraste para mover esta linha
grip-lines-tip = Arraste para mover estas linhas
memories-not-read = Seus Rivets não leem esta nota: cada um lê a própria memória, a da sua sala e a memória compartilhada.
memories-too-long = Esta memória passa de { $kb } KB, então o Rivet dela não acrescenta mais nada até que algumas linhas saiam.

## The note's right-click menus. Menu items are Title Case.

text-undo = Desfazer
text-redo = Refazer
text-cut = Recortar
text-copy = Copiar
text-paste = Colar
text-delete = Excluir
text-select-all = Selecionar tudo
text-copy-heading-link = Copiar link do título
text-copy-block-link = Copiar link do bloco
bullet-zoom-in = Aproximar
bullet-fold = Recolher
bullet-unfold = Expandir
bullet-copy-link = Copiar link do marcador
bullet-copy-file-link = Copiar link do arquivo
bullet-move-up = Mover para cima
bullet-move-down = Mover para baixo
bullet-indent = Aumentar recuo
bullet-outdent = Diminuir recuo
bullet-signifier = Sinal
bullet-migrate = Migrar para hoje
bullet-delete = Excluir
signifier-todo = Tarefa
signifier-done = Feita
signifier-event = Evento
signifier-note = Nota
signifier-migrated = Migrada
signifier-scheduled = Agendada
signifier-cancelled = Cancelada

## The format bar over selected text: tooltips and the words shown when an icon is missing.

fmt-code = Código
fmt-list = Lista
fmt-bulleted-list = Lista com marcadores
fmt-numbered-list = Lista numerada

## Lists under the cursor (slash commands, links): the keys line at their foot, such as
## "Up/Down choose · Enter add · Esc close". Each word follows its key.

legend-choose = escolher
legend-add = adicionar
legend-link = vincular
legend-close = fechar
legend-open = abrir
legend-create = criar
legend-insert = inserir
legend-run = executar
legend-enter-or-tab = Enter ou Tab

## Questions.

prompt-new-note = Nota nova
prompt-new-folder = Pasta nova
prompt-create = Criar
prompt-title = Título
prompt-folder-name = Nome da pasta
prompt-in = Em “{ $folder }”
prompt-at-top = Na raiz do cofre
prompt-rename = Renomear
prompt-new-name = Nome novo
prompt-trash-title = Mover “{ $name }” para a Lixeira?
prompt-trash-folder = A pasta e as notas dela vão para a Lixeira.
prompt-trash-note = Você pode recuperá-la da Lixeira.
prompt-trash = Mover para a Lixeira
prompt-changed-title = A nota mudou no disco
prompt-changed-line = Outro programa a alterou enquanto você tinha alterações não salvas.
prompt-changed-load = Carregar a deles
prompt-changed-keep = Manter a minha

## Peek: the panel on the right about the open note. Card titles are shown in capitals. The
## names in its rows have a narrow column (about 12 letters) before they're cut off.

peek-display = Exibição
peek-full-width = Largura total
peek-centered = Centralizada
peek-reset = Redefinir
peek-reset-centered = Voltar ao padrão (centralizada)
peek-reset-full = Voltar ao padrão (largura total)
peek-show-properties = Mostrar propriedades
peek-no-note = Abra uma nota para ver os detalhes dela
peek-backlinks = Backlinks  { $count }
peek-links = Links  { $count }
peek-open-note = Abrir esta nota
peek-not-made = Ainda não criada
peek-file = Arquivo
peek-name = Nome
peek-folder = Pasta
peek-size = Tamanho
peek-words = Palavras
peek-characters = Caracteres
peek-lines = Linhas
peek-reading-time = Tempo de leitura
peek-minutes = Cerca de { $count } min
peek-location = Local
peek-dates = Datas
peek-edited = Editada
peek-created = Criada
peek-saved = Salva
peek-saving = Ainda não (salvando…)
peek-today-at = Hoje às { $time }
peek-yesterday-at = Ontem às { $time }
peek-unchanged = Sem alterações desde que foi aberta
peek-properties = Propriedades
peek-no-properties = Nenhuma propriedade
peek-todos = Tarefas
peek-due = Prazo
peek-where = Onde
peek-notes = Notas
peek-todo-tags = Tags de tarefas

## The Todos page: every super todo in the vault, as a list or a board of three columns.

todos-list = Lista
todos-board = Quadro
todos-to-do = A fazer
todos-in-progress = Em andamento
todos-done = Feito
todos-no-text = (sem texto)
todos-todo = Tarefa
todos-none = Nenhuma tarefa ainda. Marque uma tarefa com #{ $tag } para adicioná-la aqui
todos-nothing-matches = Nada corresponde
todos-nothing-here = Nada aqui
todos-search = Pesquisar tarefas
todos-card-described = Abre a nota dela. Esquerda e Direita mudam de coluna, Espaço a marca
todos-card-tip = Clique para abrir a nota dela · arraste para outra coluna
todos-row-described = { $note }. Espaço a marca
todos-row-described-done = Feita. { $note }. Espaço a marca
todos-row-tip = Abrir { $note }
todos-open-count = { $count ->
    [one] { $count } aberta
   *[other] { $count } abertas
    }
todos-open = Abertas
todos-all = Todas
todos-by-due = Por prazo
todos-by-priority = Por prioridade
todos-by-note = Por nota
todos-any-time = Qualquer data
todos-overdue = Atrasadas
todos-due-today = Vencem hoje
todos-next-7-days = Próximos 7 dias
todos-no-date = Sem data
todos-today = Hoje
todos-later = Mais tarde
todos-no-priority = Sem prioridade
todos-low-priority = Prioridade baixa
todos-medium-priority = Prioridade média
todos-high-priority = Prioridade alta
todos-tag = Tag { $tag }
todos-every-tag = Mostrar todas as tags
todos-only-tag = Só esta tag
todos-changed = Essa tarefa mudou; mostrando de novo.
todos-progress = Andamento
todos-priority = Prioridade
todos-tags = Tags
todos-mark-done = Marcar como feita
todos-mark-not-done = Marcar como não feita
todos-close = Fechar
todos-close-tip = Fechar (Esc)
todos-remove-due = Remover prazo
todos-remove-due-tip = Sem prazo
todos-date = Data…
todos-remove-tag = Remover a tag { $tag }
todos-remove-tag-tip = Remover esta tag
todos-add-tag-hint = adicionar tag
todos-add-tag = Adicionar tag
todos-make-plain = Tornar tarefa simples
todos-make-plain-described = Remove a tag de tarefa, o prazo e a prioridade
todos-make-plain-tip = Volta a ser uma tarefa simples: remove a tag de tarefa, o prazo e a prioridade
todos-edit-text = Editar texto
todos-edit-text-tip = Põe o cursor no fim da linha da tarefa
due-tomorrow = Amanhã
due-yesterday = Ontem
due-next-week = Semana que vem
due-late = { $count ->
    [one] { $count } dia de atraso
   *[other] { $count } dias de atraso
    }
priority-none = Nenhuma
priority-low = Baixa
priority-medium = Média
priority-high = Alta

## Properties: a note's frontmatter, as names and values. Each value has a type.

prop-type-text = Texto
prop-type-number = Número
prop-type-checkbox = Caixa de seleção
prop-type-date = Data
prop-type-list = Lista
prop-type-tags = Tags
prop-type-link = Link
prop-type-raw = Como está escrito

## Linking to a heading or block: the kind of each block in the list of suggestions.

target-heading = Título
target-bullet = Marcador
target-paragraph = Parágrafo
target-quote = Citação
target-code = Código
target-table = Tabela
props-add-block = +  Adicionar propriedades
props-add-block-name = Adicionar propriedades
props-add-block-tip = Começa um bloco de frontmatter para esta nota
props-fold = Recolher as propriedades
props-show = Mostrar as propriedades
props-add-one = +  Adicionar propriedade
props-type-is = Tipo: { $kind }
props-type-tip = Tipo: { $kind } (clique para mudar)
props-type = Tipo
props-name = Nome da propriedade
props-add = Adicionar
props-cancel = Cancelar
props-property = Propriedade { $name }
props-property-described = { $kind }. Abre o menu dela para mudar o tipo, renomear ou remover
props-property-tip =
    { $name } · { $kind }
    Clique para mudar o tipo, renomear ou remover
props-nested = YAML aninhado: edite no arquivo
props-nested-tip = YAML aninhado, mantido como está escrito. Edite no texto do arquivo.
props-rename = Renomear…
props-remove = Remover
props-remove-property = Remover propriedade
props-remove-property-tip = Remover esta propriedade
props-remove-item = Remover { $item }
props-empty = Vazia
props-value = Valor
props-add-item = Adicionar item
props-not-a-number = Não é um número
props-date-format = As datas são escritas YYYY-MM-DD
props-pick-date = Escolher uma data
props-pick-date-tip = Escolher uma data
props-open-link = Abrir link
props-open-link-tip = Abrir o link
props-previous-month = Mês anterior
props-next-month = Próximo mês
picker-weekday = { $day ->
    [1] Se
    [2] Te
    [3] Qa
    [4] Qi
    [5] Sx
    [6] Sá
   *[7] Do
    }

## Quick Open (Ctrl+P), Quick Actions and the template lists: a box to type in over a list.
## Actions are Title Case in English; their groups are shown beside them.

quick-open-hint = Ir para uma nota…
quick-open-none = Nenhuma nota corresponde
quick-template-new-hint = Nota nova a partir de um modelo…
quick-template-insert-hint = Inserir um modelo…
quick-template-none = Nenhum modelo corresponde
quick-no-templates = Nenhum modelo ainda. As notas da pasta { $folder } são modelos.
quick-actions-hint = Digite um comando ou opção…
quick-actions-none = Nenhum comando corresponde
qa-group-note = Nota
qa-group-todos = Tarefas
qa-group-view = Exibir
qa-group-editor = Editor
qa-group-theme = Tema
qa-group-app = App
qa-group-vault = Cofre
qa-group-plugin = Plugin
qa-new-note = Nota nova
qa-new-folder = Pasta nova
qa-new-from-template = Nota nova a partir de modelo…
qa-insert-template = Inserir modelo…
qa-daily-note = Nota diária
qa-todos-page = Página de tarefas
qa-super-todo = Tornar supertarefa
qa-reading-view = Modo de leitura
qa-graph = Grafo
qa-graph-note = Grafo desta nota
qa-switch-panels = Trocar pastas e tags
qa-sidebar = Barra lateral
qa-peek = Peek
qa-menu-bar = Barra de menus
qa-colored-headings = Títulos coloridos
qa-zen = Modo zen
qa-zen-dim = Escurecer os outros parágrafos no modo zen
qa-follow-system = Seguir o sistema
qa-light = Claro
qa-dark = Escuro
qa-preferences = Preferências
qa-keyboard = Atalhos de teclado
qa-reload = Recarregar cofre
qa-switch-to = Trocar para { $name }

## Preferences: its pages (in a sidebar, each with a line under its title) and their cards.
## Keywords are more words the sidebar's search finds a page by: translate them as search
## words, and keep app names (claude, codex) as they are.

page-editor = Editor
page-sidebar = Barra lateral
page-vaults = Cofres
page-modules = Módulos
page-plugins = Plugins
page-appearance-about = Claro ou escuro, a cor de destaque, os ícones e a largura da nota
page-editor-about = Edição ao vivo ou fonte, fontes, ortografia e anexos
page-sidebar-about = Como pastas e tags dividem a barra lateral
page-vaults-about = Seus cofres e os cofres compartilhados com você
page-modules-about = Supertarefas, blocos de diário, notas diárias e modelos
page-cloud-about = Seu Burrow e o que sincroniza com ele
page-tools-about = O que os assistentes de IA podem usar e quando perguntam
page-plugins-about = O que os plugins adicionam ao Rivet Notes e quais estão ativados
page-keyboard-about = As teclas e o que elas fazem
page-appearance-keywords = tema escuro claro cores barra de menus títulos theme dark light
page-editor-keywords = markdown fonte espaçamento propriedades frontmatter salvar zen foco escurecer ortografia corretor dicionário idioma
page-sidebar-keywords = pastas tags painéis
page-vaults-keywords = pastas abrir adicionar compartilhados
page-modules-keywords = tarefas diária diário modelos
page-cloud-keywords = sincronizar servidor parear sync
page-tools-keywords = ia assistente agente ferramentas ai claude codex
page-plugins-keywords = plugins extensões complementos painéis modelos comandos
page-keyboard-keywords = atalhos teclas
page-about-keywords = versão
about-line = Notas em Markdown em pastas comuns, com links, tags e tarefas.
prefs-icons = Ícones
prefs-icon-set = Conjunto de ícones
prefs-icons-rivet = Os do Rivet
prefs-icons-rivet-tip = O kit de ícones do Rivet, nas cores do seu tema
prefs-icons-desktop = Tema de ícones da área de trabalho
prefs-note-width = Largura padrão da nota
prefs-full-width-tip = O texto usa a janela inteira
prefs-centered-tip = O texto fica numa coluna legível no meio
prefs-width-hint = Uma largura escolhida no Peek fica guardada para aquela nota.
prefs-headings = Títulos
prefs-colored-headings = Títulos coloridos
prefs-colored-headings-hint = Cada nível ganha uma cor do seu tema, no modo ao vivo e no modo de leitura.
prefs-window = Janela
prefs-menu-bar = Barra de menus
prefs-status-bar = Barra de status
prefs-breadcrumbs = Trilha de navegação acima do título da nota
prefs-editing-mode = Modo de edição
prefs-source = Fonte
prefs-source-tip = O Markdown como está escrito, com cores
prefs-live-tip = Formatado, menos a linha que você está editando
prefs-live-hint = Ao vivo: você continua escrevendo Markdown, mas cada linha aparece formatada assim que você sai dela.
prefs-attachments = Anexos
prefs-attachments-folder = Pasta de anexos
prefs-attachments-hint = Arquivos soltos numa nota são copiados para cá e vinculados onde está o cursor; imagens aparecem na nota.
prefs-fonts = Fontes
prefs-font-interface = Interface
prefs-font-editor = Editor
prefs-font-mono = Monoespaçada
prefs-font-desktop = Como a área de trabalho ({ $name })
prefs-font-system = Do sistema ({ $name })
prefs-font-same = A mesma da interface
prefs-line-spacing = Espaçamento entre linhas
prefs-compact = Compacto
prefs-comfortable = Confortável
prefs-roomy = Espaçoso
prefs-editor-size = Tamanho do editor
prefs-small = Pequeno
prefs-medium = Médio
prefs-large = Grande
prefs-larger = Maior
prefs-font-sample = As notas são escritas nesta fonte.
prefs-font-sample-code = let code = "nesta aqui";
prefs-mono-hint = A monoespaçada é para blocos de código, `código em linha` e outros textos incorporados.
prefs-show-properties = Mostrar as propriedades (o frontmatter) acima do texto
prefs-autosave = As notas são salvas um segundo depois que você para de digitar.
prefs-spelling = Ortografia
prefs-spell-check = Sublinhar palavras com erro de ortografia
prefs-spell-none = Instale um dicionário Hunspell do seu idioma para verificar a ortografia.
prefs-spell-language = Idioma
prefs-spell-system = Como o sistema
prefs-spell-system-named = Como o sistema: { $name }
prefs-spell-no-system = Não há dicionário para o idioma do sistema. Escolha um para verificar a ortografia.
prefs-spell-hint = Clique com o botão direito numa palavra sublinhada para ver sugestões.
prefs-zen = Modo zen
prefs-zen-dim = Escurecer tudo menos o parágrafo que você está escrevendo
prefs-zen-hint = O modo zen mostra só a nota. Esc sai dele.
prefs-zen-hint-keys = O modo zen ({ $keys }) mostra só a nota. Esc ou { $keys } sai dele.
prefs-panels = Painéis
prefs-tabs-tip = Pastas e tags dividem a barra lateral
prefs-tabs-tip-keys = Pastas e tags dividem a barra lateral ({ $keys } alterna)
prefs-stacked-tip = Tags abaixo das pastas
prefs-super-todos = Supertarefas
prefs-super-todos-hint = Uma tarefa com uma tag de tarefa ganha prazo, prioridade e tags, e aparece na página de tarefas.
prefs-journal = Blocos de diário
prefs-journal-hint = Marcadores que você pode recolher, mover, selecionar e ampliar. Suas listas continuam sendo Markdown comum de qualquer jeito.
prefs-daily = Notas diárias
prefs-daily-hint = Uma nota para cada dia, com a data como nome. Ctrl+D (ou o botão +) abre a de hoje, criando-a se precisar.
prefs-daily-folder = Pasta de notas diárias
prefs-choose = Escolher…
prefs-daily-today = Nota de hoje: { $path }
prefs-daily-today-fresh = Nota de hoje: { $path } (a pasta é criada quando precisar)
prefs-daily-template = Modelo
prefs-none = Nenhum
prefs-templates = Modelos
prefs-templates-hint = As notas desta pasta são modelos. Elas ficam fora da pesquisa, das tags e da página de tarefas.
prefs-templates-folder = Pasta de modelos
prefs-templates-none = Nenhum modelo ainda. Adicione uma nota a esta pasta para criar um.
prefs-templates-count = { $count ->
    [one] { $count } modelo. Ctrl+Alt+N cria uma nota a partir dele.
   *[other] { $count } modelos. Ctrl+Alt+N cria uma nota a partir de um deles.
    }
prefs-your-vaults = Seus cofres
prefs-none-yet = Nenhum ainda.
prefs-forget = Esquecer
prefs-forget-tip = Tirar desta lista (a pasta continua como está)
prefs-vault-open = Aberto
prefs-vault-switch = Trocar
prefs-add-memories = Adicionar Rivet memories
prefs-add-memories-tip = Onde o Riveting guarda o que cada Rivet e cada sala lembram
prefs-shared = Compartilhados comigo
prefs-shared-read = Compartilhado por { $name }, para ler
prefs-shared-change = Compartilhado por { $name }, para ler e alterar
prefs-add-shared = Adicionar ao Notes
prefs-add-shared-tip = Mantém uma cópia neste computador, sincronizada com o servidor

## Burrow Bubble: syncing vaults with a server the person hosts. "Your Burrow" is their server.

cloud-why = Pareie este computador com o seu Burrow para manter seus cofres iguais em todos os dispositivos.
cloud-settings = Mantém a aparência, as fontes e as escolhas de editor do Notes iguais em todos os computadores pareados.
cloud-sync-vaults = Sincronizar cofres
cloud-sync-vaults-on = Mantém cada cofre ativado aqui igual em todos os dispositivos pareados.
cloud-sync-vaults-off = Nenhum cofre sincroniza enquanto isto estiver desligado. Cada cofre mantém a própria chave para quando voltar a ligar.
cloud-not-paired-again = Este computador não está mais pareado com um servidor Burrow Bubble. Pareie de novo.
cloud-stopped = { $name } parou de sincronizar. As notas dele ficam aqui e no servidor.
sync-this-vault = este cofre
sync-not-paired = Este computador não está mais pareado com um servidor Burrow Bubble. Pareie nas Preferências.
sync-memories-refused = As memórias dos seus Rivets vão para o Burrow Bubble com os seus Rivets: use “Move My Rivets” no Riveting.
sync-on = { $name } agora sincroniza com o Burrow Bubble.
sync-on-again = { $name } voltou a sincronizar com o Burrow Bubble.
sync-bad-folder = Esta pasta não pode ser um cofre no servidor.
sync-folder-failed = Não foi possível criar uma pasta para { $name }: { $error }
sync-keep-failed = Não foi possível guardar o que foi sincronizado: { $error }
sync-read-failed = Não foi possível ler { $path }: { $error }
sync-trash-failed = Não foi possível mover { $path } para a Lixeira: { $error }
sync-shared-added = { $name } agora está no Notes, compartilhado por { $by }.
sync-other-server = Este cofre sincroniza com outro servidor. Desligue e ligue de novo a sincronização dele para usar este.
sync-off = A sincronização está desligada para este cofre.
sync-share-ended = { $name } não está mais compartilhado com você. As notas dele ficam neste computador.
sync-server-answered = O servidor respondeu { $status }.
sync-up-to-date = Em dia.
sync-sent = { $count ->
    [one] { $count } alteração enviada.
   *[other] { $count } alterações enviadas.
    }
sync-got = { $count ->
    [one] { $count } alteração recebida.
   *[other] { $count } alterações recebidas.
    }
sync-sent-got = { $sent } alterações enviadas e { $got } recebidas.
sync-merged = { $count ->
    [one] Alterações de outro dispositivo mescladas em { $count } nota.
   *[other] Alterações de outro dispositivo mescladas em { $count } notas.
    }
sync-kept-both = { $count ->
    [one] As duas versões de { $count } nota alterada também em outro dispositivo foram mantidas. Escolha o que manter pelo ícone da nuvem.
   *[other] As duas versões de { $count } notas alteradas também em outros dispositivos foram mantidas. Escolha o que manter pelo ícone da nuvem.
    }
sync-synced-vaults = { $count ->
    [one] { $count } cofre sincronizado.
   *[other] { $count } cofres sincronizados.
    }
sync-ago = Sincronizado { $ago }.
sync-just-now = Sincronizado agora há pouco.
share-ended = { $name } não compartilha mais este cofre com você. As notas dele ficam neste computador.
share-read-only = Compartilhado por { $name }, para ler. Uma nota que você alterar aqui fica neste computador.
share-by = Compartilhado por { $name }.

## Rivet Shell's Notes plugin: an item on the desktop's panel with a menu, and entries in the
## launcher. Plugins and Notes in "Plugins, Notes" are the shell's Settings page and its card.

shell-no-vault = Nenhum cofre escolhido
shell-choose-vault = Escolher um cofre…
shell-choose-vault-sub = Abre as Configurações; fica em Plugins, Notes
shell-todos-count = Tarefas · { $count }
shell-no-todos = Nenhuma tarefa aberta
shell-more = Mais { $count } no Notes…
shell-latest = Notas recentes
shell-open = Abrir { $name }
shell-in = Em { $name }
shell-tooltip-due = { $count ->
    [one] { $name } · { $count } tarefa vencendo
   *[other] { $name } · { $count } tarefas vencendo
    }
shell-due-today = { $count ->
    [one] { $count } tarefa vence hoje
   *[other] { $count } tarefas vencem hoje
    }
shell-new-failed = Não foi possível criar a nota
shell-just-now = agora há pouco
shell-minutes-ago = há { $count } min
shell-hours-ago = há { $count } h
shell-yesterday = ontem
shell-days-ago = { $count ->
    [one] há { $count } dia
   *[other] há { $count } dias
    }

## Resolving a note changed on two devices: both versions were kept, the second as a
## "conflict copy". The person keeps one, both, or parts of each.

resolve-this-computer = Este computador
resolve-another-device = Outro dispositivo
resolve-whose-mine = a versão deste computador
resolve-whose-other = a versão do outro dispositivo
resolve-whose-device = a versão de { $device }
resolve-set-aside = A versão de { $device } de { $day } foi deixada de lado.
resolve-same = As duas versões eram iguais, então a cópia foi para a Lixeira.
resolve-note-has-all = A nota já tinha tudo o que estava na cópia, então a cópia foi para a Lixeira.
resolve-copy-has-all = A cópia tinha tudo o que estava na nota e mais, então agora ela é a nota.
resolve-note-gone = A nota tinha sumido, então a cópia dela agora é a nota.
resolve-all-done = { $count ->
    [one] { $count } conflito resolvido sem perder nada.
   *[other] { $count } conflitos resolvidos sem perder nada.
    }
resolve-all-left = { $count ->
    [one] { $count } precisa da sua escolha.
   *[other] { $count } precisam da sua escolha.
    }
resolve-undone = As duas versões foram restauradas.
resolve-kept-both = As duas foram mantidas. A outra versão agora é uma nota separada.
resolve-kept-both-named = As duas foram mantidas. A outra versão agora é a nota { $name }.
resolve-kept = { $whose } foi mantida. A outra está na Lixeira.
resolve-kept-parts = As partes escolhidas foram mantidas. As duas versões anteriores estão na Lixeira.
resolve-banner-copy = Esta é { $whose }, mantida quando a nota mudou em dois dispositivos.
resolve-banner-note = Esta nota foi alterada em dois dispositivos, e as duas versões foram mantidas.
resolve-resolve = Resolver
resolve-not-now = Agora não
resolve-title = Duas versões de { $name }
resolve-line = Mantenha uma versão, as duas, ou marque as partes a manter de cada uma.
resolve-keep-this = Manter esta
resolve-keep-whose = Manter { $whose }
resolve-not-in-version = Não está nesta versão
resolve-all-chosen = Cada parte diferente tem uma escolha.
resolve-parts-differ = { $count ->
    [one] { $count } parte é diferente. Marque o lado a manter, ou os dois.
   *[other] { $count } partes são diferentes. Marque em cada uma o lado a manter, ou os dois.
    }
resolve-parts-left = { $left } das { $count } partes diferentes ainda precisam de uma escolha.
resolve-keep-parts = Manter partes escolhidas
resolve-keep-parts-tip = Primeiro marque um lado em cada parte diferente.
resolve-keep-both = Manter as duas
resolve-keep-both-tip = Mantém { $whose } como uma nota separada.

## Journal blocks, links and the reading view.

journal-links-updated = { $count ->
    [one] { $count } link para este título atualizado.
   *[other] { $count } links para este título atualizados.
    }
journal-links-undone = O título e os links dele foram restaurados.
msg-block-gone = Esse bloco não está mais nesta nota.
msg-heading-gone = Esse título não está mais nesta nota.
msg-today-already = Esta já é a nota de hoje.
msg-today-open-failed = Não foi possível abrir a nota de hoje.
msg-today-add-failed = Não foi possível adicionar à nota de hoje.
msg-migrated = Migrada para a nota de hoje.
bullet-links = { $count ->
    [one] { $count } link
   *[other] { $count } links
    }
link-block-gone = Esse bloco não está mais em { $note }.
link-heading-gone = Esse título não está mais em { $note }.
drop-to-top = Solte para adicionar à raiz do cofre
drop-to-folder = Solte para adicionar a “{ $folder }”
drop-add-failed = Não foi possível adicionar { $path }: { $error }
pasted-name = Colado { $stamp }
pasted-failed = Não foi possível salvar a imagem colada: { $error }
read-open-link = Abrir { $name }
read-tag-tip = Mostrar notas com esta tag
read-picture = Imagem: { $name }
read-copy-code = Copiar o código
read-code-copied = Código copiado
read-back = ‹ Voltar
read-back-tip = Voltar (Backspace)
read-empty = Esta nota está vazia.
read-no-note = Não há nenhuma nota “{ $name }” neste cofre.
read-link-refused = O Notes não abre esse tipo de link.
read-link-ask-title = Abrir este link em outro aplicativo?
read-link-ask-open = Abrir
read-link-ask-always = Sempre abrir links { $kind }:
read-file-refused = O Notes não abre { $name }. Ele está fora deste cofre, ou abri-lo poderia executá-lo.
spell-looking = Procurando sugestões…
spell-none = Nenhuma sugestão
spell-add = Adicionar ao dicionário
spell-ignore = Ignorar
zen-leave = Sair do modo zen
zen-leave-tip = F12 ou Esc
template-read-failed = Não foi possível ler o modelo. Ele pode ter sido movido ou excluído.
template-new-failed = Não foi possível criar a nota. Verifique se você pode gravar nesta pasta. ({ $error })

## Share Note: a link anyone can read the note at, made by Burrow Bubble.

share-title = Compartilhar nota
share-asking = Perguntando ao Burrow Bubble…
share-not-paired = Este computador não está mais pareado com o Burrow Bubble. Pareie nas Preferências.
share-by-link = Compartilhar por link
share-by-link-line = Qualquer pessoa com o link pode lê-la
share-here-only = Só este computador consegue abrir o endereço deste servidor
share-copy-link = Copiar link
share-copied = Copiado
share-expires = O link expira
share-never = Nunca
share-in-days = { $count ->
    [one] Em { $count } dia
   *[other] Em { $count } dias
    }
share-expires-on = Em { $date }, { $time }
share-new-link = Link novo
share-new-link-tip = O link antigo para de funcionar
share-done = Concluído

## The graph: notes as dots, links as lines between them.

graph-image = Grafo das notas e dos links entre elas
graph-vault = Cofre
graph-this-note = Esta nota
graph-one-link = 1 link
graph-two-links = 2 links
graph-close = Fechar o grafo (Esc)
graph-filters = O que o grafo mostra
graph-tags = Tags como nós
graph-orphans = Notas sem links
graph-templates = Modelos
graph-daily = Notas diárias
graph-folder-colors = Cor por pasta
graph-find = Encontrar uma nota
graph-none = Nenhuma nota para mostrar com estes filtros
graph-open-page = Abrir na página do grafo
graph-no-links = Nenhum link ainda

## The / menu: typing / in a note offers blocks to add, each with a short line under it.

slash-h1 = Título 1
slash-h1-hint = Título grande de seção
slash-h2 = Título 2
slash-h2-hint = Título médio
slash-h3 = Título 3
slash-h3-hint = Título pequeno
slash-bullet = Lista com marcadores
slash-bullet-hint = Uma lista simples
slash-numbered = Lista numerada
slash-numbered-hint = Uma lista com números
slash-journal = Bloco de diário
slash-journal-hint = Marcadores que recolhem, se movem e se vinculam
slash-todo = Tarefa
slash-todo-hint = Uma caixa para marcar
slash-super-todo = Supertarefa
slash-super-todo-hint = Uma tarefa com prazo e prioridade
slash-quote = Citação
slash-quote-hint = Destaca um trecho
slash-code = Bloco de código
slash-code-hint = Código, colorido conforme a linguagem
slash-divider = Divisor
slash-divider-hint = Uma linha de um lado a outro da página
slash-link = Link para nota
slash-link-hint = Vincula outra nota
slash-date = Data de hoje
slash-date-hint = Insere a data de hoje
slash-paragraph = Parágrafo
slash-paragraph-hint = Mais texto abaixo deste marcador
slash-table = Tabela
slash-table-hint = Linhas e colunas
cli-settings-failed = { $program }: não foi possível salvar as configurações: { $error }

## AI Tools in Preferences: what AI assistants can do in Rivet Notes. Each tool's name, then a
## line about it. A vault is a folder of notes.

tool-list_vaults = Listar os cofres
tool-list_vaults-about = Os cofres que o Rivet Notes conhece, os mais recentes primeiro, com a pasta de cada um e quantas notas ele tem.
tool-search = Pesquisar notas
tool-search-about = Encontra notas num cofre por palavras do título, caminho ou texto, por tag, ou pelos dois.
tool-open_note = Ler uma nota
tool-open_note-about = O Markdown de uma nota como está escrito, com o frontmatter, o título, as tags e as tarefas (cada uma com o número da linha).
tool-write_note = Escrever uma nota
tool-write_note-about = Cria uma nota, ou substitui todo o texto de uma nota, com este Markdown.
tool-tick_todo = Marcar ou desmarcar uma tarefa
tool-tick_todo-about = Marca uma tarefa de uma nota como feita, ou como não feita.

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page. Title Case.

action-new_note = Nota nova…
action-new_from_template = Nota nova a partir de modelo…
action-daily_note = Nota diária
action-new_folder = Criar pasta nova…
action-rename = Renomear nota…
action-trash = Mover nota para a Lixeira…
action-super_todo = Tornar supertarefa
action-insert_template = Inserir modelo…
action-copy_block_link = Copiar link do bloco
action-bold = Negrito
action-italic = Itálico
action-strikethrough = Tachado
action-inline_code = Código em linha
action-link = Link
action-heading_1 = Título 1
action-heading_2 = Título 2
action-heading_3 = Título 3
action-plain_text = Texto normal
action-bulleted_list = Lista com marcadores
action-numbered_list = Lista numerada
action-todo_list = Lista de tarefas
action-tick_todo = Marcar tarefa
action-quote = Citação
action-code_block = Bloco de código
action-journal_block = Bloco de diário
action-reading_view = Modo de leitura
action-graph = Grafo
action-switch_panels = Trocar pastas e tags
action-peek = Peek
action-reload = Recarregar cofre

## The Keyboard page: group headings, and keys that can't be changed.

group-note = Nota
group-format = Formatar
group-journal-blocks = Blocos de diário
group-reading-view = Modo de leitura
key-back-forward = Voltar / avançar
keys-mouse-side-buttons = Botões laterais do mouse
key-close-the-reading-view = Fechar o modo de leitura
key-back = Voltar
key-scroll = Rolar
key-scroll-a-page = Rolar uma página
key-top-bottom = Início / fim
key-indent-outdent-a-bullet = Aumentar / diminuir o recuo de um marcador
key-move-a-bullet-up-down = Mover um marcador para cima / baixo
key-fold-unfold-a-bullet = Recolher / expandir um marcador
key-select-a-bullet = Selecionar um marcador
keys-click-its-dot = Clicar no ponto dele
key-select-the-bullet-above-below = Selecionar o marcador acima / abaixo
key-open-the-selected-bullet-s-menu = Abrir o menu do marcador selecionado
keys-shift-f10-or-menu = Shift+F10 ou Menu
key-let-go-of-the-selected-bullet = Soltar o marcador selecionado
key-zoom-into-a-bullet = Ampliar um marcador
keys-ctrl-click-its-dot = Ctrl+clique no ponto dele
key-zoom-into-out-of-a-bullet = Ampliar / afastar um marcador
key-zoom-out-one-level = Afastar um nível
key-zoom-all-the-way-out = Afastar totalmente
keys-ctrl-esc-or-shift-esc = Ctrl+Esc (ou Shift+Esc)
slash-blocks = Blocos
read-picture-shown = [imagem: { $name }]
resolve-keep-part = Manter esta parte de { $who }

## Putting a conflict copy away, when a file can't be changed. $name is a note's file name.

conflict-put-back-failed = Não foi possível restaurar { $name }: { $error }
conflict-trash-failed = Não foi possível mover { $name } para a Lixeira: { $error }
conflict-save-failed = Não foi possível salvar { $name }: { $error }
conflict-read-failed = Não foi possível ler { $name }: { $error }
conflict-rename-failed = Não foi possível renomear { $name }: { $error }
resolve-same-lines = { $count ->
    [one] Mais { $count } linha igual
   *[other] Mais { $count } linhas iguais
    }
journal-copied-bullet-link = Link para este marcador copiado.
journal-copied-heading-link = Link para este título copiado.
journal-copied-block-link = Link para este bloco copiado.
