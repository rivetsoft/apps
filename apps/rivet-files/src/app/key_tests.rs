//! The keys the file view takes for itself (Return opens the selection) stay out of the text
//! fields and windows that have the keyboard, even in the frame a field lets go of it.

use super::RivetApp;
use crate::model::Location;
use crate::model::Selection;
use crate::settings::Settings;
use eframe::egui::{self, Event, Key, Modifiers, Pos2, Rect, Vec2};
use std::path::{Path, PathBuf};
use std::time::Instant;

struct Rig {
    ctx: egui::Context,
    app: RivetApp,
    frame: eframe::Frame,
    start: Instant,
    dir: PathBuf,
}

impl Rig {
    /// Files open on a folder with a folder in it, which is selected.
    fn new(name: &str) -> Rig {
        let dir = std::env::temp_dir().join(format!("rivet-files-keys-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("here/inner")).unwrap();
        std::fs::create_dir_all(dir.join("there")).unwrap();
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let app = RivetApp::new(&cc, Settings::default(), Some(dir.join("here")), Some(dir.join("unused.png")), None);
        let mut r = Rig { ctx, app, frame: eframe::Frame::_new_kittest(), start: Instant::now(), dir: std::fs::canonicalize(&dir).unwrap() };
        for _ in 0..3 {
            r.step(Vec::new());
        }
        let inner = r.dir.join("here/inner");
        let mut sel = Selection::default();
        sel.insert(inner);
        r.app.tab_mut().selected = sel;
        r.step(Vec::new());
        r
    }

    fn step(&mut self, events: Vec<Event>) {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1100.0, 720.0));
        let raw = egui::RawInput { screen_rect: Some(screen), time: Some(self.start.elapsed().as_secs_f64()), predicted_dt: 1.0 / 60.0, focused: true, events, ..Default::default() };
        let (app, frame) = (&mut self.app, &mut self.frame);
        let mut out = self.ctx.run_ui(raw, |ui| {
            let ctx = ui.ctx().clone();
            eframe::App::logic(app, &ctx, frame);
            eframe::App::ui(app, ui, frame);
        });
        out.textures_delta.clear();
    }

    fn here(&self, rest: &str) -> Location {
        Location::Dir(self.dir.join(rest))
    }

    /// A click at the middle of this widget, as the pointer would.
    fn click(&mut self, id: egui::Id) {
        let at = self.ctx.read_response(id).expect("the widget is on screen").rect.center();
        let button = |pressed| Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        self.step(vec![Event::PointerMoved(at), button(true)]);
        self.step(vec![button(false)]);
    }
}

fn enter() -> Event {
    Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

fn escape() -> Event {
    Event::Key { key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

fn cleanup(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn enter_in_the_files_view_opens_the_selection() {
    let mut r = Rig::new("view");
    assert_eq!(r.app.tab().loc, r.here("here"));
    r.step(vec![enter()]);
    r.step(Vec::new());
    assert_eq!(r.app.tab().loc, r.here("here/inner"), "Return opened the selected folder");
    cleanup(&r.dir);
}

/// Ctrl+L, a folder typed in and Return: that folder opens, and nothing that was selected in
/// the one left behind.
#[test]
fn enter_in_the_location_bar_opens_only_the_location() {
    let mut r = Rig::new("location");
    r.app.edit_location();
    r.step(Vec::new());
    r.step(Vec::new());
    assert!(r.app.typing(&r.ctx), "the location bar has the keyboard");
    // Typed in: the caret at the end, after a "/" with nothing in it to suggest.
    r.app.path_text = format!("{}/", r.dir.join("there").display());
    let field = r.ctx.memory(|m| m.focused()).unwrap();
    let mut st = egui::TextEdit::load_state(&r.ctx, field).unwrap();
    st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(r.app.path_text.chars().count()))));
    st.store(&r.ctx, field);
    r.step(Vec::new());
    r.step(vec![enter()]);
    r.step(Vec::new());
    r.step(Vec::new());
    assert_eq!(r.app.tab().loc, r.here("there"), "Return opened the typed folder, not the selection");
    assert_eq!(r.app.tabs.len(), 1);
    cleanup(&r.dir);
}

/// Return in the Properties window's name field renames, and opens nothing: with the field
/// clicked, and with it reached from the keyboard (Tab) with no click in the window.
#[test]
fn enter_in_the_properties_name_field_opens_nothing() {
    for clicked in [true, false] {
        for rename in [false, true] {
            properties_enter(clicked, rename);
        }
    }
}

fn properties_enter(clicked: bool, rename: bool) {
    let mut r = Rig::new(&format!("properties-{clicked}-{rename}"));
    let inner = r.dir.join("here/inner");
    r.app.open_properties(inner.clone());
    r.step(Vec::new());
    r.step(Vec::new());
    let win = r.app.props[0].0.id;
    let field = super::dialogs::props_name_id(win);
    if clicked {
        r.click(field);
    } else {
        r.ctx.memory_mut(|m| m.request_focus(field));
        r.step(Vec::new());
    }
    r.step(Vec::new());
    assert_eq!(r.ctx.memory(|m| m.focused()), Some(field), "the name field has the keyboard");
    if rename {
        r.app.props[0].1.name = "renamed".into();
    }
    r.step(Vec::new());
    r.step(vec![enter()]);
    r.step(Vec::new());
    r.step(Vec::new());
    assert_eq!(r.app.tab().loc, r.here("here"), "Return didn't open the selection (clicked: {clicked})");
    assert!(matches!(r.app.dialog, super::Dialog::None), "nothing went wrong (clicked: {clicked}, renamed: {rename})");
    assert_eq!(r.dir.join("here/renamed").is_dir(), rename, "Return renamed it");
    cleanup(&r.dir);
}

/// Esc in the Properties window's name field puts the name back and leaves the window open;
/// the next Esc closes it.
#[test]
fn escape_in_properties_reverts_the_name_then_closes() {
    let mut r = Rig::new("properties-escape");
    r.app.open_properties(r.dir.join("here/inner"));
    r.step(Vec::new());
    r.step(Vec::new());
    let field = super::dialogs::props_name_id(r.app.props[0].0.id);
    r.click(field);
    r.step(Vec::new());
    r.app.props[0].1.name = "half typed".into();
    r.step(Vec::new());
    r.step(vec![escape()]);
    r.step(Vec::new());
    assert_eq!(r.app.props.len(), 1, "the first Esc leaves the window open");
    assert_eq!(r.app.props[0].1.name, "inner");
    assert!(r.dir.join("here/inner").is_dir(), "nothing was renamed");
    r.step(vec![escape()]);
    r.step(Vec::new());
    assert!(r.app.props.is_empty(), "the second Esc closes it");
    cleanup(&r.dir);
}

/// Properties opened from the keyboard closes on Esc, with no click in it.
#[test]
fn escape_closes_properties_with_no_click() {
    let mut r = Rig::new("properties-escape-unclicked");
    r.app.open_properties(r.dir.join("here/inner"));
    r.step(Vec::new());
    r.step(Vec::new());
    r.step(vec![escape()]);
    r.step(Vec::new());
    assert!(r.app.props.is_empty());
    cleanup(&r.dir);
}
