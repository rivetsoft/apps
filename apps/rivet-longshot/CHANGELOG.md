# Changelog

## Unreleased

- In the Retro style, outlines are a stronger version of the text color, tinted by your colors, instead of gray: bright in dark mode and deep in light mode.
- In the Retro style, the quick panel, in-app windows and menus have square 4 px corners and ink outlines, like the rest of the desktop.
- **The file picker works**: Open shows every kind of picture Long Shot reads (GIF, TIFF, BMP,
  AVIF, HEIC, camera raw and more) in the desktop's own file picker, which didn't open before.
  New: **Open Folder…** (Ctrl+Shift+O) and **Save a Copy…** (Ctrl+Shift+S). With no file picker
  on the desktop, Long Shot shows one of its own.
- **Modern or Retro**: Long Shot follows the desktop's style, chosen in Rivet Shell's settings. Retro draws windows, menus and controls with ink outlines and hard shadows, as on Rivet's
  website, with 4 px corners on buttons and selected items in solid colors outlined in ink.
- **Retro's bars and details**: in the Retro style, the picture's area, the bars about turning and undoing, the arrows at the sides and the Details cards are solid, with square 4 px corners, ink outlines and hard shadows, like the rest of the desktop. The Details headings are tags, and the strip marks the picture shown with a hard shadow.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.
- **Rivet Long Shot, a new app**: open a picture and step through the rest of its folder with the
  arrow keys, in the order Rivet Files shows them. The pictures on either side are read ahead,
  so the next one is there at once.
- **Zoom** to fit, to 100%, or anywhere between with the wheel or a pinch; double-click goes
  between fitting and 100%. Drag to move around a picture bigger than the window.
- **Turn and flip** a picture to look at it. Rivet Long Shot asks before saving it turned; a JPEG
  keeps every pixel, since only the note saying which way is up changes.
- **Slideshow** fills the screen and moves on every few seconds. Animated GIF, WebP and PNG
  pictures play.
- **Details** in a side panel: the picture's size and kind, and the camera, lens, exposure and
  place it was taken, when the camera wrote them down.
- **Copy**, **Open With**, **Set as Wallpaper** (with Rivet Shell running) and **Move to
  Trash**, with Undo.
- Opens PNG, JPEG, WebP, GIF, TIFF, BMP, ICO, TGA, QOI and SVG pictures, and the preview inside
  camera raw files. HEIC, AVIF and JPEG XL open with libheif's tools, ImageMagick or ffmpeg
  installed.
