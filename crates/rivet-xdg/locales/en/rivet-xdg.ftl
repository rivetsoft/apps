### Words from the desktop plumbing (crates/rivet-xdg): default apps' roles, file pickers'
### filters, and what goes wrong starting apps. English is the source.

## Default apps

# A role an app can be the default for, as a row label in a settings page.
role-browser = Web browser
role-email = Email
role-files = Files
role-terminal = Terminal
role-editor = Text editor
role-music = Music
role-video = Video
role-pictures = Pictures
role-documents = Documents
role-archives = Archives
role-calendar = Calendar
# A folder's file type, shown in a Type column or a preview.
folder = Folder

## File pickers

# The choices in an Open window's file-type list.
filter-all = All files
filter-pictures = Pictures
filter-archives = Archives
filter-documents = Documents and comics
filter-media = Videos and music
filter-subtitles = Subtitles
filter-calendars = Calendars

## Problems

# Error. $program is an app or program's name; $error the system's reason, in English.
cant-start = Could not start { $program }: { $error }
# Error when an app can't be made the default for a file type.
cant-set-default = Could not change the default application.
# Error when an app's entry has no command to run.
nothing-to-run = Nothing to run
# Error from a development build. $what is what it would add, such as "a menu entry". RIVET_DEV=0 is typed as is.
dev-build-refuses = This is a build, not an installed copy, so it doesn't add { $what }. Install it first, or run it with RIVET_DEV=0.
# Error. secret-tool and libsecret are a program and a library.
keyring-needs-secret-tool = Saving passwords needs secret-tool (from libsecret) and a keyring.
# Error when the keyring says no without saying why.
keyring-refused = The keyring didn't accept it.
# Error when printing isn't offered.
no-print-dialog = The desktop has no print dialog.
# The button on a notification that opens what it's about.
notify-open = Open
