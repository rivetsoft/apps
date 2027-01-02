# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The window's views, in the toolbar and the View menu.

view-apps = Apps
view-plugins = Complementos
view-doctor = Doctor
view-cloud = Burrow Bubble
view-settings = Ajustes
view-switch = Vista

## The menus. Buttons and menu items are Title Case in English.

menu-file = Archivo
menu-view = Ver
menu-help = Ayuda
menu-button = Menú

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page.

action-check_for_updates = Buscar actualizaciones
action-update_all = Actualizar todo
action-preferences = Ajustes
action-introduction = Introducción
action-releases_page = Página de versiones
action-about = Acerca de Rivet Manager

## The Keyboard page: keys that can't be changed, in the introduction tour.

group-introduction = Introducción
key-next-step = Paso siguiente
key-step-back = Paso anterior
key-skip-it = Omitir

## The toolbar and the status bar along the window's bottom.

search-apps = Buscar apps
doctor-check-again = Volver a comprobar
status-looking = Buscando las apps de Rivetsoft…
status-check-failed = No se pudieron buscar actualizaciones: { $error }
status-up-to-date = Todo está al día
status-pick-apps = Elige las apps que quieras
status-updates-ready = { $count ->
    [one] { $count } actualización lista
   *[other] { $count } actualizaciones listas
}
status-checking = Comprobando…
status-checked = Comprobado { $ago }

## The Apps view.

apps-looking = Mirando qué hay instalado…
filter-show = Mostrar
filter-all = Todas
filter-installed = Instaladas
filter-updates = Actualizaciones
filter-updates-count = Actualizaciones ({ $count })
apps-check-tip = Buscar actualizaciones ({ $keys })
apps-update-all = Actualizar todo
apps-update = Actualizar
group-desktop = Escritorio
group-installed = Instaladas
group-get-more = Más apps
group-coming-soon = Próximamente
group-build = Compilar desde el código fuente
group-utilities = Utilidades
# What each utility is, under its name on its card.
utility-fetch = Este equipo de un vistazo en la terminal, junto a la mascota Rivet
utility-icons = Tus apps en baldosas de iconos a juego, con los colores de tu escritorio
utility-cursors = Temas de cursor Modern, Retro, Glass y Beige para cualquier escritorio
utility-build = Crea, ejecuta, comprueba, captura, empaqueta y publica apps de Rivetsoft
apps-no-match = Ninguna app coincide con «{ $query }»
apps-none-installed = Aún no hay nada instalado. Elige una app en Todas.
apps-desktop-elsewhere = Para Softcore y Rivet Shell, usa los paquetes del escritorio Rivetsoft, Rivet Mixtape o rivet-tui.

## An app's card: its "…" menu.

card-remove-welcome = Quitar Rivet Welcome
card-whats-new = Novedades
card-install-here = Instalar en este equipo
card-allow-updates = Permitir actualizaciones
card-keep-version = Mantener esta versión
card-remove = Quitar…
card-more = Más para { $app }
card-action = { $action }, { $app }
card-icon = Icono de { $app }

## An app's card: the tag after its name, when its version isn't from the channel the person picked.

tag-edge = Edge
tag-alpha = Alpha
tag-stable = Stable

## An app's card: the line under its description (left end), and the notes that replace it.

card-not-on-login = Aún no está en la pantalla de inicio de sesión
card-login-other = La pantalla de inicio de sesión abre otro { $app }
card-still-on-login = Sigue en la pantalla de inicio de sesión
card-remove-ask = ¿Quitar { $app }? Sus ajustes y tus archivos se quedan.
card-running-appimage = Se ejecuta desde un AppImage
card-running-from = Se ejecuta desde { $folder }
card-left-alone = { $origin }, se deja como está
card-updated-there = { $origin }, se actualiza allí
card-shadows-package = Los paquetes de tu sistema también tienen esta app. Quita esta copia para usar la suya.
card-kept = Mantenida en esta versión
card-kept-new = Mantenida en esta versión · ya salió { $version }
card-new-out = Ya salió { $version }
card-newer = Más reciente que la última versión publicada
card-built-here = Compilada desde el código fuente en este sistema
card-interrupted = La instalación de { $version } no terminó
card-released = Publicada el { $day } · { $size }
card-no-download = No hay descarga para este sistema
card-not-released = Aún no publicada

## An app's card: the version at the line's right end.

card-installed = Instalada
card-available = Disponible
edge-build-day = Compilación del { $day }
month-short = { $month ->
    [1] ene
    [2] feb
    [3] mar
    [4] abr
    [5] may
    [6] jun
    [7] jul
    [8] ago
    [9] sept
    [10] oct
    [11] nov
   *[12] dic
}
short-day = { $day } { $month }
short-day-year = { $day } { $month } { $year }

## An app's card: the buttons and lines along its bottom. Buttons share a card's width, so keep them short.

card-working = Trabajando…
card-cancel = Cancelar
card-remove-button = Quitar
card-add-to-login = Añadir al inicio de sesión
card-use-installed = Usar la instalada
card-take-off-login = Quitar del inicio de sesión
card-settings = Ajustes
card-open = Abrir
card-run-in-terminal = Ejecuta { $program } en una terminal
card-choose-on-login = Elige { $app } en la pantalla de inicio de sesión
card-switch-to = Cambiar a { $version }
card-update = Actualizar
card-update-to = Actualizar a { $version }
card-install = Instalar
card-reinstall = Reinstalar
card-build-with = Compílala con rivet-tui build { $id }
card-build-readme = Por ahora, compílala desde el código fuente (consulta el README)
card-using-it = La estás usando

## Notes under a card after something happened. $app is the app's name; $error is why, as a clause in lower case.

note-installed = { $app } { $version } está instalada
note-installed-restart = { $app } { $version } está instalada (vuelve a abrirla para usar la versión nueva)
note-install-failed = No se pudo instalar { $app }: { $error }
note-open-failed = No se pudo abrir { $app }: { $error }
note-removed-settings = { $app } se quitó (sus ajustes siguen aquí)
note-removed = { $app } se quitó (sus ajustes y tus archivos siguen aquí)
note-remove-failed = No se pudo quitar { $app }: { $error }
note-welcome-removed = Rivet Welcome se quitó. Sus ajustes ahora son de Rivet Manager.
note-welcome-failed = No se pudo quitar Rivet Welcome: { $error }
note-on-login = { $app } ya está en la pantalla de inicio de sesión
note-off-login = { $app } ya no está en la pantalla de inicio de sesión
note-still-on-login = La pantalla de inicio de sesión sigue mostrando { $app }: { $reason }.
note-kept = { $app } se queda en { $version } hasta que vuelvas a permitir actualizaciones
note-no-version = no dice qué versión es
note-updates-again = { $app } vuelve a actualizarse
note-keep-failed = No se pudo mantener { $app } en esta versión: { $error }
note-allow-failed = No se pudieron permitir las actualizaciones de { $app }: { $error }
note-picker-on = Las demás apps vuelven a abrir y guardar archivos con Rivet Files
note-picker-failed = Rivet Files no pudo configurar el selector de archivos. Pruébalo en las Preferencias de Rivet Files, en Sistema.

## The Plugins view

plugins-lead = Los complementos amplían Rivet Notes, Edit y Files. Una sola instalación llega a todas las apps que amplía un complemento, y cada uno está desactivado hasta que lo actives.
plugins-looking = Leyendo la lista de complementos…
plugins-here = Instalados
plugins-none-here = Aún no hay complementos
plugins-in-list = En la lista de complementos
plugins-list-unread = La lista de complementos aparece aquí cuando se lee
plugins-all-here = Todos los complementos de la lista están instalados
plugins-foot = Rivetsoft revisa cada complemento y cada actualización antes de incluirlos en la lista. Un complemento activado se ejecuta como tú.
plugin-revoked = Desactivado por la lista de complementos: { $reason }
plugin-needs = Necesita { $what }
plugin-came-with = Viene con Rivet { $app }
plugin-by-version = { $author } · { $version }
plugin-by = { $author }
plugin-install = Instalar
plugin-remove = Quitar
plugin-update = Actualizar a { $version }
plugin-updated = { $name } se actualizó a { $version }.
plugin-installed = { $name } está instalado. Actívalo para usarlo.
plugin-installed-on = { $name } está instalado y activado, como antes de que lo quitaras.
plugin-removed = { $name } se quitó.

## The Doctor view.

doctor-looking = Mirando qué usan las apps…
doctor-all-here = Todo lo que usan las apps instaladas está aquí
doctor-missing = { $count ->
    [one] Falta { $count } pieza
   *[other] Faltan { $count } piezas
}
doctor-to-fix = { $count ->
    [one] { $count } cosa por arreglar
   *[other] { $count } cosas por arreglar
}
doctor-missing-to-fix = { $missing }, { $problems }
doctor-line-missing = Las apps funcionan sin ellas. Instalar una añade lo que indica abajo.
doctor-line-problems = Cada una dice abajo qué hacer.
doctor-line-fine = Al instalar más apps, lo que usan aparece en esta página.
doctor-all-command = Todas con un solo comando
doctor-unknown-system = Rivet no conoce el gestor de paquetes de este sistema, así que cada pieza se nombra para que la instales.
doctor-install-again = Reinstalar
doctor-add-to-login = Añadir al inicio de sesión
doctor-use-installed = Usar la instalada
doctor-set-up-again = Volver a configurar
doctor-copy-tip = Pégalo en una terminal: allí te pedirá tu contraseña

## Settings: the pages down the sidebar, and the line under each page's title.

page-updates = Actualizaciones
page-apps = Dónde van las apps
page-accounts = Cuentas en línea
page-updates-about = Qué versiones recibes y cuándo las busca Manager
page-appearance-about = El aspecto de Rivet Manager
page-apps-about = Dónde se guardan las apps que instalas
page-accounts-about = Cuentas que pueden usar las apps de Rivetsoft
page-tools-about = Qué pueden hacer los asistentes de IA con las apps de Rivetsoft
page-keyboard-about = Las teclas y lo que hacen

## Settings: Updates.

settings-tray = Bandeja
settings-keep-in-tray = Mantener Rivet Manager en la bandeja
settings-tray-hint = Se inicia al iniciar sesión y muestra un punto cuando hay actualizaciones listas.
settings-notify = Enviar una notificación cuando haya actualizaciones listas
settings-look-for = Buscar actualizaciones
settings-only-at-sign-in = solo al iniciar sesión
settings-every-day = cada día
settings-every-hours = cada { $count } horas
settings-versions = Versiones
channel-stable = Stable
channel-alpha = Alpha
channel-edge = Edge
channel-stable-hint = Las apps que aún no tienen versión estable reciben sus versiones alfa.
channel-alpha-hint = Las versiones alfa de cada app, en cuanto salen.
channel-edge-hint = El código más nuevo de cada app, compilado cada noche. Puede fallar.

## Settings: Where apps go.

settings-programs = Programas
settings-programs-go = Los programas van en { $folder }, y cada app se añade a tu lanzador de apps.
settings-not-on-path = Ábrelas desde el lanzador: una terminal no busca en esa carpeta.
settings-others-left = Las apps instaladas de otra forma, como un paquete o Flatpak, se dejan a esa forma.

## Settings: About.

about-line = Instala y actualiza las apps de Rivetsoft.
about-intro = Mostrar la introducción
about-releases = Abrir la página de versiones

## The introduction, shown the first time the window opens. Rivet, the mascot, says hello and shows
## the app in five short steps. Each heading has room for about 32 characters, each body for about 160.

intro-welcome-heading = Hola, soy Rivet
intro-welcome-body = Rivet Manager instala las apps de Rivetsoft y las mantiene al día. Aquí va el recorrido corto.
intro-files-heading = Instalar y actualizar
intro-files-body = Elige una app en la página Apps y pulsa Instalar. Cuando sale una versión nueva, aparece Actualizar en su tarjeta y el icono de la bandeja te avisa.
intro-docs-heading = Pregúntale al Doctor
intro-docs-body = Algunas apps hacen más con un programa o dos de tu sistema. La página Doctor muestra qué falta y el comando que lo añade.
intro-island-heading = Burrow Bubble, si lo quieres
intro-island-body = Burrow Bubble es un servidor que alojas tú, para que tus apps sean iguales en cada equipo. Todas las apps funcionan sin él.
intro-hello-heading = Encuéntralo todo después
intro-hello-body = Ajustes tiene la bandeja, las actualizaciones y el aspecto. Este recorrido también te espera allí, en Mostrar la introducción.
intro-skip = Omitir
intro-back = Atrás
intro-next = Siguiente
intro-get-started = Empezar

## The Burrow Bubble view.

cloud-why = Burrow Bubble es un servidor que alojas tú. Vincula este equipo con él para que tus apps sean iguales en cada dispositivo.
cloud-looking = Buscando las apps que se sincronizan…
cloud-apps = Apps
cloud-install-to-sync = Instala Notes, Calendar, Bookmarks, Edit o Terminal en la página Apps para sincronizarlas.
cloud-update-app = Actualiza { $app } y ábrela una vez para activar o desactivar esto aquí.
cloud-sync-settings = Sincronizar ajustes
cloud-sync-settings-hint = Su aspecto, fuentes y teclas. Al activarlo se toman los ajustes que ya están en el servidor.
cloud-switches-too = Cada app también tiene estos interruptores. Una app abierta aplica el cambio en su siguiente sincronización.
cloud-checking = Comprobando el servidor…
cloud-connected = Conectado.
cloud-connected-as = Conectado como { $person }.
cloud-unreachable = { $unreachable } Las apps enviarán sus cambios cuando vuelva.
cloud-check-again = Volver a comprobar

## The tray icon: its tooltip, its menu and its notifications.

tray-looking = Buscando actualizaciones…
tray-check-failed = No se pudieron buscar actualizaciones: { $error }
tray-up-to-date = Las apps de Rivetsoft están al día
tray-one-ready = Hay una actualización lista: { $apps }
tray-many-ready = Hay { $count } actualizaciones listas: { $apps }
tray-install-one = Instalar la actualización
tray-install-many = Instalar { $count } actualizaciones
tray-looking-menu = Buscando actualizaciones…
tray-check = Buscar actualizaciones
tray-open = Abrir Rivet Manager
tray-quit = Salir
tray-updating = Actualizando { $app }…
notify-updated = Actualizada
notify-apps-updated = { $count } apps actualizadas
notify-some-failed = Algunas actualizaciones no se instalaron
notify-one-update = Una actualización para una app de Rivetsoft
notify-many-updates = { $count } actualizaciones para las apps de Rivetsoft
notify-open = Abrir

## The command line: rivet-manager --help. Keep the commands and options as they are; the
## descriptions are lined up after them by the program.

help-title = Rivet Manager: instala y actualiza las apps de Rivetsoft, con un icono en la bandeja para las novedades
help-usage = Uso:
help-open = Abrir la ventana (y la bandeja, si está activada)
help-tray =
    Solo el icono de la bandeja: busca actualizaciones al iniciarse
    y cada pocas horas, y abre la ventana al hacer clic
help-check = Buscar actualizaciones y listarlas (sale con 2 si hay alguna)
help-list = Cada app, con lo que está instalado y lo que está publicado
help-install = Instalar o actualizar apps por nombre (files, notes, edit, …)
help-update = Instalar todas las actualizaciones
help-remove = Quitar apps que instaló (sus ajustes y archivos se quedan)
help-remove-welcome = Quitar un Rivet Welcome que siga aquí de antes del cambio de nombre
help-desktop-entry = Añadir Rivet Manager al lanzador de apps (para este usuario)
help-help = Esta ayuda
help-version = La versión
help-old-name = rivet-welcome, su nombre antes de ser Rivet Manager, también lo ejecuta.
help-where =
    Las apps se instalan solo para ti (sin contraseña): los programas en ~/.local/bin, y las apps en
    tu lanzador, desde los archivos de { $url }.

## The command line: what the commands print. $app is an app's name.

cli-not-released = no publicada
cli-no-download = no hay descarga para este sistema
cli-mark-update = ← actualización
cli-mark-update-kept = ← actualización, mantenida en esta versión
cli-mark-kept = mantenida en esta versión
cli-running-from = { $version } (se ejecuta desde { $path })
cli-from = { $version } ({ $origin }: { $path })
cli-list-line = { $id } { $title } instalada { $have } publicada { $out }{ $mark }
cli-up-to-date = Las apps de Rivetsoft están al día.
cli-no-app = rivet-manager: no hay ninguna app llamada { $name } (consulta rivet-manager list)
cli-nothing-to-update = No hay nada que actualizar.
cli-not-updated-here = { $app }: no se actualiza aquí, { $why }
cli-kept-waits = { $app } se mantiene en { $version }, así que su actualización espera.
cli-not-released-yet = { $app }: aún no publicada
cli-no-download-build = { $app }: no hay descarga para este sistema (compílala desde el código fuente con rivet-tui build)
cli-already-installed = { $app } { $version } ya está instalada.
cli-installing = Instalando { $app } { $version }…
cli-installed = { $app } { $version } instalada.
cli-remove-which = rivet-manager: ¿qué app quitar? (consulta rivet-manager list)
cli-install-which = rivet-manager: ¿qué app instalar? (consulta rivet-manager list)
cli-not-installed-here = { $app }: no está instalada aquí (en { $folder })
cli-removed = { $app } quitada.
cli-added = { $path } añadido
cli-no-welcome = Aquí no hay ningún Rivet Welcome que quitar.
cli-welcome-removed = Rivet Welcome quitado. Sus ajustes ahora son de Rivet Manager.
cli-unknown-option = rivet-manager: opción desconocida { $option } (consulta --help)
cli-already-open = Rivet Manager ya está abierto.
cli-window-failed = rivet-manager: no se pudo abrir la ventana: { $error }
cli-tray-running = La bandeja de Rivet Manager ya está en marcha.
cli-tray-off = rivet-manager: la bandeja está desactivada (en los Ajustes de la ventana)
cli-no-tray = rivet-manager: todavía no hay bandeja donde mostrar el icono (aparece cuando se inicia el panel)

## Errors from setting up the launcher entry and the tray's sign-in entry. Clauses in lower case, after "rivet-manager: ".

error-no-program = no se encontró este programa
error-settings = no se pudieron guardar los ajustes: { $error }
error-write = no se pudo escribir { $path }: { $error }
error-remove = no se pudo quitar { $path }: { $error }
error-make = no se pudo crear { $path }: { $error }

## The AI Tools page: what AI assistants can do through rivet-tui, one row per tool.

tool-list_apps = Listar las apps de Rivetsoft
tool-list_apps-about = Cada app de Rivetsoft, con lo que está instalado, la versión que ofrece cada canal (stable, alpha, edge) y cuáles tienen actualizaciones.
tool-app_status = El estado de una app
tool-app_status-about = Una app de Rivetsoft: qué está instalado y dónde, su canal, qué ofrece cada canal y si hay una actualización.
tool-install_app = Instalar una app
tool-install_app-about = Instalar una app de Rivetsoft desde su versión publicada, o actualizarla si ya está instalada.
tool-update_apps = Instalar actualizaciones
tool-update_apps-about = Instalar las actualizaciones de una app de Rivetsoft, o de todas las apps si no se indica ninguna.
tool-pin_app = Mantener una app en una versión
tool-pin_app-about = Mantener una app de Rivetsoft en la versión que tiene, o en una versión dada (que se instala primero si no es la de aquí), para que las actualizaciones no la toquen; con unpin: true, dejar que vuelva a actualizarse.
tool-remove_app = Quitar una app
tool-remove_app-about = Quitar una app de Rivetsoft que instaló el usuario de este equipo: su programa, su entrada en el lanzador y sus iconos.
tool-doctor = Revisar este equipo
tool-doctor-about = Para cada app de Rivetsoft instalada, los programas y bibliotecas que le faltan aquí (como libmpv para Rivet Cinema) y lo que añade cada uno, además del PATH, la pantalla de inicio de sesión, el selector de archivos y la bandeja, cada uno con el comando de instalación para este sistema o lo que hay que hacer.
tool-list_plugins = Listar complementos
tool-list_plugins-about = Los complementos de Rivet Notes, Rivet Edit y Rivet Files: los instalados o que vienen con una app, y los de la lista de complementos, con las apps que amplía cada uno, su versión, si está activado y si hay una actualización.
tool-install_plugin = Instalar un complemento
tool-install_plugin-about = Instala un complemento de la lista de complementos, o lo actualiza si ya está instalado. Queda desactivado hasta que se active.
tool-turn_plugin = Activar o desactivar un complemento
tool-turn_plugin-about = Activa o desactiva un complemento instalado, en todas las apps que amplía.
tool-remove_plugin = Quitar un complemento
tool-remove_plugin-about = Quita un complemento que instaló la persona. Sus ajustes se conservan.

## Keyboard page groups of Rivet Manager's own.

group-help = Ayuda

## Building from source

card-build-source = Compilar desde el código…
card-download-instead = Descargar en su lugar
card-builds = Se compila desde el código
card-show-build = Mostrar
note-downloads = { $app } se descargará a partir de su próxima actualización
note-build-failed = No se pudo compilar { $app }: { $error }
note-build-stopped = Compilación de { $app } detenida
build-title = Compilar { $app } desde el código
build-line = La versión { $version } se compila en este equipo. Puede tardar un rato.
build-looking = Comprobando lo que hace falta…
build-need-rust = Rust { $version } o posterior
build-need-compiler = Compilador de C
build-found = Encontrado
build-missing = Falta
build-copy = Copiar
build-keep = Compilar también las actualizaciones
build-start = Compilar
build-meta = { $count ->
    [one] Versión { $version } · { $time } · un crate a la vez
   *[other] Versión { $version } · { $time } · { $count } crates a la vez
}
build-back = Volver a las aplicaciones
build-stop = Cancelar compilación
build-done = { $app } { $version } está compilada e instalada
build-stopped = Compilación detenida. Lo ya compilado se guarda para la próxima vez.
build-couldnt = No se pudo compilar { $app }
build-again = Reintentar
build-log = Abrir registro
build-close-title = ¿Detener la compilación y cerrar?
build-close-line = Al cerrar Rivet Manager se detiene la compilación.
build-close-yes = Detener y cerrar
build-close-no = Seguir compilando
install-close-title = ¿Cerrar cuando termine?
install-close-line = Rivet Manager sigue instalando o actualizando apps. Se cierra en cuanto terminen.
install-close-yes = Cerrar al terminar
install-close-no = Dejar abierto
system-close-title = ¿Cerrar cuando termine la actualización?
system-close-line = La actualización del sistema sigue en marcha. Rivet Manager se cierra en cuanto termine.
system-close-yes = Cerrar al terminar
system-close-no = Dejar abierto
settings-source = Compilación
settings-build-source = Compilar las aplicaciones desde el código
settings-build-hint = Tarda más que descargar y necesita Rust, un compilador de C y git.
settings-build-files = Los archivos de compilación ocupan { $size }
settings-build-remove = Eliminar
tray-building = Compilando { $app }…

## System updates.

view-system = Sistema
system-update = Actualizar ahora
system-check-again = Comprobar de nuevo
system-restart = Reiniciar ahora
system-updated = El sistema está actualizado.
system-looking = Buscando actualizaciones del sistema…
system-on-checked = { $system }, comprobado { $ago }
system-check-failed = No se pudieron buscar actualizaciones del sistema: { $error }.
system-flatpak-check-failed = No se pudieron buscar actualizaciones de Flatpak: { $error }
settings-system = Actualizaciones del sistema
settings-system-other = { $updater } actualiza este sistema.
settings-system-open = Abrir { $updater }
settings-system-open-failed = No se pudo abrir { $updater }: { $error }
settings-system-on = Actualizar el sistema desde Rivet Manager
settings-system-mixtape = Una sola actualización cubre los paquetes del sistema, el escritorio Rivet y las aplicaciones Flatpak.
settings-system-through = Las actualizaciones pasan por { $program }, y las aplicaciones Flatpak se actualizan con ellas.
settings-system-needs-packagekit = Necesita PackageKit, que no está instalado aquí.
settings-system-image = Este sistema se actualiza como una imagen entera, así que Rivet Manager le deja las actualizaciones.
settings-system-live = Una sesión en vivo no se actualiza. Las actualizaciones del sistema empiezan cuando esté instalado.
tray-system-ready = Hay actualizaciones del sistema listas: { $summary }
tray-system-update = Actualizar el sistema…
notify-system = Hay actualizaciones del sistema listas
notify-system-update = Actualizar
help-system = Abre la ventana en la vista Sistema
settings-in-shell = Las actualizaciones se ajustan en la Configuración de Rivet Shell.
settings-in-shell-open = Abrir Configuración
