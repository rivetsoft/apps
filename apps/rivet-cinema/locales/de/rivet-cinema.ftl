# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-cinema --help, and what it prints. Keep the command, its options and FILE, FOLDER, PLAYLIST as they are; the descriptions are lined up after them by the program.

help-title = Rivet Cinema: Videos und Musik aus Dateien und Ordnern abspielen
help-usage = Aufruf:
help-desktop-entry = Rivet Cinema zum App-Starter hinzufügen (für diesen Benutzer)
help-help = Diese Hilfe
help-version = Die Version
cli-added = { $path } hinzugefügt
help-open-empty = Ohne Wiedergabe öffnen: Dateien öffnen oder hineinziehen
help-play =
    Diese abspielen (ein Ordner spielt alles darin ab). Ist
    Rivet Cinema schon offen, kommen sie in seine Warteschlange
help-new-window = Diese in einem eigenen Fenster abspielen
help-libmpv =
    Rivet Cinema spielt über libmpv ab. Installiere mpv-libs (Fedora), libmpv2 (Debian, Ubuntu),
    libmpv1 (Ubuntu 22.04) oder mpv (Arch), falls es fehlt.

## Errors on the command line, after "rivet-cinema: ". Clauses in lower case. $error is the system's reason.

error-no-program = dieses Programm wurde nicht gefunden: { $error }
error-write = { $path } konnte nicht geschrieben werden: { $error }
error-unknown-option = unbekannte Option { $option } (siehe --help)
error-window = das Fenster konnte nicht geöffnet werden: { $error }
error-settings = die Einstellungen konnten nicht gespeichert werden: { $error }
error-mpris = die Wiedergabesteuerung des Desktops erreicht Rivet Cinema nicht: { $error }

## The window title, and what the system is told while a video plays.

window-title = { $title } – Rivet Cinema
inhibit-reason = Ein Video wird abgespielt

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Datei
menu-edit = Bearbeiten
menu-view = Ansicht
menu-help = Hilfe
menu-button = Menü
menu-playback = Wiedergabe
menu-play = Abspielen
menu-pause = Pause
menu-speed = Tempo
menu-repeat = Wiederholen
repeat-off = Aus
repeat-queue = Die Warteschlange
repeat-one = Dieses
menu-shuffle = Zufällig
menu-audio = Audio
menu-subtitles = Untertitel
subs-off = Aus
subs-add = Untertiteldatei hinzufügen …
subs-earlier = Früher
subs-later = Später
subs-delay = Verzögerung { $delay } s
audio-none = Kein Ton

## Tracks: how a menu and Details name each one.

track-number = Spur { $id }
track-titled = { $title } ({ $language })
track-forced = { $track }, erzwungen
lang-en = Englisch
lang-fr = Französisch
lang-de = Deutsch
lang-es = Spanisch
lang-it = Italienisch
lang-pt = Portugiesisch
lang-nl = Niederländisch
lang-sv = Schwedisch
lang-pl = Polnisch
lang-ru = Russisch
lang-ja = Japanisch
lang-zh = Chinesisch
lang-ko = Koreanisch
lang-ar = Arabisch
lang-hi = Hindi

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Datei öffnen …
action-open_folder = Ordner öffnen …
action-details = Details
action-play_pause = Abspielen oder pausieren
action-previous = Vorheriges
action-next = Nächstes
action-start_over = Von vorn
action-slower = Langsamer
action-faster = Schneller
action-normal_speed = Normales Tempo
action-volume_up = Lauter
action-volume_down = Leiser
action-mute = Stumm
action-back_5 = 5 Sekunden zurück
action-forward_5 = 5 Sekunden vor
action-back_10 = 10 Sekunden zurück
action-forward_10 = 10 Sekunden vor
action-back_1 = 1 Sekunde zurück
action-forward_1 = 1 Sekunde vor
action-back_30 = 30 Sekunden zurück
action-forward_30 = 30 Sekunden vor
action-frame_back = Ein Bild zurück
action-frame_forward = Ein Bild vor
action-next_audio = Nächste Tonspur
action-next_subtitles = Nächste Untertitel
action-subtitles_earlier = Untertitel früher
action-subtitles_later = Untertitel später
action-queue = Warteschlange
action-on_top = Im Vordergrund halten
action-menu_bar = Menüleiste anzeigen
action-about = Über Rivet Cinema

## Keyboard page: groups of Rivet Cinema's own, and keys that can't be changed.

group-playback = Wiedergabe
group-seek = Springen
group-audio-and-subtitles = Audio und Untertitel
key-go-to-a-tenth-of-the-way = Zu einem Zehntel springen
keys-0-to-9 = 0 bis 9
key-leave-full-screen-or-the-small-window = Vollbild oder kleines Fenster verlassen

## The controls under the video. Tooltips, and names for screen readers.

tip-play = Abspielen
tip-pause = Pause
tip-play-space = Abspielen (Space)
tip-pause-space = Pause (Space)
tip-previous = Vorheriges
tip-next = Nächstes
tip-mute = Stumm
tip-unmute = Ton an
tip-full-screen = Vollbild
tip-leave-full-screen = Vollbild verlassen
tip-on-top = In kleinem Fenster im Vordergrund halten
tip-queue = Warteschlange
tip-subtitles = Untertitel
tip-audio = Tonspur
tip-speed = Tempo
tip-speed-keys = Tempo ({ $keys })
keys-and = { $first } und { $second }
speed-name = Tempo, { $speed }
speed = { $speed }×
volume-name = Lautstärke
volume-tip = Lautstärke { $percent } %
seek-name = Position
seek-chapter = { $time }  ·  { $chapter }
repeat-tip-off = Wiederholen: aus
repeat-tip-queue = Wiederholen: Warteschlange
repeat-tip-one = Wiederholen: dieses
repeat-tip = Wiederholen
shuffle-on = Zufällig: an
shuffle-off = Zufällig: aus
described-space = Space

## The video.

video-name = Video
video-ended = Bis zum Ende der Warteschlange abgespielt
video-no-opengl = Dieses Fenster kann kein Video zeigen: Es hat kein OpenGL.
pip-name = Video in kleinem Fenster
pip-described = Space pausiert. Escape führt zurück zum großen Fenster.
drop-title = Zum Abspielen loslassen
drop-line = Ordner und Playlists kommen in die Warteschlange.
empty-title = Nichts wird abgespielt
empty-line = Öffne ein Video, Musik oder einen Ordner oder zieh es hierher.
empty-open = Datei öffnen …
empty-no-mpv = Rivet Cinema braucht libmpv zum Abspielen

## The queue beside the video.

queue-title = Warteschlange
queue-files = { $count ->
    [one] { $count } Datei
   *[other] { $count } Dateien
}
queue-clear = Leeren
queue-clear-tip = Leert die Warteschlange; die Wiedergabe stoppt
queue-empty-title = Nichts in der Warteschlange
queue-empty-line = Öffne Dateien oder einen Ordner oder zieh sie hierher.
queue-row-described = Enter spielt es ab. Delete entfernt es. Alt mit Up oder Down verschiebt es.

## Messages at the bottom for a few seconds. $error is why, from the player.

said-speed = Tempo { $speed }
said-subtitles = Untertitel: { $track }
said-audio = Audio: { $track }
said-track-off = Aus
said-sub-delay = Untertitel-Verzögerung { $delay } s
said-nothing = Dort gibt es nichts abzuspielen.
said-resumed = Ab { $time } gestartet. Drück Home, um von vorn zu beginnen.
error-subtitles = Diese Untertitel konnten nicht geladen werden.
error-play = { $name } konnte nicht abgespielt werden.

## The file picker.

picker-file = Ein Video oder eine Musikdatei öffnen
picker-folder = Einen Ordner öffnen
picker-subtitles = Eine Untertiteldatei hinzufügen

## Details: a window of the file's tracks, size and length. Row names are narrow.

details-title = Details
details-file = Datei
details-length = Länge
details-picture = Bild
details-cover = Cover
details-video = Video
details-audio = Audio
details-subtitles = Untertitel
details-track-codec = { $track }, { $codec }
details-track-external = { $track }, aus einer eigenen Datei
meta-title = Titel
meta-artist = Interpret
meta-album = Album
meta-date = Datum
meta-genre = Genre

## Preferences.

prefs-appearance-about = Farben, Stil und Textgröße
prefs-keyboard-about = Tasten und was sie tun
prefs-playback = Wiedergabe
prefs-tracks = Audio und Untertitel
prefs-playback-about = Wo Dateien beginnen und wie Video dekodiert wird
prefs-tracks-about = Welche Spuren laufen und wie groß Untertitel sind
prefs-card-playback = Wiedergabe
prefs-resume = Dort weitermachen, wo du aufgehört hast
prefs-resume-hint = Für Dateien über einer Minute.
prefs-hardware = Video mit der Grafikkarte dekodieren
prefs-hardware-hint = Schalte das aus, wenn das Video Blöcke, grüne Bilder oder gar nichts zeigt.
prefs-languages = Sprachen
prefs-audio-langs = Audiosprachen
prefs-sub-langs = Untertitelsprachen
prefs-langs-hint = Sprachcodes, erste Wahl zuerst.
prefs-subtitles = Untertitel
prefs-sub-size = Untertitelgröße
prefs-window = Fenster
prefs-menubar = Menüleiste anzeigen
about-line = Videos und Musik abspielen.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Seine Werkzeuge für KI-Assistenten über Standardein- und -ausgabe anbieten
prefs-tools-about = Was KI-Assistenten nutzen dürfen und wann sie fragen
tool-now_playing = Sehen, was läuft
tool-now_playing-about = Titel, Interpret und Datei abrufen, die Rivet Cinema gerade spielt, wie weit sie ist und wie lang sie ist.
tool-list_queue = Warteschlange auflisten
tool-list_queue-about = Die Dateien in der Warteschlange von Rivet Cinema der Reihe nach ansehen und welche gerade läuft.
tool-play_files = Dateien abspielen
tool-play_files-about = Video- oder Musikdateien, Ordner oder Wiedergabelisten in Rivet Cinema abspielen oder ans Ende der Warteschlange setzen.
tool-control_playback = Wiedergabe steuern
tool-control_playback-about = In Rivet Cinema abspielen, pausieren, stoppen, überspringen oder springen, solange es geöffnet ist.
