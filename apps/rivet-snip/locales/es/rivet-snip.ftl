# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-snip --help, and what it prints. Keep the commands, their options, FILE and SECONDS as they are; the descriptions are lined up after them by the program.

help-title = Rivet Snip: recorta y marca capturas de pantalla
help-usage = Uso:
help-desktop-entry = Añadir Rivet Snip al lanzador de apps (para este usuario)
help-help = Esta ayuda
help-version = La versión
cli-added = Añadido { $path }
help-open-file = Abrir una imagen (PNG, JPEG o WebP) para recortarla y marcarla
help-stdin = Leer la imagen de la entrada estándar
help-capture =
    Hacer una captura de la pantalla y abrirla, tras una espera
    si se pide
help-clipboard = Abrir la imagen del portapapeles
help-empty = Abrir sin imagen: haz una captura, abre una o pega una
help-options = Opciones:
help-replace =
    Guardar sobrescribe FILE. Sin esto, Guardar crea un archivo nuevo
    junto a FILE y el original queda como estaba.
help-compositor =
    Para un compositor: ejecuta `rivet-snip FILE --replace` sobre la captura que guardó, o envía el PNG
    a `rivet-snip -`. En la ventana: Ctrl+C copia la imagen, Ctrl+S la guarda.

## Errors on the command line, after "rivet-snip: ". Clauses in lower case. $error is the system's reason.

error-no-program = no se encontró este programa: { $error }
error-write = no se pudo escribir { $path }: { $error }
error-unknown-option = opción desconocida { $option } (ver --help)
error-window = no se pudo abrir la ventana: { $error }
error-settings = no se pudieron guardar los ajustes: { $error }
error-delay = --delay necesita un número de segundos, hasta 60

## Why a picture couldn't be opened or taken. $path is a file; $error the reason. Lower-case parts are put after one of the sentences.

cant-open-picture = No se pudo abrir la imagen: { $error }.
cant-take-screenshot = No se pudo hacer la captura: { $error }.
cant-open-clipboard = No se pudo abrir la imagen del portapapeles: { $error }.
cant-read-file = No se pudo leer { $path }: { $error }
cant-open-file = No se pudo abrir { $path }: { $error }
cant-save-file = No se pudo guardar { $path }: { $error }.
not-a-picture = no es una imagen que se pueda leer ({ $error })
picture-empty = la imagen está vacía
cant-read-stdin = no se pudo leer la imagen: { $error }
no-picture-came = no llegó ninguna imagen
screenshot-refused = el escritorio no permitió la captura
clipboard-needs-wl-paste = leer el portapapeles desde la línea de órdenes necesita wl-paste (wl-clipboard)
clipboard-no-picture = no hay ninguna imagen en el portapapeles

## File names.

file-screenshot = Captura de pantalla de { $date }
file-marked = { $name } marcado
file-picture = Imagen

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Archivo
menu-edit = Editar
menu-view = Ver
menu-help = Ayuda
menu-button = Menú

## Keyboard actions: menu items, Quick Actions, the Keyboard page and the tools' tooltips.

action-take_screenshot = Hacer una captura
action-open = Abrir…
action-copy = Copiar
action-save_as = Guardar como…
action-close_after_copying = Cerrar después de copiar
action-remove_mark = Quitar la marca
action-undo_crop = Deshacer el recorte
action-zoom_fit = Ajustar a la ventana
action-actual_size = Tamaño real
action-tool_select = Seleccionar
action-tool_crop = Recortar
action-tool_arrow = Flecha
action-tool_line = Línea
action-tool_box = Rectángulo
action-tool_oval = Óvalo
action-tool_pen = Lápiz
action-tool_highlighter = Resaltador
action-tool_text = Texto
action-tool_number = Número
action-tool_blur = Desenfocar
action-about = Acerca de Rivet Snip
group-tools = Herramientas
group-help = Ayuda

## Keyboard page: keys that can't be changed. Keep the key names; translate the words in them ("drag", "scroll").

key-paste-a-picture = Pegar una imagen
key-clear-the-selection-or-stop-a-crop = Quitar la selección o detener un recorte
key-keep-a-line-straight-or-a-shape-square = Mantener una línea recta o una forma cuadrada
key-finish-the-text-start-a-new-line-in-it = Terminar el texto / empezar una línea nueva
key-zoom = Zoom
key-move-around-a-zoomed-picture = Moverse por una imagen ampliada
keys-shift-drag = Shift+arrastrar
keys-ctrl-scroll = Ctrl+rueda
keys-scroll-or-middle-drag = Rueda, o arrastrar con el botón central

## What each tool does, after its name in its tooltip.

tip-select = Mueve una marca.
tip-select-remove = Mueve una marca, o quítala con { $keys }.
tip-crop = Arrastra sobre la parte que quieres conservar.
tip-blur = Arrastra sobre lo que no debe leerse.
tip-text = Haz clic, escribe y pulsa Intro.
tip-number = Cada clic pone el número siguiente.
tip-shape = Mantén Shift para que quede recto o cuadrado.
tip-tool = { $tool }. { $what }

## The toolbar and the bar at the bottom.

tip-with-keys = { $tip } ({ $keys })
toolbar-save = Guardar
toolbar-copy = Copiar
colors = Color
color-red = Rojo
color-orange = Naranja
color-yellow = Amarillo
color-green = Verde
color-blue = Azul
color-pink = Rosa
color-white = Blanco
color-black = Negro
widths = Grosor de línea
width-thin = Fino
width-medium = Medio
width-thick = Grueso
zoom-fit = Ajustado

## The picture.

empty-title = Aún no hay imagen
empty-line = Haz una captura, abre una imagen con Ctrl+O o pega una con Ctrl+V.
canvas = Imagen
drop-open = Suelta para abrir
sample-text = Pulsa este

## The status bar.

said-copied = Copiado al portapapeles
said-saved = Guardado como { $path }
said-cropped = Recortado a { $width } × { $height }
said-drop-first = Copia o guarda las marcas primero y luego vuelve a soltar la imagen.

## Questions and the file picker.

ask-close = ¿Cerrar sin copiar ni guardar?
ask-close-button = Cerrar
ask-open = ¿Abrir otra imagen sin copiar ni guardar esta?
ask-open-button = Abrir otra
ask-line = Las marcas que hiciste se perderán.
ask-keep = Seguir editando
picker-save = Guardar imagen
picker-open = Abrir imagen
filter-png = Imágenes PNG

## Preferences.

prefs-appearance-about = Colores, estilo y tamaño del texto
prefs-keyboard-about = Las teclas y lo que hacen
about-line = Recorta y marca capturas de pantalla, y luego cópialas o guárdalas
