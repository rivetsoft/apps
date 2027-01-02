//! A panel: its bar, and its items laid out in three zones (left, center, right). Each item
//! says how wide it wants to be and draws itself in the room it's given; an item the shell
//! doesn't know (a plugin not installed yet) takes no room.

use chrono::Local;
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};

/// The time the clock shows: now, or in checks a fixed time, since the clock's width changes
/// with the time and the layout with it.
fn now() -> chrono::DateTime<Local> {
    #[cfg(test)]
    if let Some(t) = tests::NOW.with(|t| t.get()) {
        return t;
    }
    Local::now()
}
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Vec2};
use rivet_look::palette::mix;

use crate::chrome::{self, Kind, State};
use crate::config::{Edge, MediaText, Show, WsStyle};
use crate::glyph;
use crate::panels::{ISLAND_GAP, ISLAND_IN, PanelCfg};
use crate::style;
use crate::sys::Net;
use crate::ui::{Act, Kit, Model, Popup, PopupKind, on, one_line, ui_font};

#[cfg(test)]
const GAP: f32 = crate::panels::SPACING;
/// An item with only a symbol.
const SLOT: f32 = 30.0;
/// Inside an item's ends, and between its symbol and its text.
const PAD: f32 = 8.0;
const ICON_GAP: f32 = 6.0;
/// How wide the symbols are drawn.
const ICON: f32 = 16.0;
/// The status symbols (volume, brightness, battery), from Rivet's icons.
const LEVEL_ICON: f32 = glyph::SIZE;
const BATT_ICON: f32 = glyph::BATTERY;
/// The launcher's icon, when it's a picture (the system's logo, or a custom one).
const LAUNCHER_ICON: f32 = 20.0;
/// The Rivet menu's icon, likewise.
const RIVET_ICON: f32 = 18.0;
/// Inside each of the app menu item's menu buttons.
const MENU_PAD: f32 = 9.0;
/// Between zones.
const ZONE_GAP: f32 = 14.0;
/// The narrowest a squeezed item (window title, what's playing) gets before it's left out.
const MIN_FLEX: f32 = 70.0;
/// The narrowest the clock gets: room for the time alone ("12:59 PM").
const MIN_CLOCK: f32 = 96.0;
/// Down a side panel: a symbol with its number under it, and the smaller text used there.
const STACK: f32 = 40.0;
const SMALL: f32 = 10.5;

/// What drawing an item needs.
struct Bar<'a, 'b> {
    p: egui::Painter,
    v: egui::Visuals,
    accent: Color32,
    /// Hover fills' corner radius.
    hover_r: f32,
    /// The style, which shapes the items.
    kind: Kind,
    cy: f32,
    /// Down a side panel: items stack, around `cx`.
    vert: bool,
    cx: f32,
    idx: usize,
    /// Where this panel's popups open: its edge, and how far from it.
    from: (Edge, f32),
    /// Its popups open joined to it.
    attach: bool,
    m: &'a Model<'b>,
    acts: Vec<Act>,
    /// The tray's icons, by item (made before drawing, as they need the surface's kit).
    tray: Vec<(String, Option<egui::TextureHandle>)>,
    /// The launcher's icon, when it isn't the grid (likewise).
    launcher: Option<egui::TextureHandle>,
    /// The Rivet menu's icon, when it isn't the drawn rivet (likewise).
    rivet: Option<egui::TextureHandle>,
    /// The cover of what's playing, else its player's icon (likewise).
    cover: Option<egui::TextureHandle>,
    player_icon: Option<egui::TextureHandle>,
    /// The dock item's apps and icons (likewise).
    dock: crate::dock_ui::Icons,
    /// Plugins' icons, by plugin (likewise).
    plug_icons: Vec<(String, Option<egui::TextureHandle>)>,
    /// The theme's colours, for groups painted in them, and a group's corner radius.
    roles: style::Roles,
    /// The theme's surface colour (the panel's own fill may be tinted or another colour).
    surface: Color32,
    group_r: f32,
    /// Between items, and how thick an item's cell is (the bar less 4 either side).
    gap: f32,
    cell: f32,
    /// How strong the soft shadow behind each item is, so it reads on a clear panel (0: none).
    halo: f32,
    /// Islands' look: the panel's opacity, whether it has a border, and its corner radius.
    isle: (f32, bool, f32),
    /// From where items are drawn to the panel's own coordinates: a group drawn smaller or
    /// larger is drawn at its usual size and scaled.
    xf: egui::emath::TSTransform,
}

impl Bar<'_, '_> {
    fn fg(&self) -> Color32 {
        self.v.text_color()
    }
    fn weak(&self) -> Color32 {
        self.v.weak_text_color()
    }
    /// Where along the panel an item is: what its popup opens beside.
    fn at(&self, r: Rect) -> f32 {
        if self.vert { r.center().y } else { r.center().x }
    }
    fn popup(&self, kind: PopupKind, x: f32) -> Act {
        let x = if self.vert { (self.xf * Pos2::new(0.0, x)).y } else { (self.xf * Pos2::new(x, 0.0)).x };
        let mut p = Popup::at(kind, x, self.m.output);
        p.from = Some(self.from);
        p.attach = self.attach.then_some(self.idx);
        p.panel = Some(self.idx);
        Act::Open(p)
    }
    fn control(&self, x: f32) -> Act {
        self.popup(PopupKind::Control { drag: None }, x)
    }
    /// A clickable slot, with its fill for its state: under the pointer, or with its popup open.
    fn button(&self, ui: &mut egui::Ui, r: Rect, id: &str) -> egui::Response {
        let resp = self.sense(ui, r, id);
        chrome::item(ui.painter(), r, &self.v, self.accent, self.kind, State::of(resp.hovered(), self.is_open(r)));
        resp
    }
    /// A clickable slot that draws its own fill.
    fn sense(&self, ui: &mut egui::Ui, r: Rect, id: &str) -> egui::Response {
        let name = if id.starts_with(GROUP_MORE) { t!("bar-more-items").to_string() } else { crate::panels::label(id) };
        ui.interact(r, egui::Id::unique(("panel", self.idx, id)), Sense::click()).role(Role::Button, name).on_hover_cursor(egui::CursorIcon::PointingHand)
    }
    /// Whether the popup open now came from the item in `r` on this panel.
    fn is_open(&self, r: Rect) -> bool {
        let Some((panel, x)) = self.m.extra.opened else { return false };
        let at = self.at(r);
        let at = if self.vert { (self.xf * Pos2::new(0.0, at)).y } else { (self.xf * Pos2::new(at, 0.0)).x };
        let half = if self.vert { r.height() } else { r.width() } * self.xf.scaling / 2.0;
        panel == self.idx && (x - at).abs() <= half
    }
    fn text_w(&self, text: String) -> f32 {
        self.p.layout_no_wrap(text, ui_font(12.5), self.fg()).size().x
    }
}

/// What a click on the clock opens.
fn clock_opens(s: &crate::config::Settings) -> PopupKind {
    if s.clock_overview { PopupKind::Overview { tab: None, month: 0, day: None, drag: None, edit: false } } else { PopupKind::Calendar { month: 0, day: None } }
}

/// How wide an item wants to be, and whether it can be squeezed (None: nothing to show).
fn want(b: &Bar, id: &str) -> Option<(f32, bool)> {
    let st = b.m.status;
    let s = b.m.s;
    if let Some(pid) = id.strip_prefix("plugin:") {
        return plugin_want(b, pid);
    }
    // A sub panel's button, for as long as that sub panel is attached to a panel.
    if let Some(name) = id.strip_prefix("sub:") {
        return crate::panels::find_sub(&s.panels, name).filter(|i| s.panels[*i].on(b.m.output)).map(|_| (SLOT, false));
    }
    // Empty room, along the panel either way (less the gap either side of every item).
    if let Some(n) = crate::panels::spacer(id) {
        return Some(((n as f32 - b.gap * 2.0).max(0.0), false));
    }
    if b.vert {
        return want_down(b, id);
    }
    Some(match id {
        "launcher" | "network" | "quick-settings" | "power" | "user" | "wallpaper" => (SLOT, false),
        "app-menu" => (app_menu_parts(b).iter().map(|p| p.1).sum::<f32>().min(s.appmenu_width as f32).max(SLOT), true),
        "bluetooth" => (if st.bluetooth.is_some() { SLOT } else { return None }, false),
        "ai" => {
            let parts = ai_parts(b);
            (if parts.is_empty() { SLOT } else { parts.iter().map(|p| ai_part_w(b, p)).sum::<f32>() + AI_SEP * (parts.len() - 1) as f32 + PAD * 2.0 }, false)
        }
        "notifications" => (if b.m.extra.notifying { SLOT } else { return None }, false),
        "clipboard" => (if b.m.extra.clip.is_some() { SLOT } else { return None }, false),
        "keyboard" => (SLOT, false),
        "input-source" => (if st.input.as_ref().is_some_and(|i| i.list.len() > 1) { SLOT } else { return None }, false),
        "softcore" => (if b.m.compositor == crate::sys::Compositor::Softcore { SLOT } else { return None }, false),
        "dock" => (crate::dock_ui::width(&b.dock)?, false),
        "tray" => {
            let n = crate::tray_ui::shown(b.m).len();
            (if n == 0 { return None } else { n as f32 * crate::tray_ui::SLOT + 4.0 }, false)
        }
        "workspaces" => {
            let ws = workspaces_here(b);
            if ws.is_empty() {
                return None;
            }
            let gap = ws_gap(s.ws_style);
            (ws.iter().map(|w| ws_w(b, &ws_label(b, w), w.active) + gap).sum::<f32>() - gap + WS_PAD * 2.0, false)
        }
        "window-title" => {
            if st.window.is_empty() {
                return None;
            }
            (b.text_w(st.window.clone()).min(360.0) + PAD * 2.0, true)
        }
        "clock" => (b.p.layout_no_wrap(crate::ui::clock_text(&now(), &s.clock_format), ui_font(13.5), b.fg()).size().x + 22.0, true),
        "media" => {
            let md = shown_media(b)?;
            let text = media_text(b, md);
            let tw = if text.is_empty() { 0.0 } else { b.p.layout_job(media_job(b, md, b.fg())).size().x.min(s.media_width as f32) + ICON_GAP };
            (PAD * 2.0 + media_lead(b) + tw + if media_viz(b) { VIZ_W + ICON_GAP } else { 0.0 } + if s.media_controls { MEDIA_SKIP * 2.0 + ICON_GAP } else { 0.0 }, tw > 0.0)
        }
        "system" => (b.text_w(system_text(b.m.status, false)) + PAD * 2.0 + ICON + ICON_GAP, false),
        "weather" => match &b.m.extra.weather.now {
            Some(n) => (b.text_w(s.weather_units.temp(n.temp)) + PAD * 2.0 + WEATHER_ICON + ICON_GAP, false),
            None => (SLOT, false),
        },
        "volume" => (level_w(b, s.vol_show, LEVEL_ICON, &volume_text(st.volume?, s.vol_show, false)), false),
        "brightness" => (level_w(b, s.bright_show, LEVEL_ICON, &format!("{}%", st.brightness?)), false),
        "battery" => {
            let (pct, charging) = st.battery?;
            if s.batt_hide_full && charging && pct >= 99 {
                return None;
            }
            (level_w(b, s.batt_show, BATT_ICON, &format!("{pct}%")), false)
        }
        _ => return None,
    })
}

/// How tall an item wants to be down a side panel, where there's only the bar's width: symbols
/// stack over their numbers, the clock breaks into lines, the window's title runs downward.
fn want_down(b: &Bar, id: &str) -> Option<(f32, bool)> {
    let st = b.m.status;
    let s = b.m.s;
    Some(match id {
        "launcher" | "network" | "quick-settings" | "power" | "user" | "wallpaper" | "app-menu" => (SLOT, false),
        "bluetooth" => (if st.bluetooth.is_some() { SLOT } else { return None }, false),
        "notifications" => (if b.m.extra.notifying { SLOT } else { return None }, false),
        "clipboard" => (if b.m.extra.clip.is_some() { SLOT } else { return None }, false),
        "keyboard" => (SLOT, false),
        "input-source" => (if st.input.as_ref().is_some_and(|i| i.list.len() > 1) { SLOT } else { return None }, false),
        "softcore" => (if b.m.compositor == crate::sys::Compositor::Softcore { SLOT } else { return None }, false),
        "ai" => {
            let n = ai_parts(b).len();
            (if n == 0 { SLOT } else { n as f32 * STACK + 4.0 * (n - 1) as f32 }, false)
        }
        "tray" => {
            let n = crate::tray_ui::shown(b.m).len();
            (if n == 0 { return None } else { n as f32 * crate::tray_ui::SLOT + 4.0 }, false)
        }
        "workspaces" => {
            let ws = workspaces_here(b);
            if ws.is_empty() {
                return None;
            }
            let gap = ws_gap(s.ws_style);
            (ws.iter().map(|w| ws_w(b, &ws_label(b, w), w.active) + gap).sum::<f32>() - gap + WS_PAD * 2.0, false)
        }
        "window-title" => {
            if st.window.is_empty() {
                return None;
            }
            (b.text_w(st.window.clone()).min(300.0) + PAD * 2.0, true)
        }
        "clock" => (clock_lines(&crate::ui::clock_text(&now(), &s.clock_format)).len() as f32 * CLOCK_LINE + 10.0, false),
        "media" => (if shown_media(b).is_some() { SLOT } else { return None }, false),
        "system" => (STACK, false),
        "weather" => (if b.m.extra.weather.now.is_some() { STACK } else { SLOT }, false),
        "volume" => (level_w(b, s.vol_show, LEVEL_ICON, &volume_text(st.volume?, s.vol_show, true)), false),
        "brightness" => (level_w(b, s.bright_show, LEVEL_ICON, &format!("{}%", st.brightness?)), false),
        "battery" => {
            let (pct, charging) = st.battery?;
            if s.batt_hide_full && charging && pct >= 99 {
                return None;
            }
            (level_w(b, s.batt_show, BATT_ICON, &format!("{pct}%")), false)
        }
        _ => return None,
    })
}

/// The clock down a side panel: a line for each part of the time ("14:05" as 14 over 05).
fn clock_lines(text: &str) -> Vec<String> {
    text.split(|c: char| c == ':' || c.is_whitespace()).filter(|p| !p.is_empty()).map(String::from).collect()
}
const CLOCK_LINE: f32 = 15.0;

/// Text in the bar's width down a side panel: centred at `c`, made smaller when it's too wide.
fn small(p: &egui::Painter, c: Pos2, text: &str, size: f32, col: Color32) {
    let g = p.layout_no_wrap(text.to_string(), ui_font(size), col);
    let g = if g.size().x > 27.0 { p.layout_no_wrap(text.to_string(), ui_font((size * 27.0 / g.size().x).max(7.5)), col) } else { g };
    p.galley(c - g.size() / 2.0, g, col);
}

/// One part of the AI item: a provider's logo, a short name when several of its limits are
/// pinned ("5h"), its percent used or left, and how used it is.
struct AiPart {
    id: &'static str,
    tag: String,
    val: String,
    used: f32,
}

/// The volume's text. Beside its symbol (which shows the mute) it stays a percent, so muting
/// doesn't move the panel's items; alone, it says "Muted".
fn volume_text((v, muted): (u32, bool), show: Show, down: bool) -> String {
    if muted && show == Show::Text && !down { t!("bar-muted").into() } else { format!("{v}%") }
}

/// A level item's width: its symbol alone, its percent alone, or both.
fn level_w(b: &Bar, show: Show, icon_w: f32, text: &str) -> f32 {
    if b.vert {
        return match show {
            Show::Icon => SLOT,
            Show::Text => 24.0,
            Show::Both => STACK,
        };
    }
    match show {
        Show::Icon => SLOT,
        Show::Text => b.text_w(text.to_string()) + PAD * 2.0,
        Show::Both => b.text_w(text.to_string()) + PAD * 2.0 + icon_w + ICON_GAP,
    }
}

/// Draw a level item in `r`: its symbol (`icon_w` wide, drawn by `icon` around the point given)
/// and its percent.
#[allow(clippy::too_many_arguments)]
fn level(p: &egui::Painter, r: Rect, down: bool, show: Show, icon_w: f32, text: &str, col: Color32, icon: impl FnOnce(Pos2)) {
    let cy = r.center().y;
    if down {
        // The symbol over its number (no percent sign: there's no room).
        let num = text.trim_end_matches('%');
        match show {
            Show::Icon => icon(r.center()),
            Show::Text => small(p, r.center(), num, 12.0, col),
            Show::Both => {
                icon(Pos2::new(r.center().x, r.top() + 13.0));
                small(p, Pos2::new(r.center().x, r.bottom() - 9.0), num, SMALL, col);
            }
        }
        return;
    }
    match show {
        Show::Icon => icon(r.center()),
        Show::Both => icon(Pos2::new(r.left() + PAD + icon_w / 2.0, cy)),
        Show::Text => {}
    }
    if show.text() {
        let g = p.layout_no_wrap(text.to_string(), ui_font(12.5), col);
        let x = if show == Show::Both { r.left() + PAD + icon_w + ICON_GAP } else { r.center().x - g.size().x / 2.0 };
        p.galley(Pos2::new(x, cy - g.size().y / 2.0), g, col);
    }
}

/// What the AI item shows: each pinned limit, else the most used limit alone.
fn ai_parts(b: &Bar) -> Vec<AiPart> {
    let q = &b.m.extra.ai;
    let pct = |used: f32| format!("{:.0}%", if b.m.s.ai_left { 100.0 - used } else { used });
    let mut pins = q.pinned(&b.m.s.ai_pins);
    if pins.is_empty() {
        pins.extend(q.headline(&b.m.s.ai_bar));
    }
    pins.iter()
        .map(|(p, w)| {
            let twice = pins.iter().filter(|(o, _)| o.id == p.id).count() > 1;
            AiPart { id: p.id, tag: if twice { crate::ai::short(&w.name) } else { String::new() }, val: pct(w.used), used: w.used }
        })
        .collect()
}

const AI_LOGO: f32 = ICON;
/// The play or pause symbol.
const MEDIA_ICON: f32 = 12.0;
/// Either side of the workspaces.
const WS_PAD: f32 = 4.0;
/// Between parts: room, a thin line, room.
const AI_SEP: f32 = 17.0;
/// The Weather item's sky.
const WEATHER_ICON: f32 = 18.0;

fn ai_part_w(b: &Bar, part: &AiPart) -> f32 {
    let tw = |t: &str, size: f32| b.p.layout_no_wrap(t.to_string(), ui_font(size), b.fg()).size().x;
    AI_LOGO + ICON_GAP + if part.tag.is_empty() { 0.0 } else { tw(&part.tag, 11.5) + 4.0 } + tw(&part.val, 12.5)
}

/// The cover, as the panel shows it.
const COVER: f32 = 20.0;
/// The visualizer beside the text: this many bars.
const VIZ_BARS: usize = 8;
const VIZ_W: f32 = VIZ_BARS as f32 * 5.0 - 2.0;
/// Previous and next, each.
const MEDIA_SKIP: f32 = 22.0;

/// What's playing, when the item shows it (not while paused, where it's set to hide then).
fn shown_media<'a>(b: &'a Bar) -> Option<&'a crate::sys::Media> {
    b.m.status.media.as_ref().filter(|md| md.playing || !b.m.s.media_hide_paused)
}

fn media_text(b: &Bar, md: &crate::sys::Media) -> String {
    b.m.s.media_text.of(&md.title, &md.artist)
}

/// How wide the item's picture or symbol is.
fn media_lead(b: &Bar) -> f32 {
    if b.cover.is_some() || b.player_icon.is_some() { COVER } else { MEDIA_ICON }
}

/// Whether the bars show: turned on, and this computer can listen.
fn media_viz(b: &Bar) -> bool {
    b.m.s.media_viz && b.m.extra.viz.is_some()
}

/// A picture with rounded corners, filling `r`.
pub fn rounded_image(p: &egui::Painter, t: &egui::TextureHandle, r: Rect, radius: f32, tint: Color32) {
    // The middle of a picture that isn't `r`'s shape, not the whole of it squeezed.
    let (tw, th) = (t.size()[0].max(1) as f32, t.size()[1].max(1) as f32);
    let k = (tw / th) / (r.width() / r.height().max(1.0));
    let (u, v) = if k > 1.0 { (0.5 / k, 0.5) } else { (0.5, 0.5 * k) };
    p.add(egui::epaint::RectShape::filled(r, radius, tint).with_texture(t.id(), Rect::from_min_max(Pos2::new(0.5 - u, 0.5 - v), Pos2::new(0.5 + u, 0.5 + v))));
}

/// Bars for the sound's levels, standing on `r`'s bottom edge and filling its width.
pub fn viz_bars(p: &egui::Painter, r: Rect, levels: &[f32], col: Color32) {
    let n = levels.len().max(1) as f32;
    let step = r.width() / n;
    let w = (step * 0.62).max(1.5);
    for (i, l) in levels.iter().enumerate() {
        let h = (l.clamp(0.0, 1.0) * r.height()).max(2.0);
        let x = r.left() + i as f32 * step + (step - w) / 2.0;
        p.rect_filled(Rect::from_min_max(Pos2::new(x, r.bottom() - h), Pos2::new(x + w, r.bottom())), (w / 2.0).min(2.0), col);
    }
}

/// The Now Playing item along a panel: the cover or play symbol, the track, bars moving with
/// the sound, and previous and next, each as the item's options say.
fn media_item(ui: &mut egui::Ui, b: &mut Bar, r: Rect, id: &str) {
    let Some(md) = shown_media(b).cloned() else { return };
    let (fg, accent, cy, s) = (b.fg(), b.accent, b.cy, b.m.s);
    let p = b.p.clone();
    let resp = b.button(ui, r, id);
    let mut x = r.left() + PAD;
    // Its end first, so the text takes what's left.
    let mut right = r.right() - PAD;
    if s.media_controls {
        for (k, (cmd, tip)) in [("next", t!("bar-next")), ("previous", t!("bar-previous"))].into_iter().enumerate() {
            let br = Rect::from_center_size(Pos2::new(right - MEDIA_SKIP / 2.0, cy), Vec2::new(MEDIA_SKIP, b.cell.min(24.0)));
            right -= MEDIA_SKIP;
            let sr = ui.interact(br, egui::Id::unique(("panel-media", b.idx, cmd)), Sense::click()).role(Role::Button, tip);
            if sr.hovered() {
                p.rect_filled(br, b.hover_r, mix(b.v.panel_fill, fg, 0.16));
            }
            glyph::skip(&p, br.center(), k == 0, if sr.hovered() { b.v.strong_text_color() } else { fg });
            if sr.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked() {
                b.acts.push(Act::Media(if k == 0 { crate::mpris::Cmd::Next } else { crate::mpris::Cmd::Previous }));
            }
        }
        right -= ICON_GAP;
    }
    if media_viz(b) {
        let vr = Rect::from_min_max(Pos2::new(right - VIZ_W, cy - (b.cell.min(24.0) - 6.0) / 2.0), Pos2::new(right, cy + (b.cell.min(24.0) - 6.0) / 2.0));
        let levels = crate::viz::bars(b.m.extra.viz.as_deref().unwrap_or(&[]), VIZ_BARS);
        viz_bars(&p, vr, &levels, if md.playing { accent } else { b.weak() });
        right -= VIZ_W + ICON_GAP;
    }
    let progress = s.media_progress && b.m.status.media_clock.len > 0.0;
    // With the progress line under it, the row sits a point higher.
    let row = if progress { cy - 1.0 } else { cy };
    let lead_r = Rect::from_center_size(Pos2::new(x + media_lead(b) / 2.0, row), Vec2::splat(media_lead(b).min(b.cell)));
    media_lead_draw(b, &p, lead_r, &md, accent);
    x = lead_r.right();
    let text = media_text(b, &md);
    let room = right - x - ICON_GAP;
    if !text.is_empty() && room > 12.0 {
        let job = media_job(b, &md, fg);
        let full = p.layout_job(job.clone());
        let tr = Rect::from_min_max(Pos2::new(x + ICON_GAP, r.top()), Pos2::new(right, r.bottom()));
        if full.size().x > room && resp.hovered() {
            // Too long to show whole: while pointed at, it runs past, the start coming round again.
            let gap = 36.0;
            let span = full.size().x + gap;
            let t = ui.input(|i| i.time) as f32;
            let off = (t * 32.0) % span;
            let clip = p.with_clip_rect(tr.intersect(p.clip_rect()));
            for k in [0.0, 1.0] {
                clip.galley(Pos2::new(tr.left() - off + k * span, row - full.size().y / 2.0), full.clone(), fg);
            }
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        } else {
            let mut job = job;
            job.wrap = egui::text::TextWrapping { max_width: room.max(10.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
            let g = p.layout_job(job);
            p.galley(Pos2::new(tr.left(), row - g.size().y / 2.0), g, fg);
        }
    }
    if progress {
        let y = (row + b.cell.min(24.0) / 2.0 + 1.5).min(r.bottom() - 2.0);
        let line = Rect::from_min_max(Pos2::new(r.left() + PAD, y - 1.0), Pos2::new(r.right() - PAD, y + 1.0));
        let part = b.m.status.media_clock.part(std::time::Instant::now());
        p.rect_filled(line, line.height() / 2.0, mix(b.v.panel_fill, fg, 0.16));
        p.rect_filled(Rect::from_min_max(line.min, Pos2::new(line.left() + line.width() * part, line.bottom())), 1.0, if md.playing { accent } else { b.weak() });
    }
    media_clicks(ui, b, r, &resp, &md);
}

/// The item's picture: the cover, else its player's icon, else the play symbol. Paused, the
/// picture dims under a play symbol.
fn media_lead_draw(b: &Bar, p: &egui::Painter, r: Rect, md: &crate::sys::Media, accent: Color32) {
    let tex = b.cover.as_ref().or(b.player_icon.as_ref());
    let Some(t) = tex else {
        glyph::play(p, r.center(), !md.playing, accent);
        return;
    };
    let art = b.cover.is_some();
    let radius = if rivet_look::theme::square() { 0.0 } else { rivet_look::theme::r_xs() as f32 + 1.0 };
    let tint = if md.playing { Color32::WHITE } else { b.v.weak_text_color() };
    if art {
        rounded_image(p, t, r, radius, tint);
        if rivet_look::theme::retro() {
            p.rect_stroke(r, radius, egui::Stroke::new(1.0, rivet_look::theme::retro_frame(&b.v)), egui::StrokeKind::Inside);
        }
    } else {
        p.image(t.id(), r.shrink(1.0), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), tint);
    }
    if !md.playing {
        p.circle_filled(r.center(), 7.0, Color32::from_black_alpha(140));
        glyph::play(p, r.center() + Vec2::new(0.5, 0.0), true, Color32::WHITE);
    }
}

/// The item's line: the title, then the artist in a quieter color (as the setting orders them).
fn media_job(b: &Bar, md: &crate::sys::Media, fg: Color32) -> egui::text::LayoutJob {
    let weak = mix(b.v.panel_fill, fg, 0.62);
    let fmt = |c: Color32| egui::TextFormat { font_id: ui_font(12.5), color: c, ..Default::default() };
    let mut job = egui::text::LayoutJob::default();
    let by = if md.artist.is_empty() { md.site.as_str() } else { md.artist.as_str() };
    let parts: Vec<(&str, Color32)> = match b.m.s.media_text {
        MediaText::None => Vec::new(),
        MediaText::Title => vec![(md.title.as_str(), fg)],
        MediaText::TitleArtist => vec![(md.title.as_str(), fg), (by, weak)],
        MediaText::ArtistTitle => vec![(by, weak), (md.title.as_str(), fg)],
    };
    let parts: Vec<_> = parts.into_iter().filter(|p| !p.0.trim().is_empty()).collect();
    for (k, (t, c)) in parts.iter().enumerate() {
        if k > 0 {
            job.append("  ·  ", 0.0, fmt(weak));
        }
        job.append(&t.replace('\n', " "), 0.0, fmt(*c));
    }
    job
}

/// What a click, a middle click, a right click and a scroll do on the Now Playing item.
fn media_clicks(ui: &egui::Ui, b: &mut Bar, r: Rect, resp: &egui::Response, md: &crate::sys::Media) {
    use crate::config::MediaWheel;
    use crate::mpris::Cmd;
    let s = b.m.s;
    if resp.hovered() {
        let dy = wheel(ui);
        if dy.abs() > 0.5 {
            let up = dy > 0.0;
            let cmd = match s.media_wheel {
                MediaWheel::Volume => Some(Cmd::VolumeBy(if up { 0.05 } else { -0.05 })),
                MediaWheel::Seek if md.can_seek => Some(Cmd::SeekBy(if up { 5.0 } else { -5.0 })),
                MediaWheel::Track => Some(if up { Cmd::Previous } else { Cmd::Next }),
                _ => None,
            };
            if let Some(c) = cmd {
                b.acts.push(Act::Media(c));
            }
        }
    }
    let players = &b.m.status.players;
    if resp.middle_clicked() || (s.media_click_plays && resp.clicked()) {
        b.acts.push(Act::Media(Cmd::PlayPause));
    } else if resp.clicked() {
        let a = b.popup(PopupKind::Media, b.at(r));
        b.acts.push(a);
    } else if resp.secondary_clicked()
        && players.len() > 1
        && let Some(next) = players.iter().position(|p| p.bus == md.bus).map(|i| &players[(i + 1) % players.len()])
    {
        b.acts.push(Act::Media(Cmd::Pick(next.bus.clone())));
    }
    let v = b.v.clone();
    let more = players.len() > 1;
    resp.clone().on_hover_ui(|ui| {
        ui.set_max_width(320.0);
        ui.label(egui::RichText::new(if md.title.is_empty() { t!("bar-playing") } else { md.title.as_str() }).font(ui_font(13.0)).color(v.strong_text_color()));
        let by = [md.artist.as_str(), md.album.as_str()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("  ·  ");
        if !by.is_empty() {
            ui.label(egui::RichText::new(by).font(ui_font(12.0)));
        }
        ui.label(egui::RichText::new(&md.player).font(ui_font(11.5)).color(v.weak_text_color()));
        if more {
            ui.label(egui::RichText::new(t!("bar-right-click-for-the-next-player")).font(ui_font(11.5)).color(v.weak_text_color()));
        }
    });
}

/// The system item's text, across a panel or down a side one (where only the processor fits).
/// The shell redraws a panel for this item only when its text changes.
pub fn system_text(st: &crate::sys::Status, vert: bool) -> String {
    if vert {
        return format!("{:.0}", st.cpu);
    }
    t!("bar-cpu-memory", cpu = format!("{:.0}", st.cpu), memory = rivet_i18n::fmt::decimal(st.mem.0 as f64 / (1u64 << 30) as f64, 1))
}

/// The system item's tip, and a click on it opening Rivet Gauge when it's installed.
fn system_clicks(b: &mut Bar, resp: egui::Response, gauge: Option<String>) {
    let tip = match &gauge {
        Some(_) => format!("{}\n{}", t!("bar-processor-use-memory-in-use"), t!("bar-click-to-open", app = "Rivet Gauge")),
        None => t!("bar-processor-use-memory-in-use").to_string(),
    };
    if resp.on_hover_text(tip).clicked()
        && let Some(app) = gauge
    {
        b.acts.push(Act::Launch(app));
    }
}

/// This screen's workspaces, less the empty ones when they're hidden (the active one stays).
fn workspaces_here<'a>(b: &Bar<'a, '_>) -> Vec<&'a crate::sys::Workspace> {
    let out = b.m.output;
    let hide = b.m.s.ws_hide_empty;
    b.m.status.workspaces.iter().filter(|w| (out.is_empty() || w.output.is_empty() || w.output == out) && (!hide || w.busy || w.active)).collect()
}

/// What a workspace shows: its name when it has one (and names are wanted), else its number.
fn ws_label(b: &Bar, w: &crate::sys::Workspace) -> String {
    let named = b.m.s.ws_names && !w.label.is_empty();
    // Down a side panel a name has to fit the bar's width.
    if named && !(b.vert && b.text_w(w.label.clone()) > 20.0) { w.label.clone() } else { w.key.clone() }
}

fn ws_gap(style: WsStyle) -> f32 {
    match style {
        WsStyle::Pills => 4.0,
        WsStyle::Squares => 3.0,
        WsStyle::Dots => 2.0,
        WsStyle::Numbers => 0.0,
    }
}

/// A workspace's width in the panel.
fn ws_w(b: &Bar, label: &str, active: bool) -> f32 {
    let text = || b.p.layout_no_wrap(label.to_string(), ui_font(12.5), b.fg()).size().x;
    if b.vert {
        // How tall, down a side panel.
        return match b.m.s.ws_style {
            WsStyle::Pills => {
                if active {
                    30.0
                } else {
                    22.0
                }
            }
            WsStyle::Dots => {
                if active {
                    30.0
                } else {
                    14.0
                }
            }
            WsStyle::Numbers | WsStyle::Squares => 22.0,
        };
    }
    match b.m.s.ws_style {
        WsStyle::Pills => {
            if active {
                (text() + 26.0).max(38.0)
            } else {
                (text() + 14.0).max(24.0)
            }
        }
        WsStyle::Dots => {
            if active {
                30.0
            } else {
                14.0
            }
        }
        WsStyle::Numbers => (text() + 14.0).max(22.0),
        // Square unless a name needs more.
        WsStyle::Squares => (text() + 10.0).max(22.0),
    }
}

/// Where the center zone starts along `room`: in the middle, or, when a side zone wouldn't fit
/// beside it there, moved toward the other side as far as both sides need. With no room for all
/// of it, the sides are short in proportion to their lengths.
#[cfg(test)]
fn center_at(room: f32, lw: f32, cw: f32, rw: f32) -> f32 {
    center_on(room, lw, cw, rw, cw / 2.0)
}

/// The room between the center zone and a side: `ZONE_GAP`, or less, down to the room between
/// items, when that's all it takes to keep every item. With no room for them even then, it
/// stays `ZONE_GAP` and items are left out.
fn zone_gap(room: f32, lw: f32, cw: f32, rw: f32) -> f32 {
    let sides = [lw, rw].iter().filter(|w| **w > 0.0).count().max(1);
    let spare = ((room - lw - cw - rw) / sides as f32).floor();
    if spare < crate::panels::SPACING { ZONE_GAP } else { spare.min(ZONE_GAP) }
}

/// Where the center zone starts along `room` when the point `lead` into it (its anchor's
/// middle) is to sit in the middle of `room`, moved over for the sides as `center_at` does.
fn center_on(room: f32, lw: f32, cw: f32, rw: f32, lead: f32) -> f32 {
    let mid = room / 2.0 - lead;
    let between = zone_gap(room, lw, cw, rw);
    let side = |w: f32| if w > 0.0 { w + between } else { 0.0 };
    let (lo, hi) = (side(lw), room - cw - side(rw));
    if lo <= hi {
        return mid.clamp(lo, hi);
    }
    lo - (lo - hi) * side(lw) / (side(lw) + side(rw))
}

/// The clock's text in `room`: all of it, else the time alone (what follows the format's last
/// double space), else that shortened.
fn clock_galley(p: &egui::Painter, text: &str, fg: Color32, room: f32) -> std::sync::Arc<egui::Galley> {
    let g = p.layout_no_wrap(text.to_string(), ui_font(13.5), fg);
    if g.size().x <= room + 0.5 {
        return g;
    }
    let time = text.rsplit_once("  ").map_or(text, |(_, t)| t.trim());
    one_line(p, time, ui_font(13.5), fg, room)
}

/// Fit a zone's items into `room`: squeezable ones shrink first, then items are left out
/// (from the end away from `keep_start`'s side).
fn fit(items: &mut Vec<(String, f32, bool)>, room: f32, keep_start: bool, gap: f32) {
    let total = |it: &Vec<(String, f32, bool)>| it.iter().map(|i| i.1).sum::<f32>() + gap * it.len().saturating_sub(1) as f32;
    let mut over = total(items) - room;
    for it in items.iter_mut().filter(|i| i.2) {
        if over <= 0.0 {
            break;
        }
        let least = if it.0 == "clock" { MIN_CLOCK } else { MIN_FLEX };
        let cut = (it.1 - least).max(0.0).min(over);
        it.1 -= cut;
        over -= cut;
    }
    while total(items) > room && !items.is_empty() {
        if keep_start {
            items.pop();
        } else {
            items.remove(0);
        }
    }
}

pub fn panel(ui: &mut egui::Ui, m: &mut Model, kit: &mut Kit, idx: usize) {
    let Some(cfg) = m.s.panels.get(idx).cloned() else { return };
    let look = m.s.panel_look(idx);
    let surface = ui.visuals().panel_fill;
    let (v, accent) = style::visuals(ui.visuals(), &look, &style::Roles::new(&kit.look, m.s));
    *ui.visuals_mut() = v.clone();
    let full = ui.max_rect();
    // The bar sits against its edge (a floating one with room around it).
    let bar = crate::panels::bar_rect(&m.s.panels, idx, full);
    let mut radius = if cfg.floating { style::radius(&look) } else { egui::CornerRadius::ZERO };
    // A drawer under its host: square where they meet, and nothing of it (its shadow) drawn
    // over the host.
    let joined = crate::panels::joined(&m.s.panels, idx, m.output);
    let mut clip = ui.clip_rect();
    if joined {
        match cfg.edge {
            Edge::Top => (radius.nw, radius.ne, clip.min.y) = (0, 0, clip.min.y.max(bar.top())),
            Edge::Bottom => (radius.sw, radius.se, clip.max.y) = (0, 0, clip.max.y.min(bar.bottom())),
            Edge::Left => (radius.nw, radius.sw, clip.min.x) = (0, 0, clip.min.x.max(bar.left())),
            Edge::Right => (radius.ne, radius.se, clip.max.x) = (0, 0, clip.max.x.min(bar.right())),
        }
    }
    // A side panel's surface is too narrow for hover text: it would wrap a word to a line.
    // (Only on a panel's own surface, which is all panel: narrow, or flat.)
    let screen = ui.ctx().content_rect();
    if screen.width() < 100.0 || screen.height() < 100.0 {
        let delay = if screen.width() < 100.0 { f32::INFINITY } else { 0.5 };
        ui.ctx().all_styles_mut(|s| s.interaction.tooltip_delay = delay);
    }
    // A popup joined to it: no outline or shadow there (the popup's coordinates are the
    // screen's; a side panel's surface starts under the top panels).
    let open = m.extra.join.filter(|j| j.0 == idx).map(|(_, lo, hi)| {
        let off = if cfg.vertical() { crate::panels::room(&m.s.panels, m.output, Edge::Top) - full.top() } else { 0.0 };
        let side = match cfg.edge {
            Edge::Top => Edge::Bottom,
            Edge::Bottom => Edge::Top,
            Edge::Left => Edge::Right,
            Edge::Right => Edge::Left,
        };
        (side, lo - off, hi - off, style::radius(&look).nw as f32)
    });
    let border = crate::ui::outline(ui.ctx(), m.s.border_panels, look.border);
    // As islands, the panel has no bar: each island is drawn as its items are laid out.
    if !cfg.islands {
        crate::ui::surface_open(&ui.painter().with_clip_rect(clip), bar, &v, look.opacity, radius, border, open);
        // Aged Beige's dark look: a line of the accent along the side facing the screen, as
        // under its title bars.
        if chrome::of(ui.ctx()) == Kind::Beige && v.dark_mode && look.opacity >= 0.9 {
            let line = match cfg.edge {
                Edge::Top => Rect::from_min_max(Pos2::new(bar.left(), bar.bottom() - 2.0), bar.max),
                Edge::Bottom => Rect::from_min_max(bar.min, Pos2::new(bar.right(), bar.top() + 2.0)),
                Edge::Left => Rect::from_min_max(Pos2::new(bar.right() - 2.0, bar.top()), bar.max),
                Edge::Right => Rect::from_min_max(bar.min, Pos2::new(bar.left() + 2.0, bar.bottom())),
            };
            ui.painter().with_clip_rect(clip).rect_filled(line, egui::CornerRadius::ZERO, rivet_look::beige::of(&v).accent);
        }
    }
    let light = crate::barlight::Light::new(ui.ctx(), idx, bar, m.s.bar_light, m.extra.sweep, m.extra.light_moves);
    if let Some(l) = light.filter(|_| !cfg.islands) {
        l.under(&ui.painter().with_clip_rect(clip), bar, radius, cfg.vertical(), accent);
    }
    if joined && cfg.lead > 0.0 {
        fillets(ui.painter(), bar, cfg.edge, cfg.lead, v.panel_fill.gamma_multiply(look.opacity));
    }
    let reach = crate::panels::reach(&m.s.panels, idx, m.output);
    let mut acts = Vec::new();
    {
        let kind = chrome::of(ui.ctx());
        let hover_r = chrome::item_radius(kind, (cfg.bar() - 8.0).max(12.0));
        let mask = m.s.tray_color != crate::config::TrayColor::Own;
        let tray = if cfg.has("tray") { crate::tray_ui::shown(m).into_iter().map(|it| (it.key.clone(), crate::tray_ui::texture(kit, ui.ctx(), it, mask))).collect() } else { Vec::new() };
        let launcher = if cfg.has("launcher") { kit.launcher_icon(ui.ctx(), m.s, LAUNCHER_ICON) } else { None };
        let rivet = if cfg.has("app-menu") { kit.rivet_icon(ui.ctx(), m.s, RIVET_ICON) } else { None };
        let dock = if cfg.has("dock") { crate::dock_ui::icons(kit, ui.ctx(), m) } else { Vec::new() };
        let shows = m.status.media.as_ref().filter(|_| m.s.media_art && cfg.has("media"));
        let cover = shows.and_then(|md| kit.cover(ui.ctx(), &md.art)).map(|c| c.tex);
        let player_icon = shows.filter(|_| cover.is_none()).and_then(|md| kit.player_icon(ui.ctx(), m.apps, &md.app, COVER));
        let plug_icons = m
            .extra
            .plugins
            .iter()
            .filter(|(id, it)| !it.icon.is_empty() && cfg.has(&format!("plugin:{id}")))
            .map(|(id, it)| (id.clone(), if m.s.plugin_icon(id) == crate::config::TrayColor::Own { kit.named_icon(ui.ctx(), &it.icon, ICON) } else { kit.named_mask(ui.ctx(), &it.icon, ICON) }))
            .collect();
        let roles = style::Roles::new(&kit.look, m.s);
        let group_r = if rivet_look::theme::square() {
            0.0
        } else if cfg.floating {
            (look.radius - 4.0).clamp(0.0, 14.0)
        } else {
            8.0
        };
        let halo = 1.0 - look.opacity / style::OPACITY_MIN;
        let mut b = Bar {
            p: ui.painter().clone(),
            v,
            accent,
            hover_r,
            kind,
            cy: bar.center().y,
            vert: cfg.vertical(),
            cx: bar.center().x,
            idx,
            from: (cfg.edge, if look.attach { reach - cfg.gap() } else { reach + 4.0 }),
            attach: look.attach,
            m: &*m,
            acts: Vec::new(),
            tray,
            dock,
            launcher,
            rivet,
            cover,
            player_icon,
            plug_icons,
            roles,
            surface,
            group_r,
            gap: cfg.spacing(),
            cell: (cfg.bar() - 8.0).max(12.0),
            halo,
            isle: (look.opacity, border, style::radius(&look).nw as f32),
            xf: Default::default(),
        };
        let need = layout(ui, &mut b, &cfg, bar).ceil();
        if let Some(l) = light {
            let p = ui.painter().with_clip_rect(clip);
            match islands_drawn(ui.ctx(), idx).filter(|_| cfg.islands) {
                Some(isles) => isles.iter().for_each(|r| l.over(&p, *r, bar, style::radius(&look), cfg.edge, accent)),
                None => l.over(&p, bar, bar, radius, cfg.edge, accent),
            }
        }
        acts.append(&mut b.acts);
        // A Fit panel as long as its items: measured here, placed by whoever runs the panels.
        if cfg.fits() && cfg.fitted.is_none_or(|f| (f.0 - need).abs() >= 0.5) {
            let whole = if cfg.vertical() { full.height() } else { full.width() } - 2.0 * cfg.off();
            acts.push(Act::PanelFit(idx, need, need * 100.0 / whole.max(1.0)));
        }
    }
    m.acts.extend(acts);
}

/// A drawer's fill under its host's rounded corners: at each end of the side toward the host,
/// the corner-shaped piece between the host's curve and a square corner, `r` points each way,
/// so the host's bar seems to run straight on into the drawer.
fn fillets(p: &egui::Painter, bar: Rect, edge: Edge, r: f32, fill: Color32) {
    // Toward the host, and along the side they share.
    let (back, along) = match edge {
        Edge::Top => (Vec2::new(0.0, -1.0), Vec2::new(1.0, 0.0)),
        Edge::Bottom => (Vec2::new(0.0, 1.0), Vec2::new(1.0, 0.0)),
        Edge::Left => (Vec2::new(-1.0, 0.0), Vec2::new(0.0, 1.0)),
        Edge::Right => (Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0)),
    };
    let ends = match edge {
        Edge::Top => [(bar.left_top(), 1.0), (bar.right_top(), -1.0)],
        Edge::Bottom => [(bar.left_bottom(), 1.0), (bar.right_bottom(), -1.0)],
        Edge::Left => [(bar.left_top(), 1.0), (bar.left_bottom(), -1.0)],
        Edge::Right => [(bar.right_top(), 1.0), (bar.right_bottom(), -1.0)],
    };
    for (corner, dir) in ends {
        let inward = along * dir;
        // The host's corner curves about this point; the piece is what's outside the curve.
        let centre = corner + back * r + inward * r;
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(corner, fill);
        const STEPS: usize = 12;
        for k in 0..=STEPS {
            let a = std::f32::consts::FRAC_PI_2 * k as f32 / STEPS as f32;
            // From straight out past the host's end, round to the middle of the shared side.
            mesh.colored_vertex(centre - inward * (r * a.cos()) - back * (r * a.sin()), fill);
        }
        for k in 1..=STEPS as u32 {
            mesh.add_triangle(0, k, k + 1);
        }
        p.add(egui::Shape::mesh(mesh));
    }
}

/// Lays out and draws the panel's items in `bar`, and gives the length they'd need for all of
/// them to show, with the center zone in the middle.
fn layout(ui: &mut egui::Ui, b: &mut Bar, cfg: &PanelCfg, bar: Rect) -> f32 {
    // Along the panel: left to right, or top to bottom down a side panel. Islands start at the
    // bar's ends; on a bar, items keep a little room from them.
    let vert = b.vert;
    let end_room = if cfg.islands { 0.0 } else { 6.0 };
    let inner = if vert { bar.shrink2(Vec2::new(0.0, end_room)) } else { bar.shrink2(Vec2::new(end_room, 0.0)) };
    let (start, end) = if vert { (inner.top(), inner.bottom()) } else { (inner.left(), inner.right()) };
    let room = end - start;
    let (cx, cy, gap, th) = (b.cx, b.cy, b.gap, b.cell);
    let cell = move |at: f32, len: f32| if vert { Rect::from_min_size(Pos2::new(cx - th / 2.0, at), Vec2::new(th, len)) } else { Rect::from_min_size(Pos2::new(at, cy - th / 2.0), Vec2::new(len, th)) };
    let ctx = ui.ctx().clone();
    let measure = |b: &Bar, zone: &[String]| -> Vec<(String, f32, bool)> { grouped(&ctx, b.idx, cfg, zone.iter().filter_map(|id| want(b, id).map(|(w, f)| (id.clone(), w.ceil(), f))).collect(), gap) };
    let width = |it: &[(String, f32, bool)]| it.iter().map(|i| i.1).sum::<f32>() + gap * it.len().saturating_sub(1) as f32;
    let mut zones = [measure(b, &cfg.zones[0]), measure(b, &cfg.zones[1]), measure(b, &cfg.zones[2])];
    let need = {
        let [lw, cw, rw] = [width(&zones[0]), width(&zones[1]), width(&zones[2])];
        let side = |w: f32| if w > 0.0 { w + ZONE_GAP } else { 0.0 };
        // Twice the longer half: the center's lead or the rest of it, with its side beside it.
        let lead = anchor_lead(&zones[1], &cfg.anchor, gap).unwrap_or(cw / 2.0);
        let inner = if zones[1].is_empty() { lw + rw + if lw > 0.0 && rw > 0.0 { ZONE_GAP } else { 0.0 } } else { 2.0 * (side(lw) + lead).max(side(rw) + cw - lead) };
        // (And the room at its ends, as `inner` above leaves.)
        inner + 2.0 * end_room
    };
    let froms = arrange(&mut zones, &cfg.anchor, start, room, gap);
    let line = if vert { cx } else { cy };
    let mut isles = Vec::new();
    for (zone, from) in zones.iter().zip(froms) {
        let cells = place(cfg, zone, from, gap, th, vert, &cell);
        // Aged Beige: grips either side of the launcher, the app menu and the workspaces.
        if b.kind == Kind::Beige && !cfg.islands {
            for w in cells.windows(2) {
                let ((a, ra, ga), (z, rz, gz)) = (&w[0], &w[1]);
                if ga.is_none() && gz.is_none() && [*a, *z].iter().any(|id| matches!(*id, "launcher" | "app-menu" | "workspaces")) {
                    let at = if vert { (ra.bottom() + rz.top()) / 2.0 } else { (ra.right() + rz.left()) / 2.0 };
                    let across = if vert { cx } else { cy };
                    chrome::grip(&b.p, at.round(), across - th * 0.4, across + th * 0.4, vert, &b.v);
                }
            }
        }
        // As islands: each run's pill, under everything else.
        if cfg.islands {
            for r in islands(cfg, &cells, line, vert, gap + ISLAND_IN) {
                crate::ui::surface_open(&b.p, r, &b.v, b.isle.0, b.isle.2.min(if vert { r.width() } else { r.height() } / 2.0), b.isle.1, None);
                isles.push(r);
            }
        }
        #[cfg(test)]
        tests::PLACED.with(|p| p.borrow_mut().extend(cells.iter().map(|c| (c.0.to_string(), c.1))));
        // Each run of a group's items: its background, then the items in its colours.
        #[allow(clippy::type_complexity)]
        let mut runs: Vec<(std::ops::Range<usize>, Option<usize>, Option<Rect>, [bool; 2])> = Vec::new();
        let mut k = 0;
        while k < cells.len() {
            let g = cells[k].2;
            let n = if g.is_some() { cells[k..].iter().take_while(|c| c.2 == g).count() } else { 1 };
            let run = &cells[k..k + n];
            // Its background: as tall as its pill (the panel's whole height at most), or as
            // islands, its part of its island.
            let back = g.and_then(|g| cfg.groups.get(g)).filter(|g| g.bg.is_some()).map(|group| {
                if cfg.islands {
                    return pill_rect(cfg, run.iter().map(|c| c.1), Some(group), line, vert, gap + ISLAND_IN);
                }
                let all = run.iter().fold(run[0].1, |a, c| a.union(c.1));
                let all = if vert { all.expand2(Vec2::new(0.0, GROUP_IN)) } else { all.expand2(Vec2::new(GROUP_IN, 0.0)) };
                across(at_least(all, group.min as f32, group.align, vert), cfg.pill(Some(group)), vert)
            });
            runs.push((k..k + n, g, back, [true, true]));
            k += n;
        }
        // Two groups' backgrounds side by side fuse: they meet half way, square where they do.
        if cfg.fuse {
            for i in 1..runs.len() {
                let (a, b) = runs.split_at_mut(i);
                let (a, b) = (a.last_mut().unwrap(), &mut b[0]);
                if let (Some(ra), Some(rb)) = (a.2.as_mut(), b.2.as_mut()) {
                    if vert {
                        let mid = ((ra.bottom() + rb.top()) / 2.0).round();
                        (ra.max.y, rb.min.y) = (mid, mid);
                    } else {
                        let mid = ((ra.right() + rb.left()) / 2.0).round();
                        (ra.max.x, rb.min.x) = (mid, mid);
                    }
                    (a.3[1], b.3[0]) = (false, false);
                }
            }
        }
        for (range, g, back, round) in runs {
            let run = &cells[range];
            if b.halo > 0.0 && g.and_then(|g| cfg.groups.get(g)).is_none_or(|g| g.bg.is_none()) {
                for (_, r, _) in run.iter().filter(|c| !c.0.starts_with("spacer")) {
                    halo(b, *r);
                }
            }
            let Some(group) = g.and_then(|g| cfg.groups.get(g)) else {
                draw(ui, b, run[0].0, run[0].1);
                continue;
            };
            let (bg, gv, gaccent) = group_look(b, group);
            if let (Some(bg), Some(back)) = (bg, back) {
                // Rounded at its own ends, square where it meets a neighbour; as islands, in its
                // island's corners.
                let corner = if cfg.islands { b.isle.2 } else { b.group_r };
                let r = corner.min(if vert { back.width() } else { back.height() } / 2.0).round() as u8;
                let (s, e) = (if round[0] { r } else { 0 }, if round[1] { r } else { 0 });
                let radius = if vert { egui::CornerRadius { nw: s, ne: s, sw: e, se: e } } else { egui::CornerRadius { nw: s, sw: s, ne: e, se: e } };
                if group.gradient {
                    fade(&b.p, back, radius, bg, group.opacity, vert);
                } else {
                    b.p.rect_filled(back, radius, bg.gamma_multiply(group.opacity));
                }
            }
            let panel_v = std::mem::replace(&mut b.v, gv.clone());
            let panel_accent = std::mem::replace(&mut b.accent, gaccent);
            let ui_v = std::mem::replace(ui.visuals_mut(), gv);
            let scale = group.size.scale();
            if scale == 1.0 {
                for (id, r, _) in run {
                    draw_in_group(ui, b, id, *r);
                }
            } else {
                // Drawn at the usual size on a layer of its own, scaled about the run's middle
                // (pointing and clicks are scaled back by egui).
                let all = run.iter().fold(run[0].1, |a, c| a.union(c.1));
                let xf = egui::emath::TSTransform::new(all.center().to_vec2() * (1.0 - scale), scale);
                let layer = egui::LayerId::new(ui.layer_id().order, egui::Id::unique(("panel-group-layer", b.idx, g)));
                // Within whatever already scales the panel (the settings' preview), and beside it.
                let parent = ui.layer_id();
                ctx.set_transform_layer(layer, ctx.layer_transform_to_global(parent).unwrap_or_default() * xf);
                ctx.set_sublayer(ctx.memory(|m| m.areas().parent_layer(parent)).unwrap_or(parent), layer);
                let back_to = xf.inverse();
                let mut child = ui.new_child(egui::UiBuilder::new().layer_id(layer).max_rect(back_to * all));
                child.set_clip_rect(back_to * ui.clip_rect());
                let painter = std::mem::replace(&mut b.p, child.painter().clone());
                let was = std::mem::replace(&mut b.xf, xf);
                for (id, r, _) in run {
                    draw_in_group(&mut child, b, id, back_to * *r);
                }
                b.p = painter;
                b.xf = was;
            }
            b.v = panel_v;
            b.accent = panel_accent;
            *ui.visuals_mut() = ui_v;
        }
    }
    if cfg.islands {
        ctx.data_mut(|d| d.insert_temp(islands_id(b.idx), isles));
    }
    need
}

/// A zone's items' cells, one after another from `from`, each in its group (the room the layout
/// adds is left empty).
fn place<'z>(cfg: &PanelCfg, zone: &'z [(String, f32, bool)], from: f32, gap: f32, th: f32, vert: bool, cell: &dyn Fn(f32, f32) -> Rect) -> Vec<(&'z str, Rect, Option<usize>)> {
    let mut x = from;
    let mut cells = Vec::new();
    for (id, w, _) in zone {
        if id != GROUP_PAD && id != ISLAND_SEP {
            let g = group_at(cfg, id);
            let mut r = cell(x, *w);
            // A group drawn smaller or larger: its items' cells, in its pill.
            if let Some(group) = g.and_then(|g| cfg.groups.get(g)) {
                r = across(r, (th * group.size.scale()).min(cfg.pill(Some(group))), vert);
            }
            cells.push((id.as_str(), r, g));
        }
        x += w + gap;
    }
    cells
}

/// One of a group's items, or the arrow that unfolds the rest.
fn draw_in_group(ui: &mut egui::Ui, b: &mut Bar, id: &str, r: Rect) {
    match id.strip_prefix(GROUP_MORE).and_then(|g| g.parse::<usize>().ok()) {
        Some(g) => more(ui, b, g, r),
        None => draw(ui, b, id, r),
    }
}

/// How far into a zone its anchor's middle is (None: no anchor in it, or not shown).
fn anchor_lead(zone: &[(String, f32, bool)], anchor: &str, gap: f32) -> Option<f32> {
    if anchor.is_empty() {
        return None;
    }
    let k = zone.iter().position(|i| i.0 == anchor)?;
    Some(zone[..k].iter().map(|i| i.1 + gap).sum::<f32>() + zone[k].1 / 2.0)
}

/// Fit the zones' measured items into `room` from `start`, and give where each zone starts:
/// the center zone where `center_on` puts it, in the middle (its anchor's middle there, when
/// it has one) whenever the sides fit beside it.
fn arrange(zones: &mut [Vec<(String, f32, bool)>; 3], anchor: &str, start: f32, room: f32, gap: f32) -> [f32; 3] {
    let width = |it: &[(String, f32, bool)]| it.iter().map(|i| i.1).sum::<f32>() + gap * it.len().saturating_sub(1) as f32;
    let [left, center, right] = zones;
    fit(center, room, true, gap);
    let cw = width(center);
    let lead = |c: &[(String, f32, bool)]| anchor_lead(c, anchor, gap).unwrap_or(width(c) / 2.0);
    let (lw, rw) = (width(left), width(right));
    let (left_room, right_room) = if center.is_empty() {
        // The two sides share the bar; the right keeps what it needs first.
        let r = rw.min(room);
        ((room - r - if r > 0.0 { ZONE_GAP } else { 0.0 }).max(0.0), r.max(room - lw - ZONE_GAP))
    } else {
        let at = center_on(room, lw, cw, rw, lead(center));
        let between = zone_gap(room, lw, cw, rw);
        ((at - between).max(0.0), (room - at - cw - between).max(0.0))
    };
    fit(left, left_room, true, gap);
    fit(right, right_room, false, gap);
    // Whole pixels, so the symbols' thin lines stay sharp.
    for it in left.iter_mut().chain(center.iter_mut()).chain(right.iter_mut()) {
        it.1 = it.1.floor();
    }
    let cw = width(center);
    [start, (start + center_on(room, width(left), cw, width(right), lead(center))).round(), (start + room - width(right)).round()]
}

/// The pill around some cells: along, past their ends by `reach`; across, the group's pill
/// (the panel's outside a group) about the bar's middle line.
fn pill_rect(cfg: &PanelCfg, cells: impl Iterator<Item = Rect>, group: Option<&crate::panels::Group>, line: f32, vert: bool, reach: f32) -> Rect {
    let all = cells.reduce(|a, c| a.union(c)).unwrap_or(Rect::NOTHING);
    let t = cfg.pill(group);
    let (min, align) = group.map_or((0.0, crate::panels::GroupAlign::Center), |g| (g.min as f32, g.align));
    let all = at_least(all, min - 2.0 * reach, align, vert);
    if vert { Rect::from_min_max(Pos2::new(line - t / 2.0, all.top() - reach), Pos2::new(line + t / 2.0, all.bottom() + reach)) } else { Rect::from_min_max(Pos2::new(all.left() - reach, line - t / 2.0), Pos2::new(all.right() + reach, line + t / 2.0)) }
}

/// A zone's islands: each group's run of cells, and each run of cells outside a group, is one
/// pill; groups side by side are one island when the panel fuses them.
fn islands(cfg: &PanelCfg, cells: &[(&str, Rect, Option<usize>)], line: f32, vert: bool, reach: f32) -> Vec<Rect> {
    let mut out: Vec<(Rect, Option<usize>)> = Vec::new();
    let mut k = 0;
    // After a spacer outside a group: the next island starts a shape of its own.
    let mut split = false;
    while k < cells.len() {
        let g = cells[k].2;
        if lone_spacer(cfg, cells[k].0) {
            split = true;
            k += 1;
            continue;
        }
        let n = cells[k..].iter().take_while(|c| c.2 == g && !lone_spacer(cfg, c.0)).count().max(1);
        let r = pill_rect(cfg, cells[k..k + n].iter().map(|c| c.1), g.and_then(|g| cfg.groups.get(g)), line, vert, reach);
        match out.last_mut() {
            Some((last, Some(_))) if cfg.fuse && g.is_some() && !split => *last = last.union(r),
            _ => out.push((r, g)),
        }
        split = false;
        k += n;
    }
    out.into_iter().map(|(r, _)| r).collect()
}

/// Where a panel drawn as islands last put them, in its surface: what takes the pointer.
fn islands_id(panel: usize) -> egui::Id {
    egui::Id::unique(("panel-islands", panel))
}

pub fn islands_drawn(ctx: &egui::Context, panel: usize) -> Option<Vec<Rect>> {
    ctx.data(|d| d.get_temp::<Vec<Rect>>(islands_id(panel)))
}

/// A soft shadow behind an item on a clear panel, dark under light text and light under dark,
/// so it reads on any wallpaper.
fn halo(b: &Bar, r: Rect) {
    let dark = rivet_look::palette::luminance(b.v.text_color()) > 0.5;
    let color = if dark { Color32::from_black_alpha(150) } else { Color32::from_white_alpha(170) }.gamma_multiply(b.halo.clamp(0.0, 1.0));
    let core = if b.vert { r.shrink2(Vec2::new(6.0, 3.0)) } else { r.shrink2(Vec2::new(3.0, 6.0)) };
    b.p.add(egui::Shadow { offset: [0, 0], blur: 14, spread: 0, color }.as_shape(core, egui::CornerRadius::same(rivet_look::theme::r_md())));
}

/// A plugin's item, when it has something to show: its icon and text.
fn plugin_item<'a>(b: &Bar<'a, '_>, pid: &str) -> Option<&'a crate::plugins::Item> {
    crate::plugins::item(&b.m.extra.plugins, pid).filter(|it| !it.hidden && (!it.text.is_empty() || !it.icon.is_empty() || it.failed))
}

fn plugin_icon<'a>(b: &'a Bar, pid: &str) -> Option<&'a egui::TextureHandle> {
    b.plug_icons.iter().find(|(i, _)| i == pid).and_then(|(_, t)| t.as_ref())
}

/// How long a plugin's text may run on the panel.
const PLUGIN_TEXT: f32 = 240.0;

fn plugin_want(b: &Bar, pid: &str) -> Option<(f32, bool)> {
    let it = plugin_item(b, pid)?;
    let icon = plugin_icon(b, pid).is_some();
    if b.vert {
        return Some((if icon && !it.text.is_empty() { STACK } else { SLOT }, false));
    }
    if it.text.is_empty() {
        return Some((SLOT, false));
    }
    Some((b.text_w(it.text.clone()).min(PLUGIN_TEXT) + PAD * 2.0 + if icon { ICON + ICON_GAP } else { 0.0 }, false))
}

/// A plugin's item: its icon and text in its state's colour. A click opens its menu when it
/// has one, and every click and scroll is told to the plugin.
fn plugin_draw(ui: &mut egui::Ui, b: &mut Bar, pid: &str, r: Rect) {
    let Some(it) = plugin_item(b, pid) else { return };
    let resp = b.button(ui, r, &format!("plugin:{pid}"));
    let sc = rivet_look::theme::status(ui.ctx());
    let col = match it.state {
        _ if it.failed => b.weak(),
        crate::plugins::State::Normal => b.fg(),
        crate::plugins::State::Accent => b.accent,
        crate::plugins::State::Warning => sc.warning,
        crate::plugins::State::Danger => sc.danger,
    };
    let p = b.p.clone();
    let icon = plugin_icon(b, pid);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let text = if it.failed && it.text.is_empty() { "!" } else { it.text.as_str() };
    // The icon in its own colours, or in one of the panel's (Settings, the item's options).
    let tint = crate::tray_ui::tint(b.m.s.plugin_icon(pid), b.fg(), b.accent);
    if b.vert {
        match icon {
            Some(t) if !text.is_empty() => {
                p.image(t.id(), Rect::from_center_size(Pos2::new(r.center().x, r.top() + 13.0), Vec2::splat(ICON)), uv, tint);
                small(&p, Pos2::new(r.center().x, r.bottom() - 9.0), text, SMALL, col);
            }
            Some(t) => {
                p.image(t.id(), Rect::from_center_size(r.center(), Vec2::splat(ICON)), uv, tint);
            }
            None => small(&p, r.center(), text, 12.0, col),
        }
    } else {
        let mut x = r.left() + PAD;
        if let Some(t) = icon {
            let at = if text.is_empty() { r.center().x } else { x + ICON / 2.0 };
            p.image(t.id(), Rect::from_center_size(Pos2::new(at, r.center().y), Vec2::splat(ICON)), uv, tint);
            x += ICON + ICON_GAP;
        }
        if !text.is_empty() {
            let g = one_line(&p, text, ui_font(12.5), col, r.right() - PAD - x + 1.0);
            let at = if icon.is_none() { r.center().x - g.size().x / 2.0 } else { x };
            p.galley(Pos2::new(at, r.center().y - g.size().y / 2.0), g, col);
        }
    }
    // Something wants attention: a dot at the icon's corner (the item's, when it has no icon).
    if it.badge && !it.failed {
        let c = if b.vert || text.is_empty() || icon.is_none() { Pos2::new(r.center().x + 7.0, r.center().y - 7.0) } else { Pos2::new(r.left() + PAD + ICON - 1.0, r.center().y - 7.0) };
        let c = if icon.is_none() { Pos2::new(r.right() - 4.0, r.top() + 6.0) } else { c };
        p.circle_filled(c, 4.0, b.v.panel_fill);
        p.circle_filled(c, 3.0, b.accent);
    }
    let tip = if it.failed {
        t!("bar-plugin-stopped", name = it.name.as_str())
    } else if it.tooltip.is_empty() {
        it.name.clone()
    } else {
        it.tooltip.clone()
    };
    let has_menu = !it.menu.is_empty();
    let has_popup = it.popup.is_some();
    let hovered = resp.hovered();
    let resp = resp.on_hover_text(tip);
    let click = |button: &str| Act::Plugin(pid.to_string(), crate::plugins::Event::new("click", &[("button", button)]));
    if resp.clicked() {
        b.acts.push(click("left"));
        if has_popup {
            let a = b.popup(PopupKind::PluginView { id: pid.to_string(), st: Default::default() }, b.at(r));
            b.acts.push(a);
        } else if has_menu {
            let a = b.popup(PopupKind::Plugin { id: pid.to_string() }, b.at(r));
            b.acts.push(a);
        }
    } else if resp.middle_clicked() {
        b.acts.push(click("middle"));
    } else if resp.secondary_clicked() {
        b.acts.push(click("right"));
    }
    let dy = if hovered { wheel(ui) } else { 0.0 };
    if dy != 0.0 {
        b.acts.push(Act::Plugin(pid.to_string(), crate::plugins::Event::new("scroll", &[("direction", if dy > 0.0 { "up" } else { "down" })])));
    }
}

/// A space either side of a group's background, and the arrow that folds a group's items
/// away ("group-more:" and the group's number): items the layout adds to a zone.
const GROUP_PAD: &str = "group-pad";
const GROUP_MORE: &str = "group-more:";
/// The room between two islands: an item the layout adds too.
const ISLAND_SEP: &str = "island-sep";
/// How far a group's background reaches past its items.
const GROUP_IN: f32 = 4.0;

/// `r` made `size` across the panel (its height on a bar, its width on a side panel), about its
/// middle.
fn across(r: Rect, size: f32, vert: bool) -> Rect {
    if vert { Rect::from_center_size(r.center(), Vec2::new(size, r.height())) } else { Rect::from_center_size(r.center(), Vec2::new(r.width(), size)) }
}

/// The group a zone's item is drawn in.
fn group_at(cfg: &PanelCfg, id: &str) -> Option<usize> {
    match id.strip_prefix(GROUP_MORE) {
        Some(g) => g.parse().ok(),
        None => cfg.group_of(id),
    }
}

/// A spacer that isn't in a group.
fn lone_spacer(cfg: &PanelCfg, id: &str) -> bool {
    crate::panels::spacer(id).is_some() && cfg.group_of(id).is_none()
}

/// How far a group's background reaches past its items, along the panel.
fn group_reach(cfg: &PanelCfg, group: &crate::panels::Group, gap: f32) -> f32 {
    if cfg.islands {
        gap + ISLAND_IN
    } else if group.bg.is_some() {
        GROUP_IN
    } else {
        0.0
    }
}

/// `r` made at least `min` long along the panel: from its start, about its middle, or back
/// from its end, as its group's items are aligned.
/// In the middle, its start is rounded up to a whole point: items whose widths differ by an odd
/// point sit half a point apart in the room a Min width keeps, and the background stays where it is.
fn at_least(r: Rect, min: f32, align: crate::panels::GroupAlign, vert: bool) -> Rect {
    use crate::panels::GroupAlign;
    let (lo, hi) = if vert { (r.top(), r.bottom()) } else { (r.left(), r.right()) };
    if hi - lo >= min {
        return r;
    }
    let from = match align {
        GroupAlign::Start => lo,
        GroupAlign::Center => ((lo + hi) / 2.0 - min / 2.0).ceil(),
        GroupAlign::End => hi - min,
    };
    if vert { Rect::from_min_size(Pos2::new(r.left(), from), Vec2::new(r.width(), min)) } else { Rect::from_min_size(Pos2::new(from, r.top()), Vec2::new(min, r.height())) }
}

fn group_open_id(panel: usize, group: usize) -> egui::Id {
    egui::Id::unique(("panel-group-open", panel, group))
}

/// A zone's measured items with its groups worked in: a group that shows only some of its
/// items loses the rest (until its arrow is clicked) and gains the arrow, a group drawn smaller
/// or larger is as much narrower or wider, and a group with a background gets room at its ends.
/// As islands, every run of items gets room at its ends, and islands room between them.
fn grouped(ctx: &egui::Context, panel: usize, cfg: &PanelCfg, items: Vec<(String, f32, bool)>, gap: f32) -> Vec<(String, f32, bool)> {
    if cfg.groups.is_empty() && !cfg.islands {
        return items;
    }
    let mut out = Vec::with_capacity(items.len() + 4);
    let mut k = 0;
    let mut before: Option<Option<usize>> = None;
    while k < items.len() {
        let g = cfg.group_of(&items[k].0);
        // A spacer outside a group is room between shapes: the islands on either side end at it.
        if cfg.islands && lone_spacer(cfg, &items[k].0) {
            out.push(items[k].clone());
            before = None;
            k += 1;
            continue;
        }
        let n = items[k..].iter().take_while(|i| cfg.group_of(&i.0) == g && !lone_spacer(cfg, &i.0)).count().max(1);
        let found = g.and_then(|g| cfg.groups.get(g).map(|x| (g, x)));
        if cfg.islands {
            // Between two islands (groups side by side are one when the panel fuses them).
            if before.is_some_and(|b| !(cfg.fuse && b.is_some() && found.is_some())) {
                out.push((ISLAND_SEP.to_string(), (ISLAND_GAP - 2.0 * gap).max(0.0), false));
            }
            before = Some(found.map(|f| f.0));
        }
        let Some((gi, group)) = found else {
            if cfg.islands {
                out.push((GROUP_PAD.to_string(), ISLAND_IN, false));
                out.extend(items[k..k + n].iter().cloned());
                out.push((GROUP_PAD.to_string(), ISLAND_IN, false));
                k += n;
            } else {
                out.push(items[k].clone());
                k += 1;
            }
            continue;
        };
        let run = &items[k..k + n];
        k += n;
        let scale = group.size.scale();
        let scaled = |it: &(String, f32, bool)| (it.0.clone(), (it.1 * scale).ceil(), it.2);
        let show = group.show as usize;
        let mut mid: Vec<(String, f32, bool)> = Vec::with_capacity(run.len() + 1);
        if show > 0 && run.len() > show {
            let open = ctx.data(|d| d.get_temp::<bool>(group_open_id(panel, gi))).unwrap_or(false);
            mid.extend(run[..if open { run.len() } else { show }].iter().map(scaled));
            mid.push((format!("{GROUP_MORE}{gi}"), (18.0 * scale).ceil(), false));
        } else {
            mid.extend(run.iter().map(scaled));
        }
        // Room at its ends: for its background, and to make it as long as its least length,
        // half at each end so its items stay in the middle. In whole points, the odd one at the
        // end, so the room it takes stays the same whatever its items' widths.
        let reach = group_reach(cfg, group, gap);
        let span = mid.iter().map(|i| i.1).sum::<f32>() + gap * mid.len().saturating_sub(1) as f32;
        let more = (group.min as f32 - span - 2.0 * reach).max(0.0).ceil();
        let (more_start, more_end) = group.align.split(more);
        let base = (group.bg.is_some() || cfg.islands).then_some(if cfg.islands { ISLAND_IN } else { GROUP_IN });
        let pad = |more: f32| match base {
            Some(w) => Some(w + more),
            None => (more > 0.0).then_some(more),
        };
        let (start, end) = if more > 0.0 && base.is_none() { (Some(more_start), Some(more_end)) } else { (pad(more_start), pad(more_end)) };
        if let Some(w) = start {
            out.push((GROUP_PAD.to_string(), w, false));
        }
        out.extend(mid);
        if let Some(w) = end {
            out.push((GROUP_PAD.to_string(), w, false));
        }
    }
    out
}

/// A group's gradient background: its colour fading along the panel to its darker shade.
/// The rounded rectangle is tessellated as egui would a plain one (so its edge is as smooth),
/// and each corner of the mesh then takes the gradient's colour where it is.
fn fade(p: &egui::Painter, r: Rect, radius: egui::CornerRadius, bg: Color32, opacity: f32, down: bool) {
    let [dr, dg, db] = crate::panels::darker([bg.r(), bg.g(), bg.b()]);
    let to = Color32::from_rgb(dr, dg, db);
    let shape = egui::Shape::rect_filled(r, radius, Color32::WHITE);
    let ctx = p.ctx();
    let prims = ctx.tessellate(vec![egui::epaint::ClippedShape { clip_rect: p.clip_rect(), shape, transform_after_tessellation: egui::emath::TSTransform::IDENTITY }], ctx.pixels_per_point());
    for prim in prims {
        let egui::epaint::Primitive::Mesh(mut mesh) = prim.primitive else { continue };
        for v in &mut mesh.vertices {
            let t = if down { (v.pos.y - r.top()) / r.height().max(1.0) } else { (v.pos.x - r.left()) / r.width().max(1.0) };
            // The smoothing's outer corners are see-through, and stay so.
            v.color = mix(bg, to, t.clamp(0.0, 1.0)).gamma_multiply(opacity * v.color.a() as f32 / 255.0);
        }
        p.add(egui::Shape::mesh(mesh));
    }
}

/// A group's colours: its background (None: none), the visuals its items draw with, and
/// their highlight.
fn group_look(b: &Bar, g: &crate::panels::Group) -> (Option<Color32>, egui::Visuals, Color32) {
    use crate::panels::Paint;
    let paint = |p: Paint| match p {
        Paint::Auto => None,
        Paint::Role(r) => Some(b.roles.get(r, b.surface)),
        Paint::Custom([r, g, b]) => Some(Color32::from_rgb(r, g, b)),
    };
    let bg = g.bg.map(|p| paint(p).unwrap_or_else(|| mix(b.v.panel_fill, b.v.text_color(), 0.10)));
    // With a gradient, text has to read on the middle of it; see-through, on what shows.
    let dark = bg.map(|c| crate::panels::darker([c.r(), c.g(), c.b()])).map(|[r, g, b]| Color32::from_rgb(r, g, b));
    let fill = match (bg, dark) {
        (Some(c), Some(d)) if g.gradient => mix(c, d, 0.5),
        _ => bg.unwrap_or(b.v.panel_fill),
    };
    let fill = if bg.is_some() { mix(b.v.panel_fill, fill, g.opacity) } else { fill };
    // Left to the shell, text reads on a painted background and stays the panel's otherwise.
    let solid = g.bg.is_some_and(|p| p != Paint::Auto);
    let fg = paint(g.fg).unwrap_or_else(|| if solid { on(fill) } else { b.v.text_color() });
    let mut v = b.v.clone();
    v.panel_fill = fill;
    v.override_text_color = Some(fg);
    v.weak_text_color = Some(mix(fg, fill, 0.35));
    // A highlight that would vanish into the background takes the text's colour.
    let far = |a: Color32, c: Color32| (a.r() as i32 - c.r() as i32).abs() + (a.g() as i32 - c.g() as i32).abs() + (a.b() as i32 - c.b() as i32).abs();
    let accent = if far(b.accent, fill) < 120 { fg } else { b.accent };
    (bg, v, accent)
}

/// The arrow at the end of a group that folds: shows the rest of its items, or hides them.
fn more(ui: &mut egui::Ui, b: &mut Bar, group: usize, r: Rect) {
    let id = group_open_id(b.idx, group);
    let open = ui.ctx().data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let resp = b.button(ui, r, &format!("{GROUP_MORE}{group}"));
    let c = r.center();
    // Pointing along the panel: toward the hidden items, or back.
    let d = if open { -1.0 } else { 1.0 };
    let pts = if b.vert { vec![c + Vec2::new(-4.0, -2.0 * d), c + Vec2::new(0.0, 2.0 * d), c + Vec2::new(4.0, -2.0 * d)] } else { vec![c + Vec2::new(-2.0 * d, -4.0), c + Vec2::new(2.0 * d, 0.0), c + Vec2::new(-2.0 * d, 4.0)] };
    b.p.add(egui::Shape::line(pts, egui::Stroke::new(1.6, if resp.hovered() { b.fg() } else { b.weak() })));
    if resp.on_hover_text(if open { t!("bar-show-fewer") } else { t!("bar-show-the-rest") }).clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(id, !open));
        ui.ctx().request_repaint();
    }
}

/// A sub panel's button: a bar with an arrow to where the sub panel rolls out (back toward the
/// bar while it's left open). A click opens or closes it; a right-click keeps it open or lets
/// it roll up by itself again.
fn sub_button(ui: &mut egui::Ui, b: &mut Bar, id: &str, name: &str, r: Rect) {
    let Some(sub) = crate::panels::find_sub(&b.m.s.panels, name).and_then(|i| b.m.s.panels[i].sub.clone()) else { return };
    let resp = b.button(ui, r, id);
    let col = if sub.stay && sub.open { b.accent } else { b.fg() };
    // Away from the screen's edge, where the sub panel is.
    let out = match b.m.s.panels.get(sub.host.unwrap_or(b.idx)).map(|p| p.edge).unwrap_or(Edge::Top) {
        Edge::Top => Vec2::new(0.0, 1.0),
        Edge::Bottom => Vec2::new(0.0, -1.0),
        Edge::Left => Vec2::new(1.0, 0.0),
        Edge::Right => Vec2::new(-1.0, 0.0),
    };
    let along = Vec2::new(out.y.abs(), out.x.abs());
    let c = r.center();
    let stroke = egui::Stroke::new(1.6, col);
    b.p.line_segment([c - out * 4.5 - along * 5.5, c - out * 4.5 + along * 5.5], stroke);
    let d = if sub.stay && sub.open { -1.0 } else { 1.0 };
    let tip = c + out * (1.5 + 2.0 * d);
    b.p.add(egui::Shape::line(vec![tip - out * 4.0 * d - along * 4.0, tip, tip - out * 4.0 * d + along * 4.0], stroke));
    let hint = if sub.stay { t!("bar-right-click-to-let-it-roll-up-by-itself") } else { t!("bar-right-click-to-keep-it-open") };
    let resp = resp.on_hover_text(format!("{}. {hint}", sub.name));
    if resp.secondary_clicked() {
        b.acts.push(Act::SubPanel(sub.name.clone(), crate::ui::SubDo::Stay, b.m.output.to_string()));
    } else if resp.clicked() {
        b.acts.push(Act::SubPanel(sub.name.clone(), crate::ui::SubDo::Toggle, b.m.output.to_string()));
    }
}

/// The app menu item's parts along the panel: the Rivet menu, the app's name (not a menu), then
/// its menus by id, each with its width.
fn app_menu_parts(b: &Bar) -> Vec<(Option<i32>, f32, String)> {
    let mut parts = vec![(Some(crate::appmenu_ui::RIVET), SLOT, String::new())];
    let name = crate::appmenu_ui::app_name(b.m);
    if !name.is_empty() {
        let w = b.p.layout_no_wrap(name.clone(), ui_font(13.0), b.fg()).size().x + 1.0;
        parts.push((None, w.min(220.0) + PAD * 2.0, name));
    }
    for menu in crate::appmenu_ui::app_menus(b.m) {
        parts.push((Some(menu.id), b.p.layout_no_wrap(menu.label.clone(), ui_font(13.0), b.fg()).size().x + MENU_PAD * 2.0, menu.label.clone()));
    }
    parts
}

/// The app menu item: the Rivet menu, the focused app's name in bold, its menus, and » for the
/// menus that don't fit. With one of its menus open, pointing at another opens that one, as in a
/// menu bar. On a side panel, the Rivet menu alone, with the app's menus in it.
fn app_menu(ui: &mut egui::Ui, b: &mut Bar, r: Rect) {
    use crate::appmenu_ui::{MORE, RIVET, RIVET_ALL};
    let (fg, cy) = (b.fg(), b.cy);
    let p = b.p.clone();
    let open = b.m.extra.appmenu_open;
    let want = b.m.extra.appmenu_want;
    let mut parts = if b.vert { vec![(Some(RIVET_ALL), SLOT, String::new())] } else { app_menu_parts(b) };
    // What doesn't fit goes into », menus first: the app's name is cut short only where it can't
    // sit whole beside the Rivet menu and ».
    let more_w = b.text_w("»".into()) + MENU_PAD * 2.0;
    let room = if b.vert { r.height() } else { r.width() };
    if parts.iter().map(|x| x.1).sum::<f32>() > room + 0.5 {
        let name_cut = parts.iter().position(|x| x.0.is_none());
        if let Some(i) = name_cut {
            parts[i].1 = parts[i].1.min((room - SLOT - more_w).max(PAD * 2.0 + 40.0));
        }
        let mut used = 0.0;
        let mut keep = 0;
        let total = parts.len();
        for (i, x) in parts.iter().enumerate() {
            let last = i + 1 == total;
            if used + x.1 + if last { 0.0 } else { more_w } > room + 0.5 {
                break;
            }
            used += x.1;
            keep = i + 1;
        }
        if keep < total {
            let first_menu = crate::appmenu_ui::app_menus(b.m).iter().position(|mn| Some(mn.id) == parts[keep].0).unwrap_or(0);
            parts.truncate(keep);
            parts.push((Some(MORE - first_menu as i32), more_w, "»".into()));
        }
    }
    let menus: Vec<i32> = parts.iter().filter_map(|x| x.0).collect();
    // A key asked for a menu: the first, or the one beside the open one.
    let wanted = want.and_then(|w| {
        if w == 0 || open.is_none() {
            return menus.first().copied();
        }
        let at = menus.iter().position(|m| Some(*m) == open)? as i32;
        menus.get((at + w).rem_euclid(menus.len() as i32) as usize).copied()
    });
    let mut x = if b.vert { r.top() } else { r.left() };
    for (menu, w, label) in parts {
        let pr = if b.vert { Rect::from_min_size(Pos2::new(r.left(), x), Vec2::new(r.width(), w)) } else { Rect::from_min_size(Pos2::new(x, r.top()), Vec2::new(w, r.height())) };
        x += w;
        let Some(menu) = menu else {
            // The app's name, in bold (drawn twice, a hair apart).
            let g = one_line(&p, &label, ui_font(13.0), fg, pr.width() - PAD * 2.0);
            let at = Pos2::new(pr.left() + PAD, cy - g.size().y / 2.0);
            p.galley(at, g.clone(), fg);
            p.galley(at + Vec2::new(0.6, 0.0), g, fg);
            continue;
        };
        let name = if menu == RIVET || menu == RIVET_ALL {
            t!("bar-rivet-menu").to_string()
        } else if label == "»" {
            t!("bar-more-menus").to_string()
        } else {
            label.clone()
        };
        let resp = ui.interact(pr, egui::Id::unique(("app-menu", b.idx, menu)), Sense::click()).role(Role::MenuItem, name).selected(open == Some(menu));
        let lit = open == Some(menu) || resp.hovered();
        if lit {
            let fill = if open == Some(menu) { mix(b.v.panel_fill, b.v.text_color(), 0.14) } else { mix(b.v.panel_fill, b.v.text_color(), 0.09) };
            p.rect_filled(pr.shrink2(Vec2::new(0.0, 2.0)), b.hover_r, fill);
        }
        if menu == RIVET || menu == RIVET_ALL {
            match &b.rivet {
                Some(t) => {
                    p.image(t.id(), Rect::from_center_size(pr.center(), Vec2::splat(RIVET_ICON)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                None => glyph::rivet(&p, pr.center(), fg, b.accent),
            }
        } else {
            p.text(pr.center(), egui::Align2::CENTER_CENTER, &label, ui_font(13.0), fg);
        }
        let switch = open.is_some() && open != Some(menu) && resp.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO);
        let clicked = resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
        if clicked && open == Some(menu) {
            b.acts.push(Act::Close);
        } else if clicked || switch || wanted == Some(menu) {
            let mut pop = b.popup(PopupKind::AppMenu { menu, path: Vec::new(), sel: wanted.map(|_| 0) }, if b.vert { pr.center().y } else { pr.left() });
            if let Act::Open(p) = &mut pop {
                p.focus = true;
            }
            b.acts.push(pop);
            if menu > 0 {
                b.acts.push(Act::AppMenu(crate::appmenu::Job::Open(menu)));
            }
        }
    }
    if want.is_some() {
        b.acts.push(Act::AppMenuDone);
    }
}

fn wheel(ui: &egui::Ui) -> f32 {
    ui.input(|i| i.events.iter().filter_map(|e| if let egui::Event::MouseWheel { delta, .. } = e { Some(delta.y) } else { None }).sum())
}

/// Draw one item in `r`, and note what clicking it asks for.
fn draw(ui: &mut egui::Ui, b: &mut Bar, id: &str, r: Rect) {
    let (fg, weak, accent, cy) = (b.fg(), b.weak(), b.accent, b.cy);
    let p = b.p.clone();
    let st = b.m.status;
    let ex = b.m.extra;
    if let Some(pid) = id.strip_prefix("plugin:") {
        plugin_draw(ui, b, pid, r);
        return;
    }
    if let Some(name) = id.strip_prefix("sub:") {
        sub_button(ui, b, id, name, r);
        return;
    }
    // Down a side panel, the items with text draw another way.
    if b.vert && draw_down(ui, b, id, r) {
        return;
    }
    match id {
        "app-menu" => app_menu(ui, b, r),
        "launcher" => {
            let resp = b.sense(ui, r, id);
            // Always a button: a raised one in Retro, a frosted chip in Glass, a soft tile in the
            // accent in Modern; down a side panel, a square.
            let plate = if b.vert { Rect::from_center_size(r.center(), Vec2::splat(r.width().min(r.height()))) } else { r };
            let col = chrome::plate(&p, plate, &b.v, accent, b.kind, State::of(resp.hovered(), b.is_open(r)));
            match &b.launcher {
                Some(t) => {
                    p.image(t.id(), Rect::from_center_size(r.center(), Vec2::splat(LAUNCHER_ICON)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                // The grid; also when the system's or the custom icon can't be found.
                None => glyph::grid(&p, r.center(), col),
            }
            if resp.on_hover_text(t!("bar-apps")).clicked() {
                let a = b.popup(PopupKind::Launcher { query: String::new(), sel: 0 }, b.at(r));
                b.acts.push(a);
            }
        }
        "workspaces" => {
            let style = b.m.s.ws_style;
            let ws = workspaces_here(b);
            let mut x = if b.vert { r.top() } else { r.left() } + WS_PAD;
            // Glass: the workspaces sit on one frosted track.
            if b.kind == Kind::Glass && !ws.is_empty() {
                let track = if b.vert { Rect::from_center_size(r.center(), Vec2::new(b.cell.min(24.0) + 6.0, r.height())) } else { Rect::from_center_size(r.center(), Vec2::new(r.width(), b.cell.min(22.0) + 6.0)) };
                chrome::chip(&p, track, &b.v);
            }
            for w in &ws {
                let label = ws_label(b, w);
                let len = ws_w(b, &label, w.active);
                let (pw, ph) = (b.cell.min(24.0), b.cell.min(22.0));
                let pr = if b.vert { Rect::from_min_size(Pos2::new(r.center().x - pw / 2.0, x), Vec2::new(pw, len)) } else { Rect::from_min_size(Pos2::new(x, cy - ph / 2.0), Vec2::new(len, ph)) };
                x += len + ws_gap(style);
                if if b.vert { pr.bottom() > r.bottom() + 0.5 } else { pr.right() > r.right() + 0.5 } {
                    break;
                }
                let resp = ui.interact(pr, egui::Id::unique(("ws", b.idx, &w.key, &w.output)), Sense::click()).role(Role::Tab, t!("bar-workspace", name = label.as_str())).selected(w.active);
                let hot = resp.hovered();
                match style {
                    WsStyle::Pills | WsStyle::Squares => {
                        let square = style == WsStyle::Squares;
                        let fr = if square && b.vert { Rect::from_center_size(pr.center(), Vec2::splat(22.0)) } else { pr };
                        // Filled as the style has it; the one in view pressed in, in Retro.
                        let (col, pressed) = chrome::workspace(&p, fr, &b.v, accent, b.kind, w.active, w.busy, hot, square);
                        // Laid out in its colour (a galley keeps the colour it was made with).
                        let g = p.layout_no_wrap(label, ui_font(12.5), col);
                        p.galley(pr.center() - g.size() / 2.0 + pressed, g, col);
                    }
                    WsStyle::Dots => {
                        let c = pr.center();
                        if w.active {
                            p.rect_filled(Rect::from_center_size(c, if b.vert { Vec2::new(8.0, 22.0) } else { Vec2::new(22.0, 8.0) }), 4.0, accent);
                        } else if w.busy {
                            p.circle_filled(c, if hot { 4.5 } else { 3.75 }, if hot { fg } else { fg.gamma_multiply(0.75) });
                        } else {
                            // Empty: a ring.
                            p.circle_stroke(c, if hot { 4.0 } else { 3.25 }, egui::Stroke::new(1.3, if hot { fg } else { weak.gamma_multiply(0.8) }));
                        }
                    }
                    WsStyle::Numbers => {
                        let col = if w.active {
                            accent
                        } else if hot || w.busy {
                            fg
                        } else {
                            weak.gamma_multiply(0.75)
                        };
                        if hot && !w.active {
                            p.rect_filled(pr, rivet_look::theme::r_sm(), mix(b.v.panel_fill, fg, 0.1));
                        }
                        let g = p.layout_no_wrap(label, ui_font(if w.active { 13.5 } else { 12.5 }), col);
                        p.galley(pr.center() - g.size() / 2.0 - Vec2::new(0.0, 1.0), g, col);
                        if w.active {
                            p.rect_filled(Rect::from_center_size(Pos2::new(pr.center().x, pr.bottom() - 0.5), Vec2::new(12.0, 2.5)), 1.25, accent);
                        }
                    }
                }
                let comp = b.m.compositor.name();
                let name = if w.label.is_empty() || w.label == w.key { t!("bar-workspace-on", name = w.key.as_str(), compositor = comp) } else { t!("bar-workspace-named-on", name = w.key.as_str(), label = w.label.as_str(), compositor = comp) };
                let tip = if b.m.s.ws_scroll { t!("bar-scroll-to-switch", name = name.as_str()) } else { name };
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked() {
                    b.acts.push(Act::Workspace(w.key.clone()));
                }
            }
            // Scrolling over the item steps through the workspaces (at most one step per 150 ms,
            // so a touchpad's stream of small scrolls doesn't race to the end).
            if b.m.s.ws_scroll && ui.rect_contains_pointer(r) {
                let dy = wheel(ui);
                let now = ui.input(|i| i.time);
                let key = egui::Id::unique(("ws-scroll", b.idx));
                let last = ui.ctx().data(|d| d.get_temp::<f64>(key)).unwrap_or(f64::MIN);
                if dy.abs() > 0.5
                    && now - last > 0.15
                    && let Some(at) = ws.iter().position(|w| w.active)
                {
                    let to = if dy > 0.0 { at.checked_sub(1) } else { Some(at + 1).filter(|&i| i < ws.len()) };
                    if let Some(to) = to {
                        b.acts.push(Act::Workspace(ws[to].key.clone()));
                        ui.ctx().data_mut(|d| d.insert_temp(key, now));
                    }
                }
            }
        }
        "window-title" => {
            // Aged Beige: the focused window's taskbar button, held in.
            let (col, nudge) = if b.kind == Kind::Beige {
                let c = rivet_look::beige::of(&b.v);
                rivet_look::beige::paint_filled(&p, r.shrink2(Vec2::new(0.0, 1.0)), c.light, rivet_look::beige::Bevel::Pressed, &c);
                (c.text, Vec2::splat(1.0))
            } else {
                (weak, Vec2::ZERO)
            };
            let g = one_line(&p, &st.window, ui_font(12.5), col, r.width() - PAD * 2.0);
            p.galley(Pos2::new(r.left() + PAD, cy - g.size().y / 2.0) + nudge, g, col);
        }
        "clock" => {
            let now = now();
            // On a sticker of its own in Retro; on a frosted chip in Glass; in Aged Beige, in a
            // thin sunken well, as the tray's.
            let resp = if b.kind == Kind::Beige {
                let resp = b.sense(ui, r, id);
                chrome::tray_well(&p, r.shrink2(Vec2::new(0.0, 1.0)), &b.v);
                resp
            } else if b.kind == Kind::Retro {
                let resp = b.sense(ui, r, id);
                let face = chrome::tag(&p, r.shrink2(Vec2::new(0.0, 1.0)), &b.v);
                if resp.hovered() || b.is_open(r) {
                    p.rect_filled(face.shrink(2.0), rivet_look::theme::r_xs(), fg.gamma_multiply(0.08));
                }
                resp
            } else if b.kind == Kind::Glass && !b.vert {
                let resp = b.sense(ui, r, id);
                chrome::chip(&p, r.shrink2(Vec2::new(0.0, 1.0)), &b.v);
                chrome::item(&p, r.shrink2(Vec2::new(0.0, 1.0)), &b.v, accent, b.kind, State::of(resp.hovered(), b.is_open(r)));
                resp
            } else {
                b.button(ui, r, id)
            };
            let g = clock_galley(&p, &crate::ui::clock_text(&now, &b.m.s.clock_format), fg, r.width() - 22.0);
            p.galley(r.center() - g.size() / 2.0, g, fg);
            if resp.on_hover_text(rivet_i18n::fmt::date_long(&now)).clicked() {
                let a = b.popup(clock_opens(b.m.s), b.at(r));
                b.acts.push(a);
            }
        }
        "media" => media_item(ui, b, r, id),
        "system" => {
            let gauge = crate::ui::gauge(b.m.apps);
            let resp = if gauge.is_some() { b.button(ui, r, id) } else { ui.interact(r, egui::Id::unique(("panel", b.idx, id)), Sense::hover()) };
            glyph::chip(&p, Pos2::new(r.left() + PAD + ICON / 2.0, cy), fg);
            let g = p.layout_no_wrap(system_text(b.m.status, false), ui_font(12.5), fg);
            p.galley(Pos2::new(r.left() + PAD + ICON + ICON_GAP, cy - g.size().y / 2.0), g, fg);
            system_clicks(b, resp, gauge);
        }
        "weather" => {
            use crate::weather::Sky;
            let w = &ex.weather;
            let units = b.m.s.weather_units;
            let resp = b.button(ui, r, id);
            let tip = match &w.now {
                Some(n) => {
                    let sky = Sky::of(n.code);
                    let temp = units.temp(n.temp);
                    if b.vert {
                        crate::weather_ui::icon(&p, Pos2::new(r.center().x, r.top() + 13.0), WEATHER_ICON, sky, n.day, fg, accent);
                        small(&p, Pos2::new(r.center().x, r.bottom() - 9.0), &temp, SMALL, fg);
                    } else {
                        crate::weather_ui::icon(&p, Pos2::new(r.left() + PAD + WEATHER_ICON / 2.0, cy), WEATHER_ICON, sky, n.day, fg, accent);
                        let g = p.layout_no_wrap(temp.clone(), ui_font(12.5), fg);
                        p.galley(Pos2::new(r.left() + PAD + WEATHER_ICON + ICON_GAP, cy - g.size().y / 2.0), g, fg);
                    }
                    let today = w.days.first().map(|d| format!(" · {}", t!("bar-high-low", high = units.temp(d.high), low = units.temp(d.low)))).unwrap_or_default();
                    t!("bar-weather-tip", place = w.place.as_str(), temp = temp.as_str(), sky = crate::weather::in_sentence(crate::weather::words(n.code)), today = today.as_str())
                }
                None => {
                    crate::weather_ui::icon(&p, r.center(), WEATHER_ICON, Sky::Cloudy, true, weak.gamma_multiply(0.6), accent);
                    w.message().unwrap_or(t!("bar-weather")).to_string()
                }
            };
            if resp.on_hover_text(tip).clicked() {
                let a = b.popup(PopupKind::Weather, b.at(r));
                b.acts.push(a);
            }
        }
        "volume" => {
            let Some((vol, muted)) = st.volume else { return };
            let col = if muted { weak } else { fg };
            let resp = b.button(ui, r, id);
            let s = b.m.s;
            level(&p, r, b.vert, s.vol_show, LEVEL_ICON, &volume_text((vol, muted), s.vol_show, b.vert), col, |c| glyph::volume(&p, c, vol, muted, col));
            if s.vol_scroll && resp.hovered() {
                let dy = wheel(ui);
                if dy.abs() > 0.5 {
                    b.acts.push(Act::Volume(dy > 0.0));
                }
            }
            let now = if muted { t!("bar-muted").to_string() } else { t!("bar-volume-percent", percent = vol.to_string()) };
            let click = if muted { t!("bar-unmute") } else { t!("bar-mute") };
            let tip = if s.vol_scroll { t!("bar-volume-tip-scroll", now = now.as_str(), click = click) } else { t!("bar-volume-tip", now = now.as_str(), click = click) };
            if resp.middle_clicked() {
                b.acts.push(Act::Mute);
            }
            if resp.on_hover_text(tip).clicked() {
                // The popup's devices come from pactl; FreeBSD's own mixer has only the one volume.
                if cfg!(target_os = "freebsd") && !crate::sys::has("pactl") {
                    b.acts.push(Act::Mute);
                } else {
                    let a = b.popup(PopupKind::Sound { drag: None }, b.at(r));
                    b.acts.push(a);
                }
            }
        }
        "brightness" => {
            let Some(v) = st.brightness else { return };
            let resp = b.button(ui, r, id);
            let s = b.m.s;
            level(&p, r, b.vert, s.bright_show, LEVEL_ICON, &format!("{v}%"), fg, |c| glyph::sun(&p, c, fg));
            if s.bright_scroll && resp.hovered() {
                let dy = wheel(ui);
                if dy.abs() > 0.5 {
                    b.acts.push(Act::Brightness(dy > 0.0));
                }
            }
            let tip = if s.bright_scroll { t!("bar-brightness-scroll", percent = v.to_string()) } else { t!("bar-brightness", percent = v.to_string()) };
            if resp.on_hover_text(tip).clicked() {
                let a = b.control(b.at(r));
                b.acts.push(a);
            }
        }
        "network" => {
            let resp = b.button(ui, r, id);
            let tip = match &st.net {
                Net::Wifi(ssid) => {
                    glyph::wifi(&p, r.center(), fg);
                    if ssid.is_empty() { t!("bar-wi-fi").to_string() } else { t!("bar-wi-fi-network", name = ssid.as_str()) }
                }
                Net::Wired => {
                    glyph::wired(&p, r.center(), fg);
                    t!("bar-wired").to_string()
                }
                Net::None => {
                    glyph::wifi_off(&p, r.center(), weak);
                    t!("bar-not-connected").to_string()
                }
            };
            if resp.on_hover_text(t!("bar-network-tip", tip = tip.as_str())).clicked() {
                let a = b.popup(PopupKind::Network { ask: None }, b.at(r));
                b.acts.push(a);
            }
        }
        "ai" => {
            let q = &ex.ai;
            let resp = b.button(ui, r, id);
            let parts = ai_parts(b);
            let logo_at = |x: f32| Rect::from_center_size(Pos2::new(x + AI_LOGO / 2.0, cy), Vec2::splat(AI_LOGO));
            // Claude Code at work: a dot by Claude's logo (or the item's corner).
            let mut busy_at = None;
            if parts.is_empty() {
                let lr = Rect::from_center_size(r.center(), Vec2::splat(AI_LOGO));
                crate::ai_pop::logo(ui, &p, "claude", lr, fg);
                busy_at = Some(lr.right_top());
            } else {
                let sc = rivet_look::theme::status(ui.ctx());
                let mut x = r.left() + PAD;
                for (k, part) in parts.iter().enumerate() {
                    if k > 0 {
                        let lx = x + AI_SEP / 2.0 - 0.5;
                        p.line_segment([Pos2::new(lx, cy - 8.0), Pos2::new(lx, cy + 8.0)], egui::Stroke::new(1.0, mix(b.v.panel_fill, fg, 0.3)));
                        x += AI_SEP;
                    }
                    let lr = logo_at(x);
                    crate::ai_pop::logo(ui, &p, part.id, lr, fg);
                    if part.id == "claude" && busy_at.is_none() {
                        busy_at = Some(lr.right_top());
                    }
                    x += AI_LOGO + ICON_GAP;
                    if !part.tag.is_empty() {
                        let g = p.layout_no_wrap(part.tag.clone(), ui_font(11.5), weak);
                        p.galley(Pos2::new(x, cy - g.size().y / 2.0), g.clone(), weak);
                        x += g.size().x + 4.0;
                    }
                    let col = if part.used >= 90.0 {
                        sc.danger
                    } else if part.used >= 75.0 {
                        sc.warning
                    } else {
                        fg
                    };
                    let g = p.layout_no_wrap(part.val.clone(), ui_font(12.5), col);
                    p.galley(Pos2::new(x, cy - g.size().y / 2.0), g.clone(), col);
                    x += g.size().x;
                }
            }
            if q.claude_busy
                && let Some(c) = busy_at
            {
                p.circle_filled(c + Vec2::new(0.5, 1.5), 3.5, b.v.panel_fill);
                p.circle_filled(c + Vec2::new(0.5, 1.5), 2.5, accent);
            }
            let mut tip: Vec<String> = q
                .providers
                .iter()
                .filter(|p| p.state == crate::ai::State::Ok && !p.windows.is_empty())
                .map(|p| format!("{}: {}", crate::ai::name(p.id), p.windows.iter().map(|w| format!("{} {:.0}%", crate::ai::label(&w.name), if b.m.s.ai_left { 100.0 - w.used } else { w.used })).collect::<Vec<_>>().join(" · ")))
                .collect();
            if q.claude_sessions > 0 {
                tip.push(if q.claude_busy { t!("bar-claude-busy", count = q.claude_sessions) } else { t!("bar-claude-running", count = q.claude_sessions) });
            }
            if tip.is_empty() {
                tip.push(t!("bar-ai-usage").into());
            }
            tip.push(if b.m.s.ai_left { t!("bar-ai-left-tip") } else { t!("bar-ai-used-tip") }.to_string());
            if resp.on_hover_text(tip.join("\n")).clicked() {
                let a = b.popup(PopupKind::Ai, b.at(r));
                b.acts.push(a);
            }
        }
        "bluetooth" => {
            let Some(on) = st.bluetooth else { return };
            let resp = b.button(ui, r, id);
            glyph::bluetooth(&p, r.center(), if on { fg } else { weak.gamma_multiply(0.6) }, on);
            let tip = if on { t!("bar-bluetooth-on-click-for-devices") } else { t!("bar-bluetooth-off-click-for-devices") };
            if resp.on_hover_text(tip).clicked() {
                let a = b.popup(PopupKind::Bluetooth, b.at(r));
                b.acts.push(a);
            }
        }
        "battery" => {
            let Some((pct, charging)) = st.battery else { return };
            let col = if pct <= 15 && !charging { rivet_look::theme::status(ui.ctx()).danger } else { fg };
            let resp = b.button(ui, r, id);
            let show = b.m.s.batt_show;
            // With no icon, the percent takes the accent while charging.
            let tcol = if show == Show::Text && charging { accent } else { col };
            level(&p, r, b.vert, show, BATT_ICON, &format!("{pct}%"), tcol, |c| glyph::battery(&p, c, BATT_ICON, pct, charging, col));
            let mut tip = match &st.power {
                Some(pw) if !crate::battery_pop::state(pw.charge).is_empty() => t!("bar-battery-state", percent = pct.to_string(), state = crate::weather::in_sentence(crate::battery_pop::state(pw.charge))),
                None if charging => t!("bar-battery-charging", percent = pct.to_string()),
                _ => t!("bar-battery", percent = pct.to_string()),
            };
            if let Some(pr) = &st.profile {
                tip.push_str(&format!(" · {}", crate::battery_pop::mode_name(pr)));
            }
            if resp.on_hover_text(t!("bar-battery-tip", tip = tip.as_str())).clicked() {
                let a = b.popup(PopupKind::Battery, b.at(r));
                b.acts.push(a);
            }
        }
        "dock" => {
            let popup = |kind: PopupKind, x: f32| b.popup(kind, x);
            let mut acts = Vec::new();
            crate::dock_ui::draw(ui, r, b.idx, b.m, &b.dock, accent, &popup, &mut acts);
            b.acts.append(&mut acts);
        }
        "tray" => {
            let tint = crate::tray_ui::tint(b.m.s.tray_color, fg, accent);
            let from = b.from;
            let attach = b.attach.then_some(b.idx);
            let idx = b.idx;
            let output = b.m.output.to_string();
            let popup = move |key: String, x: f32| {
                let mut p = Popup::at(PopupKind::TrayMenu { key, path: Vec::new() }, x, &output);
                p.from = Some(from);
                p.attach = attach;
                p.panel = Some(idx);
                Act::Open(p)
            };
            let mut acts = Vec::new();
            // On a sticker in Retro, on a frosted chip in Glass, in a thin sunken well in Aged Beige.
            if !b.vert {
                match b.kind {
                    Kind::Retro => {
                        chrome::tag(&p, r.shrink2(Vec2::new(0.0, 1.0)), &b.v);
                    }
                    Kind::Glass => chrome::chip(&p, r.shrink2(Vec2::new(0.0, 1.0)), &b.v),
                    Kind::Beige => chrome::tray_well(&p, r.shrink2(Vec2::new(0.0, 1.0)), &b.v),
                    Kind::Modern => {}
                }
            }
            crate::tray_ui::draw(ui, r, b.vert, b.idx, b.m, &b.tray, tint, accent, &popup, &mut acts);
            b.acts.append(&mut acts);
        }
        "notifications" => {
            let resp = b.button(ui, r, id);
            glyph::bell(&p, r.center(), fg, ex.dnd);
            let n = ex.notes.len();
            if n > 0 && !ex.dnd {
                // The tertiary when the shell uses it (and this panel has no highlight of its own).
                let own = b.m.s.look.highlight.is_some() || b.m.s.panels.get(b.idx).is_some_and(|c| c.look.highlight.is_some());
                p.circle_filled(r.center() + Vec2::new(6.0, -6.0), 3.5, if own { accent } else { b.roles.tone(style::Slot::Notify, b.m.s.color_use) });
            }
            let tip = if ex.dnd {
                t!("bar-do-not-disturb").to_string()
            } else if n == 0 {
                t!("bar-no-notifications").to_string()
            } else {
                t!("bar-notifications-count", count = n)
            };
            if resp.on_hover_text(tip).clicked() {
                let a = b.popup(PopupKind::Notifications, b.at(r));
                b.acts.push(a);
            }
        }
        "clipboard" => {
            let resp = b.button(ui, r, id);
            glyph::clipboard(&p, r.center(), fg);
            if resp.on_hover_text(t!("bar-clipboard-history")).clicked() {
                let a = b.popup(PopupKind::Clipboard { sel: None }, b.at(r));
                b.acts.push(a);
            }
        }
        "keyboard" => {
            let resp = b.button(ui, r, id);
            glyph::keyboard(&p, r.center(), fg);
            if resp.on_hover_text(t!("bar-on-screen-keyboard")).clicked() {
                b.acts.push(Act::Osk);
            }
        }
        // The source in use by its few characters; a click goes to the next, a right-click
        // to the one before.
        "input-source" => {
            let resp = b.button(ui, r, id);
            if let Some(input) = &b.m.status.input
                && let Some(now) = input.now()
            {
                p.text(r.center(), egui::Align2::CENTER_CENTER, &now.label, rivet_look::fonts::ui_font(12.5), fg);
                let resp = resp.on_hover_text(&now.name);
                let by = if resp.clicked() {
                    1
                } else if resp.secondary_clicked() {
                    -1
                } else {
                    0
                };
                if by != 0
                    && let Some(to) = input.step(by)
                {
                    b.acts.push(Act::InputSource(input.engine, to.id.clone()));
                }
            }
        }
        "softcore" => {
            let resp = b.button(ui, r, id);
            // How the workspace in view places its windows.
            let ws = b.m.status.workspaces.iter().find(|w| w.focused);
            let (tip, draw): (&str, fn(&egui::Painter, Pos2, Color32)) = match ws {
                Some(w) if w.floating == Some(true) => (t!("bar-floating-windows"), |p, c, col| glyph::floating(p, c, col, false)),
                Some(w) if w.vertical == Some(true) => (t!("bar-windows-in-rows"), glyph::rows),
                _ => (t!("bar-windows-in-columns"), glyph::columns),
            };
            draw(&p, r.center(), fg);
            if resp.on_hover_text(t!("bar-softcore-tip", tip = tip)).clicked() {
                let a = b.popup(PopupKind::Softcore { drag: None }, b.at(r));
                b.acts.push(a);
            }
        }
        "quick-settings" => {
            let resp = b.button(ui, r, id);
            glyph::quick(&p, r.center(), fg, b.m.s.quick_icon);
            if resp.on_hover_text(t!("bar-quick-settings")).clicked() {
                let a = b.control(b.at(r));
                b.acts.push(a);
            }
        }
        "user" => {
            let resp = b.button(ui, r, id);
            crate::user::draw(ui, r.center(), 22.0, &ex.user, accent);
            if resp.on_hover_text(t!("bar-user-tip", user = ex.user.as_str())).clicked() {
                let a = b.popup(PopupKind::power(None), b.at(r));
                b.acts.push(a);
            }
        }
        "wallpaper" => {
            let resp = b.button(ui, r, id);
            glyph::picture(&p, r.center(), fg);
            if resp.on_hover_text(t!("item-wallpaper")).clicked() {
                let a = b.popup(PopupKind::Wallpaper, b.at(r));
                b.acts.push(a);
            }
        }
        "power" => {
            let resp = b.button(ui, r, id);
            glyph::power(&p, r.center(), fg);
            if resp.on_hover_text(t!("bar-lock-suspend-restart-shut-down")).clicked() {
                let a = b.popup(PopupKind::power(None), b.at(r));
                b.acts.push(a);
            }
        }
        _ => {}
    }
}

/// The items that draw another way down a side panel (false: drawn as on any panel).
fn draw_down(ui: &mut egui::Ui, b: &mut Bar, id: &str, r: Rect) -> bool {
    let (fg, weak, accent) = (b.fg(), b.weak(), b.accent);
    let p = b.p.clone();
    let st = b.m.status;
    let c = r.center();
    match id {
        "window-title" => {
            // Running downward, read from the right.
            let g = one_line(&p, &st.window, ui_font(12.5), weak, r.height() - PAD * 2.0);
            let at = Pos2::new(c.x + g.size().y / 2.0, r.top() + PAD);
            p.add(egui::epaint::TextShape::new(at, g, weak).with_angle(std::f32::consts::FRAC_PI_2));
        }
        "clock" => {
            let now = now();
            let resp = b.button(ui, r, id);
            let lines = clock_lines(&crate::ui::clock_text(&now, &b.m.s.clock_format));
            let top = c.y - lines.len() as f32 * CLOCK_LINE / 2.0;
            for (k, line) in lines.iter().enumerate() {
                small(&p, Pos2::new(c.x, top + (k as f32 + 0.5) * CLOCK_LINE), line, 13.0, fg);
            }
            if resp.on_hover_text(rivet_i18n::fmt::date_long(&now)).clicked() {
                let a = b.popup(clock_opens(b.m.s), b.at(r));
                b.acts.push(a);
            }
        }
        "media" => {
            let Some(md) = shown_media(b).cloned() else { return true };
            let resp = b.button(ui, r, id);
            media_lead_draw(b, &p, Rect::from_center_size(c, Vec2::splat(media_lead(b))), &md, accent);
            media_clicks(ui, b, r, &resp, &md);
        }
        "system" => {
            let gauge = crate::ui::gauge(b.m.apps);
            let resp = if gauge.is_some() { b.button(ui, r, id) } else { ui.interact(r, egui::Id::unique(("panel", b.idx, id)), Sense::hover()) };
            glyph::chip(&p, Pos2::new(c.x, r.top() + 13.0), fg);
            small(&p, Pos2::new(c.x, r.bottom() - 9.0), &system_text(st, true), SMALL, fg);
            system_clicks(b, resp, gauge);
        }
        "ai" => {
            let parts = ai_parts(b);
            if parts.is_empty() {
                return false;
            }
            let resp = b.button(ui, r, id);
            let sc = rivet_look::theme::status(ui.ctx());
            let mut y = r.top();
            for part in &parts {
                let lr = Rect::from_center_size(Pos2::new(c.x, y + 13.0), Vec2::splat(AI_LOGO));
                crate::ai_pop::logo(ui, &p, part.id, lr, fg);
                if part.id == "claude" && b.m.extra.ai.claude_busy {
                    p.circle_filled(lr.right_top() + Vec2::new(0.5, 1.5), 2.5, accent);
                }
                let col = if part.used >= 90.0 {
                    sc.danger
                } else if part.used >= 75.0 {
                    sc.warning
                } else {
                    fg
                };
                small(&p, Pos2::new(c.x, y + STACK - 9.0), part.val.trim_end_matches('%'), SMALL, col);
                y += STACK + 4.0;
            }
            if resp.clicked() {
                let a = b.popup(PopupKind::Ai, b.at(r));
                b.acts.push(a);
            }
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::GroupSize;

    thread_local! {
        /// The time the clock shows in checks, so the panel is laid out the same at any hour.
        pub static NOW: std::cell::Cell<Option<chrono::DateTime<Local>>> = const { std::cell::Cell::new(None) };
        /// The items `layout` placed on the last frame drawn, and where.
        pub static PLACED: std::cell::RefCell<Vec<(String, Rect)>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    #[test]
    fn squeezes_then_leaves_out() {
        let mut z = vec![("a".to_string(), 30.0, false), ("title".to_string(), 300.0, true), ("b".to_string(), 30.0, false)];
        fit(&mut z, 200.0, true, GAP);
        assert_eq!(z.len(), 3);
        assert!((z[1].1 - (200.0 - 60.0 - 2.0 * GAP)).abs() < 0.01);
        fit(&mut z, 100.0, true, GAP);
        assert_eq!(z.iter().map(|i| i.0.as_str()).collect::<Vec<_>>(), ["a"]);
        let mut z = vec![("a".to_string(), 30.0, false), ("b".to_string(), 30.0, false)];
        fit(&mut z, 40.0, false, GAP);
        assert_eq!(z[0].0, "b");
    }

    #[test]
    fn center_moves_over_for_a_side_that_needs_the_room() {
        // Room for both sides beside it: in the middle.
        assert_eq!(center_at(1000.0, 100.0, 200.0, 100.0), 400.0);
        // A long left side (the workspaces item grew, say): the center moves right, just enough.
        let at = center_at(470.0, 280.0, 150.0, 0.0);
        assert_eq!(at, 280.0 + ZONE_GAP);
        assert!(at + 150.0 <= 470.0);
        // And left for a long right side.
        assert_eq!(center_at(470.0, 0.0, 150.0, 280.0), 470.0 - 150.0 - 280.0 - ZONE_GAP);
        // No room for everything: the sides are short alike (here, in the middle), and a side
        // alone gives up what's missing.
        assert_eq!(center_at(400.0, 300.0, 150.0, 300.0), 125.0);
        assert_eq!(center_at(400.0, 300.0, 150.0, 0.0), 250.0);
    }

    /// Where each of panel `idx`'s items was drawn, frame by frame, as the workspaces change.
    /// A screen's workspaces, all with windows.
    fn workspaces(ws: &[(&str, bool)]) -> Vec<crate::sys::Workspace> {
        ws.iter().map(|(key, active)| crate::sys::Workspace { key: key.to_string(), id: key.to_string(), label: key.to_string(), active: *active, busy: true, output: String::new(), focused: *active, floating: None, vertical: None }).collect()
    }

    /// Where each of panel `idx`'s items was drawn, in each state. A Fit panel is measured on one
    /// frame and drawn at that length from the next, as the shell does; each state is drawn until
    /// it asks for no new length (three frames at most).
    /// The time checks draw the clock at (Monday, December 8, 14:30), unless
    /// RIVET_SHELL_TEST_CLOCK=YYYY-MM-DD HH:MM says otherwise.
    fn clock_time() -> chrono::DateTime<Local> {
        let at = std::env::var("RIVET_SHELL_TEST_CLOCK").ok().and_then(|v| chrono::NaiveDateTime::parse_from_str(&v, "%Y-%m-%d %H:%M").ok()).unwrap_or_else(|| chrono::NaiveDate::from_ymd_opt(2026, 12, 8).unwrap().and_hms_opt(14, 30, 0).unwrap());
        at_time(at)
    }

    fn at_time(at: chrono::NaiveDateTime) -> chrono::DateTime<Local> {
        use chrono::TimeZone;
        Local.from_local_datetime(&at).earliest().unwrap()
    }

    fn drawn(s: &mut crate::config::Settings, idx: usize, states: &[crate::sys::Status], ids: &[&str]) -> Vec<Vec<Option<Rect>>> {
        drawn_at(clock_time(), s, idx, states, ids)
    }

    /// `drawn` with the clock at `time`.
    fn drawn_at(time: chrono::DateTime<Local>, s: &mut crate::config::Settings, idx: usize, states: &[crate::sys::Status], ids: &[&str]) -> Vec<Vec<Option<Rect>>> {
        use crate::ui::{Extra, Kit, Model};
        let full = Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 60.0));
        let extra = Extra { plugins: ["notes:1", "mail:898", "bookmarks:Links", "ftp:FTP"].iter().map(|p| p.split_once(':').unwrap()).map(|(id, text)| (id.to_string(), crate::plugins::Item { name: id.into(), text: text.into(), ..Default::default() })).collect(), ..Default::default() };
        // The clock at a fixed time: its width (and so the layout) changes through the day.
        NOW.with(|t| t.set(Some(time)));
        let ctx = egui::Context::default();
        let mut kit = Kit::new(false);
        let mut out = Vec::new();
        for (k, status) in states.iter().enumerate() {
            let mut settled = false;
            for step in 0..3 {
                let mut acts = Vec::new();
                PLACED.with(|p| p.borrow_mut().clear());
                let raw = egui::RawInput { screen_rect: Some(full), time: Some((k * 3 + step) as f64 * 0.05), ..Default::default() };
                let mut o = ctx.run_ui(raw, |ui| {
                    kit.begin(ui.ctx(), s);
                    let mut m = Model { s, status, extra: &extra, apps: &[], compositor: crate::sys::Compositor::Other, output: "", acts: &mut acts };
                    panel(ui, &mut m, &mut kit, idx);
                });
                o.textures_delta.clear();
                let fits: Vec<_> = acts.iter().filter_map(|a| if let crate::ui::Act::PanelFit(i, len, share) = *a { Some((i, len, share)) } else { None }).collect();
                if fits.is_empty() {
                    settled = true;
                    break;
                }
                for (i, len, share) in fits {
                    s.panels[i].fitted = Some((len, share));
                }
            }
            assert!(settled, "frame {k}: the Fit length never settles");
            out.push(PLACED.with(|p| ids.iter().map(|id| p.borrow().iter().find(|c| c.0 == *id).map(|c| c.1)).collect()));
        }
        out
    }

    /// Aaron's panel (2026-12-08): a quarter of the top, at its start, in a row with two others;
    /// Workspaces, then the Clock and Weather on the left, four plugins in the center, each in a
    /// group. Switching workspaces widens the Workspaces item, and the Clock's group used to be
    /// left out for it (the left side had only half of what the center left), in every style,
    /// fused or not. Now the center moves over and everything shows, clear of each other.
    #[test]
    fn a_side_that_grows_moves_the_center_over_instead_of_losing_items() {
        use crate::config::{Settings, WsStyle};
        use crate::panels::PanelCfg;
        let line = |left: &str, length: &str, fuse: bool| {
            format!("edge=top;floating=true;screen=;left={left};center=plugin:notes,plugin:mail,plugin:bookmarks,plugin:ftp;right=;length={length};along=start;fuse={fuse};group=clock+weather;group=plugin:notes+plugin:mail+plugin:bookmarks+plugin:ftp;group=workspaces")
        };
        let switching: Vec<_> = [&[("1", true)][..], &[("1", false), ("2", true)], &[("1", false), ("2", true), ("3", false)], &[("1", true)]].iter().map(|ws| crate::sys::Status { workspaces: workspaces(ws), ..Default::default() }).collect();
        // Clocks from narrow to wide: the day, the month and the digits all change its width,
        // up to Settings' widest format on its widest day (Wednesday, September 30).
        let at = |month, day, hour, minute| at_time(chrono::NaiveDate::from_ymd_opt(2026, month, day).unwrap().and_hms_opt(hour, minute, 0).unwrap());
        let times = [clock_time(), at(12, 13, 5, 16), at(9, 30, 23, 58)];
        for style in WsStyle::ALL {
            for fuse in [true, false] {
                for left in ["workspaces,clock,weather", "clock,weather,workspaces"] {
                    for length in ["25", "30", "fit"] {
                        let panels = vec![PanelCfg::parse("edge=top;floating=true;screen=;left=;center=window-title;right=;length=40;along=center"), PanelCfg::parse(&line(left, length, fuse)), PanelCfg::parse("edge=top;floating=true;screen=;left=;center=;right=power;length=25;along=end")];
                        for format in crate::config::CLOCK_PRESETS {
                            for time in times {
                                let mut s = Settings { panels: panels.clone(), ws_style: style, ws_hide_empty: true, ws_scroll: true, clock_format: format.into(), ..Settings::default() };
                                let case = format!("{style:?}, fuse {fuse}, {left}, length {length}, {}", crate::ui::clock_text(&time, format));
                                for (k, f) in drawn_at(time, &mut s, 1, &switching, &["workspaces", "clock", "weather", "plugin:notes", "plugin:ftp"]).iter().enumerate() {
                                    let bar = crate::panels::bar_rect(&s.panels, 1, Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 60.0)));
                                    assert!(f.iter().all(Option::is_some), "{case}, frame {k}: left out: {f:?}");
                                    let center = f[3].unwrap().left();
                                    assert!(f[..3].iter().flatten().all(|r| r.right() + GAP <= center + 0.5), "{case}, frame {k}: the left side runs into the center: {f:?}");
                                    assert!(f[4].unwrap().right() <= bar.right(), "{case}, frame {k}: past the panel's end: {f:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// A Fit panel grows with its App Menu item when an app takes the focus (its name and menus
    /// arrive after the panel was measured), shrinks back when none has it, and settles each time.
    #[test]
    fn a_fit_panel_refits_when_the_app_menu_grows() {
        use crate::panels::PanelCfg;
        let mut s = crate::config::Settings { panels: vec![PanelCfg::parse("edge=top;floating=true;screen=;left=launcher,app-menu,workspaces;center=clock;right=volume,power;length=fit;along=start")], ..Default::default() };
        let ws = workspaces(&[("1", true)]);
        let focus = |app: &str| crate::sys::Status { workspaces: ws.clone(), focus_app: app.into(), focus_ws: (!app.is_empty()).then(|| "1".to_string()), ..Default::default() };
        let states = [focus(""), focus("rivet-files"), focus("")];
        let f = drawn(&mut s, 0, &states, &["app-menu", "workspaces", "clock", "power"]);
        let width = |k: usize| f[k][0].unwrap_or_else(|| panic!("state {k}: no App Menu: {:?}", f[k])).width();
        assert!(width(1) > width(0) + 40.0, "the app's name made no room: {f:?}");
        assert_eq!(width(2), width(0));
        for (k, row) in f.iter().enumerate() {
            assert!(row.iter().all(Option::is_some), "state {k}: left out: {row:?}");
        }
    }

    fn items(ws: &[(&str, f32)]) -> Vec<(String, f32, bool)> {
        ws.iter().map(|(id, w)| (id.to_string(), *w, false)).collect()
    }

    /// Whatever the clock's width, the center moves over, then comes closer to the side, then
    /// the clock gives up its date, rather than leaving an item out. Widths as measured in
    /// STE-453, so no font is involved.
    #[test]
    fn a_wider_clock_keeps_every_item() {
        let (room, center) = (465.0, [("notes", 80.0), ("mail", 81.0)]);
        let cw = 80.0 + GAP + 81.0;
        let mut closest = ZONE_GAP;
        for clock in 110..=400 {
            let mut left = items(&[("workspaces", 80.0), ("clock", clock as f32), ("weather", 30.0)]);
            left[1].2 = true;
            let mut zones = [left, items(&center), Vec::new()];
            let from = arrange(&mut zones, "", 0.0, room, GAP);
            assert_eq!(zones[0].len(), 3, "clock {clock}: {zones:?}");
            let shown = zones[0][1].1;
            let lw = 80.0 + shown + 30.0 + 2.0 * GAP;
            let fits = 80.0 + clock as f32 + 30.0 + 2.0 * GAP + GAP + cw <= room;
            assert!(if fits { shown == clock as f32 } else { shown >= MIN_CLOCK && shown < clock as f32 }, "clock {clock}: shown {shown}");
            let between = from[1] - lw;
            assert!((GAP..).contains(&between), "clock {clock}: {between}");
            closest = between.min(closest);
            assert!(from[1] + cw <= room, "clock {clock}: past the end");
        }
        assert_eq!(closest, GAP);
    }

    #[test]
    fn center_stays_centered() {
        let width = |it: &[(String, f32, bool)]| it.iter().map(|i| i.1).sum::<f32>() + GAP * it.len().saturating_sub(1) as f32;
        // Uneven sides that fit beside it: the center zone is in the middle of the bar.
        for (l, r) in [(300.0, 20.0), (20.0, 300.0), (0.0, 400.0), (380.0, 0.0)] {
            let mut zones = [items(&[("l", l)]), items(&[("c1", 60.0), ("c2", 38.0)]), items(&[("r", r)])];
            zones.iter_mut().for_each(|z| z.retain(|i| i.1 > 0.0));
            let from = arrange(&mut zones, "", 100.0, 1000.0, GAP);
            let cw = width(&zones[1]);
            assert!((from[1] + cw / 2.0 - 600.0).abs() <= 0.5, "{l} {r}: {from:?}");
            assert_eq!(from[2] + width(&zones[2]), 1100.0);
        }
        // A side too long to fit beside the middle: the center moves over for it, and nothing is left out.
        let mut zones = [items(&[("a", 200.0), ("b", 200.0), ("c", 200.0)]), items(&[("c1", 100.0)]), items(&[("r", 30.0)])];
        let from = arrange(&mut zones, "", 0.0, 1000.0, GAP);
        assert_eq!(zones[0].len(), 3);
        assert!(from[1] > 450.0 && from[0] + width(&zones[0]) + ZONE_GAP <= from[1] && from[1] + 100.0 + ZONE_GAP <= from[2]);
    }

    /// Where an item's middle is, along the panel, in a zone that starts at `from`.
    fn middle_of(zone: &[(String, f32, bool)], from: f32, id: &str) -> f32 {
        from + anchor_lead(zone, id, GAP).unwrap()
    }

    #[test]
    fn an_anchor_stays_in_the_middle_with_uneven_sides() {
        // Two items before the clock and none after it: the clock is in the middle, not the zone.
        for (l, r) in [(0.0, 0.0), (300.0, 20.0), (20.0, 300.0), (0.0, 400.0)] {
            let mut zones = [items(&[("l", l)]), items(&[("weather", 70.0), ("notes", 44.0), ("clock", 81.0)]), items(&[("r", r)])];
            zones.iter_mut().for_each(|z| z.retain(|i| i.1 > 0.0));
            let from = arrange(&mut zones, "clock", 100.0, 1000.0, GAP);
            assert!((middle_of(&zones[1], from[1], "clock") - 600.0).abs() <= 0.5, "{l} {r}: {from:?}");
        }
        // A neighbor added or grown moves the others, never the clock.
        let mut at = Vec::new();
        for center in [&[("clock", 81.0)][..], &[("notes", 44.0), ("clock", 81.0)], &[("notes", 120.0), ("clock", 81.0)], &[("notes", 120.0), ("clock", 81.0), ("weather", 70.0)]] {
            let mut zones = [items(&[("l", 200.0)]), items(center), items(&[("r", 200.0)])];
            let from = arrange(&mut zones, "clock", 0.0, 1000.0, GAP);
            at.push(middle_of(&zones[1], from[1], "clock"));
        }
        assert!(at.iter().all(|x| (x - 500.0).abs() <= 0.5), "{at:?}");
        // No anchor, or one that isn't shown: the zone as a whole in the middle, as before.
        for anchor in ["", "battery"] {
            let mut zones = [Vec::new(), items(&[("weather", 70.0), ("notes", 44.0), ("clock", 81.0)]), Vec::new()];
            let from = arrange(&mut zones, anchor, 0.0, 1000.0, GAP);
            assert_eq!(from[1], center_at(1000.0, 0.0, 70.0 + 44.0 + 81.0 + 2.0 * GAP, 0.0).round());
        }
        // A side that would run into the long half: the center moves over as it always did, and
        // nothing overlaps.
        let mut zones = [items(&[("a", 300.0)]), items(&[("weather", 150.0), ("notes", 100.0), ("clock", 80.0)]), items(&[("r", 30.0)])];
        let from = arrange(&mut zones, "clock", 0.0, 1000.0, GAP);
        assert_eq!(zones.iter().map(Vec::len).sum::<usize>(), 5);
        assert!(from[0] + 300.0 + ZONE_GAP <= from[1] + 0.5, "{from:?}");
        assert!(middle_of(&zones[1], from[1], "clock") > 500.0);
        let end = from[1] + 150.0 + 100.0 + 80.0 + 2.0 * GAP;
        assert!(end + ZONE_GAP <= from[2] + 0.5, "{from:?}");
        // The point the center is put at, before rounding: the anchor's middle in the middle.
        assert_eq!(center_on(1000.0, 0.0, 200.0, 0.0, 150.0), 350.0);
        assert_eq!(center_on(1000.0, 0.0, 200.0, 0.0, 100.0), center_at(1000.0, 0.0, 200.0, 0.0));
    }

    /// As islands, across or down the panel: the clock's island is laid out around the clock,
    /// long on the side with its neighbors, and the clock stays in the panel's middle.
    #[test]
    fn an_anchored_island_is_uneven_around_its_anchor() {
        let ctx = egui::Context::default();
        for line in ["edge=top;islands=true", "edge=left;islands=true", "edge=top;islands=true;group=weather+notes+clock/bg:primary", "edge=left;islands=true;group=weather+notes+clock/bg:primary"] {
            let vert = line.starts_with("edge=left");
            let cfg = PanelCfg::parse(&format!("{line};center=weather,notes,clock;anchor=clock"));
            assert_eq!(cfg.anchor, "clock");
            let gap = cfg.spacing();
            let center = grouped(&ctx, 0, &cfg, items(&[("weather", 70.0), ("notes", 44.0), ("clock", 81.0)]), gap);
            let mut zones = [Vec::new(), center, Vec::new()];
            let from = arrange(&mut zones, &cfg.anchor, 0.0, 1200.0, gap);
            let th = (cfg.bar() - 8.0).max(12.0);
            let cell = move |at: f32, len: f32| if vert { Rect::from_min_size(Pos2::new(20.0 - th / 2.0, at), Vec2::new(th, len)) } else { Rect::from_min_size(Pos2::new(at, 20.0 - th / 2.0), Vec2::new(len, th)) };
            let cells = place(&cfg, &zones[1], from[1], gap, th, vert, &cell);
            let along = |r: Rect| if vert { (r.top(), r.bottom()) } else { (r.left(), r.right()) };
            let (lo, hi) = along(cells.iter().find(|c| c.0 == "clock").unwrap().1);
            assert!(((lo + hi) / 2.0 - 600.0).abs() <= 0.5, "{line}: the clock at {lo}..{hi}");
            let isles = islands(&cfg, &cells, 20.0, vert, gap + ISLAND_IN);
            assert_eq!(isles.len(), 1, "{line}: {isles:?}");
            let (a, b) = along(isles[0]);
            // Its end just past the clock; its start out past the two items before it.
            assert!(a < lo && hi < b && (b - 600.0) < (600.0 - a) - 100.0, "{line}: island {a}..{b}, clock {lo}..{hi}");
        }
    }

    /// A whole panel, drawn: the anchored clock is in the bar's middle, on a full-width bar and
    /// a Fit one, as islands and not.
    #[test]
    fn an_anchored_panel_draws_its_anchor_in_the_middle() {
        use crate::panels::PanelCfg;
        for line in ["edge=top;floating=true", "edge=top;islands=true", "edge=top;floating=true;length=fit;along=center", "edge=top;islands=true;length=fit;along=start"] {
            let cfg = PanelCfg::parse(&format!("{line};left=launcher;center=plugin:notes,plugin:mail,clock;right=power;anchor=clock"));
            let mut s = crate::config::Settings { panels: vec![cfg], ..Default::default() };
            let f = drawn(&mut s, 0, &[crate::sys::Status::default()], &["launcher", "plugin:notes", "plugin:mail", "clock", "power"]);
            let bar = crate::panels::bar_rect(&s.panels, 0, Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 60.0)));
            assert!(f[0].iter().all(Option::is_some), "{line}: left out: {f:?}");
            let clock = f[0][3].unwrap();
            assert!((clock.center().x - bar.center().x).abs() <= 1.0, "{line}: clock {clock:?}, bar {bar:?}");
            // In order, clear of each other.
            let r: Vec<_> = f[0].iter().flatten().collect();
            assert!(r.windows(2).all(|w| w[0].right() <= w[1].left()), "{line}: {r:?}");
        }
    }

    /// A top panel's cells for these zones' items, as `layout` places them, with the bar's middle at y 20.
    fn laid<'z>(cfg: &PanelCfg, zone: &'z [(String, f32, bool)]) -> Vec<(&'z str, Rect, Option<usize>)> {
        let th = (cfg.bar() - 8.0).max(12.0);
        let cell = move |at: f32, len: f32| Rect::from_min_size(Pos2::new(at, 20.0 - th / 2.0), Vec2::new(len, th));
        place(cfg, zone, 0.0, cfg.spacing(), th, false, &cell)
    }

    #[test]
    fn islands_and_their_gaps() {
        let ctx = egui::Context::default();
        let mut cfg = PanelCfg::parse("edge=top;islands=true;left=launcher,notes,mail,clock,volume,network;group=notes+mail/bg:none;group=volume+network/bg:primary");
        let zone = grouped(&ctx, 0, &cfg, items(&[("launcher", 30.0), ("notes", 30.0), ("mail", 30.0), ("clock", 80.0), ("volume", 30.0), ("network", 30.0)]), cfg.spacing());
        let reach = cfg.spacing() + ISLAND_IN;
        let isles = islands(&cfg, &laid(&cfg, &zone), 20.0, false, reach);
        // The launcher, the first group, the clock, the second group: four pills, the bar's
        // thickness, ISLAND_GAP apart, the first at the zone's start.
        assert_eq!(isles.len(), 4);
        assert_eq!(isles[0].left(), 0.0);
        for w in isles.windows(2) {
            assert!((w[1].left() - w[0].right() - ISLAND_GAP).abs() < 0.01, "{isles:?}");
        }
        assert!(isles.iter().all(|r| r.height() == cfg.bar() && r.center().y == 20.0));
        // Only the islands take the pointer, out to the screen's edge; between them it goes through.
        let full = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, cfg.height()));
        let input = crate::panels::island_input(full, &isles, false);
        assert!(input.iter().all(|r| r.top() == 0.0 && r.bottom() == full.bottom()));
        let between = Pos2::new((isles[0].right() + isles[1].left()) / 2.0, 20.0);
        assert!(!input.iter().any(|r| r.contains(between)) && input[0].contains(Pos2::new(5.0, 1.0)));
        // Two groups side by side fuse into one island when the panel fuses them.
        cfg.zones[0] = vec!["notes".into(), "mail".into(), "volume".into(), "network".into()];
        cfg.fuse = true;
        let zone = grouped(&ctx, 0, &cfg, items(&[("notes", 30.0), ("mail", 30.0), ("volume", 30.0), ("network", 30.0)]), cfg.spacing());
        assert!(!zone.iter().any(|i| i.0 == ISLAND_SEP));
        assert_eq!(islands(&cfg, &laid(&cfg, &zone), 20.0, false, reach).len(), 1);
        cfg.fuse = false;
        let zone = grouped(&ctx, 0, &cfg, items(&[("notes", 30.0), ("mail", 30.0), ("volume", 30.0), ("network", 30.0)]), cfg.spacing());
        assert_eq!(islands(&cfg, &laid(&cfg, &zone), 20.0, false, reach).len(), 2);
    }

    /// A spacer outside a group is room between shapes: fused groups end at it, and as islands
    /// it makes no pill of its own.
    #[test]
    fn spacers_split_fused_groups() {
        let ctx = egui::Context::default();
        let line = "edge=top;islands=true;fuse=true;left=notes,mail,spacer:12,volume,network,clock,spacer:20;group=notes+mail/bg:primary;group=volume+network/bg:secondary";
        let cfg = PanelCfg::parse(line);
        let list = items(&[("notes", 30.0), ("mail", 30.0), ("spacer:12", 12.0), ("volume", 30.0), ("network", 30.0), ("clock", 80.0), ("spacer:20", 20.0)]);
        let zone = grouped(&ctx, 0, &cfg, list.clone(), cfg.spacing());
        // No island room around the spacer: it is the room.
        let at = zone.iter().position(|i| i.0 == "spacer:12").unwrap();
        assert!(zone[at - 1].0 == GROUP_PAD && zone[at + 1].0 == GROUP_PAD, "{zone:?}");
        assert!(zone[at - 2].0 != ISLAND_SEP && zone[at + 2].0 != ISLAND_SEP);
        let cells = laid(&cfg, &zone);
        let isles = islands(&cfg, &cells, 20.0, false, cfg.spacing() + ISLAND_IN);
        // The first group, the second, the clock; nothing for either spacer.
        assert_eq!(isles.len(), 3, "{isles:?}");
        let sp = cells.iter().find(|c| c.0 == "spacer:12").unwrap().1;
        assert!(isles.iter().all(|r| !r.intersects(sp.shrink(1.0))));
        // Without the spacer the two groups fuse into one island again.
        let cfg2 = PanelCfg::parse(&line.replace("spacer:12,", ""));
        let zone2 = grouped(&ctx, 0, &cfg2, list.into_iter().filter(|i| i.0 != "spacer:12").collect(), cfg2.spacing());
        assert_eq!(islands(&cfg2, &laid(&cfg2, &zone2), 20.0, false, cfg2.spacing() + ISLAND_IN).len(), 2);
        // A spacer inside a group stays room inside it.
        let cfg3 = PanelCfg::parse("edge=top;left=notes,spacer:12,mail;group=notes+spacer:12+mail/bg:primary");
        assert!(!lone_spacer(&cfg3, "spacer:12") && lone_spacer(&cfg, "spacer:12"));
    }

    /// A group with a Min width keeps it while its items change, its items in the middle.
    #[test]
    fn group_min_width_holds() {
        let ctx = egui::Context::default();
        for line in ["edge=top;islands=true", "edge=top", "edge=top;floating=true"] {
            for bg in ["primary", "none"] {
                let cfg = PanelCfg::parse(&format!("{line};center=app-menu;group=app-menu/bg:{bg}/min:300"));
                let mut lengths = Vec::new();
                let mut starts = Vec::new();
                for w in [60.0, 141.0, 220.0, 61.0] {
                    let zone = grouped(&ctx, 0, &cfg, items(&[("app-menu", w)]), cfg.spacing());
                    let total: f32 = zone.iter().map(|i| i.1).sum::<f32>() + cfg.spacing() * (zone.len() - 1) as f32;
                    lengths.push(total);
                    let cells = laid(&cfg, &zone);
                    let item = cells.iter().find(|c| c.0 == "app-menu").unwrap().1;
                    assert!((item.center().x - total / 2.0).abs() <= 1.0, "{line} {bg} {w}: {item:?} in {total}");
                    if cfg.islands {
                        let isle = islands(&cfg, &cells, 20.0, false, cfg.spacing() + ISLAND_IN)[0];
                        assert!((isle.width() - 300.0).abs() < 1.0, "{isle:?}");
                        starts.push(isle.left());
                    }
                }
                // The same room, and the pill in the same place, for odd widths too.
                assert!(lengths.windows(2).all(|l| l[0] == l[1]) && lengths[0] >= 300.0, "{line} {bg}: {lengths:?}");
                assert!(starts.windows(2).all(|s| s[0] == s[1]), "{line} {bg}: {starts:?}");
                // Past it, the group grows as its items need.
                let zone = grouped(&ctx, 0, &cfg, items(&[("app-menu", 400.0)]), cfg.spacing());
                assert!(zone.iter().filter(|i| i.0 == GROUP_PAD).all(|i| i.1 <= ISLAND_IN), "{zone:?}");
            }
        }
    }

    /// A group's items sit at its start, in its middle or at its end in the room its Min width
    /// keeps, with its usual padding at that end; the group keeps its length and place.
    #[test]
    fn group_min_width_aligns() {
        use crate::panels::GroupAlign;
        let ctx = egui::Context::default();
        for line in ["edge=top;islands=true", "edge=top;islands=true;fuse=true", "edge=top", "edge=top;floating=true", "edge=left;islands=true", "edge=left"] {
            let vert = line.starts_with("edge=left");
            for bg in ["primary", "none"] {
                let mut placed = Vec::new();
                for align in GroupAlign::ALL {
                    let cfg = PanelCfg::parse(&format!("{line};center=workspaces,app-menu;group=workspaces/bg:{bg};group=app-menu/bg:{bg}/min:300/align:{}", align.name()));
                    let mut lengths = Vec::new();
                    let mut pills = Vec::new();
                    for w in [60.0, 141.0, 220.0] {
                        let zone = grouped(&ctx, 0, &cfg, items(&[("workspaces", 50.0), ("app-menu", w)]), cfg.spacing());
                        let total: f32 = zone.iter().map(|i| i.1).sum::<f32>() + cfg.spacing() * (zone.len() - 1) as f32;
                        lengths.push(total);
                        let cells = if vert {
                            let th = (cfg.bar() - 8.0).max(12.0);
                            let cell = move |at: f32, len: f32| Rect::from_min_size(Pos2::new(20.0 - th / 2.0, at), Vec2::new(th, len));
                            place(&cfg, &zone, 0.0, cfg.spacing(), th, true, &cell)
                        } else {
                            laid(&cfg, &zone)
                        };
                        let along = |r: Rect| if vert { (r.top(), r.bottom()) } else { (r.left(), r.right()) };
                        let (lo, hi) = along(cells.iter().find(|c| c.0 == "app-menu").unwrap().1);
                        let at = zone.iter().position(|i| i.0 == "app-menu").unwrap();
                        let (pad_lo, pad_hi) = (zone[at - 1].1, zone[at + 1].1);
                        let base = if bg == "primary" || cfg.islands { if cfg.islands { ISLAND_IN } else { GROUP_IN } } else { 0.0 };
                        let more = (300.0 - (w + 2.0 * group_reach(&cfg, &cfg.groups[1], cfg.spacing()))).ceil();
                        match align {
                            GroupAlign::Start => assert_eq!((pad_lo, pad_hi), (base, base + more), "{line} {bg} {w}"),
                            GroupAlign::End => assert_eq!((pad_lo, pad_hi), (base + more, base), "{line} {bg} {w}"),
                            GroupAlign::Center => assert!((pad_lo - pad_hi).abs() <= 1.0, "{line} {bg} {w}"),
                        }
                        placed.push((align, lo, hi));
                        let pill = if cfg.islands {
                            Some(*islands(&cfg, &cells, 20.0, vert, cfg.spacing() + ISLAND_IN).last().unwrap())
                        } else if bg == "primary" {
                            let r = Rect::from_min_max(Pos2::new(lo, 0.0), Pos2::new(hi, 1.0));
                            let r = r.expand2(Vec2::new(GROUP_IN, 0.0));
                            let b = at_least(r, 300.0, align, false);
                            Some(if vert { Rect::from_min_max(Pos2::new(0.0, b.left()), Pos2::new(1.0, b.right())) } else { b })
                        } else {
                            None
                        };
                        if let Some(p) = pill {
                            let (a, b) = along(p);
                            // It covers its items, and its padding is at the aligned end.
                            assert!(a <= lo && hi <= b, "{line} {bg} {align:?} {w}: {p:?}");
                            match align {
                                GroupAlign::Start if !(cfg.islands && cfg.fuse) => assert_eq!(lo - a, if cfg.islands { cfg.spacing() + ISLAND_IN } else { GROUP_IN }),
                                GroupAlign::End => assert_eq!(b - hi, if cfg.islands { cfg.spacing() + ISLAND_IN } else { GROUP_IN }),
                                _ => {}
                            }
                            pills.push((a, b));
                        }
                    }
                    // The same room and the same pill whatever its items' widths, as in the middle.
                    assert!(lengths.windows(2).all(|l| l[0] == l[1]), "{line} {bg} {align:?}: {lengths:?}");
                    assert!(pills.windows(2).all(|p| p[0] == p[1]), "{line} {bg} {align:?}: {pills:?}");
                    if cfg.islands && !cfg.fuse {
                        assert!(pills.iter().all(|p| (p.1 - p.0 - 300.0).abs() < 1.0), "{pills:?}");
                    }
                }
                // Start keeps the items' leading edge still; End their trailing edge.
                let edge = |a: GroupAlign, f: fn(&(GroupAlign, f32, f32)) -> f32| placed.iter().filter(|p| p.0 == a).map(f).collect::<Vec<_>>();
                assert!(edge(GroupAlign::Start, |p| p.1).windows(2).all(|x| x[0] == x[1]), "{line} {bg}: {placed:?}");
                assert!(edge(GroupAlign::End, |p| p.2).windows(2).all(|x| x[0] == x[1]), "{line} {bg}: {placed:?}");
                let first = |a: GroupAlign| placed.iter().find(|p| p.0 == a).unwrap().1;
                assert!(first(GroupAlign::Start) < first(GroupAlign::Center) && first(GroupAlign::Center) < first(GroupAlign::End), "{line} {bg}: {placed:?}");
            }
        }
    }

    #[test]
    fn compact_group() {
        let ctx = egui::Context::default();
        for line in ["edge=top;islands=true", "edge=top"] {
            let cfg = PanelCfg::parse(&format!("{line};left=launcher,notes,mail;group=notes+mail/bg:auto/size:compact"));
            let zone = grouped(&ctx, 0, &cfg, items(&[("launcher", 30.0), ("notes", 40.0), ("mail", 40.0)]), cfg.spacing());
            // Its items are narrower, by its scale.
            let w = |id: &str| zone.iter().find(|i| i.0 == id).unwrap().1;
            assert_eq!(w("launcher"), 30.0);
            assert_eq!(w("notes"), (40.0 * GroupSize::Compact.scale()).ceil());
            let cells = laid(&cfg, &zone);
            let (launcher, notes) = (cells[0].1, cells[1].1);
            // Shorter, on the same middle line as the rest.
            assert!(notes.height() < launcher.height() && notes.center().y == launcher.center().y);
            assert_eq!(cfg.pill(cfg.groups.first()), (cfg.bar() * 0.7).round());
            if cfg.islands {
                let isles = islands(&cfg, &cells, 20.0, false, cfg.spacing() + ISLAND_IN);
                assert_eq!(isles[1].height(), 25.0);
                assert_eq!(isles[0].height(), 36.0);
                assert_eq!(isles[1].center().y, isles[0].center().y);
            }
        }
    }
}
