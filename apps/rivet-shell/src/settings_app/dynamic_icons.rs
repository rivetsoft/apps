//! Appearance's Dynamic icons card: Rivet's own icon theme (`rivet-icons`), drawn in the
//! desktop's colors. One switch turns it on; Rivet Shell then draws the theme, makes it the
//! desktop's icon theme and draws it again when the colors or style change (`icons_follow`).
//! Each choice is a row of cards showing it drawn, Match style first, and a strip shows the
//! icons as they are. The pictures are drawn on a thread, again whenever a choice or the colors
//! change.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{LazyLock, Mutex};

use eframe::egui::{self, Color32, Sense, Stroke, StrokeKind, Vec2};
use rivet_i18n::t;
use rivet_icons::art::Finder;
use rivet_icons::colors::Colors;
use rivet_icons::drawn::Painter;
use rivet_icons::{AppStyle, Finish, Folders, Options, Resolved, Shape, Tiles};
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::style::Style;
use rivet_look::theme::r_md;

use super::{SettingsApp, controls, hint, section};

/// What the strip shows: Rivet's apps (so it's the same on every computer), a few folders
/// and files.
const STRIP: [&str; 10] = ["rivet-terminal", "rivet-notes", "rivet-edit", "rivet-cinema", "rivet-calendar", "folder", "user-home", "folder-download", "image-x-generic", "text-x-generic"];
/// What each card shows: two apps and a folder.
const CARD: [&str; 3] = ["rivet-terminal", "rivet-notes", "folder-pictures"];
const CARD_FILES: [&str; 3] = ["folder", "folder-download", "image-x-generic"];

/// A picture's place: the strip's nth, or a card's nth for one choice.
type Slot = (String, usize);

/// The pictures drawn, and what they were drawn for.
type Drawn = (String, Vec<(Slot, egui::ColorImage)>);

/// A row of choices: its name, each card's value (None: Match style), and the value chosen.
type Row = (&'static str, Vec<Option<String>>, Option<String>);

#[derive(Default)]
struct State {
    /// The choices, once read.
    options: Option<Options>,
    /// What the pictures were drawn for, and the pictures.
    key: String,
    drawing: Option<Receiver<Drawn>>,
    textures: HashMap<Slot, egui::TextureHandle>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

fn checking() -> bool {
    crate::config::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed)
}

fn shape_word(v: Shape) -> &'static str {
    match v {
        Shape::Squircle => t!("set-dynamic-icons-squircle"),
        Shape::Circle => t!("set-dynamic-icons-circle"),
        Shape::Rounded => t!("set-dynamic-icons-rounded"),
        Shape::Square => t!("set-dynamic-icons-square"),
        Shape::Block => t!("set-dynamic-icons-block"),
    }
}

fn finish_word(v: Finish) -> &'static str {
    match v {
        Finish::Flat => t!("set-dynamic-icons-flat"),
        Finish::Shaded => t!("set-dynamic-icons-shaded"),
        Finish::Rim => t!("set-dynamic-icons-lit-edge"),
        Finish::Raised => t!("set-dynamic-icons-raised"),
        Finish::Ink => t!("set-dynamic-icons-ink"),
        Finish::Bevel => t!("set-dynamic-icons-bevel"),
    }
}

fn tiles_word(v: Tiles) -> &'static str {
    match v {
        Tiles::Theme => t!("set-dynamic-icons-accent"),
        Tiles::Logo => t!("set-dynamic-icons-apps-own-color"),
        Tiles::Ring => t!("set-dynamic-icons-ring"),
    }
}

fn apps_word(v: AppStyle) -> &'static str {
    match v {
        AppStyle::Color => t!("set-dynamic-icons-full-color"),
        AppStyle::Tinted => t!("set-dynamic-icons-tinted"),
    }
}

fn folders_word(v: Folders) -> &'static str {
    match v {
        Folders::Standard => t!("set-dynamic-icons-on-tiles"),
        Folders::Color => t!("set-dynamic-icons-in-color"),
    }
}

/// The choices each row's cards stand for: None is Match style.
fn rows(o: &Options) -> Vec<Row> {
    fn names<T: Copy>(all: &[T], name: fn(T) -> &'static str) -> Vec<Option<String>> {
        std::iter::once(None).chain(all.iter().map(|v| Some(name(*v).to_string()))).collect()
    }
    vec![
        ("shape", names(Shape::ALL, Shape::name), o.shape.map(|v| v.name().to_string())),
        ("finish", names(Finish::ALL, Finish::name), o.finish.map(|v| v.name().to_string())),
        ("tiles", names(Tiles::ALL, Tiles::name), o.tiles.map(|v| v.name().to_string())),
        ("apps", names(AppStyle::ALL, AppStyle::name), o.apps.map(|v| v.name().to_string())),
        ("folders", names(Folders::ALL, Folders::name), o.folders.map(|v| v.name().to_string())),
    ]
}

/// The choices with one row's set to `value`.
fn with(o: &Options, row: &str, value: Option<&str>) -> Options {
    let mut o = o.clone();
    match row {
        "shape" => o.shape = value.and_then(Shape::parse),
        "finish" => o.finish = value.and_then(Finish::parse),
        "tiles" => o.tiles = value.and_then(Tiles::parse),
        "apps" => o.apps = value.and_then(AppStyle::parse),
        _ => o.folders = value.and_then(Folders::parse),
    }
    o
}

fn word(row: &str, value: Option<&str>, r: &Resolved) -> &'static str {
    match row {
        "shape" => value.and_then(Shape::parse).map_or(shape_word(r.shape), shape_word),
        "finish" => value.and_then(Finish::parse).map_or(finish_word(r.finish), finish_word),
        "tiles" => value.and_then(Tiles::parse).map_or(tiles_word(r.tiles), tiles_word),
        "apps" => value.and_then(AppStyle::parse).map_or(apps_word(r.apps), apps_word),
        _ => value.and_then(Folders::parse).map_or(folders_word(r.folders), folders_word),
    }
}

/// The colors the window is drawn in, which are the desktop's (or the ones a check names).
fn colors_of(ui: &egui::Ui, roles: &crate::style::Roles) -> Colors {
    let v = ui.visuals();
    let rgb = |c: Color32| [c.r(), c.g(), c.b()];
    let accent = rgb(v.selection.bg_fill);
    Colors { accent, on_accent: rivet_icons::colors::on(accent), surface: rgb(v.panel_fill), on_surface: rgb(v.text_color()), secondary: rgb(roles.secondary), tertiary: rgb(roles.tertiary), dark: v.dark_mode }
}

/// Every picture the card shows, for these choices and colors.
fn draw_all(o: &Options, style: Style, colors: Colors, px: u32) -> Vec<(Slot, egui::ColorImage)> {
    let mut finder = Finder::new(&rivet_icons::theme::inherits(&o.inherits, &o.before), style);
    let mut out = Vec::new();
    let mut put = |slot: Slot, opts: &Options, name: &str, finder: &mut Finder| {
        let painter = Painter::new(colors, opts.resolve(style));
        if let Some(img) = rivet_look::icons::render_svg(rivet_icons::theme::preview(finder, &painter, name).as_bytes(), px) {
            out.push((slot, img));
        }
    };
    for (i, n) in STRIP.iter().enumerate() {
        put(("strip".into(), i), o, n, &mut finder);
    }
    for (row, values, _) in rows(o) {
        for v in values {
            let opts = with(o, row, v.as_deref());
            let names = if row == "folders" { CARD_FILES } else { CARD };
            for (i, n) in names.iter().enumerate() {
                put((format!("{row}/{}", v.as_deref().unwrap_or("match")), i), &opts, n, &mut finder);
            }
        }
    }
    out
}

impl State {
    fn refresh(&mut self, ctx: &egui::Context, style: Style, colors: Colors) {
        if self.options.is_none() {
            // Checks show it on, with the choices RIVET_SHELL_DYNAMIC_ICONS names (`shape=circle;apps=tinted`).
            self.options = Some(if checking() {
                let given = std::env::var("RIVET_SHELL_DYNAMIC_ICONS").unwrap_or_default().replace(';', "\n");
                Options { on: true, ..Options::from_settings(&rivet_xdg::settings::Settings::parse(&given)) }
            } else {
                Options::load()
            });
        }
        if let Some(rx) = &self.drawing
            && let Ok((key, pics)) = rx.try_recv()
        {
            self.drawing = None;
            for (slot, img) in pics {
                let name = format!("dyn-icon-{}-{}", slot.0, slot.1);
                self.textures.insert(slot, ctx.load_texture(name, img, egui::TextureOptions::LINEAR));
            }
            self.key = key;
        }
        let Some(o) = self.options.clone() else { return };
        let px = (34.0 * ctx.pixels_per_point()).round() as u32;
        let key = format!("{o:?}{}{}{px}", style.name(), colors.key());
        if key == self.key || self.drawing.is_some() {
            return;
        }
        let (tx, rx) = channel();
        self.drawing = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let pics = draw_all(&o, style, colors, px);
            let _ = tx.send((key, pics));
            ctx.request_repaint();
        });
    }

    fn save(&mut self, o: Options) {
        self.options = Some(o.clone());
        if checking() {
            return;
        }
        std::thread::spawn(move || {
            if let Err(e) = o.save() {
                eprintln!("rivet-shell: couldn't save the dynamic icons' settings: {e}");
            }
        });
    }
}

/// Up to three pictures on a well, side by side.
fn pictures(ui: &egui::Ui, state: &State, slot: &str, well: egui::Rect, side: f32) {
    let n = 3.0;
    let gap = (well.width() - side * n) / (n + 1.0);
    for i in 0..3 {
        if let Some(tex) = state.textures.get(&(slot.to_string(), i)) {
            let at = egui::pos2(well.left() + gap + i as f32 * (side + gap), well.center().y - side / 2.0);
            ui.painter().image(tex.id(), egui::Rect::from_min_size(at, Vec2::splat(side)), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        }
    }
}

/// One choice's card. True when clicked.
fn card(ui: &mut egui::Ui, state: &State, slot: &str, name: &str, under: &str, chosen: bool) -> bool {
    let v = ui.visuals().clone();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(150.0, 94.0), Sense::click());
    let resp = resp.role(Role::RadioButton, name).selected(chosen).on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    let card = v.faint_bg_color;
    let fill = if resp.hovered() { mix(card, v.text_color(), 0.06) } else { mix(card, v.text_color(), 0.03) };
    p.rect(r, r_md(), fill, if chosen { Stroke::new(2.0, v.selection.bg_fill) } else { Stroke::new(1.0, mix(card, v.text_color(), 0.16)) }, StrokeKind::Inside);
    let well = egui::Rect::from_min_size(r.min + Vec2::new(6.0, 6.0), Vec2::new(r.width() - 12.0, 42.0));
    pictures(ui, state, slot, well, 34.0);
    let p = ui.painter();
    p.text(egui::pos2(r.left() + 10.0, well.bottom() + 6.0), egui::Align2::LEFT_TOP, name, rivet_look::fonts::ui_font(13.0), v.text_color());
    if !under.is_empty() {
        p.text(egui::pos2(r.left() + 10.0, well.bottom() + 23.0), egui::Align2::LEFT_TOP, under, rivet_look::fonts::ui_font(11.5), v.weak_text_color());
    }
    resp.clicked()
}

impl SettingsApp {
    pub(super) fn dynamic_icons_section(&mut self, ui: &mut egui::Ui) {
        // Checks: RIVET_SHELL_SHOW=dynamic-icons scrolls the page to this card.
        if checking() && std::env::var("RIVET_SHELL_SHOW").as_deref() == Ok("dynamic-icons") {
            ui.scroll_to_cursor(Some(egui::Align::TOP));
        }
        let style = rivet_look::style::desktop();
        let colors = colors_of(ui, &crate::style::Roles::new(&self.look, &self.s));
        let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
        state.refresh(ui.ctx(), style, colors);
        let Some(mut o) = state.options.clone() else { return };
        // Simple keeps the shape; the finish, tile color and the rest follow the style until
        // Advanced sets them.
        let simple = self.s.settings_simple;
        section(ui, "Dynamic icons", &mut |ui| {
            let mut on = o.on;
            if controls::switch(ui, &mut on, t!("set-dynamic-icons-on")).changed() {
                o.on = on;
                state.save(o.clone());
            }
            hint(ui, t!("set-dynamic-icons-hint"));
            if !o.on {
                return;
            }
            ui.add_space(10.0);
            // The icons as they are now.
            let (strip, _) = ui.allocate_exact_size(Vec2::new(STRIP.len() as f32 * 46.0 + 12.0, 52.0), Sense::hover());
            ui.painter().rect_filled(strip, r_md(), ui.visuals().extreme_bg_color);
            for i in 0..STRIP.len() {
                if let Some(tex) = state.textures.get(&("strip".to_string(), i)) {
                    let at = egui::Rect::from_min_size(egui::pos2(strip.left() + 10.0 + i as f32 * 46.0, strip.center().y - 18.0), Vec2::splat(36.0));
                    ui.painter().image(tex.id(), at, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                }
            }
            let r = o.resolve(style);
            let mut new = None;
            for (row, values, chosen) in rows(&o) {
                if simple && row != "shape" {
                    continue;
                }
                ui.add_space(12.0);
                controls::subhead(
                    ui,
                    match row {
                        "shape" => t!("set-dynamic-icons-shape"),
                        "finish" => t!("set-dynamic-icons-finish"),
                        "tiles" => t!("set-dynamic-icons-tile-color"),
                        "apps" => t!("set-dynamic-icons-app-icons"),
                        _ => t!("set-dynamic-icons-folders-and-files"),
                    },
                );
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                    for v in &values {
                        let slot = format!("{row}/{}", v.as_deref().unwrap_or("match"));
                        let (name, under) = match v {
                            None => (t!("set-dynamic-icons-match-style"), word(row, None, &r)),
                            Some(v) => (word(row, Some(v), &r), ""),
                        };
                        if card(ui, &state, &slot, name, under, *v == chosen) && *v != chosen {
                            new = Some(with(&o, row, v.as_deref()));
                        }
                    }
                });
                if row == "finish" {
                    ui.add_space(8.0);
                    rivet_look::prefs::grid(ui, "shell-dynamic-icons-strength", |ui| {
                        ui.label(t!("set-dynamic-icons-strength"));
                        ui.horizontal(|ui| {
                            let mut pct = (r.strength * 100.0).round();
                            let resp = ui.add(egui::Slider::new(&mut pct, 0.0..=100.0).step_by(5.0).suffix("%"));
                            if resp.changed() {
                                o.strength = Some(pct / 100.0);
                                state.options = Some(o.clone());
                            }
                            // Written once the slider is let go, or at once from the keyboard.
                            if resp.drag_stopped() || (resp.changed() && !resp.dragged()) {
                                new = Some(o.clone());
                            }
                            if o.strength.is_some() && controls::reset(ui).clicked() {
                                new = Some(Options { strength: None, ..o.clone() });
                            }
                        });
                        ui.end_row();
                    });
                }
            }
            if let Some(n) = new {
                o = n.clone();
                state.save(n);
            }
        });
    }
}
