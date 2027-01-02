# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-ftp --help and what the commands print. Keep the commands, options, NAME, ADDRESS, KEY, FOLDER, TEXT and COMMAND as they are.

help =
    Rivet FTP: copie arquivos de e para servidores por SFTP, FTP e FTPS, lado a lado

    Uso:
      rivet-ftp                          Abre a janela
      rivet-ftp open NAME                Abre a janela e conecta
      rivet-ftp list                     Mostra as conexões salvas
      rivet-ftp add NAME ADDRESS [opções]
                                         Salva uma conexão, por exemplo
                                           rivet-ftp add "Work site" sftp://me@example.com/var/www
          --key KEY                      Chave SSH para entrar: um nome de
                                         rivet-ftp keys (id_ed25519) ou um arquivo
          --local FOLDER                 Pasta a abrir neste computador
          --note TEXT                    Uma anotação para você
          --category NAME                Um grupo para ela na barra lateral
          --replace                      Substitui uma conexão com o mesmo nome
          --implicit                     FTPS com TLS desde o início (porta 990)
          --active                       Modo ativo do FTP: o servidor conecta de volta
      rivet-ftp remove NAME              Esquece uma conexão
      rivet-ftp show NAME                Tudo o que está salvo sobre uma conexão
      rivet-ftp url NAME                 O endereço dela, para outros programas
      rivet-ftp ssh NAME [COMMAND...]    Entra com ssh, na pasta remota salva
                                         (ou executa COMMAND lá)
      rivet-ftp sftp NAME                Abre a linha de comando do sftp lá
      rivet-ftp keys                     Suas chaves SSH e quais conexões as usam
      rivet-ftp shell-plugin             Roda como o plugin de FTP do Rivet Shell (o shell inicia isto)
      rivet-ftp mcp                      Oferecer suas ferramentas a assistentes de IA pela entrada e saída padrão
      rivet-ftp --install-desktop-entry  Adiciona o Rivet FTP ao lançador de apps (para este usuário)
      rivet-ftp ssh-config               Como chegar às conexões salvas pelo nome a partir de
                                         ssh, scp, rsync e git

      ssh e sftp aceitam --print para mostrar o comando em vez de executá-lo.
      NAME pode ser o nome ou a forma curta dele no ssh ("Work site" ou work-site).

    Os endereços são como sftp://usuário@servidor:porta/pasta, ftp://… ou ftps://…;
    usuário@servidor sozinho significa SFTP. As senhas nunca são salvas no arquivo de conexões
    (~/.config/rivet-ftp/connections.conf); os logins SSH usam suas chaves ou o agente ssh.
cli-added = Adicionado { $path }
error-no-program = não foi possível encontrar este programa: { $error }
error-write = não foi possível gravar { $path }: { $error }
error-window = não foi possível abrir a janela: { $error }
cli-cant-save = não foi possível salvar { $path }: { $error }
cli-removed = "{ $name }" removida.
cli-which = qual conexão? (rivet-ftp { $command } NAME)
cli-one-name = rivet-ftp { $command } aceita um nome só; coloque nomes com espaços entre aspas
cli-sftp-no-command = sftp não aceita comando; use rivet-ftp ssh NAME COMMAND
cli-cant-start = não foi possível iniciar { $command }: { $error }
cli-ssh-config-kept = { $count ->
    [one] O Rivet FTP mantém uma configuração do ssh com sua { $count } conexão SFTP em
   *[other] O Rivet FTP mantém uma configuração do ssh com suas { $count } conexões SFTP em
}
cli-ssh-config-add = Para chegar a elas pelo nome a partir de ssh, scp, rsync e git, adicione esta linha perto do início de ~/.ssh/config:
cli-ssh-config-example = Depois, por exemplo:  { $command }
cli-unknown-command = comando desconhecido "{ $command }" (veja rivet-ftp --help)
cli-needs-value = { $option } precisa de um valor
cli-unknown-option = opção desconhecida { $option }
cli-add-usage = uso: rivet-ftp add NAME ADDRESS (por exemplo: rivet-ftp add "Work site" sftp://me@example.com/var/www)
cli-key-sftp = --key é para conexões SFTP (SSH)
cli-implicit-ftps = --implicit é para conexões FTPS
cli-active-ftp = --active é para conexões FTP e FTPS
cli-no-key-file = não há arquivo de chave { $path } (veja rivet-ftp keys)
cli-saved = "{ $name }" salva ({ $address }).
cli-log-in-with = Entre com:  { $command }
cli-no-keys = Nenhuma chave SSH em { $folder }. Crie uma no Rivet FTP (Preferências, Chaves SSH) ou com ssh-keygen.
cli-col-key = CHAVE
cli-col-type = TIPO
cli-col-passphrase = FRASE SECRETA
cli-col-agent = AGENTE
cli-col-used-by = USADA POR
cli-yes = sim
cli-no = não
cli-none-saved = Nenhuma conexão salva ainda. Adicione uma com:
cli-col-name = NOME
cli-col-address = ENDEREÇO
cli-show-address = Endereço
cli-show-type = Tipo
cli-show-server = Servidor
cli-show-server-port = { $server }  (porta { $port })
cli-show-user = Usuário
cli-show-key = Chave SSH
cli-show-remote = Remota
cli-show-local = Local
cli-show-category = Categoria
cli-show-note = Anotação
cli-show-tls = Criptografia
cli-show-mode = Modo
cli-show-from-terminal = De um terminal: { $command }   (ou { $alias } com a linha Include; veja rivet-ftp ssh-config)
cli-not-found-none = nenhuma conexão chamada "{ $name }" (nenhuma salva ainda)
cli-not-found = nenhuma conexão chamada "{ $name }"; salvas: { $saved }

## The window: the two panes, the saved connections beside them and the transfers under them. "This computer" is the person's own computer; "the server" is the one connected to.

side-connections = Conexões
side-empty = Nenhuma conexão salva
side-empty-line = Adicione uma com o botão +
tip-new-connection = Nova conexão
cat-collapse = Recolher
cat-expand = Expandir
cat-new-here = Nova conexão aqui…
cat-rename = Renomear categoria…
cat-name =
    { $name }, { $count ->
        [one] { $count } conexão
       *[other] { $count } conexões
    }
cat-tip-open = Clique para recolher · clique direito para mais
cat-tip-closed = Clique para abrir · clique direito para mais
conn-connect = Conectar
conn-connect-tab = Conectar em nova aba
conn-edit = Editar…
conn-copy-ssh = Copiar comando SSH
conn-move = Mover para categoria
conn-category-none = Nenhuma
conn-new-category = Nova categoria…
conn-remove = Remover
conn-tip-server = Servidor
conn-tip-type = Tipo
conn-tip-type-port = { $kind }, porta { $port }
conn-tip-key = Chave SSH
conn-tip-remote = Pasta do servidor
conn-tip-local = Pasta local
pane-local = Este computador
pane-server = Servidor
state-connecting = Conectando…
state-connected = Conectado
state-not-connected = Não conectado
state-at = { $state }: { $address }
tip-refresh = Recarregar
tip-up = Subir uma pasta
filter-local = Filtrar esta pasta
filter-server = Filtrar a pasta do servidor
column-name = Nome
column-size = Tamanho
column-modified = Modificado
pane-not-connected-line = Escolha uma conexão salva ou digite um endereço acima
pane-cant-open = Não foi possível abrir esta pasta
pane-no-match = Nada corresponde
pane-empty = Esta pasta está vazia
pane-local-name = Arquivos neste computador
pane-server-name = Arquivos no servidor
drop-upload = Solte para enviar
drop-download = Solte para baixar
pane-items = { $count ->
    [one] { $count } item
   *[other] { $count } itens
}
pane-selected = { $selected ->
    [one] { $selected } de { $count } selecionado
   *[other] { $selected } de { $count } selecionados
}
send-upload = Enviar
send-download = Baixar
tip-connect-first = Conecte-se a um servidor primeiro
tip-select-first = Selecione arquivos primeiro
path-name = Caminho
path-type = Digite um caminho
crumb-home = Pasta pessoal
crumb-file-system = Sistema de arquivos
kind-folder = Pasta
items = { $count ->
    [one] { $count } item
   *[other] { $count } itens
}
date-recent = { $day }/{ $month } { $time }
date-old = { $day }/{ $month }/{ $year }
date-full = { $date }, { $time }

## Right-clicking files.

item-open = Abrir
item-open-with = Abrir com
item-no-apps = Nenhum app para este tipo de arquivo
item-upload-one = Enviar "{ $name }"
item-upload-many = { $count ->
    [one] Enviar { $count } item
   *[other] Enviar { $count } itens
}
item-download-one = Baixar "{ $name }"
item-download-many = { $count ->
    [one] Baixar { $count } item
   *[other] Baixar { $count } itens
}
item-properties = Propriedades
item-new-folder = Criar nova pasta…
item-reload = Recarregar
item-select-all = Selecionar tudo

## The transfers under the panes.

status-transfers = Transferências
status-editing = Editando
status-editing-files = { $count ->
    [one] { $count } arquivo, salvo de volta no servidor
   *[other] { $count } arquivos, salvos de volta no servidor
}
queue-title = Transferências
queue-to-go = { $count ->
    [one] falta { $count }
   *[other] faltam { $count }
}
queue-done = { $count ->
    [one] { $count } concluída
   *[other] { $count } concluídas
}
queue-failed = { $count ->
    [one] { $count } falhou
   *[other] { $count } falharam
}
queue-clear = Limpar concluídas
queue-retry-failed = Tentar de novo as que falharam
queue-empty = Nenhuma transferência ainda
queue-empty-line = Arraste arquivos entre os painéis ou use Enviar e Baixar
job-done = Concluído
job-took = { $what } em { $time }
job-speed = { $speed }/s
job-of = { $got } de { $total }
job-left = faltam { $time }
job-uploading = Enviando · { $time }
job-downloading = Baixando · { $time }
job-waiting = Aguardando
job-to = para { $folder }
job-from-to =
    De { $from }
    Para { $to }
job-upload-name = Enviar { $name }, { $status }
job-download-name = Baixar { $name }, { $status }
job-retry = Tentar de novo
job-retry-elsewhere = Conecte-se a { $server } para tentar de novo
job-remove = Remover da lista
job-disconnected = Desconectado
time-under-second = menos de um segundo
time-s = { $s } s
time-min-s = { $min } min { $s } s
time-h-min = { $h } h { $min } min

## The toolbar and the tabs.

toolbar-name = Barra de ferramentas
toolbar-customize = Personalizar barra de ferramentas…
toolbar-reset = Redefinir barra de ferramentas
quick-tip = Conectar sem salvar
quick-tip-keys = Conectar sem salvar ({ $keys } para digitar um endereço)
quick-hint = usuário@servidor  ou  sftp://usuário@servidor:porta/pasta
quick-name = Endereço para conectar
tip-disconnect = Desconectar
tip-connections = Conexões salvas
tip-transfers = Transferências
tip-hidden = Mostrar arquivos ocultos
tip-up-active = Subir uma pasta no painel ativo
tip-reload-active = Recarregar o painel ativo
tip-home = Sua pasta pessoal
tip-server-home = A pasta pessoal do servidor
tip-new-folder = Nova pasta no painel ativo
tip-upload = Enviar a seleção
tip-download = Baixar a seleção
tip-edit = Abrir o arquivo do servidor em um editor
tip-new-tab = Nova aba
tab-connecting = Conectando a { $address }
tab-asking = Aguardando sua resposta: abra a aba
tab-waiting = { $count ->
    [one] { $count } transferência em andamento
   *[other] { $count } transferências em andamento
}

## The menu bar.

menu-file = Arquivo
menu-edit = Editar
menu-view = Exibir
menu-go = Ir
menu-transfer = Transferir
menu-help = Ajuda
menu-button = Menu
menu-connect-to = Conectar a
menu-close-tab = Fechar aba
menu-close-tab-disconnect = Fechar aba (desconectar)
menu-sort = Ordenar itens
menu-sort-name = Por nome
menu-sort-size = Por tamanho
menu-sort-modified = Por data de modificação

## The connection editor.

form-new-title = Nova conexão
form-edit-title = Editar conexão
form-line = Salva para esta janela e para o rivet-ftp no terminal
form-name = Nome
form-name-hint = Site do trabalho
form-category = Categoria
form-categories = Categorias em uso
form-server = Servidor
form-type = Tipo
form-sftp-tip = Arquivos por SSH: suas chaves e o agente ssh
form-ftps-tip = FTP sobre TLS (criptografado)
form-ftp-tip = FTP simples (nada é criptografado)
form-tls = Criptografia
form-tls-explicit = Explícita
form-tls-explicit-tip = Inicia o TLS depois de conectar (AUTH TLS), geralmente na porta 21
form-tls-implicit = Implícita
form-tls-implicit-tip = TLS desde o início, geralmente na porta 990
form-mode = Modo
form-mode-passive = Passivo
form-mode-passive-tip = Este computador abre cada conexão de dados, o que funciona com a maioria dos roteadores
form-mode-active = Ativo
form-mode-active-tip = O servidor conecta de volta a este computador para os dados
form-address = Endereço
form-port-hint = Porta { $port }
form-user = Usuário
form-user-hint = Seu nome de usuário lá
form-key = Chave SSH
form-key-auto = Automática: agente ssh e chaves de sempre
form-key-other = Outro arquivo
form-key-other-pick = Outro arquivo…
form-key-passphrase = frase secreta
form-key-new = Nova chave…
form-password = Senha
form-password-saved = Salva no seu chaveiro
form-forget = Esquecer
form-forget-tip = Remove a senha e a frase secreta salvas
form-password-hint = Pedida ao conectar
form-folders = Pastas
form-remote = No servidor
form-remote-hint = Sua pasta pessoal lá
form-local = Neste computador
form-local-hint = Sua pasta pessoal
form-sftp-line = Entra com suas chaves SSH ou o agente ssh, como o ssh faz.
form-save-connect = Salvar e conectar
form-save = Salvar
form-no-name = Dê um nome à conexão.
form-no-address = Digite o endereço do servidor.
form-bad-port = "{ $port }" não é um número de porta.
form-exists = Já existe uma conexão chamada "{ $name }".
field-name = Nome
field-category = Categoria
field-address = Endereço
field-port = Porta
field-user = Usuário
field-key = Arquivo de chave SSH
field-remote = Pasta no servidor
field-local = Pasta neste computador
field-file-name = Nome do arquivo
field-comment = Comentário
field-password = Senha
field-text = Texto

## Making an SSH key.

key-title = Nova chave SSH
key-line = Salva em ~/.ssh, criada pelo ssh-keygen
key-file-name = Nome do arquivo
key-ed25519-tip = Pequena, rápida e segura: a escolha comum
key-rsa-tip = Para servidores antigos que não conhecem Ed25519
key-comment = Comentário
key-passphrase = Frase secreta
key-passphrase-hint = Opcional, recomendada
key-repeat = Repita
key-passphrase-line = Uma frase secreta protege a chave se alguém a copiar.
key-create = Criar chave
key-different = As duas frases secretas são diferentes.

## Asking for a password, Properties and the other questions.

ask-password = Senha para { $target }
ask-passphrase = Frase secreta da chave { $key }
ask-passphrase-hint = Frase secreta da chave
ask-line = Para conectar a { $name }
ask-wrong = Não deu certo. Tente de novo.
ask-remember = Lembrar no chaveiro
ask-no-keyring = Instale o secret-tool (libsecret) para guardar senhas no seu chaveiro.
info-kind-local = { $kind }, neste computador
info-kind-server = { $kind }, no servidor
info-size-bytes = { $size } ({ $bytes } bytes)
info-where = Local
info-owner = Dono
info-owner-group = { $owner } (grupo { $group })
info-permissions = Permissões
perm-read = Ler
perm-write = Gravar
perm-open = Abrir
perm-run = Executar
perm-owner = Dono
perm-group = Grupo
perm-everyone = Todos
perm-recursive = Também para tudo o que há dentro
perm-recursive-line = As pastas de dentro também recebem Abrir onde puderem ser lidas, para continuarem utilizáveis.
apply = Aplicar
close = Fechar
cancel = Cancelar
create = Criar
rename = Renomear
delete = Excluir
clash-one-server = "{ $name }" já está no servidor
clash-one-local = "{ $name }" já está neste computador
clash-many-server = { $count ->
    [one] { $count } item já está no servidor
   *[other] { $count } itens já estão no servidor
}
clash-many-local = { $count ->
    [one] { $count } item já está neste computador
   *[other] { $count } itens já estão neste computador
}
clash-line = Compare-os e escolha o que fazer.
clash-from-local = Deste computador
clash-from-server = Do servidor
clash-on-server = No servidor
clash-on-local = Neste computador
clash-newer = Mais novo
clash-same = Mesmo tamanho e horário: provavelmente o mesmo arquivo.
clash-same-time = Mesmo horário, tamanho diferente.
clash-replace = Substituir
clash-replace-all = Substituir tudo
clash-replace-older = Substituir os mais antigos
clash-replace-older-tip = Substitui só o que for mais antigo do que você está enviando
clash-skip = Pular estes
clash-keep = Manter os de lá
ask-new-folder = Nova pasta
ask-folder-name = Nome da pasta
ask-rename = Renomear
ask-new-name = Novo nome
ask-delete-one = Excluir "{ $name }" do servidor?
ask-delete-many = { $count ->
    [one] Excluir { $count } item do servidor?
   *[other] Excluir { $count } itens do servidor?
}
ask-delete-line = Isso não pode ser desfeito, e as pastas vão junto com tudo o que há nelas.
ask-new-category = Nova categoria
ask-category-for = Para { $name }
ask-category-hint = Clientes, Laboratório em casa, …
ask-rename-category = Renomear categoria
ask-rename-category-line = Se ficar vazia, as conexões saem dela.
ask-category-name = Nome da categoria
ask-conflict = "{ $name }" mudou no servidor
ask-conflict-yes = Substituir a cópia do servidor
ask-conflict-line = Alguém o alterou desde que você o abriu.
ask-conflict-no = Agora não

## Editing server files in a desktop app.

edit-editing = Editando
edit-tip =
    { $path } em { $server }
    Cópia: { $copy }
edit-in-app = no { $app } · { $server }
edit-stop = Parar
edit-stop-tip = Para de enviar os salvamentos ao servidor e exclui a cópia
edit-opening = Abrindo
edit-saving = Salvando no servidor
edit-open-tip = Mostrar de novo no editor
edit-saved-at = Salvo no servidor às { $time }
edit-saves-go = Os salvamentos vão para o servidor
edit-paused-dirty = Há alterações esperando: reconecte para salvá-las
edit-paused = Reconecte para salvar as alterações
edit-try-again = Tentar de novo
edit-not-saved = Não salvo
edit-cant-download = Não foi possível baixar: { $error }
edit-cant-open = Não foi possível abrir o { $app }: { $error }
edit-cant-save = Não foi possível salvar no servidor: { $error }
edit-cant-check = Não foi possível verificar a cópia do servidor: { $error }
edit-disconnected = Desconectado antes de abrir
preview-open-with = Abrir com { $app }
preview-edit-in = Editar no { $app }

## The status bar.

said-copied-command = Copiado: { $command }
said-copied = { $text } copiado
said-copied-key = Chave pública de { $name } copiada
said-removed = "{ $name }" removida.
said-saved = "{ $name }" salva.
said-saved-no-password = "{ $name }" salva, mas não a senha: { $error }
said-made-key = Chave { $name } criada.
said-cant-save = Não foi possível salvar: { $error }
said-no-folder = Não existe a pasta { $path }
said-cant-open-it = Não foi possível abrir: { $error }
said-no-connection = Nenhuma conexão salva chamada "{ $name }".
said-connecting = Conectando a { $target }…
said-connected = Conectado a { $target }.
said-connected-no-keyring = Conectado, mas não foi possível salvar no chaveiro: { $error }
said-disconnected = Desconectado de { $name }.
said-cant-delete = Não foi possível excluir "{ $name }": { $error }
said-that-failed = Falhou: { $error }
said-cant-read = Não foi possível ler esta pasta. Pressione F5 para tentar de novo.
said-connect-first = Conecte-se a um servidor primeiro.
said-skipped = { $count ->
    [one] { $count } item que já estava lá foi pulado.
   *[other] { $count } itens que já estavam lá foram pulados.
}
said-bad-folder-name = O nome de uma pasta não pode ser vazio nem conter /.
said-cant-make-folder = Não foi possível criar a pasta: { $error }
said-made-folder = Pasta "{ $name }" criada.
said-exists = "{ $name }" já existe lá.
said-cant-rename = Não foi possível renomear: { $error }
said-renamed = Renomeado para "{ $name }".
said-deleted-one = "{ $name }" excluído.
said-deleted-many = { $count ->
    [one] { $count } item excluído.
   *[other] { $count } itens excluídos.
}
said-deleting = Excluindo "{ $name }"…
said-permissions = Permissões de "{ $name }" alteradas.
said-cant-permissions = Não foi possível alterar as permissões: { $error }
said-no-editor = Nenhum app abre "{ $name }". Escolha um em Abrir com ou defina um editor nas Preferências.
said-cant-make-copy = Não foi possível criar uma pasta para a cópia: { $error }
said-opening = Abrindo { $name }…
said-editing = Editando { $name } no { $app }. Os salvamentos voltam para o servidor.
said-saved-edit = { $name } salvo no servidor.
said-no-preview = Não há visualização para "{ $name }".
said-cant-make-preview = Não foi possível criar uma pasta para a visualização: { $error }
said-cant-open-window = Não foi possível abrir uma janela: { $error }
said-cant-open-terminal = Não foi possível abrir um terminal: { $error }
said-cert-not-trusted = Não conectou: o certificado de { $server } não é confiável.

## Preferences.

page-toolbar = Menu e barra de ferramentas
page-transfers = Transferências
page-connections = Conexões
page-keys = Chaves SSH
prefs-appearance-about = O estilo, as cores e o tamanho do texto, e o que a janela mostra
prefs-toolbar-about = Se a barra de menus aparece, e os botões da barra de ferramentas
prefs-transfers-about = O que acontece ao enviar, editar ou excluir arquivos
prefs-connections-about = Seus servidores salvos, e como chegar a eles por um terminal
prefs-keys-about = As chaves com que você entra nos servidores
prefs-keyboard-about = Clique em uma linha para mudar as teclas dela
about-line = Transfira arquivos para seus servidores e deles, lado a lado.
prefs-window = Janela
prefs-show-sidebar = Conexões salvas ao lado dos painéis
prefs-show-queue = Transferências abaixo dos painéis
prefs-show-hidden = Arquivos ocultos
prefs-menubar = Barra de menus
prefs-show-menubar = Mostrar a barra de menus
prefs-menubar-hint = Oculta, os menus dela vão para o botão de menu da barra de ferramentas (Ctrl+M).
prefs-toolbar = Barra de ferramentas
prefs-toolbar-hint = Os botões antes de Conexão rápida ficam à esquerda dela, e o resto à direita.
prefs-sending = Envio de arquivos
prefs-on-exists = Se já estiver lá
prefs-ask = Perguntar
prefs-skip = Pular
prefs-double-click = Clique duplo em um arquivo
prefs-double-click-sends = Envia para o outro lado
prefs-double-click-selects = Só seleciona
prefs-speed = Limite de velocidade
prefs-speed-name = Limite de velocidade em Kbit/s
prefs-speed-off = Desligado
prefs-speed-hint = 0 deixa as transferências sem limite; um limite vale para novas conexões.
prefs-clear-finished = Remover da lista as transferências concluídas
prefs-editing = Edição de arquivos do servidor
prefs-editor = Abrir com
prefs-editor-default = O app padrão de cada tipo
prefs-editor-hint = Abra um arquivo do servidor com F4, e cada salvamento volta ao servidor.
prefs-deleting = Exclusão
prefs-confirm-delete = Perguntar antes de excluir arquivos no servidor
prefs-delete-hint = Arquivos excluídos em um servidor não podem ser recuperados.
prefs-local = Este computador
prefs-start-in = Começar em
prefs-start-last = Onde você parou
prefs-start-hint = Uma conexão salva com pasta local própria sempre abre lá.
prefs-saved = Conexões salvas
prefs-saved-none = Nenhuma ainda.
prefs-saved-key = chave { $key }
prefs-saved-usual-keys = chaves de sempre
prefs-terminal = De um terminal
prefs-terminal-ssh = Entrar com ssh
prefs-terminal-include = Usar ssh, scp, rsync e git comuns
prefs-terminal-hint = Coloque a linha Include perto do início de ~/.ssh/config.
prefs-kept = Onde ficam guardadas
prefs-kept-hint = Texto simples que só você pode ler, sem senhas.
prefs-copy = Copiar
prefs-copy-tip = Copiar para a área de transferência
prefs-keys = Suas chaves
prefs-keys-looking = Procurando em ~/.ssh…
prefs-keys-none = Você ainda não tem chaves SSH.
prefs-keys-none-hint = Uma chave faz você entrar nos servidores sem senha.
prefs-key-passphrase = Frase secreta
prefs-key-no-passphrase = Sem frase secreta
prefs-key-agent = No agente ssh
prefs-key-unused = Não usada por nenhuma conexão salva
prefs-key-used = Usada por { $names }
prefs-key-copy = Copiar chave pública
prefs-key-copy-tip = Pode ser compartilhada: cole-a na lista de chaves de um servidor
prefs-key-add = Adicionar ao servidor
prefs-key-add-line = Abre um terminal: entre uma vez com sua senha
prefs-key-add-off = Salve uma conexão SFTP primeiro
prefs-keys-again = Procurar de novo
prefs-keys-again-tip = Ler ~/.ssh de novo
prefs-keys-how = Como as chaves são usadas
prefs-keys-how-1 = Escolha uma chave nas configurações de cada conexão; sem uma, o ssh tenta as chaves de sempre.
prefs-keys-how-2 = O Rivet FTP nunca envia uma chave privada para lugar nenhum.

## The actions keys can do: in the menus, Quick Actions and on the Keyboard page. Menu items are Title Case in English; use your language's convention.

action-new_folder = Criar nova pasta…
action-preview = Visualizar
action-open_in_editor = Abrir no editor
action-new_connection = Nova conexão…
action-quick_connect = Conexão rápida
action-edit_connection = Editar conexão…
action-disconnect = Desconectar
action-copy_location = Copiar local
action-rename = Renomear…
action-delete = Excluir do servidor…
action-hidden_files = Mostrar arquivos ocultos
action-sidebar = Conexões salvas
action-transfers = Transferências
action-sort_name = Ordenar por nome
action-sort_size = Ordenar por tamanho
action-sort_modified = Ordenar por data de modificação
action-sort_reversed = Ordem inversa
action-home = Pasta pessoal
action-server_home = Pasta pessoal do servidor
action-location = Local…
action-other_pane = Outro painel
action-upload = Enviar
action-download = Baixar
action-clear_finished = Limpar concluídas
action-about = Sobre o Rivet FTP

## Cards on the Keyboard page, named after the menus.

group-transfer = Transferir
group-help = Ajuda

## Keyboard page: keys that can't be changed.

key-move-through-the-list = Percorrer a lista
keys-up-down = Cima / Baixo
key-extend-the-selection = Ampliar a seleção
keys-shift-up-down = Shift+Cima / Baixo
key-open-a-folder-or-send-a-file-across = Abrir uma pasta ou enviar um arquivo para o outro lado

## The toolbar's buttons, as Preferences lists them on the Menu and Toolbar page.

toolbar-menu = Menu (quando a barra de menus está oculta)
toolbar-connections = Conexões salvas
toolbar-new-connection = Nova conexão
toolbar-quick-connect = Conexão rápida
toolbar-disconnect = Desconectar
toolbar-up = Subir
toolbar-refresh = Recarregar
toolbar-home = Pasta pessoal
toolbar-server-home = Pasta pessoal do servidor
toolbar-new-folder = Nova pasta
toolbar-upload = Enviar
toolbar-download = Baixar
toolbar-edit = Abrir no editor
toolbar-properties = Propriedades
toolbar-show-hidden = Mostrar arquivos ocultos
toolbar-transfers = Transferências
toolbar-preferences = Preferências
toolbar-separator = Separador
error-settings = não foi possível salvar as configurações: { $error }

## Why a connection to the server failed or ended.

sftp-refused-login = O servidor recusou o login. Confira o nome de usuário, a senha ou a chave, e se a chave foi adicionada ao servidor (Preferências, Chaves SSH, Adicionar ao servidor).
sftp-host-changed = A identidade do servidor mudou desde a última conexão, então o Rivet FTP parou. Se você esperava isso, remova a entrada antiga de ~/.ssh/known_hosts.
sftp-no-server = Não foi possível encontrar esse servidor. Confira o endereço.
sftp-refused = O servidor recusou a conexão. Confira o endereço e a porta.
sftp-timed-out = O servidor não respondeu a tempo.
sftp-closed = A conexão foi encerrada.
sftp-cant-start = não foi possível iniciar o sftp ({ $error }); o OpenSSH está instalado?
sftp-no-details = não foi possível ler os detalhes do arquivo
sftp-name-newline = O SFTP não aceita um nome com quebra de linha. Renomeie e tente de novo.

## Rivet Shell's FTP plugin: the panel item's menu and tooltip.

shell-none-yet = Nenhuma conexão ainda: adicione uma no Rivet FTP
shell-open = Abrir o Rivet FTP
shell-no-connections = Nenhuma conexão
shell-connections = { $count ->
    [one] { $count } conexão
   *[other] { $count } conexões
}

ftp-refused-login = O servidor recusou o login: { $error }
ftp-wants-password = O servidor pede uma senha.
ftp-no-tls = O servidor não quis criptografar a conexão: { $error }
ftp-tls-untrusted = Não foi possível confiar no certificado do servidor: { $error }
ftp-tls-failed = Não foi possível estabelecer uma conexão segura: { $error }
ftp-no-authorities = Este computador não tem autoridades certificadoras. Instale ca-certificates.
ftp-not-ftp = O servidor não respondeu como um servidor FTP.
ftp-data = Não foi possível transferir os dados: { $error }
ftp-short = A transferência parou antes do fim: chegaram { $got } de { $total } bytes.
ftp-bad-name = O FTP não consegue enviar um nome com quebra de linha.
ftp-too-deep = Estas pastas são fundas demais para seguir.

cert-ask = Confiar no certificado de { $server }?
cert-ask-line = Nenhuma autoridade garante esse certificado, então confira a impressão digital com quem administra o servidor.
cert-fingerprint = Impressão digital (SHA-256)
cert-trust = Confiar e conectar
cert-dont-connect = Não conectar
cert-changed = O certificado de { $server } mudou
cert-changed-line = Alguém pode estar escutando. Só confie no novo se quem administra o servidor o trocou.
cert-before = Confiável antes
cert-now = Agora
cert-trust-new = Confiar no novo

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = O que assistentes de IA podem usar e quando perguntam
tool-list_connections = Listar conexões salvas
tool-list_connections-about = Os servidores salvos no Rivet FTP: nome, endereço, tipo e pastas de cada um.
tool-list_folder = Listar uma pasta em um servidor
tool-list_folder-about = Os arquivos e pastas de uma pasta em um servidor salvo, com tamanhos e datas.
tool-download = Baixar de um servidor
tool-download-about = Copia um arquivo ou uma pasta de um servidor salvo para este computador.
tool-upload = Enviar para um servidor
tool-upload-about = Copia arquivos ou pastas deste computador para um servidor salvo, onde outros podem vê-los.
tool-open_connection = Abrir uma conexão no Rivet FTP
tool-open_connection-about = Abre a janela do Rivet FTP em uma conexão salva, para a pessoa usar.
