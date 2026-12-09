//! Preferences, laid out the same in every app and like Rivet Shell's Settings: a sidebar of
//! pages the window's full height, with a search field at its top when there are many, and the
//! page beside it under its title and a line on what it's for. The app keeps which page is open
//! and draws each page; this draws the rest.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};

use crate::a11y::{Access, Role};
use crate::fonts::ui_font;
use crate::palette::mix;
use crate::theme::{paint_selected, paint_tex, r_md, r_sm, r_xs};
use crate::windows::{self, WinState};

/// One page in the sidebar.
pub struct Tab<'a> {
    pub label: &'a str,
    pub icon: Option<&'a egui::TextureHandle>,
    /// Set apart from the pages above it by a gap, as About is.
    pub apart: bool,
    /// A small heading over this page, starting a group of pages.
    pub group: Option<&'a str>,
    /// What the page is for, on one line under its title.
    pub about: &'a str,
    /// More words the search finds the page by.
    pub keywords: &'a str,
}

impl<'a> Tab<'a> {
    pub fn new(label: &'a str, icon: Option<&'a egui::TextureHandle>) -> Self {
        Tab { label, icon, apart: false, group: None, about: "", keywords: "" }
    }

    pub fn about(self, about: &'a str) -> Self {
        Tab { about, ..self }
    }

    pub fn apart(self, apart: bool) -> Self {
        Tab { apart, ..self }
    }

    pub fn group(self, name: &'a str) -> Self {
        Tab { group: Some(name), ..self }
    }

    pub fn keywords(self, keywords: &'a str) -> Self {
        Tab { keywords, ..self }
    }

    fn matches(&self, query: &str) -> bool {
        let hay = format!("{} {} {} {}", self.label, self.about, self.keywords, self.group.unwrap_or("")).to_lowercase();
        query.split_whitespace().all(|w| hay.contains(w))
    }
}

pub struct Shown {
    /// False once it's closed, by its button or Esc.
    pub open: bool,
    /// The page picked in the sidebar this frame.
    pub picked: Option<usize>,
    /// Where the window is on screen.
    pub rect: Option<Rect>,
}

/// From this many pages, the sidebar has a search field.
pub const SEARCH_FROM: usize = 7;
const SIDEBAR_W: f32 = 212.0;

/// Draws Preferences as an in-app window on the page at `current`, with the page's title and
/// what it's for over it when `heading` is set (About draws its own).
pub fn show(ctx: &egui::Context, win: &mut WinState, tabs: &[Tab], current: usize, heading: bool, page: impl FnOnce(&mut egui::Ui)) -> Shown {
    let chrome = windows::Chrome { title: "Preferences".into(), icon: None, close: None, flush: true };
    let typing = ctx.memory(|m| m.focused().is_some());
    let id = window_id(win);
    let mut picked = None;
    let shown = windows::show_bare(ctx, win, &chrome, ctx.content_rect().shrink(6.0), Vec2::new(600.0, 400.0), |ui| {
        let r = ui.visuals().window_corner_radius;
        picked = layout(ui, id, tabs, current, heading, CornerRadius { nw: r.nw, sw: r.sw, ..Default::default() }, page);
    });
    let esc = !typing && ctx.input(|i| i.key_pressed(egui::Key::Escape)) && ctx.memory(|m| m.focused().is_none());
    Shown { open: shown.open && !esc, picked, rect: shown.rect }
}

fn window_id(win: &WinState) -> egui::Id {
    egui::Id::unique(("preferences", win.id))
}

/// Types `query` into the sidebar's search, for checks that show it.
pub fn set_search(ctx: &egui::Context, win: &WinState, query: &str) {
    ctx.data_mut(|d| d.insert_temp(window_id(win).with("search"), query.to_string()));
}

/// The sidebar and the page, filling `ui`: what [`show`] draws inside its window, for an app
/// whose settings are a view of its own window rather than a window. `corner` rounds the
/// sidebar's outer corners. Returns the page picked this frame.
pub fn layout(ui: &mut egui::Ui, id: egui::Id, tabs: &[Tab], current: usize, heading: bool, corner: CornerRadius, page: impl FnOnce(&mut egui::Ui)) -> Option<usize> {
    let v = ui.visuals().clone();
    let full_h = ui.available_height();
    let side = windows::sidebar_fill(&v);
    let mut picked = None;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        egui::Frame::NONE.fill(side).corner_radius(corner).inner_margin(egui::Margin { left: 12, right: 12, top: 14, bottom: 8 }).show(ui, |ui| {
            ui.set_width(SIDEBAR_W - 24.0);
            ui.set_min_height(full_h - 22.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                picked = sidebar(ui, id, tabs, current, side);
            });
        });
        ui.vertical(|ui| {
            // The title stays put and the page scrolls under it, clear of the close button.
            if heading && let Some(tab) = tabs.get(current) {
                egui::Frame::NONE.inner_margin(egui::Margin { left: 26, right: 52, top: 18, bottom: 0 }).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    title(ui, tab, current);
                });
            }
            egui::ScrollArea::vertical().id_salt(id.with(("page", current))).auto_shrink([false, false]).show(ui, |ui| {
                egui::Frame::NONE.inner_margin(egui::Margin { left: 26, right: 22, top: if heading { 0 } else { 18 }, bottom: 22 }).show(ui, |ui| {
                    ui.set_width(ui.available_width().max(360.0));
                    ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
                    ui.spacing_mut().button_padding = Vec2::new(10.0, 4.0);
                    page(ui);
                });
            });
        });
    });
    picked
}

/// The pages, in their groups, or those the search finds.
fn sidebar(ui: &mut egui::Ui, id: egui::Id, tabs: &[Tab], current: usize, side: Color32) -> Option<usize> {
    let mut picked = None;
    let qid = id.with("search");
    let mut query: String = ui.data(|d| d.get_temp(qid)).unwrap_or_default();
    let mut enter = false;
    if tabs.len() >= SEARCH_FROM {
        let field = search_field(ui, qid.with("field"), &mut query);
        enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.data_mut(|d| d.insert_temp(qid, query.clone()));
        ui.add_space(10.0);
    }
    let q = query.trim().to_lowercase();
    egui::ScrollArea::vertical().id_salt(id.with("pages")).auto_shrink([false, false]).show(ui, |ui| {
        if q.is_empty() {
            for (i, tab) in tabs.iter().enumerate() {
                if tab.apart {
                    ui.add_space(14.0);
                }
                if let Some(name) = tab.group {
                    group_label(ui, name);
                }
                if row(ui, tab, i == current, side) {
                    picked = Some(i);
                }
            }
            return;
        }
        let hits: Vec<usize> = (0..tabs.len()).filter(|i| tabs[*i].matches(&q)).collect();
        if hits.is_empty() {
            ui.add_space(6.0);
            ui.label(egui::RichText::new("No pages match").size(12.5).color(ui.visuals().weak_text_color()));
        }
        if enter && let Some(first) = hits.first() {
            picked = Some(*first);
        }
        for i in hits {
            if row(ui, &tabs[i], i == current, side) {
                picked = Some(i);
            }
        }
    });
    picked
}

/// A small heading over a group of pages, as Shell's Settings has.
fn group_label(ui: &mut egui::Ui, name: &str) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    ui.painter().text(Pos2::new(r.left() + 12.0, r.bottom() - 9.0), egui::Align2::LEFT_CENTER, name.to_uppercase(), ui_font(10.5), ui.visuals().weak_text_color().gamma_multiply(0.8));
}

/// One page in the sidebar: its symbol in the accent color (the text's on the chosen page),
/// and its name. True when it's clicked.
fn row(ui: &mut egui::Ui, tab: &Tab, sel: bool, side: Color32) -> bool {
    let v = ui.visuals().clone();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
    let resp = resp.role(Role::Tab, tab.label).selected(sel);
    let fg = if sel {
        paint_selected(ui.painter(), r, r_md(), &v, side, true)
    } else {
        if resp.hovered() {
            ui.painter().rect_filled(r, r_md(), mix(side, v.text_color(), 0.07));
        }
        v.text_color()
    };
    if let Some(t) = tab.icon {
        paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(r.left() + 21.0, r.center().y), Vec2::splat(16.0)), if sel { fg } else { v.selection.bg_fill });
    }
    ui.painter().text(Pos2::new(r.left() + 42.0, r.center().y), egui::Align2::LEFT_CENTER, tab.label, ui_font(13.5), fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// The page's title and what it's for; in Retro, on a sticker in the page's own color.
fn title(ui: &mut egui::Ui, tab: &Tab, index: usize) {
    let v = ui.visuals().clone();
    if crate::theme::retro() {
        let (line, shade) = (crate::theme::retro_strong(&v), crate::theme::retro_ink(&v));
        let fill = crate::style::drawn(ui.ctx()).bold(index);
        let on = crate::ink::on(fill);
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 84.0), Sense::hover());
        let card = Rect::from_min_size(r.min, r.size() - Vec2::new(8.0, 8.0));
        let p = ui.painter();
        let dots = crate::ink::Halftone { dot: mix(fill, crate::ink::INK, 0.4), spacing: 10.0, from: -0.8, to: 1.0, toward: Vec2::new(1.0, 0.25) };
        crate::ink::halftone_sticker(p, card, &crate::ink::Sticker { fill, ink: line, shadow: shade, radius: r_md() as f32, tilt: 0.0, lift: 5.0, line: 2.0 }, &dots);
        let x = if let Some(t) = tab.icon {
            paint_tex(p, t, Rect::from_center_size(Pos2::new(card.left() + 36.0, card.center().y), Vec2::splat(30.0)), on);
            card.left() + 68.0
        } else {
            card.left() + 24.0
        };
        if tab.about.is_empty() {
            p.text(Pos2::new(x, card.center().y), egui::Align2::LEFT_CENTER, tab.label, crate::ink::heavy(22.0), on);
        } else {
            p.text(Pos2::new(x, card.center().y - 11.0), egui::Align2::LEFT_CENTER, tab.label, crate::ink::heavy(22.0), on);
            p.text(Pos2::new(x, card.center().y + 13.0), egui::Align2::LEFT_CENTER, tab.about, ui_font(12.5), on);
        }
        ui.add_space(18.0);
        return;
    }
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.add(egui::Label::new(egui::RichText::new(tab.label).size(21.0).strong()).selectable(false));
        if !tab.about.is_empty() {
            ui.add(egui::Label::new(egui::RichText::new(tab.about).size(12.5).color(v.weak_text_color())).selectable(false).truncate());
        }
    });
    ui.add_space(18.0);
}

/// The sidebar's search field. Escape clears it.
fn search_field(ui: &mut egui::Ui, id: egui::Id, query: &mut String) -> egui::Response {
    let v = ui.visuals().clone();
    let focused = ui.memory(|m| m.has_focus(id));
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
    let fill = if focused { v.extreme_bg_color } else { mix(v.extreme_bg_color, v.text_color(), 0.04) };
    ui.painter().rect_filled(r, r_sm(), fill);
    let stroke = if focused { Stroke::new(1.5, v.selection.bg_fill) } else { Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.14)) };
    ui.painter().rect_stroke(r, r_sm(), stroke, egui::StrokeKind::Inside);
    let (c, s) = (Pos2::new(r.left() + 15.0, r.center().y), Stroke::new(1.5, v.weak_text_color()));
    ui.painter().circle_stroke(c + Vec2::new(-1.5, -1.5), 4.5, s);
    ui.painter().line_segment([c + Vec2::new(1.8, 1.8), c + Vec2::new(5.0, 5.0)], s);
    let clear = !query.is_empty();
    let text_r = Rect::from_min_max(Pos2::new(r.left() + 28.0, r.top()), Pos2::new(r.right() - if clear { 26.0 } else { 8.0 }, r.bottom()));
    let edit = egui::TextEdit::singleline(query).id(id).frame(egui::Frame::NONE).hint_text("Search preferences").font(egui::FontId::new(13.0, egui::FontFamily::Proportional)).align(egui::Align2::LEFT_CENTER).desired_width(text_r.width());
    let resp = ui.put(text_r, edit).accessible_name("Search preferences");
    if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        query.clear();
    }
    if clear {
        let xr = Rect::from_center_size(Pos2::new(r.right() - 14.0, r.center().y), Vec2::splat(20.0));
        let x = ui.interact(xr, id.with("clear"), Sense::click()).role(Role::Button, "Clear search");
        if x.hovered() {
            ui.painter().circle_filled(xr.center(), 9.0, mix(fill, v.text_color(), 0.12));
        }
        let (c, s) = (xr.center(), Stroke::new(1.5, v.weak_text_color()));
        ui.painter().line_segment([c + Vec2::new(-3.5, -3.5), c + Vec2::new(3.5, 3.5)], s);
        ui.painter().line_segment([c + Vec2::new(3.5, -3.5), c + Vec2::new(-3.5, 3.5)], s);
        if x.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Clear").clicked() {
            query.clear();
            ui.memory_mut(|m| m.request_focus(id));
        }
    }
    resp
}

/// A group of settings on a card, under its title; in Retro, the title on a tag.
pub fn card(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    if crate::theme::retro() {
        let i = title.bytes().map(usize::from).sum::<usize>();
        crate::ink::tag_heading(ui, title, 13.5, crate::style::drawn(ui.ctx()).bold(i), i);
        ui.add_space(8.0);
    } else {
        ui.label(egui::RichText::new(title).strong().size(15.0));
        ui.add_space(6.0);
    }
    egui::Frame::NONE.fill(ui.visuals().faint_bg_color).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(20, 18)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        body(ui);
    });
    ui.add_space(28.0);
}

/// The Appearance page every app shows, as cards: the style, following the desktop's colors, and
/// light or dark, the accent and the text size when it doesn't. `palette` is `LiveLook::palette`.
/// True when something changed, for the app to save its settings.
pub fn appearance(ui: &mut egui::Ui, palette: Option<&crate::palette::Palette>, a: &mut crate::live::Appearance) -> bool {
    use crate::theme::{ACCENTS, Mode};
    let before = *a;
    let weak = ui.visuals().weak_text_color();
    card(ui, "Style", |ui| {
        crate::style::choice(ui, &mut a.style);
    });
    card(ui, "Desktop colors", |ui| {
        ui.checkbox(&mut a.follow_desktop_colors, "Follow desktop colors");
        if let (Some(p), true) = (palette, crate::palette::follows(palette, a.follow_desktop_colors)) {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for c in [p.accent, p.window_bg, p.view_bg, p.window_fg].into_iter().flatten() {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    ui.painter().rect_filled(r, r_xs(), c);
                    ui.painter().rect_stroke(r, r_xs(), Stroke::new(1.0, weak), egui::StrokeKind::Inside);
                }
                ui.label(egui::RichText::new(p.source_label()).small().color(weak));
            });
        }
    });
    let manual = crate::palette::shown(palette, a.follow_desktop_colors).is_none();
    card(ui, "Colors", |ui| {
        grid(ui, "rivet-appearance", |ui| {
            ui.label("Light or dark");
            ui.add_enabled_ui(manual, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut a.mode, Mode::System, "Follow System");
                    ui.selectable_value(&mut a.mode, Mode::Light, "Light");
                    ui.selectable_value(&mut a.mode, Mode::Dark, "Dark");
                });
            });
            ui.end_row();
            ui.label("Accent");
            ui.add_enabled_ui(manual, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (c, name) in ACCENTS {
                        let (r, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                        let col = Color32::from_rgb(c[0], c[1], c[2]);
                        ui.painter().circle_filled(r.center(), 9.0, if manual { col } else { col.gamma_multiply(0.4) });
                        if a.accent == c {
                            ui.painter().circle_stroke(r.center(), 11.0, Stroke::new(2.0, ui.visuals().strong_text_color()));
                        }
                        if resp.role(Role::RadioButton, name).selected(a.accent == c).on_hover_text(name).clicked() && manual {
                            a.accent = c;
                        }
                    }
                });
            });
            ui.end_row();
            ui.label("Text size");
            ui.horizontal(|ui| {
                if ui.selectable_label(a.text_size == 0.0, "Like the Desktop").clicked() {
                    a.text_size = 0.0;
                }
                for (pt, label) in [(12.5, "Small"), (13.5, "Medium"), (15.0, "Large")] {
                    if ui.selectable_label(a.text_size == pt, label).clicked() {
                        a.text_size = pt;
                    }
                }
            });
            ui.end_row();
        });
        if !manual {
            ui.add_space(10.0);
            ui.add(egui::Label::new(egui::RichText::new("Your desktop colors are in charge. Turn off Follow desktop colors to choose here.").small().color(weak)).wrap());
        }
    });
    *a != before
}

/// The About page every app shows, last in Preferences' sidebar (`Tab::apart`, with no heading):
/// the app's icon, name and version, one line on what it is, and a link to its source.
pub fn about(ui: &mut egui::Ui, icon: Option<&egui::TextureHandle>, name: &str, version: &str, line: &str) {
    let weak = ui.visuals().weak_text_color();
    ui.vertical_centered(|ui| {
        ui.add_space(24.0);
        if let Some(t) = icon {
            ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(96.0)));
        }
        ui.add_space(10.0);
        ui.label(egui::RichText::new(name).size(22.0).strong());
        ui.label(egui::RichText::new(format!("Version {version}")).color(weak));
        ui.add_space(14.0);
        ui.label(line);
        ui.label(egui::RichText::new("No GTK or Qt.").color(weak));
        ui.add_space(14.0);
        ui.hyperlink_to("Source code", "https://github.com/rivetsoft/apps");
    });
}

/// A card's settings in two columns: each one's name, then its control.
pub fn grid(ui: &mut egui::Ui, id: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Grid::new(id).num_columns(2).spacing([24.0, 14.0]).min_col_width(120.0).show(ui, body);
}

/// The Keyboard page's rows: what each key does, and the key.
pub fn keys(ui: &mut egui::Ui, id: &str, keys: &[(&str, &str)]) {
    grid(ui, id, |ui| {
        for (what, k) in keys {
            ui.label(*what);
            egui::Frame::NONE.fill(ui.visuals().extreme_bg_color).corner_radius(r_xs()).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
                ui.label(egui::RichText::new(*k).monospace());
            });
            ui.end_row();
        }
    });
}
