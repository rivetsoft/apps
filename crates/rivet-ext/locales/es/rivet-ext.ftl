# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The Plugins page in Preferences

installed = Instalados
no-plugins = Aún no hay complementos para { $app }
needs = Necesita { $what }
tag-changes = Cambia
tag-reads = Lee
tag-network = Red
plugins-go-in = Los complementos van en { $path }
newer-app = una versión más reciente de esta aplicación

## Problems running a plugin

plugin-off = Ese complemento está desactivado
keeps-stopping = { $name } se detiene una y otra vez, así que está en pausa un minuto
plugin-stopped = El complemento se detuvo
plugin-too-long = { $seconds ->
    [one] El complemento tardó más de { $seconds } segundo
   *[other] El complemento tardó más de { $seconds } segundos
}
plugin-no-program = El complemento no tiene programa
plugin-failed = El complemento no pudo hacer eso
not-installed = { $program } no está instalado
cant-start = No se pudo iniciar { $program }: { $error }
no-pipe = No se pudo comunicar con el complemento

## Problems running a formatter

formatter-cant-start = No se pudo iniciar el formateador
formatter-no-program = El formateador no tiene programa
formatter-too-long = { $seconds ->
    [one] { $program } tardó más de { $seconds } segundo
   *[other] { $program } tardó más de { $seconds } segundos
}
cant-format = { $program } no pudo formatear este archivo
formatter-said = { $program }: { $why }
not-text = { $program } devolvió algo que no es texto
