# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Facts under a preview

fact-format = Format
fact-dimensions = Dimensions
fact-color = Couleurs
fact-megapixels = Mégapixels
fact-lines = Lignes
fact-words = Mots
fact-characters = Caractères
fact-encoding = Encodage
fact-line-endings = Fins de ligne
fact-title = Titre
fact-author = Auteur
fact-pages = Pages
fact-artist = Artiste
fact-album = Album
fact-duration = Durée
fact-resolution = Résolution
fact-frame-rate = Images par seconde
fact-sample-rate = Fréquence d’échantillonnage
fact-codec = Codec
format-scalable = Vectoriel redimensionnable
dimensions-pixels = { $width } × { $height } pixels
megapixels = { $n } Mpx
encoding-other = Autre (pas UTF-8)
too-large = Trop volumineux pour un aperçu
needs-ffmpeg-video = Installez ffmpeg pour voir l’aperçu des vidéos
needs-ffmpeg-details = Installez ffmpeg pour voir les détails
document-locked = Protégé par un mot de passe

## The light box

close-esc = Fermer (Esc)
open-with-other = Ouvrir avec une autre application…
open-return = { $action } (Return)
pause = Pause
play-muted = Lire (sans le son)
no-preview = Pas d’aperçu pour ce fichier
previous-arrow = Précédent (flèche gauche)
next-arrow = Suivant (flèche droite)

## Pictures

color-depth = { $colors }, { $bits } bits
color-gray = Niveaux de gris
color-gray-alpha = Niveaux de gris avec transparence
color-rgb = RVB
color-rgb-alpha = RVB avec transparence
format-picture = Image
format-svg = Dessin SVG
format-raw = RAW d’appareil photo (son aperçu)
picture-too-big = Ce fichier est trop volumineux pour être ouvert comme image.
picture-gone = Cette image n’est plus là.
picture-no-permission = Vous n’avez pas l’autorisation d’ouvrir cette image.
picture-unreadable = Impossible de lire cette image ({ $error }).
picture-damaged = Cette image est endommagée ou incomplète ({ $error }).
picture-unknown-kind = Ce type d’image ne peut pas être ouvert.
picture-needs-tools = Installez les outils de libheif, ImageMagick ou ffmpeg pour ouvrir les images { $format }.
picture-kind-unreadable = Impossible de lire cette image { $format }.
drawing-unreadable = Impossible de lire ce dessin ({ $error }).
drawing-too-big = Ce dessin est trop grand pour être affiché.
raw-no-picture = Ce fichier RAW ne contient aucune image affichable.
raw-unreadable = Impossible de lire l’image contenue dans ce fichier RAW.
picture-shrunk = Affichée plus petite qu’elle ne l’est : elle dépasse ce que la carte graphique peut afficher d’un coup.
picture-frames-cut = Seules les { $count } premières images sont affichées : l’animation est trop longue pour tenir en mémoire.

## Camera details

exif-camera = Appareil
exif-lens = Objectif
exif-taken = Prise le
exif-exposure = Exposition
exif-aperture = Ouverture
exif-iso = ISO
exif-focal-length = Focale
exif-focal-full-frame = { $focal } ({ $mm } mm en plein format)
exif-flash = Flash
exif-flash-fired = Déclenché
exif-flash-off = Non déclenché
exif-location = Lieu
exif-software = Logiciel
exif-artist = Auteur
exif-copyright = Copyright

## Playback through libmpv (Rivet Cinema): when it can't play, what to install and why.

mpv-missing = Installez mpv-libs (Fedora), libmpv2 (Debian, Ubuntu), libmpv1 (Ubuntu 22.04) ou mpv (Arch) pour lire la vidéo et l’audio.
mpv-turned-off = RIVET_CINEMA_NO_MPV est défini.
mpv-player-only = Le lecteur mpv est installé, mais pas libmpv, sa bibliothèque.
mpv-not-found = Aucune libmpv n’a été trouvée sur cet ordinateur.
mpv-wont-open = { $name } est installé mais ne s’ouvre pas. { $error }
mpv-wont-start = libmpv est installé mais mpv ne démarre pas.
mpv-too-old = Cette libmpv est trop ancienne pour Rivet Cinema : elle n’a pas { $name }.
