//! The Launcher page: how the launcher shows the apps (a grid or a list), how big it is, and
//! what else it does as you type.

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::theme::r_md;
use rivet_xdg::launch::DesktopApp;

use super::panel_editor::segmented;
use super::{SettingsApp, hint, section};
use crate::config::{LaunchPlace, LaunchSize, LaunchView};
use crate::ui::find_app;

/// A small drawing of the launcher as it's set: the search field over tiles or rows.
fn sketch(ui: &mut egui::Ui, view: LaunchView, size: LaunchSize, icon: u32, dim: bool) {
    let v = ui.visuals().clone();
    let accent = v.selection.bg_fill;
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(520.0), 190.0), Sense::hover());
    let p = ui.painter_at(r);
    // A screen behind it, darker when the launcher dims it.
    let back = mix(accent, egui::Color32::BLACK, 0.72);
    p.rect_filled(r, r_md(), if dim { mix(back, egui::Color32::BLACK, 0.3) } else { back });
    // A fifth of the real thing's size.
    let full = Rect::from_min_size(Pos2::ZERO, Vec2::new(2400.0, 1400.0));
    let real = crate::launcher::size(&crate::config::Settings { launch_view: view, launch_size: size, ..Default::default() }, full);
    let card = Rect::from_center_size(r.center(), real * 0.27);
    p.rect_filled(card, r_md(), v.panel_fill);
    p.rect_stroke(card, r_md(), Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.14)), egui::StrokeKind::Inside);
    let inner = card.shrink(7.0);
    p.rect_filled(Rect::from_min_size(inner.min, Vec2::new(inner.width(), 12.0)), 4.0, mix(v.panel_fill, v.text_color(), 0.09));
    let area = Rect::from_min_max(inner.min + Vec2::new(0.0, 17.0), inner.max);
    let ic = icon as f32 * 0.27;
    let soft = mix(v.panel_fill, v.text_color(), 0.22);
    match view {
        LaunchView::Grid => {
            let tile = Vec2::new((icon as f32 + 56.0) * 0.27, (icon as f32 + 50.0) * 0.27);
            let cols = ((area.width() + 2.0) / (tile.x + 2.0)).floor().max(1.0) as usize;
            let rows = (area.height() / (tile.y + 2.0)).floor() as usize;
            for k in 0..cols * rows {
                let t = Rect::from_min_size(area.min + Vec2::new((k % cols) as f32 * (tile.x + 2.0), (k / cols) as f32 * (tile.y + 2.0)), tile);
                if k == 0 {
                    p.rect_filled(t, rivet_look::theme::r_xs(), accent.gamma_multiply(0.3));
                }
                p.rect_filled(Rect::from_center_size(Pos2::new(t.center().x, t.top() + 3.0 + ic / 2.0), Vec2::splat(ic)), 3.0, if k == 0 { accent } else { soft });
                p.rect_filled(Rect::from_center_size(Pos2::new(t.center().x, t.bottom() - 6.0), Vec2::new(tile.x * 0.6, 2.5)), 1.0, soft.gamma_multiply(0.7));
            }
        }
        LaunchView::List => {
            let li = (icon as f32 * 0.67).max(18.0);
            let row = (li + 14.0) * 0.27 + 1.0;
            let n = (area.height() / row).floor() as usize;
            for k in 0..n {
                let t = Rect::from_min_size(area.min + Vec2::new(0.0, k as f32 * row), Vec2::new(area.width(), row - 1.0));
                if k == 0 {
                    p.rect_filled(t, rivet_look::theme::r_xs(), accent.gamma_multiply(0.3));
                }
                let s = li * 0.27;
                p.rect_filled(Rect::from_center_size(Pos2::new(t.left() + 4.0 + s / 2.0, t.center().y), Vec2::splat(s)), 2.0, if k == 0 { accent } else { soft });
                p.rect_filled(Rect::from_min_size(Pos2::new(t.left() + 9.0 + s, t.center().y - 1.25), Vec2::new(area.width() * (0.3 + 0.1 * ((k * 7) % 4) as f32), 2.5)), 1.0, soft.gamma_multiply(0.7));
            }
        }
    }
}

impl SettingsApp {
    pub(super) fn launcher_page(&mut self, ui: &mut egui::Ui) {
        section(ui, "Layout", &mut |ui| {
            let s = &mut self.s;
            sketch(ui, s.launch_view, s.launch_size, s.launch_icon, s.launch_dim);
            ui.add_space(12.0);
            rivet_look::prefs::grid(ui, "shell-launcher", |ui| {
                ui.label(t!("set-launcher-apps-as"));
                segmented(ui, &mut s.launch_view, &[(LaunchView::Grid, t!("set-launcher-grid")), (LaunchView::List, t!("set-launcher-list"))]);
                ui.end_row();
                ui.label(t!("set-launcher-opens"));
                segmented(ui, &mut s.launch_place, &[(LaunchPlace::Center, t!("set-launcher-in-the-middle")), (LaunchPlace::Panel, t!("set-launcher-from-the-panel"))]);
                ui.end_row();
                if s.settings_simple {
                    ui.label(t!("set-launcher-size"));
                    if let Some(i) = super::presets::row(ui, &super::presets::LAUNCH_SIZES, super::presets::launch_size(s)) {
                        super::presets::set_launch_size(s, i);
                    }
                    ui.end_row();
                    return;
                }
                ui.label(t!("set-launcher-size"));
                segmented(ui, &mut s.launch_size, &[(LaunchSize::Small, t!("set-launcher-small")), (LaunchSize::Medium, t!("set-launcher-medium")), (LaunchSize::Large, t!("set-launcher-large"))]);
                ui.end_row();
                ui.label(t!("set-launcher-icons"));
                ui.add(egui::Slider::new(&mut s.launch_icon, 24..=64).step_by(2.0).suffix(format!(" {}", t!("set-launcher-pt")))).accessible_name(t!("set-launcher-icons"));
                ui.end_row();
                // 0 leaves it to the size above.
                let count = |v: f64, _: std::ops::RangeInclusive<usize>| if v < 1.0 { t!("set-launcher-from-the-size").to_string() } else { format!("{v:.0}") };
                ui.label(t!("set-launcher-rows"));
                ui.add(egui::Slider::new(&mut s.launch_rows, 0..=20).custom_formatter(count)).accessible_name(t!("set-launcher-rows")).on_hover_text(t!("set-launcher-fewer-show-when-the-screen-is-too-short-for-them"));
                ui.end_row();
                if s.launch_view == LaunchView::Grid {
                    ui.label(t!("set-launcher-columns"));
                    ui.add(egui::Slider::new(&mut s.launch_cols, 0..=12).custom_formatter(count)).accessible_name(t!("set-launcher-columns"));
                    ui.end_row();
                }
            });
            if !s.settings_simple {
                super::controls::switch(ui, &mut s.launch_source, t!("set-launcher-mark-flatpak-snap-and-appimage-apps"));
            }
            if s.launch_place == LaunchPlace::Panel {
                hint(ui, t!("set-launcher-opens-from-the-panel-you-clicked-opened-with-a-k"));
            }
        });
        if !self.s.settings_simple {
            section(ui, "Text", &mut |ui| {
                let follow = super::font_pick::like_appearance(&self.s.font);
                let s = &mut self.s;
                rivet_look::prefs::grid(ui, "shell-launcher-text", |ui| {
                    ui.label(t!("set-launcher-font"));
                    ui.horizontal(|ui| {
                        super::font_pick::font_pick(ui, "shell-launcher-font", &mut s.launcher_font, &follow);
                        if !s.launcher_font.is_empty() && super::controls::reset(ui).clicked() {
                            s.launcher_font.clear();
                        }
                    });
                    ui.end_row();
                });
                hint(ui, t!("set-launcher-the-rest-of-the-shell-uses-the-font-set-in-appea"));
            });
        }
        section(ui, "Favorites", &mut |ui| {
            super::controls::switch(ui, &mut self.s.launch_favorites, t!("set-launcher-show-favorites-above-the-apps"));
            hint(ui, t!("set-launcher-in-the-launcher-press-ctrl-d-on-an-app-right-cli"));
        });
        self.hidden_apps_section(ui);
        section(ui, "As you type", &mut |ui| {
            let s = &mut self.s;
            super::controls::switch(ui, &mut s.launch_calc, t!("set-launcher-answer-sums"));
            hint(ui, t!("set-launcher-type-12-4-or-3-5-2-then-press-enter-to-copy-the"));
        });
        self.files_section(ui);
        section(ui, "Behind the launcher", &mut |ui| {
            let middle = self.s.launch_place == LaunchPlace::Center;
            ui.add_enabled_ui(middle, |ui| super::controls::switch(ui, &mut self.s.launch_dim, t!("set-launcher-dim-the-screen")));
            if !middle {
                hint(ui, t!("set-launcher-only-when-the-launcher-opens-in-the-middle"));
            }
        });
        let (simple, cmd) = (self.s.settings_simple, "rivet-shell msg launcher");
        if simple && !super::shortcuts::any(&[cmd]) {
            return;
        }
        section(ui, "Keys", &mut |ui| {
            super::shortcuts::lead(ui, &[cmd], t!("set-launcher-bind-this-in-your-compositors-settings"));
            ui.add_space(6.0);
            super::shortcuts::row(ui, simple, t!("set-launcher-open-the-launcher"), cmd);
        });
    }

    /// Finding files: the switch, the folders added and left out, and the index with Rebuild.
    fn files_section(&mut self, ui: &mut egui::Ui) {
        let can_pick = !self.file_picker.busy() && self.shot.is_none();
        // Checks draw a finished index rather than this computer's.
        let status = if self.shot.is_some() { Some(rivet_search::Status { state: rivet_search::State::Ready, files: 10_412, bytes: 41 * 1024 * 1024, ..Default::default() }) } else { index_status(ui.ctx()) };
        let (mut add, mut leave_out, mut rebuild) = (false, false, false);
        section(ui, "Files", &mut |ui| {
            let s = &mut self.s;
            super::controls::switch(ui, &mut s.find_files, t!("set-launcher-find-files"));
            hint(ui, t!("set-launcher-find-looks-in"));
            if !s.find_files {
                return;
            }
            ui.add_space(8.0);
            for (label, list, button, clicked) in [(t!("set-launcher-find-also"), &mut s.find_folders, t!("set-launcher-find-add-folder"), &mut add), (t!("set-launcher-find-leave-out"), &mut s.find_excluded, t!("set-launcher-find-leave-out-folder"), &mut leave_out)] {
                ui.label(label);
                let mut gone = None;
                for (i, dir) in list.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(dir).color(ui.visuals().weak_text_color()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(t!("launcher-remove")).role(Role::Button, t!("set-launcher-find-remove-folder", folder = dir.as_str())).clicked() {
                                gone = Some(i);
                            }
                        });
                    });
                }
                if let Some(i) = gone {
                    list.remove(i);
                }
                if ui.add_enabled(can_pick, egui::Button::new(button)).clicked() {
                    *clicked = true;
                }
                ui.add_space(8.0);
            }
            ui.horizontal(|ui| {
                if ui.button(t!("set-launcher-find-rebuild")).clicked() {
                    rebuild = true;
                }
                if let Some(st) = &status {
                    let size = rivet_i18n::fmt::size(st.bytes);
                    let words = match st.state {
                        rivet_search::State::Indexing => t!("set-launcher-find-reading", left = st.waiting),
                        rivet_search::State::OnBattery => t!("set-launcher-find-on-battery").to_string(),
                        rivet_search::State::Busy => t!("set-launcher-find-busy").to_string(),
                        rivet_search::State::Ready if st.full => t!("set-launcher-find-full", size = size.as_str()),
                        rivet_search::State::Ready => t!("set-launcher-find-ready", files = st.files, size = size.as_str()),
                    };
                    ui.label(egui::RichText::new(words).color(ui.visuals().weak_text_color()));
                }
            });
        });
        let start = rivet_xdg::places::home();
        if add {
            self.file_picker.ask(super::Want::FindFolder(false), rivet_look::chooser::Ask::folder(t!("set-launcher-find-add-folder-title")).in_folder(Some(&start)));
        }
        if leave_out {
            self.file_picker.ask(super::Want::FindFolder(true), rivet_look::chooser::Ask::folder(t!("set-launcher-find-leave-out-title")).in_folder(Some(&start)));
        }
        if rebuild && self.shot.is_none() {
            let _ = crate::ipc::send("reindex");
        }
    }

    /// The apps the launcher leaves out, each with Show, and a picker to hide more.
    fn hidden_apps_section(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let listed: Vec<(String, Option<DesktopApp>)> = self.s.launch_hidden_apps.iter().map(|id| (id.clone(), find_app(&self.apps, id).cloned())).collect();
        let icons: Vec<Option<egui::TextureHandle>> = listed.iter().map(|(_, a)| a.as_ref().and_then(|a| self.app_texture(&ctx, a, 24.0))).collect();
        let want = self.hide_filter.to_lowercase();
        let hide = crate::launcher::hidden(&self.s, &self.apps);
        let candidates: Vec<(String, String)> = self.apps.iter().filter(|a| !hide.contains(&a.id.as_str()) && a.name.to_lowercase().contains(&want)).take(200).map(|a| (a.id.trim_end_matches(".desktop").to_string(), a.name.clone())).collect();
        let mut show: Option<usize> = None;
        let mut hide: Option<String> = None;
        section(ui, "Hidden apps", &mut |ui| {
            for (i, (id, a)) in listed.iter().enumerate() {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                    if let Some(t) = &icons[i] {
                        ui.painter().image(t.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                    }
                    let name = match a {
                        Some(a) => a.name.clone(),
                        None => t!("settings-not-installed", name = id.as_str()),
                    };
                    match a {
                        Some(_) => ui.label(&name),
                        None => ui.label(egui::RichText::new(&name).color(ui.visuals().weak_text_color())),
                    };
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(t!("set-launcher-show")).role(Role::Button, t!("set-launcher-show-app", name = name.as_str())).clicked() {
                            show = Some(i);
                        }
                    });
                });
            }
            if !listed.is_empty() {
                ui.add_space(10.0);
            }
            ui.horizontal(|ui| {
                rivet_look::search::SearchBox::new(&mut self.hide_filter, "shell-launcher-hide-filter", t!("set-launcher-find-an-app-to-hide")).width(super::hint_width(ui, t!("set-launcher-find-an-app-to-hide"))).show(ui);
                egui::ComboBox::from_id_salt("shell-launcher-hide")
                    .selected_text(t!("set-launcher-hide"))
                    .width(220.0)
                    .height(360.0)
                    .show_ui(ui, |ui| {
                        for (id, name) in &candidates {
                            if ui.selectable_label(false, name).clicked() {
                                hide = Some(id.clone());
                            }
                        }
                    })
                    .response
                    .accessible_name(t!("set-launcher-hide-an-app"));
            });
            hint(ui, t!("set-launcher-or-right-click-an-app-in-the-launcher"));
        });
        if let Some(i) = show {
            self.s.launch_hidden_apps.remove(i);
        }
        if let Some(id) = hide {
            self.s.launch_hidden_apps.push(id);
        }
    }
}

/// How the index of files is, read from the indexer's status file once a second at most.
fn index_status(ctx: &egui::Context) -> Option<rivet_search::Status> {
    let id = egui::Id::unique("shell-launcher-index-status");
    let now = ctx.input(|i| i.time);
    if let Some((at, st)) = ctx.data(|d| d.get_temp::<(f64, Option<rivet_search::Status>)>(id))
        && now - at < 1.0
    {
        return st;
    }
    let st = rivet_search::Status::read(&rivet_search::default_dir());
    ctx.data_mut(|d| d.insert_temp(id, (now, st.clone())));
    // While it works, the count moves.
    if st.as_ref().is_some_and(|s| s.state != rivet_search::State::Ready) {
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
    }
    st
}
