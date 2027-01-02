# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The window's views, in the toolbar and the View menu.

view-apps = Apps
view-plugins = Plugins
view-doctor = Doutor
view-cloud = Burrow Bubble
view-settings = Configurações
view-switch = Exibir

## The menus. Buttons and menu items are Title Case in English.

menu-file = Arquivo
menu-view = Exibir
menu-help = Ajuda
menu-button = Menu

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page.

action-check_for_updates = Procurar atualizações
action-update_all = Atualizar tudo
action-preferences = Configurações
action-introduction = Introdução
action-releases_page = Página de versões
action-about = Sobre o Rivet Manager

## The Keyboard page: keys that can't be changed, in the introduction tour.

group-introduction = Introdução
key-next-step = Próximo passo
key-step-back = Passo anterior
key-skip-it = Pular

## The toolbar and the status bar along the window's bottom.

search-apps = Buscar apps
doctor-check-again = Verificar de novo
status-looking = Procurando os apps da Rivetsoft…
status-check-failed = Não foi possível procurar atualizações: { $error }
status-up-to-date = Tudo está atualizado
status-pick-apps = Escolha os apps que quiser
status-updates-ready = { $count ->
    [one] { $count } atualização pronta
   *[other] { $count } atualizações prontas
}
status-checking = Verificando…
status-checked = Verificado { $ago }

## The Apps view.

apps-looking = Vendo o que está instalado…
filter-show = Mostrar
filter-all = Todos
filter-installed = Instalados
filter-updates = Atualizações
filter-updates-count = Atualizações ({ $count })
apps-check-tip = Procurar atualizações ({ $keys })
apps-update-all = Atualizar tudo
apps-update = Atualizar
group-desktop = Área de trabalho
group-installed = Instalados
group-get-more = Mais apps
group-coming-soon = Em breve
group-build = Compilar do código-fonte
group-utilities = Utilitários
# What each utility is, under its name on its card.
utility-fetch = Este computador num relance no terminal, ao lado do mascote Rivet
utility-icons = Seus apps em blocos de ícones combinando, nas cores da sua área de trabalho
utility-cursors = Temas de cursor Modern, Retro, Glass e Beige para qualquer área de trabalho
utility-build = Crie, execute, verifique, capture, empacote e publique apps da Rivetsoft
apps-no-match = Nenhum app corresponde a “{ $query }”
apps-none-installed = Nada instalado ainda. Escolha um app em Todos.
apps-desktop-elsewhere = Para o Softcore e o Rivet Shell, use os pacotes do desktop Rivetsoft, o Rivet Mixtape ou o rivet-tui.

## An app's card: its "…" menu.

card-remove-welcome = Remover o Rivet Welcome
card-whats-new = Novidades
card-install-here = Instalar neste computador
card-allow-updates = Permitir atualizações
card-keep-version = Manter esta versão
card-remove = Remover…
card-more = Mais para { $app }
card-action = { $action }, { $app }
card-icon = Ícone do { $app }

## An app's card: the tag after its name, when its version isn't from the channel the person picked.

tag-edge = Edge
tag-alpha = Alpha
tag-stable = Stable

## An app's card: the line under its description (left end), and the notes that replace it.

card-not-on-login = Ainda não está na tela de login
card-login-other = A tela de login inicia outro { $app }
card-still-on-login = Ainda está na tela de login
card-remove-ask = Remover { $app }? As configurações e seus arquivos ficam.
card-running-appimage = Rodando a partir de um AppImage
card-running-from = Rodando a partir de { $folder }
card-left-alone = { $origin }, deixado como está
card-updated-there = { $origin }, atualizado por lá
card-shadows-package = Os pacotes do seu sistema também têm este app. Remova esta cópia para usar a deles.
card-kept = Mantido nesta versão
card-kept-new = Mantido nesta versão · { $version } já saiu
card-new-out = { $version } já saiu
card-newer = Mais novo que a última versão publicada
card-built-here = Compilado do código-fonte neste sistema
card-interrupted = A instalação da { $version } não terminou
card-released = Publicado em { $day } · { $size }
card-no-download = Sem download para este sistema
card-not-released = Ainda não publicado

## An app's card: the version at the line's right end.

card-installed = Instalado
card-available = Disponível
edge-build-day = Build de { $day }
month-short = { $month ->
    [1] jan.
    [2] fev.
    [3] mar.
    [4] abr.
    [5] mai.
    [6] jun.
    [7] jul.
    [8] ago.
    [9] set.
    [10] out.
    [11] nov.
   *[12] dez.
}
short-day = { $day } de { $month }
short-day-year = { $day } de { $month } de { $year }

## An app's card: the buttons and lines along its bottom. Buttons share a card's width, so keep them short.

card-working = Trabalhando…
card-cancel = Cancelar
card-remove-button = Remover
card-add-to-login = Adicionar ao login
card-use-installed = Usar o instalado
card-take-off-login = Tirar do login
card-settings = Configurações
card-open = Abrir
card-run-in-terminal = Execute { $program } em um terminal
card-choose-on-login = Escolha { $app } na tela de login
card-switch-to = Mudar para { $version }
card-update = Atualizar
card-update-to = Atualizar para { $version }
card-install = Instalar
card-reinstall = Reinstalar
card-build-with = Compile com rivet-tui build { $id }
card-build-readme = Por enquanto, compile do código-fonte (veja o README)
card-using-it = Você está usando

## Notes under a card after something happened. $app is the app's name; $error is why, as a clause in lower case.

note-installed = { $app } { $version } está instalado
note-installed-restart = { $app } { $version } está instalado (abra de novo para usar a nova versão)
note-install-failed = Não foi possível instalar { $app }: { $error }
note-open-failed = Não foi possível abrir { $app }: { $error }
note-removed-settings = { $app } foi removido (as configurações continuam aqui)
note-removed = { $app } foi removido (as configurações e seus arquivos continuam aqui)
note-remove-failed = Não foi possível remover { $app }: { $error }
note-welcome-removed = O Rivet Welcome foi removido. As configurações dele agora são do Rivet Manager.
note-welcome-failed = Não foi possível remover o Rivet Welcome: { $error }
note-on-login = { $app } agora está na tela de login
note-off-login = { $app } não está mais na tela de login
note-still-on-login = A tela de login ainda mostra { $app }: { $reason }.
note-kept = { $app } fica na { $version } até você permitir atualizações de novo
note-no-version = ele não diz qual é a versão
note-updates-again = { $app } volta a ser atualizado
note-keep-failed = Não foi possível manter { $app } nesta versão: { $error }
note-allow-failed = Não foi possível permitir atualizações para { $app }: { $error }
note-picker-on = Os outros apps voltam a abrir e salvar arquivos com o Rivet Files
note-picker-failed = O Rivet Files não conseguiu configurar o seletor de arquivos. Tente nas Preferências do Rivet Files, em Sistema.

## The Plugins view

plugins-lead = Plugins ampliam o Rivet Notes, o Edit e o Files. Uma instalação chega a todos os apps que um plugin amplia, e cada um fica desativado até você ativá-lo.
plugins-looking = Lendo a lista de plugins…
plugins-here = Instalados
plugins-none-here = Ainda não há plugins
plugins-in-list = Na lista de plugins
plugins-list-unread = A lista de plugins aparece aqui quando for lida
plugins-all-here = Todos os plugins da lista estão instalados
plugins-foot = A Rivetsoft revisa cada plugin e cada atualização antes de colocá-los na lista. Um plugin ativado é executado como você.
plugin-revoked = Desativado pela lista de plugins: { $reason }
plugin-needs = Precisa de { $what }
plugin-came-with = Vem com o Rivet { $app }
plugin-by-version = { $author } · { $version }
plugin-by = { $author }
plugin-install = Instalar
plugin-remove = Remover
plugin-update = Atualizar para { $version }
plugin-updated = { $name } foi atualizado para { $version }.
plugin-installed = { $name } está instalado. Ative-o para usar.
plugin-installed-on = { $name } está instalado e ativado, como antes de você removê-lo.
plugin-removed = { $name } foi removido.

## The Doctor view.

doctor-looking = Vendo o que os apps usam…
doctor-all-here = Tudo o que os apps instalados usam está aqui
doctor-missing = { $count ->
    [one] { $count } peça faltando
   *[other] { $count } peças faltando
}
doctor-to-fix = { $count ->
    [one] { $count } coisa para corrigir
   *[other] { $count } coisas para corrigir
}
doctor-missing-to-fix = { $missing }, { $problems }
doctor-line-missing = Os apps funcionam sem elas. Instalar uma adiciona o que ela lista abaixo.
doctor-line-problems = Cada uma abaixo diz o que fazer.
doctor-line-fine = Instalar mais apps adiciona a esta página o que eles usam.
doctor-all-command = Todas em um só comando
doctor-unknown-system = O Rivet não conhece o gerenciador de pacotes deste sistema, então cada peça é nomeada para você instalar.
doctor-install-again = Instalar de novo
doctor-add-to-login = Adicionar ao login
doctor-use-installed = Usar o instalado
doctor-set-up-again = Configurar de novo
doctor-copy-tip = Cole em um terminal: ele pede sua senha lá

## Settings: the pages down the sidebar, and the line under each page's title.

page-updates = Atualizações
page-apps = Onde os apps ficam
page-accounts = Contas online
page-updates-about = Quais versões você recebe e quando o Manager procura por elas
page-appearance-about = A aparência do Rivet Manager
page-apps-about = Onde ficam os apps que você instala
page-accounts-about = Contas que os apps da Rivetsoft podem usar
page-tools-about = O que assistentes de IA podem fazer com os apps da Rivetsoft
page-keyboard-about = As teclas e o que elas fazem

## Settings: Updates.

settings-tray = Bandeja
settings-keep-in-tray = Manter o Rivet Manager na bandeja
settings-tray-hint = Ele inicia quando você entra e mostra um ponto quando há atualizações prontas.
settings-notify = Enviar uma notificação quando houver atualizações prontas
settings-look-for = Procurar atualizações
settings-only-at-sign-in = só quando eu entrar
settings-every-day = todo dia
settings-every-hours = a cada { $count } horas
settings-versions = Versões
channel-stable = Stable
channel-alpha = Alpha
channel-edge = Edge
channel-stable-hint = Apps sem versão estável ainda recebem as versões alfa.
channel-alpha-hint = Versões alfa de cada app, assim que saem.
channel-edge-hint = O código mais novo de cada app, compilado toda noite. Pode quebrar.

## Settings: Where apps go.

settings-programs = Programas
settings-programs-go = Os programas vão para { $folder }, e cada app é adicionado ao seu lançador de apps.
settings-not-on-path = Abra-os pelo lançador: um terminal não procura nessa pasta.
settings-others-left = Apps instalados de outro jeito, como um pacote ou Flatpak, ficam por conta dele.

## Settings: About.

about-line = Instala e atualiza os apps da Rivetsoft.
about-intro = Mostrar a introdução
about-releases = Abrir a página de versões

## The introduction, shown the first time the window opens. Rivet, the mascot, says hello and shows
## the app in five short steps. Each heading has room for about 32 characters, each body for about 160.

intro-welcome-heading = Oi, eu sou o Rivet
intro-welcome-body = O Rivet Manager instala os apps da Rivetsoft e os mantém atualizados. Aqui vai o tour rápido.
intro-files-heading = Instalar e atualizar
intro-files-body = Escolha um app na página Apps e clique em Instalar. Quando sai uma versão nova, Atualizar aparece no cartão dele, e o ícone da bandeja avisa você.
intro-docs-heading = Pergunte ao Doutor
intro-docs-body = Alguns apps fazem mais com um ou dois programas do seu sistema. A página Doutor mostra o que falta e o comando que adiciona.
intro-island-heading = Burrow Bubble, se você quiser
intro-island-body = O Burrow Bubble é um servidor que você mesmo hospeda, para seus apps ficarem iguais em todo computador. Todo app funciona sem ele.
intro-hello-heading = Encontre tudo depois
intro-hello-body = As Configurações têm a bandeja, as atualizações e a aparência. Este tour também espera por lá, em Mostrar a introdução.
intro-skip = Pular
intro-back = Voltar
intro-next = Próximo
intro-get-started = Começar

## The Burrow Bubble view.

cloud-why = O Burrow Bubble é um servidor que você mesmo hospeda. Pareie este computador com ele para manter seus apps iguais em todo dispositivo.
cloud-looking = Procurando os apps que sincronizam…
cloud-apps = Apps
cloud-install-to-sync = Instale Notes, Calendar, Bookmarks, Edit ou Terminal na página Apps para sincronizá-los.
cloud-update-app = Atualize o { $app } e abra-o uma vez para ligar ou desligar isto aqui.
cloud-sync-settings = Sincronizar configurações
cloud-sync-settings-hint = A aparência, as fontes e as teclas dele. Ao ligar, ele usa as configurações que já estão no servidor.
cloud-switches-too = Cada app também tem estas chaves. Um app aberto aplica a mudança na próxima sincronização.
cloud-checking = Verificando o servidor…
cloud-connected = Conectado.
cloud-connected-as = Conectado como { $person }.
cloud-unreachable = { $unreachable } Os apps enviam as mudanças quando ele voltar.
cloud-check-again = Verificar de novo

## The tray icon: its tooltip, its menu and its notifications.

tray-looking = Procurando atualizações…
tray-check-failed = Não foi possível procurar atualizações: { $error }
tray-up-to-date = Os apps da Rivetsoft estão atualizados
tray-one-ready = Uma atualização está pronta: { $apps }
tray-many-ready = { $count } atualizações estão prontas: { $apps }
tray-install-one = Instalar a atualização
tray-install-many = Instalar { $count } atualizações
tray-looking-menu = Procurando atualizações…
tray-check = Procurar atualizações
tray-open = Abrir o Rivet Manager
tray-quit = Sair
tray-updating = Atualizando { $app }…
notify-updated = Atualizado
notify-apps-updated = { $count } apps atualizados
notify-some-failed = Algumas atualizações não foram instaladas
notify-one-update = Uma atualização para um app da Rivetsoft
notify-many-updates = { $count } atualizações para os apps da Rivetsoft
notify-open = Abrir

## The command line: rivet-manager --help. Keep the commands and options as they are; the
## descriptions are lined up after them by the program.

help-title = Rivet Manager: instale e atualize os apps da Rivetsoft, com um ícone na bandeja para as novidades
help-usage = Uso:
help-open = Abrir a janela (e a bandeja, quando estiver ligada)
help-tray =
    Só o ícone da bandeja: procura atualizações ao iniciar
    e a cada poucas horas, e abre a janela quando clicado
help-check = Procurar atualizações e listá-las (sai com 2 quando há alguma)
help-list = Cada app, com o que está instalado e o que foi publicado
help-install = Instalar ou atualizar apps pelo nome (files, notes, edit, …)
help-update = Instalar todas as atualizações
help-remove = Remover apps que ele instalou (configurações e arquivos ficam)
help-remove-welcome = Remover um Rivet Welcome que ainda esteja aqui de antes da mudança de nome
help-desktop-entry = Adicionar o Rivet Manager ao lançador de apps (para este usuário)
help-help = Esta ajuda
help-version = A versão
help-old-name = rivet-welcome, o nome dele antes de ser Rivet Manager, também o executa.
help-where =
    Os apps são instalados só para você (sem senha): os programas em ~/.local/bin, e os apps no
    seu lançador, a partir dos arquivos em { $url }.

## The command line: what the commands print. $app is an app's name.

cli-not-released = não publicado
cli-no-download = sem download para este sistema
cli-mark-update = ← atualização
cli-mark-update-kept = ← atualização, mantido nesta versão
cli-mark-kept = mantido nesta versão
cli-running-from = { $version } (rodando a partir de { $path })
cli-from = { $version } ({ $origin }: { $path })
cli-list-line = { $id } { $title } instalado { $have } publicado { $out }{ $mark }
cli-up-to-date = Os apps da Rivetsoft estão atualizados.
cli-no-app = rivet-manager: nenhum app chamado { $name } (veja rivet-manager list)
cli-nothing-to-update = Nada para atualizar.
cli-not-updated-here = { $app }: não atualizado aqui, { $why }
cli-kept-waits = { $app } está mantido na { $version }, então a atualização espera.
cli-not-released-yet = { $app }: ainda não publicado
cli-no-download-build = { $app }: sem download para este sistema (compile do código-fonte com rivet-tui build)
cli-already-installed = { $app } { $version } já está instalado.
cli-installing = Instalando { $app } { $version }…
cli-installed = { $app } { $version } instalado.
cli-remove-which = rivet-manager: remover qual app? (veja rivet-manager list)
cli-install-which = rivet-manager: instalar qual app? (veja rivet-manager list)
cli-not-installed-here = { $app }: não está instalado aqui (em { $folder })
cli-removed = { $app } removido.
cli-added = { $path } adicionado
cli-no-welcome = Não há nenhum Rivet Welcome aqui para remover.
cli-welcome-removed = Rivet Welcome removido. As configurações dele agora são do Rivet Manager.
cli-unknown-option = rivet-manager: opção desconhecida { $option } (veja --help)
cli-already-open = O Rivet Manager já está aberto.
cli-window-failed = rivet-manager: não foi possível abrir a janela: { $error }
cli-tray-running = A bandeja do Rivet Manager já está rodando.
cli-tray-off = rivet-manager: a bandeja está desligada (nas Configurações da janela)
cli-no-tray = rivet-manager: ainda não há bandeja para mostrar o ícone (ela aparece quando o painel inicia)

## Errors from setting up the launcher entry and the tray's sign-in entry. Clauses in lower case, after "rivet-manager: ".

error-no-program = não foi possível encontrar este programa
error-settings = não foi possível salvar as configurações: { $error }
error-write = não foi possível gravar { $path }: { $error }
error-remove = não foi possível remover { $path }: { $error }
error-make = não foi possível criar { $path }: { $error }

## The AI Tools page: what AI assistants can do through rivet-tui, one row per tool.

tool-list_apps = Listar os apps da Rivetsoft
tool-list_apps-about = Cada app da Rivetsoft, com o que está instalado, a versão que cada canal (stable, alpha, edge) oferece e quais têm atualizações.
tool-app_status = O status de um app
tool-app_status-about = Um app da Rivetsoft: o que está instalado e onde, o canal dele, o que cada canal oferece e se há uma atualização.
tool-install_app = Instalar um app
tool-install_app-about = Instalar um app da Rivetsoft a partir da versão publicada, ou atualizá-lo se já estiver instalado.
tool-update_apps = Instalar atualizações
tool-update_apps-about = Instalar as atualizações de um app da Rivetsoft, ou de todos os apps quando nenhum é indicado.
tool-pin_app = Manter um app em uma versão
tool-pin_app-about = Manter um app da Rivetsoft na versão que ele tem, ou em uma versão indicada (instalada antes se não for a daqui), para as atualizações não mexerem nele; com unpin: true, deixá-lo atualizar de novo.
tool-remove_app = Remover um app
tool-remove_app-about = Remover um app da Rivetsoft que o usuário deste computador instalou: o programa, a entrada no lançador e os ícones.
tool-doctor = Verificar este computador
tool-doctor-about = Para cada app da Rivetsoft instalado, os programas e bibliotecas que faltam aqui (como libmpv para o Rivet Cinema) e o que cada um adiciona, além do PATH, da tela de login, do seletor de arquivos e da bandeja, cada um com o comando de instalação para este sistema ou o que fazer.
tool-list_plugins = Listar plugins
tool-list_plugins-about = Os plugins do Rivet Notes, Rivet Edit e Rivet Files: os instalados ou que vêm com um app, e os da lista de plugins, com os apps que cada um amplia, sua versão, se está ativado e se há uma atualização.
tool-install_plugin = Instalar um plugin
tool-install_plugin-about = Instala um plugin da lista de plugins, ou o atualiza se estiver instalado. Ele fica desativado até ser ativado.
tool-turn_plugin = Ativar ou desativar um plugin
tool-turn_plugin-about = Ativa ou desativa um plugin instalado, em todos os apps que ele amplia.
tool-remove_plugin = Remover um plugin
tool-remove_plugin-about = Remove um plugin que a pessoa instalou. As configurações dele ficam.

## Keyboard page groups of Rivet Manager's own.

group-help = Ajuda

## Building from source

card-build-source = Compilar do código-fonte…
card-download-instead = Baixar em vez disso
card-builds = Compilado do código-fonte
card-show-build = Mostrar
note-downloads = { $app } será baixado a partir da próxima atualização
note-build-failed = Não foi possível compilar { $app }: { $error }
note-build-stopped = A compilação de { $app } foi interrompida
build-title = Compilar { $app } do código-fonte
build-line = A versão { $version } é compilada neste computador. Pode demorar um pouco.
build-looking = Verificando o que é preciso…
build-need-rust = Rust { $version } ou mais novo
build-need-compiler = Compilador C
build-found = Encontrado
build-missing = Faltando
build-copy = Copiar
build-keep = Compilar também as atualizações
build-start = Compilar
build-meta = { $count ->
    [one] Versão { $version } · { $time } · um crate por vez
   *[other] Versão { $version } · { $time } · { $count } crates por vez
}
build-back = Voltar aos aplicativos
build-stop = Cancelar compilação
build-done = { $app } { $version } foi compilado e instalado
build-stopped = Compilação interrompida. O que já foi compilado fica guardado para a próxima vez.
build-couldnt = Não foi possível compilar { $app }
build-again = Tentar novamente
build-log = Abrir registro
build-close-title = Parar a compilação e fechar?
build-close-line = Fechar o Rivet Manager interrompe a compilação.
build-close-yes = Parar e fechar
build-close-no = Continuar compilando
install-close-title = Fechar quando terminar?
install-close-line = O Rivet Manager ainda está instalando ou atualizando apps. Ele fecha assim que terminarem.
install-close-yes = Fechar ao terminar
install-close-no = Manter aberto
system-close-title = Fechar quando a atualização terminar?
system-close-line = A atualização do sistema ainda está em andamento. O Rivet Manager fecha assim que ela terminar.
system-close-yes = Fechar ao terminar
system-close-no = Manter aberto
settings-source = Compilação
settings-build-source = Compilar os aplicativos do código-fonte
settings-build-hint = Demora mais que baixar e precisa do Rust, de um compilador C e do git.
settings-build-files = Os arquivos de compilação ocupam { $size }
settings-build-remove = Remover
tray-building = Compilando { $app }…

## System updates.

view-system = Sistema
system-update = Atualizar agora
system-check-again = Verificar de novo
system-restart = Reiniciar agora
system-updated = O sistema está atualizado.
system-looking = Procurando atualizações do sistema…
system-on-checked = { $system }, verificado { $ago }
system-check-failed = Não foi possível procurar atualizações do sistema: { $error }.
system-flatpak-check-failed = Não foi possível procurar atualizações do Flatpak: { $error }
settings-system = Atualizações do sistema
settings-system-other = { $updater } atualiza este sistema.
settings-system-open = Abrir { $updater }
settings-system-open-failed = Não foi possível abrir { $updater }: { $error }
settings-system-on = Atualizar o sistema pelo Rivet Manager
settings-system-mixtape = Uma só atualização cobre os pacotes do sistema, o desktop Rivet e os aplicativos Flatpak.
settings-system-through = As atualizações passam pelo { $program }, e os aplicativos Flatpak são atualizados junto.
settings-system-needs-packagekit = Precisa do PackageKit, que não está instalado aqui.
settings-system-image = Este sistema é atualizado como uma imagem inteira, então o Rivet Manager deixa as atualizações com ele.
settings-system-live = Uma sessão live não é atualizada. As atualizações do sistema começam depois que ele for instalado.
tray-system-ready = Há atualizações do sistema prontas: { $summary }
tray-system-update = Atualizar o sistema…
notify-system = Há atualizações do sistema prontas
notify-system-update = Atualizar
help-system = Abre a janela na visualização Sistema
settings-in-shell = As atualizações são ajustadas nas Configurações do Rivet Shell.
settings-in-shell-open = Abrir Configurações
