//! The Cursor card on the Appearance page, under Softcore: a card for each cursor theme with a
//! few of its cursors, Match style first (Rivet's own theme for the style chosen above), and the
//! size. A choice is written to Softcore's settings, which it watches, so the pointer changes at
//! once; the size is written when the slider is let go.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{LazyLock, Mutex};

use eframe::egui::{self, Color32, Sense, Stroke, StrokeKind, Vec2};
use rivet_cursor::{Choice, Entry, Kind, Look, Theme};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::theme::r_md;

use super::section;

/// The cursors a card shows.
const SHOWN: [(&str, &[&str]); 4] = [("default", &["left_ptr"]), ("pointer", &["hand2", "hand1"]), ("text", &["xterm"]), ("wait", &["watch"])];
/// In points: how high every theme's arrow is shown, the most another of its cursors may be,
/// and a card with the well its cursors stand in.
const ARROW: f32 = 24.0;
const MOST: f32 = 34.0;
const CARD: Vec2 = Vec2::new(168.0, 116.0);
const WELL: f32 = 46.0;
const SIZES: std::ops::RangeInclusive<u32> = 16..=96;

/// A theme's pictures are kept by its id, the accent and the window's scale in hundredths.
type Key = (String, [u8; 3], u32);
/// Softcore's `cursor_theme` and `cursor_size`, and the themes there are, read on a thread.
type Read = (Option<(String, u32)>, Option<Vec<Entry>>);

#[derive(Default)]
struct Pick {
    /// Softcore's `cursor_theme` and `cursor_size`, once read.
    now: Option<(String, u32)>,
    entries: Vec<Entry>,
    read: Option<Receiver<Read>>,
    /// When the settings and the themes were last read.
    read_at: f64,
    /// Each theme's [SHOWN] pictures, once made.
    textures: HashMap<Key, Vec<Option<egui::TextureHandle>>>,
    /// Themes whose pictures are being made, on [Previews]' thread.
    asked: HashSet<Key>,
    previews: Option<Previews>,
}

/// The thread that makes the cards' pictures: reading a theme's files and measuring its cursors
/// takes a while, and there may be dozens of themes. It takes them in the order they're asked
/// for, so the cards in view come first.
struct Previews {
    ask: Sender<(Key, egui::Context)>,
    made: Receiver<(Key, Vec<Option<egui::ColorImage>>)>,
}

impl Previews {
    fn start() -> Previews {
        let (ask, asked) = channel::<(Key, egui::Context)>();
        let (tx, made) = channel();
        std::thread::spawn(move || {
            for (key, ctx) in asked {
                let ppp = key.2 as f32 / 100.0;
                let images = Theme::open(&key.0, key.1).map(|t| t.previews(&SHOWN, (ARROW * ppp).round() as u32, (MOST * ppp).round() as u32)).unwrap_or_default();
                let images = images.into_iter().map(|img| img.map(|img| egui::ColorImage::from_rgba_premultiplied([img.width as usize, img.height as usize], &img.pixels.chunks(4).flat_map(|p| [p[2], p[1], p[0], p[3]]).collect::<Vec<u8>>()))).collect();
                if tx.send((key, images)).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        });
        Previews { ask, made }
    }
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
            && let Ok((got, entries)) = rx.try_recv()
        {
            self.read = None;
            if got.is_some() {
                self.now = got;
            }
            if let Some(e) = entries {
                self.entries = e;
            }
        }
        if let Some(p) = &self.previews {
            for (key, images) in p.made.try_iter() {
                let textures = images.into_iter().enumerate().map(|(n, img)| Some(ctx.load_texture(format!("cursor-{}-{n}-{}", key.0, key.2), img?, egui::TextureOptions::LINEAR))).collect();
                self.asked.remove(&key);
                self.textures.insert(key, textures);
            }
        }
        if checking() {
            // Checks show Rivet's four and Match style chosen, whatever this computer has.
            // RIVET_SHELL_CURSORS=all shows the themes XCURSOR_PATH and the plugins have too.
            if self.entries.is_empty() {
                let all = std::env::var("RIVET_SHELL_CURSORS").as_deref() == Ok("all");
                self.entries = rivet_cursor::installed().into_iter().filter(|e| all || matches!(e.kind, Kind::Rivet(_))).collect();
                self.now = Some((String::new(), 24));
            }
            return;
        }
        if self.read.is_some() || (self.now.is_some() && now - self.read_at < 5.0) {
            return;
        }
        self.read_at = now;
        let (tx, rx) = channel();
        self.read = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let got = crate::softcore::read().ok().map(|s| {
                let v = |k: &str| s.values.get(k).map(|n| n.text.clone()).unwrap_or_default();
                (v("cursor_theme"), v("cursor_size").parse().unwrap_or(24))
            });
            let _ = tx.send((got, Some(rivet_cursor::installed())));
            ctx.request_repaint();
        });
    }

    /// A theme's pictures, or none while they're being made.
    fn pictures(&mut self, ctx: &egui::Context, id: &str, accent: [u8; 3]) -> Vec<Option<egui::TextureHandle>> {
        let scale = (ctx.pixels_per_point() * 100.0).round() as u32;
        // Match style is the style's own theme, so its pictures are kept under that theme's id
        // and a new style shows its cursors.
        let id = if id.is_empty() { rivet_cursor::rivet_id(current_look()) } else { id.to_string() };
        let key = (id, accent, scale);
        if let Some(t) = self.textures.get(&key) {
            return t.clone();
        }
        if !self.asked.contains(&key) {
            let previews = self.previews.get_or_insert_with(Previews::start);
            if previews.ask.send((key.clone(), ctx.clone())).is_ok() {
                self.asked.insert(key);
            }
        }
        Vec::new()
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
            let _ = tx.send((None, None));
        });
    }
}

/// One theme's card. True when clicked.
fn card(ui: &mut egui::Ui, pick: &mut Pick, id: &str, name: &str, under: &str, chosen: bool, accent: [u8; 3]) -> bool {
    let v = ui.visuals().clone();
    let (r, resp) = ui.allocate_exact_size(CARD, Sense::click());
    let resp = resp.role(Role::RadioButton, name).selected(chosen).on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    let card = ui.visuals().faint_bg_color;
    let fill = if resp.hovered() { mix(card, v.text_color(), 0.06) } else { mix(card, v.text_color(), 0.03) };
    p.rect(r, r_md(), fill, if chosen { Stroke::new(2.0, v.selection.bg_fill) } else { Stroke::new(1.0, mix(card, v.text_color(), 0.16)) }, StrokeKind::Inside);
    // The cursors on a well of gray, where light and dark ones both show: on the deep side, so
    // pale and see-through ones (Glass) don't fade into it.
    let well = egui::Rect::from_min_size(r.min + Vec2::new(8.0, 8.0), Vec2::new(r.width() - 16.0, WELL));
    p.rect_filled(well, r_md().min(6), Color32::from_gray(if v.dark_mode { 62 } else { 132 }));
    let step = well.width() / SHOWN.len() as f32;
    let ppp = ui.ctx().pixels_per_point();
    for (i, tex) in pick.pictures(ui.ctx(), id, accent).into_iter().enumerate() {
        if let Some(tex) = tex {
            // A picture's pixel on each of the display's.
            let size = tex.size_vec2() / ppp;
            let min = egui::pos2(well.left() + step * (i as f32 + 0.5), well.center().y) - size / 2.0;
            let min = egui::pos2((min.x * ppp).round() / ppp, (min.y * ppp).round() / ppp);
            ui.painter().image(tex.id(), egui::Rect::from_min_size(min, size), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        }
    }
    let p = ui.painter();
    // A long name goes on to a second line, and past that ends in an ellipsis; either way,
    // pointing at the card says it in one piece.
    let line = |text: &str, size: f32, rows: usize, color: Color32, y: f32| {
        let mut job = egui::text::LayoutJob::simple(text.to_string(), rivet_look::fonts::ui_font(size), color, r.width() - 20.0);
        job.wrap.max_rows = rows;
        let galley = p.layout_job(job);
        let (height, whole) = (galley.size().y, galley.rows.len() == 1 && !galley.elided);
        p.galley(egui::pos2(r.left() + 10.0, y), galley, color);
        (height, whole)
    };
    let top = well.bottom() + 8.0;
    let (height, whole_name) = line(name, 13.0, 2, v.text_color(), top);
    let whole_under = under.is_empty() || line(under, 11.5, 1, v.weak_text_color(), top + height + 2.0).1;
    let resp = match (whole_name, whole_under) {
        (false, _) => resp.on_hover_text(name),
        (true, false) => resp.on_hover_text(under),
        _ => resp,
    };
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
            ui.horizontal(|ui| {
                ui.label(t!("settings-cursor-size"));
                super::softcore_page::trace_mark(ui, "cursor_size", t!("settings-cursor-size"));
            });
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
