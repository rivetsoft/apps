//! The power dialog: the power menu as a window in the middle of the screen, over the dimmed
//! desktop. Who is signed in on one side, each action as a large row with a line saying what it
//! does and a letter that picks it. Log Out asks first; Restart and Shut Down count down, so a
//! slip can be taken back. Each style draws its own window: Modern a soft card, Retro a sticker,
//! Glass a see-through sheet, and Aged Beige the shut-down dialogs of its years (light: a list
//! to pick from; dark: a row of round buttons).

use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Key, Modifiers, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2, epaint};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::beige::{self, Bevel};
use rivet_look::{ink, palette::mix};

use crate::power_ui::{Action, shown, symbol};
use crate::sys::Power;
use crate::ui::{Act, Kit, Model, one_line, ui_font};

/// How long Restart and Shut Down wait, in seconds.
pub const COUNTDOWN: u64 = 30;

/// The dialog's part of the popup: the action being asked about, where the keyboard is, and
/// when the countdown began.
pub struct State<'a> {
    pub confirm: &'a mut Option<Power>,
    pub sel: &'a mut usize,
    pub since: &'a mut Option<Instant>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    Modern,
    Retro,
    Glass,
    /// Aged Beige on light: a list to pick from and a button that does it.
    Beige,
    /// Aged Beige on dark: a row of round buttons between two glossy bars.
    BeigeDark,
}

impl Look {
    #[cfg(test)]
    const ALL: [Look; 5] = [Look::Modern, Look::Retro, Look::Glass, Look::Beige, Look::BeigeDark];

    fn of(ctx: &egui::Context) -> Look {
        if rivet_look::style::beige(ctx) {
            if ctx.global_style().visuals.dark_mode { Look::BeigeDark } else { Look::Beige }
        } else if rivet_look::style::retro(ctx) {
            Look::Retro
        } else if rivet_look::style::glass(ctx) {
            Look::Glass
        } else {
            Look::Modern
        }
    }

    /// The window's size for \`n\` actions, before it is fitted to the screen.
    fn base(self, n: usize) -> Vec2 {
        let n = n as f32;
        match self {
            Look::Beige => Vec2::new(720.0, 304.0 + n * 53.0),
            Look::BeigeDark => Vec2::new((190.0 + n * 150.0).max(640.0), 470.0),
            _ => Vec2::new(900.0, (116.0 + n * 96.0).max(480.0)),
        }
    }
}

/// How much of its full size the window gets on a screen of \`full\`.
fn fit(base: Vec2, full: Rect) -> f32 {
    ((full.width() - 48.0) / base.x).min((full.height() - 48.0) / base.y).clamp(0.5, 1.0)
}

/// The window's size on a screen of \`full\`, for \`n\` actions.
pub fn size(ctx: &egui::Context, full: Rect, n: usize) -> Vec2 {
    // Larger text gets a larger window, as far as the screen has room.
    let base = Look::of(ctx).base(n) * text_scale();
    base * fit(base, full)
}

/// How much larger than usual the person's text is.
fn text_scale() -> f32 {
    ui_font(100.0).size / 100.0
}

/// Where everything that takes a click is.
#[derive(Debug, PartialEq)]
struct Layout {
    /// The window's sizes, as a part of their full size.
    k: f32,
    card: Rect,
    /// The actions, in the order they show. None while asking.
    rows: Vec<Rect>,
    /// Cancel first. While asking, the action after it; in Aged Beige's list, the button that
    /// does the chosen row.
    buttons: Vec<Rect>,
}

fn layout(look: Look, card: Rect, n: usize, asking: bool) -> Layout {
    let k = card.width() / look.base(n).x;
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(card.min + Vec2::new(x, y) * k, Vec2::new(w, h) * k);
    let (bw, bh) = (card.width() / k, card.height() / k);
    let (rows, buttons) = match look {
        Look::Beige => {
            let rows = (0..n).map(|i| at(44.0, 200.0 + i as f32 * 53.0, bw - 88.0, 53.0)).collect();
            (rows, vec![at(bw - 40.0 - 170.0, bh - 74.0, 170.0, 46.0), at(bw - 40.0 - 352.0, bh - 74.0, 170.0, 46.0)])
        }
        Look::BeigeDark => {
            let rows = (0..n).map(|i| at(bw / 2.0 + (i as f32 - (n as f32 - 1.0) / 2.0) * 150.0 - 68.0, 124.0, 136.0, 186.0)).collect();
            let mut buttons = vec![at(bw - 30.0 - 170.0, bh - 68.0, 170.0, 46.0)];
            if asking {
                buttons.push(at(bw - 30.0 - 384.0, bh - 68.0, 200.0, 46.0));
            }
            (rows, buttons)
        }
        _ => {
            let (x, w) = (352.0, bw - 384.0);
            let rows = (0..n).map(|i| at(x, 92.0 + i as f32 * 96.0, w, 82.0)).collect();
            let half = (w - 24.0) / 2.0;
            (rows, if asking { vec![at(x, bh - 98.0, half, 60.0), at(x + half + 24.0, bh - 98.0, half, 60.0)] } else { Vec::new() })
        }
    };
    Layout { k, card, rows: if asking { Vec::new() } else { rows }, buttons }
}

/// What the keyboard asked for this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Keys {
    prev: bool,
    next: bool,
    first: bool,
    last: bool,
    go: bool,
}

/// Where the keyboard is after \`keys\`, among \`count\` places that wrap round.
fn moved(sel: usize, count: usize, keys: Keys) -> usize {
    if count == 0 {
        return 0;
    }
    let sel = sel.min(count - 1);
    if keys.first {
        0
    } else if keys.last {
        count - 1
    } else if keys.next {
        (sel + 1) % count
    } else if keys.prev {
        (sel + count - 1) % count
    } else {
        sel
    }
}

/// The letter that picks an action, as this language has it.
fn letter(p: Power) -> &'static str {
    match p {
        Power::Lock => t!("power-dialog-key-lock"),
        Power::Suspend => t!("power-dialog-key-suspend"),
        Power::LogOut => t!("power-dialog-key-log-out"),
        Power::Restart => t!("power-dialog-key-restart"),
        Power::ShutDown => t!("power-dialog-key-shut-down"),
    }
}

/// Whether an action waits out the countdown: the two that turn the computer off.
fn counts(p: Power) -> bool {
    matches!(p, Power::Restart | Power::ShutDown)
}

/// The seconds left as a screen reader hears them: every ten, then each of the last five, so
/// it isn't reading a number a second.
fn spoken(left: u64) -> u64 {
    if left <= 5 { left } else { left.div_ceil(10) * 10 }
}

/// "Shutting down in 24 seconds".
fn counting(p: Power, seconds: u64) -> String {
    if p == Power::Restart { t!("power-dialog-restarting-in", seconds = seconds) } else { t!("power-dialog-shutting-down-in", seconds = seconds) }
}

/// The button that does it without waiting.
fn now_label(a: &Action) -> &'static str {
    match a.power {
        Power::Restart => t!("power-dialog-restart-now"),
        Power::ShutDown => t!("power-dialog-shut-down-now"),
        _ => a.label,
    }
}

/// The desktop behind the window: dimmed, and in Aged Beige on light seen through a screen of
/// every other pixel, as those desktops went before they shut down.
pub fn backdrop(ui: &egui::Ui, full: Rect) {
    let ctx = ui.ctx();
    let dark = ui.visuals().dark_mode;
    let p = ui.painter();
    match Look::of(ctx) {
        Look::Beige => {
            const SIDE: usize = 64;
            let id = egui::Id::unique("power-dialog-screen");
            let tex = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)).unwrap_or_else(|| {
                let mut img = egui::ColorImage::filled([SIDE, SIDE], Color32::TRANSPARENT);
                for (i, px) in img.pixels.iter_mut().enumerate() {
                    if (i % SIDE + i / SIDE).is_multiple_of(2) {
                        *px = Color32::BLACK;
                    }
                }
                let tex = ctx.load_texture("power-dialog-screen", img, egui::TextureOptions::NEAREST);
                ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
                tex
            });
            // One pixel of the screen to one of the picture, so the pattern stays even.
            let step = SIDE as f32 / ctx.pixels_per_point();
            let mut mesh = egui::Mesh::with_texture(tex.id());
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            let mut y = full.top();
            while y < full.bottom() {
                let mut x = full.left();
                while x < full.right() {
                    mesh.add_rect_with_uv(Rect::from_min_size(Pos2::new(x, y), Vec2::splat(step)), uv, Color32::WHITE);
                    x += step;
                }
                y += step;
            }
            p.with_clip_rect(full).add(Shape::mesh(mesh));
        }
        look => {
            let dim = match look {
                Look::BeigeDark => 165,
                Look::Glass if dark => 70,
                Look::Glass => 40,
                _ if dark => 135,
                _ => 95,
            };
            p.rect_filled(full, CornerRadius::ZERO, Color32::from_black_alpha(dim));
        }
    }
}

/// The dialog in \`card\`: its keys, its clicks and its picture.
pub fn show(ui: &mut egui::Ui, card: Rect, st: State, m: &mut Model, kit: &mut Kit) {
    let ctx = ui.ctx().clone();
    let look = Look::of(&ctx);
    let acts = shown(m.s);
    let asking = st.confirm.and_then(|p| crate::power_ui::actions().into_iter().find(|a| a.power == p));
    let lay = layout(look, card, acts.len(), asking.is_some());
    // The countdown: at its end the action happens by itself.
    let mut left = None;
    if let Some(a) = asking.filter(|a| counts(a.power)) {
        let gone = st.since.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
        if gone >= COUNTDOWN as f32 {
            m.acts.push(Act::Power(a.power));
        }
        left = Some((COUNTDOWN as f32 - gone).max(0.0));
        ctx.request_repaint_after(Duration::from_millis(if rivet_look::a11y::reduced_motion() { 500 } else { 100 }));
    }
    // The keyboard: arrows and Tab move, Enter and Space do it, a letter picks its action.
    let keys = ui.input_mut(|i| {
        let back = i.consume_key(Modifiers::SHIFT, Key::Tab);
        Keys {
            prev: back | i.consume_key(Modifiers::NONE, Key::ArrowUp) | i.consume_key(Modifiers::NONE, Key::ArrowLeft),
            next: !back & (i.consume_key(Modifiers::NONE, Key::Tab) | i.consume_key(Modifiers::NONE, Key::ArrowDown) | i.consume_key(Modifiers::NONE, Key::ArrowRight)),
            first: i.consume_key(Modifiers::NONE, Key::Home),
            last: i.consume_key(Modifiers::NONE, Key::End),
            go: i.consume_key(Modifiers::NONE, Key::Enter) | i.consume_key(Modifiers::NONE, Key::Space),
        }
    });
    let places = if asking.is_some() { 2 } else { acts.len() };
    *st.sel = moved(*st.sel, places, keys);
    let sel = *st.sel;
    let typed = ui.input(|i| i.events.iter().find_map(|e| if let egui::Event::Text(t) = e { Some(t.to_lowercase()) } else { None }));
    // What was picked: a row, or a button.
    let (mut row, mut button) = (None, None);
    if asking.is_none() {
        row = typed.and_then(|t| acts.iter().position(|a| letter(a.power).to_lowercase() == t));
    }
    if keys.go && row.is_none() {
        if asking.is_some() { button = Some(sel) } else { row = Some(sel) }
    }
    let (mut hot_row, mut hot_button) = (None, None);
    // The control the keyboard is on is the one a screen reader is on; it keeps Tab and the
    // arrows, which move among these and nowhere else.
    let keep = |resp: &egui::Response| {
        resp.request_focus();
        ctx.memory_mut(|mem| mem.set_focus_lock_filter(resp.id, egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: false }));
        rivet_look::a11y::takes_tab(&ctx, resp.id);
    };
    for (i, (r, a)) in lay.rows.iter().zip(&acts).enumerate() {
        let resp = ui.interact(*r, egui::Id::unique(("power-dialog", a.key)), Sense::click()).role(Role::Button, a.label).described(format!("{} {}", a.hint, letter(a.power))).on_hover_cursor(egui::CursorIcon::PointingHand);
        if i == sel {
            keep(&resp);
        }
        if resp.hovered() {
            hot_row = Some(i);
        }
        if resp.clicked() {
            row = Some(i);
        }
    }
    let names: Vec<&str> = match &asking {
        Some(a) => vec![t!("power-dialog-cancel"), now_label(a)],
        None => vec![t!("power-dialog-cancel"), acts.get(sel).map_or("", |a| a.label)],
    };
    for (j, r) in lay.buttons.iter().enumerate() {
        let resp = ui.interact(*r, egui::Id::unique(("power-dialog-button", j)), Sense::click()).role(Role::Button, names[j]).on_hover_cursor(egui::CursorIcon::PointingHand);
        if asking.is_some() && j == sel {
            keep(&resp);
        }
        if resp.hovered() {
            hot_button = Some(j);
        }
        if resp.clicked() {
            button = Some(j);
        }
    }
    // What is being counted down, for a screen reader.
    if let (Some(a), Some(left)) = (&asking, left) {
        ui.interact(Rect::from_center_size(card.center(), Vec2::splat(2.0)), egui::Id::unique("power-dialog-countdown"), Sense::hover()).role(Role::Label, counting(a.power, spoken(left.ceil() as u64))).announce();
    }
    let name = crate::power_ui::who(m.extra);
    let up = crate::sys::uptime();
    let face = Face { time: clock_time(&chrono::Local::now(), &m.s.clock_format), name: &name, up: t!("power-ui-up-hours", hours = (up / 3600).to_string(), minutes = (up / 60 % 60).to_string()), picture: kit.avatar(&ctx) };
    let roles = crate::style::Roles::new(&kit.look, m.s);
    let v = ui.visuals().clone();
    let d = Draw { p: ui.painter().clone(), ctx: ctx.clone(), k: lay.k, look, dark: v.dark_mode, acc: kit.accent(m.s), sec: roles.secondary, ter: roles.tertiary, danger: rivet_look::theme::status(&ctx).danger, b: beige::of(&v), border: m.s.border_popups, v };
    let view = View { lay: &lay, acts: &acts, sel, hot_row, hot_button, asking: asking.as_ref(), left, face: &face, names: &names };
    match look {
        Look::Beige => d.list_window(&view),
        Look::BeigeDark => d.orb_window(&view),
        _ => d.rows_window(&view),
    }
    // Last, so the picture is whole for the frame that closes it.
    let mut choose = |a: &Action, m: &mut Model| {
        if a.asks && m.s.power_confirm {
            (*st.confirm, *st.sel, *st.since) = (Some(a.power), 0, None);
            ctx.request_repaint();
        } else {
            m.acts.push(Act::Power(a.power));
        }
    };
    match (asking, row, button) {
        (None, Some(i), _) => {
            if let Some(a) = acts.get(i) {
                choose(a, m);
            }
        }
        (None, None, Some(1)) => {
            if let Some(a) = acts.get(sel) {
                choose(a, m);
            }
        }
        (Some(a), _, Some(1)) => m.acts.push(Act::Power(a.power)),
        (_, _, Some(_)) => m.acts.push(Act::Close),
        _ => {}
    }
}

/// The time in the hours the panel's clock shows: its format's 12 or 24, else the
/// language's way.
fn clock_time(now: &chrono::DateTime<chrono::Local>, format: &str) -> String {
    if ["%I", "%-I", "%l", "%r"].iter().any(|f| format.contains(f)) {
        now.format("%-I:%M %p").to_string() // check-app: allow (12 hours, as the panel clock's format has it)
    } else if ["%H", "%-H", "%k", "%R", "%T"].iter().any(|f| format.contains(f)) {
        now.format("%H:%M").to_string() // check-app: allow (24 hours, as the panel clock's format has it)
    } else {
        rivet_i18n::fmt::time(now)
    }
}

/// Who is signed in.
struct Face<'a> {
    time: String,
    name: &'a str,
    up: String,
    picture: Option<egui::TextureHandle>,
}

/// What a frame shows.
struct View<'a> {
    lay: &'a Layout,
    acts: &'a [Action],
    sel: usize,
    hot_row: Option<usize>,
    hot_button: Option<usize>,
    asking: Option<&'a Action>,
    /// Seconds left of the countdown.
    left: Option<f32>,
    face: &'a Face<'a>,
    /// The buttons' words, in their order.
    names: &'a [&'a str],
}

impl View<'_> {
    /// The words over the countdown, or the action being asked about.
    fn title(&self) -> String {
        match (self.asking, self.left) {
            (Some(a), Some(left)) => counting(a.power, left.ceil() as u64),
            (Some(a), None) => a.label.to_string(),
            _ => t!("power-ui-power").to_string(),
        }
    }
}

/// The colors each action's round button has in Aged Beige, as that desktop's had: one for each
/// thing it did.
const ORBS: [u32; 5] = [0x3b78d8, 0xe0a21b, 0xd9702a, 0x3d9b35, 0xc8372d];

fn orb(p: Power) -> Color32 {
    let n = ORBS[match p {
        Power::Lock => 0,
        Power::Suspend => 1,
        Power::LogOut => 2,
        Power::Restart => 3,
        Power::ShutDown => 4,
    }];
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}

fn alpha(c: Color32, k: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (k.clamp(0.0, 1.0) * 255.0) as u8)
}

struct Draw {
    p: egui::Painter,
    ctx: egui::Context,
    k: f32,
    look: Look,
    v: egui::Visuals,
    dark: bool,
    acc: Color32,
    sec: Color32,
    ter: Color32,
    danger: Color32,
    b: beige::Colors,
    border: bool,
}

impl Draw {
    /// Text grows with the window, which has already grown with the person's text size.
    fn f(&self, size: f32) -> FontId {
        ui_font(size * self.k / text_scale())
    }
    fn h(&self, size: f32) -> FontId {
        ink::heavy(size * self.k)
    }
    /// A corner's radius: the person's square corners stay square.
    fn rad(&self, r: f32) -> CornerRadius {
        CornerRadius::same(if rivet_look::theme::square() { 0 } else { (r * self.k).round().clamp(0.0, 255.0) as u8 })
    }
    /// A line of text that fits \`max\`, anchored at \`at\`.
    fn text(&self, at: Pos2, anchor: Align2, text: &str, font: FontId, color: Color32, max: f32) {
        let g = one_line(&self.p, text, font, color, max.max(8.0));
        self.p.galley(anchor.anchor_size(at, g.size()).min, g, color);
    }
    fn symbol(&self, c: Pos2, size: f32, p: Power, color: Color32) {
        rivet_look::icon::paint(&self.p, Rect::from_center_size(c, Vec2::splat(size * self.k)), symbol(p), color, false);
    }
    /// The text color less loud: as strong as the text itself in high contrast.
    fn weak(&self, text: Color32) -> Color32 {
        if rivet_look::a11y::high_contrast() { text } else { alpha(text, 0.72) }
    }
    /// How far a row has come out under the pointer (0 to 1), eased unless motion is reduced.
    fn lift(&self, key: &str, hot: bool) -> f32 {
        self.ctx.animate_bool(egui::Id::unique(("power-dialog-lift", key)), hot)
    }
    /// The person's picture, or their initials on \`fill\`.
    fn avatar(&self, c: Pos2, r: f32, face: &Face, fill: Color32) {
        let r = r * self.k;
        let rect = Rect::from_center_size(c, Vec2::splat(r * 2.0));
        let square = matches!(self.look, Look::Beige | Look::BeigeDark);
        match self.look {
            Look::Beige | Look::BeigeDark => beige::paint_filled(&self.p, rect.expand(3.0), self.b.face, Bevel::Sunken, &self.b),
            Look::Retro => {
                let line = rivet_look::theme::retro_strong(&self.v);
                self.p.circle_filled(c + Vec2::splat(5.0 * self.k), r + 5.0 * self.k, rivet_look::theme::retro_ink(&self.v));
                self.p.circle(c, r + 5.0 * self.k, self.v.panel_fill, Stroke::new(2.5, line));
            }
            Look::Glass => {
                self.p.circle(c, r + 8.0 * self.k, alpha(Color32::WHITE, 0.16), Stroke::new(1.0, alpha(Color32::WHITE, 0.5)));
            }
            Look::Modern => {}
        }
        match &face.picture {
            Some(t) => crate::wall_pick::cover(&self.p, rect, t, if square { CornerRadius::ZERO } else { CornerRadius::same(r.min(255.0) as u8) }),
            None => {
                if square {
                    self.p.rect_filled(rect, CornerRadius::ZERO, fill)
                } else {
                    self.p.circle_filled(c, r, fill)
                };
                self.p.text(c, Align2::CENTER_CENTER, rivet_look::widgets::initials(face.name), ink::heavy(r * 0.8), rivet_look::theme::on(fill));
            }
        }
        if self.look == Look::Retro {
            self.p.circle_stroke(c, r, Stroke::new(2.5, rivet_look::theme::retro_strong(&self.v)));
        }
    }
    /// The ring round what the keyboard is on.
    fn ring(&self, r: Rect, radius: f32) {
        match self.look {
            Look::Retro => {
                let o = r.expand(7.0 * self.k);
                self.p.rect_stroke(o, self.rad(radius + 7.0), Stroke::new(7.0, rivet_look::theme::retro_strong(&self.v)), StrokeKind::Middle);
                self.p.rect_stroke(o, self.rad(radius + 7.0), Stroke::new(3.0, self.v.panel_fill), StrokeKind::Middle);
            }
            look => {
                let color = if look == Look::Glass && self.dark { Color32::WHITE } else { self.acc };
                self.p.rect_stroke(r.expand(5.0 * self.k), self.rad(radius + 5.0), Stroke::new(3.0, color), StrokeKind::Middle);
            }
        }
    }
    fn sticker(&self, r: Rect, fill: Color32, radius: f32, lift: f32) {
        let radius = if rivet_look::theme::square() { 0.0 } else { radius * self.k };
        ink::sticker(&self.p, r, &ink::Sticker { fill, ink: rivet_look::theme::retro_strong(&self.v), shadow: rivet_look::theme::retro_ink(&self.v), radius, tilt: 0.0, lift: lift * self.k, line: 2.5 });
    }
    /// A push button with its words: \`strong\` is the one that does the thing.
    fn button(&self, r: Rect, label: &str, strong: bool, focus: bool, hot: bool) {
        let font = self.h(17.0);
        if matches!(self.look, Look::Beige | Look::BeigeDark) {
            if focus {
                self.p.rect_filled(r.expand(1.0), CornerRadius::ZERO, self.b.dark);
            }
            beige::paint_filled(&self.p, r, self.b.face, if hot { Bevel::Pressed } else { Bevel::Raised }, &self.b);
            if focus {
                beige::paint_focus(&self.p, r.shrink(5.0), self.b.text);
            }
            return self.text(r.center(), Align2::CENTER_CENTER, label, if strong { font } else { self.f(17.0) }, self.b.text, r.width() - 16.0);
        }
        let radius = if self.look == Look::Glass { 30.0 } else { 12.0 };
        let (fill, on) = if self.look == Look::Retro {
            let fill = if strong { self.acc } else { self.v.panel_fill };
            self.sticker(r, fill, radius, if hot { 6.0 } else { 4.0 });
            (fill, if strong { rivet_look::theme::on(fill) } else { self.v.text_color() })
        } else {
            let fill = if strong {
                if hot { mix(self.danger, Color32::WHITE, 0.12) } else { self.danger }
            } else if self.look == Look::Glass {
                alpha(Color32::WHITE, if self.dark { 0.14 } else { 0.6 } + if hot { 0.1 } else { 0.0 })
            } else {
                mix(self.v.panel_fill, self.v.text_color(), if hot { 0.16 } else { 0.1 })
            };
            self.p.rect_filled(r, self.rad(radius), fill);
            (fill, if strong { rivet_look::theme::on(fill) } else { self.v.text_color() })
        };
        let _ = fill;
        if focus {
            self.ring(r, radius);
        }
        self.text(r.center(), Align2::CENTER_CENTER, label, font, on, r.width() - 20.0 * self.k);
    }
    /// The countdown's bar: as full as there is time left.
    fn bar(&self, r: Rect, left: f32) {
        let part = (left / COUNTDOWN as f32).clamp(0.0, 1.0);
        let fill = Rect::from_min_size(r.min, Vec2::new(r.width() * part, r.height()));
        match self.look {
            Look::Beige | Look::BeigeDark => {
                // Blocks, as progress was shown.
                beige::paint_filled(&self.p, r, self.b.well, Bevel::Sunken, &self.b);
                let (inner, step) = (r.shrink(4.0), 18.0 * self.k);
                let n = (inner.width() / step).floor();
                for i in 0..(n * part).ceil() as usize {
                    self.p.rect_filled(Rect::from_min_size(inner.min + Vec2::new(i as f32 * step, 0.0), Vec2::new(step - 3.0, inner.height())), 0.0, self.b.accent);
                }
            }
            Look::Retro => {
                let line = rivet_look::theme::retro_strong(&self.v);
                self.p.rect(r, self.rad(9.0), self.v.extreme_bg_color, Stroke::new(2.5, line), StrokeKind::Outside);
                self.p.rect(fill, self.rad(9.0), self.acc, Stroke::NONE, StrokeKind::Inside);
            }
            _ => {
                self.p.rect_filled(r, self.rad(9.0), alpha(self.v.text_color(), 0.14));
                self.p.rect_filled(fill, self.rad(9.0), self.danger);
            }
        }
    }
    /// A round button from Aged Beige: its color, a gloss over the top half, a light rim.
    fn orb(&self, r: Rect, color: Color32, radius: f32, p: Power) {
        let rr = CornerRadius::same(radius.clamp(0.0, 255.0) as u8);
        self.p.rect_filled(r.translate(Vec2::new(0.0, 3.0 * self.k)), rr, Color32::from_black_alpha(110));
        self.p.rect_filled(r, rr, mix(color, Color32::BLACK, 0.15));
        let m = (r.width() * 0.06).max(2.0);
        let top = Rect::from_min_max(r.min + Vec2::splat(m), Pos2::new(r.right() - m, r.center().y));
        self.p.rect_filled(top, CornerRadius::same((radius - m).clamp(0.0, top.height() / 2.0) as u8), alpha(Color32::WHITE, 0.24));
        self.p.rect_stroke(r, rr, Stroke::new((r.width() * 0.03).max(1.5), alpha(Color32::WHITE, 0.85)), StrokeKind::Inside);
        rivet_look::icon::paint(&self.p, Rect::from_center_size(r.center(), r.size() * 0.52), symbol(p), Color32::WHITE, false);
    }

    /// Modern, Retro and Glass: who on the left, the actions as rows on the right.
    fn rows_window(&self, w: &View) {
        let (k, card) = (self.k, w.lay.card);
        let v = &self.v;
        let side = Rect::from_min_size(card.min, Vec2::new(320.0 * k, card.height()));
        let fg = v.text_color();
        let mut on_side = fg;
        match self.look {
            Look::Retro => {
                self.sticker(card, v.panel_fill, 18.0, 12.0);
                let inner = Rect::from_min_max(side.min + Vec2::splat(2.5), Pos2::new(side.right(), side.bottom() - 2.5));
                let r = self.rad(16.0).nw;
                self.p.rect_filled(inner, CornerRadius { nw: r, sw: r, ne: 0, se: 0 }, self.acc);
                on_side = rivet_look::theme::on(self.acc);
                ink::halftone(&self.p, inner, r as f32, &ink::Halftone { dot: alpha(on_side, 0.2), spacing: 14.0 * k, from: 0.0, to: 0.9, toward: Vec2::new(0.3, 1.0) });
                self.p.line_segment([side.right_top() + Vec2::new(0.0, 2.5), side.right_bottom() - Vec2::new(0.0, 2.5)], Stroke::new(2.5, rivet_look::theme::retro_strong(v)));
            }
            Look::Glass => {
                crate::ui::surface(&self.p, card, v, 0.98, self.rad(34.0), self.border);
                self.p.rect_filled(side.shrink(12.0 * k), self.rad(24.0), alpha(Color32::WHITE, if self.dark { 0.07 } else { 0.35 }));
            }
            _ => {
                crate::ui::surface(&self.p, card, v, 0.98, self.rad(24.0), self.border);
                let r = self.rad(24.0).nw;
                self.p.rect_filled(side.shrink(1.0), CornerRadius { nw: r, sw: r, ne: 0, se: 0 }, alpha(self.acc, if self.dark { 0.16 } else { 0.13 }));
            }
        }
        // Who, and when.
        let sx = side.center().x;
        let sw = side.width() - 40.0 * k;
        self.avatar(Pos2::new(sx, card.top() + 136.0 * k), 64.0, w.face, if self.look == Look::Retro { self.ter } else { self.acc });
        if self.look == Look::Retro {
            let font = self.h(24.0);
            let g = one_line(&self.p, w.face.name, font.clone(), fg, sw - 24.0);
            ink::tag(&self.p, Pos2::new(sx, card.top() + 250.0 * k), g.text(), font, v.panel_fill, -2.5);
        } else {
            self.text(Pos2::new(sx, card.top() + 246.0 * k), Align2::CENTER_CENTER, w.face.name, self.h(27.0), on_side, sw);
        }
        self.text(Pos2::new(sx, card.top() + if self.look == Look::Retro { 298.0 } else { 288.0 } * k), Align2::CENTER_CENTER, &w.face.up, self.f(15.5), self.weak(on_side), sw);
        let now = chrono::Local::now();
        self.text(Pos2::new(sx, card.bottom() - 96.0 * k), Align2::CENTER_CENTER, &w.face.time, self.h(52.0), on_side, sw);
        self.text(Pos2::new(sx, card.bottom() - 50.0 * k), Align2::CENTER_CENTER, &crate::ui::weekday_month_day(&now.date_naive()), self.f(15.0), self.weak(on_side), sw);
        // The actions, or the one being asked about.
        let x = side.right() + 32.0 * k;
        let width = card.right() - 32.0 * k - x;
        let Some(a) = w.asking else {
            self.text(Pos2::new(x, card.top() + 50.0 * k), Align2::LEFT_CENTER, &w.title(), self.h(28.0), fg, width);
            for (i, (r, a)) in w.lay.rows.iter().zip(w.acts).enumerate() {
                self.row(*r, a, i == w.sel, w.hot_row == Some(i));
            }
            return;
        };
        let mid = x + width / 2.0;
        self.symbol(Pos2::new(mid, card.top() + 150.0 * k), 92.0, a.power, if self.look == Look::Retro { self.acc } else { self.danger });
        self.text(Pos2::new(mid, card.top() + 250.0 * k), Align2::CENTER_CENTER, &w.title(), self.h(30.0), fg, width);
        self.text(Pos2::new(mid, card.top() + 292.0 * k), Align2::CENTER_CENTER, t!("power-dialog-unsaved"), self.f(16.0), self.weak(fg), width);
        if let Some(left) = w.left {
            self.bar(Rect::from_min_size(Pos2::new(x + 30.0 * k, card.top() + 330.0 * k), Vec2::new(width - 60.0 * k, 16.0 * k)), left);
        }
        for (j, r) in w.lay.buttons.iter().enumerate() {
            self.button(*r, w.names[j], j == 1, j == w.sel, w.hot_button == Some(j));
        }
    }

    /// One action: its symbol on a chip, its name, what it does, its letter.
    fn row(&self, r: Rect, a: &Action, focus: bool, hot: bool) {
        let k = self.k;
        let v = &self.v;
        let lift = self.lift(a.key, hot);
        let r = r.translate(Vec2::new(6.0 * k * lift, 0.0));
        let fg = v.text_color();
        let radius = if self.look == Look::Glass { 22.0 } else { 16.0 };
        let chip_fill = match a.power {
            Power::Lock => self.acc,
            Power::Suspend | Power::Restart => self.sec,
            Power::LogOut => self.ter,
            Power::ShutDown => self.danger,
        };
        let lit = if focus || hot { 1.0 } else { 0.0 };
        let fill = match self.look {
            Look::Retro if self.dark => mix(v.panel_fill, fg, 0.05 + 0.08 * lit),
            Look::Retro => mix(v.panel_fill, Color32::WHITE, 0.2 + 0.6 * lit),
            Look::Glass => alpha(Color32::WHITE, if self.dark { 0.06 + 0.08 * lit } else { 0.3 + 0.3 * lit }),
            _ => mix(v.panel_fill, fg, 0.06 + 0.07 * lit),
        };
        if self.look == Look::Retro {
            self.sticker(r, fill, radius, 4.0 + 4.0 * lift);
        } else {
            self.p.rect_filled(r, self.rad(radius), fill);
        }
        let chip = Rect::from_center_size(Pos2::new(r.left() + 44.0 * k, r.center().y), Vec2::splat(54.0 * k));
        match self.look {
            Look::Retro => self.p.rect(chip, self.rad(12.0), chip_fill, Stroke::new(2.0, rivet_look::theme::retro_strong(v)), StrokeKind::Inside),
            Look::Glass => self.p.rect_filled(chip, self.rad(27.0), chip_fill),
            _ => self.p.rect_filled(chip, self.rad(14.0), chip_fill),
        };
        self.symbol(chip.center(), 32.0, a.power, rivet_look::theme::on(chip_fill));
        let (tx, tw) = (r.left() + 88.0 * k, r.width() - (88.0 + 66.0) * k);
        // The hint takes a second line in a language where it's longer.
        let name = one_line(&self.p, a.label, self.h(20.0), fg, tw);
        let hint = crate::ui::wrapped(&self.p, a.hint, self.f(14.5), self.weak(fg), tw, 2);
        let top = r.center().y - (name.size().y + hint.size().y) / 2.0;
        let under = top + name.size().y;
        self.p.galley(Pos2::new(tx, top), name, fg);
        self.p.galley(Pos2::new(tx, under), hint, fg);
        // The letter that picks it, on a key.
        let key = Rect::from_center_size(Pos2::new(r.right() - 36.0 * k, r.center().y), Vec2::splat(30.0 * k));
        self.p.rect_stroke(key, self.rad(7.0), Stroke::new(1.5, alpha(fg, if rivet_look::a11y::high_contrast() { 1.0 } else { 0.35 })), StrokeKind::Inside);
        self.text(key.center(), Align2::CENTER_CENTER, letter(a.power), self.f(14.0), self.weak(fg), key.width());
        if focus {
            self.ring(r, radius);
        }
    }

    /// Aged Beige on light: a title bar, who, a question, a list to pick from and two buttons.
    fn list_window(&self, w: &View) {
        let (k, card, b) = (self.k, w.lay.card, &self.b);
        beige::paint_filled(&self.p, card, b.face, Bevel::Raised, b);
        let bar = Rect::from_min_size(card.min + Vec2::splat(4.0), Vec2::new(card.width() - 8.0, 36.0 * k));
        let title = beige::paint_title(&self.p, bar, b, true);
        self.text(bar.left_center() + Vec2::new(10.0 * k, 0.0), Align2::LEFT_CENTER, w.asking.map_or(t!("power-ui-power"), |a| a.label), self.h(18.0), title, bar.width() - 20.0 * k);
        self.avatar(Pos2::new(card.left() + 92.0 * k, card.top() + 118.0 * k), 44.0, w.face, b.accent);
        let (tx, tw) = (card.left() + 170.0 * k, card.width() - 210.0 * k);
        self.text(Pos2::new(tx, card.top() + 92.0 * k), Align2::LEFT_CENTER, w.face.name, self.h(23.0), b.text, tw);
        self.text(Pos2::new(tx, card.top() + 124.0 * k), Align2::LEFT_CENTER, &w.face.up, self.f(15.5), b.weak, tw);
        let Some(_) = w.asking else {
            self.text(Pos2::new(tx, card.top() + 158.0 * k), Align2::LEFT_CENTER, t!("power-dialog-question"), self.f(17.0), b.text, tw);
            if let (Some(first), Some(last)) = (w.lay.rows.first(), w.lay.rows.last()) {
                beige::paint_filled(&self.p, Rect::from_min_max(first.min, last.max).expand(4.0), b.well, Bevel::Sunken, b);
            }
            for (i, (r, a)) in w.lay.rows.iter().zip(w.acts).enumerate() {
                let on = i == w.sel;
                if on {
                    self.p.rect_filled(*r, CornerRadius::ZERO, b.accent);
                    beige::paint_focus(&self.p, r.shrink(2.0), rivet_look::theme::on(b.accent));
                } else if w.hot_row == Some(i) {
                    self.p.rect_filled(*r, CornerRadius::ZERO, b.well_alt);
                }
                let (text, weak) = if on { (rivet_look::theme::on(b.accent), rivet_look::theme::on(b.accent)) } else { (b.text, b.weak) };
                // The round mark of a list where one thing is chosen.
                let dot = Pos2::new(r.left() + 26.0 * k, r.center().y);
                self.p.circle(dot, 10.0 * k, b.well, Stroke::new(1.5, b.shadow));
                if on {
                    // In the accent: Aged Beige turns text-colored marks on an accent row light.
                    self.p.circle_filled(dot, 5.0 * k, b.accent);
                }
                self.orb(Rect::from_center_size(Pos2::new(r.left() + 76.0 * k, r.center().y), Vec2::splat(36.0 * k)), orb(a.power), 4.0, a.power);
                let name = one_line(&self.p, a.label, self.h(18.0), text, r.width() * 0.4);
                let after = r.left() + 108.0 * k + name.size().x + 16.0 * k;
                self.p.galley(Pos2::new(r.left() + 108.0 * k, r.center().y - name.size().y / 2.0), name, text);
                self.text(Pos2::new(r.right() - 16.0 * k, r.center().y), Align2::RIGHT_CENTER, a.hint, self.f(13.5), weak, r.right() - 16.0 * k - after);
            }
            // The button that does the chosen row, then Cancel.
            for (j, r) in w.lay.buttons.iter().enumerate() {
                self.button(*r, w.names[j], j == 1, j == 1, w.hot_button == Some(j));
            }
            return;
        };
        let mid = card.center().x;
        self.text(Pos2::new(mid, card.top() + 240.0 * k), Align2::CENTER_CENTER, &w.title(), self.h(25.0), b.text, card.width() - 80.0 * k);
        self.text(Pos2::new(mid, card.top() + 278.0 * k), Align2::CENTER_CENTER, t!("power-dialog-unsaved"), self.f(16.0), b.weak, card.width() - 80.0 * k);
        if let Some(left) = w.left {
            self.bar(Rect::from_min_size(Pos2::new(card.left() + 80.0 * k, card.top() + 316.0 * k), Vec2::new(card.width() - 160.0 * k, 32.0 * k)), left);
        }
        for (j, r) in w.lay.buttons.iter().enumerate() {
            self.button(*r, w.names[j], j == 1, j == w.sel, w.hot_button == Some(j));
        }
    }

    /// Aged Beige on dark: who in a glossy bar, the actions as round buttons, Cancel in the bar
    /// below.
    fn orb_window(&self, w: &View) {
        let (k, card, b) = (self.k, w.lay.card, &self.b);
        self.p.add(epaint::Shadow { offset: [0, 14], blur: 44, spread: 0, color: Color32::from_black_alpha(150) }.as_shape(card, CornerRadius::same(rivet_look::theme::r_md())));
        self.p.rect(card, CornerRadius::same(rivet_look::theme::r_sm()), b.face, Stroke::new(2.0, b.highlight), StrokeKind::Outside);
        let head = Rect::from_min_size(card.min, Vec2::new(card.width(), 90.0 * k));
        let foot = Rect::from_min_max(Pos2::new(card.left(), card.bottom() - 90.0 * k), card.max);
        let title = beige::paint_title(&self.p, head, b, true);
        beige::paint_title(&self.p, foot, b, false);
        self.avatar(Pos2::new(card.left() + 60.0 * k, head.center().y), 27.0, w.face, b.accent);
        let half = card.width() / 2.0 - 120.0 * k;
        self.text(Pos2::new(card.left() + 108.0 * k, head.center().y - 13.0 * k), Align2::LEFT_CENTER, w.face.name, self.h(23.0), title, half);
        self.text(Pos2::new(card.left() + 108.0 * k, head.center().y + 16.0 * k), Align2::LEFT_CENTER, &w.face.up, self.f(15.0), alpha(title, 0.75), half);
        self.text(Pos2::new(card.right() - 30.0 * k, head.center().y), Align2::RIGHT_CENTER, w.asking.map_or(t!("power-dialog-turn-off"), |a| a.label), self.h(25.0), title, half);
        match w.asking {
            None => {
                for (i, (r, a)) in w.lay.rows.iter().zip(w.acts).enumerate() {
                    let grow = 1.0 + 0.1 * self.lift(a.key, w.hot_row == Some(i));
                    let c = Pos2::new(r.center().x, r.top() + 66.0 * k);
                    let ball = Rect::from_center_size(c, Vec2::splat(104.0 * k * grow));
                    self.orb(ball, orb(a.power), 22.0 * k * grow, a.power);
                    if i == w.sel {
                        self.p.rect_stroke(ball.expand(8.0 * k), CornerRadius::same((30.0 * k) as u8), Stroke::new(3.5, b.accent), StrokeKind::Middle);
                    }
                    self.text(Pos2::new(c.x, r.top() + 152.0 * k), Align2::CENTER_CENTER, a.label, self.h(18.0), b.text, r.width());
                }
                if let Some(a) = w.acts.get(w.sel) {
                    self.text(Pos2::new(card.center().x, foot.top() - 28.0 * k), Align2::CENTER_CENTER, a.hint, self.f(15.5), b.weak, card.width() - 60.0 * k);
                }
            }
            Some(a) => {
                let ball = Rect::from_center_size(Pos2::new(card.left() + 150.0 * k, card.center().y), Vec2::splat(130.0 * k));
                self.orb(ball, orb(a.power), 26.0 * k, a.power);
                let (tx, tw) = (ball.right() + 44.0 * k, card.right() - ball.right() - 80.0 * k);
                self.text(Pos2::new(tx, card.center().y - 42.0 * k), Align2::LEFT_CENTER, &w.title(), self.h(29.0), b.text, tw);
                self.text(Pos2::new(tx, card.center().y), Align2::LEFT_CENTER, t!("power-dialog-unsaved"), self.f(16.5), b.weak, tw);
                if let Some(left) = w.left {
                    self.bar(Rect::from_min_size(Pos2::new(tx, card.center().y + 30.0 * k), Vec2::new(tw, 28.0 * k)), left);
                }
            }
        }
        for (j, r) in w.lay.buttons.iter().enumerate() {
            self.button(*r, w.names[j], j == 1, w.asking.is_some() && j == w.sel, w.hot_button == Some(j));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))
    }

    #[test]
    fn the_window_fits_the_screen_and_holds_what_takes_a_click() {
        for look in Look::ALL {
            for full in [screen(1920.0, 1080.0), screen(1280.0, 800.0), screen(1024.0, 600.0), screen(800.0, 480.0)] {
                for n in 1..=5 {
                    for asking in [false, true] {
                        let base = look.base(n);
                        let card = Rect::from_center_size(full.center(), base * fit(base, full));
                        assert!(full.contains_rect(card), "{look:?} {full:?} {n}");
                        let lay = layout(look, card, n, asking);
                        assert_eq!(lay.rows.len(), if asking { 0 } else { n }, "{look:?}");
                        assert!(!asking || lay.buttons.len() == 2, "{look:?}: Cancel and the action");
                        let all: Vec<Rect> = lay.rows.iter().chain(&lay.buttons).copied().collect();
                        for (i, r) in all.iter().enumerate() {
                            assert!(card.contains_rect(*r), "{look:?} {full:?} {n} {asking}: {r:?} outside {card:?}");
                            assert!(all[..i].iter().all(|o| !o.intersects(r.shrink(0.5))), "{look:?} {n} {asking}: two controls overlap");
                        }
                    }
                }
            }
        }
    }

    /// The dialog as the shell runs it: frames of the popup, each with what was pressed.
    struct Run {
        ctx: egui::Context,
        kit: Kit,
        s: crate::config::Settings,
        pop: crate::ui::Popup,
        frames: usize,
    }

    impl Run {
        fn new(confirm: Option<Power>) -> Run {
            let mut run = Run { ctx: egui::Context::default(), kit: Kit::new(false), s: Default::default(), pop: crate::ui::Popup::at(crate::ui::PopupKind::power(confirm), f32::NAN, ""), frames: 0 };
            run.frame(Vec::new());
            run
        }

        fn frame(&mut self, events: Vec<egui::Event>) -> Vec<Act> {
            let (status, extra, mut acts) = (crate::sys::Status::default(), crate::ui::Extra::default(), Vec::new());
            self.frames += 1;
            let raw = egui::RawInput { screen_rect: Some(screen(1920.0, 1080.0)), time: Some(self.frames as f64 * 0.05), focused: true, events, ..Default::default() };
            let mut out = self.ctx.run_ui(raw, |ui| {
                self.kit.begin(ui.ctx(), &self.s);
                let mut m = Model { s: &self.s, status: &status, extra: &extra, apps: &[], compositor: crate::sys::Compositor::Other, output: "", acts: &mut acts };
                crate::ui::popup(ui, &mut self.pop, &mut m, &mut self.kit);
            });
            out.textures_delta.clear();
            acts
        }

        fn key(&mut self, key: Key) -> Vec<Act> {
            self.frame(vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }])
        }

        fn typed(&mut self, text: &str) -> Vec<Act> {
            self.frame(vec![egui::Event::Text(text.into())])
        }

        fn click(&mut self, at: Pos2) -> Vec<Act> {
            self.frame(vec![egui::Event::PointerMoved(at)]);
            self.frame(vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
            self.frame(vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }])
        }

        /// What is being asked about, where the keyboard is, and whether the countdown runs.
        fn state(&self) -> (Option<Power>, usize, bool) {
            match &self.pop.kind {
                crate::ui::PopupKind::Power { confirm, sel, since } => (*confirm, *sel, since.is_some()),
                _ => unreachable!(),
            }
        }

        /// Where an action is in the list, if this system offers it (FreeBSD may not).
        fn place(&self, p: Power) -> Option<usize> {
            shown(&self.s).iter().position(|a| a.power == p)
        }

        fn layout(&self) -> Layout {
            let (asking, _, _) = self.state();
            layout(Look::of(&self.ctx), self.pop.card.unwrap().0, shown(&self.s).len(), asking.is_some())
        }
    }

    #[test]
    fn shut_down_counts_down_and_cancel_has_the_keyboard() {
        let mut run = Run::new(None);
        let Some(at) = run.place(Power::ShutDown) else { return };
        for _ in 0..at {
            assert!(run.key(Key::ArrowDown).is_empty());
        }
        assert_eq!(run.state(), (None, at, false));
        // Enter asks; nothing has happened yet, and the keyboard is on Cancel.
        assert!(run.key(Key::Enter).is_empty());
        assert_eq!(run.state().0, Some(Power::ShutDown));
        assert!(run.frame(Vec::new()).is_empty());
        assert_eq!(run.state(), (Some(Power::ShutDown), 0, true));
        // Enter on Cancel closes it; the computer stays on.
        assert_eq!(run.key(Key::Enter), vec![Act::Close]);
    }

    #[test]
    fn the_other_button_does_it_now() {
        let mut run = Run::new(Some(Power::Restart));
        assert_eq!(run.state(), (Some(Power::Restart), 0, true));
        assert!(run.key(Key::Tab).is_empty());
        assert_eq!(run.state().1, 1);
        assert_eq!(run.key(Key::Enter), vec![Act::Power(Power::Restart)]);
    }

    #[test]
    fn the_countdown_ends_in_the_action() {
        let mut run = Run::new(Some(Power::ShutDown));
        assert!(run.frame(Vec::new()).is_empty());
        if let crate::ui::PopupKind::Power { since, .. } = &mut run.pop.kind {
            *since = Instant::now().checked_sub(Duration::from_secs(COUNTDOWN + 1));
            assert!(since.is_some());
        }
        assert_eq!(run.frame(Vec::new()), vec![Act::Power(Power::ShutDown)]);
    }

    #[test]
    fn log_out_asks_without_a_countdown() {
        let mut run = Run::new(None);
        assert!(run.typed(letter(Power::LogOut)).is_empty());
        run.frame(Vec::new());
        assert_eq!(run.state(), (Some(Power::LogOut), 0, false));
        run.key(Key::ArrowRight);
        assert_eq!(run.key(Key::Space), vec![Act::Power(Power::LogOut)]);
    }

    #[test]
    fn a_letter_picks_its_action() {
        let mut run = Run::new(None);
        if run.place(Power::Lock).is_some() {
            // Lock closes nothing, so it happens at once, in capitals too.
            assert_eq!(run.typed(&letter(Power::Lock).to_uppercase()), vec![Act::Power(Power::Lock)]);
        }
        if run.place(Power::Restart).is_some() {
            assert!(run.typed(&letter(Power::Restart).to_lowercase()).is_empty());
            assert_eq!(run.state().0, Some(Power::Restart));
            // While it asks, letters pick nothing.
            assert!(run.typed(letter(Power::ShutDown)).is_empty());
            assert_eq!(run.state().0, Some(Power::Restart));
        }
    }

    #[test]
    fn with_asking_turned_off_it_happens_at_once() {
        let mut run = Run::new(None);
        run.s.power_confirm = false;
        if run.place(Power::ShutDown).is_some() {
            assert_eq!(run.typed(letter(Power::ShutDown)), vec![Act::Power(Power::ShutDown)]);
        }
    }

    #[test]
    fn a_click_on_a_row_picks_it_and_escape_closes() {
        let mut run = Run::new(None);
        let first = shown(&run.s)[0];
        let row = run.layout().rows[0];
        let acts = run.click(row.center());
        if first.asks {
            assert_eq!(run.state().0, Some(first.power));
        } else {
            assert_eq!(acts, vec![Act::Power(first.power)]);
        }
        // A click inside the window that hits nothing leaves it open; outside closes it.
        let mut run = Run::new(None);
        let card = run.layout().card;
        assert!(run.click(card.left_top() + Vec2::splat(12.0)).is_empty());
        assert_eq!(run.click(card.left_top() - Vec2::splat(40.0)), vec![Act::Close]);
        assert_eq!(Run::new(Some(Power::ShutDown)).key(Key::Escape), vec![Act::Close]);
    }

    #[test]
    fn the_keyboard_goes_round() {
        let key = |f: fn(&mut Keys)| {
            let mut k = Keys::default();
            f(&mut k);
            k
        };
        assert_eq!(moved(0, 5, key(|k| k.next = true)), 1);
        assert_eq!(moved(4, 5, key(|k| k.next = true)), 0);
        assert_eq!(moved(0, 5, key(|k| k.prev = true)), 4);
        assert_eq!(moved(2, 5, key(|k| k.first = true)), 0);
        assert_eq!(moved(2, 5, key(|k| k.last = true)), 4);
        // Fewer places than before (an action hidden while it was open): the last one.
        assert_eq!(moved(4, 2, Keys::default()), 1);
        assert_eq!(moved(3, 0, key(|k| k.next = true)), 0);
    }

    #[test]
    fn only_turning_off_counts_down() {
        assert!(counts(Power::Restart) && counts(Power::ShutDown));
        assert!(!counts(Power::Lock) && !counts(Power::Suspend) && !counts(Power::LogOut));
    }

    #[test]
    fn a_screen_reader_hears_every_ten_seconds_then_the_last_five() {
        assert_eq!([30, 29, 21, 20, 11, 6, 5, 4, 1, 0].map(spoken), [30, 30, 30, 20, 20, 10, 5, 4, 1, 0]);
    }

    #[test]
    fn each_action_has_a_letter_of_its_own_in_every_language() {
        const KEYS: [&str; 5] = ["power-dialog-key-lock", "power-dialog-key-suspend", "power-dialog-key-log-out", "power-dialog-key-restart", "power-dialog-key-shut-down"];
        for lang in ["en", "es", "de", "fr", "pt-BR", "ja", "zh-CN"] {
            let text = std::fs::read_to_string(format!("{}/locales/{lang}/rivet-shell.ftl", env!("CARGO_MANIFEST_DIR"))).unwrap();
            let letters: Vec<String> = KEYS.iter().map(|k| text.lines().find_map(|l| l.strip_prefix(&format!("{k} = "))).unwrap_or_else(|| panic!("{lang}: no {k}")).trim().to_lowercase()).collect();
            for (i, l) in letters.iter().enumerate() {
                assert_eq!(l.chars().count(), 1, "{lang}: {} is one letter", KEYS[i]);
                assert!(!letters[..i].contains(l), "{lang}: {l} picks two actions");
            }
        }
    }
}
