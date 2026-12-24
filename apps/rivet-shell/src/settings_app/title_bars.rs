//! Appearance, Title bars: how every Rivet title bar looks, Softcore's and the apps' own, each part
//! matching the style until it's chosen here (rivet-look's decor). GTK and KDE take the button
//! side and the buttons while one of those is chosen.

use eframe::egui::{self, Rect, Vec2};
use rivet_i18n::t;
use rivet_look::decor::{self, Align, Bar, Button, Height, Look, Side, Unfocused};

use super::{SettingsApp, hint, panel_editor, section};

/// "Match style", with what the style has in brackets.
fn matching(what: &str) -> String {
    t!("settings-title-bars-match-is", name = what.to_string())
}

impl SettingsApp {
    pub(super) fn title_bars_section(&mut self, ui: &mut egui::Ui) {
        let live = self.shot.is_none();
        let mut c = if live { decor::desktop() } else { *self.decor.get_or_insert_with(decor::desktop) };
        let style = rivet_look::style::desktop();
        let was = c;
        let simple = self.s.settings_simple;
        let carried = Bar::of(style);
        section(ui, "Title bars", &mut |ui| {
            preview(ui, &c.bar(style));
            ui.add_space(12.0);
            rivet_look::prefs::grid(ui, "shell-title-bars", |ui| {
                ui.label(t!("settings-title-bars-look"));
                let mut names: Vec<(Option<Look>, String)> = vec![(None, matching(carried.look.label()))];
                names.extend(Look::ALL.iter().map(|l| (Some(*l), l.label().to_string())));
                let shown = names.iter().find(|(l, _)| *l == c.look).map(|(_, n)| n.clone()).unwrap_or_default();
                egui::ComboBox::from_id_salt("shell-title-bars-look").selected_text(shown).show_ui(ui, |ui| {
                    for (l, n) in &names {
                        ui.selectable_value(&mut c.look, *l, n);
                    }
                });
                ui.end_row();
                ui.label(t!("settings-title-bars-side"));
                panel_editor::segmented(ui, &mut c.side, &[(None, t!("settings-title-bars-match")), (Some(Side::Left), Side::Left.label()), (Some(Side::Right), Side::Right.label())]);
                ui.end_row();
                if simple {
                    return;
                }
                ui.label(t!("settings-title-bars-buttons"));
                ui.horizontal(|ui| {
                    let mut b = c.buttons.unwrap_or(carried.buttons);
                    let before = b;
                    ui.checkbox(&mut b.minimize, decor::button_label(Button::Minimize, false, false));
                    ui.checkbox(&mut b.maximize, decor::button_label(Button::Maximize, false, false));
                    ui.checkbox(&mut b.close, decor::button_label(Button::Close, false, false));
                    if b != before {
                        c.buttons = if b == carried.buttons { None } else { Some(b) };
                    }
                });
                ui.end_row();
                ui.label(t!("settings-title-bars-title"));
                panel_editor::segmented(ui, &mut c.align, &[(None, t!("settings-title-bars-match")), (Some(Align::Left), Align::Left.label()), (Some(Align::Center), Align::Center.label())]);
                ui.end_row();
                ui.label(t!("settings-title-bars-height"));
                panel_editor::segmented(ui, &mut c.height, &[(None, t!("settings-title-bars-match")), (Some(Height::Compact), Height::Compact.label()), (Some(Height::Normal), Height::Normal.label()), (Some(Height::Tall), Height::Tall.label())]);
                ui.end_row();
                ui.label(t!("settings-title-bars-icon"));
                panel_editor::segmented(ui, &mut c.icon, &[(None, t!("settings-title-bars-match")), (Some(true), t!("settings-title-bars-show")), (Some(false), t!("settings-title-bars-hide"))]);
                ui.end_row();
                ui.label(t!("settings-title-bars-unfocused"));
                let mut names: Vec<(Option<Unfocused>, String)> = vec![(None, matching(carried.unfocused.label()))];
                names.extend(Unfocused::ALL.iter().map(|u| (Some(*u), u.label().to_string())));
                let shown = names.iter().find(|(u, _)| *u == c.unfocused).map(|(_, n)| n.clone()).unwrap_or_default();
                egui::ComboBox::from_id_salt("shell-title-bars-unfocused").selected_text(shown).show_ui(ui, |ui| {
                    for (u, n) in &names {
                        ui.selectable_value(&mut c.unfocused, *u, n);
                    }
                });
                ui.end_row();
            });
            ui.add_space(6.0);
            hint(ui, t!("settings-title-bars-toolkits"));
            // Under Softcore, which windows get its bars and how tall they are.
            if super::softcore_page::available() {
                super::controls::rule(ui);
                let accent = ui.visuals().selection.bg_fill;
                super::softcore_page::rows(ui, "softcore-title-bars", &super::softcore_page::TITLE_BARS, accent);
            }
        });
        if c != was {
            if live {
                if let Err(e) = decor::set_desktop(c) {
                    self.note = Some(t!("settings-couldnt-save-the-style", e = e.to_string()));
                    self.note_from = "";
                }
            } else {
                self.decor = Some(c);
            }
        }
    }
}

/// Two window tops, the focused one over the other, drawn as the bars will be.
fn preview(ui: &mut egui::Ui, bar: &Bar) {
    let v = ui.visuals().clone();
    let w = ui.available_width().min(520.0);
    let h = bar.points();
    let (whole, _) = ui.allocate_exact_size(Vec2::new(w, h * 2.0 + 34.0), egui::Sense::hover());
    let p = ui.painter();
    let radius = rivet_look::theme::r_md();
    let back = Rect::from_min_size(whole.min + Vec2::new(26.0, 0.0), Vec2::new(w - 26.0, h + 22.0));
    let front = Rect::from_min_size(whole.min + Vec2::new(0.0, h + 12.0), Vec2::new(w - 26.0, h + 22.0));
    for (r, active, title) in [(back, false, t!("settings-title-bars-sample-other")), (front, true, t!("settings-title-bars-sample-focused"))] {
        p.rect_filled(r, radius, v.extreme_bg_color);
        let clip = p.with_clip_rect(r);
        let top = Rect::from_min_size(r.min, Vec2::new(r.width(), h));
        decor::paint(&clip, top, bar, &decor::State { title, active, hover: None, over_buttons: false, pressed: false, maximized: false, floating: false, icon: None, minimize_is: Button::Minimize, fill: None, ink: None });
        let edge = if rivet_look::theme::retro() { rivet_look::theme::retro_strong(&v) } else { v.widgets.noninteractive.bg_stroke.color };
        p.rect_stroke(r, radius, egui::Stroke::new(if rivet_look::theme::retro() { 2.0 } else { 1.0 }, edge), egui::StrokeKind::Inside);
    }
}
