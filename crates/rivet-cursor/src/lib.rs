//! The pointer's pictures, with no interface. Softcore draws the pointer with them and Rivet
//! Shell's Cursor picker shows them (docs/cursors.md).
//!
//! A theme is one of three kinds:
//! - **Rivet's own**, one for each style (Modern, Retro, Glass, Aged Beige), drawn here as SVG ([draw]), so
//!   it's sharp at every size and every display scale.
//! - **A plugin's**: a folder of SVG files and a `cursors.conf`, added by a plugin's
//!   `cursor.ID=softcore|Name|FOLDER` line ([folder]).
//! - **The system's**: an Xcursor theme in an `icons` folder ([system]).
//!
//! What Softcore's `cursor_theme=` says is a [Choice]: empty matches the style, so choosing
//! Retro in Rivet Shell's Appearance page brings Retro's cursors too.

#![forbid(unsafe_code)]

pub mod draw;
pub mod export;
pub mod folder;
pub mod preview;
pub mod system;

use std::path::PathBuf;

pub use draw::Look;

/// Names that are another cursor's picture: CSS's one-way resize cursors are its two-way ones,
/// and X's old names are the CSS names they stand for.
pub const ALIASES: &[(&str, &str)] = &[
    ("e-resize", "ew-resize"),
    ("w-resize", "ew-resize"),
    ("n-resize", "ns-resize"),
    ("s-resize", "ns-resize"),
    ("ne-resize", "nesw-resize"),
    ("sw-resize", "nesw-resize"),
    ("nw-resize", "nwse-resize"),
    ("se-resize", "nwse-resize"),
    ("all-scroll", "move"),
    ("all-resize", "move"),
    ("dnd-ask", "help"),
    ("left_ptr", "default"),
    ("arrow", "default"),
    ("top_left_arrow", "default"),
    ("left_arrow", "default"),
    ("hand1", "pointer"),
    ("hand2", "pointer"),
    ("hand", "pointer"),
    ("pointing_hand", "pointer"),
    ("xterm", "text"),
    ("ibeam", "text"),
    ("watch", "wait"),
    ("left_ptr_watch", "progress"),
    ("half-busy", "progress"),
    ("cross", "crosshair"),
    ("tcross", "crosshair"),
    ("question_arrow", "help"),
    ("whats_this", "help"),
    ("openhand", "grab"),
    ("closedhand", "grabbing"),
    ("fleur", "move"),
    ("size_all", "move"),
    ("crossed_circle", "not-allowed"),
    ("forbidden", "not-allowed"),
    ("circle", "no-drop"),
    ("plus", "cell"),
    ("link", "alias"),
    ("h_double_arrow", "ew-resize"),
    ("sb_h_double_arrow", "ew-resize"),
    ("size_hor", "ew-resize"),
    ("left_side", "ew-resize"),
    ("right_side", "ew-resize"),
    ("v_double_arrow", "ns-resize"),
    ("sb_v_double_arrow", "ns-resize"),
    ("size_ver", "ns-resize"),
    ("top_side", "ns-resize"),
    ("bottom_side", "ns-resize"),
    ("fd_double_arrow", "nesw-resize"),
    ("size_bdiag", "nesw-resize"),
    ("top_right_corner", "nesw-resize"),
    ("bottom_left_corner", "nesw-resize"),
    ("bd_double_arrow", "nwse-resize"),
    ("size_fdiag", "nwse-resize"),
    ("top_left_corner", "nwse-resize"),
    ("bottom_right_corner", "nwse-resize"),
    ("split_h", "col-resize"),
    ("split_v", "row-resize"),
    ("dnd-copy", "copy"),
    ("dnd-link", "alias"),
    ("dnd-none", "no-drop"),
    ("dnd-no-drop", "no-drop"),
];

/// The name a cursor is drawn under: itself, or the one it's an alias of.
pub fn canonical(name: &str) -> &str {
    ALIASES.iter().find(|(a, _)| *a == name).map_or(name, |(_, to)| to)
}

/// A cursor's picture, premultiplied 32-bit ARGB in little-endian order (B, G, R, A in memory),
/// as Xcursor files hold it and as the display's cursor plane takes it.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    /// The hot spot, in its pixels.
    pub hot: (u32, u32),
    /// Its pixels to a logical pixel: 2 for a picture drawn for a display at twice the scale,
    /// 1.5 for one at one and a half.
    pub scale: f64,
}

impl Image {
    /// Its size in logical pixels, which the compositor draws it at: on a display at its scale,
    /// one of its pixels to one of the display's.
    pub fn logical(&self) -> (i32, i32) {
        ((self.width as f64 / self.scale).round() as i32, (self.height as f64 / self.scale).round() as i32)
    }
}

/// A cursor's frames, each shown \`delay_ms\` (one frame and 0 for a still cursor).
#[derive(Clone, Debug, PartialEq)]
pub struct Cursor {
    pub frames: Vec<Image>,
    pub delay_ms: u32,
}

/// The accent an installed theme is drawn in (Retro's shadow, the busy ring), since it can't
/// follow the desktop's: Rivet Shell's default orange, as Softcore's is.
pub const DEFAULT_ACCENT: [u8; 3] = [0xe6, 0x61, 0x00];

/// The id of Rivet's own theme for a style: `rivet-modern`, `rivet-retro`, `rivet-glass`, `rivet-beige`.
pub fn rivet_id(look: Look) -> String {
    format!("rivet-{}", look.name())
}

/// The name of Rivet's own theme for a style: `Rivet Modern`, `Rivet Retro`, `Rivet Glass`, `Rivet Beige`.
pub fn rivet_name(look: Look) -> String {
    format!("Rivet {}", title(look.name()))
}

/// What Softcore's `cursor_theme=` says.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Choice {
    /// Empty: Rivet's theme for the desktop's style.
    #[default]
    Style,
    /// `system`: the desktop's Xcursor theme (XCURSOR_THEME).
    System,
    /// A theme's id: Rivet's (`rivet-retro`), a plugin's (`PLUGIN/ID`) or an Xcursor theme's name.
    Theme(String),
}

impl Choice {
    pub fn parse(v: &str) -> Choice {
        match v.trim() {
            "" => Choice::Style,
            "system" => Choice::System,
            id => Choice::Theme(id.to_string()),
        }
    }

    /// Its value in Softcore's settings.
    pub fn value(&self) -> &str {
        match self {
            Choice::Style => "",
            Choice::System => "system",
            Choice::Theme(id) => id,
        }
    }
}

/// Where a theme comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Rivet(Look),
    /// From a plugin, by the plugin's name.
    Plugin(String),
    System,
}

/// A theme that can be chosen.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// What `cursor_theme=` holds to choose it.
    pub id: String,
    pub name: String,
    pub kind: Kind,
}

/// Every theme that can be chosen: Rivet's own, then the plugins', then the system's.
pub fn installed() -> Vec<Entry> {
    let mut out: Vec<Entry> = Look::ALL.into_iter().map(|l| Entry { id: rivet_id(l), name: rivet_name(l), kind: Kind::Rivet(l) }).collect();
    out.extend(folder::plugins().into_iter().map(|p| Entry { id: p.id, name: p.name, kind: Kind::Plugin(p.plugin) }));
    out.extend(system::themes().into_iter().map(|(id, name)| Entry { id, name, kind: Kind::System }));
    out
}

fn title(w: &str) -> String {
    let mut c = w.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

enum Inner {
    Rivet(draw::Skin),
    Folder(folder::Folder),
    System(xcursor::CursorTheme),
}

/// An open theme, ready to draw cursors at any size.
pub struct Theme {
    inner: Inner,
}

impl Theme {
    /// Rivet's own theme for a style. `accent` is the desktop's accent color, which Retro's
    /// hard shadow and the busy ring's turning part are drawn in.
    pub fn rivet(look: Look, accent: [u8; 3]) -> Theme {
        Theme { inner: Inner::Rivet(look.skin(accent)) }
    }

    /// The desktop's Xcursor theme (XCURSOR_THEME, else `default`).
    pub fn system() -> Theme {
        let name = std::env::var("XCURSOR_THEME").ok().filter(|n| !n.is_empty()).unwrap_or_else(|| "default".into());
        Theme { inner: Inner::System(xcursor::CursorTheme::load(&name)) }
    }

    /// The theme an id names, if it's there: Rivet's, a plugin's or an Xcursor theme.
    pub fn open(id: &str, accent: [u8; 3]) -> Option<Theme> {
        if let Some(l) = id.strip_prefix("rivet-").and_then(Look::parse) {
            return Some(Theme::rivet(l, accent));
        }
        if id.contains('/') {
            return folder::plugins().into_iter().find(|p| p.id == id).and_then(|p| folder::Folder::open(&p.dir)).map(|f| Theme { inner: Inner::Folder(f) });
        }
        system::exists(id).then(|| Theme { inner: Inner::System(xcursor::CursorTheme::load(id)) })
    }

    /// The theme a choice comes to, for a desktop in this style. One that isn't there is
    /// [Theme::fallback]'s.
    pub fn choose(choice: &Choice, style: Look, accent: [u8; 3]) -> Theme {
        match choice {
            Choice::Style => Theme::rivet(style, accent),
            Choice::System => Theme::system(),
            Choice::Theme(id) => Theme::open(id, accent).unwrap_or_else(|| Theme::fallback(id, style, accent)),
        }
    }

    /// What stands in for a theme that isn't there: the style's own for a plugin's theme that
    /// went, and the desktop's Xcursor theme for an Xcursor theme's name that isn't installed.
    pub fn fallback(id: &str, style: Look, accent: [u8; 3]) -> Theme {
        if id.contains('/') || id.starts_with("rivet-") { Theme::rivet(style, accent) } else { Theme::system() }
    }

    /// The cursors it draws itself, by name. None for an Xcursor theme.
    pub fn names(&self) -> Option<Vec<String>> {
        match &self.inner {
            Inner::Rivet(_) => Some(draw::NAMES.iter().map(|n| n.to_string()).collect()),
            Inner::Folder(f) => Some(f.names().into_iter().map(String::from).collect()),
            Inner::System(_) => None,
        }
    }

    /// A cursor it draws itself, as SVGs: its frames, its hot spot in their units and the
    /// milliseconds a frame shows. None for an Xcursor theme.
    pub fn svgs(&self, name: &str) -> Option<(Vec<String>, (f32, f32), u32)> {
        match &self.inner {
            Inner::Rivet(skin) => draw::frames(name, skin),
            Inner::Folder(f) => f.frames(name),
            Inner::System(_) => None,
        }
    }

    /// Whether it's drawn in whole pixels, as pixel art is.
    pub fn crisp(&self) -> bool {
        match &self.inner {
            Inner::Rivet(skin) => skin.crisp,
            Inner::Folder(f) => f.crisp,
            Inner::System(_) => false,
        }
    }

    /// A cursor's first frame: [Theme::cursor]'s.
    pub fn image(&self, name: &str, also: &[&str], size: u32, scale: f64) -> Option<Image> {
        self.cursor(name, also, size, scale)?.frames.into_iter().next()
    }

    /// A cursor by its name, else the first of `also` it has, drawn `size` logical pixels
    /// big for a display at `scale`, fractional scales included. None when the theme has none
    /// of them.
    pub fn cursor(&self, name: &str, also: &[&str], size: u32, scale: f64) -> Option<Cursor> {
        let size = size.clamp(8, 256);
        let scale = if scale.is_finite() { scale.clamp(1.0, 4.0) } else { 1.0 };
        let px = (size as f64 * scale).round() as u32;
        let mut names: Vec<&str> = std::iter::once(name).chain(also.iter().copied()).collect();
        for n in names.clone() {
            let c = canonical(n);
            if !names.contains(&c) {
                names.push(c);
            }
        }
        match &self.inner {
            Inner::Rivet(skin) => names.iter().find_map(|n| draw::frames(n, skin)).and_then(|(svgs, hot, delay_ms)| drawn(&svgs, hot, delay_ms, px, scale, skin.crisp)),
            Inner::Folder(f) => names.iter().find_map(|n| f.frames(n)).and_then(|(svgs, hot, delay_ms)| drawn(&svgs, hot, delay_ms, px, scale, f.crisp)),
            Inner::System(t) => names.iter().find_map(|n| system::cursor(t, n, size, scale)),
        }
    }
}

fn drawn(svgs: &[String], hot: (f32, f32), delay_ms: u32, px: u32, scale: f64, crisp: bool) -> Option<Cursor> {
    let frames: Vec<Image> = svgs.iter().map(|svg| render(svg, hot, px, crisp).map(|i| Image { scale, ..i })).collect::<Option<_>>()?;
    (!frames.is_empty()).then_some(Cursor { delay_ms: if frames.len() > 1 { delay_ms.max(16) } else { 0 }, frames })
}

/// An SVG drawn `px` pixels on a side. Its own width and height are the cursor's square, and
/// `hot` is in those units. A crisp one is drawn in whole pixels: at a size past 24 pixels, it's
/// drawn smaller and each pixel made a block, as pixel art is scaled.
pub fn render(svg: &str, hot: (f32, f32), px: u32, crisp: bool) -> Option<Image> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).ok()?;
    let side = tree.size().width().max(tree.size().height());
    let block = if crisp { (px / 24).max(1) } else { 1 };
    let drawn = (px / block).max(1);
    let k = drawn as f32 / side;
    let mut pixmap = tiny_skia::Pixmap::new(drawn, drawn)?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(k, k), &mut pixmap.as_mut());
    let out = drawn * block;
    let mut pixels = vec![0u8; (out * out * 4) as usize];
    let src = pixmap.data();
    for y in 0..out {
        for x in 0..out {
            let s = (((y / block) * drawn + x / block) * 4) as usize;
            let d = ((y * out + x) * 4) as usize;
            // tiny-skia's premultiplied RGBA to BGRA.
            pixels[d..d + 4].copy_from_slice(&[src[s + 2], src[s + 1], src[s], src[s + 3]]);
        }
    }
    let at = |v: f32| (((v * k).floor().max(0.0) as u32) * block + block / 2).min(out - 1);
    // A crisp one drawn in blocks may come out a pixel or two short of `px`: it's then that
    // much smaller, never stretched. The caller sets the scale it was drawn for.
    Some(Image { width: out, height: out, pixels, hot: (at(hot.0), at(hot.1)), scale: 1.0 })
}

/// The folders cursor themes are in, in Xcursor's order: XCURSOR_PATH when it's set, else
/// `~/.local/share/icons`, `~/.icons`, each of XDG_DATA_DIRS' `icons` (`/usr/local/share` and
/// `/usr/share` when it isn't set), the host's in a Flatpak, and `/usr/share/pixmaps`.
pub fn icon_dirs() -> Vec<PathBuf> {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let host: Vec<PathBuf> = rivet_xdg::places::host_data_dirs();
    search_path(env("XCURSOR_PATH").as_deref(), env("XDG_DATA_DIRS").as_deref(), &rivet_xdg::places::data_home(), &rivet_xdg::places::home(), &host)
}

fn search_path(xcursor_path: Option<&str>, data_dirs: Option<&str>, data_home: &std::path::Path, home: &std::path::Path, host: &[PathBuf]) -> Vec<PathBuf> {
    let mut d: Vec<PathBuf> = match xcursor_path {
        Some(p) => p.split(':').filter(|s| !s.is_empty()).map(|s| s.strip_prefix("~/").map_or_else(|| PathBuf::from(s), |rest| home.join(rest))).collect(),
        None => {
            let mut d = vec![data_home.join("icons"), home.join(".icons")];
            d.extend(data_dirs.unwrap_or("/usr/local/share:/usr/share").split(':').filter(|s| !s.is_empty()).map(|s| PathBuf::from(s).join("icons")));
            d.extend(host.iter().map(|p| p.join("icons")));
            d.push(PathBuf::from("/usr/share/pixmaps"));
            d
        }
    };
    let mut seen = Vec::new();
    d.retain(|p| {
        let new = !seen.contains(p);
        seen.push(p.clone());
        new
    });
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    const CSS: &[&str] = &[
        "default",
        "context-menu",
        "help",
        "pointer",
        "progress",
        "wait",
        "cell",
        "crosshair",
        "text",
        "vertical-text",
        "alias",
        "copy",
        "move",
        "no-drop",
        "not-allowed",
        "grab",
        "grabbing",
        "e-resize",
        "n-resize",
        "ne-resize",
        "nw-resize",
        "s-resize",
        "se-resize",
        "sw-resize",
        "w-resize",
        "ew-resize",
        "ns-resize",
        "nesw-resize",
        "nwse-resize",
        "col-resize",
        "row-resize",
        "all-scroll",
        "zoom-in",
        "zoom-out",
        "dnd-ask",
        "all-resize",
    ];

    #[test]
    fn every_css_cursor_in_every_look() {
        for look in Look::ALL {
            let t = Theme::rivet(look, [0xe0, 0x5a, 0x2b]);
            for name in CSS {
                let img = t.image(name, &[], 24, 1.0).unwrap_or_else(|| panic!("{look:?} {name}"));
                assert_eq!((img.width, img.height, img.scale), (24, 24, 1.0));
                assert!(img.pixels.chunks(4).any(|p| p[3] > 200), "{look:?} {name} is empty");
            }
        }
    }

    #[test]
    fn sharp_at_every_scale() {
        let t = Theme::rivet(Look::Modern, [0, 0, 0]);
        let one = t.image("default", &[], 24, 1.0).unwrap();
        let two = t.image("left_ptr", &[], 24, 2.0).unwrap();
        assert_eq!((two.width, two.scale), (48, 2.0));
        // At one and a half, drawn at 36 pixels, one to each of the display's: 24 logical.
        let half = t.image("default", &[], 24, 1.5).unwrap();
        assert_eq!((half.width, half.logical()), (36, (24, 24)));
        // The arrow's tip, at the same place at both scales.
        assert_eq!((one.hot.0 * 2, one.hot.1 * 2), (two.hot.0 & !1, two.hot.1 & !1));
    }

    #[test]
    fn retro_is_whole_blocks() {
        let t = Theme::rivet(Look::Retro, [0xe0, 0x5a, 0x2b]);
        let img = t.image("default", &[], 24, 2.0).unwrap();
        assert_eq!(img.width, 48);
        // Drawn at 24 and doubled: every pixel matches its neighbor in its block.
        for y in (0..48).step_by(2) {
            for x in (0..48).step_by(2) {
                let at = |x: u32, y: u32| &img.pixels[((y * 48 + x) * 4) as usize..((y * 48 + x) * 4 + 4) as usize];
                assert_eq!(at(x, y), at(x + 1, y + 1));
            }
        }
    }

    #[test]
    fn the_busy_ring_turns() {
        let t = Theme::rivet(Look::Modern, [0xe0, 0x5a, 0x2b]);
        let busy = t.cursor("wait", &[], 24, 1.0).unwrap();
        assert_eq!((busy.frames.len() as u32, busy.delay_ms), (draw::TURN_FRAMES, draw::TURN_DELAY_MS));
        assert_ne!(busy.frames[0].pixels, busy.frames[3].pixels);
        let still = t.cursor("default", &[], 24, 1.0).unwrap();
        assert_eq!((still.frames.len(), still.delay_ms), (1, 0));
    }

    #[test]
    fn choices() {
        assert_eq!(Choice::parse(""), Choice::Style);
        assert_eq!(Choice::parse("system"), Choice::System);
        assert_eq!(Choice::parse(" rivet-retro "), Choice::Theme("rivet-retro".into()));
        assert_eq!(Choice::parse("rivet-retro").value(), "rivet-retro");
        assert!(Theme::open("rivet-glass", [0; 3]).is_some());
        assert!(Theme::open("no-such-plugin/theme", [0; 3]).is_none());
        // A theme that isn't there: a plugin's goes back to the style's, an Xcursor theme's
        // name to the desktop's Xcursor theme.
        assert!(matches!(Theme::choose(&Choice::Theme("no-such-plugin/theme".into()), Look::Retro, [0; 3]).inner, Inner::Rivet(_)));
        assert!(matches!(Theme::choose(&Choice::Theme("No-Such-Xcursor-Theme".into()), Look::Retro, [0; 3]).inner, Inner::System(_)));
        assert_eq!(canonical("hand2"), "pointer");
        assert_eq!(canonical("se-resize"), "nwse-resize");
        assert_eq!(canonical("default"), "default");
    }

    #[test]
    fn looks_where_xcursor_looks() {
        let (data, home) = (std::path::Path::new("/h/.local/share"), std::path::Path::new("/h"));
        let p = |v: &[&str]| v.iter().map(PathBuf::from).collect::<Vec<_>>();
        assert_eq!(search_path(None, None, data, home, &[]), p(&["/h/.local/share/icons", "/h/.icons", "/usr/local/share/icons", "/usr/share/icons", "/usr/share/pixmaps"]));
        assert_eq!(search_path(None, Some("/nix/share:/usr/share:"), data, home, &[PathBuf::from("/run/host/usr/share")]), p(&["/h/.local/share/icons", "/h/.icons", "/nix/share/icons", "/usr/share/icons", "/run/host/usr/share/icons", "/usr/share/pixmaps"]));
        assert_eq!(search_path(Some("~/cursors:/opt/icons:/opt/icons"), Some("/x"), data, home, &[]), p(&["/h/cursors", "/opt/icons"]));
    }

    #[test]
    fn every_alias_is_drawn() {
        for (_, to) in ALIASES {
            assert!(draw::NAMES.contains(to), "{to}");
        }
    }
}
