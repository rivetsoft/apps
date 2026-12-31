# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Preferences pages: the sidebar names, each page's title and the line under it.

prefs-views = Vistas
prefs-behavior = Comportamiento
prefs-menu = Menú
prefs-modules = Módulos
prefs-system = Sistema
prefs-plugins = Complementos
prefs-menu-title = Menú y barra de herramientas
prefs-appearance-about = El aspecto de Rivet Files: estilo, colores, iconos y fuentes
prefs-views-about = Cómo muestran las carpetas sus archivos
prefs-behavior-about = Cómo funcionan los clics, el borrado y el teclado
prefs-menu-about = Si se ve la barra de menús, y los botones de la barra de herramientas
prefs-modules-about = Herramientas extra que puedes activar o desactivar
prefs-system-about = Cómo se integra Rivet Files en el escritorio y la terminal
prefs-ai-tools-about = Qué pueden usar los asistentes de IA, y cuándo preguntan
prefs-plugins-about = Lo que los complementos añaden a Rivet Files, y cuáles están activados
prefs-keyboard-about = Las teclas y lo que hacen

## Messages after an action: short lines in the status bar.

flash-opening = Abriendo “{ $name }”…
flash-restore-to-open = Restaura el elemento de la Papelera para abrirlo.
flash-cut = { $count ->
    [one] { $count } elemento cortado. Pega para moverlo.
   *[other] { $count } elementos cortados. Pega para moverlos.
}
flash-copied = { $count ->
    [one] { $count } elemento copiado. Pega para copiarlo.
   *[other] { $count } elementos copiados. Pega para copiarlos.
}
flash-undo = Deshecho: { $what }
flash-redo = Rehecho: { $what }
flash-nothing-to-undo = Nada que deshacer
flash-nothing-to-redo = Nada que rehacer
flash-bookmarked = “{ $name }” añadido a marcadores
flash-location-copied = Ubicación copiada
flash-safe-to-remove = Ya puedes retirar { $name } con seguridad
flash-window-failed = No se pudo abrir una ventana: { $error }
flash-vim-keys-on = Las teclas de Vim están activadas: pulsa / para buscar, o desactívalas en Preferencias, Comportamiento
flash-menu-bar-hidden = Barra de menús oculta.
flash-menu-bar-hidden-key = Barra de menús oculta. Pulsa { $key } para volver a mostrarla.
flash-desktop-colors = Los colores del escritorio cambiaron. Rivet ya los usa.

## Names for new items, before the person renames them.

new-folder-name = Carpeta sin título
new-file-name = Documento sin título

## Error windows: a title, and a line saying what happened.

error-open-title = No se pudo abrir
error-open-file-title = No se pudo abrir el archivo
error-open-edit-title = No se pudo abrir Rivet Edit
error-open-diskjockey-title = No se pudo abrir Rivet Disk Jockey
error-open-longshot-title = No se pudo abrir Rivet Long Shot
error-terminal-title = No se pudo abrir una terminal
error-eject-title = No se pudo expulsar
error-run-title = No se pudo ejecutar
error-undo-rename-title = No se puede deshacer el cambio de nombre
error-gone = { $path } ya no existe.
error-eject = { $name } está en uso o no tienes permiso para desmontarlo.
error-already-exists = “{ $name }” ya existe.

## Status bar

status-vim-visual = -- VISUAL --

## The menu bar. Menu names are short; the bar is narrow.

menu-file = Archivo
menu-edit = Editar
menu-view = Ver
menu-go = Ir
menu-bookmarks = Marcadores
menu-help = Ayuda
menu-empty-trash = Vaciar la Papelera
menu-undo-what = Deshacer { $what }
menu-redo-what = Rehacer { $what }
menu-cut = Cortar
menu-copy = Copiar
menu-paste = Pegar
menu-bulk-rename = Renombrar en lote…
menu-restore = Restaurar
menu-thumbnails = Miniaturas de imágenes
menu-sort = Ordenar elementos
menu-connect-to-server = Conectar a un servidor…
menu-about = Acerca de Rivet Files
menu-leave-zen = Salir del modo Zen
menu-show-menu-bar = Mostrar la barra de menús
menu-customize-toolbar = Personalizar la barra de herramientas…
menu-reset-toolbar = Restablecer la barra de herramientas
menu-edit-location = Editar la ubicación
menu-open-in-new-tab = Abrir en una pestaña nueva
menu-open = Abrir
menu-rename-bookmark = Renombrar…
menu-remove-bookmark = Quitar
menu-unmount = Desmontar
menu-open-in-diskjockey = Abrir en Rivet Disk Jockey

## Sorting, in the View menu and the column headers' menu.

sort-by-name = Por nombre
sort-by-size = Por tamaño
sort-by-type = Por tipo
sort-by-modified = Por fecha de modificación
sort-reversed = Orden inverso
sort-folders-first = Carpetas primero

## What an action undoes, after "Undo" or "Redo" in the Edit menu and the status bar.
## $count is the number of items; $name is a file's name.

undo-copy = { $count ->
    [one] copia
   *[other] copia ({ $count } elementos)
}
undo-move = { $count ->
    [one] movimiento
   *[other] movimiento ({ $count } elementos)
}
undo-trash = { $count ->
    [one] envío a la Papelera
   *[other] envío a la Papelera ({ $count } elementos)
}
undo-restore = { $count ->
    [one] restauración
   *[other] restauración ({ $count } elementos)
}
undo-rename = { $count ->
    [one] cambio de nombre
   *[other] cambio de nombre ({ $count } elementos)
}
undo-rename-to = cambio de nombre a “{ $name }”
undo-create = creación de “{ $name }”

## What an action did, shown in the status bar with an Undo button.
## $count is the number of items; $name is the file's name when there is one.

done-copied = { $count ->
    [one] “{ $name }” copiado.
   *[other] { $count } elementos copiados.
}
done-moved = { $count ->
    [one] “{ $name }” movido.
   *[other] { $count } elementos movidos.
}
done-trashed = { $count ->
    [one] “{ $name }” movido a la Papelera.
   *[other] { $count } elementos movidos a la Papelera.
}
done-restored = { $count ->
    [one] “{ $name }” restaurado.
   *[other] { $count } elementos restaurados.
}
done-renamed-many = { $count ->
    [one] { $count } elemento renombrado.
   *[other] { $count } elementos renombrados.
}
done-renamed = Renombrado a “{ $name }”.

## Window buttons, for screen readers.

window-minimize = Minimizar
window-restore = Restaurar
window-maximize = Maximizar
window-close = Cerrar

## Tooltips on the toolbar and status bar buttons.

tip-back = Atrás
tip-forward = Adelante
tip-up = Abrir la carpeta superior
tip-type-location = Escribir una ubicación
tip-search = Buscar
tip-icon-view = Vista de iconos
tip-list-view = Vista de lista
tip-compact-view = Vista compacta
tip-column-view = Vista de columnas
tip-show-hidden = Mostrar archivos ocultos
tip-sidebar = Mostrar u ocultar la barra lateral
tip-peek = Mostrar u ocultar el panel Peek
tip-filters = Filtros
tip-menu = Menú
tip-menu-key = Menú ({ $key } vuelve a mostrar la barra de menús)
tip-new-tab = Pestaña nueva
tip-show-places = Mostrar lugares
tip-show-tree = Mostrar el árbol de carpetas
tip-hide-sidebar = Ocultar la barra lateral (F9)
tip-show-sidebar = Mostrar la barra lateral (F9)
tip-hide-peek = Ocultar el panel Peek (F11)
tip-show-peek = Mostrar el panel Peek (F11)
tip-zoom-out = Alejar
tip-zoom-in = Acercar
tip-eject = Expulsar

## For screen readers.

a11y-toolbar = Barra de herramientas
a11y-zoom = Zoom
a11y-disk-full = { $percent } % lleno

## The location bar and search.

location-hint = Escribe una ruta, p. ej. /home o ~/Documentos
error-location-title = Ubicación no encontrada
error-location = “{ $location }” no existe.
search-hint = Filtrar esta carpeta
search-tip = Enter busca también en las subcarpetas
search-subfolders = Buscar en subcarpetas
crumb-search = Búsqueda de “{ $query }” en { $folder }

## The status bar at the bottom of the window.

status-searching = Buscando… { $count } encontrados
status-items = { $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
}
status-folder-selected = { $count ->
    [one] “{ $name }” seleccionada (contiene { $count } elemento)
   *[other] “{ $name }” seleccionada (contiene { $count } elementos)
}
status-file-selected = “{ $name }” seleccionado ({ $size })
status-folders-selected = { $count ->
    [one] { $count } carpeta seleccionada
   *[other] { $count } carpetas seleccionadas
}
status-items-selected = { $count ->
    [one] { $count } elemento seleccionado ({ $size })
   *[other] { $count } elementos seleccionados ({ $size })
}
status-folders-and-items-selected = { $folders ->
    [one] { $folders } carpeta seleccionada
   *[other] { $folders } carpetas seleccionadas
}, { $count ->
    [one] { $count } elemento más seleccionado ({ $size })
   *[other] { $count } elementos más seleccionados ({ $size })
}
status-op = { $verb } “{ $name }”…
status-op-count = { $verb } “{ $name }”… ({ $at } de { $total })

## The sidebar.

sidebar-my-computer = Mi equipo
sidebar-bookmarks = Marcadores
sidebar-devices = Dispositivos
sidebar-network = Red
sidebar-places = Lugares
sidebar-folders = Carpetas

## Places: names of folders and locations. The user folders (Desktop, Documents…) show their real names when they have one.

place-home = Carpeta personal
place-file-system = Sistema de archivos
place-recent = Recientes
place-trash = Papelera
place-network = Red
place-network-tip = Recursos de red montados
place-desktop = Escritorio
place-documents = Documentos
place-music = Música
place-pictures = Imágenes
place-videos = Vídeos
place-downloads = Descargas
place-host-files = Archivos del sistema anfitrión
place-host-files-tip = Las carpetas de sistema del propio equipo, no las copias del Flatpak

## Buttons used in several windows.

button-create = Crear
button-rename = Renombrar
button-open = Abrir
button-remove = Quitar
button-delete-permanently = Eliminar definitivamente
button-move-to-trash = Mover a la Papelera

## The Compress window: makes an archive (zip, tar…) of the selected items.

compress-title = Comprimir
compress-what = { $count ->
    [one] Crear un archivo comprimido de “{ $name }”
   *[other] Crear un archivo comprimido de { $count } elementos
}
compress-name = Nombre del archivo comprimido
compress-format = Formato
compress-not-installed = No está instalado en este sistema

## Rename and New Folder / New Document windows.

rename-title = Renombrar
new-folder-title = Carpeta nueva
new-document-title = Documento nuevo
new-in-folder = en “{ $folder }”
new-folder-hint = Nombre de la carpeta
new-file-hint = Nombre del archivo
new-problem-slash = Los nombres no pueden contener “/”.
new-problem-dots = Ese nombre lo reserva el sistema.
new-problem-exists = “{ $name }” ya existe aquí.
new-hidden-note = Empieza por un punto, así que quedará oculto.
error-invalid-name-title = Nombre no válido
error-name-slash = Los nombres no pueden contener “/”.
error-name-empty-or-slash = Los nombres no pueden estar vacíos ni contener “/”.
error-name-used-title = El nombre ya está en uso
error-name-used-folder = “{ $name }” ya existe en esta carpeta.
error-rename-title = No se pudo renombrar
error-could-not-rename-title = No se pudo renombrar
error-rename = No se renombró a “{ $name }”: { $error }.
error-create-title = No se pudo crear
error-create = No se creó “{ $name }”: { $error }.
error-permissions-title = No se pudieron cambiar los permisos
error-file-picker-title = No se pudo cambiar el selector de archivos
error-command-title = No se pudo crear el comando rivet-files

## Confirmations.

empty-trash-title = ¿Vaciar la Papelera?
empty-trash-line = { $count ->
    [one] { $count } elemento se eliminará para siempre. Esto no se puede deshacer.
   *[other] { $count } elementos se eliminarán para siempre. Esto no se puede deshacer.
}
close-title = ¿Detener y cerrar?
close-yes = Detener y cerrar
close-no = Continuar
close-line = { $action } no ha terminado, y al cerrar se detendrá a medias.
bookmark-rename-title = Renombrar marcador
bookmark-rename-hint = Nombre

## The Delete window.

delete-title = { $count ->
    [one] ¿Eliminar “{ $name }”?
   *[other] ¿Eliminar { $count } elementos?
}
delete-summary = { $kind ->
    [folders] { $folders ->
        [one] { $folders } carpeta
       *[other] { $folders } carpetas
    }
    [files] { $files ->
        [one] { $files } archivo
       *[other] { $files } archivos
    }
   *[both] { $folders ->
        [one] { $folders } carpeta
       *[other] { $folders } carpetas
    }, { $files ->
        [one] { $files } archivo
       *[other] { $files } archivos
    }
} · { $size }
delete-size-at-least = al menos { $size }
delete-more = …y { $count } más
delete-trash-line = Mover a la Papelera permite recuperarlos. Eliminar definitivamente no se puede deshacer.
delete-permanent-line = Se eliminarán definitivamente. Esto no se puede deshacer.

## The Open With window.

open-with-title = { $count ->
    [one] Abrir “{ $name }”
   *[other] Abrir { $count } archivos
}
open-with-search = Buscar aplicaciones
open-with-none = No hay aplicaciones que coincidan
open-with-recommended = Recomendadas
open-with-other = Otras aplicaciones
open-with-default = Predeterminada
open-with-remember = Usar siempre para este tipo de archivo
open-with-show-recommended = Mostrar solo las recomendadas
open-with-show-all = Mostrar todas las aplicaciones
flash-default-app = { $app } es ahora la aplicación predeterminada para { $kind }

## The Properties window.

props-title = Propiedades
props-summary-folder = { $count ->
    [one] { $kind } · { $count } elemento · { $size }
   *[other] { $kind } · { $count } elementos · { $size }
}
props-summary-file = { $kind } · { $size }
props-basic = Básico
props-permissions = Permisos
props-general = General
props-type = Tipo
props-contents-label = Contenido
props-contents = { $count ->
    [one] { $count } elemento, { $size }
   *[other] { $count } elementos, { $size }
}
props-contents-more = { $count ->
    [one] { $count } elemento, { $size } o más
   *[other] { $count } elementos, { $size } o más
}
props-counting = Contando…
props-size = Tamaño
props-bytes = { $count ->
    [one] { $count } byte
   *[other] { $count } bytes
}
props-link-to = Enlace a
props-location = Ubicación
props-dates = Fechas
props-modified = Modificado
props-created = Creado
props-last-opened = Último acceso
props-ownership = Propiedad
props-owner = Propietario
props-group = Grupo
props-others = Otros
props-access = Acceso
props-read = Leer
props-write = Escribir
props-open = Abrir
props-run = Ejecutar

## Preferences: Appearance.

prefs-style = Estilo
prefs-desktop-colors = Colores del escritorio
prefs-follow-desktop-colors = Seguir los colores del escritorio
prefs-no-color-file = No se encontró ningún archivo de colores del escritorio
prefs-add-matugen = Añadir plantilla a matugen
prefs-add-matugen-tip = Así las apps de Rivetsoft cambian de color con el fondo de pantalla.
prefs-matugen-failed = No se pudo actualizar la configuración de matugen: { $error }
prefs-copy-template = Copiar plantilla
prefs-copy-template-tip = Copiar el texto de la plantilla de matugen
prefs-template-copied = Plantilla copiada.
prefs-colors = Colores
prefs-light-or-dark = Claro u oscuro
prefs-follow-system = Seguir al sistema
prefs-light = Claro
prefs-dark = Oscuro
prefs-mode = Modo
prefs-mode-standard = Estándar
prefs-mode-terminal = Terminal
prefs-nerd-font-hint = Instala una Nerd Font, o elige una como fuente monoespaciada, para tener iconos de estilo terminal.
prefs-accent = Acento
prefs-icons = Iconos
prefs-icon-theme = Tema de iconos
prefs-system-named = Sistema ({ $name })
prefs-rivet-icons = Los de Rivet
prefs-rivet-icons-tip = Los iconos de Rivet, con los colores de tu escritorio
prefs-icon-color = Color de los iconos
prefs-typography = Tipografía
prefs-font = Fuente
prefs-mono-font = Fuente monoespaciada
prefs-text-size = Tamaño del texto
prefs-use-system-size = Usar el tamaño del sistema
prefs-window = Ventana
prefs-title-bar = Barra de título
prefs-title-bar-system = Sistema
prefs-title-bar-app = App
prefs-toolbar = Barra de herramientas
prefs-status-bar = Barra de estado
prefs-sidebar = Barra lateral
prefs-peek-panel = Panel Peek
prefs-top = Arriba
prefs-bottom = Abajo
prefs-left = Izquierda
prefs-right = Derecha
prefs-off = Desactivado

## Preferences: Views and Behavior.

prefs-folders = Carpetas
prefs-default-view = Vista predeterminada
prefs-show-hidden = Mostrar archivos ocultos
prefs-folders-first = Ordenar las carpetas antes que los archivos
prefs-show-thumbnails = Mostrar miniaturas de imágenes
prefs-sidebar-icons = Iconos de la barra lateral
prefs-small = Pequeños
prefs-medium = Medianos
prefs-large = Grandes
prefs-opening-deleting = Abrir y eliminar
prefs-single-click = Abrir los elementos con un solo clic
prefs-confirm-trash = Preguntar antes de mover archivos a la Papelera
prefs-keyboard-card = Teclado
prefs-vim-keys = Teclas de Vim
prefs-show-keys = Ver las teclas
prefs-menu-bar = Barra de menús
prefs-show-menu-bar = Mostrar la barra de menús

## Preferences: Modules, extra tools that can be turned on or off.

module-bulk-rename = Renombrar en lote
module-bulk-rename-about = Renombra muchos elementos a la vez. Pulsa F2 con varios seleccionados.
module-media = Convertir y redimensionar
module-media-about = Convierte imágenes, vídeos y audio, y redimensiona imágenes. Usa ffmpeg.
module-media-missing = Necesita ffmpeg, que no está instalado. Añádelo desde los paquetes de tu distribución.
module-actions = Acciones personalizadas
module-actions-about = Tus propios comandos en el menú contextual. Cada uno es un archivo aparte.
module-actions-count = { $count ->
    [one] { $count } acción: tus propios comandos en el menú contextual.
   *[other] { $count } acciones: tus propios comandos en el menú contextual.
}
module-actions-folder = Abrir la carpeta de acciones
module-actions-example = Añadir un ejemplo
module-actions-example-tip = Una pequeña acción para copiar y modificar: Make Executable

## Preferences: System. Each row is a narrow name, a status and buttons.

system-desktop = Escritorio
system-launcher = Lanzador de apps
system-added = Añadido
system-not-added = Sin añadir
system-launcher-removed = Quitado del lanzador de apps.
system-update = Actualizar
system-update-tip = Hacer que el lanzador apunte a esta copia de Rivet
system-launcher-updated = Entrada del lanzador actualizada.
system-add = Añadir
system-launcher-added = Rivet ya está en tu lanzador de apps.
system-default-manager = Gestor de archivos predeterminado
system-another-app = Otra app
system-another-app-named = Otra app ({ $name })
system-make-default = Hacer predeterminado
system-default-done = Rivet es ahora tu gestor de archivos predeterminado.
system-terminal-command = Comando de terminal
system-this-account = Esta cuenta
system-everyone = Todos
system-link = Enlazar
system-linked = Enlazado
system-by-package = Instalado por un paquete
system-other-copy = Apunta a otra copia
system-not-linked = Sin enlazar
system-unlinked = Se quitó { $path }
system-needs-password = Pide tu contraseña de administrador
system-no-password = No hace falta contraseña
system-file-picker = Selector de archivos
system-open-save = Ventanas de Abrir y Guardar
system-stop-rivet = Dejar de usar Rivet
system-stop-rivet-tip = Vuelve a poner el selector de archivos que se usaba antes
system-use-rivet = Usar Rivet
system-use-rivet-tip = Las demás apps abren y guardan archivos en Rivet Files
system-crash-reports = Informes de fallos
system-crash-saved-here = Guardados en este equipo
system-crash-none = Ninguno
system-crash-saved = { $count ->
    [one] { $count } guardado
   *[other] { $count } guardados
}
system-show-latest = Ver el último
system-open-folder = Abrir la carpeta

## Preferences: About.

about-line = Organiza y abre tus archivos.
about-icon-theme = Tema de iconos en uso: { $name }

## Quick Actions (Ctrl+Shift+P): a searchable list of commands and options, under small group headings.

qa-hint = Escribe un comando o una opción…
qa-none = No hay comandos que coincidan
qa-footer = Up/Down elegir   ·   Enter ejecutar   ·   Esc cerrar
qa-group-view = Ver
qa-group-sort = Ordenar
qa-group-layout = Disposición
qa-group-theme = Tema
qa-group-rivet = Rivet
qa-group-go = Ir
qa-group-file = Archivo
qa-group-edit = Editar
qa-group-help = Ayuda
qa-icon-view = Vista de iconos
qa-list-view = Vista de lista
qa-compact-view = Vista compacta
qa-column-view = Vista de columnas
qa-show-hidden-files = Mostrar archivos ocultos
qa-picture-thumbnails = Miniaturas de imágenes
qa-sidebar = Barra lateral
qa-folder-tree-in-the-sidebar = Árbol de carpetas en la barra lateral
qa-peek = Peek
qa-status-bar = Barra de estado
qa-menu-bar = Barra de menús
qa-split-view = Vista dividida
qa-other-pane = Otro panel
qa-zen-mode = Modo Zen
qa-terminal-mode = Modo terminal
qa-filters = Filtros
qa-reload = Recargar
qa-zoom-in = Acercar
qa-zoom-out = Alejar
qa-usual-size = Tamaño normal
qa-reversed-order = Orden inverso
qa-folders-first = Carpetas primero
qa-sidebar-on-the-right = Barra lateral a la derecha
qa-peek-on-the-left = Peek a la izquierda
qa-toolbar-at-the-bottom = Barra de herramientas abajo
qa-status-bar-at-the-top = Barra de estado arriba
qa-app-title-bar = Barra de título de la app
qa-follow-system = Seguir al sistema
qa-light = Claro
qa-dark = Oscuro
qa-preferences = Preferencias
qa-quick-open = Apertura rápida
qa-back = Atrás
qa-forward = Adelante
qa-open-parent = Abrir la carpeta superior
qa-home = Carpeta personal
qa-file-system = Sistema de archivos
qa-recent = Recientes
qa-trash = Papelera
qa-network = Red
qa-connect-to-server = Conectar a un servidor
qa-type-a-location = Escribir una ubicación
qa-search-for-files = Buscar archivos
qa-create-new-folder = Crear una carpeta nueva
qa-create-new-document = Crear un documento nuevo
qa-new-window = Ventana nueva
qa-new-tab = Pestaña nueva
qa-close-tab = Cerrar la pestaña
qa-open-in-terminal = Abrir en la terminal
qa-properties = Propiedades
qa-add-to-bookmarks = Añadir a marcadores
qa-undo = Deshacer
qa-redo = Rehacer
qa-select-all = Seleccionar todo
qa-copy-location = Copiar la ubicación
qa-move-to-trash = Mover a la Papelera
qa-empty-trash = Vaciar la Papelera
qa-keyboard-shortcuts = Atajos de teclado
qa-about-rivet-files = Acerca de Rivet Files
qa-close-window = Cerrar la ventana
qa-sort-by-name = Ordenar por nombre
qa-sort-by-size = Ordenar por tamaño
qa-sort-by-type = Ordenar por tipo
qa-sort-by-modification-date = Ordenar por fecha de modificación
qa-bulk-rename = Renombrar en lote
qa-rename = Renombrar

## The file list.

a11y-folder = Carpeta
a11y-files = Archivos
trash-restore-selected = Restaurar los elementos seleccionados
empty-cant-open = No se puede abrir esta carpeta
empty-trash = La Papelera está vacía
empty-network = No hay ubicaciones de red montadas
empty-searching = Buscando…
empty-search = No hay archivos que coincidan
empty-filter = Ningún elemento coincide con el filtro
empty-folder = La carpeta está vacía
column-name = Nombre
column-size = Tamaño
column-type = Tipo
column-original-location = Ubicación original
column-deleted = Eliminado
column-location = Ubicación
column-modified = Modificado

## The right-click menu on files and folders.

menu-open-in-edit = Abrir en Rivet Edit
menu-open-with-app = Abrir con { $app }
menu-open-in-longshot = Abrir en Rivet Long Shot
menu-run = Ejecutar
menu-open-with = Abrir con
menu-other-app = Otra aplicación…
menu-extract-here = Extraer aquí
menu-open-in-vice = Abrir en Rivet Vice
menu-convert = Convertir a…
menu-resize = Redimensionar…
menu-compress = Comprimir…
menu-copy-to-pane = Copiar al otro panel
menu-move-to-pane = Mover al otro panel
menu-paste-into = Pegar en la carpeta
menu-open-containing = Abrir la carpeta contenedora
menu-empty-document = Documento vacío
error-run-action-title = No se pudo ejecutar “{ $name }”

## Peek: the panel beside the files with a preview and details of the selected item.
## Row labels in its cards are narrow; keep them short.

peek-title = Peek
peek-nothing = Selecciona un elemento para ver sus detalles
peek-play-video = Reproducir el vídeo
peek-folder = Carpeta
peek-summary-items = { $count ->
    [one] { $kind } · { $count } elemento
   *[other] { $kind } · { $count } elementos
}
peek-summary-size = { $kind } · { $size }
peek-contents = { $folders ->
    [one] { $folders } carpeta
   *[other] { $folders } carpetas
}, { $files ->
    [one] { $files } archivo
   *[other] { $files } archivos
}
{ $inside }
peek-inside = { $count ->
    [one] { $count } elemento dentro, { $size }
   *[other] { $count } elementos dentro, { $size }
}
peek-inside-more = { $count ->
    [one] { $count } elemento dentro, { $size } o más
   *[other] { $count } elementos dentro, { $size } o más
}
peek-counting-items = { $count ->
    [one] { $count } elemento, contando…
   *[other] { $count } elementos, contando…
}
peek-opens-with = Se abre con
peek-deleted-from = Eliminado de
peek-picture = Imagen
peek-video = Vídeo
peek-audio = Audio
peek-text = Texto
peek-document = Documento
peek-details = Detalles
peek-read-write = Lectura y escritura
peek-read-only = Solo lectura
peek-write-only = Solo escritura
peek-no-access = Sin acceso
peek-owner-can = Propietario
peek-others-can = Otros
peek-mode = Modo
peek-mode-runs = { $mode }, se ejecuta como programa
peek-disk = Disco
peek-space-used = Espacio usado
peek-free-of = { $free } libres de { $total }
peek-resize = Cambiar el tamaño de la vista previa
sidebar-width = Ancho de la barra lateral
peek-width = Ancho de Peek
peek-resize-tip = Arrastra para cambiar el tamaño de la vista previa · doble clic para restablecerlo
peek-open-folder = Abrir la carpeta
peek-open-with = Abrir con { $app }
peek-other-app = Abrir con otra aplicación
peek-other-app-tip = Abrir con otra aplicación…
peek-pause = Pausar
peek-play = Reproducir
peek-play-muted = Reproducir (sin sonido)
peek-position = Posición
peek-today = Hoy, { $time }
peek-yesterday = Ayer, { $time }
peek-date-time = { $weekday } { $date }, { $time }
peek-many-title = { $count ->
    [one] { $count } elemento seleccionado
   *[other] { $count } elementos seleccionados
}
peek-many-summary = { $kind ->
    [folders] { $folders ->
        [one] { $folders } carpeta
       *[other] { $folders } carpetas
    }
    [files] { $files ->
        [one] { $files } archivo
       *[other] { $files } archivos
    }
    [both] { $folders ->
        [one] { $folders } carpeta
       *[other] { $folders } carpetas
    }, { $files ->
        [one] { $files } archivo
       *[other] { $files } archivos
    }
   *[none] {""}
}
peek-size-files-only = { $size }
    solo archivos
peek-kinds = Tipos
peek-newest = Más reciente
peek-oldest = Más antiguo
peek-selection = Selección
tip-trash-origin = Origen: { $folder }
    Eliminado: { $date }
drag-copy = { $count ->
    [one] + Copiar { $name }
   *[other] + Copiar { $count } elementos
}
drag-move = { $count ->
    [one] Mover { $name }
   *[other] Mover { $count } elementos
}

## Zen Mode: the window shows only the files; the toolbar and sidebar slide in from an edge.

zen-hint = Modo Zen · ve al borde { $toolbar ->
    [left] izquierdo
    [right] derecho
    [top] superior
   *[bottom] inferior
} para la barra de herramientas
zen-hint-both = Modo Zen · ve al borde { $toolbar ->
    [left] izquierdo
    [right] derecho
    [top] superior
   *[bottom] inferior
} para la barra de herramientas, al borde { $sidebar ->
    [left] izquierdo
    [right] derecho
    [top] superior
   *[bottom] inferior
} para la barra lateral
zen-hint-open = { $key } para abrir cualquier carpeta
zen-hint-leave = { $key } para salir

## Quick Open (Ctrl+P): jump to a folder by typing part of its name.

spot-hint = Ir a una carpeta…  (o escribe una ruta: / o ~)
spot-none = No hay carpetas que coincidan
spot-footer = Up/Down elegir   ·   Enter abrir   ·   Tab completar   ·   Esc cerrar
spot-trash = Elementos eliminados
spot-recent = Archivos usados recientemente

## The Network page and Connect to Server. $server is a server's name.

net-not-ready = Conectado, pero la carpeta aún no está disponible.
net-shares-on = Recursos compartidos en { $server }
net-all-servers = Todos los servidores
net-refresh = Actualizar
net-shares = Recursos compartidos
net-no-shares = Este servidor no tiene carpetas compartidas que puedas ver.
net-shared-folder = Carpeta compartida
net-on-this-network = En esta red
net-looking = Buscando servidores…
net-none-found = No se encontraron servidores. Usa “Conectar a un servidor…” para escribir una dirección.
net-kind-smb = Compartir archivos (SMB)
net-kind-sftp = Acceso remoto (SFTP)
net-connected = Conectado
net-disconnect = Desconectar
net-nothing-connected = Aún no hay nada conectado.
net-disconnected = Desconectado
net-disconnect-failed = No se pudo desconectar
net-log-in-to = Iniciar sesión en { $server }
net-connect-title = Conectar a un servidor
net-needs-login = Este servidor necesita un nombre de usuario y una contraseña.
net-address-example = Por ejemplo smb://nas.local/share, sftp://server, ftp://host o dav://host/path
net-address = Dirección del servidor
net-guest = Conectar como invitado (sin contraseña)
net-user = Nombre de usuario
net-domain = Dominio (opcional)
net-password = Contraseña
net-connect = Conectar
net-bad-address = Empieza la dirección por smb://, sftp://, ftp:// o dav://
net-looking-at = Consultando { $server }…
net-connecting = Conectando a { $server }…
tip-close-esc = Cerrar (Esc)

## Filters: show only some files in a folder, by type, name and date.

filters-show = Mostrar los filtros
filters-strip = { $scope } — { $rule }
filters-strip-instead = { $scope } — { $rule } (en lugar de { $others })
filters-turn-off = Desactivar
filters-turn-off-tip = Desactivar este filtro (se conservan sus ajustes)
filters-edit = Editar
filters-hidden = { $count ->
    [one] { $count } oculto
   *[other] { $count } ocultos
}
filters-no-folder = Abre una carpeta para filtrarla.
filters-global = Global
filters-this-folder = Esta carpeta
filters-this-folder-below = Esta carpeta y subcarpetas
filters-folder-below = “{ $name }” y subcarpetas
filters-global-tip = Global: para todas las carpetas que no tienen un filtro propio
filters-this-folder-tip = Esta carpeta: solo “{ $name }”
filters-below-tip = Esta carpeta y subcarpetas: “{ $name }” y todas las carpetas que contiene
filters-in-use-here = En uso aquí
filters-in-use = En uso: { $name }
filters-parent-tip = Un filtro puesto en una carpeta superior; haz clic para editarlo
filters-use = Usar estos filtros
filters-on = Activado
filters-type = Tipo
filters-name = Nombre
filters-modified = Modificado
filters-types-note = Solo se muestran los tipos elegidos
filters-contains = Contiene
filters-excludes = Excluye
filters-includes = Incluye
filters-excludes-hint = Ocultar nombres con…
filters-contains-hint = Mostrar nombres con…
filters-reset = Restablecer
filters-reset-tip = Quitar este filtro
filters-note = Solo se usa un filtro a la vez. Primero va el filtro propio de la carpeta, luego uno puesto en una carpeta superior y luego el Global.
filter-type-folders = Carpetas
filter-type-pictures = Imágenes
filter-type-videos = Vídeos
filter-type-audio = Audio
filter-type-documents = Documentos
filter-type-archives = Comprimidos
filter-type-text = Código y texto
filter-type-other = Otros
filter-date-any = Cualquier fecha
filter-date-today = Hoy
filter-date-week = Última semana
filter-date-month = Último mes
filter-date-year = Último año
filter-date-older = Hace más de un año
filter-name-contains = el nombre contiene “{ $text }”
filter-name-excludes = el nombre no contiene “{ $text }”
filter-name-includes = nombres como { $text }
filter-date-summary = { $range ->
    [today] hoy
    [week] última semana
    [month] último mes
    [year] último año
    [older] hace más de un año
   *[any] cualquier fecha
}
filter-everything = todo

## Bulk Rename: renames several items at once, with a preview.

bulk-title = { $count ->
    [one] Renombrar { $count } elemento
   *[other] Renombrar { $count } elementos
}
bulk-preview = Vista previa
bulk-mode-insert = Insertar / Sobrescribir
bulk-mode-date = Fecha / Hora
bulk-mode-number = Numeración
bulk-mode-remove = Quitar caracteres
bulk-mode-replace = Buscar y reemplazar
bulk-mode-case = Mayúsculas / Minúsculas
bulk-text = Texto
bulk-position = Posición
bulk-mode = Modo
bulk-format = Formato
bulk-date-of = Fecha de
bulk-start-at = Empezar en
bulk-text-between = Texto entre
bulk-number-goes = Poner el número
bulk-remove = Quitar
bulk-starting-at = Desde
bulk-find = Buscar
bulk-replace-with = Reemplazar por
bulk-change-to = Cambiar a
bulk-apply-to = Aplicar a
bulk-hint-text-to-insert = Texto que insertar
bulk-hint-between = p. ej. “ - ” o “_”
bulk-hint-text-to-look-for = Texto que buscar
bulk-hint-leave-empty-to-remove-it = Déjalo vacío para quitarlo
bulk-start = Inicio
bulk-end = Final
bulk-insert = Insertar
bulk-overwrite = Sobrescribir
bulk-last-modified = Última modificación
bulk-now = Ahora
bulk-before-the-name = Antes del nombre
bulk-after-the-name = Después del nombre
bulk-lowercase = minúsculas
bulk-uppercase = MAYÚSCULAS
bulk-title-case = Tipo Título
bulk-sentence-case = Tipo oración
bulk-name = Nombre
bulk-extension = Extensión
bulk-name-and-extension = Nombre y extensión
bulk-characters-suffix = {" "}caracteres
bulk-from = desde
bulk-step = paso
bulk-digits = dígitos
bulk-match-case = Distinguir mayúsculas
bulk-problems = { $count ->
    [one] { $count } no se puede renombrar. { $problem }
   *[other] { $count } no se pueden renombrar. { $problem }
}
bulk-changes = Se renombrarán { $count } de { $total }
bulk-done = { $count ->
    [one] { $count } elemento renombrado
   *[other] { $count } elementos renombrados
}
bulk-failed-title = Algunos elementos no se pudieron renombrar
bulk-problem-empty = Nombre vacío
bulk-problem-slash = Los nombres no pueden contener “/”
bulk-problem-invalid = No es un nombre válido
bulk-problem-same = Mismo nombre que otro elemento
bulk-problem-exists = Ya existe un archivo con este nombre
bulk-kept-as = { $path }: { $error } (se quedó como { $temp })

## Convert and Resize (with ffmpeg).

convert-title = { $count ->
    [one] Convertir “{ $name }”
   *[other] Convertir { $count } archivos
}
convert-to = Convertir a
convert-quality = Calidad
media-originals = Originales
media-keep = Conservarlos
convert-replace = Reemplazarlos
convert-replace-note = Los originales van a la Papelera a medida que se convierte cada uno.
convert-note = Se guardan junto a los originales como .{ $ext }
convert-button = Convertir
resize-one = Redimensionar “{ $name }”
resize-many = { $count ->
    [one] Redimensionar { $count } imagen
   *[other] Redimensionar { $count } imágenes
}
resize-by = Redimensionar por
resize-percentage = Porcentaje
resize-fit = Ajustar a
resize-scale = Escala
resize-box = Caja
resize-overwrite = Sobrescribirlas
resize-note-replace = Las imágenes se sobrescriben en su sitio
resize-note-copies = Las copias nuevas llevan su tamaño en el nombre
resize-button = Redimensionar

## The file picker: the Open and Save window Rivet Files shows for other apps.

picker-name = Nombre
picker-all-files = Todos los archivos
picker-open-folder = Abrir la carpeta
picker-use-name = Usar este nombre
picker-choose-files = Elige uno o más archivos
picker-choose-file = Elige un archivo
picker-files-selected = { $count ->
    [one] { $count } archivo seleccionado
   *[other] { $count } archivos seleccionados
}
picker-save-into = { $count ->
    [one] Guardar { $count } archivo en “{ $folder }”
   *[other] Guardar { $count } archivos en “{ $folder }”
}
picker-folder = Carpeta: { $folder }
picker-replace-one = ¿Reemplazar “{ $name }”?
picker-replace-one-body = Ya existe aquí un archivo con este nombre. Si lo reemplazas, se sobrescribe su contenido.
picker-replace-many = ¿Reemplazar { $count } archivos?
picker-replace-many-body = { $names } y otros ya existen aquí. Si los reemplazas, se sobrescribe su contenido.
picker-replace = Reemplazar
picker-select = Seleccionar
picker-save = Guardar
picker-title-folder = Seleccionar una carpeta
picker-title-open-files = Abrir archivos
picker-title-open-file = Abrir archivo
picker-title-save-file = Guardar archivo
picker-title-save-files = Guardar archivos
column-no-permission = Sin permiso
column-unreadable = No se puede leer

## Toolbar buttons, as the toolbar editor in Preferences names them.

tool-item-back = Atrás
tool-item-forward = Adelante
tool-item-up = Carpeta superior
tool-item-reload = Recargar
tool-item-home = Carpeta personal
tool-item-computer = Sistema de archivos
tool-item-editlocation = Escribir una ubicación
tool-item-pathbar = Barra de ubicación
tool-item-search = Buscar
tool-item-viewicons = Vista de iconos
tool-item-viewlist = Vista de lista
tool-item-viewcompact = Vista compacta
tool-item-viewcolumns = Vista de columnas
tool-item-newfolder = Carpeta nueva
tool-item-newtab = Pestaña nueva
tool-item-terminal = Abrir en la terminal
tool-item-showhidden = Mostrar archivos ocultos
tool-item-trash = Papelera
tool-item-properties = Propiedades
tool-item-bookmark = Añadir esta carpeta a marcadores
tool-item-sidebar = Mostrar/ocultar la barra lateral
tool-item-peek = Mostrar/ocultar el panel Peek
tool-item-filters = Filtros
tool-item-separator = Separación
tool-item-flexspace = Espacio flexible
tool-item-menu = Menú (cuando la barra de menús está oculta)
icon-color-primary = Primario
icon-color-secondary = Secundario
icon-color-tertiary = Terciario

## What a running action is doing, in the status bar: "Copying “photo.jpg”…".

op-copy = Copiando
op-move = Moviendo
op-trash = Moviendo a la Papelera
op-delete = Eliminando
op-restore = Restaurando
op-emptytrash = Vaciando la Papelera
op-compress = Comprimiendo
op-extract = Extrayendo
op-convert = Convirtiendo
op-resize = Redimensionando
op-error-copy-into-itself = No se puede copiar una carpeta dentro de sí misma
op-error-move-into-itself = No se puede mover una carpeta dentro de sí misma
op-error-cancelled = Cancelado
op-error-no-restore-info = No hay información para restaurar
copy-suffix = {" "}(copia)
copy-suffix-n = {" "}(copia { $n })

## Errors from connecting to network places.

net-error-no-gio = gio no está disponible: { $error }
net-error-network-timeout = La red no respondió a tiempo.
net-share-on = { $share } en { $server }
net-error-login-loop = El servidor sigue pidiendo iniciar sesión. Revisa el nombre de usuario y la contraseña.
net-error-connect = No se pudo conectar.
net-error-server-timeout = El servidor no respondió a tiempo.
net-error-disconnect = No se pudo desconectar (¿hay algo que aún lo esté usando?)

## Making Rivet Files the file picker (Preferences, System).

picker-unavailable-flatpak = No disponible dentro de Flatpak
picker-unavailable-system = El sistema decide dónde están los portales
picker-error-path = La ruta de Rivet tiene un espacio o una comilla, y el bus de sesión no puede iniciarla así. Enlaza el comando de terminal (Preferencias → Sistema) o mueve Rivet a una ruta más sencilla.
picker-error-link = { $path } es un enlace; configura el selector de archivos donde se genera ese archivo
convert-mp3-sound-only = MP3 (solo sonido)
media-error-start = No se pudo iniciar ffmpeg: { $error }
media-error-trash = Convertido, pero no se pudo mover el original a la Papelera: { $error }
media-error-picture = No es una imagen legible: { $error }
vice-not-installed = Rivet Vice no está instalado
vice-error-start = No se pudo iniciar Rivet Vice: { $error }

## Tabs and folders.

tab-search = Búsqueda: { $query }
folder-error-permission = No tienes permiso para ver esta carpeta.
folder-error-gone = Esta carpeta ya no existe.
folder-error-other = No se pudo abrir esta carpeta: { $error }

## Adding Rivet Files to the desktop (Preferences, System).

desktop-error-no-exe = No se pudo encontrar la ubicación de este programa.
desktop-error-default = No se pudo actualizar la lista de aplicaciones predeterminadas.
desktop-error-real-file = { $path } es un archivo de programa real (probablemente de un paquete), así que no se tocó.
desktop-error-real-file-short = Es un archivo de programa real, así que no se tocó.
desktop-linked = El comando rivet-files ahora abre esta compilación ({ $path }).
desktop-linked-everyone = El comando rivet-files ahora abre esta compilación para todos ({ $path }).
desktop-error-password-command = Se canceló la petición de contraseña o no está disponible. Puedes ejecutar esto en una terminal (ya está en tu portapapeles):

    { $command }
desktop-error-password = Se canceló la petición de contraseña o no está disponible.
desktop-dev-launcher = una entrada en el lanzador
desktop-dev-picker = el selector de archivos

## AI Tools in Preferences: what AI assistants can do in Rivet Files. Each tool's name, then a line about it.

tool-list = Listar una carpeta
tool-list-about = Lo que hay en una carpeta, con las carpetas primero: el nombre de cada entrada, su clase (carpeta, archivo o enlace), su tamaño en bytes, cuándo cambió por última vez y su tipo de archivo.
tool-move = Mover o renombrar
tool-move-about = Mover un archivo o una carpeta a otra carpeta, o a una ruta nueva, lo que le cambia el nombre.
tool-copy = Copiar
tool-copy-about = Copiar un archivo, o una carpeta con todo su contenido, a otra carpeta o a una ruta nueva.
tool-trash = Mover a la Papelera
tool-trash-about = Mover un archivo o una carpeta a la Papelera, desde donde la persona puede restaurarlo con Rivet Files u otro gestor de archivos.
tool-open_with = Abrir con una app
tool-open_with-about = Muestra las apps que pueden abrir un archivo, la predeterminada primero, con sus ids. Si se indica una app, abre el archivo en ella.

## The command line: rivet-files --help, and messages it prints. Keep option names (--home), the command name and MODE, FOLDER, FILE, SECS, DIR as they are.

cli-help = Rivet Files { $version }: el gestor de archivos que tus amigos van a querer

    Usage: rivet-files [OPTIONS] [FOLDER]
           rivet-files mcp

    Sin FOLDER, Rivet abre el último lugar donde estuviste. Una ruta, ~ o una URL file:// abre esa carpeta.
    `rivet-files mcp` da a los asistentes de IA herramientas para listar, mover, copiar, enviar a la Papelera y
    abrir archivos, por la entrada y salida estándar (MCP), sin ventana. Para abrir una carpeta llamada mcp, usa rivet-files ./mcp.
cli-options = Opciones:
cli-opt-help = Mostrar esta ayuda y salir
cli-opt-version = Mostrar la versión y salir
cli-opt-home = Abrir la carpeta personal
cli-opt-view = Empezar en la vista icons, list, compact or columns
cli-opt-tree = Mostrar la barra lateral como árbol de carpetas
cli-opt-hide-menubar = Empezar con la barra de menús oculta
cli-opt-decorations = Usar la barra de título del escritorio
cli-opt-no-decorations = Usar la barra de título propia de Rivet
cli-opt-csd = Igual que --no-decorations
cli-opt-screenshot = Guardar una imagen de la ventana y salir
    (--screenshot=FILE.png también funciona)
cli-opt-measure = Abrir una ventana y salir tras SECS segundos (15 por defecto)
cli-opt-bench = Medir la lectura de carpetas sin ventana y salir
cli-opt-export-icons = Escribir los iconos del logotipo y salir (por defecto: data/icons)
cli-opt-install-desktop-entry = Añadir Rivet al lanzador de apps y salir
cli-opt-file-picker = Hacer de Rivet el selector de archivos de las demás apps, dejar de hacerlo o mostrar cuál es
cli-opt-portal = Ejecutar el servicio del selector de archivos (lo inicia el bus de sesión)
cli-opt-pick = Mostrar una ventana del selector para una petición leída de stdin
cli-picker-on = Rivet es ahora el selector de archivos.
cli-picker-off = Rivet ya no es el selector de archivos.
cli-picker-status = Selector de archivos: { $app }
cli-picker-status-other = Selector de archivos: otra app
cli-picker-status-unavailable = Selector de archivos: no disponible ({ $why })
cli-picker-unknown = Opción desconocida “{ $choice }”: usa on, off o status
cli-installed = Instalado { $path }
cli-install-failed = No se pudo instalar la entrada de escritorio: { $error }

## Keyboard actions: menu items and rows on the Keyboard page.

action-new_folder = Crear una carpeta nueva
action-new_document = Crear un documento nuevo
action-preview = Vista previa
action-open_in_terminal = Abrir en la terminal
action-add_bookmark = Añadir a marcadores
action-copy_location = Copiar la ubicación
action-rename = Renombrar…
action-view_icons = Iconos
action-view_list = Lista
action-view_compact = Compacta
action-view_columns = Columnas
action-hidden_files = Mostrar archivos ocultos
action-peek = Peek
action-status_bar = Barra de estado
action-split_view = Vista dividida
action-next_pane = Otro panel
action-terminal_mode = Modo terminal
action-filters = Filtros
action-home = Carpeta personal
action-location = Ubicación…
action-find = Buscar archivos…

## Keyboard page: groups, and keys that can't be changed.

group-vim-keys = Teclas de Vim
key-step-through-the-preview = Recorrer la vista previa
key-copy-cut-paste = Copiar / cortar / pegar
key-clear-the-selection = Quitar la selección
key-move-between-items = Moverse entre elementos
key-extend-the-selection = Ampliar la selección
key-first-last-item = Primer / último elemento
key-open = Abrir
key-complete-the-suggested-folder = Completar la carpeta sugerida
key-search-subfolders-too-from-the-search-box = Buscar también en subcarpetas, desde el cuadro de búsqueda
key-go-to-a-tab = Ir a una pestaña
key-open-the-menus-on-the-panel = Abrir los menús en el panel
key-move-down-up = Bajar / subir
key-left-right-in-the-list-parent-open = Izquierda / derecha (en la lista: carpeta superior / abrir)
key-parent-folder-open = Carpeta superior / abrir
key-counts-move-5-go-to-item-10 = Repeticiones: mover 5, ir al elemento 10
key-visual-select-as-you-move-esc-ends = Visual: seleccionar al moverse (Esc termina)
key-copy = Copiar
key-cut = Cortar
key-paste = Pegar
key-rename = Renombrar
key-move-to-trash = Mover a la Papelera
key-hidden-files = Archivos ocultos
key-back-forward = Atrás / adelante
key-search-this-folder = Buscar en esta carpeta
key-quick-actions = Acciones rápidas
key-home = Carpeta personal
keys-arrows = Flechas
keys-alt-1-to-alt-9 = Alt+1 a Alt+9
keys-d-d-or-x = d d o x
keys-or-z-h = . o z h
error-some-items-title = Algunos elementos no se pudieron procesar
