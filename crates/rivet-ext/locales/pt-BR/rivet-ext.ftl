# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The Plugins page in Preferences

installed = Instalados
no-plugins = Ainda não há plugins para o { $app }
needs = Precisa de { $what }
tag-changes = Altera
tag-reads = Lê
tag-network = Rede
plugins-go-in = Os plugins ficam em { $path }
newer-app = uma versão mais recente deste aplicativo

## Problems running a plugin

plugin-off = Esse plugin está desativado
keeps-stopping = { $name } para toda hora, então está pausado por um minuto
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
