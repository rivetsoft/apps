//! The Properties block above a note's text: the frontmatter as typed rows. Each row has a
//! type icon and name (click it, or right-click, for the type, Rename and Remove) and an editor
//! that fits the type: text, number, checkbox, date with a calendar, list or tag chips, link.

use chrono::Datelike;
use eframe::egui::{self, Align2, Color32, Key, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::glyphs::{self, Glyph};
use rivet_look::theme::{r_md, r_sm, r_xs, status};
use rivet_look::{fonts, palette};

use super::*;
use crate::props::{self, PropType};

const NAME_W: f32 = 150.0;
const ROW_H: f32 = 30.0;

/// What a row asked for, carried out after the rows are drawn.
enum Act {
    Remove(usize),
    SetType(usize, PropType),
    StartRename(usize),
    StopRename,
    Rename(usize),
}

/// The type a property is edited as: chosen earlier, else worked out from it.
fn type_of(types: &mut Vec<(String, PropType)>, key: &str, v: &Value) -> PropType {
    if let Some((_, t)) = types.iter().find(|(k, _)| k == key) {
        // A file edit can turn a value into nested YAML.
        if matches!(v, Value::Raw(_)) { PropType::Raw } else { *t }
    } else {
        let t = PropType::infer(key, v);
        types.push((key.to_string(), t));
        t
    }
}

/// The properties block. Returns true when the frontmatter changed.
pub(super) fn block(ui: &mut egui::Ui, d: &mut Doc) -> bool {
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    let mut changed = false;
    let Some(fm) = d.fm.as_ref() else {
        if ui.add(egui::Button::new(egui::RichText::new(t!("props-add-block")).color(weak)).frame_when_inactive(false).corner_radius(r_sm())).role(Role::Button, t!("props-add-block-name")).on_hover_text(t!("props-add-block-tip")).clicked() {
            start(d, Place::Body);
            changed = true;
        }
        ui.add_space(18.0);
        return changed;
    };
    let count = fm.fields.iter().filter(|(k, _)| !props::hidden(k)).count();
    egui::Frame::NONE.fill(v.faint_bg_color).corner_radius(r_md()).inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 6 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 2.0;
        // ---- header: fold, title, count
        let (hr, hresp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
        if hresp.hovered() {
            ui.painter().rect_filled(hr, r_sm(), v.widgets.hovered.weak_bg_fill.gamma_multiply(0.5));
        }
        let c = Pos2::new(hr.left() + 10.0, hr.center().y);
        let tri = if d.props_open { vec![c + Vec2::new(-4.0, -2.0), c + Vec2::new(4.0, -2.0), c + Vec2::new(0.0, 3.0)] } else { vec![c + Vec2::new(-2.0, -4.0), c + Vec2::new(-2.0, 4.0), c + Vec2::new(3.0, 0.0)] };
        ui.painter().add(egui::Shape::convex_polygon(tri, weak, Stroke::NONE));
        let title = ui.painter().layout_no_wrap(t!("peek-properties").into(), fonts::ui_font(13.0), v.strong_text_color());
        let tw = title.size().x;
        ui.painter().galley(Pos2::new(hr.left() + 22.0, hr.center().y - title.size().y / 2.0), title, v.strong_text_color());
        ui.painter().text(Pos2::new(hr.left() + 30.0 + tw, hr.center().y), Align2::LEFT_CENTER, count.to_string(), fonts::ui_font(12.0), weak);
        if hresp.role(Role::Button, t!("peek-properties")).expanded(d.props_open).on_hover_text(if d.props_open { t!("props-fold") } else { t!("props-show") }).clicked() {
            d.props_open = !d.props_open;
        }
        if !d.props_open {
            return;
        }
        ui.add_space(2.0);
        changed |= editor(ui, d, Place::Body);
    });
    ui.add_space(24.0);
    changed
}

/// Where the properties are edited: above the note's text, or in Peek's Properties card
/// (narrower, so each value goes under its name).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum Place {
    #[default]
    Body,
    Panel,
}

/// A frontmatter block for a note that has none, with a tags list and a new property's name
/// being asked for.
pub(super) fn start(d: &mut Doc, place: Place) {
    let mut fm = Frontmatter::default();
    fm.set("tags", Value::List(Vec::new()));
    d.fm = Some(fm);
    d.new_prop = Some(String::new());
    d.new_type = PropType::Text;
    d.prop_place = place;
}

/// The property rows, a new property's row and "Add property": the one editor the note's
/// Properties block and Peek's Properties card both draw. Returns true when the frontmatter
/// changed.
pub(super) fn editor(ui: &mut egui::Ui, d: &mut Doc, place: Place) -> bool {
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    let mut changed = false;
    let narrow = place == Place::Panel;
    if narrow {
        // Peek keeps its width: values wrap in it rather than pushing it wider.
        ui.set_max_width(ui.available_width());
    }
    let here = d.prop_place == place;
    let Some(fm) = d.fm.as_mut() else { return false };
    let mut acts: Vec<Act> = Vec::new();
    // Name on the left, value on the right: in Peek the names take what the longest needs. In a
    // panel too narrow for that, each value goes under its name.
    let full = ui.available_width();
    let longest = fm.fields.iter().filter(|(k, _)| !props::hidden(k)).map(|(k, _)| ui.painter().layout_no_wrap(k.clone(), fonts::ui_font(13.0), weak).size().x).fold(0.0, f32::max);
    let name_w = if narrow { (longest + 34.0).clamp(72.0, NAME_W) } else { NAME_W };
    let stack = full - name_w - 30.0 < 96.0;
    // ---- the rows
    for i in 0..fm.fields.len() {
        let key = fm.fields[i].0.clone();
        if props::hidden(&key) {
            continue;
        }
        let ty = type_of(&mut d.types, &key, &fm.fields[i].1);
        let row_id = egui::Id::unique(("prop-row", place, i));
        // Pointed at, or holding the keyboard, last frame: its quiet controls show.
        let hot = ui.ctx().data(|m| m.get_temp::<bool>(row_id)).unwrap_or(false);
        let bg = ui.painter().add(egui::Shape::Noop);
        let renaming = d.renaming.as_mut().filter(|(ri, _)| *ri == i && here).map(|(_, buf)| buf);
        let inputs = &mut d.item_input;
        let item_key = format!("{place:?}/{key}");
        let row = if stack {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let w = (ui.available_width() - 40.0).max(60.0);
                    if let Some(a) = name_ui(ui, renaming, &key, ty, i, w) {
                        acts.push(a);
                    }
                    if remove_ui(ui, hot) {
                        acts.push(Act::Remove(i));
                    }
                });
                egui::Frame::NONE.inner_margin(egui::Margin { left: 22, right: 4, top: 0, bottom: 4 }).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if value_ui(ui, &item_key, ty, &mut fm.fields[i].1, inputs, hot) {
                            changed = true;
                        }
                    });
                });
            })
            .response
        } else {
            ui.horizontal(|ui| {
                ui.set_min_height(ROW_H);
                ui.spacing_mut().item_spacing.x = 6.0;
                if let Some(a) = name_ui(ui, renaming, &key, ty, i, name_w) {
                    acts.push(a);
                }
                // The value, up to the remove button.
                let value_w = (ui.available_width() - 30.0).max(80.0);
                ui.allocate_ui_with_layout(Vec2::new(value_w, ROW_H - 4.0), egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true), |ui| {
                    ui.set_width(value_w);
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                    if value_ui(ui, &item_key, ty, &mut fm.fields[i].1, inputs, hot) {
                        changed = true;
                    }
                });
                // Remove: shown while the row is pointed at.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if remove_ui(ui, hot) {
                        acts.push(Act::Remove(i));
                    }
                });
            })
            .response
        };
        let rr = row.rect.expand2(Vec2::new(4.0, 0.0));
        let hovered = ui.rect_contains_pointer(rr);
        let focused = ui.ctx().memory(|m| m.focused()).and_then(|id| ui.ctx().read_response(id)).is_some_and(|r| rr.contains(r.rect.center()));
        ui.ctx().data_mut(|m| m.insert_temp(row_id, hovered || focused));
        if hovered {
            ui.painter().set(bg, egui::Shape::rect_filled(rr, r_sm(), v.extreme_bg_color.gamma_multiply(0.4)));
        }
    }
    // ---- a new property: its type and name
    ui.add_space(2.0);
    if here && let Some(mut name) = d.new_prop.take() {
        let mut keep = true;
        ui.horizontal_wrapped(|ui| {
            ui.set_min_height(ROW_H);
            ui.spacing_mut().item_spacing.x = 6.0;
            let t = d.new_type;
            let (tr, tresp) = ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::click());
            ui.painter().rect_filled(tr, r_sm(), if tresp.hovered() { v.widgets.hovered.weak_bg_fill } else { v.extreme_bg_color });
            type_icon(ui.painter(), Rect::from_center_size(tr.center(), Vec2::splat(14.0)), t, v.text_color());
            let tresp = tresp.role(Role::Button, t!("props-type-is", kind = t.label())).on_hover_text(t!("props-type-tip", kind = t.label()));
            egui::Popup::menu(&tresp).show(|ui| {
                ui.set_min_width(160.0);
                for c in PropType::CHOICES {
                    if type_item(ui, c, c == t).clicked() {
                        d.new_type = c;
                        ui.close();
                    }
                }
            });
            let r = ui.add(egui::TextEdit::singleline(&mut name).hint_text(t!("props-name")).font(fonts::ui_font(13.0)).desired_width(if narrow { (ui.available_width() - 32.0).max(80.0) } else { NAME_W + 40.0 })).accessible_name(t!("props-name"));
            let menu_open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&tresp));
            if !r.has_focus() && !r.lost_focus() && !menu_open {
                r.request_focus();
            }
            // Typing a known name picks its usual type.
            if r.changed() {
                let n = name.trim().to_ascii_lowercase();
                if n == "tags" || n == "tag" {
                    d.new_type = PropType::Tags;
                } else if ["created", "updated", "modified", "date", "due"].contains(&n.as_str()) {
                    d.new_type = PropType::Date;
                }
            }
            let enter = ui.input(|i| i.key_pressed(Key::Enter));
            let n = name.trim().replace(':', "");
            let ok = !n.is_empty() && fm.get(&n).is_none() && !props::hidden(&n);
            if ui.add_enabled(ok, egui::Button::new(t!("props-add")).corner_radius(r_sm())).clicked() || (r.lost_focus() && enter && ok) {
                fm.fields.push((n.clone(), d.new_type.empty()));
                d.types.retain(|(k, _)| *k != n);
                d.types.push((n, d.new_type));
                changed = true;
                keep = false;
            } else if (r.lost_focus() && !enter && !menu_open && name.trim().is_empty()) || ui.input(|i| i.key_pressed(Key::Escape)) {
                keep = false;
            }
            if ui.add(egui::Button::new(egui::RichText::new(t!("props-cancel")).color(weak)).frame_when_inactive(false).corner_radius(r_sm())).clicked() {
                keep = false;
            }
        });
        if keep {
            d.new_prop = Some(name);
        }
    } else if ui.add(egui::Button::new(egui::RichText::new(t!("props-add-one")).size(12.5 * rivet_look::fonts::scale()).color(weak)).frame_when_inactive(false).corner_radius(r_sm())).clicked() {
        d.new_prop = Some(String::new());
        d.new_type = PropType::Text;
        d.prop_place = place;
    }
    // ---- carry out the rows' choices
    for a in acts {
        let Some(fm) = d.fm.as_mut() else { break };
        match a {
            Act::Remove(i) if i < fm.fields.len() => {
                let (k, _) = fm.fields.remove(i);
                d.types.retain(|(n, _)| *n != k);
                changed = true;
            }
            Act::SetType(i, t) if i < fm.fields.len() => {
                let (k, val) = &mut fm.fields[i];
                *val = t.convert(val);
                let k = k.clone();
                d.types.retain(|(n, _)| *n != k);
                d.types.push((k, t));
                changed = true;
            }
            Act::StartRename(i) if i < fm.fields.len() => {
                d.renaming = Some((i, fm.fields[i].0.clone()));
                d.prop_place = place;
            }
            Act::StopRename => d.renaming = None,
            Act::Rename(i) if i < fm.fields.len() => {
                if let Some((_, buf)) = d.renaming.take() {
                    let n = buf.trim().replace(':', "");
                    let old = fm.fields[i].0.clone();
                    if !n.is_empty() && n != old && fm.get(&n).is_none() {
                        fm.fields[i].0 = n.clone();
                        for (k, _) in &mut d.types {
                            if *k == old {
                                *k = n.clone();
                            }
                        }
                        changed = true;
                    }
                }
            }
            _ => {}
        }
    }
    changed
}

/// A property's name: its type's icon and the name, which opens its menu (type, Rename,
/// Remove) on a click or right-click; or the box its new name is typed in.
fn name_ui(ui: &mut egui::Ui, renaming: Option<&mut String>, key: &str, ty: PropType, i: usize, w: f32) -> Option<Act> {
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    let mut act = None;
    if let Some(buf) = renaming {
        let r = ui.add_sized([w, 24.0], egui::TextEdit::singleline(buf).font(fonts::ui_font(13.0))).accessible_name(t!("props-name"));
        if !r.has_focus() && !r.lost_focus() {
            r.request_focus();
        }
        if r.lost_focus() {
            act = Some(if ui.input(|i| i.key_pressed(Key::Escape)) { Act::StopRename } else { Act::Rename(i) });
        }
        return act;
    }
    let (nr, nresp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::click());
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&nresp));
    if nresp.hovered() || open {
        ui.painter().rect_filled(nr, r_sm(), v.widgets.hovered.weak_bg_fill);
    }
    let gr = Rect::from_center_size(Pos2::new(nr.left() + 13.0, nr.center().y), Vec2::splat(14.0));
    type_icon(ui.painter(), gr, ty, weak);
    let text_r = Rect::from_min_max(Pos2::new(nr.left() + 28.0, nr.top()), Pos2::new(nr.right() - 4.0, nr.bottom()));
    ui.painter().with_clip_rect(text_r).text(text_r.left_center(), Align2::LEFT_CENTER, key, fonts::ui_font(13.0), palette::mix(weak, v.text_color(), 0.45));
    let nresp = nresp.role(Role::Button, t!("props-property", name = key)).described(t!("props-property-described", kind = ty.label())).on_hover_text(t!("props-property-tip", name = key, kind = ty.label()));
    // One menu for a click or a right-click.
    let cmd = (nresp.clicked() || nresp.secondary_clicked()).then_some(egui::SetOpenCommand::Toggle);
    egui::Popup::menu(&nresp).open_memory(cmd).show(|ui| {
        ui.set_min_width(180.0);
        ui.label(egui::RichText::new(t!("props-type")).small().color(weak));
        if ty == PropType::Raw {
            ui.label(egui::RichText::new(t!("props-nested")).color(weak));
        } else {
            for t in PropType::CHOICES {
                if type_item(ui, t, t == ty).clicked() && t != ty {
                    act = Some(Act::SetType(i, t));
                    ui.close();
                }
            }
        }
        ui.separator();
        if ui.button(t!("props-rename")).clicked() {
            act = Some(Act::StartRename(i));
            ui.close();
        }
        if ui.button(egui::RichText::new(t!("props-remove")).color(status(ui.ctx()).danger)).clicked() {
            act = Some(Act::Remove(i));
            ui.close();
        }
    });
    act
}

/// A row's ×, shown while the row is pointed at. Returns true when it was clicked.
fn remove_ui(ui: &mut egui::Ui, visible: bool) -> bool {
    let weak = ui.visuals().weak_text_color();
    let b = egui::Button::new(egui::RichText::new("×").size(15.0 * rivet_look::fonts::scale()).color(weak)).frame_when_inactive(false).min_size(Vec2::splat(24.0)).corner_radius(r_sm());
    ui.add_visible(visible, b).role(Role::Button, t!("props-remove-property")).on_hover_text(t!("props-remove-property-tip")).clicked()
}

/// One type in a menu: its icon and name, ticked when it's the current one.
fn type_item(ui: &mut egui::Ui, t: PropType, on: bool) -> egui::Response {
    let r = ui.add(egui::Button::selectable(on, format!("        {}", t.label())).min_size(Vec2::new(0.0, 24.0)));
    let g = Rect::from_center_size(Pos2::new(r.rect.left() + 16.0, r.rect.center().y), Vec2::splat(13.0));
    let col = if on { ui.visuals().selection.stroke.color } else { ui.visuals().text_color() };
    type_icon(ui.painter(), g, t, col);
    r
}

/// The editor for one value. Returns true when it changed. At rest a value is plain text, chips
/// or a check box; a box shows only while it's pointed at or typed in, and `hot` (the row is
/// pointed at or holds the keyboard) brings out its quiet buttons.
fn value_ui(ui: &mut egui::Ui, key: &str, ty: PropType, val: &mut Value, inputs: &mut std::collections::HashMap<String, String>, hot: bool) -> bool {
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    let danger = status(ui.ctx()).danger;
    let mut changed = false;
    match (ty, &mut *val) {
        (PropType::Raw, Value::Raw(r)) => {
            ui.add(egui::Label::new(egui::RichText::new(r.trim()).monospace().size(12.0 * rivet_look::fonts::scale()).color(weak)).wrap()).on_hover_text(t!("props-nested-tip"));
        }
        (PropType::Checkbox, Value::Text(t)) => {
            let mut b = props::parse_bool(t).unwrap_or(false);
            if ui.checkbox(&mut b, "").changed() {
                *t = if b { "true" } else { "false" }.into();
                changed = true;
            }
        }
        (PropType::Number, Value::Text(t)) => {
            let bad = !t.trim().is_empty() && t.trim().parse::<f64>().is_err();
            let r = field(ui, t, t!("props-empty"), 120.0, bad.then_some(danger)).accessible_name(t!("prop-type-number"));
            if bad {
                r.clone().on_hover_text(t!("props-not-a-number"));
            }
            if r.changed() {
                t.retain(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E'));
                changed = true;
            }
            changed |= cancelled(ui, &r, t);
        }
        (PropType::Date, Value::Text(t)) => {
            let bad = !t.trim().is_empty() && props::parse_date(t).is_none();
            let dw = ui.painter().layout_no_wrap("0000-00-00".into(), fonts::ui_font(13.0), weak).size().x + 14.0;
            let r = field(ui, t, "YYYY-MM-DD", dw, bad.then_some(danger)).accessible_name(t!("prop-type-date"));
            if r.changed() {
                changed = true;
            }
            changed |= cancelled(ui, &r, t);
            if bad {
                r.on_hover_text(t!("props-date-format"));
            } else if let Some(day) = props::parse_date(t)
                && ui.available_width() > 70.0
            {
                ui.label(egui::RichText::new(rivet_i18n::fmt::weekday_name(day.weekday().number_from_monday(), false)).font(fonts::ui_font(12.0)).color(weak));
            }
            // The calendar: a quiet button while the row is pointed at, or while it's open.
            let (cr, cresp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
            let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&cresp));
            if hot || open {
                if cresp.hovered() || open {
                    ui.painter().rect_filled(cr, r_sm(), v.widgets.hovered.weak_bg_fill);
                }
                type_icon(ui.painter(), Rect::from_center_size(cr.center(), Vec2::splat(13.0)), PropType::Date, if cresp.hovered() { v.text_color() } else { weak });
            }
            let cresp = cresp.role(Role::Button, t!("props-pick-date")).on_hover_text(t!("props-pick-date-tip"));
            egui::Popup::menu(&cresp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                if let Some(day) = calendar(ui, t) {
                    *t = props::with_date(t, day);
                    changed = true;
                    ui.close();
                }
            });
        }
        (PropType::Link, Value::Text(t)) => {
            let w = (ui.available_width() - 30.0).max(60.0);
            let col = if props::is_url(t) { Some(v.hyperlink_color) } else { None };
            let r = field(ui, t, "https://", w, col).accessible_name(t!("prop-type-link"));
            if r.changed() {
                changed = true;
            }
            changed |= cancelled(ui, &r, t);
            let ok = props::is_url(t);
            let (br, bresp) = ui.allocate_exact_size(Vec2::splat(22.0), if ok { Sense::click() } else { Sense::hover() });
            if ok {
                if bresp.hovered() {
                    ui.painter().rect_filled(br, r_sm(), v.widgets.hovered.weak_bg_fill);
                }
                type_icon(ui.painter(), Rect::from_center_size(br.center(), Vec2::splat(13.0)), PropType::Link, if bresp.hovered() { v.text_color() } else { weak });
                if bresp.role(Role::Button, t!("props-open-link")).on_hover_text(t!("props-open-link-tip")).clicked() {
                    let _ = rivet_xdg::launch::open_url(t.trim());
                }
            }
        }
        (PropType::List | PropType::Tags, Value::List(items)) => {
            let tags = ty == PropType::Tags;
            let mut drop: Option<usize> = None;
            for (j, item) in items.iter().enumerate() {
                let (fill, fg) = if tags { (palette::mix(v.faint_bg_color, v.selection.bg_fill, 0.30), v.text_color()) } else { (palette::mix(v.faint_bg_color, v.text_color(), 0.09), v.text_color()) };
                if chip(ui, &if tags { format!("#{item}") } else { item.clone() }, fill, fg, weak) {
                    drop = Some(j);
                }
            }
            // Adding one: a quiet + while the row is pointed at, a box once it's clicked.
            let adding_id = egui::Id::unique(("prop-adding", key));
            let input = inputs.entry(key.to_string()).or_default();
            let adding = ui.ctx().data(|m| m.get_temp::<bool>(adding_id)).unwrap_or(false) || !input.is_empty();
            let hint = if tags { t!("todos-add-tag") } else { t!("props-add-item") };
            if adding {
                let r = field(ui, input, "", 90.0, None).accessible_name(hint);
                if !r.has_focus() && !r.lost_focus() && ui.ctx().data(|m| m.get_temp::<bool>(adding_id.with("focus"))).unwrap_or(false) {
                    r.request_focus();
                    ui.ctx().data_mut(|m| m.remove::<bool>(adding_id.with("focus")));
                }
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                let esc = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape));
                // Backspace in an empty box takes the last one off.
                if r.has_focus() && input.is_empty() && ui.input(|i| i.key_pressed(Key::Backspace)) && !items.is_empty() {
                    drop = Some(items.len() - 1);
                }
                let typed_sep = r.changed() && (input.ends_with(',') || (tags && input.ends_with(' ')));
                if esc {
                    input.clear();
                } else if enter || typed_sep {
                    let seps: &[char] = if tags { &[',', ' '] } else { &[','] };
                    for t in input.split(seps).map(|t| t.trim().trim_start_matches(if tags { "#" } else { "" })).filter(|t| !t.is_empty()) {
                        if !items.iter().any(|x| x.eq_ignore_ascii_case(t)) {
                            items.push(t.to_string());
                        }
                    }
                    input.clear();
                    changed = true;
                    r.request_focus();
                }
                // Done adding when the box is left empty.
                if (r.lost_focus() && !enter) || (!r.has_focus() && input.is_empty() && !enter && !typed_sep && !r.gained_focus() && !ui.ctx().data(|m| m.get_temp::<bool>(adding_id.with("focus"))).unwrap_or(false) && !hot) {
                    ui.ctx().data_mut(|m| m.remove::<bool>(adding_id));
                }
            } else if hot || items.is_empty() {
                let b = egui::Button::new(egui::RichText::new("+").font(fonts::ui_font(14.0)).color(weak)).frame_when_inactive(false).min_size(Vec2::splat(22.0)).corner_radius(r_sm());
                if ui.add(b).role(Role::Button, hint).on_hover_text(hint).clicked() {
                    ui.ctx().data_mut(|m| {
                        m.insert_temp(adding_id, true);
                        m.insert_temp(adding_id.with("focus"), true);
                    });
                }
            }
            if let Some(j) = drop {
                items.remove(j);
                changed = true;
            }
        }
        // Text, and anything whose value doesn't fit its type yet.
        (_, Value::Text(t)) => {
            let w = ui.available_width();
            let r = field(ui, t, t!("props-empty"), w, None).accessible_name(t!("props-value"));
            shot_focus(key, &r);
            if r.changed() {
                changed = true;
            }
            changed |= cancelled(ui, &r, t);
        }
        (_, other) => {
            ui.label(egui::RichText::new(other.as_text()).color(weak));
        }
    }
    changed
}

/// Checks: RIVET_NOTES_PROP_FOCUS=NAME keeps the keyboard in the note's own NAME property's box,
/// to show how a box looks while it's typed in.
fn shot_focus(key: &str, r: &egui::Response) {
    static WANT: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    let Some(want) = WANT.get_or_init(|| std::env::var("RIVET_NOTES_PROP_FOCUS").ok()) else { return };
    if key == format!("{:?}/{want}", Place::Body) {
        r.request_focus();
    }
}

/// A value's text box: plain text at rest, a soft fill while pointed at, and an outline while
/// it's typed in (Retro's ink, Modern's accent). Clicking the text edits it in place.
fn field(ui: &mut egui::Ui, text: &mut String, hint: &str, w: f32, color: Option<Color32>) -> egui::Response {
    let v = ui.visuals().clone();
    let id = ui.next_auto_id();
    // Too long for its room and not being typed in: shown cut short with "…", whole on hover.
    if !ui.memory(|m| m.has_focus(id)) && !text.is_empty() {
        let font = fonts::ui_font(13.0);
        let col = color.unwrap_or(v.text_color());
        let whole = ui.painter().layout_no_wrap(text.clone(), font.clone(), col);
        if whole.size().x + 12.0 > w {
            let mut job = egui::text::LayoutJob::simple_singleline(text.clone(), font, col);
            job.wrap = egui::text::TextWrapping::truncate_at_width(w - 12.0);
            let g = ui.painter().layout_job(job);
            let (rect, r) = ui.allocate_exact_size(Vec2::new(w, whole.size().y + 6.0), Sense::click());
            if r.hovered() {
                ui.painter().rect_filled(rect, r_sm(), v.widgets.hovered.weak_bg_fill);
            }
            ui.painter().galley(rect.min + Vec2::new(6.0, 3.0), g, col);
            if r.clicked() {
                ui.memory_mut(|m| m.request_focus(id));
            }
            return r.on_hover_text(text.as_str());
        }
    }
    let under = ui.painter().add(egui::Shape::Noop);
    let edit = egui::TextEdit::singleline(text).id(id).hint_text(egui::RichText::new(hint).color(v.weak_text_color().gamma_multiply(0.7))).font(fonts::ui_font(13.0)).frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(6, 3))).desired_width(w).text_color_opt(color);
    let r = ui.add(edit);
    if r.has_focus() {
        let ink = if rivet_look::theme::retro() { Stroke::new(1.5, v.text_color()) } else { Stroke::new(1.0, v.selection.bg_fill) };
        ui.painter().set(under, egui::Shape::Vec(vec![egui::Shape::rect_filled(r.rect, r_sm(), v.extreme_bg_color), egui::Shape::rect_stroke(r.rect, r_sm(), ink, egui::StrokeKind::Inside)]));
    } else if r.hovered() {
        ui.painter().set(under, egui::Shape::rect_filled(r.rect, r_sm(), v.widgets.hovered.weak_bg_fill));
    }
    r
}

/// Esc in a value's box puts back what it held when the box took the keyboard. Returns true
/// when that changed the value.
fn cancelled(ui: &egui::Ui, r: &egui::Response, text: &mut String) -> bool {
    let id = r.id.with("before");
    if r.gained_focus() {
        ui.ctx().data_mut(|m| m.insert_temp(id, text.clone()));
    }
    if r.lost_focus() {
        let before = ui.ctx().data_mut(|m| m.remove_temp::<String>(id));
        if ui.input(|i| i.key_pressed(Key::Escape))
            && let Some(b) = before
            && b != *text
        {
            *text = b;
            return true;
        }
    }
    false
}

/// A chip; its × shows while it's pointed at. Returns true when the × was clicked.
fn chip(ui: &mut egui::Ui, text: &str, fill: Color32, fg: Color32, weak: Color32) -> bool {
    let g = ui.painter().layout_no_wrap(text.to_string(), fonts::ui_font(12.5), fg);
    let size = Vec2::new(g.size().x + 26.0, 22.0);
    let (r, resp) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(r, r_xs(), fill);
    let xr = Rect::from_center_size(Pos2::new(r.right() - 9.0, r.center().y), Vec2::splat(14.0));
    let x = ui.interact(xr, resp.id.with("x"), Sense::click());
    let show_x = resp.hovered() || x.hovered() || x.has_focus();
    ui.painter().galley(Pos2::new(r.left() + 8.0, r.center().y - g.size().y / 2.0), g, fg);
    if show_x {
        if x.hovered() {
            ui.painter().rect_filled(xr, r_xs(), fill.gamma_multiply(1.6));
        }
        ui.painter().text(xr.center(), Align2::CENTER_CENTER, "×", fonts::ui_font(12.0), if x.hovered() { fg } else { weak });
    }
    x.role(Role::Button, t!("props-remove-item", item = text)).on_hover_text(t!("props-remove")).clicked()
}

/// A month to pick a day from. Returns the day clicked.
pub(super) fn calendar(ui: &mut egui::Ui, value: &str) -> Option<chrono::NaiveDate> {
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    let today = chrono::Local::now().date_naive();
    let picked = props::parse_date(value);
    let id = egui::Id::unique("prop-calendar-month");
    let mut month = ui.ctx().data(|m| m.get_temp::<chrono::NaiveDate>(id)).or(picked).unwrap_or(today);
    month = month.with_day(1).unwrap_or(month);
    let mut out = None;
    // Month and year between the previous and next buttons.
    let (hr, _) = ui.allocate_exact_size(Vec2::new(7.0 * 32.0, 28.0), Sense::hover());
    ui.painter().text(hr.center(), Align2::CENTER_CENTER, crate::when::month_year(month), fonts::ui_font(13.5), v.strong_text_color());
    let nav = |ui: &mut egui::Ui, r: Rect, text: &str, tip: &str| ui.put(r, egui::Button::new(egui::RichText::new(text).size(16.0 * rivet_look::fonts::scale())).frame_when_inactive(false).corner_radius(r_sm())).role(Role::Button, tip).on_hover_text(tip).clicked();
    if nav(ui, Rect::from_min_size(hr.min, Vec2::splat(28.0)), "‹", t!("props-previous-month")) {
        month = month.checked_sub_months(chrono::Months::new(1)).unwrap_or(month);
    }
    if nav(ui, Rect::from_min_size(hr.right_top() - Vec2::new(28.0, 0.0), Vec2::splat(28.0)), "›", t!("props-next-month")) {
        month = month.checked_add_months(chrono::Months::new(1)).unwrap_or(month);
    }
    let cell = Vec2::new(32.0, 28.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for n in (1..=7).map(|d| t!("picker-weekday", day = d)) {
            let (r, _) = ui.allocate_exact_size(Vec2::new(cell.x, 20.0), Sense::hover());
            ui.painter().text(r.center(), Align2::CENTER_CENTER, &n, fonts::ui_font(11.0), weak);
        }
    });
    let start = month - chrono::Days::new(month.weekday().num_days_from_monday() as u64);
    for week in 0..6 {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for k in 0..7 {
                let day = start + chrono::Days::new(week * 7 + k);
                let (r, resp) = ui.allocate_exact_size(cell, Sense::click());
                let resp = resp.role(Role::Button, crate::when::full(day)).selected(Some(day) == picked);
                let inner = r.shrink2(Vec2::new(2.0, 1.0));
                let sel = Some(day) == picked;
                if sel {
                    ui.painter().rect_filled(inner, r_sm(), v.selection.bg_fill);
                } else if resp.hovered() {
                    ui.painter().rect_filled(inner, r_sm(), v.widgets.hovered.weak_bg_fill);
                }
                if day == today && !sel {
                    ui.painter().rect_stroke(inner, r_sm(), Stroke::new(1.0, v.selection.bg_fill), egui::StrokeKind::Inside);
                }
                let fg = if sel {
                    v.selection.stroke.color
                } else if day.month() == month.month() {
                    v.text_color()
                } else {
                    weak.gamma_multiply(0.6)
                };
                ui.painter().text(r.center(), Align2::CENTER_CENTER, day.day().to_string(), fonts::ui_font(12.5), fg);
                if resp.clicked() {
                    out = Some(day);
                }
            }
        });
    }
    ui.add_space(4.0);
    if ui.add(egui::Button::new(t!("todos-today")).corner_radius(r_sm())).clicked() {
        out = Some(today);
    }
    ui.ctx().data_mut(|m| m.insert_temp(id, month));
    if out.is_some() {
        ui.ctx().data_mut(|m| m.remove::<chrono::NaiveDate>(id));
    }
    out
}

/// A property type's icon: Rivet's glyph for it, or the icon theme's tag and link.
fn type_icon(p: &egui::Painter, r: Rect, t: PropType, col: Color32) {
    match t {
        PropType::Text => glyphs::paint(p, r, Glyph::Text, col),
        PropType::Number => glyphs::paint(p, r, Glyph::Number, col),
        PropType::Checkbox => glyphs::paint(p, r, Glyph::CheckBox, col),
        PropType::Date => glyphs::paint(p, r, Glyph::Calendar, col),
        PropType::List => glyphs::paint(p, r, Glyph::List, col),
        PropType::Tags => rivet_look::icon::paint(p, r, rivet_look::icon::Icon::Hashtag, col, false),
        PropType::Link => rivet_look::icon::paint(p, r, rivet_look::icon::Icon::Link, col, false),
        PropType::Raw => {
            p.text(r.center(), Align2::CENTER_CENTER, "{ }", fonts::ui_font(10.5), col);
        }
    }
}
