# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Facts under a preview

fact-format = Formato
fact-dimensions = Dimensões
fact-color = Cor
fact-megapixels = Megapixels
fact-lines = Linhas
fact-words = Palavras
fact-characters = Caracteres
fact-encoding = Codificação
fact-line-endings = Finais de linha
fact-title = Título
fact-author = Autor
fact-pages = Páginas
fact-artist = Artista
fact-album = Álbum
fact-duration = Duração
fact-resolution = Resolução
fact-frame-rate = Quadros por segundo
fact-sample-rate = Taxa de amostragem
fact-codec = Codec
format-scalable = Vetor escalável
dimensions-pixels = { $width } × { $height } pixels
megapixels = { $n } MP
encoding-other = Outra (não UTF-8)
too-large = Grande demais para pré-visualizar
needs-ffmpeg-video = Instale o ffmpeg para pré-visualizar vídeos
needs-ffmpeg-details = Instale o ffmpeg para ver os detalhes
document-locked = Protegido por senha

## The light box

close-esc = Fechar (Esc)
open-with-other = Abrir com outro aplicativo…
open-return = { $action } (Return)
pause = Pausar
play-muted = Reproduzir (sem som)
no-preview = Sem pré-visualização para este arquivo
previous-arrow = Anterior (seta para a esquerda)
next-arrow = Próximo (seta para a direita)

## Pictures

color-depth = { $colors }, { $bits } bits
color-gray = Tons de cinza
color-gray-alpha = Tons de cinza com transparência
color-rgb = RGB
color-rgb-alpha = RGB com transparência
format-picture = Imagem
format-svg = Desenho SVG
format-raw = RAW de câmera (sua pré-visualização)
picture-too-big = Este arquivo é grande demais para abrir como imagem.
picture-gone = Esta imagem não está mais lá.
picture-no-permission = Você não tem permissão para abrir esta imagem.
picture-unreadable = Não foi possível ler esta imagem ({ $error }).
picture-damaged = Esta imagem está danificada ou incompleta ({ $error }).
picture-unknown-kind = Este tipo de imagem não pode ser aberto.
picture-needs-tools = Instale as ferramentas do libheif, o ImageMagick ou o ffmpeg para abrir imagens { $format }.
picture-kind-unreadable = Não foi possível ler esta imagem { $format }.
drawing-unreadable = Não foi possível ler este desenho ({ $error }).
drawing-too-big = Este desenho é grande demais para mostrar.
raw-no-picture = Este arquivo RAW não tem nenhuma imagem que possa ser mostrada.
raw-unreadable = Não foi possível ler a imagem dentro deste arquivo RAW.
picture-shrunk = Mostrada menor do que é: é maior do que a placa de vídeo consegue mostrar de uma vez.
picture-frames-cut = Só os primeiros { $count } quadros são mostrados: a animação é longa demais para manter na memória.

## Camera details

exif-camera = Câmera
exif-lens = Lente
exif-taken = Tirada em
exif-exposure = Exposição
exif-aperture = Abertura
exif-iso = ISO
exif-focal-length = Distância focal
exif-focal-full-frame = { $focal } ({ $mm } mm em full-frame)
exif-flash = Flash
exif-flash-fired = Disparou
exif-flash-off = Não disparou
exif-location = Local
exif-software = Software
exif-artist = Autor
exif-copyright = Copyright

## Playback through libmpv (Rivet Cinema): when it can't play, what to install and why.

mpv-missing = Instale mpv-libs (Fedora), libmpv2 (Debian, Ubuntu), libmpv1 (Ubuntu 22.04) ou mpv (Arch) para tocar vídeo e áudio.
mpv-turned-off = RIVET_CINEMA_NO_MPV está definido.
mpv-player-only = O player mpv está instalado, mas não a libmpv, sua biblioteca.
mpv-not-found = Nenhuma libmpv foi encontrada neste computador.
mpv-wont-open = { $name } está instalado, mas não abriu. { $error }
mpv-wont-start = A libmpv está instalada, mas o mpv não iniciou.
mpv-too-old = Esta libmpv é antiga demais para o Rivet Cinema: ela não tem { $name }.
