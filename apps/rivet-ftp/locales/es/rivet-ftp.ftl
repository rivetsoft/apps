# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-ftp --help and what the commands print. Keep the commands, options, NAME, ADDRESS, KEY, FOLDER, TEXT and COMMAND as they are.

help =
    Rivet FTP: copia archivos entre tu equipo y servidores por SFTP, FTP y FTPS, lado a lado

    Uso:
      rivet-ftp                          Abre la ventana
      rivet-ftp open NAME                Abre la ventana y se conecta
      rivet-ftp list                     Muestra las conexiones guardadas
      rivet-ftp add NAME ADDRESS [opciones]
                                         Guarda una conexión, por ejemplo
                                           rivet-ftp add "Work site" sftp://me@example.com/var/www
          --key KEY                      Clave SSH con la que iniciar sesión: un nombre de
                                         rivet-ftp keys (id_ed25519) o un archivo
          --local FOLDER                 Carpeta que abrir en este equipo
          --note TEXT                    Una nota para ti
          --category NAME                Un grupo para ella en la barra lateral
          --replace                      Reemplaza una conexión con el mismo nombre
          --implicit                     FTPS con TLS desde el principio (puerto 990)
          --active                       Modo activo de FTP: el servidor conecta de vuelta
      rivet-ftp remove NAME              Olvida una conexión
      rivet-ftp show NAME                Todo lo guardado sobre una conexión
      rivet-ftp url NAME                 Su dirección, para otros programas
      rivet-ftp ssh NAME [COMMAND...]    Inicia sesión con ssh, en la carpeta remota guardada
                                         (o ejecuta COMMAND allí)
      rivet-ftp sftp NAME                Abre la línea de comandos de sftp allí
      rivet-ftp keys                     Tus claves SSH y qué conexiones las usan
      rivet-ftp shell-plugin             Funciona como el complemento FTP de Rivet Shell (lo inicia el shell)
      rivet-ftp mcp                      Ofrecer sus herramientas a asistentes de IA por la entrada y salida estándar
      rivet-ftp --install-desktop-entry  Añade Rivet FTP al lanzador de apps (para este usuario)
      rivet-ftp ssh-config               Cómo llegar a las conexiones guardadas por su nombre
                                         desde ssh, scp, rsync y git

      ssh y sftp aceptan --print para mostrar el comando en lugar de ejecutarlo.
      NAME puede ser el nombre o su forma corta de ssh ("Work site" o work-site).

    Las direcciones son como sftp://usuario@servidor:puerto/carpeta, ftp://… o ftps://…;
    usuario@servidor solo significa SFTP. Las contraseñas nunca se guardan en el archivo de
    conexiones (~/.config/rivet-ftp/connections.conf); los inicios de sesión SSH usan tus claves o el agente ssh.
cli-added = Añadido { $path }
error-no-program = no se encontró este programa: { $error }
error-write = no se pudo escribir { $path }: { $error }
error-window = no se pudo abrir la ventana: { $error }
cli-cant-save = no se pudo guardar { $path }: { $error }
cli-removed = Se eliminó "{ $name }".
cli-which = ¿qué conexión? (rivet-ftp { $command } NAME)
cli-one-name = rivet-ftp { $command } acepta un solo nombre; pon entre comillas los nombres con espacios
cli-sftp-no-command = sftp no acepta un comando; usa rivet-ftp ssh NAME COMMAND
cli-cant-start = no se pudo iniciar { $command }: { $error }
cli-ssh-config-kept = { $count ->
    [one] Rivet FTP guarda una configuración de ssh con tu { $count } conexión SFTP en
   *[other] Rivet FTP guarda una configuración de ssh con tus { $count } conexiones SFTP en
}
cli-ssh-config-add = Para llegar a ellas por su nombre desde ssh, scp, rsync y git, añade esta línea cerca del principio de ~/.ssh/config:
cli-ssh-config-example = Luego, por ejemplo:  { $command }
cli-unknown-command = comando desconocido "{ $command }" (consulta rivet-ftp --help)
cli-needs-value = { $option } necesita un valor
cli-unknown-option = opción desconocida { $option }
cli-add-usage = uso: rivet-ftp add NAME ADDRESS (por ejemplo: rivet-ftp add "Work site" sftp://me@example.com/var/www)
cli-key-sftp = --key es para conexiones SFTP (SSH)
cli-implicit-ftps = --implicit es para conexiones FTPS
cli-active-ftp = --active es para conexiones FTP y FTPS
cli-no-key-file = no hay ningún archivo de clave { $path } (consulta rivet-ftp keys)
cli-saved = Se guardó "{ $name }" ({ $address }).
cli-log-in-with = Inicia sesión con:  { $command }
cli-no-keys = No hay claves SSH en { $folder }. Crea una en Rivet FTP (Preferencias, Claves SSH) o con ssh-keygen.
cli-col-key = CLAVE
cli-col-type = TIPO
cli-col-passphrase = FRASE DE PASO
cli-col-agent = AGENTE
cli-col-used-by = USADA POR
cli-yes = sí
cli-no = no
cli-none-saved = Aún no hay conexiones guardadas. Añade una con:
cli-col-name = NOMBRE
cli-col-address = DIRECCIÓN
cli-show-address = Dirección
cli-show-type = Tipo
cli-show-server = Servidor
cli-show-server-port = { $server }  (puerto { $port })
cli-show-user = Usuario
cli-show-key = Clave SSH
cli-show-remote = Remota
cli-show-local = Local
cli-show-category = Categoría
cli-show-note = Nota
cli-show-tls = Cifrado
cli-show-mode = Modo
cli-show-from-terminal = Desde una terminal: { $command }   (o { $alias } con la línea Include; consulta rivet-ftp ssh-config)
cli-not-found-none = no hay ninguna conexión llamada "{ $name }" (aún no hay ninguna guardada)
cli-not-found = no hay ninguna conexión llamada "{ $name }"; guardadas: { $saved }

## The window: the two panes, the saved connections beside them and the transfers under them. "This computer" is the person's own computer; "the server" is the one connected to.

side-connections = Conexiones
side-empty = No hay conexiones guardadas
side-empty-line = Añade una con el botón +
tip-new-connection = Conexión nueva
cat-collapse = Contraer
cat-expand = Expandir
cat-new-here = Conexión nueva aquí…
cat-rename = Renombrar la categoría…
cat-name =
    { $name }, { $count ->
        [one] { $count } conexión
       *[other] { $count } conexiones
    }
cat-tip-open = Haz clic para contraer · clic derecho para más
cat-tip-closed = Haz clic para abrir · clic derecho para más
conn-connect = Conectar
conn-connect-tab = Conectar en una pestaña nueva
conn-edit = Editar…
conn-copy-ssh = Copiar el comando SSH
conn-move = Mover a la categoría
conn-category-none = Ninguna
conn-new-category = Categoría nueva…
conn-remove = Quitar
conn-tip-server = Servidor
conn-tip-type = Tipo
conn-tip-type-port = { $kind }, puerto { $port }
conn-tip-key = Clave SSH
conn-tip-remote = Carpeta del servidor
conn-tip-local = Carpeta local
pane-local = Este equipo
pane-server = Servidor
state-connecting = Conectando…
state-connected = Conectado
state-not-connected = Sin conexión
state-at = { $state }: { $address }
tip-refresh = Recargar
tip-up = Subir una carpeta
filter-local = Filtrar esta carpeta
filter-server = Filtrar la carpeta del servidor
column-name = Nombre
column-size = Tamaño
column-modified = Modificado
pane-not-connected-line = Elige una conexión guardada o escribe una dirección arriba
pane-cant-open = No se pudo abrir esta carpeta
pane-no-match = Nada coincide
pane-empty = Esta carpeta está vacía
pane-local-name = Archivos en este equipo
pane-server-name = Archivos en el servidor
drop-upload = Suelta para subir
drop-download = Suelta para descargar
pane-items = { $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
}
pane-selected = { $selected ->
    [one] { $selected } de { $count } seleccionado
   *[other] { $selected } de { $count } seleccionados
}
send-upload = Subir
send-download = Descargar
tip-connect-first = Conéctate primero a un servidor
tip-select-first = Selecciona archivos primero
path-name = Ruta
path-type = Escribe una ruta
crumb-home = Carpeta personal
crumb-file-system = Sistema de archivos
kind-folder = Carpeta
items = { $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
}
date-recent = { $day }/{ $month } { $time }
date-old = { $day }/{ $month }/{ $year }
date-full = { $date }, { $time }

## Right-clicking files.

item-open = Abrir
item-open-with = Abrir con
item-no-apps = No hay apps para este tipo de archivo
item-upload-one = Subir "{ $name }"
item-upload-many = { $count ->
    [one] Subir { $count } elemento
   *[other] Subir { $count } elementos
}
item-download-one = Descargar "{ $name }"
item-download-many = { $count ->
    [one] Descargar { $count } elemento
   *[other] Descargar { $count } elementos
}
item-properties = Propiedades
item-new-folder = Crear una carpeta nueva…
item-reload = Recargar
item-select-all = Seleccionar todo

## The transfers under the panes.

status-transfers = Transferencias
status-editing = Editando
status-editing-files = { $count ->
    [one] { $count } archivo, guardado de vuelta en el servidor
   *[other] { $count } archivos, guardados de vuelta en el servidor
}
queue-title = Transferencias
queue-to-go = { $count ->
    [one] falta { $count }
   *[other] faltan { $count }
}
queue-done = { $count ->
    [one] { $count } terminada
   *[other] { $count } terminadas
}
queue-failed = { $count ->
    [one] { $count } fallida
   *[other] { $count } fallidas
}
queue-clear = Quitar las terminadas
queue-retry-failed = Reintentar las fallidas
queue-empty = Aún no hay transferencias
queue-empty-line = Arrastra archivos entre los paneles o usa Subir y Descargar
job-done = Listo
job-took = { $what } en { $time }
job-speed = { $speed }/s
job-of = { $got } de { $total }
job-left = quedan { $time }
job-uploading = Subiendo · { $time }
job-downloading = Descargando · { $time }
job-waiting = En espera
job-to = a { $folder }
job-from-to =
    De { $from }
    A { $to }
job-upload-name = Subir { $name }, { $status }
job-download-name = Descargar { $name }, { $status }
job-retry = Reintentar
job-retry-elsewhere = Conéctate a { $server } para reintentarlo
job-remove = Quitar de la lista
job-disconnected = Desconectado
time-under-second = menos de un segundo
time-s = { $s } s
time-min-s = { $min } min { $s } s
time-h-min = { $h } h { $min } min

## The toolbar and the tabs.

toolbar-name = Barra de herramientas
toolbar-customize = Personalizar la barra de herramientas…
toolbar-reset = Restablecer la barra de herramientas
quick-tip = Conectar sin guardar
quick-tip-keys = Conectar sin guardar ({ $keys } para escribir una dirección)
quick-hint = usuario@servidor  o  sftp://usuario@servidor:puerto/carpeta
quick-name = Dirección a la que conectarse
tip-disconnect = Desconectar
tip-connections = Conexiones guardadas
tip-transfers = Transferencias
tip-hidden = Mostrar archivos ocultos
tip-up-active = Subir una carpeta en el panel activo
tip-reload-active = Recargar el panel activo
tip-home = Tu carpeta personal
tip-server-home = La carpeta personal del servidor
tip-new-folder = Carpeta nueva en el panel activo
tip-upload = Subir la selección
tip-download = Descargar la selección
tip-edit = Abrir el archivo del servidor en un editor
tip-new-tab = Pestaña nueva
tab-connecting = Conectando con { $address }
tab-asking = Esperando tu respuesta: abre la pestaña
tab-waiting = { $count ->
    [one] { $count } transferencia en curso
   *[other] { $count } transferencias en curso
}

## The menu bar.

menu-file = Archivo
menu-edit = Editar
menu-view = Ver
menu-go = Ir
menu-transfer = Transferir
menu-help = Ayuda
menu-button = Menú
menu-connect-to = Conectar con
menu-close-tab = Cerrar la pestaña
menu-close-tab-disconnect = Cerrar la pestaña (desconectar)
menu-sort = Ordenar los elementos
menu-sort-name = Por nombre
menu-sort-size = Por tamaño
menu-sort-modified = Por fecha de modificación

## The connection editor.

form-new-title = Conexión nueva
form-edit-title = Editar la conexión
form-line = Se guarda para esta ventana y para rivet-ftp en una terminal
form-name = Nombre
form-name-hint = Sitio del trabajo
form-category = Categoría
form-categories = Categorías en uso
form-server = Servidor
form-type = Tipo
form-sftp-tip = Archivos por SSH: tus claves y el agente ssh
form-ftps-tip = FTP sobre TLS (cifrado)
form-ftp-tip = FTP simple (nada va cifrado)
form-tls = Cifrado
form-tls-explicit = Explícito
form-tls-explicit-tip = Inicia TLS después de conectar (AUTH TLS), normalmente en el puerto 21
form-tls-implicit = Implícito
form-tls-implicit-tip = TLS desde el principio, normalmente en el puerto 990
form-mode = Modo
form-mode-passive = Pasivo
form-mode-passive-tip = Este equipo abre cada conexión de datos, lo que funciona con la mayoría de los routers
form-mode-active = Activo
form-mode-active-tip = El servidor se conecta de vuelta a este equipo para los datos
form-address = Dirección
form-port-hint = Puerto { $port }
form-user = Usuario
form-user-hint = Tu nombre de usuario allí
form-key = Clave SSH
form-key-auto = Automática: agente ssh y claves habituales
form-key-other = Otro archivo
form-key-other-pick = Otro archivo…
form-key-passphrase = frase de paso
form-key-new = Clave nueva…
form-password = Contraseña
form-password-saved = Guardada en tu llavero
form-forget = Olvidar
form-forget-tip = Quita la contraseña y la frase de paso guardadas
form-password-hint = Se pide al conectar
form-folders = Carpetas
form-remote = En el servidor
form-remote-hint = Tu carpeta personal allí
form-local = En este equipo
form-local-hint = Tu carpeta personal
form-sftp-line = Inicia sesión con tus claves SSH o el agente ssh, como hace ssh.
form-save-connect = Guardar y conectar
form-save = Guardar
form-no-name = Ponle un nombre a la conexión.
form-no-address = Escribe la dirección del servidor.
form-bad-port = "{ $port }" no es un número de puerto.
form-exists = Ya hay una conexión llamada "{ $name }".
field-name = Nombre
field-category = Categoría
field-address = Dirección
field-port = Puerto
field-user = Usuario
field-key = Archivo de clave SSH
field-remote = Carpeta en el servidor
field-local = Carpeta en este equipo
field-file-name = Nombre de archivo
field-comment = Comentario
field-password = Contraseña
field-text = Texto

## Making an SSH key.

key-title = Clave SSH nueva
key-line = Se guarda en ~/.ssh, creada con ssh-keygen
key-file-name = Nombre de archivo
key-ed25519-tip = Pequeña, rápida y segura: la opción habitual
key-rsa-tip = Para servidores antiguos que no conocen Ed25519
key-comment = Comentario
key-passphrase = Frase de paso
key-passphrase-hint = Opcional, recomendada
key-repeat = Repítela
key-passphrase-line = Una frase de paso protege la clave si alguien la copia.
key-create = Crear la clave
key-different = Las dos frases de paso no coinciden.

## Asking for a password, Properties and the other questions.

ask-password = Contraseña para { $target }
ask-passphrase = Frase de paso de la clave { $key }
ask-passphrase-hint = Frase de paso de la clave
ask-line = Para conectarse a { $name }
ask-wrong = No funcionó. Inténtalo de nuevo.
ask-remember = Recordarla en el llavero
ask-no-keyring = Instala secret-tool (libsecret) para guardar contraseñas en tu llavero.
info-kind-local = { $kind }, en este equipo
info-kind-server = { $kind }, en el servidor
info-size-bytes = { $size } ({ $bytes } bytes)
info-where = Ubicación
info-owner = Propietario
info-owner-group = { $owner } (grupo { $group })
info-permissions = Permisos
perm-read = Leer
perm-write = Escribir
perm-open = Abrir
perm-run = Ejecutar
perm-owner = Propietario
perm-group = Grupo
perm-everyone = Todos
perm-recursive = También para todo lo que contiene
perm-recursive-line = Las carpetas de dentro también reciben Abrir donde se pueden leer, para que sigan siendo usables.
apply = Aplicar
close = Cerrar
cancel = Cancelar
create = Crear
rename = Renombrar
delete = Eliminar
clash-one-server = "{ $name }" ya está en el servidor
clash-one-local = "{ $name }" ya está en este equipo
clash-many-server = { $count ->
    [one] { $count } elemento ya está en el servidor
   *[other] { $count } elementos ya están en el servidor
}
clash-many-local = { $count ->
    [one] { $count } elemento ya está en este equipo
   *[other] { $count } elementos ya están en este equipo
}
clash-line = Compáralos y elige qué hacer.
clash-from-local = Desde este equipo
clash-from-server = Desde el servidor
clash-on-server = En el servidor
clash-on-local = En este equipo
clash-newer = Más nuevo
clash-same = Mismo tamaño y hora: probablemente el mismo archivo.
clash-same-time = Misma hora, distinto tamaño.
clash-replace = Reemplazar
clash-replace-all = Reemplazar todo
clash-replace-older = Reemplazar los más antiguos
clash-replace-older-tip = Reemplaza solo lo que es más antiguo que lo que envías
clash-skip = Omitir estos
clash-keep = Conservar los suyos
ask-new-folder = Carpeta nueva
ask-folder-name = Nombre de la carpeta
ask-rename = Renombrar
ask-new-name = Nombre nuevo
ask-delete-one = ¿Eliminar "{ $name }" del servidor?
ask-delete-many = { $count ->
    [one] ¿Eliminar { $count } elemento del servidor?
   *[other] ¿Eliminar { $count } elementos del servidor?
}
ask-delete-line = No se puede deshacer, y las carpetas se van con todo lo que contienen.
ask-new-category = Categoría nueva
ask-category-for = Para { $name }
ask-category-hint = Clientes, Laboratorio en casa, …
ask-rename-category = Renombrar la categoría
ask-rename-category-line = Si la dejas vacía, sus conexiones salen de ella.
ask-category-name = Nombre de la categoría
ask-conflict = "{ $name }" cambió en el servidor
ask-conflict-yes = Reemplazar la copia del servidor
ask-conflict-line = Alguien lo cambió desde que lo abriste.
ask-conflict-no = Ahora no

## Editing server files in a desktop app.

edit-editing = Editando
edit-tip =
    { $path } en { $server }
    Copia: { $copy }
edit-in-app = en { $app } · { $server }
edit-stop = Detener
edit-stop-tip = Deja de enviar los guardados al servidor y elimina la copia
edit-opening = Abriendo
edit-saving = Guardando en el servidor
edit-open-tip = Vuelve a mostrarlo en el editor
edit-saved-at = Guardado en el servidor a las { $time }
edit-saves-go = Los guardados van al servidor
edit-paused-dirty = Hay cambios esperando: vuelve a conectarte para guardarlos
edit-paused = Vuelve a conectarte para guardar los cambios
edit-try-again = Intentar de nuevo
edit-not-saved = Sin guardar
edit-cant-download = No se pudo descargar: { $error }
edit-cant-open = No se pudo abrir { $app }: { $error }
edit-cant-save = No se pudo guardar en el servidor: { $error }
edit-cant-check = No se pudo revisar la copia del servidor: { $error }
edit-disconnected = Se desconectó antes de abrirse
preview-open-with = Abrir con { $app }
preview-edit-in = Editar en { $app }

## The status bar.

said-copied-command = Copiado: { $command }
said-copied = Copiado { $text }
said-copied-key = Se copió la clave pública de { $name }
said-removed = Se quitó "{ $name }".
said-saved = Se guardó "{ $name }".
said-saved-no-password = Se guardó "{ $name }", pero no su contraseña: { $error }
said-made-key = Se creó la clave { $name }.
said-cant-save = No se pudo guardar: { $error }
said-no-folder = No existe la carpeta { $path }
said-cant-open-it = No se pudo abrir: { $error }
said-no-connection = No hay ninguna conexión guardada llamada "{ $name }".
said-connecting = Conectando con { $target }…
said-connected = Conectado a { $target }.
said-connected-no-keyring = Conectado, pero no se pudo guardar en el llavero: { $error }
said-disconnected = Desconectado de { $name }.
said-cant-delete = No se pudo eliminar "{ $name }": { $error }
said-that-failed = Falló: { $error }
said-cant-read = No se pudo leer esta carpeta. Pulsa F5 para intentarlo de nuevo.
said-connect-first = Conéctate primero a un servidor.
said-skipped = { $count ->
    [one] Se omitió { $count } elemento que ya estaba allí.
   *[other] Se omitieron { $count } elementos que ya estaban allí.
}
said-bad-folder-name = El nombre de una carpeta no puede estar vacío ni contener /.
said-cant-make-folder = No se pudo crear la carpeta: { $error }
said-made-folder = Se creó la carpeta "{ $name }".
said-exists = "{ $name }" ya existe allí.
said-cant-rename = No se pudo renombrar: { $error }
said-renamed = Se renombró a "{ $name }".
said-deleted-one = Se eliminó "{ $name }".
said-deleted-many = { $count ->
    [one] Se eliminó { $count } elemento.
   *[other] Se eliminaron { $count } elementos.
}
said-deleting = Eliminando "{ $name }"…
said-permissions = Se cambiaron los permisos de "{ $name }".
said-cant-permissions = No se pudieron cambiar los permisos: { $error }
said-no-editor = Ninguna app abre "{ $name }". Elige una con Abrir con o configura un editor en Preferencias.
said-cant-make-copy = No se pudo crear una carpeta para la copia: { $error }
said-opening = Abriendo { $name }…
said-editing = Editando { $name } en { $app }. Los guardados vuelven al servidor.
said-saved-edit = Se guardó { $name } en el servidor.
said-no-preview = No hay vista previa para "{ $name }".
said-cant-make-preview = No se pudo crear una carpeta para la vista previa: { $error }
said-cant-open-window = No se pudo abrir una ventana: { $error }
said-cant-open-terminal = No se pudo abrir una terminal: { $error }
said-cert-not-trusted = No se conectó: el certificado de { $server } no es de confianza.

## Preferences.

page-toolbar = Menú y barra de herramientas
page-transfers = Transferencias
page-connections = Conexiones
page-keys = Claves SSH
prefs-appearance-about = El estilo, los colores y el tamaño del texto, y lo que muestra la ventana
prefs-toolbar-about = Si se muestra la barra de menús, y los botones de la barra de herramientas
prefs-transfers-about = Qué pasa al enviar, editar o eliminar archivos
prefs-connections-about = Tus servidores guardados, y cómo llegar a ellos desde una terminal
prefs-keys-about = Las claves con las que inicias sesión en los servidores
prefs-keyboard-about = Haz clic en una fila para cambiar sus teclas
about-line = Transfiere archivos a tus servidores y desde ellos, lado a lado.
prefs-window = Ventana
prefs-show-sidebar = Conexiones guardadas junto a los paneles
prefs-show-queue = Transferencias debajo de los paneles
prefs-show-hidden = Archivos ocultos
prefs-menubar = Barra de menús
prefs-show-menubar = Mostrar la barra de menús
prefs-menubar-hint = Si está oculta, sus menús pasan al botón de menú de la barra de herramientas (Ctrl+M).
prefs-toolbar = Barra de herramientas
prefs-toolbar-hint = Los botones antes de Conexión rápida van a su izquierda y el resto a su derecha.
prefs-sending = Enviar archivos
prefs-on-exists = Si ya está allí
prefs-ask = Preguntar
prefs-skip = Omitir
prefs-double-click = Doble clic en un archivo
prefs-double-click-sends = Lo envía al otro lado
prefs-double-click-selects = Solo lo selecciona
prefs-speed = Límite de velocidad
prefs-speed-name = Límite de velocidad en Kbit/s
prefs-speed-off = Desactivado
prefs-speed-hint = 0 deja las transferencias sin límite; el límite se aplica a las conexiones nuevas.
prefs-clear-finished = Quitar de la lista las transferencias terminadas
prefs-editing = Editar archivos del servidor
prefs-editor = Abrirlos con
prefs-editor-default = La app predeterminada de cada tipo
prefs-editor-hint = Abre un archivo del servidor con F4, y cada guardado vuelve al servidor.
prefs-deleting = Eliminar
prefs-confirm-delete = Preguntar antes de eliminar archivos en el servidor
prefs-delete-hint = Los archivos eliminados en un servidor no se pueden recuperar.
prefs-local = Este equipo
prefs-start-in = Empezar en
prefs-start-last = Donde lo dejaste
prefs-start-hint = Una conexión guardada con su propia carpeta local siempre se abre allí.
prefs-saved = Conexiones guardadas
prefs-saved-none = Aún ninguna.
prefs-saved-key = clave { $key }
prefs-saved-usual-keys = claves habituales
prefs-terminal = Desde una terminal
prefs-terminal-ssh = Iniciar sesión con ssh
prefs-terminal-include = Usar ssh, scp, rsync y git normales
prefs-terminal-hint = Pon la línea Include cerca del principio de ~/.ssh/config.
prefs-kept = Dónde se guardan
prefs-kept-hint = Texto plano que solo tú puedes leer, sin contraseñas.
prefs-copy = Copiar
prefs-copy-tip = Copiar al portapapeles
prefs-keys = Tus claves
prefs-keys-looking = Buscando en ~/.ssh…
prefs-keys-none = Aún no tienes claves SSH.
prefs-keys-none-hint = Una clave te permite iniciar sesión en servidores sin contraseña.
prefs-key-passphrase = Frase de paso
prefs-key-no-passphrase = Sin frase de paso
prefs-key-agent = En el agente ssh
prefs-key-unused = No la usa ninguna conexión guardada
prefs-key-used = La usa { $names }
prefs-key-copy = Copiar la clave pública
prefs-key-copy-tip = Es seguro compartirla: pégala en la lista de claves de un servidor
prefs-key-add = Añadir al servidor
prefs-key-add-line = Abre una terminal: inicia sesión una vez con tu contraseña
prefs-key-add-off = Guarda primero una conexión SFTP
prefs-keys-again = Buscar de nuevo
prefs-keys-again-tip = Leer ~/.ssh de nuevo
prefs-keys-how = Cómo se usan las claves
prefs-keys-how-1 = Elige una clave en los ajustes de cada conexión; sin una, ssh prueba sus claves habituales.
prefs-keys-how-2 = Rivet FTP nunca envía una clave privada a ningún sitio.

## The actions keys can do: in the menus, Quick Actions and on the Keyboard page. Menu items are Title Case in English; use your language's convention.

action-new_folder = Crear una carpeta nueva…
action-preview = Vista previa
action-open_in_editor = Abrir en el editor
action-new_connection = Conexión nueva…
action-quick_connect = Conexión rápida
action-edit_connection = Editar la conexión…
action-disconnect = Desconectar
action-copy_location = Copiar la ubicación
action-rename = Renombrar…
action-delete = Eliminar del servidor…
action-hidden_files = Mostrar archivos ocultos
action-sidebar = Conexiones guardadas
action-transfers = Transferencias
action-sort_name = Ordenar por nombre
action-sort_size = Ordenar por tamaño
action-sort_modified = Ordenar por fecha de modificación
action-sort_reversed = Orden inverso
action-home = Carpeta personal
action-server_home = Inicio del servidor
action-location = Ubicación…
action-other_pane = Otro panel
action-upload = Subir
action-download = Descargar
action-clear_finished = Quitar las terminadas
action-about = Acerca de Rivet FTP

## Cards on the Keyboard page, named after the menus.

group-transfer = Transferir
group-help = Ayuda

## Keyboard page: keys that can't be changed.

key-move-through-the-list = Moverse por la lista
keys-up-down = Arriba / Abajo
key-extend-the-selection = Ampliar la selección
keys-shift-up-down = Shift+Arriba / Abajo
key-open-a-folder-or-send-a-file-across = Abrir una carpeta o enviar un archivo al otro lado

## The toolbar's buttons, as Preferences lists them on the Menu and Toolbar page.

toolbar-menu = Menú (cuando la barra de menús está oculta)
toolbar-connections = Conexiones guardadas
toolbar-new-connection = Conexión nueva
toolbar-quick-connect = Conexión rápida
toolbar-disconnect = Desconectar
toolbar-up = Subir
toolbar-refresh = Recargar
toolbar-home = Carpeta personal
toolbar-server-home = Inicio del servidor
toolbar-new-folder = Carpeta nueva
toolbar-upload = Subir archivos
toolbar-download = Descargar
toolbar-edit = Abrir en el editor
toolbar-properties = Propiedades
toolbar-show-hidden = Mostrar archivos ocultos
toolbar-transfers = Transferencias
toolbar-preferences = Preferencias
toolbar-separator = Separador
error-settings = no se pudieron guardar los ajustes: { $error }

## Why a connection to the server failed or ended.

sftp-refused-login = El servidor rechazó el inicio de sesión. Revisa el nombre de usuario, la contraseña o la clave, y que la clave se haya añadido al servidor (Preferencias, Claves SSH, Añadir al servidor).
sftp-host-changed = La identidad del servidor cambió desde la última conexión, así que Rivet FTP se detuvo. Si lo esperabas, quita la entrada antigua de ~/.ssh/known_hosts.
sftp-no-server = No se encontró ese servidor. Revisa la dirección.
sftp-refused = El servidor rechazó la conexión. Revisa la dirección y el puerto.
sftp-timed-out = El servidor no respondió a tiempo.
sftp-closed = La conexión se cerró.
sftp-cant-start = no se pudo iniciar sftp ({ $error }); ¿está instalado OpenSSH?
sftp-no-details = no se pudieron leer los detalles del archivo
sftp-name-newline = SFTP no admite un nombre con un salto de línea. Cámbiale el nombre y vuelve a intentarlo.

## Rivet Shell's FTP plugin: the panel item's menu and tooltip.

shell-none-yet = Aún no hay conexiones: añade una en Rivet FTP
shell-open = Abrir Rivet FTP
shell-no-connections = Sin conexiones
shell-connections = { $count ->
    [one] { $count } conexión
   *[other] { $count } conexiones
}

ftp-refused-login = El servidor rechazó el inicio de sesión: { $error }
ftp-wants-password = El servidor pide una contraseña.
ftp-no-tls = El servidor no quiso cifrar la conexión: { $error }
ftp-tls-untrusted = No se pudo confiar en el certificado del servidor: { $error }
ftp-tls-failed = No se pudo establecer una conexión segura: { $error }
ftp-no-authorities = Este equipo no tiene autoridades de certificación. Instala ca-certificates.
ftp-not-ftp = El servidor no respondió como un servidor FTP.
ftp-data = No se pudieron transferir los datos: { $error }
ftp-short = La transferencia se cortó antes de tiempo: llegaron { $got } de { $total } bytes.
ftp-bad-name = FTP no puede enviar un nombre con un salto de línea.
ftp-too-deep = Estas carpetas están demasiado anidadas para seguirlas.

cert-ask = ¿Confiar en el certificado de { $server }?
cert-ask-line = Ninguna autoridad lo avala, así que comprueba su huella con quien gestiona el servidor.
cert-fingerprint = Huella (SHA-256)
cert-trust = Confiar y conectar
cert-dont-connect = No conectar
cert-changed = El certificado de { $server } ha cambiado
cert-changed-line = Alguien podría estar escuchando. Confía en el nuevo solo si quien gestiona el servidor lo cambió.
cert-before = De confianza antes
cert-now = Ahora
cert-trust-new = Confiar en el nuevo

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = Qué pueden usar los asistentes de IA y cuándo preguntan
tool-list_connections = Listar conexiones guardadas
tool-list_connections-about = Los servidores guardados en Rivet FTP: nombre, dirección, tipo y carpetas de cada uno.
tool-list_folder = Listar una carpeta de un servidor
tool-list_folder-about = Los archivos y carpetas de una carpeta en un servidor guardado, con tamaños y fechas.
tool-download = Descargar de un servidor
tool-download-about = Copia un archivo o una carpeta de un servidor guardado a este equipo.
tool-upload = Subir a un servidor
tool-upload-about = Copia archivos o carpetas de este equipo a un servidor guardado, donde otros pueden verlos.
tool-open_connection = Abrir una conexión en Rivet FTP
tool-open_connection-about = Abre la ventana de Rivet FTP con una conexión guardada, para que la persona la use.
