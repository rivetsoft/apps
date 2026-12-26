# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-notes --help, and what it prints. Keep the command, its options
## (--note, --vault) and FOLDER, PATH, NOTE.md, ID, TITLE as they are.

help-title = Rivet Notes: notas en Markdown en carpetas normales, con enlaces, etiquetas y tareas
help-usage = Uso:
help-open = Abre la ventana (con FOLDER como bóveda, o con la última)
help-note = …en esa nota (PATH desde la raíz de la bóveda)
help-file =
    Abre una nota en su bóveda, en una viñeta (o #Encabezado);
    también sirve una dirección file://
help-new = Crea una nota y la abre
help-tags = Lista las etiquetas de una bóveda, con cuántas notas tiene cada una
help-vaults = Las bóvedas y la etiqueta de tareas, para otras apps de Rivet
help-shell-plugin = Se ejecuta como el complemento de notas de Rivet Shell (lo inicia el shell)
help-mcp =
    Ofrece las bóvedas a asistentes de IA como herramientas, por la entrada
    y salida estándar (MCP), sin ventana
help-desktop-entry = Añade Rivet Notes al lanzador de apps (para este usuario)
help-help = Esta ayuda
help-version = La versión
help-vault =
    Una bóveda es cualquier carpeta: sus archivos .md son las notas, sus subcarpetas, sus carpetas.
    Se omiten las carpetas y archivos que empiezan por punto (.git, .obsidian).
cli-new-which-vault = rivet-notes: ¿qué bóveda? (rivet-notes new --vault FOLDER TITLE)
cli-tags-which-vault = rivet-notes: ¿qué bóveda? (rivet-notes tags FOLDER)
cli-new-failed = rivet-notes: no se pudo crear la nota: { $error }
cli-added = Se añadió { $path }
cli-window-failed = rivet-notes: no se pudo abrir la ventana: { $error }
error-no-program = no se encontró este programa: { $error }
error-write = no se pudo escribir { $path }: { $error }
desktop-dev-launcher = una entrada del lanzador
untitled = Sin título
duplicate-name = { $name } copia

## Dates. $us is 1 in American English, which puts the month first. $month and $weekday are
## rivet-i18n's names for them (short or in full, as each note says).

date-day-month = { $day } de { $month }
date-day-month-year = { $day } de { $month } de { $year }
date-weekday-day-month = { $weekday }, { $day } de { $month }
date-full = { $weekday }, { $day } de { $month } de { $year }
date-month-year = { $month } de { $year }
date-time = { $date }, { $time }

## The window: menus. Menu items are Title Case in English.

menu-file = Archivo
menu-edit = Editar
menu-format = Formato
menu-view = Ver
menu-help = Ayuda
menu-todos = Tareas
menu-switch-vault = Cambiar de bóveda
menu-open-vault = Abrir carpeta como bóveda…
menu-show-vault-folder = Mostrar carpeta de la bóveda
menu-no-vaults = Aún no hay bóvedas
menu-by-folder = Por carpeta
menu-by-tag = Por etiqueta
menu-tags-below = Etiquetas bajo las carpetas
menu-drag-hint = O arrastra el título de un panel en la barra lateral
menu-properties = Propiedades
menu-live-mode = Modo en vivo
menu-breadcrumbs = Ruta de navegación
menu-center-notes = Centrar notas de forma predeterminada
menu-status-bar = Barra de estado
menu-zoom-out = Alejar
menu-about = Acerca de Rivet Notes

## The window: messages in the status bar and over the note.

vault-open-title = Abrir carpeta como bóveda
no-vault = Sin bóveda
msg-no-folder = No existe la carpeta { $path }
msg-open-failed = No se pudo abrir { $path }
msg-save-failed = No se pudo guardar: { $error }
msg-close-again = Vuelve a cerrar para salir sin guardarla.
msg-merged = Se combinaron los cambios hechos a esta nota en otro lugar.
msg-copied = Esta nota también cambió en otro lugar, así que tu versión está en «{ $name }».
msg-daily-made = Se creó la nota de hoy, { $date }.
msg-daily-folder-failed = No se pudo crear la carpeta de notas diarias. Comprueba que puedes escribir donde va. ({ $error })
msg-daily-failed = No se pudo crear la nota de hoy. Comprueba que puedes escribir en la carpeta de notas diarias. ({ $error })
msg-new-failed = No se pudo crear la nota: { $error }
msg-exists = «{ $name }» ya existe ahí.
msg-rename-failed = No se pudo cambiar el nombre: { $error }
msg-taken = Ya hay un «{ $name }» en { $folder }.
msg-taken-top = Ya hay un «{ $name }» en la raíz de la bóveda.
msg-moved = Se movió «{ $name }» a «{ $folder }».
msg-moved-top = Se movió «{ $name }» a la raíz de la bóveda.
msg-move-failed = No se pudo mover: { $error }
msg-duplicate-failed = No se pudo duplicar: { $error }
msg-trashed = Se movió «{ $name }» a la Papelera.
msg-trash-failed = No se pudo mover a la Papelera (se necesita gio).

## Rivet memories: a vault of what each Rivet (an AI helper in the Riveting app) remembers.
## Rivet memories is its name and stays as it is; Riveting and Burrow Bubble are app names.

memories-ask-title = ¿Añadir Rivet memories como bóveda?
memories-ask-line = La memoria de cada Rivet y de cada sala es una nota en ella.
memories-ask-add = Añadir bóveda
memories-ask-no = No añadir
memories-now-server = Tus Rivets se ejecutan ahora en Burrow Bubble, así que Rivet memories muestra sus memorias desde allí.
memories-now-here = Tus Rivets vuelven a ejecutarse en este equipo, así que Rivet memories muestra sus memorias de aquí.
memories-stopped = Tus Rivets ya no se ejecutan en Burrow Bubble, así que Rivet memories dejó de sincronizarse. Sus notas se quedan en este equipo.
memories-added = { $name } ya está entre tus bóvedas. Cámbiate a ella desde Archivo → Cambiar de bóveda.
msg-location-copied = Ubicación copiada
msg-open-folder-failed = No se pudo abrir la carpeta: { $error }
msg-folder-failed = No se pudo crear la carpeta: { $error }
msg-bullet-gone = Esa viñeta ya no está en esta nota.
msg-block-moved = Ese bloque se ha movido a { $note }.
msg-no-block = Aquí no hay ningún bloque al que enlazar.
msg-block-id-failed = No se pudo añadir un ID de bloque a esa nota. Comprueba que puedes escribir en ella.
msg-hide = Ocultar mensaje
msg-hide-tip = Haz clic para ocultar
tip-keys = { $words } ({ $keys })
top-of-vault = Raíz de la bóveda

## The toolbar and the status bar.

toolbar-menu = Menú
toolbar-sidebar = Barra lateral
toolbar-new-or-daily = Nota nueva o nota diaria
toolbar-new-or-daily-keys = Nota nueva ({ $new }) o nota diaria ({ $daily })
toolbar-new-note = Nota nueva
toolbar-daily-note = Nota diaria
toolbar-new-note-tip = Nota nueva
toolbar-peek = Peek: los detalles y la vista de esta nota
toolbar-graph = Grafo
toolbar-todos = Tareas: todas las supertareas de la bóveda
toolbar-search = Buscar notas, o #etiqueta
status-vault-tip =
    { $path }
    Cambia de bóveda desde Archivo → Cambiar de bóveda
status-words = { $count ->
    [one] { $count } palabra
   *[other] { $count } palabras
    }

## The window when nothing is open.

empty-title = Aún no hay notas
empty-line = Crea una o añade archivos Markdown a esta carpeta.
empty-new = Nota nueva
empty-pick-left = Elige una nota a la izquierda
empty-pick-quick = Elige una nota con Ctrl+P
empty-or-new = o crea una nueva con Ctrl+N
welcome-line = Una bóveda es una carpeta de notas en Markdown. Abre una para empezar.
welcome-recent = Bóvedas recientes

## The sidebar: folders and tags, each a panel. Menu items are Title Case.

side-open = Abrir
side-new-note = Nota nueva…
side-new-folder = Crear carpeta nueva…
side-rename = Cambiar nombre…
side-duplicate = Duplicar
side-trash = Mover a la Papelera…
side-share = Compartir…
side-copy-location = Copiar ubicación
side-show-in-folder = Mostrar en la carpeta
side-open-in-files = Abrir en el gestor de archivos
side-collapse = Contraer
side-expand = Expandir
side-collapse-all = Contraer todo
side-expand-all = Expandir todo
side-only-tag = Mostrar solo #{ $tag }
side-untagged = Sin etiqueta
side-no-tags = Aún no hay etiquetas. Añádelas en las propiedades de una nota, o escribe #etiqueta en su texto.
side-found = { $count ->
    [one] { $count } encontrada
   *[other] { $count } encontradas
    }
side-splitter = Reparte el espacio entre los paneles
side-splitter-tip = Arrastra para repartir el espacio
side-drop-tab = { $panel } (como pestaña)
side-drop-above = { $panel } (encima)
side-drop-below = { $panel } (debajo)
side-drop-top = Mover a la raíz de la bóveda
side-fold-panel = Plegar este panel
side-panel-bar = Barra de título del panel
side-move-panel = Mover { $panel }
side-tabs = Pestañas
side-stacked = Apilados
side-panel-options = Opciones del panel
side-panel-options-tip = Opciones del panel
side-edited = Editada { $date }
panel-folders = Carpetas
panel-tags = Etiquetas

## The note: its header, title and text.

note-reading-view = Vista de lectura
note-read = Leer
note-mode-live = En vivo
note-mode-live-tip = Modo en vivo: con formato salvo la línea en la que estás. Haz clic para el modo fuente
note-mode-source-tip = Modo fuente: el Markdown tal como está escrito. Haz clic para el modo en vivo
note-title = Título de la nota
note-title-tip = Haz clic para cambiar el nombre de la nota
note-placeholder = Escribe en Markdown…
note-text = Nota
crumb-whole-note = Alejar hasta la nota entera
crumb-bullet = Alejar hasta esta viñeta
crumb-zoom-out = Alejar
crumb-zoom-out-tip = Alejar (Esc)
grip-line = Mover esta línea
grip-lines = Mover estas líneas
grip-line-tip = Arrastra para mover esta línea
grip-lines-tip = Arrastra para mover estas líneas
memories-not-read = Tus Rivets no leen esta nota: cada uno lee su propia memoria, la de su sala y la memoria compartida.
memories-too-long = Esta memoria pasa de { $kb } KB, así que su Rivet no le añade nada más hasta que se quiten algunas líneas.

## The note's right-click menus. Menu items are Title Case.

text-undo = Deshacer
text-redo = Rehacer
text-cut = Cortar
text-copy = Copiar
text-paste = Pegar
text-delete = Eliminar
text-select-all = Seleccionar todo
text-copy-heading-link = Copiar enlace al encabezado
text-copy-block-link = Copiar enlace al bloque
bullet-zoom-in = Acercar
bullet-fold = Plegar
bullet-unfold = Desplegar
bullet-copy-link = Copiar enlace a la viñeta
bullet-copy-file-link = Copiar enlace al archivo
bullet-move-up = Subir
bullet-move-down = Bajar
bullet-indent = Aumentar sangría
bullet-outdent = Reducir sangría
bullet-signifier = Signo
bullet-migrate = Migrar a hoy
bullet-delete = Eliminar
signifier-todo = Tarea
signifier-done = Hecha
signifier-event = Evento
signifier-note = Nota
signifier-migrated = Migrada
signifier-scheduled = Programada
signifier-cancelled = Cancelada

## The format bar over selected text: tooltips and the words shown when an icon is missing.

fmt-code = Código
fmt-list = Lista
fmt-bulleted-list = Lista con viñetas
fmt-numbered-list = Lista numerada

## Lists under the cursor (slash commands, links): the keys line at their foot, such as
## "Up/Down choose · Enter add · Esc close". Each word follows its key.

legend-choose = elegir
legend-add = añadir
legend-link = enlazar
legend-close = cerrar
legend-open = abrir
legend-create = crear
legend-insert = insertar
legend-run = ejecutar
legend-enter-or-tab = Enter o Tab

## Questions.

prompt-new-note = Nota nueva
prompt-new-folder = Carpeta nueva
prompt-create = Crear
prompt-title = Título
prompt-folder-name = Nombre de la carpeta
prompt-in = En «{ $folder }»
prompt-at-top = En la raíz de la bóveda
prompt-rename = Cambiar nombre
prompt-new-name = Nombre nuevo
prompt-trash-title = ¿Mover «{ $name }» a la Papelera?
prompt-trash-folder = La carpeta y sus notas van a la Papelera.
prompt-trash-note = Puedes recuperarla de la Papelera.
prompt-trash = Mover a la Papelera
prompt-changed-title = La nota cambió en el disco
prompt-changed-line = Otro programa la cambió mientras tenías cambios sin guardar.
prompt-changed-load = Cargar la suya
prompt-changed-keep = Quedarme con la mía

## Peek: the panel on the right about the open note. Card titles are shown in capitals. The
## names in its rows have a narrow column (about 12 letters) before they're cut off.

peek-display = Vista
peek-full-width = Ancho completo
peek-centered = Centrada
peek-reset = Restablecer
peek-reset-centered = Volver a lo predeterminado (centrada)
peek-reset-full = Volver a lo predeterminado (ancho completo)
peek-show-properties = Mostrar propiedades
peek-no-note = Abre una nota para ver sus detalles
peek-backlinks = Retroenlaces  { $count }
peek-links = Enlaces  { $count }
peek-open-note = Abrir esta nota
peek-not-made = Aún no creada
peek-file = Archivo
peek-name = Nombre
peek-folder = Carpeta
peek-size = Tamaño
peek-words = Palabras
peek-characters = Caracteres
peek-lines = Líneas
peek-reading-time = Tiempo de lectura
peek-minutes = Unos { $count } min
peek-location = Ubicación
peek-dates = Fechas
peek-edited = Editada
peek-created = Creada
peek-saved = Guardada
peek-saving = Aún no (guardando…)
peek-today-at = Hoy a las { $time }
peek-yesterday-at = Ayer a las { $time }
peek-unchanged = Sin cambios desde que se abrió
peek-properties = Propiedades
peek-no-properties = Sin propiedades
peek-todos = Tareas
peek-due = Vence
peek-where = Dónde
peek-notes = Notas
peek-todo-tags = Etiquetas de tareas

## The Todos page: every super todo in the vault, as a list or a board of three columns.

todos-list = Lista
todos-board = Tablero
todos-to-do = Por hacer
todos-in-progress = En curso
todos-done = Hecho
todos-no-text = (sin texto)
todos-todo = Tarea
todos-none = Aún no hay tareas. Etiqueta una tarea con #{ $tag } para añadirla aquí
todos-nothing-matches = Nada coincide
todos-nothing-here = Aquí no hay nada
todos-search = Buscar tareas
todos-card-described = Abre su nota. Izquierda y Derecha la mueven de columna, Espacio la marca
todos-card-tip = Haz clic para abrir su nota · arrástrala a otra columna
todos-row-described = { $note }. Espacio la marca
todos-row-described-done = Hecha. { $note }. Espacio la marca
todos-row-tip = Abrir { $note }
todos-open-count = { $count ->
    [one] { $count } pendiente
   *[other] { $count } pendientes
    }
todos-open = Pendientes
todos-all = Todas
todos-by-due = Por fecha límite
todos-by-priority = Por prioridad
todos-by-note = Por nota
todos-any-time = Cualquier fecha
todos-overdue = Vencidas
todos-due-today = Vencen hoy
todos-next-7-days = Próximos 7 días
todos-no-date = Sin fecha
todos-today = Hoy
todos-later = Más adelante
todos-no-priority = Sin prioridad
todos-low-priority = Prioridad baja
todos-medium-priority = Prioridad media
todos-high-priority = Prioridad alta
todos-tag = Etiqueta { $tag }
todos-every-tag = Mostrar todas las etiquetas
todos-only-tag = Solo esta etiqueta
todos-changed = Esa tarea cambió; se muestra de nuevo.
todos-progress = Progreso
todos-priority = Prioridad
todos-tags = Etiquetas
todos-mark-done = Marcar como hecha
todos-mark-not-done = Marcar como no hecha
todos-close = Cerrar
todos-close-tip = Cerrar (Esc)
todos-remove-due = Quitar fecha límite
todos-remove-due-tip = Sin fecha límite
todos-date = Fecha…
todos-remove-tag = Quitar la etiqueta { $tag }
todos-remove-tag-tip = Quitar esta etiqueta
todos-add-tag-hint = añadir etiqueta
todos-add-tag = Añadir etiqueta
todos-make-plain = Convertir en tarea simple
todos-make-plain-described = Quita su etiqueta de tarea, su fecha límite y su prioridad
todos-make-plain-tip = Vuelve a ser una tarea simple: quita su etiqueta de tarea, su fecha límite y su prioridad
todos-edit-text = Editar texto
todos-edit-text-tip = Pone el cursor al final de la línea de la tarea
due-tomorrow = Mañana
due-yesterday = Ayer
due-next-week = La semana que viene
due-late = { $count ->
    [one] { $count } día de retraso
   *[other] { $count } días de retraso
    }
priority-none = Ninguna
priority-low = Baja
priority-medium = Media
priority-high = Alta

## Properties: a note's frontmatter, as names and values. Each value has a type.

prop-type-text = Texto
prop-type-number = Número
prop-type-checkbox = Casilla
prop-type-date = Fecha
prop-type-list = Lista
prop-type-tags = Etiquetas
prop-type-link = Enlace
prop-type-raw = Tal como está

## Linking to a heading or block: the kind of each block in the list of suggestions.

target-heading = Encabezado
target-bullet = Viñeta
target-paragraph = Párrafo
target-quote = Cita
target-code = Código
target-table = Tabla
props-add-block = +  Añadir propiedades
props-add-block-name = Añadir propiedades
props-add-block-tip = Empieza un bloque de frontmatter para esta nota
props-fold = Plegar las propiedades
props-show = Mostrar las propiedades
props-add-one = +  Añadir propiedad
props-type-is = Tipo: { $kind }
props-type-tip = Tipo: { $kind } (haz clic para cambiarlo)
props-type = Tipo
props-name = Nombre de la propiedad
props-add = Añadir
props-cancel = Cancelar
props-property = Propiedad { $name }
props-property-described = { $kind }. Abre su menú para cambiar su tipo, cambiarle el nombre o quitarla
props-property-tip =
    { $name } · { $kind }
    Haz clic para cambiar su tipo, cambiarle el nombre o quitarla
props-nested = YAML anidado: edítalo en el archivo
props-nested-tip = YAML anidado, se mantiene tal como está. Edítalo en el texto del archivo.
props-rename = Cambiar nombre…
props-remove = Quitar
props-remove-property = Quitar propiedad
props-remove-property-tip = Quitar esta propiedad
props-remove-item = Quitar { $item }
props-empty = Vacía
props-value = Valor
props-add-item = Añadir elemento
props-not-a-number = No es un número
props-date-format = Las fechas se escriben YYYY-MM-DD
props-pick-date = Elegir una fecha
props-pick-date-tip = Elige una fecha
props-open-link = Abrir enlace
props-open-link-tip = Abre el enlace
props-previous-month = Mes anterior
props-next-month = Mes siguiente
picker-weekday = { $day ->
    [1] Lu
    [2] Ma
    [3] Mi
    [4] Ju
    [5] Vi
    [6] Sá
   *[7] Do
    }

## Quick Open (Ctrl+P), Quick Actions and the template lists: a box to type in over a list.
## Actions are Title Case in English; their groups are shown beside them.

quick-open-hint = Ir a una nota…
quick-open-none = No hay notas que coincidan
quick-template-new-hint = Nota nueva a partir de una plantilla…
quick-template-insert-hint = Insertar una plantilla…
quick-template-none = No hay plantillas que coincidan
quick-no-templates = Aún no hay plantillas. Las notas de la carpeta { $folder } son plantillas.
quick-actions-hint = Escribe un comando u opción…
quick-actions-none = No hay comandos que coincidan
qa-group-note = Nota
qa-group-todos = Tareas
qa-group-view = Ver
qa-group-editor = Editor
qa-group-theme = Tema
qa-group-app = App
qa-group-vault = Bóveda
qa-group-plugin = Plugin
qa-new-note = Nota nueva
qa-new-folder = Carpeta nueva
qa-new-from-template = Nota nueva a partir de plantilla…
qa-insert-template = Insertar plantilla…
qa-daily-note = Nota diaria
qa-todos-page = Página de tareas
qa-super-todo = Convertir en supertarea
qa-reading-view = Vista de lectura
qa-graph = Grafo
qa-graph-note = Grafo de esta nota
qa-switch-panels = Intercambiar carpetas y etiquetas
qa-sidebar = Barra lateral
qa-peek = Peek
qa-menu-bar = Barra de menús
qa-colored-headings = Encabezados en color
qa-zen = Modo zen
qa-zen-dim = Atenuar los demás párrafos en modo zen
qa-follow-system = Como el sistema
qa-light = Claro
qa-dark = Oscuro
qa-preferences = Preferencias
qa-keyboard = Atajos de teclado
qa-reload = Recargar bóveda
qa-switch-to = Cambiar a { $name }

## Preferences: its pages (in a sidebar, each with a line under its title) and their cards.
## Keywords are more words the sidebar's search finds a page by: translate them as search
## words, and keep app names (claude, codex) as they are.

page-editor = Editor
page-sidebar = Barra lateral
page-vaults = Bóvedas
page-modules = Módulos
page-plugins = Plugins
page-appearance-about = Claro u oscuro, el color de acento, los iconos y el ancho de la nota
page-editor-about = Edición en vivo o en fuente, fuentes, ortografía y adjuntos
page-sidebar-about = Cómo se reparten la barra lateral las carpetas y las etiquetas
page-vaults-about = Tus bóvedas y las bóvedas compartidas contigo
page-modules-about = Supertareas, bloques de diario, notas diarias y plantillas
page-cloud-about = Tu Burrow y lo que se sincroniza con él
page-tools-about = Qué pueden usar los asistentes de IA y cuándo preguntan
page-plugins-about = Lo que los plugins añaden a Rivet Notes y cuáles están activados
page-keyboard-about = Las teclas y lo que hacen
page-appearance-keywords = tema oscuro claro colores barra de menús encabezados theme dark light
page-editor-keywords = markdown fuente interlineado propiedades frontmatter guardar zen enfoque atenuar ortografía corrector diccionario idioma
page-sidebar-keywords = carpetas etiquetas paneles
page-vaults-keywords = carpetas abrir añadir compartidas
page-modules-keywords = tareas diaria diario plantillas
page-cloud-keywords = sincronizar servidor vincular sync
page-tools-keywords = ia asistente agente herramientas ai claude codex
page-plugins-keywords = plugins extensiones complementos paneles plantillas comandos
page-keyboard-keywords = atajos teclas
page-about-keywords = versión
about-line = Notas en Markdown en carpetas normales, con enlaces, etiquetas y tareas.
prefs-icons = Iconos
prefs-icon-set = Conjunto de iconos
prefs-icons-rivet = Los de Rivet
prefs-icons-rivet-tip = El juego de iconos de Rivet, con los colores de tu tema
prefs-icons-desktop = Tema de iconos del escritorio
prefs-note-width = Ancho predeterminado de la nota
prefs-full-width-tip = El texto usa toda la ventana
prefs-centered-tip = El texto se queda en una columna legible en el centro
prefs-width-hint = Un ancho elegido en Peek se conserva para esa nota.
prefs-headings = Encabezados
prefs-colored-headings = Encabezados en color
prefs-colored-headings-hint = Cada nivel recibe un color de tu tema, en modo en vivo y en la vista de lectura.
prefs-window = Ventana
prefs-menu-bar = Barra de menús
prefs-status-bar = Barra de estado
prefs-breadcrumbs = Ruta de navegación sobre el título de la nota
prefs-editing-mode = Modo de edición
prefs-source = Fuente
prefs-source-tip = El Markdown tal como está escrito, con colores
prefs-live-tip = Con formato, salvo la línea que editas
prefs-live-hint = En vivo: sigues escribiendo Markdown, pero cada línea se muestra con formato en cuanto la dejas.
prefs-attachments = Adjuntos
prefs-attachments-folder = Carpeta de adjuntos
prefs-attachments-hint = Los archivos que sueltas en una nota se copian aquí y se enlazan donde está el cursor; las imágenes se ven en la nota.
prefs-fonts = Fuentes
prefs-font-interface = Interfaz
prefs-font-editor = Editor
prefs-font-mono = Monoespaciada
prefs-font-desktop = Como el escritorio ({ $name })
prefs-font-system = Del sistema ({ $name })
prefs-font-same = La misma que la interfaz
prefs-line-spacing = Interlineado
prefs-compact = Compacto
prefs-comfortable = Cómodo
prefs-roomy = Amplio
prefs-editor-size = Tamaño del editor
prefs-small = Pequeño
prefs-medium = Mediano
prefs-large = Grande
prefs-larger = Más grande
prefs-font-sample = Las notas se escriben con esta fuente.
prefs-font-sample-code = let code = "con esta";
prefs-mono-hint = La monoespaciada es para los bloques de código, el `código en línea` y otro texto incrustado.
prefs-show-properties = Mostrar las propiedades (el frontmatter) sobre el texto
prefs-autosave = Las notas se guardan un segundo después de que dejas de escribir.
prefs-spelling = Ortografía
prefs-spell-check = Subrayar las palabras mal escritas
prefs-spell-none = Instala un diccionario Hunspell de tu idioma para revisar la ortografía.
prefs-spell-language = Idioma
prefs-spell-system = Como el sistema
prefs-spell-system-named = Como el sistema: { $name }
prefs-spell-no-system = No hay diccionario para el idioma del sistema. Elige uno para revisar la ortografía.
prefs-spell-hint = Haz clic derecho en una palabra subrayada para ver sugerencias.
prefs-zen = Modo zen
prefs-zen-dim = Atenuar todo salvo el párrafo que escribes
prefs-zen-hint = El modo zen muestra solo la nota. Esc lo cierra.
prefs-zen-hint-keys = El modo zen ({ $keys }) muestra solo la nota. Esc o { $keys } lo cierra.
prefs-panels = Paneles
prefs-tabs-tip = Las carpetas y las etiquetas comparten la barra lateral
prefs-tabs-tip-keys = Las carpetas y las etiquetas comparten la barra lateral ({ $keys } cambia)
prefs-stacked-tip = Etiquetas bajo las carpetas
prefs-super-todos = Supertareas
prefs-super-todos-hint = Una tarea con etiqueta de tarea recibe fecha límite, prioridad y etiquetas, y aparece en la página de tareas.
prefs-journal = Bloques de diario
prefs-journal-hint = Viñetas que puedes plegar, mover, seleccionar y ampliar. Tus listas siguen siendo Markdown normal de todos modos.
prefs-daily = Notas diarias
prefs-daily-hint = Una nota para cada día, con su fecha por nombre. Ctrl+D (o el botón +) abre la de hoy y la crea si hace falta.
prefs-daily-folder = Carpeta de notas diarias
prefs-choose = Elegir…
prefs-daily-today = Nota de hoy: { $path }
prefs-daily-today-fresh = Nota de hoy: { $path } (la carpeta se crea cuando hace falta)
prefs-daily-template = Plantilla
prefs-none = Ninguna
prefs-templates = Plantillas
prefs-templates-hint = Las notas de esta carpeta son plantillas. No aparecen en la búsqueda, las etiquetas ni la página de tareas.
prefs-templates-folder = Carpeta de plantillas
prefs-templates-none = Aún no hay plantillas. Añade una nota a esta carpeta para crear una.
prefs-templates-count = { $count ->
    [one] { $count } plantilla. Ctrl+Alt+N crea una nota a partir de ella.
   *[other] { $count } plantillas. Ctrl+Alt+N crea una nota a partir de una.
    }
prefs-your-vaults = Tus bóvedas
prefs-none-yet = Aún ninguna.
prefs-forget = Olvidar
prefs-forget-tip = Quitarla de esta lista (la carpeta se queda como está)
prefs-vault-open = Abierta
prefs-vault-switch = Cambiar
prefs-add-memories = Añadir Rivet memories
prefs-add-memories-tip = Donde Riveting guarda lo que recuerda cada Rivet y cada sala
prefs-shared = Compartidas conmigo
prefs-shared-read = Compartida por { $name }, para leer
prefs-shared-change = Compartida por { $name }, para leer y cambiar
prefs-add-shared = Añadir a Notes
prefs-add-shared-tip = Guarda una copia en este equipo, sincronizada con el servidor

## Burrow Bubble: syncing vaults with a server the person hosts. "Your Burrow" is their server.

cloud-why = Vincula este equipo con tu Burrow para tener las mismas bóvedas en todos tus dispositivos.
cloud-settings = Mantiene el aspecto, las fuentes y las opciones del editor de Notes iguales en todos los equipos vinculados.
cloud-sync-vaults = Sincronizar bóvedas
cloud-sync-vaults-on = Mantiene cada bóveda activada aquí igual en todos los dispositivos vinculados.
cloud-sync-vaults-off = Ninguna bóveda se sincroniza mientras esto esté desactivado. Cada bóveda conserva su propio interruptor para cuando se active de nuevo.
cloud-not-paired-again = Este equipo ya no está vinculado con un servidor Burrow Bubble. Vincúlalo de nuevo.
cloud-stopped = { $name } dejó de sincronizarse. Sus notas se quedan aquí y en el servidor.
sync-this-vault = esta bóveda
sync-not-paired = Este equipo ya no está vinculado con un servidor Burrow Bubble. Vincúlalo en Preferencias.
sync-memories-refused = Las memorias de tus Rivets van a Burrow Bubble con tus Rivets: usa «Move My Rivets» en Riveting.
sync-on = { $name } se sincroniza ahora con Burrow Bubble.
sync-on-again = { $name } vuelve a sincronizarse con Burrow Bubble.
sync-bad-folder = Esta carpeta no puede ser una bóveda en el servidor.
sync-folder-failed = No se pudo crear una carpeta para { $name }: { $error }
sync-keep-failed = No se pudo guardar lo sincronizado: { $error }
sync-read-failed = No se pudo leer { $path }: { $error }
sync-trash-failed = No se pudo mover { $path } a la Papelera: { $error }
sync-shared-added = { $name } ya está en Notes, compartida por { $by }.
sync-other-server = Esta bóveda se sincroniza con otro servidor. Desactiva su sincronización y vuelve a activarla para usar este.
sync-off = La sincronización está desactivada para esta bóveda.
sync-share-ended = { $name } ya no está compartida contigo. Sus notas se quedan en este equipo.
sync-server-answered = El servidor respondió { $status }.
sync-up-to-date = Al día.
sync-sent = { $count ->
    [one] Se envió { $count } cambio.
   *[other] Se enviaron { $count } cambios.
    }
sync-got = { $count ->
    [one] Se recibió { $count } cambio.
   *[other] Se recibieron { $count } cambios.
    }
sync-sent-got = Se enviaron { $sent } cambios y se recibieron { $got }.
sync-merged = { $count ->
    [one] Se combinaron cambios de otro dispositivo en { $count } nota.
   *[other] Se combinaron cambios de otro dispositivo en { $count } notas.
    }
sync-kept-both = { $count ->
    [one] Se conservaron las dos versiones de { $count } nota que también cambió en otro dispositivo. Elige qué conservar desde el icono de la nube.
   *[other] Se conservaron las dos versiones de { $count } notas que también cambiaron en otros dispositivos. Elige qué conservar desde el icono de la nube.
    }
sync-synced-vaults = { $count ->
    [one] Se sincronizó { $count } bóveda.
   *[other] Se sincronizaron { $count } bóvedas.
    }
sync-ago = Sincronizado { $ago }.
sync-just-now = Sincronizado hace un momento.
share-ended = { $name } ya no comparte esta bóveda contigo. Sus notas se quedan en este equipo.
share-read-only = Compartida por { $name }, para leer. Una nota que cambies aquí se queda en este equipo.
share-by = Compartida por { $name }.

## Rivet Shell's Notes plugin: an item on the desktop's panel with a menu, and entries in the
## launcher. Plugins and Notes in "Plugins, Notes" are the shell's Settings page and its card.

shell-no-vault = No hay bóveda elegida
shell-choose-vault = Elegir una bóveda…
shell-choose-vault-sub = Abre Ajustes; está en Complementos, Notes
shell-todos-count = Tareas · { $count }
shell-no-todos = No hay tareas pendientes
shell-more = { $count } más en Notes…
shell-latest = Últimas notas
shell-open = Abrir { $name }
shell-in = En { $name }
shell-tooltip-due = { $count ->
    [one] { $name } · { $count } tarea vence
   *[other] { $name } · { $count } tareas vencen
    }
shell-due-today = { $count ->
    [one] { $count } tarea vence hoy
   *[other] { $count } tareas vencen hoy
    }
shell-new-failed = No se pudo crear la nota
shell-just-now = hace un momento
shell-minutes-ago = hace { $count } min
shell-hours-ago = hace { $count } h
shell-yesterday = ayer
shell-days-ago = { $count ->
    [one] hace { $count } día
   *[other] hace { $count } días
    }

## Resolving a note changed on two devices: both versions were kept, the second as a
## "conflict copy". The person keeps one, both, or parts of each.

resolve-this-computer = Este equipo
resolve-another-device = Otro dispositivo
resolve-whose-mine = la versión de este equipo
resolve-whose-other = la versión del otro dispositivo
resolve-whose-device = la versión de { $device }
resolve-set-aside = Se apartó la versión de { $device } del { $day }.
resolve-same = Las dos versiones eran iguales, así que la copia fue a la Papelera.
resolve-note-has-all = La nota ya tenía todo lo de la copia, así que la copia fue a la Papelera.
resolve-copy-has-all = La copia tenía todo lo de la nota y más, así que ahora es la nota.
resolve-note-gone = La nota ya no estaba, así que su copia es ahora la nota.
resolve-all-done = { $count ->
    [one] Se resolvió { $count } conflicto sin perder nada.
   *[other] Se resolvieron { $count } conflictos sin perder nada.
    }
resolve-all-left = { $count ->
    [one] { $count } necesita que elijas.
   *[other] { $count } necesitan que elijas.
    }
resolve-undone = Se restauraron las dos versiones.
resolve-kept-both = Se conservaron las dos. La otra versión es ahora una nota aparte.
resolve-kept-both-named = Se conservaron las dos. La otra versión es ahora la nota { $name }.
resolve-kept = Se conservó { $whose }. La otra está en la Papelera.
resolve-kept-parts = Se conservaron las partes que elegiste. Las dos versiones anteriores están en la Papelera.
resolve-banner-copy = Esta es { $whose }, conservada cuando la nota cambió en dos dispositivos.
resolve-banner-note = Esta nota cambió en dos dispositivos y se conservaron las dos versiones.
resolve-resolve = Resolver
resolve-not-now = Ahora no
resolve-title = Dos versiones de { $name }
resolve-line = Conserva una versión, las dos, o marca las partes que quieres conservar de cada una.
resolve-keep-this = Conservar esta
resolve-keep-whose = Conservar { $whose }
resolve-not-in-version = No está en esta versión
resolve-all-chosen = Cada parte distinta tiene una elección.
resolve-parts-differ = { $count ->
    [one] { $count } parte es distinta. Marca el lado que quieres conservar, o los dos.
   *[other] { $count } partes son distintas. Marca en cada una el lado que quieres conservar, o los dos.
    }
resolve-parts-left = A { $left } de las { $count } partes distintas aún les falta una elección.
resolve-keep-parts = Conservar las partes elegidas
resolve-keep-parts-tip = Primero marca un lado en cada parte distinta.
resolve-keep-both = Conservar las dos
resolve-keep-both-tip = Conserva { $whose } como una nota aparte.

## Journal blocks, links and the reading view.

journal-links-updated = { $count ->
    [one] Se actualizó { $count } enlace a este encabezado.
   *[other] Se actualizaron { $count } enlaces a este encabezado.
    }
journal-links-undone = Se restauraron el encabezado y sus enlaces.
msg-block-gone = Ese bloque ya no está en esta nota.
msg-heading-gone = Ese encabezado ya no está en esta nota.
msg-today-already = Esta ya es la nota de hoy.
msg-today-open-failed = No se pudo abrir la nota de hoy.
msg-today-add-failed = No se pudo añadir a la nota de hoy.
msg-migrated = Migrada a la nota de hoy.
bullet-links = { $count ->
    [one] { $count } enlace
   *[other] { $count } enlaces
    }
link-block-gone = Ese bloque ya no está en { $note }.
link-heading-gone = Ese encabezado ya no está en { $note }.
drop-to-top = Suelta para añadir a la raíz de la bóveda
drop-to-folder = Suelta para añadir a «{ $folder }»
drop-add-failed = No se pudo añadir { $path }: { $error }
pasted-name = Pegado { $stamp }
pasted-failed = No se pudo guardar la imagen pegada: { $error }
read-open-link = Abrir { $name }
read-tag-tip = Mostrar notas con esta etiqueta
read-picture = Imagen: { $name }
read-copy-code = Copiar el código
read-code-copied = Código copiado
read-back = ‹ Atrás
read-back-tip = Atrás (Retroceso)
read-empty = Esta nota está vacía.
read-no-note = No hay ninguna nota «{ $name }» en esta bóveda.
read-link-refused = Notes no abre ese tipo de enlace.
read-link-ask-title = ¿Abrir este enlace en otra aplicación?
read-link-ask-open = Abrir
read-link-ask-always = Abrir siempre los enlaces { $kind }:
read-file-refused = Notes no abre { $name }. Está fuera de esta bóveda, o abrirlo podría ejecutarlo.
spell-looking = Buscando sugerencias…
spell-none = No hay sugerencias
spell-add = Añadir al diccionario
spell-ignore = Ignorar
zen-leave = Salir del modo zen
zen-leave-tip = F12 o Esc
template-read-failed = No se pudo leer la plantilla. Puede que se haya movido o eliminado.
template-new-failed = No se pudo crear la nota. Comprueba que puedes escribir en esta carpeta. ({ $error })

## Share Note: a link anyone can read the note at, made by Burrow Bubble.

share-title = Compartir nota
share-asking = Preguntando a Burrow Bubble…
share-not-paired = Este equipo ya no está vinculado con Burrow Bubble. Vincúlalo en Preferencias.
share-by-link = Compartir por enlace
share-by-link-line = Cualquiera con el enlace puede leerla
share-here-only = Solo este equipo puede abrir la dirección de este servidor
share-copy-link = Copiar enlace
share-copied = Copiado
share-expires = El enlace caduca
share-never = Nunca
share-in-days = { $count ->
    [one] En { $count } día
   *[other] En { $count } días
    }
share-expires-on = El { $date }, { $time }
share-new-link = Enlace nuevo
share-new-link-tip = El enlace anterior deja de funcionar
share-done = Listo

## The graph: notes as dots, links as lines between them.

graph-image = Grafo de las notas y sus enlaces
graph-vault = Bóveda
graph-this-note = Esta nota
graph-one-link = 1 enlace
graph-two-links = 2 enlaces
graph-close = Cerrar el grafo (Esc)
graph-filters = Qué muestra el grafo
graph-tags = Etiquetas como nodos
graph-orphans = Notas sin enlaces
graph-templates = Plantillas
graph-daily = Notas diarias
graph-folder-colors = Color por carpeta
graph-find = Buscar una nota
graph-none = No hay notas que mostrar con estos filtros
graph-open-page = Abrir en la página del grafo
graph-no-links = Aún no hay enlaces

## The / menu: typing / in a note offers blocks to add, each with a short line under it.

slash-h1 = Encabezado 1
slash-h1-hint = Encabezado de sección grande
slash-h2 = Encabezado 2
slash-h2-hint = Encabezado mediano
slash-h3 = Encabezado 3
slash-h3-hint = Encabezado pequeño
slash-bullet = Lista con viñetas
slash-bullet-hint = Una lista sencilla
slash-numbered = Lista numerada
slash-numbered-hint = Una lista con números
slash-journal = Bloque de diario
slash-journal-hint = Viñetas que se pliegan, se mueven y se enlazan
slash-todo = Tarea
slash-todo-hint = Una casilla para marcar
slash-super-todo = Supertarea
slash-super-todo-hint = Una tarea con fecha límite y prioridad
slash-quote = Cita
slash-quote-hint = Destaca un pasaje
slash-code = Bloque de código
slash-code-hint = Código, coloreado según su lenguaje
slash-divider = Separador
slash-divider-hint = Una línea de lado a lado de la página
slash-link = Enlace a una nota
slash-link-hint = Enlaza otra nota
slash-date = Fecha de hoy
slash-date-hint = Inserta la fecha de hoy
slash-paragraph = Párrafo
slash-paragraph-hint = Más texto bajo esta viñeta
slash-table = Tabla
slash-table-hint = Filas y columnas
cli-settings-failed = { $program }: no se pudieron guardar los ajustes: { $error }

## AI Tools in Preferences: what AI assistants can do in Rivet Notes. Each tool's name, then a
## line about it. A vault is a folder of notes.

tool-list_vaults = Listar las bóvedas
tool-list_vaults-about = Las bóvedas que conoce Rivet Notes, las más recientes primero, con la carpeta de cada una y cuántas notas tiene.
tool-search = Buscar notas
tool-search-about = Encuentra notas en una bóveda por palabras de su título, ruta o texto, por etiqueta, o por ambas.
tool-open_note = Leer una nota
tool-open_note-about = El Markdown de una nota tal como está escrito, con el frontmatter, su título, sus etiquetas y sus tareas (cada una con su número de línea).
tool-write_note = Escribir una nota
tool-write_note-about = Crea una nota, o sustituye todo el texto de una nota, con este Markdown.
tool-tick_todo = Marcar o desmarcar una tarea
tool-tick_todo-about = Marca una tarea de una nota como hecha, o como no hecha.

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page. Title Case.

action-new_note = Nota nueva…
action-new_from_template = Nota nueva a partir de plantilla…
action-daily_note = Nota diaria
action-new_folder = Crear carpeta nueva…
action-rename = Cambiar nombre de la nota…
action-trash = Mover la nota a la Papelera…
action-super_todo = Convertir en supertarea
action-insert_template = Insertar plantilla…
action-copy_block_link = Copiar enlace al bloque
action-bold = Negrita
action-italic = Cursiva
action-strikethrough = Tachado
action-inline_code = Código en línea
action-link = Enlace
action-heading_1 = Encabezado 1
action-heading_2 = Encabezado 2
action-heading_3 = Encabezado 3
action-plain_text = Texto normal
action-bulleted_list = Lista con viñetas
action-numbered_list = Lista numerada
action-todo_list = Lista de tareas
action-tick_todo = Marcar tarea
action-quote = Cita
action-code_block = Bloque de código
action-journal_block = Bloque de diario
action-reading_view = Vista de lectura
action-graph = Grafo
action-switch_panels = Intercambiar carpetas y etiquetas
action-peek = Peek
action-reload = Recargar bóveda

## The Keyboard page: group headings, and keys that can't be changed.

group-note = Nota
group-format = Formato
group-journal-blocks = Bloques de diario
group-reading-view = Vista de lectura
key-back-forward = Atrás / adelante
keys-mouse-side-buttons = Botones laterales del ratón
key-close-the-reading-view = Cerrar la vista de lectura
key-back = Atrás
key-scroll = Desplazar
key-scroll-a-page = Desplazar una página
key-top-bottom = Principio / final
key-indent-outdent-a-bullet = Aumentar / reducir la sangría de una viñeta
key-move-a-bullet-up-down = Subir / bajar una viñeta
key-fold-unfold-a-bullet = Plegar / desplegar una viñeta
key-select-a-bullet = Seleccionar una viñeta
keys-click-its-dot = Clic en su punto
key-select-the-bullet-above-below = Seleccionar la viñeta de arriba / abajo
key-open-the-selected-bullet-s-menu = Abrir el menú de la viñeta seleccionada
keys-shift-f10-or-menu = Shift+F10 o Menú
key-let-go-of-the-selected-bullet = Soltar la viñeta seleccionada
key-zoom-into-a-bullet = Ampliar una viñeta
keys-ctrl-click-its-dot = Ctrl+clic en su punto
key-zoom-into-out-of-a-bullet = Ampliar / alejar una viñeta
key-zoom-out-one-level = Alejar un nivel
key-zoom-all-the-way-out = Alejar del todo
keys-ctrl-esc-or-shift-esc = Ctrl+Esc (o Shift+Esc)
slash-blocks = Bloques
read-picture-shown = [imagen: { $name }]
resolve-keep-part = Conservar esta parte de { $who }

## Putting a conflict copy away, when a file can't be changed. $name is a note's file name.

conflict-put-back-failed = No se pudo restaurar { $name }: { $error }
conflict-trash-failed = No se pudo mover { $name } a la Papelera: { $error }
conflict-save-failed = No se pudo guardar { $name }: { $error }
conflict-read-failed = No se pudo leer { $name }: { $error }
conflict-rename-failed = No se pudo cambiar el nombre de { $name }: { $error }
resolve-same-lines = { $count ->
    [one] { $count } línea más igual
   *[other] { $count } líneas más iguales
    }
journal-copied-bullet-link = Se copió un enlace a esta viñeta.
journal-copied-heading-link = Se copió un enlace a este encabezado.
journal-copied-block-link = Se copió un enlace a este bloque.
