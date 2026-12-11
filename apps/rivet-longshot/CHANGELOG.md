# Changelog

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
