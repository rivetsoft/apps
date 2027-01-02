# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-vice --help, and what it prints. Keep the command, its options and ARCHIVE, FILE, FOLDER as they are; the descriptions are lined up after them by the program.

help-title = Rivet Vice: abre archivos comprimidos, extrae de ellos y crea otros nuevos
help-usage = Uso:
help-desktop-entry = Añadir Rivet Vice al lanzador de apps (para este usuario)
help-help = Esta ayuda
help-version = La versión
cli-added = Añadido { $path }
help-open-empty = Abrir sin archivo comprimido: abre uno o suelta archivos
help-open-archive = Abrir un archivo comprimido y mostrar su contenido
help-open-files = Abrir listo para comprimirlos
help-extract-here = Extraer cada archivo comprimido junto a sí mismo, sin ventana
help-extract-to = Extraer cada archivo comprimido en FOLDER, sin ventana
help-no-limit = Con cualquiera de las dos, extraer un archivo comprimido por mucho que ocupe
help-compress =
    Crear un archivo comprimido con los archivos, junto al primero,
    sin ventana, e indicar dónde está
help-names =
    Un archivo comprimido con una sola cosa arriba se extrae como esa cosa; uno con varias
    recibe una carpeta con el nombre del archivo. No se sobrescribe nada: un nombre ocupado
    recibe un número detrás.

## Errors on the command line, after "rivet-vice: ". Clauses in lower case. $error is the system's reason.

error-no-program = no se encontró este programa: { $error }
error-write = no se pudo escribir { $path }: { $error }
error-unknown-option = opción desconocida { $option } (ver --help)
error-window = no se pudo abrir la ventana: { $error }
error-settings = no se pudieron guardar los ajustes: { $error }
error-nothing-named = no se indicó nada (ver --help)
error-no-tool = la herramienta que crea archivos { $kind } no está instalada
error-no-file = { $path }: no existe ese archivo
error-extract-to = --extract-to necesita una carpeta
error-past-limit = { $path }: ocupa más de { $size } o { $files } archivos al extraerse, así que no se extrajo. Añade --no-limit para extraerlo de todos modos.
error-format = --format admite zip, tar.gz, tar.xz, tar.zst o 7z

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Archivo
menu-edit = Editar
menu-view = Ver
menu-help = Ayuda
menu-button = Menú
menu-go = Ir
menu-sort = Ordenar
sort-name = Por nombre
sort-size = Por tamaño
sort-type = Por tipo
sort-changed = Por fecha de modificación
sort-reversed = Orden inverso
menu-open = Abrir
menu-extract = Extraer…
menu-extract-many = { $count ->
    [one] Extraer { $count } elemento…
   *[other] Extraer { $count } elementos…
}

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Abrir archivo comprimido…
action-compress_files = Comprimir archivos…
action-compress_folder = Comprimir una carpeta…
action-add_files = Añadir archivos…
action-extract_all = Extraer todo…
action-extract_selected = Extraer la selección…
action-show_in_files = Mostrar en Files
action-clear_selection = Quitar la selección
action-menu_bar = Mostrar la barra de menús
action-up = Subir una carpeta
action-about = Acerca de Rivet Vice
group-help = Ayuda

## Keyboard page: keys that can't be changed. Keep "click" in the keys as your language says it.

key-close-find = Cerrar la búsqueda
key-add-to-the-selection = Añadir a la selección
key-select-a-run = Seleccionar un intervalo
key-open-a-folder = Abrir una carpeta
keys-ctrl-click = Ctrl+clic
keys-shift-click = Shift+clic

## The toolbar.

toolbar-name = Barra de herramientas
tip-up = Subir una carpeta
tip-open = Abrir un archivo comprimido
toolbar-new = Nuevo
tip-new = Nuevo archivo comprimido
tip-add-closed = Abre un archivo comprimido para añadirle cosas
tip-add = Añadir archivos a { $place } (o suéltalos aquí)
tip-add-cant = Vice aún no puede añadir a archivos { $kind }: solo zip, 7z y tar
toolbar-extract = Extraer
tip-extract = Extraer todo
toolbar-some = Algunos
tip-some-none = Selecciona elementos para extraer solo esos
tip-some = { $count ->
    [one] Extraer el { $count } elemento seleccionado
   *[other] Extraer los { $count } elementos seleccionados
}
tip-find = Buscar en este archivo comprimido
find-hint = Buscar en este archivo comprimido
no-archive = Ningún archivo comprimido abierto

## The list of what is in the archive.

reading = Leyendo el archivo comprimido…
column-name = Nombre
column-size = Tamaño
column-type = Tipo
column-folder = Carpeta
column-changed = Fecha de modificación
list-no-match = Nada en este archivo comprimido coincide con “{ $find }”
list-type-to-find = Escribe para buscar nombres en todo el archivo comprimido
list-empty-folder = Esta carpeta está vacía
list-name = Contenido del archivo comprimido
row-folder = { $files ->
    [one] Carpeta, { $files } archivo
   *[other] Carpeta, { $files } archivos
}
row-file = { $size }, { $date }
files = { $count ->
    [one] { $count } archivo
   *[other] { $count } archivos
}

## With nothing open.

welcome-title = Abre un archivo comprimido o suéltalo aquí
welcome-line = Suelta otros archivos o una carpeta para crear uno nuevo.
welcome-open = Abrir archivo comprimido…

## Dropping files on the window.

drop-add = Suelta para añadir a { $place }
drop-add-line = No se sobrescribe nada de { $archive }.
drop-open = Suelta para abrir o crear un archivo comprimido
drop-cant-add = Vice no puede añadir a { $archive }, así que los demás archivos forman uno nuevo.
drop-open-line = Un archivo comprimido se abre; los demás forman uno nuevo.

## The status bar along the bottom.

status-selected = { $files ->
    [one] { $files } archivo seleccionado, { $size }
   *[other] { $files } archivos seleccionados, { $size }
}
status-found = { $count ->
    [one] { $count } elemento encontrado
   *[other] { $count } elementos encontrados
}
status-total = { $files ->
    [one] { $files } archivo, { $size } descomprimido
   *[other] { $files } archivos, { $size } descomprimidos
}
status-stop = Detener
show-in-files = Mostrar en Files

## Work under way, and what happened. $name is an archive's file name; $place a folder; $error the archive tool's own words.

work-extracting-from = Extrayendo de { $name }…
work-extracting = Extrayendo { $name }…
work-adding = Añadiendo a { $name }…
work-making = Creando { $name }…
said-extracted-some = { $count ->
    [one] Se extrajo { $count } elemento en { $place }.
   *[other] Se extrajeron { $count } elementos en { $place }.
}
said-extracted = Extraído en { $place }.
said-added = { $count ->
    [one] Se añadió { $count } elemento a { $place }.
   *[other] Se añadieron { $count } elementos a { $place }.
}
said-made = Creado { $place }.
said-stopped = Detenido.
error-extract = No se pudo extraer.
error-add = No se pudo añadir al archivo comprimido.
error-make = No se pudo crear el archivo comprimido.
error-open = No se pudo abrir { $name }.

## The file picker's titles.

picker-archive = Abrir un archivo comprimido
picker-extract = Extraer en
picker-folder = Carpeta para comprimir
picker-files = Archivos para comprimir
picker-add = Añadir al archivo comprimido

## New Archive: the window that names a new archive and picks its kind.

making-title = Nuevo archivo comprimido
making-button = Crear
making-line-one = Comprimir { $name }
making-name = Nombre del archivo comprimido
items = { $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
}

## Preferences.

prefs-appearance-about = Colores, estilo y tamaño del texto
prefs-keyboard-about = Las teclas y lo que hacen
prefs-general-about = Cómo se comporta Rivet Vice
prefs-window = Ventana
prefs-menubar = Mostrar la barra de menús
about-line = Abre archivos comprimidos, extrae de ellos y crea otros nuevos.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Ofrecer sus herramientas a asistentes de IA por la entrada y salida estándar
prefs-tools-about = Qué pueden usar los asistentes de IA y cuándo preguntan
tool-list_archive = Listar lo que hay en un archivo comprimido
tool-list_archive-about = Ver los archivos y carpetas de un archivo comprimido, con su tamaño descomprimido, sin extraer nada.
tool-extract = Extraer un archivo comprimido
tool-extract-about = Saca todo el contenido de un archivo comprimido, o solo una parte, a una carpeta.
tool-compress = Crear un archivo comprimido
tool-compress-about = Crear un archivo comprimido a partir de archivos y carpetas, y guardarlo junto al primero de ellos.
