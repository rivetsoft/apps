//! Renders of the menus in light, dark and Retro, drawn by the software renderer:
//! `cargo run -p rivet-menu --example renders -- OUT_DIR`.

use egui::{Color32, Event, Pos2, Rect, Vec2};
use rivet_look::style::Style;
use rivet_look::theme::{self, Look, Mode};
use rivet_menu::{Menus, context, hamburger};

const SIZE: [usize; 2] = [620, 400];

fn menus(m: &mut Menus) {
    m.menu("File", |m| {
        m.item("New Window", "Shift+Ctrl+N", true);
        m.item("New Tab", "Ctrl+T", true);
        m.separator();
        m.item("Open Terminal Here", "", true);
        m.separator();
        m.item("Close Window", "Ctrl+W", false);
    });
    m.menu("Edit", |m| {
        m.item("Copy", "Ctrl+C", true);
        m.item("Paste", "Ctrl+V", true);
    });
    m.menu("View", |m| {
        m.check("Show Hidden Files", "Ctrl+H", true);
        m.check("Menu Bar", rivet_menu::bar::SHORTCUT, false);
        m.separator();
        m.menu("Sort By", |m| {
            m.radio("Name", "", true);
            m.radio("Size", "", false);
            m.radio("Date Modified", "", false);
        });
    });
}

fn file_menu(m: &mut Menus) {
    m.item("Open", "Return", true);
    m.menu("Open With", |m| {
        m.item("Rivet Edit", "", true);
        m.item("Rivet Notes", "", true);
    });
    m.separator();
    m.item("Copy", "Ctrl+C", true);
    m.item("Rename", "F2", true);
    m.item("Move to Trash", "Delete", true);
    m.separator();
    m.check("Pin to Sidebar", "", true);
    m.item("Properties", "Alt+Return", true);
}

#[derive(Clone, Copy)]
enum Scene {
    Bar,
    Context,
    Hamburger,
}

fn draw(ui: &mut egui::Ui, scene: Scene) {
    match scene {
        Scene::Bar => {
            egui::MenuBar::new().ui(ui, |ui| menus(&mut Menus::draw(ui)));
        }
        Scene::Context => {
            ui.add_space(20.0);
            let resp = ui.add_sized([160.0, 28.0], egui::Button::new("report.pdf").sense(egui::Sense::click()));
            context(&resp, file_menu);
        }
        Scene::Hamburger => {
            ui.horizontal(|ui| {
                hamburger(ui, "Menu", menus);
            });
        }
    }
}

fn click(at: Pos2, button: egui::PointerButton) -> [Vec<Event>; 2] {
    let ev = |pressed| vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button, pressed, modifiers: egui::Modifiers::NONE }];
    [ev(true), ev(false)]
}

fn render(look: &Look, scene: Scene) -> egui::ColorImage {
    let ctx = egui::Context::default();
    theme::apply(&ctx, look);
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(SIZE[0] as f32, SIZE[1] as f32));
    let mut script: Vec<Vec<Event>> = vec![Vec::new()];
    match scene {
        Scene::Bar => {
            script.extend(click(Pos2::new(22.0, 12.0), egui::PointerButton::Primary));
            script.push(vec![Event::PointerMoved(Pos2::new(90.0, 64.0))]);
        }
        Scene::Context => {
            script.extend(click(Pos2::new(60.0, 40.0), egui::PointerButton::Secondary));
            script.push(vec![Event::PointerMoved(Pos2::new(100.0, 80.0))]);
        }
        Scene::Hamburger => {
            script.extend(click(Pos2::new(20.0, 20.0), egui::PointerButton::Primary));
            script.push(vec![Event::PointerMoved(Pos2::new(60.0, 100.0))]);
        }
    }
    script.extend(std::iter::repeat_with(Vec::new).take(6));
    let mut tex = rivet_kit::soft::Textures::default();
    let mut last = None;
    for events in script {
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
            egui::Frame::central_panel(ui.style()).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                draw(ui, scene);
            });
        });
        tex.update(&out.textures_delta);
        out.textures_delta.clear();
        last = Some(ctx.tessellate(out.shapes, 1.0));
    }
    let bg = ctx.global_style().visuals.panel_fill;
    let clear = egui::Rgba::from(bg).to_array();
    rivet_kit::soft::render(&last.unwrap_or_default(), &tex, SIZE, clear)
}

fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "renders/std-1d".into()));
    std::fs::create_dir_all(&out).expect("make the folder");
    let accent = Color32::from_rgb(0xd5, 0x3f, 0x8c);
    for (name, mode, style) in [("light", Mode::Light, Style::Modern), ("dark", Mode::Dark, Style::Modern), ("retro", Mode::Light, Style::Retro), ("retro-dark", Mode::Dark, Style::Retro)] {
        let look = Look { mode, accent, palette: None, terminal: false, style };
        for (scene_name, scene) in [("bar", Scene::Bar), ("context", Scene::Context), ("hamburger", Scene::Hamburger)] {
            let img = render(&look, scene);
            let path = out.join(format!("{scene_name}-{name}.png"));
            rivet_kit::save_png(&path, &img).expect("save");
            println!("{}", path.display());
        }
    }
}
