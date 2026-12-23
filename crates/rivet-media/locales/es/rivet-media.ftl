# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Facts under a preview

fact-format = Formato
fact-dimensions = Dimensiones
fact-color = Color
fact-megapixels = Megapíxeles
fact-lines = Líneas
fact-words = Palabras
fact-characters = Caracteres
fact-encoding = Codificación
fact-line-endings = Finales de línea
fact-title = Título
fact-author = Autor
fact-pages = Páginas
fact-artist = Artista
fact-album = Álbum
fact-duration = Duración
fact-resolution = Resolución
fact-frame-rate = Fotogramas por segundo
fact-sample-rate = Frecuencia de muestreo
fact-codec = Códec
format-scalable = Vectorial escalable
dimensions-pixels = { $width } × { $height } píxeles
megapixels = { $n } MP
encoding-other = Otra (no UTF-8)
too-large = Demasiado grande para la vista previa
needs-ffmpeg-video = Instala ffmpeg para ver vistas previas de vídeos
needs-ffmpeg-details = Instala ffmpeg para ver los detalles
document-locked = Protegido con contraseña

## The light box

close-esc = Cerrar (Esc)
open-with-other = Abrir con otra aplicación…
open-return = { $action } (Return)
pause = Pausar
play-muted = Reproducir (sin sonido)
no-preview = No hay vista previa de este archivo
previous-arrow = Anterior (flecha izquierda)
next-arrow = Siguiente (flecha derecha)

## Pictures

color-depth = { $colors }, { $bits } bits
color-gray = Escala de grises
color-gray-alpha = Escala de grises con transparencia
color-rgb = RGB
color-rgb-alpha = RGB con transparencia
format-picture = Imagen
format-svg = Dibujo SVG
format-raw = RAW de cámara (su vista previa)
picture-too-big = Este archivo es demasiado grande para abrirlo como imagen.
picture-gone = Esta imagen ya no está.
picture-no-permission = No tienes permiso para abrir esta imagen.
picture-unreadable = No se pudo leer esta imagen ({ $error }).
picture-damaged = Esta imagen está dañada o incompleta ({ $error }).
picture-unknown-kind = Este tipo de imagen no se puede abrir.
picture-needs-tools = Instala las herramientas de libheif, ImageMagick o ffmpeg para abrir imágenes { $format }.
picture-kind-unreadable = No se pudo leer esta imagen { $format }.
drawing-unreadable = No se pudo leer este dibujo ({ $error }).
drawing-too-big = Este dibujo es demasiado grande para mostrarlo.
raw-no-picture = Este archivo RAW no contiene ninguna imagen que se pueda mostrar.
raw-unreadable = No se pudo leer la imagen dentro de este archivo RAW.
picture-shrunk = Se muestra más pequeña de lo que es: la tarjeta gráfica no puede mostrarla entera de una vez.
picture-frames-cut = Solo se muestran los primeros { $count } fotogramas: la animación es demasiado larga para guardarla en memoria.

## Camera details

exif-camera = Cámara
exif-lens = Objetivo
exif-taken = Tomada
exif-exposure = Exposición
exif-aperture = Apertura
exif-iso = ISO
exif-focal-length = Distancia focal
exif-focal-full-frame = { $focal } ({ $mm } mm en formato completo)
exif-flash = Flash
exif-flash-fired = Disparado
exif-flash-off = No se disparó
exif-location = Ubicación
exif-software = Software
exif-artist = Autor
exif-copyright = Copyright

## Playback through libmpv (Rivet Cinema): when it can't play, what to install and why.

mpv-missing = Instala mpv-libs (Fedora), libmpv2 (Debian, Ubuntu), libmpv1 (Ubuntu 22.04) o mpv (Arch) para reproducir vídeo y audio.
mpv-turned-off = RIVET_CINEMA_NO_MPV está definido.
mpv-player-only = El reproductor mpv está instalado, pero no libmpv, su biblioteca.
mpv-not-found = No se encontró libmpv en este ordenador.
mpv-wont-open = { $name } está instalado pero no se pudo abrir. { $error }
mpv-wont-start = libmpv está instalado, pero mpv no se ha iniciado.
mpv-too-old = Esta libmpv es demasiado antigua para Rivet Cinema: no tiene { $name }.
