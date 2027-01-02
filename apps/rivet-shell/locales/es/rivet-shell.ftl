# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## What screen readers say

access-launcher = Lanzador
access-calendar = Calendario
access-power = Energía
access-quick-settings = Ajustes rápidos
access-widgets = Widgets
access-arrange-widgets = Organizar widgets
access-dock-menu = Menú del dock
access-downloads = Descargas
access-trash = Papelera
access-wi-fi = Wi-Fi
access-ai-usage = Uso de IA
access-weather = El tiempo
access-notifications = Notificaciones
access-sound = Sonido
access-battery = Batería
access-plugin-menu = Menú del plugin
access-tray-menu = Menú de la bandeja
access-menu = Menú
access-about-this-computer = Acerca de este equipo
access-now-playing = Reproduciendo ahora
access-authentication = Autenticación
access-clipboard-history = Historial del portapapeles

## The AI Usage pop-up

ai-pop-ai-usage = Uso de IA
ai-pop-claude-code-no-sessions-running = Claude Code: ninguna sesión abierta
ai-pop-claude-code-isnt-installed = Claude Code no está instalado
ai-pop-claude-running = Claude Code: { $count ->
        [one] 1 sesión abierta
       *[other] { $count } sesiones abiertas
    }
ai-pop-claude-busy = Claude Code: { $count ->
        [one] 1 sesión abierta
       *[other] { $count } sesiones abiertas
    } · trabajando ahora
ai-pop-refresh-now = Actualizar ahora
ai-pop-no-providers-turned-on-choose-them-in-settings-p = No hay ningún proveedor activado. Elígelos en Ajustes › Paneles.
ai-pop-none-of-the-providers-turned-on-is-set-up-on-thi = Ninguno de los proveedores activados está configurado en este equipo.
ai-pop-pin-to-the-panel = Fijar en el panel
ai-pop-take-off-the-panel = Quitar del panel
ai-pop-no-sessions-in-the-last-7-days = No hay sesiones en los últimos 7 días.
ai-pop-no-limits-to-show = No hay límites que mostrar.
ai-pop-reading = Leyendo…
ai-pop-resets = Reinicio { $when }
ai-pop-percent-used = { $percent } % usado
ai-pop-percent-left = { $percent } % restante

## The App Menu item and the Rivet menu

appmenu-no-menu-for-that-window = no hay menú para esa ventana
appmenu-create-new-folder = Crear una carpeta nueva
appmenu-create-new-document = Crear un documento nuevo
appmenu-new-window = Ventana nueva
appmenu-new-tab = Pestaña nueva
appmenu-open-in-terminal = Abrir en la terminal
appmenu-properties = Propiedades
appmenu-close-tab = Cerrar pestaña
appmenu-close-window = Cerrar ventana
appmenu-undo-rename = Deshacer cambio de nombre
appmenu-redo = Rehacer
appmenu-cut = Cortar
appmenu-copy = Copiar
appmenu-paste = Pegar
appmenu-select-all = Seleccionar todo
appmenu-copy-location = Copiar la ubicación
appmenu-rename = Cambiar nombre…
appmenu-move-to-trash = Mover a la Papelera
appmenu-delete-permanently = Eliminar definitivamente
appmenu-preferences = Preferencias
appmenu-reload = Recargar
appmenu-icons = Iconos
appmenu-list = Lista
appmenu-compact = Compacta
appmenu-columns = Columnas
appmenu-show-hidden-files = Mostrar archivos ocultos
appmenu-picture-thumbnails = Miniaturas de imágenes
appmenu-sidebar = Barra lateral
appmenu-peek = Peek
appmenu-statusbar = Barra de estado
appmenu-split-view = Vista dividida
appmenu-quick-open = Apertura rápida
appmenu-quick-actions = Acciones rápidas
appmenu-back = Atrás
appmenu-forward = Adelante
appmenu-open-parent = Abrir la carpeta superior
appmenu-home = Carpeta personal
appmenu-file-system = Sistema de archivos
appmenu-recent = Recientes
appmenu-trash = Papelera
appmenu-location = Ubicación…
appmenu-search-for-files = Buscar archivos…
appmenu-add-to-bookmarks = Añadir a marcadores
appmenu-documents = Documentos
appmenu-projects = Proyectos
appmenu-photos = Fotos
appmenu-keyboard-shortcuts = Atajos de teclado
appmenu-about-rivet = Acerca de Rivet
appmenu-file = Archivo
appmenu-edit = Editar
appmenu-view = Ver
appmenu-go = Ir
appmenu-bookmarks = Marcadores
appmenu-help = Ayuda

## About This Computer

appmenu-ui-about-this-computer = Acerca de este equipo
appmenu-ui-settings = Ajustes…
appmenu-ui-lock = Bloquear
appmenu-ui-suspend = Suspender
appmenu-ui-log-out = Cerrar sesión…
appmenu-ui-restart = Reiniciar…
appmenu-ui-shut-down = Apagar…
appmenu-ui-no-menu = Sin menú
appmenu-ui-back = Atrás
appmenu-ui-computer = Equipo
appmenu-ui-processor = Procesador
appmenu-ui-memory = Memoria
appmenu-ui-desktop = Escritorio
appmenu-ui-kernel = Kernel
appmenu-ui-up = Encendido
appmenu-ui-force-quit = Forzar el cierre de { $name }
appmenu-ui-desktop-on = Rivet Shell { $version } en { $compositor }
appmenu-ui-up-minutes = { $minutes ->
        [one] 1 minuto
       *[other] { $minutes } minutos
    }
appmenu-ui-up-hours = { $hours ->
        [one] 1 hora
       *[other] { $hours } horas
    }, { $minutes ->
        [one] 1 minuto
       *[other] { $minutes } minutos
    }
appmenu-ui-up-days = { $days ->
        [one] 1 día
       *[other] { $days } días
    }, { $hours ->
        [one] 1 hora
       *[other] { $hours } horas
    }
appmenu-ui-threads = { $threads } hilos
appmenu-ui-model-threads = { $model }, { $threads } hilos
appmenu-ui-gb = { $size } GB

## Sound devices

audio-over-the-network = Por la red
audio-couldnt-read-the-sound-devices-is-pactl-installe = No se pudieron leer los dispositivos de sonido (¿está instalado pactl?)
audio-an-app = Una app
audio-speaker = Altavoz
audio-built-in-audio = Audio integrado
audio-living-room-tv = Televisor del salón
audio-digital-microphone = Micrófono digital
audio-headset-microphone = Micrófono de los auriculares

## Passwords

auth-the-lock-screen-cant-check-passwords-on-this-sys = La pantalla de bloqueo aún no puede comprobar contraseñas en este sistema.
auth-the-lock-screen-cant-find-this-systems-password = La pantalla de bloqueo no encuentra la comprobación de contraseñas de este sistema.
auth-this-systems-password-check-lets-wrong-passwords = La comprobación de contraseñas de este sistema deja pasar contraseñas incorrectas.

## The password window for administrator rights

auth-pop-enter-your-password = Escribe tu contraseña
auth-pop-enter-users-password = Escribe la contraseña de { $user }
auth-pop-password = Contraseña
auth-pop-allow = Permitir
auth-pop-cancel = Cancelar
auth-couldnt-check-the-password-try-again = No se pudo comprobar la contraseña. Inténtalo de nuevo.

## The panel

bar-more-items = Más elementos
bar-muted = Silenciado
bar-next = Siguiente
bar-previous = Anterior
bar-playing = Reproduciendo
bar-right-click-for-the-next-player = Clic derecho para el siguiente reproductor
bar-show-fewer = Mostrar menos
bar-show-the-rest = Mostrar el resto
bar-right-click-to-let-it-roll-up-by-itself = Clic derecho para que se recoja solo.
bar-right-click-to-keep-it-open = Clic derecho para mantenerlo abierto.
bar-more-menus = Más menús
bar-apps = Apps
bar-processor-use-memory-in-use = Uso del procesador · memoria en uso
bar-click-to-open = Haz clic para abrir { $app }
bar-weather = El tiempo
bar-wi-fi = Wi-Fi
bar-wi-fi-network = Wi-Fi: { $name }
bar-wired = Cableada
bar-not-connected = Sin conexión
bar-ai-usage = Uso de IA
bar-ai-left-tip = Restante · clic para ver detalles
bar-ai-used-tip = Usado · clic para ver detalles
bar-bluetooth-on-click-for-devices = Bluetooth activado · clic para ver dispositivos
bar-bluetooth-off-click-for-devices = Bluetooth desactivado · clic para ver dispositivos
bar-do-not-disturb = No molestar
bar-no-notifications = Sin notificaciones
bar-clipboard-history = Historial del portapapeles
bar-floating-windows = Ventanas flotantes
bar-windows-in-rows = Ventanas en filas
bar-windows-in-columns = Ventanas en columnas
bar-quick-settings = Ajustes rápidos
bar-lock-suspend-restart-shut-down = Bloquear, suspender, reiniciar, apagar
bar-claude-running = Claude Code: { $count ->
        [one] 1 sesión abierta
       *[other] { $count } sesiones abiertas
    }
bar-claude-busy = Claude Code: { $count ->
        [one] 1 sesión abierta
       *[other] { $count } sesiones abiertas
    }, trabajando
bar-workspace = Espacio de trabajo { $name }
bar-workspace-on = Espacio de trabajo { $name } ({ $compositor })
bar-workspace-named-on = Espacio de trabajo { $name } · { $label } ({ $compositor })
bar-scroll-to-switch = { $name } · desplaza para cambiar
bar-weather-tip =
    { $place }
    { $temp }, { $sky }{ $today }
    Clic para ver el pronóstico
bar-volume-tip-scroll = { $now } · clic para dispositivos de sonido · clic central para { $click } · desplaza para cambiar
bar-volume-tip = { $now } · clic para dispositivos de sonido · clic central para { $click }
bar-network-tip = { $tip } · clic para ver redes
bar-battery-tip = { $tip } · clic para batería y modo de energía
bar-softcore-tip =
    { $tip }
    Disposición, barras de título, espacios y pantalla
bar-user-tip =
    { $user }
    Bloquear, cerrar sesión, reiniciar, apagar
bar-high-low = máx. { $high } mín. { $low }
bar-volume-percent = Volumen { $percent } %
bar-unmute = activar el sonido
bar-mute = silenciar
bar-brightness = Brillo { $percent } %
bar-brightness-scroll = Brillo { $percent } % · desplaza para cambiar
bar-notifications-count = { $count ->
        [one] 1 notificación
       *[other] { $count } notificaciones
    }
bar-plugin-stopped = { $name } se detuvo
bar-battery = Batería { $percent } %
bar-battery-charging = Batería { $percent } %, cargando
bar-battery-state = Batería { $percent } %, { $state }
bar-rivet-menu = Menú de Rivet
bar-cpu-memory = { $cpu } %  ·  { $memory } GB

## The battery pop-up

battery-pop-charging = Cargando
battery-pop-on-battery = Con batería
battery-pop-fully-charged = Carga completa
battery-pop-plugged-in-not-charging = Enchufado, sin cargar
battery-pop-power-saver = Ahorro de energía
battery-pop-performance = Rendimiento
battery-pop-balanced = Equilibrado
battery-pop-battery = Batería
battery-pop-no-battery = Sin batería
battery-pop-battery-health = Estado de la batería
battery-pop-power-mode = Modo de energía
battery-pop-devices = Dispositivos
battery-pop-full-in = Llena en { $time }
battery-pop-time-left = Quedan { $time }
battery-pop-percent-charging = { $percent } %, cargando
battery-pop-idle-lock-settings = Ajustes de inactividad y bloqueo

## Widgets on the desktop and the HUD

board-system = Sistema
board-open-app = Abrir { $app }
board-processor = Procesador
board-memory = Memoria
board-battery = Batería
board-up-for = Encendido desde hace
board-coming-up = Próximamente
board-nothing-coming-up = Nada próximamente
board-turn-on-a-calendar-plugin-to-see-events-here = Activa un plugin de calendario para ver aquí los eventos
board-today = Hoy
board-tomorrow = Mañana
board-all-day = Todo el día
board-search-apps = Buscar apps…
board-no-app-has-that-in-its-name = Ninguna app tiene eso en su nombre.
board-choose-a-place-in-settings = Elige un lugar en Ajustes
board-nothing-is-playing = No se está reproduciendo nada
board-now-playing = Reproduciendo ahora
board-widget = Widget
board-resize-widget = Cambiar el tamaño del widget
board-on-every-display = En todas las pantallas
board-remove = Quitar
board-its-own-size = Su propio tamaño
board-editing-the-hud = Editando el HUD
board-editing-the-desktops-widgets = Editando los widgets del escritorio
board-done = Hecho
board-lock-to-grid = Ajustar a la cuadrícula
board-desktop = Escritorio
board-memory-of = { $used } de { $total } GB
board-percent-charging = { $percent } %, cargando
board-only-on = Solo en { $display }
board-add = Añadir { $widget }
board-edit = Editar
board-uptime-days = { $days } d { $hours } h
board-uptime-hours = { $hours } h { $minutes } min

## Browser colors

browser-pkexec-isnt-installed = pkexec no está instalado
browser-the-password-wasnt-given = no se dio la contraseña
browser-it-didnt-work = no funcionó

## Quick settings sliders

cc-notification = Notificación
cc-dismiss = Descartar
cc-remove = Quitar
cc-hide = Ocultar
cc-caps-lock = Bloq Mayús
cc-num-lock = Bloq Num
cc-on = Activado
cc-off = Desactivado
cc-muted = Silenciado

## The clipboard

clip-the-panels-items-can-be-dragged-between-zones-an = Los elementos del panel se pueden arrastrar entre zonas, y cada zona conserva su orden cuando el panel pasa a otro borde.

## The clipboard pop-up

clip-pop-clipboard = Portapapeles
clip-pop-nothing-copied-yet = Aún no has copiado nada
clip-pop-1-copy = 1 copia
clip-pop-clear-all = Borrar todo
clip-pop-pinned-copies-stay = Las copias fijadas se quedan
clip-pop-pinned-when = Fijada · { $when }
clip-pop-text-and-pictures-you-copy-appear-here = Aquí aparecen el texto y las imágenes que copies
clip-pop-pinned = Fijadas
clip-pop-unpin = Desfijar
clip-pop-pin = Fijar
clip-pop-remove = Quitar
clip-pop-edit-image = Editar imagen
clip-pop-put-back-on-the-clipboard = Volver a poner en el portapapeles
clip-picture-size = Imagen, { $width } × { $height }
clip-pop-copies = { $count } copias
clip-pop-copies-pinned = { $count } copias · { $pinned } fijadas

## Settings' choices

config-top = Arriba
config-bottom = Abajo
config-left = Izquierda
config-right = Derecha
config-none = Ninguno
config-fade = Fundido
config-wipe = Barrido
config-slide = Deslizar
config-spring = Resorte
config-spring-soft = Suave
config-spring-medium = Media
config-spring-bouncy = Saltarina
config-unfold = Despliegue
config-soft-focus = Enfoque suave
config-grow = Crecer
config-menu = Menú
config-dialog = Diálogo
config-row = Fila
config-pills = Píldoras
config-dots = Puntos
config-numbers = Números
config-squares = Cuadrados
config-sliders = Controles deslizantes
config-switches = Interruptores
config-tiles = Mosaicos
config-gear = Engranaje
config-grid = Cuadrícula
config-system = Sistema
config-custom = Personalizado
config-their-colors = Sus colores
config-like-the-panel = Como el panel
config-highlight = Resaltado
config-title-artist = Título · Artista
config-artist-title = Artista · Título
config-title = Título
config-no-text = Sin texto
config-volume = Volumen
config-seek = Avanzar
config-track = Pista
config-nothing = Nada
config-icon-percent = Icono y porcentaje
config-icon = Icono
config-percent = Porcentaje
config-clock = Reloj
config-weather = El tiempo
config-now-playing = Reproduciendo ahora
config-calendar = Calendario
config-events = Eventos
config-apps = Apps

## Network and Bluetooth pop-ups

conn-turn-off = Desactivar
conn-turn-on = Activar
conn-open-settings = Abrir ajustes
conn-wi-fi-isnt-available = Wi-Fi no disponible
conn-wired-wi-fi-off = Cableada · Wi-Fi desactivado
conn-off = Desactivado
conn-wired = Cableada
conn-not-connected = Sin conexión
conn-wi-fi = Wi-Fi
conn-look-for-networks-again = Volver a buscar redes
conn-connected = Conectado
conn-network-settings = Ajustes de red…
conn-turn-wi-fi-on-to-see-networks = Activa el Wi-Fi para ver redes
conn-no-networks-found = No se encontraron redes
conn-looking-for-networks = Buscando redes…
conn-connecting = Conectando…
conn-saved = Guardada
conn-secured = Protegida
conn-open = Abierta
conn-disconnect = Desconectar
conn-forget = Olvidar
conn-password = Contraseña
conn-join = Unirse
conn-no-bluetooth-adapter = No hay adaptador Bluetooth
conn-looking-for-devices = Buscando dispositivos…
conn-a-device = un dispositivo
conn-on = Activado
conn-look-for-devices = Buscar dispositivos
conn-turn-bluetooth-on-to-see-devices = Activa el Bluetooth para ver dispositivos
conn-my-devices = Mis dispositivos
conn-none-paired-yet = Aún no hay ninguno vinculado
conn-other-devices = Otros dispositivos
conn-looking = Buscando…
conn-none-found-make-the-device-discoverable-then-loo = No se encontró ninguno · haz visible el dispositivo y vuelve a buscar
conn-bluetooth-settings = Ajustes de Bluetooth…
conn-disconnecting = Desconectando…
conn-pairing = Vinculando…
conn-click-to-pair = Clic para vincular
conn-connected-to = Conectado a { $name }
conn-devices-connected = { $count ->
        [one] 1 dispositivo conectado
       *[other] { $count } dispositivos conectados
    }

## Screens

displays-niris-outputs-couldnt-be-read = No se pudieron leer las salidas de niri
displays-niris-outputs-couldnt-be-read-why = No se pudieron leer las salidas de niri: { $why }
displays-hyprlands-monitors-couldnt-be-read = No se pudieron leer los monitores de Hyprland
displays-cant-be-read-from = No se pueden leer las pantallas desde { $compositor }.
displays-hyprlands-monitors-couldnt-be-read-why = No se pudieron leer los monitores de Hyprland: { $why }
comp-couldnt-keep-a-copy = no se pudo guardar una copia como { $file }: { $e }

## Restarts

guard-a-panic = un fallo grave (panic)

## Idle

## The launcher

launcher-search-apps-type-a-sum-or-for-commands = Busca apps, escribe una cuenta o @ para comandos…
launcher-search-apps-or-type-a-sum = Busca apps o escribe una cuenta…
launcher-search-apps-or-for-commands = Busca apps o @ para comandos…
launcher-search-apps = Buscar apps…
launcher-search-apps-and-files-type-a-sum-or-for-commands = Busca apps y archivos, escribe una cuenta o @ para comandos…
launcher-search-apps-and-files-or-type-a-sum = Busca apps y archivos o escribe una cuenta…
launcher-search-apps-and-files-or-for-commands = Busca apps y archivos o @ para comandos…
launcher-search-apps-and-files = Buscar apps y archivos…
launcher-search-in = Buscar en { $name }…
launcher-enter-to-copy = Enter para copiar
launcher-favorites-go-here-right-click-an-app-below-to-ad = Aquí van los favoritos: haz clic derecho en una app de abajo para añadirla.
launcher-favorite = Favorito
launcher-enter = Enter
launcher-text-and-pictures-you-copy-appear-here = Aquí aparecen el texto y las imágenes que copies
launcher-no-matches = Sin coincidencias
launcher-no-commands-yet-plugins-add-them = Aún no hay comandos: los añaden los plugins
launcher-no-command-by-that-name = No hay ningún comando con ese nombre
launcher-no-apps-match = Ninguna app coincide
launcher-favorites = Favoritos
launcher-all-apps = Todas las apps
launcher-open = Abrir
launcher-remove = Quitar
launcher-arrows = Flechas
launcher-move = Mover
launcher-add-to-favorites = Añadir a favoritos
launcher-remove-from-favorites = Quitar de favoritos
launcher-remove-from-favorites-ctrl-d = Quitar de favoritos (Ctrl+D)
launcher-add-to-favorites-ctrl-d = Añadir a favoritos (Ctrl+D)
launcher-remove-from-favorites-2 = Quitar de favoritos
launcher-add-to-favorites-2 = Añadir a favoritos
launcher-unpin-from-dock = Desfijar del dock
launcher-pin-to-dock = Fijar en el dock
launcher-hide-from-launcher = Ocultar del lanzador
launcher-pinned-when = Fijado · { $when }
launcher-ctrl-d-or-right-click = Ctrl+D o clic derecho
launcher-clipboard-history = Historial del portapapeles
launcher-plugin-row-words = { $label } «{ $words }»
launcher-files = Archivos
launcher-show-in-files = Mostrar en Archivos
launcher-ctrl-enter = Ctrl+Enter

## The lock screen

lock-cant-lock-the-screen = No se puede bloquear la pantalla

## Messages

## The media player pop-up

media-pop-nothing-is-playing = No se está reproduciendo nada
media-pop-music-and-videos-from-any-app-show-here = Aquí aparecen la música y los vídeos de cualquier app.
media-pop-playing = Reproduciendo
media-pop-shuffle-on = Aleatorio: activado
media-pop-shuffle-off = Aleatorio: desactivado
media-pop-previous = Anterior
media-pop-next = Siguiente
media-pop-pause = Pausar
media-pop-play = Reproducir
media-pop-position = Posición
media-pop-player-volume = Volumen del reproductor
media-pop-open-app = Abrir { $app }
media-pop-show-player = Mostrar { $player }
media-pop-position-of = { $at } de { $length }

## Media players

mpris-repeat-off = Repetir: desactivado
mpris-repeat-all = Repetir: todo
mpris-repeat-this-track = Repetir: esta pista

## Notifications

notes-edit-image-2 = Editar imagen
notes-another-notification-service-is-running-mako-dun = hay otro servicio de notificaciones en marcha (mako, dunst u otro shell), así que Rivet Shell le deja las notificaciones

## The notifications pop-up

notes-pop-other = Otras
notes-pop-notifications = Notificaciones
notes-pop-do-not-disturb-is-on-new-ones-wait-here = No molestar está activado · las nuevas esperan aquí
notes-pop-nothing-new = Nada nuevo
notes-pop-1-notification = 1 notificación
notes-pop-clear-all = Borrar todo
notes-pop-clear-app = Borrar { $app }
notes-pop-turn-off-do-not-disturb = Desactivar No molestar
notes-pop-do-not-disturb-is-on-notifications-skip-the-card = No molestar está activado: las notificaciones no muestran tarjeta y esperan aquí
notes-pop-youre-all-caught-up = Estás al día
notes-pop-clear = Borrar
notes-pop-remove = Quitar
notes-pop-notifications-n = { $count } notificaciones

## Panels

panels-spacer = Separador
panels-start = Inicio
panels-center = Centro
panels-end = Final
panels-top = Arriba
panels-middle = Centro
panels-bottom = Abajo
panels-compact = Compacto
panels-normal = Normal
panels-large = Grande
panels-sub-panel = Subpanel
panels-left = Izquierda
panels-right = Derecha
panels-bar = Barra
panels-line = Línea
panels-arrow = Flecha
panels-dots = Puntos
panels-plugin-id = { $id } (plugin)
panels-unknown-id = { $id } (desconocido)

## Places and the trash

places-pop-downloads = Descargas
places-pop-nothing-downloaded-yet = Aún no has descargado nada
places-pop-this-account-has-no-downloads-folder = Esta cuenta no tiene carpeta de Descargas
places-pop-open-downloads = Abrir Descargas
places-pop-empty-the-trash = ¿Vaciar la Papelera?
places-pop-keep-them = Conservarlos
places-pop-empty-trash = Vaciar la Papelera
places-pop-trash-is-empty = La Papelera está vacía
places-pop-trash-1-item = Papelera · 1 elemento
places-pop-trash-items = Papelera · { $count ->
        [one] 1 elemento
       *[other] { $count } elementos
    }
places-pop-open = Abrir
places-pop-empty-trash-2 = Vaciar la Papelera…
places-pop-items-deleted-for-good = { $count ->
        [one] El elemento que contiene se eliminará definitivamente.
       *[other] Los { $count } elementos que contiene se eliminarán definitivamente.
    }
places-pop-now = ahora
places-pop-minutes-short = { $minutes } min
places-pop-hours-short = { $hours } h
places-pop-day-month = { $day } { $month }

## Installing plugins

plugin-store-the-plugin-didnt-install = el plugin no se instaló
plugin-store-its-plugin-conf-doesnt-say-which-program-to-run = Su plugin.conf no dice qué programa ejecutar, así que no se puede instalar.
plugin-store-weather = El tiempo
plugin-store-todays-forecast-on-the-panel-and-the-week-in-its = El pronóstico de hoy en el panel y el de la semana en su menú.
plugin-store-pomodoro = Pomodoro
plugin-store-a-work-timer-on-the-panel-that-tells-you-when-to = Un temporizador de trabajo en el panel que te avisa cuándo tomar un descanso.
plugin-store-already-here = { $name } ya está aquí con ese nombre ({ $folder }), así que este nunca se ejecutaría.
plugin-disk-name = Espacio en disco
plugin-disk-description = Espacio libre en tu disco; haz clic para ver todos los discos y abrir uno

## Plugins

## Administrator rights

polkit-couldnt-tell-which-login-session-this-is = no se pudo saber qué sesión de inicio es esta
polkit-that-password-wasnt-right-try-again = Esa contraseña no es correcta. Inténtalo de nuevo.
polkit-couldnt-check-the-password-try-again = No se pudo comprobar la contraseña. Inténtalo de nuevo.
polkit-polkits-helper-program-isnt-installed = el programa auxiliar de polkit no está instalado
polkit-no-way-to-answer-the-helper = no hay forma de responder al programa auxiliar
polkit-no-way-to-hear-the-helper = no hay forma de escuchar al programa auxiliar
polkit-authentication-is-required-to-install-software = Se necesita autenticación para instalar software
polkit-password = Contraseña

## The power menu

power-ui-click-again = Haz clic otra vez
power-ui-click-again-to = ¿{ $action }? Haz clic otra vez
power-ui-power = Energía
power-ui-lock = Bloquear
power-ui-suspend = Suspender
power-ui-log-out = Cerrar sesión
power-ui-restart = Reiniciar
power-ui-shut-down = Apagar
power-ui-up-hours = Encendido { $hours } h { $minutes } min
power-ui-lock-hint = Tus aplicaciones siguen abiertas tras tu contraseña.
power-ui-suspend-hint = El equipo duerme hasta que lo despiertes.
power-ui-log-out-hint = Cierra tus aplicaciones y tu sesión.
power-ui-restart-hint = Cierra tus aplicaciones y vuelve a encender el equipo.
power-ui-shut-down-hint = Cierra tus aplicaciones y apaga el equipo.

## The power dialog

power-dialog-question = ¿Qué quieres que haga el equipo?
power-dialog-turn-off = Apagar el equipo
power-dialog-shutting-down-in =
    { $seconds ->
        [one] Se apagará en { $seconds } segundo
       *[other] Se apagará en { $seconds } segundos
    }
power-dialog-restarting-in =
    { $seconds ->
        [one] Se reiniciará en { $seconds } segundo
       *[other] Se reiniciará en { $seconds } segundos
    }
power-dialog-unsaved = Puede perderse el trabajo sin guardar de las aplicaciones abiertas.
power-dialog-cancel = Cancelar
power-dialog-shut-down-now = Apagar ahora
power-dialog-restart-now = Reiniciar ahora
power-dialog-key-lock = B
power-dialog-key-suspend = S
power-dialog-key-log-out = C
power-dialog-key-restart = R
power-dialog-key-shut-down = A

## Profiles

profile-this-isnt-a-rivet-shell-profile = Esto no es un archivo de configuración de Rivet Shell.
profile-this-profile-is-from-a-newer-rivet-shell-update = Esta configuración es de un Rivet Shell más reciente. Actualiza Rivet Shell para usarla.
profile-this-profiles-settings-are-too-long = Los ajustes de esta configuración son demasiado largos.
profile-this-file-is-too-big-to-be-a-rivet-shell-profile = Este archivo es demasiado grande para ser una configuración de Rivet Shell.
profile-couldnt-open-the-file = No se pudo abrir el archivo: { $why }
profile-couldnt-save = No se pudo guardar la configuración: { $why }
profile-couldnt-save-pictures = No se pudieron guardar las imágenes de la configuración: { $why }
profile-couldnt-keep-a-copy = No se pudo guardar ahora una copia de tu configuración, así que no cambió nada: { $why }
profile-this-computer = Este equipo

## Quick settings

quick-off = Desactivado
quick-on-wired-in-use = Activado · usando cable
quick-on = Activado
quick-wi-fi = Wi-Fi
quick-night-light = Luz nocturna
quick-night-light-other = { $program } en ejecución
quick-night-light-cant = No en esta pantalla
quick-do-not-disturb = No molestar
quick-keep-awake = Mantener activo
quick-screen-stays-on = La pantalla sigue encendida
quick-power-saver = Ahorro de energía
quick-performance = Rendimiento
quick-balanced = Equilibrado
quick-power-mode = Modo de energía
quick-microphone = Micrófono
quick-muted = Silenciado
quick-floating-windows = Ventanas flotantes
quick-on-for-this-workspace = Activado en este espacio de trabajo
quick-dark-style = Estilo oscuro
quick-sound-and-display = Sonido y pantalla
quick-toggles = Interruptores
quick-now-playing = Reproduciendo ahora
quick-volume = Volumen
quick-brightness = Brillo
quick-level = Nivel
quick-lock-suspend-restart-shut-down = Bloquear, suspender, reiniciar, apagar
quick-settings = Ajustes
quick-unmute = Activar el sonido
quick-mute = Silenciar
quick-networks = Redes
quick-devices = Dispositivos
quick-vpn-settings = Ajustes de VPN
quick-playing = Reproduciendo
quick-previous = Anterior
quick-pause = Pausar
quick-play = Reproducir
quick-next = Siguiente
quick-up-days = Encendido { $days } d { $hours } h
quick-up-hours = Encendido { $hours } h { $minutes } min
quick-back = Atrás
quick-outputs = Salidas de sonido
quick-command-hint = Escribe un ajuste: wifi off, vol 30, dark
quick-command-turn-on = Activar { $what }
quick-command-turn-off = Desactivar { $what }
quick-command-volume = Poner el volumen al { $level } %
quick-command-brightness = Poner el brillo al { $level } %
quick-command-nothing = Nada coincide con «{ $query }»

## Wi-Fi and Bluetooth radios

radio-it-didnt-work = no funcionó
radio-wrong-password = No se pudo conectar a { $name }: ¿contraseña incorrecta?
radio-couldnt-join = No se pudo conectar a { $name }: { $why }
radio-couldnt-connect = No se pudo conectar: { $why }
radio-couldnt-pair = No se pudo vincular: { $why }
bt-pairing-was-turned-down = se rechazó la vinculación
bt-the-code-didnt-match = el código no coincidía
bt-the-device-didnt-answer = el dispositivo no respondió
bt-the-device-is-no-longer-in-range = el dispositivo ya no está al alcance
bt-the-device-didnt-take-the-file = El dispositivo no aceptó el archivo: { $why }
bt-the-file-wasnt-sent = El archivo no se envió
bt-sound-music = Música
bt-sound-calls = Llamadas, con su micrófono
bt-sound-le-audio = LE Audio
bt-sound-off = Desactivado
net-couldnt-start-the-hotspot = No se pudo iniciar el punto de acceso: { $why }
net-install-networkmanager-openvpn-to-import-ovpn-files = Instala networkmanager-openvpn para importar archivos de OpenVPN.
net-manual-needs-an-address = Escribe una dirección para usar Manual.
net-that-address-doesnt-look-right = Una dirección se parece a 192.168.1.24/24 o fd00::24/64.
net-that-gateway-doesnt-look-right = La puerta de enlace es una sola dirección, como 192.168.1.1.
net-that-dns-server-doesnt-look-right = Los servidores DNS son direcciones separadas por comas, como 1.1.1.1, 9.9.9.9.
net-this-connection-isnt-saved = Esta conexión no está guardada en este equipo
net-this-network-cant-be-shared-as-a-code = No se pudo leer la contraseña de la red, así que no hay código que mostrar
net-vpn-files-end-in-conf-or-ovpn = Elige un archivo .conf de WireGuard o .ovpn de OpenVPN

## Sample words in screenshots

shot-wireless-mouse = Ratón inalámbrico
shot-headphones = Auriculares
shot-last-7-days = Últimos 7 días
shot-sessions = Sesiones
shot-messages = Mensajes
shot-tool-calls = Llamadas a herramientas
shot-tokens = Tokens
shot-active = Activo
shot-cost = Coste
shot-home = Casa
shot-home-5g = Casa 5G
shot-corner-caf = Café de la esquina
shot-neighbours = Vecinos
shot-library-guest = Biblioteca invitados
shot-wired-connection-1 = Conexión cableada 1
shot-keyboard = Teclado
shot-speaker-in-the-kitchen = Altavoz de la cocina
shot-lighthouse-keeping-explained = El oficio de farero, explicado
shot-copy-finished = Copia terminada
shot-42-files-copied-to-backups = 42 archivos copiados a Copias de seguridad
shot-open-folder = Abrir carpeta
shot-calendar = Calendario
shot-team-check-in-in-10-minutes = Reunión del equipo en 10 minutos
shot-updates = Actualizaciones
shot-updates-are-ready = Las actualizaciones están listas
shot-restart-when-it-suits-you-to-finish-installing-t = Reinicia cuando te venga bien para terminar de instalarlas.
shot-screenshot-saved = Captura de pantalla guardada
shot-shortcuts = Atajos
shot-couldnt-reach-the-weather-service = No se pudo contactar con el servicio meteorológico.
shot-standup = Reunión diaria
shot-lunch-with-sam = Comida con Sam
shot-design-review = Revisión de diseño
shot-gym = Gimnasio
shot-release-planning = Planificación de la versión
shot-bins-out = Sacar la basura
shot-dentist = Dentista
shot-trip-to-the-coast = Viaje a la costa
shot-mums-birthday = Cumpleaños de mamá
shot-open-the-start-page = Abrir la página de inicio
shot-groups = Grupos
shot-daily = Diario
shot-mail = Correo
shot-news = Noticias
shot-work = Trabajo
shot-tickets = Incidencias
shot-docs = Documentación
shot-staging = Pruebas
shot-analytics = Analítica
shot-projects = Proyectos
shot-crates = Crates
shot-bookmarks = Marcadores
shot-bookmarks-9-links = Marcadores: 9 enlaces
shot-notes = Notas
shot-3-open-todos = 3 tareas pendientes
shot-reply-to-sam = Responder a Sam
shot-today = Hoy
shot-ship-the-shell = Publicar el shell
shot-new-note = Nota nueva
shot-2-connections = 2 conexiones
shot-photos = Fotos
shot-edit = Editar
shot-3-recent-folders = 3 carpetas recientes
shot-disk-space = Espacio en disco
shot-212-gb-free-of-476-gb = 212 GB libres de 476 GB
shot-410-mb-free-of-1-gb = 410 MB libres de 1 GB

## Softcore

softcore-no-settings-in-the-description = no hay ajustes en la descripción

## Softcore's workspaces

softcore-live-columns = Columnas
softcore-live-rows = Filas
softcore-live-floating = Flotante
softcore-live-no-display-has-the-focus = Ninguna pantalla tiene el foco.
softcore-live-the-focused-display-wasnt-found = No se encontró la pantalla con el foco.

## The Softcore pop-up

softcore-pop-gaps-between-windows = Espacio entre ventanas
softcore-pop-display = Pantalla
softcore-pop-set-this-display-up-on-the-displays-page-first = Configura primero esta pantalla en la página Pantallas.
softcore-pop-scale = Escala
softcore-pop-smaller = Más pequeña
softcore-pop-larger = Más grande
softcore-pop-resolution = Resolución
softcore-pop-higher = Mayor
softcore-pop-lower = Menor
softcore-pop-refresh-rate = Frecuencia de actualización
softcore-pop-faster = Más rápida
softcore-pop-slower = Más lenta
softcore-pop-go-back = Volver atrás
softcore-pop-keep = Conservar
softcore-pop-reading = Leyendo…
softcore-pop-layout-of-this-workspace = Disposición de este espacio de trabajo
softcore-pop-back-to-the-displays-layout = Volver a la disposición de la pantalla
softcore-pop-back-to-px = Volver a { $px } px
softcore-pop-title-bars = Barras de título
softcore-pop-display-settings = Ajustes de pantalla…
softcore-pop-displays = Pantallas
softcore-pop-off = Desactivado
softcore-pop-floating-windows = Ventanas flotantes
softcore-pop-all-windows = Todas las ventanas
softcore-pop-goes-back-in = Se revierte en { $seconds } s
softcore-pop-workspace-on = Espacio de trabajo { $name } en { $display }
softcore-pop-workspace = Espacio de trabajo { $name }
softcore-pop-softcore-settings = Ajustes de Softcore…
softcore-program-couldnt-be-run = No se pudo ejecutar el programa de Softcore ({ $e })

## The sound pop-up

sound-pop-volume = Volumen
sound-pop-mute = Silenciar
sound-pop-mute-the-microphone = Silenciar el micrófono
sound-pop-unmute = Activar el sonido
sound-pop-muted = Silenciado
sound-pop-in-use = En uso
sound-pop-use-this-microphone = Usar este micrófono
sound-pop-play-sound-here = Reproducir el sonido aquí
sound-pop-no-output = Sin salida
sound-pop-sound = Sonido
sound-pop-sound-settings = Ajustes de sonido
sound-pop-reading = Leyendo…
sound-pop-no-sound-devices = No hay dispositivos de sonido
sound-pop-output = Salida
sound-pop-input = Entrada
sound-pop-apps = Apps
sound-pop-plays-on = Suena en { $device }
sound-pop-plays-on-move = Suena en { $device } · clic para pasarlo a { $next }
sound-pop-muted-device = { $device } · silenciado

## Panel styles

style-surface = Superficie
style-primary = Primario
style-secondary = Secundario
style-tertiary = Terciario
style-primary-container = Contenedor primario
style-secondary-container = Contenedor secundario
style-tertiary-container = Contenedor terciario
style-surface-low = Superficie baja
style-surface-high = Superficie alta
style-surface-highest = Superficie más alta
style-error = Error
style-outline = Contorno

## The session

sys-your-compositor = tu compositor

## The system tray

tray-status = Estado
tray-chat = Chat
tray-sync = Sincronizar
tray-games = Juegos
tray-open-chat = Abrir chat
tray-start-with-the-computer = Iniciar con el equipo
tray-online = Conectado
tray-away = Ausente
tray-check-for-updates = Buscar actualizaciones
tray-quit = Salir

## Tray menus

tray-ui-no-menu = Sin menú
tray-ui-open-folder = Abrir carpeta
tray-ui-back = Atrás

## Shared pieces: dates, calendars, lists

ui-join = Unirse
ui-join-meeting = Unirse a la reunión
ui-join-service = Unirse en { $service }
ui-downloads = Descargas
ui-trash = Papelera
ui-back = Atrás
ui-nothing-to-show = Nada que mostrar
ui-close = Cerrar
ui-back-to-this-month = Volver a este mes
ui-today = Hoy
ui-nothing-on-this-day = Nada este día
ui-all-day = Todo el día
ui-open = Abrir
ui-move-left = Mover a la izquierda
ui-move-right = Mover a la derecha
ui-unpin-from-dock = Desfijar del dock
ui-pin-to-dock = Fijar en el dock
# The panel clock's weekday, month and day: a strftime pattern, keep the % codes.
clock-weekday-month-day = %a %-d %b
clock-weekday-day-month = %A, %-d de %B
ui-now = ahora
ui-minutes-short = { $minutes } min
ui-hours-short = { $hours } h
ui-weekday-month-day = { $weekday }, { $day } de { $month }
ui-weekday-day-month = { $weekday } { $day } de { $month }
ui-month-year = { $month } de { $year }
ui-weekday-letters = { $day ->
        [1] Lu
        [2] Ma
        [3] Mi
        [4] Ju
        [5] Vi
        [6] Sá
       *[7] Do
    }
ui-more = { $count } más

## Power modes

upower-under-a-minute = menos de un minuto
upower-minutes = { $minutes } min
upower-hours = { $hours } h
upower-hours-minutes = { $hours } h { $minutes } min

## Your picture

user-the-picture-is-empty = la imagen está vacía

## VPNs

vpn-it-didnt-work = no funcionó
vpn-not-signed-in = Sin iniciar sesión
vpn-connected = Conectada
vpn-waiting-to-be-let-in-by-the-networks-owner = Esperando a que el propietario de la red te deje entrar
vpn-no-network-has-this-id = Ninguna red tiene este ID
vpn-connecting = Conectando…
vpn-this-users-home-folder-isnt-known = no se conoce la carpeta personal de este usuario
vpn-the-home-folders-name-has-a-quote-in-it = el nombre de la carpeta personal contiene comillas
vpn-pkexec-isnt-installed = pkexec no está instalado
vpn-the-password-wasnt-given = no se dio la contraseña
vpn-no-such-vpn = no existe esa VPN
vpn-office = Oficina
vpn-travel = Viajes
vpn-connected-example-com-100-64-0-12 = Conectada · example.com · 100.64.0.12
vpn-connected-10-147-20-5 = Conectada · 10.147.20.5
vpn-connected-by-another = Conectada · { $label } · activada por otro programa
vpn-connected-label = Conectada · { $label }
vpn-tailscale-needs-your-permission-first = Tailscale necesita antes tu permiso

## Wallpaper

wall-matugen-isnt-installed = matugen no está instalado
wall-matugen-failed = matugen falló

## The wallpaper picker

wall-pick-folder = Carpeta
wall-pick-open = Abrir
wall-pick-open-the-folder-in-the-file-manager = Abrir la carpeta en el gestor de archivos
wall-pick-choose = Elegir…
wall-pick-pick-the-folder-with-the-file-picker = Elegir la carpeta con el selector de archivos
wall-pick-wallpaper-folder = Carpeta de fondos de pantalla
wall-pick-a-folder-used-before = Una carpeta usada antes
wall-pick-a-usual-place-for-wallpapers = Un lugar habitual para fondos de pantalla
wall-pick-this-folder-doesnt-exist = Esta carpeta no existe.
wall-pick-looking-for-pictures = Buscando imágenes…
wall-pick-no-jpeg-png-or-webp-pictures-here-or-in-its-subf = No hay imágenes JPEG, PNG ni WebP aquí ni en sus subcarpetas de primer nivel.
wall-pick-find-by-name = Buscar por nombre…
wall-pick-pictures = { $count ->
        [one] 1 imagen
       *[other] { $count } imágenes
    }
wall-pick-pictures-inside = { $count ->
        [one] 1 imagen
       *[other] { $count } imágenes
    }, algunas dentro de { $folders ->
        [one] una carpeta
       *[other] { $folders } carpetas
    }

## Weather

weather-clear = Despejado
weather-mostly-clear = Mayormente despejado
weather-partly-cloudy = Parcialmente nublado
weather-overcast = Cubierto
weather-fog = Niebla
weather-drizzle = Llovizna
weather-freezing-drizzle = Llovizna helada
weather-light-rain = Lluvia ligera
weather-rain = Lluvia
weather-heavy-rain = Lluvia intensa
weather-freezing-rain = Lluvia helada
weather-light-snow = Nevada ligera
weather-snow = Nieve
weather-heavy-snow = Nevada intensa
weather-snow-grains = Cinarra
weather-showers = Chubascos
weather-heavy-showers = Chubascos fuertes
weather-snow-showers = Chubascos de nieve
weather-thunderstorm = Tormenta
weather-thunderstorm-with-hail = Tormenta con granizo
weather-cloudy = Nublado
weather-today = Hoy
weather-choose-a-place-in-settings = Elige un lugar en Ajustes.
weather-reading-the-weather = Consultando el tiempo…
weather-install-curl-to-look-up-places = Instala curl para buscar lugares.
weather-couldnt-reach-the-weather-service-check-the-conn = No se pudo contactar con el servicio meteorológico. Revisa la conexión y vuelve a intentarlo.
weather-couldnt-reach-the-weather-service = No se pudo contactar con el servicio meteorológico.
weather-install-curl-to-read-the-weather = Instala curl para consultar el tiempo.

## The weather pop-up

weather-ui-now = Ahora
weather-ui-weather = El tiempo
weather-ui-no-place-chosen = Ningún lugar elegido
weather-ui-refresh-now = Actualizar ahora
weather-ui-weather-from-open-meteo = Datos del tiempo de Open-Meteo
weather-ui-feels-like = Sensación de { $temp }
weather-ui-wind = Viento { $speed }
weather-ui-humidity = Humedad { $percent } %
weather-ui-couldnt-update = No se pudo actualizar · última consulta { $ago }
weather-ui-read-ago = Consultado { $ago } · Open-Meteo
weather-ui-rain = Lluvia { $percent } %

## Starting up

wl-desktop = Escritorio
wl-panel = Panel
wl-dock = Dock
wl-pop-up = Ventana emergente
wl-notifications = Notificaciones
wl-level = Nivel
wl-screen-dimming = Atenuación de pantalla
wl-screen-corner = Esquina de pantalla

## Settings

settings-system-user = Perfil
settings-online-accounts = Cuentas en línea
settings-import-export = Importar / Exportar
settings-wallpaper = Fondo de pantalla
settings-appearance = Apariencia
settings-appearance-style-and-colors = Estilo y colores
settings-appearance-windows = Ventanas
settings-applications = Colores de apps
settings-network = Red
settings-sound = Sonido
settings-panels = Paneles
settings-dock = Dock
settings-widgets = Widgets
settings-launcher = Lanzador
settings-notifications = Notificaciones
settings-clipboard = Portapapeles
settings-default-apps = Apps predeterminadas
settings-displays = Pantallas
settings-idle-lock = Inactividad y bloqueo
settings-plugins = Plugins
settings-about = Acerca de
settings-about-docs = Documentación
settings-about-report-a-problem = Informar de un problema
set-shortcuts-softcore-has-these-keys = Estas son las teclas de Softcore. Cámbialas aquí.
set-shortcuts-change = Cambiar
set-shortcuts-press-the-new-keys = Pulsa las teclas nuevas
set-shortcuts-with-key = Con { $key }
set-shortcuts-hold-a-key-with-it = Mantén { $key }, Ctrl o Alt mientras pulsas la tecla.
set-shortcuts-no-keys = Sin teclas
set-shortcuts-keys-already-do = { $keys } ya se usa para: { $what }
set-shortcuts-use-them-here = Usarlas aquí
set-shortcuts-keyboard-key = Tecla del teclado
settings-shortcuts = Atajos
settings-simple = Sencillo
settings-advanced = Avanzado
settings-simple-folds-fine-controls-into-presets-advanced = Sencillo agrupa los controles finos en opciones predefinidas. Avanzado muestra todos los controles.
settings-all-settings = Todos los ajustes
settings-search-settings = Buscar ajustes
settings-pictures-and-drawings = Imágenes y dibujos
settings-launcher-icon = Icono del lanzador
settings-a-new-picture = Una imagen nueva
settings-speed = Velocidad
settings-takes = Duración
settings-the-new-picture-replaces-the-old-at-once = La imagen nueva sustituye a la anterior al instante.
settings-the-new-picture-fades-in-over-the-old = La imagen nueva aparece gradualmente sobre la anterior.
settings-a-soft-edge-sweeps-across-left-to-right = Un borde suave la recorre de izquierda a derecha.
settings-the-new-picture-comes-in-from-the-right-pushing = La imagen nueva entra por la derecha y empuja fuera a la anterior.
settings-the-new-picture-opens-from-the-middle-in-a-circl = La imagen nueva se abre desde el centro en un círculo.
settings-style = Estilo
settings-retro = Retro
settings-glass-draws-the-shell-and-every-rivet-app-on-see = Cristal dibuja el shell y las apps de Rivetsoft sobre superficies transparentes, con lo que hay detrás desenfocado.
settings-warm-beige-with-beveled-buttons-and-title-bars = Beige cálido con botones biselados y barras de título que pasan de azul a verde azulado, como los escritorios de finales de los 90.
settings-glass = Cristal
settings-tint = Tinte
settings-reduce-transparency = Reducir la transparencia
settings-glowing-buttons = Botones que brillan
settings-glowing-buttons-about = Los botones principales brillan con tu acento al señalarlos, y Eliminar y Quitar brillan en rojo.
settings-retro-draws-the-shell-and-every-rivet-app-with-q = Retro dibuja el shell y las apps de Rivetsoft con contornos discretos, sombras duras y títulos en etiquetas.
settings-retro-draws-the-shell-and-every-rivet-app-with-i = Retro dibuja el shell y las apps de Rivetsoft con contornos de tinta, sombras duras y títulos en etiquetas.
settings-other-theme-colors = Otros colores del tema
settings-accent-only = Solo acento
settings-some = Algo
settings-a-lot = Mucho
settings-accent = Acento
settings-everything-highlighted = Todo resaltado
settings-everything-else-highlighted = Todo lo demás resaltado
settings-secondary = Secundario
settings-switches-and-quick-settings-that-are-on-the-memo = Interruptores y ajustes rápidos activados, la barra de memoria
settings-switches-and-quick-settings-that-are-on-the-memo-2 = Interruptores y ajustes rápidos activados, la barra de memoria, los controles deslizantes, el elemento seleccionado de una lista
settings-tertiary = Terciario
settings-notifications-the-battery-bar = Notificaciones, la barra de batería
settings-notifications-the-battery-bar-running-app-dots-n = Notificaciones, la barra de batería, los puntos de apps abiertas, Reproduciendo ahora
settings-not-used = Sin usar
settings-not-on-a-panel = { $item } no está en ningún panel. Añádelo con «Añadir elemento» para cambiar cómo se muestra.
settings-not-installed = { $name } (no instalado)
settings-install-in-rivet-manager = Instalar en Rivet Manager
settings-update-rivets-colors = Actualizar los colores de Rivet
settings-updates-rivets-colors-in-matugen-and-recolors-th = Actualiza los colores de Rivet en matugen y vuelve a colorear el escritorio ahora
settings-template-updated-remaking-the-colors-now = Plantilla actualizada. Rehaciendo los colores ahora.
settings-template-updated-the-colors-change-the-next-time = Plantilla actualizada. Los colores cambiarán la próxima vez que se ejecute matugen.
settings-this-theme-has-no-secondary-or-tertiary-color-so = Este tema no tiene color secundario ni terciario, así que Rivet los crea a partir del acento.
settings-font = Fuente
settings-text-size = Tamaño del texto
settings-like-the-desktop = Como el escritorio
settings-like-the-desktop-name = Como el escritorio ({ $name })
settings-small = Pequeño
settings-medium = Mediano
settings-large = Grande
settings-keep-a-history-of-what-you-copy = Guardar un historial de lo que copias
settings-turning-this-off-forgets-every-copy-pinned-ones = Al desactivarlo se olvida todo lo copiado, también lo fijado.
settings-copies-to-keep = Copias que guardar
settings-pinned-copies-dont-count-toward-this = Las copias fijadas no cuentan.
settings-keep-the-history-after-a-restart = Conservar el historial tras reiniciar
settings-its-saved-on-this-computer-readable-only-by-your = Se guarda en este equipo y solo tu cuenta puede leerlo.
settings-add-the-clipboard-item-on-the-panels-page-or-typ = Añade el elemento Portapapeles en la página Paneles, o escribe @clip en el lanzador.
settings-after-a-screenshot = Después de una captura de pantalla
settings-show-a-notification = Mostrar una notificación
settings-this-works-while-the-shell-shows-apps-notificati = Funciona mientras el shell muestre las notificaciones de las apps.
settings-install-rivet-snip-to-edit-screenshots = Instala Rivet Snip para editar capturas de pantalla.
settings-the-notification-goes-to-the-history-in-quick-se = La notificación pasa al historial de los ajustes rápidos.
settings-show-apps-notifications = Mostrar las notificaciones de las apps
settings-past-notifications-stay-in-quick-settings = Las notificaciones anteriores quedan en los ajustes rápidos.
settings-where = Dónde
settings-by-the-panel = Junto al panel
settings-top-left = Arriba a la izquierda
settings-top-right = Arriba a la derecha
settings-bottom-left = Abajo a la izquierda
settings-bottom-right = Abajo a la derecha
settings-width = Ancho
settings-narrow = Estrecho
settings-wide = Ancho
settings-stays = Permanece
settings-stays-for = Permanece durante
settings-at-most = Como máximo
settings-on-screen = en pantalla
settings-apps-that-ask-for-their-own-time-keep-it-and-urg = Las apps que piden su propio tiempo lo conservan, y las urgentes permanecen hasta que las cierras.
settings-show-volume-and-brightness-as-they-change = Mostrar el volumen y el brillo al cambiar
settings-show-caps-lock-and-num-lock-turning-on-and-off = Mostrar cuándo se activan y desactivan Bloq Mayús y Bloq Num
settings-top = Arriba
settings-middle = Centro
settings-bottom = Abajo
settings-size = Tamaño
settings-bar-color = Color de la barra
settings-like-sliders = Como los controles deslizantes
settings-primary = Primario
settings-warmth = Calidez
settings-turn-night-light-on-in-quick-settings = Activa Luz nocturna en los ajustes rápidos.
settings-bind-these-in-your-compositors-settings = Asígnalos en los ajustes de tu compositor.
settings-the-launcher = El lanzador
settings-quick-settings = Ajustes rápidos
settings-volume = Volumen
settings-brightness = Brillo
settings-music-and-video = Música y vídeo
settings-do-not-disturb = No molestar
settings-the-clipboard-history = El historial del portapapeles
settings-another-wallpaper = Otro fondo de pantalla
settings-volume-up = Subir el volumen
settings-volume-down = Bajar el volumen
settings-mute = Silenciar el sonido
settings-brightness-up = Subir el brillo
settings-brightness-down = Bajar el brillo
settings-play-pause = Reproducir o pausar
settings-next-track = Pista siguiente
settings-previous-track = Pista anterior
settings-random-wallpaper = Fondo al azar
settings-next-wallpaper = Fondo siguiente
settings-previous-wallpaper = Fondo anterior
settings-the-power-menu = El menú de energía
settings-lock-the-screen = Bloquear la pantalla
settings-show-the-dock = Mostrar el dock
settings-icon-size = Tamaño de los iconos
settings-pt = pt
settings-hide = Ocultar
settings-never = Nunca
settings-auto-hide = Ocultar automáticamente
settings-smart-hide = Ocultación inteligente
settings-the-dock-slides-away-until-you-move-the-pointer = El dock se oculta hasta que llevas el puntero al borde inferior.
settings-the-dock-shows-on-an-empty-workspace-and-slides = El dock se muestra en un espacio de trabajo vacío y se oculta cuando se abre una ventana.
settings-smart-hide-needs-niri-hyprland-or-mango-here-it = La ocultación inteligente necesita niri, Hyprland o mango; aquí funciona como Ocultar automáticamente.
settings-keep-windows-clear-of-the-dock = Mantener las ventanas fuera del dock
settings-a-dot-under-apps-with-windows-open = Un punto bajo las apps con ventanas abiertas
settings-show-open-apps-that-arent-pinned = Mostrar las apps abiertas que no están fijadas
settings-downloads-and-trash-at-the-end = Descargas y Papelera al final
settings-unpin = Desfijar
settings-move-right = Mover a la derecha
settings-move-right-2 = Mover a la derecha
settings-move-left = Mover a la izquierda
settings-move-left-2 = Mover a la izquierda
settings-find-an-app-to-pin = Busca una app para fijar…
settings-pin = Fijar…
settings-pin-an-app = Fijar una app
settings-none-yet = Ninguna todavía
settings-side = Lado
settings-left = Izquierda
settings-right = Derecha
settings-editing-shows-the-desktop-over-your-windows-drag = Al editar, el escritorio se muestra sobre tus ventanas. Arrastra un widget para moverlo y su esquina para cambiar su tamaño.
settings-edit-widgets = Editar widgets
settings-reset-positions = Restablecer posiciones
settings-puts-the-widgets-back-at-their-own-sizes-on-the = Devuelve los widgets a su tamaño original, en el lado elegido arriba
settings-a-screen-of-widgets-that-opens-over-your-windows = Una pantalla de widgets que se abre sobre tus ventanas: apps, el calendario, lo que suena y más.
settings-open-from-a-corner = Abrir desde una esquina
settings-off = Desactivado
settings-edit-the-hud = Editar el HUD
settings-edit-image-opens-in = Editar imagen, en la notificación, abre la imagen en { $name }.
settings-reset-the-hud = Restablecer el HUD
settings-puts-back-the-widgets-a-new-setup-has-where-it-h = Vuelve a poner los widgets de una configuración nueva, donde los tiene
settings-to-open-it-with-a-key-bind-this-in-your-composit = Para abrirlo con una tecla, asígnalo en los ajustes de tu compositor.
settings-open-the-hud = Abrir el HUD
settings-open-in = Abrir en { $name }
settings-the-weather-widget-has-no-place-yet = El widget del tiempo aún no tiene lugar.
settings-weather-place-and-units = Lugar y unidades del tiempo
settings-a-panel-dock-widgets-and-wallpaper-for-wayland-d = Un panel, un dock, widgets y fondo de pantalla para escritorios Wayland.
settings-couldnt-save-the-style = No se pudo guardar el estilo: { $e }
# The Cursor card on Appearance: the choice that gives the cursors of the style chosen above.
settings-cursor-match-style = Según el estilo
# Under a cursor theme that came with the computer rather than with Rivet or a plugin.
settings-cursor-system = Sistema
# The cursor's size, beside a slider in pixels.
settings-cursor-size = Tamaño
settings-matugen-out-of-date = Los colores de Rivet en matugen están desactualizados. Actualízalos para tener la gama completa.
settings-couldnt-update-matugens-template = No se pudo actualizar la plantilla de matugen: { $e }
settings-that-picture-couldnt-be-used = No se pudo usar esa imagen: { $e }
settings-rivet-menu-icon = Icono del menú de Rivet

## Settings: browser colors

set-browser-colors-chromium-chrome-brave-edge-and-helium-can-take-t = Chromium, Chrome, Brave, Edge y Helium pueden tomar el color del tema. No hay ninguno instalado.
set-browser-colors-the-browser-changes-with-the-wallpaper-and-its-m = El navegador cambia con el fondo de pantalla, y su menú dice que lo administra tu organización.
set-browser-colors-allow = Permitir
set-browser-colors-color = Color
set-browser-colors-windows = Ventanas
set-browser-colors-accent = Acento
set-browser-colors-shade = Tono
set-browser-colors-as-it-is = Tal cual
set-browser-colors-darker = Más oscuro
set-browser-colors-the-browser-draws-its-toolbar-a-step-lighter-tha = El navegador dibuja su barra de herramientas un poco más clara que la ventana, así que la barra queda gris oscuro.
set-browser-colors-the-whole-browser-window-takes-the-accent-which = Toda la ventana del navegador toma el acento, que es vivo en la mayoría de los temas.
set-browser-colors-the-browser-takes-the-color-of-the-desktops-wind = El navegador toma el color de las ventanas del escritorio, así que es oscuro cuando ellas lo son, con el acento en sus botones.
set-browser-colors-helium-keeps = Helium conserva el color de las ventanas del escritorio, para que sus pestañas laterales no se vuelvan negras.
set-browser-colors-in-the-themes-color = { $browsers } con el color del tema
set-browser-colors-password-once = Rivet te pide la contraseña una vez, para poder fijar el color del navegador.
set-browser-colors-that-didnt-work = No funcionó: { $why }.
set-browser-colors-percent-darker = { $percent } % más oscuro
set-browser-colors-percent-lighter = { $percent } % más claro

## Settings: Burrow Bubble

set-burrow-page-burrow-bubble-is-a-server-you-host-yourself-pair = Burrow Bubble es un servidor que alojas tú mismo. Vincula este equipo con él para que tus apps de Rivetsoft sean iguales en todos tus dispositivos.
set-burrow-page-save-your-desktop-setup-to-burrow-bubble-then-pu = Guarda la configuración de tu escritorio en Burrow Bubble y descárgala en otro equipo.
set-burrow-page-open-import-export = Abrir Importar / Exportar
set-burrow-page-notes-calendar-bookmarks-edit-and-terminal-sync = Notes, Calendar, Bookmarks, Edit y Terminal se sincronizan una vez instaladas.
set-burrow-page-sync-is-off = La sincronización está desactivada.
set-burrow-page-turn-each-apps-sync-on-or-off-in-its-preferences = Activa o desactiva la sincronización de cada app en sus Preferencias o en Rivet Manager.

## Settings: colors

set-colors-from-the-wallpaper = Del fondo de pantalla
set-colors-a-palette = Una paleta
set-colors-an-accent = Un acento
set-colors-colors-come-from-the-wallpaper-in-the-shell-and = Los colores salen del fondo de pantalla, en el shell y en todas las apps que leen los colores del escritorio.
set-colors-a-ready-made-color-set-for-the-shell-and-every-r = Un conjunto de colores ya hecho para el shell y las apps de Rivetsoft.
set-colors-light-or-dark-an-accent-and-a-surface-color-for = Claro u oscuro, un acento y un color de superficie, para el shell y las apps de Rivetsoft.
set-colors-base = Base
set-colors-card = Tarjeta
set-colors-panel = Panel
set-colors-pop-up = Ventana emergente
set-colors-text = Texto
set-colors-muted = Atenuado
set-colors-primary = Primario
set-colors-secondary = Secundario
set-colors-tertiary = Terciario
set-colors-button = Botón
set-colors-make-colors-with-matugen-when-the-wallpaper-chan = Crear colores con matugen cuando cambie el fondo de pantalla
set-colors-make-colors-from-the-wallpaper = Crear colores a partir del fondo de pantalla
set-colors-the-shell-follows-the-colors-another-theme-tool = El shell sigue los colores que otra herramienta de temas fija para el escritorio.
set-colors-matugen-isnt-installed-so-no-colors-are-made-pic = Instala matugen para crear colores a partir del fondo de pantalla, o elige una paleta.
set-colors-light-or-dark = Claro u oscuro
set-colors-dark = Oscuro
set-colors-light = Claro
set-colors-color-style = Estilo de color
set-colors-scheme = Esquema
set-colors-contrast = Contraste
set-colors-lower-for-softer-colors-higher-for-stronger-ones = Más bajo para colores más suaves, más alto para colores más intensos
set-colors-made-from = Creados a partir de
set-colors-the-shared-picture = La imagen compartida
set-colors-add-rivets-colors-to-matugen = Añadir los colores de Rivet a matugen
set-colors-follow-system = Según el sistema
set-colors-accent = Acento
set-colors-surface = Superficie
set-colors-tint-the-surface-with-the-accent = Teñir la superficie con el acento
set-colors-any-color = Cualquier color
set-colors-from-the-accent = A partir del acento
set-colors-screens-picture = Imagen de { $screen }
set-colors-screen-shows-the-shared-picture = { $screen } (muestra la imagen compartida)
set-colors-rivet-apps = Apps de Rivetsoft
set-colors-rivet-apps-then-change-color = Así las apps de Rivetsoft cambian de color con el fondo de pantalla, como el resto del escritorio
set-colors-couldnt-update-matugens-config = No se pudo actualizar la configuración de matugen: { $e }

## Settings: network and Bluetooth

set-connect-wi-fi = Wi-Fi
set-connect-wi-fi-isnt-available-on-this-computer = El Wi-Fi no está disponible en este equipo.
set-connect-turn-wi-fi-on-to-see-networks = Activa el Wi-Fi para ver redes.
set-connect-no-networks-found = No se encontraron redes.
set-connect-looking-for-networks = Buscando redes…
set-connect-look-again = Buscar de nuevo
set-connect-disconnecting = Desconectando…
set-connect-connected = Conectado
set-connect-connecting = Conectando…
set-connect-not-connected = Sin conexión
set-connect-no-cable-plugged-in = No hay ningún cable conectado
set-connect-ethernet = Ethernet
set-connect-disconnect = Desconectar
set-connect-connect = Conectar
set-connect-saved = Guardada
set-connect-secured = Protegida
set-connect-open = Abierta
set-connect-join = Unirse
set-connect-forget = Olvidar
set-connect-forgets-the-password-so-joining-asks-for-it-agai = Olvida la contraseña, así que al unirte te la volverá a pedir.
set-connect-password = Contraseña
set-connect-cancel = Cancelar
set-connect-no-bluetooth-adapter-was-found-on-this-computer = No se encontró ningún adaptador Bluetooth en este equipo.
set-connect-turn-bluetooth-on-to-see-devices = Activa el Bluetooth para ver dispositivos.
set-connect-none-paired-yet-pair-one-from-the-devices-nearby = Aún no hay ninguno vinculado. Vincula uno de los dispositivos cercanos.
set-connect-looking-for-devices = Buscando dispositivos…
set-connect-none-found-make-the-device-discoverable-then-loo = No se encontró ninguno. Haz visible el dispositivo y vuelve a buscar.
set-connect-looking = Buscando…
set-connect-pairing = Vinculando…
set-connect-pair = Vincular
set-connect-removes-the-pairing-so-the-device-has-to-be-pair = Quita la vinculación, así que habrá que volver a vincular el dispositivo.
set-connect-gbps = { $speed } Gb/s
set-connect-mbps = { $speed } Mb/s
set-connect-ethernet-device = Ethernet ({ $device })
set-net-details = Detalles
set-net-join-by-itself = Conectar automáticamente
set-net-metered = De uso medido
set-net-apps-that-check-hold-back-big-downloads-on-a-metered = Las apps que lo comprueban aplazan las descargas grandes en una conexión de uso medido.
set-net-automatic = Automático
set-net-automatic-dhcp = Automático (DHCP)
set-net-manual = Manual
set-net-off = Desactivado
set-net-yes = Sí
set-net-no = No
set-net-none = Ninguno
set-net-address = Dirección
set-net-gateway = Puerta de enlace
set-net-dns-servers = Servidores DNS
set-net-from-the-network = De la red
set-net-proxy = Proxy
set-net-setup-address = Dirección de configuración
set-net-where-the-proxys-setup-file-is-empty-the-network-s = La dirección del archivo de configuración del proxy. Déjala vacía para usar la de la red.
set-net-apply = Aplicar
set-net-share = Compartir
set-net-close = Cerrar
set-net-shows-a-code-a-phones-camera-reads-to-join = Muestra un código que la cámara de un teléfono lee para unirse.
set-net-code-to-join = Código para unirse a { $name }
set-net-point-a-phones-camera-at-the-code-to-join = Apunta la cámara de un teléfono al código para unirse a { $name }.
set-net-join-another-network = Unirse a otra red
set-net-for-a-network-that-hides-its-name-or-signs-you-in = Para una red que oculta su nombre o te hace iniciar sesión con un nombre de usuario.
set-net-network-name = Nombre de la red
set-net-security = Seguridad
set-net-password-wpa3-only = Contraseña, solo WPA3
set-net-enterprise = Enterprise
set-net-sign-in-with = Iniciar sesión con
set-net-a-certificate-tls = Un certificado (TLS)
set-net-password-sent-as = Contraseña enviada como
set-net-username = Nombre de usuario
set-net-your-certificate = Tu certificado
set-net-your-key = Tu clave
set-net-keys-password = Contraseña de la clave
set-net-networks-certificate = Certificado de la red
set-net-choose-a-file = Elegir un archivo
set-net-without-its-certificate-the-network-isnt-checked-bef = Sin su certificado, la red no se comprueba antes de enviar tu contraseña.
set-net-hotspot = Punto de acceso
set-net-8-characters-or-more = 8 caracteres o más
set-net-shares-this-computers-connection-wi-fi-leaves-its-ow = Comparte la conexión de este equipo. El Wi-Fi deja su propia red mientras el punto de acceso está activado.
set-bt-battery = Batería { $pct } %
set-bt-connect-by-itself = Conectar automáticamente
set-bt-the-device-connects-when-its-on-and-in-range = El dispositivo se conecta sin preguntar cuando está encendido y al alcance.
set-bt-does-name-show-code = ¿{ $name } muestra { $code }?
set-bt-dont-pair = No vincular
set-bt-type-code-on-name-then-press-enter = Escribe { $code } en { $name } y pulsa Intro allí.
set-bt-the-devices-pin = El PIN del dispositivo, a menudo 0000
set-bt-the-code-the-device-shows = El código que muestra el dispositivo
set-bt-sound = Sonido
set-bt-send-a-file = Enviar un archivo
set-bt-install-bluez-obex-to-send-files = Instala bluez-obex (bluez-obexd en algunos sistemas) para enviar archivos.
set-bt-sending = Enviando…
set-bt-sending-pct = Enviando… { $pct } %
set-bt-sent = Enviado.

## Settings: controls

set-controls-reset = Restablecer
set-controls-copy = Copiar

## Settings: default apps

set-default-apps-none-chosen = Ninguna elegida
set-default-apps-every-app-that-opens-links-and-files-follows-the = Todas las apps que abren enlaces y archivos siguen esto, no solo las de Rivet.
set-default-apps-no-app-installed = No hay ninguna app instalada para: { $lower }
set-default-apps-couldnt-change = No se pudo cambiar la app predeterminada para { $lower }: { $e }.

## Settings: screens

set-displays-changes-not-kept-the-screens-are-back-as-they-we = Cambios descartados. Las pantallas vuelven a estar como antes.
set-displays-keep-these-display-settings = ¿Conservar estos ajustes de pantalla?
set-displays-keep-within = Después de aplicar, conserva los cambios antes de { $n } segundos o se desharán.
set-displays-go-back = Volver atrás
set-displays-keep = Conservar
set-displays-kept = Conservados.
set-displays-no-screens-found = No se encontraron pantallas.
set-displays-arrangement = Disposición
set-displays-off = Apagada
set-displays-two-screens-overlap-drag-them-apart-then-apply = Dos pantallas se solapan. Sepáralas arrastrándolas y luego aplica.
set-displays-drag-each-screen-to-where-it-sits-on-your-desk-o = Arrastra cada pantalla a donde está en tu mesa, o muévela con Alt y las flechas.
set-displays-use-this-screen = Usar esta pantalla
set-displays-your-only-active-screen-cant-be-turned-off = Tu única pantalla activa no se puede apagar
set-displays-resolution = Resolución
set-displays-its-own = {"  "}(nativa)
set-displays-refresh-rate = Frecuencia de actualización
set-displays-scale = Escala
set-displays-rotation = Rotación
set-displays-none = Ninguna
set-displays-variable-refresh-rate = Frecuencia de actualización variable
set-displays-matches-the-screen-to-the-apps-frame-rate-freesy = Ajusta la pantalla a los fotogramas por segundo de la app (FreeSync, G-Sync)
set-displays-apply = Aplicar
set-displays-reset = Restablecer
set-displays-discard-unapplied-changes = Descartar los cambios sin aplicar
set-displays-set-them-in = Las pantallas se pueden configurar aquí en niri e Hyprland. Esta sesión usa { $comp }, así que configúralas en los ajustes de { $comp }.
set-displays-goes-back-in = Vuelve atrás en { $n } { $n ->
    [one] segundo
   *[other] segundos
}.
set-displays-screen-n = Pantalla { $n }
set-displays-alt-and-arrows-move-it = Alt y las flechas la mueven
set-displays-looks-like = Se ve como { $w } × { $h }
set-displays-doesnt-include = { $file } aún no incluye { $ours }, así que nada de lo que se configure aquí tendría efecto.
set-displays-add-the-include = Añadir el include a { $file }
set-displays-added-original-saved = Añadido. El original se guardó como { $file }.rivet-backup.
set-displays-adds-one-line = Añade una línea al final de { $file }, después de guardar una copia.
set-displays-leave-the-screens-to = Dejar las pantallas a { $comp }
set-displays-stop-setting-screens-here = Dejar de configurar las pantallas aquí y que { $comp } vuelva a gestionarlas
set-displays-sets-the-screens-again = { $comp } vuelve a configurar las pantallas.
set-displays-hz = { $hz } Hz
set-displays-hdr = HDR
set-displays-show-hdr = Mostrar esta pantalla en HDR
set-displays-hdr-unavailable = HDR no está disponible: { $why }
set-displays-sdr-white = Blanco SDR
set-displays-sdr-white-help = El brillo del blanco, en nits, en las ventanas que no son HDR. Lo habitual es 203.
set-displays-color-profile = Perfil de color
set-displays-color-profiles = Perfiles de color
set-displays-no-profile = Ninguno
set-displays-choose-profile = Elegir un perfil
set-displays-clear-profile = Quitar
set-displays-profile-unused = El perfil no se está usando: { $why }
set-displays-profile-path = No se puede usar un perfil con comillas en la ruta. Cámbiale el nombre.
set-displays-turn-off = Apagar pantallas
set-displays-turn-off-help = Una tecla o el puntero las vuelve a encender.
set-night-schedule = Se activa
set-night-by-hand = A mano
set-night-sunset-to-sunrise = Del atardecer al amanecer
set-night-set-times = Horas fijas
set-night-place = Lugar
set-night-choose-place = Elegir un lugar
set-night-change-place = Cambiar lugar
set-night-from = Desde
set-night-until = Hasta
set-night-other-program = { $program } se está ejecutando, así que la luz nocturna le deja las pantallas.

## Settings: icons

set-icon-pick-icon-theme = Tema de iconos
set-icon-pick-used-for-apps-in-the-dock-launcher-panels-and-tr = Se usa para las apps del dock, el lanzador, los paneles y la bandeja.
set-dynamic-icons-on = Iconos en mosaicos a juego, con tus colores
set-dynamic-icons-hint = Se convierte en el tema de iconos de las apps de Rivetsoft y de las apps GTK y Qt, y cambia con el fondo y el color de acento.
set-dynamic-icons-shape = Forma
set-dynamic-icons-finish = Acabado
set-dynamic-icons-strength = Intensidad
set-dynamic-icons-tile-color = Color del mosaico
set-dynamic-icons-app-icons = Iconos de apps
set-dynamic-icons-folders-and-files = Carpetas y archivos
set-dynamic-icons-match-style = Como el estilo
set-dynamic-icons-squircle = Squircle
set-dynamic-icons-circle = Círculo
set-dynamic-icons-rounded = Redondeado
set-dynamic-icons-square = Cuadrado
set-dynamic-icons-block = Bloque
set-dynamic-icons-flat = Plano
set-dynamic-icons-shaded = Sombreado
set-dynamic-icons-lit-edge = Borde iluminado
set-dynamic-icons-raised = En relieve
set-dynamic-icons-ink = Tinta
set-dynamic-icons-bevel = Biselado
set-dynamic-icons-accent = Acento
set-dynamic-icons-apps-own-color = Color propio de la app
set-dynamic-icons-ring = Anillo
set-dynamic-icons-full-color = A todo color
set-dynamic-icons-tinted = Teñido
set-dynamic-icons-on-tiles = En mosaicos
set-dynamic-icons-in-color = En color

## Settings: Idle & Lock

set-idle-lock-never = Nunca
set-idle-lock-1-minute = 1 minuto
set-idle-lock-1-hour = 1 hora
set-idle-lock-dim-the-screen = Atenuar la pantalla
set-idle-lock-lock = Bloquear
set-idle-lock-turn-the-screens-off = Apagar las pantallas
set-idle-lock-suspend = Suspender
set-idle-lock-nothing-happens-when-idle = No pasa nada en inactividad.
set-idle-lock-let-rivet-shell-handle-idle = Dejar que Rivet Shell gestione la inactividad
set-idle-lock-each-step-counts-from-your-last-key-press-or-mou = Cada paso cuenta desde la última pulsación de tecla o movimiento del ratón. Un vídeo en reproducción y Mantener activo los retrasan.
set-idle-lock-timing = Tiempos
set-idle-lock-not-while-music-or-a-video-plays = No mientras suene música o un vídeo
set-idle-lock-any-player-that-shows-in-now-playing-counts = Cuenta cualquier reproductor que aparezca en Reproduciendo ahora.
set-idle-lock-lock-before-the-computer-sleeps = Bloquear antes de que el equipo se suspenda
set-idle-lock-lock-with = Bloquear con
set-idle-lock-another-program = Otro programa
set-idle-lock-layout = Diseño
set-idle-lock-shows = Muestra
set-idle-lock-wallpaper = Fondo de pantalla
set-idle-lock-message = Mensaje
set-idle-lock-back-at-2 = Vuelvo a las 2
set-idle-lock-these-follow-the-style-chosen-on-the-appearance = Siguen el estilo elegido en la página Apariencia.
set-idle-lock-show-the-date = Mostrar la fecha
set-idle-lock-show-your-picture-and-name = Mostrar tu imagen y tu nombre
set-idle-lock-show-the-battery = Mostrar la batería
set-idle-lock-show-whats-playing = Mostrar lo que suena
set-idle-lock-anyone-at-the-computer-can-pause-or-skip-it-with = Cualquiera frente al equipo puede pausarlo o saltarlo sin desbloquear.
set-idle-lock-show-suspend-restart-and-shut-down-buttons = Mostrar los botones de suspender, reiniciar y apagar
set-idle-lock-blur-the-wallpaper = Desenfocar el fondo de pantalla
set-idle-lock-darken-the-wallpaper = Oscurecer el fondo de pantalla
set-idle-lock-shown-on-the-lock-screen-and-the-login-screen-su = Se muestra en la pantalla de bloqueo y en la de inicio de sesión, por ejemplo a quién llamar si alguien encuentra este equipo.
set-idle-lock-try-it = Probar
set-idle-lock-shows-the-lock-screen-without-locking-anything-p = Muestra la pantalla de bloqueo sin bloquear nada. Pulsa Esc para salir.
set-idle-lock-command = Comando
set-idle-lock-use-a-locker-that-stays-open-until-you-unlock-sw = Usa un bloqueador que siga abierto hasta que desbloquees (swaylock sin -f).
set-idle-lock-ask-for-the-password-when-an-app-needs-administr = Pedir la contraseña cuando una app necesite permisos de administrador
set-idle-lock-if-another-password-prompt-is-already-running-it = Si ya hay otro diálogo de contraseña en marcha, lo pide ese.
set-idle-lock-bind-this-in-your-compositors-settings = Asígnalo en los ajustes de tu compositor.
set-idle-lock-lock-the-screen = Bloquear la pantalla
set-idle-lock-loginctl-lock-session-does-the-same-while-the-sh = loginctl lock-session hace lo mismo mientras el shell está en marcha.
set-idle-lock-also-running = { $d } también está en marcha, así que cada paso ocurriría dos veces. Detén { $d }, o desactiva esto y deja que { $d } gestione la inactividad.
set-idle-lock-seconds = { $n } segundos
set-idle-lock-min-s = { $min } min { $s } s
set-idle-lock-minutes = { $n } minutos
set-idle-lock-hours = { $n } horas
set-idle-lock-at-min = { $n } min
set-idle-lock-at-s = { $n } s
set-idle-lock-step-at = { $step ->
    [dim] se atenúa
    [lock] se bloquea
    [off] apaga la pantalla
   *[suspend] se suspende
} a los { $time }
set-idle-lock-timing-sentence = { $steps }.

## Settings: panel items' options

set-item-opts-the-launchers-symbol = El símbolo del lanzador
set-item-opts-the-rivet-menus-symbol-and-the-items-width = El símbolo del menú de Rivet y el ancho del elemento
set-item-opts-how-the-clock-shows = Cómo se muestra el reloj
set-item-opts-how-the-workspaces-show = Cómo se muestran los espacios de trabajo
set-item-opts-what-the-ai-item-reads-and-shows = Qué lee y muestra el elemento IA
set-item-opts-the-weathers-place-and-units = El lugar y las unidades del tiempo
set-item-opts-how-apps-tray-icons-show = Cómo se muestran los iconos de bandeja de las apps
set-item-opts-what-the-dock-item-shows = Qué muestra el elemento Dock
set-item-opts-what-now-playing-shows-and-does = Qué muestra y hace Reproduciendo ahora
set-item-opts-how-the-volume-shows = Cómo se muestra el volumen
set-item-opts-how-the-brightness-shows = Cómo se muestra el brillo
set-item-opts-how-the-battery-shows = Cómo se muestra la batería
set-item-opts-how-the-power-menu-shows = Cómo se muestra el menú de energía
set-item-opts-the-quick-settings-symbol = El símbolo de los ajustes rápidos
set-item-opts-options = Opciones
set-item-opts-item-options = Opciones del elemento
set-item-opts-icon = Icono
set-item-opts-colored = De color
set-item-opts-solid = Sólido
set-item-opts-highlight = Resaltado
set-item-opts-solid-draws-the-icon-in-the-panels-text-color-hi = Sólido dibuja el icono con el color del texto del panel. Resaltado lo dibuja con el color de acento.
set-item-opts-icons = Iconos
set-item-opts-solid-draws-icons-in-the-panels-text-color-highl = Sólido dibuja los iconos con el color del texto del panel. Resaltado los dibuja con el color de acento.
set-item-opts-shows = Muestra
set-item-opts-show-passive-icons = Mostrar iconos pasivos
set-item-opts-icons-for-apps-with-nothing-to-tell-you-right-no = Iconos de apps que ahora mismo no tienen nada que decirte
set-item-opts-some-older-apps-icons-only-show-if-xembed-sni-pr = Los iconos de algunas apps antiguas solo aparecen si xembed-sni-proxy está instalado.
set-item-opts-open-apps-too = También las apps abiertas
set-item-opts-after-the-pinned-ones = Después de las fijadas
set-item-opts-a-dot-under-open-apps = Un punto bajo las apps abiertas
set-item-opts-shows-the-docks-apps-pinning-or-moving-one-here = Muestra las apps del dock. Fijar o mover una aquí también cambia el dock.
set-item-opts-behavior = Comportamiento
set-item-opts-scroll-to-change-the-volume = Desplazar para cambiar el volumen
set-item-opts-over-the-item-in-steps-of-5 = Sobre el elemento, en pasos del 5 %
set-item-opts-click-to-mute-or-unmute-the-volume-slider-is-in = Haz clic para silenciar o reactivar el sonido. El control de volumen está en los ajustes rápidos.
set-item-opts-scroll-to-change-the-brightness = Desplazar para cambiar el brillo
set-item-opts-over-the-item = Sobre el elemento
set-item-opts-shows-only-on-screens-with-adjustable-brightness = Solo aparece en pantallas con brillo ajustable, como la de un portátil.
set-item-opts-shows-as = Se muestra como  { $text }
set-item-opts-hide-while-charged = Ocultar con la batería cargada
set-item-opts-hidden-when-plugged-in-and-full = Oculto cuando está enchufado y lleno
set-item-opts-turns-red-at-15-when-not-charging = Se pone en rojo al 15 % cuando no está cargando.
set-item-opts-symbol = Símbolo
set-item-opts-panel-item-options = Opciones del elemento del panel
set-item-opts-your-systems-logo-or-the-grid-if-the-icon-theme = El logotipo de tu sistema, o la cuadrícula si el tema de iconos no tiene.
set-item-opts-choose = Elegir…
set-item-opts-icon-name-or-picture = Nombre de icono o imagen
set-item-opts-an-icon-name-such-as-start-here-or-a-picture-it = Un nombre de icono, como start-here, o una imagen. Conserva sus propios colores.
set-item-opts-your-systems-logo-or-the-rivet-if-the-icon-theme = El logotipo de tu sistema, o el remache si el tema de iconos no tiene.
set-item-opts-widest = Máximo ancho
set-item-opts-pt = pt
set-item-opts-menus-that-dont-fit-go-under = Los menús que no caben van bajo ».
set-item-opts-format = Formato
set-item-opts-custom = Personalizado
set-item-opts-clock-format = Formato del reloj
set-item-opts-h-hour-i-m-p-12-hour-m-minute-a-day-b-month-d-da = %H hora  ·  %-I:%M %p 12 horas  ·  %M minuto  ·  %a día  ·  %b mes  ·  %-d fecha  ·  %Y año
set-item-opts-not-a-pattern-the-clock-can-show = No es un patrón que el reloj pueda mostrar
set-item-opts-cover = Portada
set-item-opts-the-players-icon-when-a-track-has-none = El icono del reproductor cuando una pista no tiene portada
set-item-opts-progress-line = Línea de progreso
set-item-opts-previous-and-next-buttons = Botones de anterior y siguiente
set-item-opts-visualizer = Visualizador
set-item-opts-bars-that-move-with-the-sound = Barras que se mueven con el sonido
set-item-opts-install-pw-record-part-of-pipewire-to-show-a-vis = Instala pw-record (parte de PipeWire) para mostrar un visualizador.
set-item-opts-hide-while-paused = Ocultar en pausa
set-item-opts-click = Clic
set-item-opts-opens-the-player = Abre el reproductor
set-item-opts-plays-or-pauses = Reproduce o pausa
set-item-opts-a-middle-click-always-plays-or-pauses = Un clic central siempre reproduce o pausa.
set-item-opts-scroll = Desplazamiento
set-item-opts-indicator = Indicador
set-item-opts-each-shows-its = Cada uno muestra su
set-item-opts-name = Nombre
set-item-opts-number = Número
set-item-opts-workspaces-without-a-name-show-their-number = Los espacios de trabajo sin nombre muestran su número.
set-item-opts-hide-empty-workspaces = Ocultar los espacios de trabajo vacíos
set-item-opts-the-one-youre-on-always-shows = El que estás usando siempre se muestra
set-item-opts-scroll-to-switch = Desplazar para cambiar
set-item-opts-one-workspace-per-step = Un espacio de trabajo por paso
set-item-opts-menu-layout = Diseño del menú
set-item-opts-a-list-under-the-item = Una lista bajo el elemento.
set-item-opts-a-dialog-in-the-middle-of-the-screen = Un diálogo en el centro de la pantalla, con tu nombre y una línea sobre cada acción.
set-item-opts-restart-and-shut-down-count-down = Cerrar sesión pregunta antes. Reiniciar y Apagar cuentan 30 segundos.
set-item-opts-a-compact-row-of-symbols-under-the-item = Una fila compacta de símbolos bajo el elemento.
set-item-opts-ask-before-leaving = Preguntar antes de salir
set-item-opts-log-out-restart-and-shut-down-need-a-second-clic = Cerrar sesión, reiniciar y apagar necesitan un segundo clic
set-item-opts-read-the-usage-of = Leer el uso de
set-item-opts-hermes-agent = Hermes Agent
set-item-opts-its-last-7-days-when-its-installed = Sus últimos 7 días, cuando está instalado.
set-item-opts-the-panel-shows = El panel muestra
set-item-opts-used = Usado
set-item-opts-left = Restante
set-item-opts-unpin-all = Desfijar todo
set-item-opts-with-none-pinned-show = Sin ninguno fijado, mostrar:
set-item-opts-pin-limits-from-the-items-popup-with-none-pinned = Fija límites desde la ventana emergente del elemento. Sin ninguno fijado, mostrar:
set-item-opts-the-most-used-limit = El límite más usado
set-item-opts-with-none-pinned-show-2 = Sin ninguno fijado, mostrar
set-item-opts-pinned-limits-first = Primero { $n ->
    [one] { $n } límite fijado
   *[other] { $n } límites fijados
}
set-item-opts-keys-go-in = Las claves de OpenRouter y DeepSeek van en { $file }.
set-item-opts-most-used-limit = Límite más usado de { $provider }

## Settings: the launcher

set-launcher-apps-as = Apps como
set-launcher-grid = Cuadrícula
set-launcher-list = Lista
set-launcher-opens = Se abre
set-launcher-in-the-middle = En el centro
set-launcher-from-the-panel = Desde el panel
set-launcher-size = Tamaño
set-launcher-small = Pequeño
set-launcher-medium = Mediano
set-launcher-large = Grande
set-launcher-icons = Iconos
set-launcher-pt = pt
set-launcher-from-the-size = Según el tamaño
set-launcher-rows = Filas
set-launcher-fewer-show-when-the-screen-is-too-short-for-them = Se muestran menos si la pantalla no es lo bastante alta.
set-launcher-columns = Columnas
set-launcher-mark-flatpak-snap-and-appimage-apps = Marcar las apps Flatpak, Snap y AppImage
set-launcher-opens-from-the-panel-you-clicked-opened-with-a-k = Se abre desde el panel en el que hiciste clic. Si se abre con una tecla, sale del primer panel.
set-launcher-font = Fuente
set-launcher-the-rest-of-the-shell-uses-the-font-set-in-appea = El resto del shell usa la fuente elegida en Apariencia.
set-launcher-show-favorites-above-the-apps = Mostrar los favoritos encima de las apps
set-launcher-in-the-launcher-press-ctrl-d-on-an-app-right-cli = En el lanzador, pulsa Ctrl+D sobre una app, haz clic derecho en ella o haz clic en su estrella para añadirla.
set-launcher-answer-sums = Resolver cuentas
set-launcher-type-12-4-or-3-5-2-then-press-enter-to-copy-the = Escribe 12*4 o (3+5)/2 y pulsa Enter para copiar el resultado.
set-launcher-dim-the-screen = Atenuar la pantalla
set-launcher-only-when-the-launcher-opens-in-the-middle = Solo cuando el lanzador se abre en el centro.
set-launcher-bind-this-in-your-compositors-settings = Asígnalo en los ajustes de tu compositor.
set-launcher-open-the-launcher = Abrir el lanzador
set-launcher-show = Mostrar
set-launcher-show-app = Mostrar { $name }
set-launcher-find-an-app-to-hide = Busca una app para ocultar…
set-launcher-hide = Ocultar…
set-launcher-hide-an-app = Ocultar una app
set-launcher-or-right-click-an-app-in-the-launcher = O haz clic derecho en una app en el lanzador.
set-launcher-find-files = Buscar archivos por nombre y por su contenido
set-launcher-find-looks-in = Busca en Documentos, Escritorio, Descargas y tus bóvedas de Rivet Notes, y lo que lee se queda en este equipo.
set-launcher-find-also = Buscar también en
set-launcher-find-leave-out = Dejar fuera
set-launcher-find-add-folder = Añadir carpeta…
set-launcher-find-leave-out-folder = Dejar fuera una carpeta…
set-launcher-find-remove-folder = Quitar { $folder }
set-launcher-find-add-folder-title = Carpeta donde buscar
set-launcher-find-leave-out-title = Carpeta que dejar fuera
set-launcher-find-rebuild = Rehacer el índice
set-launcher-find-reading = Leyendo archivos: faltan { $left }
set-launcher-find-on-battery = En pausa con batería
set-launcher-find-busy = En pausa mientras el equipo está ocupado
set-launcher-find-full = El índice está lleno ({ $size }): los archivos nuevos solo se encuentran por nombre.
set-launcher-find-ready = { $files ->
        [one] 1 archivo indexado
       *[other] { $files } archivos indexados
    }, { $size }

## Settings: panel and dock look

set-look-opts-accents = Acentos
set-look-opts-containers = Contenedores
set-look-opts-surfaces = Superficies
set-look-opts-other = Otros
set-look-opts-shape = Forma
set-look-opts-corners = Esquinas
set-look-opts-pt = pt
set-look-opts-opacity = Opacidad
set-look-opts-outline = Contorno
set-look-opts-turned-off-under-borders = Desactivado en Bordes.
set-look-opts-always-on-in-retro = Siempre activo en Retro.
set-look-opts-on = Activado
set-look-opts-off = Desactivado
set-look-opts-popups = Ventanas emergentes
set-look-opts-float = Flotantes
set-look-opts-attached = Unidas
set-look-opts-whether-menus-and-popups-float-off-the-panel-or = Si los menús y las ventanas emergentes flotan separados del panel o se unen a él
set-look-opts-color = Color
set-look-opts-background = Fondo
set-look-opts-tint = Tinte
set-look-opts-how-much-of-the-background-color-the-surface-tak = Cuánto color de fondo toma la superficie
set-look-opts-highlight = Resaltado
set-look-opts-reset-all = Restablecer todo
set-look-opts-look = Aspecto
set-look-opts-every-panel-and-the-dock-use-this-look-unless-yo = Todos los paneles y el dock usan este aspecto, salvo que le des a uno el suyo en su página.
set-look-opts-every-row-back-to = Todas las filas vuelven a { $parent }
set-look-opts-colors = Colores
set-look-opts-default = Predeterminado
set-look-opts-blur-whats-behind-them = Desenfocar lo que hay detrás
set-look-opts-when-theyre-see-through-on-compositors-that-can = Cuando son transparentes, en compositores que pueden desenfocar, como Softcore.
set-look-opts-outlines = Contornos
set-look-opts-panels-and-the-dock-pop-ups-and-menus-and-window = Paneles y dock, ventanas emergentes y menús, y ventanas en Softcore.
set-look-opts-panels = Paneles
set-look-opts-panels-and-the-dock = Paneles y dock.
set-look-opts-popups-and-menus = Ventanas emergentes y menús
set-look-opts-quick-settings-the-launcher-notifications-and-th = Ajustes rápidos, el lanzador, las notificaciones y también el indicador de volumen y brillo.
set-look-opts-windows = Ventanas
set-look-opts-light-that-follows-the-pointer = Luz que sigue al puntero
set-look-opts-on-the-panels = En los paneles
set-look-opts-a-sweep-now-and-then = Un destello de vez en cuando
set-look-opts-rests-on-battery-and-in-full-screen = Descansa con batería y en pantalla completa
set-look-opts-popups-open = Las ventanas emergentes se abren
set-look-opts-spring-strength = Fuerza del resorte
set-look-opts-still-with-animations-off = Quieto con las animaciones desactivadas
set-look-opts-in-retro-the-ink-line-round-each-window-modern-w = En Retro, la línea de tinta alrededor de cada ventana. Las ventanas en Moderno conservan su borde.
set-look-opts-starts-from-appearance-what-you-change-here-appl = Parte de Apariencia. Lo que cambies aquí se aplica solo al dock.
set-look-opts-appearance = Apariencia
set-look-opts-starts-from-appearance-what-you-change-here-appl-2 = Parte de Apariencia. Lo que cambies aquí se aplica solo a las notificaciones.
set-look-opts-size = Tamaño
set-look-opts-edge-to-edge-panels-have-square-corners = Los paneles de borde a borde tienen esquinas rectas.
set-look-opts-size-and-spacing = Tamaño y espaciado
set-look-opts-font = Fuente
set-look-opts-width = Ancho
set-look-opts-height = Alto
set-look-opts-width-or-height = Ancho o alto
set-look-opts-symbols-and-text-keep-their-size = Los símbolos y el texto conservan su tamaño.
set-look-opts-between-items = Entre elementos
set-look-opts-from-the-screens-edge = Desde el borde de la pantalla
set-look-opts-how-far-the-panel-floats-from-the-screens-edges = A qué distancia flota el panel de los bordes de la pantalla
set-look-opts-edge-to-edge-panels-sit-on-the-edge = Los paneles de borde a borde quedan pegados al borde
set-look-opts-space-before-windows = Espacio antes de las ventanas
set-look-opts-starts-from-appearance-what-you-change-here-appl-3 = Parte de Apariencia. Lo que cambies aquí se aplica solo a este panel.
set-look-opts-back-to = Volver a { $parent }: { $shows }
set-look-opts-float-under = Flotantes por debajo del { $pct } % de opacidad.
set-look-opts-radius-pt = { $n } pt

## Settings: pages

set-nav-your-picture-and-the-place-the-weather-is-for = Tu cuenta y tu ubicación para el tiempo
set-nav-accounts-every-rivet-app-can-use = Cuentas que pueden usar las apps de Rivetsoft
set-nav-your-own-server-and-what-the-apps-sync-with-it = Tu propio servidor y lo que las apps sincronizan con él
set-nav-your-setup-as-a-profile-export-it-import-one-or = Tu configuración, guardada en un archivo: expórtala, importa una o guárdala en Burrow Bubble
set-nav-the-desktop-picture-and-how-a-new-one-appears = La imagen del escritorio y cómo aparece una nueva
set-nav-colors-text-and-the-look-of-panels-and-windows = Colores, texto y el aspecto de paneles y ventanas
set-nav-other-apps-that-take-the-themes-colors = Otras apps que toman los colores del tema
set-nav-wired-connections-and-wi-fi-networks-to-join-or = Conexiones por cable y redes Wi-Fi a las que unirse u olvidar
set-nav-devices-to-pair-connect-and-forget = Dispositivos que vincular, conectar y olvidar
set-nav-vpn-connections-tailscale-and-zerotier = Conexiones VPN, Tailscale y ZeroTier
set-nav-where-sound-plays-and-records-and-how-loud-each = Dónde suena y graba el sonido, y el volumen de cada app
set-nav-the-bars-along-the-screens-edges-and-the-items-o = Las barras de los bordes de la pantalla y los elementos de cada una
set-nav-pinned-and-open-apps-along-the-bottom = Apps fijadas y abiertas en la parte inferior
set-nav-widgets-on-the-desktop = Widgets en el escritorio
set-nav-how-the-launcher-looks-and-what-it-answers-as-yo = Cómo se ve el lanzador y qué responde mientras escribes
set-nav-notifications-on-screen-volume-and-brightness-an = Notificaciones, y volumen y brillo en pantalla
set-nav-resolution-scale-rotation-and-arrangement-of-eac = Resolución, escala, disposición y luz nocturna
set-nav-what-happens-when-the-computer-is-idle-and-the-l = Qué pasa cuando el equipo está inactivo, y la pantalla de bloqueo
set-nav-what-you-copied-lately-to-copy-again = Lo que copiaste hace poco, para volver a copiarlo
set-nav-the-apps-that-open-links-folders-and-each-kind-o = Las apps que abren enlaces, carpetas y cada tipo de archivo
set-nav-plugins-that-add-to-the-shell-and-commands-that = Plugins que amplían el shell y comandos que se ejecutan con eventos
set-nav-the-compositors-windows-columns-keyboard-pointer = Cómo Softcore organiza las ventanas, y su teclado, puntero y teclas
set-nav-settings = Ajustes
settings-window-title = Ajustes de Rivet Shell

## Settings: palettes

set-palette-pick-all = Todas
set-palette-pick-dark = Oscuras
set-palette-pick-light = Claras
set-palette-pick-none = Ninguna
set-palette-pick-the-accent-above = El acento de arriba

## Settings: the panel editor

set-panel-editor-not-attached = Sin unir
set-panel-editor-every-screen = todas las pantallas
set-panel-editor-new-panel = Panel nuevo
set-panel-editor-new-panel-2 = +  Panel nuevo
set-panel-editor-adds-a-panel-along-the-bottom-of-the-screen = Añade un panel en la parte inferior de la pantalla
set-panel-editor-close = Cerrar
set-panel-editor-no-panels-add-one-to-put-the-clock-the-launcher = No hay paneles. Añade uno para poner el reloj, el lanzador y lo demás a lo largo de un borde de la pantalla.
set-panel-editor-show-the-handle = Mostrar el asa
set-panel-editor-shows-past-the-panel-while-the-sub-panel-is-roll = Se muestra fuera del panel mientras el subpanel está recogido, para indicar dónde se abre al detener el puntero.
set-panel-editor-shape = Forma
set-panel-editor-length = Longitud
set-panel-editor-pt = pt
set-panel-editor-thickness = Grosor
set-panel-editor-placed = Colocación
set-panel-editor-top = Arriba
set-panel-editor-middle = Centro
set-panel-editor-bottom = Abajo
set-panel-editor-left = Izquierda
set-panel-editor-center = Centro
set-panel-editor-right = Derecha
set-panel-editor-from-the-panel = Desde el panel
set-panel-editor-how-far-from-the-panels-bar-it-sits-below-zero-i = A qué distancia de la barra del panel queda. Por debajo de cero, queda sobre el borde de la barra.
set-panel-editor-opacity = Opacidad
set-panel-editor-color = Color
set-panel-editor-name = Nombre
set-panel-editor-attached-to = Unido a
set-panel-editor-position = Posición
set-panel-editor-floating = Flotante
set-panel-editor-edge-to-edge = De borde a borde
set-panel-editor-islands = Islas
set-panel-editor-each-group-floats-as-its-own-pill-and-clicks-bet = Cada grupo flota como su propia píldora, y los clics entre ellos llegan a tus ventanas.
set-panel-editor-screen = Pantalla
set-panel-editor-every-screen-2 = Todas las pantallas
set-panel-editor-fit = Ajuste
set-panel-editor-as-long-as-its-items-need = Tan largo como necesiten sus elementos
set-panel-editor-hide = Ocultar
set-panel-editor-never = Nunca
set-panel-editor-auto-hide = Ocultar automáticamente
set-panel-editor-smart-hide = Ocultación inteligente
set-panel-editor-this-sub-panel-isnt-attached-to-a-panel-so-it-do = Este subpanel no está unido a ningún panel, así que no se muestra. Elige uno para recuperarlo.
set-panel-editor-opening = Apertura
set-panel-editor-when-opened = Al abrirse
set-panel-editor-rolls-back-up = Se vuelve a recoger
set-panel-editor-stays-open = Sigue abierto
set-panel-editor-rolls-up-after = Se recoge después de
set-panel-editor-how-long-it-stays-once-the-pointer-leaves-it = Cuánto sigue abierto cuando el puntero sale de él
set-panel-editor-how-much-of = Cuánto { $side ->
    [height] del alto de la pantalla
   *[width] del ancho de la pantalla
} ocupa el panel
set-panel-editor-it-stays-open-keeping-its-room-from-windows-unti = Sigue abierto, reservando su espacio frente a las ventanas, hasta que su botón o su tecla lo cierran.
set-panel-editor-pause-on-that-edge-of-the-panel-or-on-the-small = Detén el puntero en ese borde del panel, o en la pequeña asa que hay fuera
set-panel-editor-join-it-to-the-panel-like-a-drawer-pulled-out-of = Unirlo al panel, como un cajón que sale de él
set-panel-editor-match-the-panels-length-and-place = Igualar la longitud y la posición del panel
set-panel-editor-key = Tecla
set-panel-editor-bind-this-in-your-compositors-settings = Asígnalo en los ajustes de tu compositor.
set-panel-editor-open-or-close-it = Abrirlo o cerrarlo
set-panel-editor-open-when-the-pointer-pauses = Abrir cuando el puntero se detenga { $edge ->
    [top] debajo del
    [bottom] encima del
    [left] a la derecha del
   *[right] a la izquierda del
} panel
set-panel-editor-smart-hide-needs-niri-hyprland-or-mango-here-it = La ocultación inteligente necesita niri, Hyprland o mango; aquí funciona como Ocultar automáticamente.
set-panel-editor-smart-hide-about = El panel se muestra en un espacio de trabajo vacío y se oculta cuando se abre una ventana. El borde { $edge ->
    [top] superior
    [bottom] inferior
    [left] izquierdo
   *[right] derecho
} lo vuelve a mostrar.
set-panel-editor-add-sub-panel = Añadir subpanel
set-panel-editor-a-panel-that-rolls-out-from-under-this-one-when = Un panel que sale de debajo de este cuando lo pides
set-panel-editor-duplicate = Duplicar
set-panel-editor-move-earlier = Mover antes
set-panel-editor-panels-on-the-same-edge-stack-earlier-ones-sit-c = Los paneles del mismo borde se apilan; los anteriores quedan más cerca del borde
set-panel-editor-move-later = Mover después
set-panel-editor-remove-sub-panel = Quitar subpanel
set-panel-editor-remove-panel = Quitar panel
set-panel-editor-items = Elementos
set-panel-editor-drag-to-reorder-or-move-between-zones = Arrastra para reordenar o mover entre zonas
set-panel-editor-opens-this-sub-panel = Abre este subpanel
set-panel-editor-not-part-of-the-shell-yet = Aún no forma parte del shell
set-panel-editor-remove-from-the-panel = Quitar del panel
set-panel-editor-width-drag-or-click-to-type-a-value = Ancho: arrastra, o haz clic para escribir un valor
set-panel-editor-put-in-a-group = Poner en un grupo
set-panel-editor-anchored-in-the-middle = Anclado en el centro
set-panel-editor-anchor-in-the-middle = Anclar en el centro
set-panel-editor-anchor-item = Anclar { $item }
set-panel-editor-new-group = Grupo nuevo
set-panel-editor-remove-from-group = Quitar del grupo
set-panel-editor-remove-item = Quitar { $item } del panel
set-panel-editor-empty-drop-items-here = Vacío · Suelta elementos aquí
set-panel-editor-add-item = +  Añadir elemento
set-panel-editor-added = Añadido
set-panel-editor-opens-this-sub-panel-right-click-it-to-keep-the = Abre este subpanel. Haz clic derecho para mantener abierto el subpanel.
set-panel-editor-a-plugin = Un plugin
set-panel-editor-items-that-dont-fit-are-hidden-from-the-middle-o = Los elementos que no caben se ocultan desde el centro hacia fuera.
set-panel-editor-none = Ninguno
set-panel-editor-shade = Tono
set-panel-editor-hue = Matiz
set-panel-editor-hex-code = Código hexadecimal
set-panel-editor-to-make-a-group-point-at-an-item-above-and-click = Para crear un grupo, señala un elemento de arriba y haz clic en su anillo.
set-panel-editor-to-move-an-item-to-another-group-click-its-numbe = Para mover un elemento a otro grupo, haz clic en su número en la lista de arriba.
set-panel-editor-groups-that-touch-fuse-into-one-shape = Los grupos que se tocan se funden en una sola forma
set-panel-editor-background = Fondo
set-panel-editor-soft = Suave
set-panel-editor-fade = Degradado
set-panel-editor-fades-the-background-to-a-darker-shade-along-the = Degrada el fondo hacia un tono más oscuro a lo largo del panel
set-panel-editor-group-background-opacity = Opacidad del fondo del grupo
set-panel-editor-text = Texto
set-panel-editor-automatic = Automático
set-panel-editor-width = Ancho
set-panel-editor-height = Alto
set-panel-editor-the-panels = La del panel
set-panel-editor-its-own = Propia
set-panel-editor-group-height = Alto del grupo
set-panel-editor-at-the-panels-height-the-group-fills-the-panel-e = A la altura del panel, el grupo llena el panel de borde a borde
set-panel-editor-size = Tamaño
set-panel-editor-min-height = Alto mínimo
set-panel-editor-min-width = Ancho mínimo
set-panel-editor-off = Desactivado
set-panel-editor-group-min-length = Longitud mínima del grupo
set-panel-editor-keeps-the-group-at-least-this-long = Mantiene el grupo al menos así de largo
set-panel-editor-align = Alinear
set-panel-editor-shows = Muestra
set-panel-editor-all-its-items = Todos sus elementos
set-panel-editor-its-first-item = Su primer elemento
set-panel-editor-its-first-items = Sus primeros { $n } elementos
set-panel-editor-group-shows = El grupo muestra
set-panel-editor-group-of = Grupo de { $item }
set-panel-editor-group-n = Grupo { $n }
set-panel-editor-group-n-names = Grupo { $n } · { $names }
set-panel-editor-group-n-colon-names = Grupo { $n }: { $names }
set-panel-editor-the-rest-fold-behind-an-arrow = el resto se pliega tras una flecha
set-panel-editor-its-items-stay-on-the-panel = Sus elementos se quedan en el panel
set-panel-editor-panel-n = Panel { $n }
set-panel-editor-list-sep = {", "}
set-panel-editor-and = { $first } y { $last }
set-panel-editor-shares-a-row = Comparte fila con { $panels }.
set-panel-editor-overlaps = Se solapa con { $panels }, así que va en la fila siguiente.
set-panel-editor-slides-away = El panel se oculta hasta que llevas el puntero al borde { $edge ->
    [top] superior
    [bottom] inferior
    [left] izquierdo
   *[right] derecho
} de la pantalla.
set-panel-editor-in-group = En el grupo { $n }
set-panel-editor-under-panel = Bajo el panel { $n }
set-panel-editor-panel-n-edge = Panel { $n } ({ $edge })
set-panel-editor-on-this-panel = EN ESTE PANEL
set-panel-editor-ungroup-n = Desagrupar { $n }

## Settings: plugins

set-plugins-couldnt-get-the-plugin-list = No se pudo obtener la lista de plugins.
set-plugins-get-plugins = Obtener plugins
set-plugins-all = Todos
set-plugins-official = Oficiales
set-plugins-third-party = De terceros
set-plugins-third-party-2 = De terceros
set-plugins-on = Activado
set-plugins-turn-on = Activar
set-plugins-installing = Instalando…
set-plugins-revoked = Retirado
set-plugins-install = Instalar
set-plugins-view-source = Ver código fuente
set-plugins-getting-the-plugins-other-people-have-shared = Obteniendo los plugins que otras personas han compartido…
set-plugins-try-again = Reintentar
set-plugins-plugins-other-people-share-will-be-listed-here = Aquí aparecerán los plugins que compartan otras personas.
set-plugins-a-plugin-can-do-anything-you-can-so-turn-on-only = Un plugin puede hacer todo lo que tú puedes, así que activa solo los que sean de confianza.
set-plugins-no-plugins-yet-put-one-in-your-plugins-folder-an = Aún no hay plugins. Encuentra algunos con Obtener plugins.
set-plugins-working = Trabajando…
set-plugins-remove-name = Quitar { $name }
set-plugins-settings = Ajustes
set-plugins-on-a-panel = En un panel
set-plugins-add-to-panel = Añadir al panel
set-plugins-puts-its-item-on-the-first-panel-move-it-on-the = Pone su elemento en el primer panel. Muévelo en la página Paneles.
set-plugins-remove-plugin = Quitar plugin
set-plugins-remove-q = ¿Quitar { $name }?
set-plugins-your-settings-for-it-are-kept = Se conservan tus ajustes del plugin.
set-plugins-your-command-can-read = Tu comando puede leer { $vars }{ $values }
set-plugins-choose = Elegir…
set-plugins-get-plugins-2 = Obtener plugins…
set-plugins-open-plugins-folder = Abrir la carpeta de plugins
set-plugins-run-a-command-of-your-own-when-one-of-these-happ = Ejecuta un comando propio cuando ocurra una de estas cosas.
set-plugins-a-command = un comando
set-plugins-command = Comando
set-plugins-update-to = Actualizar a { $version }
set-plugins-is-updated = { $name } se actualizó a la versión { $version }.
set-plugins-is-installed = { $name } está instalado. Actívalo para usarlo.
set-plugins-is-removed = Se quitó { $name }.
set-plugins-needs = Necesita { $app }
set-plugins-by = de { $author }
set-plugins-version = versión { $version }
set-plugins-revoked-why = Retirado: { $why }

## Settings: presets

set-presets-custom = Personalizado
set-presets-changed-in-advanced-pick-one-to-use-it-instead = Cambiado en Avanzado. Elige uno para usarlo en su lugar.

## Settings: Import & Export

set-profiles-page-studio = Estudio
set-profiles-page-laptop = Portátil
set-profiles-page-living-room = Salón
set-profiles-page-reading-the-servers-profiles = Leyendo las configuraciones del servidor…
set-profiles-page-exporting = Exportando…
set-profiles-page-opening = Abriendo…
set-profiles-page-looking-for-burrow-bubble = Buscando Burrow Bubble…
set-profiles-page-profile-name = Nombre de la configuración
set-profiles-page-export = Exportar…
set-profiles-page-import = Importar…
set-profiles-page-screens-network-and-idle-times-stay-with-each-co = Las pantallas, la red y los tiempos de inactividad se quedan en cada equipo.
set-profiles-page-export-profile = Exportar configuración
set-profiles-page-import-profile = Importar configuración
set-profiles-page-undo = Deshacer
set-profiles-page-its-the-same-as-your-setup-now = Es igual a tu configuración actual.
set-profiles-page-its-wallpaper-didnt-come-with-it-so-yours-stays = Su fondo de pantalla no venía incluido, así que se queda el tuyo.
set-profiles-page-apply = Aplicar
set-profiles-page-cancel = Cancelar
set-profiles-page-your-setup-now-is-kept-so-you-can-undo-this = Se guarda tu configuración actual, para que puedas deshacerlo.
set-profiles-page-pair-this-computer-on-the-burrow-bubble-page-to = Vincula este equipo para guardar configuraciones en tu servidor.
set-profiles-page-open-burrow-bubble = Abrir Burrow Bubble
set-profiles-page-save-to-burrow-bubble = Guardar en Burrow Bubble
set-profiles-page-reading = Leyendo…
set-profiles-page-no-profiles-on-the-server-yet = Aún no hay configuraciones en el servidor.
set-profiles-page-delete-profile = Eliminar configuración
set-profiles-page-keep-it = Conservarlo
set-profiles-page-delete = Eliminar
set-profiles-page-preview = Vista previa
set-profiles-page-saving-to-burrow-bubble = Guardando en Burrow Bubble…
set-profiles-page-downloading = Descargando…
set-profiles-page-deleting = Eliminando…
set-profiles-page-applied-but-style = Se aplicó { $name }, pero no se pudo cambiar el estilo: { $e }
set-profiles-page-put-back = Se restauró la configuración de antes de { $name }.
set-profiles-page-rivet-shell-profiles = Configuraciones de Rivet Shell
set-profiles-page-puts-back-from-before = Restaura tu configuración de antes de aplicar { $name } el { $day }.
set-profiles-page-settings-change = { $n ->
    [one] Cambia 1 ajuste
   *[other] Cambian { $n } ajustes
}
set-profiles-page-day = { $day } de { $month } de { $year }
set-profiles-page-exported = Se exportó { $name }.
set-profiles-page-saved-to-burrow = Se guardó { $name } en Burrow Bubble.
set-profiles-page-applied = Se aplicó { $name }.
set-profiles-page-from = De { $computer } · { $day }
set-profiles-page-apply-q = ¿Aplicar { $name }?

## Settings: Softcore

set-softcore-page-remove = Quitar
set-softcore-page-add = Añadir
set-softcore-page-no-other-bars-or-docks-are-open-type-ones-name = No hay otras barras ni docks abiertos. Escribe el nombre de uno.
set-softcore-page-a-surfaces-name-then-enter = El nombre de una superficie y luego Enter
set-softcore-page-surface-name = Nombre de la superficie
set-softcore-page-surface-panels = Paneles
set-softcore-page-surface-dock = Dock
set-softcore-page-surface-popups = Menús y ventanas emergentes
set-softcore-page-surface-notifications = Notificaciones
set-softcore-page-surface-osd = Indicador de volumen y brillo
set-softcore-page-follows = Sigue
set-softcore-page-set = Fijado
set-softcore-page-automatic = Automático
set-softcore-page-custom = Personalizado
set-softcore-page-not-set = Sin definir
set-softcore-page-back-to-softcores-own-value = Volver al valor propio de Softcore
set-softcore-page-try-again = Reintentar
set-softcore-page-reading-softcores-settings = Leyendo los ajustes de Softcore…
set-softcore-page-accent = Acento
set-softcore-page-secondary = Secundario
set-softcore-page-tertiary = Terciario
set-softcore-page-key-bindings = Atajos de teclado
set-softcore-page-close-all = Cerrar todo
set-softcore-page-open-all = Abrir todo
set-softcore-page-gaps-border-width-corners-and-shadows-are-set-un = Los espacios, el grosor del borde, las esquinas y las sombras se ajustan en Aspecto de las ventanas, en la página Apariencia.
set-softcore-page-one-color = Un color
set-softcore-page-two-colors = Dos colores
set-softcore-page-automatic-follows-the-theme-accent-secondary-and = Automático sigue el tema. Acento, Secundario y Terciario se quedan como están ahora.
set-softcore-page-leave-rivets-surfaces-out-rivet-shell-blurs-behi = Deja fuera las superficies de Rivet: Rivet Shell ya desenfoca lo que tienen detrás.
set-softcore-page-for-other-bars-and-docks-all-of-a-surfaces-recta = Para otras barras y docks. Se desenfoca todo el rectángulo de la superficie, así que elige las que lo llenen.
set-softcore-page-of-your-own-n = { $count } propios
set-softcore-page-no-action = Sin acción
set-softcore-page-action = Acción
set-softcore-page-remove-this-binding = Quitar este atajo
set-softcore-page-remove-label = Quitar { $label }
set-softcore-page-no-bindings-of-your-own-yet = Aún no tienes atajos propios.
set-softcore-page-keys = Teclas
set-softcore-page-window-rules-named-workspaces-and-startup-progra = Las reglas de ventanas, los espacios de trabajo con nombre y los programas de inicio están en el archivo de ajustes de Softcore.
set-softcore-page-settings-couldnt-be-read = No se pudieron leer los ajustes de Softcore.
set-softcore-page-didnt-take-that = Softcore no lo aceptó: { $why }.
set-softcore-page-own-bindings-stay = Los atajos propios de Softcore también se mantienen, salvo que los desactives en Teclado.
set-softcore-page-settings-n = { $count ->
    [one] 1 ajuste
   *[other] { $count } ajustes
}
set-softcore-page-settings-changed = { $count ->
    [one] 1 ajuste
   *[other] { $count } ajustes
} · { $changed } cambiados

## Settings: sound

set-sound-volume = Volumen
set-sound-reading = Leyendo…
set-sound-no-microphones-found = No se encontraron micrófonos.
set-sound-no-sound-devices-found = No se encontraron dispositivos de sonido.
set-sound-in-use = En uso
set-sound-in-use-on = En uso · { $sub }
set-sound-use = Usar
set-sound-records-from-this-microphone = Graba desde este micrófono
set-sound-plays-sound-here-and-moves-the-apps-playing-to-i = Reproduce el sonido aquí y le pasa las apps que estén sonando
set-sound-mute = Silenciar
set-sound-plays-on = Suena en
set-sound-couldnt-be-read = No se pudo leer el sonido: { $e }.

## Settings: apps in the theme's colors

set-themed-apps-none-of-kitty-ghostty-alacritty-foot-zed-or-btop = No está instalado ninguno de kitty, Ghostty, Alacritty, foot o Zed.
set-themed-apps-each-one-turned-on-changes-with-the-wallpaper = Cada uno que actives cambia con el fondo de pantalla.
set-themed-apps-it-shows-in-windows-opened-after-a-change = {" "}Se ve en las ventanas abiertas después de un cambio.
set-themed-apps-add-the-line = Añadir la línea
set-themed-apps-install-qt6ct-to-give-qt-apps-such-as-ladybird-t = Instala qt6ct para dar los colores del tema a las apps Qt, como Ladybird.
set-themed-apps-qt-apps-in-the-themes-colors = Apps hechas con Qt en los colores del tema
set-themed-apps-use-these-colors = Usar estos colores
set-themed-apps-sets-the-color-scheme-in-qt6ct-everything-else-i = Define el esquema de colores en qt6ct. El resto de sus ajustes se mantiene.
set-themed-apps-qt6ct-has-colors-of-its-own-chosen = qt6ct tiene elegidos colores propios.
set-themed-apps-open-qt-apps-change-within-a-few-seconds-older-o = Las apps Qt abiertas cambian en unos segundos; las más antiguas, la próxima vez que se inicien.
set-themed-apps-adds-line-to = Añade «{ $line }» a { $file }. El resto del archivo se mantiene.
set-themed-apps-couldnt-add-the-line = No se pudo añadir la línea a { $file }: { $e }
set-themed-apps-reads-the-colors-once = { $app } lee los colores cuando { $file } tiene la línea «{ $line }».
set-themed-apps-session-names-qt-theme = Esta sesión indica { $theme } como tema de plataforma de Qt, así que las apps Qt usan ese.
set-themed-apps-couldnt-set-qt6ct = No se pudo definir el esquema de colores de qt6ct: { $e }

## Settings: you

set-user-page-choose-a-picture = Elegir una imagen…
set-user-page-your-picture = Tu imagen
set-user-page-remove = Quitar
set-user-page-your-picture-shows-on-the-lock-screen-the-login = Tu imagen aparece en la pantalla de bloqueo, en la de inicio de sesión y en el elemento Usuario del panel.
set-user-page-picture-couldnt-be-removed = No se pudo quitar la imagen: { $e }

## Settings: VPNs

set-vpn-page-disconnecting = Desconectando…
set-vpn-page-connecting = Conectando…
set-vpn-page-reading = Leyendo…
set-vpn-page-no-vpns-yet-add-a-wireguard-or-openvpn-connectio = Aún no hay VPN. Añade una conexión WireGuard u OpenVPN a NetworkManager, o instala Tailscale o ZeroTier.
set-vpn-page-connect = Conectar
set-vpn-page-disconnect = Desconectar
set-vpn-page-allow = Permitir
set-vpn-page-exit-node = Nodo de salida
set-vpn-page-sends-all-of-this-computers-traffic-through-anot = Envía todo el tráfico de este equipo a través de otro equipo de tu tailnet.
set-vpn-page-none = Ninguno
set-vpn-page-join = Unirse
set-vpn-page-leave = Salir
set-vpn-page-not-joined = Sin unirse
set-vpn-page-joining = Uniéndose…
set-vpn-page-forget = Olvidar
set-vpn-page-takes-the-network-off-this-list = Quita la red de esta lista.
set-vpn-page-import-a-file = Importar un archivo
set-vpn-page-a-wireguard-conf-or-openvpn-ovpn-file = Un archivo .conf de WireGuard o .ovpn de OpenVPN.
set-vpn-page-a-wireguard-conf-file = Un archivo .conf de WireGuard.
set-vpn-page-none-yet-import-a-wireguard-or-openvpn-file = Aún no hay ninguna. Importa un archivo de WireGuard u OpenVPN.
set-vpn-page-removes-the-connection-from-this-computer = Quita la conexión de este equipo.
set-vpn-page-vpn-files = Archivos de VPN
set-vpn-page-network-id = ID de red
set-vpn-page-join-network = Unirse a la red
set-vpn-page-a-networks-id-is-16-letters-and-digits-from-whoe = El ID de una red tiene 16 letras y dígitos, y te lo da quien gestiona la red.
set-vpn-page-the-vpn-block-switches = El bloque de VPN cambia
set-vpn-page-tailscale-login = Inicia sesión ejecutando «tailscale login» en una terminal.
set-vpn-page-password-once-tailscale = Rivet te pide la contraseña una vez, para poder activar y desactivar Tailscale.
set-vpn-page-password-once-zerotier = Rivet te pide la contraseña una vez, para poder ver las redes de ZeroTier y unirse a ellas.

## Settings: wallpaper

set-wallpaper-wallpaper-folder = Carpeta de fondos de pantalla
set-wallpaper-wallpaper = Fondo de pantalla
set-wallpaper-all-screens = Todas las pantallas
set-wallpaper-use-the-shared-picture = Usar la imagen compartida
set-wallpaper-show-the-shared-wallpaper-on-this-screen = Mostrar el fondo de pantalla compartido en esta pantalla
set-wallpaper-shows-on-every-screen-that-doesnt-have-its-own-p = Aparece en todas las pantallas que no tienen imagen propia (marcadas con •).
set-wallpaper-shows-the-shared-picture = { $screen } muestra la imagen compartida. Cámbiala para darle una propia.
set-wallpaper-no-wallpaper = Sin fondo de pantalla
set-wallpaper-picture-not-found = No se encontró la imagen
set-wallpaper-a-plain-background = Un fondo liso
set-wallpaper-in-the-themes-colors = Con los colores del tema
set-wallpaper-change = Cambiar…
set-wallpaper-pictures-from-the-wallpaper-folder = Imágenes de la carpeta de fondos de pantalla
set-wallpaper-choose-a-file = Elegir un archivo…
set-wallpaper-a-picture-from-anywhere-with-the-file-picker = Una imagen de cualquier sitio, con el selector de archivos
set-wallpaper-no-wallpaper-2 = Sin fondo de pantalla
set-wallpaper-a-plain-background-in-the-themes-colors = Un fondo liso con los colores del tema
set-wallpaper-has-its-own-picture = { $screen } tiene su propia imagen.

## Settings: weather

set-weather-opts-place = Lugar
set-weather-opts-no-place-chosen-yet = Aún no hay ningún lugar elegido
set-weather-opts-city-or-town = Ciudad o pueblo
set-weather-opts-find = Buscar
set-weather-opts-looking = Buscando…
set-weather-opts-no-place-by-that-name-check-the-spelling-or-try = No hay ningún lugar con ese nombre. Revisa cómo está escrito o prueba con una ciudad más grande cercana.
set-weather-opts-units = Unidades
set-weather-opts-f-mph = °F, mph
set-weather-opts-open-meteo-is-asked-for-the-weather-here-every-1 = Se consulta el tiempo de aquí a Open-Meteo cada 15 minutos.

## Settings: window look

set-window-look-borders-can-follow-the-accent-and-change-with-th = Los bordes pueden seguir el acento y cambiar con el fondo de pantalla.
set-window-look-windows = Ventanas
set-window-look-focused-windows-border-in-the-accent-color = Borde de la ventana activa en el color de acento
set-window-look-gaps-between-windows = Espacio entre ventanas
set-window-look-px = {" "}px
set-window-look-gaps-at-the-screens-edges = Espacio en los bordes de la pantalla
set-window-look-border = Borde
set-window-look-rounded-corners = Esquinas redondeadas
set-window-look-unfocused-windows = Ventanas inactivas
set-window-look-opaque = % de opacidad
set-window-look-border-colors-are-on-the-softcore-page = Los colores de los bordes están en la página Softcore.
set-window-look-shadows-under-windows = Sombras bajo las ventanas
set-window-look-set-in-own-settings = Ajusta los espacios, bordes y esquinas en los ajustes propios de { $comp }.
set-window-look-set-here = Ajustar aquí los espacios, bordes y esquinas de { $comp }
set-window-look-doesnt-include = { $file } aún no lo incluye, así que esto no se aplica.
set-window-look-adds-one-line = Añade una línea al final de { $file } para que estos ajustes surtan efecto. Antes se guarda una copia del original.{ $niri ->
    [yes] {" "}Necesita niri 25.11 o posterior.
   *[no] {""}
}
set-font-pick-like-appearance = Como en Apariencia ({ $name })

## The items a panel can show (Settings > Panels): item-ID is its name, item-ID-about what it is.

item-launcher = Apps
item-launcher-about = Abre el lanzador
item-workspaces = Espacios de trabajo
item-workspaces-about = Los espacios de trabajo de niri, Hyprland o Sway
item-window-title = Título de la ventana
item-window-title-about = El título de la ventana activa
item-app-menu = Menú de la app
item-app-menu-about = El menú de Rivet y luego los menús de la app activa
item-clock = Reloj
item-clock-about = Haz clic para ver un calendario
item-media = Reproduciendo ahora
item-media-about = Lo que suena, con su portada. Haz clic para ver el reproductor.
item-system = Procesador y memoria
item-system-about = Lo ocupado que está el equipo
item-volume = Volumen
item-volume-about = Haz clic para silenciar y desplaza para cambiar el volumen
item-brightness = Brillo
item-brightness-about = Desplaza para cambiar el brillo (portátiles)
item-network = Red
item-network-about = Wi-Fi o cable. Haz clic para elegir una red.
item-bluetooth-about = Haz clic para conectar o vincular dispositivos
item-battery = Batería
item-battery-about = Haz clic para ver la carga, el tiempo restante y el modo de energía
item-ai = Uso de IA
item-ai-about = Los límites de Claude, Codex y otros planes
item-softcore-about = La disposición, las barras de título, los espacios y la pantalla de este espacio de trabajo. Solo en Softcore.
item-weather = El tiempo
item-weather-about = El cielo y la temperatura. Haz clic para ver el pronóstico.
item-user = Usuario
item-user-about = Tu imagen. Haz clic para bloquear, cerrar sesión o apagar.
item-dock = Dock
item-dock-about = Apps fijadas y abiertas, las mismas que en el dock
item-tray = Bandeja del sistema
item-tray-about = Los iconos de estado de las apps (chat, sincronización, juegos…)
item-notifications = Notificaciones
item-notifications-about = Una campana, con un punto cuando hay notificaciones nuevas
item-clipboard = Portapapeles
item-clipboard-about = Lo que copiaste hace poco. Haz clic para volver a copiar algo.
item-quick-settings = Ajustes rápidos
item-quick-settings-about = Controles deslizantes, interruptores y el historial de notificaciones
item-power = Menú de energía
item-power-about = Bloquear, suspender, cerrar sesión, reiniciar, apagar
item-spacer = Separador
item-spacer-about = Espacio vacío entre elementos. Añade tantos como quieras, cada uno con su propio ancho.

## The shell's events, as Settings > Plugins lists them for hooks (event-NAME).

event-start = Se inició el shell
event-lock = Se está bloqueando la pantalla
event-unlock = Se desbloqueó la pantalla
event-idle = Se alcanzó un paso de inactividad
event-active = Alguien volvió tras estar inactivo
event-wallpaper = Cambió el fondo de pantalla
event-colors = Se regeneraron los colores del escritorio
event-style = El estilo cambió entre oscuro y claro
event-notification = Llegó una notificación
event-dnd = Se activó o desactivó No molestar
event-workspace = Cambió el espacio de trabajo activo
event-media = Cambió lo que se está reproduciendo
event-month = El calendario muestra un mes (se abrió o pasó a otro)

## The parts of the shell a profile holds, as Import / Export's preview lists them (area-NAME).

area-panels = Paneles
area-dock = Dock
area-widgets = Widgets
area-launcher = Lanzador
area-look = Aspecto
area-wallpaper = Fondo de pantalla
area-lock-screen = Pantalla de bloqueo
area-notifications = Notificaciones
area-plugins = Plugins

## Apps Rivet colors (Settings > Appearance), where the name or the step to take is words.

themed-betterdiscord = Discord con BetterDiscord
themed-vencord = Discord con Vencord
themed-zed-tell = En Zed, elige el tema llamado Rivet.
themed-btop-tell = En btop, pulsa Esc, abre Options y pon Color theme en rivet.
themed-betterdiscord-tell = En sus ajustes, abre Themes y activa Rivet.
themed-vencord-tell = En sus ajustes, abre Themes y activa Rivet.
themed-vesktop-tell = En sus ajustes, abre Themes y activa Rivet.
themed-equibop-tell = En sus ajustes, abre Themes y activa Rivet.
themed-alacritty-tell = En alacritty.toml, bajo [general], añade: import = ["rivet-colors.toml"]

## The cards on Settings' pages, by their titles (section-TITLE). Search finds them by these words too.

section-rivet-menu-symbol = Símbolo del menú de Rivet
section-transition = Transición
section-style = Estilo
section-cursor = Cursor
section-dynamic-icons = Iconos dinámicos
section-color-use = Uso del color
section-text = Texto
section-clipboard-history = Historial del portapapeles
section-screenshots = Capturas de pantalla
section-notifications = Notificaciones
section-volume-and-brightness-pop-up = Indicador de volumen y brillo
section-night-light = Luz nocturna
section-keys = Teclas
section-dock = Dock
section-pinned-apps = Apps fijadas
section-on-the-desktop = En el escritorio
section-hud = HUD
section-browser-colors = Colores del navegador
section-your-setup = Tu configuración
section-apps = Apps
section-colors = Colores
section-wired = Por cable
section-wi-fi = Wi-Fi
section-my-devices = Mis dispositivos
section-devices-nearby = Dispositivos cercanos
section-hotspot = Punto de acceso
section-default-apps = Apps predeterminadas
section-displays = Pantallas
section-icons = Iconos
section-when-idle = En inactividad
section-lock-screen = Pantalla de bloqueo
section-passwords = Contraseñas
section-layout = Diseño
section-favorites = Favoritos
section-hidden-apps = Apps ocultas
section-as-you-type = Mientras escribes
section-files = Archivos
section-behind-the-launcher = Detrás del lanzador
section-panels-and-dock = Paneles y dock
section-borders = Bordes
section-light-and-motion = Luz y movimiento
section-look = Aspecto
section-notification-look = Aspecto de las notificaciones
section-handle = Asa
section-groups = Grupos
section-installed = Instalados
section-hooks = Hooks
section-this-computer = Este equipo
section-undo = Deshacer
section-softcore = Softcore
section-output = Salida
section-input = Entrada
section-terminals-and-editors = Terminales y editores
section-other-apps = Otras apps
section-apps-built-with-qt = Apps hechas con Qt
section-you = Tú
section-weather = El tiempo
section-connections = Conexiones
section-quick-settings = Ajustes rápidos
section-wallpaper = Fondo de pantalla
section-window-look = Aspecto de las ventanas

## The Simple view's presets: a row of named choices for a group of settings (preset-WORDS).

preset-default = Predeterminado
preset-solid = Sólido
preset-glassy = Cristalino
preset-flat = Plano
preset-plain = Liso
preset-tinted = Tintado
preset-bold = Intenso
preset-on = Activado
preset-pop-ups-only = Solo ventanas emergentes
preset-off = Desactivado
preset-snug = Ajustado
preset-comfy = Cómodo
preset-roomy = Amplio
preset-no-gaps = Sin espacios
preset-gentle = Suave
preset-vivid = Vivo
preset-expressive = Expresivo
preset-muted = Apagado
preset-mono = Mono
preset-frosted = Esmerilado
preset-clear = Transparente
preset-misty = Brumoso
preset-compact = Compacto
preset-regular = Normal
preset-full = Completo
preset-fit = Ajustar
preset-half = Mitad
preset-battery-saver = Ahorro de batería
preset-balanced = Equilibrado
preset-relaxed = Relajado
preset-lock-only = Solo bloquear
preset-everything = Todo
preset-essentials = Lo esencial
preset-clock-only = Solo el reloj
preset-sharp = Nítido
preset-blurred = Desenfocado
preset-dark = Oscuro
preset-slow = Lento
preset-smooth = Fluido
preset-snappy = Ágil
preset-small = Pequeño
preset-medium = Mediano
preset-large = Grande
preset-brief = Breve
preset-usual = Habitual
preset-long = Largo
preset-as-it-is = Tal cual
preset-lighter = Más claro
preset-darker = Más oscuro
preset-like-appearance = Como en Apariencia
preset-shadows = Sombras
preset-blur = Desenfoque
preset-a-new-column = Una columna nueva
preset-animations = Animaciones
preset-key-repeat = Repetición de teclas
preset-cursor-size = Tamaño del cursor
preset-subtle = Sutil
preset-soft = Suave
preset-deep = Profundo
preset-light = Ligero
preset-heavy = Pesado
preset-a-third = Un tercio
preset-two-thirds = Dos tercios
preset-fast = Rápido

## The headings over Settings' sidebar (nav-NAME).

nav-account = Cuenta
nav-connections = Conexiones
nav-look = Aspecto
nav-desktop = Escritorio
nav-system = Sistema

## What Settings' search finds. find-SLUG is a setting's name as the results list it;

find-wi-fi = Wi-Fi
find-wi-fi-words = wifi inalámbrica red internet unirse conectar contraseña clave ssid olvidar
find-wired-connection = Conexión por cable
find-wired-connection-words = ethernet cable lan red dirección ip velocidad conectar desconectar
find-bluetooth = Bluetooth
find-bluetooth-words = inalámbrico activar desactivar encender apagar adaptador
find-paired-devices = Dispositivos vinculados
find-paired-devices-words = bluetooth auriculares cascos teclado ratón conectar desconectar olvidar emparejar batería confiar sonido perfil enviar archivo
find-pair-a-device = Vincular un dispositivo
find-pair-a-device-words = bluetooth nuevo descubrir buscar escanear emparejar pin código
find-vpn-connections = Conexiones VPN
find-vpn-connections-words = wireguard openvpn networkmanager conectar desconectar privada túnel importar conf ovpn archivo olvidar
find-join-another-network = Unirse a otra red
find-join-another-network-words = oculta enterprise wpa2 wpa3 peap ttls tls certificado eduroam usuario
find-network-details = Detalles de la red
find-network-details-words = ipv4 ipv6 dhcp manual estática dirección puerta de enlace dns proxy medido automático compartir código qr
find-hotspot = Punto de acceso
find-hotspot-words = compartir internet conexión anclaje hotspot wifi código qr
find-tailscale = Tailscale
find-tailscale-words = vpn tailnet nodo de salida exit node conectar
find-zerotier-networks = Redes ZeroTier
find-zerotier-networks-words = vpn unirse salir red id
find-the-vpn-in-quick-settings = La VPN en los ajustes rápidos
find-the-vpn-in-quick-settings-words = bloque interruptor botón mosaico cuál
find-sound-output-and-volume = Salida de sonido y volumen
find-sound-output-and-volume-words = altavoz auriculares cascos audio alto silenciar dispositivo hdmi
find-microphone = Micrófono
find-microphone-words = sonido entrada grabar audio silenciar nivel
find-volume-of-each-app = Volumen de cada app
find-volume-of-each-app-words = sonido mezclador audio por aplicación mover salida
find-wallpaper = Fondo de pantalla
find-wallpaper-words = fondo imagen foto escritorio
find-wallpaper-folder = Carpeta de fondos de pantalla
find-wallpaper-folder-words = directorio imágenes ruta elegir selector examinar recientes
find-choose-a-picture = Elegir una imagen
find-choose-a-picture-words = archivo selector examinar cualquier imagen
find-no-wallpaper = Sin fondo de pantalla
find-no-wallpaper-words = fondo liso sólido color ninguno
find-borders-panels-popups-and-menus-windows = Bordes: paneles, ventanas emergentes y menús, ventanas
find-borders-panels-popups-and-menus-windows-words = contorno tinta línea borde marco trazo panel dock emergente menú ventana softcore retro
find-light-on-the-panels = Luz en los paneles
find-how-pop-ups-open = Cómo se abren las ventanas emergentes
find-light-on-the-panels-words = brillo puntero luz seguimiento destello barra panel efecto vistoso
find-how-pop-ups-open-words = animación movimiento resorte despliegue desenfoque abrir cerrar ventanas emergentes notificaciones lanzador ajustes rápidos calendario fuerza rebote
find-style-modern-or-retro = Estilo: moderno o retro
find-style-modern-or-retro-words = aspecto retro moderno pegatina tinta contorno sombra etiqueta web clásico plano tranquilo llamativo discreto fuerte borde
find-cursor-theme-and-size = Tema y tamaño del cursor
find-icons-drawn-in-your-colors = Iconos dibujados con tus colores
find-icons-drawn-in-your-colors-words = iconos mosaicos forma círculo acabado cristal tinta anillo carpetas archivos colores fondo acento tema dinámico
find-cursor-theme-and-size-words = puntero ratón flecha mano tema tamaño más grande más pequeño retro moderno cristal xcursor
find-colors-from-the-wallpaper = Colores del fondo de pantalla
find-colors-from-the-wallpaper-words = matugen colores dinámico material you esquema generar
find-color-scheme-dark-or-light = Esquema de colores: oscuro o claro
find-color-scheme-dark-or-light-words = matugen colores modo tema
find-color-scheme-style = Estilo del esquema de colores
find-color-scheme-style-words = matugen tonal spot vibrant expressive monochrome rainbow fidelity neutral content fruit salad vibrante expresivo monocromo arcoíris fidelidad neutro contenido
find-wallpaper-per-screen = Fondo de pantalla por pantalla
find-wallpaper-per-screen-words = monitor salida pantalla cada distinto propio imagen varias multi
find-wallpaper-transition = Transición del fondo de pantalla
find-wallpaper-transition-words = animación fundido barrido deslizar crecer duración cambio efecto
find-color-contrast = Contraste de color
find-color-contrast-words = matugen colores más fuerte más suave
find-screen-the-colors-are-made-from = Pantalla de la que salen los colores
find-screen-the-colors-are-made-from-words = matugen colores principal monitor salida extraer origen
find-add-rivet-s-colors-to-matugen = Añadir los colores de Rivet a matugen
find-add-rivet-s-colors-to-matugen-words = plantilla configuración instalar
find-where-the-colors-come-from = De dónde salen los colores
find-where-the-colors-come-from-words = fondo de pantalla paleta acento seguir escritorio colores matugen sistema origen tema
find-light-or-dark = Claro u oscuro
find-light-or-dark-words = tema modo oscuro claro sistema apariencia estilo
find-accent-color = Color de acento
find-accent-color-words = color resaltado tinte
find-color-palette = Paleta de colores
find-color-palette-words = colores esquema tema predefinido integrado nord dracula gruvbox catppuccin solarized tokyo night one dark sin matugen
find-surface-color = Color de superficie
find-surface-color-words = fondo color superficie negro pizarra azul marino papel personalizado propio tinte base
find-icon-theme = Tema de iconos
find-icon-theme-words = iconos apps bandeja papirus adwaita breeze sistema instalados conjunto
find-terminals-and-editors-in-the-theme-s-colors = Terminales y editores con los colores del tema
find-terminals-and-editors-in-the-theme-s-colors-words = aplicaciones apps kitty ghostty alacritty foot zed btop terminal editor esquema de colores combinar fondo de pantalla
find-discord-and-btop-in-the-theme-s-colors = Discord y btop en los colores del tema
find-discord-and-btop-in-the-theme-s-colors-words = aplicaciones apps discord betterdiscord vencord vesktop equibop btop chat monitor sistema esquema colores fondo
find-apps-built-with-qt-in-the-theme-s-colors = Apps hechas con Qt en los colores del tema
find-apps-built-with-qt-in-the-theme-s-colors-words = aplicaciones apps qt qt6ct qt5ct kde vlc keepassxc esquema colores fondo
find-browsers-in-the-theme-s-color = Navegadores con el color del tema
find-browsers-in-the-theme-s-color-words = aplicaciones apps chromium chrome brave edge helium web navegador tema color combinar fondo de pantalla
find-secondary-and-tertiary-colors = Colores secundario y terciario
find-secondary-and-tertiary-colors-words = otros colorido paleta cuánto acento solo algo mucho
find-font = Fuente
find-font-words = tipografía tipo de letra familia texto letra
find-text-size = Tamaño del texto
find-text-size-words = fuente escala más grande más pequeño grande pequeño zoom
find-panel-and-dock-look = Aspecto del panel y el dock
find-panel-and-dock-look-words = esquinas radio redondeadas opacidad transparencia contorno borde
find-panel-popups-float-or-attach = Ventanas emergentes del panel flotantes o unidas
find-panel-popups-float-or-attach-words = emergente widget flotar flotante unido pegado cajón calendario ajustes rápidos menú
find-panel-and-dock-colors = Colores del panel y el dock
find-panel-and-dock-colors-words = fondo tinte principal secundario terciario resaltado color
find-panels = Paneles
find-panels-words = barra arriba abajo barra de tareas estado
find-softcore = Softcore
find-softcore-words = compositor gestor de ventanas ventanas mosaico tiling desplazamiento columnas ajustes
find-key-bindings = Atajos de teclado
find-key-bindings-words = softcore teclado atajos combinaciones teclas asignar spawn mod super
find-keyboard-layout-and-key-repeat = Distribución del teclado y repetición de teclas
find-keyboard-layout-and-key-repeat-words = softcore xkb idioma variante opciones repetición retardo velocidad
find-touchpad-tap-to-click-and-natural-scrolling = Panel táctil: tocar para hacer clic y desplazamiento natural
find-touchpad-tap-to-click-and-natural-scrolling-words = softcore touchpad puntero ratón trackpad cursor tamaño tema
find-columns-and-the-overview = Columnas y la vista general
find-columns-and-the-overview-words = softcore columna anchos desplazamiento vertical horizontal pestañas scratchpad
find-blur-and-animations = Desenfoque y animaciones
find-blur-and-animations-words = softcore movimiento velocidad transparente translúcido sombra
find-displays = Pantallas
find-displays-words = pantallas monitores salidas disposición posición
find-resolution-and-refresh-rate = Resolución y frecuencia de actualización
find-resolution-and-refresh-rate-words = pantalla monitor modo hz hercios tamaño
find-display-scale = Escala de pantalla
find-display-scale-words = monitor escalado hidpi fraccional zoom porcentaje
find-rotate-a-screen = Girar una pantalla
find-rotate-a-screen-words = pantalla monitor rotación vertical girar vrr frecuencia variable
find-hdr-and-color-profile = HDR y perfil de color
find-hdr-and-color-profile-words = alto rango dinámico blanco sdr brillo nits icc icm calibración softcore
find-turn-screens-off = Apagar las pantallas
find-turn-screens-off-words = apagar monitor suspender energía dpms ahora
find-panel-position = Posición del panel
find-panel-position-words = borde arriba abajo izquierda derecha lado vertical mover
find-panel-offset-and-room-before-windows = Separación del panel y espacio antes de las ventanas
find-panel-offset-and-room-before-windows-words = margen distancia desde el borde de la pantalla espacio reservado hueco zona exclusiva
find-spacer = Separador
find-spacer-words = panel elemento hueco vacío espacio entre elementos
find-panel-length = Longitud del panel
find-panel-length-words = porcentaje ancho alto corto estrecho parte de la pantalla posición inicio centro final
find-hide-the-panel = Ocultar el panel
find-hide-the-panel-words = ocultar automáticamente inteligente deslizar panel ocultación
find-panel-shape-floating-edge-to-edge-or-islands = Forma del panel: flotante, de borde a borde o en islas
find-panel-shape-floating-edge-to-edge-or-islands-words = panel forma estilo redondeado margen ancho completo islas píldoras
find-panel-screen = Pantalla del panel
find-panel-screen-words = monitor salida pantalla todas las pantallas
find-add-or-remove-a-panel = Añadir o quitar un panel
find-add-or-remove-a-panel-words = nuevo duplicar segundo panel
find-sub-panels = Subpaneles
find-sub-panels-words = subpanel cajón estante extra panel oculto desplegar mostrar dejar abierto unir atajo de teclado
find-panel-items = Elementos del panel
find-panel-items-words = zonas izquierda centro derecha arrastrar reordenar widgets añadir lanzador red bluetooth multimedia notificaciones energía apagado
find-launcher-icon = Icono del lanzador
find-launcher-icon-words = apps menú inicio botón símbolo logo distro distribución cuadrícula personalizado imagen
find-clock-format = Formato del reloj
find-clock-format-words = hora fecha 24 horas 12 horas am pm strftime personalizado segundos
find-workspace-indicator = Indicador de espacios de trabajo
find-workspace-indicator-words = estilo aspecto píldoras puntos números nombres ocultar vacíos desplazar cambiar
find-ai-usage = Uso de IA
find-ai-usage-words = claude codex grok openrouter deepseek límites cuota uso fijar claves ia
find-weather-in-the-panel = El tiempo en el panel
find-weather-in-the-panel-words = pronóstico clima temperatura lugar ciudad pueblo ubicación celsius fahrenheit unidades lluvia
find-volume-in-the-panel = Volumen en el panel
find-volume-in-the-panel-words = sonido audio altavoz icono porcentaje desplazar silenciar
find-brightness-in-the-panel = Brillo en el panel
find-brightness-in-the-panel-words = pantalla retroiluminación icono porcentaje desplazar
find-battery-in-the-panel = Batería en el panel
find-battery-in-the-panel-words = energía carga icono porcentaje ocultar cargada llena
find-power-menu-layout = Diseño del menú de energía
find-power-menu-layout-words = estilo apagar reiniciar cerrar sesión bloquear suspender menú cuadrícula fila confirmar preguntar
find-dock-in-the-panel = Dock en el panel
find-dock-in-the-panel-words = apps fijadas barra de tareas lanzador favoritos abiertas en ejecución elemento del panel
find-system-tray = Bandeja del sistema
find-system-tray-words = iconos de estado notificador appindicator bandeja recolorear monocromo pasivo inactivo
find-show-the-dock = Mostrar el dock
find-show-the-dock-words = dock activar desactivar barra de tareas
find-dock-icon-size = Tamaño de los iconos del dock
find-dock-icon-size-words = más grande más pequeño escala
find-hide-the-dock = Ocultar el dock
find-hide-the-dock-words = ocultar automáticamente autoocultar inteligente
find-keep-windows-clear-of-the-dock = Mantener las ventanas fuera del dock
find-keep-windows-clear-of-the-dock-words = reservar espacio zona exclusiva superponer solapar
find-dots-under-running-apps = Puntos bajo las apps en ejecución
find-dots-under-running-apps-words = indicador ventanas abiertas
find-show-open-apps-in-the-dock = Mostrar las apps abiertas en el dock
find-show-open-apps-in-the-dock-words = en ejecución sin fijar ventanas
find-dock-look = Aspecto del dock
find-dock-look-words = esquinas radio opacidad fondo tinte resaltado contorno color principal secundario terciario
find-pinned-apps = Apps fijadas
find-pinned-apps-words = favoritos añadir quitar reordenar fijar desfijar anclar
find-hidden-apps = Apps ocultas
find-hidden-apps-words = ocultar mostrar quitar visible lanzador
find-launcher-as-a-grid-or-a-list = Lanzador en cuadrícula o en lista
find-launcher-as-a-grid-or-a-list-words = apps menú vista filas iconos mosaicos
find-launcher-in-the-middle-or-from-the-panel = Lanzador en el centro o desde el panel
find-launcher-in-the-middle-or-from-the-panel-words = centro unir fijar panel posición lugar dónde se abre
find-quick-settings-symbol = Símbolo de los ajustes rápidos
find-quick-settings-symbol-words = icono controles deslizantes interruptores botones mosaicos engranaje centro de control
find-launcher-font = Fuente del lanzador
find-launcher-font-words = tipografía tipo de letra familia texto letra propia
find-launcher-size = Tamaño del lanzador
find-launcher-size-words = pequeño mediano grande ancho alto más grande
find-launcher-icon-size = Tamaño de los iconos del lanzador
find-launcher-icon-size-words = apps iconos más grande más pequeño
find-answer-sums-in-the-launcher = Resolver cuentas en el lanzador
find-answer-sums-in-the-launcher-words = calculadora calcular matemáticas operaciones
find-find-files-from-the-launcher = Buscar archivos desde el lanzador
find-find-files-from-the-launcher-words = buscar documentos contenido texto pdf índice carpetas excluir rehacer
find-dim-the-screen-behind-the-launcher = Atenuar la pantalla detrás del lanzador
find-dim-the-screen-behind-the-launcher-words = oscurecer capa fondo atenuar
find-open-the-launcher-with-a-key = Abrir el lanzador con una tecla
find-open-the-launcher-with-a-key-words = asignar atajo combinación tecla msg
find-plugins = Plugins
find-plugins-words = extensiones complementos addons add-ons terceros oficiales elemento del panel instalar activar
find-hooks = Hooks
find-hooks-words = ejecutar un comando script evento al bloquear desbloquear inactividad fondo de pantalla notificación espacio de trabajo multimedia
find-edit-the-desktop-s-widgets = Editar los widgets del escritorio
find-edit-the-desktop-s-widgets-words = widget reloj fecha mover redimensionar colocar añadir quitar pantalla monitor
find-hud = HUD
find-hud-words = vista general panel de control centro esquina activa tecla apps cuadrícula calendario eventos música
find-open-the-hud-from-a-corner = Abrir el HUD desde una esquina
find-open-the-hud-from-a-corner-words = esquina activa arriba izquierda derecha abajo
find-lock-screen-layout = Diseño de la pantalla de bloqueo
find-lock-screen-layout-words = pantalla de bloqueo diseño disposición widgets barra lateral pegatina póster escritorio moderno retro estilo aspecto
find-what-the-lock-screen-shows = Lo que muestra la pantalla de bloqueo
find-what-the-lock-screen-shows-words = pantalla de bloqueo fecha imagen avatar nombre batería música multimedia reproduciendo reproductor controles
find-lock-screen-wallpaper = Fondo de la pantalla de bloqueo
find-lock-screen-wallpaper-words = pantalla de bloqueo fondo de pantalla desenfoque oscurecer atenuar fondo
find-lock-screen-message = Mensaje de la pantalla de bloqueo
find-lock-screen-message-words = pantalla de bloqueo inicio de sesión mensaje nota texto línea perdido encontrado contacto dueño propietario
find-lock-screen-buttons = Botones de la pantalla de bloqueo
find-lock-screen-buttons-words = pantalla de bloqueo suspender reiniciar apagar energía botones
find-ask-for-the-password-for-administrator-rights = Pedir la contraseña para permisos de administrador
find-ask-for-the-password-for-administrator-rights-words = polkit autenticación agente aviso pkexec sudo root administrador admin autorizar
find-widgets-side = Lado de los widgets
find-widgets-side-words = izquierda derecha
find-your-picture = Tu imagen
find-your-picture-words = avatar cara foto perfil usuario cuenta nombre bloqueo inicio de sesión
find-weather-place-and-units = Lugar y unidades del tiempo
find-weather-place-and-units-words = ciudad pueblo ubicación celsius fahrenheit pronóstico clima
find-online-accounts = Cuentas en línea
find-online-accounts-words = cuentas google gmail microsoft outlook icloud yahoo fastmail aol iniciar sesión contraseña de aplicación correo calendario contactos
find-your-own-google-or-microsoft-app = Tu propia app de Google o Microsoft
find-your-own-google-or-microsoft-app-words = client id secret id de cliente secreto oauth app propia iniciar sesión
find-burrow-bubble = Burrow Bubble
find-burrow-bubble-words = servidor nube sincronizar sincronización vincular emparejar código autoalojado olvidar desconectar dispositivos
find-import-export = Importar / Exportar
find-import-export-words = perfiles perfil copia de seguridad exportar importar restaurar deshacer guardar configuración copiar otro equipo burrow bubble
find-notifications = Notificaciones
find-notifications-words = emergentes avisos tarjetas historial mako dunst esquina posición lugar ancho tiempo duración segundos cuántas
find-screenshots = Capturas de pantalla
find-screenshots-words = captura capturar editar imagen marcar anotar recortar snip satty swappy después
find-notification-look = Aspecto de las notificaciones
find-notification-look-words = tarjetas esquinas radio opacidad color fondo contorno borde estilo
find-volume-and-brightness-pop-up = Indicador de volumen y brillo
find-volume-and-brightness-pop-up-words = osd indicador en pantalla emergente posición lugar arriba centro abajo tamaño color principal secundario terciario duración bloq mayús bloq num caps num lock
find-night-light = Luz nocturna
find-night-light-words = calidez kelvin temperatura luz azul horario atardecer amanecer
find-default-apps = Apps predeterminadas
find-default-apps-words = aplicaciones abrir con tipos de archivo asociaciones mimeapps predeterminadas elegir
find-default-web-browser = Navegador web predeterminado
find-default-web-browser-words = navegador internet web enlaces http firefox chrome
find-default-email-app = App de correo predeterminada
find-default-email-app-words = correo email mailto cliente thunderbird
find-default-file-manager = Gestor de archivos predeterminado
find-default-file-manager-words = archivos carpetas directorio explorar
find-default-terminal = Terminal predeterminada
find-default-terminal-words = terminal emulador consola shell abrir en terminal xdg-terminal-exec
find-default-text-editor = Editor de texto predeterminado
find-default-text-editor-words = editor texto código plano fuente
find-default-music-and-video-players = Reproductores de música y vídeo predeterminados
find-default-music-and-video-players-words = audio multimedia reproductor vídeo película canciones
find-default-picture-viewer = Visor de imágenes predeterminado
find-default-picture-viewer-words = imagen foto imágenes visor
find-default-pdf-and-document-reader = Lector de PDF y documentos predeterminado
find-default-pdf-and-document-reader-words = pdf documentos lector cómics epub
find-default-archive-manager = Gestor de archivos comprimidos predeterminado
find-default-archive-manager-words = zip tar comprimidos comprimir extraer descomprimir
find-default-calendar = Calendario predeterminado
find-default-calendar-words = ics calendario eventos webcal
find-clipboard-history = Historial del portapapeles
find-clipboard-history-words = copiar pegar copias gestor del portapapeles historial fijar recordar conservar reiniciar guardar contraseñas
find-keyboard-shortcuts = Atajos de teclado
find-keyboard-shortcuts-words = teclas asignar combinaciones comandos msg lanzador
find-window-gaps-borders-and-corners = Espacios, bordes y esquinas de las ventanas
find-window-gaps-borders-and-corners-words = espacios huecos borde esquinas redondeadas sombras inactivas opacidad ajustado cómodo amplio ventanas compositor niri hyprland sway mango
find-panel-size-compact-regular-or-roomy = Tamaño del panel: compacto, normal o amplio
find-panel-size-compact-regular-or-roomy-words = altura grosor ancho espaciado entre elementos compacto amplio pequeño grande
find-animations-off-smooth-or-snappy = Animaciones: desactivadas, fluidas o ágiles
find-animations-off-smooth-or-snappy-words = softcore movimiento velocidad rápido lento ágil fluido desactivado
find-when-the-screen-dims-locks-and-sleeps = Cuándo la pantalla se atenúa, se bloquea y se suspende
find-when-the-screen-dims-locks-and-sleeps-words = inactividad tiempos oscurecer bloquear suspender apagar pantallas ahorro de batería equilibrado relajado minutos
find-about-rivet-shell = Acerca de Rivet Shell
find-about-rivet-shell-words = versión licencia
search-no-settings-match = Ningún ajuste coincide
search-results = { $count ->
        [one] 1 resultado
       *[other] { $count } resultados
    }
search-in-advanced = { $place }, en Avanzado
ipc-not-running = Rivet Shell no se está ejecutando en esta sesión

## The command line

cli-help-about = Rivet Shell: panel, dock, lanzador, widgets y fondo de pantalla para escritorios Wayland
cli-help-usage = Uso:
cli-help-start = Iniciar el shell en esta sesión de Wayland
cli-help-settings = La ventana de ajustes
cli-help-colors = Crear los colores del escritorio a partir de una imagen con matugen
cli-help-palette =
    Usar una paleta incluida para los colores (sin nombre:
    muestra la lista)
cli-help-plugin =
    Plugins de otras personas: los instalados, los compartidos,
    y cómo añadir o quitar uno. install también admite la carpeta
    de un plugin, un .tar.gz o una dirección
cli-help-ai = El uso de los planes de IA, tal como lo lee el elemento de IA del panel
cli-help-lock =
    Bloquear la pantalla (el shell lo hace solo por inactividad y
    antes de suspender); --preview la muestra sin bloquear
cli-help-greeter =
    La pantalla de inicio de sesión para greetd: ejecuta
    rivet-greeter con las mismas palabras si está instalado; si
    no, la muestra desde aquí; sudo rivet-shell greeter --setup
    crea su carpeta compartida
cli-help-msg =
    Dar una orden al shell en marcha: launcher, control-center, calendar,
    power, network, bluetooth, battery, ai, weather, sound, media, overview,
    clipboard (cada uno se abre o se cierra); clipboard N (vuelve a copiar
    la copia número N de su lista), clipboard clear; volume up|down|mute|N,
    mic mute, brightness up|down|N, media play-pause|next|previous|raise,
    dnd, night-light, keep-awake (cada uno se activa o desactiva);
    subpanel NAME (abre o cierra ese subpanel; añade open,
    close o stay); lock, unlock, settings,
    wallpaper PATH|random|next|previous, reload, quit
cli-help-desktop-entry =
    Añadir los ajustes de Rivet Shell al lanzador de aplicaciones
    (para este usuario)
cli-help-service =
    Iniciar el shell con tu sesión como servicio de systemd (para
    este usuario); --remove-service lo quita
cli-help-help = Esta ayuda
cli-help-version = La versión
cli-help-after =
    Inícialo desde tu compositor (niri: { $niri }; Hyprland 0.57 y
    posteriores, en hyprland.lua: { $lua };
    Hyprland anterior a 0.57, en hyprland.conf: { $conf }; Sway: { $sway }), o como
    servicio con --install-service si el compositor inicia la sesión gráfica de systemd
    (niri-session, uwsm). Asigna una tecla a `rivet-shell msg launcher` y otra a
    `rivet-shell msg hud` para el HUD. Funciona en niri, Hyprland, Sway, river, labwc,
    Wayfire y COSMIC, no en GNOME, y necesita matugen para sacar los colores del fondo
    de pantalla.
cli-msg-what = ¿msg qué? ({ $commands })
cli-unknown-command = orden desconocida: { $command } (consulta --help)

# The overview, the wallpaper item and the Desktop page.
item-wallpaper = Fondo de pantalla
item-wallpaper-about = Haz clic para ver las imágenes de fondo.
access-overview = Resumen
overview-home = Inicio
overview-media = Multimedia
overview-customize = Personalizar
overview-done = Listo
overview-add = Añadir al panel de inicio
overview-remove = Quitar
overview-move-earlier = Mover antes
overview-move-later = Mover después
overview-make-wide = Ensanchar
overview-make-narrow = Estrechar
overview-nothing-here-yet = Aún no hay nada. Elige Personalizar para añadir algo.
overview-turned-off-in-plugins = Desactivado en Complementos
wall-pop-wallpaper-settings = Ajustes del fondo de pantalla
wall-pop-previous-picture = Imagen anterior
wall-pop-random-picture = Imagen al azar
wall-pop-next-picture = Imagen siguiente
settings-desktop = Escritorio
set-nav-the-overview-and-the-hud = El resumen y el HUD
settings-open-the-overview-from-the-clock = Abrir el resumen desde el reloj
settings-customize-the-overview = Personalizar el resumen
settings-reset-the-overview = Restablecer el resumen
settings-open-the-overview = Abrir el resumen
set-item-opts-open-the-overview-when-clicked = Abrir el resumen al hacer clic
section-overview = Resumen
section-overview-tabs = Pestañas del resumen
find-overview = Resumen
find-overview-words = panel reloj clic pestañas multimedia calendario ajustes rápidos tiempo fondo
find-overview-tabs = Pestañas del resumen
find-overview-tabs-words = orden mostrar ocultar multimedia calendario ajustes rápidos tiempo fondo

section-title-bars = Barras de título
settings-title-bars-look = Aspecto de los botones
settings-title-bars-side = Lado de los botones
settings-title-bars-buttons = Botones
settings-title-bars-title = Título
settings-title-bars-height = Altura
settings-title-bars-icon = Icono de la app
settings-title-bars-unfocused = Otras ventanas
settings-title-bars-match = Según el estilo
settings-title-bars-match-is = Según el estilo ({ $name })
settings-title-bars-show = Mostrar
settings-title-bars-hide = Ocultar
settings-title-bars-sample-focused = Ventana con foco
settings-title-bars-sample-other = Otra ventana
settings-title-bars-toolkits = Las apps GTK y KDE usan el lado y los botones que elijas aquí.
find-title-bars = Barras de título
find-title-bars-words = decoraciones ventana botones cerrar minimizar maximizar semáforo izquierda derecha lado altura icono app sin foco gtk kde marco

section-windows = Ventanas
section-keyboard-and-touchpad = Teclado y touchpad
set-softcore-page-a-softcore-setting = Un ajuste de Softcore. Haz clic para verlo en la página de Softcore.
set-softcore-page-see-setting = Ver { $setting } en la página de Softcore

## What rivet-shell prints on the command line
cli-no-own-path = no se encontró este programa: { $error }
cli-couldnt-write = no se pudo escribir { $path }: { $error }
cli-couldnt-remove = no se pudo eliminar { $path }: { $error }
cli-no-systemctl = systemctl no está instalado, así que aquí no hay servicio que configurar
cli-systemctl-failed = systemctl --user { $args } falló: { $error }
cli-service-not-installed = el servicio no está instalado para este usuario
cli-added = Se añadió { $path }
cli-removed = Se eliminó { $path }
cli-service-added = Rivet Shell ahora se inicia con tu sesión. Quita su línea de la configuración de tu compositor y vuelve a iniciar sesión o ejecuta: { $command }
cli-service-removed = A partir de ahora, inicia Rivet Shell desde la configuración de tu compositor.
cli-settings-window-failed = no se pudo abrir la ventana de configuración: { $error }
cli-colors-made = Colores creados a partir de { $path }
cli-no-palette = no hay ninguna paleta llamada «{ $name }» (rivet-shell palette las muestra)
cli-already-running = ya se está ejecutando en esta sesión (rivet-shell msg quit lo detiene)
cli-plugin-what = ¿plugin qué? (list, available, install NAME, remove NAME)
cli-plugin-official = oficial
cli-plugin-third-party = de terceros
cli-plugin-needs = { $from }, necesita { $app }
cli-plugin-on = activado
cli-plugin-off = desactivado
cli-plugin-revoked = revocado: { $why }
cli-plugin-needs-mark = (necesita { $app })
cli-plugin-installed-mark = (instalado)
cli-plugin-none-shared = Todavía no se ha compartido ningún plugin.
cli-plugin-unknown = no hay ningún plugin compartido llamado { $name } (consulta rivet-shell plugin available)
cli-plugin-installed = Se instaló { $name } en { $folder }.
cli-plugin-turn-on = Actívalo en Configuración, Plugins.
cli-greeter-fallback = No se pudo iniciar { $path } ({ $error }), así que la pantalla de inicio de sesión se ejecuta desde Rivet Shell.
cli-greeter-unknown = rivet-shell greeter no reconoce { $word }. Ejecútalo sin nada más para la pantalla de inicio de sesión, o con --setup.
cli-greeter-no-folder = No se pudo crear { $path } ({ $error }). Ejecútalo con sudo.
cli-greeter-made = Se creó { $path }. El Rivet Shell de cada persona dejará ahí su fondo de pantalla y su aspecto.
cli-greeter-config = Para usar la pantalla de inicio de sesión, define la sesión predeterminada de greetd en { $file }:
cli-greeter-after = Después cambia tu fondo de pantalla (o reinicia Rivet Shell) para que deje el tuyo, y reinicia greetd.

## Printers

printers-program-is-missing = { $program } no está instalado
printers-took-too-long = El sistema de impresión tardó demasiado en responder
printers-it-didnt-work = No ha funcionado
printers-the-server-refused = El servidor de impresión lo ha rechazado: tu cuenta necesita permisos de administrador en él
printers-needs-an-administrator-without-pkexec = Esto requiere un administrador y pkexec no está instalado
printers-needs-an-administrators-password = Esto requiere la contraseña de un administrador
printers-no-driver-for-it = No hay ningún controlador instalado para esta impresora
printers-demo-office = Láser de la oficina
printers-demo-study = Estudio
printers-demo-photo = Tinta para fotos

## Settings: printers

set-printers-ready = Lista
set-printers-printing = Imprimiendo
set-printers-paused = En pausa
set-printers-offline = Sin conexión
set-printers-out-of-paper = Sin papel
set-printers-needs-attention = Requiere atención
set-printers-default = Predeterminada
set-printers-waiting = En espera
set-printers-set-as-default = Predeterminar
set-printers-pause-printer = Pausar impresora
set-printers-resume-printer = Reanudar impresora
set-printers-print-test-page = Imprimir página de prueba
set-printers-advanced-settings = Ajustes avanzados
set-printers-opens-cups-in-the-browser = Abre la página web de CUPS en el navegador.
set-printers-remove = Quitar
set-printers-remove-this-printer = ¿Quitar { $name }?
set-printers-keep-it = Conservar
set-printers-queue = Cola
set-printers-cancel-job = Cancelar trabajo
set-printers-pause-job = Pausar trabajo
set-printers-resume-job = Reanudar trabajo
set-printers-reading = Leyendo las impresoras…
set-printers-printing-needs-cups = CUPS, que se encarga de imprimir, no está instalado
set-printers-install-the-cups-package = Instala el paquete cups para añadir impresoras.
set-printers-cups-isnt-running = CUPS, que se encarga de imprimir, no está en marcha
set-printers-install-cups-then-start-it = Instala el paquete cups si falta y después inícialo.
set-printers-advanced-has-the-command = Cambia a Avanzado para ver el comando que lo inicia.
set-printers-start-cups = Iniciar CUPS
set-printers-no-printers-yet = Aún no hay impresoras. Añade una abajo.
set-printers-find-printers = Buscar impresoras
set-printers-looking = Buscando…
set-printers-find-as-administrator = Buscar como administrador
set-printers-finding-printers-needs-an-administrator = Aquí, buscar impresoras requiere la contraseña de un administrador.
set-printers-no-new-printers-found = No se han encontrado impresoras nuevas.
set-printers-add = Añadir
set-printers-address = Dirección de la impresora
set-printers-a-host-name-or-a-device-address = Un nombre como printer.local o una dirección completa como ipp://printer.local/ipp/print.
set-printers-adding = Añadiendo la impresora…

## Settings: printers, in the sidebar and search

settings-printers = Impresoras
set-nav-printers-their-queues-and-adding-one = Tus impresoras, sus colas y cómo añadir más
section-printers = Impresoras
section-add-a-printer = Añadir una impresora
find-printers = Impresoras
find-printers-words = imprimir impresión cups cola trabajo pausa papel predeterminada prueba quitar
find-add-a-printer = Añadir una impresora
find-add-a-printer-words = buscar red usb wifi ipp airprint instalar nueva

## Accessibility page
settings-accessibility = Accesibilidad
set-nav-contrast-text-size-and-motion = Contraste, tamaño del texto y movimiento
section-seeing = Vista
section-motion = Movimiento
set-access-high-contrast = Alto contraste
set-access-high-contrast-hint = Fondos lisos, texto con toda su fuerza y un borde en cada control.
set-access-text-size = Tamaño del texto
set-access-text-size-hint = Agranda el texto en las apps de Rivetsoft, además del tamaño propio de cada app.
set-access-reduce-motion = Reducir movimiento
set-access-reduce-motion-hint = Paneles, ventanas emergentes y ventanas aparecen y se van al instante en vez de deslizarse, fundirse o rebotar.
find-high-contrast = Alto contraste
find-high-contrast-words = accesibilidad contraste vista baja visión legible contorno negro blanco fuerte
find-larger-text = Texto más grande
find-larger-text-words = accesibilidad tamaño texto fuente escala más grande ampliar zoom vista
find-reduce-motion = Reducir movimiento
find-reduce-motion-words = accesibilidad animaciones movimiento mareo quieto deslizar fundido rebote
section-zoom = Zoom
section-typing = Escritura
set-access-zoom-keys = Super+Alt+8 lo activa o desactiva; Super+Alt+= y Super+Alt+- acercan y alejan.

## The Start Menu, and plugins' own popups

plugin-start-menu-name = Menú Inicio
plugin-start-menu-description = Tus apps, apps ancladas, archivos recientes y botones de apagado en un solo menú
start-menu-start = Inicio
start-menu-search-hint = Buscar apps y archivos
start-menu-pinned = Ancladas
start-menu-all-apps = Todas las Apps
start-menu-pins-go-here = Las apps ancladas aparecen aquí. Haz clic derecho en una app para anclarla.
start-menu-recent = Recientes
start-menu-recent-files-show-up-here = Los archivos que abras aparecen aquí.
start-menu-back = Atrás
start-menu-by-category = Categorías
start-menu-a-to-z = De la A a la Z
start-menu-pin-to-start = Anclar a Inicio
start-menu-unpin-from-start = Desanclar de Inicio
view-type-to-search = Escribe para buscar
view-apps = Apps
view-other-results = Otros resultados
view-drag-or-ctrl-arrows-to-move = Arrástrala, o pulsa Ctrl y una flecha, para moverla
view-category-accessories = Accesorios
view-category-development = Desarrollo
view-category-education = Educación
view-category-games = Juegos
view-category-graphics = Gráficos
view-category-internet = Internet
view-category-office = Oficina
view-category-science = Ciencia
view-category-sound-and-video = Sonido y vídeo
view-category-settings = Configuración
view-category-system = Sistema
view-category-other = Otras
set-plugins-needs-a-newer-rivet-shell = Necesita un Rivet Shell más reciente
plugin-slot-from = { $label } ({ $plugin })
set-plugins-asks-for = Pide: { $list }
set-plugins-permission-apps = tus apps
set-plugins-permission-launch = abrir apps y archivos
set-plugins-permission-pins = las apps ancladas al dock
set-plugins-permission-recent = los archivos recientes
set-plugins-permission-user = tu nombre y tu foto
set-plugins-permission-power = bloquear y los botones de apagado
set-plugins-permission-keys = la tecla Super
osk-name = Teclado en pantalla
osk-keys = Teclas
osk-shift = Mayús
osk-ctrl = Ctrl
osk-caps = Bloq
osk-caps-lock = Bloq Mayús
osk-escape = Escape
osk-backspace = Retroceso
osk-tab = Tabulador
osk-enter = Intro
osk-space = Espacio
osk-left = Izquierda
osk-right = Derecha
osk-up = Arriba
osk-down = Abajo
osk-home = Inicio
osk-end = Fin
osk-page-up = Re Pág
osk-page-down = Av Pág
osk-insert = Insertar
osk-delete = Suprimir
osk-page-up-short = RePág
osk-page-down-short = AvPág
osk-insert-short = Ins
osk-delete-short = Supr
osk-letters = Letras
osk-symbols = Símbolos
osk-smaller = Teclas más pequeñas
osk-larger = Teclas más grandes
osk-dock = Acoplar en la parte inferior
osk-float = Flotar
osk-hide = Ocultar el teclado
osk-move = Mover el teclado
osk-no-typing = Este escritorio no acepta la escritura de un teclado en pantalla.
osk-no-layout = No se pudo leer la distribución del teclado, así que el teclado en pantalla no tiene teclas que mostrar.
bar-on-screen-keyboard = Teclado en pantalla
item-keyboard = Teclado
item-keyboard-about = Muestra u oculta el teclado en pantalla.
section-on-screen-keyboard = Teclado en pantalla
find-on-screen-keyboard = Teclado en pantalla
find-on-screen-keyboard-words = accesibilidad teclado virtual táctil escribir clic teclas puntero ratón permanencia pegajosas
set-access-osk = Teclado en pantalla
set-access-osk-hint = Escribe haciendo clic en teclas en la pantalla. Añade el elemento Teclado en la página Paneles para mostrarlo y ocultarlo.
set-access-osk-auto = Mostrar cuando un campo de texto esté listo para escribir
set-access-osk-float = Flotar en lugar de acoplarse abajo
set-access-osk-size = Tamaño de las teclas
set-access-osk-dwell = Escribir dejando el puntero sobre una tecla
set-access-osk-dwell-hint = Para escribir sin pulsar un botón.
set-access-osk-dwell-time = Esperar
set-access-osk-seconds = { $seconds } s
item-input-source = Fuente de entrada
item-input-source-about = El método de entrada o la distribución de teclado en uso. Haz clic para cambiar.
section-input-methods = Métodos de entrada
find-input-methods = Métodos de entrada
find-input-methods-words = ime fcitx5 ibus chino japonés coreano pinyin mozc hangul cjk idioma teclado escribir xmodifiers
set-input-none = Instala fcitx5 o IBus para escribir en chino, japonés o coreano.
set-input-running = { $name } está en ejecución
set-input-not-running = { $name } está instalado, pero no en ejecución
set-input-start = Iniciar { $name } con la sesión
set-input-start-hint = Se inicia al iniciar sesión, y las apps X11 también pueden usarlo.
set-input-configure = Configurar…

## Rivet Lockbox: the keyring's password window and the Passwords page

keyring-unlock-collection = Desbloquear { $collection }
keyring-choose-a-password-for-collection = Elige una contraseña para { $collection }
keyring-change-the-password-for-collection = Cambiar la contraseña de { $collection }
keyring-app-wants-to-use-your-saved-passwords = { $app } quiere usar tus contraseñas guardadas.
keyring-an-app-wants-to-use-your-saved-passwords = Una app quiere usar tus contraseñas guardadas.
keyring-use-your-login-password-to-unlock-it-when-you-log-in = Usa tu contraseña de inicio de sesión y se desbloqueará al iniciar sesión.
keyring-apps-keep-their-saved-passwords = Tus contraseñas guardadas se quedan como están.
keyring-password = Contraseña
keyring-new-password = Contraseña nueva
keyring-new-password-again = Repite la contraseña nueva
keyring-wrong-password-try-again = Esa contraseña no era correcta. Inténtalo de nuevo.
keyring-the-passwords-didnt-match = Las contraseñas no coinciden. Inténtalo de nuevo.
keyring-unlock = Desbloquear
keyring-next = Siguiente
keyring-create = Crear
keyring-change = Cambiar
settings-passwords = Contraseñas
set-nav-saved-passwords-and-when-they-lock = Contraseñas guardadas y cuándo se bloquean
section-saved-passwords = Contraseñas guardadas
section-keyring = Llavero
find-saved-passwords = Contraseñas guardadas
find-saved-passwords-words = llavero secretos lockbox copiar borrar buscar desbloquear
find-keyring-password = Contraseña del llavero
find-keyring-password-words = cambiar contraseña bloquear ahora pantalla suspender lockbox
set-passwords-reading = Leyendo tus contraseñas guardadas…
set-passwords-the-keyring-isnt-running = No se pudo conectar con Rivet Lockbox.
set-passwords-other-keyring-answers = { $other } gestiona ahora las contraseñas guardadas, así que las apps no guardan nuevas aquí.
set-passwords-import-passwords = Importar contraseñas
set-passwords-importing = Importando… { $other } puede pedir su contraseña en su propia ventana.
set-passwords-imported-counts = Importadas: { $added }. Ya estaban aquí: { $here }.
set-passwords-search = Buscar contraseñas
set-passwords-none-yet = Aún no hay contraseñas guardadas. Aparecen aquí cuando una app guarda una.
set-passwords-locked = Bloqueado
set-passwords-unlock = Desbloquear
set-passwords-untitled = Sin nombre
set-passwords-copy = Copiar
set-passwords-delete = Borrar
set-passwords-copy-password = Copiar contraseña
set-passwords-keep = Conservar
set-passwords-it-leaves-the-clipboard-after-30-seconds = Sale del portapapeles a los 30 segundos.
set-passwords-apps-will-ask-for-it-again = La app que la guardó la volverá a pedir.
set-passwords-copied-cleared-in-30-seconds = Copiada. Sale del portapapeles en 30 segundos.
set-passwords-changed-date = Cambiada el { $date }
set-passwords-that-didnt-work = Eso no funcionó. Inténtalo de nuevo.
set-passwords-change-password = Cambiar contraseña
set-passwords-lock-now = Bloquear ahora
set-passwords-lock-when-the-screen-locks = Bloquear cuando se bloquea la pantalla
set-passwords-lock-before-the-computer-sleeps = Bloquear antes de que el equipo se suspenda

## The desktop portal's questions (src/portal)
portal-allow = Permitir
portal-deny = Denegar
portal-open = Abrir
portal-open-file = Abrir «{ $file }»
portal-open-link = Abrir enlace
portal-open-with = Abrir con
portal-choose-app = Elige una app para abrirlo.
portal-no-apps = Ninguna app de este equipo puede abrir esto. Instala una que pueda e inténtalo de nuevo.
portal-share = Compartir
portal-share-details = ¿Compartir tu nombre y tu foto con { $app }?
portal-share-details-unnamed = ¿Compartir tu nombre y tu foto con esta app?
portal-share-details-line = Podrá mostrar quién eres, pero no verá tu contraseña.
portal-add = Añadir
portal-add-launcher = ¿Añadir «{ $name }» a tus apps?
portal-launcher-web = Una app web de { $target }.
portal-launcher-app = { $app } lo añade al lanzador.
portal-launcher-unnamed = Una app la está añadiendo al lanzador.
portal-launcher-name = Nombre
portal-print = Imprimir
portal-print-title = Imprimir
portal-print-named = Imprimir «{ $title }»
portal-print-no-printers = Aún no hay impresoras. Añade una en Configuración, en la página Impresoras.
portal-print-printer = Impresora
portal-print-copies = Copias
portal-print-pages = Páginas
portal-print-all = Todas
portal-print-some = Algunas
portal-print-paper = Papel
portal-print-orientation = Orientación
portal-print-portrait = Vertical
portal-print-landscape = Horizontal
portal-print-color = Color
portal-print-in-color = Color
portal-print-black-and-white = Blanco y Negro
portal-print-two-sided = A doble cara
portal-print-one-sided = No
portal-print-long-edge = Borde Largo
portal-print-short-edge = Borde Corto
settings-privacy = Privacidad
set-nav-what-apps-may-do-and-the-apps-they-added = Qué pueden hacer las apps y las apps que añadieron
section-app-permissions = Permisos de apps
section-added-apps = Apps añadidas
find-app-permissions = Permisos de apps
find-app-permissions-words = privacidad portal flatpak sandbox permitir denegar captura fondo cámara micrófono ubicación segundo plano preguntar restablecer
find-added-apps = Apps añadidas
find-added-apps-words = app web lanzador acceso directo portal navegador instalar quitar
find-notifications-from-each-app = Notificaciones de cada app
find-notifications-from-each-app-words = portal flatpak app silenciar bloquear permitir desactivar
set-privacy-screenshots = Hacer capturas sin preguntar
set-privacy-wallpaper = Poner el fondo de pantalla
set-privacy-notifications = Mostrar notificaciones
set-privacy-background = Funcionar en segundo plano
set-privacy-location = Ver tu ubicación
set-privacy-camera = Usar la cámara
set-privacy-microphone = Usar el micrófono
set-privacy-speakers = Reproducir sonido
set-privacy-unsandboxed = Apps fuera de un sandbox
set-privacy-none-asked = Ninguna app ha preguntado aún.
set-privacy-ask-again = Preguntar de Nuevo
set-privacy-ask-again-hint = Olvidar esta respuesta, para que la app pregunte la próxima vez.
set-privacy-allowed = Permitido
set-privacy-not-allowed = No permitido
set-privacy-couldnt = No se pudieron leer ni cambiar los permisos de apps: { $e }
set-privacy-no-launchers = Ninguna app ha añadido una aún.
set-privacy-remove-launcher = Quitar { $name }
set-privacy-launchers-hint = Apps web y accesos directos que tu navegador y otras apps añadieron al lanzador.
set-privacy-no-notifying-apps = Aquí aparecen las apps que envían notificaciones a través del escritorio.
portal-always-files = Abrir siempre este tipo de archivo con ella
portal-always-links = Abrir siempre enlaces como este con ella



## Settings: system services

sysbus-not-allowed = No se cambió porque no se dio la contraseña.
set-search-menu-search = Buscar
set-search-menu-nothing-matches = No hay coincidencias.

## Settings: Date & Time

settings-date-time = Fecha y hora
set-nav-the-clock-and-time-zone = El reloj y la zona horaria
section-clock = Reloj
section-time = Hora
section-time-zone = Zona horaria
set-datetime-time = Formato horario
set-datetime-24-hour = 24 horas
set-datetime-12-hour = 12 horas
set-datetime-date = Fecha
set-datetime-no-date = Sin fecha
set-datetime-custom = Personalizado
set-datetime-shows-as = Se muestra así
set-datetime-automatic-time = Ajustar la hora automáticamente
set-datetime-no-time-service = No hay ningún servicio de hora instalado.
set-datetime-automatic-zone = Ajustar la zona horaria automáticamente
set-datetime-automatic-zone-about = Envía tu ubicación aproximada a Open-Meteo para hallar la zona.
set-datetime-zone = Zona horaria
set-datetime-reading = Leyendo…
set-datetime-manual = Fecha y hora
set-datetime-year = Año
set-datetime-month = Mes
set-datetime-day = Día
set-datetime-hour = Hora
set-datetime-minute = Minuto
set-datetime-set-time = Ajustar hora
find-time-and-date-format = Formato de hora y fecha
find-time-and-date-format-words = 24 horas 12 horas am pm reloj panel
find-set-the-time-automatically = Ajustar la hora automáticamente
find-set-the-time-automatically-words = reloj red ntp sincronizar
find-time-zone = Zona horaria
find-time-zone-words = ciudad región ubicación horario de verano

## Settings: Region & Language

settings-region-language = Región e idioma
set-nav-language-and-formats = Tu idioma y formatos
section-language = Idioma
section-whole-computer = Todo el equipo
set-region-language = Idioma
set-region-formats = Formatos
set-region-computers = Como el equipo
set-region-same-as-language = Como el idioma
set-region-next-sign-in = Se aplica la próxima vez que inicies sesión.
set-region-installed-only = Solo aparecen los idiomas instalados en este equipo.
set-region-not-set = Sin definir
set-region-use-for-everyone = Usar para todos
set-region-everyone-about = También se usa en cuentas nuevas y en la pantalla de acceso.
set-region-reading = Leyendo…
find-language = Idioma
find-language-words = región traducción inglés alemán francés español japonés chino
find-formats = Formatos
find-formats-words = números fechas moneda dinero papel unidades región

## Settings: your account and other users

accounts-wrong-password = La contraseña actual no es correcta.
accounts-password-not-changed = No se cambió la contraseña.
set-user-page-name = Nombre
set-user-page-save = Guardar
section-password = Contraseña
set-user-page-current-password = Contraseña actual
set-user-page-new-password = Contraseña
set-user-page-change-to = Contraseña nueva
set-user-page-new-password-again = Repite la contraseña
set-user-page-passwords-differ = Las contraseñas no coinciden.
set-user-page-change-password = Cambiar contraseña
set-user-page-password-changed = Contraseña cambiada.
section-other-users = Otros usuarios
set-user-page-no-other-users = Todavía no hay otros usuarios.
set-user-page-administrator = Administrador
set-user-page-remove-user = Quitar a { $name }
set-user-page-remove-question = ¿Quitar a { $name }? Puedes conservar sus archivos o eliminarlos. Los archivos eliminados no se pueden recuperar.
set-user-page-keep-files = Quitar y conservar archivos
set-user-page-delete-files = Quitar y eliminar archivos
set-user-page-cancel = Cancelar
set-user-page-add-user = Añadir usuario
set-user-page-username = Nombre de usuario
set-user-page-username-taken = Ese nombre de usuario ya existe.
set-user-page-username-rule = Usa minúsculas, cifras, - y _, empezando por una letra.
set-user-page-add = Añadir
find-change-your-password = Cambiar tu contraseña
find-change-your-password-words = inicio de sesión cuenta
find-other-users = Otros usuarios
find-other-users-words = añadir quitar cuenta administrador personas

## Settings: keyboard, mouse, touchpad, pen and touch

nav-input = Entrada
settings-keyboard = Teclado
settings-mouse = Ratón
settings-touchpad = Panel táctil
settings-pen-touch = Lápiz y pantalla táctil
set-nav-layouts-typing-and-input-methods = Distribuciones, escritura y métodos de entrada
set-nav-pointer-buttons-and-scrolling = Puntero, botones y desplazamiento
set-nav-taps-scrolling-and-gestures = Toques, desplazamiento y gestos
set-nav-which-screen-pens-and-touch-work-on = En qué pantalla actúan el lápiz y el tacto
section-layouts = Distribuciones
section-special-keys = Teclas especiales
section-pointer = Puntero
section-scrolling = Desplazamiento
section-clicking = Clics
section-gestures = Gestos
section-pen-tablet = Tableta gráfica
section-touchscreen = Pantalla táctil
set-inputs-add-layout = Añadir distribución…
set-inputs-remove-layout = Quitar { $name }
set-inputs-up = Subir
set-inputs-down = Bajar
set-inputs-switch-with = Cambiar de distribución con
set-inputs-no-shortcut = Sin atajo
set-inputs-both-shifts = Las dos teclas Mayús
set-inputs-per-window = Recordar la distribución de cada ventana
set-inputs-repeat-delay = Espera antes de repetir
set-inputs-repeat-speed = Velocidad de repetición
set-inputs-try-it = Pruébalo
set-inputs-hold-a-key = Mantén pulsada una tecla
set-inputs-numlock = Bloq Num activado al iniciar sesión
set-inputs-compose = Tecla Componer
set-inputs-caps-usual = Bloq Mayús
set-inputs-caps-escape = Escape
set-inputs-caps-control = Ctrl
set-inputs-caps-swap = Intercambiar con Escape
set-inputs-caps-off = Desactivada
set-inputs-none = Ninguna
set-inputs-custom = Personalizado
set-inputs-right-alt = Alt derecha
set-inputs-right-ctrl = Ctrl derecha
set-inputs-menu-key = Tecla Menú
set-inputs-right-super = Super derecha
set-inputs-speed = Velocidad
set-inputs-acceleration = Aceleración
set-inputs-default = Predeterminada
set-inputs-adaptive = Adaptativa
set-inputs-flat = Constante
set-inputs-primary-button = Botón principal
set-inputs-left = Izquierdo
set-inputs-right = Derecho
set-inputs-middle-paste = Pegar con el botón central
set-inputs-natural-scrolling = Desplazamiento natural
set-inputs-wheel-speed = Velocidad de la rueda
set-inputs-off-while-typing = Ignorar al escribir
set-inputs-tap-to-click = Tocar para hacer clic
set-inputs-tap-and-drag = Tocar y arrastrar
set-inputs-right-click = Clic derecho
set-inputs-by-corner = Esquina inferior derecha
set-inputs-two-fingers = Dos dedos
set-inputs-scroll-with = Desplazar con
set-inputs-the-edge = El borde
set-inputs-gestures = Gestos
set-inputs-three-fingers = Tres dedos arriba y abajo
set-inputs-workspaces = Cambiar de espacio de trabajo
set-inputs-overview = Abrir la vista general
set-inputs-gesture-speed = Velocidad de los gestos
set-inputs-display = Pantalla
set-inputs-automatic = Automática
set-inputs-middle-click = Clic central
set-inputs-back = Atrás
set-inputs-forward = Adelante
set-inputs-nothing = Nada
set-inputs-lower-button = Botón inferior del lápiz
set-inputs-upper-button = Botón superior del lápiz
find-keyboard-layouts = Distribuciones de teclado
find-keyboard-layouts-words = idioma variante cambiar
find-key-repeat = Repetición de teclas
find-key-repeat-words = espera velocidad mantener bloq num
find-caps-lock-and-compose-key = Bloq Mayús y tecla Componer
find-caps-lock-and-compose-key-words = acentos caracteres especiales
find-mouse-speed = Velocidad del ratón
find-mouse-speed-words = puntero sensibilidad aceleración zurdo pegar
find-mouse-scrolling = Desplazamiento del ratón
find-mouse-scrolling-words = rueda dirección invertir
find-tap-to-click = Tocar para hacer clic
find-tap-to-click-words = panel táctil arrastrar clic derecho
find-touchpad-scrolling = Desplazamiento del panel táctil
find-touchpad-scrolling-words = dos dedos borde
find-touchpad-gestures = Gestos del panel táctil
find-touchpad-gestures-words = deslizar tres dedos
find-pen-tablet = Tableta gráfica
find-pen-tablet-words = dibujo lápiz botones pantalla
find-touchscreen = Pantalla táctil
find-touchscreen-words = tacto pantalla
settings-startup-apps = Apps al inicio
set-nav-apps-that-open-when-you-sign-in = Apps que se abren al iniciar sesión
set-startup-none = No se abre nada al iniciar sesión.
set-startup-remove = Quitar { $name }
set-startup-add-app = Añadir una app
set-startup-add-command = Añadir un comando
set-startup-name = Nombre
set-startup-command = Comando
set-startup-add = Añadir
section-startup-apps = Apps al inicio
section-add = Añadir
find-startup-apps = Apps al inicio
find-startup-apps-words = inicio automático iniciar sesión arranque abrir
find-add-a-startup-app = Añadir una app al inicio
find-add-a-startup-app-words = inicio automático comando script ejecutar al iniciar sesión
settings-login-screen = Pantalla de inicio de sesión
set-nav-what-you-see-before-you-sign-in = Lo que ves antes de iniciar sesión
set-login-update = Actualiza Rivet Greeter para cambiar esto.
set-login-set-up = Configurar
set-login-use = Usar Rivet Greeter
set-login-on = Rivet Greeter es tu pantalla de inicio de sesión.
set-login-other = Este equipo arranca con otra pantalla de inicio de sesión.
set-login-undo = Deshacer el último cambio
set-login-follow = Usar mi fondo y mis colores
set-login-desktop = Escritorio
set-login-last-used = El último usado
set-login-auto = Iniciar sesión automáticamente
set-login-auto-other = Inicia automáticamente la sesión de { $name }
set-login-show = Mostrar a { $name }
login-not-installed = Rivet Greeter no está instalado.
section-login-screen = Pantalla de inicio de sesión
section-signing-in = Inicio de sesión
section-people = Personas
find-login-screen = Pantalla de inicio de sesión
find-login-screen-words = greeter acceso greetd gestor de pantalla login
find-login-screen-wallpaper = Fondo de la pantalla de inicio de sesión
find-login-screen-wallpaper-words = greeter fondo colores tema antes de iniciar sesión
find-automatic-login = Inicio de sesión automático
find-automatic-login-words = autologin sin contraseña sesión predeterminada escritorio
find-users-on-the-login-screen = Usuarios en la pantalla de inicio de sesión
find-users-on-the-login-screen-words = ocultar cuenta lista mostrar personas
set-updates-tray = Mantener Rivet Manager en la bandeja
set-updates-tray-hint = Se inicia al iniciar sesión y muestra un punto cuando hay actualizaciones listas.
set-updates-notify = Enviar una notificación cuando haya actualizaciones listas
set-updates-look-for = Buscar actualizaciones
set-updates-only-at-sign-in = solo al iniciar sesión
set-updates-every-day = cada día
set-updates-every-hours = cada { $count } horas
set-updates-stable = Stable
set-updates-alpha = Alpha
set-updates-edge = Edge
set-updates-stable-hint = Las apps que aún no tienen versión estable reciben sus versiones alfa.
set-updates-alpha-hint = Las versiones alfa de cada app, en cuanto salen.
set-updates-edge-hint = El código más nuevo de cada app, compilado cada noche. Puede fallar.
set-updates-other = { $updater } actualiza este sistema.
set-updates-open = Abrir { $updater }
set-updates-system-on = Actualizar el sistema desde Rivet Manager
set-updates-mixtape = Una sola actualización cubre los paquetes del sistema, el escritorio Rivetsoft y las aplicaciones Flatpak.
set-updates-through = Las actualizaciones pasan por { $program }, y las aplicaciones Flatpak se actualizan con ellas.
set-updates-needs-packagekit = Necesita PackageKit, que no está instalado aquí.
set-updates-image = Este sistema se actualiza como una imagen entera, así que Rivet Manager le deja las actualizaciones.
set-updates-live = Una sesión en vivo no se actualiza. Las actualizaciones del sistema empiezan cuando esté instalado.
settings-updates = Actualizaciones
section-system-updates = Actualizaciones del sistema
section-tray = Bandeja
section-versions = Versiones
set-updates-manager = Abrir Rivet Manager
set-nav-how-updates-arrive-and-which-versions-you-get = Cómo llegan las actualizaciones y qué versiones recibes
find-system-updates = Actualizaciones del sistema
find-system-updates-words = actualizar paquetes flatpak pacman rivet manager
find-update-tray-icon = Icono de actualizaciones en la bandeja
find-update-tray-icon-words = notificación buscar frecuencia rivet manager
find-update-channel = Canal de actualizaciones
find-update-channel-words = estable alfa edge nocturna preliminar versiones
cli-help-settings-updates = Abrir la configuración en la página Actualizaciones

## AI tools

help-mcp = Ofrecer sus herramientas a asistentes de IA por la entrada y salida estándar
prefs-tools-about = Qué pueden usar los asistentes de IA y cuándo preguntan
settings-ai-tools = Herramientas de IA
find-ai-tools = Herramientas de IA
find-ai-tools-words = asistente mcp claude codex chatgpt agente automatización permitir preguntar permiso copiar configuración
tool-status = Ver el estado del escritorio
tool-status-about = Ver el volumen, el brillo, lo que suena, la red, la batería y si están activados No molestar, la luz nocturna y mantener despierto.
tool-set_volume = Ajustar el volumen
tool-set_volume-about = Ajustar lo alto que suena el equipo, o silenciarlo.
tool-set_brightness = Ajustar el brillo
tool-set_brightness-about = Ajustar el brillo de la pantalla del propio equipo.
tool-control_media = Controlar lo que suena
tool-control_media-about = Reproducir, pausar, detener o saltar en el reproductor que muestra el panel.
tool-turn = Activar o desactivar un ajuste rápido
tool-turn-about = Activar o desactivar No molestar, la luz nocturna o mantener despierto.
tool-set_wallpaper = Cambiar el fondo de pantalla
tool-set_wallpaper-about = Poner una imagen en el escritorio y actualizar los colores creados a partir del fondo.
tool-lock_screen = Bloquear la pantalla
tool-lock_screen-about = Bloquear la pantalla, igual que la tecla de bloqueo de la persona.

## AI tools: notifications

tool-list_notifications = Leer las notificaciones
tool-list_notifications-about = Leer las notificaciones de la lista del panel, las más recientes primero.
