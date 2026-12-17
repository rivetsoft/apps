# Desktop styles exploration: Pixel, Mono and Blueprint

APPS-322, branch styles/explore on rivetsoft/apps (pushed, no PR). Exploration only: nothing here is meant to merge as it stands.

## What was built

The three styles are wired into the code the desktop already uses, the same way Glass is. The renders come from those code paths, drawn headless by the apps' own screenshot hooks. None of it is a mock-up.

- **rivet-look**: Style::Pixel, Style::Mono and Style::Blueprint, listed in Style::ALL and the styles file. Each one is its own module like glass.rs (pixel.rs, mono.rs, blueprint.rs), with an adjustments line in ~/.config/rivet/look (pixel=size=2;dither=on;font=on, mono=accent=on, blueprint=grid=on;dims=on). For checks, RIVET_PIXEL, RIVET_MONO and RIVET_BLUEPRINT override the file. theme::apply takes each style's tokens. The radius scale picks up a style shape (square for Pixel, small for Blueprint). style::heading_font, style::outlined, style::adjustments and style::summary are the hooks apps call. Every app's Style card shows the new choices and their adjustments.
- **Pixel font**: Pixelify Sans, bundled (79 KB, crates/rivet-look/fonts/), registered in all three of rivet-look's set_fonts paths.
- **rivet-kit**: headless renders and rivet_kit::app::run windows paint Blueprint's "sheet" (paper plus grid) under the frame.
- **Rivet Shell**: ui::surface_open draws each style's surface whole: Pixel with stepped corners and a dithered shadow, Mono flat with a 1px line, Blueprint with the grid, a hairline and registration marks. edge_of gives each style its edge. The clock and quick-settings headings use heading_font. The launcher gets a Blueprint dimension line. Roles (the Shell's accent, secondary and tertiary) follow Mono and Blueprint. Settings → Appearance shows each style's line and adjustments.
- **Small knock-ons**: app_icon, rivet-lockscreen's layouts and the Shell's lock-layout picker had exhaustive matches on Style and needed the new variants.
- **Checks**: unit tests for each adjustments line. Mono's grays must keep text at 7:1, secondary text at 4.5:1 and edges at 3:1 on every surface. Blueprint's text must read over the grid's strongest line. `cargo run -p rivet-look --example style_contrast` prints the table below.

Diff: about 1,250 lines added across 25 files, most of them the three new modules, this write-up and the contrast example.

## Renders

All renders are in ~/.capy/work/styles/renders/ (raw shots in ../raw/). Scripts are in ../bin/: shot.sh draws one shot, all.sh draws all 70, compose.py builds the desktops and boards.

- board-STYLE.png: one style in dark and light. Rows: Shell quick settings with notifications and widgets over Dusk, the launcher over a plain wallpaper, Files and Notes over Dusk, and Settings → Appearance with the style chosen.
- compare-VIEW-THEME.png: all five side by side (Modern, Pixel, Mono with the accent, Mono gray, Blueprint), for quick, launcher, desk and settings.
- desk-STYLE-THEME-WALL.png: Files and Notes over Dusk or the plain wallpaper.
- Every shot uses the Rivet scheme (the website's pink) as the desktop palette, as the existing screenshots do. The launcher lists only Rivet's own apps.

## Contrast (WCAG ratios, Rivet scheme)

"Text" and "Secondary" are the worst case over chrome, content, pop-ups and rows. For Blueprint, the worst case also includes the grid's strongest line under the text.

| Style | Theme | Text | Secondary | Control edge | Pop-up edge | Chosen text on fill | Accent on chrome |
|---|---|---|---|---|---|---|---|
| Modern | dark | 10.3 | 4.2 | 1.3 | 1.8 | 4.3 | 3.8 |
| Modern | light | 13.3 | 4.8 | (egui default) | 1.2 | 4.3 | 3.5 |
| Pixel | dark | 10.3 | 4.2 | 3.3 | 4.1 | 4.3 | 3.8 |
| Pixel | light | 13.3 | 4.8 | 3.0 | 4.1 | 4.3 | 3.5 |
| Mono, accent on | dark | 13.9 | 7.8 | 3.9 | 3.9 | 4.9 | 4.0 |
| Mono, accent on | light | 17.4 | 7.8 | 3.5 | 3.5 | 4.9 | 3.7 |
| Mono, accent off | dark | 13.9 | 7.8 | 3.9 | 3.9 | 15.9 | 15.2 |
| Mono, accent off | light | 17.4 | 7.8 | 3.5 | 3.5 | 19.8 | 17.4 |
| Blueprint | dark | 7.3 | 4.9 | 4.2 | 6.0 | 9.9 | 7.9 |
| Blueprint | light | 10.2 | 5.1 | 4.0 | 3.6 | 5.7 | 5.0 |

- **Mono** is the only style that is AAA for all text (7:1) and keeps every edge at 3:1. With the accent off, what's chosen is drawn inverted, at 16:1 to 20:1.
- **Pixel** keeps Modern's colors, so its text numbers match Modern's. Its thicker edges lift controls from 1.3:1 to 3:1 and up.
- **Blueprint** passes AA everywhere, grid included. It needed two adjustments to get there: brighter secondary text in dark, and stronger control lines in light.
- Modern's dark secondary text (4.2) is just under AA. That's outside this brief, but worth a ticket.

## The honest cost

### Pixel (full style)

**What rivet-look needs**

- Already here: a radius scale that goes square, no edge smoothing anywhere (egui's feathering off), hard shadows, 2-unit edges, pixel-font headings, and a Pixel-size adjustment from 2 to 4 points.
- Not done, and needed for real:
  - Stepped corners only appear where Rivet paints the shape itself: Shell surfaces and theme::paint_selected tiles. egui's own windows, menus, buttons and fields are plain squares, because egui can only round corners, not step them. Stepping them means a custom frame in rivet-look's windows module and a menu/button style provider, about the size of the Fields provider in theme.rs, per widget kind.
  - Dithered shadows are drawn only on Shell surfaces. egui's Shadow can't dither, so in-app windows get a solid hard shadow.
  - An icon decision. Pixel uses the Retro app icons for now. Symbolic icons stay smooth vectors, which clashes. A pixel icon set is the most expensive item of all.

**What each app needs**

- Headings have to go through style::heading_font. Today they mostly don't:
  - Notes' note title uses the editor font.
  - The Shell's Settings page titles use the Shell's own font.
  - Files has almost no headings.
- So in apps, Pixel currently reads as "Modern, squared off". Most of the pixel character shows only in the Shell (clock, quick-settings headings, stepped surfaces and dithered shadows).
- Each app: roughly a day of heading and custom-surface adoption.

**What breaks**

- With smoothing off, every circle and curve is jagged: switch knobs, radio buttons, slider handles and the Shell's avatar. That fits the style, but it needs checking app by app.
- Text is unaffected.

**Font**

- Pixelify Sans is under the SIL Open Font License 1.1 with no Reserved Font Name (checked in the license text). Bundling and embedding are allowed.
- Every package that ships it (AppImage, Flatpak, AUR, the source tarball) has to include the OFL text. It's already beside the font in the crate.
- Pixel fonts read poorly below about 16 px: the 12.5 px quick-settings headings are busy. The heading sizes snap to a multiple of 4.
- The other route in the brief (headings drawn from the mascot's pixel grid) would be a hand-made bitmap font: more work, and Aaron's rule keeps the mascot out of the screens.

**Fits Glass-style adjustments?** Yes: Pixel size, Dithered shadows and Pixel font for headings are working switches on the Appearance page (rendered).

### Mono (surface style)

**What rivet-look needs**

- Done: fixed grays for dark and light, no shadows, egui animation off, and an accent switch. With the accent off, errors and warnings turn to text color and what's chosen is drawn inverted.
- The desktop palette (matugen or a scheme) is left out on purpose.

**What the Shell needs**

- Its Roles had to be overridden (done), because they read the accent, secondary and tertiary from its own settings.
- Not done:
  - Turn off the Shell's own motion (popup slides, OSD fades, wallpaper transitions). Mono could simply imply a11y::reduced_motion().
  - Turn off its blur request in Mono.

**What breaks**

- **Raw colors**: Notes' folder and note icons stay pink, because they read the palette accent directly. So do Files' built-in folder and file icons, which take the desktop palette's colors (left out of the theme, but still read by the icons), and the same goes for app icons, the dock and media covers.
  - With the accent off, that's the most visible gap. Fixing it is a sweep of raw Color32 use per app: rough counts of literal colors are Shell 44, Files 15, Notes 9 and rivet-look 95. Not all of them are wrong.
- **Color-only meaning**: anything that relies on color alone stops working with the accent off: Edit's git status colors, Calendar's calendar colors, Files' tags. Those need a shape or a word as well, which is good accessibility practice anyway.

**Accessibility and low power**

- Best contrast of the five (table above).
- No blur and no shadow meshes. With motion off, it's the cheapest style to draw.
- For e-ink, a third adjustment could drop the in-between grays (pure black and white).
- It overlaps with High contrast. Mono could become the look High contrast picks.

**Fits Glass-style adjustments?** Yes: the accent switch is working and rendered both ways (boards mono and monogray). The accent survives nicely as the only color on screen, and fully gray works too.

### Blueprint (surface plus type)

**What rivet-look needs**

- Done: fixed inks (navy with cyan in dark, blue ink on white paper in light), small corners, no shadows, monospace headings and small text, a grid painter, registration marks and a dimension-line painter, plus Grid and Dimension lines adjustments.
- Its own accent replaces the person's accent and palette. That's a product decision: Blueprint is a scheme as much as a style.

**rivet-kit**

- The grid shows through panels only where something paints the sheet behind them: headless shots and rivet_kit::app::run windows.
- Files and Notes open their real windows with their own eframe setup, not app::run. So in the real apps, panels stay solid with no grid. Showing it means moving them, and every other app, onto app::run or wrapping each one.

**What breaks**

- Files' file area and Notes' editor paint their own opaque fills, so there's no grid there. That's arguably right for reading.
- Notes' icons and Files' built-in icons stay pink, because they read the desktop palette themselves. The Shell's panel text is still the interface font: only the clock and section headings are monospace, and more labels need heading_font.

**Fits Glass-style adjustments?** Yes: Grid and Dimension lines (rendered). Dimension lines are used once, on the launcher, as briefed ("sparingly").

## Recommendation

1. **Build Mono first.**
   - Smallest cost: one rivet-look module, the Shell's Roles, motion and blur, and a raw-color sweep that also improves Modern.
   - Real value beyond looks: accessibility (AAA text), low-power hardware, e-ink, and a calmer desktop.
   - Ship the accent switch on by default.
   - About 2 to 3 PRs, Glass-sized or smaller.
2. **Build Pixel second, in stages.**
   - It's the one with brand pull: the mascot's pixel art, rivetfetch, the website.
   - Stage 1: rivet-look plus the Shell, as on this branch, plus stepped frames for egui windows and menus.
   - Stage 2: heading adoption across the apps.
   - Leave a pixel icon set until the style proves itself.
   - Largest cost of the three.
3. **Don't build Blueprint as a style.** It renders well and passes contrast, but most of it is a color scheme plus a grid. As a style it fights the person's own colors and needs a per-app window change to show the grid at all. Offer the navy/cyan scheme as a palette in rivet-look's schemes list, and maybe keep the grid as a Retro or Modern wallpaper.
