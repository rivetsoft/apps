# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The Plugins page in Preferences

installed = Instalados
no-plugins = Ainda não há plugins para o { $app }
needs = Precisa de { $what }
tag-changes = Altera
tag-reads = Lê
tag-network = Rede
tag-no-sandbox = Sem sandbox
no-sandbox-hint = Não há sandbox aqui: instale o bubblewrap ou execute sem um
run-unsandboxed = Executar sem sandbox
plugins-go-in = Os plugins ficam em { $path }
newer-app = uma versão mais recente deste aplicativo

## Problems running a plugin

plugin-off = Esse plugin está desativado
keeps-stopping = { $name } para toda hora, então está pausado por um minuto
plugin-api-newer = { $name } precisa de uma versão mais nova deste app
plugin-api-mismatch = { $name } não funciona com esta versão do app
plugin-stopped = O plugin parou
plugin-too-long = { $seconds ->
    [one] O plugin demorou mais de { $seconds } segundo
   *[other] O plugin demorou mais de { $seconds } segundos
}
plugin-no-program = O plugin não tem programa
plugin-failed = O plugin não conseguiu fazer isso
not-installed = { $program } não está instalado
cant-start = Não foi possível iniciar { $program }: { $error }
no-pipe = Não foi possível falar com o plugin

## Problems running a formatter

formatter-cant-start = Não foi possível iniciar o formatador
formatter-no-program = O formatador não tem programa
formatter-too-long = { $seconds ->
    [one] { $program } demorou mais de { $seconds } segundo
   *[other] { $program } demorou mais de { $seconds } segundos
}
cant-format = { $program } não conseguiu formatar este arquivo
formatter-said = { $program }: { $why }
not-text = { $program } devolveu algo que não é texto

## Installing plugins from the plugin list

revoked-hint = Desativado pela lista de plugins: { $reason }
list-unreadable = a lista de plugins não pode ser lida agora
revoked-unreadable = a lista de plugins revogados não pode ser lida agora
cant-read = não foi possível ler { $path }: { $error }
no-list = Não foi possível obter a lista de plugins. Verifique sua conexão e tente de novo.
no-release = { $name } não tem uma versão para esta versão de { $app }.
no-release-apps = { $name } ainda não tem uma versão para os apps da Rivetsoft.
not-matching = O download não corresponde à lista de plugins, então nada foi instalado. Tente mais tarde.
not-a-source = { $source } não é um arquivo, uma pasta nem um endereço
download-failed = O download falhou. Verifique sua conexão e tente de novo.
install-curl = Instale o curl para baixar plugins.
cant-run = não foi possível executar { $program }: { $error }
not-a-plugin = Esse arquivo não é um plugin: deveria ser um .tar.gz com um plugin.conf dentro.
bad-id = “{ $id }” não pode ser o nome da pasta de um plugin: use letras minúsculas, dígitos e hifens.
no-conf = Essa pasta não tem um plugin.conf.
needs-newer = { $name } precisa de uma versão mais recente de { $app }.
adds-nothing = O plugin.conf dele não adiciona nada aos apps, então ele não pode ser instalado.
link-outside = Esse plugin tem um link para um lugar fora da própria pasta, então não foi instalado.
not-a-file = Esse plugin tem algo que não é um arquivo nem uma pasta, então não foi instalado.
cant-make = não foi possível criar { $path }: { $error }
cant-replace = não foi possível substituir { $path }: { $error }
cant-place = não foi possível colocar o plugin em { $path }: { $error }
cant-copy = não foi possível copiar { $path }: { $error }
cant-remove = não foi possível remover { $path }: { $error }
not-here = nenhum plugin chamado { $id } está instalado

## Get Plugins, the second tab of the Plugins page: the plugins in the list for this app

get-plugins = Obter plugins
get-for = Plugins para o { $app }
getting-list = Obtendo a lista de plugins…
none-listed = Ainda não há plugins para o { $app } na lista
try-again = Tentar novamente
install = Instalar
installing = Instalando…
update-to = Atualizar para { $version }
is-installed = Instalado
tag-official = Oficial
get-by = Versão { $version } por { $author }
get-also-for = Também para { $apps }
get-source = Código-fonte
couldnt-install = Não foi possível instalar { $name }: { $why }
get-foot = Um plugin instalado fica desligado até você ligá-lo em Instalados.
