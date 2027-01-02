# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-cinema --help, and what it prints. Keep the command, its options and FILE, FOLDER, PLAYLIST as they are; the descriptions are lined up after them by the program.

help-title = Rivet Cinema: reproduza vídeos e músicas de arquivos e pastas
help-usage = Uso:
help-desktop-entry = Adicionar o Rivet Cinema ao lançador de apps (para este usuário)
help-help = Esta ajuda
help-version = A versão
cli-added = { $path } adicionado
help-open-empty = Abrir sem tocar nada: abra arquivos ou solte-os aqui
help-play =
    Tocar estes (uma pasta toca tudo o que há nela). Com o
    Rivet Cinema já aberto, eles entram na fila
help-new-window = Tocar estes numa janela própria
help-libmpv =
    O Rivet Cinema toca pelo libmpv. Instale mpv-libs (Fedora), libmpv2 (Debian, Ubuntu),
    libmpv1 (Ubuntu 22.04) ou mpv (Arch) se ele não estiver lá.

## Errors on the command line, after "rivet-cinema: ". Clauses in lower case. $error is the system's reason.

error-no-program = não foi possível encontrar este programa: { $error }
error-write = não foi possível gravar { $path }: { $error }
error-unknown-option = opção desconhecida { $option } (veja --help)
error-window = não foi possível abrir a janela: { $error }
error-settings = não foi possível salvar as configurações: { $error }
error-mpris = os controles de mídia da área de trabalho não vão chegar ao Rivet Cinema: { $error }

## The window title, and what the system is told while a video plays.

window-title = { $title } – Rivet Cinema
inhibit-reason = Tocando um vídeo

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Arquivo
menu-edit = Editar
menu-view = Exibir
menu-help = Ajuda
menu-button = Menu
menu-playback = Reprodução
menu-play = Tocar
menu-pause = Pausar
menu-speed = Velocidade
menu-repeat = Repetir
repeat-off = Desligado
repeat-queue = A fila
repeat-one = Este
menu-shuffle = Aleatório
menu-audio = Áudio
menu-subtitles = Legendas
subs-off = Desligadas
subs-add = Adicionar arquivo de legendas…
subs-earlier = Antes
subs-later = Depois
subs-delay = Atraso { $delay } s
audio-none = Sem áudio

## Tracks: how a menu and Details name each one.

track-number = Faixa { $id }
track-titled = { $title } ({ $language })
track-forced = { $track }, forçadas
lang-en = Inglês
lang-fr = Francês
lang-de = Alemão
lang-es = Espanhol
lang-it = Italiano
lang-pt = Português
lang-nl = Holandês
lang-sv = Sueco
lang-pl = Polonês
lang-ru = Russo
lang-ja = Japonês
lang-zh = Chinês
lang-ko = Coreano
lang-ar = Árabe
lang-hi = Hindi

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Abrir arquivo…
action-open_folder = Abrir pasta…
action-details = Detalhes
action-play_pause = Tocar ou pausar
action-previous = Anterior
action-next = Próximo
action-start_over = Recomeçar
action-slower = Mais devagar
action-faster = Mais rápido
action-normal_speed = Velocidade normal
action-volume_up = Aumentar volume
action-volume_down = Diminuir volume
action-mute = Silenciar
action-back_5 = Voltar 5 segundos
action-forward_5 = Avançar 5 segundos
action-back_10 = Voltar 10 segundos
action-forward_10 = Avançar 10 segundos
action-back_1 = Voltar 1 segundo
action-forward_1 = Avançar 1 segundo
action-back_30 = Voltar 30 segundos
action-forward_30 = Avançar 30 segundos
action-frame_back = Um quadro atrás
action-frame_forward = Um quadro à frente
action-next_audio = Próxima faixa de áudio
action-next_subtitles = Próximas legendas
action-subtitles_earlier = Legendas antes
action-subtitles_later = Legendas depois
action-queue = Fila
action-on_top = Manter no topo
action-menu_bar = Mostrar a barra de menus
action-about = Sobre o Rivet Cinema

## Keyboard page: groups of Rivet Cinema's own, and keys that can't be changed.

group-playback = Reprodução
group-seek = Navegar
group-audio-and-subtitles = Áudio e legendas
key-go-to-a-tenth-of-the-way = Ir para um décimo do caminho
keys-0-to-9 = 0 a 9
key-leave-full-screen-or-the-small-window = Sair da tela cheia ou da janela pequena

## The controls under the video. Tooltips, and names for screen readers.

tip-play = Tocar
tip-pause = Pausar
tip-play-space = Tocar (Space)
tip-pause-space = Pausar (Space)
tip-previous = Anterior
tip-next = Próximo
tip-mute = Silenciar
tip-unmute = Ativar som
tip-full-screen = Tela cheia
tip-leave-full-screen = Sair da tela cheia
tip-on-top = Manter no topo numa janela pequena
tip-queue = Fila
tip-subtitles = Legendas
tip-audio = Faixa de áudio
tip-speed = Velocidade
tip-speed-keys = Velocidade ({ $keys })
keys-and = { $first } e { $second }
speed-name = Velocidade, { $speed }
speed = { $speed }×
volume-name = Volume
volume-tip = Volume { $percent }%
seek-name = Posição
seek-chapter = { $time }  ·  { $chapter }
repeat-tip-off = Repetir: desligado
repeat-tip-queue = Repetir: a fila
repeat-tip-one = Repetir: este
repeat-tip = Repetir
shuffle-on = Aleatório: ligado
shuffle-off = Aleatório: desligado
described-space = Space

## The video.

video-name = Vídeo
video-ended = Tocou até o fim da fila
video-no-opengl = Esta janela não pode mostrar vídeo: ela não tem OpenGL.
pip-name = Vídeo numa janela pequena
pip-described = Space pausa. Escape volta para a janela inteira.
drop-title = Solte para tocar
drop-line = Pastas e playlists entram na fila.
empty-title = Nada tocando
empty-line = Abra um vídeo, uma música ou uma pasta, ou solte aqui.
empty-open = Abrir arquivo…
empty-no-mpv = O Rivet Cinema precisa do libmpv para tocar

## The queue beside the video.

queue-title = Fila
queue-files = { $count ->
    [one] { $count } arquivo
   *[other] { $count } arquivos
}
queue-clear = Limpar
queue-clear-tip = Esvazia a fila; o que está tocando para
queue-empty-title = Nada na fila
queue-empty-line = Abra arquivos ou uma pasta, ou solte aqui.
queue-row-described = Enter toca. Delete remove. Alt com Up ou Down move.

## Messages at the bottom for a few seconds. $error is why, from the player.

said-speed = Velocidade { $speed }
said-subtitles = Legendas: { $track }
said-audio = Áudio: { $track }
said-track-off = Desligadas
said-sub-delay = Atraso das legendas { $delay } s
said-nothing = Não há nada para tocar ali.
said-resumed = Começou em { $time }. Aperte Home para recomeçar.
error-subtitles = Não foi possível carregar essas legendas.
error-play = Não foi possível tocar { $name }.

## The file picker.

picker-file = Abrir um vídeo ou arquivo de música
picker-folder = Abrir uma pasta
picker-subtitles = Adicionar um arquivo de legendas

## Details: a window of the file's tracks, size and length. Row names are narrow.

details-title = Detalhes
details-file = Arquivo
details-length = Duração
details-picture = Imagem
details-cover = Capa
details-video = Vídeo
details-audio = Áudio
details-subtitles = Legendas
details-track-codec = { $track }, { $codec }
details-track-external = { $track }, de um arquivo próprio
meta-title = Título
meta-artist = Artista
meta-album = Álbum
meta-date = Data
meta-genre = Gênero

## Preferences.

prefs-appearance-about = Cores, estilo e tamanho do texto
prefs-keyboard-about = As teclas e o que elas fazem
prefs-playback = Reprodução
prefs-tracks = Áudio e legendas
prefs-playback-about = Onde os arquivos começam e como o vídeo é decodificado
prefs-tracks-about = Quais faixas tocam e o tamanho das legendas
prefs-card-playback = Reprodução
prefs-resume = Começar de onde parou
prefs-resume-hint = Para arquivos com mais de um minuto.
prefs-hardware = Decodificar vídeo com a placa de vídeo
prefs-hardware-hint = Desligue se o vídeo mostrar blocos, quadros verdes ou nada.
prefs-languages = Idiomas
prefs-audio-langs = Idiomas do áudio
prefs-sub-langs = Idiomas das legendas
prefs-langs-hint = Códigos de idioma, o preferido primeiro.
prefs-subtitles = Legendas
prefs-sub-size = Tamanho das legendas
prefs-window = Janela
prefs-menubar = Mostrar a barra de menus
about-line = Toque vídeos e músicas.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Oferecer suas ferramentas a assistentes de IA pela entrada e saída padrão
prefs-tools-about = O que assistentes de IA podem usar e quando perguntam
tool-now_playing = Ver o que está tocando
tool-now_playing-about = Obter o título, o artista e o arquivo que o Rivet Cinema está tocando, em que ponto está e quanto dura.
tool-list_queue = Listar a fila
tool-list_queue-about = Ver os arquivos da fila do Rivet Cinema, em ordem, e qual está tocando.
tool-play_files = Reproduzir arquivos
tool-play_files-about = Reproduz arquivos de vídeo ou música, pastas ou listas no Rivet Cinema, ou os adiciona ao fim da fila.
tool-control_playback = Controlar a reprodução
tool-control_playback-about = Tocar, pausar, parar, pular ou avançar no Rivet Cinema enquanto ele está aberto.
