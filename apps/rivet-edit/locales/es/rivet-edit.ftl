# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The command line: rivet-edit --help, and what it prints. Keep the commands, their options
## and FOLDER, FILE as they are.

help-title = Rivet Edit: un editor de código con árbol de archivos, apertura rápida y colores de sintaxis
help-usage = Uso:
help-open =
    Abre la ventana: FOLDER como espacio de trabajo, FILEs en pestañas
    (sin nada, la última carpeta)
help-new-window = Una ventana vacía (no la última carpeta)
help-desktop-entry = Añade Rivet Edit al lanzador de apps (para este usuario)
help-shell-plugin = Funciona como el plugin Edit de Rivet Shell (lo inicia el shell)
help-mcp =
    Ofrece archivos de texto a asistentes de IA como herramientas, por
    la entrada y salida estándar (MCP), sin ventana
help-help = Esta ayuda
help-version = La versión
help-keys = En la ventana: Ctrl+P va a un archivo, Shift+Ctrl+P ejecuta un comando, Ctrl+O abre una carpeta.
cli-added = Se añadió { $path }
cli-window-failed = rivet-edit: no se pudo abrir la ventana: { $error }
desktop-dev-launcher = una entrada del lanzador
error-no-program = no se encontró este programa: { $error }
error-settings = no se pudieron guardar los ajustes: { $error }
error-write = no se pudo escribir { $path }: { $error }

## Keyboard actions: their names in the menus, the command list and the Keyboard page.
## Buttons and menu items are Title Case in English; … means the action asks for more first.

action-new_file = Nuevo archivo
action-open_folder = Abrir carpeta…
action-open_in_new_window = Abrir en una ventana nueva…
action-open_file = Abrir archivo…
action-save_as = Guardar como…
action-search_folder = Buscar en la carpeta
action-add_next_match = Añadir la siguiente coincidencia
action-every_match = Seleccionar todas las coincidencias
action-cursor_above = Añadir cursor arriba
action-cursor_below = Añadir cursor abajo
action-move_lines_up = Mover líneas arriba
action-move_lines_down = Mover líneas abajo
action-copy_lines_up = Copiar líneas arriba
action-copy_lines_down = Copiar líneas abajo
action-delete_lines = Eliminar líneas
action-select_line = Seleccionar línea
action-expand_selection = Ampliar selección
action-shrink_selection = Reducir selección
action-comment = Comentar
action-indent = Sangrar
action-outdent = Quitar sangría
action-line_below = Línea nueva debajo
action-line_above = Línea nueva encima
action-suggestions = Sugerencias
action-go_to_definition = Ir a la definición
action-find_references = Buscar referencias
action-rename_symbol = Renombrar símbolo…
action-format_document = Formatear documento
action-quick_fix = Corrección rápida…
action-word_wrap = Ajuste de línea
action-line_numbers = Números de línea
action-status_bar = Barra de estado
action-zoom_in = Código más grande
action-zoom_out = Código más pequeño
action-zoom_reset = Tamaño de código normal
action-fold = Plegar
action-unfold = Desplegar
action-fold_all = Plegar todo
action-unfold_all = Desplegar todo
action-quick_open = Ir a un archivo…
action-go_to_line = Ir a la línea…
action-tab_1 = Ir a la pestaña 1
action-tab_2 = Ir a la pestaña 2
action-tab_3 = Ir a la pestaña 3
action-tab_4 = Ir a la pestaña 4
action-tab_5 = Ir a la pestaña 5
action-tab_6 = Ir a la pestaña 6
action-tab_7 = Ir a la pestaña 7
action-tab_8 = Ir a la pestaña 8
action-tab_9 = Ir a la pestaña 9
action-show_git = Mostrar Git
action-commit = Hacer commit
action-stage_file = Preparar este archivo
action-unstage_file = Quitar este archivo del área de preparación
action-next_change = Cambio siguiente
action-previous_change = Cambio anterior
action-show_change = Mostrar cambio
action-switch_branch = Cambiar de rama…
action-fetch = Fetch
action-pull = Pull
action-push = Push
action-publish_branch = Publicar rama
action-about = Acerca de Rivet Edit
action-toggle_terminal = Terminal
action-new_terminal = Nueva terminal
action-close_terminal = Cerrar terminal
action-terminal_copy = Copiar
action-terminal_paste = Pegar

## The Keyboard page's groups, and the rows on it that can't change.

group-find = Buscar
group-cursors-and-lines = Cursores y líneas
group-code = Código
group-git = Git
group-terminal = Terminal
group-vim-keys-when-on = Teclas de Vim (si están activadas)
key-another-cursor = Otro cursor
keys-alt-click = Alt+clic
key-back-to-one-cursor = Volver a un solo cursor
key-delete-to-the-line-s-start-end = Borrar hasta el inicio / final de la línea
key-go-to-the-definition-of-the-word-you-click = Ir a la definición de la palabra que pulsas
keys-ctrl-click = Ctrl+clic
key-commit-in-the-message = Hacer commit, en el mensaje
key-insert-append-new-line = Insertar / añadir / línea nueva
key-back-to-normal = Volver a Normal
keys-esc-or-ctrl = Esc  o  Ctrl+[
key-move = Moverse
key-to-a-character = Hasta un carácter
key-delete-change-copy = Borrar / cambiar / copiar
keys-d-c-y-a-motion-or-dd-cc-yy = d c y + un movimiento, o dd cc yy
key-inside-around = Dentro / alrededor
key-put-undo-redo = Pegar / deshacer / rehacer
key-half-a-page-down-up = Media página abajo / arriba
key-repeat-the-last-change = Repetir el último cambio
key-select = Seleccionar
key-fold-unfold-toggle = Plegar, desplegar, alternar
key-fold-all-unfold-all = Plegar todo, desplegar todo
key-search = Buscar
key-definition-references-what-it-is = Definición, referencias, qué es
key-save-close-a-line = Guardar, cerrar, una línea
key-replace = Reemplazar

## The menus. Buttons and menu items are Title Case in English.

menu-file = Archivo
menu-open-recent = Abrir recientes
menu-nothing-yet = Nada todavía
menu-edit = Editar
menu-view = Ver
menu-go = Ir
menu-git = Git
menu-help = Ayuda

## The window: toolbar, sidebar, tabs and the status bar.

drop-to-open = Suelta para abrir
toolbar-menu = Menú
toolbar-sidebar = Barra lateral
goto-file-in = Ir a un archivo en { $workspace }…
goto-file = Ir a un archivo…
side-files = Archivos
side-search = Buscar
side-git = Git
side-git-changed = { $count ->
    [one] Git, { $count } cambiado
   *[other] Git, { $count } cambiados
}
side-listing = Listando archivos…
side-files-cut = Se muestran los primeros { $count } archivos
side-space-below = Espacio bajo los archivos
side-file-tip = Clic para vista previa · doble clic o Ctrl+clic para dejarlo abierto
tab-not-saved = Aún sin guardar
tab-preview = Una vista previa: doble clic para dejarla abierta
editor-name = Editor
git-changed-lines = Líneas cambiadas
status-branch = Rama de Git { $branch }
status-branch-tip = Rama de Git actual. Haz clic para cambiar.
status-problems-tip = Pasa el puntero por un subrayado ondulado para leer el problema
status-lang-detected = Detectado a partir del archivo. Haz clic para cambiarlo.
status-lang-set = Elegido por ti. Haz clic para cambiarlo.
status-indent-tip = Sangría de este archivo. Haz clic para cambiarla.
status-line-col = Lín { $line }, Col { $col }
status-cursors = { $count } cursores
status-cursors-tip = Esc vuelve a un solo cursor

## The start page, when no file is open.

start-go-to-file = Ir a un archivo
start-open-folder = Abrir una carpeta
start-open-another-folder = Abrir otra carpeta
start-open-file = Abrir un archivo
start-new-file = Nuevo archivo
start-run-command = Ejecutar un comando
start-preferences = Preferencias
start-workspace = { $count ->
    [one] { $workspace } · { $count } archivo
   *[other] { $workspace } · { $count } archivos
}
start-line = Un editor de código ligero

## Questions before something happens.

ask-save-title = ¿Guardar los cambios en { $name }?
ask-save-line = Tus cambios se perderán si no los guardas.
ask-save = Guardar
ask-dont-save = No guardar
ask-cancel = Cancelar
ask-quit-title = ¿Salir con cambios sin guardar?
ask-save-all = Guardar todo
ask-quit-anyway = Salir de todos modos
ask-close-terminal-title = ¿Cerrar esta terminal mientras se ejecuta { $what }?
ask-close-terminal-line = Se detendrá.
ask-quit-running-title = ¿Salir mientras se ejecuta { $what }?
ask-quit-running-line = Todo lo que se ejecuta en la terminal se detendrá.
ask-replace-title = { $files ->
    [one] { $matches ->
        [one] ¿Reemplazar { $matches } coincidencia en { $files } archivo?
       *[other] ¿Reemplazar { $matches } coincidencias en { $files } archivo?
    }
   *[other] ¿Reemplazar { $matches } coincidencias en { $files } archivos?
}
ask-replace = Reemplazar
ask-replace-line = Los archivos abiertos cambian en sus pestañas; los demás se guardan ahora.
ask-new-file = Nuevo archivo
ask-create = Crear
ask-new-file-line = En { $folder }. Una ruta como src/new.rs crea también sus carpetas.
ask-new-folder = Nueva carpeta
ask-new-folder-line = En { $folder }. Escribe a/b para crear las dos.
ask-folder-name = Nombre de la carpeta
ask-rename = Renombrar
ask-rename-line = Un nombre nuevo para { $path }. Las pestañas que lo tienen abierto siguen funcionando.
ask-new-name = Nombre nuevo
ask-rename-symbol-title = Renombrar { $name }
ask-rename-symbol-line = Cambia cada uso que encuentre el servidor de lenguaje, después de que los veas.
ask-edits = { $files ->
    [one] { $changes ->
        [one] { $changes } cambio en { $files } archivo.
       *[other] { $changes } cambios en { $files } archivo.
    }
   *[other] { $changes } cambios en { $files } archivos.
}
ask-edits-opening = { $count ->
    [one] { $count } de ellos se abre en una pestaña nueva, sin guardar.
   *[other] { $count } de ellos se abren en pestañas nuevas, sin guardar.
}
ask-discard-one-title = ¿Descartar los cambios en { $name }?
ask-discard-one-line = Vuelve a su versión preparada. No se puede deshacer.
ask-discard-changes = Descartar cambios
ask-delete-untracked-title = ¿Eliminar { $name }?
ask-delete-untracked-line = Git aún no lo sigue, así que no se puede recuperar.
ask-delete-file = Eliminar archivo
ask-discard-many-title = ¿Descartar los cambios en { $count } archivos?
ask-discard-many-line = Vuelven a sus versiones preparadas. No se puede deshacer.
ask-discard-mixed-line = { $untracked ->
    [one] { $tracked } vuelven a sus versiones preparadas y se elimina { $untracked } archivo nuevo.
   *[other] { $tracked } vuelven a sus versiones preparadas y se eliminan { $untracked } archivos nuevos.
}
ask-discard-all = Descartar todo
ask-trash-title = ¿Mover { $name } a la papelera?
ask-trash-folder-line = La carpeta y todo lo que contiene. Puedes restaurarla desde la papelera.
ask-trash-file-line = Puedes restaurarlo desde la papelera. Su pestaña se cierra salvo que tenga cambios sin guardar.
ask-trash = Mover a la papelera
msg-make-failed = No se pudo crear { $path }: { $error }

## Messages at the bottom of the window, and the file chooser's titles.

untitled = Sin título
sync-sample = los ajustes de esta app
chooser-open-file = Abrir archivo
chooser-open-folder = Abrir carpeta
chooser-open-folder-new-window = Abrir carpeta en una ventana nueva
chooser-save-as = Guardar como
msg-no-folder = No existe la carpeta { $path }
msg-open-failed = No se pudo abrir { $path }: { $error }
msg-saved = Se guardó { $name }
msg-save-failed = No se pudo guardar { $path }: { $error }
msg-window-failed = No se pudo abrir una ventana: { $error }
msg-changed-on-disk = { $name } cambió en el disco. Si guardas aquí, sobrescribirás ese cambio.

## The language server: the program that knows a language (rust-analyzer, pyright…) and gives
## suggestions, errors, renames and fixes. $lang is a language's name, $server a program's.

lsp-rename-needs-server = Para renombrar, este archivo necesita un servidor de lenguaje
lsp-cant-rename = El servidor de lenguaje de { $lang } no puede renombrar
lsp-cursor-on-name = Primero pon el cursor sobre un nombre
lsp-format-needs-server = Para formatear, este archivo necesita un servidor de lenguaje o un plugin formateador
plugin-format-no-text = El formateador no devolvió texto
plugin-format-file-changed = El archivo cambió mientras se formateaba. Inténtalo de nuevo.
plugin-format-already = Ya está formateado
plugin-format-done = Formateado
plugin-format-saved-without = Guardado sin formatear. { $reason }
lsp-cant-format = El servidor de lenguaje de { $lang } no puede formatear
lsp-fix-needs-server = Las correcciones rápidas necesitan un servidor de lenguaje para este archivo
lsp-no-fixes = El servidor de lenguaje de { $lang } no tiene correcciones rápidas
lsp-fix-no-changes = { $fix } no tiene nada que cambiar
lsp-failed = El servidor de lenguaje no pudo hacerlo
lsp-failed-said = El servidor de lenguaje no pudo hacerlo: { $said }
lsp-nothing-to-rename = Nada que renombrar para { $name }
ask-rename-symbol-confirm = ¿Renombrar { $old } a { $new }?
lsp-changed-formatting = El archivo cambió mientras se formateaba. Inténtalo de nuevo.
lsp-already-formatted = Ya está formateado
lsp-formatted = Formateado
lsp-no-fixes-here = No hay correcciones rápidas aquí
lsp-changed-meantime = El archivo cambió mientras tanto. Inténtalo de nuevo.
lsp-changed-files = Se cambiaron { $count } archivos. Guárdalos para conservar los cambios.
lsp-ready = { $server } da las sugerencias y los errores
lsp-starting = { $server } se está iniciando
lsp-none = Sin servidor de lenguaje
lsp-failed-why = { $why }. Las sugerencias salen de las propias palabras del archivo.
lsp-install = Para tener sugerencias y errores en { $lang }, instala { $server }. Hasta entonces, las sugerencias salen de las propias palabras del archivo.
sig-count = { $at } de { $count }
diag-errors = { $count ->
    [one] { $count } error
   *[other] { $count } errores
}
diag-warnings = { $count ->
    [one] { $count } advertencia
   *[other] { $count } advertencias
}

## The code's right-click menu, and going to definitions and uses.

context-show-what = Mostrar qué es
context-cut = Cortar
context-copy = Copiar
context-paste = Pegar
context-select-all = Seleccionar todo
context-search-folder-for = Buscar «{ $words }» en la carpeta
context-search-folder = Buscar en la carpeta
msg-nothing-to-paste = Nada que pegar
nav-definitions = Definiciones de { $name }
nav-no-definition = No se encontró ninguna definición de { $name }
nav-uses = Usos de { $name }
nav-nothing-found = No se encontró nada para { $name }
nav-looking = Buscando { $name }…
nav-looking-uses = Buscando usos de { $name }…
nav-no-server-searching = Sin servidor de lenguaje: buscando { $name } en la carpeta
nav-nowhere-back = No hay adónde volver
nav-nowhere-forward = No hay adónde avanzar
nav-looking-folder = Buscando { $name } en la carpeta…
nav-no-server = No hay servidor de lenguaje al que preguntar
nav-nothing-here = Nada que mostrar aquí
fold-fold = Plegar
fold-unfold = Desplegar

## Find in the file (Ctrl+F) and Search in the folder (the sidebar's Search tab).

find-hint = Buscar
find-replace = Reemplazar
find-previous = Anterior (Shift+Enter)
find-previous-keys = Anterior (Shift+Enter, { $keys })
find-next = Siguiente (Enter)
find-next-keys = Siguiente (Enter, { $keys })
find-match-case = Distinguir mayúsculas
find-whole-words = Palabras completas
find-regex = Expresión regular
find-not-valid = No válida
find-no-results = Sin resultados
find-at = { $at } de { $count }
find-found = { $count } encontrados
find-close = Cerrar (Esc)
find-replace-one-tip = Reemplazar esta e ir a la siguiente (Enter)
find-replace-all = Reemplazar todo
find-replaced = Se reemplazaron { $count }
search-replace-in-files = Reemplazar en archivos
search-hint = Buscar
search-in-folder = En { $folder }/
search-every-folder = Buscar en todas las carpetas
search-every-folder-tip = Buscar en todas las carpetas
search-searching = Buscando…
search-type = Escribe para buscar en todos los archivos de la carpeta
search-open-folder = Abre una carpeta para buscar en ella
search-summary = { $more ->
    [1] { $files ->
        [one] { $count }+ resultados en { $files } archivo
       *[other] { $count }+ resultados en { $files } archivos
    }
   *[0] { $count ->
        [one] { $count } resultado en { $files } archivo
       *[other] { $files ->
            [one] { $count } resultados en { $files } archivo
           *[other] { $count } resultados en { $files } archivos
        }
    }
}
search-hit = Línea { $line }: { $text }
search-replaced-failed = Se reemplazaron { $count }; no se pudo cambiar { $files }

## The file tree's right-click menu.

tree-open = Abrir
tree-new-file = Nuevo archivo…
tree-new-folder = Nueva carpeta…
tree-rename = Renombrar…
tree-trash = Mover a la papelera…
tree-copy-path = Copiar ruta
tree-copy-relative-path = Copiar ruta relativa
tree-search-here = Buscar en esta carpeta
tree-open-in-files = Abrir en el gestor de archivos
tree-show-in-files = Mostrar en el gestor de archivos
tree-terminal = Abrir terminal aquí
terminal-hide = Ocultar terminal
terminal-a-program = un programa
tree-new-window = Abrir en una ventana nueva
tree-collapse-all = Contraer todas las carpetas
tree-reload = Recargar archivos
tree-would-copy = Copiaría { $path }
tree-would-open = Abriría { $path }
tree-would-open-workspace = Abriría el espacio de trabajo
tree-files-failed = No se pudo abrir el gestor de archivos: { $error }
tree-copied = Se copió { $text }
tree-no-slash = Un nombre no puede llevar /
tree-taken = Ya hay un { $name } ahí
tree-renamed = Renombrado a { $name }
tree-rename-failed = No se pudo renombrar: { $error }
tree-trashed = Se movió { $name } a la papelera
tree-trashed-kept = Se movió { $name } a la papelera. Las pestañas con cambios sin guardar siguen abiertas.
tree-trash-failed = No se pudo mover a la papelera: { $error }

## Vim keys, when they're on. Normal, Insert and the keys (i, v, V, :, d, w…) are Vim's own:
## keep the keys as they are.

vim-tip = Teclas de Vim: Esc para Normal, i para Insert, v o V para seleccionar, : para comandos
vim-cmd-hint = Enter lo ejecuta · Esc cancela
vim-search-hint = Enter busca · Esc cancela
vim-wait-count = un número: ahora un movimiento o un comando
vim-wait-delete = borrar: un movimiento (w, $, j…), iw, i( …, o d para la línea
vim-wait-change = cambiar: un movimiento, iw, i" …, o c para la línea
vim-wait-copy = copiar: un movimiento, iw, i( …, o y para la línea
vim-wait-indent = sangrar: un movimiento, o > para la línea
vim-wait-outdent = quitar sangría: un movimiento, o < para la línea
vim-wait-inside = dentro: w, ", ', (, {"{"}, [, <
vim-wait-around = alrededor: w, ", ', (, {"{"}, [, <
vim-wait-g = g: g para el principio, J para unir sin espacio
vim-wait-find = hasta el siguiente carácter que escribas
vim-wait-replace = reemplazar por el carácter que escribas
vim-wait-z = z: z para traer la línea a la vista
vim-wait-find-to = hasta el carácter que escribas
vim-wait-cancel = Esc cancela

## Git, in the status bar while it works, then what it did. $name is a file's name.

git-doing-init = Creando un repositorio…
git-doing-stage = Preparando…
git-doing-unstage = Quitando del área de preparación…
git-doing-discard = Descartando cambios…
git-doing-commit = Haciendo commit…
git-doing-undo-commit = Deshaciendo el último commit…
git-doing-switch = Cambiando de rama…
git-doing-fetch = Haciendo fetch…
git-doing-pull = Haciendo pull…
git-doing-push = Haciendo push…
git-doing-sync = Sincronizando…
git-did-init = Se creó un repositorio de Git
git-did-stage = Se preparó { $name }
git-did-stage-files = Se prepararon { $count } archivos
git-did-unstage = Se quitó { $name } del área de preparación
git-did-unstage-files = Se quitaron { $count } archivos del área de preparación
git-did-stage-all = Se prepararon todos los cambios
git-did-unstage-all = Se quitó todo del área de preparación
git-did-discard = Se descartaron los cambios en { $name }
git-did-discard-files = Se descartaron los cambios en { $count } archivos
git-did-amend = Se modificó el último commit: { $message }
git-did-commit = Commit hecho: { $message }
git-did-undo-commit = Se deshizo el último commit. Sus cambios están preparados.
git-did-switch = En { $branch }
git-did-create-branch = Se creó la rama { $branch } y se cambió a ella
git-did-fetch = Fetch hecho
git-did-pull = Pull hecho
git-did-push = Push hecho
git-did-sync = Sincronizado

## The Git panel in the sidebar.

git-list-conflicts = CAMBIOS DE FUSIÓN
git-list-staged = CAMBIOS PREPARADOS
git-list-changes = CAMBIOS
git-looking = Buscando un repositorio…
git-no-repo = Esta carpeta aún no es un repositorio de Git.
git-init = Inicializar repositorio
git-init-tip = Ejecuta git init en esta carpeta
git-reading = Leyendo el estado…
git-branch-tip = En { $branch }, siguiendo a { $upstream }. Haz clic para cambiar de rama.
git-branch-tip-local = En { $branch }, aún sin enviar a un remoto. Haz clic para cambiar de rama.
git-working = Trabajando…
git-publish-tip = Publicar: enviar esta rama al remoto
git-sync-tip = Sincronizar: { $behind ->
        [0] pull
       *[other] pull { $behind }
    }, luego { $ahead ->
        [0] push
       *[other] push { $ahead }
    }
git-more = Más comandos de Git
git-fetch = Fetch
git-pull = Pull
git-push = Push
git-publish = Publicar rama
git-switch-branch = Cambiar de rama…
git-stage-all-changes = Preparar todos los cambios
git-unstage-all = Quitar todo del área de preparación
git-discard-all-changes = Descartar todos los cambios…
git-amend = Modificar el último commit
git-undo-commit = Deshacer el último commit
git-message-amend = Mensaje (déjalo vacío para mantener el anterior)
git-message = Mensaje (Ctrl+Enter para hacer commit en { $branch })
git-commit = Hacer commit
git-commit-all = Commit de todo
git-resolve-first = Primero resuelve los conflictos de fusión
git-commit-all-tip = No hay nada preparado, así que prepara todos los cambios y luego hace commit
git-commit-tip = Hace commit de lo preparado (Ctrl+Enter en el mensaje)
git-no-changes = Sin cambios.
git-unstage-all-tip = Quitar todo del área de preparación
git-stage-all-tip = Preparar todos los cambios
git-discard-all-tip = Descartar todos los cambios…
git-resolve-all-tip = Marcar todo como resuelto (lo prepara)
git-renamed-from = { $change } (desde { $from })
git-unstage = Quitar de preparación
git-stage = Preparar
git-resolve-tip = Marcar como resuelto (lo prepara)
git-delete-untracked-tip = Eliminar este archivo sin seguimiento…
git-discard-tip = Descartar cambios…
git-open-file = Abrir archivo
git-delete-file = Eliminar archivo…
git-discard-changes = Descartar cambios…
git-and-more = y { $count } más
git-is-deleted = { $path } está eliminado
git-nothing-to-commit = No hay nada para el commit
git-write-message = Primero escribe un mensaje para el commit
git-not-repo = Esta carpeta no es un repositorio de Git
git-not-in-repo = Este archivo no está en el repositorio de Git de la carpeta
git-staged-saved = Se preparó el archivo guardado. Los cambios sin guardar no se incluyen.
git-no-changes-file = No hay cambios en este archivo
git-next-change = Cambio siguiente
git-previous-change = Cambio anterior

## The change peek: one change in the gutter, opened to compare it with the staged lines.

git-hunk-added = { $count ->
        [one] { $count } línea nueva
       *[other] { $count } líneas nuevas
    }
git-hunk-deleted = { $count ->
        [one] { $count } línea eliminada
       *[other] { $count } líneas eliminadas
    }
git-hunk-changed = { $count ->
        [one] { $count } línea cambiada
       *[other] { $count } líneas cambiadas
    }
git-hunk-at = Cambio { $at } de { $count }
git-hunk-since-staged = { $what }, desde lo preparado
git-revert = Revertir
git-revert-tip = Restaura las líneas preparadas. Ctrl+Z lo deshace.
git-stage-hunk-tip = Prepara solo este cambio
git-did-stage-hunk = Se preparó el cambio

## Preferences. The pages' names beside Appearance, AI Tools, Keyboard and About, which come
## from rivet-look.

page-editor = Editor
page-window = Ventana
page-appearance-about = Claro u oscuro, el color de acento, el tamaño del texto y los iconos
page-editor-about = Cómo se ve el código y cómo funcionan la escritura y la sangría
page-window-about = Lo que muestra la ventana y tus carpetas recientes
page-cloud-about = Tu Burrow y lo que se sincroniza con él
page-tools-about = Lo que pueden usar los asistentes de IA y cuándo preguntan
page-plugins = Plugins
page-plugins-about = Lo que los plugins añaden a Rivet Edit y cuáles están activados
page-keyboard-about = Las teclas y lo que hacen
about-line = Un editor de código ligero para carpetas y archivos.
prefs-icons = Iconos
prefs-icon-theme = Tema de iconos
prefs-icons-rivet = Los de Rivet
prefs-icons-desktop = Tema de iconos del escritorio
prefs-file-icons = Archivos y carpetas
prefs-file-icons-typed = Por tipo, en color
prefs-file-icons-theme = Del tema de iconos
prefs-file-icons-hint = Por tipo da a cada clase de archivo su propio icono de color, teñido hacia tu color de acento.
prefs-color-theme = Tema de color
prefs-code-colors = Colores del código
prefs-code-colors-follow = Seguir los colores de la app
prefs-code-colors-hint = Solo cambia el código, no las pestañas ni la barra lateral.
prefs-text = Texto
prefs-font = Fuente
prefs-font-system = Del sistema ({ $font })
prefs-size = Tamaño
prefs-line-height = Altura de línea
prefs-line-height-tip = 1,00× es el espaciado propio de la fuente; 1,50× añade media línea
prefs-formatting = Formato
prefs-format-on-save = Formatear al guardar
prefs-format-on-save-hint = Usa un plugin formateador para el lenguaje del archivo, de la página Plugins.
prefs-indentation = Sangría
prefs-detect-indent = Seguir la sangría de cada archivo
prefs-detect-indent-hint = Ajusta tabulaciones o espacios, y su ancho, a cada archivo que abres.
prefs-indent-with = Si no, sangrar con
prefs-spaces = Espacios
prefs-tabs = Tabulaciones
prefs-tab-size = Ancho de tabulación
prefs-suggestions = Sugerencias y errores
prefs-autocomplete = Sugerir mientras escribes
prefs-autocomplete-hint = Enter o Tab inserta una sugerencia; Esc cierra la lista.
prefs-autocomplete-hint-keys = Pulsa { $keys } para ver sugerencias cuando quieras. Enter o Tab inserta una; Esc cierra la lista.
prefs-lsp = Usar servidores de lenguaje
prefs-lsp-hint = Subraya errores y da sugerencias más inteligentes con el servidor instalado de cada lenguaje.
prefs-keys = Teclas
prefs-vim = Teclas de Vim
prefs-vim-hint = Modos Normal, Insert y Visual; la página Teclado lista todas las teclas.
prefs-layout = Disposición
prefs-wrap = Ajustar las líneas largas
prefs-line-numbers = Números de línea
prefs-show = Mostrar
prefs-menubar = Barra de menús
prefs-menubar-hint = Si está desactivada, los menús pasan al botón de menú de arriba a la izquierda.
prefs-menubar-hint-keys = Si está desactivada, los menús pasan al botón de menú de arriba a la izquierda. { $keys } la activa o desactiva.
prefs-sidebar = Barra lateral (archivos, búsqueda y Git)
prefs-sidebar-hint = { $keys } la muestra u oculta.
prefs-statusbar = Barra de estado
prefs-recent = Carpetas y archivos recientes
prefs-recent-none = Ninguno todavía.
prefs-recent-count = { $count } en la página de inicio.
prefs-recent-clear = Vaciar la lista
cloud-why = Empareja este ordenador con tu Burrow para mantener iguales los ajustes de Edit en todos tus ordenadores.
cloud-settings = Mantiene iguales el aspecto, las fuentes y las teclas de Edit en cada ordenador emparejado.

## The quick panel (Ctrl+Shift+P): each command's group, then its name.

quick-group-file = Archivo
quick-new-file-in-the-workspace = Nuevo archivo en el espacio de trabajo…
quick-new-window = Nueva ventana
quick-open-folder-by-path = Abrir carpeta por ruta…
quick-open-file-by-path = Abrir archivo por ruta…
quick-close-tab = Cerrar pestaña
quick-group-go = Ir
quick-show-what-it-is-hover = Mostrar qué es (al pasar el puntero)
quick-back = Atrás
quick-forward = Adelante
quick-group-edit = Editar
quick-group-view = Ver
quick-menu-bar = Barra de menús
quick-group-theme = Tema
quick-follow-system = Seguir al sistema
quick-light = Claro
quick-dark = Oscuro
quick-group-editor = Editor
quick-color-theme = Tema de color…
quick-change-language = Cambiar el lenguaje…
quick-vim-keys = Teclas de Vim
quick-format-on-save = Formatear al guardar
quick-indentation = Sangría…
quick-convert-indentation-to-spaces = Convertir la sangría en espacios
quick-convert-indentation-to-tabs = Convertir la sangría en tabulaciones
quick-group-app = App
quick-group-workspace = Espacio de trabajo
quick-group-plugin = Plugin
quick-group-git = Git
quick-sync-pull-then-push = Sincronizar (pull y luego push)
quick-group-recent = Recientes
quick-group-language = Lenguaje
quick-group-tab-key = Tecla Tab
quick-group-width = Ancho
quick-group-remote = Remota
quick-group-branch = Rama
quick-group-new = Nueva
quick-open-recent = Abrir { $path }
quick-indent-now-tabs = Ahora la sangría es con tabulaciones
quick-indent-now-spaces = Ahora la sangría es con espacios
quick-indent-matches = La sangría ya coincide
quick-git-busy = Git sigue trabajando. Inténtalo de nuevo en un momento.
quick-open-folder-first = Primero abre una carpeta
quick-open-folder-first-keys = Primero abre una carpeta ({ $keys })
quick-listing = Listando los archivos de la carpeta…
quick-files-none = Ningún archivo coincide
quick-files-hint = Ir a un archivo…
quick-commands-hint = Escribe un comando o una opción…
quick-commands-none = Ningún comando coincide
quick-follow-app-colors = Seguir los colores de la app
quick-themes-hint = Elige un tema de color para el editor…
quick-themes-none = Ningún tema coincide
quick-fixes-hint = Correcciones rápidas y refactorizaciones
quick-nothing-matches = Nada coincide
quick-lang-auto = Detectar ({ $language })
quick-lang-plain = Texto sin formato
quick-lang-hint = Mostrar este archivo como…
quick-lang-none = Ningún lenguaje coincide
quick-indent-spaces = Sangrar con espacios
quick-indent-tabs = Sangrar con tabulaciones
quick-tab-size = Ancho de tabulación: { $width }
quick-spaces = Espacios: { $width }
quick-detect-tabs = Detectar a partir del archivo (tabulaciones)
quick-detect-spaces = Detectar a partir del archivo ({ $width } espacios)
quick-detect-none = Detectar a partir del archivo (aún sin sangría)
quick-indent-hint = Sangría de este archivo…
quick-create-branch = Crear la rama «{ $branch }» aquí
quick-branches-reading = Leyendo las ramas…
quick-branches-none = Ninguna rama coincide. Escribe un nombre para crear una.
quick-branches-hint = Cambia a una rama o escribe el nombre de una nueva…
quick-line = Línea { $line }
quick-line-hint = Un número de línea, de 1 a { $lines }…
quick-line-none = Escribe un número
quick-as-workspace = Como espacio de trabajo
quick-as-workspace-new-window = Como espacio de trabajo de una ventana nueva
quick-browse-file = Un archivo para abrir… (escribe una ruta)
quick-browse-folder = Una carpeta para abrir… (escribe una ruta)
quick-browse-folder-new-window = Una carpeta para abrir en una ventana nueva… (escribe una ruta)
quick-browse-none = Nada coincide aquí

## The quick panel's key legend, as in "Up/Down choose · Enter open · Esc close". Each word
## follows its key and says what the key does; keep them short and lowercase.

legend-choose = elegir
legend-open = abrir
legend-close = cerrar
legend-run = ejecutar
legend-preview = vista previa
legend-choose-one = elegir
legend-keep-current = conservar el actual
legend-apply = aplicar
legend-go-there = ir allí
legend-switch = cambiar
legend-go = ir
legend-fill-in = completar
legend-open-or-go-in = abrir o entrar

## How long ago a branch last changed, in the branch list.

ago-now = hace un momento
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
ago-months = { $count ->
        [one] hace { $count } mes
       *[other] hace { $count } meses
    }
ago-years = { $count ->
        [one] hace { $count } año
       *[other] hace { $count } años
    }

## A quick fix's kind, under its title. These follow the language server's own kinds.

fix-kind-quickfix = Corrección rápida
fix-kind-extract = Extraer
fix-kind-inline = Integrar
fix-kind-refactor = Refactorizar
fix-kind-organize-imports = Organizar importaciones
fix-kind-source = Código fuente

## AI Tools in Preferences: what AI assistants can do in Rivet Edit. Each tool's name, then a
## line about it.

tool-open_file = Abrir un archivo
tool-open_file-about = El texto de un archivo tal como está en el disco, con cada espacio, para poder pasar una parte a edit_apply_edit.
tool-apply_edit = Aplicar un cambio
tool-apply_edit-about = Reemplaza un texto exacto en un archivo y lo guarda.
tool-save = Guardar un archivo
tool-save-about = Escribe un archivo entero con este texto y crea sus carpetas.

## The start page's two column headings, written in capitals like the sidebar's.

start-heading = INICIO
start-recent-heading = RECIENTES

## Odds and ends: Find's broken pattern, the language names that are words, the shell plugin.

find-bad-pattern = no es una expresión válida
lang-config = Configuración
lang-plain = Texto sin formato
lang-text = Texto
shell-no-recent-yet = Aún no hay carpetas recientes: abre una en Rivet Edit
shell-no-recent = No hay carpetas recientes
shell-recent = { $count ->
        [one] { $count } carpeta reciente
       *[other] { $count } carpetas recientes
    }

## Why a file can't be opened, after "Couldn't open NAME:". Lowercase, as they continue a line.

open-too-big-to-read = ocupa más de 20 MB
open-not-text = no es un archivo de texto
open-not-utf8 = no es texto UTF-8
open-too-big = ocupa más de 8 MB, más de lo que Rivet Edit puede abrir por ahora
open-too-long = tiene más de 200.000 líneas, más de las que Rivet Edit puede abrir por ahora
trash-other-disk = está en un disco distinto al de la papelera

## Vim keys: messages on the command line, as Vim says them.

vim-not-found = Patrón no encontrado: { $pattern }
vim-not-found-bare = Patrón no encontrado
vim-no-search = No hay búsqueda anterior
vim-substitutions = { $count ->
        [one] { $count } sustitución
       *[other] { $count } sustituciones
    }
vim-not-command = No es un comando del editor: { $command }
vim-bad-pattern = Patrón no válido: { $pattern }

## A language server that couldn't help. $server is its program's name, as in rust-analyzer.

lsp-not-installed = { $server } no está instalado
lsp-start-failed = { $server } no pudo iniciarse: { $error }
lsp-stopped = { $server } se detuvo
lsp-couldnt-start = { $server } no pudo iniciarse
lsp-refused = { $server } se negó a iniciarse
