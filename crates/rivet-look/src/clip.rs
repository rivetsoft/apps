//! Copy and paste the same way in every app: a right-click menu on every text field and on text
//! selected in labels (Cut, Copy, Paste, Select All), and the Copy button for commands and paths,
//! whose "Copied" goes back to "Copy" after a moment.
//!
//! The text goes through egui's own clipboard, which eframe serves on the window's Wayland or X11
//! connection with the plain-text types other apps ask for. That needs eframe's `clipboard` feature,
//! which this crate turns on for every app that uses it.

use egui::text_edit::TextEditState;
use egui::{Context, Event, Id, Key, Modifiers, PointerButton, Pos2, Rect, Ui, ViewportCommand};

/// How long a Copy button says "Copied".
const COPIED_FOR: f64 = 2.0;

/// Put `text` on the clipboard and remember it, so its Copy button says "Copied" for a moment.
pub fn copy(ctx: &Context, text: &str) {
    ctx.copy_text(text.to_string());
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(copied_id(text), now));
    ctx.request_repaint();
}

/// "Copied" just after `text` was copied with [`copy`], "Copy" otherwise.
pub fn copy_label(ctx: &Context, text: &str) -> &'static str {
    let now = ctx.input(|i| i.time);
    match ctx.data(|d| d.get_temp::<f64>(copied_id(text))) {
        Some(at) if now - at < COPIED_FOR => {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(COPIED_FOR - (now - at) + 0.05));
            rivet_i18n::t!("clip-copied")
        }
        _ => rivet_i18n::t!("clip-copy"),
    }
}

/// A Copy button for a command, a path or an address: copies `text` and says so for a moment.
pub fn copy_button(ui: &mut Ui, text: &str) -> egui::Response {
    let r = ui.button(copy_label(ui.ctx(), text));
    if r.clicked() {
        copy(ui.ctx(), text);
    }
    r
}

/// Leave the right-click menu out of this window: the lock screen, whose one field is a password
/// (never copied out) and which has no clipboard of its own to paste from.
pub fn without_menu(ctx: &Context) {
    ctx.data_mut(|d| d.insert_temp(menu_off_id(), true));
}

/// Text selected some other way than egui's label selection (`reading`'s Ctrl+A), for this pass's
/// right-click menu to copy.
pub(crate) fn offer(ctx: &Context, text: &str) {
    ctx.data_mut(|d| d.insert_temp(offered_id(), text.to_string()));
}

fn offered_id() -> Id {
    Id::unique("rivet-text-offered")
}

fn menu_off_id() -> Id {
    Id::unique("rivet-text-menu-off")
}

fn copied_id(text: &str) -> Id {
    Id::unique(("rivet-copied", text))
}

/// What the right-click menu was opened on.
#[derive(Clone, Debug, PartialEq)]
enum Target {
    /// A text field, by its id: the menu does what its keys would.
    Field(Id),
    /// Text selected across labels, as it was when the menu opened.
    Selection(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Cut,
    Copy,
    Paste,
    SelectAll,
}

const ITEMS: [(Act, &str, &str); 4] = [(Act::Cut, "Cut", "Ctrl+X"), (Act::Copy, "Copy", "Ctrl+C"), (Act::Paste, "Paste", "Ctrl+V"), (Act::SelectAll, "Select All", "Ctrl+A")];

/// A line's words in the person's language.
fn item_words(act: Act) -> &'static str {
    match act {
        Act::Cut => rivet_i18n::t!("clip-cut"),
        Act::Copy => rivet_i18n::t!("clip-copy"),
        Act::Paste => rivet_i18n::t!("clip-paste"),
        Act::SelectAll => rivet_i18n::t!("clip-select-all"),
    }
}

struct Menu {
    at: Pos2,
    target: Target,
    /// Where it and its lines were drawn last pass, for the clicks that land on it.
    rect: Rect,
    items: Vec<(Act, Rect)>,
    /// The line the arrow keys are on.
    hot: Option<usize>,
}

/// The right-click menu, added to every window's context once by `a11y::setup`.
///
/// It is painted, not made of widgets, and takes its own clicks and keys in `input_hook`: a
/// plugin can't add widgets (egui tells every plugin about a widget under the pointer, this one
/// included, while it is still busy drawing).
#[derive(Default)]
pub(crate) struct TextMenu {
    open: Option<Menu>,
    /// What egui last said is selected in labels.
    pub(crate) selected: String,
    /// Chosen in the menu, done at the start of the next pass.
    chosen: Option<(Act, Target)>,
    /// The field that had the keyboard when the right button went down, as it was: the press
    /// moves its cursor, and the menu's Copy and Cut are for what was selected before it.
    before: Option<(Id, TextEditState)>,
}

impl egui::Plugin for TextMenu {
    fn debug_name(&self) -> &'static str {
        "rivet-text-menu"
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut egui::RawInput) {
        if input.events.iter().any(|e| matches!(e, Event::PointerButton { button: PointerButton::Secondary, pressed: true, .. })) {
            self.before = ctx.memory(|m| m.focused()).and_then(|id| Some((id, TextEditState::load(ctx, id)?)));
        }
        let Some(menu) = &mut self.open else { return };
        let (mut close, mut chosen) = (false, None);
        input.events.retain(|e| match e {
            Event::PointerButton { pos, button, pressed, .. } if menu.rect.contains(*pos) => {
                if *button == PointerButton::Primary && !*pressed {
                    chosen = menu.items.iter().find(|(_, r)| r.contains(*pos)).map(|(a, _)| *a);
                }
                false
            }
            Event::PointerButton { pressed: true, .. } | Event::Text(_) => {
                close = true;
                true
            }
            Event::Key { key: Key::Escape, pressed, .. } => {
                close |= *pressed;
                false
            }
            Event::Key { key: key @ (Key::ArrowDown | Key::ArrowUp), pressed, .. } => {
                if *pressed {
                    let n = menu.items.len();
                    menu.hot = Some(match (menu.hot, *key == Key::ArrowDown) {
                        (None, true) => 0,
                        (None, false) => n - 1,
                        (Some(i), true) => (i + 1) % n,
                        (Some(i), false) => (i + n - 1) % n,
                    });
                }
                false
            }
            Event::Key { key: Key::Enter | Key::Space, pressed, .. } if menu.hot.is_some() => {
                if *pressed {
                    chosen = menu.hot.and_then(|i| menu.items.get(i)).map(|(a, _)| *a);
                }
                false
            }
            _ => true,
        });
        if let Some(act) = chosen {
            self.chosen = Some((act, menu.target.clone()));
        }
        if close || chosen.is_some() {
            self.open = None;
        }
    }

    /// egui reports text selected in labels once the selection settles. It's read here, after every
    /// plugin's pass, so the label selection's own plugin may come before or after this one.
    fn output_hook(&mut self, _: &Context, output: &mut egui::FullOutput) {
        for c in &output.platform_output.commands {
            if let egui::OutputCommand::TextSelectionSettled(t) = c {
                self.selected = t.clone();
            }
        }
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        let Some((act, target)) = self.chosen.take() else { return };
        let ctx = ui.ctx();
        match target {
            Target::Selection(text) => ctx.copy_text(text),
            Target::Field(id) => {
                ctx.memory_mut(|m| m.request_focus(id));
                let key = |pressed| Event::Key { key: Key::A, physical_key: None, pressed, repeat: false, modifiers: Modifiers::COMMAND };
                match act {
                    Act::Cut => ctx.input_mut(|i| i.events.push(Event::Cut)),
                    Act::Copy => ctx.input_mut(|i| i.events.push(Event::Copy)),
                    Act::Paste => ctx.send_viewport_cmd(ViewportCommand::RequestPaste),
                    Act::SelectAll => ctx.input_mut(|i| i.events.extend([key(true), key(false)])),
                }
            }
        }
        ctx.request_repaint();
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if ctx.data(|d| d.get_temp::<bool>(menu_off_id())).unwrap_or(false) {
            return;
        }
        if let Some(offered) = ctx.data_mut(|d| d.remove_temp::<String>(offered_id())) {
            self.selected = offered;
        } else if !ctx.plugin_opt::<egui::text_selection::LabelSelectionState>().is_some_and(|p| p.lock().has_selection()) {
            self.selected.clear();
        }
        let (right_click, at) = ctx.input(|i| (i.pointer.secondary_clicked(), i.pointer.interact_pos()));
        if right_click && let Some(at) = at {
            self.open = None;
            let hovered = ctx.interaction_snapshot(|s| s.hovered.clone());
            let field = hovered.into_iter().find(|id| TextEditState::load(&ctx, *id).is_some());
            // The press moved the field's cursor: what was selected comes back, for this menu or
            // the app's own.
            if let Some(id) = field
                && let Some((_, state)) = self.before.take().filter(|(b, _)| *b == id)
            {
                state.store(&ctx, id);
            }
            // An app's own menu for what was clicked comes first.
            if !egui::Popup::is_any_open(&ctx) {
                let target = match field {
                    Some(id) => Some(Target::Field(id)),
                    None if !self.selected.is_empty() => Some(Target::Selection(self.selected.clone())),
                    None => None,
                };
                self.open = target.map(|target| Menu { at, target, rect: Rect::NOTHING, items: Vec::new(), hot: None });
            }
        }
        if let Some(menu) = &mut self.open {
            paint(&ctx, menu);
        }
    }
}

/// Lay the menu out at the pointer, inside the window, and paint it as egui paints its menus.
fn paint(ctx: &Context, menu: &mut Menu) {
    let style = ctx.global_style();
    let v = &style.visuals;
    let font = egui::TextStyle::Button.resolve(&style);
    let pad = style.spacing.button_padding;
    let field = matches!(menu.target, Target::Field(_));
    let lines: Vec<_> = ITEMS
        .iter()
        .filter(|(act, ..)| field || *act == Act::Copy)
        .map(|(act, _, keys)| {
            let label = ctx.fonts_mut(|f| f.layout_no_wrap(item_words(*act).to_string(), font.clone(), v.widgets.inactive.text_color()));
            let keys = ctx.fonts_mut(|f| f.layout_no_wrap(keys.to_string(), font.clone(), v.weak_text_color()));
            (*act, label, keys)
        })
        .collect();
    let row_h = lines.iter().map(|(_, l, _)| l.size().y).fold(0.0, f32::max) + 2.0 * pad.y;
    let inner_w = lines.iter().map(|(_, l, k)| l.size().x + k.size().x + 24.0).fold(120.0, f32::max) + 2.0 * pad.x;
    let margin = style.spacing.menu_margin;
    let size = egui::vec2(inner_w + margin.sum().x, row_h * lines.len() as f32 + margin.sum().y);
    let screen = ctx.content_rect();
    let min = Pos2::new(menu.at.x.min(screen.right() - size.x).max(screen.left()), menu.at.y.min(screen.bottom() - size.y).max(screen.top()));
    menu.rect = Rect::from_min_size(min, size);
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::unique("rivet-text-menu")));
    painter.add(v.popup_shadow.as_shape(menu.rect, v.menu_corner_radius));
    painter.add(egui::epaint::RectShape::new(menu.rect, v.menu_corner_radius, v.window_fill, v.window_stroke, egui::StrokeKind::Inside));
    let hover = ctx.pointer_hover_pos();
    let mut top = menu.rect.top() + margin.top as f32;
    menu.items.clear();
    for (n, (act, label, keys)) in lines.into_iter().enumerate() {
        let row = Rect::from_min_size(Pos2::new(menu.rect.left() + margin.left as f32, top), egui::vec2(inner_w, row_h));
        top += row_h;
        if menu.hot == Some(n) || hover.is_some_and(|p| row.contains(p)) {
            painter.rect_filled(row, v.widgets.hovered.corner_radius, v.widgets.hovered.weak_bg_fill);
        }
        let y = row.center().y - label.size().y / 2.0;
        painter.galley(Pos2::new(row.left() + pad.x, y), label, v.widgets.inactive.text_color());
        painter.galley(Pos2::new(row.right() - pad.x - keys.size().x, y), keys, v.weak_text_color());
        menu.items.push((act, row));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{OutputCommand, RawInput, vec2};

    /// A window with a label and a text field, run a pass at a time.
    struct Win {
        ctx: Context,
        time: f64,
        field: String,
        label: Rect,
        input: Rect,
    }

    impl Win {
        fn new(field: &str) -> Win {
            let ctx = Context::default();
            ctx.add_plugin(TextMenu::default());
            let mut w = Win { ctx, time: 0.0, field: field.into(), label: Rect::NOTHING, input: Rect::NOTHING };
            w.pass(vec![]);
            w
        }

        fn pass(&mut self, events: Vec<Event>) -> egui::FullOutput {
            self.time += 0.1;
            let raw = RawInput { time: Some(self.time), screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 400.0))), events, ..Default::default() };
            let (field, label, input) = (&mut self.field, &mut self.label, &mut self.input);
            let mut out = self.ctx.run_ui(raw, |ui| {
                *label = ui.label("alpha beta gamma").rect;
                *input = ui.text_edit_singleline(field).rect;
            });
            out.textures_delta.clear();
            out
        }

        fn click(&mut self, at: Pos2, button: PointerButton, count: usize) -> egui::FullOutput {
            self.pass(vec![Event::PointerMoved(at)]);
            let press = |pressed| Event::PointerButton { pos: at, button, pressed, modifiers: Modifiers::NONE };
            self.pass((0..count).flat_map(|_| [press(true), press(false)]).collect())
        }

        /// The menu's lines, by name, where they are.
        fn menu(&mut self, at: Pos2) -> Vec<(&'static str, Rect)> {
            self.click(at, PointerButton::Secondary, 1);
            let plugin = self.ctx.plugin::<TextMenu>();
            let menu = plugin.lock();
            let items = menu.open.as_ref().map(|m| m.items.clone()).unwrap_or_default();
            items.into_iter().map(|(act, r)| (ITEMS.iter().find(|i| i.0 == act).map(|i| i.1).unwrap_or_default(), r)).collect()
        }

        /// Click the line called `name`; what that pass put out.
        fn choose(&mut self, items: &[(&str, Rect)], name: &str) -> egui::FullOutput {
            let at = items.iter().find(|i| i.0 == name).unwrap_or_else(|| panic!("no {name} in the menu")).1.center();
            self.click(at, PointerButton::Primary, 1)
        }
    }

    fn copied(out: &egui::FullOutput) -> Option<String> {
        out.platform_output.commands.iter().find_map(|c| match c {
            OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
    }

    #[test]
    fn a_text_field_gets_cut_copy_paste_and_select_all() {
        let mut w = Win::new("hello world");
        let items = w.menu(w.input.center());
        assert_eq!(items.iter().map(|i| i.0).collect::<Vec<_>>(), ["Cut", "Copy", "Paste", "Select All"]);
        w.choose(&items, "Select All");
        let items = w.menu(w.input.center());
        let out = w.choose(&items, "Copy");
        assert_eq!(copied(&out).as_deref(), Some("hello world"), "Copy copies the field's selection");
        let items = w.menu(w.input.center());
        w.choose(&items, "Cut");
        assert_eq!(w.field, "", "Cut takes the text out of the field");
    }

    #[test]
    fn a_click_on_the_menu_stays_off_what_is_under_it() {
        let mut w = Win::new("hello world");
        let items = w.menu(w.input.center());
        let out = w.choose(&items, "Paste");
        assert!(w.ctx.plugin::<TextMenu>().lock().open.is_none(), "the menu closes");
        assert!(w.ctx.memory(|m| m.focused()).is_some(), "the field has the keyboard again");
        assert!(out.viewport_output.values().any(|v| v.commands.contains(&ViewportCommand::RequestPaste)), "Paste asks for the clipboard");
    }

    #[test]
    fn selected_label_text_gets_copy() {
        let mut w = Win::new("");
        let word = Pos2::new(w.label.left() + 4.0, w.label.center().y);
        w.click(word, PointerButton::Primary, 2);
        w.pass(vec![]);
        let items = w.menu(word);
        assert_eq!(items.iter().map(|i| i.0).collect::<Vec<_>>(), ["Copy"], "nothing to cut from or paste into a label");
        let out = w.choose(&items, "Copy");
        assert_eq!(copied(&out).as_deref(), Some("alpha"));
    }

    #[test]
    fn copy_is_for_the_latest_selection() {
        let mut w = Win::new("");
        let first = Pos2::new(w.label.left() + 4.0, w.label.center().y);
        let last = Pos2::new(w.label.right() - 4.0, w.label.center().y);
        w.click(first, PointerButton::Primary, 2);
        w.pass(vec![]);
        // Past the double-click time, so these two clicks aren't a triple click.
        w.time += 1.0;
        w.click(last, PointerButton::Primary, 2);
        w.pass(vec![]);
        let items = w.menu(last);
        let out = w.choose(&items, "Copy");
        assert_eq!(copied(&out).as_deref(), Some("gamma"));
    }

    #[test]
    fn no_menu_where_it_is_left_out() {
        let mut w = Win::new("secret");
        without_menu(&w.ctx);
        assert!(w.menu(w.input.center()).is_empty());
    }

    #[test]
    fn nothing_selected_no_menu() {
        let mut w = Win::new("");
        assert!(w.menu(w.label.center()).is_empty());
    }

    #[test]
    fn escape_closes_the_menu() {
        let mut w = Win::new("hello");
        w.menu(w.input.center());
        w.pass(vec![Event::Key { key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
        assert!(w.ctx.plugin::<TextMenu>().lock().open.is_none());
    }

    /// Without eframe's clipboard, copying shows "Copied" and nothing reaches the clipboard (Rivet
    /// Welcome's Doctor, December 2026). This crate turns it on, so every app with a window must use it.
    #[test]
    fn every_app_with_a_window_gets_the_clipboard() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let eframe = |toml: &str| toml.lines().find(|l| l.starts_with("eframe ")).map(str::to_string);
        let own = std::fs::read_to_string(root.join("crates/rivet-look/Cargo.toml")).unwrap();
        assert!(eframe(&own).is_some_and(|l| l.contains("\"clipboard\"")), "rivet-look's eframe keeps its clipboard feature");
        for app in std::fs::read_dir(root.join("apps")).unwrap().flatten() {
            let Ok(toml) = std::fs::read_to_string(app.path().join("Cargo.toml")) else { continue };
            if eframe(&toml).is_some() {
                assert!(toml.lines().any(|l| l.starts_with("rivet-look ")), "{} has a window but not rivet-look, so its copy and paste go nowhere", app.path().display());
            }
        }
    }

    #[test]
    fn copied_goes_back_to_copy() {
        let ctx = Context::default();
        let run = |t: f64| {
            let mut label = "";
            ctx.run_ui(RawInput { time: Some(t), ..Default::default() }, |ui| {
                if t == 0.0 {
                    copy(ui.ctx(), "sudo pacman -S zip");
                }
                label = copy_label(ui.ctx(), "sudo pacman -S zip");
            })
            .textures_delta
            .clear();
            label
        };
        assert_eq!(run(0.0), "Copied");
        assert_eq!(run(1.0), "Copied");
        assert_eq!(run(COPIED_FOR + 0.5), "Copy");
    }
}
