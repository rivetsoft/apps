# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Command line

help-title = Rivet Disk Jockey: cuida das suas unidades e grava imagens em pen drives
help-usage = Uso:
help-open = Abrir a janela
help-image = Abrir com uma imagem pronta para gravar
help-device = Mostrar uma unidade
help-screenshot = Desenhar a janela com dados de exemplo e salvar
help-desktop-entry = Adicionar o Rivet Disk Jockey ao lançador de aplicativos deste usuário
help-mcp = Oferecer as ferramentas a assistentes de IA pela entrada e saída padrão
help-version = Mostrar a versão
cli-added = { $path } adicionado
error-unknown-option = opção desconhecida { $option }

## Menus, tooltips and keys

menu-file = Arquivo
menu-edit = Editar
menu-view = Exibir
menu-help = Ajuda
action-open = Escolher imagem…
action-sidebar = Mostrar barra lateral
action-about = Sobre o Rivet Disk Jockey
tip-menu = Menu
tip-hide-sidebar = Ocultar a barra lateral
tip-show-sidebar = Mostrar a barra lateral
tip-reload = Ler as unidades de novo
close-preferences-or-a-dialog = Fechar as Preferências ou uma caixa de diálogo

## Sidebar

sidebar-drives = Unidades
sidebar-images = Imagens
empty-drives = Nenhuma unidade encontrada
empty-drives-hint = Conecte uma e ela aparece aqui.

## A drive's page

card-drive = Unidade
drive-model = Modelo
drive-size = Tamanho
drive-connection = Conexão
drive-device = Dispositivo
drive-table = Tabela de partições
drive-health = Saúde
bus-card = Cartão de memória
bus-file = Arquivo de imagem
bus-internal = Interna
health-good = Boa
health-failing = Falhando
health-celsius = { $n } °C
health-hours = { $count ->
    [one] { $count } hora ligada
   *[other] { $count } horas ligada
}
health-bad-sectors = { $count ->
    [one] { $count } setor defeituoso
   *[other] { $count } setores defeituosos
}
needs-udisks = Alterar unidades exige o UDisks, que não está em execução.
button-eject = Ejetar
button-power-off = Desligar
button-write-here = Gravar imagem aqui
button-format-drive = Formatar unidade…

## Partitions

volume-whole = Unidade inteira
volume-numbered = Partição { $n }
volume-used = { $used } de { $size } em uso
volume-mounted = Montada em { $path }
volume-unmounted = Não montada
volume-swap = Em uso como swap
fs-none = Sem sistema de arquivos
fs-swap = Swap
fs-encrypted = Criptografada
button-mount = Montar
button-unmount = Desmontar
button-rename = Renomear…
button-check = Verificar
button-format = Formatar…

## Writing an image

write-title = Gravar imagem
card-image = Imagem
card-target = Unidade
button-choose-image = Escolher imagem…
picker-title = Escolha uma imagem
picker-images = Imagens de disco
write-sha256 = SHA-256 (opcional)
write-sha256-hint = Cole a soma da página de download
write-sha256-wrong = Uma soma SHA-256 tem 64 letras e números.
write-no-drive = Conecte um pen drive ou um cartão de memória.
write-verify = Verificar a unidade depois de gravar
button-write = Gravar…
phase-checking = Verificando { $image }
phase-writing = Gravando { $image } em { $drive }
phase-verifying = Relendo { $drive }
write-progress = { $percent }% · { $done } · { $speed }/s
button-stop = Parar
ended-done = { $drive } está pronta
ended-done-verified = { $image } foi gravada e relida sem erros.
ended-done-written = { $image } foi gravada.
ended-failed = { $image } não foi gravada
button-write-another = Gravar outra

## Questions

confirm-write-title = Apagar { $drive } ({ $size })?
confirm-write-line = Tudo nela será substituído por { $image }.
button-write-confirm = Gravar imagem
confirm-format-volume = Formatar { $volume } em { $drive } ({ $size })?
confirm-format-drive = Formatar { $drive } ({ $size })?
confirm-format-line = Tudo nela será apagado.
button-format-confirm = Formatar
field-name = Nome
rename-title = Renomear partição
button-rename-confirm = Renomear
confirm-stop-title = Parar a gravação?
confirm-stop-line = A unidade fica gravada pela metade.
button-stop-confirm = Parar gravação
button-keep-writing = Continuar gravando

## Status messages

doing-eject = Ejetando { $name }…
done-eject = { $name } pode ser removida
doing-power-off = Desligando { $name }…
doing-mount = Montando { $name }…
done-mount = Montada em { $path }
doing-unmount = Desmontando { $name }…
done-unmount = { $name } desmontada
doing-check = Verificando { $name }…
done-check = { $name } não tem erros
doing-format = Formatando { $name }…
done-format = { $name } formatada
doing-rename = Renomeando…
done-rename = Renomeada

## What went wrong

fail-check = { $name } tem erros
fail-gone = A unidade mudou ou foi desconectada.
fail-dismissed = A janela de senha foi fechada.
fail-not-allowed = Você não tem permissão para alterar esta unidade.
fail-busy = A unidade está em uso. Feche o que estiver aberto nela e tente de novo.
fail-checksum = A imagem não confere com a soma SHA-256, então nada foi gravado.
fail-differs = A releitura saiu diferente. A unidade pode estar gasta ou ser falsa.
fail-too-big = A imagem é maior que a unidade.
fail-cancelled = Parou antes de terminar.
fail-corrupt = A imagem compactada está danificada.
fail-packed = Descompacte este arquivo primeiro e escolha a imagem que está dentro.
fail-image-on-target = A imagem está na unidade em que você vai gravar.
fail-io = A unidade parou de responder. Pode ter sido desconectada ou estar falhando.
fail-changed = A imagem mudou durante a gravação. Confira se o download terminou e grave de novo.
fail-stopped = Parou sem dizer por quê.

## Why a drive is never erased

refusal-system = Esta unidade roda o seu sistema, então aqui só dá para ver.
refusal-internal = Unidades internas nunca são apagadas aqui.
refusal-optical = Unidades de disco óptico não podem ser gravadas aqui.
refusal-read-only = A unidade é somente leitura.
refusal-empty = Não há nada na unidade.
refusal-in-use = Parte da unidade está desbloqueada ou em uso por outro volume.

## Preferences and About

prefs-general-about = Como o Rivet Disk Jockey se comporta
prefs-appearance-about = O estilo, as cores e o tamanho do texto
prefs-tools-about = O que os assistentes de IA podem usar e quando perguntam
prefs-keyboard-about = Teclas e o que fazem
prefs-writing = Gravação de imagens
prefs-window = Janela
prefs-sidebar = Mostrar a barra lateral
about-line = Cuida das suas unidades e grava imagens em pen drives.
tool-list_drives = Listar unidades
tool-list_drives-about = As unidades e partições do computador, com tamanhos, sistemas de arquivos, pontos de montagem e saúde.
