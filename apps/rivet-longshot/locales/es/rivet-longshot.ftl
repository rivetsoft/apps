# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-longshot --help, and what it prints. Keep the command, its options and PICTURE, FOLDER as they are; the descriptions are lined up after them by the program.

help-title = Rivet Long Shot: mira las imágenes de una carpeta
help-usage = Uso:
help-open-empty = Abrir sin imagen: abre una o suéltala aquí
help-open-picture = Abrir una imagen y recorrer el resto de su carpeta
help-open-folder = Abrir la primera imagen de una carpeta
help-sort =
    Recorrer la carpeta en este orden (Rivet Files
    pasa el orden en que muestra la carpeta)
help-slideshow = Empezar una presentación desde esta imagen
help-desktop-entry = Añadir Rivet Long Shot al lanzador de apps (para este usuario)
help-help = Esta ayuda
help-version = La versión
help-keys =
    Teclas: Left y Right avanzan, + y - hacen zoom, 0 ajusta, 1 muestra al 100%, R y Shift+R giran,
    H y V voltean, F5 empieza una presentación, F11 llena la pantalla, I muestra los detalles,
    Delete mueve la imagen a la papelera.
cli-added = Añadido { $path }

## Errors on the command line, after "rivet-longshot: ". Clauses in lower case.

error-no-program = no se encontró este programa: { $error }
error-write = no se pudo escribir { $path }: { $error }
error-sort = --sort admite name, size, type o modified
error-unknown-option = opción desconocida { $option } (ver --help)
error-window = no se pudo abrir la ventana: { $error }
error-settings = no se pudieron guardar los ajustes: { $error }
error-samples = no se pudieron crear las imágenes de muestra: { $error }

## The window title.

window-title = { $name } – Rivet Long Shot

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Archivo
menu-edit = Editar
menu-view = Ver
menu-help = Ayuda
menu-button = Menú
menu-open-with = Abrir con
menu-copy = Copiar
menu-slideshow-speed = Velocidad de la presentación
menu-every-seconds = { $seconds ->
    [one] Cada segundo
   *[other] Cada { $seconds } segundos
}

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Abrir…
action-open_folder = Abrir carpeta…
action-save = Guardar la imagen girada
action-save_as = Guardar una copia…
action-set_wallpaper = Usar como fondo de pantalla
action-turn_left = Girar a la izquierda
action-turn_right = Girar a la derecha
action-flip_across = Voltear horizontalmente
action-flip_down = Voltear verticalmente
action-previous = Anterior
action-next = Siguiente
action-first = Primera imagen
action-last = Última imagen
action-fit = Ajustar a la ventana
action-actual_size = Tamaño real
action-details = Detalles
action-strip = Tira de imágenes
action-slideshow = Presentación
action-about = Acerca de Rivet Long Shot

## Keyboard page: keys that can't be changed.

key-copy-the-picture = Copiar la imagen
key-pause-the-slideshow = Pausar la presentación
key-leave-the-slideshow-or-full-screen = Salir de la presentación o la pantalla completa

## The toolbar: tooltips on its buttons.

tip-open = Abrir una imagen
tip-previous = Anterior
tip-next = Siguiente
tip-details = Detalles
tip-slideshow = Presentación
tip-turn-right = Girar a la derecha
tip-turn-left = Girar a la izquierda
tip-zoom-in = Acercar
tip-zoom-out = Alejar
tip-flip = Voltear horizontalmente
tip-flip-key = Voltear horizontalmente ({ $across })
tip-flip-keys = Voltear horizontalmente ({ $across }); { $down } voltea verticalmente
tip-zoom = Ajustar a la ventana o mostrar al 100%
tip-zoom-keys = Ajustar a la ventana ({ $fit }) o mostrar al 100% ({ $actual })
tip-zoom-fit-key = Ajustar a la ventana ({ $fit }) o mostrar al 100%
tip-zoom-actual-key = Ajustar a la ventana o mostrar al 100% ({ $actual })

## The toolbar: the picture's place in its folder and the zoom level.

count = { $place } de { $total }
zoom-fit = Ajust.
zoom-percent = { $percent } %
zoom-name = Zoom, { $level }

## Messages that show for a few seconds at the bottom. $name is a picture's file name; $error is the system's reason.

said-saved-turned = Guardada girada.
said-trashed = “{ $name }” se movió a la papelera.
said-copy-saved = Copia guardada como “{ $name }”.
said-copied = “{ $name }” copiada.
said-wallpaper = “{ $name }” es ahora el fondo de pantalla.
error-copy-save = No se pudo guardar una copia como “{ $name }”: { $error }.
error-trash = “{ $name }” no se pudo mover a la papelera ({ $error }).
error-restore-taken = “{ $name }” sigue en la papelera: otro archivo tiene ahora su nombre.
error-restore = “{ $name }” no se pudo devolver a su sitio ({ $error }).
error-wallpaper = No se pudo contactar con Rivet Shell para cambiar el fondo de pantalla.
error-read = No se pudo leer la imagen ({ $error }).
error-read-plain = No se pudo leer la imagen.
error-copy = No se pudo copiar la imagen.

## Saving a turned picture: why it didn't work.

error-read-again = No se pudo volver a leer la imagen ({ $error }).
error-jpeg-layout = Los detalles de este JPEG están organizados de una forma que no se puede cambiar con seguridad, así que se dejó como estaba.
error-write-turned = No se pudo escribir la imagen girada ({ $error }).
error-cant-turn-kind = Este tipo de imagen no se puede guardar girada.
error-permission = No tienes permiso para cambiar esta imagen.
error-save-turned = No se pudo guardar la imagen girada ({ $error }).

## The file picker.

picker-open-folder = Abrir una carpeta
picker-open-picture = Abrir una imagen
picker-pictures = Imágenes
picker-save-copy = Guardar una copia
picker-kind-pictures = Imágenes { $kind }

## The picture.

picture-cant-show = “{ $name }” no se puede mostrar
picture-paused = Presentación en pausa
empty-title = Ninguna imagen abierta
empty-line = Abre una o suéltala aquí para ver su carpeta.
empty-open = Abrir…
drop-to-open = Suelta para abrir
arrow-previous = Imagen anterior
arrow-next = Imagen siguiente
arrow-previous-tip = Anterior (Left)
arrow-next-tip = Siguiente (Right)
strip-name = Imágenes de esta carpeta

## A bar over the picture while it's turned or flipped.

turn-view-only = Girada solo para verla: este tipo de imagen no se puede guardar girada.
turn-ask = Girada para verla. ¿Guardarla así?
turn-save = Guardar
turn-back = Deshacer el giro

## "Save the turned picture?", asked before moving on from a turned picture.

ask-title = ¿Guardar la imagen girada?
ask-save = Guardar girada
ask-leave = Dejarla como estaba
ask-note-only = Solo cambia la nota que indica qué lado va arriba, así que no se pierde ningún píxel.
ask-rewrite = Se vuelve a escribir como { $kind } con los mismos píxeles.
ask-rewrite-camera = Se vuelve a escribir como { $kind } con los mismos píxeles. Sus datos de cámara no se conservan.

## The details beside the picture. Row names are narrow; keep them short.

details-kind-size = { $kind } · { $size }
details-picture = Imagen
details-camera = Cámara
details-size = Tamaño
details-pixels = { $width } × { $height } píxeles
details-kind = Tipo
details-color = Color
details-frames = Fotogramas
details-frames-value = { $frames }, { $seconds } segundos
details-file-size = Tamaño del archivo
details-changed = Modificado
details-changed-value = { $date }, { $time }
details-folder = Carpeta

## Preferences: the line under each page's title, and the About page.

prefs-appearance-about = Colores, estilo y tamaño del texto
prefs-keyboard-about = Las teclas y lo que hacen
about-line = Mira las imágenes de una carpeta

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Ofrecer sus herramientas a asistentes de IA por la entrada y salida estándar
prefs-tools-about = Qué pueden usar los asistentes de IA y cuándo preguntan
tool-list_pictures = Listar las imágenes de una carpeta
tool-list_pictures-about = Las imágenes de una carpeta, en el orden en que el visor las recorre, cada una con su tamaño y cuándo se modificó.
tool-read_details = Leer los detalles de una imagen
tool-read_details-about = El tamaño en píxeles, el formato, los colores, los fotogramas y lo que anotó la cámara: cuándo, la cámara, el objetivo, la exposición y el lugar.
tool-turn_picture = Girar o voltear una imagen
tool-turn_picture-about = Gira una imagen un cuarto de vuelta, la pone boca abajo o la voltea, y la guarda así en su archivo.
tool-open_picture = Abrir una imagen en Rivet Long Shot
tool-open_picture-about = Muestra una imagen a la persona en una ventana de Rivet Long Shot, con el resto de su carpeta para recorrer.
