//! Rivet's own symbols, painted with egui shapes so they are sharp at any size, take the theme's
//! colors and look the same under every icon theme: the transport buttons of a player, the
//! steps of a viewer, the close, find, zoom and turn of any window. One set, one line weight
//! ([`weight`], heavier in Retro), so a play button in Cinema and one on the lock screen match.
//!
//! [`paint`] draws one into a rect; [`show`] lays one out in a ui; a toolbar button takes one
//! through [`crate::toolbar::icon_button`].

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2};

/// A symbol in the set. Each fills the square it is given, centered, with a little room round it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Glyph {
    Play,
    Pause,
    Stop,
    Record,
    Previous,
    Next,
    Back,
    Forward,
    Up,
    Down,
    Close,
    Add,
    Remove,
    Check,
    /// Three dots in a row: more of what is here.
    More,
    /// Three bars: the window's menu.
    Menu,
    Find,
    ZoomIn,
    ZoomOut,
    RotateLeft,
    RotateRight,
    Flip,
    Refresh,
    Undo,
    Redo,
    /// A folder open with a page coming out of it: open a file.
    Open,
    Save,
    Copy,
    Trash,
    Crop,
    Picture,
    Info,
    Sidebar,
    Fullscreen,
    Windowed,
    /// A speaker, with no wave, one or two (0, 1, 2).
    Volume(u8),
    Muted,
    Repeat,
    RepeatOne,
    Shuffle,
    Queue,
    /// A small window over a big one: kept on top.
    OnTop,
    Music,
    Subtitles,
    Print,
    Settings,
    Lock,
    Power,
    /// Suspend.
    Moon,
    /// A page of a calendar: a date, a due date, an event.
    Calendar,
    /// A keyboard: shortcuts, the Keyboard page.
    Keyboard,
    /// A box with a tick: a yes-or-no value.
    CheckBox,
    /// A T: a text value.
    Text,
    /// A #: a number.
    Number,
    /// Three bulleted lines: a list.
    List,
    /// One pane: nothing split.
    PaneOne,
    /// A pane split in two side by side: a new pane.
    PaneSplit,
    /// Panes: a tall one on the left, the rest stacked on the right.
    PaneTall,
    /// Panes: a wide one on top, the rest side by side under it.
    PaneFat,
    /// Panes in a grid.
    PaneGrid,
    /// Panes in columns.
    PaneColumns,
    /// Panes in rows.
    PaneRows,
    /// One page between the edges of the view: a page at a time, not a scroll.
    SinglePage,
    /// A page half dark: light text on dark pages.
    DarkPage,
}

impl Glyph {
    /// Every symbol, in the order a sheet of them is drawn.
    pub const ALL: [Glyph; 66] = [
        Glyph::Play,
        Glyph::Pause,
        Glyph::Stop,
        Glyph::Record,
        Glyph::Previous,
        Glyph::Next,
        Glyph::Back,
        Glyph::Forward,
        Glyph::Up,
        Glyph::Down,
        Glyph::Close,
        Glyph::Add,
        Glyph::Remove,
        Glyph::Check,
        Glyph::More,
        Glyph::Menu,
        Glyph::Find,
        Glyph::ZoomIn,
        Glyph::ZoomOut,
        Glyph::RotateLeft,
        Glyph::RotateRight,
        Glyph::Flip,
        Glyph::Refresh,
        Glyph::Undo,
        Glyph::Redo,
        Glyph::Open,
        Glyph::Save,
        Glyph::Copy,
        Glyph::Trash,
        Glyph::Crop,
        Glyph::Picture,
        Glyph::Info,
        Glyph::Sidebar,
        Glyph::Fullscreen,
        Glyph::Windowed,
        Glyph::Volume(0),
        Glyph::Volume(1),
        Glyph::Volume(2),
        Glyph::Muted,
        Glyph::Repeat,
        Glyph::RepeatOne,
        Glyph::Shuffle,
        Glyph::Queue,
        Glyph::OnTop,
        Glyph::Music,
        Glyph::Subtitles,
        Glyph::Print,
        Glyph::Settings,
        Glyph::Lock,
        Glyph::Power,
        Glyph::Moon,
        Glyph::Calendar,
        Glyph::Keyboard,
        Glyph::CheckBox,
        Glyph::Text,
        Glyph::Number,
        Glyph::List,
        Glyph::PaneOne,
        Glyph::PaneSplit,
        Glyph::PaneTall,
        Glyph::PaneFat,
        Glyph::PaneGrid,
        Glyph::PaneColumns,
        Glyph::PaneRows,
        Glyph::SinglePage,
        Glyph::DarkPage,
    ];

    /// What it is called: a screen reader's name for a button with no tooltip of its own, and
    /// the label on a sheet of them.
    pub fn name(self) -> &'static str {
        match self {
            Glyph::Play => "Play",
            Glyph::Pause => "Pause",
            Glyph::Stop => "Stop",
            Glyph::Record => "Record",
            Glyph::Previous => "Previous",
            Glyph::Next => "Next",
            Glyph::Back => "Back",
            Glyph::Forward => "Forward",
            Glyph::Up => "Up",
            Glyph::Down => "Down",
            Glyph::Close => "Close",
            Glyph::Add => "Add",
            Glyph::Remove => "Remove",
            Glyph::Check => "Done",
            Glyph::More => "More",
            Glyph::Menu => "Menu",
            Glyph::Find => "Find",
            Glyph::ZoomIn => "Zoom In",
            Glyph::ZoomOut => "Zoom Out",
            Glyph::RotateLeft => "Turn Left",
            Glyph::RotateRight => "Turn Right",
            Glyph::Flip => "Flip",
            Glyph::Refresh => "Refresh",
            Glyph::Undo => "Undo",
            Glyph::Redo => "Redo",
            Glyph::Open => "Open",
            Glyph::Save => "Save",
            Glyph::Copy => "Copy",
            Glyph::Trash => "Move to Trash",
            Glyph::Crop => "Crop",
            Glyph::Picture => "Picture",
            Glyph::Info => "Details",
            Glyph::Sidebar => "Sidebar",
            Glyph::Fullscreen => "Full Screen",
            Glyph::Windowed => "Leave Full Screen",
            Glyph::Volume(_) => "Volume",
            Glyph::Muted => "Muted",
            Glyph::Repeat => "Repeat",
            Glyph::RepeatOne => "Repeat One",
            Glyph::Shuffle => "Shuffle",
            Glyph::Queue => "Queue",
            Glyph::OnTop => "Keep on Top",
            Glyph::Music => "Music",
            Glyph::Subtitles => "Subtitles",
            Glyph::Print => "Print",
            Glyph::Settings => "Preferences",
            Glyph::Lock => "Lock",
            Glyph::Power => "Shut Down",
            Glyph::Moon => "Suspend",
            Glyph::Calendar => "Date",
            Glyph::Keyboard => "Keyboard",
            Glyph::CheckBox => "Yes or No",
            Glyph::Text => "Text",
            Glyph::Number => "Number",
            Glyph::List => "List",
            Glyph::PaneOne => "One Pane",
            Glyph::PaneSplit => "New Pane",
            Glyph::PaneTall => "Tall",
            Glyph::PaneFat => "Wide",
            Glyph::PaneGrid => "Grid",
            Glyph::PaneColumns => "Side by Side",
            Glyph::PaneRows => "Stacked",
            Glyph::SinglePage => "Single Page",
            Glyph::DarkPage => "Dark Pages",
        }
    }
}

impl Glyph {
    /// The icon from Rivet's icon family that draws it (`crate::icon`). Glyphs without one are
    /// still painted here until their group is drawn (plans/icons.md, phase 2).
    pub fn family(self) -> Option<crate::icon::Icon> {
        use crate::icon::Icon;
        Some(match self {
            Glyph::Back => Icon::Back,
            Glyph::Forward => Icon::Forward,
            Glyph::Close => Icon::Close,
            Glyph::Add => Icon::Add,
            Glyph::Menu => Icon::Menu,
            Glyph::Find => Icon::Search,
            Glyph::ZoomIn => Icon::ZoomIn,
            Glyph::Open => Icon::Open,
            Glyph::Save => Icon::Save,
            Glyph::Trash => Icon::Trash,
            Glyph::Settings => Icon::Settings,
            Glyph::Play => Icon::Play,
            Glyph::Pause => Icon::Pause,
            Glyph::Picture => Icon::Picture,
            Glyph::Music => Icon::Music,
            Glyph::Calendar => Icon::Calendar,
            Glyph::Up => Icon::Up,
            Glyph::Down => Icon::Down,
            Glyph::Remove => Icon::Remove,
            Glyph::Check => Icon::Check,
            Glyph::More => Icon::More,
            Glyph::ZoomOut => Icon::ZoomOut,
            Glyph::RotateLeft => Icon::RotateLeft,
            Glyph::RotateRight => Icon::RotateRight,
            Glyph::Flip => Icon::Flip,
            Glyph::Refresh => Icon::Refresh,
            Glyph::Undo => Icon::Undo,
            Glyph::Redo => Icon::Redo,
            Glyph::Copy => Icon::Copy,
            Glyph::Crop => Icon::Crop,
            Glyph::Info => Icon::Info,
            Glyph::Sidebar => Icon::Sidebar,
            Glyph::Fullscreen => Icon::Fullscreen,
            Glyph::Windowed => Icon::Windowed,
            Glyph::OnTop => Icon::OnTop,
            Glyph::Keyboard => Icon::Keyboard,
            Glyph::CheckBox => Icon::Checkbox,
            Glyph::Text => Icon::Text,
            Glyph::Number => Icon::Number,
            Glyph::List => Icon::List,
            Glyph::PaneOne => Icon::PaneOne,
            Glyph::PaneSplit => Icon::PaneSplit,
            Glyph::PaneTall => Icon::PaneTall,
            Glyph::PaneFat => Icon::PaneWide,
            Glyph::PaneGrid => Icon::PaneGrid,
            Glyph::PaneColumns => Icon::PaneColumns,
            Glyph::PaneRows => Icon::PaneRows,
            Glyph::Stop => Icon::Stop,
            Glyph::Record => Icon::Record,
            Glyph::Previous => Icon::Previous,
            Glyph::Next => Icon::Next,
            Glyph::Volume(0) => Icon::VolumeLow,
            Glyph::Volume(1) => Icon::VolumeMedium,
            Glyph::Volume(_) => Icon::VolumeHigh,
            Glyph::Muted => Icon::VolumeMuted,
            Glyph::Repeat => Icon::Repeat,
            Glyph::RepeatOne => Icon::RepeatOne,
            Glyph::Shuffle => Icon::Shuffle,
            Glyph::Queue => Icon::Queue,
            Glyph::Subtitles => Icon::Subtitles,
            Glyph::Moon => Icon::NightLight,
            Glyph::Lock => Icon::Lock,
            Glyph::Power => Icon::Power,
            _ => return None,
        })
    }
}

/// The usual size of a symbol on a button, in points.
pub const SIZE: f32 = 16.0;

/// The line weight for a symbol `size` points across: a little under a tenth of it and never
/// thinner than 1.4, so a small one stays crisp. Retro draws a fifth heavier, as its ink does.
pub fn weight(size: f32) -> f32 {
    let w = (size / 11.0).max(1.4);
    if crate::theme::retro() { w * 1.2 } else { w }
}

/// Lay out a symbol `size` points square in `ui`, in the text color, and give its response
/// (hover only).
pub fn show(ui: &mut egui::Ui, g: Glyph, size: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint(ui.painter(), r, g, ui.visuals().text_color());
    resp
}

/// Paint `g` in `color`, as big as fits in `r` (kept square, centered).
pub fn paint(p: &Painter, r: Rect, g: Glyph, color: Color32) {
    paint_active(p, r, g, color, false);
}

/// [`paint`] on an active item (a pressed or selected button), which the icon family marks with
/// a stronger second tone.
pub fn paint_active(p: &Painter, r: Rect, g: Glyph, color: Color32, active: bool) {
    match g.family() {
        Some(icon) => crate::icon::paint(p, r, icon, color, active),
        None => paint_weighted(p, r, g, color, weight(r.width().min(r.height()))),
    }
}

/// [`paint`] with a line weight of its own, for a surface drawn without the theme (a
/// compositor's title bar, a picture saved to a file).
pub fn paint_weighted(p: &Painter, r: Rect, g: Glyph, c: Color32, w: f32) {
    let s = r.width().min(r.height());
    let o = r.center();
    // Points in a square from -1 to 1 across the symbol, y down.
    let at = |x: f32, y: f32| o + Vec2::new(x, y) * (s / 2.0);
    let line = Stroke::new(w, c);
    let poly = |pts: &[(f32, f32)]| Shape::line(pts.iter().map(|&(x, y)| at(x, y)).collect(), line);
    let closed = |pts: &[(f32, f32)]| Shape::closed_line(pts.iter().map(|&(x, y)| at(x, y)).collect(), line);
    let fill = |pts: &[(f32, f32)]| Shape::convex_polygon(pts.iter().map(|&(x, y)| at(x, y)).collect(), c, Stroke::NONE);
    let bar = |x0: f32, y0: f32, x1: f32, y1: f32| Shape::rect_filled(Rect::from_two_pos(at(x0, y0), at(x1, y1)), s * 0.05, c);
    let frame = |x0: f32, y0: f32, x1: f32, y1: f32| Shape::rect_stroke(Rect::from_two_pos(at(x0, y0), at(x1, y1)), s * 0.08, line, egui::StrokeKind::Middle);
    let dot = |x: f32, y: f32, rad: f32| Shape::circle_filled(at(x, y), rad * s / 2.0, c);
    let ring = |x: f32, y: f32, rad: f32| Shape::circle_stroke(at(x, y), rad * s / 2.0, line);
    // An arc round (x, y), from one angle to another in degrees, clockwise from three o'clock.
    let arc_pts = |x: f32, y: f32, rad: f32, from: f32, to: f32| -> Vec<Pos2> {
        let n = (((to - from).abs() / 12.0).ceil() as usize).max(4);
        (0..=n).map(|i| from + (to - from) * i as f32 / n as f32).map(|a| at(x + rad * a.to_radians().cos(), y + rad * a.to_radians().sin())).collect()
    };
    let arc = |x: f32, y: f32, rad: f32, from: f32, to: f32| Shape::line(arc_pts(x, y, rad, from, to), line);
    // An open arrowhead at `tip`, pointing along `dir`.
    let head = |tip: Pos2, dir: Vec2| {
        let d = dir.normalized() * (s * 0.2);
        let n = d.rot90();
        Shape::line(vec![tip - d + n, tip, tip - d - n], line)
    };
    // An arc ending in an arrowhead, its tip on the arc's last point and pointing the way it goes.
    let arrow_arc = |x: f32, y: f32, rad: f32, from: f32, to: f32| -> [Shape; 2] {
        let pts = arc_pts(x, y, rad, from, to);
        let (a, b) = (pts[pts.len() - 2], pts[pts.len() - 1]);
        [Shape::line(pts, line), head(b, b - a)]
    };
    let add = |shape: Shape| {
        p.add(shape);
    };
    match g {
        Glyph::Play => add(fill(&[(-0.55, -0.75), (0.8, 0.0), (-0.55, 0.75)])),
        Glyph::Pause => {
            add(bar(-0.6, -0.7, -0.18, 0.7));
            add(bar(0.18, -0.7, 0.6, 0.7));
        }
        Glyph::Stop => add(bar(-0.62, -0.62, 0.62, 0.62)),
        Glyph::Record => add(dot(0.0, 0.0, 0.62)),
        Glyph::Previous => {
            add(bar(-0.75, -0.65, -0.5, 0.65));
            add(fill(&[(0.72, -0.65), (0.72, 0.65), (-0.38, 0.0)]));
        }
        Glyph::Next => {
            add(bar(0.5, -0.65, 0.75, 0.65));
            add(fill(&[(-0.72, -0.65), (0.38, 0.0), (-0.72, 0.65)]));
        }
        Glyph::Back | Glyph::Forward | Glyph::Up | Glyph::Down => {
            let d = match g {
                Glyph::Back => Vec2::new(-1.0, 0.0),
                Glyph::Forward => Vec2::new(1.0, 0.0),
                Glyph::Up => Vec2::new(0.0, -1.0),
                _ => Vec2::new(0.0, 1.0),
            };
            let (tip, tail) = (at(d.x * 0.72, d.y * 0.72), at(-d.x * 0.72, -d.y * 0.72));
            add(Shape::line_segment([tail, tip], line));
            add(head(tip, d));
        }
        Glyph::Close => {
            add(poly(&[(-0.58, -0.58), (0.58, 0.58)]));
            add(poly(&[(-0.58, 0.58), (0.58, -0.58)]));
        }
        Glyph::Add => {
            add(poly(&[(-0.7, 0.0), (0.7, 0.0)]));
            add(poly(&[(0.0, -0.7), (0.0, 0.7)]));
        }
        Glyph::Remove => add(poly(&[(-0.7, 0.0), (0.7, 0.0)])),
        Glyph::Check => add(poly(&[(-0.7, 0.05), (-0.22, 0.52), (0.72, -0.5)])),
        Glyph::More => {
            for x in [-0.6, 0.0, 0.6] {
                add(dot(x, 0.0, 0.14));
            }
        }
        Glyph::Menu => {
            for y in [-0.55, 0.0, 0.55] {
                add(poly(&[(-0.8, y), (0.8, y)]));
            }
        }
        Glyph::Find | Glyph::ZoomIn | Glyph::ZoomOut => {
            let (x, y, rad) = (-0.17, -0.17, 0.55);
            add(ring(x, y, rad));
            add(Shape::line_segment([at(0.24, 0.24), at(0.78, 0.78)], Stroke::new(w * 1.25, c)));
            if g != Glyph::Find {
                add(poly(&[(x - 0.27, y), (x + 0.27, y)]));
                if g == Glyph::ZoomIn {
                    add(poly(&[(x, y - 0.27), (x, y + 0.27)]));
                }
            }
        }
        Glyph::RotateRight | Glyph::RotateLeft => {
            let (from, to) = if g == Glyph::RotateRight { (160.0, 400.0) } else { (20.0, -220.0) };
            let [a, b] = arrow_arc(0.0, 0.08, 0.62, from, to);
            add(a);
            add(b);
        }
        Glyph::Refresh => {
            for (from, to) in [(200.0, 340.0), (20.0, 160.0)] {
                let [a, b] = arrow_arc(0.0, 0.0, 0.66, from, to);
                add(a);
                add(b);
            }
        }
        Glyph::Undo | Glyph::Redo => {
            // Undo turns back to the left; Redo is it seen in a mirror.
            let m = if g == Glyph::Undo { 1.0 } else { -1.0 };
            let (to, back) = if m > 0.0 { (-90.0, 90.0) } else { (270.0, 90.0) };
            add(arc(0.15 * m, 0.2, 0.5, to, back));
            add(poly(&[(0.15 * m, -0.3), (-0.72 * m, -0.3)]));
            add(poly(&[(0.15 * m, 0.7), (-0.3 * m, 0.7)]));
            add(head(at(-0.72 * m, -0.3), Vec2::new(-m, 0.0)));
        }
        Glyph::Flip => {
            add(poly(&[(0.0, -0.85), (0.0, -0.55)]));
            add(poly(&[(0.0, -0.25), (0.0, 0.25)]));
            add(poly(&[(0.0, 0.55), (0.0, 0.85)]));
            add(fill(&[(-0.2, -0.6), (-0.2, 0.6), (-0.85, 0.6)]));
            add(closed(&[(0.2, -0.6), (0.85, 0.6), (0.2, 0.6)]));
        }
        Glyph::Open => {
            add(poly(&[(-0.85, 0.75), (-0.85, -0.62), (-0.52, -0.62), (-0.4, -0.48), (-0.3, -0.48)]));
            add(poly(&[(0.42, -0.48), (0.68, -0.48), (0.68, 0.02)]));
            add(poly(&[(-0.3, 0.02), (-0.3, -0.88), (0.18, -0.88), (0.42, -0.64), (0.42, 0.02)]));
            add(closed(&[(-0.85, 0.75), (-0.58, 0.02), (0.95, 0.02), (0.68, 0.75)]));
        }
        Glyph::SinglePage => {
            add(frame(-0.48, -0.6, 0.48, 0.6));
            add(poly(&[(-0.85, -0.88), (0.85, -0.88)]));
            add(poly(&[(-0.85, 0.88), (0.85, 0.88)]));
        }
        Glyph::DarkPage => {
            add(fill(&[(0.0, -0.85), (0.25, -0.85), (0.65, -0.45), (0.65, 0.85), (0.0, 0.85)]));
            add(closed(&[(-0.65, -0.85), (0.25, -0.85), (0.65, -0.45), (0.65, 0.85), (-0.65, 0.85)]));
        }
        Glyph::Save => {
            add(poly(&[(0.0, -0.82), (0.0, 0.25)]));
            add(head(at(0.0, 0.25), Vec2::Y));
            add(poly(&[(-0.8, 0.15), (-0.8, 0.75), (0.8, 0.75), (0.8, 0.15)]));
        }
        Glyph::Copy => {
            add(frame(-0.75, -0.35, 0.35, 0.8));
            add(poly(&[(-0.35, -0.55), (-0.35, -0.8), (0.75, -0.8), (0.75, 0.4), (0.55, 0.4)]));
        }
        Glyph::Trash => {
            add(poly(&[(-0.8, -0.55), (0.8, -0.55)]));
            add(poly(&[(-0.25, -0.55), (-0.25, -0.8), (0.25, -0.8), (0.25, -0.55)]));
            add(poly(&[(-0.6, -0.55), (-0.48, 0.8), (0.48, 0.8), (0.6, -0.55)]));
            add(poly(&[(-0.15, -0.25), (-0.15, 0.5)]));
            add(poly(&[(0.15, -0.25), (0.15, 0.5)]));
        }
        Glyph::Crop => {
            add(poly(&[(-0.45, -0.85), (-0.45, 0.45), (0.85, 0.45)]));
            add(poly(&[(-0.85, -0.45), (0.45, -0.45), (0.45, 0.85)]));
        }
        Glyph::Picture => {
            add(frame(-0.85, -0.7, 0.85, 0.7));
            add(dot(0.4, -0.28, 0.15));
            add(poly(&[(-0.85, 0.55), (-0.3, -0.05), (0.15, 0.4), (0.4, 0.15), (0.85, 0.6)]));
        }
        Glyph::Info => {
            add(ring(0.0, 0.0, 0.82));
            add(dot(0.0, -0.38, 0.11));
            add(poly(&[(0.0, -0.08), (0.0, 0.45)]));
        }
        Glyph::Sidebar => {
            add(frame(-0.85, -0.7, 0.85, 0.7));
            add(poly(&[(-0.3, -0.7), (-0.3, 0.7)]));
        }
        Glyph::Fullscreen | Glyph::Windowed => {
            let out = g == Glyph::Fullscreen;
            for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                if out {
                    add(poly(&[(sx * 0.78, sy * 0.3), (sx * 0.78, sy * 0.78), (sx * 0.3, sy * 0.78)]));
                } else {
                    add(poly(&[(sx * 0.28, sy * 0.78), (sx * 0.28, sy * 0.28), (sx * 0.78, sy * 0.28)]));
                }
            }
        }
        Glyph::Volume(_) | Glyph::Muted => {
            add(bar(-0.82, -0.28, -0.45, 0.28));
            add(fill(&[(-0.52, -0.28), (-0.05, -0.72), (-0.05, 0.72), (-0.52, 0.28)]));
            match g {
                Glyph::Muted => {
                    add(poly(&[(0.3, -0.3), (0.82, 0.3)]));
                    add(poly(&[(0.3, 0.3), (0.82, -0.3)]));
                }
                Glyph::Volume(level) => {
                    for (i, rad) in [0.38f32, 0.72].into_iter().enumerate() {
                        if usize::from(level) > i {
                            add(arc(-0.05, 0.0, rad, -45.0, 45.0));
                        }
                    }
                }
                _ => {}
            }
        }
        Glyph::Repeat | Glyph::RepeatOne => {
            add(poly(&[(-0.75, 0.15), (-0.75, -0.38), (0.72, -0.38)]));
            add(head(at(0.75, -0.38), Vec2::X));
            add(poly(&[(0.75, -0.15), (0.75, 0.38), (-0.72, 0.38)]));
            add(head(at(-0.75, 0.38), -Vec2::X));
            if g == Glyph::RepeatOne {
                add(poly(&[(-0.1, -0.06), (0.04, -0.16), (0.04, 0.16)]));
            }
        }
        Glyph::Shuffle => {
            add(poly(&[(-0.8, -0.45), (-0.35, -0.45), (0.3, 0.45), (0.78, 0.45)]));
            add(head(at(0.8, 0.45), Vec2::X));
            add(poly(&[(-0.8, 0.45), (-0.35, 0.45), (0.3, -0.45), (0.78, -0.45)]));
            add(head(at(0.8, -0.45), Vec2::X));
        }
        Glyph::Queue => {
            for y in [-0.55, 0.0, 0.55] {
                add(dot(-0.7, y, 0.11));
                add(poly(&[(-0.4, y), (0.8, y)]));
            }
        }
        Glyph::OnTop => {
            add(frame(-0.85, -0.2, 0.4, 0.8));
            add(bar(-0.1, -0.8, 0.85, 0.1));
        }
        Glyph::Music => {
            add(dot(-0.45, 0.52, 0.26));
            add(dot(0.5, 0.38, 0.26));
            add(poly(&[(-0.21, 0.52), (-0.21, -0.55)]));
            add(poly(&[(0.74, 0.38), (0.74, -0.72)]));
            add(Shape::line_segment([at(-0.21, -0.55), at(0.74, -0.72)], Stroke::new(w * 1.8, c)));
        }
        Glyph::Subtitles => {
            add(frame(-0.85, -0.65, 0.85, 0.65));
            add(poly(&[(-0.5, 0.05), (0.5, 0.05)]));
            add(poly(&[(-0.5, 0.35), (0.15, 0.35)]));
        }
        Glyph::Print => {
            add(poly(&[(-0.45, -0.25), (-0.45, -0.8), (0.45, -0.8), (0.45, -0.25)]));
            add(closed(&[(-0.85, -0.25), (0.85, -0.25), (0.85, 0.45), (-0.85, 0.45)]));
            add(frame(-0.45, 0.2, 0.45, 0.82));
        }
        Glyph::Settings => {
            add(ring(0.0, 0.0, 0.5));
            add(ring(0.0, 0.0, 0.18));
            for i in 0..8 {
                let a = (i as f32 * 45.0).to_radians();
                let d = Vec2::new(a.cos(), a.sin());
                add(Shape::line_segment([at(d.x * 0.52, d.y * 0.52), at(d.x * 0.8, d.y * 0.8)], Stroke::new(w * 1.6, c)));
            }
        }
        Glyph::Lock => {
            add(frame(-0.65, -0.1, 0.65, 0.8));
            add(Shape::line([vec![at(-0.38, -0.1)], arc_pts(0.0, -0.4, 0.38, 180.0, 360.0), vec![at(0.38, -0.1)]].concat(), line));
            add(dot(0.0, 0.35, 0.1));
        }
        Glyph::Power => {
            add(arc(0.0, 0.08, 0.68, -60.0, 240.0));
            add(poly(&[(0.0, -0.85), (0.0, -0.05)]));
        }
        Glyph::Moon => {
            // The edge of a disc with a smaller disc taken out of its upper right.
            let (big, small, d, toward) = (0.72f32, 0.58f32, 0.5f32, -40.0f32);
            let cos_a = ((big * big + d * d - small * small) / (2.0 * big * d)).clamp(-1.0, 1.0);
            let cos_b = ((small * small + d * d - big * big) / (2.0 * small * d)).clamp(-1.0, 1.0);
            let (a, b) = (cos_a.acos().to_degrees(), cos_b.acos().to_degrees());
            let (cx, cy) = (d * toward.to_radians().cos(), d * toward.to_radians().sin());
            let mut pts = arc_pts(0.0, 0.0, big, toward + a, toward + 360.0 - a);
            pts.extend(arc_pts(cx, cy, small, toward + 180.0 + b, toward + 180.0 - b));
            add(Shape::closed_line(pts, line));
        }
        Glyph::Calendar => {
            add(frame(-0.82, -0.62, 0.82, 0.82));
            add(poly(&[(-0.82, -0.2), (0.82, -0.2)]));
            add(poly(&[(-0.4, -0.88), (-0.4, -0.42)]));
            add(poly(&[(0.4, -0.88), (0.4, -0.42)]));
        }
        Glyph::Keyboard => {
            add(frame(-0.9, -0.55, 0.9, 0.55));
            for y in [-0.22, 0.05] {
                for x in [-0.55, -0.18, 0.18, 0.55] {
                    add(dot(x, y, 0.08));
                }
            }
            add(poly(&[(-0.4, 0.3), (0.4, 0.3)]));
        }
        Glyph::CheckBox => {
            add(frame(-0.75, -0.75, 0.75, 0.75));
            add(poly(&[(-0.4, 0.0), (-0.1, 0.32), (0.42, -0.3)]));
        }
        Glyph::Text => {
            add(poly(&[(-0.65, -0.7), (0.65, -0.7)]));
            add(poly(&[(0.0, -0.7), (0.0, 0.75)]));
        }
        Glyph::Number => {
            add(poly(&[(-0.25, -0.75), (-0.4, 0.75)]));
            add(poly(&[(0.38, -0.75), (0.23, 0.75)]));
            add(poly(&[(-0.7, -0.28), (0.72, -0.28)]));
            add(poly(&[(-0.75, 0.28), (0.67, 0.28)]));
        }
        Glyph::List => {
            for y in [-0.55, 0.0, 0.55] {
                add(dot(-0.7, y, 0.11));
                add(poly(&[(-0.38, y), (0.8, y)]));
            }
        }
        Glyph::PaneOne | Glyph::PaneSplit | Glyph::PaneTall | Glyph::PaneFat | Glyph::PaneGrid | Glyph::PaneColumns | Glyph::PaneRows => {
            let (l, t, r, b) = (-0.88, -0.7, 0.88, 0.7);
            add(frame(l, t, r, b));
            let v = |x: f32, y0: f32, y1: f32| poly(&[(x, y0), (x, y1)]);
            let h = |y: f32, x0: f32, x1: f32| poly(&[(x0, y), (x1, y)]);
            match g {
                Glyph::PaneSplit => add(v(0.0, t, b)),
                Glyph::PaneTall => {
                    add(v(0.0, t, b));
                    add(h(0.0, 0.0, r));
                }
                Glyph::PaneFat => {
                    add(h(0.0, l, r));
                    add(v(0.0, 0.0, b));
                }
                Glyph::PaneGrid => {
                    add(v(0.0, t, b));
                    add(h(0.0, l, r));
                }
                Glyph::PaneColumns => {
                    add(v(l + (r - l) / 3.0, t, b));
                    add(v(l + (r - l) * 2.0 / 3.0, t, b));
                }
                Glyph::PaneRows => {
                    add(h(t + (b - t) / 3.0, l, r));
                    add(h(t + (b - t) * 2.0 / 3.0, l, r));
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shapes(g: Glyph, rect: Rect) -> Vec<Shape> {
        let ctx = egui::Context::default();
        let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("glyph-test"));
        let mut out = Vec::new();
        let mut full = ctx.run_ui(Default::default(), |ui| {
            let p = Painter::new(ui.ctx().clone(), layer, Rect::EVERYTHING);
            paint(&p, rect, g, Color32::WHITE);
            out = ui.ctx().graphics(|gr| gr.get(layer).map(|l| l.all_entries().map(|c| c.shape.clone()).collect()).unwrap_or_default());
        });
        full.textures_delta.clear();
        out
    }

    #[test]
    fn every_glyph_draws_inside_its_square() {
        for g in Glyph::ALL {
            for size in [12.0f32, 16.0, 32.0] {
                let rect = Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::splat(size));
                let drawn = shapes(g, rect);
                assert!(!drawn.is_empty(), "{g:?} draws nothing");
                // A line's weight may reach a little past the square, never more.
                let slack = weight(size) * 1.8;
                for s in drawn {
                    let b = s.visual_bounding_rect();
                    assert!(rect.expand(slack).contains_rect(b), "{g:?} at {size}: {b:?} is outside {rect:?}");
                }
            }
        }
    }

    #[test]
    fn every_glyph_has_a_name_and_is_listed_once() {
        for g in Glyph::ALL {
            assert!(!g.name().is_empty());
            assert_eq!(Glyph::ALL.iter().filter(|x| **x == g).count(), 1, "{g:?} is listed twice");
        }
    }

    #[test]
    fn small_symbols_keep_a_readable_line() {
        assert!(weight(8.0) >= 1.4);
        assert!(weight(32.0) > weight(16.0));
    }
}
