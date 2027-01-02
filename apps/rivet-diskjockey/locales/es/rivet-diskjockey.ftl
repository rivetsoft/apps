# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Command line

help-title = Rivet Disk Jockey: cuida tus unidades y graba imágenes en memorias USB
help-usage = Uso:
help-open = Abrir la ventana
help-image = Abrir con una imagen lista para grabar
help-device = Mostrar una unidad
help-screenshot = Dibujar la ventana con datos de ejemplo y guardarla
help-desktop-entry = Añadir Rivet Disk Jockey al lanzador de aplicaciones de este usuario
help-mcp = Ofrecer sus herramientas a asistentes de IA por la entrada y salida estándar
help-version = Mostrar la versión
cli-added = Añadido { $path }
error-unknown-option = opción desconocida { $option }

## Menus, tooltips and keys

menu-file = Archivo
menu-edit = Editar
menu-view = Ver
menu-help = Ayuda
action-open = Elegir imagen…
action-sidebar = Mostrar la barra lateral
action-about = Acerca de Rivet Disk Jockey
tip-menu = Menú
tip-hide-sidebar = Ocultar la barra lateral
tip-show-sidebar = Mostrar la barra lateral
tip-reload = Volver a leer las unidades
close-preferences-or-a-dialog = Cerrar Preferencias o un diálogo

## Sidebar

sidebar-drives = Unidades
sidebar-images = Imágenes
empty-drives = No se encontraron unidades
empty-drives-hint = Conecta una y aparecerá aquí.

## A drive's page

card-drive = Unidad
drive-model = Modelo
drive-size = Tamaño
drive-connection = Conexión
drive-device = Dispositivo
drive-table = Tabla de particiones
drive-health = Estado
bus-card = Tarjeta de memoria
bus-file = Archivo de imagen
bus-internal = Interna
health-good = Bueno
health-failing = Fallando
health-celsius = { $n } °C
health-hours = { $count ->
    [one] { $count } hora encendida
   *[other] { $count } horas encendida
}
health-bad-sectors = { $count ->
    [one] { $count } sector defectuoso
   *[other] { $count } sectores defectuosos
}
needs-udisks = Para cambiar unidades hace falta UDisks, que no se está ejecutando.
button-eject = Expulsar
button-power-off = Apagar
button-write-here = Grabar imagen aquí
button-format-drive = Formatear unidad…

## Partitions

volume-whole = Unidad entera
volume-numbered = Partición { $n }
volume-used = { $used } de { $size } usados
volume-mounted = Montada en { $path }
volume-unmounted = Sin montar
volume-swap = En uso como intercambio
fs-none = Sin sistema de archivos
fs-swap = Intercambio
fs-encrypted = Cifrada
button-mount = Montar
button-unmount = Desmontar
button-rename = Cambiar nombre…
button-check = Comprobar
button-format = Formatear…

## Writing an image

write-title = Grabar imagen
card-image = Imagen
card-target = Unidad
button-choose-image = Elegir imagen…
picker-title = Elegir una imagen
picker-images = Imágenes de disco
write-sha256 = SHA-256 (opcional)
write-sha256-hint = Pega la suma de la página de descarga
write-sha256-wrong = Una suma SHA-256 son 64 letras y cifras.
write-no-drive = Conecta una memoria USB o una tarjeta.
write-verify = Comprobar la unidad después de grabar
button-write = Grabar…
phase-checking = Comprobando { $image }
phase-writing = Grabando { $image } en { $drive }
phase-verifying = Releyendo { $drive }
write-progress = { $percent } % · { $done } · { $speed }/s
button-stop = Detener
ended-done = { $drive } está lista
ended-done-verified = { $image } se grabó y se releyó sin errores.
ended-done-written = { $image } se grabó.
ended-failed = { $image } no se grabó
button-write-another = Grabar otra

## Questions

confirm-write-title = ¿Borrar { $drive } ({ $size })?
confirm-write-line = Todo su contenido se sustituye por { $image }.
button-write-confirm = Grabar imagen
confirm-format-volume = ¿Formatear { $volume } en { $drive } ({ $size })?
confirm-format-drive = ¿Formatear { $drive } ({ $size })?
confirm-format-line = Se borra todo su contenido.
button-format-confirm = Formatear
field-name = Nombre
rename-title = Cambiar nombre de la partición
button-rename-confirm = Cambiar nombre
confirm-stop-title = ¿Detener la grabación?
confirm-stop-line = La unidad queda a medio grabar.
button-stop-confirm = Detener grabación
button-keep-writing = Seguir grabando

## Status messages

doing-eject = Expulsando { $name }…
done-eject = Ya puedes retirar { $name }
doing-power-off = Apagando { $name }…
doing-mount = Montando { $name }…
done-mount = Montada en { $path }
doing-unmount = Desmontando { $name }…
done-unmount = { $name } desmontada
doing-check = Comprobando { $name }…
done-check = { $name } no tiene errores
doing-format = Formateando { $name }…
done-format = { $name } formateada
doing-rename = Cambiando el nombre…
done-rename = Nombre cambiado

## What went wrong

fail-check = { $name } tiene errores
fail-gone = La unidad cambió o se desconectó.
fail-dismissed = Se cerró la ventana de la contraseña.
fail-not-allowed = No tienes permiso para cambiar esta unidad.
fail-busy = La unidad está en uso. Cierra lo que tengas abierto en ella e inténtalo de nuevo.
fail-checksum = La imagen no coincide con la suma SHA-256, así que no se grabó nada.
fail-differs = Lo releído no coincide. La unidad puede estar gastada o ser falsa.
fail-too-big = La imagen es más grande que la unidad.
fail-cancelled = Se detuvo antes de terminar.
fail-corrupt = La imagen comprimida está dañada.
fail-packed = Descomprime primero este archivo y elige la imagen que contiene.
fail-image-on-target = La imagen está en la unidad en la que vas a grabar.
fail-io = La unidad dejó de responder. Puede que se haya desconectado o que esté fallando.
fail-changed = La imagen cambió mientras se grababa. Asegúrate de que terminó de descargarse y vuelve a grabarla.
fail-stopped = Se detuvo sin decir por qué.

## Why a drive is never erased

refusal-system = Esta unidad ejecuta tu sistema, así que es de solo lectura aquí.
refusal-internal = Las unidades internas nunca se borran aquí.
refusal-optical = Aquí no se puede grabar en unidades de disco óptico.
refusal-read-only = La unidad es de solo lectura.
refusal-empty = No hay nada en la unidad.
refusal-in-use = Parte de la unidad está desbloqueada o la usa otro volumen.

## Preferences and About

prefs-general-about = Cómo se comporta Rivet Disk Jockey
prefs-appearance-about = El estilo, los colores y el tamaño del texto
prefs-tools-about = Qué pueden usar los asistentes de IA y cuándo preguntan
prefs-keyboard-about = Teclas y lo que hacen
prefs-writing = Grabación de imágenes
prefs-window = Ventana
prefs-sidebar = Mostrar la barra lateral
about-line = Cuida tus unidades y graba imágenes en memorias USB.
tool-list_drives = Listar unidades
tool-list_drives-about = Las unidades y particiones del equipo, con tamaños, sistemas de archivos, puntos de montaje y estado.
