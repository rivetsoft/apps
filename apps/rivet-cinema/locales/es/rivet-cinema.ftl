# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-cinema --help, and what it prints. Keep the command, its options and FILE, FOLDER, PLAYLIST as they are; the descriptions are lined up after them by the program.

help-title = Rivet Cinema: reproduce vídeos y música desde archivos y carpetas
help-usage = Uso:
help-desktop-entry = Añadir Rivet Cinema al lanzador de apps (para este usuario)
help-help = Esta ayuda
help-version = La versión
cli-added = Añadido { $path }
help-open-empty = Abrir sin reproducir nada: abre archivos o suéltalos aquí
help-play =
    Reproducir estos (una carpeta reproduce todo lo que contiene). Con
    Rivet Cinema ya abierto, se añaden a su cola
help-new-window = Reproducir estos en una ventana aparte
help-libmpv =
    Rivet Cinema reproduce con libmpv. Instala mpv-libs (Fedora), libmpv2 (Debian, Ubuntu),
    libmpv1 (Ubuntu 22.04) o mpv (Arch) si no está.

## Errors on the command line, after "rivet-cinema: ". Clauses in lower case. $error is the system's reason.

error-no-program = no se encontró este programa: { $error }
error-write = no se pudo escribir { $path }: { $error }
error-unknown-option = opción desconocida { $option } (ver --help)
error-window = no se pudo abrir la ventana: { $error }
error-settings = no se pudieron guardar los ajustes: { $error }
error-mpris = los controles de reproducción del escritorio no llegarán a Rivet Cinema: { $error }

## The window title, and what the system is told while a video plays.

window-title = { $title } – Rivet Cinema
inhibit-reason = Reproduciendo un vídeo

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Archivo
menu-edit = Editar
menu-view = Ver
menu-help = Ayuda
menu-button = Menú
menu-playback = Reproducción
menu-play = Reproducir
menu-pause = Pausa
menu-speed = Velocidad
menu-repeat = Repetir
repeat-off = No
repeat-queue = La cola
repeat-one = Este
menu-shuffle = Aleatorio
menu-audio = Audio
menu-subtitles = Subtítulos
subs-off = Desactivados
subs-add = Añadir archivo de subtítulos…
subs-earlier = Antes
subs-later = Después
subs-delay = Retraso { $delay } s
audio-none = Sin audio

## Tracks: how a menu and Details name each one.

track-number = Pista { $id }
track-titled = { $title } ({ $language })
track-forced = { $track }, forzados
lang-en = Inglés
lang-fr = Francés
lang-de = Alemán
lang-es = Español
lang-it = Italiano
lang-pt = Portugués
lang-nl = Neerlandés
lang-sv = Sueco
lang-pl = Polaco
lang-ru = Ruso
lang-ja = Japonés
lang-zh = Chino
lang-ko = Coreano
lang-ar = Árabe
lang-hi = Hindi

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Abrir archivo…
action-open_folder = Abrir carpeta…
action-details = Detalles
action-play_pause = Reproducir o pausar
action-previous = Anterior
action-next = Siguiente
action-start_over = Desde el principio
action-slower = Más lento
action-faster = Más rápido
action-normal_speed = Velocidad normal
action-volume_up = Subir volumen
action-volume_down = Bajar volumen
action-mute = Silenciar
action-back_5 = Atrás 5 segundos
action-forward_5 = Adelante 5 segundos
action-back_10 = Atrás 10 segundos
action-forward_10 = Adelante 10 segundos
action-back_1 = Atrás 1 segundo
action-forward_1 = Adelante 1 segundo
action-back_30 = Atrás 30 segundos
action-forward_30 = Adelante 30 segundos
action-frame_back = Un fotograma atrás
action-frame_forward = Un fotograma adelante
action-next_audio = Siguiente pista de audio
action-next_subtitles = Siguientes subtítulos
action-subtitles_earlier = Subtítulos antes
action-subtitles_later = Subtítulos después
action-queue = Cola
action-on_top = Mantener encima
action-menu_bar = Mostrar la barra de menús
action-about = Acerca de Rivet Cinema

## Keyboard page: groups of Rivet Cinema's own, and keys that can't be changed.

group-playback = Reproducción
group-seek = Buscar posición
group-audio-and-subtitles = Audio y subtítulos
key-go-to-a-tenth-of-the-way = Ir a una décima parte del recorrido
keys-0-to-9 = 0 a 9
key-leave-full-screen-or-the-small-window = Salir de la pantalla completa o la ventana pequeña

## The controls under the video. Tooltips, and names for screen readers.

tip-play = Reproducir
tip-pause = Pausa
tip-play-space = Reproducir (Space)
tip-pause-space = Pausa (Space)
tip-previous = Anterior
tip-next = Siguiente
tip-mute = Silenciar
tip-unmute = Activar sonido
tip-full-screen = Pantalla completa
tip-leave-full-screen = Salir de pantalla completa
tip-on-top = Mantener encima en una ventana pequeña
tip-queue = Cola
tip-subtitles = Subtítulos
tip-audio = Pista de audio
tip-speed = Velocidad
tip-speed-keys = Velocidad ({ $keys })
keys-and = { $first } y { $second }
speed-name = Velocidad, { $speed }
speed = { $speed }×
volume-name = Volumen
volume-tip = Volumen { $percent } %
seek-name = Posición
seek-chapter = { $time }  ·  { $chapter }
repeat-tip-off = Repetir: no
repeat-tip-queue = Repetir: la cola
repeat-tip-one = Repetir: este
repeat-tip = Repetir
shuffle-on = Aleatorio: sí
shuffle-off = Aleatorio: no
described-space = Space

## The video.

video-name = Vídeo
video-ended = Se reprodujo hasta el final de la cola
video-no-opengl = Esta ventana no puede mostrar vídeo: no tiene OpenGL.
pip-name = Vídeo en una ventana pequeña
pip-described = Space lo pausa. Escape vuelve a la ventana completa.
drop-title = Suelta para reproducir
drop-line = Las carpetas y listas se añaden a la cola.
empty-title = No se reproduce nada
empty-line = Abre un vídeo, música o una carpeta, o suéltalo aquí.
empty-open = Abrir archivo…
empty-no-mpv = Rivet Cinema necesita libmpv para reproducir

## The queue beside the video.

queue-title = Cola
queue-files = { $count ->
    [one] { $count } archivo
   *[other] { $count } archivos
}
queue-clear = Vaciar
queue-clear-tip = Vacía la cola; lo que suena se detiene
queue-empty-title = Nada en la cola
queue-empty-line = Abre archivos o una carpeta, o suéltalos aquí.
queue-row-described = Enter lo reproduce. Delete lo quita. Alt con Up o Down lo mueve.

## Messages at the bottom for a few seconds. $error is why, from the player.

said-speed = Velocidad { $speed }
said-subtitles = Subtítulos: { $track }
said-audio = Audio: { $track }
said-track-off = Desactivados
said-sub-delay = Retraso de subtítulos { $delay } s
said-nothing = No hay nada que reproducir ahí.
said-resumed = Empezó en { $time }. Pulsa Home para empezar de nuevo.
error-subtitles = No se pudieron cargar esos subtítulos.
error-play = No se pudo reproducir { $name }.

## The file picker.

picker-file = Abrir un vídeo o un archivo de música
picker-folder = Abrir una carpeta
picker-subtitles = Añadir un archivo de subtítulos

## Details: a window of the file's tracks, size and length. Row names are narrow.

details-title = Detalles
details-file = Archivo
details-length = Duración
details-picture = Imagen
details-cover = Portada
details-video = Vídeo
details-audio = Audio
details-subtitles = Subtítulos
details-track-codec = { $track }, { $codec }
details-track-external = { $track }, de un archivo aparte
meta-title = Título
meta-artist = Artista
meta-album = Álbum
meta-date = Fecha
meta-genre = Género

## Preferences.

prefs-appearance-about = Colores, estilo y tamaño del texto
prefs-keyboard-about = Las teclas y lo que hacen
prefs-playback = Reproducción
prefs-tracks = Audio y subtítulos
prefs-playback-about = Dónde empiezan los archivos y cómo se decodifica el vídeo
prefs-tracks-about = Qué pistas suenan y el tamaño de los subtítulos
prefs-card-playback = Reproducción
prefs-resume = Empezar donde lo dejaste
prefs-resume-hint = Para archivos de más de un minuto.
prefs-hardware = Decodificar el vídeo con la tarjeta gráfica
prefs-hardware-hint = Desactívalo si el vídeo muestra bloques, fotogramas verdes o nada.
prefs-languages = Idiomas
prefs-audio-langs = Idiomas de audio
prefs-sub-langs = Idiomas de subtítulos
prefs-langs-hint = Códigos de idioma, el preferido primero.
prefs-subtitles = Subtítulos
prefs-sub-size = Tamaño de subtítulos
prefs-window = Ventana
prefs-menubar = Mostrar la barra de menús
about-line = Reproduce vídeos y música.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Ofrecer sus herramientas a asistentes de IA por la entrada y salida estándar
prefs-tools-about = Qué pueden usar los asistentes de IA y cuándo preguntan
tool-now_playing = Ver qué se está reproduciendo
tool-now_playing-about = Obtener el título, el artista y el archivo que reproduce Rivet Cinema, por dónde va y cuánto dura.
tool-list_queue = Listar la cola
tool-list_queue-about = Ver los archivos de la cola de Rivet Cinema, en orden, y cuál se está reproduciendo.
tool-play_files = Reproducir archivos
tool-play_files-about = Reproduce archivos de vídeo o música, carpetas o listas en Rivet Cinema, o los añade al final de la cola.
tool-control_playback = Controlar la reproducción
tool-control_playback-about = Reproducir, pausar, detener, saltar o buscar en Rivet Cinema mientras está abierto.
