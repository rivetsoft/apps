# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-reader --help, and what it prints. Keep the command, its options and FILE as they are; the descriptions are lined up after them by the program.

help-title = Rivet Reader: lee PDF y cómics, con desplazamiento o página a página
help-usage = Uso:
help-desktop-entry = Añadir Rivet Reader al lanzador de apps (para este usuario)
help-help = Esta ayuda
help-version = La versión
cli-added = Añadido { $path }
help-open-empty = Abrir sin documento: abre uno o suéltalo aquí
help-open-file = Abrir un PDF, un cómic (cbz, cbr, cb7) o una imagen
help-resume = Un archivo se abre en la página donde se dejó.

## Errors on the command line, after "rivet-reader: ". Clauses in lower case. $error is the system's reason.

error-no-program = no se encontró este programa: { $error }
error-write = no se pudo escribir { $path }: { $error }
error-unknown-option = opción desconocida { $option } (ver --help)
error-window = no se pudo abrir la ventana: { $error }
error-settings = no se pudieron guardar los ajustes: { $error }

## The window title.

window-title = { $name } – Rivet Reader

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Archivo
menu-edit = Editar
menu-view = Ver
menu-help = Ayuda
menu-button = Menú
menu-go = Ir
menu-copy = Copiar
menu-dark-pages = Páginas oscuras
menu-zoom = Zoom
dark-with-desktop = Como el escritorio
dark-always = Siempre
dark-never = Nunca
zoom-fit-width = Ajustar al ancho
zoom-fit-page = Ajustar a la página
zoom-percent = { $percent } %

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Abrir…
action-print = Imprimir…
action-select_all = Seleccionar el texto de la página
action-single_page = Una página
action-status_bar = Barra de estado
action-dark_pages = Páginas oscuras
action-fit_width = Ajustar al ancho
action-actual_size = Tamaño real
action-fit_page = Ajustar a la página
action-rotate_right = Girar a la derecha
action-rotate_left = Girar a la izquierda
action-menu_bar = Mostrar la barra de menús
action-first_page = Primera página
action-last_page = Última página
action-about = Acerca de Rivet Reader

## Keyboard page and Quick Actions: groups of Rivet Reader's own, and keys that can't be changed.

group-zoom = Zoom
group-find = Buscar
key-copy-the-selected-text = Copiar el texto seleccionado
key-next-or-previous-match-in-the-find-box = Coincidencia siguiente o anterior, en el cuadro de búsqueda
key-close-the-find-bar-or-clear-the-selection = Cerrar la barra de búsqueda o quitar la selección
key-next-or-previous-page = Página siguiente o anterior
key-scroll = Desplazar
key-scroll-a-screen = Desplazar una pantalla

## Quick Actions (Ctrl+Shift+P): commands, the outline's sections and pages.

quick-hint = Escribe un comando, una sección o un número de página…
quick-empty = Ninguna coincidencia
quick-legend = Up/Down elegir   ·   Enter ejecutar   ·   Esc cerrar
quick-go-to-page = Ir a la página { $page }
page-number = Página { $page }

## The toolbar and status bar.

tip-sidebar = Barra lateral
tip-open = Abrir un documento
tip-find = Buscar
tip-dark-pages = Páginas oscuras: texto claro sobre páginas oscuras
tip-single-page = Una página: una página cada vez, en lugar de desplazarse
tip-rotate = Girar
tip-zoom-in = Acercar
tip-zoom-out = Alejar
page-field = Número de página
page-of = de { $total }

## The find bar.

find-hint = Buscar en el documento
find-previous = Anterior
find-next = Siguiente
find-match-case = Coincidir mayúsculas
find-match-case-tip = Distinguir mayúsculas y minúsculas
find-not-found = No encontrado
find-searching = Buscando en la página { $page } de { $total }…
find-count = { $count }
find-count-searching = { $count }, buscando…
find-at = { $at } de { $count }
find-at-searching = { $at } de { $count }, buscando…
find-close = Cerrar (Esc)

## The sidebar.

side-pages = Páginas
side-outline = Índice

## The pages.

pages-name = Páginas
scroll-name = Posición en el documento
opening = Abriendo { $name }…
opening-stop = Detener
empty-title = Ningún documento abierto
empty-line = Abre un PDF o un cómic, o suéltalo aquí.
empty-open = Abrir…
failed-title = No se pudo abrir { $name }
no-pdfium-title = PDFium no está instalado
no-pdfium-line = Instálalo con tu gestor de paquetes u obtén Rivet Reader desde Rivet Manager.

## Messages at the bottom for a few seconds. $error is why, from the system.

said-printed = Enviado a la impresora.
error-print = El documento no se imprimió.
error-link = El enlace no se abrió.

## A locked PDF: the password window.

password-title = { $name } está bloqueado
password-line = Escribe su contraseña para abrirlo.
password-wrong = Esa contraseña no lo abrió. Inténtalo de nuevo.
password-open = Abrir
password-field = Contraseña

## Properties: a window of the document's details. Row names are narrow; keep them short.

props-title = Propiedades
props-file = Archivo
props-folder = Carpeta
props-doc-title = Título
props-author = Autor
props-subject = Asunto
props-made-with = Creado con
props-pdf-version = Versión de PDF
props-pages = Páginas
props-page-size = Tamaño de página
props-page-size-value = { $width } × { $height } mm ({ $width_in } × { $height_in } in)
props-file-size = Tamaño del archivo

## The file picker, and dropping a file on the window.

picker-open = Abrir un documento
picker-pictures = Imágenes
drop-to-open = Suelta para abrir

## Preferences.

prefs-appearance-about = Colores, estilo y tamaño del texto
prefs-keyboard-about = Las teclas y lo que hacen
prefs-general-about = Cómo muestra Rivet Reader los documentos
prefs-pages = Páginas
prefs-dark-pages = Páginas oscuras
prefs-single = Mostrar una página cada vez
prefs-window = Ventana
prefs-menubar = Mostrar la barra de menús
prefs-statusbar = Mostrar la barra de estado
about-line = Lee PDF y cómics.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Ofrecer sus herramientas a asistentes de IA por la entrada y salida estándar
prefs-tools-about = Qué pueden usar los asistentes de IA y cuándo preguntan
tool-read_document = Leer los datos de un documento
tool-read_document-about = Cuántas páginas tiene un documento, su título y autor, y su esquema con la página de cada encabezado.
tool-read_pages = Leer páginas como texto
tool-read_pages-about = El texto de las páginas de un PDF, tal como se obtiene al copiarlo desde la ventana.
tool-search_document = Buscar en un documento
tool-search_document-about = Busca palabras en un PDF: cada lugar donde están, con su página y las palabras de alrededor.
tool-list_recent = Listar documentos recientes
tool-list_recent-about = Los documentos abiertos últimamente, el más reciente primero, con la página en la que se dejó cada uno.
tool-open_document = Abrir un documento en Rivet Reader
tool-open_document-about = Muestra un documento a la persona en una ventana de Rivet Reader, en la página indicada o donde lo dejó.
