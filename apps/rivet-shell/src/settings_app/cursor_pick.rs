//! The Cursor card on the Appearance page, under Softcore: a card for each cursor theme with a
//! few of its cursors, Match style first (Rivet's own theme for the style chosen above), and the
//! size. A choice is written to Softcore's settings, which it watches, so the pointer changes at
//! once; the size is written when the slider is let go.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{LazyLock, Mutex};

use eframe::egui::{self, Color32, Sense, Stroke, StrokeKind, Vec2};
use rivet_cursor::{Choice, Entry, Kind, Look, Theme};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::theme::r_md;

use super::section;

/// The cursors a card shows.
const SHOWN: [&str; 4] = ["default", "pointer", "text", "wait"];
const SIZES: std::ops::RangeInclusive<u32> = 16..=96;

#[derive(Default)]
struct Pick {
    /// Softcore's `cursor_theme` and `cursor_size`, once read.
    now: Option<(String, u32)>,
    entries: Vec<Entry>,
    read: Option<Receiver<Option<(String, u32)>>>,
    /// When the settings and the themes were last read.
    read_at: f64,
    /// Pictures by theme, cursor, accent and the window's scale in hundredths.
    #[allow(clippy::type_complexity)]
    textures: HashMap<(String, &'static str, [u8; 3], u32), Option<egui::TextureHandle>>,
}

static PICK: LazyLock<Mutex<Pick>> = LazyLock::new(Mutex::default);

fn checking() -> bool {
    crate::config::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed)
}

/// Rivet's theme for a style, by the style's name in the person's language.
fn rivet_name(look: Look) -> String {
    let style = rivet_look::style::Style::parse(look.name()).unwrap_or_default();
    format!("Rivet {}", style.label())
}

fn current_look() -> Look {
    Look::parse(rivet_look::style::desktop().name()).unwrap_or_default()
}

impl Pick {
    fn refresh(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if let Some(rx) = &self.read
            && let Ok(got) = rx.try_recv()
        {
            self.read = None;
            if got.is_some() {
                self.now = got;
            }
        }
        if checking() {
            // Checks show Rivet's three and Match style chosen, whatever this computer has.
            if self.entries.is_empty() {
                self.entries = rivet_cursor::installed().into_iter().filter(|e| matches!(e.kind, Kind::Rivet(_))).collect();
                self.now = Some((String::new(), 24));
            }
            return;
        }
        if self.read.is_some() || (self.now.is_some() && now - self.read_at < 5.0) {
            return;
        }
        self.read_at = now;
        self.entries = rivet_cursor::installed();
        let (tx, rx) = channel();
        self.read = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let got = crate::softcore::read().ok().map(|s| {
                let v = |k: &str| s.values.get(k).map(|n| n.text.clone()).unwrap_or_default();
                (v("cursor_theme"), v("cursor_size").parse().unwrap_or(24))
            });
            let _ = tx.send(got);
            ctx.request_repaint();
        });
    }

    fn texture(&mut self, ctx: &egui::Context, id: &str, name: &'static str, accent: [u8; 3]) -> Option<egui::TextureHandle> {
        let ppp = ctx.pixels_per_point().max(1.0);
        let scale = (ppp * 100.0).round() as u32;
        // Match style is the style's own theme, so its pictures are kept under that theme's id
        // and a new style shows its cursors.
        let id = if id.is_empty() { rivet_cursor::rivet_id(current_look()) } else { id.to_string() };
        let key = (id.clone(), name, accent, scale);
        if let Some(t) = self.textures.get(&key) {
            return t.clone();
        }
        let theme = Theme::open(&id, accent);
        let tex = theme.and_then(|t| t.image(name, &[], 24, ppp as f64)).map(|img| {
            let rgba: Vec<u8> = img.pixels.chunks(4).flat_map(|p| [p[2], p[1], p[0], p[3]]).collect();
            let image = egui::ColorImage::from_rgba_premultiplied([img.width as usize, img.height as usize], &rgba);
            ctx.load_texture(format!("cursor-{id}-{name}-{scale}"), image, egui::TextureOptions::NEAREST)
        });
        self.textures.insert(key, tex.clone());
        tex
    }

    /// Writes a setting on a thread; None takes its line out, back to the default.
    fn save(&mut self, key: &'static str, value: Option<String>) {
        if checking() {
            return;
        }
        self.read_at = f64::NEG_INFINITY;
        let (tx, rx) = channel();
        self.read = Some(rx);
        std::thread::spawn(move || {
            let done = match &value {
                Some(v) => crate::softcore::set(key, v),
                None => crate::softcore::unset(key),
            };
            if let Err(e) = done {
                eprintln!("rivet-shell: Softcore's {key}: {e}");
            }
            let _ = tx.send(None);
        });
    }
}

/// One theme's card. True when clicked.
fn card(ui: &mut egui::Ui, pick: &mut Pick, id: &str, name: &str, under: &str, chosen: bool, accent: [u8; 3]) -> bool {
    let v = ui.visuals().clone();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(168.0, 92.0), Sense::click());
    let resp = resp.role(Role::RadioButton, name).selected(chosen).on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    let card = ui.visuals().faint_bg_color;
    let fill = if resp.hovered() { mix(card, v.text_color(), 0.06) } else { mix(card, v.text_color(), 0.03) };
    p.rect(r, r_md(), fill, if chosen { Stroke::new(2.0, v.selection.bg_fill) } else { Stroke::new(1.0, mix(card, v.text_color(), 0.16)) }, StrokeKind::Inside);
    // The cursors on a well of middle gray, where light and dark ones both show.
    let well = egui::Rect::from_min_size(r.min + Vec2::new(8.0, 8.0), Vec2::new(r.width() - 16.0, 40.0));
    p.rect_filled(well, r_md().min(6), Color32::from_gray(if v.dark_mode { 92 } else { 168 }));
    let step = well.width() / SHOWN.len() as f32;
    for (i, n) in SHOWN.into_iter().enumerate() {
        if let Some(tex) = pick.texture(ui.ctx(), id, n, accent) {
            let at = egui::pos2(well.left() + step * (i as f32 + 0.5) - 12.0, well.center().y - 12.0);
            ui.painter().image(tex.id(), egui::Rect::from_min_size(at, Vec2::splat(24.0)), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        }
    }
    let p = ui.painter();
    let font = rivet_look::fonts::ui_font(13.0);
    p.text(egui::pos2(r.left() + 10.0, well.bottom() + 8.0), egui::Align2::LEFT_TOP, name, font, v.text_color());
    if !under.is_empty() {
        p.text(egui::pos2(r.left() + 10.0, well.bottom() + 26.0), egui::Align2::LEFT_TOP, under, rivet_look::fonts::ui_font(11.5), v.weak_text_color());
    }
    resp.clicked()
}

/// The Cursor card, when Softcore is the compositor.
pub(super) fn cursor_section(ui: &mut egui::Ui) {
    if !super::softcore_page::available() {
        return;
    }
    let mut pick = PICK.lock().unwrap_or_else(|e| e.into_inner());
    pick.refresh(ui.ctx());
    let a = ui.visuals().selection.bg_fill;
    let accent = [a.r(), a.g(), a.b()];
    section(ui, "Cursor", &mut |ui| {
        let Some((theme, size)) = pick.now.clone() else {
            rivet_look::widgets::spinner(ui);
            return;
        };
        let chosen = Choice::parse(&theme);
        let entries = pick.entries.clone();
        let mut new = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
            if card(ui, &mut pick, "", t!("settings-cursor-match-style"), &rivet_name(current_look()), chosen == Choice::Style, accent) {
                new = Some(Choice::Style);
            }
            for e in &entries {
                let (name, under) = match &e.kind {
                    Kind::Rivet(l) => (rivet_name(*l), String::new()),
                    Kind::Plugin(plugin) => (e.name.clone(), plugin.clone()),
                    Kind::System => (e.name.clone(), t!("settings-cursor-system").to_string()),
                };
                if card(ui, &mut pick, &e.id, &name, &under, chosen == Choice::Theme(e.id.clone()), accent) {
                    new = Some(Choice::Theme(e.id.clone()));
                }
            }
        });
        if let Some(c) = new.filter(|c| *c != chosen) {
            pick.now = Some((c.value().to_string(), size));
            let value = (c != Choice::Style).then(|| c.value().to_string());
            pick.save("cursor_theme", value);
        }
        ui.add_space(12.0);
        rivet_look::prefs::grid(ui, "shell-cursor-size", |ui| {
            ui.label(t!("settings-cursor-size"));
            let mut s = size.clamp(*SIZES.start(), *SIZES.end());
            let resp = ui.add(egui::Slider::new(&mut s, SIZES).step_by(4.0).suffix(" px"));
            if s != size {
                pick.now = Some((theme.clone(), s));
            }
            // Written once the slider is let go, or at once from the keyboard.
            if resp.drag_stopped() || (resp.changed() && !resp.dragged()) {
                pick.save("cursor_size", Some(s.to_string()));
            }
            ui.end_row();
        });
    });
}
