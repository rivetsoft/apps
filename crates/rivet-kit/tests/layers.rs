//! An in-app window covers what the app floats over its own content: a toast, the drop
//! highlight and a box like a player's notice drawn where Preferences is open leave the window's
//! pixels as they are without them.

use eframe::egui::{self, Color32, Rect, Vec2};
use rivet_kit::{soft, wldrop};
use rivet_look::live::{Choice, LiveLook};
use rivet_look::style::Style;
use rivet_look::{prefs, status, theme, windows};

const SIZE: Vec2 = Vec2::new(900.0, 600.0);

fn page(ui: &mut egui::Ui) {
    ui.checkbox(&mut true, "Start where you left off");
    ui.label("For files over a minute long.");
}

fn draw(ui: &mut egui::Ui, win: &mut windows::WinState, over: bool) -> Option<Rect> {
    let ctx = ui.ctx().clone();
    egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::BLACK)).show(ui, |_| {});
    if over {
        let middle = ctx.content_rect().center();
        egui::Area::new(egui::Id::unique("notice")).order(windows::OVER_CONTENT).interactable(false).fixed_pos(middle).pivot(egui::Align2::CENTER_CENTER).show(&ctx, |ui| {
            egui::Frame::new().fill(Color32::from_rgb(250, 0, 200)).inner_margin(40.0).show(ui, |ui| ui.label("Played to the end of the queue"));
        });
        wldrop::highlight(&ctx, ctx.content_rect(), "Drop to play", "Folders and playlists join the queue.");
    }
    let tabs = [prefs::Tab::new("Playback", None), prefs::Tab::new("About", None).apart(true)];
    let shown = prefs::show(&ctx, win, &tabs, 0, true, page);
    if over {
        // Drawn after the window, as an app does with its toasts.
        let lines = [status::Line::done("Speed 1.5×")];
        status::toast_at(&ctx, "layers", &lines, egui::Align2::CENTER_CENTER, Vec2::new(0.0, 60.0));
    }
    shown.rect
}

/// The window's rectangle and the picture, after a few frames so the window has settled.
fn render(style: Style, over: bool) -> (Rect, egui::ColorImage) {
    let ctx = egui::Context::default();
    let mut look = LiveLook::new();
    // The solid styles: Glass shows what is behind a window on purpose.
    look.set_style(Some(style));
    let choice = Choice { mode: theme::Mode::Dark, accent: [0x35, 0x84, 0xe4], follow_desktop_colors: false, text_size: 0.0 };
    let mut win = windows::WinState::new(1, Vec2::new(640.0, 420.0));
    let mut textures = soft::Textures::default();
    let mut last = None;
    // A second apart, so the window has faded in.
    for frame in 0..4 {
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SIZE)), time: Some(f64::from(frame)), ..Default::default() };
        let mut rect = None;
        let mut out = ctx.run_ui(raw, |ui| {
            look.frame(ui.ctx(), &choice, false);
            rect = draw(ui, &mut win, over);
        });
        let mut delta = std::mem::take(&mut out.textures_delta);
        textures.update(&delta);
        delta.clear();
        let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
        last = Some((rect.expect("the window is open"), soft::render(&prims, &textures, [SIZE.x as usize, SIZE.y as usize], [0.0, 0.0, 0.0, 1.0])));
    }
    last.unwrap()
}

#[test]
fn an_open_window_covers_what_floats_over_the_app() {
    for style in [Style::Modern, Style::Retro] {
        let (rect, without) = render(style, false);
        let (_, with) = render(style, true);
        if let Some(dir) = std::env::var_os("RIVET_LAYERS_OUT") {
            let dir = std::path::PathBuf::from(dir);
            rivet_kit::save_png(&dir.join(format!("{style:?}-without.png")), &without).unwrap();
            rivet_kit::save_png(&dir.join(format!("{style:?}-with.png")), &with).unwrap();
        }
        // Inside the window's edge: the shadow and the dim outside it may change. A step or two
        // either way is text and rounded corners drawn from a font atlas packed in another order.
        let inside = rect.shrink(4.0);
        assert!(inside.contains(SIZE.to_pos2() / 2.0), "the window should be over the middle, where the notice is: {rect:?}");
        let mut changed = 0;
        for y in inside.top() as usize..inside.bottom() as usize {
            for x in inside.left() as usize..inside.right() as usize {
                let (a, b) = (without[(x, y)].to_array(), with[(x, y)].to_array());
                let d = a.iter().zip(b).map(|(a, b)| a.abs_diff(b)).max().unwrap();
                if d > 8 {
                    changed += 1;
                }
            }
        }
        assert_eq!(changed, 0, "{style:?}: {changed} pixels inside Preferences ({inside:?}) were painted over by the notice, the toast or the drop highlight");
        // They are drawn, outside the window.
        let outside = (0..SIZE.x as usize).filter(|&x| (x as f32) < rect.left() - 20.0).any(|x| without[(x, 300)] != with[(x, 300)]);
        assert!(outside, "{style:?}: the drop highlight should show around the window");
    }
}
