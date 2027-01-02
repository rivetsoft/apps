//! Title bars, the same wherever Rivet draws one: Softcore's over any window, and the bars Rivet's
//! own apps draw when they draw their own. Each style carries its own (Retro's beveled boxes and
//! pinstripes, Modern's flat circles, Glass's see-through pill, Aged Beige's raised buttons on a
//! fading bar), and the desktop's look file
//! changes any part of it: the side the buttons sit on, which buttons, how they look, where the
//! title goes, how tall the bar is, the app's icon, and how a bar looks on a window that isn't
//! focused. A part not in the file matches the style. GTK and KDE take the button side and which
//! buttons while one is chosen here (`toolkits`).

use eframe::egui::{self, Color32, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};
use rivet_i18n::t;

use crate::palette::mix;
use crate::style::Style;

/// Which side of the bar the buttons sit on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Left,
    Right,
}

/// How the buttons look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Look {
    /// Square beveled boxes outlined in ink (Retro's).
    Boxes,
    /// Flat circles that light up under the pointer (Modern's).
    Circles,
    /// One see-through pill holding the buttons (Glass's).
    Pill,
    /// Red, yellow and green dots, their symbols showing under the pointer.
    Lights,
    /// The symbols alone.
    Glyphs,
    /// Square raised buttons with two-tone edges that press in (Aged Beige's).
    Bevels,
}

/// Where the window's name goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Align {
    Left,
    Center,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Height {
    Compact,
    Normal,
    Tall,
}

/// How a bar looks on a window that isn't focused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unfocused {
    /// Quieter: the name faded and the buttons grey.
    Dim,
    /// The buttons out of sight until the pointer comes over them.
    Hide,
    /// Like a focused one.
    Same,
}

/// The buttons a bar has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Buttons {
    pub minimize: bool,
    pub maximize: bool,
    pub close: bool,
}

impl Buttons {
    pub const ALL: Buttons = Buttons { minimize: true, maximize: true, close: true };

    fn name(self) -> String {
        let mut v = Vec::new();
        if self.minimize {
            v.push("minimize");
        }
        if self.maximize {
            v.push("maximize");
        }
        if self.close {
            v.push("close");
        }
        if v.is_empty() { "none".into() } else { v.join(",") }
    }

    fn parse(v: &str) -> Option<Buttons> {
        let v = v.trim();
        if v.is_empty() {
            return None;
        }
        let has = |w: &str| v.split(',').any(|x| x.trim().eq_ignore_ascii_case(w));
        Some(Buttons { minimize: has("minimize"), maximize: has("maximize"), close: has("close") })
    }
}

/// A title bar as drawn: each part as the look file chose it, else as the style carries it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    pub side: Side,
    pub buttons: Buttons,
    pub look: Look,
    pub align: Align,
    pub height: Height,
    pub icon: bool,
    pub unfocused: Unfocused,
}

impl Bar {
    /// The bar a style carries.
    pub fn of(style: Style) -> Bar {
        match style {
            Style::Retro => Bar { side: Side::Right, buttons: Buttons::ALL, look: Look::Boxes, align: Align::Left, height: Height::Tall, icon: true, unfocused: Unfocused::Dim },
            Style::Glass => Bar { side: Side::Right, buttons: Buttons::ALL, look: Look::Pill, align: Align::Center, height: Height::Normal, icon: false, unfocused: Unfocused::Hide },
            Style::Beige => Bar { side: Side::Right, buttons: Buttons::ALL, look: Look::Bevels, align: Align::Left, height: Height::Compact, icon: true, unfocused: Unfocused::Dim },
            Style::Modern => Bar { side: Side::Right, buttons: Buttons::ALL, look: Look::Circles, align: Align::Center, height: Height::Normal, icon: false, unfocused: Unfocused::Dim },
        }
    }

    /// Its height in points.
    pub fn points(&self) -> f32 {
        match self.height {
            Height::Compact => 26.0,
            Height::Normal => 32.0,
            Height::Tall => 38.0,
        }
    }
}

/// The parts chosen in the look file; None matches the style.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Choice {
    pub side: Option<Side>,
    pub buttons: Option<Buttons>,
    pub look: Option<Look>,
    pub align: Option<Align>,
    pub height: Option<Height>,
    pub icon: Option<bool>,
    pub unfocused: Option<Unfocused>,
}

impl Choice {
    /// The bar for `style` with these choices.
    pub fn bar(&self, style: Style) -> Bar {
        let b = Bar::of(style);
        Bar { side: self.side.unwrap_or(b.side), buttons: self.buttons.unwrap_or(b.buttons), look: self.look.unwrap_or(b.look), align: self.align.unwrap_or(b.align), height: self.height.unwrap_or(b.height), icon: self.icon.unwrap_or(b.icon), unfocused: self.unfocused.unwrap_or(b.unfocused) }
    }

    /// Whether GTK and KDE are told the side and the buttons: only while one is chosen.
    pub fn for_toolkits(&self) -> bool {
        self.side.is_some() || self.buttons.is_some()
    }
}

macro_rules! words {
    ($t:ty { $($v:ident => $w:literal),* $(,)? }) => {
        impl $t {
            pub const ALL: &'static [$t] = &[$(<$t>::$v),*];
            /// Its word in the look file.
            pub fn name(self) -> &'static str {
                match self { $(<$t>::$v => $w),* }
            }
            pub fn parse(v: &str) -> Option<$t> {
                Self::ALL.iter().copied().find(|x| x.name().eq_ignore_ascii_case(v.trim()))
            }
        }
    };
}

words!(Side { Left => "left", Right => "right" });
words!(Look { Boxes => "boxes", Circles => "circles", Pill => "pill", Lights => "lights", Glyphs => "glyphs", Bevels => "bevels" });
words!(Align { Left => "left", Center => "center" });
words!(Height { Compact => "compact", Normal => "normal", Tall => "tall" });
words!(Unfocused { Dim => "dim", Hide => "hide", Same => "same" });

impl Side {
    pub fn label(self) -> &'static str {
        match self {
            Side::Left => t!("decor-left"),
            Side::Right => t!("decor-right"),
        }
    }
}

impl Look {
    pub fn label(self) -> &'static str {
        match self {
            Look::Boxes => t!("decor-look-boxes"),
            Look::Circles => t!("decor-look-circles"),
            Look::Pill => t!("decor-look-pill"),
            Look::Lights => t!("decor-look-lights"),
            Look::Glyphs => t!("decor-look-glyphs"),
            Look::Bevels => t!("decor-look-bevels"),
        }
    }
}

impl Align {
    pub fn label(self) -> &'static str {
        match self {
            Align::Left => t!("decor-left"),
            Align::Center => t!("decor-center"),
        }
    }
}

impl Height {
    pub fn label(self) -> &'static str {
        match self {
            Height::Compact => t!("decor-compact"),
            Height::Normal => t!("decor-normal"),
            Height::Tall => t!("decor-tall"),
        }
    }
}

impl Unfocused {
    pub fn label(self) -> &'static str {
        match self {
            Unfocused::Dim => t!("decor-unfocused-dim"),
            Unfocused::Hide => t!("decor-unfocused-hide"),
            Unfocused::Same => t!("decor-unfocused-same"),
        }
    }
}

const KEYS: [&str; 7] = ["bar_side", "bar_buttons", "bar_look", "bar_title", "bar_height", "bar_icon", "bar_unfocused"];

/// The choices in a look file's text.
pub fn parse(text: &str) -> Choice {
    let get = |key: &str| text.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == key).map(|(_, v)| v.trim().to_string());
    Choice {
        side: get("bar_side").and_then(|v| Side::parse(&v)),
        buttons: get("bar_buttons").and_then(|v| if v == "none" { Some(Buttons { minimize: false, maximize: false, close: false }) } else { Buttons::parse(&v) }),
        look: get("bar_look").and_then(|v| Look::parse(&v)),
        align: get("bar_title").and_then(|v| Align::parse(&v)),
        height: get("bar_height").and_then(|v| Height::parse(&v)),
        icon: get("bar_icon").and_then(|v| match v.as_str() {
            "on" => Some(true),
            "off" => Some(false),
            _ => None,
        }),
        unfocused: get("bar_unfocused").and_then(|v| Unfocused::parse(&v)),
    }
}

/// A look file's text with these choices: a part matching the style has no line.
pub fn with_choice(text: &str, c: &Choice) -> String {
    let values =
        [c.side.map(|v| v.name().to_string()), c.buttons.map(Buttons::name), c.look.map(|v| v.name().to_string()), c.align.map(|v| v.name().to_string()), c.height.map(|v| v.name().to_string()), c.icon.map(|v| if v { "on".into() } else { "off".into() }), c.unfocused.map(|v| v.name().to_string())];
    let mut lines: Vec<String> = text.lines().filter(|l| !l.split_once('=').is_some_and(|(k, _)| KEYS.contains(&k.trim()))).map(String::from).collect();
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    for (k, v) in KEYS.iter().zip(values) {
        if let Some(v) = v {
            lines.push(format!("{k}={v}"));
        }
    }
    if lines.is_empty() { String::new() } else { lines.join("\n") + "\n" }
}

/// The desktop's choices, read again whenever the look file has changed. Checks and
/// screenshots force them with `RIVET_DECOR`, look-file lines with `;` between them
/// (`RIVET_DECOR="bar_look=lights;bar_side=left"`).
pub fn desktop() -> Choice {
    if let Ok(forced) = std::env::var("RIVET_DECOR") {
        return parse(&forced.replace(';', "\n"));
    }
    use std::sync::Mutex;
    use std::time::SystemTime;
    static READ: Mutex<Option<(Option<SystemTime>, Choice)>> = Mutex::new(None);
    let p = crate::style::path();
    let t = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
    let mut cached = READ.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((ct, c)) = *cached
        && ct == t
    {
        return c;
    }
    let c = parse(&std::fs::read_to_string(&p).unwrap_or_default());
    *cached = Some((t, c));
    c
}

/// The desktop's bar, in its style.
pub fn current() -> Bar {
    desktop().bar(crate::style::desktop())
}

/// Save the desktop's choices, keeping the rest of the look file, and tell GTK and KDE.
pub fn set_desktop(c: Choice) -> std::io::Result<()> {
    crate::style::save(|old| with_choice(old, &c))?;
    toolkits(&c);
    Ok(())
}

/// The buttons a bar shows, in order from the outside in. Softcore's bar has its float button
/// where the others have minimize.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Button {
    Close,
    Maximize,
    Minimize,
    Float,
}

/// The part of a bar at `r` that the name and buttons are centered in: all of it, less the
/// rule Retro draws along the bottom.
fn content(r: Rect) -> Rect {
    Rect::from_min_max(r.min, Pos2::new(r.right(), r.bottom() - if crate::theme::retro() { RULE } else { 0.0 }))
}

const RULE: f32 = 2.0;

/// Where each button goes on a bar at `r`: `minimize_is` is what the third button does.
/// Everything lands on whole points: a button's height leaves the same room above and below
/// it, and it is as far from the side as that (more, to clear a rounded corner).
pub fn layout(r: Rect, bar: &Bar, minimize_is: Button) -> Vec<(Button, Rect)> {
    let full = r.height();
    let r = content(r);
    let h = r.height();
    let even = |v: f32, lo: f32, hi: f32| ((v / 2.0).round() * 2.0).clamp(lo, hi);
    let size = match bar.look {
        Look::Boxes => even(full * 0.58, 14.0, 24.0),
        Look::Bevels => even(full * 0.62, 14.0, 22.0),
        Look::Lights => even(full * 0.4, 12.0, 16.0),
        Look::Pill => even(full * 0.62, 16.0, 26.0),
        Look::Circles => even(full * 0.64, 16.0, 26.0),
        Look::Glyphs => h,
    }
    .min(h);
    let top = r.top() + ((h - size) / 2.0).floor();
    let gap = match bar.look {
        Look::Lights => (full * 0.24).round().max(6.0),
        Look::Pill | Look::Glyphs => 0.0,
        Look::Bevels => 2.0,
        _ => (full * 0.14).round().max(4.0),
    };
    let above = ((h - size) / 2.0).floor();
    let edge = match bar.look {
        Look::Glyphs => 0.0,
        Look::Lights => above.max(6.0) + 4.0,
        _ => above.max(6.0) + 2.0,
    };
    // From the outside in. On the right: close, maximize, minimize. On the left, close is still
    // outermost, then minimize and maximize, so traffic lights read red, yellow, green.
    let mut order = Vec::new();
    if bar.buttons.close {
        order.push(Button::Close);
    }
    let (max, min) = (bar.buttons.maximize.then_some(Button::Maximize), bar.buttons.minimize.then_some(minimize_is));
    match bar.side {
        Side::Right => order.extend([max, min].into_iter().flatten()),
        Side::Left => order.extend([min, max].into_iter().flatten()),
    }
    let w = match bar.look {
        Look::Glyphs => h,
        Look::Bevels => even(size * 1.15, 16.0, 26.0),
        _ => size,
    };
    order
        .into_iter()
        .enumerate()
        .map(|(i, b)| {
            let off = edge + i as f32 * (w + gap);
            let x = match bar.side {
                Side::Left => r.left() + off,
                Side::Right => r.right() - off - w,
            };
            (b, Rect::from_min_size(Pos2::new(x.round(), top), Vec2::new(w, size)))
        })
        .collect()
}

/// The room the buttons take from the bar's edge.
pub fn buttons_width(r: Rect, bar: &Bar) -> f32 {
    layout(r, bar, Button::Minimize)
        .iter()
        .map(|(_, b)| match bar.side {
            Side::Left => b.right() - r.left(),
            Side::Right => r.right() - b.left(),
        })
        .fold(0.0, f32::max)
}

/// What a bar is drawn for.
pub struct State<'a> {
    pub title: &'a str,
    pub active: bool,
    /// The button under the pointer, and whether the pointer is over the buttons at all.
    pub hover: Option<Button>,
    pub over_buttons: bool,
    pub pressed: bool,
    pub maximized: bool,
    pub floating: bool,
    pub icon: Option<egui::TextureId>,
    /// What the third button does: Minimize in an app, Float on Softcore's bars.
    pub minimize_is: Button,
    /// The bar's own fill and ink, where a setting names them (Softcore's); else the look's.
    pub fill: Option<Color32>,
    pub ink: Option<Color32>,
}

const RED: Color32 = Color32::from_rgb(0xff, 0x5f, 0x57);
const YELLOW: Color32 = Color32::from_rgb(0xfe, 0xbc, 0x2e);
const GREEN: Color32 = Color32::from_rgb(0x28, 0xc8, 0x40);

/// The bar's fill, under the title and the buttons.
pub fn fill(v: &egui::Visuals, bar: &Bar, active: bool, glass: bool) -> Color32 {
    let base = v.panel_fill;
    if glass {
        return base.gamma_multiply(if active { 0.72 } else { 0.5 });
    }
    if active || bar.unfocused == Unfocused::Same { base } else { mix(base, v.extreme_bg_color, 0.6) }
}

/// Draw a bar in `r`: its fill, the app's icon and name, and the buttons.
pub fn paint(p: &Painter, r: Rect, bar: &Bar, s: &State) {
    let ctx = p.ctx().clone();
    let v = ctx.global_style().visuals.clone();
    let glass = crate::glass::of(&ctx).is_some();
    let retro = crate::theme::retro();
    let beige = crate::theme::beige_drawn();
    let quiet = !s.active && bar.unfocused != Unfocused::Same;
    let bg = s.fill.unwrap_or_else(|| fill(&v, bar, s.active, glass));
    p.rect_filled(r, 0.0, bg);
    let (surface, band_ink) = paint_backdrop(p, r, bar, s.active, bg, s.fill.is_some());
    let ink = s.ink.or(band_ink).unwrap_or(if quiet { v.weak_text_color() } else { v.strong_text_color() });
    let room = buttons_width(r, bar);
    let mid = content(r).center().y;
    // The title's room: the bar less the buttons, kept centered on the whole bar when it fits.
    let (left, right) = match bar.side {
        Side::Left => (r.left() + room + 8.0, r.right() - 10.0),
        Side::Right => (r.left() + 10.0, r.right() - room - 8.0),
    };
    let font = if retro {
        crate::ink::heavy((r.height() * 0.4).clamp(11.0, 15.0))
    } else if beige {
        crate::fonts::ui_font_weight((r.height() * 0.48).clamp(11.0, 14.0), crate::fonts::Weight::Bold)
    } else {
        FontId::proportional((r.height() * 0.41).clamp(11.5, 14.0))
    };
    let icon_w = if bar.icon && s.icon.is_some() { (r.height() * 0.55).round() + 6.0 } else { 0.0 };
    let g = crate::widgets::one_line(p, s.title, font, ink, (right - left - icon_w).max(0.0));
    let w = g.size().x + icon_w;
    let x = match bar.align {
        Align::Left => left + 2.0,
        Align::Center => (r.center().x - w / 2.0).clamp(left, (right - w).max(left)),
    };
    if let Some(tex) = s.icon.filter(|_| bar.icon) {
        let sz = (r.height() * 0.55).round();
        let ir = Rect::from_min_size(Pos2::new(x, mid - sz / 2.0), Vec2::splat(sz));
        p.image(tex, ir, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), if quiet { Color32::from_white_alpha(150) } else { Color32::WHITE });
    }
    let text_at = Pos2::new(x + icon_w, mid - g.size().y / 2.0);
    let text_w = g.size().x;
    p.galley(text_at, g, ink);
    // Retro's pinstripes, either side of the title on a focused window.
    if retro && s.active && bar.look == Look::Boxes {
        let line = mix(bg, crate::theme::retro_strong(&v), 0.35);
        let (a, b) = (text_at.x - icon_w - 10.0, text_at.x + text_w + 10.0);
        let mut runs = Vec::new();
        if a - left > 16.0 {
            runs.push((left, a));
        }
        if right - b > 16.0 {
            runs.push((b, right));
        }
        let n = ((r.height() * 0.4) / 3.0).floor().max(2.0) as i32;
        let top = mid - (n as f32 - 1.0) * 1.5;
        for (from, to) in runs {
            for i in 0..n {
                let y = (top + i as f32 * 3.0).round() + 0.5;
                p.line_segment([Pos2::new(from, y), Pos2::new(to, y)], Stroke::new(1.0, line));
            }
        }
    }
    buttons_on(p, r, bar, s, surface, s.ink.or(band_ink));
}

/// Draw what goes over a bar's fill `bg` at `r`, under its name and buttons: Aged Beige's band
/// (unless the bar has a fill of its own), Glass's sheen and Retro's rule. Gives the color the
/// buttons stand on, and the ink for words on Aged Beige's band.
pub fn paint_backdrop(p: &Painter, r: Rect, bar: &Bar, active: bool, bg: Color32, own_fill: bool) -> (Color32, Option<Color32>) {
    let ctx = p.ctx().clone();
    let v = ctx.global_style().visuals.clone();
    let lit = active || bar.unfocused == Unfocused::Same;
    let mut out = (bg, None);
    // Aged Beige's bar: a band that fades from deep blue to teal (gray when not focused) inside a
    // rim of the face, its ink on the band's own color.
    if crate::theme::beige_drawn() && !own_fill {
        let c = crate::beige::of(&v);
        p.rect_filled(r, 0.0, c.face);
        let ink = crate::beige::paint_title(p, r.shrink(2.0), &c, lit);
        let [from, to] = if lit { c.title } else { c.title_off };
        out = (if bar.side == Side::Left { from } else { to }, Some(ink));
    }
    if crate::glass::of(&ctx).is_some() {
        // A sheen along the top edge, as the glass's own surfaces have.
        p.line_segment([r.left_top() + Vec2::new(0.0, 0.5), r.right_top() + Vec2::new(0.0, 0.5)], Stroke::new(1.0, Color32::from_white_alpha(if active { 46 } else { 24 })));
    }
    if crate::theme::retro() {
        let ink = if lit { crate::theme::retro_strong(&v) } else { crate::theme::retro_frame(&v) };
        p.rect_filled(Rect::from_min_max(Pos2::new(r.left(), r.bottom() - RULE), r.max), 0.0, ink);
    }
    out
}

/// `color`, moved toward black or white only as far as it takes to stand out from `bg` at 3 to
/// 1, what WCAG asks of a control's symbol and shape.
fn seen(color: Color32, bg: Color32) -> Color32 {
    let away = if crate::theme::contrast(Color32::WHITE, bg) > crate::theme::contrast(Color32::BLACK, bg) { Color32::WHITE } else { Color32::BLACK };
    (0..=20).map(|i| mix(color, away, i as f32 / 20.0)).find(|c| crate::theme::contrast(*c, bg) >= 3.0).unwrap_or(away)
}

/// Draw only a bar's buttons, where `layout` puts them in `r`, on a bar filled `bg`: for an
/// app whose bar holds more than a title (Rivet Files' menus).
pub fn paint_buttons(p: &Painter, r: Rect, bar: &Bar, s: &State, bg: Color32) {
    buttons_on(p, r, bar, s, bg, s.ink);
}

fn buttons_on(p: &Painter, r: Rect, bar: &Bar, s: &State, bg: Color32, named: Option<Color32>) {
    let ctx = p.ctx().clone();
    let v = ctx.global_style().visuals.clone();
    let retro = crate::theme::retro();
    let quiet = !s.active && bar.unfocused != Unfocused::Same;
    let ink = named.unwrap_or(if quiet { v.weak_text_color() } else { v.strong_text_color() });
    // A see-through bar (Glass's) is measured as the panel behind its tint.
    let bg = if bg.is_opaque() { bg } else { v.panel_fill.to_opaque() };
    let buttons = layout(r, bar, s.minimize_is);
    if quiet && bar.unfocused == Unfocused::Hide && !s.over_buttons {
        return;
    }
    let tint = |a: f32| mix(bg, v.text_color(), a);
    if bar.look == Look::Pill && !buttons.is_empty() {
        let all = buttons.iter().map(|(_, b)| *b).reduce(|a, b| a.union(b)).unwrap_or(r).expand(2.0);
        p.rect_filled(all, all.height() / 2.0, v.text_color().gamma_multiply(if quiet { 0.05 } else { 0.09 }));
        p.rect_stroke(all, all.height() / 2.0, Stroke::new(1.0, v.text_color().gamma_multiply(if quiet { 0.1 } else { 0.18 })), StrokeKind::Inside);
    }
    let danger = crate::theme::status(&ctx).danger;
    for (b, br) in buttons {
        let lit = s.hover == Some(b);
        let down = lit && s.pressed;
        let close = b == Button::Close;
        // A symbol's color on the fill under it: the bar's ink, else the text's where the ink is
        // lost on that fill (Aged Beige's white hover on its blue band).
        let on = |face: Color32| {
            if lit && close {
                crate::theme::on(danger)
            } else if crate::theme::contrast(ink, face) >= 3.0 {
                ink
            } else {
                seen(v.strong_text_color(), face)
            }
        };
        let h = br.height();
        let size = (h * 0.46).round().max(10.0);
        match bar.look {
            Look::Boxes => {
                let face = if down {
                    tint(0.3)
                } else if lit {
                    tint(0.2)
                } else {
                    tint(0.04)
                };
                let face = if lit && close { danger } else { face };
                let rr = crate::theme::r_xs();
                p.rect_filled(br, rr, face);
                // The bevel: light along the top and left, shade along the bottom and right; the
                // other way round while pressed.
                let (hi, lo) = (Color32::from_white_alpha(if quiet { 30 } else { 70 }), Color32::from_black_alpha(if quiet { 40 } else { 90 }));
                let (tl, brc) = if down { (lo, hi) } else { (hi, lo) };
                let i = br.shrink(2.0);
                p.line_segment([i.left_bottom(), i.left_top()], Stroke::new(1.5, tl));
                p.line_segment([i.left_top(), i.right_top()], Stroke::new(1.5, tl));
                p.line_segment([i.right_top(), i.right_bottom()], Stroke::new(1.5, brc));
                p.line_segment([i.right_bottom(), i.left_bottom()], Stroke::new(1.5, brc));
                let edge = if quiet { crate::theme::retro_frame(&v) } else { crate::theme::retro_strong(&v) };
                p.rect_stroke(br, rr, Stroke::new(if retro { 1.5 } else { 1.0 }, edge), StrokeKind::Inside);
                symbol(p, br, b, s, on(face), size, 1.5);
            }
            Look::Circles => {
                let c = br.center();
                let rad = h / 2.0;
                let face = if lit && close {
                    danger
                } else if lit {
                    v.widgets.hovered.bg_fill
                } else {
                    tint(if quiet { 0.06 } else { 0.1 })
                };
                p.circle_filled(c, if down { rad - 1.0 } else { rad }, face);
                symbol(p, br, b, s, on(face), size, 1.5);
            }
            Look::Pill => {
                let face = if lit && close {
                    danger
                } else if lit {
                    tint(0.2)
                } else {
                    tint(if quiet { 0.05 } else { 0.09 })
                };
                if lit {
                    p.rect_filled(br, h / 2.0, face);
                }
                symbol(p, br, b, s, on(face), size, 1.5);
            }
            Look::Lights => {
                let c = br.center();
                let rad = h / 2.0;
                let grey = quiet && !s.over_buttons;
                let color = if grey {
                    seen(tint(0.22), bg)
                } else {
                    match b {
                        Button::Close => RED,
                        Button::Minimize | Button::Float => YELLOW,
                        Button::Maximize => GREEN,
                    }
                };
                let color = if down { mix(color, Color32::BLACK, 0.2) } else { color };
                p.circle_filled(c, rad, color);
                // The rim is what sets a bright dot off a light bar.
                p.circle_stroke(c, rad - 0.5, Stroke::new(1.0, seen(mix(color, Color32::BLACK, 0.18), bg)));
                if s.over_buttons {
                    symbol(p, br, b, s, seen(mix(color, Color32::BLACK, 0.65), color), (h * 0.55).round().max(6.0), 1.0);
                }
            }
            Look::Bevels => {
                let c = crate::beige::of(&v);
                crate::beige::paint_title_button(p, br, &c, down, lit);
                let face = crate::beige::title_button_face(&c, lit);
                let col = if lit && close {
                    seen(danger, face)
                } else if lit {
                    seen(c.accent, face)
                } else {
                    seen(if quiet { c.weak } else { c.text }, face)
                };
                symbol(p, if down { br.translate(Vec2::splat(1.0)) } else { br }, b, s, col, size, 1.5);
            }
            Look::Glyphs => {
                let face = if lit && close {
                    danger
                } else if lit {
                    v.widgets.hovered.bg_fill
                } else {
                    bg
                };
                if lit {
                    p.circle_filled(br.center(), (h * 0.34).max(6.0), face);
                }
                symbol(p, br, b, s, on(face), (h * 0.34).round().max(10.0), 1.5);
            }
        }
    }
}

/// A button's symbol in the middle of `r`, `size` points across with lines `line` points thick,
/// drawn on whole pixels so its straight edges are sharp at any scale.
fn symbol(p: &Painter, r: Rect, b: Button, s: &State, col: Color32, size: f32, line: f32) {
    let ppp = p.ctx().pixels_per_point();
    let n = (size * ppp).round();
    let t = (line * ppp).round().max(1.0);
    let origin = ((r.center().to_vec2() * ppp) - Vec2::splat(n / 2.0)).round();
    let at = |x: f32, y: f32| Pos2::new((origin.x + x) / ppp, (origin.y + y) / ppp);
    let bar = |x: f32, y: f32, w: f32, h: f32| {
        p.rect_filled(Rect::from_min_max(at(x, y), at(x + w, y + h)), 0.0, col);
    };
    let frame = |x: f32, y: f32, w: f32, h: f32| {
        bar(x, y, w, t);
        bar(x, y + h - t, w, t);
        bar(x, y + t, t, h - 2.0 * t);
        bar(x + w - t, y + t, t, h - 2.0 * t);
    };
    match b {
        Button::Close => {
            // The ends stay inside the box, so the X is as large as the square looks.
            let e = t * 0.35;
            let stroke = Stroke::new(t / ppp, col);
            p.line_segment([at(e, e), at(n - e, n - e)], stroke);
            p.line_segment([at(n - e, e), at(e, n - e)], stroke);
        }
        Button::Minimize => bar(0.0, ((n - t) / 2.0).floor(), n, t),
        Button::Maximize if s.maximized => {
            // Two windows: the front one low and left, the back one's top and right behind it.
            let d = (n * 0.28).round().max(t + 1.0);
            let side = n - d;
            frame(0.0, d, side, side);
            bar(d, 0.0, side, t);
            bar(n - t, t, t, side - t);
            bar(d, t, t, d - t);
            bar(side, side - t, d - t, t);
        }
        Button::Maximize => frame(0.0, 0.0, n, n),
        // Back to the columns: a window in three.
        Button::Float if s.floating => {
            frame(0.0, 0.0, n, n);
            let third = (n / 3.0).floor();
            bar(third, t, t, n - 2.0 * t);
            bar(n - third - t, t, t, n - 2.0 * t);
        }
        // Float: a window with its shadow below and to the right.
        Button::Float => {
            let d = (n * 0.25).round().max(t + 1.0);
            frame(0.0, 0.0, n - d, n - d);
            bar(d, n - t, n - d, t);
            bar(n - t, d, t, n - d - t);
        }
    }
}

/// What the buttons are called, for a screen reader and a tooltip.
pub fn button_label(b: Button, maximized: bool, floating: bool) -> &'static str {
    match b {
        Button::Close => t!("window-close"),
        Button::Maximize if maximized => t!("window-restore"),
        Button::Maximize => t!("window-maximize"),
        Button::Minimize => t!("window-minimize"),
        Button::Float if floating => t!("decor-tile"),
        Button::Float => t!("decor-float"),
    }
}

/// A bar for an app that draws its own: drawn across `ui`'s width with the window's own
/// buttons, dragging the window and maximizing it on a double click. Returns the rest of the
/// bar's room between the title and the buttons (for an app's menus), and whether it was used.
pub fn app_bar(ui: &mut egui::Ui, title: &str, icon: Option<egui::TextureId>) -> egui::Response {
    let bar = current();
    let ctx = ui.ctx().clone();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), bar.points()), egui::Sense::click_and_drag());
    let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let active = ctx.input(|i| i.viewport().focused.unwrap_or(true));
    let buttons = layout(r, &bar, Button::Minimize);
    let pointer = ctx.input(|i| i.pointer.hover_pos());
    let hover = pointer.and_then(|p| buttons.iter().find(|(_, br)| br.expand(2.0).contains(p)).map(|(b, _)| *b));
    let over = pointer.is_some_and(|p| buttons.iter().any(|(_, br)| br.expand(6.0).contains(p)));
    let pressed = ctx.input(|i| i.pointer.primary_down());
    paint(ui.painter(), r, &bar, &State { title, active, hover, over_buttons: over, pressed, maximized: max, floating: false, icon, minimize_is: Button::Minimize, fill: None, ink: None });
    for (b, br) in &buttons {
        let id = resp.id.with(("button", *b as u8));
        let r = ui.interact(*br, id, egui::Sense::click());
        if r.on_hover_text(button_label(*b, max, false)).clicked() {
            match b {
                Button::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                Button::Maximize => ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max)),
                Button::Minimize | Button::Float => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
            }
        }
    }
    if hover.is_none() {
        if resp.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if resp.double_clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
        }
    }
    resp
}

/// The button side and buttons for GTK (`gtk-decoration-layout`, GNOME's `button-layout`):
/// the icon or menu at the far end.
pub fn gtk_layout(bar: &Bar) -> String {
    let mut names = Vec::new();
    if bar.buttons.minimize {
        names.push("minimize");
    }
    if bar.buttons.maximize {
        names.push("maximize");
    }
    if bar.buttons.close {
        names.push("close");
    }
    match bar.side {
        Side::Right => format!("icon:{}", names.join(",")),
        Side::Left => {
            names.reverse();
            format!("{}:icon", names.join(","))
        }
    }
}

/// The same for KDE's window decorations (`ButtonsOnLeft`, `ButtonsOnRight`).
pub fn kde_layout(bar: &Bar) -> (String, String) {
    let mut s = String::new();
    if bar.buttons.minimize {
        s.push('I');
    }
    if bar.buttons.maximize {
        s.push('A');
    }
    if bar.buttons.close {
        s.push('X');
    }
    match bar.side {
        Side::Right => ("M".into(), s),
        Side::Left => (s.chars().rev().collect(), "M".into()),
    }
}

/// Tell GTK (GNOME's setting and GTK's settings files) and KDE (when it's used) the side and the
/// buttons while one is chosen; when neither is, put back what was there before.
pub fn toolkits(c: &Choice) {
    let home = crate::style::path().parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let kept = home.join("decorations-before");
    let cfg = rivet_xdg::places::config_home();
    let gtk = [cfg.join("gtk-3.0/settings.ini"), cfg.join("gtk-4.0/settings.ini")];
    let kwin = cfg.join("kwinrc");
    if c.for_toolkits() {
        let bar = c.bar(crate::style::desktop());
        // What was there first, once, to put back later.
        if !kept.exists() {
            let mut before = String::new();
            for (i, f) in gtk.iter().enumerate() {
                if let Some(v) = ini_get(f, "Settings", "gtk-decoration-layout") {
                    before.push_str(&format!("gtk{i}={v}\n"));
                }
            }
            if let Some(v) = gsettings_get() {
                before.push_str(&format!("gnome={v}\n"));
            }
            for k in ["ButtonsOnLeft", "ButtonsOnRight"] {
                if let Some(v) = ini_get(&kwin, "org.kde.kdecoration2", k) {
                    before.push_str(&format!("{k}={v}\n"));
                }
            }
            let _ = std::fs::create_dir_all(&home);
            let _ = std::fs::write(&kept, before);
        }
        let layout = gtk_layout(&bar);
        for f in &gtk {
            ini_set(f, "Settings", "gtk-decoration-layout", Some(&layout), true);
        }
        gsettings_set(Some(&format!("'{}'", layout.replace("icon", "appmenu"))));
        if kwin.exists() {
            let (l, r) = kde_layout(&bar);
            ini_set(&kwin, "org.kde.kdecoration2", "ButtonsOnLeft", Some(&l), false);
            ini_set(&kwin, "org.kde.kdecoration2", "ButtonsOnRight", Some(&r), false);
        }
        return;
    }
    let Ok(before) = std::fs::read_to_string(&kept) else { return };
    let was = |k: &str| before.lines().find_map(|l| l.strip_prefix(&format!("{k}="))).map(str::to_string);
    for (i, f) in gtk.iter().enumerate() {
        ini_set(f, "Settings", "gtk-decoration-layout", was(&format!("gtk{i}")).as_deref(), false);
    }
    gsettings_set(was("gnome").as_deref());
    if kwin.exists() {
        for k in ["ButtonsOnLeft", "ButtonsOnRight"] {
            ini_set(&kwin, "org.kde.kdecoration2", k, was(k).as_deref(), false);
        }
    }
    let _ = std::fs::remove_file(&kept);
}

fn gsettings() -> Option<std::process::Command> {
    let on_path = std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("gsettings").is_file()));
    if !on_path || std::env::var_os("RIVET_NO_TOOLKITS").is_some() {
        return None;
    }
    Some(std::process::Command::new("gsettings"))
}

fn gsettings_get() -> Option<String> {
    let out = gsettings()?.args(["get", "org.gnome.desktop.wm.preferences", "button-layout"]).stderr(std::process::Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|s| !s.is_empty())
}

fn gsettings_set(v: Option<&str>) {
    let Some(mut cmd) = gsettings() else { return };
    let cmd = match v {
        Some(v) => cmd.args(["set", "org.gnome.desktop.wm.preferences", "button-layout", v.trim_matches('\'')]),
        None => cmd.args(["reset", "org.gnome.desktop.wm.preferences", "button-layout"]),
    };
    let _ = cmd.stderr(std::process::Stdio::null()).status();
}

fn ini_get(path: &std::path::Path, section: &str, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut inside = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            inside = t == format!("[{section}]");
        } else if inside
            && let Some((k, v)) = t.split_once('=')
            && k.trim() == key
        {
            return Some(v.trim().to_string());
        }
    }
    None
}

/// Set `key` in `[section]` of an INI file, or take its line out (None), keeping every other
/// line. A file that isn't there is made only when `make`.
fn ini_set(path: &std::path::Path, section: &str, key: &str, value: Option<&str>, make: bool) {
    if std::env::var_os("RIVET_NO_TOOLKITS").is_some() {
        return;
    }
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) if make && value.is_some() => String::new(),
        Err(_) => return,
    };
    let new = with_ini_line(&text, section, key, value);
    if new == text {
        return;
    }
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let tmp = path.with_extension("rivet-decor.tmp");
    if std::fs::write(&tmp, &new).is_ok() && std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

/// An INI file's text with `key` in `[section]` set to `value` (None: its line taken out).
pub fn with_ini_line(text: &str, section: &str, key: &str, value: Option<&str>) -> String {
    let head = format!("[{section}]");
    let mut out: Vec<String> = Vec::new();
    let (mut inside, mut done, mut seen) = (false, false, false);
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            if inside
                && !done
                && let Some(v) = value
            {
                let at = out.iter().rposition(|l| !l.trim().is_empty()).map_or(0, |i| i + 1);
                out.insert(at, format!("{key}={v}"));
                done = true;
            }
            inside = t == head;
            seen |= inside;
        } else if inside && t.split_once('=').is_some_and(|(k, _)| k.trim() == key) {
            if let Some(v) = value.filter(|_| !done) {
                out.push(format!("{key}={v}"));
                done = true;
            }
            continue;
        }
        out.push(line.to_string());
    }
    if let Some(v) = value.filter(|_| !done) {
        if !seen {
            if out.last().is_some_and(|l| !l.trim().is_empty()) {
                out.push(String::new());
            }
            out.push(head);
        }
        out.push(format!("{key}={v}"));
    }
    if out.is_empty() { String::new() } else { out.join("\n") + "\n" }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a bar draws, as text to compare.
    fn drawn(style: Style, hover: Option<Button>) -> String {
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(Default::default(), |ui| {
            let p = ui.ctx().layer_painter(egui::LayerId::background());
            let s = State { title: "Files", active: true, hover, over_buttons: hover.is_some(), pressed: false, maximized: false, floating: false, icon: None, minimize_is: Button::Minimize, fill: None, ink: None };
            paint(&p, Rect::from_min_size(Pos2::ZERO, Vec2::new(480.0, 34.0)), &Bar::of(style), &s);
        });
        out.textures_delta.clear();
        format!("{:?}", out.shapes)
    }

    #[test]
    fn every_button_lights_up_under_the_pointer() {
        for style in Style::ALL {
            let still = drawn(style, None);
            for b in [Button::Close, Button::Maximize, Button::Minimize] {
                assert_ne!(drawn(style, Some(b)), still, "{style:?}: {b:?} shows no hover");
            }
        }
    }

    #[test]
    fn choices_round_trip() {
        let c = Choice { side: Some(Side::Left), buttons: Some(Buttons { minimize: false, maximize: true, close: true }), look: Some(Look::Lights), align: None, height: Some(Height::Tall), icon: Some(false), unfocused: Some(Unfocused::Hide) };
        let text = with_choice("style=retro\nglow=on\n", &c);
        assert!(text.starts_with("style=retro\nglow=on\n"));
        assert_eq!(parse(&text), c);
        // Back to the style's: the lines go, the rest stays.
        assert_eq!(with_choice(&text, &Choice::default()), "style=retro\nglow=on\n");
        let none = Choice { buttons: Some(Buttons { minimize: false, maximize: false, close: false }), ..Default::default() };
        assert_eq!(parse(&with_choice("", &none)), none);
    }

    #[test]
    fn each_style_carries_its_own() {
        let looks: Vec<Look> = Style::ALL.iter().map(|s| Bar::of(*s).look).collect();
        assert_eq!(looks, vec![Look::Circles, Look::Boxes, Look::Pill, Look::Bevels]);
        let c = Choice { look: Some(Look::Lights), ..Default::default() };
        assert_eq!(c.bar(Style::Retro).look, Look::Lights);
        assert_eq!(c.bar(Style::Retro).align, Align::Left);
    }

    #[test]
    fn toolkit_layouts() {
        let mut b = Bar::of(Style::Modern);
        assert_eq!(gtk_layout(&b), "icon:minimize,maximize,close");
        assert_eq!(kde_layout(&b), ("M".into(), "IAX".into()));
        b.side = Side::Left;
        b.buttons.minimize = false;
        assert_eq!(gtk_layout(&b), "close,maximize:icon");
        assert_eq!(kde_layout(&b), ("XA".into(), "M".into()));
    }

    #[test]
    fn ini_lines() {
        let t = "[Settings]\ngtk-theme-name=Adwaita\n\n[Other]\na=b\n";
        let set = with_ini_line(t, "Settings", "gtk-decoration-layout", Some("icon:close"));
        assert_eq!(set, "[Settings]\ngtk-theme-name=Adwaita\ngtk-decoration-layout=icon:close\n\n[Other]\na=b\n");
        assert_eq!(with_ini_line(&set, "Settings", "gtk-decoration-layout", None), "[Settings]\ngtk-theme-name=Adwaita\n\n[Other]\na=b\n");
        assert_eq!(with_ini_line("", "Settings", "k", Some("v")), "[Settings]\nk=v\n");
    }

    #[test]
    fn buttons_sit_evenly_on_whole_points() {
        for style in Style::ALL {
            for &look in Look::ALL {
                for &height in Height::ALL {
                    let bar = Bar { look, height, ..Bar::of(style) };
                    let whole = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, bar.points()));
                    let placed = layout(whole, &bar, Button::Minimize);
                    let r = content(whole);
                    let gaps: Vec<f32> = placed.windows(2).map(|w| w[0].1.left() - w[1].1.right()).collect();
                    assert!(gaps.windows(2).all(|g| g[0] == g[1]), "{look:?} {height:?}: {gaps:?}");
                    for (_, b) in &placed {
                        assert_eq!(b.min, b.min.round(), "{look:?} {height:?}");
                        assert_eq!(b.top() - r.top(), r.bottom() - b.bottom(), "{look:?} {height:?}");
                    }
                    let edge = r.right() - placed[0].1.right();
                    assert!(look == Look::Glyphs || edge >= placed[0].1.top().max(8.0), "{look:?} {height:?}: {edge}");
                }
            }
        }
    }

    #[test]
    fn symbols_stand_out() {
        for bg in [Color32::BLACK, Color32::from_gray(48), Color32::from_gray(128), Color32::from_gray(235), Color32::WHITE, YELLOW, GREEN, RED] {
            for color in [Color32::from_gray(90), Color32::from_gray(200), RED, YELLOW, GREEN, bg] {
                assert!(crate::theme::contrast(seen(color, bg), bg) >= 3.0, "{color:?} on {bg:?}");
            }
        }
    }

    #[test]
    fn buttons_mirror() {
        let r = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 32.0));
        let mut bar = Bar::of(Style::Modern);
        let right = layout(r, &bar, Button::Minimize);
        assert_eq!(right.iter().map(|b| b.0).collect::<Vec<_>>(), vec![Button::Close, Button::Maximize, Button::Minimize]);
        assert!(right[0].1.right() <= r.right() && right[0].1.left() > right[1].1.left());
        bar.side = Side::Left;
        let left = layout(r, &bar, Button::Minimize);
        assert!(left[0].1.left() >= r.left() && left[0].1.right() < left[1].1.left());
        assert_eq!(left.iter().map(|b| b.0).collect::<Vec<_>>(), vec![Button::Close, Button::Minimize, Button::Maximize]);
    }
}
