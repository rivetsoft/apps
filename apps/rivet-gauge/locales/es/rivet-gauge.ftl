# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

help-title = Rivet Gauge: mira en qué está ocupado el ordenador y cierra lo que lo acapara
help-usage = Uso:
help-open = Abrir la ventana
help-screenshot = Dibujar la ventana con datos de ejemplo y guardarla
help-desktop-entry = Añadir Rivet Gauge al lanzador de apps para este usuario
help-mcp = Ofrecer sus herramientas a asistentes de IA por la entrada y salida estándar
help-version = Mostrar la versión
help-pages =
    La ventana tiene cuatro páginas: Procesos (ordenarlos, buscarlos, terminarlos, pausarlos o
    cambiar su prioridad, en lista o en árbol), Recursos (el procesador, la memoria, los discos,
    la red y los gráficos del último minuto), Sistemas de archivos (el espacio de cada uno) y Apps de inicio.
cli-added = Añadido { $path }
error-unknown-option = opción desconocida { $option }
heading-this-computer = Este ordenador
section-processes = Procesos
section-resources = Recursos
section-file-systems = Sistemas de archivos
section-startup = Apps de inicio
menu-file = Archivo
menu-edit = Editar
menu-view = Ver
menu-process = Proceso
menu-help = Ayuda
menu-priority = Prioridad
priority-very-high = Muy alta
priority-high = Alta
priority-normal = Normal
priority-low = Baja
priority-very-low = Muy baja
tip-show-sidebar = Mostrar la barra lateral
tip-hide-sidebar = Ocultar la barra lateral
tip-menu = Menú
tip-end = Pedir al proceso elegido que termine
tip-tree = Mostrar cada proceso bajo el que lo inició
tip-properties = Detalles y archivos abiertos del proceso elegido
button-end-process = Terminar proceso
find-a-process = Buscar un proceso
mine = Míos
every-users = De todos
col-name = Nombre
col-cpu = CPU
col-memory = Memoria
col-disk = Disco
col-pid = PID
col-user = Usuario
name-paused = { $name } · En pausa
row-described = { $cpu } de CPU, { $memory }
no-processes = No hay procesos que mostrar
no-match = Ningún proceso coincide con «{ $query }»
ask-end = ¿Terminar «{ $name }»?
ask-end-yes = Terminar proceso
ask-end-line = Lo que no haya guardado puede perderse.
ask-force-quit = ¿Forzar el cierre de «{ $name }»?
ask-force-quit-yes = Forzar cierre
ask-force-quit-line = Termina al instante, sin guardar nada.
ask-end-tree = ¿Terminar «{ $name }» y sus hijos?
ask-end-tree-yes = Terminarlos
ask-end-tree-line = Todo proceso que haya iniciado termina también, y lo que no hayan guardado puede perderse.
done-asked-to-end = Se pidió a { $name } que termine
done-force-quit = Se forzó el cierre de { $name }
done-ended-tree = { $count ->
    [one] Se pidió a { $name } que termine
   *[other] Se pidió a { $name } y a { $count } procesos bajo él que terminen
}
done-paused = { $name } en pausa
done-continued = { $name } sigue
done-priority = Se cambió la prioridad de { $name }
problem-couldnt-reach = No se pudo llegar a { $name }
problem-couldnt-raise = No se pudo subir la prioridad de { $name }
why-another-user = Pertenece a otro usuario.
why-gone = Ya ha terminado.
why-raise = Subir una prioridad requiere un administrador.
problem-startup = No se pudo cambiar { $name }
props-title = { $name }
props-process = Proceso
props-command = Orden
props-app = App
props-flatpak = { $id } (Flatpak)
props-ids = ID del proceso
props-ids-value = { $pid }, iniciado por { $ppid }
props-state = Estado
props-cpu = Procesador
props-disk-value = { $read } leídos, { $written } escritos
props-threads = Hilos
props-nice = Amabilidad (nice)
props-running-for = En marcha desde hace
duration-hours = { $hours } h { $minutes } min
duration-minutes = { $minutes } min
props-open = { $count ->
    [one] 1 archivo abierto
   *[other] { $count } archivos abiertos
}
props-open-none = No se puede leer nada de lo que tiene abierto.
props-pipe = Tubería
state-running = En marcha
state-sleeping = Dormido
state-waiting = Esperando un disco
state-paused = En pausa
state-zombie = Terminado, aún sin recoger
state-idle = Inactivo
card-processor = Procesador
card-memory = Memoria
card-disk = Actividad del disco
card-network = Red
card-graphics = Gráficos
card-temperatures = Temperaturas
card-battery = Batería
cores = { $count ->
    [one] 1 núcleo
   *[other] { $count } núcleos
}
cores-model = { $count ->
    [one] 1 núcleo · { $model }
   *[other] { $count } núcleos · { $model }
}
core-tip = Núcleo { $core }: { $share }
core-tip-mhz = Núcleo { $core }: { $share } a { $mhz } GHz
load = Carga: { $one }, { $five }, { $fifteen }
size-of = { $used } de { $total }
swap-of = Intercambio: { $used } de { $total }
no-swap = Sin intercambio
cant-read = No se puede leer aquí
not-known = Desconocido
vram-of = { $name } · { $used } de { $total } de memoria de vídeo
read = Leído
written = Escrito
received = Recibido
sent = Enviado
graph-processor = El procesador en el último minuto
graph-memory = Memoria e intercambio en el último minuto
graph-disk = Actividad del disco en el último minuto
graph-network = La red en el último minuto
graph-graphics = Gráficos en el último minuto
battery-charging = Cargando
battery-charging-watts = Cargando a { $watts } W
battery-using-watts = Usando { $watts } W
celsius = { $n } °C
rpm = { $n } RPM
up-hours = Encendido desde hace { $hours } h { $minutes } min
up-minutes = Encendido desde hace { $minutes } min
percent = { $n } %
per-second = { $size }/s
no-file-systems = No hay sistemas de archivos que mostrar
free-of = { $free } libres de { $total }
used-share = { $share } usado
card-startup = Al iniciar sesión
no-startup = No hay apps de inicio
no-startup-line = Aquí aparecen las apps que pongas a iniciarse al entrar.
page-general = General
page-appearance = Apariencia
page-tools = Herramientas de IA
page-keyboard = Teclado
page-about = Acerca de
page-general-about = Cómo se comporta Rivet Gauge
page-appearance-about = Colores, estilo y tamaño del texto
page-tools-about = Qué pueden usar los asistentes de IA y cuándo preguntan
page-keyboard-about = Teclas y lo que hacen
prefs-readings = Lecturas
prefs-every = Leer de nuevo cada
prefs-seconds = { $count ->
    [one] Segundo
   *[other] { $count } segundos
}
prefs-everyone = Mostrar los procesos de todos los usuarios
prefs-tree = Mostrar los procesos en árbol
prefs-ask-first = Preguntar antes de terminar un proceso
prefs-window = Ventana
prefs-sidebar = Mostrar la barra lateral
about-line = Muestra en qué está ocupado el ordenador y cierra los programas que lo acaparan.
action-find = Buscar un proceso
action-processes = Procesos
action-resources = Recursos
action-file_systems = Sistemas de archivos
action-startup = Apps de inicio
action-tree = Mostrar en árbol
action-everyone = Procesos de todos los usuarios
action-refresh = Actualizar
action-sidebar = Mostrar barra lateral
action-end_process = Terminar proceso
action-force_quit = Forzar cierre
action-end_tree = Terminar árbol de procesos
action-pause = Pausar
action-continue = Continuar
action-properties = Propiedades
action-about = Acerca de Rivet Gauge
group-process = Proceso
group-help = Ayuda
key-close-preferences-or-a-dialog = Cerrar Preferencias o un diálogo
key-choose-the-process-above-or-below = Elegir el proceso de arriba o de abajo
keys-up-down = Arriba, Abajo
