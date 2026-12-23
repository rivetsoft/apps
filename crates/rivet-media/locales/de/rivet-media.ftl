# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Facts under a preview

fact-format = Format
fact-dimensions = Abmessungen
fact-color = Farbe
fact-megapixels = Megapixel
fact-lines = Zeilen
fact-words = Wörter
fact-characters = Zeichen
fact-encoding = Kodierung
fact-line-endings = Zeilenenden
fact-title = Titel
fact-author = Autor
fact-pages = Seiten
fact-artist = Interpret
fact-album = Album
fact-duration = Dauer
fact-resolution = Auflösung
fact-frame-rate = Bildrate
fact-sample-rate = Abtastrate
fact-codec = Codec
format-scalable = Skalierbare Vektorgrafik
dimensions-pixels = { $width } × { $height } Pixel
megapixels = { $n } MP
encoding-other = Andere (nicht UTF-8)
too-large = Zu groß für eine Vorschau
needs-ffmpeg-video = Installiere ffmpeg für eine Vorschau von Videos
needs-ffmpeg-details = Installiere ffmpeg, um Details zu sehen
document-locked = Mit Passwort geschützt

## The light box

close-esc = Schließen (Esc)
open-with-other = Mit anderer Anwendung öffnen…
open-return = { $action } (Return)
pause = Pause
play-muted = Abspielen (stumm)
no-preview = Keine Vorschau für diese Datei
previous-arrow = Zurück (Pfeiltaste links)
next-arrow = Weiter (Pfeiltaste rechts)

## Pictures

color-depth = { $colors }, { $bits } Bit
color-gray = Graustufen
color-gray-alpha = Graustufen mit Transparenz
color-rgb = RGB
color-rgb-alpha = RGB mit Transparenz
format-picture = Bild
format-svg = SVG-Zeichnung
format-raw = Kamera-RAW (seine Vorschau)
picture-too-big = Diese Datei ist zu groß, um sie als Bild zu öffnen.
picture-gone = Dieses Bild ist nicht mehr da.
picture-no-permission = Du hast keine Berechtigung, dieses Bild zu öffnen.
picture-unreadable = Dieses Bild konnte nicht gelesen werden ({ $error }).
picture-damaged = Dieses Bild ist beschädigt oder unvollständig ({ $error }).
picture-unknown-kind = Diese Art von Bild kann nicht geöffnet werden.
picture-needs-tools = Installiere die Werkzeuge von libheif, ImageMagick oder ffmpeg, um { $format }-Bilder zu öffnen.
picture-kind-unreadable = Dieses { $format }-Bild konnte nicht gelesen werden.
drawing-unreadable = Diese Zeichnung konnte nicht gelesen werden ({ $error }).
drawing-too-big = Diese Zeichnung ist zu groß, um sie anzuzeigen.
raw-no-picture = Diese RAW-Datei enthält kein Bild, das angezeigt werden kann.
raw-unreadable = Das Bild in dieser RAW-Datei konnte nicht gelesen werden.
picture-shrunk = Kleiner angezeigt, als es ist: Es ist größer, als die Grafikkarte auf einmal zeigen kann.
picture-frames-cut = Nur die ersten { $count } Einzelbilder werden gezeigt: Die Animation ist zu lang, um sie im Speicher zu halten.

## Camera details

exif-camera = Kamera
exif-lens = Objektiv
exif-taken = Aufgenommen
exif-exposure = Belichtung
exif-aperture = Blende
exif-iso = ISO
exif-focal-length = Brennweite
exif-focal-full-frame = { $focal } ({ $mm } mm Kleinbild)
exif-flash = Blitz
exif-flash-fired = Ausgelöst
exif-flash-off = Nicht ausgelöst
exif-location = Ort
exif-software = Software
exif-artist = Fotograf
exif-copyright = Copyright

## Playback through libmpv (Rivet Cinema): when it can't play, what to install and why.

mpv-missing = Installiere mpv-libs (Fedora), libmpv2 (Debian, Ubuntu), libmpv1 (Ubuntu 22.04) oder mpv (Arch), um Video und Audio abzuspielen.
mpv-turned-off = RIVET_CINEMA_NO_MPV ist gesetzt.
mpv-player-only = Der mpv-Player ist installiert, aber nicht libmpv, seine Bibliothek.
mpv-not-found = Auf diesem Computer wurde kein libmpv gefunden.
mpv-wont-open = { $name } ist installiert, ließ sich aber nicht öffnen. { $error }
mpv-wont-start = libmpv ist installiert, mpv ließ sich aber nicht starten.
mpv-too-old = Dieses libmpv ist zu alt für Rivet Cinema: Ihm fehlt { $name }.
