# Changelog

## 0.2.0

- **The toolbar fits a narrow window**: when the tools and Undo, Redo, Copy, Save and More
  don't fit on one row, the buttons move to a second row instead of being drawn over the
  tools. In a narrower window the tools wrap too. The picture's size at the bottom is left out
  when it would run into the line thicknesses.
- **The file picker works**: Open and Save As open the desktop's own file picker, which
  didn't open before. With no file picker on the desktop, Snip shows one of its own.
- **Modern or Retro**: Rivet Snip follows the desktop's style, chosen in Rivet Shell's settings.
  Retro draws the chosen tool and line thickness, the question asked before closing, the size shown
  while cropping and menus with square 4 px corners, quiet ink outlines and hard shadows, as on
  Rivet's website, with full ink for what you choose, press or point at. The picture sits on an ink
  edge with a hard shadow. For full ink everywhere, set Retro to Loud on the Appearance page of
  Rivet Shell's settings.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.

## 0.1.1

- An idle window follows desktop color changes right away.

## 0.1.0

- **Rivet Snip, a new app**: clip and mark up a screenshot, then copy or save it. Crop, draw
  arrows, lines, boxes, ovals and freehand, highlight, type text, place numbered steps, and
  blur what shouldn't be read.
- A compositor can hand it the picture it took (`rivet-snip FILE --replace`, or a PNG on
  standard input). On any other desktop `rivet-snip capture` takes the picture itself.
- Marks can be moved, recolored and removed after they are drawn, with Undo and Redo.
