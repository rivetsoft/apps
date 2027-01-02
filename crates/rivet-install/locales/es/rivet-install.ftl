# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Progress while installing, under the app's row. One line each.

stage-downloading-of = Descargando… { $got } de { $total }
stage-downloading = Descargando…
stage-retrying = Se cortó la conexión. Reintentando ({ $attempt } de { $of })…
stage-checking = Comprobando la descarga…
stage-installing = Instalando…
stage-rolling-back = No funcionó. Restaurando la versión anterior…
stage-listing = Añadiéndolo a la pantalla de inicio de sesión, que necesita tu contraseña…
stage-installed = { $version } instalado

## Another program has the app's lock.

lock-busy-same = otro { $program } lo está instalando o quitando ahora mismo; vuelve a intentarlo cuando termine
lock-busy = { $program } lo está instalando o quitando ahora mismo; vuelve a intentarlo cuando termine

## Errors while installing. Each is a clause after "Couldn't install Rivet Files: " (lowercase, no period).

error-make-folder = no se pudo crear { $path }: { $error }
error-lock-file = no se pudo crear su archivo de bloqueo: { $error }
error-kept-at = se mantiene en { $version }, así que no se instaló nada
error-newer-installed = mientras tanto se instaló { $version }, que es más reciente, así que no se instaló nada
error-needs-client = { $app } necesita { $program } { $version } o posterior para instalarse: actualiza primero { $program } y vuelve a intentarlo
error-not-this-apps-release = esa versión no es de esta app
error-yanked = { $app } { $version } se retiró por un problema. Elige una versión más reciente.
error-no-download = { $release } no tiene descarga para este equipo ({ $os } { $arch }), así que no se instaló nada
error-no-checksum = { $release } no tiene suma de comprobación para verificar la descarga, así que no se instaló nada
error-no-installer = la descarga no trae instalador (install.sh)
error-no-program-in-download = la descarga no trae el programa { $program }
error-wrong-version = se instaló, pero el programa dice que es { $got } en lugar de { $want }
error-doesnt-start = se instaló, pero { $path } no arranca
error-missing-libraries = { $app } necesita { $libraries }, que no { $count ->
    [one] está instalada
   *[other] están instaladas
} aquí, así que no se instaló nada. { $count ->
    [one] Instálala
   *[other] Instálalas
} con los paquetes de tu sistema y vuelve a intentarlo
error-put-program = no se pudo poner el programa en { $path }: { $error }
error-not-yours = no tienes permiso para cambiar { $path }, así que no se instaló nada. { $program } instala apps solo para ti, en una carpeta tuya
error-no-space = no hay suficiente espacio libre en { $path }, así que no se instaló nada: necesita unos { $need } y hay { $free } libres
error-keep-download = no se pudo guardar la descarga: { $error }
error-download-kept-stopping = la descarga se detuvo una y otra vez ({ $reason }); vuelve a intentarlo más tarde y seguirá desde donde se quedó
error-disk-filled = el disco se llenó durante la descarga, así que no se instaló nada: libera espacio en { $path } y vuelve a intentarlo
error-download-missing = falta la descarga en la versión publicada, así que no se instaló nada
error-server-refused = el servidor rechazó la descarga ({ $code }), así que no se instaló nada
error-bad-checksum-file = la suma de comprobación publicada no es válida, así que no se instaló nada
error-run-sha256sum = no se pudo ejecutar sha256sum: { $error }
error-checksum-mismatch = la descarga no coincide con su suma de comprobación, así que no se instaló nada. Puede que se dañara por el camino: vuelve a intentarlo
error-signature-missing = { $app } { $version } no está firmada, así que no se instaló nada. Si acaba de salir, vuelve a intentarlo en unos minutos
error-signature-bad = la firma de la descarga no era válida, así que no se instaló nada
error-install = no se pudo instalar: { $error }
error-start-installer = no se pudo iniciar su instalador: { $error }
error-installer-timeout = su instalador no terminó en 5 minutos
error-disk-full = el disco está lleno, así que no se pudo instalar
error-installer-failed = su instalador se detuvo con un error
error-installer-failed-said = su instalador se detuvo con un error ({ $line })
error-unpack = no se pudo descomprimir la descarga
error-unpack-full = no se pudo descomprimir la descarga: el disco está lleno
error-unpack-said = no se pudo descomprimir la descarga: { $line }
error-session-files = no se pudieron colocar los archivos de la sesión
error-session-files-full = no se pudieron colocar los archivos de la sesión: el disco está lleno
error-session-files-said = no se pudieron colocar los archivos de la sesión: { $line }
error-backup-file = no se pudo guardar una copia de { $path } para volver atrás, así que no se cambió nada: { $error }
error-backup = no se pudo guardar una copia: { $error }

## Why one try at a download stopped, shown inside error-download-kept-stopping's parentheses.

retry-from-start = empezando de nuevo desde el principio
retry-server-answered = el servidor respondió { $code }
retry-wrong-size = llegaron { $got } en lugar de { $total }

## After an install failed and the app was put back. $error is the error clause before it.

restore-nothing-left = { $error }. No quedó nada instalado
restore-some-left = { $error }. Parte sigue ahí ({ $detail })
restore-back = { $error }. { $app } vuelve a estar como antes
restore-failed = { $error }. Tampoco se pudo restaurar { $app } ({ $detail }): instálalo de nuevo
interrupted-note = La instalación de { $app } { $version } no terminó. Instálalo de nuevo para arreglarlo.

## Installing a compositor (Softcore), which also goes on the login screen.

error-unlisted = { $app } está instalado, pero aún no aparecerá al iniciar sesión: { $reason }
error-still-listed = { $app } se quitó, pero la pantalla de inicio de sesión aún lo muestra: { $reason }
refusal-declined = no se introdujo la contraseña
refusal-cant-ask = nada aquí puede pedir tu contraseña, así que ejecuta { $command } en una terminal
session-write = no se pudo escribir { $path }: { $error }
session-run = no se pudo ejecutar { $program }: { $error }
session-folders = no se pudieron cambiar las carpetas del sistema
session-folders-said = no se pudieron cambiar las carpetas del sistema ({ $detail })
session-unchanged = la carpeta de la pantalla de inicio de sesión no cambió como debía

## Joining names into a list: "libseat, libinput and libgbm". $rest is the names before the last, already joined with ", ".

list-and = { $rest } y { $last }

## The releases list from GitHub. Clauses after "Couldn't check for updates: ".

version-edge = compilación edge { $commit } del { $day }
releases-garbled-why = la lista de versiones no tenía sentido ({ $error })
releases-garbled = la lista de versiones no tenía sentido
github-said = GitHub dijo: { $message }
github-not-a-list = no es una lista
github-no-releases = GitHub no tiene versiones de { $repo }
github-answered-said = GitHub respondió { $status }: { $message }
github-answered = GitHub respondió { $status }; vuelve a intentarlo dentro de un rato
github-limit-minute = Por ahora se agotó el límite de consultas de GitHub desde este equipo; vuelve a intentarlo en un minuto
github-limit-minutes = Por ahora se agotó el límite de consultas de GitHub desde este equipo; vuelve a intentarlo en { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
github-limit-hour = Por ahora se agotó el límite de consultas de GitHub desde este equipo; vuelve a intentarlo en una hora
github-limit-hours = Por ahora se agotó el límite de consultas de GitHub desde este equipo; vuelve a intentarlo en { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}
error-read-file = no se pudo leer { $path }: { $error }

## A server couldn't be reached. Clauses after "Couldn't check for updates: " or "Couldn't install Rivet Files: ".
## $server says which one: github (GitHub), catalog (the catalog of apps), download (the server downloads come from), or anything else, written out in $what.

curl-offline = no se pudo llegar a { $server ->
    [github] GitHub
    [catalog] el catálogo
    [download] el servidor de descargas
   *[other] { $what }
}: este equipo parece estar sin conexión
curl-refused = no se pudo conectar con { $server ->
    [github] GitHub
    [catalog] el catálogo
    [download] el servidor de descargas
   *[other] { $what }
}; vuelve a intentarlo dentro de un rato
curl-slow = { $server ->
    [github] GitHub
    [catalog] el catálogo
    [download] el servidor de descargas
   *[other] { $what }
} tardó demasiado en responder; vuelve a intentarlo dentro de un rato
curl-insecure = no se pudo establecer una conexión segura con { $server ->
    [github] GitHub
    [catalog] el catálogo
    [download] el servidor de descargas
   *[other] { $what }
}
curl-failed = no se pudo llegar a { $server ->
    [github] GitHub
    [catalog] el catálogo
    [download] el servidor de descargas
   *[other] { $what }
}
curl-failed-said = no se pudo llegar a { $server ->
    [github] GitHub
    [catalog] el catálogo
    [download] el servidor de descargas
   *[other] { $what }
} ({ $detail })
no-curl = curl no está instalado y { $program } lo necesita para descargar: instala curl
no-curl-run = no se pudo ejecutar curl: { $error }

## How long ago the list was checked, after "Checked ".

ago-now = ahora mismo
ago-minutes = { $count ->
    [one] hace { $count } minuto
   *[other] hace { $count } minutos
}
ago-hours = { $count ->
    [one] hace { $count } hora
   *[other] hace { $count } horas
}
ago-days = { $count ->
    [one] hace { $count } día
   *[other] hace { $count } días
}

## Where an app that Rivet Manager didn't install came from, and why it's left alone.

origin-flatpak = de Flatpak
origin-packages = de los paquetes de tu sistema
origin-folder = en { $folder }
left-alone-flatpak = vino de Flatpak, así que actualízalo allí
left-alone-packages = vino de los paquetes de tu sistema, así que actualízalo allí
left-alone-folder = se instaló en { $folder } de otra forma, así que { $program } lo deja como está
error-name-taken = { $path } es { $app } de antes de que se renombrara su programa, así que no se instaló nada. Actualiza primero { $app } y vuelve a intentarlo
error-start = no se pudo iniciar: { $error }
error-remove = no se pudo quitar { $path }: { $error }
needs-client = Necesita { $program } { $version } o posterior
withdrawn = { $version } se retiró por un problema

## Settings files written by Rivet Manager and rivet-tui. Clauses after "Couldn't save: ".

error-write = no se pudo escribir { $path }: { $error }
error-pin-lock = no se pudo crear el bloqueo de { $path }: { $error }

## The catalog: the list of apps Rivet Manager and rivet-tui fetch. Shown by `rivet-tui catalog` and in errors.

catalog-fetched-made = descargado de { $url } (creado { $made }, { $signed ->
    [yes] firmado
   *[no] sin firmar
}), { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
catalog-fetched = descargado de { $url } ({ $signed ->
    [yes] firmado
   *[no] sin firmar
}), { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
catalog-built-in = la copia incluida en este programa, { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
catalog-too-big = la dirección del catálogo envió más que un catálogo
catalog-answered = la dirección del catálogo respondió { $status }
catalog-not-text = el catálogo no es texto
catalog-sig-unfetched = no se pudo descargar la firma del catálogo (respondió { $status })
catalog-sig-bad = la firma del catálogo no era válida, así que no se usó
catalog-older = el catálogo ofrecido se creó el { $made }, antes que el guardado aquí ({ $kept }), así que no se usó
catalog-cant-keep = no se pudo guardar el catálogo en { $path }
catalog-newer = el catálogo tiene un formato más nuevo ({ $format }) del que lee { $program } ({ $reads })
catalog-garbled = el catálogo no tenía sentido ({ $detail })
catalog-update-note = Actualiza { $program } para ver las apps más recientes
catalog-new-blurb = Nueva en las apps de Rivetsoft.

## The Doctor: what the installed apps do without on this computer. Rivet Manager's Doctor page and `rivet-tui doctor`.
## Each finding has a name (a program, a library or a short label), one line on what it adds or what's wrong, and a fix.

doctor-system-debian = Debian o Ubuntu
doctor-after-ostree = Reinicia el equipo después para que estén los paquetes nuevos.
doctor-install-with-manager = Instala { $what } con el gestor de paquetes de tu sistema.
doctor-unknown-package = Rivet no conoce un paquete de { $system } para { $what }: búscalo en el software de tu sistema.
doctor-base-about = Sin esto no se puede descargar ni instalar nada
doctor-path-what = { $folder } en el PATH
doctor-path-here = Las apps se inician por su nombre en una terminal
doctor-path-missing = Las apps se abren desde el lanzador, pero no por su nombre en una terminal
doctor-path-fix = Añade { $folder } al PATH en el archivo de inicio de tu shell y abre una terminal nueva.
doctor-library-about = Sin esto no se abren las ventanas de las apps
doctor-login-what = { $app } en la pantalla de inicio de sesión
doctor-running-what = El { $app } en ejecución
doctor-sign-out = Cierra sesión y vuelve a entrar.
doctor-remove-package = Quita el paquete que instaló { $app } para todos para iniciar sesión en este.
doctor-login-bypassed = La pantalla de inicio de sesión inicia otra copia de { $app }, no la instalada aquí
doctor-login-listed = Puedes elegir { $app } al iniciar sesión
doctor-login-missing = La pantalla de inicio de sesión no muestra { $app }, así que no puedes iniciar sesión en él
doctor-login-changed = La pantalla de inicio de sesión muestra { $app }, pero no puede iniciarlo tal como está
doctor-session-runs-other = Tu sesión de { $app } ejecuta { $program }, no el { $ours } instalado
doctor-session-runs-other-version = Tu sesión de { $app } ejecuta { $program } { $version }, no el { $ours } instalado
doctor-running-other = Esta sesión ejecuta { $program } { $version }, no el { $installed } instalado, hasta que vuelvas a iniciar sesión
doctor-picker-what = Rivet Files como selector de archivos
doctor-picker-broken = Rivet Files está puesto como ventana de Abrir y Guardar, pero las demás apps no lo encuentran
doctor-picker-here = Las demás apps abren y guardan archivos con Rivet Files
doctor-picker-fix = Instala Rivet Files de nuevo o desactiva su selector de archivos.
doctor-tray-what = Una bandeja del sistema
doctor-tray-here = El icono de Rivet Manager aparece ahí
doctor-tray-missing = Nada en este escritorio muestra iconos de bandeja, así que el icono de Rivet Manager está oculto
doctor-tray-fix = Rivet Shell y KDE muestran iconos de bandeja; en GNOME lo hace la extensión AppIndicator.
doctor-cjk-what = Fuentes para chino, japonés y coreano
doctor-cjk-here = Las apps muestran texto en chino, japonés y coreano
doctor-cjk-missing = Sin ellas, el texto en chino, japonés y coreano se ve como cuadros vacíos
doctor-computer = Este equipo
doctor-wont-start = { $app } no arranca sin esto
doctor-install-package-with = Instala el paquete que contiene { $libraries } con el gestor de paquetes de tu sistema.
doctor-launcher-what = En el lanzador de apps
doctor-launcher-about = { $app } no está en tu lanzador de apps
doctor-launcher-fix = Ejecuta { $command } o vuelve a instalarlo.
doctor-keyring = Un llavero

## What a missing program or library adds to an app: a short phrase with no period, beside the program's name in the Doctor.
## Ids are doctor-gives-APP-PROGRAM.

doctor-gives-files-ffmpeg = Miniaturas y vistas previas de vídeo, y Convertir para imágenes, vídeo y audio
doctor-gives-files-7-zip = Crear archivos 7z y abrir rar, iso y otros archivos comprimidos
doctor-gives-files-zip = Crear archivos zip
doctor-gives-files-xz = Crear archivos tar.xz
doctor-gives-files-zstd = Crear archivos tar.zst
doctor-gives-edit-git = El panel de Git: cambios, commits y ramas
doctor-gives-ftp-sftp = Conexiones SFTP
doctor-gives-ftp-secret-tool = Recordar las contraseñas de las conexiones
doctor-gives-ftp-a-keyring = Recordar las contraseñas de las conexiones
doctor-gives-snip-grim = Hacer la captura en sí en Sway, Hyprland, niri y Softcore
doctor-gives-snip-wl-clipboard = Una imagen copiada se queda en el portapapeles después de cerrar la ventana
doctor-gives-color-grim = Su propio selector con lupa, en Sway, Hyprland, niri y Softcore
doctor-gives-color-wl-clipboard = Copiar colores
doctor-gives-vice-7-zip = Abrir y crear archivos 7z, y abrir rar, iso y otros archivos comprimidos
doctor-gives-vice-zip = Crear archivos zip y añadirles contenido
doctor-gives-vice-xz = Crear archivos tar.xz
doctor-gives-vice-zstd = Crear archivos tar.zst
doctor-gives-cinema-libmpv = Reproducir cualquier cosa: Rivet Cinema reproduce a través de ella
doctor-gives-cinema-ffmpeg = Fotogramas en la barra de búsqueda
doctor-gives-calendar-curl = Calendarios suscritos y cuentas en línea
doctor-gives-calendar-secret-tool = Mantener la sesión iniciada en calendarios en línea
doctor-gives-calendar-a-keyring = Mantener la sesión iniciada en calendarios en línea
doctor-gives-longshot-libheif = Abrir imágenes HEIC y AVIF
doctor-gives-longshot-libjxl = Abrir imágenes JPEG XL
doctor-gives-longshot-wl-clipboard = Copiar imágenes
doctor-gives-reader-pdfium = Abrir PDF
doctor-gives-greeter-greetd = Mostrar la pantalla de inicio de sesión en sí
doctor-gives-greeter-cage = Algo en lo que mostrar la pantalla de inicio de sesión: cage, Sway o Softcore
doctor-gives-mail-curl = Iniciar sesión en cuentas de Google y Microsoft
doctor-gives-mail-secret-tool = Mantener la sesión iniciada en tus cuentas
doctor-gives-mail-a-keyring = Mantener la sesión iniciada en tus cuentas
doctor-gives-riveting-podman = Un equipo propio para cada Rivet
doctor-gives-riveting-secret-tool = Recordar claves de API
doctor-gives-riveting-a-keyring = Recordar claves de API
doctor-gives-tui-git = Compilar apps desde el código fuente con rivet-tui build
doctor-gives-shell-matugen = Colores del escritorio a partir de tu fondo de pantalla
doctor-gives-shell-playerctl = Controles de música en el panel y en la pantalla de bloqueo
doctor-gives-shell-wireplumber = Volumen
doctor-gives-shell-pactl = Elegir dispositivos de sonido en Ajustes
doctor-gives-shell-pw-record = El visualizador de música
doctor-gives-shell-brightnessctl = Brillo de la pantalla
doctor-gives-shell-networkmanager = Wi-Fi y ajustes de red
doctor-gives-shell-bluez = Bluetooth
doctor-gives-shell-power-profiles-daemon = Modos de energía

## A build from source (rivet-tui build) stopped because something isn't installed. $command is the install command.

build-needs-compiler-command = Para compilar hace falta un compilador de C: { $command }
build-needs-compiler = Para compilar hace falta un compilador de C. Instálalo desde los paquetes de tu sistema.
build-needs-tool-command = Para compilar hace falta { $tool }: { $command }
build-needs-tool = Para compilar hace falta { $tool }. Instálalo desde los paquetes de tu sistema.
build-needs-files-command = Para compilar hacen falta los archivos de desarrollo de { $library }: { $command }
build-needs-files = Para compilar hacen falta los archivos de desarrollo de { $library }. Instálalos desde los paquetes de tu sistema.

## Building from source

stage-building = Compilando desde el código…
stage-building-of = Compilando… { $done } de { $total }
stage-waiting = Esperando a otra compilación…
stage-queued = Esperando su turno…
build-cancelled = se canceló la compilación
build-needs-git = compilar desde el código necesita git: instálalo y vuelve a intentarlo
build-needs-rust = compilar desde el código necesita cargo, de Rust: instálalo desde rustup.rs y vuelve a intentarlo
build-start = no se pudo iniciar la compilación: { $error }
build-no-source = no se pudo obtener el código de { $url }
build-no-ref = { $reference } no es una rama, etiqueta ni commit de { $repo }
build-failed = { $app } no se compiló desde { $reference } ({ $commit })
build-session-files = se compiló, pero { $app } no pudo colocar los archivos de la sesión
build-busy = otra compilación está usando el código ahora mismo; vuelve a intentarlo cuando termine
build-failed-above = { $app } no se compiló desde { $reference } ({ $commit }); las líneas de arriba dicen por qué
build-doesnt-start = se compiló, pero { $path } no se inicia
build-wrong-version = se compiló, pero el programa dice que es la { $got } en lugar de la { $want }
build-needs-newer-rust = compilar desde el código necesita Rust { $version } o posterior: actualízalo y vuelve a intentarlo

## System updates.

system-summary-size = { $count ->
    [one] 1 actualización, { $size } por descargar
   *[other] { $count } actualizaciones, { $size } por descargar
}
system-summary = { $count ->
    [one] 1 actualización
   *[other] { $count } actualizaciones
}
system-up-to-date = El sistema está al día.
system-step-keyring = Actualizando primero el llavero…
system-step-packages = Actualizando el sistema…
system-step-flatpak = Actualizando las aplicaciones Flatpak…
system-reboot-ahead-kernel = Esta actualización trae un kernel nuevo. Reinicia cuando termine.
system-reboot-ahead-core = Esta actualización cambia partes centrales del sistema. Reinicia cuando termine.
system-reboot-kernel = Reinicia para usar el kernel nuevo.
system-reboot-core = Reinicia para terminar la actualización.
system-snapshots = { $program } guarda instantáneas aquí. Si esta actualización sale mal, vuelve a una anterior a ella.
system-pacnew = { $count ->
    [one] Un archivo de configuración que cambiaste tiene al lado una versión nueva para combinar: { $files }
   *[other] { $count } archivos de configuración que cambiaste tienen al lado versiones nuevas para combinar: { $files }
}
system-locked-by = { $program } está usando el gestor de paquetes. Inténtalo de nuevo cuando termine.
system-lock-stale = Un gestor de paquetes dejó su bloqueo atrás. Si no se está instalando nada, ejecuta { $command } en una terminal y vuelve a intentarlo.
system-declined = No se dio la contraseña, así que no se actualizó nada.
system-declined-partway = Solo se actualizó el llavero, porque no se dio la segunda contraseña. Ejecuta { $command } en una terminal para terminar el resto.
system-cant-ask = { $program } no puede pedir tu contraseña aquí. Ejecuta { $command } en una terminal.
system-failed = La actualización se detuvo: { $detail }. Ejecuta { $command } en una terminal para terminarla.
system-failed-plain = La actualización se detuvo. Ejecuta { $command } en una terminal para ver por qué.
system-flatpak-failed = Las aplicaciones Flatpak no se actualizaron: { $detail }
system-restart-failed = No se pudo reiniciar desde aquí. Ejecuta { $command } en una terminal.
system-missing-program = { $program } no está instalado
system-no-repos = pacman no tiene ningún repositorio
system-download-failed = no se pudo descargar la lista de paquetes de { $repo }
system-run = no se pudo ejecutar { $program }: { $error }
system-run-failed = { $program } no dijo por qué
error-no-program = no se encontró este programa
