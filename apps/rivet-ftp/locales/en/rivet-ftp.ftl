### Rivet FTP's words: the window, the command line and the shell plugin (apps/rivet-ftp). English is the source.

## The command line: rivet-ftp --help and what the commands print. Keep the commands, options, NAME, ADDRESS, KEY, FOLDER, TEXT and COMMAND as they are.

# The whole of --help. Keep the descriptions lined up in one column, as in English.
help =
    Rivet FTP: copy files to and from servers over SFTP, FTP and FTPS, side by side

    Usage:
      rivet-ftp                          Open the window
      rivet-ftp open NAME                Open the window and connect
      rivet-ftp list                     Show saved connections
      rivet-ftp add NAME ADDRESS [options]
                                         Save a connection, for example
                                           rivet-ftp add "Work site" sftp://me@example.com/var/www
          --key KEY                      SSH key to log in with: a name from
                                         rivet-ftp keys (id_ed25519), or a file
          --local FOLDER                 Folder to open on this computer
          --note TEXT                    A note for yourself
          --category NAME                A group for it in the sidebar
          --replace                      Replace a connection with the same name
          --implicit                     FTPS with TLS from the start (port 990)
          --active                       FTP active mode: the server connects back
      rivet-ftp remove NAME              Forget a connection
      rivet-ftp show NAME                Everything saved about a connection
      rivet-ftp url NAME                 Its address, for other programs
      rivet-ftp ssh NAME [COMMAND...]    Log in with ssh, in the saved remote folder
                                         (or run COMMAND there)
      rivet-ftp sftp NAME                Open the sftp command line there
      rivet-ftp keys                     Your SSH keys, and which connections use them
      rivet-ftp shell-plugin             Run as Rivet Shell's FTP plugin (the shell starts this)
      rivet-ftp mcp                      Serve its tools to AI assistants, on standard input and output
      rivet-ftp --install-desktop-entry  Add Rivet FTP to the app launcher (for this user)
      rivet-ftp ssh-config               How to reach saved connections from plain ssh,
                                         scp, rsync and git by name

      ssh and sftp take --print to show the command instead of running it.
      NAME can be the name or its short ssh form ("Work site" or work-site).

    Addresses look like sftp://user@server:port/folder, ftp://… or ftps://…; user@server
    alone means SFTP. Passwords are never saved in the connections file
    (~/.config/rivet-ftp/connections.conf); SSH logins use your keys or ssh agent.
# After --install-desktop-entry. $path is the launcher entry it wrote.
cli-added = Added { $path }
# $error is the system's reason.
error-no-program = couldn't find this program: { $error }
# $path is a file; $error is the system's reason.
error-write = couldn't write { $path }: { $error }
error-window = couldn't open the window: { $error }
# $path is the connections file.
cli-cant-save = couldn't save { $path }: { $error }
# $name is a saved connection.
cli-removed = Removed "{ $name }".
# $command is ssh, sftp, remove, show or url.
cli-which = which connection? (rivet-ftp { $command } NAME)
cli-one-name = rivet-ftp { $command } takes one name; put names with spaces in quotes
cli-sftp-no-command = sftp takes no command; use rivet-ftp ssh NAME COMMAND
# $command is ssh or sftp.
cli-cant-start = couldn't start { $command }: { $error }
# Then the file's path, on a line of its own. $count is how many SFTP connections there are.
cli-ssh-config-kept = { $count ->
    [one] Rivet FTP keeps an ssh config with your { $count } SFTP connection at
   *[other] Rivet FTP keeps an ssh config with your { $count } SFTP connections at
}
# Then the Include line, on a line of its own.
cli-ssh-config-add = To reach them by name from ssh, scp, rsync and git, add this line near the top of ~/.ssh/config:
# $command is like "ssh work-site".
cli-ssh-config-example = Then, for example:  { $command }
# $command is what was typed.
cli-unknown-command = unknown command "{ $command }" (see rivet-ftp --help)
# $option is an option, such as --key.
cli-needs-value = { $option } needs a value
cli-unknown-option = unknown option { $option }
cli-add-usage = usage: rivet-ftp add NAME ADDRESS (for example: rivet-ftp add "Work site" sftp://me@example.com/var/www)
cli-key-sftp = --key is for SFTP (SSH) connections
cli-implicit-ftps = --implicit is for FTPS connections
cli-active-ftp = --active is for FTP and FTPS connections
# $path is what was given after --key.
cli-no-key-file = there's no key file { $path } (see rivet-ftp keys)
# $address is like "sftp://me@example.com/var/www".
cli-saved = Saved "{ $name }" ({ $address }).
# $command is like "rivet-ftp ssh work-site".
cli-log-in-with = Log in with:  { $command }
# $folder is ~/.ssh. "Preferences, SSH Keys" are the window's words: say them as the window does.
cli-no-keys = No SSH keys in { $folder }. Make one in Rivet FTP (Preferences, SSH Keys) or with ssh-keygen.
# Column headings of rivet-ftp keys, in capitals in English.
cli-col-key = KEY
# Also a heading of rivet-ftp list.
cli-col-type = TYPE
cli-col-passphrase = PASSPHRASE
# Whether the key is in the ssh agent.
cli-col-agent = AGENT
# The connections that log in with the key.
cli-col-used-by = USED BY
# In the PASSPHRASE and AGENT columns.
cli-yes = yes
cli-no = no
# Then an example on a line of its own.
cli-none-saved = No saved connections yet. Add one with:
# Column headings of rivet-ftp list.
cli-col-name = NAME
cli-col-address = ADDRESS
# Labels in rivet-ftp show. The program adds the colon and lines the values up.
cli-show-address = Address
cli-show-type = Type
cli-show-server = Server
# The Server line's value.
cli-show-server-port = { $server }  (port { $port })
cli-show-user = User
cli-show-key = SSH key
# The folder on the server.
cli-show-remote = Remote
# The folder on this computer.
cli-show-local = Local
cli-show-category = Category
cli-show-note = Note
# Labels in rivet-ftp show.
cli-show-tls = Encryption
cli-show-mode = Mode
# $command is like "rivet-ftp ssh work-site"; $alias like "ssh work-site".
cli-show-from-terminal = From a terminal: { $command }   (or { $alias } with the Include line; see rivet-ftp ssh-config)
cli-not-found-none = no connection called "{ $name }" (none saved yet)
# $saved are the saved connections' names, joined with commas.
cli-not-found = no connection called "{ $name }"; saved: { $saved }

## The window: the two panes, the saved connections beside them and the transfers under them. "This computer" is the person's own computer; "the server" is the one connected to.

# Heading over the saved connections.
side-connections = Connections
side-empty = No saved connections
side-empty-line = Add one with the + button
tip-new-connection = New connection
# A category of connections, right-clicked.
cat-collapse = Collapse
cat-expand = Expand
cat-new-here = New Connection Here…
cat-rename = Rename Category…
# Read out by screen readers for a category header.
cat-name =
    { $name }, { $count ->
        [one] { $count } connection
       *[other] { $count } connections
    }
cat-tip-open = Click to collapse · right-click for more
cat-tip-closed = Click to expand · right-click for more
# A saved connection, right-clicked; also its button.
conn-connect = Connect
conn-connect-tab = Connect in New Tab
conn-edit = Edit…
# Copies a command like "rivet-ftp ssh work-site".
conn-copy-ssh = Copy SSH Command
# A submenu with the categories.
conn-move = Move to Category
# No category.
conn-category-none = None
conn-new-category = New Category…
conn-remove = Remove
# The tooltip of a saved connection: one row each.
conn-tip-server = Server
conn-tip-type = Type
# $kind is SFTP, FTP or FTPS.
conn-tip-type-port = { $kind }, port { $port }
conn-tip-key = SSH key
conn-tip-remote = Server folder
conn-tip-local = Local folder
# The title over the left pane.
pane-local = This computer
# Over the right pane before a connection is named.
pane-server = Server
state-connecting = Connecting…
state-connected = Connected
state-not-connected = Not connected
# $state is Connecting…, Connected or Not connected; $address is like sftp://me@example.com.
state-at = { $state }: { $address }
tip-refresh = Reload
tip-up = Up a folder
# Hint in the search field over a pane.
filter-local = Filter this folder
filter-server = Filter the server folder
# Column headings.
column-name = Name
column-size = Size
column-modified = Modified
# Under "Not connected" in the server pane.
pane-not-connected-line = Pick a saved connection, or type an address above
pane-cant-open = Couldn't open this folder
# The filter matches nothing.
pane-no-match = Nothing matches
pane-empty = This folder is empty
# Read out by screen readers for each list.
pane-local-name = Files on this computer
pane-server-name = Files on the server
# Over the window while files are dragged onto it.
drop-upload = Drop to upload
drop-download = Drop to download
# Under a pane: how many items it lists.
pane-items = { $count ->
    [one] { $count } item
   *[other] { $count } items
}
pane-selected = { $count ->
    [one] { $selected } of { $count } selected
   *[other] { $selected } of { $count } selected
}
# The button under a pane that sends the selection across.
send-upload = Upload
send-download = Download
tip-connect-first = Connect to a server first
tip-select-first = Select files first
# Read out by screen readers for the path field.
path-name = Path
# The empty part of the path bar; click it to type a path.
path-type = Type a path
# The path bar's first part.
crumb-home = Home
crumb-file-system = File System
kind-folder = Folder
# Beside the pointer while dragging.
items = { $count ->
    [one] { $count } item
   *[other] { $count } items
}
# In the Modified column for this year's files, in languages other than English (English shows "Nov 15 21:49"). $month and $day are numbers.
date-recent = { $month }/{ $day } { $time }
# For older files.
date-old = { $month }/{ $day }/{ $year }
# In Properties and when replacing files, in languages other than English.
date-full = { $date }, { $time }

## Right-clicking files.

item-open = Open
item-open-with = Open With
item-no-apps = No apps for this kind of file
item-upload-one = Upload "{ $name }"
item-upload-many = { $count ->
    [one] Upload { $count } Item
   *[other] Upload { $count } Items
}
item-download-one = Download "{ $name }"
item-download-many = { $count ->
    [one] Download { $count } Item
   *[other] Download { $count } Items
}
item-properties = Properties
item-new-folder = Create New Folder…
item-reload = Reload
item-select-all = Select All

## The transfers under the panes.

# On the status bar while the transfers are hidden.
status-transfers = Transfers
status-editing = Editing
status-editing-files = { $count ->
    [one] { $count } file, saved back to the server
   *[other] { $count } files, saved back to the server
}
queue-title = Transfers
queue-to-go = { $count ->
    [one] { $count } to go
   *[other] { $count } to go
}
queue-done = { $count ->
    [one] { $count } done
   *[other] { $count } done
}
queue-failed = { $count ->
    [one] { $count } failed
   *[other] { $count } failed
}
queue-clear = Clear Finished
queue-retry-failed = Retry Failed
queue-empty = No transfers yet
# "Upload" and "Download" are the buttons under the panes.
queue-empty-line = Drag files between the panes, or use Upload and Download
# A folder that was sent.
job-done = Done
# $what is a size like "4.2 MB", or Done; $time is how long it took.
job-took = { $what } in { $time }
# $speed is a size like "4.2 MB".
job-speed = { $speed }/s
# A transfer under way.
job-of = { $got } of { $total }
# $time is how long until it's done.
job-left = { $time } left
# $time is how long it has run.
job-uploading = Uploading · { $time }
job-downloading = Downloading · { $time }
job-waiting = Waiting
# $folder is where it goes.
job-to = to { $folder }
# A transfer's tooltip, on two lines.
job-from-to =
    From { $from }
    To { $to }
# Read out by screen readers. $status is the transfer's state.
job-upload-name = Upload { $name }, { $status }
job-download-name = Download { $name }, { $status }
job-retry = Retry
# On a failed transfer's Retry, turned off while connected to another server. $server is like me@example.com.
job-retry-elsewhere = Connect to { $server } to retry this
job-remove = Remove from List
# Why a transfer failed.
job-disconnected = Disconnected
# How long a transfer took.
time-under-second = under a second
time-s = { $s } s
time-min-s = { $min } min { $s } s
time-h-min = { $h } h { $min } min

## The toolbar and the tabs.

# Read out by screen readers.
toolbar-name = Toolbar
toolbar-customize = Customize Toolbar…
toolbar-reset = Reset Toolbar
# The Connect button beside the address field.
quick-tip = Connect without saving
# $keys are keys like Ctrl+K.
quick-tip-keys = Connect without saving ({ $keys } to type an address)
# In the empty address field. Keep the addresses as they are.
quick-hint = user@server  or  sftp://user@server:port/folder
# Read out by screen readers.
quick-name = Address to connect to
# Toolbar tooltips.
tip-disconnect = Disconnect
tip-connections = Saved connections
tip-transfers = Transfers
tip-hidden = Show hidden files
tip-up-active = Up a folder in the active pane
tip-reload-active = Reload the active pane
tip-home = Your home folder
tip-server-home = The server's home folder
tip-new-folder = New folder in the active pane
tip-upload = Upload the selection
tip-download = Download the selection
tip-edit = Open the server file in an editor
tip-new-tab = New tab
# A tab's tooltip.
tab-connecting = Connecting to { $address }
tab-asking = Waiting for your answer: open the tab
tab-waiting = { $count ->
    [one] { $count } transfer still going
   *[other] { $count } transfers still going
}

## The menu bar.

menu-file = File
menu-edit = Edit
menu-view = View
menu-go = Go
menu-transfer = Transfer
menu-help = Help
# The toolbar's menu button, read out by screen readers.
menu-button = Menu
# A submenu with the saved connections.
menu-connect-to = Connect To
menu-close-tab = Close Tab
# With one tab, closing it disconnects.
menu-close-tab-disconnect = Close Tab (Disconnect)
menu-sort = Sort Items
menu-sort-name = By Name
menu-sort-size = By Size
menu-sort-modified = By Date Modified

## The connection editor.

form-new-title = New Connection
form-edit-title = Edit Connection
form-line = Saved for this window and for rivet-ftp in a terminal
# Labels on the left of the form.
form-name = Name
# An example name.
form-name-hint = Work site
form-category = Category
# The button that lists the categories.
form-categories = Categories in use
# A heading.
form-server = Server
form-type = Type
form-sftp-tip = Files over SSH: your keys and ssh agent
form-ftps-tip = FTP over TLS (encrypted)
form-ftp-tip = Plain FTP (nothing is encrypted)
# FTPS only: how TLS is started. "Explicit" and "Implicit" are the usual FTPS terms.
form-tls = Encryption
form-tls-explicit = Explicit
form-tls-explicit-tip = Starts TLS after connecting (AUTH TLS), usually on port 21
form-tls-implicit = Implicit
form-tls-implicit-tip = TLS from the start, usually on port 990
# FTP and FTPS: which side opens the data connections (the usual FTP terms).
form-mode = Mode
form-mode-passive = Passive
form-mode-passive-tip = This computer opens each data connection, which works through most routers
form-mode-active = Active
form-mode-active-tip = The server connects back to this computer for data
form-address = Address
form-port-hint = Port { $port }
form-user = User
form-user-hint = Your user name there
form-key = SSH key
form-key-auto = Automatic: ssh agent and usual keys
form-key-other = Another file
form-key-other-pick = Another file…
# After a key that has a passphrase.
form-key-passphrase = passphrase
form-key-new = New Key…
form-password = Password
form-password-saved = Saved in your keyring
form-forget = Forget
form-forget-tip = Remove the saved password and passphrase
form-password-hint = Asked when connecting
# A heading.
form-folders = Folders
form-remote = On the server
form-remote-hint = Your home folder there
form-local = On this computer
form-local-hint = Your home folder
form-sftp-line = Logs in with your SSH keys or ssh agent, like ssh does.
form-save-connect = Save and Connect
form-save = Save
form-no-name = Give the connection a name.
form-no-address = Enter the server's address.
form-bad-port = "{ $port }" isn't a port number.
form-exists = There's already a connection called "{ $name }".
# Read out by screen readers for each field.
field-name = Name
field-category = Category
field-address = Address
field-port = Port
field-user = User
field-key = SSH key file
field-remote = Folder on the server
field-local = Folder on this computer
field-file-name = File name
field-comment = Comment
field-password = Password
field-text = Text

## Making an SSH key.

key-title = New SSH Key
key-line = Saved in ~/.ssh, made by ssh-keygen
key-file-name = File name
key-ed25519-tip = Small, fast and secure: the usual choice
key-rsa-tip = For old servers that don't know Ed25519
key-comment = Comment
key-passphrase = Passphrase
key-passphrase-hint = Optional, recommended
# The passphrase again.
key-repeat = Repeat it
key-passphrase-line = A passphrase keeps the key safe if someone copies it.
key-create = Create Key
key-different = The two passphrases are different.

## Asking for a password, Properties and the other questions.

# $target is like me@example.com.
ask-password = Password for { $target }
# $key is the key's file name.
ask-passphrase = Passphrase for the key { $key }
ask-passphrase-hint = Key passphrase
# $name is the saved connection.
ask-line = To connect to { $name }
ask-wrong = That didn't work. Try again.
ask-remember = Remember it in the keyring
ask-no-keyring = Install secret-tool (libsecret) to keep passwords in your keyring.
# Under a file's name in Properties. $kind is like "Folder" or "PNG image".
info-kind-local = { $kind }, on this computer
info-kind-server = { $kind }, on the server
info-size-bytes = { $size } ({ $bytes } bytes)
info-where = Where
info-owner = Owner
info-owner-group = { $owner } (group { $group })
info-permissions = Permissions
# The permission grid's columns.
perm-read = Read
perm-write = Write
# For a folder: may be opened.
perm-open = Open
# For a file: may be run as a program.
perm-run = Run
# Its rows.
perm-owner = Owner
perm-group = Group
perm-everyone = Everyone
perm-recursive = Also for everything inside
# "Open" is the column above.
perm-recursive-line = Folders inside also get Open wherever they can be read, so they stay usable.
apply = Apply
close = Close
cancel = Cancel
create = Create
rename = Rename
delete = Delete
# When sending files that are already there.
clash-one-server = "{ $name }" is already on the server
clash-one-local = "{ $name }" is already on this computer
clash-many-server = { $count ->
    [one] { $count } item is already on the server
   *[other] { $count } items are already on the server
}
clash-many-local = { $count ->
    [one] { $count } item is already on this computer
   *[other] { $count } items are already on this computer
}
clash-line = Compare them, then choose what to do.
# The two rows of each file.
clash-from-local = From this computer
clash-from-server = From the server
clash-on-server = On the server
clash-on-local = On this computer
# A tag beside the newer one.
clash-newer = Newer
clash-same = Same size and time: probably the same file.
clash-same-time = Same time, different size.
clash-replace = Replace
clash-replace-all = Replace All
clash-replace-older = Replace Older
clash-replace-older-tip = Replace only what's older than what you're sending
# Leaves those out and sends the rest.
clash-skip = Skip These
clash-keep = Keep Theirs
ask-new-folder = New Folder
ask-folder-name = Folder name
ask-rename = Rename
ask-new-name = New name
ask-delete-one = Delete "{ $name }" from the server?
ask-delete-many = { $count ->
    [one] Delete { $count } item from the server?
   *[other] Delete { $count } items from the server?
}
ask-delete-line = This can't be undone, and folders go with everything in them.
ask-new-category = New Category
# $name is the saved connection.
ask-category-for = For { $name }
# Example categories.
ask-category-hint = Clients, Home lab, …
ask-rename-category = Rename Category
ask-rename-category-line = Empty takes its connections out of it.
ask-category-name = Category name
# A file being edited changed on the server too.
ask-conflict = "{ $name }" changed on the server
ask-conflict-yes = Replace Server's Copy
ask-conflict-line = Someone changed it since you opened it.
ask-conflict-no = Not Now

## Editing server files in a desktop app.

edit-editing = Editing
# $path is the file on the server; $copy is where the copy is kept.
edit-tip =
    { $path } on { $server }
    Copy: { $copy }
edit-in-app = in { $app } · { $server }
edit-stop = Stop
edit-stop-tip = Stop sending saves to the server and delete the copy
edit-opening = Opening
edit-saving = Saving to the server
edit-open-tip = Bring it up in the editor again
edit-saved-at = Saved to the server at { $time }
edit-saves-go = Saves go to the server
edit-paused-dirty = Changes wait: reconnect to save them
edit-paused = Reconnect to save changes
edit-try-again = Try Again
edit-not-saved = Not saved
edit-cant-download = Couldn't download it: { $error }
edit-cant-open = Couldn't open { $app }: { $error }
edit-cant-save = Couldn't save to the server: { $error }
edit-cant-check = Couldn't check the server's copy: { $error }
edit-disconnected = Disconnected before it opened
# The light box's open button.
preview-open-with = Open with { $app }
preview-edit-in = Edit in { $app }

## The status bar.

said-copied-command = Copied: { $command }
said-copied = Copied { $text }
said-copied-key = Copied the public key of { $name }
said-removed = Removed "{ $name }".
said-saved = Saved "{ $name }".
said-saved-no-password = Saved "{ $name }", but not its password: { $error }
said-made-key = Made the key { $name }.
said-cant-save = Couldn't save: { $error }
said-no-folder = There's no folder { $path }
said-cant-open-it = Couldn't open it: { $error }
said-no-connection = No saved connection called "{ $name }".
said-connecting = Connecting to { $target }…
said-connected = Connected to { $target }.
said-connected-no-keyring = Connected, but couldn't save it in the keyring: { $error }
said-disconnected = Disconnected from { $name }.
said-cant-delete = Couldn't delete "{ $name }": { $error }
said-that-failed = That failed: { $error }
said-cant-read = Couldn't read this folder. Press F5 to try again.
said-connect-first = Connect to a server first.
said-skipped = { $count ->
    [one] Skipped { $count } item that was already there.
   *[other] Skipped { $count } items that were already there.
}
said-bad-folder-name = A folder name can't be empty or contain /.
said-cant-make-folder = Couldn't make the folder: { $error }
said-made-folder = Made the folder "{ $name }".
said-exists = "{ $name }" already exists there.
said-cant-rename = Couldn't rename: { $error }
said-renamed = Renamed to "{ $name }".
said-deleted-one = Deleted "{ $name }".
said-deleted-many = { $count ->
    [one] Deleted { $count } item.
   *[other] Deleted { $count } items.
}
said-deleting = Deleting "{ $name }"…
said-permissions = Changed the permissions of "{ $name }".
said-cant-permissions = Couldn't change the permissions: { $error }
# "Open With" is in the right-click menu.
said-no-editor = No app opens "{ $name }". Choose one with Open With, or set an editor in Preferences.
said-cant-make-copy = Couldn't make a folder for the copy: { $error }
said-opening = Opening { $name }…
said-editing = Editing { $name } in { $app }. Saves go back to the server.
said-saved-edit = Saved { $name } to the server.
said-no-preview = There's no preview for "{ $name }".
said-cant-make-preview = Couldn't make a folder for the preview: { $error }
said-cant-open-window = Couldn't open a window: { $error }
said-cant-open-terminal = Couldn't open a terminal: { $error }
said-cert-not-trusted = Didn't connect: { $server }'s certificate isn't trusted.

## Preferences.

# Pages.
page-toolbar = Menu and Toolbar
page-transfers = Transfers
page-connections = Connections
page-keys = SSH Keys
# Under each page's title.
prefs-appearance-about = The style, colors and text size, and what the window shows
prefs-toolbar-about = Whether the menu bar shows, and the toolbar's buttons
prefs-transfers-about = What happens when you send, edit or delete files
prefs-connections-about = Your saved servers, and reaching them from a terminal
prefs-keys-about = The keys you log in to servers with
prefs-keyboard-about = Click a row to change its keys
# On the About page.
about-line = Transfer files to and from your servers, side by side.
prefs-window = Window
prefs-show-sidebar = Saved connections beside the panes
prefs-show-queue = Transfers under the panes
prefs-show-hidden = Hidden files
prefs-menubar = Menu bar
prefs-show-menubar = Show the menu bar
prefs-menubar-hint = When it's hidden, its menus move to the toolbar's menu button (Ctrl+M).
prefs-toolbar = Toolbar
# "Quick Connect" is the address field's name in the list above.
prefs-toolbar-hint = Buttons before Quick Connect sit on its left, the rest on its right.
prefs-sending = Sending files
prefs-on-exists = If it's already there
prefs-ask = Ask
prefs-skip = Skip
prefs-double-click = Double-click a file
prefs-double-click-sends = Sends it across
prefs-double-click-selects = Only selects it
prefs-speed = Speed limit
# Read out by screen readers.
prefs-speed-name = Speed limit in Kbit/s
prefs-speed-off = Off
prefs-speed-hint = 0 leaves transfers unlimited; a limit applies to new connections.
prefs-clear-finished = Remove finished transfers from the list
prefs-editing = Editing server files
prefs-editor = Open them with
prefs-editor-default = The default app for each type
prefs-editor-hint = Open a server file with F4, and each save goes back to the server.
prefs-deleting = Deleting
prefs-confirm-delete = Ask before deleting files on the server
prefs-delete-hint = Files deleted on a server can't be brought back.
prefs-local = This computer
prefs-start-in = Start in
prefs-start-last = Where you left off
prefs-start-hint = A saved connection with its own local folder always opens there.
prefs-saved = Saved connections
prefs-saved-none = None yet.
# $key is the key's file name.
prefs-saved-key = key { $key }
prefs-saved-usual-keys = usual keys
prefs-terminal = From a terminal
prefs-terminal-ssh = Log in with ssh
# Beside an "Include" line for ~/.ssh/config.
prefs-terminal-include = Use plain ssh, scp, rsync and git
# Keep "Include" as it is: it's what goes in the file.
prefs-terminal-hint = Put the Include line near the top of ~/.ssh/config.
prefs-kept = Where they're kept
prefs-kept-hint = Plain text that only you can read, with no passwords in it.
prefs-copy = Copy
prefs-copy-tip = Copy to the clipboard
prefs-keys = Your keys
prefs-keys-looking = Looking in ~/.ssh…
prefs-keys-none = You don't have any SSH keys yet.
prefs-keys-none-hint = A key logs you in to servers without a password.
# Tags beside a key.
prefs-key-passphrase = Passphrase
prefs-key-no-passphrase = No passphrase
prefs-key-agent = In ssh agent
prefs-key-unused = Not used by a saved connection
# $names are saved connections.
prefs-key-used = Used by { $names }
prefs-key-copy = Copy Public Key
prefs-key-copy-tip = Safe to share: paste it into a server's list of keys
prefs-key-add = Add to Server
prefs-key-add-line = Opens a terminal: log in once with your password
prefs-key-add-off = Save an SFTP connection first
prefs-keys-again = Look Again
prefs-keys-again-tip = Read ~/.ssh again
prefs-keys-how = How keys are used
prefs-keys-how-1 = Choose a key in each connection's settings; without one, ssh tries its usual keys.
prefs-keys-how-2 = Rivet FTP never sends a private key anywhere.

## The actions keys can do: in the menus, Quick Actions and on the Keyboard page. Menu items are Title Case in English; use your language's convention.

action-new_folder = Create New Folder…
# Shows the selected file without opening an app.
action-preview = Preview
# Opens a file from the server in an editor; each save goes back to the server.
action-open_in_editor = Open in Editor
action-new_connection = New Connection…
# Moves to the address field on the toolbar.
action-quick_connect = Quick Connect
action-edit_connection = Edit Connection…
action-disconnect = Disconnect
# Copies the selected item's path.
action-copy_location = Copy Location
action-rename = Rename…
action-delete = Delete from Server…
action-hidden_files = Show Hidden Files
# Shows or hides the list of saved connections.
action-sidebar = Saved Connections
# Shows or hides the transfers under the panes.
action-transfers = Transfers
action-sort_name = Sort by Name
action-sort_size = Sort by Size
action-sort_modified = Sort by Date Modified
action-sort_reversed = Reversed Order
# Your home folder on this computer.
action-home = Home
# Your home folder on the server.
action-server_home = Server Home
# Lets you type a path.
action-location = Location…
# Moves between this computer's pane and the server's.
action-other_pane = Other Pane
action-upload = Upload
action-download = Download
# Takes finished transfers off the list.
action-clear_finished = Clear Finished
action-about = About Rivet FTP

## Cards on the Keyboard page, named after the menus.

group-transfer = Transfer
group-help = Help

## Keyboard page: keys that can't be changed.

key-move-through-the-list = Move through the list
# The arrow keys.
keys-up-down = Up / Down
key-extend-the-selection = Extend the selection
keys-shift-up-down = Shift+Up / Down
# "Across" is to the other pane: from this computer to the server or back.
key-open-a-folder-or-send-a-file-across = Open a folder, or send a file across

## The toolbar's buttons, as Preferences lists them on the Menu and Toolbar page.

# The button that holds the menus.
toolbar-menu = Menu (when the menu bar is hidden)
toolbar-connections = Saved Connections
toolbar-new-connection = New Connection
# The address field and its Connect button.
toolbar-quick-connect = Quick Connect
toolbar-disconnect = Disconnect
# Up a folder.
toolbar-up = Up
toolbar-refresh = Reload
toolbar-home = Home Folder
toolbar-server-home = Server Home
toolbar-new-folder = New Folder
toolbar-upload = Upload
toolbar-download = Download
toolbar-edit = Open in Editor
toolbar-properties = Properties
toolbar-show-hidden = Show Hidden Files
toolbar-transfers = Transfers
toolbar-preferences = Preferences
# A thin line between buttons.
toolbar-separator = Separator
# Printed when the settings file can't be written.
error-settings = couldn't save the settings: { $error }

## Why a connection to the server failed or ended.

# "Preferences, SSH Keys, Add to Server" are the window's words: say them as the window does.
sftp-refused-login = The server refused the login. Check the user name, password or key, and that the key was added to the server (Preferences, SSH Keys, Add to Server).
# Keep ~/.ssh/known_hosts.
sftp-host-changed = The server's identity has changed since you last connected, so Rivet FTP stopped. If you expected this, remove the old entry from ~/.ssh/known_hosts.
sftp-no-server = Couldn't find that server. Check the address.
sftp-refused = The server refused the connection. Check the address and port.
sftp-timed-out = The server didn't answer in time.
sftp-closed = The connection closed.
# $error is the system's reason. Keep sftp and OpenSSH.
sftp-cant-start = couldn't start sftp ({ $error }); is OpenSSH installed?
sftp-no-details = couldn't read the file's details
# A file or folder whose name has a line break in it.
sftp-name-newline = SFTP can't send a name with a line break in it. Rename it, then try again.

## Rivet Shell's FTP plugin: the panel item's menu and tooltip.

# In the menu, with no saved connections.
shell-none-yet = No connections yet: add one in Rivet FTP
shell-open = Open Rivet FTP
# The panel item's tooltip.
shell-no-connections = No connections
shell-connections = { $count ->
    [one] { $count } connection
   *[other] { $count } connections
}

## Why an FTP or FTPS connection or transfer failed. $error is the server's or system's own words. Keep FTP, TLS and ca-certificates.
ftp-refused-login = The server refused the login: { $error }
ftp-wants-password = The server wants a password.
ftp-no-tls = The server wouldn't encrypt the connection: { $error }
ftp-tls-untrusted = The server's certificate couldn't be trusted: { $error }
ftp-tls-failed = Couldn't set up a secure connection: { $error }
ftp-no-authorities = This computer has no certificate authorities. Install ca-certificates.
ftp-not-ftp = The server didn't answer like an FTP server.
ftp-data = Couldn't transfer the data: { $error }
# $got and $total are byte counts.
ftp-short = The transfer stopped early: { $got } of { $total } bytes arrived.
ftp-bad-name = FTP can't send a name with a line break in it.
ftp-too-deep = These folders go too deep to follow.

## Trusting an FTPS server's certificate that no authority vouches for, the first time, and when it changes (like ssh's new and changed host keys). $server is the server's address.
cert-ask = Trust { $server }'s certificate?
# Under the question.
cert-ask-line = No authority vouches for it, so check its fingerprint with whoever runs the server.
# Over the fingerprint, a long run of hex digits. Keep SHA-256.
cert-fingerprint = Fingerprint (SHA-256)
# Buttons.
cert-trust = Trust and Connect
cert-dont-connect = Don't Connect
# A warning: the certificate isn't the one trusted before.
cert-changed = { $server }'s certificate changed
cert-changed-line = Someone could be listening in. Trust the new one only if whoever runs the server changed it.
# Over the two fingerprints.
cert-before = Trusted before
cert-now = Now
cert-trust-new = Trust the New One

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = What AI assistants can use, and when they ask
tool-list_connections = List saved connections
tool-list_connections-about = The servers saved in Rivet FTP: each one's name, address, type and folders.
tool-list_folder = List a folder on a server
tool-list_folder-about = The files and folders in a folder on a saved server, with sizes and dates.
tool-download = Download from a server
tool-download-about = Copy a file or a folder from a saved server to this computer.
tool-upload = Upload to a server
tool-upload-about = Copy files or folders from this computer to a saved server, where others may see them.
tool-open_connection = Open a connection in Rivet FTP
tool-open_connection-about = Open Rivet FTP's window on a saved connection, for the person to use.
