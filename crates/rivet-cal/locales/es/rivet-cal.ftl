# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Days and dates in Rivet Calendar. $weekday and $month are names from rivet-i18n (weekday-long or -short, month-long or -short); $day is the day of the month, $year the year. English puts the day first here, as Calendar always has.

day-full = { $weekday }, { $day } de { $month } de { $year }
day-long = { $weekday }, { $day } de { $month }
day-short = { $weekday } { $day } { $month }
day-month = { $day } de { $month }
day-month-year = { $day } { $month } { $year }
month-year = { $month } de { $year }
date-weekday = { $weekday }, { $day } { $month }
date-weekday-year = { $weekday }, { $day } { $month } { $year }
date-year = { $day } { $month } { $year }
list-separator = {", "}
list-and = { $rest } y { $last }

## When an event is, in its details.

span-all-day = { $date } · Todo el día
span-at = { $date } · { $time }
span-days = { $from } – { $to }
span-date-time = { $date }, { $time }

## How an event repeats, in words: "Weekly on Thursday", "Every 2 weeks on Monday and Wednesday", "Monthly on the third Thursday", "Yearly on December 18, 10 times". $n is how many days, weeks, months or years apart (2 or more); $on is one of the on- messages below, or a weekday or a list of them.

repeat-custom = Se repite con un patrón personalizado
repeat-daily = Cada día
repeat-every-days = Cada { $n } días
repeat-weekdays = Cada día laborable
repeat-weekly = Cada semana el { $on }
repeat-every-weeks-weekdays = Cada { $n } semanas los días laborables
repeat-every-weeks = Cada { $n } semanas el { $on }
repeat-monthly = Cada mes { $on }
repeat-every-months = Cada { $n } meses { $on }
repeat-yearly = Cada año { $on }
repeat-every-years = Cada { $n } años { $on }
repeat-times = { $count ->
    [one] { $head }, una vez
   *[other] { $head }, { $count } veces
}
repeat-until = { $head }, hasta el { $date }
nth = { $n }
nth-last = último
nth-second-last = penúltimo
nth-from-last = { $nth }.º desde el final
on-day = el día { $n }
on-last-day = el último día
on-weekday = { $day ->
   *[other] el { $n ->
        [1] primer
        [2] segundo
        [3] tercer
        [4] cuarto
        [5] quinto
       *[other] { $nth }
    } { $weekday }
}
on-weekday-of = { $m ->
   *[other] { $on } de { $month }
}
on-last-day-of = { $m ->
   *[other] el último día de { $month }
}
on-month-day = el { $day } de { $month }

## Why a calendar couldn't sync, be added or be refreshed: shown in Rivet Calendar under the line that says it. Sentences. $error is the system's or the server's reason; $status a number the server answered with. Messages about signing in stay English for now: Calendar reads them to offer Sign In Again.

what-calendars = los calendarios
what-this-calendar = este calendario
server-forbidden = El servidor no deja que esta cuenta vea { $what }.
server-missing = El servidor no tiene { $what } en esa dirección.
server-silent = El servidor no respondió.
server-answered = El servidor respondió { $status } al pedirle { $what }.
server-no-calendars = El servidor no tiene calendarios para esta cuenta.
server-refused-change = El servidor no aceptó un cambio ({ $status }).
not-on-server = Este calendario no está en un servidor.
account-gone = Su cuenta ya no existe: añádela de nuevo.
that-account-gone = Esa cuenta ya no existe: añádela de nuevo.
syncing-already = Ya se está sincronizando.
unpaired = Este equipo no está emparejado con un servidor de Burrow Bubble.
unpaired-any-more = Este equipo ya no está emparejado con ese servidor de Burrow Bubble. Vuelve a emparejarlo para sincronizar.
already-an-account = Ese servidor de Burrow Bubble ya es una de tus cuentas.
sign-in-no-provider = Este inicio de sesión no tiene proveedor.
password-account = Esta cuenta inicia sesión con contraseña, no en el navegador.
google-apis-off = Google rechazó los calendarios: el proyecto del cliente necesita activar Google Calendar API y CalDAV API.
google-answered = Google respondió { $status } al pedirle los calendarios.
google-no-calendars = Google no tiene calendarios para esta cuenta.
cant-save-account = No se pudo guardar la cuenta: { $error }
cant-make-calendar = No se pudo crear el calendario: { $error }
cant-save-calendar = No se pudo guardar el calendario: { $error }
synced-calendars = { $count ->
    [one] { $count } calendario sincronizado.
   *[other] { $count } calendarios sincronizados.
}

login-refused = El servidor no aceptó el nombre de usuario y la contraseña.
pairing-refused = El servidor no aceptó el emparejamiento de este equipo. Vuelve a emparejarlo para sincronizar.
microsoft-sign-in-refused = Microsoft no aceptó el inicio de sesión.
microsoft-event-refused = Microsoft no aceptó el evento nuevo.
no-client-id = Esta versión no tiene ID de cliente de { $provider }: quita la cuenta y vuelve a añadirla con el tuyo.
password-missing = Su contraseña no está en el llavero: vuelve a añadir la cuenta.
password-missing-remove = Su contraseña no está en el llavero: quita la cuenta y vuelve a añadirla.
not-signed-in = No tiene la sesión iniciada: quita la cuenta y vuelve a añadirla.
feed-not-address = Eso no es una dirección web: debe empezar por webcal:// o https://.

## Subscribed calendars (feeds).

feed-needs-curl = Los feeds se leen con curl, que no está instalado. Instala curl para suscribirte.
feed-silent = La dirección no respondió.
feed-no-calendar = La dirección no devolvió un calendario ({ $error }).
feed-not-calendar = La dirección respondió, pero no con un calendario.
feed-not-subscription = Este calendario no es una suscripción.
feed-refreshing-already = Ya se está actualizando.

## Microsoft (Outlook) calendars.

microsoft-forbidden = Microsoft no deja que esta cuenta haga eso.
microsoft-silent = Microsoft no respondió.
microsoft-answered = Microsoft respondió { $status }: { $message }
microsoft-answered-plain = Microsoft respondió { $status }.
microsoft-no-calendar = Microsoft ya no tiene ese calendario.
microsoft-no-calendars = Microsoft no tiene calendarios para esta cuenta.
outlook-cant-repeat = Outlook no puede repetir un evento así: cambia cómo se repite o créalo en un calendario propio.
event-no-start = Un evento de aquí no tiene inicio.

## Accounts, subscriptions and conflict copies.

added-already = { $account } ya está añadida.
no-client-id-add = Esta compilación no tiene ID de cliente de { $provider }: usa el tuyo.
bubble-already-there = Una cuenta de Burrow Bubble ya está en el servidor.
subscription-name = Suscripción
conflict-title = { $title } (conflicto, { $device }, { $day })
conflict-untitled = Evento
conflict-device = este equipo
