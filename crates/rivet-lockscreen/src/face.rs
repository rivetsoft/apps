//! The screen's face: the time and date, who it is, the password field, what the password
//! check said, and suspend, restart and shut down, with what else the person chose to show.
//! Drawn over the wallpaper, the same on every screen, by the lock screen and the login screen
//! alike, in one of two styles: Modern (see `modern`), the look of Rivet's apps, or Retro, the
//! website's sticker look (see `ink`). Every corner comes from the person's corner radius.

use rivet_look::a11y::{Access, Role};
use std::time::Duration;

use chrono::{DateTime, Datelike, Local};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Vec2};

use crate::look::Layout;
use rivet_i18n::t;
use rivet_look::ink::{self, Sticker};

/// The day as the screen writes it under the time: "Wednesday, December 23".
pub(crate) fn long_date(now: &DateTime<Local>) -> String {
    t!("weekday-month-day", weekday = rivet_i18n::fmt::weekday_name(now.weekday().number_from_monday(), true), month = rivet_i18n::fmt::month_name(now.month(), true), day = now.day().to_string())
}

/// The login screen's hint while there's more than one account and nothing is typed.
pub fn another() -> &'static str {
    t!("press-up-or-down")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockAct {
    Suspend,
    Restart,
    ShutDown,
    /// What's playing: back, play or pause, next.
    Previous,
    PlayPause,
    Next,
    /// The login screen's next desktop.
    NextSession,
}

impl LockAct {
    pub(crate) fn label(self) -> &'static str {
        match self {
            LockAct::Suspend => t!("act-suspend"),
            LockAct::Restart => t!("act-restart"),
            LockAct::ShutDown => t!("act-shut-down"),
            LockAct::Previous => t!("act-previous"),
            LockAct::PlayPause => t!("act-play-or-pause"),
            LockAct::Next => t!("act-next"),
            LockAct::NextSession => t!("act-change-desktop"),
        }
    }

    /// What systemctl is asked to do, for the power buttons.
    pub fn systemctl(self) -> Option<&'static str> {
        match self {
            LockAct::Suspend => Some("suspend"),
            LockAct::Restart => Some("reboot"),
            LockAct::ShutDown => Some("poweroff"),
            _ => None,
        }
    }

    /// What playerctl is asked to do, for the player's buttons.
    pub fn playerctl(self) -> Option<&'static str> {
        match self {
            LockAct::Previous => Some("previous"),
            LockAct::PlayPause => Some("play-pause"),
            LockAct::Next => Some("next"),
            _ => None,
        }
    }
}

/// A track playing: its title, who it's by, and whether it's playing or paused.
pub struct Track<'a> {
    pub title: &'a str,
    pub artist: &'a str,
    pub playing: bool,
}

/// What the face shows.
pub struct View<'a> {
    /// The person's name.
    pub name: &'a str,
    /// Their picture (square), else their initial.
    pub avatar: Option<&'a egui::TextureHandle>,
    /// Characters typed so far (shown as dots).
    pub typed: usize,
    pub caps_lock: bool,
    /// Checking the password.
    pub busy: bool,
    /// A message under the field: (text, is it a problem).
    pub message: Option<(&'a str, bool)>,
    /// How long ago a wrong password was turned away (the field shakes for a moment).
    pub since_error: Option<Duration>,
    /// Suspend, restart and shut down.
    pub power: bool,
    /// A power button clicked once, waiting for the second click.
    pub confirm: Option<LockAct>,
    /// The wallpaper's colors: the accent, then the two that go with it.
    pub accent: Color32,
    pub second: Color32,
    pub third: Color32,
    pub clock_format: &'a str,
    pub now: DateTime<Local>,
    pub layout: Layout,
    /// The person's corner radius; every corner on the screen is cut from it.
    pub radius: f32,
    /// The date under the time.
    pub date: bool,
    /// Their picture and name.
    pub user: bool,
    /// The screen is locked (not the login screen), and says so under the name.
    pub locked: bool,
    /// How much the wallpaper is darkened, 0 to 1.
    pub dim: f32,
    /// The person's own line ("Back at 2").
    pub note: Option<&'a str>,
    /// Battery charge in percent, when there's a battery and it's shown.
    pub battery: Option<u8>,
    /// What's playing, when it's shown.
    pub track: Option<Track<'a>>,
    /// The desktop that starts, on a login screen with more than one to choose from.
    pub session: Option<&'a str>,
    /// Glass's adjustments when the screen is drawn in Glass, and whether the wallpaper under
    /// its cards is blurred.
    pub glass: Option<(rivet_look::glass::Glass, bool)>,
}

/// The colors and sizes every part of the face is drawn with.
pub(crate) struct Kit {
    pub(crate) p: egui::Painter,
    pub(crate) full: Rect,
    /// Points per point of a 1920 by 1080 screen.
    pub(crate) k: f32,
    pub(crate) dark: bool,
    pub(crate) ink: Color32,
    pub(crate) shadow: Color32,
    pub(crate) surface: Color32,
    pub(crate) well: Color32,
    pub(crate) text: Color32,
    pub(crate) weak: Color32,
    pub(crate) bad: Color32,
    /// Corners: cards, then controls inside them, then tags.
    pub(crate) r_card: f32,
    pub(crate) r_ctl: f32,
    pub(crate) r_tag: f32,
    pub(crate) glass: Option<(rivet_look::glass::Glass, bool)>,
}

impl Kit {
    fn card(&self, fill: Color32, tilt: f32, lift: f32, radius: f32) -> Sticker {
        Sticker { fill, ink: self.ink, shadow: self.shadow, radius, tilt, lift: lift * self.k, line: (2.5 * self.k).max(2.0) }
    }

    /// A tag: a line of text on a tilted sticker centered on `c`; its size comes back.
    fn tag(&self, c: Pos2, text: &str, fill: Color32, tilt: f32, size: f32) -> Vec2 {
        let font = ink::mono(size * self.k);
        let t = ink::measure(&self.p, text, font.clone());
        let r = Rect::from_center_size(c, t + Vec2::new(26.0, 12.0) * self.k);
        ink::sticker(&self.p, r, &self.card(fill, tilt, 4.0, self.r_tag));
        ink::text(&self.p, c, text, font, rivet_look::theme::on(fill), tilt, 0.0);
        r.size()
    }
}

/// `text` as it fits in `room` points in `font`: whole, else cut short with an ellipsis. Names,
/// tracks and notes come from outside, so any of them can be longer than the place they go.
pub(crate) fn fit(p: &egui::Painter, text: &str, font: &egui::FontId, room: f32) -> String {
    if ink::measure(p, text, font.clone()).x <= room {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let cut = |n: usize| format!("{}…", chars[..n].iter().collect::<String>().trim_end());
    let (mut lo, mut hi) = (0, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if ink::measure(p, &cut(mid), font.clone()).x <= room { lo = mid } else { hi = mid - 1 }
    }
    cut(lo)
}

/// Draw the face over whatever is already there; what was clicked comes back.
pub fn draw(ui: &mut egui::Ui, v: &View) -> Vec<LockAct> {
    let full = ui.max_rect();
    let vis = ui.visuals().clone();
    let dark = vis.dark_mode;
    let r = if rivet_look::theme::square() { 0.0 } else { v.radius.max(0.0) };
    let kit = Kit {
        p: ui.painter().clone(),
        full,
        k: (full.width() / 1920.0).min(full.height() / 1080.0).clamp(0.55, 1.6),
        dark,
        ink: if dark { Color32::from_rgb(0x0b, 0x06, 0x09) } else { ink::INK },
        shadow: if dark { Color32::BLACK } else { ink::INK },
        surface: vis.panel_fill,
        well: vis.extreme_bg_color,
        text: vis.text_color(),
        weak: vis.weak_text_color(),
        bad: rivet_look::theme::status(ui.ctx()).danger,
        r_card: r,
        r_ctl: r * 0.6,
        r_tag: r * 0.35,
        // High contrast draws Glass as solid Modern.
        glass: v.glass.filter(|_| !rivet_look::a11y::high_contrast()),
    };
    // The wallpaper darkened as much as asked, so what's on it reads.
    kit.p.rect_filled(full, 0.0, Color32::from_black_alpha((v.dim.clamp(0.0, 1.0) * 255.0) as u8));
    let mut acts = Vec::new();
    match v.layout {
        Layout::Widgets => crate::modern::widgets_face(ui, &kit, v, &mut acts),
        Layout::Sidebar => crate::modern::sidebar_face(ui, &kit, v, &mut acts),
        Layout::Sticker => sticker_face(ui, &kit, v, &mut acts),
        Layout::Poster => poster_face(ui, &kit, v, &mut acts),
        Layout::Desk => desk_face(ui, &kit, v, &mut acts),
    }
    acts
}

/// Everything in the middle: the time on a big tilted sticker, the date on a tag across its
/// corner, and a card with who it is and the password field.
fn sticker_face(ui: &mut egui::Ui, kit: &Kit, v: &View, acts: &mut Vec<LockAct>) {
    let (p, full, k) = (&kit.p, kit.full, kit.k);
    let cx = full.center().x;
    let time = v.now.format(time_part(v.clock_format)).to_string();
    let font = ink::heavy(176.0 * k);
    let ts = ink::measure(p, &time, font.clone());
    let clock = Rect::from_center_size(Pos2::new(cx, full.top() + full.height() * 0.28), Vec2::new(ts.x + 80.0 * k, ts.y + 12.0 * k));
    ink::sticker(p, clock, &kit.card(v.accent, -2.5, 12.0, kit.r_card));
    ink::text(p, clock.center(), &time, font, rivet_look::theme::on(v.accent), -2.5, 1.4 * k);
    if v.date {
        let date = long_date(&v.now).to_uppercase();
        let dw = ink::measure(p, &date, ink::mono(20.0 * k)).x;
        kit.tag(Pos2::new(clock.right() - dw / 2.0 + 10.0 * k, clock.bottom() + 8.0 * k), &date, v.third, 3.0, 20.0);
    }

    // Who, and the field.
    let w = (460.0 * k).max(340.0);
    let pad = 26.0 * k;
    let av = 68.0 * k;
    let fh = (54.0 * k).max(42.0);
    let top = if v.user { av + 20.0 * k } else { 0.0 };
    let h = pad + top + fh + 40.0 * k;
    let card = Rect::from_center_size(Pos2::new(cx, full.top() + full.height() * 0.66), Vec2::new(w, h));
    ink::sticker(p, card, &kit.card(kit.surface, 0.0, 10.0, kit.r_card));
    if v.user {
        let ar = Rect::from_min_size(card.min + Vec2::splat(pad), Vec2::splat(av));
        who(kit, v, ar, kit.r_ctl);
        let name = fit(p, v.name, &ink::heavy(30.0 * k), card.right() - pad - ar.right() - 18.0 * k);
        p.text(Pos2::new(ar.right() + 18.0 * k, ar.center().y - 2.0 * k), egui::Align2::LEFT_BOTTOM, name, ink::heavy(30.0 * k), kit.text);
        if v.locked {
            p.text(Pos2::new(ar.right() + 18.0 * k, ar.center().y + 4.0 * k), egui::Align2::LEFT_TOP, t!("locked"), ink::mono(15.0 * k), kit.weak);
        }
    }
    let field = Rect::from_min_size(Pos2::new(card.left() + pad, card.top() + pad + top), Vec2::new(w - 2.0 * pad, fh));
    password(ui, kit, v, field, acts);
    under_field(kit, v, Pos2::new(cx, field.bottom() + 20.0 * k), w - pad, false);
    if let Some(n) = v.note {
        let n = fit(p, n, &ink::mono(17.0 * k), w - 2.0 * pad);
        let nw = ink::measure(p, &n, ink::mono(17.0 * k)).x;
        kit.tag(Pos2::new(card.left() + (nw / 2.0 + 13.0 * k).max(70.0 * k), card.top() - 4.0 * k), &n, v.second, -4.0, 17.0);
    }
    status(kit, v, Pos2::new(full.right() - 36.0 * k, full.top() + 36.0 * k));
    if let Some(t) = &v.track {
        track(ui, kit, v, t, Rect::from_min_size(Pos2::new(full.left() + 36.0 * k, full.bottom() - 36.0 * k - 92.0 * k), Vec2::new(360.0 * k, 92.0 * k)), 1.5, acts);
    }
    if v.power {
        power(ui, kit, v, Pos2::new(full.right() - 36.0 * k, full.bottom() - 36.0 * k), acts, true);
    }
}

/// A tall card down the left like a poster: the hours over the minutes in big type, and who it
/// is with the field at its foot. The wallpaper stays clear on the right.
fn poster_face(ui: &mut egui::Ui, kit: &Kit, v: &View, acts: &mut Vec<LockAct>) {
    let (p, full, k) = (&kit.p, kit.full, kit.k);
    let m = 40.0 * k;
    let w = (full.width() * 0.34).max(420.0 * k).min(full.width() - 2.0 * m);
    let slab = Rect::from_min_size(full.min + Vec2::splat(m), Vec2::new(w, full.height() - 2.0 * m));
    ink::sticker(p, slab, &kit.card(kit.surface, 0.0, 14.0, kit.r_card));
    let pad = 48.0 * k;
    let left = slab.left() + pad;
    let day = rivet_i18n::fmt::weekday_name(v.now.weekday().number_from_monday(), true).to_uppercase();
    let ds = if v.date { kit.tag(Pos2::new(left + ink::measure(p, &day, ink::mono(22.0 * k)).x / 2.0 + 13.0 * k, slab.top() + pad + 14.0 * k), &day, v.accent, -3.0, 22.0) } else { Vec2::new(0.0, 20.0 * k) };
    let (hh, mm) = split_time(&v.now.format(time_part(v.clock_format)).to_string());
    let font = ink::heavy(250.0 * k);
    let hs = ink::measure(p, &hh, font.clone());
    let y = slab.top() + pad + ds.y + 16.0 * k;
    ink::text(p, Pos2::new(left + hs.x / 2.0, y + hs.y / 2.0 - 10.0 * k), &hh, font.clone(), kit.text, 0.0, 1.8 * k);
    let ms = ink::measure(p, &mm, font.clone());
    ink::text(p, Pos2::new(left + ms.x / 2.0 + 4.0 * k, y + hs.y * 1.5 - 48.0 * k), &mm, font, v.accent, 0.0, 1.8 * k);
    if v.date {
        p.text(Pos2::new(left, y + hs.y * 2.0 - 60.0 * k), egui::Align2::LEFT_TOP, t!("month-day", month = rivet_i18n::fmt::month_name(v.now.month(), true), day = v.now.day().to_string()), ink::mono(24.0 * k), kit.weak);
    }

    // At the foot: power, then the field, then who, built upward.
    let fh = (54.0 * k).max(42.0);
    let mut bottom = slab.bottom() - pad;
    if v.power {
        power(ui, kit, v, Pos2::new(slab.right() - pad, bottom), acts, false);
        bottom -= 48.0 * k + 34.0 * k;
    }
    under_field(kit, v, Pos2::new(slab.center().x, bottom - 6.0 * k), slab.width() - 2.0 * pad, false);
    bottom -= 26.0 * k;
    let field = Rect::from_min_max(Pos2::new(left, bottom - fh), Pos2::new(slab.right() - pad, bottom));
    password(ui, kit, v, field, acts);
    if v.user {
        let av = 60.0 * k;
        let ar = Rect::from_min_size(Pos2::new(left, field.top() - 18.0 * k - av), Vec2::splat(av));
        who(kit, v, ar, kit.r_ctl);
        let name = fit(p, v.name, &ink::heavy(28.0 * k), slab.right() - pad - ar.right() - 16.0 * k);
        p.text(Pos2::new(ar.right() + 16.0 * k, ar.center().y), egui::Align2::LEFT_CENTER, name, ink::heavy(28.0 * k), kit.text);
    }

    // The right: what's going on, and the note.
    status(kit, v, Pos2::new(full.right() - 40.0 * k, full.top() + 40.0 * k));
    if let Some(t) = &v.track {
        track(ui, kit, v, t, Rect::from_min_size(Pos2::new(full.right() - 40.0 * k - 380.0 * k, full.top() + 110.0 * k), Vec2::new(380.0 * k, 96.0 * k)), -1.5, acts);
    }
    if let Some(n) = v.note {
        let n = fit(p, n, &ink::mono(22.0 * k), full.right() - slab.right() - 2.0 * m - 60.0 * k);
        let tw = ink::measure(p, &n, ink::mono(22.0 * k)).x;
        kit.tag(Pos2::new(full.right() - 60.0 * k - tw / 2.0, full.bottom() - 70.0 * k), &n, v.second, -3.0, 22.0);
    }
}

/// The wallpaper left mostly clear: the time large in its top left corner, and one bar at the
/// bottom, like a panel, with who it is, the field and power.
fn desk_face(ui: &mut egui::Ui, kit: &Kit, v: &View, acts: &mut Vec<LockAct>) {
    let (p, full, k) = (&kit.p, kit.full, kit.k);
    let m = 56.0 * k;
    let time = v.now.format(time_part(v.clock_format)).to_string();
    let font = ink::heavy(210.0 * k);
    let ts = ink::measure(p, &time, font.clone());
    let tc = Pos2::new(full.left() + m + ts.x / 2.0, full.top() + m + ts.y / 2.0);
    ink::text_lifted(p, tc, &time, font, Color32::WHITE, kit.shadow, 9.0 * k, 1.6 * k);
    if v.date {
        let date = long_date(&v.now).to_uppercase();
        let dw = ink::measure(p, &date, ink::mono(22.0 * k)).x;
        kit.tag(Pos2::new(full.left() + m + dw / 2.0 + 16.0 * k, tc.y + ts.y / 2.0 + 14.0 * k), &date, v.accent, -2.0, 22.0);
    }
    status(kit, v, Pos2::new(full.right() - m, full.top() + m));
    if let Some(t) = &v.track {
        track(ui, kit, v, t, Rect::from_min_size(Pos2::new(full.right() - m - 380.0 * k, full.top() + m + 70.0 * k), Vec2::new(380.0 * k, 96.0 * k)), 1.5, acts);
    }

    // The bar.
    let bh = 92.0 * k;
    let bw = (820.0 * k).min(full.width() - 2.0 * m);
    let bar = Rect::from_center_size(Pos2::new(full.center().x, full.bottom() - m - bh / 2.0), Vec2::new(bw, bh));
    ink::sticker(p, bar, &kit.card(kit.surface, 0.0, 10.0, kit.r_card));
    let pad = 18.0 * k;
    let av = bh - 2.0 * pad;
    let mut fx = bar.left() + pad;
    if v.user {
        let ar = Rect::from_min_size(bar.min + Vec2::splat(pad), Vec2::splat(av));
        who(kit, v, ar, (kit.r_card - pad).max(0.0));
        let nx = ar.right() + 14.0 * k;
        // A long name gives way to the field, which keeps most of the bar.
        let name = fit(p, v.name, &ink::heavy(24.0 * k), bw * 0.3);
        let name_w = ink::measure(p, &name, ink::heavy(24.0 * k)).x;
        p.text(Pos2::new(nx, bar.center().y), egui::Align2::LEFT_CENTER, name, ink::heavy(24.0 * k), kit.text);
        fx = nx + name_w + 20.0 * k;
    }
    let pw = if v.power { 3.0 * 48.0 * k + 2.0 * 10.0 * k + pad } else { 0.0 };
    let field = Rect::from_min_max(Pos2::new(fx, bar.top() + pad), Pos2::new(bar.right() - pad - pw, bar.bottom() - pad));
    password(ui, kit, v, field, acts);
    if v.power {
        power(ui, kit, v, Pos2::new(bar.right() - pad, bar.bottom() - pad - (av - 48.0 * k) / 2.0), acts, false);
    }
    under_field(kit, v, Pos2::new(field.center().x, bar.top() - 28.0 * k), bw, true);
    if let Some(n) = v.note {
        let n = fit(p, n, &ink::mono(18.0 * k), bw * 0.4);
        let tw = ink::measure(p, &n, ink::mono(18.0 * k)).x;
        kit.tag(Pos2::new(bar.right() - tw / 2.0 - 20.0 * k, bar.top() - 6.0 * k), &n, v.second, 3.0, 18.0);
    }
}

/// Their picture in a rounded square, else their initial on an accent sticker.
fn who(kit: &Kit, v: &View, r: Rect, radius: f32) {
    let line = (2.5 * kit.k).max(2.0);
    match v.avatar {
        Some(t) => ink::picture(&kit.p, r, t.id(), radius, kit.ink, line),
        None => {
            ink::sticker(&kit.p, r, &kit.card(v.accent, 0.0, 0.0, radius));
            let initial = v.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
            ink::text(&kit.p, r.center(), &initial, ink::heavy(r.height() * 0.5), rivet_look::theme::on(v.accent), 0.0, 0.8 * kit.k);
        }
    }
}

/// The password field's id: it has the keyboard whenever none of the buttons does.
pub fn password_id() -> egui::Id {
    egui::Id::unique("lock-password")
}

/// The password field in the screen reader's tree. It has the keyboard whenever no button does,
/// so a screen reader starts there and comes back to it after Escape.
pub(crate) fn password_node(ui: &mut egui::Ui, field: Rect) {
    let r = ui.interact(field, password_id(), Sense::focusable_noninteractive()).role(Role::PasswordInput, t!("password"));
    // Tab moves to the next button. When the field is the last control (the Sidebar layout),
    // that leaves nothing focused until the next frame, and asking for focus here would take
    // the keyboard straight back.
    let tabbing = ui.input(|i| i.key_pressed(egui::Key::Tab));
    if !tabbing && ui.memory(|m| m.focused().is_none()) {
        r.request_focus();
    }
}

/// The password field: dots for what's typed, a shake and a red edge for a wrong password,
/// three dots taking turns while it's checked.
fn password(ui: &mut egui::Ui, kit: &Kit, v: &View, field: Rect, acts: &mut Vec<LockAct>) {
    let (p, k) = (&kit.p, kit.k);
    // A wrong password shakes the field side to side for a moment.
    let shake = v.since_error.map(|d| d.as_secs_f32()).filter(|t| *t < 0.45).map(|t| (t * 40.0).sin() * 10.0 * (1.0 - t / 0.45)).unwrap_or(0.0);
    let field = field.translate(Vec2::new(shake, 0.0));
    let error = v.since_error.is_some_and(|d| d < Duration::from_secs(2));
    let edge = if error { kit.bad } else { kit.ink };
    let mut s = kit.card(kit.well, 0.0, 4.0, kit.r_ctl);
    s.ink = edge;
    ink::sticker(p, field, &s);
    // The field always has the keys: an accent bar along its left edge says so.
    if !v.busy && !error {
        let bar = Rect::from_min_size(field.min + Vec2::new(7.0 * k, 9.0 * k), Vec2::new(4.0 * k, field.height() - 18.0 * k));
        p.rect_filled(bar, 2.0 * k, v.accent);
    }
    password_node(ui, field);
    let pill = session_pill(ui, kit, v, field, false, acts);
    let c = field.center();
    if v.busy {
        let t = ui.input(|i| i.time) as f32;
        for i in 0..3 {
            let a = 0.35 + 0.65 * (((t * 4.0 - i as f32 * 0.6).sin() + 1.0) / 2.0);
            p.circle_filled(Pos2::new(c.x + (i as f32 - 1.0) * 16.0 * k, c.y), 5.0 * k, kit.text.gamma_multiply(a));
        }
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    } else if v.typed == 0 {
        p.text(Pos2::new(field.left() + 24.0 * k, c.y), egui::Align2::LEFT_CENTER, t!("password"), ink::mono(18.0 * k), kit.weak);
    } else {
        let step = 18.0 * k;
        let room = ((field.width() - pill - 48.0 * k) / step) as usize;
        for i in 0..v.typed.min(room) {
            let d = Rect::from_center_size(Pos2::new(field.left() + 30.0 * k + i as f32 * step, c.y), Vec2::splat(10.0 * k));
            p.rect_filled(d, kit.r_tag.min(5.0 * k), kit.text);
        }
    }
}

/// The desktop that starts, as a small control at the right end of the password field: a click
/// (or Left and Right) goes to the next one. Gives back how much of the field it takes.
pub(crate) fn session_pill(ui: &mut egui::Ui, kit: &Kit, v: &View, field: Rect, modern: bool, acts: &mut Vec<LockAct>) -> f32 {
    let Some(name) = v.session else { return 0.0 };
    let (p, k) = (&kit.p, kit.k);
    let font = if modern { rivet_look::fonts::ui_font(15.0 * k) } else { ink::mono(15.0 * k) };
    let inset = if modern { 7.0 } else { 9.0 } * k;
    let name = &fit(p, name, &font, field.width() * 0.4);
    let w = ink::measure(p, name, font.clone()).x + 44.0 * k;
    let r = Rect::from_min_max(Pos2::new(field.right() - inset - w, field.top() + inset), Pos2::new(field.right() - inset, field.bottom() - inset));
    let resp = ui.interact(r, egui::Id::unique("lock-session"), Sense::click()).role(Role::Button, t!("desktop-name", name = name));
    let col = if modern {
        let fill = rivet_look::palette::mix(kit.well, kit.text, if resp.hovered() { 0.16 } else { 0.08 });
        p.rect_filled(r, egui::CornerRadius::same((kit.r_ctl * 0.7).clamp(0.0, 255.0).round() as u8), fill);
        kit.text
    } else {
        let fill = if resp.hovered() { rivet_look::palette::mix(v.second, kit.surface, 0.2) } else { v.second };
        ink::sticker(p, r, &kit.card(fill, 0.0, 0.0, kit.r_tag));
        rivet_look::theme::on(fill)
    };
    p.text(Pos2::new(r.left() + 14.0 * k, r.center().y), egui::Align2::LEFT_CENTER, name, font, col);
    // Up and down marks, as on a list to choose from.
    let (cx, cy, s) = (r.right() - 16.0 * k, r.center().y, 3.5 * k);
    let stroke = egui::Stroke::new(1.6 * k, col);
    p.line_segment([Pos2::new(cx - s, cy - 2.0 * k), Pos2::new(cx, cy - 2.0 * k - s)], stroke);
    p.line_segment([Pos2::new(cx, cy - 2.0 * k - s), Pos2::new(cx + s, cy - 2.0 * k)], stroke);
    p.line_segment([Pos2::new(cx - s, cy + 2.0 * k), Pos2::new(cx, cy + 2.0 * k + s)], stroke);
    p.line_segment([Pos2::new(cx, cy + 2.0 * k + s), Pos2::new(cx + s, cy + 2.0 * k)], stroke);
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t!("change-the-desktop")).clicked() {
        acts.push(LockAct::NextSession);
    }
    w + inset
}

/// A message as the lines it's shown in: one, or, when it doesn't fit, two at its first sentence's
/// end ("The account is locked due to 3 failed logins." "(10 minutes left to unlock)").
/// `fit` shortens a line to the room with "…".
pub(crate) fn message_lines(m: &str, fit: impl Fn(&str) -> String) -> Vec<String> {
    let whole = fit(m);
    match m.split_once(". ") {
        Some((first, rest)) if whole != m => vec![fit(&format!("{first}.")), fit(rest)],
        _ => vec![whole],
    }
}

/// Under the field: what the check said, and Caps Lock, as tags, no wider than `room`. `up`:
/// a message of two lines starts a line higher, for a face with something right under `at`.
fn under_field(kit: &Kit, v: &View, at: Pos2, room: f32, up: bool) {
    let mut y = at.y;
    if let Some((m, bad)) = v.message {
        let lines = message_lines(m, |t| fit(&kit.p, t, &ink::mono(15.0 * kit.k), room - 26.0 * kit.k));
        if up {
            y -= (lines.len() - 1) as f32 * 34.0 * kit.k;
        }
        for m in lines {
            if bad {
                kit.tag(Pos2::new(at.x, y), &m, kit.bad, -1.0, 15.0);
            } else {
                kit.p.text(Pos2::new(at.x, y), egui::Align2::CENTER_CENTER, &m, ink::mono(15.0 * kit.k), if kit.dark { Color32::WHITE } else { kit.text });
            }
            y += 34.0 * kit.k;
        }
    }
    if v.caps_lock {
        kit.tag(Pos2::new(at.x, y), t!("caps-lock-is-on"), v.third, 1.0, 15.0);
    }
}

/// The battery's charge on a tag ending at `top_right`.
fn status(kit: &Kit, v: &View, top_right: Pos2) {
    if let Some(b) = v.battery {
        let t = t!("battery-percent", percent = b.to_string());
        let w = ink::measure(&kit.p, &t, ink::mono(17.0 * kit.k)).x + 26.0 * kit.k;
        kit.tag(Pos2::new(top_right.x - w / 2.0, top_right.y + 16.0 * kit.k), &t, v.second, 2.0, 17.0);
    }
}

/// A player's button (back, play or pause, next) over its symbol, for the keyboard-less and
/// screen readers alike.
pub(crate) fn media_button(ui: &mut egui::Ui, c: Pos2, size: f32, a: LockAct, acts: &mut Vec<LockAct>) {
    let r = Rect::from_center_size(c, Vec2::splat(size));
    let resp = ui.interact(r, egui::Id::unique(("lock-media", a as u8)), Sense::click()).role(Role::Button, a.label());
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(a.label()).clicked() {
        acts.push(a);
    }
}

/// The media card's id: the whole card, under its buttons.
pub fn track_id() -> egui::Id {
    egui::Id::unique("lock-track")
}

/// The media card as one place: a screen reader hears the whole title and artist, and so does
/// the pointer, in a tooltip, when they were cut short. Made before the card's buttons, which
/// sit over it.
pub(crate) fn track_node(ui: &mut egui::Ui, t: &Track, r: Rect, cut: bool) {
    let full = if t.artist.is_empty() { t.title.to_string() } else { format!("{}, {}", t.title, t.artist) };
    let resp = ui.interact(r, track_id(), Sense::hover()).role(Role::Label, full.clone());
    if cut {
        resp.on_hover_text(full);
    }
}

/// What's playing, on a card with back, play or pause, and next.
#[allow(clippy::too_many_arguments)]
fn track(ui: &mut egui::Ui, kit: &Kit, v: &View, t: &Track, r: Rect, tilt: f32, acts: &mut Vec<LockAct>) {
    let (p, k) = (&kit.p, kit.k);
    ink::sticker(p, r, &kit.card(kit.surface, tilt, 7.0, kit.r_card));
    let right = r.width() / 2.0 - 30.0 * k;
    let rot = egui::emath::Rot2::from_angle(tilt.to_radians());
    let at = |d: Vec2| r.center() + rot * d;
    let art = r.height() - 28.0 * k;
    let ac = at(Vec2::new(-r.width() / 2.0 + 14.0 * k + art / 2.0, 0.0));
    ink::sticker(p, Rect::from_center_size(ac, Vec2::splat(art)), &kit.card(v.third, tilt, 0.0, kit.r_ctl));
    glyph::note(p, ac, rivet_look::theme::on(v.third), k);
    let tx = -r.width() / 2.0 + 28.0 * k + art;
    // The text stops short of the back button.
    let room = right - 64.0 * k - 15.0 * k - 10.0 * k - tx;
    let title = fit(p, t.title, &ink::heavy(18.0 * k), room - 0.8 * k);
    let artist = fit(p, t.artist, &ink::mono(14.0 * k), room);
    track_node(ui, t, r, title != t.title || artist != t.artist);
    let title_w = ink::measure(p, &title, ink::heavy(18.0 * k)).x;
    let artist_w = ink::measure(p, &artist, ink::mono(14.0 * k)).x;
    ink::text(p, at(Vec2::new(tx + title_w / 2.0, -12.0 * k)), &title, ink::heavy(18.0 * k), kit.text, tilt, 0.4 * k);
    ink::text(p, at(Vec2::new(tx + artist_w / 2.0, 14.0 * k)), &artist, ink::mono(14.0 * k), kit.weak, tilt, 0.0);
    let col = kit.text;
    glyph::skip(p, at(Vec2::new(right - 64.0 * k, 0.0)), col, k, true);
    if t.playing {
        glyph::pause(p, at(Vec2::new(right - 32.0 * k, 0.0)), col, k)
    } else {
        glyph::play(p, at(Vec2::new(right - 32.0 * k, 0.0)), col, k)
    }
    glyph::skip(p, at(Vec2::new(right, 0.0)), col, k, false);
    for (dx, a) in [(-64.0, LockAct::Previous), (-32.0, LockAct::PlayPause), (0.0, LockAct::Next)] {
        media_button(ui, at(Vec2::new(right + dx * k, 0.0)), 30.0 * k, a, acts);
    }
}

/// Suspend, restart and shut down, as small stickers in a row ending at `bottom_right`: a
/// second click within a few seconds does it.
fn power(ui: &mut egui::Ui, kit: &Kit, v: &View, bottom_right: Pos2, acts: &mut Vec<LockAct>, lifted: bool) {
    let (p, k) = (&kit.p, kit.k);
    let size = 48.0 * k;
    let gap = 10.0 * k;
    let mut x = bottom_right.x - size / 2.0;
    for a in [LockAct::ShutDown, LockAct::Restart, LockAct::Suspend] {
        let c = Pos2::new(x, bottom_right.y - size / 2.0);
        let r = Rect::from_center_size(c, Vec2::splat(size));
        let resp = ui.interact(r, egui::Id::unique(("lock-power", a as u8)), Sense::click()).role(Role::Button, a.label());
        let asking = v.confirm == Some(a);
        let fill = if asking {
            v.accent
        } else if resp.hovered() {
            rivet_look::palette::mix(kit.surface, v.accent, 0.25)
        } else {
            kit.surface
        };
        let pressed = resp.is_pointer_button_down_on();
        let lift = if lifted && !pressed { 4.0 } else { 0.0 };
        let shift = if pressed && lifted { Vec2::splat(3.0 * k) } else { Vec2::ZERO };
        ink::sticker(p, r.translate(shift), &kit.card(fill, 0.0, lift, kit.r_ctl));
        let col = if asking { rivet_look::theme::on(v.accent) } else { kit.text };
        match a {
            LockAct::Suspend => glyph::moon(p, c + shift, col, false),
            LockAct::Restart => glyph::refresh(p, c + shift, col),
            LockAct::ShutDown => glyph::power(p, c + shift, col),
            _ => {}
        }
        if asking {
            let label = format!("{}? Click again", a.label());
            let w = ink::measure(p, &label, ink::mono(15.0 * k)).x;
            kit.tag(Pos2::new(bottom_right.x - w / 2.0 - 13.0 * k, r.top() - 26.0 * k), &label, v.accent, -2.0, 15.0);
        }
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(a.label()).clicked() {
            acts.push(a);
        }
        x -= size + gap;
    }
}

/// The time from the panel's clock format (the date is shown on its own line): the part with
/// the hour and minutes, else 24-hour time. Rivet Shell's power dialog shows it too.
pub fn time_part(fmt: &str) -> &'static str {
    if ["%I", "%-I", "%l", "%-l", "%p", "%r"].iter().any(|f| fmt.contains(f)) { "%-I:%M" } else { "%H:%M" }
}

/// The hours and the minutes of a time, for a clock set as two lines.
pub(crate) fn split_time(t: &str) -> (String, String) {
    match t.split_once(':') {
        Some((h, m)) => (format!("{h:0>2}"), m.to_string()),
        None => (t.to_string(), String::new()),
    }
}

/// The power buttons' and the media card's symbols, drawn with lines (Rivet Shell draws the same
/// ones elsewhere).
/// The face's symbols, from the set every Rivet app shares, centered on `c`; the player's
/// scale with the face (`k`).
pub mod glyph {
    use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
    use rivet_look::glyphs::{self, Glyph};

    fn at(p: &egui::Painter, c: Pos2, size: f32, g: Glyph, col: Color32) {
        glyphs::paint(p, Rect::from_center_size(c, Vec2::splat(size)), g, col);
    }

    pub fn power(p: &egui::Painter, c: Pos2, col: Color32) {
        at(p, c, 17.0, Glyph::Power, col);
    }

    pub fn moon(p: &egui::Painter, c: Pos2, col: Color32, _on: bool) {
        at(p, c, 17.0, Glyph::Moon, col);
    }

    pub fn refresh(p: &egui::Painter, c: Pos2, col: Color32) {
        at(p, c, 16.0, Glyph::Refresh, col);
    }

    pub fn play(p: &egui::Painter, c: Pos2, col: Color32, k: f32) {
        at(p, c, 18.0 * k, Glyph::Play, col);
    }

    pub fn pause(p: &egui::Painter, c: Pos2, col: Color32, k: f32) {
        at(p, c, 18.0 * k, Glyph::Pause, col);
    }

    pub fn skip(p: &egui::Painter, c: Pos2, col: Color32, k: f32, back: bool) {
        at(p, c, 16.0 * k, if back { Glyph::Previous } else { Glyph::Next }, col);
    }

    /// A music note, for a track with no cover.
    pub fn note(p: &egui::Painter, c: Pos2, col: Color32, k: f32) {
        at(p, c, 26.0 * k, Glyph::Music, col);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Layout;
    use chrono::Local;
    use eframe::egui::{self, Color32, Pos2, Rect, Vec2};

    #[test]
    fn takes_the_clocks_hours() {
        assert_eq!(time_part("%a %b %-d  %H:%M"), "%H:%M");
        assert_eq!(time_part("%-I:%M %p"), "%-I:%M");
        assert_eq!(time_part("%a %-I:%M"), "%-I:%M");
        assert_eq!(time_part("%A"), "%H:%M");
    }

    #[test]
    fn a_long_message_takes_two_lines() {
        let fit = |n: usize| move |t: &str| if t.chars().count() <= n { t.to_string() } else { format!("{}…", t.chars().take(n - 1).collect::<String>()) };
        assert_eq!(message_lines("Wrong password", fit(40)), ["Wrong password"]);
        let locked = "The account is locked due to 3 failed logins. (10 minutes left to unlock)";
        assert_eq!(message_lines(locked, fit(80)), [locked]);
        assert_eq!(message_lines(locked, fit(50)), ["The account is locked due to 3 failed logins.", "(10 minutes left to unlock)"]);
        assert_eq!(message_lines("Couldn't reach the login service, so try once more", fit(20)), ["Couldn't reach the …"]);
    }

    #[test]
    fn splits_the_time() {
        assert_eq!(split_time("9:41"), ("09".into(), "41".into()));
        assert_eq!(split_time("21:05"), ("21".into(), "05".into()));
    }

    /// One frame of the screen in each layout with `keys` pressed: the acts, what has the
    /// keyboard, and the screen reader's tree.
    fn frame(ctx: &egui::Context, layout: Layout, keys: &[egui::Key]) -> (Vec<LockAct>, Option<egui::Id>, egui::accesskit::TreeUpdate) {
        let events = keys.iter().map(|k| egui::Event::Key { key: *k, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }).collect();
        frame_with(ctx, layout, events)
    }

    fn frame_with(ctx: &egui::Context, layout: Layout, events: Vec<egui::Event>) -> (Vec<LockAct>, Option<egui::Id>, egui::accesskit::TreeUpdate) {
        let look = crate::look::Look { power: true, ..Default::default() };
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))), events, ..Default::default() };
        let mut acts = Vec::new();
        let mut out = ctx.run_ui(raw, |ui| {
            let view = View {
                name: "Rivet",
                avatar: None,
                typed: 0,
                caps_lock: false,
                busy: false,
                message: None,
                since_error: None,
                power: true,
                confirm: None,
                accent: Color32::from_rgb(0x35, 0x84, 0xe4),
                second: Color32::from_rgb(0x3e, 0xcf, 0x9a),
                third: Color32::from_rgb(0xff, 0xf2, 0x70),
                clock_format: &look.clock_format,
                now: Local::now(),
                layout,
                radius: look.radius,
                date: true,
                user: true,
                locked: true,
                dim: 0.3,
                note: None,
                battery: None,
                track: Some(Track { title: "Low Tide", artist: "Harbor Lights", playing: true }),
                session: None,
                glass: None,
            };
            acts = draw(ui, &view);
        });
        out.textures_delta.clear();
        (acts, ctx.memory(|m| m.focused()), out.platform_output.accesskit_update.expect("a tree"))
    }

    /// Every line of text drawn, with the box it covers on the screen, turned or not.
    fn texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, Rect)> {
        fn walk(s: &egui::Shape, out: &mut Vec<(String, Rect)>) {
            match s {
                egui::Shape::Text(t) => out.push((t.galley.text().to_string(), s.visual_bounding_rect())),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        shapes.iter().for_each(|c| walk(&c.shape, &mut out));
        out
    }

    #[test]
    fn long_tracks_names_and_notes_stay_inside_their_cards() {
        let title = "Everything You Ever Wanted to Know About the Sea but Were Afraid to Ask (Extended Harbor Mix)";
        let artist = "The Harbor Lights Orchestra and the Low Tide Choir featuring Marina Vale";
        let name = "Alexandra Montgomery-Vanderbilt of the Northern Harbor Lights";
        let note = "If found, please call the front desk on the third floor and ask for the harbor master";
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0));
        for layout in [Layout::Widgets, Layout::Sidebar, Layout::Sticker, Layout::Poster, Layout::Desk] {
            let ctx = egui::Context::default();
            let raw = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            let mut out = ctx.run_ui(raw, |ui| {
                let view = View {
                    name,
                    avatar: None,
                    typed: 0,
                    caps_lock: false,
                    busy: false,
                    message: None,
                    since_error: None,
                    power: true,
                    confirm: None,
                    accent: Color32::from_rgb(0x35, 0x84, 0xe4),
                    second: Color32::from_rgb(0x3e, 0xcf, 0x9a),
                    third: Color32::from_rgb(0xff, 0xf2, 0x70),
                    clock_format: "%-I:%M %p",
                    now: Local::now(),
                    layout,
                    radius: 12.0,
                    date: true,
                    user: true,
                    locked: true,
                    dim: 0.3,
                    note: Some(note),
                    battery: Some(82),
                    track: Some(Track { title, artist, playing: true }),
                    session: None,
                    glass: None,
                };
                draw(ui, &view);
            });
            out.textures_delta.clear();
            let rect = |id| ctx.read_response(id).map(|r| r.rect).expect("drawn");
            let (card, field, back) = (rect(track_id()), rect(password_id()), rect(egui::Id::unique(("lock-media", LockAct::Previous as u8))));
            let texts = texts(&out.shapes);
            let find = |start: &str| texts.iter().filter(|(t, _)| t.starts_with(start)).cloned().collect::<Vec<_>>();
            for (start, full) in [("Everything", title), ("The Harbor", artist)] {
                let found = find(start);
                assert!(!found.is_empty(), "{layout:?}: {start}");
                for (t, r) in found {
                    assert!(t.ends_with('…') && t.len() < full.len(), "{layout:?}: {t}");
                    assert!(card.expand(2.0).contains_rect(r), "{layout:?}: {t} at {r:?} is outside the card {card:?}");
                    assert!(r.right() <= back.left(), "{layout:?}: {t} at {r:?} runs under the back button {back:?}");
                }
            }
            let names = find("Alexandra");
            assert!(!names.is_empty(), "{layout:?}");
            for (t, r) in names {
                assert!(screen.contains_rect(r) && r.right() <= field.right() + 1.0, "{layout:?}: {t} at {r:?}, the field {field:?}");
                if layout == Layout::Desk {
                    assert!(r.right() <= field.left(), "{layout:?}: {t} runs into the field");
                }
            }
            for (t, r) in find("If found") {
                assert!(screen.contains_rect(r), "{layout:?}: {t} at {r:?}");
            }
        }
    }

    #[test]
    fn fits_text_to_its_room() {
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(Default::default(), |ui| {
            let p = ui.painter();
            let font = egui::FontId::proportional(16.0);
            assert_eq!(fit(p, "Low Tide", &font, 500.0), "Low Tide");
            let cut = fit(p, "Low Tide and the Long Way Home", &font, 80.0);
            assert!(cut.ends_with('…') && ink::measure(p, &cut, font.clone()).x <= 80.0, "{cut}");
            assert_eq!(fit(p, "Low Tide", &font, 0.0), "…");
        });
        out.textures_delta.clear();
    }

    #[test]
    fn the_keyboard_and_a_screen_reader_reach_every_control() {
        for layout in [Layout::Widgets, Layout::Sidebar, Layout::Sticker, Layout::Poster, Layout::Desk] {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let (_, _, _) = frame(&ctx, layout, &[]);
            // The password has the keyboard first, and the screen reader hears it by name.
            let (acts, focus, tree) = frame(&ctx, layout, &[]);
            assert!(acts.is_empty());
            assert_eq!(focus, Some(password_id()), "{layout:?}");
            let named = |role| tree.nodes.iter().filter(|(_, n)| n.role() == role).map(|(_, n)| n.label().unwrap_or_default().to_string()).collect::<Vec<_>>();
            assert_eq!(named(egui::accesskit::Role::PasswordInput), ["Password"], "{layout:?}");
            let buttons = named(egui::accesskit::Role::Button);
            assert!(buttons.iter().any(|b| b == "Shut Down") && buttons.iter().all(|b| !b.is_empty()), "{layout:?} {buttons:?}");
            // Tab leaves the password for a button, and Enter presses that button.
            let (_, focus, _) = frame(&ctx, layout, &[egui::Key::Tab]);
            assert_ne!(focus, Some(password_id()), "{layout:?}");
            let (pressed, _, _) = frame(&ctx, layout, &[egui::Key::Enter]);
            assert!(!pressed.is_empty(), "{layout:?}");
        }
    }

    #[test]
    fn a_finger_taps_the_buttons() {
        use rivet_look::touch::{Fingers, known};
        for layout in [Layout::Widgets, Layout::Sidebar, Layout::Sticker, Layout::Poster, Layout::Desk] {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            frame_with(&ctx, layout, vec![known()]);
            frame_with(&ctx, layout, Vec::new());
            for act in [LockAct::ShutDown, LockAct::Next] {
                let id = if matches!(act, LockAct::Next) { egui::Id::unique(("lock-media", act as u8)) } else { egui::Id::unique(("lock-power", act as u8)) };
                let at = ctx.read_response(id).map(|r| r.rect.center()).unwrap_or_else(|| panic!("{layout:?}: no {act:?} button"));
                let (mut fingers, mut events) = (Fingers::default(), Vec::new());
                fingers.down(3, at, egui::Modifiers::NONE, &mut events);
                let (down, _, _) = frame_with(&ctx, layout, std::mem::take(&mut events));
                fingers.up(3, None, egui::Modifiers::NONE, &mut events);
                let (up, _, _) = frame_with(&ctx, layout, events);
                assert_eq!([down, up].concat(), [act], "{layout:?}: a tap on {act:?}");
            }
        }
    }
}
