//! The Input pages: Keyboard, Mouse, Touchpad, and Pen & Touch. Where the desktop lets the
//! shell set them, each control writes the compositor's own settings file through it, as the
//! page for all its settings does, so a change by hand shows here too. A control the running
//! version doesn't know isn't drawn.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use eframe::egui;
use rivet_i18n::t;

use super::search_menu::search_menu;
use super::{Page, SettingsApp, controls, desktop_page, hint, section, softcore_page};
use crate::devices::{self, Plugged};
use crate::softcore::State;
use crate::xkb::{self, Layout};

/// Softcore's settings on each card. A card draws only when the running Softcore has one of
/// its settings, and a page is listed only when one of its cards draws.
#[cfg(test)]
pub(super) const ALL_KEYS: [&str; 22] = [
    "mouse_speed",
    "mouse_accel",
    "left_handed",
    "middle_click_paste",
    "mouse_natural_scroll",
    "scroll_speed",
    "touchpad_speed",
    "touchpad_accel",
    "disable_while_typing",
    "tap_to_click",
    "tap_and_drag",
    "click_method",
    "natural_scroll",
    "scroll_method",
    "gestures",
    "gesture_up_down",
    "gesture_speed",
    "pen_output",
    "pen_button_1",
    "pen_button_2",
    "touch_output",
    "touch_gestures",
];
pub(super) const MOUSE_POINTER: [&str; 4] = ["mouse_speed", "mouse_accel", "left_handed", "middle_click_paste"];
pub(super) const MOUSE_SCROLLING: [&str; 2] = ["mouse_natural_scroll", "scroll_speed"];
pub(super) const TOUCHPAD_POINTER: [&str; 3] = ["touchpad_speed", "touchpad_accel", "disable_while_typing"];
pub(super) const TOUCHPAD_CLICKING: [&str; 3] = ["tap_to_click", "tap_and_drag", "click_method"];
pub(super) const TOUCHPAD_SCROLLING: [&str; 2] = ["natural_scroll", "scroll_method"];
pub(super) const TOUCHPAD_GESTURES: [&str; 3] = ["gestures", "gesture_up_down", "gesture_speed"];
pub(super) const PEN_TABLET: [&str; 3] = ["pen_output", "pen_button_1", "pen_button_2"];
pub(super) const TOUCHSCREEN: [&str; 2] = ["touch_output", "touch_gestures"];

/// The Input pages' cards, by page and title.
const CARDS: [(Page, &str); 8] = [(Page::Mouse, "Pointer"), (Page::Mouse, "Scrolling"), (Page::Touchpad, "Pointer"), (Page::Touchpad, "Clicking"), (Page::Touchpad, "Scrolling"), (Page::Touchpad, "Gestures"), (Page::PenTouch, "Pen tablet"), (Page::PenTouch, "Touchscreen")];

/// Whether the card titled `section` on `page` draws for `found`: its device is plugged in and
/// Softcore has one of its settings. Every other page's cards do, so search can ask of any.
pub(super) fn card_shown(page: Page, section: &str, found: Plugged) -> bool {
    let (plugged, keys): (bool, &[&str]) = match (page, section) {
        (Page::Mouse, "Pointer") => (true, &MOUSE_POINTER),
        (Page::Mouse, "Scrolling") => (true, &MOUSE_SCROLLING),
        (Page::Touchpad, "Pointer") => (found.touchpad, &TOUCHPAD_POINTER),
        (Page::Touchpad, "Clicking") => (found.touchpad, &TOUCHPAD_CLICKING),
        (Page::Touchpad, "Scrolling") => (found.touchpad, &TOUCHPAD_SCROLLING),
        (Page::Touchpad, "Gestures") => (found.touchpad, &TOUCHPAD_GESTURES),
        (Page::PenTouch, "Pen tablet") => (found.tablet, &PEN_TABLET),
        (Page::PenTouch, "Touchscreen") => (found.touchscreen, &TOUCHSCREEN),
        _ => return true,
    };
    plugged && !softcore_page::lacks(keys)
}

/// Whether the Mouse, Touchpad or Pen & Touch page has a card to show for `found`.
pub(super) fn has_cards(page: Page, found: Plugged) -> bool {
    CARDS.iter().filter(|c| c.0 == page).any(|c| card_shown(page, c.1, found))
}

#[cfg(test)]
thread_local! {
    pub(super) static PRETEND_PLUGGED: std::cell::Cell<Option<Plugged>> = const { std::cell::Cell::new(None) };
}

/// The kinds of device plugged in, looked for every couple of seconds. Screenshots have all.
pub(super) fn plugged() -> Plugged {
    #[cfg(test)]
    if let Some(p) = PRETEND_PLUGGED.get() {
        return p;
    }
    static SEEN: Mutex<Option<(Instant, Plugged)>> = Mutex::new(None);
    if crate::config::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) {
        return Plugged { touchpad: true, touchscreen: true, tablet: true };
    }
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    match *seen {
        Some((at, p)) if at.elapsed() < Duration::from_secs(2) => p,
        _ => {
            let p = devices::plugged();
            *seen = Some((Instant::now(), p));
            p
        }
    }
}

pub(super) struct Inputs {
    layouts: Option<Vec<Layout>>,
    /// The computer's own layout, shown while none is chosen here.
    system: Option<Vec<(String, String)>>,
    try_keys: String,
}

impl Inputs {
    pub(super) fn new() -> Inputs {
        Inputs { layouts: None, system: None, try_keys: String::new() }
    }
}

/// The layout the computer is set to, from localed.
fn system_layouts() -> Vec<(String, String)> {
    let read = || -> Result<Vec<(String, String)>, String> {
        let conn = crate::sysbus::connect()?;
        let get = |name| crate::sysbus::property::<String>(&conn, "org.freedesktop.locale1", "/org/freedesktop/locale1", "org.freedesktop.locale1", name);
        Ok(xkb::chosen(&get("X11Layout")?, &get("X11Variant")?))
    };
    read().unwrap_or_default()
}

/// A row of special keys: the option group, its label, and each choice with its name.
type KeyRow<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

/// The settings as they stand, and the changes this frame asks for.
struct Keys {
    state: State,
    changes: Vec<(&'static str, Option<String>)>,
}

impl Keys {
    fn now(&self, key: &str) -> String {
        self.state.values.get(key).map(|n| n.text.clone()).unwrap_or_default()
    }

    fn has(&self, key: &str) -> bool {
        self.state.settings.iter().any(|s| s.key == key)
    }

    fn any(&self, keys: &[&str]) -> bool {
        keys.iter().any(|k| self.has(k))
    }

    /// A grid of the rows for `keys`, left out whole when there are none, so no space is left
    /// for it.
    fn grid(&mut self, ui: &mut egui::Ui, id: &str, keys: &[&str], body: impl FnOnce(&mut Keys, &mut egui::Ui)) {
        if self.any(keys) {
            rivet_look::prefs::grid(ui, id, |ui| body(self, ui));
        }
    }

    /// Write `value`; the default is written as no line at all.
    fn set(&mut self, key: &'static str, value: String) {
        let default = self.state.settings.iter().find(|s| s.key == key).map(|s| s.default.clone()).unwrap_or_default();
        self.changes.push((key, (value != default).then_some(value)));
    }

    /// After the touchpad's natural scrolling changes from `was`: a mouse left to follow it keeps
    /// what it had, so each page sets its own.
    fn keep_mouse_scrolling(&mut self, was: bool) {
        if self.has("mouse_natural_scroll") && self.now("mouse_natural_scroll") == "same" && self.changes.iter().any(|c| c.0 == "natural_scroll") {
            self.set("mouse_natural_scroll", if was { "on" } else { "off" }.into());
        }
    }

    fn switch(&mut self, ui: &mut egui::Ui, key: &'static str, label: &str) {
        if !self.has(key) {
            return;
        }
        let mut on = self.now(key) == "true";
        if controls::switch(ui, &mut on, label).changed() {
            self.set(key, on.to_string());
        }
    }

    /// A row of a grid: one of a few words, each shown in the person's.
    fn choose(&mut self, ui: &mut egui::Ui, key: &'static str, label: &str, choices: &[(&str, &str)]) {
        if !self.has(key) {
            return;
        }
        ui.label(label);
        let now = self.now(key);
        let was = choices.iter().position(|c| c.0 == now).unwrap_or(choices.len());
        let mut at = was;
        let shown: Vec<(usize, &str)> = choices.iter().enumerate().map(|(i, c)| (i, c.1)).collect();
        super::panel_editor::segmented_rows(ui, &mut at, &shown, ui.available_width());
        if at != was {
            self.set(key, choices[at].0.to_string());
        }
        ui.end_row();
    }

    /// A row of a grid: a slider, written when it's let go.
    fn slide(&mut self, ui: &mut egui::Ui, key: &'static str, label: &str, range: std::ops::RangeInclusive<f64>, step: f64) {
        if !self.has(key) {
            return;
        }
        ui.label(label);
        let id = egui::Id::unique(("input-slider", key));
        let mut v: f64 = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| self.now(key).parse().unwrap_or(0.0));
        let r = ui.add(egui::Slider::new(&mut v, range).step_by(step).clamping(egui::SliderClamping::Edits).show_value(false)).accessible_name(label);
        if r.dragged() {
            ui.data_mut(|d| d.insert_temp(id, v));
        } else {
            ui.data_mut(|d| d.remove::<f64>(id));
            if r.drag_stopped() || r.changed() {
                let places = if step >= 1.0 { 0 } else { 2 };
                let text = format!("{v:.places$}");
                let text = if places > 0 { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text };
                self.set(key, text);
            }
        }
        ui.end_row();
    }
}

impl SettingsApp {
    /// Run `draw` with the compositor's settings, then write what it changed. Nothing is drawn
    /// where the shell has no say over them.
    fn with_keys(&mut self, ui: &mut egui::Ui, draw: impl FnOnce(&mut SettingsApp, &mut egui::Ui, &mut Keys)) {
        let ctx = ui.ctx().clone();
        let Some((state, refused)) = softcore_page::current(&ctx) else { return };
        let mut keys = Keys { state, changes: Vec::new() };
        draw(self, ui, &mut keys);
        for (key, value) in keys.changes {
            softcore_page::put(&ctx, key, value);
        }
        if let Some(why) = refused {
            super::datetime_page::failed(ui, &why);
        }
    }

    pub(super) fn keyboard_page(&mut self, ui: &mut egui::Ui) {
        self.with_keys(ui, |app, ui, keys| app.keyboard_cards(ui, keys));
        section(ui, "On-screen keyboard", &mut |ui| {
            controls::switch(ui, &mut self.s.osk, t!("set-access-osk"));
            hint(ui, t!("set-access-osk-hint"));
        });
        section(ui, "Input methods", &mut |ui| desktop_page::input_methods(ui));
    }

    fn keyboard_cards(&mut self, ui: &mut egui::Ui, keys: &mut Keys) {
        let shot = self.shot.is_some();
        let all = self.inputs.layouts.get_or_insert_with(xkb::available).clone();
        let system = self.inputs.system.get_or_insert_with(|| if shot { vec![("us".into(), String::new())] } else { system_layouts() }).clone();
        let own = xkb::chosen(&keys.now("xkb_layout"), &keys.now("xkb_variant"));
        let shown = if own.is_empty() { system } else { own };
        let name = |l: &str, v: &str| all.iter().find(|a| a.layout == l && a.variant == v).map_or_else(|| format!("{l} {v}"), |a| a.name.clone());
        let options = keys.now("xkb_options");
        section(ui, "Layouts", &mut |ui| {
            let mut next: Option<Vec<(String, String)>> = None;
            for (i, (l, v)) in shown.iter().enumerate() {
                ui.horizontal(|ui| {
                    let shown_name = name(l, v);
                    ui.label(&shown_name);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if controls::trash(ui, shown.len() > 1, &t!("set-inputs-remove-layout", name = shown_name.clone())).clicked() {
                            let mut n = shown.clone();
                            n.remove(i);
                            next = Some(n);
                        }
                        if controls::button_if(ui, i + 1 < shown.len(), controls::Icon::Down, t!("set-inputs-down")).clicked() {
                            let mut n = shown.clone();
                            n.swap(i, i + 1);
                            next = Some(n);
                        }
                        if controls::button_if(ui, i > 0, controls::Icon::Up, t!("set-inputs-up")).clicked() {
                            let mut n = shown.clone();
                            n.swap(i, i - 1);
                            next = Some(n);
                        }
                    });
                });
            }
            ui.add_space(6.0);
            let items: Vec<(String, String)> = all.iter().map(|a| (a.id(), a.name.clone())).collect();
            // xkb holds four layouts at most.
            ui.add_enabled_ui(shown.len() < 4, |ui| {
                if let Some(id) = search_menu(ui, "shell-add-layout", t!("set-inputs-add-layout"), t!("set-inputs-add-layout"), &items, "")
                    && let Some((l, v)) = id.split_once(':')
                    && !shown.iter().any(|c| c.0 == l && c.1 == v)
                {
                    let mut n = shown.clone();
                    n.push((l.to_string(), v.to_string()));
                    next = Some(n);
                }
            });
            if let Some(n) = next {
                let (layouts, variants) = xkb::lists(&n);
                keys.set("xkb_layout", layouts);
                keys.set("xkb_variant", variants);
            }
            if shown.len() > 1 {
                ui.add_space(8.0);
                rivet_look::prefs::grid(ui, "shell-switch-layout", |ui| {
                    ui.label(t!("set-inputs-switch-with"));
                    let now = xkb::option(&options, "grp:");
                    let choices = [("", t!("set-inputs-no-shortcut")), ("grp:alt_shift_toggle", "Alt+Shift"), ("grp:ctrl_shift_toggle", "Ctrl+Shift"), ("grp:win_space_toggle", "Super+Space"), ("grp:shifts_toggle", t!("set-inputs-both-shifts")), ("grp:caps_toggle", "Caps Lock")]; // check-app: allow (key names)
                    let label = choices.iter().find(|c| c.0 == now).map_or(t!("set-inputs-custom"), |c| c.1);
                    egui::ComboBox::from_id_salt("shell-grp").width(220.0).selected_text(label).show_ui(ui, |ui| {
                        for (value, label) in choices {
                            if ui.selectable_label(value == now, label).clicked() && value != now {
                                keys.set("xkb_options", xkb::with_option(&options, "grp:", value));
                            }
                        }
                    });
                    ui.end_row();
                });
                keys.switch(ui, "layout_per_window", t!("set-inputs-per-window"));
            }
        });
        section(ui, "Typing", &mut |ui| {
            rivet_look::prefs::grid(ui, "shell-typing", |ui| {
                keys.slide(ui, "repeat_delay", t!("set-inputs-repeat-delay"), 150.0..=1000.0, 10.0);
                keys.slide(ui, "repeat_rate", t!("set-inputs-repeat-speed"), 10.0..=60.0, 1.0);
                ui.label(t!("set-inputs-try-it"));
                ui.add(egui::TextEdit::singleline(&mut self.inputs.try_keys).desired_width(260.0).hint_text(t!("set-inputs-hold-a-key"))).accessible_name(t!("set-inputs-try-it"));
                ui.end_row();
            });
            keys.switch(ui, "numlock", t!("set-inputs-numlock"));
        });
        section(ui, "Special keys", &mut |ui| {
            rivet_look::prefs::grid(ui, "shell-special-keys", |ui| {
                let rows: [KeyRow; 2] = [
                    ("caps:", "Caps Lock", &[("", t!("set-inputs-caps-usual")), ("caps:escape", t!("set-inputs-caps-escape")), ("caps:ctrl_modifier", t!("set-inputs-caps-control")), ("caps:swapescape", t!("set-inputs-caps-swap")), ("caps:none", t!("set-inputs-caps-off"))]), // check-app: allow (a key name)
                    ("compose:", t!("set-inputs-compose"), &[("", t!("set-inputs-none")), ("compose:ralt", t!("set-inputs-right-alt")), ("compose:rctrl", t!("set-inputs-right-ctrl")), ("compose:menu", t!("set-inputs-menu-key")), ("compose:rwin", t!("set-inputs-right-super"))]),
                ];
                for (group, label, choices) in rows {
                    ui.label(label);
                    let now = xkb::option(&options, group);
                    let chosen = choices.iter().find(|c| c.0 == now).map_or(t!("set-inputs-custom"), |c| c.1);
                    egui::ComboBox::from_id_salt(("shell-xkb", group))
                        .width(220.0)
                        .selected_text(chosen)
                        .show_ui(ui, |ui| {
                            for (value, name) in choices {
                                if ui.selectable_label(*value == now, *name).clicked() && *value != now {
                                    keys.set("xkb_options", xkb::with_option(&options, group, value));
                                }
                            }
                        })
                        .response
                        .accessible_name(label);
                    ui.end_row();
                }
            });
        });
    }

    pub(super) fn mouse_page(&mut self, ui: &mut egui::Ui) {
        let found = plugged();
        self.with_keys(ui, |_, ui, keys| {
            if card_shown(Page::Mouse, "Pointer", found) {
                section(ui, "Pointer", &mut |ui| {
                    keys.grid(ui, "shell-mouse", &["mouse_speed", "mouse_accel", "left_handed"], |keys, ui| {
                        keys.slide(ui, "mouse_speed", t!("set-inputs-speed"), -1.0..=1.0, 0.05);
                        keys.choose(ui, "mouse_accel", t!("set-inputs-acceleration"), &[("default", t!("set-inputs-default")), ("adaptive", t!("set-inputs-adaptive")), ("flat", t!("set-inputs-flat"))]);
                        keys.choose(ui, "left_handed", t!("set-inputs-primary-button"), &[("false", t!("set-inputs-left")), ("true", t!("set-inputs-right"))]);
                    });
                    keys.switch(ui, "middle_click_paste", t!("set-inputs-middle-paste"));
                });
            }
            if card_shown(Page::Mouse, "Scrolling", found) {
                section(ui, "Scrolling", &mut |ui| {
                    if keys.has("mouse_natural_scroll") {
                        let mut on = match keys.now("mouse_natural_scroll").as_str() {
                            "on" => true,
                            "off" => false,
                            _ => keys.now("natural_scroll") == "true",
                        };
                        if controls::switch(ui, &mut on, t!("set-inputs-natural-scrolling")).changed() {
                            keys.set("mouse_natural_scroll", if on { "on" } else { "off" }.into());
                        }
                    }
                    keys.grid(ui, "shell-mouse-scroll", &["scroll_speed"], |keys, ui| {
                        keys.slide(ui, "scroll_speed", t!("set-inputs-wheel-speed"), 0.25..=4.0, 0.25);
                    });
                });
            }
        });
    }

    pub(super) fn touchpad_page(&mut self, ui: &mut egui::Ui) {
        let found = plugged();
        self.with_keys(ui, |_, ui, keys| {
            if card_shown(Page::Touchpad, "Pointer", found) {
                section(ui, "Pointer", &mut |ui| {
                    keys.grid(ui, "shell-touchpad", &["touchpad_speed", "touchpad_accel"], |keys, ui| {
                        keys.slide(ui, "touchpad_speed", t!("set-inputs-speed"), -1.0..=1.0, 0.05);
                        keys.choose(ui, "touchpad_accel", t!("set-inputs-acceleration"), &[("default", t!("set-inputs-default")), ("adaptive", t!("set-inputs-adaptive")), ("flat", t!("set-inputs-flat"))]);
                    });
                    keys.switch(ui, "disable_while_typing", t!("set-inputs-off-while-typing"));
                });
            }
            if card_shown(Page::Touchpad, "Clicking", found) {
                section(ui, "Clicking", &mut |ui| {
                    keys.switch(ui, "tap_to_click", t!("set-inputs-tap-to-click"));
                    keys.switch(ui, "tap_and_drag", t!("set-inputs-tap-and-drag"));
                    keys.grid(ui, "shell-touchpad-click", &["click_method"], |keys, ui| {
                        keys.choose(ui, "click_method", t!("set-inputs-right-click"), &[("default", t!("set-inputs-default")), ("areas", t!("set-inputs-by-corner")), ("fingers", t!("set-inputs-two-fingers"))]);
                    });
                });
            }
            if card_shown(Page::Touchpad, "Scrolling", found) {
                section(ui, "Scrolling", &mut |ui| {
                    let was = keys.now("natural_scroll") == "true";
                    keys.switch(ui, "natural_scroll", t!("set-inputs-natural-scrolling"));
                    keys.keep_mouse_scrolling(was);
                    keys.grid(ui, "shell-touchpad-scroll", &["scroll_method"], |keys, ui| {
                        keys.choose(ui, "scroll_method", t!("set-inputs-scroll-with"), &[("two-finger", t!("set-inputs-two-fingers")), ("edge", t!("set-inputs-the-edge"))]);
                    });
                });
            }
            if card_shown(Page::Touchpad, "Gestures", found) {
                section(ui, "Gestures", &mut |ui| {
                    keys.switch(ui, "gestures", t!("set-inputs-gestures"));
                    keys.grid(ui, "shell-touchpad-gestures", &["gesture_up_down", "gesture_speed"], |keys, ui| {
                        keys.choose(ui, "gesture_up_down", t!("set-inputs-three-fingers"), &[("workspaces", t!("set-inputs-workspaces")), ("overview", t!("set-inputs-overview"))]);
                        keys.slide(ui, "gesture_speed", t!("set-inputs-gesture-speed"), 0.25..=4.0, 0.25);
                    });
                });
            }
        });
    }

    pub(super) fn pen_page(&mut self, ui: &mut egui::Ui) {
        let found = plugged();
        let screens = self.screens.clone();
        self.with_keys(ui, |_, ui, keys| {
            let display = |ui: &mut egui::Ui, keys: &mut Keys, key: &'static str, salt: &str| {
                if !keys.has(key) {
                    return;
                }
                ui.label(t!("set-inputs-display"));
                let now = keys.now(key);
                let auto = t!("set-inputs-automatic");
                egui::ComboBox::from_id_salt(salt).width(220.0).selected_text(if now.is_empty() { auto } else { now.as_str() }).show_ui(ui, |ui| {
                    for s in std::iter::once(String::new()).chain(screens.iter().cloned()) {
                        if ui.selectable_label(s == now, if s.is_empty() { auto } else { s.as_str() }).clicked() && s != now {
                            keys.set(key, s);
                        }
                    }
                });
                ui.end_row();
            };
            if card_shown(Page::PenTouch, "Pen tablet", found) {
                section(ui, "Pen tablet", &mut |ui| {
                    rivet_look::prefs::grid(ui, "shell-pen", |ui| {
                        display(ui, keys, "pen_output", "shell-pen-display");
                        let buttons = [("right", t!("set-inputs-right-click")), ("middle", t!("set-inputs-middle-click")), ("back", t!("set-inputs-back")), ("forward", t!("set-inputs-forward")), ("nothing", t!("set-inputs-nothing"))];
                        for (key, label) in [("pen_button_1", t!("set-inputs-lower-button")), ("pen_button_2", t!("set-inputs-upper-button"))] {
                            if !keys.has(key) {
                                continue;
                            }
                            ui.label(label);
                            let now = keys.now(key);
                            egui::ComboBox::from_id_salt(key).width(220.0).selected_text(buttons.iter().find(|b| b.0 == now).map_or(now.as_str(), |b| b.1)).show_ui(ui, |ui| {
                                for (value, name) in buttons {
                                    if ui.selectable_label(value == now, name).clicked() && value != now {
                                        keys.set(key, value.to_string());
                                    }
                                }
                            });
                            ui.end_row();
                        }
                    });
                });
            }
            if card_shown(Page::PenTouch, "Touchscreen", found) {
                section(ui, "Touchscreen", &mut |ui| {
                    keys.grid(ui, "shell-touch", &["touch_output"], |keys, ui| display(ui, keys, "touch_output", "shell-touch-display"));
                    keys.switch(ui, "touch_gestures", t!("set-inputs-gestures"));
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys() -> Keys {
        Keys { state: crate::softcore::sample(), changes: Vec::new() }
    }

    #[test]
    fn a_default_leaves_no_line() {
        let mut k = keys();
        k.set("numlock", "true".into());
        k.set("numlock", "false".into());
        assert_eq!(k.changes, [("numlock", Some("true".to_string())), ("numlock", None)]);
    }

    #[test]
    fn the_touchpads_scrolling_leaves_the_mouses_alone() {
        let mut k = keys();
        k.keep_mouse_scrolling(true);
        assert!(k.changes.is_empty());
        k.set("natural_scroll", "false".into());
        k.keep_mouse_scrolling(true);
        assert_eq!(k.changes.last(), Some(&("mouse_natural_scroll", Some("on".to_string()))));
    }
}
