### Rivet Reader, the document reader for PDFs and comics (apps/rivet-reader). English is the source.

## The command line: rivet-reader --help, and what it prints. Keep the command, its options and FILE as they are; the descriptions are lined up after them by the program.

# The first line of --help.
help-title = Rivet Reader: read PDFs and comic books, scrolling or a page at a time
help-usage = Usage:
help-desktop-entry = Add Rivet Reader to the app launcher (for this user)
help-help = This help
help-version = The version
# After --install-desktop-entry. $path is the launcher entry it wrote.
cli-added = Added { $path }
help-open-empty = Open with no document: open one, or drop one in
# Keep cbz, cbr and cb7: they are file extensions.
help-open-file = Open a PDF, a comic (cbz, cbr, cb7) or a picture
# The last line of --help.
help-resume = A file opens on the page it was left at.

## Errors on the command line, after "rivet-reader: ". Clauses in lower case. $error is the system's reason.

error-no-program = couldn't find this program: { $error }
# $path is a file.
error-write = couldn't write { $path }: { $error }
# $option is what was typed.
error-unknown-option = unknown option { $option } (see --help)
error-window = couldn't open the window: { $error }
error-settings = couldn't save the settings: { $error }

## The window title.

# $name is the document's file name.
window-title = { $name } – Rivet Reader

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = File
menu-edit = Edit
menu-view = View
menu-help = Help
# The toolbar button that opens the menus when the menu bar is hidden (its tooltip, and for screen readers).
menu-button = Menu
# A menu of moving through the document.
menu-go = Go
# Copies the selected text.
menu-copy = Copy
# A submenu: when PDF pages show light text on a dark page.
menu-dark-pages = Dark Pages
# A submenu, and the toolbar's zoom button for screen readers.
menu-zoom = Zoom
# A choice for Dark Pages: dark when the desktop is dark. Also a button in Preferences.
dark-with-desktop = With the Desktop
# A choice for Dark Pages.
dark-always = Always
# A choice for Dark Pages.
dark-never = Never
# A zoom choice: the page as wide as the window. Also the zoom button's label.
zoom-fit-width = Fit Width
# A zoom choice: the whole page in the window.
zoom-fit-page = Fit Page
# A zoom choice and the zoom button's label, such as "150%". Your language may put a space before %.
zoom-percent = { $percent }%

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Open…
action-print = Print…
# Selects the text on the page shown.
action-select_all = Select the Page's Text
# Shows one page at a time instead of a scroll.
action-single_page = Single Page
action-status_bar = Status Bar
# Light text on dark pages, for PDFs.
action-dark_pages = Dark Pages
action-fit_width = Fit Width
# Zoom at 100%.
action-actual_size = Actual Size
action-fit_page = Fit Page
action-rotate_right = Rotate Right
action-rotate_left = Rotate Left
# Shows or hides the menu bar.
action-menu_bar = Show Menu Bar
action-first_page = First Page
action-last_page = Last Page
action-about = About Rivet Reader

## Keyboard page and Quick Actions: groups of Rivet Reader's own, and keys that can't be changed.

group-zoom = Zoom
group-find = Find
key-copy-the-selected-text = Copy the selected text
key-next-or-previous-match-in-the-find-box = Next or previous match, in the find box
key-close-the-find-bar-or-clear-the-selection = Close the find bar, or clear the selection
key-next-or-previous-page = Next or previous page
key-scroll = Scroll
key-scroll-a-screen = Scroll a screen

## Quick Actions (Ctrl+Shift+P): commands, the outline's sections and pages.

# The search box's hint.
quick-hint = Type a command, a section or a page number…
quick-empty = Nothing matches
# Along the bottom: the keys that work in the list. Keep Up/Down, Enter and Esc.
quick-legend = Up/Down choose   ·   Enter run   ·   Esc close
# A command, after typing a page number. $page is the number.
quick-go-to-page = Go to Page { $page }
# A page, such as "Page 12": under an outline section in Quick Actions, a link's target, and a thumbnail for screen readers.
page-number = Page { $page }

## The toolbar and status bar.

tip-sidebar = Sidebar
tip-open = Open a document
tip-find = Find
# A button that switches it on and off.
tip-dark-pages = Dark Pages: light text on dark pages
# A button that switches it on and off.
tip-single-page = Single Page: one page at a time, instead of a scroll
tip-rotate = Rotate
tip-zoom-in = Zoom in
tip-zoom-out = Zoom out
# The box where the page number is typed, for screen readers.
page-field = Page number
# After the page number box: "of 120". About 8 characters.
page-of = of { $total }

## The find bar.

# The search box's hint.
find-hint = Find in the document
# A button's tooltip, with its keys after it.
find-previous = Previous
# A button's tooltip, with its keys after it.
find-next = Next
# A toggle button.
find-match-case = Match Case
# The toggle's tooltip.
find-match-case-tip = Match upper and lower case
find-not-found = Not found
# While the search goes through the pages. $page is the page it's on, $total how many there are.
find-searching = Searching page { $page } of { $total }…
# How many matches: just the number.
find-count = { $count }
# How many matches so far, while it's still searching.
find-count-searching = { $count }, searching…
# Which match is shown, of how many: "3 of 12".
find-at = { $at } of { $count }
# The same, while it's still searching.
find-at-searching = { $at } of { $count }, searching…
# The close button's tooltip. Esc is the key.
find-close = Close (Esc)

## The sidebar.

# A tab and heading: the pages as thumbnails.
side-pages = Pages
# A tab: the document's table of contents.
side-outline = Outline

## The pages.

# The pages for screen readers, when no document is open.
pages-name = Pages
# The scroll bar, for screen readers.
scroll-name = Position in the document
# While a document opens. $name is its file name.
opening = Opening { $name }…
# The button under “Opening NAME…” that gives up on it.
opening-stop = Stop
# The window with no document open.
empty-title = No document open
empty-line = Open a PDF or a comic, or drop one here.
# A button.
empty-open = Open…
# In place of the pages. $name is the file name; why shows under it.
failed-title = { $name } couldn't be opened
# PDFium is the library that reads PDFs.
no-pdfium-title = PDFium isn't installed
no-pdfium-line = Install it with your package manager, or get Rivet Reader from Rivet Manager.

## Messages at the bottom for a few seconds. $error is why, from the system.

said-printed = Sent to the printer.
error-print = The document didn't print.
error-link = The link didn't open.

## A locked PDF: the password window.

# $name is the file name.
password-title = { $name } is locked
password-line = Type its password to open it.
password-wrong = That password didn't open it. Try again.
# A button.
password-open = Open
# The password box's hint.
password-field = Password

## Properties: a window of the document's details. Row names are narrow; keep them short.

props-title = Properties
props-file = File
props-folder = Folder
# The title the document gives itself.
props-doc-title = Title
props-author = Author
props-subject = Subject
# The program that made the PDF.
props-made-with = Made with
props-pdf-version = PDF version
# How many pages.
props-pages = Pages
props-page-size = Page size
# The page in millimeters, then inches: "210 × 297 mm (8.3 × 11.7 in)".
props-page-size-value = { $width } × { $height } mm ({ $width_in } × { $height_in } in)
props-file-size = File size

## The file picker, and dropping a file on the window.

# The picker's title.
picker-open = Open a Document
# A filter in the picker: every kind of picture.
picker-pictures = Pictures
# While a file is dragged over the window.
drop-to-open = Drop to open

## Preferences.

# The line under the Appearance page's title.
prefs-appearance-about = Colors, style and text size
# The line under the Keyboard page's title.
prefs-keyboard-about = Keys and what they do
# The line under the General page's title.
prefs-general-about = How Rivet Reader shows documents
# A card's heading.
prefs-pages = Pages
# Above three buttons: With the Desktop, Always, Never.
prefs-dark-pages = Dark pages
# A checkbox.
prefs-single = Show one page at a time
# A card's heading.
prefs-window = Window
# A checkbox.
prefs-menubar = Show the menu bar
# A checkbox.
prefs-statusbar = Show the status bar
# Under the app's name on the About page.
about-line = Read PDFs and comics.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Serve its tools to AI assistants, on standard input and output
prefs-tools-about = What AI assistants can use, and when they ask
tool-read_document = Read about a document
tool-read_document-about = How many pages a document has, its title and author, and its outline with the page each heading is on.
tool-read_pages = Read pages as text
tool-read_pages-about = The text of a PDF's pages, as copying it from the window gives it.
tool-search_document = Search a document
tool-search_document-about = Find words in a PDF: each place they are, with its page and the words around it.
tool-list_recent = List recent documents
tool-list_recent-about = The documents opened lately, the latest first, with the page each was left at.
tool-open_document = Open a document in Rivet Reader
tool-open_document-about = Show a document to the person in a Rivet Reader window, on a page if one is given, else where they left it.
