//! The anatomy pictures: scenes drawn first, then laid out side by side or in cells with each
//! shared part outlined, numbered and named with the API that draws it.

use std::path::Path;

use eframe::egui::{self, Color32, FontId, Pos2, Rect, Stroke, Vec2, pos2, vec2};
use rivet_look::fonts::ui_font;

use crate::scenes::{self, Page, Win};
use crate::stage::{self, Draw, Input, Run};

/// Every numbered part: its name and the API that draws it.
pub const PARTS: &[(u8, &str, &str)] = &[
    (1, "Menu bar", "rivet_menu::Menus::draw. The same menus are the hamburger and the panel's App Menu"),
    (2, "Toolbar and glyph buttons", "toolbar::panel, toolbar::icon_button(ui, Glyph::Back, …)"),
    (3, "Search box", "search::SearchBox::new(&mut query, id, \"Search\")"),
    (4, "Sidebar rows", "sidebar::row in sidebar::NAV_WIDTH (220); trees in TREE_WIDTH (260)"),
    (5, "Sortable header", "list::header(ui, &columns, &mut sort)"),
    (6, "List rows", "list::Row: tint-and-border selection, .tree(depth, open) for disclosure"),
    (7, "Status bar with Undo", "status::bar(ui, &lines), Line::undo; status::Lines times them"),
    (8, "Preferences sidebar", "prefs::show: the window's full height, search from seven pages"),
    (9, "Page title", "prefs::Tab::new(label, icon).about(line)"),
    (10, "Keyboard page", "prefs::card(ui, \"Keys\", |ui| prefs::keys(ui, id, KEYS))"),
    (11, "In-app window", "windows::show_bare: drag, resize, Esc closes"),
    (12, "Appearance page and cards", "prefs::appearance(ui, palette, &mut look), prefs::card"),
    (13, "Hamburger and menu tips", "rivet_menu::hamburger(ui, \"Menu\", |m| …), Menus::item_tip"),
    (14, "Question that deletes", "dialog::confirm with Question::danger: Delete and Keep It"),
    (15, "Three answers", "dialog::choose(ctx, id, &question, \"Don't Save\")"),
    (16, "Toast with Undo", "status::toast(ctx, id, &[Line::undo(…)])"),
    (17, "Empty page", "empty::page(ui, icon, title, line, action)"),
    (18, "About", "prefs::about(ui, icon, name, version, line)"),
];

struct Part {
    name: &'static str,
    size: [f32; 2],
    draw: Draw,
    input: Vec<Input>,
    /// In cells: the number the whole cell gets.
    number: Option<u8>,
}

/// One anatomy picture.
pub struct Picture {
    pub name: &'static str,
    title: &'static str,
    parts: Vec<Part>,
    cells: bool,
}

fn part(name: &'static str, size: [f32; 2], draw: Draw, input: Vec<Input>, number: Option<u8>) -> Part {
    Part { name, size, draw, input, number }
}

pub fn pictures(run: &Run) -> Vec<Picture> {
    let window = Picture { name: "app-anatomy", title: "A Rivet app window", parts: vec![part("window", [960.0, 540.0], scenes::window(Win { menubar: true, status: true, marks: true, ..Win::default() }), vec![], None)], cells: false };
    if run.retro {
        return vec![window];
    }
    let cell = [612.0, 452.0];
    vec![
        window,
        Picture { name: "app-anatomy-prefs", title: "Preferences, the same in every app", parts: vec![part("prefs-keyboard", cell, scenes::preferences(Page::Keyboard, true), vec![], None), part("prefs-appearance", cell, scenes::preferences(Page::Appearance, true), vec![], None)], cells: false },
        Picture {
            name: "app-anatomy-states",
            title: "Asking and telling",
            parts: vec![
                part("hamburger", cell, scenes::window(Win { hamburger: true, ..Win::default() }), vec![Input::Click(10, "menu"), Input::Hover(20, "tip")], Some(13)),
                part("danger", cell, scenes::danger(), vec![], Some(14)),
                part("choose", cell, scenes::choose(), vec![], Some(15)),
                part("toast", cell, scenes::toast(), vec![], Some(16)),
                part("empty", cell, scenes::window(Win { empty: true, ..Win::default() }), vec![], Some(17)),
                part("about", cell, scenes::preferences(Page::About, false), vec![], Some(18)),
            ],
            cells: true,
        },
    ]
}

const PAD: f32 = 28.0;
const GAP: f32 = 28.0;
const TOP: f32 = 78.0;
const ENTRY: f32 = 80.0;
/// The room left of a window for its numbers.
const GUTTER: f32 = 52.0;
const CAPTION: f32 = 62.0;

fn callout(light: bool) -> Color32 {
    if light { Color32::from_rgb(0xd9, 0x8e, 0x04) } else { Color32::from_rgb(0xf6, 0xc3, 0x42) }
}

fn badge(p: &egui::Painter, c: Pos2, n: u8, light: bool) {
    p.circle_filled(c, 15.0, callout(light));
    p.text(c, egui::Align2::CENTER_CENTER, n.to_string(), ui_font(16.0), Color32::from_rgb(0x24, 0x12, 0x1b));
}

fn entry(p: &egui::Painter, at: Pos2, width: f32, n: u8, v: &egui::Visuals, light: bool) {
    let Some((_, name, api)) = PARTS.iter().find(|(k, _, _)| *k == n) else { return };
    badge(p, at + vec2(15.0, 13.0), n, light);
    p.text(at + vec2(42.0, 0.0), egui::Align2::LEFT_TOP, *name, ui_font(19.0), v.strong_text_color());
    let g = p.layout(api.to_string(), FontId::monospace(13.5), v.text_color(), width - 42.0);
    p.galley(at + vec2(42.0, 27.0), g, v.text_color());
}

/// Draw the picture's scenes into `parts`, then the picture into `out`.
pub fn make(run: &Run, parts: &Path, picture: Picture, out: &Path) {
    let mut drawn = Vec::new();
    for p in picture.parts {
        let file = parts.join(format!("{}.png", p.name));
        let marks = stage::shoot(run, p.size, &file, p.draw, p.input);
        drawn.push((file, Vec2::from(p.size), marks, p.number));
    }
    let light = run.light;
    let title = picture.title;
    let (size, places): ([f32; 2], Vec<Pos2>) = if picture.cells {
        let w = drawn[0].1;
        let places = (0..drawn.len()).map(|i| pos2(PAD + (i % 2) as f32 * (w.x + GAP), TOP + CAPTION + (i / 2) as f32 * (w.y + CAPTION + GAP))).collect();
        let rows = drawn.len().div_ceil(2) as f32;
        ([PAD * 2.0 + w.x * 2.0 + GAP, TOP + rows * (w.y + CAPTION + GAP) + PAD - GAP], places)
    } else {
        let mut x = PAD;
        let places = drawn
            .iter()
            .map(|d| {
                let at = pos2(x + GUTTER, TOP);
                x += GUTTER + d.1.x + GAP;
                at
            })
            .collect();
        let width = x - GAP + PAD;
        let numbers = drawn.iter().flat_map(|d| d.2.iter().map(|m| m.0)).collect::<std::collections::BTreeSet<_>>().len();
        let height = drawn.iter().map(|d| d.1.y).fold(0.0, f32::max);
        ([width, TOP + height + GAP + numbers.div_ceil(2) as f32 * ENTRY + PAD], places)
    };
    let mut textures: Option<Vec<Option<egui::TextureHandle>>> = None;
    let draw: Draw = Box::new(move |st, ui| {
        let v = st.ctx.global_style().visuals.clone();
        let tex = textures.get_or_insert_with(|| drawn.iter().map(|d| std::fs::read(&d.0).ok().and_then(|b| rivet_kit::png_image(&b)).map(|img| st.ctx.load_texture(d.0.display().to_string(), img, egui::TextureOptions::LINEAR))).collect());
        let back = rivet_look::palette::mix(v.panel_fill, v.extreme_bg_color, 0.5);
        egui::CentralPanel::no_frame().frame(egui::Frame::NONE.fill(back)).show(ui, |ui| {
            let p = ui.painter();
            p.text(pos2(PAD, 30.0), egui::Align2::LEFT_CENTER, title, ui_font(28.0), v.strong_text_color());
            let line = Stroke::new(2.5, callout(light));
            let mut numbers = std::collections::BTreeSet::new();
            for (i, (_, size, marks, number)) in drawn.iter().enumerate() {
                let at = places[i];
                let r = Rect::from_min_size(at, *size);
                if let Some(t) = &tex[i] {
                    p.image(t.id(), r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
                }
                p.rect_stroke(r.expand(1.0), rivet_look::theme::r_md(), Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color), egui::StrokeKind::Outside);
                if let Some(n) = number {
                    entry(p, pos2(at.x, at.y - CAPTION + 6.0), size.x, *n, &v, light);
                }
                // The numbers stand in the gutter left of the window, top to bottom, each with a
                // line to its part, so none covers what it names.
                let mut sorted: Vec<(u8, Rect)> = marks.iter().map(|(n, m)| (*n, m.translate(at.to_vec2()).intersect(r))).collect();
                sorted.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
                let mut y = r.top() - 40.0;
                for (n, m) in sorted {
                    p.rect_stroke(m.shrink(1.0), 4.0, line, egui::StrokeKind::Inside);
                    numbers.insert(n);
                    // A part inside the window has its number just left of it.
                    if m.left() - r.left() > 8.0 {
                        badge(p, pos2(m.left() - 16.0, (m.top() + 14.0).min(m.center().y)), n, light);
                        continue;
                    }
                    y = (m.top() + 14.0).max(y + 34.0);
                    let c = pos2(r.left() - GUTTER / 2.0 - 4.0, y);
                    let to = pos2(m.left() + 1.0, y.clamp(m.top() + 4.0, m.bottom() - 4.0));
                    p.line_segment([c, to], Stroke::new(1.5, callout(light)));
                    badge(p, c, n, light);
                }
            }
            let top = places.iter().zip(&drawn).map(|(a, d)| a.y + d.1.y).fold(0.0, f32::max) + GAP;
            let col = (ui.max_rect().width() - PAD * 2.0 - GAP) / 2.0;
            let half = numbers.len().div_ceil(2);
            for (i, n) in numbers.iter().enumerate() {
                let at = pos2(PAD + (i / half) as f32 * (col + GAP), top + (i % half) as f32 * ENTRY);
                entry(p, at, col, *n, &v, light);
            }
        });
    });
    stage::shoot(run, size, out, draw, vec![]);
}
