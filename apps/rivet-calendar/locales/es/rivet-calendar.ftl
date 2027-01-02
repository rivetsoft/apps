# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-calendar --help, and what it prints. Keep the commands, their options and the words in capitals (DAY, UID, URL, NAME…) as they are; the descriptions are lined up after them by the program. A description of several lines keeps its line breaks.

help-title = Rivet Calendar: tus eventos por día, semana o mes, desde carpetas simples o cuentas en línea
help-usage = Uso:
help-desktop-entry = Añadir Rivet Calendar al lanzador de apps (para este usuario)
help-help = Esta ayuda
help-version = La versión
cli-added = Añadido { $path }
help-open = Abrir la ventana en el día de hoy
help-date = …en ese día
help-event = …con ese evento abierto
help-webcal = Abrir la ventana y preguntar si suscribirse a ese feed
help-file = Abrir la ventana y preguntar a qué calendario añadir sus eventos
help-list = Mostrar los eventos de los próximos DAYS días (7 si no se indica)
help-subscribe = Suscribirse a un feed de calendario (webcal:// o https://)
help-refresh = Volver a leer ahora todos los feeds suscritos
help-account-add = Añadir una cuenta CalDAV (la contraseña se lee de la entrada)
help-account-sign-in =
    Añadir una cuenta de Google o Microsoft, iniciando sesión en el
    navegador; con tu propio ID de cliente (el secreto de cliente
    de Google se lee entonces de la entrada)
help-accounts = Las cuentas
help-account-remove = Quitar una (sus calendarios de aquí van a la Papelera)
help-sync = Sincronizar ahora todos los calendarios de un servidor
help-reminders = Mostrar los recordatorios de los eventos como notificaciones, sin ventana (la ventana inicia esto)
help-shell-plugin = Ejecutarse como el complemento Calendar de Rivet Shell (lo inicia el shell)
help-mcp =
    Ofrecer los calendarios a los asistentes de IA como herramientas,
    por la entrada y la salida estándar (MCP)
help-folders =
    Cada calendario es una carpeta de archivos .ics en ~/.local/share/rivet-calendar (la estructura
    que usan vdirsyncer y khal), con su nombre y color en displayname y color.
    Las suscripciones se vuelven a leer cada 6 horas mientras la ventana o el complemento del panel están abiertos.

## Errors on the command line, after "rivet-calendar: ". Clauses in lower case. $error is the system's reason.

error-no-program = no se encontró este programa: { $error }
error-settings = no se pudieron guardar los ajustes: { $error }
error-write = no se pudo escribir { $path }: { $error }
error-window = no se pudo abrir la ventana: { $error }

## What the commands print. Lines after "rivet-calendar: " are lower case.

cli-subscribe-what = ¿suscribirse a qué? (rivet-calendar subscribe URL [NAME])
cli-subscribed = Suscrito: { $path }
cli-client-secret = Secreto de cliente
cli-password-for = Contraseña de { $user }
cli-sign-in = Inicia sesión en { $provider } en el navegador que se abre.
cli-account-add-usage = account add URL USER [NAME] (la contraseña se lee de la entrada)
cli-account-remove-usage = account remove ID (rivet-calendar account list)
cli-account-signed-in = { $id }  { $name } ({ $user } en { $provider })
cli-account-own-client = { $id }  { $name } ({ $user } en { $provider }, ID de cliente propio)
cli-account-password = { $id }  { $name } ({ $user } en { $url })
cli-synced = { $down } recibidos, { $up } enviados, { $removed } eliminados
cli-merged = { $merged } cambiados en dos sitios y combinados, { $copies } guardados como copias en conflicto
cli-all-day = todo el día

## Counts.

events-count = { $count ->
    [one] { $count } evento
   *[other] { $count } eventos
}
calendars-count = { $count ->
    [one] { $count } calendario
   *[other] { $count } calendarios
}
added-calendars = { $count ->
    [one] { $count } calendario añadido
   *[other] { $count } calendarios añadidos
}
ago-now = ahora mismo
ago-minutes = hace { $count } min
ago-hours = hace { $count } h
ago-days = { $count ->
    [one] hace { $count } día
   *[other] hace { $count } días
}

## Dates in the toolbar's title. $from and $to are days of the month (numbers), $month a month's name and $year the year. Days and months in full come from rivet-cal.

week-in-month = { $from }–{ $to } de { $month } de { $year }
week-in-month-short = { $from }–{ $to } { $month }
range = { $from } – { $to }

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = Archivo
menu-edit = Editar
menu-view = Ver
menu-help = Ayuda
menu-button = Menú
menu-accounts = Cuentas
menu-add-account = Añadir una cuenta…
menu-add-google = Añadir una cuenta de Google…
menu-add-microsoft = Añadir una cuenta de Microsoft…
menu-add-bubble = Añadir una cuenta de Burrow Bubble…

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-new_event = Nuevo evento
action-new_calendar = Nuevo calendario…
action-subscribe = Suscribirse a un feed…
action-import = Importar eventos…
action-sync = Sincronizar ahora
action-today = Hoy
action-later = Después
action-earlier = Antes
action-view_day = Día
action-view_week = Semana
action-view_month = Mes
action-view_agenda = Agenda
action-about = Acerca de Rivet Calendar
key-earlier-or-later = Antes o después
key-move-between-days-in-the-month = Moverse entre los días del mes
key-open-the-day-s-event-or-make-one = Abrir el evento del día o crear uno
key-close-the-event-or-a-dialog = Cerrar el evento o un diálogo
key-delete-the-open-event = Eliminar el evento abierto
keys-left-right = Izquierda / Derecha
keys-arrows = Flechas
keys-delete = Supr
keys-left = Izquierda
keys-right = Derecha

## The toolbar.

tip-hide-sidebar = Ocultar la barra lateral
tip-show-sidebar = Mostrar la barra lateral
tip-previous = Anterior
tip-next = Siguiente
tip-view = Vista

## The sidebar: the month, the calendars, and how syncing went.

previous-month = Mes anterior
next-month = Mes siguiente
calendars = Calendarios
tip-new-calendar = Nuevo calendario o suscripción
calendar-read-only-name = { $name } (solo lectura)
feed-tip =
    Suscrito a { $url }
    Actualizado { $when }
feed-not-yet = aún no
synced-with = Sincronizado con { $name }
item-rename = Cambiar nombre o color…
item-refresh = Actualizar ahora
item-change-server = Cambiar la dirección del servidor…
item-move-to-bubble = Mover a Burrow Bubble…
item-remove-account = Quitar la cuenta…
item-unsubscribe = Cancelar la suscripción…
item-trash = Mover a la Papelera…
refreshing = Actualizando { $name }…
no-calendars = Aún no hay calendarios
no-calendars-line = Crea uno con +.
reading = Leyendo tus calendarios…
syncing = Sincronizando…
foot-dismiss = Haz clic para cerrar
foot-cant-sync = No se pudo sincronizar
foot-cant-sync-tip = No se pudo sincronizar { $names }. Haz clic para reintentar.
foot-synced = Sincronizado { $ago }
foot-not-synced = Aún sin sincronizar
sync-what = tus calendarios

## The day, week, month and agenda views.

untitled = Evento sin título
all-day = Todo el día
all-day-event = Todo el día, { $title }
times-to = { $from } a { $to }
month-cell-help = Las flechas se mueven entre los días, y Enter abre el primer evento.
more = { $count } más
more-on = { $count ->
    [one] { $count } evento más el { $day }
   *[other] { $count } eventos más el { $day }
}
agenda-empty = Nada en los { $days } días desde el { $day }
agenda-empty-line = Los eventos que añadas aparecen aquí, día a día.
agenda-today = Hoy · { $day }
search-hint = Buscar eventos
search-none = Ningún evento coincide con «{ $query }»
search-none-line = La búsqueda mira títulos, lugares, notas e invitados.
search-upcoming = Próximos
search-earlier = Anteriores
in-calendars = En { $names }

## The event editor.

editor-title = Evento
field-title = Título
field-all-day = Todo el día
field-starts = Empieza
field-ends = Termina
field-calendar = Calendario
calendar-all-only = Para mover la serie a otro calendario, elige «Todos».
field-repeats = Se repite
field-remind = Recordar
remind-none = Ninguno
remind-at-start = Al empezar
remind-minutes = { $n ->
    [one] { $n } minuto antes
   *[other] { $n } minutos antes
}
remind-hours = { $n ->
    [one] { $n } hora antes
   *[other] { $n } horas antes
}
remind-days = { $n ->
    [one] { $n } día antes
   *[other] { $n } días antes
}
remind-on-the-day = El mismo día a las { $time }
remind-day-before = El día anterior a las { $time }
remind-custom = Personalizado
field-place = Lugar
field-invite = Invitar
field-notes = Notas
field-start-date = Fecha de inicio
field-start-time = Hora de inicio
field-end-date = Fecha de fin
field-end-time = Hora de fin
optional = Opcional
read-only-calendar = Calendario de solo lectura
repeat-never = No se repite
repeat-daily = Cada día
repeat-weekly = Cada semana
repeat-weekdays = Cada día laborable
repeat-monthly = Cada mes
repeat-yearly = Cada año
repeat-custom = Personalizado
button-delete = Eliminar…
button-save = Guardar
button-cancel = Cancelar
this-one = Solo este
every-one = Todos
this-or-every-tip = Cambiar esta repetición o todas

## Why an event couldn't be saved. Sentences.

bad-start-date = La fecha de inicio no es válida: escríbela como 2026-11-24.
bad-end-date = La fecha de fin no es válida: escríbela como 2026-11-24.
ends-before-starts-date = Termina antes de empezar: elige una fecha de fin posterior.
bad-start-time = La hora de inicio no es válida: escríbela como 9:30 o 14:00.
bad-end-time = La hora de fin no es válida: escríbela como 9:30 o 14:00.
ends-before-starts = Termina antes de empezar: elige un final posterior.
bad-email = «{ $address }» no es una dirección de correo.
calendar-read-only = «{ $name }» es de solo lectura: sus eventos no se pueden cambiar aquí.
all-read-only = Todos los calendarios de aquí son de solo lectura. Crea uno con + junto a Calendarios.
cant-save-event = No se pudo guardar el evento: { $error }
cant-delete-event = No se pudo eliminar el evento: { $error }
cant-answer = No se pudo guardar tu respuesta: { $error }

## Deleting an event.

delete-ask = ¿Eliminar este evento?
delete-titled-ask = ¿Eliminar «{ $title }»?
delete-occurrence-ask = ¿Eliminar esta repetición del evento?
delete-titled-occurrence-ask = ¿Eliminar esta repetición de «{ $title }»?
delete-occurrence-line = Las demás se quedan. No se puede deshacer.
delete-line = Se quita del calendario para siempre.
delete-button = Eliminar evento

## An event's details.

answer-accepted = Aceptado
answer-declined = Rechazado
answer-maybe = Quizás
answer-waiting = Sin respuesta
reply-going = ¿Asistirás?
reply-yes = Sí
reply-maybe = Quizás
reply-no = No
answers-accepted = { $count } aceptados
answers-declined = { $count } rechazados
answers-maybe = { $count } quizás
answers-waiting = { $count } sin respuesta
guests = { $count ->
    [one] { $count } invitado
   *[other] { $count } invitados
}
guest-organizer = { $name } · Organizador
guest-optional = { $name } · Opcional
show-all = Mostrar los { $count }
canceled = Cancelado
join = Unirse a { $service }
meeting = Reunión
copy-link = Copiar enlace
link-copied = Enlace copiado
link-refused = Desde un evento solo se abren enlaces web, de correo, de teléfono y de mapa.
call = Llamar
pin = PIN { $pin }
joining-show = Mostrar los datos para unirse
joining-hide = Ocultar los datos para unirse
edit = Editar

## Calendars and subscriptions.

first-calendar = Personal
cal-edit-title = Calendario
subscribe-title = Suscribirse a un feed
new-calendar-title = Nuevo calendario
feed-hint = dirección webcal:// o https://
feed-address = Dirección del feed
name = Nombre
name-feed-hint = Nombre (el del feed si se deja vacío)
color-n = Color { $n }
subscribing = Suscribiendo…
subscribe = Suscribirse
make-calendar = Crear calendario
subscribed = Suscrito: { $events }
subscriptions-updated = Suscripciones actualizadas
cant-save-calendar = No se pudo guardar el calendario: { $error }
cant-save-read-only = No se pudo guardar el calendario: la carpeta es de solo lectura.
unsubscribe-ask = ¿Cancelar la suscripción a «{ $name }»?
unsubscribe-line = Sus eventos desaparecen de tu calendario. Vuelve a suscribirte para recuperarlos.
unsubscribe-button = Cancelar suscripción
trash-ask = ¿Mover «{ $name }» a la Papelera?
trash-line = Sus eventos se van con él. Restáuralo desde la Papelera para recuperarlos.
trash-button = Mover a la Papelera
cant-trash = No se pudo mover «{ $name }» a la Papelera: { $error }

## Adding events from a file.

picker-import = Importar eventos
drop-add = Suelta para añadir eventos
not-calendar-file = { $file } no es un archivo de calendario.
no-events-in = { $file } no contiene eventos.
cant-open-file = No se pudo abrir { $file }: { $error }.
import-all-read-only = Todos los calendarios de aquí son de solo lectura. Crea uno con + junto a Calendarios y vuelve a abrir el archivo.
import-ask = ¿Añadir { $events } de { $file }?
import-button = Añadir eventos
import-line = Un evento que ya esté en ese calendario se reemplaza por el del archivo.
into = En
added-events = Añadidos: { $events }
cant-add-events = No se pudieron añadir los eventos: { $error }

## Accounts and syncing.

removed = Quitadas: { $names }
synced = Sincronizado
synced-copies = { $count ->
    [one] Sincronizado. 1 evento cambió en dos sitios: la versión de este equipo se guarda como copia.
   *[other] Sincronizado. { $count } eventos cambiaron en dos sitios: las versiones de este equipo se guardan como copias.
}
sign-in-finish = Termina de iniciar sesión en el navegador.
signed-in = Sesión iniciada
sign-in-failed = Calendar no pudo iniciar sesión. Inténtalo de nuevo.
fix-sign-in = Volver a iniciar sesión
fix-retry = Reintentar
fix-stop = Detener
notice-no-client = Esta copia de Calendar no puede iniciar sesión en { $provider }. Quita la cuenta y vuelve a añadirla con tu propio ID de cliente.
notice-sign-in = { $count ->
    [one] { $provider } no aceptó el inicio de sesión de Calendar. Vuelve a iniciar sesión para mantener este calendario al día.
   *[other] { $provider } no aceptó el inicio de sesión de Calendar, así que { $count } calendarios no se pudieron sincronizar. Vuelve a iniciar sesión para mantenerlos al día.
}
notice-password = Calendar no pudo iniciar sesión con la contraseña de esta cuenta. Quita la cuenta y vuelve a añadirla.
notice-retry = { $count ->
    [one] { $count } calendario no se pudo sincronizar. Calendar lo vuelve a intentar en 5 minutos.
   *[other] { $count } calendarios no se pudieron sincronizar. Calendar lo vuelve a intentar en 5 minutos.
}
adding-account = Añadiendo la cuenta…
waiting-browser = Esperando al navegador…
adding-bubble = Añadiendo Burrow Bubble…
moving-to-bubble = Moviendo a Burrow Bubble…
bubble-add-title = Añadir una cuenta de Burrow Bubble
bubble-syncs = Rivet Calendar sincroniza en ambos sentidos los calendarios de { $server }.
bubble-app-password = Los teléfonos y otras apps de calendario usan una contraseña de app, creada en la página del servidor.
adding = Añadiendo…
add-account = Añadir cuenta
server-address-title = Dirección del servidor
paired-with = Emparejado con { $url }
not-paired = Este equipo no está emparejado con un servidor de Burrow Bubble.
remove-ask = ¿Quitar «{ $name }»?
remove-button = Quitar cuenta
remove-line = Sus calendarios de aquí van a la Papelera. En el servidor se quedan como están.
cant-remove = No se pudo quitar «{ $name }»: { $error }
move-ask = ¿Mover «{ $name }» a Burrow Bubble?
move-button = Mover cuenta
move-line = Se sincroniza desde el servidor, aunque Rivet Calendar no esté abierto, y deja este equipo.
keep-here = Dejarla aquí
pair-button = Emparejar…
pair-first = Empareja primero este equipo con un servidor de Burrow Bubble.
now-syncs = «{ $name }» ahora se sincroniza desde Burrow Bubble.

## Preferences.

page-accounts = Cuentas
prefs-general-about = Cómo muestra el calendario los días y las horas
prefs-appearance-about = El estilo, los colores y el tamaño del texto
prefs-accounts-about = Calendarios en línea sincronizados con este equipo
prefs-cloud-about = Tu Burrow y lo que se sincroniza con él
prefs-tools-about = Lo que pueden usar los asistentes de IA y cuándo preguntan
prefs-keyboard-about = Las teclas y lo que hacen
about-line = Un calendario guardado en carpetas .ics simples.
days-and-times = Días y horas
weeks-start-on = Las semanas empiezan el
times = Horas
show-sidebar = Mostrar la barra lateral
show-menu-bar = Mostrar la barra de menús
reminders = Recordatorios
show-reminders = Mostrar recordatorios
show-reminders-hint = Aparecen como notificaciones, aunque Calendario esté cerrado.
reminder-open = Abrir
reminder-snooze = Posponer 10 minutos
reminder-dismiss = Descartar
your-accounts = Tus cuentas
no-accounts = Aún no hay cuentas. Añade una abajo para sincronizar sus calendarios.
user-at = { $user } en { $server }
remove = Quitar…
remove-named = Quitar { $name }
add-an-account = Añadir una cuenta
add-account-button = Añadir cuenta…
add-bubble-button = Burrow Bubble…
add-bubble-named = Añadir una cuenta de Burrow Bubble
accounts-hint = Una cuenta añadida una vez, aquí o en otra app de Rivetsoft, está disponible en las apps de Rivetsoft.
cloud-why = Empareja este equipo con tu Burrow para que tus calendarios sean iguales en todos tus dispositivos.
cloud-not-added = Los calendarios del servidor aún no están en Calendar.
cloud-add = Añadir sus calendarios
cloud-add-hint = Calendar los añade y los sincroniza en ambos sentidos. Tus otros calendarios se quedan como están.
cloud-switch-hint = Todos los calendarios de la cuenta de Burrow Bubble. Tus otras cuentas siguen sincronizándose.

## Its tools for AI assistants, as the AI Tools page shows them.

tool-list_events = Listar eventos
tool-list_events-about = Los eventos desde un día en adelante, los primeros antes, un evento que se repite una vez por cada vez que ocurre, y los calendarios que hay.
tool-add_event = Añadir un evento
tool-add_event-about = Crea un evento.
tool-change_event = Cambiar un evento
tool-change_event-about = Cambia lo indicado de un evento, por su uid de calendar_list_events; el resto se queda.
