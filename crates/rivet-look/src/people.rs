//! A field of people, as Mail's To and Calendar's Invite are: each person a chip, a box to type
//! the next one in, and suggestions while typing. Tab, Enter or a comma makes what's typed a
//! chip; Backspace in the empty box takes the last chip off; the arrows move through
//! suggestions; a click on a chip puts it back in the box to change. The app says how typed text
//! becomes people and where suggestions come from, so it knows nothing of contacts or mail.

use egui::Vec2;

use crate::theme::r_sm;

/// Someone in the field: a name (may be empty) and an address.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub email: String,
}

impl Person {
    pub fn new(name: &str, email: &str) -> Person {
        Person { name: name.trim().to_string(), email: email.trim().to_string() }
    }

    /// The name, else the address.
    pub fn shown(&self) -> &str {
        if self.name.is_empty() { &self.email } else { &self.name }
    }

    /// `Name <address>`, or the address alone.
    pub fn display(&self) -> String {
        if self.name.is_empty() || self.name.eq_ignore_ascii_case(&self.email) { self.email.clone() } else { format!("{} <{}>", self.name, self.email) }
    }
}

/// Whether `s` looks like an email address: something, an @, and a domain with a dot.
pub fn is_address(s: &str) -> bool {
    let s = s.trim();
    let Some((user, domain)) = s.rsplit_once('@') else { return false };
    !user.is_empty() && !user.contains(char::is_whitespace) && !domain.contains(['@', ' ', ',', ';', '<', '>']) && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
}

/// How an app reads the box: the people typed so far, and what's left still being typed. With
/// `all`, everything typed is people (the box is being finished); otherwise only what comes
/// before a comma, a semicolon or a new line.
pub type Parse<'a> = &'a dyn Fn(&str, bool) -> (Vec<Person>, String);

/// The app's suggestions for what's typed, leaving out the people already in the field.
pub type Find<'a> = &'a dyn Fn(&str, &[Person]) -> Vec<Person>;

/// What the field did this frame.
#[derive(Default)]
pub struct Field {
    pub changed: bool,
    pub focused: bool,
}

/// What a field holds between frames besides its people: what's typed, and the suggestion the
/// arrows are on.
#[derive(Clone, Debug, Default)]
pub struct Typing {
    pub text: String,
    pub pick: usize,
}

/// The field: `lead` draws what comes first on its line (a label), then the chips and the box.
/// `right` is room to leave at the end of the first line (for buttons drawn over it).
#[allow(clippy::too_many_arguments)]
pub fn field(ui: &mut egui::Ui, id: egui::Id, label: &str, people: &mut Vec<Person>, typing: &mut Typing, find: Find<'_>, parse: Parse<'_>, focus: bool, hint: &str, right: f32, lead: impl FnOnce(&mut egui::Ui)) -> Field {
    let v = ui.visuals().clone();
    let mut out = Field::default();
    let has_focus = ui.memory(|m| m.has_focus(id));
    let hits = if has_focus { find(&typing.text, people) } else { Vec::new() };
    typing.pick = typing.pick.min(hits.len().saturating_sub(1));
    let mut add: Vec<Person> = Vec::new();
    if has_focus {
        let take = |ui: &mut egui::Ui, k: egui::Key| ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k));
        if !hits.is_empty() && take(ui, egui::Key::ArrowDown) {
            typing.pick = (typing.pick + 1) % hits.len();
        }
        if !hits.is_empty() && take(ui, egui::Key::ArrowUp) {
            typing.pick = (typing.pick + hits.len() - 1) % hits.len();
        }
        if !typing.text.trim().is_empty() && (take(ui, egui::Key::Tab) || take(ui, egui::Key::Enter)) {
            match hits.get(typing.pick) {
                Some(h) => add.push(h.clone()),
                None => add.extend(parse(&typing.text, true).0),
            }
            typing.text.clear();
            typing.pick = 0;
        }
        if typing.text.is_empty() && !people.is_empty() && take(ui, egui::Key::Backspace) {
            people.pop();
            out.changed = true;
        }
    }
    let mut remove = None;
    let mut edit = None;
    let row = ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        lead(ui);
        for (k, p) in people.iter().enumerate() {
            // A chip that doesn't fit what's left of the line starts the next one.
            let text_w = ui.painter().layout_no_wrap(p.shown().to_string(), egui::FontId::proportional(13.0), v.text_color()).size().x;
            let chip_w = (text_w + 34.0).min(ui.max_rect().width());
            if ui.cursor().min.x + chip_w > ui.max_rect().right() && ui.cursor().min.x > ui.max_rect().left() + 1.0 {
                ui.end_row();
            }
            let bad = !is_address(&p.email);
            let fill = if bad { crate::theme::status(ui.ctx()).danger.gamma_multiply(0.18) } else { v.widgets.inactive.weak_bg_fill };
            egui::Frame::NONE.fill(fill).corner_radius(r_sm().max(10)).inner_margin(egui::Margin { left: 9, right: 3, top: 2, bottom: 2 }).show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let name = ui.add(egui::Label::new(egui::RichText::new(p.shown()).size(13.0 * crate::fonts::scale()).color(v.text_color())).sense(egui::Sense::click()).truncate());
                let tip = if bad { rivet_i18n::t!("people-not-email", address = p.email.as_str()) } else { p.display() };
                if name.on_hover_text(tip).clicked() {
                    edit = Some(k);
                }
                let x = ui.add(egui::Button::new(egui::RichText::new("✕").size(10.0 * crate::fonts::scale()).color(v.weak_text_color())).frame(false).min_size(Vec2::splat(18.0)));
                if x.on_hover_text(rivet_i18n::t!("remove")).clicked() {
                    remove = Some(k);
                }
            });
        }
        // A wrapped row's available width is the whole row's: the box takes what this line leaves,
        // or a line of its own when that's too little.
        let left = ui.max_rect().right() - ui.cursor().min.x - right - 8.0;
        let room = if left >= 120.0 { left } else { (ui.max_rect().width() - right - 8.0).max(120.0) };
        ui.add(egui::TextEdit::singleline(&mut typing.text).id(id).frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(2, 4))).desired_width(room).hint_text(if people.is_empty() { hint } else { "" })).accessible_name(label)
    });
    let resp = row.inner;
    if focus {
        resp.request_focus();
    }
    out.focused = resp.has_focus();
    // A comma, a semicolon or a pasted list finishes the people before it.
    if typing.text.contains([',', ';', '\n']) {
        let (done, rest) = parse(&typing.text, false);
        add.extend(done);
        typing.text = rest;
    }
    // Leaving the box makes what's typed a chip, so nothing is lost to a click elsewhere.
    if resp.lost_focus() && !typing.text.trim().is_empty() && !ui.input(|i| i.key_pressed(egui::Key::Tab)) {
        add.extend(parse(&typing.text, true).0);
        typing.text.clear();
    }
    if let Some(k) = edit {
        let p = people.remove(k);
        typing.text = p.display();
        out.changed = true;
        resp.request_focus();
    }
    if let Some(k) = remove {
        people.remove(k);
        out.changed = true;
    }
    if resp.changed() {
        typing.pick = 0;
    }
    // Suggestions under the box while typing.
    let open = has_focus && !hits.is_empty() && !typing.text.trim().is_empty();
    let mut clicked = None;
    egui::Popup::from_response(&resp).id(id.with("suggest")).open(open).close_behavior(egui::PopupCloseBehavior::IgnoreClicks).width(300.0).show(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (k, h) in hits.iter().enumerate() {
            let on = k == typing.pick;
            let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width().max(280.0), 40.0), egui::Sense::click());
            if on || r.hovered() {
                ui.painter().rect_filled(rect, r_sm(), if on { v.selection.bg_fill.gamma_multiply(0.6) } else { v.widgets.hovered.weak_bg_fill });
            }
            ui.painter().text(rect.left_top() + Vec2::new(10.0, 11.0), egui::Align2::LEFT_CENTER, h.shown(), crate::fonts::ui_font(13.5), v.strong_text_color());
            if !h.name.is_empty() {
                ui.painter().text(rect.left_top() + Vec2::new(10.0, 28.0), egui::Align2::LEFT_CENTER, &h.email, crate::fonts::ui_font(12.0), v.weak_text_color());
            }
            if r.clicked() {
                clicked = Some(k);
            }
        }
    });
    if let Some(k) = clicked {
        add.push(hits[k].clone());
        typing.text.clear();
        typing.pick = 0;
        resp.request_focus();
    }
    for a in add {
        if !a.email.is_empty() && !people.iter().any(|p| p.email.eq_ignore_ascii_case(&a.email)) {
            people.push(a);
            out.changed = true;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_and_how_people_read() {
        assert!(is_address("sam@example.org"));
        assert!(!is_address("sam"));
        assert!(!is_address("sam@example"));
        assert!(!is_address("sam @example.org"));
        assert_eq!(Person::new("Sam Lee", "sam@example.org").display(), "Sam Lee <sam@example.org>");
        assert_eq!(Person::new("", "sam@example.org").shown(), "sam@example.org");
    }
}
