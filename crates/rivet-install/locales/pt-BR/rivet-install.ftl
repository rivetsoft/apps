# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Progress while installing, under the app's row. One line each.

stage-downloading-of = Baixando… { $got } de { $total }
stage-downloading = Baixando…
stage-retrying = A conexão caiu. Tentando de novo ({ $attempt } de { $of })…
stage-checking = Verificando o download…
stage-installing = Instalando…
stage-rolling-back = Não deu certo. Restaurando a versão anterior…
stage-listing = Adicionando à tela de login, que precisa da sua senha…
stage-installed = { $version } instalada

## Another program has the app's lock.

lock-busy-same = outro { $program } está instalando ou removendo agora; tente de novo quando terminar
lock-busy = { $program } está instalando ou removendo agora; tente de novo quando terminar

## Errors while installing. Each is a clause after "Couldn't install Rivet Files: " (lowercase, no period).

error-make-folder = não foi possível criar { $path }: { $error }
error-lock-file = não foi possível criar o arquivo de bloqueio: { $error }
error-kept-at = ele está mantido em { $version }, então nada foi instalado
error-newer-installed = { $version }, que é mais nova, foi instalada nesse meio-tempo, então nada foi instalado
error-needs-client = { $app } precisa do { $program } { $version } ou mais recente para ser instalado: atualize o { $program } primeiro e tente de novo
error-not-this-apps-release = essa versão não é deste app
error-yanked = { $app } { $version } foi retirada por causa de um problema. Escolha uma versão mais nova.
error-no-download = { $release } não tem download para este computador ({ $os } { $arch }), então nada foi instalado
error-no-checksum = { $release } não tem checksum para verificar o download, então nada foi instalado
error-no-installer = o download não tem instalador (install.sh)
error-no-program-in-download = o download não tem o programa { $program }
error-wrong-version = foi instalado, mas o programa diz que é { $got } em vez de { $want }
error-doesnt-start = foi instalado, mas { $path } não inicia
error-missing-libraries = { $app } precisa de { $libraries }, que não { $count ->
    [one] está instalada
   *[other] estão instaladas
} aqui, então nada foi instalado. { $count ->
    [one] Instale-a
   *[other] Instale-as
} com os pacotes do seu sistema e tente de novo
error-put-program = não foi possível colocar o programa em { $path }: { $error }
error-not-yours = você não pode alterar { $path }, então nada foi instalado. O { $program } instala apps só para você, em uma pasta sua
error-no-space = não há espaço livre suficiente em { $path }, então nada foi instalado: são necessários cerca de { $need } e há { $free } livres
error-keep-download = não foi possível guardar o download: { $error }
error-download-kept-stopping = o download parou várias vezes ({ $reason }); tente de novo mais tarde, e ele continua de onde parou
error-disk-filled = o disco encheu durante o download, então nada foi instalado: libere espaço em { $path } e tente de novo
error-download-missing = o download não está na versão publicada, então nada foi instalado
error-server-refused = o servidor recusou o download ({ $code }), então nada foi instalado
error-bad-checksum-file = o checksum publicado junto não é válido, então nada foi instalado
error-run-sha256sum = não foi possível executar o sha256sum: { $error }
error-checksum-mismatch = o download não confere com o checksum, então nada foi instalado. Ele pode ter sido danificado no caminho: tente de novo
error-signature-missing = { $app } { $version } não está assinado, então nada foi instalado. Se acabou de sair, tente de novo em alguns minutos
error-signature-bad = a assinatura do download não conferiu, então nada foi instalado
error-install = não foi possível instalar: { $error }
error-start-installer = não foi possível iniciar o instalador: { $error }
error-installer-timeout = o instalador não terminou em 5 minutos
error-disk-full = o disco está cheio, então não foi possível instalar
error-installer-failed = o instalador parou com um erro
error-installer-failed-said = o instalador parou com um erro ({ $line })
error-unpack = não foi possível descompactar o download
error-unpack-full = não foi possível descompactar o download: o disco está cheio
error-unpack-said = não foi possível descompactar o download: { $line }
error-session-files = não foi possível colocar os arquivos da sessão no lugar
error-session-files-full = não foi possível colocar os arquivos da sessão no lugar: o disco está cheio
error-session-files-said = não foi possível colocar os arquivos da sessão no lugar: { $line }
error-backup-file = não foi possível guardar uma cópia de { $path } para voltar atrás, então nada foi alterado: { $error }
error-backup = não foi possível guardar uma cópia: { $error }

## Why one try at a download stopped, shown inside error-download-kept-stopping's parentheses.

retry-from-start = começando de novo do início
retry-server-answered = o servidor respondeu { $code }
retry-wrong-size = chegaram { $got } em vez de { $total }

## After an install failed and the app was put back. $error is the error clause before it.

restore-nothing-left = { $error }. Nada ficou instalado
restore-some-left = { $error }. Parte ainda está lá ({ $detail })
restore-back = { $error }. { $app } voltou a ser como era
restore-failed = { $error }. Restaurar { $app } também não deu certo ({ $detail }): instale de novo
interrupted-note = A instalação do { $app } { $version } não terminou. Instale de novo para corrigir.

## Installing a compositor (Softcore), which also goes on the login screen.

error-unlisted = { $app } está instalado, mas ainda não vai aparecer no login: { $reason }
error-still-listed = { $app } foi removido, mas a tela de login ainda o mostra: { $reason }
refusal-declined = a senha não foi informada
refusal-cant-ask = nada aqui pode pedir sua senha, então execute { $command } em um terminal
session-write = não foi possível gravar { $path }: { $error }
session-run = não foi possível executar { $program }: { $error }
session-folders = não foi possível alterar as pastas do sistema
session-folders-said = não foi possível alterar as pastas do sistema ({ $detail })
session-unchanged = a pasta da tela de login não mudou como deveria

## Joining names into a list: "libseat, libinput and libgbm". $rest is the names before the last, already joined with ", ".

list-and = { $rest } e { $last }

## The releases list from GitHub. Clauses after "Couldn't check for updates: ".

version-edge = build edge { $commit } de { $day }
releases-garbled-why = a lista de versões não fez sentido ({ $error })
releases-garbled = a lista de versões não fez sentido
github-said = o GitHub disse: { $message }
github-not-a-list = não é uma lista
github-no-releases = o GitHub não tem versões para { $repo }
github-answered-said = o GitHub respondeu { $status }: { $message }
github-answered = o GitHub respondeu { $status }; tente de novo daqui a pouco
github-limit-minute = O limite de verificações do GitHub a partir deste computador acabou por enquanto; tente de novo em um minuto
github-limit-minutes = O limite de verificações do GitHub a partir deste computador acabou por enquanto; tente de novo em { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
github-limit-hour = O limite de verificações do GitHub a partir deste computador acabou por enquanto; tente de novo em uma hora
github-limit-hours = O limite de verificações do GitHub a partir deste computador acabou por enquanto; tente de novo em { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}
error-read-file = não foi possível ler { $path }: { $error }

## A server couldn't be reached. Clauses after "Couldn't check for updates: " or "Couldn't install Rivet Files: ".
## $server says which one: github (GitHub), catalog (the catalog of apps), download (the server downloads come from), or anything else, written out in $what.

curl-offline = não foi possível acessar { $server ->
    [github] o GitHub
    [catalog] o catálogo
    [download] o servidor de downloads
   *[other] { $what }
}: este computador parece estar offline
curl-refused = não foi possível conectar { $server ->
    [github] ao GitHub
    [catalog] ao catálogo
    [download] ao servidor de downloads
   *[other] a { $what }
}; tente de novo daqui a pouco
curl-slow = { $server ->
    [github] o GitHub
    [catalog] o catálogo
    [download] o servidor de downloads
   *[other] { $what }
} demorou demais para responder; tente de novo daqui a pouco
curl-insecure = não foi possível fazer uma conexão segura com { $server ->
    [github] o GitHub
    [catalog] o catálogo
    [download] o servidor de downloads
   *[other] { $what }
}
curl-failed = não foi possível acessar { $server ->
    [github] o GitHub
    [catalog] o catálogo
    [download] o servidor de downloads
   *[other] { $what }
}
curl-failed-said = não foi possível acessar { $server ->
    [github] o GitHub
    [catalog] o catálogo
    [download] o servidor de downloads
   *[other] { $what }
} ({ $detail })
no-curl = o curl não está instalado, e o { $program } precisa dele para baixar: instale o curl
no-curl-run = não foi possível executar o curl: { $error }

## How long ago the list was checked, after "Checked ".

ago-now = agora mesmo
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

## Where an app that Rivet Manager didn't install came from, and why it's left alone.

origin-flatpak = do Flatpak
origin-packages = dos pacotes do seu sistema
origin-folder = em { $folder }
left-alone-flatpak = ele veio do Flatpak, então atualize por lá
left-alone-packages = ele veio dos pacotes do seu sistema, então atualize por lá
left-alone-folder = ele foi instalado em { $folder } de outro jeito, então o { $program } o deixa como está
error-name-taken = { $path } é o { $app } de antes de o programa ser renomeado, então nada foi instalado. Atualize o { $app } primeiro e tente de novo
error-start = não foi possível iniciar: { $error }
error-remove = não foi possível remover { $path }: { $error }
needs-client = Precisa do { $program } { $version } ou mais recente
withdrawn = { $version } foi retirada por causa de um problema

## Settings files written by Rivet Manager and rivet-tui. Clauses after "Couldn't save: ".

error-write = não foi possível gravar { $path }: { $error }
error-pin-lock = não foi possível criar o bloqueio de { $path }: { $error }

## The catalog: the list of apps Rivet Manager and rivet-tui fetch. Shown by `rivet-tui catalog` and in errors.

catalog-fetched-made = baixado de { $url } (feito em { $made }, { $signed ->
    [yes] assinado
   *[no] sem assinatura
}), { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
catalog-fetched = baixado de { $url } ({ $signed ->
    [yes] assinado
   *[no] sem assinatura
}), { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
catalog-built-in = a cópia embutida neste programa, { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
catalog-too-big = o endereço do catálogo enviou mais do que um catálogo
catalog-answered = o endereço do catálogo respondeu { $status }
catalog-not-text = o catálogo não é texto
catalog-sig-unfetched = não foi possível baixar a assinatura do catálogo (resposta { $status })
catalog-sig-bad = a assinatura do catálogo não conferiu, então ele não foi usado
catalog-older = o catálogo oferecido foi feito em { $made }, antes do que está guardado aqui ({ $kept }), então ele não foi usado
catalog-cant-keep = não foi possível guardar o catálogo em { $path }
catalog-newer = o catálogo está em um formato mais novo ({ $format }) do que o { $program } lê ({ $reads })
catalog-garbled = o catálogo não fez sentido ({ $detail })
catalog-update-note = Atualize o { $program } para ver os apps mais recentes
catalog-new-blurb = Novo nos apps da Rivetsoft.

## The Doctor: what the installed apps do without on this computer. Rivet Manager's Doctor page and `rivet-tui doctor`.
## Each finding has a name (a program, a library or a short label), one line on what it adds or what's wrong, and a fix.

doctor-system-debian = Debian ou Ubuntu
doctor-after-ostree = Reinicie o computador depois, para os novos pacotes estarem lá.
doctor-install-with-manager = Instale { $what } com o gerenciador de pacotes do seu sistema.
doctor-unknown-package = O Rivet não conhece um pacote do { $system } para { $what }: procure nos programas do seu sistema.
doctor-base-about = Sem isso, nada pode ser baixado nem instalado
doctor-path-what = { $folder } no PATH
doctor-path-here = Os apps iniciam pelo nome em um terminal
doctor-path-missing = Os apps abrem pelo lançador, mas não pelo nome em um terminal
doctor-path-fix = Adicione { $folder } ao PATH no arquivo de inicialização do seu shell e abra um terminal novo.
doctor-library-about = As janelas dos apps não abrem sem isso
doctor-login-what = { $app } na tela de login
doctor-running-what = O { $app } em execução
doctor-sign-out = Saia e entre de novo.
doctor-remove-package = Remova o pacote que instalou o { $app } para todos para entrar neste.
doctor-login-bypassed = A tela de login inicia outra cópia do { $app }, não a instalada aqui
doctor-login-listed = Você pode escolher o { $app } ao entrar
doctor-login-missing = A tela de login não mostra o { $app }, então você não consegue entrar nele
doctor-login-changed = A tela de login mostra o { $app }, mas não consegue iniciá-lo do jeito que está
doctor-session-runs-other = Sua sessão do { $app } executa { $program }, não o { $ours } instalado
doctor-session-runs-other-version = Sua sessão do { $app } executa { $program } { $version }, não o { $ours } instalado
doctor-running-other = Esta sessão executa { $program } { $version }, não o { $installed } instalado, até você entrar de novo
doctor-picker-what = Rivet Files como seletor de arquivos
doctor-picker-broken = O Rivet Files está definido como a janela de Abrir e Salvar, mas os outros apps não o alcançam
doctor-picker-here = Os outros apps abrem e salvam arquivos com o Rivet Files
doctor-picker-fix = Instale o Rivet Files de novo ou desative o seletor de arquivos dele.
doctor-tray-what = Uma bandeja do sistema
doctor-tray-here = O ícone do Rivet Manager aparece lá
doctor-tray-missing = Nada nesta área de trabalho mostra ícones de bandeja, então o ícone do Rivet Manager fica oculto
doctor-tray-fix = O Rivet Shell e o KDE mostram ícones de bandeja; no GNOME, a extensão AppIndicator faz isso.
doctor-cjk-what = Fontes para chinês, japonês e coreano
doctor-cjk-here = Os apps mostram texto em chinês, japonês e coreano
doctor-cjk-missing = Sem elas, texto em chinês, japonês e coreano aparece como quadrados vazios
doctor-computer = Este computador
doctor-wont-start = { $app } não inicia sem isso
doctor-install-package-with = Instale o pacote que tem { $libraries } com o gerenciador de pacotes do seu sistema.
doctor-launcher-what = No lançador de apps
doctor-launcher-about = { $app } não está no seu lançador de apps
doctor-launcher-fix = Execute { $command } ou instale de novo.
doctor-keyring = Um chaveiro

## What a missing program or library adds to an app: a short phrase with no period, beside the program's name in the Doctor.
## Ids are doctor-gives-APP-PROGRAM.

doctor-gives-files-ffmpeg = Miniaturas e prévias de vídeo, e Converter para imagens, vídeo e áudio
doctor-gives-files-7-zip = Criar arquivos 7z e abrir rar, iso e outros arquivos compactados
doctor-gives-files-zip = Criar arquivos zip
doctor-gives-files-xz = Criar arquivos tar.xz
doctor-gives-files-zstd = Criar arquivos tar.zst
doctor-gives-edit-git = O painel do Git: alterações, commits e branches
doctor-gives-ftp-sftp = Conexões SFTP
doctor-gives-ftp-secret-tool = Lembrar as senhas das conexões
doctor-gives-ftp-a-keyring = Lembrar as senhas das conexões
doctor-gives-snip-grim = Tirar a captura em si no Sway, Hyprland, niri e Softcore
doctor-gives-snip-wl-clipboard = Uma imagem copiada continua na área de transferência depois que a janela fecha
doctor-gives-color-grim = Seu próprio seletor com lupa, no Sway, Hyprland, niri e Softcore
doctor-gives-color-wl-clipboard = Copiar cores
doctor-gives-vice-7-zip = Abrir e criar arquivos 7z, e abrir rar, iso e outros arquivos compactados
doctor-gives-vice-zip = Criar arquivos zip e adicionar a eles
doctor-gives-vice-xz = Criar arquivos tar.xz
doctor-gives-vice-zstd = Criar arquivos tar.zst
doctor-gives-cinema-libmpv = Reproduzir qualquer coisa: o Rivet Cinema reproduz por ela
doctor-gives-cinema-ffmpeg = Quadros na barra de busca
doctor-gives-calendar-curl = Agendas assinadas e contas online
doctor-gives-calendar-secret-tool = Continuar conectado às agendas online
doctor-gives-calendar-a-keyring = Continuar conectado às agendas online
doctor-gives-longshot-libheif = Abrir imagens HEIC e AVIF
doctor-gives-longshot-libjxl = Abrir imagens JPEG XL
doctor-gives-longshot-wl-clipboard = Copiar imagens
doctor-gives-reader-pdfium = Abrir PDFs
doctor-gives-greeter-greetd = Mostrar a tela de login em si
doctor-gives-greeter-cage = Algo para mostrar a tela de login: cage, Sway ou Softcore
doctor-gives-mail-curl = Entrar em contas Google e Microsoft
doctor-gives-mail-secret-tool = Continuar conectado às suas contas
doctor-gives-mail-a-keyring = Continuar conectado às suas contas
doctor-gives-riveting-podman = Um computador próprio para cada Rivet
doctor-gives-riveting-secret-tool = Lembrar chaves de API
doctor-gives-riveting-a-keyring = Lembrar chaves de API
doctor-gives-tui-git = Compilar apps a partir do código-fonte com rivet-tui build
doctor-gives-shell-matugen = Cores da área de trabalho a partir do seu papel de parede
doctor-gives-shell-playerctl = Controles de música no painel e na tela de bloqueio
doctor-gives-shell-wireplumber = Volume
doctor-gives-shell-pactl = Escolher dispositivos de som nas Configurações
doctor-gives-shell-pw-record = O visualizador de música
doctor-gives-shell-brightnessctl = Brilho da tela
doctor-gives-shell-networkmanager = Wi-Fi e configurações de rede
doctor-gives-shell-bluez = Bluetooth
doctor-gives-shell-power-profiles-daemon = Modos de energia

## A build from source (rivet-tui build) stopped because something isn't installed. $command is the install command.

build-needs-compiler-command = Para compilar, é preciso um compilador C: { $command }
build-needs-compiler = Para compilar, é preciso um compilador C. Instale-o pelos pacotes do seu sistema.
build-needs-tool-command = Para compilar, é preciso o { $tool }: { $command }
build-needs-tool = Para compilar, é preciso o { $tool }. Instale-o pelos pacotes do seu sistema.
build-needs-files-command = Para compilar, são precisos os arquivos de desenvolvimento de { $library }: { $command }
build-needs-files = Para compilar, são precisos os arquivos de desenvolvimento de { $library }. Instale-os pelos pacotes do seu sistema.

## Building from source

stage-building = Compilando do código-fonte…
stage-building-of = Compilando… { $done } de { $total }
stage-waiting = Aguardando outra compilação…
stage-queued = Aguardando a vez…
build-cancelled = a compilação foi cancelada
build-needs-git = compilar do código-fonte precisa do git: instale-o e tente de novo
build-needs-rust = compilar do código-fonte precisa do cargo, do Rust: instale-o em rustup.rs e tente de novo
build-start = não foi possível iniciar a compilação: { $error }
build-no-source = não foi possível obter o código de { $url }
build-no-ref = { $reference } não é um branch, tag ou commit de { $repo }
build-failed = { $app } não compilou a partir de { $reference } ({ $commit })
build-session-files = compilou, mas { $app } não conseguiu colocar os arquivos da sessão no lugar
build-busy = outra compilação está usando o código agora; tente de novo quando ela terminar
build-failed-above = { $app } não compilou a partir de { $reference } ({ $commit }); as linhas acima dizem por quê
build-doesnt-start = compilou, mas { $path } não inicia
build-wrong-version = compilou, mas o programa diz que é { $got } em vez de { $want }
build-needs-newer-rust = compilar do código-fonte precisa do Rust { $version } ou mais novo: atualize-o e tente de novo

## System updates.

system-summary-size = { $count ->
    [one] 1 atualização, { $size } para baixar
   *[other] { $count } atualizações, { $size } para baixar
}
system-summary = { $count ->
    [one] 1 atualização
   *[other] { $count } atualizações
}
system-up-to-date = O sistema está atualizado.
system-step-keyring = Atualizando o chaveiro primeiro…
system-step-packages = Atualizando o sistema…
system-step-flatpak = Atualizando os aplicativos Flatpak…
system-reboot-ahead-kernel = Esta atualização traz um kernel novo. Reinicie quando ela terminar.
system-reboot-ahead-core = Esta atualização muda partes centrais do sistema. Reinicie quando ela terminar.
system-reboot-kernel = Reinicie para usar o kernel novo.
system-reboot-core = Reinicie para concluir a atualização.
system-snapshots = { $program } guarda snapshots aqui. Se esta atualização der errado, volte para um de antes dela.
system-pacnew = { $count ->
    [one] Um arquivo de configuração que você alterou tem uma versão nova ao lado dele para mesclar: { $files }
   *[other] { $count } arquivos de configuração que você alterou têm versões novas ao lado deles para mesclar: { $files }
}
system-locked-by = { $program } está usando o gerenciador de pacotes. Tente de novo quando ele terminar.
system-lock-stale = Um gerenciador de pacotes deixou a trava para trás. Se nada estiver sendo instalado, execute { $command } em um terminal e tente de novo.
system-declined = A senha não foi informada, então nada foi atualizado.
system-declined-partway = Só o chaveiro foi atualizado, porque a segunda senha não foi informada. Execute { $command } em um terminal para concluir o resto.
system-cant-ask = { $program } não pode pedir sua senha aqui. Execute { $command } em um terminal.
system-failed = A atualização parou: { $detail }. Execute { $command } em um terminal para concluí-la.
system-failed-plain = A atualização parou. Execute { $command } em um terminal para ver o motivo.
system-flatpak-failed = Os aplicativos Flatpak não foram atualizados: { $detail }
system-restart-failed = Não foi possível reiniciar daqui. Execute { $command } em um terminal.
system-missing-program = { $program } não está instalado
system-no-repos = o pacman não lista nenhum repositório
system-download-failed = não foi possível baixar a lista de pacotes de { $repo }
system-run = não foi possível executar { $program }: { $error }
system-run-failed = { $program } não disse o motivo
error-no-program = não foi possível encontrar este programa
