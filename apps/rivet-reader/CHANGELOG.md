# Changelog

## 0.4.0

- **Your comments stay put.** Rivet Reader keeps the comments and blank lines you write in its settings file while it's closed. Saving used to throw them out.
- **Tools for AI assistants.** An AI app can read a PDF's pages as text, search it, read its outline, list the documents you opened lately, and open one for you. Opening a document asks you first. The new AI Tools page in Preferences has a switch for each tool. The command is `rivet-reader mcp`.
- **One line for the AI tools in Rivetsoft's apps.** `rivet-reader mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Preferences copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.

## 0.3.3

- The style choice in Preferences wraps onto a second row in a narrow window instead of being cut off.
- In Aged Beige, the search field is sunk into the window like the style's other fields, where it was a flat box with a soft shadow.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- In Aged Beige, the close button of Preferences rises like the style's other flat buttons when pointed at and presses in while held, where it lit up as a red disc.
- **From Rivetsoft.** The About page in Preferences now says who the app is from.

## 0.3.2

A coworker's broken PDF now takes down a helper program, not your window.

- A comic book page that unpacks to more than 64 MB is refused, not read whole into memory.
- Links and pipes inside a comic book archive are no longer followed or read as pages.
- A comic book that unpacks to more than 10 GB or 100,000 files isn't opened until you say so.
- Stop, under “Opening…”, gives up on a document that is still opening.
- Documents are read in a helper program of Reader's own, held to a memory limit. A file that breaks its reader, or keeps it more than a minute on one page, shows a short message instead, and the window stays up.

## 0.3.1

Aged Beige got easier to read, which felt important for a reader.

- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.
- In the Retro style, a long page description in Preferences wraps onto a second line instead of running off the page's title.

## 0.3.0

Opens your .cbr and .cb7 comics, in six more languages. Long PDFs stop eating your RAM for dessert.

- .cbr and .cb7 comics open now. They're read with 7-Zip, or unrar for a .cbr, and if neither is installed the message says which one to get. Before, only a .cbr that was secretly a zip opened.
- A PDF with no pages says so instead of closing Reader, and one whose page sizes can't be read opens with every page at Letter size.
- Reading a long PDF zoomed in, or at Fit Width on a sharp screen, no longer eats more and more memory: the sharp copies of pages are let go once you've scrolled past them.
- Updating Rivet Reader while it has a PDF open no longer crashes it. The installer puts the new PDFium in beside the one it has loaded and swaps it in, instead of writing over it.
- The sidebar button in the toolbar no longer stays highlighted while the sidebar is open, so it looks like the other toolbar buttons.
- On X11 without libxkbcommon-x11, the app stops at start with the command that installs it, instead of crashing.
- Ctrl+Shift+P opens Quick Actions and Ctrl+Shift+R rotates left. Before, they printed and rotated right.
- Shift+Space goes up a screen instead of down.
- **Your own keys.** Preferences' Keyboard page lists every action with its keys, and any of them can be changed: click a row and press the new keys. Reset puts one back, Reset All puts them all back, and the menus, the toolbar's tips and Quick Actions show the keys you chose.
- **F11 fills the screen**, and **F3 and Shift+F3 go to the next and previous match**, beside Enter and Shift+Enter in the find box, as in Evince and Okular.
- F1 or Ctrl+? opens the Keyboard page, and Quick Actions lists every action, Select the Page's Text and Find Next among them.
- Keys with Ctrl no longer fire when Shift is held too, and letters follow your keyboard layout.
- Preferences' headings in the Retro style show their letters again, where they showed boxes.
- **Glass** is a third style beside Modern and Retro: the window shows the desktop behind it, blurred, and Clarity, Blur, Tint and Edge adjust it for every Rivet app. Where the desktop can't blur behind windows, Glass stays mostly solid.
- **Secondary text is easier to read.** Hints, subtitles and other quieter text now reach 4.5 to 1 contrast (WCAG AA) on every surface in Modern and Retro, in light and dark. In dark mode without a desktop color scheme, the main text is brighter too.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels such as "Alpha" and "Edge" are soft round tags with no outline.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder.
- Preferences and About stay on top of the page. Notices, the link shown under the pointer and the drop highlight used to draw over them.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.
- On FreeBSD, Rivet Reader opens PDFs with the system's own PDFium (the `pdfium` package), instead of saying PDFium isn't installed.
- On FreeBSD, building Rivet Reader from source no longer downloads Linux's PDFium beside it: it uses the system's own (`pkg install pdfium`).
- When the keyboard moves to the pages, their outline sits just inside them with a card's corners, instead of a huge rounded ring in Glass.
- **Rivet Reader speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese.** It follows your system's language (`LANG`), with English for anything not translated yet. The first translations were drafted by machine and are waiting for native speakers to review them.
- **Numbers and sizes in Properties are written your language's way.**
- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.
- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.

## 0.2.0

Rivet Reader's first release, and a stable one: a reader for PDFs, comic books and pictures that
opens every file on the page you left it at. The AppImage and the archive carry PDFium, the PDF
engine it uses, so there's nothing else to install.

- **One long scroll or a page at a time.** Read a document as one scroll of pages, or a comic
  in Single Page. Zoom to the width, the whole page or anything from 10 to 800 %, and rotate a
  quarter turn at a time.
- **Your place in every file.** Each file opens again on the page, zoom, view and rotation you
  left it at.
- **Thumbnails and the outline** in the sidebar, with the page you're on and the section you're
  in marked.
- **Find** (Ctrl+F) lights up every match, and Enter goes to the next.
- **Select and copy text** from a PDF: drag over it, double-click a word or triple-click a line,
  then Ctrl+C or a right click.
- **Links** go to their page, and Alt+Left comes back. Links to websites open in the browser.
- **Dark pages** show a PDF light on dark in your desktop's colors. Colored text keeps its color,
  and pictures stay as they are.
- **Comics and pictures**: cbz, and cbr and cb7 when the computer has unrar or 7z, and single
  pictures.
- **Print** a PDF through the desktop's print dialog. When the desktop has none, Reader says so.
- **Open** shows PDFs, comics and pictures in the desktop's file picker, or in Reader's own
  when the desktop has none. Documents can also be dropped on the window.
- **Locked PDFs** ask for their password, and **Properties** (Alt+Enter) shows a document's
  details.
- **Quick Actions** (Ctrl+Shift+P): every command, every section of the outline, and any page
  number.
- **A calm toolbar**, with the page number and the zoom in a status bar along the bottom, which
  View > Status Bar turns off.
- **Preferences** (Ctrl+,): dark pages, one page at a time and the menu bar on General, and your
  accent, style and light or dark choice on Appearance, with Keyboard and About.
- **The look of the other Rivet apps**, Modern or Retro, following the style chosen in Rivet
  Shell's settings, with a Modern and a Retro icon. In Rivet Shell the menus are on the panel's
  App Menu; elsewhere they're in the toolbar's menu button, and Ctrl+M shows a menu bar.
- **Screen readers and the keyboard**: Orca reads the window's buttons, menus, check boxes and
  text fields, Tab shows a ring around the control that has the keyboard, and Shift+F10 opens
  its right-click menu. With higher contrast or less motion asked for in the desktop's settings,
  edges and secondary text get stronger and animations stop.
- If Reader crashes, the report stays on this computer and is shown once on the next start.
