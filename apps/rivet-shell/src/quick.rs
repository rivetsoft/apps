//! Quick settings, in the Rivet apps' own look rather than a phone's: a row with the person's picture and name
//! and toolbar-style buttons, sections under small folding headings like Rivet Files' sidebar,
//! thin sliders, toggles that light up the way a selected item does in the apps (a soft
//! accent tint with an accent edge, never a solid block), and what's playing as a plain row
//! with toolbar buttons. (The notifications have their own panel: notes_pop.rs.)

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::theme::{Mode, r_md, r_sm, selected_tile};

use crate::glyph;
use crate::sys::Net;
use crate::ui::{Act, Kit, Model, Popup, PopupKind, one_line, ui_font};

pub(crate) const HEAD: f32 = 56.0;
/// The person's picture in the title row, across.
const AVATAR: f32 = 38.0;
const FOLD: f32 = 30.0;
const SLIDER: f32 = 40.0;
const TOGGLE: f32 = 52.0;
const MEDIA: f32 = 58.0;
const GAP: f32 = 12.0;
/// Between toggles, across and down.
const TGAP: f32 = 8.0;
/// The card's padding (ui.rs gives quick settings this much).
pub const PAD: f32 = 18.0;

/// A toggle: what it is, whether it's on, and what clicking does.
/// A toggle's symbol: where, its color, and whether it's on.
pub(crate) type Draw = fn(&egui::Painter, Pos2, Color32, bool);

pub(crate) struct Toggle {
    pub title: &'static str,
    pub sub: String,
    pub on: bool,
    pub glyph: Draw,
    pub act: Act,
}

pub(crate) fn toggles(m: &Model) -> Vec<Toggle> {
    let st = m.status;
    let ex = m.extra;
    let mut t = Vec::new();
    if let Some(on) = st.wifi_on {
        let sub = match (&st.net, on) {
            (_, false) => t!("quick-off").to_string(),
            (Net::Wifi(ssid), true) if !ssid.is_empty() => ssid.clone(),
            (Net::Wired, true) => t!("quick-on-wired-in-use").into(),
            _ => t!("quick-on").into(),
        };
        t.push(Toggle { title: t!("quick-wi-fi"), sub, on, glyph: |p, c, col, on| if on { glyph::wifi(p, c, col) } else { glyph::wifi_off(p, c, col) }, act: Act::Wifi(!on) });
    }
    if let Some(on) = st.bluetooth {
        t.push(Toggle { title: "Bluetooth", sub: if on { t!("quick-on") } else { t!("quick-off") }.into(), on, glyph: glyph::bluetooth, act: Act::Bluetooth(!on) });
    }
    if let Some((key, name, on)) = crate::vpn::chosen(&st.vpns, &m.s.quick_vpn) {
        t.push(Toggle {
            title: "VPN",
            sub: if on && !name.is_empty() {
                name
            } else if on {
                t!("quick-on").into()
            } else {
                t!("quick-off").into()
            },
            on,
            glyph: glyph::vpn,
            act: Act::Vpn(key, !on),
        });
    }
    if let Some(night) = &ex.night {
        use crate::night::Blocked;
        let sub = match &night.blocked {
            Some(Blocked::Program(name)) => t!("quick-night-light-other", program = name.as_str()),
            Some(Blocked::Display) => t!("quick-night-light-cant").into(),
            None if night.on => format!("{} K", night.kelvin),
            None => t!("quick-off").into(),
        };
        t.push(Toggle { title: t!("quick-night-light"), sub, on: night.on, glyph: glyph::moon, act: Act::NightLight(!night.on) });
    }
    if ex.notifying {
        t.push(Toggle { title: t!("quick-do-not-disturb"), sub: if ex.dnd { t!("quick-on") } else { t!("quick-off") }.into(), on: ex.dnd, glyph: |p, c, col, _| glyph::bell(p, c, col, true), act: Act::Dnd(!ex.dnd) });
    }
    if let Some(on) = ex.awake {
        t.push(Toggle { title: t!("quick-keep-awake"), sub: if on { t!("quick-screen-stays-on") } else { t!("quick-off") }.into(), on, glyph: glyph::cup, act: Act::KeepAwake(!on) });
    }
    if let Some(pr) = &st.profile {
        let (sub, glyph): (&str, Draw) = match pr.as_str() {
            "power-saver" => (t!("quick-power-saver"), |p, c, col, _| glyph::profile(p, c, col, "power-saver")),
            "performance" => (t!("quick-performance"), |p, c, col, _| glyph::profile(p, c, col, "performance")),
            _ => (t!("quick-balanced"), |p, c, col, _| glyph::profile(p, c, col, "balanced")),
        };
        t.push(Toggle { title: t!("quick-power-mode"), sub: sub.into(), on: pr != "balanced", glyph, act: Act::NextProfile });
    }
    if let Some((_, muted)) = st.mic {
        t.push(Toggle { title: t!("quick-microphone"), sub: if muted { t!("quick-muted") } else { t!("quick-on") }.into(), on: !muted, glyph: |p, c, col, on| glyph::mic(p, c, col, !on), act: Act::MicMute });
    }
    if let Some(on) = m.status.workspaces.iter().find(|w| w.focused).and_then(|w| w.floating) {
        t.push(Toggle { title: t!("quick-floating-windows"), sub: if on { t!("quick-on-for-this-workspace") } else { t!("quick-off") }.into(), on, glyph: glyph::floating, act: Act::FloatingLayout });
    }
    let dark = m.s.color_mode == Mode::Dark;
    t.push(Toggle { title: t!("quick-dark-style"), sub: if dark { t!("quick-on") } else { t!("quick-off") }.into(), on: dark, glyph: |p, c, col, _| glyph::contrast(p, c, col), act: Act::DarkStyle(!dark) });
    t
}

fn fold_id(name: &str) -> egui::Id {
    egui::Id::unique(("quick-fold", name))
}

fn folded(ctx: &egui::Context, name: &str) -> bool {
    ctx.data(|d| d.get_temp::<bool>(fold_id(name))).unwrap_or(false)
}

#[derive(Clone, Copy, PartialEq)]
enum Section {
    SoundDisplay,
    Toggles,
    Media,
}

impl Section {
    fn name(self) -> &'static str {
        match self {
            Section::SoundDisplay => t!("quick-sound-and-display"),
            Section::Toggles => t!("quick-toggles"),
            Section::Media => t!("quick-now-playing"),
        }
    }
}

/// The sections shown, with whether each is folded.
fn sections(m: &Model, ctx: &egui::Context) -> Vec<(Section, bool)> {
    let mut s = Vec::new();
    if m.status.volume.is_some() || m.status.brightness.is_some() {
        s.push(Section::SoundDisplay);
    }
    s.push(Section::Toggles);
    if m.status.media.is_some() {
        s.push(Section::Media);
    }
    s.into_iter().map(|x| (x, folded(ctx, x.name()))).collect()
}

/// Quick settings' height for what it shows.
pub fn height(m: &Model, ctx: &egui::Context) -> f32 {
    if m.s.quick_style != crate::config::QuickStyle::Classic {
        return crate::quick_alt::height(m, ctx);
    }
    let mut h = 2.0 * PAD + HEAD;
    for (section, folded) in sections(m, ctx) {
        h += FOLD + GAP;
        if folded {
            continue;
        }
        h += match section {
            Section::SoundDisplay => (m.status.volume.is_some() as usize + m.status.brightness.is_some() as usize) as f32 * SLIDER,
            Section::Toggles => toggles(m).len().div_ceil(2) as f32 * (TOGGLE + TGAP),
            Section::Media => MEDIA,
        } + 8.0;
    }
    h
}

/// A small folding heading, like the sidebar's "My Computer".
fn heading(ui: &mut egui::Ui, name: &str, extra: Option<(&str, Act)>, acts: &mut Vec<Act>) -> bool {
    let v = ui.visuals().clone();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), FOLD), Sense::click());
    let open = !folded(ui.ctx(), name);
    let resp = resp.role(Role::Button, name).expanded(open);
    let weak = v.weak_text_color();
    let col = if resp.hovered() { v.text_color() } else { weak };
    // ▸ / ▾
    let c = Pos2::new(r.left() + 7.0, r.center().y);
    let tri = if open { vec![c + Vec2::new(-4.0, -2.0), c + Vec2::new(4.0, -2.0), c + Vec2::new(0.0, 3.0)] } else { vec![c + Vec2::new(-2.0, -4.0), c + Vec2::new(3.0, 0.0), c + Vec2::new(-2.0, 4.0)] };
    ui.painter().add(egui::Shape::convex_polygon(tri, col, Stroke::NONE));
    ui.painter().text(Pos2::new(r.left() + 18.0, r.center().y), Align2::LEFT_CENTER, name, ui_font(12.5), col);
    if let Some((label, act)) = extra {
        let g = ui.painter().layout_no_wrap(label.to_string(), ui_font(12.0), v.text_color());
        let br = Rect::from_min_max(Pos2::new(r.right() - g.size().x - 16.0, r.top() + 3.0), Pos2::new(r.right(), r.bottom() - 3.0));
        let bresp = ui.interact(br, egui::Id::unique(("quick-head-btn", name)), Sense::click()).role(Role::Button, label);
        if bresp.hovered() {
            ui.painter().rect_filled(br, r_sm(), mix(v.panel_fill, v.text_color(), 0.09));
        }
        ui.painter().galley(br.center() - g.size() / 2.0, g, if bresp.hovered() { v.strong_text_color() } else { weak });
        if bresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            acts.push(act);
            return open;
        }
    }
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(fold_id(name), open));
    }
    open
}

/// A toolbar-style button (a hover fill, like Rivet Files' toolbar), with a drawn symbol.
pub fn tool_button(ui: &mut egui::Ui, r: Rect, id: &str, tip: &str, draw: &dyn Fn(&egui::Painter, Pos2, Color32)) -> bool {
    let v = ui.visuals().clone();
    let resp = ui.interact(r, egui::Id::unique(("quick-tool", id)), Sense::click()).role(Role::Button, tip);
    if resp.hovered() {
        ui.painter().rect_filled(r, r_sm(), mix(v.panel_fill, v.text_color(), 0.09));
    }
    draw(ui.painter(), r.center(), if resp.hovered() { v.strong_text_color() } else { v.text_color() });
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked()
}

/// A thin slider like the apps' zoom slider: a fine track, the part up to the value in the
/// accent colour, an outlined handle. Returns the new value while it's dragged.
pub(crate) fn slider(ui: &mut egui::Ui, which: u8, value: u32, drag: &mut Option<(u8, u32)>, accent: Color32, width: f32) -> Option<u32> {
    let v = ui.visuals().clone();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::click_and_drag());
    let resp = resp.role(
        Role::Slider,
        match which {
            0 => t!("quick-volume"),
            1 => t!("quick-brightness"),
            _ => t!("quick-level"),
        },
    );
    resp.ctx.accesskit_node_builder(resp.id, |n| {
        n.set_numeric_value(value as f64);
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(100.0);
        n.set_value(format!("{value}%"));
    });
    let track = Rect::from_center_size(r.center(), Vec2::new(r.width() - 12.0, 4.0));
    let mut out = None;
    if resp.is_pointer_button_down_on()
        && let Some(p) = resp.interact_pointer_pos()
    {
        let nv = (((p.x - track.left()) / track.width()).clamp(0.0, 1.0) * 100.0).round() as u32;
        if *drag != Some((which, nv)) {
            *drag = Some((which, nv));
            out = Some(nv);
        }
    } else if drag.is_some_and(|d| d.0 == which) {
        *drag = None;
    }
    let shown = drag.filter(|d| d.0 == which).map(|d| d.1).unwrap_or(value);
    let frac = shown.min(100) as f32 / 100.0;
    let p = ui.painter();
    p.rect_filled(track, track.height() / 2.0, mix(v.panel_fill, v.text_color(), 0.16));
    p.rect_filled(Rect::from_min_size(track.min, Vec2::new(track.width() * frac, track.height())), 2.0, accent);
    let knob = Rect::from_center_size(Pos2::new(track.left() + track.width() * frac, track.center().y), Vec2::new(12.0, 18.0));
    let hot = resp.hovered() || resp.dragged();
    p.rect_filled(knob, knob.height() / 2.0, v.panel_fill);
    p.rect_stroke(knob, knob.height() / 2.0, Stroke::new(1.5, if hot { accent } else { mix(v.panel_fill, v.text_color(), 0.45) }), egui::StrokeKind::Inside);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    out
}

#[allow(clippy::too_many_arguments)]
fn slider_row(ui: &mut egui::Ui, which: u8, value: u32, muted: bool, draw: &dyn Fn(&egui::Painter, Pos2, Color32), click: Option<(Act, &str)>, drag: &mut Option<(u8, u32)>, accent: Color32, acts: &mut Vec<Act>) -> Option<u32> {
    let v = ui.visuals().clone();
    let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), SLIDER), Sense::hover());
    let ir = Rect::from_center_size(Pos2::new(row.left() + 16.0, row.center().y), Vec2::new(30.0, 28.0));
    let col = if muted { v.weak_text_color() } else { v.text_color() };
    match click {
        Some((a, tip)) => {
            if tool_button(ui, ir, &format!("slider-{which}"), tip, &|p, c, _| draw(p, c, col)) {
                acts.push(a);
            }
        }
        None => draw(ui.painter(), ir.center(), col),
    }
    let shown = drag.filter(|d| d.0 == which).map(|d| d.1).unwrap_or(value);
    let label = if muted { t!("quick-muted").to_string() } else { format!("{shown}%") };
    ui.painter().text(Pos2::new(row.right() - 2.0, row.center().y), Align2::RIGHT_CENTER, label, ui_font(12.5), v.weak_text_color());
    let sr = Rect::from_min_max(Pos2::new(ir.right() + 8.0, row.top()), Pos2::new(row.right() - 50.0, row.bottom()));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(sr).layout(egui::Layout::left_to_right(egui::Align::Center)));
    slider(&mut child, which, value, drag, accent, sr.width())
}

/// Quick settings' width, by its style.
pub fn width(m: &Model) -> f32 {
    crate::quick_alt::width(m)
}

pub fn quick_settings(ui: &mut egui::Ui, drag: &mut Option<(u8, u32)>, m: &mut Model, kit: &mut Kit) {
    if m.s.quick_style != crate::config::QuickStyle::Classic {
        return crate::quick_alt::quick_settings(ui, drag, m, kit);
    }
    let accent = kit.accent(m.s);
    use crate::style::Slot;
    let (toggle, slide, playing) = (kit.tone(m.s, Slot::Toggle), kit.tone(m.s, Slot::Slider), kit.tone(m.s, Slot::Dot));
    let mut acts: Vec<Act> = Vec::new();
    ui.spacing_mut().item_spacing.y = 0.0;
    title_row(ui, m, kit, &mut acts);
    for (section, _) in sections(m, ui.ctx()) {
        ui.add_space(GAP);
        if !heading(ui, section.name(), None, &mut acts) {
            continue;
        }
        match section {
            Section::SoundDisplay => {
                if let Some((vol, muted)) = m.status.volume
                    && let Some(nv) = slider_row(ui, 0, vol, muted, &|p, c, col| glyph::speaker(p, c, muted, col), Some((Act::Mute, if muted { t!("quick-unmute") } else { t!("quick-mute") })), drag, slide, &mut acts)
                {
                    acts.push(Act::SetVolume(nv));
                }
                if let Some(b) = m.status.brightness
                    && let Some(nv) = slider_row(ui, 1, b, false, &|p, c, col| glyph::sun(p, c, col), None, drag, slide, &mut acts)
                {
                    acts.push(Act::SetBrightness(nv));
                }
            }
            Section::Toggles => toggle_tiles(ui, m, 2, toggle, accent, &mut acts),
            Section::Media => {
                let Some(md) = m.status.media.clone() else { continue };
                media_row(ui, &md, playing, &mut acts);
            }
        }
        ui.add_space(8.0);
    }
    m.acts.extend(acts);
}


/// The title row: who (their picture and name), how long up; settings and power as toolbar buttons.
pub(crate) fn title_row(ui: &mut egui::Ui, m: &Model, kit: &mut Kit, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let accent = kit.accent(m.s);
    let (fg, weak) = (v.text_color(), v.weak_text_color());
    let w = ui.available_width();
    // ---- the title row: who (their picture and name), how long up; settings and power as
    // toolbar buttons
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, HEAD), Sense::hover());
    let p = ui.painter().clone();
    let ar = Rect::from_center_size(Pos2::new(r.left() + 2.0 + AVATAR / 2.0, r.top() + 21.0), Vec2::splat(AVATAR));
    let name = if m.extra.user.is_empty() { crate::auth::login_name() } else { m.extra.user.clone() };
    match kit.avatar(ui.ctx()) {
        Some(t) => {
            egui::Image::from_texture(&t).corner_radius(AVATAR / 2.0).paint_at(ui, ar);
        }
        // No picture: their initial on the accent.
        None => {
            p.circle_filled(ar.center(), AVATAR / 2.0, accent);
            let initial = name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
            p.text(ar.center(), Align2::CENTER_CENTER, initial, ui_font(17.0), v.selection.stroke.color);
        }
    }
    let x = ar.right() + 10.0;
    let g = one_line(&p, &name, ui_font(15.0), v.strong_text_color(), w - (x - r.left()) - 84.0);
    p.galley(Pos2::new(x, r.top() + 13.0 - g.size().y / 2.0 + 1.0), g, v.strong_text_color());
    let up = crate::sys::uptime();
    let up_text = if up >= 86400 { t!("quick-up-days", days = (up / 86400).to_string(), hours = (up / 3600 % 24).to_string()) } else { t!("quick-up-hours", hours = (up / 3600).to_string(), minutes = (up / 60 % 60).to_string()) };
    let g = one_line(&p, &up_text, ui_font(12.0), weak, w - (x - r.left()) - 84.0);
    p.galley(Pos2::new(x, r.top() + 29.0), g, weak);
    let pr = Rect::from_center_size(Pos2::new(r.right() - 16.0, r.top() + 21.0), Vec2::new(32.0, 32.0));
    if tool_button(ui, pr, "power", t!("quick-lock-suspend-restart-shut-down"), &|p, c, col| glyph::power(p, c, col)) {
        acts.push(Act::Open(Popup::at(PopupKind::power(None), pr.center().x, m.output)));
    }
    let sr = pr.translate(Vec2::new(-38.0, 0.0));
    if tool_button(ui, sr, "settings", t!("quick-settings"), &|p, c, col| glyph::gear(p, c, col)) {
        acts.push(Act::Close);
        acts.push(Act::Settings);
    }
    // A hairline under the title, as under the apps' toolbars.
    p.line_segment([Pos2::new(r.left(), r.bottom() - 1.0), Pos2::new(r.right(), r.bottom() - 1.0)], Stroke::new(1.0, mix(v.panel_fill, fg, 0.08)));
}

/// Aged Beige's fill for a toggle that is on: `tone`, deepened toward the style's darkest edge on
/// the light face (lifted toward white on the dark one) as far as it takes to stand 3 to 1 off the
/// face of one that is off.
pub(crate) fn beige_held(v: &egui::Visuals, tone: Color32) -> Color32 {
    let c = rivet_look::beige::of(v);
    let toward = if c.dark_mode { Color32::WHITE } else { c.dark };
    (0..=20).map(|i| mix(tone, toward, i as f32 * 0.05)).find(|f| rivet_look::theme::contrast(*f, c.face) >= 3.0).unwrap_or(toward)
}

/// How tall [`toggle_grid`] draws the switches in `cols` columns.
pub fn toggles_height(m: &Model, cols: usize) -> f32 {
    toggles(m).len().div_ceil(cols.max(1)) as f32 * (TOGGLE + TGAP) - TGAP
}

/// The switches alone, as quick settings has them, in `cols` columns (the overview's card).
pub fn toggle_grid(ui: &mut egui::Ui, m: &mut Model, cols: usize, tone: Color32, accent: Color32) {
    let mut acts = Vec::new();
    toggle_tiles(ui, m, cols, tone, accent, &mut acts);
    m.acts.extend(acts);
}

fn toggle_tiles(ui: &mut egui::Ui, m: &Model, cols: usize, toggle: Color32, accent: Color32, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let retro = rivet_look::style::retro(ui.ctx());
    let beige = rivet_look::theme::beige_drawn();
    let (fg, weak) = (v.text_color(), v.weak_text_color());
    let w = ui.available_width();
    let tw = (w - (cols as f32 - 1.0) * TGAP) / cols as f32;
    for pair in toggles(m).chunks(cols.max(1)) {
        let (row, _) = ui.allocate_exact_size(Vec2::new(w, TOGGLE + TGAP), Sense::hover());
        for (k, t) in pair.iter().enumerate() {
            let r = Rect::from_min_size(Pos2::new(row.left() + k as f32 * (tw + TGAP), row.top()), Vec2::new(tw, TOGGLE));
            let resp = ui.interact(r, egui::Id::unique(("quick-toggle", t.title)), Sense::click()).role(Role::Switch, t.title).toggled(t.on).described(t.sub.as_str());
            // On: lit like a selected item in the apps; off: a quiet row. Aged Beige: a button
            // held in and filled in the accent (or the toggles' own color) when on, raised when off.
            let held = (beige && t.on).then(|| beige_held(&v, if toggle == accent { v.selection.bg_fill } else { toggle }));
            if beige {
                let c = rivet_look::beige::of(&v);
                let (fill, bevel) = match held {
                    Some(fill) => (if resp.hovered() { mix(fill, Color32::WHITE, 0.08) } else { fill }, rivet_look::beige::Bevel::Pressed),
                    None => (if resp.hovered() { mix(c.face, c.highlight, 0.35) } else { c.face }, rivet_look::beige::Bevel::Raised),
                };
                rivet_look::beige::paint_filled(ui.painter(), r, fill, bevel, &c);
            } else if t.on {
                // In the accent as every Rivet app's; in the toggles' own colour when they have one.
                let (fill, stroke) = if toggle == accent || retro { selected_tile(&v, v.panel_fill) } else { (mix(v.panel_fill, toggle, rivet_look::theme::lit(&v, 0.2)), Stroke::new(1.0, mix(v.panel_fill, toggle, rivet_look::theme::lit(&v, 0.6).min(1.0)))) };
                if retro {
                    // A solid sticker: an ink outline and a hard shadow.
                    ui.painter().rect_filled(r.translate(Vec2::splat(3.0)), r_md(), rivet_look::theme::retro_ink(&v));
                }
                ui.painter().rect_filled(r, r_md(), if resp.hovered() { mix(fill, fg, 0.05) } else { fill });
                ui.painter().rect_stroke(r, r_md(), stroke, egui::StrokeKind::Inside);
            } else {
                ui.painter().rect_filled(r, r_md(), mix(v.panel_fill, fg, if resp.hovered() { 0.09 } else { 0.04 }));
            }
            let icol = if let Some(fill) = held {
                rivet_look::theme::on(fill)
            } else if t.on && retro {
                v.strong_text_color()
            } else if t.on && toggle == accent {
                rivet_look::theme::selected_text(&v, toggle)
            } else if t.on {
                toggle
            } else {
                weak
            };
            let at = Pos2::new(r.left() + 22.0, r.center().y);
            (t.glyph)(ui.painter(), at, icol, t.on);
            let tcol = if let Some(fill) = held {
                rivet_look::theme::on(fill)
            } else if t.on && toggle == accent {
                rivet_look::theme::selected_text(&v, v.strong_text_color())
            } else if t.on {
                v.strong_text_color()
            } else {
                fg
            };
            ui.painter().text(Pos2::new(r.left() + 44.0, r.center().y - 9.0), Align2::LEFT_CENTER, t.title, ui_font(13.0), tcol);
            // Wi-Fi and Bluetooth: a › at the right opens their list.
            let more = match t.act {
                Act::Wifi(_) => Some((PopupKind::Network { ask: None }, t!("quick-networks"))),
                Act::Bluetooth(_) => Some((PopupKind::Bluetooth, t!("quick-devices"))),
                _ => None,
            };
            // VPN: its › opens the VPN page in Settings.
            let page = matches!(t.act, Act::Vpn(..)).then_some(("VPN", t!("quick-vpn-settings")));
            let room = if more.is_some() || page.is_some() { 26.0 } else { 0.0 };
            // On Retro's solid tile, the line under the title in the title's color, softened.
            let sub_col = if let Some(fill) = held {
                rivet_look::theme::weak_on(fill)
            } else if t.on && retro {
                mix(v.strong_text_color(), selected_tile(&v, v.panel_fill).0, 0.25)
            } else if t.on && toggle == accent {
                rivet_look::theme::selected_weak(&v, weak)
            } else {
                weak
            };
            let g = one_line(ui.painter(), &t.sub, ui_font(11.5), sub_col, r.width() - 52.0 - room);
            ui.painter().galley(Pos2::new(r.left() + 44.0, r.center().y + 2.0), g, sub_col);
            if more.is_some() || page.is_some() {
                let tip = more.as_ref().map(|m| m.1).or(page.map(|p| p.1)).unwrap_or_default();
                let mr = Rect::from_min_max(Pos2::new(r.right() - room - 2.0, r.top() + 6.0), Pos2::new(r.right() - 6.0, r.bottom() - 6.0));
                let mresp = ui.interact(mr, egui::Id::unique(("quick-more", t.title)), Sense::click()).role(Role::Button, tip);
                let beige_tile = held.is_some() || (t.on && toggle == accent && beige);
                if mresp.hovered() {
                    let under = held.unwrap_or(if beige_tile { selected_tile(&v, v.panel_fill).0 } else { v.panel_fill });
                    ui.painter().rect_filled(mr, r_sm(), mix(under, if beige_tile { tcol } else { fg }, 0.10));
                }
                let c = mr.center();
                let col = if beige_tile {
                    if mresp.hovered() { tcol } else { sub_col }
                } else if mresp.hovered() {
                    v.strong_text_color()
                } else {
                    weak
                };
                ui.painter().add(egui::Shape::line(vec![c + Vec2::new(-2.0, -4.5), c + Vec2::new(2.5, 0.0), c + Vec2::new(-2.0, 4.5)], Stroke::new(1.6, col)));
                if mresp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked() {
                    match (more, page) {
                        (Some((kind, _)), _) => acts.push(Act::Open(Popup::at(kind, mr.center().x, m.output))),
                        (_, Some((page, _))) => acts.extend([Act::Close, Act::SettingsPage(page)]),
                        _ => {}
                    }
                    continue;
                }
            }
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                acts.push(t.act.clone());
            }
        }
    }
}

/// What's playing as one row: its title and who it's by, previous, play or pause, and next.
pub fn media_row(ui: &mut egui::Ui, md: &crate::sys::Media, playing: Color32, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, MEDIA), Sense::hover());
    let p = ui.painter().clone();
    glyph::play(&p, Pos2::new(r.left() + 16.0, r.center().y), !md.playing, playing);
    let tw = r.width() - 150.0;
    let g = one_line(&p, if md.title.is_empty() { t!("quick-playing") } else { &md.title }, ui_font(13.5), v.strong_text_color(), tw);
    p.galley(Pos2::new(r.left() + 38.0, r.top() + 10.0), g, v.strong_text_color());
    let sub = if md.artist.is_empty() { md.player.clone() } else { md.artist.clone() };
    let g = one_line(&p, &sub, ui_font(12.0), weak, tw);
    p.galley(Pos2::new(r.left() + 38.0, r.top() + 31.0), g, weak);
    for (k, (cmd, tip)) in [("previous", t!("quick-previous")), ("play-pause", if md.playing { t!("quick-pause") } else { t!("quick-play") }), ("next", t!("quick-next"))].into_iter().enumerate() {
        let br = Rect::from_center_size(Pos2::new(r.right() - 92.0 + k as f32 * 36.0, r.center().y), Vec2::new(30.0, 30.0));
        let clicked = match k {
            1 => tool_button(ui, br, cmd, tip, &|p, c, col| glyph::play(p, c, !md.playing, col)),
            _ => tool_button(ui, br, cmd, tip, &|p, c, col| glyph::skip(p, c, k == 2, col)),
        };
        if clicked {
            acts.push(Act::Media([crate::mpris::Cmd::Previous, crate::mpris::Cmd::PlayPause, crate::mpris::Cmd::Next][k].clone()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_beige_toggle_that_is_on_stands_off_one_that_is_off() {
        let tones = [Color32::from_rgb(0xb8, 0xc5, 0xe4), Color32::from_rgb(0x1f, 0x2a, 0x7a), Color32::from_rgb(0xe8, 0x83, 0x1e), Color32::from_rgb(0xf6, 0xd3, 0x2d), Color32::from_rgb(0x26, 0xa2, 0x69)];
        for dark in [false, true] {
            let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
            v.selection.bg_fill = rivet_look::beige::accent(Color32::from_rgb(0x35, 0x84, 0xe4), dark);
            let face = rivet_look::beige::of(&v).face;
            for tone in tones {
                let held = beige_held(&v, tone);
                assert!(rivet_look::theme::contrast(held, face) >= 3.0, "dark={dark} {tone:?}: {held:?} on {face:?}");
                assert!(rivet_look::theme::contrast(rivet_look::theme::on(held), held) >= 4.5);
                assert!(rivet_look::theme::contrast(rivet_look::theme::weak_on(held), held) >= 4.5);
            }
        }
    }
}
