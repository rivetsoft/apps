//! To, Cc and Bcc: the people as chips, a box to type the next one in, and suggestions from
//! contacts and the people mail came from or went to. Tab, Enter or a comma makes what's typed a
//! chip; Backspace in the empty box takes the last chip off; the arrows move through suggestions.

use eframe::egui::{self, Vec2};
use rivet_look::theme::r_sm;
use rivet_mailbox::compose::{is_address, take_addresses};
use rivet_mailbox::mime::{Addr, parse_addrs};

/// The people a field has, as the draft keeps them: "Name <address>" with commas between.
pub(super) fn join(list: &[Addr]) -> String {
    list.iter().map(Addr::display).collect::<Vec<_>>().join(", ")
}

/// How wide the labels in front of the composer's lines are, so what follows them lines up.
pub(super) const LABEL_W: f32 = 60.0;

/// The label in front of one of the composer's lines, in its column.
pub(super) fn row_label(ui: &mut egui::Ui, text: &str) {
    let weak = ui.visuals().weak_text_color();
    ui.allocate_ui_with_layout(Vec2::new(LABEL_W, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_size(Vec2::new(LABEL_W, 24.0));
        ui.add(egui::Label::new(egui::RichText::new(text).color(weak)).selectable(false));
    });
}

/// People whose name or address matches what's typed, best first: contacts, then the people
/// mail came from or went to, each address once and none already in the field.
pub(super) fn suggest(typed: &str, contacts: &[Addr], known: &[Addr], taken: &[Addr], most: usize) -> Vec<Addr> {
    let q = typed.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let score = |a: &Addr| -> Option<u8> {
        let (name, email) = (a.name.to_lowercase(), a.email.to_lowercase());
        if email.starts_with(&q) || name.starts_with(&q) {
            Some(0)
        } else if name.split_whitespace().any(|w| w.starts_with(&q)) || email.split(['.', '@', '_', '-']).any(|w| w.starts_with(&q)) {
            Some(1)
        } else if name.contains(&q) || email.contains(&q) {
            Some(2)
        } else {
            None
        }
    };
    let mut rows: Vec<(u8, usize, Addr)> = Vec::new();
    for (k, a) in contacts.iter().chain(known).enumerate() {
        if a.email.is_empty() || taken.iter().any(|t| t.email.eq_ignore_ascii_case(&a.email)) || rows.iter().any(|r| r.2.email.eq_ignore_ascii_case(&a.email)) {
            continue;
        }
        if let Some(s) = score(a) {
            rows.push((s, k, a.clone()));
        }
    }
    rows.sort_by_key(|r| (r.0, r.1));
    rows.truncate(most);
    rows.into_iter().map(|r| r.2).collect()
}

/// What the field did this frame.
#[derive(Default)]
pub(super) struct Field {
    pub changed: bool,
    pub focused: bool,
}

/// One field's row: its label, its chips and the box. \`list\` is the draft's text for it, \`typing\`
/// what's typed and not yet a chip, \`pick\` the suggestion the arrows are on.
#[allow(clippy::too_many_arguments)]
pub(super) fn field(ui: &mut egui::Ui, label: &str, id: egui::Id, list: &mut String, typing: &mut String, pick: &mut usize, find: &dyn Fn(&str, &[Addr]) -> Vec<Addr>, focus: bool, hint: &str, right: f32) -> Field {
    let v = ui.visuals().clone();
    let mut out = Field::default();
    let mut people = parse_addrs(list);
    let has_focus = ui.memory(|m| m.has_focus(id));
    let hits = if has_focus { find(typing, &people) } else { Vec::new() };
    *pick = (*pick).min(hits.len().saturating_sub(1));
    let mut add: Vec<Addr> = Vec::new();
    if has_focus {
        let take = |ui: &mut egui::Ui, k: egui::Key| ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k));
        if !hits.is_empty() && take(ui, egui::Key::ArrowDown) {
            *pick = (*pick + 1) % hits.len();
        }
        if !hits.is_empty() && take(ui, egui::Key::ArrowUp) {
            *pick = (*pick + hits.len() - 1) % hits.len();
        }
        if !typing.trim().is_empty() && (take(ui, egui::Key::Tab) || take(ui, egui::Key::Enter)) {
            match hits.get(*pick) {
                Some(h) => add.push(h.clone()),
                None => add.extend(take_addresses(typing, true).0),
            }
            typing.clear();
            *pick = 0;
        }
        if typing.is_empty() && !people.is_empty() && take(ui, egui::Key::Backspace) {
            people.pop();
            out.changed = true;
        }
    }
    let mut remove = None;
    let mut edit = None;
    let row = ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        row_label(ui, label);
        for (k, p) in people.iter().enumerate() {
            let bad = !is_address(&p.email);
            let fill = if bad { rivet_look::theme::status(ui.ctx()).danger.gamma_multiply(0.18) } else { v.widgets.inactive.weak_bg_fill };
            let chip = egui::Frame::NONE.fill(fill).corner_radius(r_sm().max(10)).inner_margin(egui::Margin { left: 9, right: 3, top: 2, bottom: 2 }).show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let name = ui.add(egui::Label::new(egui::RichText::new(p.shown()).size(13.0).color(v.text_color())).sense(egui::Sense::click()).truncate());
                let tip = if bad { format!("{} isn't an email address", p.email) } else { p.display() };
                if name.on_hover_text(tip).clicked() {
                    edit = Some(k);
                }
                let x = ui.add(egui::Button::new(egui::RichText::new("✕").size(10.0).color(v.weak_text_color())).frame(false).min_size(Vec2::splat(18.0)));
                if x.on_hover_text("Remove").clicked() {
                    remove = Some(k);
                }
            });
            let _ = chip;
        }
        // A wrapped row's available width is the whole row's: the box takes what this line leaves,
        // or a line of its own when that's too little.
        let left = ui.max_rect().right() - ui.cursor().min.x - right - 8.0;
        let room = if left >= 120.0 { left } else { (ui.max_rect().width() - right - 8.0).max(120.0) };
        ui.add(egui::TextEdit::singleline(typing).id(id).frame(egui::Frame::NONE).desired_width(room).margin(egui::Margin::symmetric(2, 4)).hint_text(if people.is_empty() { hint } else { "" })).accessible_name(label)
    });
    let resp = row.inner;
    if focus {
        resp.request_focus();
    }
    out.focused = resp.has_focus();
    // A comma, a semicolon or a pasted list finishes the people before it.
    if typing.contains([',', ';', '\n']) {
        let (done, rest) = take_addresses(typing, false);
        add.extend(done);
        *typing = rest;
    }
    // Leaving the box makes what's typed a chip, so nothing is lost to a click elsewhere.
    if resp.lost_focus() && !typing.trim().is_empty() && !ui.input(|i| i.key_pressed(egui::Key::Tab)) {
        add.extend(take_addresses(typing, true).0);
        typing.clear();
    }
    if let Some(k) = edit {
        let p = people.remove(k);
        *typing = p.display();
        out.changed = true;
        resp.request_focus();
    }
    if let Some(k) = remove {
        people.remove(k);
        out.changed = true;
    }
    if resp.changed() {
        *pick = 0;
    }
    // Suggestions under the box while typing.
    let open = has_focus && !hits.is_empty() && !typing.trim().is_empty();
    let mut clicked = None;
    egui::Popup::from_response(&resp).id(id.with("suggest")).open(open).close_behavior(egui::PopupCloseBehavior::IgnoreClicks).width(300.0).show(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (k, h) in hits.iter().enumerate() {
            let on = k == *pick;
            let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width().max(280.0), 40.0), egui::Sense::click());
            if on || r.hovered() {
                ui.painter().rect_filled(rect, r_sm(), if on { v.selection.bg_fill.gamma_multiply(0.6) } else { v.widgets.hovered.weak_bg_fill });
            }
            let name = if h.name.is_empty() { h.email.clone() } else { h.name.clone() };
            ui.painter().text(rect.left_top() + Vec2::new(10.0, 11.0), egui::Align2::LEFT_CENTER, name, rivet_look::fonts::ui_font(13.5), v.strong_text_color());
            if !h.name.is_empty() {
                ui.painter().text(rect.left_top() + Vec2::new(10.0, 28.0), egui::Align2::LEFT_CENTER, &h.email, rivet_look::fonts::ui_font(12.0), v.weak_text_color());
            }
            if r.clicked() {
                clicked = Some(k);
            }
        }
    });
    if let Some(k) = clicked {
        add.push(hits[k].clone());
        typing.clear();
        *pick = 0;
        resp.request_focus();
    }
    for a in add {
        if !people.iter().any(|p| p.email.eq_ignore_ascii_case(&a.email)) {
            people.push(a);
            out.changed = true;
        }
    }
    if out.changed {
        *list = join(&people);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggestions_rank_and_skip_people_already_there() {
        let contacts = [Addr::new("Sam Lee", "sam@example.org"), Addr::new("Samira Khan", "samira@example.org")];
        let known = [Addr::new("Lee Chen", "lee@example.org"), Addr::new("Sam", "SAM@example.org"), Addr::new("", "osam@example.net")];
        let got: Vec<String> = suggest("sam", &contacts, &known, &[], 6).into_iter().map(|a| a.email).collect();
        assert_eq!(got, ["sam@example.org", "samira@example.org", "osam@example.net"]);
        let got: Vec<String> = suggest("lee", &contacts, &known, &[Addr::new("", "lee@example.org")], 6).into_iter().map(|a| a.email).collect();
        assert_eq!(got, ["sam@example.org"]);
        assert!(suggest("  ", &contacts, &known, &[], 6).is_empty());
    }
}
