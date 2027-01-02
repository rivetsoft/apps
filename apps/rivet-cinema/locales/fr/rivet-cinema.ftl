# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-cinema --help, and what it prints. Keep the command, its options and FILE, FOLDER, PLAYLIST as they are; the descriptions are lined up after them by the program.

help-title = Rivet Cinema : lisez des vidéos et de la musique depuis des fichiers et des dossiers
help-usage = Utilisation :
help-desktop-entry = Ajouter Rivet Cinema au lanceur d’apps (pour cet utilisateur)
help-help = Cette aide
help-version = La version
cli-added = { $path } ajouté
help-open-empty = Ouvrir sans rien lire : ouvrez des fichiers ou déposez-les
help-play =
    Lire ceux-ci (un dossier lit tout son contenu). Si
    Rivet Cinema est déjà ouvert, ils sont ajoutés à sa file
help-new-window = Lire ceux-ci dans une fenêtre à part
help-libmpv =
    Rivet Cinema lit via libmpv. Installez mpv-libs (Fedora), libmpv2 (Debian, Ubuntu),
    libmpv1 (Ubuntu 22.04) ou mpv (Arch) s’il manque.

## Errors on the command line, after "rivet-cinema: ". Clauses in lower case. $error is the system's reason.

error-no-program = programme introuvable : { $error }
error-write = impossible d’écrire { $path } : { $error }
error-unknown-option = option inconnue { $option } (voir --help)
error-window = impossible d’ouvrir la fenêtre : { $error }
error-settings = impossible d’enregistrer les réglages : { $error }
error-mpris = les commandes de lecture du bureau n’atteindront pas Rivet Cinema : { $error }

## The window title, and what the system is told while a video plays.

window-title = { $title } – Rivet Cinema
inhibit-reason = Lecture d’une vidéo

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Fichier
menu-edit = Édition
menu-view = Affichage
menu-help = Aide
menu-button = Menu
menu-playback = Lecture
menu-play = Lire
menu-pause = Pause
menu-speed = Vitesse
menu-repeat = Répéter
repeat-off = Non
repeat-queue = La file
repeat-one = Celui-ci
menu-shuffle = Aléatoire
menu-audio = Audio
menu-subtitles = Sous-titres
subs-off = Désactivés
subs-add = Ajouter un fichier de sous-titres…
subs-earlier = Plus tôt
subs-later = Plus tard
subs-delay = Décalage { $delay } s
audio-none = Pas d’audio

## Tracks: how a menu and Details name each one.

track-number = Piste { $id }
track-titled = { $title } ({ $language })
track-forced = { $track }, forcés
lang-en = Anglais
lang-fr = Français
lang-de = Allemand
lang-es = Espagnol
lang-it = Italien
lang-pt = Portugais
lang-nl = Néerlandais
lang-sv = Suédois
lang-pl = Polonais
lang-ru = Russe
lang-ja = Japonais
lang-zh = Chinois
lang-ko = Coréen
lang-ar = Arabe
lang-hi = Hindi

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Ouvrir un fichier…
action-open_folder = Ouvrir un dossier…
action-details = Détails
action-play_pause = Lire ou mettre en pause
action-previous = Précédent
action-next = Suivant
action-start_over = Recommencer
action-slower = Plus lent
action-faster = Plus rapide
action-normal_speed = Vitesse normale
action-volume_up = Monter le volume
action-volume_down = Baisser le volume
action-mute = Couper le son
action-back_5 = Reculer de 5 secondes
action-forward_5 = Avancer de 5 secondes
action-back_10 = Reculer de 10 secondes
action-forward_10 = Avancer de 10 secondes
action-back_1 = Reculer d’1 seconde
action-forward_1 = Avancer d’1 seconde
action-back_30 = Reculer de 30 secondes
action-forward_30 = Avancer de 30 secondes
action-frame_back = Une image en arrière
action-frame_forward = Une image en avant
action-next_audio = Piste audio suivante
action-next_subtitles = Sous-titres suivants
action-subtitles_earlier = Sous-titres plus tôt
action-subtitles_later = Sous-titres plus tard
action-queue = File d’attente
action-on_top = Garder au premier plan
action-menu_bar = Afficher la barre de menus
action-about = À propos de Rivet Cinema

## Keyboard page: groups of Rivet Cinema's own, and keys that can't be changed.

group-playback = Lecture
group-seek = Navigation
group-audio-and-subtitles = Audio et sous-titres
key-go-to-a-tenth-of-the-way = Aller à un dixième du parcours
keys-0-to-9 = 0 à 9
key-leave-full-screen-or-the-small-window = Quitter le plein écran ou la petite fenêtre

## The controls under the video. Tooltips, and names for screen readers.

tip-play = Lire
tip-pause = Pause
tip-play-space = Lire (Space)
tip-pause-space = Pause (Space)
tip-previous = Précédent
tip-next = Suivant
tip-mute = Couper le son
tip-unmute = Rétablir le son
tip-full-screen = Plein écran
tip-leave-full-screen = Quitter le plein écran
tip-on-top = Garder au premier plan dans une petite fenêtre
tip-queue = File d’attente
tip-subtitles = Sous-titres
tip-audio = Piste audio
tip-speed = Vitesse
tip-speed-keys = Vitesse ({ $keys })
keys-and = { $first } et { $second }
speed-name = Vitesse, { $speed }
speed = { $speed }×
volume-name = Volume
volume-tip = Volume { $percent } %
seek-name = Position
seek-chapter = { $time }  ·  { $chapter }
repeat-tip-off = Répéter : non
repeat-tip-queue = Répéter : la file
repeat-tip-one = Répéter : celui-ci
repeat-tip = Répéter
shuffle-on = Aléatoire : oui
shuffle-off = Aléatoire : non
described-space = Space

## The video.

video-name = Vidéo
video-ended = Lu jusqu’à la fin de la file
video-no-opengl = Cette fenêtre ne peut pas afficher de vidéo : elle n’a pas d’OpenGL.
pip-name = Vidéo dans une petite fenêtre
pip-described = Space le met en pause. Escape revient à la grande fenêtre.
drop-title = Déposez pour lire
drop-line = Les dossiers et les listes rejoignent la file.
empty-title = Aucune lecture
empty-line = Ouvrez une vidéo, de la musique ou un dossier, ou déposez-le ici.
empty-open = Ouvrir un fichier…
empty-no-mpv = Rivet Cinema a besoin de libmpv pour lire quoi que ce soit

## The queue beside the video.

queue-title = File d’attente
queue-files = { $count ->
    [one] { $count } fichier
   *[other] { $count } fichiers
}
queue-clear = Vider
queue-clear-tip = Vide la file ; la lecture s’arrête
queue-empty-title = Rien dans la file
queue-empty-line = Ouvrez des fichiers ou un dossier, ou déposez-les ici.
queue-row-described = Enter le lit. Delete le retire. Alt avec Up ou Down le déplace.

## Messages at the bottom for a few seconds. $error is why, from the player.

said-speed = Vitesse { $speed }
said-subtitles = Sous-titres : { $track }
said-audio = Audio : { $track }
said-track-off = Désactivés
said-sub-delay = Décalage des sous-titres { $delay } s
said-nothing = Rien à lire ici.
said-resumed = Reprise à { $time }. Appuyez sur Home pour recommencer.
error-subtitles = Impossible de charger ces sous-titres.
error-play = Impossible de lire { $name }.

## The file picker.

picker-file = Ouvrir une vidéo ou un fichier audio
picker-folder = Ouvrir un dossier
picker-subtitles = Ajouter un fichier de sous-titres

## Details: a window of the file's tracks, size and length. Row names are narrow.

details-title = Détails
details-file = Fichier
details-length = Durée
details-picture = Image
details-cover = Pochette
details-video = Vidéo
details-audio = Audio
details-subtitles = Sous-titres
details-track-codec = { $track }, { $codec }
details-track-external = { $track }, depuis un fichier à part
meta-title = Titre
meta-artist = Artiste
meta-album = Album
meta-date = Date
meta-genre = Genre

## Preferences.

prefs-appearance-about = Couleurs, style et taille du texte
prefs-keyboard-about = Les touches et ce qu’elles font
prefs-playback = Lecture
prefs-tracks = Audio et sous-titres
prefs-playback-about = Où les fichiers démarrent, et comment la vidéo est décodée
prefs-tracks-about = Quelles pistes sont lues, et la taille des sous-titres
prefs-card-playback = Lecture
prefs-resume = Reprendre là où vous vous étiez arrêté
prefs-resume-hint = Pour les fichiers de plus d’une minute.
prefs-hardware = Décoder la vidéo avec la carte graphique
prefs-hardware-hint = Désactivez-le si la vidéo affiche des blocs, des images vertes ou rien du tout.
prefs-languages = Langues
prefs-audio-langs = Langues audio
prefs-sub-langs = Langues des sous-titres
prefs-langs-hint = Codes de langue, le premier choix d’abord.
prefs-subtitles = Sous-titres
prefs-sub-size = Taille des sous-titres
prefs-window = Fenêtre
prefs-menubar = Afficher la barre de menus
about-line = Lisez des vidéos et de la musique.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Servir ses outils aux assistants IA, sur l’entrée et la sortie standard
prefs-tools-about = Ce que les assistants IA peuvent utiliser, et quand ils demandent
tool-now_playing = Voir ce qui est en lecture
tool-now_playing-about = Obtenir le titre, l’artiste et le fichier que lit Rivet Cinema, où en est la lecture et sa durée.
tool-list_queue = Lister la file d’attente
tool-list_queue-about = Voir les fichiers de la file de Rivet Cinema, dans l’ordre, et celui en cours de lecture.
tool-play_files = Lire des fichiers
tool-play_files-about = Lit des fichiers vidéo ou musicaux, des dossiers ou des listes dans Rivet Cinema, ou les ajoute à la fin de la file.
tool-control_playback = Contrôler la lecture
tool-control_playback-about = Lire, mettre en pause, arrêter, passer ou se déplacer dans Rivet Cinema tant qu’il est ouvert.
