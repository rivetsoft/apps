//! The scenes: a sample app window made of the shared parts, Preferences, the dialogs and states,
//! and one scene per component. Sample data only: nothing of anyone's own.

use eframe::egui::{self, Rect, Vec2, pos2, vec2};
use rivet_look::glyphs::{self, Glyph};
use rivet_look::list::{self, Column, Lead, Row};
use rivet_look::status::{self, Line};
use rivet_look::toolbar::{self, BUTTON, GROUP_GAP, SPACING};
use rivet_look::windows::WinState;
use rivet_look::{dialog, empty, prefs, search, sidebar, tabs, widgets};
use rivet_menu::Menus;

use crate::stage::{Draw, Input, Run, Stage};

/// One picture in the component gallery.
pub struct Component {
    pub name: &'static str,
    pub size: [f32; 2],
    pub draw: Draw,
    pub input: Vec<Input>,
}

/// What the sample window shows.
#[derive(Clone, Copy, Default)]
pub struct Win {
    pub menubar: bool,
    pub status: bool,
    pub empty: bool,
    pub hamburger: bool,
    /// Number its parts for the anatomy picture.
    pub marks: bool,
}

/// The sample app's menus, written once as every app writes them.
pub fn menus(m: &mut Menus) {
    m.menu("File", |m| {
        m.item("New Window", "Ctrl+N", true);
        m.item("New Folder", "Shift+Ctrl+N", true);
        m.separator();
        m.item("Open in Terminal", "", true);
        m.separator();
        m.item("Close Window", "Ctrl+W", true);
        m.item("Quit", "Ctrl+Q", true);
    });
    m.menu("Edit", |m| {
        m.item("Undo", "Ctrl+Z", true);
        m.separator();
        m.item("Cut", "Ctrl+X", true);
        m.item("Copy", "Ctrl+C", true);
        m.item("Paste", "Ctrl+V", false);
        m.separator();
        m.item("Preferences", "Ctrl+,", true);
    });
    m.menu("View", |m| {
        m.check("Show Hidden Files", "Ctrl+H", false);
        m.check("Show Sidebar", "F9", true);
        m.separator();
        m.radio("Icons", "Ctrl+1", false);
        m.radio("List", "Ctrl+2", true);
    });
    m.menu("Help", |m| {
        m.item_tip("Report a Problem", "", true, "Opens the issue page in your web browser");
        m.item("About", "", true);
    });
}

/// The hamburger's rows, with a tip on the last one and the pointer resting there.
fn hamburger_rows(m: &mut Menus, tip: &mut Option<Rect>) {
    m.item("New Folder", "Shift+Ctrl+N", true);
    m.item("Open in Terminal", "", true);
    m.separator();
    m.check("Show Hidden Files", "Ctrl+H", false);
    m.check("Show Sidebar", "F9", true);
    m.separator();
    m.item("Preferences", "Ctrl+,", true);
    m.item_tip("Report a Problem", "", true, "Opens the issue page in your web browser");
    if let Some(ui) = m.ui() {
        let r = ui.min_rect();
        *tip = Some(Rect::from_min_max(pos2(r.left() + 12.0, r.bottom() - 16.0), pos2(r.left() + 80.0, r.bottom() - 6.0)));
    }
}

fn toolbar_row(st: &mut Stage, ui: &mut egui::Ui, query: &mut String, hamburger: bool) {
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = SPACING;
        let first = toolbar::icon_button(ui, Glyph::Sidebar, "", "Hide the sidebar (F9)", true, false, true, BUTTON).rect;
        toolbar::icon_button(ui, Glyph::Back, "", "Back", true, false, true, BUTTON);
        toolbar::icon_button(ui, Glyph::Forward, "", "Forward", false, false, true, BUTTON);
        toolbar::icon_button(ui, Glyph::Up, "", "Up", true, false, true, BUTTON);
        ui.add_space(GROUP_GAP);
        toolbar::icon_button(ui, Glyph::Add, "", "New folder", true, false, true, BUTTON);
        let last = toolbar::icon_button(ui, Glyph::Refresh, "", "Reload", true, false, true, BUTTON).rect;
        st.spot("glyphs", first.union(last));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if hamburger {
                let mut tip = None;
                let r = rivet_menu::hamburger(ui, "Menu", |m| hamburger_rows(m, &mut tip)).rect;
                st.spot("menu", r);
                if let Some(t) = tip {
                    st.spot("tip", t);
                }
            }
            let narrow = ui.available_width() < 420.0;
            let r = search::SearchBox::new(query, "search", "Search").width(if narrow { 150.0 } else { 240.0 }).show(ui).response.rect;
            st.spot("search", r);
        });
    });
}

/// The sample list: a sortable header, a tree with one folder open, one row selected.
fn files(st: &mut Stage, ui: &mut egui::Ui, open: &mut [bool; 2], sort: &mut list::Sort<u8>, marks: bool) {
    let folder = st.symbol(&["folder-symbolic"]);
    let w = ui.available_width();
    let cols = [Column { title: "Name", width: w - 130.0, sort: Some(0u8) }, Column { title: "Size", width: 130.0, sort: Some(1u8) }];
    let head = ui.scope(|ui| list::header(ui, &cols, sort)).response.rect;
    let rows = ui
        .scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let lead = folder.as_ref().map_or(Lead::None, Lead::Symbol);
            let [projects, photos] = open;
            Row::new("Projects").lead(lead).detail("3 items").tree(0, Some(projects)).stripe(0).show(ui);
            if *projects {
                Row::new("Garden plan.pdf").detail("1.2 MB").tree(1, None).stripe(1).show(ui);
                Row::new("Kitchen shelves.svg").detail("84 KB").tree(1, None).selected(true).stripe(2).show(ui);
                Row::new("Budget 2027.ods").detail("26 KB").tree(1, None).stripe(3).show(ui);
            }
            Row::new("Photos").lead(lead).detail("128 items").tree(0, Some(photos)).stripe(4).show(ui);
            Row::new("Recipes").lead(lead).detail("12 items").tree(0, None).stripe(5).show(ui);
            Row::new("Reading list.md").detail("3 KB").tree(0, None).stripe(6).show(ui);
            Row::new("Train times.txt").detail("1 KB").tree(0, None).stripe(7).show(ui);
        })
        .response
        .rect;
    st.spot("row", Rect::from_min_size(rows.min + vec2(40.0, 4.0), vec2(80.0, 20.0)));
    if marks {
        st.mark(5, head);
        st.mark(6, rows);
    }
}

fn places(st: &mut Stage, ui: &mut egui::Ui) {
    let names: [(&str, &[&str], &str); 5] = [("Home", &["user-home-symbolic"], ""), ("Documents", &["folder-symbolic"], "24"), ("Recent", &["document-open-recent-symbolic"], ""), ("Starred", &["starred-symbolic"], "5"), ("Trash", &["user-trash-symbolic"], "")];
    let icons: Vec<_> = names.iter().map(|(_, i, _)| st.symbol(i)).collect();
    sidebar::heading(ui, "Places");
    for (i, (name, _, count)) in names.iter().enumerate() {
        sidebar::row(ui, icons[i].as_ref(), name, count, i == 1);
    }
    let computer = st.symbol(&["computer-symbolic"]);
    let network = st.symbol(&["network-workgroup-symbolic"]);
    sidebar::heading(ui, "Devices");
    sidebar::row(ui, computer.as_ref(), "This Computer", "", false);
    sidebar::row(ui, network.as_ref(), "Network", "", false);
}

/// The sample app's window, top to bottom as every app lays it out.
pub fn window(w: Win) -> Draw {
    let mut sort = list::Sort { key: 0u8, descending: false };
    let mut open = [true, false];
    let mut query = String::new();
    Box::new(move |st, ui| {
        let v = st.ctx.global_style().visuals.clone();
        if w.menubar {
            let bar = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(6, 2));
            let r = egui::Panel::top("menubar")
                .show_separator_line(false)
                .frame(bar)
                .show(ui, |ui| {
                    egui::MenuBar::new().ui(ui, |ui| menus(&mut Menus::draw(ui)));
                })
                .response
                .rect;
            st.spot("file-menu", Rect::from_min_size(r.min + vec2(8.0, 2.0), vec2(26.0, r.height() - 4.0)));
            if w.marks {
                st.mark(1, r);
            }
        }
        let tb = toolbar::panel("toolbar", v.panel_fill).show(ui, |ui| toolbar_row(st, ui, &mut query, w.hamburger)).response.rect;
        if w.marks {
            st.mark(2, tb);
            if let Some(r) = st.spots.get("search").copied() {
                st.mark(3, Rect::from_min_max(r.min - vec2(36.0, 4.0), r.max + vec2(8.0, 4.0)));
            }
        }
        if w.status {
            let r = egui::Panel::bottom("status")
                .show_separator_line(false)
                .frame(status::frame(&v))
                .show(ui, |ui| {
                    status::bar(ui, &[Line::undo("Moved “Old drafts” to the trash")]);
                })
                .response
                .rect;
            if w.marks {
                st.mark(7, r);
            }
        }
        let side = egui::Panel::left("sidebar").show_separator_line(false).resizable(false).exact_size(sidebar::NAV_WIDTH).frame(sidebar::frame(&v)).show(ui, |ui| places(st, ui)).response.rect;
        if w.marks {
            st.mark(4, side);
        }
        let (outer, inner) = toolbar::inset(&v, toolbar::Around { left: true, right: false, bottom: w.status });
        egui::CentralPanel::no_frame().frame(outer).show(ui, |ui| {
            inner.inner_margin(egui::Margin { left: if w.marks { 30 } else { 10 }, right: 10, top: 10, bottom: 10 }).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                if w.empty {
                    let icon = st.icons.symbolic(&st.ctx, "folder-symbolic", 96 * 2);
                    empty::page(ui, icon.as_ref(), "No files here", "Drop files here, or make a folder.", "New Folder");
                } else {
                    files(st, ui, &mut open, &mut sort, w.marks);
                }
            });
        });
    })
}

/// Rivet's own icon for a new app, for the About page.
const ICON: &str = include_str!("../../lib/new-app/data/{{program}}.svg.in");

const KEYS: &[(&str, &str)] = &[("New folder", "Shift+Ctrl+N"), ("Find", "Ctrl+F"), ("Show or hide the sidebar", "F9"), ("Preferences", "Ctrl+,"), ("Close Preferences or a dialog", "Esc"), ("Quit", "Ctrl+Q")];

/// Which Preferences page a scene shows.
#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Appearance,
    Keyboard,
    About,
}

/// Preferences in its in-app window, with seven pages so its search shows.
pub fn preferences(page: Page, marks: bool) -> Draw {
    let mut win = WinState::new(7, vec2(600.0, 440.0));
    win.pos = Some(pos2(6.0, 6.0));
    let mut icon: Option<Option<egui::TextureHandle>> = None;
    Box::new(move |st, ui| {
        let v = st.ctx.global_style().visuals.clone();
        egui::CentralPanel::no_frame().frame(egui::Frame::NONE.fill(v.panel_fill)).show(ui, |_| {});
        let names: [(&str, &[&str], &str); 7] = [
            ("General", &["preferences-system-symbolic"], "How the app behaves"),
            ("Appearance", &["preferences-desktop-appearance-symbolic"], "Colors, style and text size"),
            ("Views", &["view-grid-symbolic"], "Icons, list and columns"),
            ("Keyboard", &[], "Keys and what they do"),
            ("Sync", &["view-refresh-symbolic"], "Burrow Bubble"),
            ("Advanced", &["rivet-sliders"], "Rarely changed"),
            ("About", &[], ""),
        ];
        let icons: Vec<_> = names.iter().map(|(_, i, _)| if i.is_empty() { None } else { st.symbol(i) }).collect();
        let tabs: Vec<prefs::Tab> = names.iter().zip(&icons).map(|((label, _, about), icon)| prefs::Tab::new(label, icon.as_ref()).about(about).apart(*label == "About")).collect();
        let current = match page {
            Page::Appearance => 1,
            Page::Keyboard => 3,
            Page::About => 6,
        };
        let app_icon = icon.get_or_insert_with(|| rivet_look::icons::svg_texture(&st.ctx, "gallery-icon", ICON, 192)).clone();
        let mut body = None;
        let palette = st.palette.clone();
        let look = &mut st.look;
        let shown = prefs::show(&st.ctx, &mut win, &tabs, current, page != Page::About, |ui| match page {
            Page::Keyboard => body = Some(prefs::card_rect(ui, "Keys", |ui| prefs::keys(ui, "keys", KEYS))),
            Page::Appearance => body = Some(ui.scope(|ui| prefs::appearance(ui, palette.as_ref(), look)).response.rect),
            Page::About => prefs::about(ui, app_icon.as_ref(), "Your App", "0.1.0", "What your app does, in one line."),
        });
        if let (true, Some(w)) = (marks, shown.rect) {
            let side = Rect::from_min_max(w.min, pos2(w.left() + sidebar::NAV_WIDTH, w.bottom()));
            match (page, body) {
                (Page::Keyboard, Some(card)) => {
                    st.mark(8, side);
                    st.mark(9, Rect::from_min_max(pos2(side.right() + 20.0, w.top() + 12.0), pos2(w.right() - 48.0, (w.top() + 76.0).min(card.top() - 4.0))));
                    st.mark(10, card.intersect(w));
                }
                (Page::Appearance, Some(b)) => {
                    st.mark(11, w);
                    st.mark(12, b.intersect(w.shrink(4.0)));
                }
                _ => {}
            }
        }
    })
}

/// The sample window with a question over it.
fn asking(ask: impl Fn(&egui::Context, &mut String) + 'static) -> Draw {
    let mut win = window(Win::default());
    let mut text = String::from("Receipts");
    Box::new(move |st, ui| {
        win(st, ui);
        ask(&st.ctx, &mut text);
    })
}

pub fn danger() -> Draw {
    asking(|ctx, _| {
        dialog::confirm(ctx, "delete", &dialog::Question::danger("Delete “Old drafts”?", "Delete").line("It can't be undone."));
    })
}

pub fn choose() -> Draw {
    asking(|ctx, _| {
        dialog::choose(ctx, "save", &dialog::Question::new("Save changes to “Garden plan”?", "Save").line("Changes not saved are lost."), "Don't Save");
    })
}

fn ask() -> Draw {
    asking(|ctx, text| {
        dialog::ask(ctx, "name", &dialog::Question::new("New Folder", "Create"), text, "Name");
    })
}

fn info() -> Draw {
    asking(|ctx, _| {
        dialog::info(ctx, "facts", "Garden plan.pdf", |ui| {
            prefs::grid(ui, "facts-grid", |ui| {
                for (k, v) in [("Kind", "PDF document"), ("Size", "1.2 MB"), ("Modified", "Today at 9:41"), ("Where", "~/Documents/Projects")] {
                    ui.label(k);
                    ui.label(v);
                    ui.end_row();
                }
            });
        });
    })
}

pub fn toast() -> Draw {
    let mut win = window(Win::default());
    Box::new(move |st, ui| {
        win(st, ui);
        status::toast(&st.ctx, "toast", &[Line::undo("Moved 3 files to the trash")]);
    })
}

/// A plain page for one component, with room round it.
fn pane(add: impl FnMut(&mut Stage, &mut egui::Ui) + 'static) -> Draw {
    let mut add = add;
    Box::new(move |st, ui| {
        let v = st.ctx.global_style().visuals.clone();
        egui::CentralPanel::no_frame().frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::same(18))).show(ui, |ui| add(st, ui));
    })
}

fn glyph_sheet() -> Draw {
    pane(|_, ui| {
        let v = ui.visuals().clone();
        let cols = 6;
        let cell = vec2(150.0, 66.0);
        let (area, _) = ui.allocate_exact_size(vec2(cell.x * cols as f32, cell.y * Glyph::ALL.len().div_ceil(cols) as f32), egui::Sense::hover());
        let p = ui.painter();
        for (i, g) in Glyph::ALL.iter().enumerate() {
            let at = area.min + vec2((i % cols) as f32 * cell.x, (i / cols) as f32 * cell.y);
            let r = Rect::from_center_size(at + vec2(cell.x / 2.0, 20.0), Vec2::splat(24.0));
            glyphs::paint(p, r, *g, v.text_color());
            p.text(at + vec2(cell.x / 2.0, 48.0), egui::Align2::CENTER_CENTER, g.name(), rivet_look::fonts::ui_font(12.0), v.weak_text_color());
        }
    })
}

/// Every component, in the order docs/components.md shows them.
pub fn components(run: &Run) -> Vec<Component> {
    let c = |name, size: [f32; 2], draw: Draw, input: Vec<Input>| Component { name, size, draw, input };
    if run.retro {
        return vec![c("glyphs", [936.0, 770.0], glyph_sheet(), vec![])];
    }
    let small = [640.0, 400.0];
    vec![
        c("menu-bar", [560.0, 330.0], window(Win { menubar: true, ..Win::default() }), vec![Input::Click(10, "file-menu")]),
        c("hamburger", [640.0, 400.0], window(Win { hamburger: true, ..Win::default() }), vec![Input::Click(10, "menu"), Input::Hover(20, "tip")]),
        c("context-menu", small, window(Win::default()).then_context(), vec![Input::RightClick(10, "row")]),
        c(
            "toolbar",
            [760.0, 50.0],
            {
                let mut q = String::new();
                Box::new(move |st, ui| {
                    let v = st.ctx.global_style().visuals.clone();
                    toolbar::panel("toolbar", v.panel_fill).show(ui, |ui| toolbar_row(st, ui, &mut q, true));
                })
            },
            vec![],
        ),
        c("glyphs", [936.0, 770.0], glyph_sheet(), vec![]),
        c(
            "search",
            [380.0, 120.0],
            {
                let (mut a, mut b) = (String::new(), String::from("garden"));
                pane(move |_, ui| {
                    search::SearchBox::new(&mut a, "s1", "Search").width(330.0).show(ui);
                    ui.add_space(12.0);
                    search::SearchBox::new(&mut b, "s2", "Search").width(330.0).show(ui);
                })
            },
            vec![],
        ),
        c(
            "sidebar",
            [sidebar::NAV_WIDTH + sidebar::TREE_WIDTH + 2.0, 330.0],
            {
                let mut open = [true, false];
                Box::new(move |st, ui| {
                    let v = st.ctx.global_style().visuals.clone();
                    egui::Panel::left("nav").show_separator_line(false).resizable(false).exact_size(sidebar::NAV_WIDTH).frame(sidebar::frame(&v)).show(ui, |ui| places(st, ui));
                    let folder = st.symbol(&["folder-symbolic"]);
                    egui::CentralPanel::no_frame().frame(sidebar::frame(&v).fill(v.extreme_bg_color)).show(ui, |ui| {
                        sidebar::heading(ui, "Folders");
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let lead = folder.as_ref().map_or(Lead::None, Lead::Symbol);
                        let [a, b] = &mut open;
                        Row::new("Documents").lead(lead).tree(0, Some(a)).show(ui);
                        Row::new("Projects").lead(lead).tree(1, Some(b)).show(ui);
                        Row::new("Recipes").lead(lead).tree(1, None).selected(true).show(ui);
                        Row::new("Taxes").lead(lead).tree(1, None).show(ui);
                        Row::new("Music").lead(lead).tree(0, None).show(ui);
                    });
                })
            },
            vec![],
        ),
        c(
            "list",
            [600.0, 290.0],
            {
                let (mut open, mut sort) = ([true, false], list::Sort { key: 0u8, descending: false });
                pane(move |st, ui| files(st, ui, &mut open, &mut sort, false))
            },
            vec![],
        ),
        c(
            "people",
            [460.0, 200.0],
            pane(|_, ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (i, (name, mail)) in [("Ada Park", "ada@example.com"), ("Lena Okafor", "lena@example.org"), ("Sam Reyes", "sam@example.net")].iter().enumerate() {
                    Row::new(name).second(mail).lead(Lead::Avatar { name, color: widgets::avatar_color(name) }).selected(i == 1).show(ui);
                }
            }),
            vec![],
        ),
        c(
            "status-bar",
            [760.0, 74.0],
            Box::new(|st, ui| {
                let v = st.ctx.global_style().visuals.clone();
                egui::CentralPanel::no_frame().frame(status::frame(&v)).show(ui, |ui| {
                    status::bar(ui, &[Line::working("Copying 3 files"), Line::problem("Couldn't reach the server", "connection refused", "Try Again")]);
                });
            }),
            vec![],
        ),
        c("toast", small, toast(), vec![]),
        c("dialog-danger", small, danger(), vec![]),
        c("dialog-choose", small, choose(), vec![]),
        c("dialog-ask", small, ask(), vec![]),
        c("dialog-info", small, info(), vec![]),
        c("empty-page", small, window(Win { empty: true, ..Win::default() }), vec![]),
        c(
            "buttons",
            [520.0, 190.0],
            {
                let (mut on, mut check, mut view) = (true, false, 1u8);
                pane(move |st, ui| {
                    let accent = ui.visuals().selection.bg_fill;
                    ui.horizontal(|ui| {
                        let _ = ui.button("Cancel");
                        widgets::primary_button(ui, "Save");
                        widgets::danger_button(ui, "Delete");
                        widgets::tag(ui, "Alpha", accent);
                    });
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        widgets::switch(ui, &mut on, true, "Sync");
                        ui.label("Sync");
                        ui.add_space(24.0);
                        widgets::checkbox(ui, &mut check, None, "Show hidden files");
                    });
                    ui.add_space(14.0);
                    widgets::segmented(ui, &mut view, &[(0, "Icons"), (1, "List"), (2, "Columns")]);
                    let _ = st;
                })
            },
            vec![],
        ),
        c(
            "progress",
            [460.0, 150.0],
            pane(|_, ui| {
                widgets::progress_bar(ui, 0.62, 8.0, "Copying");
                ui.add_space(12.0);
                widgets::level(ui, 0.45, 0.7, "Microphone");
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    widgets::spinner(ui);
                    ui.add_space(24.0);
                    widgets::page_spinner(ui);
                });
            }),
            vec![],
        ),
        c(
            "tabs",
            [620.0, 70.0],
            pane(|_, ui| {
                let accent = ui.visuals().selection.bg_fill;
                let t = |label: &str, dirty: bool| tabs::Tab { label: label.into(), dirty, ..Default::default() };
                tabs::TabStrip::new("tabs", accent).show(ui, &[t("Garden plan.md", false), t("Budget.md", true), t("Reading list.md", false)], 0);
            }),
            vec![],
        ),
        c("prefs-appearance", [612.0, 452.0], preferences(Page::Appearance, false), vec![]),
        c("prefs-keyboard", [612.0, 452.0], preferences(Page::Keyboard, false), vec![]),
        c("about", [612.0, 452.0], preferences(Page::About, false), vec![]),
    ]
}

trait Then {
    fn then_context(self) -> Draw;
}

impl Then for Draw {
    /// The sample window, with a right-click menu on its rows.
    fn then_context(mut self) -> Draw {
        Box::new(move |st, ui| {
            self(st, ui);
            let Some(r) = st.spots.get("row").copied() else { return };
            let resp = ui.interact(r, egui::Id::unique("context-row"), egui::Sense::click());
            rivet_menu::context(&resp, |m| {
                m.item("Open", "Return", true);
                m.item("Open With…", "", true);
                m.separator();
                m.item("Rename", "F2", true);
                m.item("Move to Trash", "Delete", true);
            });
        })
    }
}
