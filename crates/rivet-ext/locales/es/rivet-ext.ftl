# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The Plugins page in Preferences

installed = Instalados
no-plugins = Aún no hay complementos para { $app }
needs = Necesita { $what }
tag-changes = Cambia
tag-reads = Lee
tag-network = Red
tag-no-sandbox = Sin aislamiento
no-sandbox-hint = Aquí no hay aislamiento: instala bubblewrap o ejecútalo sin él
run-unsandboxed = Ejecutar sin aislamiento
plugins-go-in = Los complementos van en { $path }
newer-app = una versión más reciente de esta aplicación

## Problems running a plugin

plugin-off = Ese complemento está desactivado
keeps-stopping = { $name } se detiene una y otra vez, así que está en pausa un minuto
plugin-api-newer = { $name } necesita una versión más nueva de esta app
plugin-api-mismatch = { $name } no funciona con esta versión de la app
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

## Installing plugins from the plugin list

revoked-hint = Desactivado por la lista de complementos: { $reason }
list-unreadable = la lista de complementos no se puede leer ahora mismo
revoked-unreadable = la lista de complementos retirados no se puede leer ahora mismo
cant-read = no se pudo leer { $path }: { $error }
no-list = No se pudo obtener la lista de complementos. Revisa tu conexión e inténtalo de nuevo.
no-release = { $name } no tiene una versión para esta versión de { $app }.
no-release-apps = { $name } aún no tiene una versión para las apps de Rivetsoft.
not-matching = La descarga no coincide con la lista de complementos, así que no se instaló nada. Inténtalo más tarde.
not-a-source = { $source } no es un archivo, una carpeta ni una dirección
download-failed = La descarga falló. Revisa tu conexión e inténtalo de nuevo.
install-curl = Instala curl para descargar complementos.
cant-run = no se pudo ejecutar { $program }: { $error }
not-a-plugin = Ese archivo no es un complemento: debería ser un .tar.gz con un plugin.conf dentro.
bad-id = «{ $id }» no puede ser el nombre de la carpeta de un complemento: usa minúsculas, dígitos y guiones.
no-conf = Esa carpeta no tiene un plugin.conf.
needs-newer = { $name } necesita una versión más reciente de { $app }.
adds-nothing = Su plugin.conf no añade nada a las apps, así que no se puede instalar.
link-outside = Ese complemento tiene un enlace a un lugar fuera de su propia carpeta, así que no se instaló.
not-a-file = Ese complemento contiene algo que no es un archivo ni una carpeta, así que no se instaló.
cant-make = no se pudo crear { $path }: { $error }
cant-replace = no se pudo reemplazar { $path }: { $error }
cant-place = no se pudo poner el complemento en { $path }: { $error }
cant-copy = no se pudo copiar { $path }: { $error }
cant-remove = no se pudo quitar { $path }: { $error }
not-here = no hay ningún complemento llamado { $id } instalado

## Get Plugins, the second tab of the Plugins page: the plugins in the list for this app

get-plugins = Obtener complementos
get-for = Complementos para { $app }
getting-list = Obteniendo la lista de complementos…
none-listed = Aún no hay complementos para { $app } en la lista
try-again = Reintentar
install = Instalar
installing = Instalando…
update-to = Actualizar a { $version }
is-installed = Instalado
tag-official = Oficial
get-by = Versión { $version } de { $author }
get-also-for = También para { $apps }
get-source = Código fuente
couldnt-install = No se pudo instalar { $name }: { $why }
get-foot = Un complemento instalado sigue apagado hasta que lo enciendas en Instalados.
