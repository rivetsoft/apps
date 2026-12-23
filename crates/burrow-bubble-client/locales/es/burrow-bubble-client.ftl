# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## How long ago something happened. These follow "Synced" in last-synced.

ago-now = ahora mismo
ago-minute = hace un minuto
ago-minutes = { $count ->
    [one] hace { $count } minuto
   *[other] hace { $count } minutos
}
ago-hour = hace una hora
ago-hours = { $count ->
    [one] hace { $count } hora
   *[other] hace { $count } horas
}
ago-yesterday = ayer
ago-days = { $count ->
    [one] hace { $count } día
   *[other] hace { $count } días
}

## How an app's sync is going: the popover's heading, the icon's tooltip and the lines under them

unreachable = No se puede conectar con Burrow Bubble.
headline-synced = Sincronizado
headline-syncing = Sincronizando…
headline-waiting = { $count ->
    [one] { $count } cambio pendiente de enviar
   *[other] { $count } cambios pendientes de enviar
}
headline-offline = No se puede conectar con Burrow Bubble
headline-conflicts = { $count ->
    [one] { $count } conflicto por resolver
   *[other] { $count } conflictos por resolver
}
headline-problem = No se pudo sincronizar
headline-off = La sincronización está desactivada
tooltip = { $headline }. { $last }
last-synced = Sincronizado { $ago }.
last-never = Aún no se ha sincronizado.
off-line = Actívala en las Preferencias de Burrow Bubble.
off-line-for = Actívala para { $what } en las Preferencias de Burrow Bubble.
offline-line = No se puede conectar con Burrow Bubble. Los cambios hechos aquí se envían cuando vuelva.
waiting-line = { $count ->
    [one] { $count } cambio pendiente de enviar.
   *[other] { $count } cambios pendientes de enviar.
}
conflicts-line = Se cambió en dos dispositivos y se guardaron ambas versiones. Elige qué conservar.
line-off = La sincronización está desactivada.
line-conflicts = { $count ->
    [one] { $count } conflicto por resolver.
   *[other] { $count } conflictos por resolver.
}

## The status icon's popover

status-name = Burrow Bubble: { $status }
button-resolve = Resolver
button-resolve-all = Resolver todo
tip-resolve-all = No se perdería nada en ninguno.
tip-resolve-some = { $count ->
    [one] Resuelve el único en el que no se perdería nada.
   *[other] Resuelve los { $count } en los que no se perdería nada.
}
button-sync-now = Sincronizar ahora
button-preferences = Preferencias de Burrow Bubble…

## The Burrow Bubble page of Preferences

page-looking = Buscando…
section-server = Servidor
section-sync = Sincronización
section-ai = Acceso de la IA
page-code-hint = Para obtener un código, abre la página del servidor en un dispositivo vinculado y elige Pair a Device y luego Computer.
paired-with = Vinculado con { $server }.
paired-with-as = Vinculado con { $server } como { $name }.
check-sync-settings = Sincronizar la configuración
settings-hint = { $what } Al activarla se usa la configuración que ya está en el servidor.

## What an app syncs, in Rivet Manager's list of apps

data-bookmarks-label = Sincronizar marcadores
data-bookmarks-what = Tus marcadores y grupos, y la página de inicio en el servidor.
data-calendars-label = Sincronizar calendarios
data-calendars-what = Los calendarios de la cuenta de Burrow Bubble en Rivet Calendar.
data-vaults-label = Sincronizar bóvedas
data-vaults-what = Cada bóveda cuyo propio interruptor está activado en las Preferencias de Rivet Notes.

## Pairing this computer

field-server = Servidor
field-pairing-code = Código de vinculación
field-this-computer = Este equipo
button-pairing = Vinculando…
button-pair = Vincular
error-not-paired = Este equipo no está vinculado con ningún servidor de Burrow Bubble.
error-unknown-here = El servidor en esa dirección no conoce este equipo, así que es otro servidor. Comprueba la dirección.

## Changing the server's address and forgetting it

address-plain = Esta dirección no está cifrada. La app del móvil y las notificaciones necesitan una dirección https.
moved = El servidor responde ahora en { $server }.
button-checking = Comprobando…
button-use-new = Usar la nueva dirección
moved-done = Este equipo usa ahora { $server }. Cada app toma la nueva dirección la próxima vez que sincroniza.
button-change-address-open = Cambiar dirección…
field-new-address = Nueva dirección
address-hint = Para un servidor que se ha mudado: este equipo sigue vinculado y no se vuelve a enviar nada.
button-change-address = Cambiar dirección
button-forget-this = Olvidar este servidor…
forget-title = Olvidar este servidor
forget-line = Este equipo deja de sincronizarse con { $server }. Lo que ya tiene se queda, y la copia del servidor también.
button-forgetting = Olvidando…
button-forget-server = Olvidar servidor
pair-again-offer = Para usar ese servidor, vincula este equipo con él. Este equipo dejará entonces de usar { $server }.
button-pair-again = Volver a vincular en esta dirección
pair-again-hint = Para obtener un código, abre { $server } en un dispositivo vinculado con él y luego Preferences, Devices y Pair a Device.

## Pairing another device from this computer

button-pair-device = Vincular un dispositivo…
button-making-code = Creando un código…
pair-kind = Vincular:
kind-phone = Teléfono
kind-computer = Equipo
pair-kinds-hint = Un equipo puede vincular y olvidar dispositivos; un teléfono no.
pair-code-hint = En el nuevo dispositivo, abre { $server } e introduce este código. Funciona una vez, durante 2 minutos.
button-done = Listo
error-no-code = El servidor no dio ningún código. Inténtalo de nuevo.

## AI access

hidden-from-ai = Oculto para la IA
ai-allow = Permitir que los proveedores de IA accedan a mis datos
ai-allow-hint = Tus Rivets y los agentes de IA que dejes entrar solo leen lo que esté activado aquí.
ai-can-read = La IA puede leerlo
ai-memories = Tus Rivets siempre leen aquí sus recuerdos. Los agentes de IA, nunca.
