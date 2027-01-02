# Changelog

## 0.5.0

- **Your comments stay put.** Rivet Long Shot keeps the comments and blank lines you write in its settings file while it's closed. Saving used to throw them out.
- **Tools for AI assistants.** An AI app can list a folder's pictures, read a picture's size and camera details, turn or flip a picture and save it, and open one for you. The new AI Tools page in Preferences has a switch for each tool, and a change asks you first. The command is `rivet-longshot mcp`.
- **One line for the AI tools in Rivetsoft's apps.** `rivet-longshot mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Preferences copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.

## 0.4.3

- The style choice in Preferences wraps onto a second row in a narrow window instead of being cut off.
- **The picture reads as its file name** to a screen reader, instead of a nameless control.
- In Aged Beige, what the pointer is on shows again: a tab's close button and the rows of pop-up lists and side panels were drawn in the window's own color under the pointer, so nothing stood out.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- In Aged Beige, the close button of Preferences rises like the style's other flat buttons when pointed at and presses in while held, where it lit up as a red disc.
- **From Rivetsoft.** The About page in Preferences now says who the app is from.

## 0.4.2

Turning a picture saves that picture, and only that picture.

- Saving a turned picture no longer writes through a link left beside it under the name of the file being saved, so a folder someone else made can't change another file of yours.

## 0.4.1

The beige frame got easier to read. Your pictures were fine.

- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.

## 0.4.0

Your pictures, framed in beige. Buttons glow when you point at them.

- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.
- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.

## 0.3.0

Looking good in six more languages, with keys of your own and a Glass style.

- **Rivet Long Shot speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese.** It follows your system's language (`LANG`), with English for anything not translated yet. The first translations were drafted by machine and are waiting for native speakers to review them.
- **Dates, numbers and sizes in the details are written your language's way.** The date a picture changed now reads "Jun 21, 2026, 9:14 AM" in US English instead of "2026-06-21 09:14".
- The bar that offers to save a turned picture is as wide as its words.
- **A FreeBSD download (alpha).** Releases now carry an x86_64 archive for FreeBSD 15 beside the Linux downloads, with the same `install.sh`.
- **The details fit.** The details panel widens to fit its longest label, so dates, sizes and lenses stay on one line, both cards line up, and the last row no longer runs off the bottom.
- The Details button in the toolbar no longer stays highlighted while the details are open, so it looks like the other toolbar buttons.
- On X11 without libxkbcommon-x11, the app stops at start with the command that installs it, instead of crashing.
- Shift+R turns the picture left. Before, it turned it right.
- **Your own keys.** Preferences' Keyboard page lists every action with its keys, and any of them can be changed: click a row and press the new keys. Reset puts one back, Reset All puts them all back, and the menus, the toolbar's tips and Quick Actions show the keys you chose.
- **Quick Actions** (Ctrl+Shift+P) runs any action by its name, and F1 or Ctrl+? opens the Keyboard page.
- The File menu has Save the Turned Picture (Ctrl+S) and Close Window (Ctrl+W), and the View menu First Picture (Home) and Last Picture (End).
- Keys with Ctrl no longer fire when Shift is held too, and letters follow your keyboard layout.
- Preferences' headings in the Retro style show their letters again, where they showed boxes.
- **Glass** is a third style beside Modern and Retro: the window shows the desktop behind it, blurred, and Clarity, Blur, Tint and Edge adjust it for every Rivet app. Where the desktop can't blur behind windows, Glass stays mostly solid.
- **Secondary text is easier to read.** Hints, subtitles and other quieter text now reach 4.5 to 1 contrast (WCAG AA) on every surface in Modern and Retro, in light and dark. In dark mode without a desktop color scheme, the main text is brighter too.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels such as "Alpha" and "Edge" are soft round tags with no outline.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder.
- Preferences and About stay on top of the picture. "Slideshow paused", notices and the drop highlight used to draw over them.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.

## 0.2.0

The first release, an alpha.

- **Rivet Long Shot, a new app**: open one picture, then arrow through the whole folder, in the
  order Rivet Files shows it. The pictures on either side are read ahead, so the next one is
  there at once. Dropping a picture or a folder on the window opens it.
- **Zoom** to fit, to 100%, or anywhere between with the wheel or a pinch, around the pointer.
  Double-click goes between fitting and 100%. Drag to move around a picture bigger than the
  window.
- **Turn and flip** a picture to look at it. Long Shot asks before saving it turned: Save
  Turned, Leave As It Was, or Cancel to stay on the picture. A JPEG keeps every pixel, since only
  the note saying which way is up changes.
- **Slideshow** (F5) fills the screen and moves on every few seconds. Animated GIF, WebP and PNG
  pictures play.
- **Details** (I) in a side panel: the picture's size and kind, and the camera, lens, exposure
  and place it was taken, when the camera wrote them down.
- **Copy** (Ctrl+C), **Open With**, **Set as Wallpaper** (with Rivet Shell running) and **Move
  to Trash**, with Undo.
- **Open** (Ctrl+O), **Open Folder…** (Ctrl+Shift+O) and **Save a Copy…** (Ctrl+Shift+S) use
  the desktop's own file picker, which lists every kind of picture Long Shot reads. With no file
  picker on the desktop, Long Shot shows one of its own.
- **Opens** PNG, JPEG, WebP, GIF, TIFF, BMP, ICO, TGA, QOI and SVG pictures, and the preview
  inside camera raw files. HEIC, AVIF and JPEG XL open with libheif's tools, ImageMagick or
  ffmpeg installed.
- **Menus** are in the menu button at the right end of the toolbar, or in a menu bar with View,
  Menu Bar (Ctrl+M). On Rivet Shell they show on the panel.
- **Preferences** (Ctrl+,) has Appearance (style, light or dark, accent and text size), Keyboard
  and About pages, like the other Rivet apps.
- **Modern or Retro**: Long Shot follows the desktop's style, chosen in Rivet Shell's settings,
  and its icon changes with it. Retro draws windows, menus, bars and the Details cards with ink
  outlines, hard shadows and 4 px corners, as on Rivet's website. Set Retro to Loud on the
  Appearance page of Rivet Shell's settings for every outline in full ink.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.
- Text fields have Cut, Copy, Paste and Select All on a right click.
