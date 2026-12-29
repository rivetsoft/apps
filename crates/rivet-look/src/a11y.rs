//! Accessibility shared by the Rivet apps: names, roles and states for drawn controls, so a
//! screen reader reads them; a focus ring that follows the keyboard; and the desktop's wish for
//! higher contrast or less motion, which the theme takes up. The rule every widget follows is in
//! `docs/accessibility.md`.
//!
//! egui hands its widgets to AccessKit, which reaches AT-SPI on Linux. A control drawn by hand
//! (`allocate_exact_size` or `interact` with a click) is in that tree too, but with no name
//! or role: give it both with [`Access::role`], and its state with [`Access::selected`],
//! [`Access::toggled`] or [`Access::expanded`].

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, Once};

use eframe::egui::{self, Id, Key, Response, Stroke, StrokeKind, WidgetInfo};

pub use eframe::egui::accesskit::Role;

/// Names, roles and states for a control drawn by hand. Each returns the response, so they
/// chain: `resp.role(Role::Tab, &name).selected(on)`.
pub trait Access: Sized {
    /// What the control is and what it's called, as a screen reader says it.
    fn role(self, role: Role, label: impl Into<String>) -> Self;
    /// The chosen one of a list, a tab strip or a grid.
    fn selected(self, on: bool) -> Self;
    /// On or off: a check box, a switch, a toggle button.
    fn toggled(self, on: bool) -> Self;
    /// Open or closed: a group that folds, a menu button, a tree row.
    fn expanded(self, open: bool) -> Self;
    /// More about it, read after the name (a tooltip's words, a keyboard shortcut).
    fn described(self, text: impl Into<String>) -> Self;
    /// A tooltip that a screen reader says too: the name of a control that has none (an icon
    /// button), else read after its name.
    fn tip(self, text: impl Into<String>) -> Self;
    /// Words that change while a person waits (a status note, "Copied"): a screen reader says
    /// each new text when it's free to, without moving the keyboard.
    fn announce(self) -> Self;
}

impl Access for Response {
    fn role(self, role: Role, label: impl Into<String>) -> Self {
        let label = label.into();
        let enabled = self.enabled();
        self.widget_info(|| WidgetInfo::labeled(role, enabled, &label));
        self
    }

    fn selected(self, on: bool) -> Self {
        self.ctx.accesskit_node_builder(self.id, |n| n.set_selected(on));
        self
    }

    fn toggled(self, on: bool) -> Self {
        use egui::accesskit::Toggled;
        self.ctx.accesskit_node_builder(self.id, |n| n.set_toggled(if on { Toggled::True } else { Toggled::False }));
        self
    }

    fn expanded(self, open: bool) -> Self {
        self.ctx.accesskit_node_builder(self.id, |n| n.set_expanded(open));
        self
    }

    fn described(self, text: impl Into<String>) -> Self {
        let text = text.into();
        self.ctx.accesskit_node_builder(self.id, |n| n.set_description(text));
        self
    }

    fn tip(self, text: impl Into<String>) -> Self {
        let text = text.into();
        self.ctx.accesskit_node_builder(self.id, |n| {
            if n.label().is_none_or(str::is_empty) && n.labelled_by().is_empty() {
                n.set_label(text.as_str());
            } else if n.label() != Some(text.as_str()) {
                n.set_description(text.as_str());
            }
        });
        self.on_hover_text(text)
    }

    fn announce(self) -> Self {
        self.ctx.accesskit_node_builder(self.id, |n| n.set_live(egui::accesskit::Live::Polite));
        self
    }
}

/// Name the area a `Ui` covers (a sidebar, a tab strip, a list), so a screen reader says where
/// the keyboard is: `ui.scope_builder(a11y::area(Role::TabList, "Tabs"), …)`.
pub fn area(role: Role, label: &str) -> egui::UiBuilder {
    egui::UiBuilder::new().accessibility_role(role).accessibility_label(label)
}

// ---- the desktop's wishes

static HIGH_CONTRAST: AtomicBool = AtomicBool::new(false);
static REDUCED_MOTION: AtomicBool = AtomicBool::new(false);
/// Moves on each change, so a theme built from the wishes knows to rebuild.
static GENERATION: AtomicU32 = AtomicU32::new(0);
static WATCH: Once = Once::new();
/// The windows to redraw when the desktop's wishes change (Rivet Shell has several).
static WINDOWS: Mutex<Vec<egui::Context>> = Mutex::new(Vec::new());

/// The desktop asks for stronger edges and text: Rivet's own switch, or the portal's or GTK's.
pub fn high_contrast() -> bool {
    HIGH_CONTRAST.load(Ordering::Relaxed) || desktop().high_contrast
}

/// The desktop asks that things appear and go at once, without sliding or fading: Rivet's own
/// switch, or the portal's or GTK's.
pub fn reduced_motion() -> bool {
    REDUCED_MOTION.load(Ordering::Relaxed) || desktop().reduced_motion
}

/// How much bigger the desktop wants text than each app's own size: 1 is as chosen.
pub fn text_scale() -> f32 {
    desktop().text_scale
}

/// Rivet's own accessibility choices for the whole desktop, kept in the look file every app
/// already watches (`~/.config/rivet/look`, see `style`): `contrast=high`, `motion=reduced`
/// and `text=PERCENT`. Rivet Shell's Settings writes them; Softcore reads them to tell other
/// apps through its portal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Desktop {
    pub high_contrast: bool,
    pub reduced_motion: bool,
    /// 1 to 2.
    pub text_scale: f32,
}

impl Default for Desktop {
    fn default() -> Self {
        Desktop { high_contrast: false, reduced_motion: false, text_scale: 1.0 }
    }
}

/// The text sizes offered, as percentages.
pub const TEXT_SIZES: [u32; 5] = [100, 125, 150, 175, 200];

impl Desktop {
    /// The choices in a look file's text (none chosen when it names none).
    pub fn parse(text: &str) -> Desktop {
        let mut d = Desktop::default();
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            let v = v.trim().to_ascii_lowercase();
            match k.trim() {
                "contrast" => d.high_contrast = v == "high",
                "motion" => d.reduced_motion = v == "reduced",
                "text" => d.text_scale = v.trim_end_matches('%').parse::<f32>().map_or(1.0, |p| (p / 100.0).clamp(1.0, 2.0)),
                _ => {}
            }
        }
        d
    }

    /// A look file's text with these choices: other lines are kept as they are.
    pub fn write(&self, text: &str) -> String {
        let t = crate::style::with_line(text, "contrast", if self.high_contrast { "high" } else { "normal" });
        let t = crate::style::with_line(&t, "motion", if self.reduced_motion { "reduced" } else { "full" });
        crate::style::with_line(&t, "text", &((self.text_scale * 100.0).round() as u32).to_string())
    }

    /// The text size as a percentage.
    pub fn text_percent(&self) -> u32 {
        (self.text_scale * 100.0).round() as u32
    }
}

/// The look file's choices, read again when it has changed (looked at twice a second at most,
/// since this is asked many times a frame). `RIVET_TEXT_SCALE=150` sets the text size for a
/// screenshot.
pub fn desktop() -> Desktop {
    static FILE: Mutex<Option<(std::time::Instant, Option<std::time::SystemTime>, Desktop)>> = Mutex::new(None);
    let forced = std::env::var("RIVET_TEXT_SCALE").ok().and_then(|v| v.trim_end_matches('%').parse::<f32>().ok()).map(|p| (p / 100.0).clamp(1.0, 2.0));
    let mut cached = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let now = std::time::Instant::now();
    let d = match *cached {
        Some((at, _, d)) if now.duration_since(at) < std::time::Duration::from_millis(500) => d,
        _ => {
            let p = crate::style::path();
            let t = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
            let d = match *cached {
                Some((_, ct, d)) if ct == t => d,
                _ => Desktop::parse(&std::fs::read_to_string(&p).unwrap_or_default()),
            };
            *cached = Some((now, t, d));
            d
        }
    };
    Desktop { text_scale: forced.unwrap_or(d.text_scale), ..d }
}

/// Make `d` the desktop's choices, keeping the rest of the look file. Every running Rivet app
/// follows at once.
pub fn set_desktop(d: Desktop) -> std::io::Result<()> {
    crate::style::save(|old| d.write(old))
}

/// Changes whenever [`high_contrast`] or [`reduced_motion`] does (for a cache key).
pub fn generation() -> u32 {
    GENERATION.load(Ordering::Relaxed)
}

/// Set the wishes by hand: checks and screenshots, which never ask the desktop.
pub fn set_prefs(high_contrast: bool, reduced_motion: bool) {
    let old = (HIGH_CONTRAST.swap(high_contrast, Ordering::Relaxed), REDUCED_MOTION.swap(reduced_motion, Ordering::Relaxed));
    if old != (high_contrast, reduced_motion) {
        GENERATION.fetch_add(1, Ordering::Relaxed);
    }
}

/// Call once per frame (`LiveLook::frame` does): adds the focus ring, and in a live window
/// follows the desktop's contrast and motion settings from a thread that wakes the window
/// when they change. `RIVET_HIGH_CONTRAST=1` and `RIVET_REDUCED_MOTION=1` set them for a
/// screenshot.
pub fn setup(ctx: &egui::Context, live: bool) {
    if !ctx.data(|d| d.get_temp::<bool>(Id::unique("rivet-a11y-setup")).is_some()) {
        ctx.data_mut(|d| d.insert_temp(Id::unique("rivet-a11y-setup"), true));
        ctx.add_plugin(FocusRing::default());
        ctx.add_plugin(Names::default());
        ctx.add_plugin(crate::clip::TextMenu::default());
        ctx.add_plugin(crate::ime::Quiet::default());
        ctx.add_plugin(crate::touch::FirstTouch::default());
        if live {
            WINDOWS.lock().unwrap_or_else(|e| e.into_inner()).push(ctx.clone());
        }
    }
    let env = |k: &str| std::env::var(k).is_ok_and(|v| v == "1");
    if !live {
        if env("RIVET_HIGH_CONTRAST") || env("RIVET_REDUCED_MOTION") {
            set_prefs(env("RIVET_HIGH_CONTRAST"), env("RIVET_REDUCED_MOTION"));
        }
        return;
    }
    WATCH.call_once(|| {
        let _ = std::thread::Builder::new().name("rivet-a11y-prefs".into()).spawn(|| {
            rivet_xdg::appearance::watch(|p| {
                let before = generation();
                set_prefs(p.high_contrast, p.reduced_motion);
                if generation() != before {
                    for ctx in WINDOWS.lock().unwrap_or_else(|e| e.into_inner()).iter() {
                        ctx.request_repaint();
                    }
                }
            });
        });
    });
}

/// What `ui` holds is a picture of something, not the thing (a preview of settings, drawn with
/// the real widgets): a screen reader skips all of it, as it would a picture. Call it first in a
/// scope of its own, and say what the picture is in words beside it.
pub fn picture_only(ui: &egui::Ui) {
    ui.ctx().accesskit_node_builder(ui.unique_id(), |n| n.set_hidden());
}

// ---- names a control didn't give itself

/// Fills in what a screen reader would otherwise read as "unknown" or say nothing for, after
/// each frame's tree is built: a field, list or slider with its label to its left in a grid
/// (`prefs::grid`'s "label, control" rows) is labelled by that label, and something that takes
/// a click and has a name but no role is a button. A control that names itself is left alone.
/// A panel's edge (egui's splitter, worth a fraction of the window) is read as a whole percent
/// instead, which Orca says once ("33 percent") rather than as a long fraction and a percent.
#[derive(Default)]
struct Names {
    /// The splitters given percents in the last tree, whose new values come back as percents.
    splitters: std::collections::HashSet<egui::accesskit::NodeId>,
}

impl egui::Plugin for Names {
    fn debug_name(&self) -> &'static str {
        "rivet-names"
    }

    fn input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        use egui::accesskit::{Action, ActionData};
        for e in &mut input.events {
            if let egui::Event::AccessKitActionRequest(r) = e
                && r.action == Action::SetValue
                && self.splitters.contains(&r.target_node)
                && let Some(ActionData::NumericValue(v)) = r.data.as_mut()
            {
                *v /= 100.0;
            }
        }
    }

    fn output_hook(&mut self, ctx: &egui::Context, output: &mut egui::FullOutput) {
        if let Some(tree) = output.platform_output.accesskit_update.as_mut() {
            if let Some(title) = ctx.input(|i| i.viewport().title.clone()).filter(|t| !t.trim().is_empty()) {
                window_named(tree, &title);
            }
            name_from_labels(tree);
            menu_items(tree);
            self.splitters = splitters_in_percent(tree);
        }
    }
}

/// Turns each splitter worth a fraction (0 to 1) into a whole percent, and gives the ids changed.
pub fn splitters_in_percent(tree: &mut egui::accesskit::TreeUpdate) -> std::collections::HashSet<egui::accesskit::NodeId> {
    let mut changed = std::collections::HashSet::new();
    for (id, n) in tree.nodes.iter_mut() {
        if n.role() != Role::Splitter || n.max_numeric_value().is_none_or(|m| m > 1.0) {
            continue;
        }
        let Some(v) = n.numeric_value() else { continue };
        // From 0 to 100, so the percent Orca works out from the range is the value itself and
        // it says it once. egui still holds the panel to the sizes it can take.
        n.set_numeric_value((v * 100.0).round());
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(100.0);
        n.set_numeric_value_step(1.0);
        changed.insert(*id);
    }
    changed
}

/// Name the edge that resizes the panel `salt` (the name given to `egui::Panel::left` and the
/// rest) in `ui`, the `Ui` it is shown in: egui calls every one "Resize panel".
pub fn name_panel_edge(ui: &egui::Ui, salt: impl egui::AsIdSalt, name: &str) {
    let id = ui.scope_id().with_salt(egui::IdSalt::new(salt)).with("__resize");
    let name = name.to_string();
    ui.ctx().accesskit_node_builder(id, |n| n.set_label(name));
}

/// The window is called by its title, as the window list shows it: egui leaves it nameless,
/// and Orca says only "frame".
pub fn window_named(tree: &mut egui::accesskit::TreeUpdate, title: &str) {
    for (_, n) in tree.nodes.iter_mut() {
        if n.role() == Role::Window && n.label().is_none_or(|l| l.trim().is_empty()) {
            n.set_label(title);
        }
    }
}

/// What's in a menu reads as a menu's items, not as buttons: egui draws a menu's entries with
/// its ordinary buttons, check boxes and radio buttons.
pub fn menu_items(tree: &mut egui::accesskit::TreeUpdate) {
    use egui::accesskit::NodeId;
    let parent: std::collections::HashMap<NodeId, NodeId> = tree.nodes.iter().flat_map(|(id, n)| n.children().iter().map(move |c| (*c, *id))).collect();
    let roles: std::collections::HashMap<NodeId, Role> = tree.nodes.iter().map(|(id, n)| (*id, n.role())).collect();
    let in_menu = |mut id: NodeId| {
        for _ in 0..64 {
            let Some(p) = parent.get(&id) else { return false };
            match roles.get(p) {
                Some(Role::Menu) => return true,
                Some(Role::Window) | None => return false,
                _ => id = *p,
            }
        }
        false
    };
    let items: Vec<NodeId> = tree.nodes.iter().filter(|(_, n)| matches!(n.role(), Role::Button | Role::CheckBox | Role::Switch | Role::RadioButton | Role::Link)).map(|(id, _)| *id).filter(|id| in_menu(*id)).collect();
    // egui's menu bar is a menu too: one whose entries sit side by side is a menu bar.
    let bars: Vec<NodeId> = tree
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::Menu)
        .map(|(id, _)| *id)
        .filter(|menu| {
            let tops: Vec<(f64, f64)> = tree.nodes.iter().filter(|(id, _)| items.contains(id) && parent.get(id) == Some(menu)).filter_map(|(_, n)| n.bounds().map(|b| (b.y0, b.x0))).collect();
            tops.len() >= 2 && tops.iter().all(|(y, _)| (y - tops[0].0).abs() < 2.0) && tops.iter().any(|(_, x)| (x - tops[0].1).abs() > 2.0)
        })
        .collect();
    for (id, n) in tree.nodes.iter_mut() {
        if bars.contains(id) {
            n.set_role(Role::MenuBar);
        }
        if !items.contains(id) {
            continue;
        }
        let role = match n.role() {
            Role::CheckBox | Role::Switch => Role::MenuItemCheckBox,
            Role::RadioButton => Role::MenuItemRadio,
            _ if n.toggled().is_some() => Role::MenuItemCheckBox,
            _ => Role::MenuItem,
        };
        n.set_role(role);
    }
}

/// The inferences [`Names`] makes, on one frame's tree.
pub fn name_from_labels(tree: &mut egui::accesskit::TreeUpdate) {
    use egui::accesskit::{Action, Node};
    let unnamed = |n: &Node| n.label().is_none_or(|l| l.trim().is_empty()) && n.labelled_by().is_empty();
    let takes_label = |n: &Node| matches!(n.role(), Role::ComboBox | Role::Slider | Role::SpinButton | Role::TextInput | Role::MultilineTextInput | Role::SearchInput | Role::ProgressIndicator);
    let labels: Vec<(egui::accesskit::NodeId, egui::accesskit::Rect)> = tree.nodes.iter().filter(|(_, n)| n.role() == Role::Label && n.value().or(n.label()).is_some_and(|t| !t.trim().is_empty())).filter_map(|(id, n)| Some((*id, n.bounds()?))).collect();
    for (_, n) in tree.nodes.iter_mut() {
        if n.role() == Role::Unknown && n.supports_action(Action::Click) && !unnamed(n) {
            n.set_role(Role::Button);
        }
        if !takes_label(n) || !unnamed(n) || n.role() == Role::TextInput && n.placeholder().is_some() {
            continue;
        }
        let Some(b) = n.bounds() else { continue };
        let mid = (b.y0 + b.y1) / 2.0;
        // The nearest label that ends left of it, on its line, within a grid's reach.
        let near = labels.iter().filter(|(_, l)| l.x1 <= b.x0 + 1.0 && b.x0 - l.x1 < 360.0 && l.y0 - 4.0 <= mid && mid <= l.y1 + 4.0).min_by(|a, c| (b.x0 - a.1.x1).total_cmp(&(b.x0 - c.1.x1)));
        if let Some((id, _)) = near {
            n.push_labelled_by(*id);
        }
    }
}

// ---- the focus ring

/// Draw this frame's focus ring for `id` just inside its edge instead of outside: for a large
/// area that takes the keyboard as a whole (Rivet Files' file list), whose outside edge may be
/// cut off by the window. An area at least half the window each way gets it without asking.
pub fn ring_inside(ctx: &egui::Context, id: Id) {
    ctx.data_mut(|d| d.insert_temp(Id::unique("rivet-ring-inside"), Some(id)));
}

/// The control `id` takes Tab itself while it has the keyboard (a terminal, a code editor or a
/// note's body, which set a focus-lock filter with `tab`): call it each frame it's focused. Tab
/// there is typing, so it never turns the focus ring on, and the control gets no ring, since its
/// own caret or cursor already shows where the keyboard is.
pub fn takes_tab(ctx: &egui::Context, id: Id) {
    ctx.data_mut(|d| d.insert_temp(Id::unique("rivet-takes-tab"), Some(id)));
}

/// Where Shift+F10 opens the right-click menu of the control `id` this frame, when that isn't
/// its middle: Rivet Files' file list opens the menu of the file under the keyboard.
pub fn menu_at(ctx: &egui::Context, id: Id, at: egui::Pos2) {
    ctx.data_mut(|d| d.insert_temp(Id::unique("rivet-menu-at"), Some((id, at))));
}

/// A ring around the control that has the keyboard, in the accent, while the keyboard is in
/// use: a Tab that moves the keyboard to another control turns it on, a click turns it off (a
/// ring after every click only distracts), and so does a Tab a control takes as typing.
/// Also the keyboard's way to a right-click menu: Shift+F10 on the control that has the
/// keyboard is a right-click on it, so every `context_menu` opens from the keyboard too.
#[derive(Default)]
struct FocusRing {
    keyboard: bool,
    /// The control that had the keyboard when Tab was pressed, until the next frame shows
    /// whether the Tab moved it (egui moves the keyboard at the end of the frame).
    tab_from: Option<Option<Id>>,
    /// The control that takes Tab itself, as it said in the last frame ([`takes_tab`]).
    takes_tab: Option<Id>,
    /// Passes left to move the keyboard into the menu Shift+F10 opened, so a screen reader says
    /// the menu and its first item rather than the window.
    enter_menu: u8,
}

/// The largest control a capsule ring suits: past a button's height, a capsule's corners would
/// be as big as the area, so the ring uses the control radius of a card instead.
const CAPSULE_MAX: f32 = 40.0;

impl egui::Plugin for FocusRing {
    fn debug_name(&self) -> &'static str {
        "rivet-focus-ring"
    }

    fn input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        let mut menu = false;
        let focused = ctx.memory(|m| m.focused());
        for e in &input.events {
            match e {
                egui::Event::Key { key: Key::Tab, pressed: true, .. } if focused.is_some() && focused == self.takes_tab => self.keyboard = false,
                egui::Event::Key { key: Key::Tab, pressed: true, .. } => {
                    self.tab_from = Some(focused);
                    ctx.request_repaint();
                }
                egui::Event::Key { key: Key::F10, pressed: true, modifiers, .. } if modifiers.shift_only() => menu = true,
                egui::Event::PointerButton { pressed: true, .. } => self.keyboard = false,
                _ => {}
            }
        }
        if !menu {
            return;
        }
        let Some(r) = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)) else { return };
        let at = ctx.data(|d| d.get_temp::<Option<(Id, egui::Pos2)>>(Id::unique("rivet-menu-at"))).flatten().filter(|(id, _)| *id == r.id).map_or(r.interact_rect.center(), |(_, at)| at);
        input.events.retain(|e| !matches!(e, egui::Event::Key { key: Key::F10, .. }));
        self.enter_menu = 4;
        let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed, modifiers: egui::Modifiers::NONE };
        input.events.extend([egui::Event::PointerMoved(at), press(true), press(false)]);
    }

    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        if self.enter_menu > 0 {
            self.enter_menu -= 1;
            // The menu opened in the pass before: Down takes the keyboard to its first item.
            if self.enter_menu < 3 && egui::Popup::is_any_open(ui.ctx()) {
                self.enter_menu = 0;
                ui.ctx().memory_mut(|m| m.move_focus(egui::FocusDirection::Down));
            }
        }
        // The keyboard has moved by now if the Tab moved it; if it stayed, the control took the
        // Tab as typing (a lock filter egui keeps to itself).
        if let Some(from) = self.tab_from.take() {
            let now = ui.ctx().memory(|m| m.focused());
            if from.is_none() || now != from {
                self.keyboard = true;
            }
        }
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let inside = ctx.data_mut(|d| d.remove_temp::<Option<Id>>(Id::unique("rivet-ring-inside"))).flatten();
        self.takes_tab = ctx.data_mut(|d| d.remove_temp::<Option<Id>>(Id::unique("rivet-takes-tab"))).flatten();
        if !self.keyboard {
            return;
        }
        let Some(r) = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)) else { return };
        if !r.interact_rect.is_positive() || self.takes_tab == Some(r.id) {
            return;
        }
        if crate::style::beige(&ctx) && !high_contrast() {
            // Aged Beige: a dotted rectangle just inside the control, in the text color.
            let v = ctx.global_style().visuals.clone();
            let inset = if r.interact_rect.height() > 12.0 { 4.0 } else { 1.0 };
            crate::beige::paint_focus(&ctx.layer_painter(r.layer_id), r.interact_rect.shrink(inset), v.text_color());
            return;
        }
        let capsule = crate::theme::glass_drawn() && r.interact_rect.height() <= CAPSULE_MAX;
        let screen = ctx.content_rect();
        let big = r.interact_rect.width() >= screen.width() * 0.5 && r.interact_rect.height() >= screen.height() * 0.5;
        let (rect, radius) = if inside == Some(r.id) || big { (r.interact_rect.shrink(2.0), crate::theme::r_lg()) } else { (r.interact_rect.expand(2.0), if capsule { crate::theme::r_button() } else { crate::theme::r_sm() }) };
        let v = ctx.global_style().visuals.clone();
        let width = if high_contrast() { 3.0 } else { 2.0 };
        let color = if high_contrast() { v.strong_text_color() } else { v.selection.bg_fill };
        ctx.layer_painter(r.layer_id).rect_stroke(rect, radius, Stroke::new(width, color), StrokeKind::Outside);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_control_in_a_grid_row_is_named_by_its_label_and_a_named_click_is_a_button() {
        use egui::accesskit::{Action, Node, NodeId, Rect, TreeId, TreeInfo, TreeUpdate};
        let at = |x0, y0, x1, y1| Rect { x0, y0, x1, y1 };
        let mut label = Node::new(Role::Label);
        label.set_value("Copies to keep");
        label.set_bounds(at(10.0, 102.0, 120.0, 120.0));
        let mut other = Node::new(Role::Label);
        other.set_value("Another row");
        other.set_bounds(at(10.0, 140.0, 120.0, 158.0));
        let mut slider = Node::new(Role::Slider);
        slider.set_bounds(at(200.0, 100.0, 300.0, 124.0));
        let mut named = Node::new(Role::Slider);
        named.set_label("Volume");
        named.set_bounds(at(200.0, 138.0, 300.0, 160.0));
        let mut icon = Node::new(Role::Unknown);
        icon.set_label("Copy");
        icon.add_action(Action::Click);
        let mut root = Node::new(Role::Window);
        root.set_children((1..=5).map(NodeId).collect::<Vec<_>>());
        let mut tree = TreeUpdate { nodes: vec![(NodeId(0), root), (NodeId(1), label), (NodeId(2), other), (NodeId(3), slider), (NodeId(4), named), (NodeId(5), icon)], tree: Some(TreeInfo::new(NodeId(0))), tree_id: TreeId::ROOT, focus: NodeId(0) };
        name_from_labels(&mut tree);
        let node = |i: u64| &tree.nodes.iter().find(|(id, _)| *id == NodeId(i)).unwrap().1;
        assert_eq!(node(3).labelled_by(), [NodeId(1)]);
        assert!(node(4).labelled_by().is_empty(), "a control that names itself keeps its name");
        assert_eq!(node(5).role(), Role::Button);
    }

    #[test]
    fn a_drawn_control_gets_its_name_role_and_state() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut id = None;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let (_, r) = ui.allocate_exact_size(egui::vec2(40.0, 20.0), egui::Sense::click());
            id = Some(r.role(Role::Tab, "Notes.md").selected(true).id);
        });
        out.textures_delta.clear();
        let update = out.platform_output.accesskit_update.expect("a tree");
        let node = &update.nodes.iter().find(|(n, _)| *n == id.unwrap().accesskit_id()).expect("the tab").1;
        assert_eq!(node.role(), Role::Tab);
        assert_eq!(node.label(), Some("Notes.md"));
        assert_eq!(node.is_selected(), Some(true));
    }

    /// Frames of a focused control with a right-click menu, `keys` pressed in the last one.
    /// Gives whether the menu showed.
    fn menu_frames(ctx: &egui::Context, keys: Vec<egui::Event>) -> bool {
        let mut shown = false;
        for (f, events) in [vec![], vec![], keys, vec![]].into_iter().enumerate() {
            let mut out = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                let (_, r) = ui.allocate_exact_size(egui::vec2(80.0, 20.0), egui::Sense::click());
                if f == 0 {
                    r.request_focus();
                }
                r.role(Role::Button, "Item").context_menu(|ui| {
                    shown = true;
                    ui.label("Rename");
                });
            });
            out.textures_delta.clear();
        }
        shown
    }

    #[test]
    fn shift_f10_opens_the_right_click_menu_of_what_has_the_keyboard() {
        let key = |key, modifiers| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers };
        let ctx = egui::Context::default();
        setup(&ctx, false);
        assert!(!menu_frames(&ctx, vec![key(Key::F10, egui::Modifiers::NONE)]));
        let ctx = egui::Context::default();
        setup(&ctx, false);
        assert!(menu_frames(&ctx, vec![key(Key::F10, egui::Modifiers::SHIFT)]));
    }
    /// A frame of a button and a big area that holds the keyboard (`takes` Tab itself, as a
    /// terminal does, when it says so), with `events`. Gives the outlines drawn as wide as the
    /// area, and whether one framed the button.
    fn ring_frame(ctx: &egui::Context, events: Vec<egui::Event>, takes: bool, say: bool) -> (bool, bool) {
        let size = egui::vec2(800.0, 600.0);
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), events, ..Default::default() };
        let (mut area, mut button) = (egui::Rect::NOTHING, egui::Rect::NOTHING);
        let mut out = ctx.run_ui(raw, |ui| {
            button = ui.button("Open").rect;
            let r = ui.allocate_response(egui::vec2(600.0, 400.0), egui::Sense::click_and_drag());
            area = r.rect;
            if r.clicked() {
                r.request_focus();
            }
            if r.has_focus() && takes {
                ui.memory_mut(|m| m.set_focus_lock_filter(r.id, egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true }));
                if say {
                    takes_tab(ui.ctx(), r.id);
                }
            }
        });
        out.textures_delta.clear();
        let ringed = |rect: egui::Rect| {
            fn walk(s: &egui::Shape, rect: egui::Rect) -> bool {
                match s {
                    egui::Shape::Vec(v) => v.iter().any(|s| walk(s, rect)),
                    egui::Shape::Rect(r) => r.stroke.width > 0.0 && (r.rect.left() - rect.left()).abs() <= 3.0 && (r.rect.right() - rect.right()).abs() <= 3.0 && (r.rect.height() - rect.height()).abs() <= 6.0,
                    _ => false,
                }
            }
            out.shapes.iter().any(|c| walk(&c.shape, rect))
        };
        (ringed(area), ringed(button))
    }

    fn tab(shift: bool) -> egui::Event {
        egui::Event::Key { key: Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: if shift { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE } }
    }

    /// Clicks the area, so it has the keyboard and the ring is off, as after a click in a terminal.
    fn click_area(ctx: &egui::Context, takes: bool, say: bool) {
        let at = egui::pos2(300.0, 300.0);
        for events in [
            vec![egui::Event::PointerMoved(at)],
            vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE }],
            vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE }],
            vec![],
        ] {
            ring_frame(ctx, events, takes, say);
        }
    }

    #[test]
    fn tab_moving_between_controls_rings_the_one_it_reaches() {
        let ctx = egui::Context::default();
        setup(&ctx, false);
        ring_frame(&ctx, vec![], false, false);
        ring_frame(&ctx, vec![tab(false)], false, false);
        assert_eq!(ring_frame(&ctx, vec![], false, false), (false, true));
    }

    #[test]
    fn tab_typed_into_an_area_that_takes_it_draws_no_ring_around_the_area() {
        for (shift, say) in [(false, false), (true, false), (false, true), (true, true)] {
            let ctx = egui::Context::default();
            setup(&ctx, false);
            ring_frame(&ctx, vec![], true, say);
            click_area(&ctx, true, say);
            for events in [vec![tab(shift)], vec![], vec![tab(shift)], vec![], vec![]] {
                let (area, _) = ring_frame(&ctx, events, true, say);
                assert!(!area, "a ring around the area after Tab (shift {shift}, takes_tab {say})");
            }
        }
    }

    #[test]
    fn an_area_that_takes_tab_gets_no_ring_even_when_tabbed_to() {
        let ctx = egui::Context::default();
        setup(&ctx, false);
        ring_frame(&ctx, vec![], true, true);
        ring_frame(&ctx, vec![tab(false)], true, true);
        ring_frame(&ctx, vec![tab(false)], true, true);
        for _ in 0..3 {
            assert!(!ring_frame(&ctx, vec![], true, true).0);
        }
    }

    #[test]
    fn high_contrast_strengthens_the_theme() {
        let look = crate::theme::Look { mode: crate::theme::Mode::Dark, accent: egui::Color32::from_rgb(0x35, 0x84, 0xe4), palette: None, terminal: false, style: crate::style::Style::Modern };
        let ctx = egui::Context::default();
        let calm = crate::style::Strength::Calm;
        crate::theme::apply_at(&ctx, &look, calm, crate::theme::Wishes::default());
        let plain = ctx.style_of(egui::Theme::Dark).visuals.clone();
        crate::theme::apply_at(&ctx, &look, calm, crate::theme::Wishes { high_contrast: true, reduced_motion: true });
        let strong = ctx.style_of(egui::Theme::Dark);
        assert_ne!(plain.text_color(), strong.visuals.text_color());
        assert_ne!(plain.weak_text_color(), strong.visuals.weak_text_color());
        assert_ne!(plain.widgets.inactive.bg_stroke, strong.visuals.widgets.inactive.bg_stroke);
        assert_eq!(strong.animation_time, 0.0);
    }
}
