# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-color --help, and what it prints. Keep the commands, their options and COLOR as they are; the descriptions are lined up after them by the program.

help-title = Rivet Color: toma colores de la pantalla y guárdalos en paletas
help-usage = Uso:
help-desktop-entry = Añadir Rivet Color al lanzador de apps (para este usuario)
help-help = Esta ayuda
help-version = La versión
cli-added = Añadido { $path }
help-open = Abrir la ventana con el último color tomado
help-open-color = Abrir la ventana con un color (#d53f8c, rgb(213, 63, 140)…)
help-pick =
    Tomar un color de la pantalla sin ventana: copiarlo,
    guardarlo en el historial y mostrarlo
help-convert = Mostrar un color en otro formato
help-shell-plugin = El plugin Color de Rivet Shell (lo inicia el shell)
help-notes =
    Las copias se escriben como se eligió en la ventana (Copiar como), salvo que --format diga otra cosa.
    Para tomar colores se usa el selector propio de niri en niri, hyprpicker donde esté instalado,
    grim y slurp en otros compositores que dejan leer la pantalla, y el selector del escritorio
    en GNOME y KDE.

## Errors on the command line, after "rivet-color: ". Clauses in lower case. $error is the system's reason.

error-no-program = no se encontró este programa: { $error }
error-write = no se pudo escribir { $path }: { $error }
error-unknown-option = opción desconocida { $option } (ver --help)
error-window = no se pudo abrir la ventana: { $error }
error-settings = no se pudieron guardar los ajustes: { $error }
error-format = --format admite hex, rgb, hsl u oklch
error-not-color = { $text } no es un color (prueba #d53f8c, rgb(213, 63, 140) o hsl(329, 64%, 54%))
error-unknown-option-or-color = opción o color desconocido { $option } (ver --help)
error-copy = no se pudo copiar (instala wl-clipboard)

## Notices after picking with no window (rivet-color pick, often on a key), and in the panel. $code is the color in the format chosen, such as "#d53f8c".

notice-copied = { $code } copiado
notice-picked = { $code } tomado
notice-install-clipboard = Instala wl-clipboard para copiarlo también.
notice-cant-pick = No se pudo tomar un color

## Why a color couldn't be picked. Sentences; keep the program names.

pick-cant-run = No se pudo ejecutar { $program }: { $error }.
pick-cant-read = No se pudo leer la pantalla en ese punto.
pick-needs-tools = Para tomar colores en este escritorio hace falta hyprpicker, o grim y slurp. Instala uno para tomar de la pantalla.
pick-unsupported = Este escritorio no puede tomar un color de la pantalla.

## The menus. Menu items are Title Case in English; use your language's convention.

menu-edit = Editar
menu-view = Ver
menu-help = Ayuda
menu-button = Menú
menu-color = Color
menu-add-to-palette = Añadir a la paleta
menu-remove-from-history = Quitar del historial
menu-remove-from-palette = Quitar de la paleta

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-pick = Tomar de la pantalla
action-copy = Copiar
action-new_palette = Nueva paleta
action-rename_palette = Cambiar nombre de la paleta…
action-delete_palette = Eliminar paleta…
action-clear_history = Borrar el historial…
action-about = Acerca de Rivet Color
group-color = Color
group-help = Ayuda

## Keyboard page: keys that can't be changed.

key-show-a-color-code-pasted-in = Mostrar un código de color pegado
key-move-a-slider = Mover un control deslizante
key-stop-picking = Dejar de tomar
keys-arrow-keys = Teclas de flecha

## The toolbar.

toolbar-picking = Tomando…
tip-pick = Haz clic en cualquier parte de la pantalla para tomar su color
field-code = Código de color
copy = Copiar
copy-as = Copiar como

## The left side: the color being looked at.

current-color = Color actual { $code }
copy-format = Copiar { $format } { $code }
heading-contrast = Contraste
contrast-on-white = Sobre blanco
contrast-on-black = Sobre negro
grade-aa-large = AA texto grande
grade-too-faint = Demasiado tenue para texto
contrast-row = Contraste { $name }: { $ratio }  { $grade }
heading-adjust = Ajustar
slider-hue = Tono
slider-saturation = Saturación
slider-lightness = Luminosidad
slider-degrees = { $n } grados
slider-percent = { $n } por ciento

## The right side: what goes with the color, the palettes and the history.

heading-shades = Matices
heading-harmonies = Armonías
heading-palettes = Paletas
heading-history = Historial
harmony-complementary = Complementarios
harmony-analogous = Análogos
harmony-triadic = Triádicos
harmony-split = Complementarios divididos
harmony-square = Cuadrado
history-clear = Borrar el historial
history-empty = Aquí aparecen los colores que tomas o copias.
palette-desktop = Colores del escritorio
palette-none = Sin paletas
palette-choice = Paleta
palette-empty = Esta paleta está vacía. Añadir color pone en ella el color de la izquierda.
palettes-none-yet = Aún no hay paletas. Nueva paleta crea una con este color.
palette-new = Nueva paleta
tip-palette-new = Crear una paleta con este color
palette-delete = Eliminar
palette-rename = Cambiar nombre
palette-add = Añadir color
tip-palette-add = Añadir este color a la paleta
palette-default = Paleta
palette-numbered = Paleta { $n }

## Questions.

clear-title = { $count ->
    [one] ¿Borrar el color del historial?
   *[other] ¿Borrar los { $count } colores del historial?
}
delete-title = ¿Eliminar la paleta “{ $name }”?
delete-button = Eliminar paleta
delete-line = También se borra su archivo.
rename-title = Cambiar nombre de la paleta
rename-hint = Nombre de la paleta

## The status bar. $code is a color, such as "#d53f8c"; $palette a palette's name; $error the system's reason.

said-picking = Haz clic en un color en cualquier parte de la pantalla. Escape para.
said-already = { $code } ya está en { $palette }
said-added = { $code } añadido a { $palette }
said-cant-save = No se pudo guardar { $palette }: { $error }
said-cant-save-new = No se pudo guardar la paleta: { $error }
said-cant-rename = No se pudo cambiar el nombre de la paleta: { $error }
status-kept = { $colors ->
    [one] { $colors } color
   *[other] { $colors } colores
} en el historial · { $palettes ->
    [one] { $palettes } paleta
   *[other] { $palettes } paletas
}

## Preferences.

prefs-appearance-about = Colores, estilo y tamaño del texto
prefs-keyboard-about = Las teclas y lo que hacen
about-line = Toma colores de la pantalla y guárdalos en paletas

## Rivet Shell's Color plugin: the panel item, its menu and @color in the launcher.

shell-pick = Tomar un color
shell-open = Abrir Rivet Color
shell-recent = Recientes
shell-recent-empty = Aquí aparecen los colores que tomas
shell-copy-as = Copiar como { $format }
shell-tooltip = Último tomado: { $code }. Clic central para tomar.
shell-tooltip-none = Toma un color de la pantalla
shell-cant-copy = No se pudo copiar { $code }
shell-install-clipboard = Instala wl-clipboard para copiar desde el panel.
shell-not-color = Eso no es un color
shell-not-color-line = Escribe uno como #d53f8c, rgb(213, 63, 140) o hsl(329, 64%, 54%).

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Ofrecer sus herramientas a asistentes de IA por la entrada y salida estándar
prefs-tools-about = Qué pueden usar los asistentes de IA y cuándo preguntan
tool-convert = Convertir un color
tool-convert-about = Escribe un color en hex, RGB, HSL y OKLCH.
tool-check_contrast = Comprobar el contraste
tool-check_contrast-about = Medir cuánto destaca un texto de un color sobre otro, de 1 a 21, y si cumple WCAG AA y AAA para texto normal y grande.
tool-list_shades = Listar los tonos de un color
tool-list_shades-about = Ver tonos más claros y más oscuros de un color, en pasos iguales, el más claro primero.
tool-list_harmony = Listar colores que combinan
tool-list_harmony-about = Ver los colores que combinan con un color, en armonía complementaria, análoga, triádica, dividida o cuadrada, empezando por el propio color.
tool-list_history = Listar colores elegidos
tool-list_history-about = Ver los colores elegidos y copiados últimamente, los más recientes primero.
tool-list_palettes = Listar paletas
tool-list_palettes-about = Ver las paletas guardadas, con sus colores y los nombres de los colores.
tool-add_to_palette = Añadir un color a una paleta
tool-add_to_palette-about = Guardar un color en una paleta, con un nombre si se indica.
tool-pick_color = Abrir el selector de color de pantalla
tool-pick_color-about = Abrir el selector de color para que la persona elija un color de su pantalla.
