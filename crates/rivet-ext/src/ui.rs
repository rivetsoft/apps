//! What the apps draw for plugins, the same in each: the Plugins page of Preferences, the rows
//! of a plugin's panel, and (API 3) a plugin's declarative view ([view_height], [paint_view]).

use egui::{Color32, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use rivet_ext_protocol::view::{Node, Tone};
use rivet_look::fonts;

use crate::host::{Host, Row};
use crate::manifest::SettingKind;
use rivet_i18n::t;

pub mod cover;
mod get;

/// The icons of the Plugins page in Preferences' sidebar, first found wins.
pub const ICONS: &[&str] = &["application-x-addon-symbolic", "preferences-plugin-symbolic", "system-run-symbolic"];

/// The Plugins page, in two tabs. Installed: each plugin with something for this app, its switch
/// (one for every app it adds to), what it may see and change, and its settings while it's on.
/// Get Plugins: the ones in the list for this app, to install or update. `app` is the app's
/// name, `Rivet Notes`.
pub fn page(ui: &mut egui::Ui, host: &mut Host, app: &str) {
    let shared = get::state(ui.ctx(), host);
    let mut tab = get::lock(&shared).tab;
    if rivet_look::widgets::segmented(ui, &mut tab, &[(get::Tab::Installed, t!("installed")), (get::Tab::Get, t!("get-plugins"))]).changed() {
        get::lock(&shared).tab = tab;
    }
    ui.add_space(16.0);
    match tab {
        get::Tab::Installed => installed(ui, host, app),
        get::Tab::Get => get::show(ui, host, app, &shared),
    }
}

/// The Installed tab of the Plugins page.
fn installed(ui: &mut egui::Ui, host: &mut Host, app: &str) {
    let weak = ui.visuals().weak_text_color();
    let status = rivet_look::theme::status(ui.ctx());
    let mut turn: Option<(String, bool)> = None;
    let mut set: Option<(String, String, String)> = None;
    let mut allow: Option<String> = None;
    rivet_look::prefs::card(ui, t!("installed"), |ui| {
        if host.plugins().is_empty() {
            ui.label(egui::RichText::new(t!("no-plugins", app = app)).color(weak));
        }
        for (i, p) in host.plugins().iter().enumerate() {
            if i > 0 {
                ui.add_space(14.0);
            }
            let m = &p.manifest;
            let mut on = p.on;
            let waits = p.no_sandbox && !host.allows_unsandboxed(&m.id);
            let hint = match (&p.revoked, &p.needs) {
                (Some(why), _) => t!("revoked-hint", reason = why.as_str()),
                (None, Some(n)) => t!("needs", what = n.as_str()),
                (None, None) if p.on && waits => t!("no-sandbox-hint").into(),
                (None, None) => m.description.clone(),
            };
            let row = rivet_look::widgets::switch_row_with(ui, &mut on, p.revoked.is_none() && (p.needs.is_none() || p.on), &m.name, &hint, |ui| {
                get::permission_tags(ui, |p| m.can(p));
                if p.no_sandbox && !waits {
                    rivet_look::widgets::tag(ui, t!("tag-no-sandbox"), status.warning);
                }
            });
            if row.changed() {
                turn = Some((m.id.clone(), on));
            }
            if p.on && waits && p.needs.is_none() && p.revoked.is_none() {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    if ui.button(t!("run-unsandboxed")).clicked() {
                        allow = Some(m.id.clone());
                    }
                });
            }
            if p.on && !waits && p.needs.is_none() && p.revoked.is_none() {
                for s in &m.settings {
                    ui.add_space(6.0);
                    let now = host.value(&m.id, &s.key).to_string();
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        match s.kind {
                            SettingKind::Toggle => {
                                let mut b = now == "true";
                                if ui.checkbox(&mut b, &s.label).on_hover_text(&s.hint).changed() {
                                    set = Some((m.id.clone(), s.key.clone(), if b { "true".into() } else { String::new() }));
                                }
                            }
                            SettingKind::Choice => {
                                ui.label(&s.label);
                                let shown = if now.is_empty() { s.choices.first().cloned().unwrap_or_default() } else { now.clone() };
                                let r = egui::ComboBox::from_id_salt(("rivet-ext-choice", &m.id, &s.key)).selected_text(&shown).show_ui(ui, |ui| {
                                    for c in &s.choices {
                                        if ui.selectable_label(*c == shown, c).clicked() && *c != shown {
                                            set = Some((m.id.clone(), s.key.clone(), c.clone()));
                                        }
                                    }
                                });
                                if !s.hint.is_empty() {
                                    r.response.on_hover_text(&s.hint);
                                }
                            }
                            SettingKind::Text | SettingKind::Folder | SettingKind::Number => {
                                ui.label(&s.label);
                                // What's typed is kept aside until the field is left, so the
                                // plugin isn't started again for each letter.
                                let draft = egui::Id::unique(("rivet-ext-setting", &m.id, &s.key));
                                let mut t = ui.memory(|mem| mem.data.get_temp::<String>(draft)).unwrap_or_else(|| now.clone());
                                let r = ui.add(egui::TextEdit::singleline(&mut t).hint_text(&s.hint).desired_width(260.0));
                                if r.changed() {
                                    ui.memory_mut(|mem| mem.data.insert_temp(draft, t.clone()));
                                }
                                if r.lost_focus() {
                                    ui.memory_mut(|mem| mem.data.remove::<String>(draft));
                                    // A number out of its range is brought into it; one that isn't
                                    // a number is let go, and the field shows what's kept.
                                    if let Some(t) = s.accepts(&t).filter(|t| *t != now) {
                                        set = Some((m.id.clone(), s.key.clone(), t));
                                    }
                                }
                            }
                        }
                    });
                }
            }
        }
    });
    ui.label(egui::RichText::new(t!("plugins-go-in", path = short(&crate::places::user_dir()))).small().color(weak));
    if let Some((id, on)) = turn {
        host.set_on(&id, on);
    }
    if let Some(id) = allow {
        host.allow_unsandboxed(&id, true);
    }
    if let Some((id, k, v)) = set {
        host.set_value(&id, &k, &v);
    }
}

/// A path with the home folder as `~`.
fn short(p: &std::path::Path) -> String {
    let home = rivet_xdg::places::home();
    match p.strip_prefix(&home) {
        Ok(r) => format!("~/{}", r.display()),
        Err(_) => p.display().to_string(),
    }
}

/// A panel's rows: a heading over the rows after it, each row's label with its `sub` on the
/// right. The id of a row clicked, for the app to tell the plugin.
pub fn rows(ui: &mut egui::Ui, rows: &[Row]) -> Option<String> {
    let v = ui.visuals().clone();
    let status = rivet_look::theme::status(ui.ctx());
    let mut clicked = None;
    for r in rows {
        if r.heading {
            ui.add_space(6.0);
            if r.label.is_empty() {
                ui.separator();
            } else {
                ui.label(egui::RichText::new(&r.label).font(fonts::ui_font(11.5)).strong().color(v.weak_text_color()));
            }
            continue;
        }
        let label_color = if r.quiet { v.weak_text_color() } else { v.text_color() };
        let sub_color = match r.state.as_str() {
            "accent" => v.selection.stroke.color,
            "warning" => status.warning,
            "danger" => status.danger,
            _ => v.weak_text_color(),
        };
        let resp = ui
            .horizontal(|ui| {
                let w = ui.available_width();
                let sub = egui::RichText::new(&r.sub).font(fonts::ui_font(12.0)).color(sub_color);
                let sub_w = if r.sub.is_empty() { 0.0 } else { ui.fonts_mut(|f| f.layout_no_wrap(r.sub.clone(), fonts::ui_font(12.0), sub_color).size().x) + 8.0 };
                ui.allocate_ui_with_layout(Vec2::new((w - sub_w).max(40.0), 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(&r.label).font(fonts::ui_font(12.5)).color(label_color)).truncate());
                });
                if !r.sub.is_empty() {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(sub));
                }
            })
            .response;
        if let Some(id) = &r.id {
            let resp = ui.interact(resp.rect, ui.scope_id().with(("plugin-row", id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            if resp.hovered() {
                ui.painter().rect_filled(resp.rect.expand(2.0), rivet_look::theme::r_sm(), v.widgets.hovered.weak_bg_fill.gamma_multiply(0.5));
            }
            if resp.clicked() {
                clicked = Some(id.clone());
            }
        }
    }
    clicked
}

/// The plugin commands whose keys were pressed this frame (API 2), as (plugin, command), each
/// key taken out of the input. A key the app's own keymap has, in any scope, stays the app's:
/// a plugin never takes one from it. Call it after the app has taken its own keys.
pub fn take_keys(ctx: &egui::Context, host: &Host, app: &rivet_look::keys::Keymap) -> Vec<(String, String)> {
    use rivet_look::keys::{Chord, Scope};
    let bindings: Vec<(String, String, Chord)> = host.keybindings().into_iter().filter_map(|(p, c, k)| Chord::parse(&k).ok().filter(|ch| app.used_by(ch, Scope::Window, "").is_none() && !ch.desktops()).map(|ch| (p, c, ch))).collect();
    if bindings.is_empty() || rivet_look::keys::listening(ctx) {
        return Vec::new();
    }
    let mut hits = Vec::new();
    ctx.input_mut(|i| {
        i.events.retain(|e| {
            let egui::Event::Key { key, physical_key, pressed: true, modifiers, .. } = e else { return true };
            let Some(ch) = Chord::pressed(*key, *physical_key, *modifiers) else { return true };
            match bindings.iter().find(|(_, _, b)| *b == ch) {
                Some((p, c, _)) => {
                    hits.push((p.clone(), c.clone()));
                    false
                }
                None => true,
            }
        });
    });
    hits
}

/// A plugin command's keys as Quick Actions shows them, or nothing when the app's own keymap has
/// them (then they do nothing) or they can't be read.
pub fn usable_keys(keys: &str, app: &rivet_look::keys::Keymap) -> String {
    use rivet_look::keys::{Chord, Scope};
    match Chord::parse(keys) {
        Ok(ch) if !keys.is_empty() && app.used_by(&ch, Scope::Window, "").is_none() && !ch.desktops() => keys.to_string(),
        _ => String::new(),
    }
}

/// The plugins' status bar items (API 2), drawn in a right-to-left status bar the way the app
/// draws its own: quiet words, the plugin's tooltip, and a click that runs the item's command.
/// The (plugin, command) clicked.
pub fn status_items(ui: &mut egui::Ui, host: &Host) -> Option<(String, String)> {
    let weak = ui.visuals().weak_text_color();
    let mut clicked = None;
    for (m, item, st) in host.statuses() {
        let tip = if st.tooltip.is_empty() { format!("{} ({})", item.name, m.name) } else { st.tooltip.clone() };
        ui.add_space(6.0);
        let r = match &st.command {
            Some(_) => ui.add(egui::Label::new(egui::RichText::new(&st.text).color(weak)).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand),
            None => ui.label(egui::RichText::new(&st.text).color(weak)),
        };
        if r.on_hover_text(tip).clicked()
            && let Some(c) = &st.command
        {
            clicked = Some((m.id.clone(), c.clone()));
        }
    }
    clicked
}

/// The colors and sizes a view is drawn with, from the app's theme.
struct ViewLook {
    text: Color32,
    weak: Color32,
    accent: Color32,
    success: Color32,
    warning: Color32,
    danger: Color32,
    track: Color32,
    size: f32,
}

impl ViewLook {
    fn of(ctx: &egui::Context, size: f32) -> ViewLook {
        let v = ctx.global_style().visuals.clone();
        let st = rivet_look::theme::status(ctx);
        ViewLook { text: v.text_color(), weak: v.weak_text_color(), accent: v.selection.bg_fill, success: st.success, warning: st.warning, danger: st.danger, track: rivet_look::palette::mix(v.extreme_bg_color, v.text_color(), 0.10), size }
    }

    fn tone(&self, t: Tone, normal: Color32) -> Color32 {
        match t {
            Tone::Normal => normal,
            Tone::Accent => self.accent,
            Tone::Success => self.success,
            Tone::Warning => self.warning,
            Tone::Danger => self.danger,
            Tone::Quiet => self.weak,
        }
    }
}

/// How tall a plugin's view is at `width`, drawn at text `size` (the note's or the panel's).
pub fn view_height(ctx: &egui::Context, node: &Node, width: f32, size: f32) -> f32 {
    let look = ViewLook::of(ctx, size);
    lay(ctx, &look, node, Pos2::ZERO, width, None)
}

/// Draws a plugin's view in `rect`, top first, at text `size`. It takes [view_height]'s room.
pub fn paint_view(painter: &egui::Painter, rect: Rect, node: &Node, size: f32) {
    let look = ViewLook::of(painter.ctx(), size);
    let mut shapes = Vec::new();
    lay(painter.ctx(), &look, node, rect.min, rect.width(), Some(&mut shapes));
    painter.with_clip_rect(rect.expand(2.0)).extend(shapes);
}

/// A view in a [Ui]: room for it, drawn. What a reading view or a card calls.
pub fn view(ui: &mut egui::Ui, node: &Node, size: f32) -> egui::Response {
    let w = ui.available_width();
    let h = view_height(ui.ctx(), node, w, size);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    paint_view(ui.painter(), rect, node, size);
    resp
}

/// Lays a node out at `at`, `width` wide, adding its shapes when there are `out`; its height.
fn lay(ctx: &egui::Context, look: &ViewLook, node: &Node, at: Pos2, width: f32, mut out: Option<&mut Vec<Shape>>) -> f32 {
    let galley = |text: &str, font: egui::FontId, color: Color32, wrap: f32| ctx.fonts_mut(|f| f.layout(text.to_string(), font, color, wrap.max(10.0)));
    let one = |text: &str, font: egui::FontId, color: Color32, max: f32| {
        let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), font, color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(max.max(10.0));
        ctx.fonts_mut(|f| f.layout_job(job))
    };
    let font = fonts::ui_font(look.size);
    let small = fonts::ui_font((look.size * 0.88).max(9.0));
    let line = look.size * 1.6;
    fn push(out: &mut Option<&mut Vec<Shape>>, s: Shape) {
        if let Some(o) = out.as_deref_mut() {
            o.push(s);
        }
    }
    match node {
        Node::List(items) => {
            let mut y = 0.0;
            for (i, n) in items.iter().enumerate() {
                if i > 0 {
                    y += look.size * 0.3;
                }
                y += lay(ctx, look, n, at + Vec2::new(0.0, y), width, out.as_deref_mut());
            }
            y
        }
        Node::Section { title } => {
            let g = one(title, fonts::ui_font(look.size * 0.92), look.weak, width);
            let h = g.size().y + look.size * 0.5;
            push(&mut out, Shape::galley(at + Vec2::new(0.0, look.size * 0.3), g, look.weak));
            h
        }
        Node::Row { label, sub, tone } => {
            let sg = one(sub, small.clone(), look.tone(*tone, look.weak), width * 0.45);
            let lg = one(label, font.clone(), if *tone == Tone::Quiet { look.weak } else { look.text }, (width - sg.size().x - 8.0).max(20.0));
            push(&mut out, Shape::galley(Pos2::new(at.x, at.y + (line - lg.size().y) / 2.0), lg, look.text));
            push(&mut out, Shape::galley(Pos2::new(at.x + width - sg.size().x, at.y + (line - sg.size().y) / 2.0), sg, look.weak));
            line
        }
        Node::Text { text, quiet, mono } => {
            let f = if *mono { egui::FontId::monospace(look.size * 0.92) } else { font.clone() };
            let g = galley(text, f, if *quiet { look.weak } else { look.text }, width);
            let h = g.size().y + look.size * 0.2;
            push(&mut out, Shape::galley(at, g, look.text));
            h
        }
        Node::Progress { label, sub, value, tone } => {
            // A label column, the bar, and the number after it.
            let label_w = (width * 0.3).clamp(40.0, 180.0);
            let sg = one(sub, small.clone(), look.weak, width * 0.25);
            let lg = one(label, font.clone(), look.text, label_w - 8.0);
            let sub_w = if sub.is_empty() { 0.0 } else { sg.size().x + 8.0 };
            let mid = at.y + line / 2.0;
            push(&mut out, Shape::galley(Pos2::new(at.x, mid - lg.size().y / 2.0), lg, look.text));
            let bar_w = (width - label_w - sub_w).max(10.0);
            let track = Rect::from_min_size(Pos2::new(at.x + label_w, mid - look.size * 0.36), Vec2::new(bar_w, look.size * 0.72));
            let radius = rivet_look::theme::r_xs();
            push(&mut out, Shape::rect_filled(track, radius, look.track));
            if *value > 0.0 {
                let fill = Rect::from_min_size(track.min, Vec2::new((bar_w * value.clamp(0.0, 1.0)).max(2.0), track.height()));
                push(&mut out, Shape::rect_filled(fill, radius, look.tone(*tone, look.accent)));
            }
            if !sub.is_empty() {
                push(&mut out, Shape::galley(Pos2::new(at.x + width - sg.size().x, mid - sg.size().y / 2.0), sg, look.weak));
            }
            line
        }
        Node::Tree { label, children } => {
            let g = one(label, font.clone(), look.text, width);
            let mut y = line;
            push(&mut out, Shape::galley(Pos2::new(at.x, at.y + (line - g.size().y) / 2.0), g, look.text));
            let step = look.size * 1.1;
            for n in children {
                y += lay(ctx, look, n, at + Vec2::new(step, y), (width - step).max(20.0), out.as_deref_mut());
            }
            if !children.is_empty() {
                let x = at.x + step * 0.4;
                push(&mut out, Shape::line_segment([Pos2::new(x, at.y + line - 2.0), Pos2::new(x, at.y + y - 4.0)], Stroke::new(1.0, look.weak.gamma_multiply(0.5))));
            }
            y
        }
    }
}
