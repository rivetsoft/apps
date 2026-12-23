//! The Keyboard page every app with Preferences shows: its actions in cards by group, each with
//! its keys, which a person changes (click the row, or its Change button, and press the new
//! keys), adds to and resets, with Reset All at the bottom. Rows that can't change (arrows in a
//! list, a mouse action) are shown beside them as they are.

use eframe::egui::{self, Align, Event, Key, Layout, Sense, Vec2};

use super::{Action, Chord, Keymap, Refusal, group_words, softcore};
use rivet_i18n::t;
use crate::a11y::{Access, Role};
use crate::palette::mix;
use crate::theme::r_xs;

/// A row that can't be changed, on the card of its group.
#[derive(Clone, Copy, Debug)]
pub struct Fixed<'a> {
    pub group: &'a str,
    pub label: &'a str,
    pub keys: &'a str,
}

impl Fixed<'_> {
    /// Its words in the person's language: the message `key-SLUG` of its label (rivet_i18n::slug),
    /// from the app's catalog or rivet-look's, else the label as it is.
    pub fn words(&self) -> &str {
        let id = format!("key-{}", rivet_i18n::slug(self.label));
        rivet_i18n::find(&id).or_else(|| crate::I18N.get(&id)).unwrap_or(self.label)
    }

    /// Its keys in the person's language, when they're words ("Drag" is `keys-drag`), else as
    /// they are.
    pub fn keys_words(&self) -> &str {
        let id = format!("keys-{}", rivet_i18n::slug(self.keys));
        rivet_i18n::find(&id).or_else(|| crate::I18N.get(&id)).unwrap_or(self.keys)
    }
}

/// What the page is doing, kept between frames.
#[derive(Clone, Default)]
struct State {
    query: String,
    /// The action waiting for new keys, and whether they're added to its keys.
    listening: Option<(String, bool)>,
    /// The last keys pressed for an action that can't have them.
    refused: Option<(String, Refusal)>,
    /// Keys another action has: for which action, the keys, the other action, and whether
    /// they're added.
    taken: Option<(String, Chord, String, bool)>,
    reset_all: bool,
}

/// What was pressed while a row waited for keys.
enum Press {
    Cancel,
    Clear,
    Keys(Chord),
}

fn listen_id() -> egui::Id {
    egui::Id::unique("rivet-keys-listening")
}

/// Whether a Keyboard page waited for keys in the last frame, so the app's own keys stay quiet.
pub(super) fn listening(ctx: &egui::Context) -> bool {
    let now = ctx.cumulative_frame_nr();
    ctx.data(|d| d.get_temp::<u64>(listen_id())).is_some_and(|at| at + 1 >= now)
}

/// The first keys pressed this frame, taken out of the input with everything typed.
fn capture(ui: &mut egui::Ui) -> Option<Press> {
    ui.input_mut(|i| {
        let mut found = None;
        i.events.retain(|e| match e {
            Event::Key { key, physical_key, pressed: true, modifiers, .. } if found.is_none() => {
                let plain = !modifiers.ctrl && !modifiers.command && !modifiers.alt && !modifiers.shift;
                found = match key {
                    Key::Escape if plain => Some(Press::Cancel),
                    Key::Backspace if plain => Some(Press::Clear),
                    _ => Chord::pressed(*key, *physical_key, *modifiers).map(Press::Keys),
                };
                found.is_none()
            }
            Event::Key { .. } | Event::Text(_) | Event::Copy | Event::Cut | Event::Paste(_) => false,
            _ => true,
        });
        found
    })
}

/// Screenshot hooks, read when the page is first drawn: `RIVET_KEYS_SET="id=Ctrl+J;id2="`
/// changes keys, `RIVET_KEYS_LISTEN=id` has that row wait for keys and
/// `RIVET_KEYS_TAKEN=id=Ctrl+T` shows those keys as pressed for it.
fn shot(map: &mut Keymap) -> State {
    let mut st = State::default();
    if let Ok(set) = std::env::var("RIVET_KEYS_SET") {
        for (id, keys) in set.split(';').filter_map(|p| p.split_once('=')) {
            if let (Some(a), Ok(k)) = (map.action(id).copied(), super::parse_list(keys)) {
                map.set(&a, k);
            }
        }
    }
    if let Ok(id) = std::env::var("RIVET_KEYS_LISTEN") {
        st.listening = Some((id, false));
    }
    if let Ok(t) = std::env::var("RIVET_KEYS_TAKEN")
        && let Some((id, keys)) = t.split_once('=')
        && let (Some(a), Ok(chord)) = (map.action(id).copied(), Chord::parse(keys))
        && let Some(other) = map.used_by(&chord, a.scope, a.id)
    {
        st.taken = Some((id.to_string(), chord, other.id.to_string(), false));
    }
    st
}

/// Give `a` the keys `chord`, in place of its keys or added to them.
fn give(map: &mut Keymap, a: &Action, chord: Chord, add: bool) {
    let mut keys = if add { map.keys(a).to_vec() } else { Vec::new() };
    if !keys.contains(&chord) {
        keys.push(chord);
    }
    map.set(a, keys);
}

/// Draws the page for `map`, with `fixed` rows on the cards of their groups. True when a key
/// changed, for the app to save its settings.
pub fn page(ui: &mut egui::Ui, id: &str, map: &mut Keymap, fixed: &[Fixed]) -> bool {
    let sid = egui::Id::unique(("rivet-keys-page", id));
    let before = map.clone();
    let mut st: State = match ui.data(|d| d.get_temp(sid)) {
        Some(st) => st,
        None => shot(map),
    };

    if let Some((aid, add)) = st.listening.clone() {
        let now = ui.ctx().cumulative_frame_nr();
        ui.ctx().data_mut(|d| d.insert_temp(listen_id(), now));
        match (map.action(&aid).copied(), capture(ui)) {
            (None, _) => st.listening = None,
            (Some(_), None) => {}
            (Some(_), Some(Press::Cancel)) => st.listening = None,
            (Some(a), Some(Press::Clear)) => {
                if !add {
                    map.set(&a, Vec::new());
                }
                st.listening = None;
                st.refused = None;
            }
            (Some(a), Some(Press::Keys(chord))) => {
                if let Some(r) = map.refusal(&a, &chord) {
                    st.refused = Some((aid, r));
                } else {
                    st.refused = None;
                    st.listening = None;
                    match map.used_by(&chord, a.scope, a.id) {
                        Some(other) => st.taken = Some((aid, chord, other.id.to_string(), add)),
                        None => give(map, &a, chord, add),
                    }
                }
            }
        }
    }

    crate::search::SearchBox::new(&mut st.query, sid.with("search"), t!("keys-search")).show(ui);
    ui.add_space(14.0);
    let q = st.query.trim().to_lowercase();
    let shows = |label: &str, keys: &str, group: &str| {
        let hay = format!("{label} {keys} {group}").to_lowercase();
        q.split_whitespace().all(|w| hay.contains(w))
    };

    let mut groups: Vec<&str> = Vec::new();
    for g in map.actions().iter().map(|a| a.group).chain(fixed.iter().map(|f| f.group)) {
        if !groups.contains(&g) {
            groups.push(g);
        }
    }
    let actions = map.actions().to_vec();
    let mut any = false;
    for g in groups {
        let rows: Vec<&Action> = actions.iter().filter(|a| a.group == g && shows(words(a), &map.text(a), group_words(g))).collect();
        let still: Vec<&Fixed> = fixed.iter().filter(|f| f.group == g && shows(f.words(), f.keys_words(), group_words(g))).collect();
        if rows.is_empty() && still.is_empty() {
            continue;
        }
        any = true;
        crate::prefs::card(ui, group_words(g), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for a in rows {
                row(ui, sid, map, a, &mut st);
            }
            for f in still {
                fixed_row(ui, f);
            }
        });
    }
    if !any {
        ui.label(egui::RichText::new(t!("keys-none-match")).color(ui.visuals().weak_text_color()));
        ui.add_space(14.0);
    }

    if ui.add_enabled(map.any_changed(), egui::Button::new(t!("keys-reset-all"))).clicked() {
        st.reset_all = true;
    }
    if st.reset_all {
        let q = crate::dialog::Question::danger(t!("keys-reset-all-title"), t!("keys-reset-all")).line(t!("keys-reset-all-line"));
        match crate::dialog::confirm(ui.ctx(), sid.with("reset-all"), &q) {
            Some(crate::dialog::Answer::Yes) => {
                map.reset_all();
                st = State { query: st.query, ..State::default() };
            }
            Some(crate::dialog::Answer::No) => st.reset_all = false,
            None => {}
        }
    }

    ui.data_mut(|d| d.insert_temp(sid, st));
    *map != before
}

/// The keys as caps, right to left (call inside a right-to-left layout).
fn caps(ui: &mut egui::Ui, keys: &[String], waiting: bool) {
    let v = ui.visuals().clone();
    if waiting {
        egui::Frame::NONE.fill(v.extreme_bg_color).stroke(egui::Stroke::new(1.5, v.selection.bg_fill)).corner_radius(r_xs()).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
            ui.add(egui::Label::new(egui::RichText::new(t!("keys-press")).color(v.text_color())).selectable(false));
        });
    }
    if keys.is_empty() && !waiting {
        ui.add(egui::Label::new(egui::RichText::new(t!("keys-no-key")).color(v.weak_text_color())).selectable(false));
    }
    for k in keys.iter().rev() {
        egui::Frame::NONE.fill(v.extreme_bg_color).corner_radius(r_xs()).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
            ui.add(egui::Label::new(egui::RichText::new(k).monospace()).selectable(false));
        });
    }
}

const ROW_H: f32 = 30.0;

/// A row for an action's words and its keys. When the two don't fit side by side (long words in
/// another language, several keys), the keys go on a second line. Gives the whole row, then
/// where the words and the keys go.
fn row_rects(ui: &mut egui::Ui, words: &str, keys: &[String]) -> (egui::Rect, egui::Rect, egui::Rect) {
    let width = ui.available_width();
    let measure = |text: &str, style: egui::TextStyle| ui.painter().layout_no_wrap(text.to_string(), style.resolve(ui.style()), egui::Color32::PLACEHOLDER).size().x;
    let caps: f32 = keys.iter().map(|k| measure(k, egui::TextStyle::Monospace) + 22.0).sum();
    let tall = !keys.is_empty() && measure(words, egui::TextStyle::Body) + caps + 12.0 > width;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, if tall { ROW_H * 1.8 } else { ROW_H }), Sense::hover());
    if !tall {
        return (rect, rect, rect);
    }
    let (top, bottom) = rect.split_top_bottom_at_y(rect.top() + ROW_H * 0.8);
    (rect, top, bottom)
}

/// An action's words on the page: its menu row's, without the dots that say a menu row asks
/// for more.
fn words(a: &Action) -> &'static str {
    a.words().trim_end_matches('…')
}

/// One action: its words, its keys and what can be done to them.
fn row(ui: &mut egui::Ui, sid: egui::Id, map: &mut Keymap, a: &Action, st: &mut State) {
    let rid = sid.with(("row", a.id));
    let keys: Vec<String> = map.keys(a).iter().map(Chord::to_string).collect();
    let (rect, top, bottom) = row_rects(ui, words(a), &keys);
    let waiting = st.listening.as_ref().is_some_and(|(id, _)| id == a.id);
    let adding = st.listening.as_ref().is_some_and(|(id, add)| id == a.id && *add);
    let resp = ui.interact(rect, rid, Sense::click()).role(Role::Button, format!("{}, {}", words(a), if keys.is_empty() { t!("keys-no-key").to_string() } else { keys.join(", ") }));
    let v = ui.visuals().clone();
    let near = resp.hovered() || resp.has_focus() || waiting;
    if near {
        ui.painter().rect_filled(rect.expand2(Vec2::new(6.0, 0.0)), r_xs(), mix(v.faint_bg_color, v.text_color(), 0.05));
    }
    let mut start = resp.clicked();
    let mut add = false;
    resp.context_menu(|ui| {
        if ui.button(t!("keys-add")).clicked() {
            start = true;
            add = true;
            ui.close();
        }
        if ui.add_enabled(!map.keys(a).is_empty(), egui::Button::new(t!("keys-remove"))).clicked() {
            map.set(a, Vec::new());
            ui.close();
        }
        if ui.add_enabled(map.changed(a), egui::Button::new(t!("keys-reset"))).clicked() {
            map.reset(a);
            ui.close();
        }
    });
    let changed = map.changed(a);
    let mut reset = false;
    if top != rect {
        ui.scope_builder(egui::UiBuilder::new().max_rect(top).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.add(egui::Label::new(words(a)).truncate().selectable(false));
        });
    }
    ui.scope_builder(egui::UiBuilder::new().max_rect(bottom).layout(Layout::right_to_left(Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let shown: Vec<String> = if waiting && !adding { Vec::new() } else { keys.clone() };
        caps(ui, &shown, waiting);
        ui.add_space(6.0);
        if near && !waiting && ui.small_button(t!("keys-change")).clicked() {
            start = true;
        }
        if changed && ui.small_button(t!("keys-reset")).clicked() {
            reset = true;
        }
        if top == rect {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(egui::Label::new(words(a)).truncate().selectable(false));
            });
        }
    });
    if reset {
        map.reset(a);
        st.refused = None;
    }
    if start {
        st.listening = Some((a.id.to_string(), add));
        st.refused = None;
        st.taken = None;
        ui.memory_mut(|m| m.request_focus(rid));
    }
    let weak = v.weak_text_color();
    if let Some((id, r)) = &st.refused
        && id == a.id
    {
        ui.label(egui::RichText::new(r.words()).small().color(crate::theme::status(ui.ctx()).danger));
    }
    if let Some((id, chord, other, add)) = st.taken.clone()
        && id == a.id
    {
        let name = map.action(&other).map(words).unwrap_or_default();
        let mut done = false;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(t!("keys-used-by", action = name)).small().color(weak));
            if ui.small_button(t!("keys-replace")).clicked() {
                if let Some(o) = map.action(&other).copied() {
                    let left: Vec<Chord> = map.keys(&o).iter().copied().filter(|c| *c != chord).collect();
                    map.set(&o, left);
                }
                give(map, a, chord, add);
                done = true;
            }
            if ui.small_button(crate::dialog::cancel()).clicked() {
                done = true;
            }
        });
        if done {
            st.taken = None;
        }
    }
    if map.keys(a).iter().any(softcore::takes) {
        ui.label(egui::RichText::new(Refusal::Softcore.words()).small().color(weak));
    }
}

/// A row that can't be changed.
fn fixed_row(ui: &mut egui::Ui, f: &Fixed) {
    let keys = [f.keys_words().to_string()];
    let (rect, top, bottom) = row_rects(ui, f.words(), &keys);
    if top != rect {
        ui.scope_builder(egui::UiBuilder::new().max_rect(top).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.add(egui::Label::new(f.words()).truncate().selectable(false));
        });
    }
    ui.scope_builder(egui::UiBuilder::new().max_rect(bottom).layout(Layout::right_to_left(Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        caps(ui, &keys, false);
        if top == rect {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(egui::Label::new(f.words()).truncate().selectable(false));
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Modifiers;

    const CLOSE: Action = Action::new("close", "Close Tab", "Tabs", "Ctrl+W");
    const NEW: Action = Action::new("new", "New Tab", "Tabs", "Ctrl+T");

    fn frame(ctx: &egui::Context, map: &mut Keymap, events: Vec<Event>) -> bool {
        let mut changed = false;
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(700.0, 900.0))), events, ..Default::default() }, |ui| {
            changed = page(ui, "test", map, &[Fixed { group: "Tabs", label: "Drag a tab", keys: "Drag" }]);
        });
        out.textures_delta.clear();
        changed
    }

    fn listen(ctx: &egui::Context, id: &str, add: bool) {
        let sid = egui::Id::unique(("rivet-keys-page", "test"));
        ctx.data_mut(|d| d.insert_temp(sid, State { listening: Some((id.to_string(), add)), ..State::default() }));
    }

    fn state(ctx: &egui::Context) -> State {
        ctx.data(|d| d.get_temp(egui::Id::unique(("rivet-keys-page", "test")))).unwrap_or_default()
    }

    fn key(key: Key, modifiers: Modifiers) -> Event {
        Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers }
    }

    #[test]
    fn a_row_takes_the_next_keys_pressed() {
        let ctx = egui::Context::default();
        let mut map = Keymap::new(&[CLOSE, NEW]);
        frame(&ctx, &mut map, Vec::new());
        listen(&ctx, "close", false);
        assert!(!frame(&ctx, &mut map, Vec::new()));
        assert!(listening(&ctx), "the app's own keys stay quiet while the page waits");
        assert!(map.take(&ctx, |_| true).is_empty());
        assert!(frame(&ctx, &mut map, vec![key(Key::J, Modifiers::COMMAND)]));
        assert_eq!(map.text(&CLOSE), "Ctrl+J");
        assert!(state(&ctx).listening.is_none());
    }

    #[test]
    fn keys_in_use_ask_first_and_refused_ones_wait() {
        let ctx = egui::Context::default();
        let mut map = Keymap::new(&[CLOSE, NEW]);
        listen(&ctx, "close", false);
        assert!(!frame(&ctx, &mut map, vec![key(Key::T, Modifiers::COMMAND)]));
        let s = state(&ctx);
        assert_eq!(s.taken.as_ref().map(|t| t.2.as_str()), Some("new"));
        assert_eq!(map.text(&CLOSE), "Ctrl+W", "nothing moves until Replace");
        listen(&ctx, "close", false);
        frame(&ctx, &mut map, vec![key(Key::J, Modifiers::NONE)]);
        assert_eq!(state(&ctx).refused.map(|r| r.1), Some(Refusal::Types));
        assert!(state(&ctx).listening.is_some(), "still waiting for other keys");
        frame(&ctx, &mut map, vec![key(Key::Escape, Modifiers::NONE)]);
        assert!(state(&ctx).listening.is_none());
        assert_eq!(map.text(&CLOSE), "Ctrl+W");
    }

    #[test]
    fn backspace_leaves_no_key_and_add_keeps_the_old_ones() {
        let ctx = egui::Context::default();
        let mut map = Keymap::new(&[CLOSE, NEW]);
        listen(&ctx, "new", true);
        frame(&ctx, &mut map, vec![key(Key::F7, Modifiers::NONE)]);
        assert_eq!(map.text(&NEW), "Ctrl+T, F7");
        listen(&ctx, "close", false);
        assert!(frame(&ctx, &mut map, vec![key(Key::Backspace, Modifiers::NONE)]));
        assert!(map.keys(&CLOSE).is_empty());
    }
}
