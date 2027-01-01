//! The other layouts for quick settings, explored behind the hidden `quick_style` setting
//! (`quick` has the classic one): Tiles, a grid of tiles in different sizes; Pills, big
//! rounded toggles with each list on a page of its own inside the card; Sidebar, a tall card down
//! the side of the screen with the notifications under the controls; Switchboard, a short strip of
//! round keys, faders and a tape counter. They show the same switches as the classic layout
//! (`quick::toggles`) and follow the style the same way: lit like a selected item, a hard
//! shadow in Retro, held in and raised in Aged Beige.

use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, Response, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::theme::{r_md, r_sm, selected_tile};

use crate::config::QuickStyle;
use crate::glyph;
use crate::quick::{PAD, Toggle, beige_held, title_row, toggles, tool_button};
use crate::style::Slot;
use crate::ui::{Act, Kit, Model, Popup, PopupKind, one_line, ui_font};

const GAP: f32 = 8.0;

/// A page of the Pills layout: a list shown in the card in place of the switches.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Page {
    #[default]
    Main,
    Wifi,
    Bluetooth,
    Sound,
}

impl Page {
    pub fn from(v: &str) -> Page {
        match v {
            "wifi" => Page::Wifi,
            "bluetooth" => Page::Bluetooth,
            "sound" => Page::Sound,
            _ => Page::Main,
        }
    }
}

fn page_id() -> egui::Id {
    egui::Id::unique("quick-alt-page")
}

fn page(ctx: &egui::Context) -> Page {
    ctx.data(|d| d.get_temp::<Page>(page_id())).unwrap_or_default()
}

pub fn open_page(ctx: &egui::Context, p: Page) {
    ctx.data_mut(|d| d.insert_temp(page_id(), p));
}

pub fn width(m: &Model) -> f32 {
    match m.s.quick_style {
        QuickStyle::Sidebar => 380.0,
        QuickStyle::Switchboard => 760.0,
        _ => 408.0,
    }
}

pub fn height(m: &Model, ctx: &egui::Context) -> f32 {
    match m.s.quick_style {
        QuickStyle::Tiles => tiles_height(m),
        QuickStyle::Pills => pills_height(m, ctx),
        // As tall as the screen allows: the popup keeps it clear of the panels.
        QuickStyle::Sidebar => 4000.0,
        QuickStyle::Switchboard => board_height(m),
        _ => crate::quick::height(m, ctx),
    }
}

pub fn quick_settings(ui: &mut egui::Ui, drag: &mut Option<(u8, u32)>, m: &mut Model, kit: &mut Kit) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut acts = Vec::new();
    match m.s.quick_style {
        QuickStyle::Tiles => tiles(ui, drag, m, kit, &mut acts),
        QuickStyle::Pills => pills(ui, drag, m, kit, &mut acts),
        QuickStyle::Sidebar => sidebar(ui, drag, m, kit, &mut acts),
        QuickStyle::Switchboard => switchboard(ui, drag, m, kit, &mut acts),
        _ => {}
    }
    m.acts.extend(acts);
}

// ------------------------------------------------------------------ shared parts

/// The colors for what's drawn on a surface [`surface`] painted.
#[derive(Clone, Copy)]
pub(crate) struct Ink {
    pub icon: Color32,
    pub text: Color32,
    pub sub: Color32,
    /// What the surface was filled with (for hover fills on it).
    pub under: Color32,
}

/// A switch's surface, in the style's way: lit like a selected item when on (in the toggles'
/// own color when they have one), a quiet fill when off; a hard shadow in Retro; held in or
/// raised in Aged Beige, whose surfaces are square.
pub(crate) fn surface(ui: &egui::Ui, r: Rect, radius: f32, on: bool, hot: bool, tone: Color32, accent: Color32) -> Ink {
    let v = ui.visuals();
    let p = ui.painter();
    let retro = rivet_look::style::retro(ui.ctx());
    let beige = rivet_look::theme::beige_drawn();
    let (fg, weak) = (v.text_color(), v.weak_text_color());
    let held = (beige && on).then(|| beige_held(v, if tone == accent { v.selection.bg_fill } else { tone }));
    let under;
    if beige {
        let c = rivet_look::beige::of(v);
        let (fill, bevel) = match held {
            Some(fill) => (if hot { mix(fill, Color32::WHITE, 0.08) } else { fill }, rivet_look::beige::Bevel::Pressed),
            None => (if hot { mix(c.face, c.highlight, 0.35) } else { c.face }, rivet_look::beige::Bevel::Raised),
        };
        rivet_look::beige::paint_filled(p, r, fill, bevel, &c);
        under = fill;
    } else if on {
        let (fill, stroke) = if tone == accent || retro { selected_tile(v, v.panel_fill) } else { (mix(v.panel_fill, tone, rivet_look::theme::lit(v, 0.2)), Stroke::new(1.0, mix(v.panel_fill, tone, rivet_look::theme::lit(v, 0.6).min(1.0)))) };
        if retro {
            p.rect_filled(r.translate(Vec2::splat(3.0)), radius, rivet_look::theme::retro_ink(v));
        }
        let fill = if hot { mix(fill, fg, 0.05) } else { fill };
        p.rect_filled(r, radius, fill);
        p.rect_stroke(r, radius, stroke, egui::StrokeKind::Inside);
        under = fill;
    } else {
        under = mix(v.panel_fill, fg, if hot { 0.09 } else { 0.04 });
        p.rect_filled(r, radius, under);
        if retro {
            p.rect_stroke(r, radius, Stroke::new(1.0, mix(v.panel_fill, rivet_look::theme::retro_frame(v), 0.5)), egui::StrokeKind::Inside);
        }
    }
    let icon = if let Some(fill) = held {
        rivet_look::theme::on(fill)
    } else if on && retro {
        v.strong_text_color()
    } else if on && tone == accent {
        rivet_look::theme::selected_text(v, tone)
    } else if on {
        tone
    } else {
        weak
    };
    let text = if let Some(fill) = held {
        rivet_look::theme::on(fill)
    } else if on && tone == accent {
        rivet_look::theme::selected_text(v, v.strong_text_color())
    } else if on {
        v.strong_text_color()
    } else {
        fg
    };
    let sub = if let Some(fill) = held {
        rivet_look::theme::weak_on(fill)
    } else if on && retro {
        mix(v.strong_text_color(), selected_tile(v, v.panel_fill).0, 0.25)
    } else if on && tone == accent {
        rivet_look::theme::selected_weak(v, weak)
    } else {
        weak
    };
    Ink { icon, text, sub, under }
}

/// The ring round whatever has the keyboard's focus.
pub(crate) fn focus_ring(ui: &egui::Ui, resp: &Response, r: Rect, radius: f32, accent: Color32) {
    if resp.has_focus() {
        ui.painter().rect_stroke(r.expand(2.0), radius + 2.0, Stroke::new(2.0, accent), egui::StrokeKind::Outside);
    }
}

pub(crate) fn radius_for(r: Rect, round: bool) -> f32 {
    if rivet_look::theme::beige_drawn() {
        0.0
    } else if round {
        (r.height().min(r.width()) / 2.0).floor()
    } else {
        r_md() as f32
    }
}

/// The list a switch opens from its ›: Wi-Fi's networks, Bluetooth's devices, the VPN page.
pub(crate) fn more_of(t: &Toggle) -> Option<(Page, &'static str)> {
    match t.act {
        Act::Wifi(_) => Some((Page::Wifi, t!("quick-networks"))),
        Act::Bluetooth(_) => Some((Page::Bluetooth, t!("quick-devices"))),
        Act::Vpn(..) => Some((Page::Main, t!("quick-vpn-settings"))),
        _ => None,
    }
}

/// Opens what a › stands for: a page of the card (Pills), else the popup it has of its own.
pub(crate) fn open_more(ui: &egui::Ui, m: &Model, page: Page, at_x: f32, in_card: bool, acts: &mut Vec<Act>) {
    match page {
        Page::Main => acts.extend([Act::Close, Act::SettingsPage("VPN")]),
        p if in_card => open_page(ui.ctx(), p),
        Page::Wifi => acts.push(Act::Open(Popup::at(PopupKind::Network { ask: None }, at_x, m.output))),
        Page::Bluetooth => acts.push(Act::Open(Popup::at(PopupKind::Bluetooth, at_x, m.output))),
        Page::Sound => acts.push(Act::Open(Popup::at(PopupKind::Sound { drag: None }, at_x, m.output))),
    }
}

/// A small › button at `r` on a surface; true when clicked.
pub(crate) fn chevron_button(ui: &mut egui::Ui, r: Rect, id: &str, tip: &str, ink: Ink) -> bool {
    let resp = ui.interact(r, egui::Id::unique(("quick-alt-more", id)), Sense::click()).role(Role::Button, tip);
    if resp.hovered() {
        ui.painter().rect_filled(r, if rivet_look::theme::beige_drawn() { 0.0 } else { r_sm() as f32 }, mix(ink.under, ink.text, 0.12));
    }
    glyph::chevron(ui.painter(), r.center(), if resp.hovered() { ink.text } else { ink.sub }, true);
    focus_ring(ui, &resp, r, r_sm() as f32, ui.visuals().selection.bg_fill);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked()
}

/// A wide switch: its symbol, its name over what it's set to, and a › when it has a list.
#[allow(clippy::too_many_arguments)]
fn wide_switch(ui: &mut egui::Ui, m: &Model, r: Rect, t: &Toggle, round: bool, tone: Color32, accent: Color32, in_card: bool, acts: &mut Vec<Act>) {
    let resp = ui.interact(r, egui::Id::unique(("quick-alt-switch", t.title)), Sense::click()).role(Role::Switch, t.title).toggled(t.on).described(t.sub.as_str());
    let radius = radius_for(r, round);
    let ink = surface(ui, r, radius, t.on, resp.hovered(), tone, accent);
    let p = ui.painter().clone();
    let inset = if round { r.height() / 2.0 } else { 22.0 };
    if round && !rivet_look::theme::beige_drawn() {
        // The symbol on a disc of its own, as a pill's cap.
        let c = Pos2::new(r.left() + inset, r.center().y);
        let disc = if t.on { mix(ink.under, ink.icon, 0.16) } else { mix(ink.under, ui.visuals().text_color(), 0.06) };
        p.circle_filled(c, r.height() / 2.0 - 7.0, disc);
    }
    (t.glyph)(&p, Pos2::new(r.left() + inset, r.center().y), ink.icon, t.on);
    let more = more_of(t).filter(|(pg, _)| *pg != Page::Main || matches!(t.act, Act::Vpn(..)));
    let room = if more.is_some() { 30.0 } else { 0.0 };
    let x = r.left() + inset + if round { r.height() / 2.0 - 2.0 } else { 22.0 };
    let tw = r.right() - x - 10.0 - room;
    let g = one_line(&p, t.title, ui_font(13.0), ink.text, tw);
    p.galley(Pos2::new(x, r.center().y - 17.0 + 1.0), g, ink.text);
    let g = one_line(&p, &t.sub, ui_font(11.5), ink.sub, tw);
    p.galley(Pos2::new(x, r.center().y + 1.0), g, ink.sub);
    focus_ring(ui, &resp, r, radius, accent);
    if let Some((pg, tip)) = more {
        let mr = Rect::from_min_max(Pos2::new(r.right() - room - if round { 10.0 } else { 4.0 }, r.top() + 8.0), Pos2::new(r.right() - if round { 10.0 } else { 6.0 }, r.bottom() - 8.0));
        if chevron_button(ui, mr, t.title, tip, ink) {
            open_more(ui, m, pg, mr.center().x, in_card, acts);
            return;
        }
    }
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        acts.push(t.act.clone());
    }
}

/// The value a slider is dragged to (or stepped to with the arrow keys while it has the focus),
/// and what it shows now.
pub(crate) fn drag_value(resp: &Response, which: u8, value: u32, drag: &mut Option<(u8, u32)>, left: f32, width: f32) -> (u32, Option<u32>) {
    let mut out = None;
    if resp.is_pointer_button_down_on()
        && let Some(p) = resp.interact_pointer_pos()
    {
        let nv = (((p.x - left) / width).clamp(0.0, 1.0) * 100.0).round() as u32;
        if *drag != Some((which, nv)) {
            *drag = Some((which, nv));
            out = Some(nv);
        }
    } else if drag.is_some_and(|d| d.0 == which) {
        *drag = None;
    }
    if resp.has_focus() {
        let step = resp.ctx.input(|i| i.key_pressed(Key::ArrowRight) as i32 - i.key_pressed(Key::ArrowLeft) as i32 + 10 * (i.key_pressed(Key::PageUp) as i32 - i.key_pressed(Key::PageDown) as i32));
        if step != 0 {
            out = Some((value as i32 + step * 5).clamp(0, 100) as u32);
        }
    }
    let shown = out.or(drag.filter(|d| d.0 == which).map(|d| d.1)).unwrap_or(value);
    (shown, out)
}

pub(crate) fn slider_role(resp: Response, which: u8, value: u32) -> Response {
    let resp = resp.role(Role::Slider, if which == 0 { t!("quick-volume") } else { t!("quick-brightness") });
    resp.ctx.accesskit_node_builder(resp.id, |n| {
        n.set_numeric_value(value as f64);
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(100.0);
        n.set_value(format!("{value}%"));
    });
    resp
}

/// A thick slider that fills up to its value, with its symbol inside at the left (a click
/// there mutes, for the volume) and the value at the right.
#[allow(clippy::too_many_arguments)]
pub(crate) fn fat_slider(ui: &mut egui::Ui, r: Rect, which: u8, value: u32, muted: bool, round: bool, drag: &mut Option<(u8, u32)>, tone: Color32, draw: &dyn Fn(&egui::Painter, Pos2, Color32), acts: &mut Vec<Act>) -> Option<u32> {
    let v = ui.visuals().clone();
    let beige = rivet_look::theme::beige_drawn();
    let retro = rivet_look::style::retro(ui.ctx());
    let radius = radius_for(r, round);
    let icon_r = Rect::from_min_size(r.min, Vec2::new(r.height().max(40.0), r.height()));
    let track = Rect::from_min_max(Pos2::new(icon_r.right(), r.top()), r.max);
    let resp = slider_role(ui.interact(r.with_min_x(icon_r.right()), egui::Id::unique(("quick-alt-slider", which)), Sense::click_and_drag()), which, value);
    let (shown, out) = drag_value(&resp, which, value, drag, track.left() + 4.0, track.width() - 8.0);
    let frac = if muted { 0.0 } else { shown.min(100) as f32 / 100.0 };
    let p = ui.painter().clone();
    let fill_w = icon_r.width() + (track.width()) * frac;
    let fill = Rect::from_min_size(r.min, Vec2::new(fill_w.max(icon_r.width()), r.height()));
    let lit_tone = if muted { mix(v.panel_fill, v.text_color(), 0.25) } else { tone };
    if beige {
        let c = rivet_look::beige::of(&v);
        rivet_look::beige::paint_filled(&p, r, c.face, rivet_look::beige::Bevel::Sunken, &c);
        p.rect_filled(fill.shrink(2.0), rivet_look::theme::r_xs(), beige_held(&v, lit_tone));
    } else {
        if retro {
            p.rect_filled(r.translate(Vec2::splat(3.0)), radius, rivet_look::theme::retro_ink(&v));
        }
        p.rect_filled(r, radius, mix(v.panel_fill, v.text_color(), if retro { 0.0 } else { 0.08 }));
        let clip = p.with_clip_rect(fill);
        clip.rect_filled(r, radius, lit_tone);
        if retro {
            p.rect_stroke(r, radius, Stroke::new(1.5, rivet_look::theme::retro_frame(&v)), egui::StrokeKind::Inside);
        }
    }
    let on_fill = if beige { rivet_look::theme::on(beige_held(&v, lit_tone)) } else { rivet_look::theme::on(lit_tone) };
    let ic = icon_r.center() + Vec2::new(2.0, 0.0);
    let label = if muted { t!("quick-muted").to_string() } else { format!("{shown}%") };
    let lcol = if fill.right() > r.right() - 40.0 { on_fill } else { v.weak_text_color() };
    p.text(Pos2::new(r.right() - 14.0, r.center().y), Align2::RIGHT_CENTER, label, ui_font(12.5), lcol);
    if which == 0 {
        let tip = if muted { t!("quick-unmute") } else { t!("quick-mute") };
        let br = icon_r.shrink(6.0);
        let bresp = ui.interact(br, egui::Id::unique(("quick-alt-mute", which)), Sense::click()).role(Role::Button, tip);
        if bresp.hovered() {
            p.rect_filled(br, radius_for(br, round), mix(lit_tone, on_fill, 0.15));
        }
        draw(&p, ic, if muted { v.text_color() } else { on_fill });
        focus_ring(ui, &bresp, br, radius_for(br, round), v.selection.bg_fill);
        if bresp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked() {
            acts.push(Act::Mute);
        }
    } else {
        draw(&p, ic, on_fill);
    }
    focus_ring(ui, &resp, r, radius, v.selection.bg_fill);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    out
}

/// What's playing: the cover (or a play symbol on a tile), the title over who it's by, and
/// previous, play or pause and next. `round`: a round cover and buttons, for Pills.
#[allow(clippy::too_many_arguments)]
pub(crate) fn media_card(ui: &mut egui::Ui, r: Rect, md: &crate::sys::Media, m: &Model, kit: &mut Kit, round: bool, with_bar: bool, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let tone = kit.tone(m.s, Slot::Dot);
    let radius = radius_for(r, round && r.height() < 80.0);
    let ink = surface(ui, r, radius, false, false, tone, tone);
    let p = ui.painter().clone();
    let art = r.height() - 16.0;
    let cr = Rect::from_min_size(r.min + Vec2::splat(8.0), Vec2::splat(art));
    let cradius = if round { art / 2.0 } else { radius_for(cr, false) };
    match kit.cover(ui.ctx(), &md.art) {
        Some(c) => crate::bar::rounded_image(&p, &c.tex, cr, cradius, Color32::WHITE),
        None => {
            p.rect_filled(cr, cradius, mix(ink.under, tone, 0.22));
            glyph::play(&p, cr.center(), !md.playing, tone);
        }
    }
    let x = cr.right() + 12.0;
    let bw = 3.0 * 34.0;
    let tw = r.right() - x - bw - 12.0;
    let title = if md.title.is_empty() { t!("quick-playing") } else { md.title.as_str() };
    let cy = if with_bar { r.center().y - 6.0 } else { r.center().y };
    let g = one_line(&p, title, ui_font(13.5), v.strong_text_color(), tw);
    p.galley(Pos2::new(x, cy - 18.0), g, v.strong_text_color());
    let sub = if md.artist.is_empty() { md.player.clone() } else { md.artist.clone() };
    let g = one_line(&p, &sub, ui_font(12.0), ink.sub, tw);
    p.galley(Pos2::new(x, cy + 1.0), g, ink.sub);
    for (k, (cmd, tip)) in [("previous", t!("quick-previous")), ("play-pause", if md.playing { t!("quick-pause") } else { t!("quick-play") }), ("next", t!("quick-next"))].into_iter().enumerate() {
        let br = Rect::from_center_size(Pos2::new(r.right() - bw - 4.0 + 17.0 + k as f32 * 34.0, cy), Vec2::splat(30.0));
        if k == 1 && round && !rivet_look::theme::beige_drawn() {
            p.circle_filled(br.center(), 17.0, tone);
        }
        let on_tone = rivet_look::theme::on(tone);
        let clicked = match k {
            1 if round && !rivet_look::theme::beige_drawn() => tool_button(ui, br, cmd, tip, &|p, c, _| glyph::play(p, c, !md.playing, on_tone)),
            1 => tool_button(ui, br, cmd, tip, &|p, c, col| glyph::play(p, c, !md.playing, col)),
            _ => tool_button(ui, br, cmd, tip, &|p, c, col| glyph::skip(p, c, k == 2, col)),
        };
        if clicked {
            acts.push(Act::Media([crate::mpris::Cmd::Previous, crate::mpris::Cmd::PlayPause, crate::mpris::Cmd::Next][k].clone()));
        }
    }
    if with_bar {
        let (at, len) = m.status.media_pos;
        let track = Rect::from_min_size(Pos2::new(x, r.bottom() - 17.0), Vec2::new(r.right() - x - 14.0, 3.0));
        p.rect_filled(track, rivet_look::theme::r_xs(), mix(ink.under, v.text_color(), 0.14));
        let f = if len > 0 { (at as f32 / len as f32).clamp(0.0, 1.0) } else { 0.0 };
        p.rect_filled(Rect::from_min_size(track.min, Vec2::new(track.width() * f, 3.0)), rivet_look::theme::r_xs(), tone);
    }
}

/// A name wrapped to two lines at most, each line centred on where it's painted.
pub(crate) fn centred(p: &egui::Painter, text: &str, font: FontId, color: Color32, max_w: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(text.to_string(), egui::TextFormat { font_id: font, color, ..Default::default() });
    job.wrap = egui::text::TextWrapping { max_width: max_w.max(10.0), max_rows: 2, break_anywhere: false, overflow_character: Some('…') };
    job.halign = egui::Align::Center;
    p.layout_job(job)
}

// ------------------------------------------------------------------ Tiles

/// A tile in the grid: how many columns it spans, how tall, and what it holds.
enum Tile {
    Wide(usize),
    Small(usize),
    Slider(u8),
    Media,
}

const COLS: usize = 4;

fn tile_plan(m: &Model) -> Vec<(usize, f32, Tile)> {
    let ts = toggles(m);
    let mut v = Vec::new();
    let wide: Vec<usize> = ts.iter().enumerate().filter(|(_, t)| matches!(t.act, Act::Wifi(_) | Act::Bluetooth(_))).map(|(i, _)| i).collect();
    for i in &wide {
        v.push((2, 64.0, Tile::Wide(*i)));
    }
    if m.status.volume.is_some() {
        v.push((COLS, 44.0, Tile::Slider(0)));
    }
    if m.status.brightness.is_some() {
        v.push((COLS, 44.0, Tile::Slider(1)));
    }
    for i in (0..ts.len()).filter(|i| !wide.contains(i)) {
        v.push((1, 80.0, Tile::Small(i)));
    }
    if m.status.media.is_some() {
        v.push((COLS, 92.0, Tile::Media));
    }
    v
}

/// The plan's rows: each tile with its column, filled left to right.
fn tile_rows(plan: &[(usize, f32, Tile)]) -> Vec<Vec<(usize, usize)>> {
    let mut rows: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut col = COLS;
    for (i, (span, _, _)) in plan.iter().enumerate() {
        if col + span > COLS {
            rows.push(Vec::new());
            col = 0;
        }
        rows.last_mut().unwrap().push((i, col));
        col += span;
    }
    rows
}

fn tiles_height(m: &Model) -> f32 {
    let plan = tile_plan(m);
    let rows = tile_rows(&plan);
    2.0 * PAD + crate::quick::HEAD + GAP * 2.0 + rows.iter().map(|r| r.iter().map(|(i, _)| plan[*i].1).fold(0.0, f32::max) + GAP).sum::<f32>()
}

fn tiles(ui: &mut egui::Ui, drag: &mut Option<(u8, u32)>, m: &mut Model, kit: &mut Kit, acts: &mut Vec<Act>) {
    let accent = kit.accent(m.s);
    let (tone, slide) = (kit.tone(m.s, Slot::Toggle), kit.tone(m.s, Slot::Slider));
    title_row(ui, m, kit, acts);
    ui.add_space(GAP * 2.0);
    let w = ui.available_width();
    let cell = (w - (COLS as f32 - 1.0) * GAP) / COLS as f32;
    let plan = tile_plan(m);
    let ts = toggles(m);
    for row in tile_rows(&plan) {
        let h = row.iter().map(|(i, _)| plan[*i].1).fold(0.0, f32::max);
        let (band, _) = ui.allocate_exact_size(Vec2::new(w, h + GAP), Sense::hover());
        for (i, col) in row {
            let (span, th, tile) = &plan[i];
            let r = Rect::from_min_size(Pos2::new(band.left() + col as f32 * (cell + GAP), band.top()), Vec2::new(cell * *span as f32 + GAP * (*span as f32 - 1.0), *th));
            match tile {
                Tile::Wide(k) => wide_switch(ui, m, r, &ts[*k], false, tone, accent, false, acts),
                Tile::Small(k) => small_tile(ui, r, &ts[*k], tone, accent, acts),
                Tile::Slider(0) => {
                    if let Some((vol, muted)) = m.status.volume {
                        let sr = r.with_max_x(r.right() - 44.0);
                        if let Some(nv) = fat_slider(ui, sr, 0, vol, muted, false, drag, slide, &|p, c, col| glyph::speaker(p, c, muted, col), acts) {
                            acts.push(Act::SetVolume(nv));
                        }
                        let or = Rect::from_min_max(Pos2::new(r.right() - 36.0, r.top()), r.max);
                        let resp = ui.interact(or, egui::Id::unique("quick-alt-outputs"), Sense::click()).role(Role::Button, t!("quick-outputs"));
                        let ink = surface(ui, or, radius_for(or, false), false, resp.hovered(), tone, accent);
                        glyph::chevron(ui.painter(), or.center(), ink.text, true);
                        focus_ring(ui, &resp, or, radius_for(or, false), accent);
                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t!("quick-outputs")).clicked() {
                            open_more(ui, m, Page::Sound, or.center().x, false, acts);
                        }
                    }
                }
                Tile::Slider(_) => {
                    if let Some(b) = m.status.brightness
                        && let Some(nv) = fat_slider(ui, r, 1, b, false, false, drag, slide, &|p, c, col| glyph::sun(p, c, col), acts)
                    {
                        acts.push(Act::SetBrightness(nv));
                    }
                }
                Tile::Media => {
                    if let Some(md) = m.status.media.clone() {
                        media_card(ui, r, &md, m, kit, false, true, acts);
                    }
                }
            }
        }
    }
}

/// A square tile: the symbol over its name (two lines at most).
fn small_tile(ui: &mut egui::Ui, r: Rect, t: &Toggle, tone: Color32, accent: Color32, acts: &mut Vec<Act>) {
    let resp = ui.interact(r, egui::Id::unique(("quick-alt-tile", t.title)), Sense::click()).role(Role::Switch, t.title).toggled(t.on).described(t.sub.as_str());
    let radius = radius_for(r, false);
    let ink = surface(ui, r, radius, t.on, resp.hovered(), tone, accent);
    let p = ui.painter().clone();
    (t.glyph)(&p, Pos2::new(r.center().x, r.top() + 24.0), ink.icon, t.on);
    let g = centred(&p, t.title, ui_font(11.5), ink.text, r.width() - 10.0);
    p.galley(Pos2::new(r.center().x, r.top() + 42.0), g, ink.text);
    focus_ring(ui, &resp, r, radius, accent);
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t.sub.as_str()).clicked() {
        acts.push(t.act.clone());
    }
}

// ------------------------------------------------------------------ Pills

const PILL: f32 = 60.0;
const FAT: f32 = 48.0;
const BACK: f32 = 40.0;

fn pills_height(m: &Model, ctx: &egui::Context) -> f32 {
    let head = 2.0 * PAD + crate::quick::HEAD + GAP * 2.0;
    match page(ctx) {
        Page::Main => {
            let sliders = (m.status.volume.is_some() as usize + m.status.brightness.is_some() as usize) as f32 * (FAT + GAP);
            let rows = toggles(m).len().div_ceil(2) as f32 * (PILL + GAP);
            head + sliders + GAP + rows + if m.status.media.is_some() { GAP + 68.0 } else { 0.0 }
        }
        Page::Wifi => 2.0 * PAD + BACK + crate::conn::height(&PopupKind::Network { ask: None }, m) - 28.0 + 6.0,
        Page::Bluetooth => 2.0 * PAD + BACK + crate::conn::height(&PopupKind::Bluetooth, m) - 28.0 + 6.0,
        Page::Sound => 2.0 * PAD + BACK + crate::sound_pop::height(m) - 28.0 + 6.0,
    }
}

fn pills(ui: &mut egui::Ui, drag: &mut Option<(u8, u32)>, m: &mut Model, kit: &mut Kit, acts: &mut Vec<Act>) {
    let accent = kit.accent(m.s);
    let (tone, slide) = (kit.tone(m.s, Slot::Toggle), kit.tone(m.s, Slot::Slider));
    let pg = page(ui.ctx());
    if pg != Page::Main {
        return pill_page(ui, pg, m, kit);
    }
    title_row(ui, m, kit, acts);
    ui.add_space(GAP * 2.0);
    let w = ui.available_width();
    if let Some((vol, muted)) = m.status.volume {
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, FAT + GAP), Sense::hover());
        let r = Rect::from_min_size(r.min, Vec2::new(w - FAT - GAP, FAT));
        if let Some(nv) = fat_slider(ui, r, 0, vol, muted, true, drag, slide, &|p, c, col| glyph::speaker(p, c, muted, col), acts) {
            acts.push(Act::SetVolume(nv));
        }
        let or = Rect::from_min_size(Pos2::new(r.right() + GAP, r.top()), Vec2::splat(FAT));
        let resp = ui.interact(or, egui::Id::unique("quick-alt-outputs"), Sense::click()).role(Role::Button, t!("quick-outputs"));
        let ink = surface(ui, or, radius_for(or, true), false, resp.hovered(), tone, accent);
        glyph::chevron(ui.painter(), or.center(), ink.text, true);
        focus_ring(ui, &resp, or, radius_for(or, true), accent);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t!("quick-outputs")).clicked() {
            open_page(ui.ctx(), Page::Sound);
        }
    }
    if let Some(b) = m.status.brightness {
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, FAT + GAP), Sense::hover());
        let r = Rect::from_min_size(r.min, Vec2::new(w, FAT));
        if let Some(nv) = fat_slider(ui, r, 1, b, false, true, drag, slide, &|p, c, col| glyph::sun(p, c, col), acts) {
            acts.push(Act::SetBrightness(nv));
        }
    }
    ui.add_space(GAP);
    let tw = (w - GAP) / 2.0;
    for pair in toggles(m).chunks(2) {
        let (row, _) = ui.allocate_exact_size(Vec2::new(w, PILL + GAP), Sense::hover());
        for (k, t) in pair.iter().enumerate() {
            let r = Rect::from_min_size(Pos2::new(row.left() + k as f32 * (tw + GAP), row.top()), Vec2::new(tw, PILL));
            wide_switch(ui, m, r, t, true, tone, accent, true, acts);
        }
    }
    if let Some(md) = m.status.media.clone() {
        ui.add_space(GAP);
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 68.0), Sense::hover());
        media_card(ui, r, &md, m, kit, true, false, acts);
    }
}

fn ask_id() -> egui::Id {
    egui::Id::unique("quick-alt-ask")
}

fn sound_drag_id() -> egui::Id {
    egui::Id::unique("quick-alt-sound-drag")
}

/// A page of the Pills layout: a Back button, then the list as its own popup has it.
fn pill_page(ui: &mut egui::Ui, pg: Page, m: &mut Model, kit: &mut Kit) {
    let v = ui.visuals().clone();
    let w = ui.available_width();
    let (row, _) = ui.allocate_exact_size(Vec2::new(w, BACK), Sense::hover());
    let label = t!("quick-back");
    let g = ui.painter().layout_no_wrap(label.to_string(), ui_font(13.0), v.text_color());
    let br = Rect::from_min_size(row.min, Vec2::new(g.size().x + 36.0, 32.0));
    let resp = ui.interact(br, egui::Id::unique("quick-alt-back"), Sense::click()).role(Role::Button, label);
    if resp.hovered() {
        ui.painter().rect_filled(br, r_sm(), mix(v.panel_fill, v.text_color(), 0.09));
    }
    glyph::chevron(ui.painter(), Pos2::new(br.left() + 13.0, br.center().y), v.text_color(), false);
    ui.painter().galley(Pos2::new(br.left() + 26.0, br.center().y - g.size().y / 2.0), g, v.text_color());
    focus_ring(ui, &resp, br, r_sm() as f32, v.selection.bg_fill);
    let back = resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() || ui.input(|i| i.key_pressed(Key::Backspace));
    if back {
        open_page(ui.ctx(), Page::Main);
        return;
    }
    let ctx = ui.ctx().clone();
    match pg {
        Page::Wifi => {
            let mut ask = ctx.data(|d| d.get_temp::<Option<(String, String)>>(ask_id())).flatten();
            crate::conn::network(ui, &mut ask, m, kit);
            ctx.data_mut(|d| d.insert_temp(ask_id(), ask));
        }
        Page::Bluetooth => crate::conn::bluetooth(ui, m, kit),
        Page::Sound => {
            let mut drag = ctx.data(|d| d.get_temp::<Option<(u64, u32)>>(sound_drag_id())).flatten();
            crate::sound_pop::popup(ui, &mut drag, m, kit);
            ctx.data_mut(|d| d.insert_temp(sound_drag_id(), drag));
        }
        Page::Main => {}
    }
}

// ------------------------------------------------------------------ Sidebar

const CHIP: f32 = 44.0;

fn sidebar(ui: &mut egui::Ui, drag: &mut Option<(u8, u32)>, m: &mut Model, kit: &mut Kit, acts: &mut Vec<Act>) {
    let accent = kit.accent(m.s);
    let (tone, slide) = (kit.tone(m.s, Slot::Toggle), kit.tone(m.s, Slot::Slider));
    title_row(ui, m, kit, acts);
    ui.add_space(GAP * 2.0);
    let w = ui.available_width();
    if let Some(md) = m.status.media.clone() {
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 96.0 + GAP), Sense::hover());
        media_card(ui, Rect::from_min_size(r.min, Vec2::new(w, 96.0)), &md, m, kit, false, true, acts);
    }
    for (which, val, muted) in [(0u8, m.status.volume.map(|v| v.0), m.status.volume.is_some_and(|v| v.1)), (1u8, m.status.brightness, false)] {
        let Some(val) = val else { continue };
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 40.0 + GAP), Sense::hover());
        let r = Rect::from_min_size(r.min, Vec2::new(w, 40.0));
        let out = if which == 0 { fat_slider(ui, r, 0, val, muted, false, drag, slide, &|p, c, col| glyph::speaker(p, c, muted, col), acts) } else { fat_slider(ui, r, 1, val, false, false, drag, slide, &|p, c, col| glyph::sun(p, c, col), acts) };
        if let Some(nv) = out {
            acts.push(if which == 0 { Act::SetVolume(nv) } else { Act::SetBrightness(nv) });
        }
    }
    ui.add_space(GAP);
    // The switches as chips; Do Not Disturb is the bell over the notifications.
    let ts: Vec<Toggle> = toggles(m).into_iter().filter(|t| !matches!(t.act, Act::Dnd(_))).collect();
    let cw = (w - GAP) / 2.0;
    for pair in ts.chunks(2) {
        let (row, _) = ui.allocate_exact_size(Vec2::new(w, CHIP + GAP), Sense::hover());
        for (k, t) in pair.iter().enumerate() {
            let r = Rect::from_min_size(Pos2::new(row.left() + k as f32 * (cw + GAP), row.top()), Vec2::new(cw, CHIP));
            chip(ui, m, r, t, tone, accent, acts);
        }
    }
    ui.add_space(GAP);
    let v = ui.visuals().clone();
    let (line, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
    ui.painter().line_segment([line.left_center(), line.right_center()], Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.08)));
    ui.add_space(GAP * 1.5);
    let rest = ui.available_rect_before_wrap();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rest).layout(egui::Layout::top_down(egui::Align::Min)));
    let mut inner = std::mem::take(m.acts);
    m.acts.clear();
    crate::notes_pop::popup(&mut child, m, kit);
    inner.append(m.acts);
    *m.acts = inner;
}

/// A chip: the symbol and the name on one line, with a › when it has a list.
fn chip(ui: &mut egui::Ui, m: &Model, r: Rect, t: &Toggle, tone: Color32, accent: Color32, acts: &mut Vec<Act>) {
    let resp = ui.interact(r, egui::Id::unique(("quick-alt-chip", t.title)), Sense::click()).role(Role::Switch, t.title).toggled(t.on).described(t.sub.as_str());
    let radius = radius_for(r, false);
    let ink = surface(ui, r, radius, t.on, resp.hovered(), tone, accent);
    let p = ui.painter().clone();
    (t.glyph)(&p, Pos2::new(r.left() + 20.0, r.center().y), ink.icon, t.on);
    let more = more_of(t);
    let room = if more.is_some() { 26.0 } else { 0.0 };
    let g = one_line(&p, t.title, ui_font(12.5), ink.text, r.width() - 48.0 - room);
    p.galley(Pos2::new(r.left() + 38.0, r.center().y - g.size().y / 2.0), g, ink.text);
    focus_ring(ui, &resp, r, radius, accent);
    if let Some((pg, tip)) = more {
        let mr = Rect::from_min_max(Pos2::new(r.right() - room - 4.0, r.top() + 7.0), Pos2::new(r.right() - 5.0, r.bottom() - 7.0));
        if chevron_button(ui, mr, t.title, tip, ink) {
            open_more(ui, m, pg, mr.center().x, false, acts);
            return;
        }
    }
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t.sub.as_str()).clicked() {
        acts.push(t.act.clone());
    }
}

// ------------------------------------------------------------------ Switchboard

const KEY: f32 = 46.0;
const BOARD_HEAD: f32 = 40.0;
const KEYS: f32 = 112.0;
const FADERS: f32 = 56.0;
const DECK: f32 = 54.0;

fn board_height(m: &Model) -> f32 {
    let faders = m.status.volume.is_some() || m.status.brightness.is_some();
    2.0 * PAD + BOARD_HEAD + GAP + KEYS + if faders { GAP + FADERS } else { 0.0 } + if m.status.media.is_some() { GAP * 1.5 + DECK } else { 0.0 }
}

fn switchboard(ui: &mut egui::Ui, drag: &mut Option<(u8, u32)>, m: &mut Model, kit: &mut Kit, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let accent = kit.accent(m.s);
    let (tone, slide) = (kit.tone(m.s, Slot::Toggle), kit.tone(m.s, Slot::Slider));
    let w = ui.available_width();
    // ---- a slim title: the name and how long up, settings and power
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, BOARD_HEAD), Sense::hover());
    let p = ui.painter().clone();
    let name = if m.extra.user.is_empty() { crate::auth::login_name() } else { m.extra.user.clone() };
    let g = one_line(&p, &name, ui_font(15.0), v.strong_text_color(), w / 2.0);
    let nw = g.size().x;
    p.galley(Pos2::new(r.left() + 2.0, r.center().y - g.size().y / 2.0 - 2.0), g, v.strong_text_color());
    let up = crate::sys::uptime();
    let up_text = if up >= 86400 { t!("quick-up-days", days = (up / 86400).to_string(), hours = (up / 3600 % 24).to_string()) } else { t!("quick-up-hours", hours = (up / 3600).to_string(), minutes = (up / 60 % 60).to_string()) };
    p.text(Pos2::new(r.left() + nw + 14.0, r.center().y - 2.0), Align2::LEFT_CENTER, up_text, ui_font(12.0), v.weak_text_color());
    let pr = Rect::from_center_size(Pos2::new(r.right() - 16.0, r.center().y - 2.0), Vec2::splat(32.0));
    if tool_button(ui, pr, "power", t!("quick-lock-suspend-restart-shut-down"), &|p, c, col| glyph::power(p, c, col)) {
        acts.push(Act::Open(Popup::at(PopupKind::power(None), pr.center().x, m.output)));
    }
    let sr = pr.translate(Vec2::new(-38.0, 0.0));
    if tool_button(ui, sr, "settings", t!("quick-settings"), &|p, c, col| glyph::gear(p, c, col)) {
        acts.extend([Act::Close, Act::Settings]);
    }
    ui.add_space(GAP);
    // ---- the keys: each with a light over it and its name under it
    let ts = toggles(m);
    let (band, _) = ui.allocate_exact_size(Vec2::new(w, KEYS), Sense::hover());
    plate(ui, band);
    let n = ts.len().max(1) as f32;
    let kw = ((band.width() - 12.0) / n).min(80.0);
    let x0 = band.center().x - kw * n / 2.0;
    for (i, t) in ts.iter().enumerate() {
        let cx = x0 + kw * (i as f32 + 0.5);
        board_key(ui, m, Pos2::new(cx, band.top() + 14.0 + KEY / 2.0), kw, t, tone, accent, acts);
    }
    // ---- the faders
    let faders: Vec<(u8, u32, bool)> = [m.status.volume.map(|(v, mu)| (0u8, v, mu)), m.status.brightness.map(|b| (1u8, b, false))].into_iter().flatten().collect();
    if !faders.is_empty() {
        ui.add_space(GAP);
        let (row, _) = ui.allocate_exact_size(Vec2::new(w, FADERS), Sense::hover());
        let fw = (w - GAP * (faders.len() as f32 - 1.0)) / faders.len() as f32;
        for (k, (which, val, muted)) in faders.into_iter().enumerate() {
            let r = Rect::from_min_size(Pos2::new(row.left() + k as f32 * (fw + GAP), row.top()), Vec2::new(fw, FADERS));
            plate(ui, r);
            if let Some(nv) = fader(ui, r, which, val, muted, drag, slide, acts) {
                acts.push(if which == 0 { Act::SetVolume(nv) } else { Act::SetBrightness(nv) });
            }
        }
    }
    // ---- the tape counter
    if let Some(md) = m.status.media.clone() {
        ui.add_space(GAP * 1.5);
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, DECK), Sense::hover());
        deck(ui, r, &md, m, kit, acts);
    }
}

/// The panel the keys and faders sit on: a shallow well.
fn plate(ui: &egui::Ui, r: Rect) {
    let v = ui.visuals();
    if rivet_look::theme::beige_drawn() {
        let c = rivet_look::beige::of(v);
        rivet_look::beige::paint(ui.painter(), r, rivet_look::beige::Bevel::ThinSunken, &c);
        return;
    }
    let radius = r_md() as f32 + 4.0;
    ui.painter().rect_filled(r, radius, mix(v.panel_fill, v.text_color(), 0.035));
    let edge = if rivet_look::style::retro(ui.ctx()) { rivet_look::theme::retro_frame(v) } else { mix(v.panel_fill, v.text_color(), 0.10) };
    ui.painter().rect_stroke(r, radius, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
}

/// A round key with a light over it that's lit while its switch is on, and its name under it.
/// Wi-Fi and Bluetooth have a small › badge that opens their list.
#[allow(clippy::too_many_arguments)]
fn board_key(ui: &mut egui::Ui, m: &Model, c: Pos2, kw: f32, t: &Toggle, tone: Color32, accent: Color32, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let r = Rect::from_center_size(c, Vec2::splat(KEY));
    let resp = ui.interact(r, egui::Id::unique(("quick-alt-key", t.title)), Sense::click()).role(Role::Switch, t.title).toggled(t.on).described(t.sub.as_str());
    let radius = radius_for(r, true);
    let ink = surface(ui, r, radius, t.on, resp.hovered(), tone, accent);
    let p = ui.painter().clone();
    // The light: a small lamp over the key's top-right.
    let lamp = Pos2::new(r.right() - 4.0, r.top() + 4.0);
    let lit = if t.on { if tone == accent { v.selection.bg_fill } else { tone } } else { mix(v.panel_fill, v.text_color(), 0.18) };
    if t.on && !rivet_look::theme::beige_drawn() {
        p.circle_filled(lamp, 7.0, lit.gamma_multiply(0.25));
    }
    p.circle_filled(lamp, 4.0, lit);
    p.circle_stroke(lamp, 4.0, Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.35)));
    (t.glyph)(&p, c, ink.icon, t.on);
    let g = centred(&p, t.title, ui_font(11.0), v.text_color(), kw - 6.0);
    let y = r.bottom() + 8.0 + g.size().y;
    p.galley(Pos2::new(c.x, r.bottom() + 8.0), g, v.text_color());
    let g = one_line(&p, &t.sub, ui_font(10.5), v.weak_text_color(), kw - 4.0);
    p.galley(Pos2::new(c.x - g.size().x / 2.0, y + 1.0), g, v.weak_text_color());
    focus_ring(ui, &resp, r, radius, accent);
    if let Some((pg, tip)) = more_of(t) {
        let br = Rect::from_center_size(Pos2::new(r.right() - 2.0, r.bottom() - 4.0), Vec2::splat(18.0));
        let bresp = ui.interact(br, egui::Id::unique(("quick-alt-key-more", t.title)), Sense::click()).role(Role::Button, tip);
        let fill = if bresp.hovered() { mix(v.panel_fill, v.text_color(), 0.2) } else { mix(v.panel_fill, v.text_color(), 0.1) };
        if rivet_look::theme::beige_drawn() {
            let bc = rivet_look::beige::of(&v);
            rivet_look::beige::paint_filled(&p, br, bc.face, rivet_look::beige::Bevel::Raised, &bc);
        } else {
            p.circle_filled(br.center(), 9.0, fill);
            p.circle_stroke(br.center(), 9.0, Stroke::new(1.0, v.panel_fill));
        }
        let cc = br.center();
        p.add(egui::Shape::line(vec![cc + Vec2::new(-1.5, -3.5), cc + Vec2::new(2.0, 0.0), cc + Vec2::new(-1.5, 3.5)], Stroke::new(1.4, v.text_color())));
        focus_ring(ui, &bresp, br, 9.0, accent);
        if bresp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked() {
            open_more(ui, m, pg, br.center().x, false, acts);
            return;
        }
    }
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t.sub.as_str()).clicked() {
        acts.push(t.act.clone());
    }
}

/// A mixing desk's fader: a groove with tick marks and a square cap, the symbol at the left (a
/// click mutes the volume) and the value at the right in the counter's figures.
#[allow(clippy::too_many_arguments)]
fn fader(ui: &mut egui::Ui, r: Rect, which: u8, value: u32, muted: bool, drag: &mut Option<(u8, u32)>, tone: Color32, acts: &mut Vec<Act>) -> Option<u32> {
    let v = ui.visuals().clone();
    let beige = rivet_look::theme::beige_drawn();
    let retro = rivet_look::style::retro(ui.ctx());
    let ir = Rect::from_center_size(Pos2::new(r.left() + 24.0, r.center().y), Vec2::splat(32.0));
    let groove = Rect::from_min_max(Pos2::new(ir.right() + 14.0, r.center().y - 3.0), Pos2::new(r.right() - 58.0, r.center().y + 3.0));
    let area = Rect::from_min_max(Pos2::new(groove.left() - 8.0, r.top() + 6.0), Pos2::new(groove.right() + 8.0, r.bottom() - 6.0));
    let resp = slider_role(ui.interact(area, egui::Id::unique(("quick-alt-fader", which)), Sense::click_and_drag()), which, value);
    let (shown, out) = drag_value(&resp, which, value, drag, groove.left(), groove.width());
    let frac = shown.min(100) as f32 / 100.0;
    let p = ui.painter().clone();
    let col = if muted { v.weak_text_color() } else { v.text_color() };
    if which == 0 {
        let tip = if muted { t!("quick-unmute") } else { t!("quick-mute") };
        if tool_button(ui, ir, "board-mute", tip, &|p, c, _| glyph::speaker(p, c, muted, col)) {
            acts.push(Act::Mute);
        }
    } else {
        glyph::sun(&p, ir.center(), col);
    }
    for k in 0..=10 {
        let x = groove.left() + groove.width() * k as f32 / 10.0;
        let len = if k % 5 == 0 { 7.0 } else { 4.0 };
        p.line_segment([Pos2::new(x, groove.top() - 5.0 - len), Pos2::new(x, groove.top() - 5.0)], Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.28)));
    }
    if beige {
        let c = rivet_look::beige::of(&v);
        rivet_look::beige::paint_filled(&p, groove, c.dark, rivet_look::beige::Bevel::Sunken, &c);
    } else {
        p.rect_filled(groove, rivet_look::theme::r_xs(), mix(v.panel_fill, Color32::BLACK, if v.dark_mode { 0.35 } else { 0.18 }));
        p.rect_filled(Rect::from_min_size(groove.min, Vec2::new(groove.width() * frac, groove.height())), rivet_look::theme::r_xs(), if muted { v.weak_text_color() } else { tone });
    }
    let cap = Rect::from_center_size(Pos2::new(groove.left() + groove.width() * frac, groove.center().y + 2.0), Vec2::new(16.0, 26.0));
    let hot = resp.hovered() || resp.dragged();
    if beige {
        let c = rivet_look::beige::of(&v);
        rivet_look::beige::paint_filled(&p, cap, if hot { mix(c.face, c.highlight, 0.35) } else { c.face }, rivet_look::beige::Bevel::Raised, &c);
        p.line_segment([Pos2::new(cap.left() + 3.0, cap.center().y), Pos2::new(cap.right() - 3.0, cap.center().y)], Stroke::new(2.0, c.dark));
    } else {
        if retro {
            p.rect_filled(cap.translate(Vec2::splat(2.0)), rivet_look::theme::r_xs(), rivet_look::theme::retro_ink(&v));
        }
        p.rect_filled(cap, rivet_look::theme::r_xs(), mix(v.panel_fill, Color32::WHITE, if v.dark_mode { 0.12 } else { 0.9 }));
        p.rect_stroke(cap, rivet_look::theme::r_xs(), Stroke::new(1.0, if hot { tone } else { mix(v.panel_fill, v.text_color(), 0.45) }), egui::StrokeKind::Inside);
        p.line_segment([Pos2::new(cap.left() + 3.0, cap.center().y), Pos2::new(cap.right() - 3.0, cap.center().y)], Stroke::new(2.0, if muted { v.weak_text_color() } else { tone }));
    }
    let label = if muted { t!("quick-muted").to_string() } else { format!("{shown:>3}") };
    p.text(Pos2::new(r.right() - 14.0, r.center().y), Align2::RIGHT_CENTER, label, FontId::monospace(15.0), if muted { v.weak_text_color() } else { v.strong_text_color() });
    focus_ring(ui, &resp, area, 4.0, v.selection.bg_fill);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    out
}

// The tape counter's window, dark in both modes as a real one is, and its words.
const COUNTER: Color32 = Color32::from_gray(18); // check-app: allow (a counter's window is dark in every style and mode)
const COUNTER_TEXT: Color32 = Color32::from_gray(235); // check-app: allow (on the counter's dark window)
const COUNTER_WEAK: Color32 = Color32::from_gray(160); // check-app: allow (on the counter's dark window)

/// What's playing as a tape counter: a dark window with the time and the title, and the
/// transport keys beside it.
fn deck(ui: &mut egui::Ui, r: Rect, md: &crate::sys::Media, m: &Model, kit: &mut Kit, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let tone = kit.tone(m.s, Slot::Dot);
    let keys = 3.0 * (42.0 + 6.0);
    let win = Rect::from_min_max(r.min, Pos2::new(r.right() - keys - 4.0, r.bottom()));
    let p = ui.painter().clone();
    // The window stays dark in both modes, as a counter's does; its figures in the accent.
    let glass_fill = mix(COUNTER, tone, 0.08);
    if rivet_look::theme::beige_drawn() {
        let c = rivet_look::beige::of(&v);
        rivet_look::beige::paint_filled(&p, win, glass_fill, rivet_look::beige::Bevel::Sunken, &c);
    } else {
        let radius = r_md() as f32;
        if rivet_look::style::retro(ui.ctx()) {
            p.rect_filled(win.translate(Vec2::splat(3.0)), radius, rivet_look::theme::retro_ink(&v));
        }
        p.rect_filled(win, radius, glass_fill);
    }
    let figure = mix(tone, Color32::WHITE, 0.35);
    let (at, len) = m.status.media_pos;
    let time = format!("{} / {}", crate::media_pop::clock(at), crate::media_pop::clock(len));
    let tg = p.layout_no_wrap(time, FontId::monospace(14.0), figure);
    let tx = win.right() - 14.0 - tg.size().x;
    p.galley(Pos2::new(tx, win.center().y - tg.size().y / 2.0), tg, figure);
    glyph::play(&p, Pos2::new(win.left() + 20.0, win.center().y), !md.playing, figure);
    let title = if md.title.is_empty() { t!("quick-playing").to_string() } else { md.title.clone() };
    let sub = if md.artist.is_empty() { md.player.clone() } else { md.artist.clone() };
    let tw = tx - win.left() - 50.0;
    let g = one_line(&p, &title, ui_font(13.0), COUNTER_TEXT, tw);
    p.galley(Pos2::new(win.left() + 38.0, win.center().y - 18.0), g, COUNTER_TEXT);
    let g = one_line(&p, &sub, ui_font(11.5), COUNTER_WEAK, tw);
    p.galley(Pos2::new(win.left() + 38.0, win.center().y + 2.0), g, COUNTER_WEAK);
    for (k, (cmd, tip)) in [("previous", t!("quick-previous")), ("play-pause", if md.playing { t!("quick-pause") } else { t!("quick-play") }), ("next", t!("quick-next"))].into_iter().enumerate() {
        let br = Rect::from_min_size(Pos2::new(win.right() + 10.0 + k as f32 * 48.0, r.top() + 4.0), Vec2::new(42.0, r.height() - 8.0));
        let resp = ui.interact(br, egui::Id::unique(("quick-alt-deck", cmd)), Sense::click()).role(Role::Button, tip);
        let radius = radius_for(br, false);
        let ink = surface(ui, br, radius, k == 1 && md.playing, resp.hovered(), tone, tone);
        match k {
            1 => glyph::play(ui.painter(), br.center(), !md.playing, ink.icon),
            _ => glyph::skip(ui.painter(), br.center(), k == 2, ink.text),
        }
        focus_ring(ui, &resp, br, radius, v.selection.bg_fill);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked() {
            acts.push(Act::Media([crate::mpris::Cmd::Previous, crate::mpris::Cmd::PlayPause, crate::mpris::Cmd::Next][k].clone()));
        }
    }
}
