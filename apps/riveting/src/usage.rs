//! Plan usage in the toolbar: the most used limit beside an icon, and a popover with each
//! provider's limits and when they reset, drawn the way Rivet Shell's AI Usage popup is.
//! Numbers come from rivet-usage, which reads the person's own sign-ins and writes nothing; the
//! Rivets' own provider folders are never read.

use eframe::egui::{self, Align2, Pos2, Rect, RichText, Sense, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::palette::mix;
use rivet_look::{theme, toolbar};
use rivet_usage::{Provider, Quotas, State, Window, ago, name, until};

use crate::gui::App;

/// The providers Riveting offers that have a plan with limits, as rivet-usage names them, less the
/// ones turned off. OpenCode has none: its model service is paid by the token.
pub fn enabled(p: &rivet_team::providers::Providers) -> Vec<String> {
    rivet_team::providers::ALL.into_iter().filter(|x| *x != rivet_engine::Protocol::OpenCode && p.is_on(*x)).map(|x| rivet_team::providers::id(x).to_string()).collect()
}

/// Sample numbers for screenshot runs and checks.
pub fn sample(now: i64) -> Quotas {
    let w = |name: &str, used: f32, hours: i64| Window { name: name.into(), used, reset: now + hours * 3600 + 600 };
    Quotas {
        providers: vec![
            Provider { id: "claude", state: State::Ok, plan: "Max 5x".into(), windows: vec![w("5-hour", 34.0, 3), w("Weekly", 78.0, 50)], at: now - 40, ..Default::default() },
            Provider { id: "codex", state: State::Missing("Sign in to Codex to see its limits.".into()), ..Default::default() },
            Provider { id: "grok", state: State::Ok, plan: "SuperGrok".into(), windows: vec![w("Weekly", 12.0, 120)], at: now - 70, ..Default::default() },
        ],
        ..Default::default()
    }
}

/// One provider's limits on a line, for its card on the Providers page.
pub fn summary(p: &Provider) -> Option<String> {
    (p.state == State::Ok && !p.windows.is_empty()).then(|| p.windows.iter().map(|w| format!("{} {:.0}% used", w.name, w.used)).collect::<Vec<_>>().join(" · "))
}

fn level(ui: &egui::Ui, used: f32) -> egui::Color32 {
    let sc = theme::status(ui.ctx());
    if used >= 90.0 {
        sc.danger
    } else if used >= 75.0 {
        sc.warning
    } else {
        ui.visuals().selection.bg_fill
    }
}

impl App {
    /// The toolbar's usage button: the icon and the most used limit. Nothing while no provider
    /// has numbers to show.
    pub(crate) fn usage_button(&mut self, ui: &mut egui::Ui) {
        let q = self.quotas();
        let Some((p, w)) = q.headline("auto") else {
            self.usage_open = false;
            return;
        };
        let tip = format!("Usage: {} {} {:.0}% used", name(p.id), w.name, w.used);
        // One button, the icon and the number side by side and centred together, so they line
        // up and the pointer lights both.
        let pct = RichText::new(format!("{:.0}%", w.used)).size(12.0 * rivet_look::fonts::scale()).color(if w.used >= 75.0 && !(self.usage_open && theme::beige_drawn()) {
            level(ui, w.used)
        } else if self.usage_open {
            theme::selected_text(ui.visuals(), ui.visuals().text_color())
        } else {
            ui.visuals().text_color()
        });
        let tex = self.icon(ui.ctx(), "rivet-usage-symbolic");
        let fg = if self.usage_open { theme::selected_text(ui.visuals(), ui.visuals().strong_text_color()) } else { ui.visuals().text_color() };
        let btn = match tex.as_ref() {
            Some(t) => egui::Button::image_and_text(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(16.0)).tint(fg), pct),
            None => egui::Button::new(pct),
        };
        let under = ui.painter().add(egui::Shape::Noop);
        let resp = ui.add(btn.min_size(toolbar::BUTTON).frame_when_inactive(false)).tip(&tip).role(Role::Button, "Usage").selected(self.usage_open);
        if self.usage_open {
            let v = ui.visuals();
            let (fill, stroke) = theme::selected_tile(v, v.panel_fill);
            let r = resp.rect;
            ui.painter().set(under, egui::Shape::Vec(vec![egui::Shape::rect_filled(r, theme::r_sm(), fill), egui::Shape::rect_stroke(r, theme::r_sm(), stroke, egui::StrokeKind::Inside)]));
        }
        if resp.clicked() {
            self.usage_open = !self.usage_open;
        }
        if !self.usage_open {
            return;
        }
        let at = Pos2::new(resp.rect.left(), resp.rect.top() - 6.0);
        let area = egui::Area::new(egui::Id::unique("riveting-usage")).order(egui::Order::Foreground).pivot(egui::Align2::LEFT_BOTTOM).fixed_pos(at).show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
                ui.set_width(320.0);
                usage_popover(ui, &q);
            })
        });
        let outside = ui.input(|i| i.pointer.any_click()) && !area.response.contains_pointer() && !resp.contains_pointer();
        if outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.usage_open = false;
        }
    }
}

fn usage_popover(ui: &mut egui::Ui, q: &Quotas) {
    let v = ui.visuals().clone();
    let w = ui.available_width();
    ui.label(RichText::new("Usage").font(ui_font(14.5)).color(v.strong_text_color()));
    ui.label(RichText::new("Your own plans, read from your sign-ins.").size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color()));
    ui.add_space(6.0);
    for p in &q.providers {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(name(p.id)).strong());
            if !p.plan.is_empty() {
                ui.label(RichText::new(&p.plan).size(11.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
            }
            if p.state == State::Ok && p.at > 0 {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(RichText::new(ago(p.at)).size(11.5 * rivet_look::fonts::scale()).color(v.weak_text_color())));
            }
        });
        match &p.state {
            State::Ok if p.windows.is_empty() => {
                ui.label(RichText::new("No limits to show.").size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color()));
            }
            State::Ok => {
                for win in &p.windows {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 32.0), Sense::hover());
                    let painter = ui.painter();
                    let label = if win.reset > 0 { format!("{}  ·  resets {}", win.name, until(win.reset)) } else { win.name.clone() };
                    painter.text(Pos2::new(r.left(), r.top() + 8.0), Align2::LEFT_CENTER, label, ui_font(12.0), v.text_color());
                    let col = level(ui, win.used);
                    painter.text(Pos2::new(r.right(), r.top() + 8.0), Align2::RIGHT_CENTER, format!("{:.0}% used", win.used), ui_font(12.0), if win.used >= 75.0 { col } else { v.text_color() });
                    let bar = Rect::from_min_size(Pos2::new(r.left(), r.top() + 18.0), Vec2::new(w, 6.0));
                    painter.rect_filled(bar, bar.height() / 2.0, mix(v.panel_fill, v.text_color(), 0.12));
                    let frac = (win.used / 100.0).clamp(0.0, 1.0);
                    if frac > 0.0 {
                        painter.rect_filled(Rect::from_min_size(bar.min, Vec2::new((bar.width() * frac).max(6.0), bar.height())), bar.height() / 2.0, col);
                    }
                }
            }
            State::Missing(why) => {
                ui.add(egui::Label::new(RichText::new(why).size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color())).wrap());
            }
            State::Error(why) => {
                ui.add(egui::Label::new(RichText::new(why).size(12.0 * rivet_look::fonts::scale()).color(theme::status(ui.ctx()).danger)).wrap());
            }
            State::Unknown => {
                ui.label(RichText::new("Reading…").size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color()));
            }
        }
    }
    if q.providers.is_empty() {
        ui.label(RichText::new("Every provider is turned off. Turn one on in Preferences, under Providers.").size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_toolbar_shows_the_most_used_limit_and_off_providers_are_not_read() {
        let q = sample(1_800_000_000);
        let (p, w) = q.headline("auto").unwrap();
        assert_eq!((p.id, w.name.as_str()), ("claude", "Weekly"));
        assert_eq!(summary(q.get("claude").unwrap()).as_deref(), Some("5-hour 34% used · Weekly 78% used"));
        assert_eq!(summary(q.get("codex").unwrap()), None);
        let mut all = rivet_team::providers::Providers::default();
        all.off.insert("grok".into());
        assert_eq!(enabled(&all), ["claude", "codex"]);
    }
}
