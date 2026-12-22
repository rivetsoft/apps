# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The apps that use an account, by their short names (Rivet Mail is "Mail")

app-mail = Correo
app-calendar = Calendario
app-contacts = Contactos
apps-list = { $rest } y { $last }

## The Online Accounts page

section-accounts = Cuentas
accounts-none = Aún no hay cuentas. Añade una aquí o en Correo, Calendario o Contactos, y todas las apps de Rivet podrán usarla.
button-remove = Quitar…
button-reconnect = Volver a conectar
button-new-password = Nueva contraseña…
button-add-account = Añadir cuenta…
link-help = Ayuda con las cuentas
host-other = Otro
account-line = { $used ->
    [none] Ninguna app la usa aún
   *[some] { $count ->
        [one] La usa { $apps }
       *[other] La usan { $apps }
    }
}, { $how ->
    [own] inicia sesión con tu propia app
    [rivet] inicia sesión con la app de Rivet
   *[password] contraseña de aplicación
}
said-reconnected = { $user } vuelve a estar conectada.
error-no-email = { $provider } no indicó con qué cuenta se inició sesión, así que no se guardó.
said-added = Se añadió { $user }.

## The page's second card: the person's own Google and Microsoft apps (OAuth clients they made)

section-own-apps = Tus propias apps
button-forget = Olvidar
tip-forget = Las cuentas que iniciaron sesión con ella siguen funcionando.
own-app-not-set-up = Sin configurar
own-apps-hint = Configura una al añadir una cuenta con «Tu propia app».

## Removing an account and a new password

remove-title = ¿Quitar { $user }?
remove-unused = Ninguna app la usa aún. No cambia nada en { $provider }.
remove-used = { $count ->
    [one] { $apps } deja de usarla y quita lo que guarda de ella en este equipo.
   *[other] { $apps } dejan de usarla y quitan lo que guardan de ella en este equipo.
} No cambia nada en { $provider }.
remove-button = Quitar cuenta
said-removed = Se quitó { $user }.
error-remove = No se pudo quitar { $user }. { $error }
password-title = Nueva contraseña para { $user }
password-save = Guardar contraseña
field-app-password = Contraseña de aplicación
said-password-saved = Se guardó la nueva contraseña de { $user }.

## The Add Account setup

setup-title = Añadir una cuenta
setup-title-provider = Añadir una cuenta de { $provider }
setup-waiting = Termina de iniciar sesión en tu navegador.
button-stop = Detener
button-back = Atrás
setup-already = Ya en este equipo
button-use = Usar
setup-add-another = Añadir otra
button-other-server = Otro servidor
route-quick = Inicio rápido
route-own = Tu propia app
route-app-password = Contraseña de aplicación
hint-app-password = Usa una contraseña de aplicación de { $provider }, no la habitual.
link-make-app-password = Crear una contraseña de aplicación
hint-quick-google = La app de Google de Rivet: limitada a 100 personas, y Google muestra antes un aviso.
hint-quick-microsoft = Tu navegador se abre para iniciar sesión con Microsoft.
field-client-id = ID de cliente
field-client-secret = Secreto de cliente
field-accounts = Cuentas
hint-own-app = Tu propia app de { $provider } se configura una vez para todas las apps de Rivet.
link-own-app = Cómo crear una app de { $provider }
hint-two-step = Requiere la verificación en dos pasos en tu cuenta de Google.
hint-microsoft-browser = Las cuentas de Microsoft inician sesión en el navegador. Outlook.com no acepta contraseñas de apps de correo.
hint-google-mail-only = Google acepta contraseñas de aplicación solo para el correo.
field-use-for = Usarla para
field-address = Dirección
field-server = Servidor
field-user-name = Nombre de usuario
field-password = Contraseña
check-server-settings = Configuración del servidor
field-incoming = Entrante (IMAP)
field-outgoing = Saliente (SMTP)
field-port = Puerto
security-none = Ninguna
hint-your-address = Tu dirección
field-calendars = Calendarios
hint-optional-dav = Opcional: dav.example.org
name-dav-server = Servidor de calendarios y contactos
hint-keyring = La contraseña se guarda en tu llavero.
button-adding = Añadiendo…
button-add = Añadir cuenta
button-signing-in = Iniciando sesión…
button-sign-in = Iniciar sesión
audience-any = Personales y de trabajo o centro educativo
audience-personal = Solo personales
audience-work = Solo de trabajo o centro educativo
