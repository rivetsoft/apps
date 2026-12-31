# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## rivetfetch --help and what it prints. Keep the options, NAME, FILE, LIST, WHEN, $1 to $9 and the settings lines as they are.

help =
    rivetfetch: este equipo de un vistazo en el terminal, junto a Rivet, la mascota

    Uso: rivetfetch [OPTIONS]

      -l, --logo NAME|FILE   La imagen: mascot, none o un archivo de logo
                             (sirven los archivos de logo de fastfetch, con $1 a $9 para los colores)
      -m, --modules LIST     Qué mostrar y en qué orden, como lista separada por comas
          --color WHEN       Colorear la salida: auto, always o never
          --pipe             Texto simple sin color, para scripts
          --list-modules     Listar los módulos
          --list-logos       Listar los logos incluidos
      -h, --help             Mostrar esta ayuda
      -V, --version          Mostrar la versión

    Ajustes en ~/.config/rivet-fetch/settings, uno por línea:
      logo=none
      modules=title,separator,os,kernel,uptime,memory,rivet
      color=auto

## What --list-modules says of each module, after its name. Lower case.

module-title = nombre de usuario y del equipo
module-separator = una línea bajo el título
module-os = el nombre y la versión del sistema
module-host = el modelo del equipo
module-kernel = la versión del kernel
module-uptime = cuánto hace que arrancó el equipo
module-packages = paquetes instalados, por gestor de paquetes
module-shell = el shell en el que corre rivetfetch
module-display = el tamaño y la frecuencia de cada pantalla
module-wm = el gestor de ventanas o el escritorio
module-theme = el tema GTK
module-icons = el tema de iconos
module-font = la fuente de la interfaz
module-cursor = el tema del cursor
module-terminal = el terminal en el que corre rivetfetch
module-cpu = el procesador
module-gpu = las tarjetas gráficas
module-memory = la memoria en uso
module-swap = el swap en uso
module-disk = el espacio usado en la unidad raíz
module-battery = la carga de la batería
module-locale = el ajuste de idioma
module-rivet = qué apps de Rivetsoft están instaladas
module-rivet-memory = la memoria que usa cada app de Rivetsoft abierta
module-colors = los 16 colores del terminal
module-break = una línea vacía

## Errors. Sentences; keep the options and module names.

error-color = --color acepta auto, always o never, no "{ $value }".
error-needs-value = { $option } necesita un valor. Ejecuta rivetfetch --help para verlos.
error-unknown = rivetfetch no conoce "{ $option }". Ejecuta rivetfetch --help para ver qué acepta.
error-no-module = rivetfetch no tiene ningún módulo llamado { $names }. Ejecuta rivetfetch --list-modules para verlos.
error-logo = No se pudo leer el logo { $path }: { $error }. Usa un archivo o uno de estos: { $names }.

## The labels down the side, before ": ". Keep them short; OS, CPU, GPU and WM are kept as they are in most languages.

key-os = SO
key-host = Equipo
key-kernel = Kernel
key-uptime = Encendido
key-packages = Paquetes
key-shell = Shell
key-display = Pantalla
key-display-named = Pantalla ({ $name })
key-wm = WM
key-theme = Tema
key-icons = Iconos
key-font = Fuente
key-cursor = Cursor
key-terminal = Terminal
key-cpu = CPU
key-gpu = GPU
key-memory = Memoria
key-swap = Swap
key-disk = Disco ({ $path })
key-battery = Batería
key-battery-named = Batería ({ $model })
key-locale = Idioma
key-rivet = Rivet
key-rivet-memory = Memoria de Rivet

## The values.

uptime-separator = {", "}
uptime-days = { $count ->
    [one] { $count } día
   *[other] { $count } días
}
uptime-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}
uptime-minutes = { $count ->
    [one] { $count } min
   *[other] { $count } min
}
display-inches = { $size } en { $inches }"
display-builtin = Integrada
display-external = Externa
battery-charging = Cargando
battery-discharging = Descargando
battery-ac = Conectada a la corriente
shell-running = { $apps } (Shell abierto)
terminal-ssh = Sesión SSH
terminal-console = consola
