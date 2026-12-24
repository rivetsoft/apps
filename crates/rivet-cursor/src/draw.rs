//! Rivet's own cursors, one set of shapes worn four ways. Each cursor is drawn on a square of
//! 24 units as layers (an arrow, then a badge over it); a layer is a body, the shapes whose
//! outline is drawn around all of them at once, and details drawn on top. A [Skin] says how a
//! body is outlined, filled and shadowed: Modern is dark with a white edge and a soft shadow,
//! Retro is paper with a hard ink line and a hard shadow in the accent, drawn in whole pixels,
//! Glass is a see-through white with a light edge and a wide soft shadow, and Aged Beige is a
//! warm white with a plain black line and no shadow, in whole pixels, waiting on an hourglass.

use std::fmt::Write;

/// Units on a side of the square every built-in cursor is drawn on.
pub const UNITS: f32 = 24.0;

/// One of Rivet's four looks, which each have their cursors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Look {
    #[default]
    Modern,
    Retro,
    Glass,
    Beige,
}

impl Look {
    pub const ALL: [Look; 4] = [Look::Modern, Look::Retro, Look::Glass, Look::Beige];

    /// Its word in Rivet's look file (`style=`), which is also its theme's id after `rivet-`.
    pub fn name(self) -> &'static str {
        match self {
            Look::Modern => "modern",
            Look::Retro => "retro",
            Look::Glass => "glass",
            Look::Beige => "beige",
        }
    }

    pub fn parse(v: &str) -> Option<Look> {
        Look::ALL.into_iter().find(|l| l.name().eq_ignore_ascii_case(v.trim()))
    }

    pub fn skin(self, accent: [u8; 3]) -> Skin {
        let hex = |c: [u8; 3]| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
        match self {
            Look::Modern => Skin {
                edges: vec![("#000000".into(), 0.35, 1.75), ("#ffffff".into(), 1.0, 1.3)],
                fill: "#1d1d21".into(),
                fill_opacity: 1.0,
                gradient: None,
                detail: "#ffffff".into(),
                mark: hex(accent),
                shadow: Some(Shadow { dx: 0.0, dy: 0.8, blur: 0.9, color: "#000000".into(), opacity: 0.4 }),
                round: true,
                crisp: false,
                hourglass: false,
            },
            Look::Retro => Skin {
                edges: vec![("#24121b".into(), 1.0, 1.5)],
                fill: "#fff8ea".into(),
                fill_opacity: 1.0,
                gradient: None,
                detail: "#24121b".into(),
                mark: hex(accent),
                shadow: Some(Shadow { dx: 1.5, dy: 1.5, blur: 0.0, color: hex(accent), opacity: 1.0 }),
                round: false,
                crisp: true,
                hourglass: false,
            },
            Look::Glass => Skin {
                edges: vec![("#101828".into(), 0.6, 1.7), ("#ffffff".into(), 0.95, 1.0)],
                fill: "#ffffff".into(),
                fill_opacity: 0.7,
                gradient: Some(("#ffffff".into(), "#c4cfe2".into())),
                detail: "#1d1d21".into(),
                mark: hex(accent),
                shadow: Some(Shadow { dx: 0.0, dy: 1.1, blur: 1.4, color: "#000000".into(), opacity: 0.3 }),
                round: true,
                crisp: false,
                hourglass: false,
            },
            Look::Beige => Skin { edges: vec![("#000000".into(), 1.0, 1.0)], fill: "#fffdf4".into(), fill_opacity: 1.0, gradient: None, detail: "#000000".into(), mark: hex(accent), shadow: None, round: false, crisp: true, hourglass: true },
        }
    }
}

/// A shadow under each layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Shadow {
    pub dx: f32,
    pub dy: f32,
    /// 0 is a hard shadow.
    pub blur: f32,
    pub color: String,
    pub opacity: f32,
}

/// How a cursor's shapes are worn.
#[derive(Clone, Debug, PartialEq)]
pub struct Skin {
    /// Outlines around each body, outermost first: color, opacity, width outside the body.
    pub edges: Vec<(String, f32, f32)>,
    pub fill: String,
    /// The whole body's opacity, so overlapping shapes stay one surface.
    pub fill_opacity: f32,
    /// A fill running from the first color at the top to the second at the bottom.
    pub gradient: Option<(String, String)>,
    /// Lines and marks drawn on a body (a question mark, the lines of a menu).
    pub detail: String,
    /// The part of a cursor in the desktop's accent (the turning part of the busy ring).
    pub mark: String,
    pub shadow: Option<Shadow>,
    /// Rounded corners and joins; else sharp ones.
    pub round: bool,
    /// Drawn without smoothing, in whole pixels.
    pub crisp: bool,
    /// Waiting is an hourglass with its sand in the mark color, not a turning ring.
    pub hourglass: bool,
}

/// Shapes whose outline is drawn around all of them, and the details on them. In details,
/// `{d}` is the skin's detail color and `{m}` its mark color.
struct Layer {
    body: String,
    detail: String,
}

fn layer(body: &str, detail: &str) -> Layer {
    Layer { body: body.to_string(), detail: detail.to_string() }
}

const ARROW: &str = r#"<path d="M4.5 2.5 L4.5 18.6 L8.5 14.9 L11 20.7 L13.6 19.6 L11.1 13.9 L16.3 13.9 Z"/>"#;
/// The hot spot of every cursor drawn on the arrow.
const ARROW_HOT: (f32, f32) = (4.5, 2.5);

/// A ring with its middle cut out.
fn ring(cx: f32, cy: f32, r: f32, inner: f32) -> String {
    format!(r#"<path fill-rule="evenodd" d="M{} {cy} a{r} {r} 0 1 0 {} 0 a{r} {r} 0 1 0 {} 0 Z M{} {cy} a{inner} {inner} 0 1 0 {} 0 a{inner} {inner} 0 1 0 {} 0 Z"/>"#, cx - r, 2.0 * r, -2.0 * r, cx - inner, 2.0 * inner, -2.0 * inner)
}

/// A quarter of a ring, from the top round to the right: the busy ring's turning part. `{a}`
/// is how far it has turned in a frame ([frames]).
fn quarter(cx: f32, cy: f32, r: f32, inner: f32) -> String {
    format!(r#"<g transform="rotate({{a}} {cx} {cy})"><path fill="{{m}}" d="M{cx} {} A{r} {r} 0 0 1 {} {cy} L{} {cy} A{inner} {inner} 0 0 0 {cx} {} Z"/></g>"#, cy - r, cx + r, cx + inner, cy - inner)
}

/// Frames a turning cursor has, and how long each shows: a full turn a little under a second,
/// calm enough not to pull the eye.
pub const TURN_FRAMES: u32 = 12;
pub const TURN_DELAY_MS: u32 = 75;

/// A round badge at the arrow's foot.
fn badge(detail: &str) -> Layer {
    layer(r#"<circle cx="17.2" cy="17.2" r="4.9"/>"#, detail)
}

/// An hourglass centered on (`cx`, `cy`), `s` times the size of a full cursor's: its frame and
/// glass as the body, its sand (in the mark color, half run through) as the detail.
fn hourglass(cx: f32, cy: f32, s: f32) -> Layer {
    let p = |x: f32, y: f32| format!("{} {}", cx + (x - 12.0) * s, cy + (y - 12.0) * s);
    let body = format!(
        r#"<path d="M{} H{} V{} H{} Z"/><path d="M{} H{} V{} H{} Z"/><path d="M{} H{} V{} L{} L{} V{} H{} V{} L{} L{} Z"/>"#,
        p(5.5, 2.5),
        cx + 6.5 * s,
        cy - 7.3 * s,
        cx - 6.5 * s,
        p(5.5, 19.3),
        cx + 6.5 * s,
        cy + 9.5 * s,
        cx - 6.5 * s,
        p(7.3, 4.7),
        cx + 4.7 * s,
        cy - 4.8 * s,
        p(13.1, 12.0),
        p(16.7, 16.8),
        cy + 7.3 * s,
        cx - 4.7 * s,
        cy + 4.8 * s,
        p(10.9, 12.0),
        p(7.3, 7.2),
    );
    let detail = format!(
        r#"<path d="M{} L{} L{} Z" fill="{{m}}"/><path d="M{} L{} L{} Z" fill="{{m}}"/><rect x="{}" y="{}" width="{}" height="{}" fill="{{m}}"/>"#,
        p(9.0, 6.6),
        p(15.0, 6.6),
        p(12.0, 10.4),
        p(12.0, 14.2),
        p(15.3, 18.4),
        p(8.7, 18.4),
        cx - 0.35 * s,
        cy - 1.6 * s,
        0.7 * s,
        15.8 * s - 12.0 * s
    );
    layer(&body, &detail)
}

/// A double arrow across the middle, pointing left and right, turned `deg` degrees.
fn double(deg: f32) -> String {
    format!(r#"<g transform="rotate({deg} 12 12)"><rect x="6" y="11.1" width="12" height="1.8"/><path d="M2.6 12 L7.4 7.6 L7.4 16.4 Z"/><path d="M21.4 12 L16.6 7.6 L16.6 16.4 Z"/></g>"#)
}

/// A bar between two short arrows (a column's or a row's edge), turned `deg` degrees.
fn split(deg: f32) -> String {
    format!(r#"<g transform="rotate({deg} 12 12)"><rect x="10.2" y="4" width="1.5" height="16"/><rect x="12.3" y="4" width="1.5" height="16"/><rect x="5.5" y="11.2" width="13" height="1.6"/><path d="M2.4 12 L6.6 8.2 L6.6 15.8 Z"/><path d="M21.6 12 L17.4 8.2 L17.4 15.8 Z"/></g>"#)
}

const FOUR_WAY: &str = r#"<rect x="11.1" y="5" width="1.8" height="14"/><rect x="5" y="11.1" width="14" height="1.8"/><path d="M12 2 L15.8 6.4 L8.2 6.4 Z"/><path d="M12 22 L15.8 17.6 L8.2 17.6 Z"/><path d="M2 12 L6.4 8.2 L6.4 15.8 Z"/><path d="M22 12 L17.6 8.2 L17.6 15.8 Z"/>"#;

const POINTER: &str = r#"<rect x="7.6" y="2" width="3.4" height="13" rx="1.7"/><rect x="10.6" y="7.6" width="3.2" height="7.4" rx="1.6"/><rect x="13.4" y="8.4" width="3.1" height="7" rx="1.55"/><rect x="16.1" y="9.6" width="2.9" height="6.4" rx="1.45"/><rect x="7.6" y="11" width="11.4" height="8.6" rx="3.2"/><rect x="9" y="16.5" width="8.6" height="5" rx="1.6"/><rect x="3.4" y="11.6" width="3.2" height="7.4" rx="1.6" transform="rotate(-38 5 15.3)"/><rect x="5.5" y="14" width="4" height="5" rx="1.5"/>"#;
const POINTER_LINES: &str = r#"<path d="M10.8 11.4 V14.2 M13.6 12.2 V14.6 M16.3 13.2 V15.2" stroke="{d}" stroke-width="0.7" stroke-linecap="round" fill="none"/>"#;

const OPEN_HAND: &str = r#"<rect x="6.3" y="4.6" width="2.9" height="10" rx="1.45"/><rect x="9.2" y="3" width="2.9" height="11" rx="1.45"/><rect x="12.1" y="3.6" width="2.9" height="10.5" rx="1.45"/><rect x="15" y="5.4" width="2.7" height="9" rx="1.35"/><rect x="6.3" y="10.5" width="11.4" height="9.5" rx="3.6"/><rect x="2.6" y="10.4" width="3" height="7.6" rx="1.5" transform="rotate(-36 4.1 17)"/><rect x="5" y="13.6" width="4" height="5" rx="1.5"/>"#;
const OPEN_LINES: &str = r#"<path d="M9.2 11.2 V13.4 M12.1 10.8 V13.2 M15 11.4 V13.4" stroke="{d}" stroke-width="0.7" stroke-linecap="round" fill="none"/>"#;
const FIST: &str = r#"<rect x="6.3" y="8" width="2.9" height="6" rx="1.45"/><rect x="9.2" y="7.2" width="2.9" height="6.6" rx="1.45"/><rect x="12.1" y="7.4" width="2.9" height="6.4" rx="1.45"/><rect x="15" y="8.2" width="2.7" height="5.8" rx="1.35"/><rect x="6.3" y="10" width="11.4" height="9.8" rx="3.6"/><rect x="4" y="11.6" width="5" height="3.4" rx="1.7"/>"#;
const FIST_LINES: &str = r#"<path d="M9.2 9 V11.4 M12.1 8.6 V11.2 M15 9.2 V11.4" stroke="{d}" stroke-width="0.7" stroke-linecap="round" fill="none"/>"#;

const IBEAM: &str = r#"<rect x="8.4" y="3" width="7.2" height="1.9" rx="0.95"/><rect x="8.4" y="19.1" width="7.2" height="1.9" rx="0.95"/><rect x="11.05" y="3.5" width="1.9" height="17"/>"#;

const CROSS: &str = r#"<rect x="11.2" y="2.5" width="1.6" height="7"/><rect x="11.2" y="14.5" width="1.6" height="7"/><rect x="2.5" y="11.2" width="7" height="1.6"/><rect x="14.5" y="11.2" width="7" height="1.6"/><rect x="11.2" y="11.2" width="1.6" height="1.6"/>"#;

const PLUS: &str = r#"<rect x="9.6" y="4" width="4.8" height="16" rx="0.8"/><rect x="4" y="9.6" width="16" height="4.8" rx="0.8"/>"#;

/// A circle with a slash: what can't be done here.
fn forbidden(cx: f32, cy: f32, r: f32) -> String {
    let w = r * 0.32;
    format!(r#"{}<rect x="{}" y="{}" width="{}" height="{w}" transform="rotate(45 {cx} {cy})"/>"#, ring(cx, cy, r, r - w), cx - r + w * 0.5, cy - w * 0.5, 2.0 * r - w)
}

fn magnifier(sign: &str) -> Vec<Layer> {
    let lens = format!(r#"{}<circle cx="10" cy="10" r="5.4"/><rect x="14" y="12.9" width="8.6" height="2.8" rx="1.4" transform="rotate(45 14.6 14.3)"/>"#, ring(10.0, 10.0, 7.0, 5.4));
    let mut mark = String::from(r#"<rect x="7" y="9.3" width="6" height="1.4" fill="{d}"/>"#);
    if sign == "+" {
        mark.push_str(r#"<rect x="9.3" y="7" width="1.4" height="6" fill="{d}"/>"#);
    }
    vec![layer(&lens, &mark)]
}

const QUESTION: &str = r#"<path d="M15.6 15.6 a1.7 1.7 0 1 1 2.5 1.5 c-0.6 0.35 -0.9 0.7 -0.9 1.35" stroke="{d}" stroke-width="1.2" stroke-linecap="round" fill="none"/><circle cx="17.2" cy="20.2" r="0.75" fill="{d}"/>"#;

/// A built-in cursor by its name (CSS's, as in the cursor-shape protocol): its layers and
/// hot spot, in units of [UNITS]. Names that are another's picture are in [crate::ALIASES].
fn shape(name: &str, skin: &Skin) -> Option<(Vec<Layer>, (f32, f32))> {
    let c = (12.0, 12.0);
    let arrow = || layer(ARROW, "");
    Some(match name {
        "wait" if skin.hourglass => (vec![hourglass(12.0, 12.0, 1.0)], c),
        "progress" if skin.hourglass => (vec![arrow(), hourglass(17.2, 16.6, 0.48)], ARROW_HOT),
        "default" => (vec![arrow()], ARROW_HOT),
        "pointer" => (vec![layer(POINTER, POINTER_LINES)], (9.3, 2.2)),
        "grab" => (vec![layer(OPEN_HAND, OPEN_LINES)], c),
        "grabbing" => (vec![layer(FIST, FIST_LINES)], c),
        "text" => (vec![layer(IBEAM, "")], c),
        "vertical-text" => (vec![layer(&format!(r#"<g transform="rotate(90 12 12)">{IBEAM}</g>"#), "")], c),
        "crosshair" => (vec![layer(CROSS, "")], c),
        "cell" => (vec![layer(PLUS, "")], c),
        "move" => (vec![layer(FOUR_WAY, "")], c),
        "ew-resize" => (vec![layer(&double(0.0), "")], c),
        "ns-resize" => (vec![layer(&double(90.0), "")], c),
        "nwse-resize" => (vec![layer(&double(45.0), "")], c),
        "nesw-resize" => (vec![layer(&double(-45.0), "")], c),
        "col-resize" => (vec![layer(&split(0.0), "")], c),
        "row-resize" => (vec![layer(&split(90.0), "")], c),
        "not-allowed" => (vec![layer(&forbidden(12.0, 12.0, 8.5), "")], c),
        "no-drop" => (vec![arrow(), layer(&forbidden(17.2, 17.2, 4.6), "")], ARROW_HOT),
        "wait" => (vec![layer(&ring(12.0, 12.0, 8.0, 4.6), &quarter(12.0, 12.0, 8.0, 4.6))], c),
        "progress" => (vec![arrow(), layer(&ring(17.2, 17.2, 4.9, 2.6), &quarter(17.2, 17.2, 4.9, 2.6))], ARROW_HOT),
        "help" => (vec![arrow(), badge(QUESTION)], ARROW_HOT),
        "copy" => (vec![arrow(), badge(r#"<rect x="14.6" y="16.5" width="5.2" height="1.4" fill="{d}"/><rect x="16.5" y="14.6" width="1.4" height="5.2" fill="{d}"/>"#)], ARROW_HOT),
        "alias" => (vec![arrow(), badge(r#"<path d="M14.9 19.4 c0 -2.6 1.4 -3.6 3.8 -3.6" stroke="{d}" stroke-width="1.2" fill="none" stroke-linecap="round"/><path d="M18.2 13.9 L20.6 15.8 L18.2 17.7 Z" fill="{d}"/>"#)], ARROW_HOT),
        "context-menu" => {
            (vec![arrow(), layer(r#"<rect x="12.6" y="12.6" width="9" height="9.4" rx="1.4"/>"#, r#"<rect x="14.3" y="14.6" width="5.6" height="1.2" fill="{d}"/><rect x="14.3" y="16.7" width="5.6" height="1.2" fill="{d}"/><rect x="14.3" y="18.8" width="5.6" height="1.2" fill="{d}"/>"#)], ARROW_HOT)
        }
        "zoom-in" => (magnifier("+"), (10.0, 10.0)),
        "zoom-out" => (magnifier("-"), (10.0, 10.0)),
        _ => return None,
    })
}

/// Every cursor drawn here, by name.
pub const NAMES: &[&str] =
    &["default", "pointer", "grab", "grabbing", "text", "vertical-text", "crosshair", "cell", "move", "ew-resize", "ns-resize", "nwse-resize", "nesw-resize", "col-resize", "row-resize", "not-allowed", "no-drop", "wait", "progress", "help", "copy", "alias", "context-menu", "zoom-in", "zoom-out"];

/// A built-in cursor as an SVG on a square of [UNITS], and its hot spot: its first frame.
pub fn svg(name: &str, skin: &Skin) -> Option<(String, (f32, f32))> {
    let (layers, hot) = shape(name, skin)?;
    Some((wear(&layers, skin).replace("{a}", "0"), hot))
}

/// A built-in cursor's frames as SVGs, its hot spot and how long each frame shows (one frame
/// and 0 for a still cursor).
pub fn frames(name: &str, skin: &Skin) -> Option<(Vec<String>, (f32, f32), u32)> {
    let (layers, hot) = shape(name, skin)?;
    let svg = wear(&layers, skin);
    if !svg.contains("{a}") {
        return Some((vec![svg], hot, 0));
    }
    let frames = (0..TURN_FRAMES).map(|i| svg.replace("{a}", &(i * 360 / TURN_FRAMES).to_string())).collect();
    Some((frames, hot, TURN_DELAY_MS))
}

fn wear(layers: &[Layer], skin: &Skin) -> String {
    let join = if skin.round { r#"stroke-linejoin="round" stroke-linecap="round""# } else { r#"stroke-linejoin="miter" stroke-miterlimit="3""# };
    let mut s = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{UNITS}" height="{UNITS}" viewBox="0 0 {UNITS} {UNITS}"{}><defs>"#, if skin.crisp { r#" shape-rendering="crispEdges""# } else { "" });
    if let Some(sh) = skin.shadow.as_ref().filter(|s| s.blur > 0.0) {
        let _ = write!(s, r#"<filter id="blur" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="{}"/></filter>"#, sh.blur);
    }
    if let Some((top, bottom)) = &skin.gradient {
        let _ = write!(s, r#"<linearGradient id="fill" gradientUnits="userSpaceOnUse" x1="0" y1="2" x2="0" y2="22"><stop offset="0" stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/></linearGradient>"#);
    }
    // Each layer's outline and shadow fall only outside its body, so shapes that overlap read
    // as one, and a see-through body shows what is under it rather than its own outline.
    for (i, l) in layers.iter().enumerate() {
        let _ = write!(s, r##"<mask id="out{i}" maskUnits="userSpaceOnUse" x="-4" y="-4" width="32" height="32"><rect x="-4" y="-4" width="32" height="32" fill="#fff"/><g fill="#000">{}</g></mask>"##, l.body);
    }
    s.push_str("</defs>");
    let widest = skin.edges.iter().map(|e| e.2).fold(0.0, f32::max);
    for (i, l) in layers.iter().enumerate() {
        if let Some(sh) = &skin.shadow {
            let filter = if sh.blur > 0.0 { r#" filter="url(#blur)""# } else { "" };
            let _ = write!(s, r#"<g mask="url(#out{i})"><g transform="translate({} {})" opacity="{}"{filter}><g fill="{c}" stroke="{c}" stroke-width="{}" {join}>{}</g></g></g>"#, sh.dx, sh.dy, sh.opacity, 2.0 * widest, l.body, c = sh.color);
        }
        for (color, opacity, width) in &skin.edges {
            let _ = write!(s, r#"<g mask="url(#out{i})" fill="none" stroke="{color}" stroke-opacity="{opacity}" stroke-width="{}" {join}>{}</g>"#, 2.0 * width, l.body);
        }
        let fill = if skin.gradient.is_some() { "url(#fill)".to_string() } else { skin.fill.clone() };
        let _ = write!(s, r#"<g fill="{fill}" opacity="{}">{}</g>"#, skin.fill_opacity, l.body);
        s.push_str(&l.detail.replace("{d}", &skin.detail).replace("{m}", &skin.mark));
    }
    s.push_str("</svg>");
    s
}
