# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Command line

help =
    Rivet Terminal: una terminal con pestañas y paneles divididos, con los colores de tu escritorio

    Uso:
      rivet-terminal                    Abre una ventana con tu shell
      rivet-terminal -d, --directory DIR
                                        Empieza en DIR
      rivet-terminal -e PROGRAM [ARGS...]
                                        Ejecuta PROGRAM en lugar del shell (todo lo que sigue a -e)
      rivet-terminal --separate         Abre una ventana que no se une a la Rivet Terminal que ya
                                        está abierta (sus pestañas y paneles no pueden pasar a las otras)
      rivet-terminal mcp                Ofrecer sus herramientas a asistentes de IA por la entrada y salida estándar
      rivet-terminal --install-desktop-entry
                                        Añade Rivet Terminal al lanzador de apps (para este usuario)
      rivet-terminal -h, --help         Esta ayuda
      rivet-terminal -V, --version      La versión

    En la ventana: Ctrl+Shift+T abre una pestaña, Ctrl+Shift+Enter un panel y Ctrl+Shift+P muestra todos los comandos.
cli-added = Añadido { $path }
cli-unknown = opción desconocida { $option } (consulta --help)
error-find-program = no se pudo encontrar este programa: { $error }
error-settings = no se pudieron guardar los ajustes: { $error }
error-write = no se pudo escribir { $path }: { $error }
error-window = no se pudo abrir la ventana: { $error }

## Tabs and panes

term-fallback = Terminal
pane-name = Terminal, panel { $number } de { $total }
program-ended = El programa terminó
a-program = un programa
move-pane = Mover panel
move-pane-tip = Arrastra sobre otro panel para intercambiarlos, o fuera de la ventana para moverlo
select-first = Primero selecciona algo de texto
layout-flash = Disposición: { $name }
new-tab-tip = Nueva pestaña (Ctrl+Shift+T)
layout-tip = Disposición: { $name } (Ctrl+Shift+L para la siguiente)
new-pane-tip = Nuevo panel junto a este (Ctrl+Shift+Enter)
drop-to-paste = Suelta para pegar la ruta
sync-failed = Los ajustes no se sincronizaron.
sync-fix = Preferencias…

## Menus

menu-menu = Menú
menu-file = Archivo
menu-edit = Editar
menu-view = Ver
menu-help = Ayuda
menu-layout = Disposición
menu-find = Buscar…
menu-usual-size = Tamaño normal
menu-hide-menu-bar = Ocultar barra de menús
menu-show-menu-bar = Mostrar barra de menús
menu-about = Acerca de Rivet Terminal
menu-detach-pane = Separar panel
menu-move-pane-to = Mover panel a
menu-detach-tab = Separar pestaña
menu-move-tab-to = Mover pestaña a

## Find bar

find-hint = Buscar en el historial
find-none = Nada
find-older-tip = Anterior (Enter)
find-newer-tip = Siguiente (Shift+Enter)
find-close-tip = Cerrar (Esc)

## Questions before closing

close-pane-title = ¿Cerrar este panel mientras se ejecuta { $what }?
close-pane-line = Se detendrá.
close-tab-title = ¿Cerrar esta pestaña mientras se ejecuta { $what }?
close-tab-line = Todo lo que se ejecuta en sus paneles se detendrá.
close-window-title = ¿Cerrar esta ventana mientras se ejecuta { $what }?
close-window-line = Todo lo que se ejecuta en ella se detendrá.
quit-title = ¿Salir mientras se ejecuta { $what }?
quit-line = Todo lo que se ejecuta en la ventana se detendrá.
quit-line-all = Todo lo que se ejecuta en todas las ventanas se detendrá.

## All Commands and the theme chooser

quick-group-go = Ir
quick-group-layout = Disposición
quick-group-theme = Tema
quick-group-app = App
quick-move-pane-to = Mover panel a { $name }
quick-move-pane-forward = Mover panel adelante
quick-move-pane-back = Mover panel atrás
quick-copy-on-select = Copiar al seleccionar
quick-color-theme = Tema de colores…
quick-follow-system = Seguir al sistema
quick-light = Claro
quick-dark = Oscuro
quick-hint = Ejecuta un comando…
quick-empty = Ningún comando coincide
quick-legend = Arriba/Abajo elegir   ·   Enter ejecutar   ·   Esc cerrar
themes-hint = Elige un tema de colores para la terminal…
themes-empty = Ningún tema coincide
themes-legend = Arriba/Abajo vista previa   ·   Enter elegir   ·   Esc conservar el actual
theme-follow-app = Seguir los colores de la app

## Keyboard page

group-tabs-and-panes = Pestañas y paneles
group-text = Texto
action-next_layout = Siguiente disposición
action-zoom_pane = Ampliar panel
action-copy = Copiar
action-paste = Pegar
action-find = Buscar en el historial
action-clear_scrollback = Borrar historial
action-scroll_line_up = Subir una línea
action-scroll_line_down = Bajar una línea
action-scroll_page_up = Subir una página
action-scroll_page_down = Bajar una página
action-scroll_top = Ir al principio
action-scroll_bottom = Ir al final
action-zoom_in = Texto más grande
action-zoom_out = Texto más pequeño
action-zoom_reset = Tamaño de texto normal
action-quick_actions = Todos los comandos
action-color_theme = Tema de colores…
key-open-a-link = Abrir un enlace
keys-ctrl-click = Ctrl+clic
key-select-a-word-a-line = Seleccionar una palabra / una línea
keys-double-triple-click = Doble / triple clic

## Preferences

prefs-terminal = Terminal
prefs-behavior = Comportamiento
prefs-appearance-about = Claro u oscuro, el color de acento, el tamaño del texto y la barra de menús
prefs-terminal-about = Los colores, la fuente y el cursor de la terminal
prefs-behavior-about = Qué se ejecuta en una pestaña nueva, el historial y el cierre
prefs-cloud-about = Tu Burrow y lo que se sincroniza con él
prefs-keyboard-about = Haz clic en una fila para cambiar sus teclas
section-window = Ventana
menu-bar = Barra de menús
menu-bar-hint = Cuando está oculta, sus menús pasan al botón de menú. Ctrl+Shift+M la muestra u oculta.
section-colors = Colores
color-theme = Tema de colores
follow-app-colors = Seguir los colores de la app
themes-dark = OSCUROS
themes-light = CLAROS
bold-bright = Texto en negrita con los colores brillantes
section-text = Texto
font = Fuente
font-system = Del sistema ({ $name })
size = Tamaño
padding = Margen alrededor
cursor = Cursor
cursor-block = Bloque
cursor-beam = Barra
cursor-underline = Subrayado
section-starting = Inicio
run = Ejecutar
login-shell-hint = Tu shell de inicio de sesión
run-hint = Vacío ejecuta tu shell de inicio de sesión. Las pestañas y los paneles nuevos empiezan en la carpeta en la que estás.
section-scrollback = Historial
lines-kept = Líneas guardadas
lines-hint = Para las pestañas y los paneles que abras a partir de ahora.
section-selecting = Selección y campana
copy-on-select = Copiar el texto en cuanto se selecciona
flash-bell = Hacer destellar el panel con la campana
section-closing = Al cerrar
confirm-close = Preguntar antes de cerrar si hay un programa en ejecución
confirm-close-hint = Solo cuando se ejecuta algo aparte del shell (un editor, una compilación, ssh…).
cloud-why = Empareja este ordenador con tu Burrow para tener los mismos ajustes de Terminal en todos tus ordenadores.
cloud-settings = Mantiene la apariencia, las fuentes y las teclas de Terminal iguales en todos los ordenadores emparejados.
keys-plain-ctrl = Ctrl y una letra van a los programas de la terminal, así que las teclas propias de Terminal usan Ctrl+Shift.
about-line = Una terminal con pestañas y paneles divididos, con la apariencia de las apps de Rivetsoft.
about-emulation = Emulación de terminal por alacritty_terminal (Apache-2.0).

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = Qué pueden usar los asistentes de IA y cuándo preguntan
tool-list_sessions = Listar terminales abiertos
tool-list_sessions-about = Ver las terminales abiertas en Rivet Terminal, con el número, la ventana, la pestaña y la carpeta de cada una, y lo que se ejecuta en ella.
tool-read_output = Leer la salida de un terminal
tool-read_output-about = Leer las últimas líneas de una terminal, incluido lo que ya no se ve por el desplazamiento.
tool-run_command = Ejecutar un comando en una pestaña nueva
tool-run_command-about = Abrir una pestaña nueva en Rivet Terminal y ejecutar allí un comando en el shell de la persona, donde pueda verlo.
