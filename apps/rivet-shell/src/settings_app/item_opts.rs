//! The options behind an item's gear in Settings, Panels: one card per item, laid out the same
//! way: a header (the item's symbol and name), then sections of picture tiles (each choice drawn
//! as it shows in the panel), segmented switches and on/off rows.

use chrono::format::{Item, StrftimeItems};
use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::theme::{r_lg, r_md, r_sm, r_xs, selected_tile};

use super::controls;
use super::panel_editor::segmented;
use crate::config::{PowerStyle, Settings, Show, TrayColor, WsStyle};
use crate::glyph;
use crate::panels::label;

const WIDTH: f32 = 300.0;

fn ui_font(size: f32) -> egui::FontId {
    rivet_look::fonts::ui_font(size)
}

/// The items with options.
pub fn has_options(id: &str) -> bool {
    matches!(id, "launcher" | "app-menu" | "clock" | "workspaces" | "ai" | "weather" | "media" | "volume" | "brightness" | "battery" | "tray" | "dock" | "power" | "quick-settings") || id.starts_with("plugin:")
}

/// The choice between icons in their own colours and in one of the panel's.
fn icon_tiles(ui: &mut egui::Ui, value: &mut TrayColor, labels: [&str; 3], accent: Color32) {
    let choices: Vec<(TrayColor, &str)> = TrayColor::ALL.into_iter().zip(labels).collect();
    tiles(ui, value, &choices, accent, move |p, r, c, col| {
        let own = [Color32::from_rgb(0x58, 0x65, 0xf2), Color32::from_rgb(0x2e, 0xa0, 0x43), Color32::from_rgb(0xe6, 0x61, 0x00)]; // check-app: allow (sample tray icons in their own colors, to show the choice)
        for (i, o) in own.into_iter().enumerate() {
            let pc = Pos2::new(r.center().x + (i as f32 - 1.0) * 16.0, r.center().y);
            let fill = match c {
                TrayColor::Own => o,
                TrayColor::Text => col,
                TrayColor::Highlight => accent,
            };
            p.circle_filled(pc, 5.5, fill);
            p.circle_filled(pc, 2.0, mix(fill, Color32::BLACK, 0.45));
        }
    });
}

fn tip(id: &str) -> &'static str {
    match id {
        "launcher" => t!("set-item-opts-the-launchers-symbol"),
        "app-menu" => t!("set-item-opts-the-rivet-menus-symbol-and-the-items-width"),
        "clock" => t!("set-item-opts-how-the-clock-shows"),
        "workspaces" => t!("set-item-opts-how-the-workspaces-show"),
        "ai" => t!("set-item-opts-what-the-ai-item-reads-and-shows"),
        "weather" => t!("set-item-opts-the-weathers-place-and-units"),
        "tray" => t!("set-item-opts-how-apps-tray-icons-show"),
        "dock" => t!("set-item-opts-what-the-dock-item-shows"),
        "media" => t!("set-item-opts-what-now-playing-shows-and-does"),
        "volume" => t!("set-item-opts-how-the-volume-shows"),
        "brightness" => t!("set-item-opts-how-the-brightness-shows"),
        "battery" => t!("set-item-opts-how-the-battery-shows"),
        "power" => t!("set-item-opts-how-the-power-menu-shows"),
        "quick-settings" => t!("set-item-opts-the-quick-settings-symbol"),
        _ => t!("set-item-opts-options"),
    }
}

/// The gear on an item's row, centred on `c`, and its options card. `open` opens it (checks).
pub fn gear(ui: &mut egui::Ui, c: Pos2, salt: (usize, usize), id: &str, s: &mut Settings, accent: Color32, open: bool) {
    let v = ui.visuals().clone();
    let r = Rect::from_center_size(c, Vec2::splat(24.0));
    let resp = ui.interact(r, ui.scope_id().with(("item-gear", salt)), Sense::click()).role(Role::Button, t!("set-item-opts-item-options"));
    let popup = egui::Popup::from_toggle_button_response(&resp).layout(egui::Layout::top_down(egui::Align::Min)).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).gap(6.0).width(WIDTH).frame(egui::Frame::popup(ui.style()).corner_radius(r_lg()).inner_margin(egui::Margin::same(16)));
    let popup = if open {
        ui.scroll_to_rect(r.expand(120.0), Some(egui::Align::Center));
        popup.open_memory(Some(egui::SetOpenCommand::Bool(true)))
    } else {
        popup
    };
    let shown = popup.is_open();
    if shown || resp.hovered() {
        ui.painter().circle_filled(c, 11.0, if shown { mix(v.panel_fill, accent, 0.22) } else { mix(v.panel_fill, v.text_color(), 0.12) });
    }
    glyph::gear(ui.painter(), c, if shown { accent } else { v.weak_text_color() });
    popup.show(|ui| {
        ui.set_width(WIDTH);
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
        head(ui, id, accent, s.quick_icon);
        match id {
            "launcher" => launcher(ui, s, accent),
            "app-menu" => app_menu(ui, s, accent),
            "clock" => clock(ui, s),
            "workspaces" => workspaces(ui, s, accent),
            "ai" => ai(ui, s),
            "weather" => super::weather_opts::options(ui, s, WIDTH),
            plug if plug.starts_with("plugin:") => {
                let pid = &plug["plugin:".len()..];
                section(ui, t!("set-item-opts-icon"));
                let mut color = s.plugin_icon(pid);
                icon_tiles(ui, &mut color, [t!("set-item-opts-colored"), t!("set-item-opts-solid"), t!("set-item-opts-highlight")], accent);
                if color != s.plugin_icon(pid) {
                    s.set_plugin(pid, crate::plugins::ICON_COLOR, if color == TrayColor::Own { "" } else { color.name() });
                }
                note(ui, t!("set-item-opts-solid-draws-the-icon-in-the-panels-text-color-hi"));
            }
            "tray" => {
                section(ui, t!("set-item-opts-icons"));
                icon_tiles(ui, &mut s.tray_color, TrayColor::ALL.map(TrayColor::label), accent);
                note(ui, t!("set-item-opts-solid-draws-icons-in-the-panels-text-color-highl"));
                section(ui, t!("set-item-opts-shows"));
                toggle(ui, t!("set-item-opts-show-passive-icons"), Some(t!("set-item-opts-icons-for-apps-with-nothing-to-tell-you-right-no")), &mut s.tray_passive);
                note(ui, t!("set-item-opts-some-older-apps-icons-only-show-if-xembed-sni-pr"));
            }
            "dock" => {
                section(ui, t!("set-item-opts-shows"));
                toggle(ui, t!("set-item-opts-open-apps-too"), Some(t!("set-item-opts-after-the-pinned-ones")), &mut s.dock_open_apps);
                toggle(ui, t!("set-item-opts-a-dot-under-open-apps"), None, &mut s.dock_running);
                note(ui, t!("set-item-opts-shows-the-docks-apps-pinning-or-moving-one-here"));
            }
            "media" => media(ui, s),
            "volume" => {
                section(ui, t!("set-item-opts-shows"));
                show_tiles(ui, &mut s.vol_show, accent, |p, c, col| glyph::speaker(p, c, false, col), "64%");
                section(ui, t!("set-item-opts-behavior"));
                toggle(ui, t!("set-item-opts-scroll-to-change-the-volume"), Some(t!("set-item-opts-over-the-item-in-steps-of-5")), &mut s.vol_scroll);
                note(ui, t!("set-item-opts-click-to-mute-or-unmute-the-volume-slider-is-in"));
            }
            "brightness" => {
                section(ui, t!("set-item-opts-shows"));
                show_tiles(ui, &mut s.bright_show, accent, glyph::sun, "80%");
                section(ui, t!("set-item-opts-behavior"));
                toggle(ui, t!("set-item-opts-scroll-to-change-the-brightness"), Some(t!("set-item-opts-over-the-item")), &mut s.bright_scroll);
                note(ui, t!("set-item-opts-shows-only-on-screens-with-adjustable-brightness"));
            }
            "battery" => {
                section(ui, t!("set-item-opts-shows"));
                show_tiles(ui, &mut s.batt_show, accent, move |p, c, col| glyph::battery(p, c, glyph::BATTERY, 72, false, col), "72%");
                section(ui, t!("set-item-opts-behavior"));
                toggle(ui, t!("set-item-opts-hide-while-charged"), Some(t!("set-item-opts-hidden-when-plugged-in-and-full")), &mut s.batt_hide_full);
                note(ui, t!("set-item-opts-turns-red-at-15-when-not-charging"));
            }
            "power" => power(ui, s, accent),
            "quick-settings" => {
                section(ui, t!("set-item-opts-symbol"));
                let choices: Vec<(crate::config::QuickIcon, &str)> = crate::config::QuickIcon::ALL.iter().map(|c| (*c, c.label())).collect();
                tiles(ui, &mut s.quick_icon, &choices, accent, |p, r, c, col| glyph::quick(p, r.center(), col, c));
            }
            _ => {}
        }
    });
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip(id));
}

/// The card's top: the item's symbol in a tinted disc, its name, and a rule under them.
fn head(ui: &mut egui::Ui, id: &str, accent: Color32, quick: crate::config::QuickIcon) {
    let v = ui.visuals().clone();
    let (r, _) = ui.allocate_exact_size(Vec2::new(WIDTH, 36.0), Sense::hover());
    let p = ui.painter();
    let c = Pos2::new(r.left() + 17.0, r.center().y);
    p.circle_filled(c, 17.0, mix(v.window_fill, accent, 0.16));
    glyph::item(p, id, c, accent, accent, quick);
    p.text(Pos2::new(r.left() + 44.0, r.top() + 10.0), Align2::LEFT_CENTER, label(id), ui_font(14.5), v.strong_text_color());
    p.text(Pos2::new(r.left() + 44.0, r.top() + 27.0), Align2::LEFT_CENTER, t!("set-item-opts-panel-item-options"), ui_font(11.5), v.weak_text_color());
    ui.add_space(6.0);
    let (r, _) = ui.allocate_exact_size(Vec2::new(WIDTH, 1.0), Sense::hover());
    ui.painter().rect_filled(r, egui::CornerRadius::ZERO, mix(v.window_fill, v.text_color(), 0.1));
}

/// A section's heading: small, spaced capitals.
fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(8.0);
    let col = ui.visuals().weak_text_color();
    ui.label(egui::RichText::new(title.to_uppercase()).font(ui_font(10.5)).extra_letter_spacing(0.8).color(col));
}

/// A line of small print.
fn note(ui: &mut egui::Ui, text: &str) {
    ui.add_space(6.0);
    let col = ui.visuals().weak_text_color();
    ui.add(egui::Label::new(egui::RichText::new(text).font(ui_font(11.5)).color(col)).wrap());
}

/// A row with a name (and a line under it) on the left and an on/off switch on the right; the
/// whole row toggles.
fn toggle(ui: &mut egui::Ui, title: &str, sub: Option<&str>, value: &mut bool) {
    let v = ui.visuals().clone();
    let h = if sub.is_some() { 42.0 } else { 28.0 };
    let (r, resp) = ui.allocate_exact_size(Vec2::new(WIDTH, h), Sense::click());
    let resp = resp.role(Role::Switch, title).toggled(*value).described(sub.unwrap_or_default());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(r.expand2(Vec2::new(6.0, 0.0)), r_sm(), mix(v.window_fill, v.text_color(), 0.06));
    }
    match sub {
        Some(sub) => {
            p.text(Pos2::new(r.left(), r.top() + 13.0), Align2::LEFT_CENTER, title, ui_font(13.0), v.text_color());
            p.text(Pos2::new(r.left(), r.top() + 30.0), Align2::LEFT_CENTER, sub, ui_font(11.5), v.weak_text_color());
        }
        None => {
            p.text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, title, ui_font(13.0), v.text_color());
        }
    }
    let sw = Rect::from_center_size(Pos2::new(r.right() - 18.0, r.center().y), Vec2::new(36.0, 20.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(sw), |ui| rivet_look::widgets::switch(ui, value, true, title));
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        *value = !*value;
    }
}

/// A row of picture tiles, one per choice: a little drawing of it over its name.
fn tiles<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, choices: &[(T, &str)], accent: Color32, draw: impl Fn(&egui::Painter, Rect, T, Color32)) {
    tiles_tall(ui, value, choices, accent, 26.0, draw);
}

/// The same tiles with room for a bigger drawing, `strip_h` tall: a preview more than a symbol.
fn tiles_tall<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, choices: &[(T, &str)], accent: Color32, strip_h: f32, draw: impl Fn(&egui::Painter, Rect, T, Color32)) {
    let v = ui.visuals().clone();
    let gap = 8.0;
    let n = choices.len() as f32;
    let w = (WIDTH - gap * (n - 1.0)) / n;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (val, name) in choices {
            let (r, resp) = ui.allocate_exact_size(Vec2::new(w, strip_h + 40.0), Sense::click());
            let on = *value == *val;
            let resp = resp.role(Role::RadioButton, *name).selected(on);
            let p = ui.painter();
            if on {
                let (fill, stroke) = selected_tile(&v, v.window_fill);
                p.rect_filled(r, r_md(), fill);
                p.rect_stroke(r, r_md(), stroke, egui::StrokeKind::Inside);
            } else {
                p.rect_filled(r, r_md(), mix(v.window_fill, v.text_color(), if resp.hovered() { 0.1 } else { 0.05 }));
            }
            // The drawing, on a strip like the panel's.
            let strip = Rect::from_center_size(Pos2::new(r.center().x, r.top() + 9.0 + strip_h / 2.0), Vec2::new(w - 14.0, strip_h));
            p.rect_filled(strip, r_sm(), mix(v.panel_fill, v.text_color(), 0.04));
            draw(p, strip, *val, v.text_color());
            p.text(Pos2::new(r.center().x, r.bottom() - 13.0), Align2::CENTER_CENTER, *name, ui_font(11.5), if on { rivet_look::theme::selected_text(&v, v.strong_text_color()) } else { v.weak_text_color() });
            if on {
                p.circle_filled(r.right_top() + Vec2::new(-9.0, 9.0), 3.0, rivet_look::theme::selected_text(&v, accent));
            }
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                *value = *val;
            }
        }
    });
}

/// The icon / percent / both tiles of a level item.
fn show_tiles(ui: &mut egui::Ui, value: &mut Show, accent: Color32, icon: impl Fn(&egui::Painter, Pos2, Color32), text: &str) {
    let choices: Vec<(Show, &str)> = Show::ALL.iter().map(|s| (*s, s.label())).collect();
    tiles(ui, value, &choices, accent, |p, r, show, col| {
        let g = p.layout_no_wrap(text.to_string(), ui_font(12.0), col);
        let c = r.center();
        match show {
            Show::Icon => icon(p, c, col),
            Show::Text => {
                p.galley(c - g.size() / 2.0, g, col);
            }
            Show::Both => {
                let w = 24.0 + g.size().x;
                let x = c.x - w / 2.0;
                icon(p, Pos2::new(x + 9.0, c.y), col);
                p.galley(Pos2::new(x + 24.0, c.y - g.size().y / 2.0), g, col);
            }
        }
    });
}

fn valid(f: &str) -> bool {
    !f.trim().is_empty() && !StrftimeItems::new(f).any(|i| matches!(i, Item::Error))
}

/// Asks Settings to open the file picker for the launcher's icon (its value is the folder to
/// start in); the answer goes into the settings.
pub(super) const ASK_LAUNCHER_ICON: &str = "rivet-settings-ask-launcher-icon";
/// Likewise for the Rivet menu's icon, on the app menu item.
pub(super) const ASK_RIVET_ICON: &str = "rivet-settings-ask-rivet-icon";
/// Whether the file picker is open (or can't be), set by Settings each frame.
pub(super) const PICKER_BUSY: &str = "rivet-settings-picker-busy";

/// The launcher's symbol: the grid, the system's logo, or an icon or picture of one's own.
fn launcher(ui: &mut egui::Ui, s: &mut Settings, accent: Color32) {
    use crate::config::LauncherIcon;
    section(ui, t!("set-item-opts-symbol"));
    let choices: Vec<(LauncherIcon, &str)> = LauncherIcon::ALL.iter().map(|c| (*c, c.label())).collect();
    tiles(ui, &mut s.launcher_icon, &choices, accent, |p, r, c, col| {
        let at = r.center();
        match c {
            LauncherIcon::Grid => glyph::grid(p, at, col),
            // A logo of sorts: a ring with a dot.
            LauncherIcon::System => {
                p.circle_stroke(at, 7.5, egui::Stroke::new(1.6, col));
                p.circle_filled(at, 2.8, col);
            }
            // A picture: a frame, a sun and a hill.
            LauncherIcon::Custom => {
                let f = Rect::from_center_size(at, Vec2::new(19.0, 15.0));
                p.rect_stroke(f, 2.5, egui::Stroke::new(1.5, col), egui::StrokeKind::Middle); // check-app: allow (part of a symbol, at its own scale)
                p.circle_filled(f.left_top() + Vec2::new(5.5, 5.0), 1.6, col);
                p.line(vec![f.left_bottom() + Vec2::new(3.0, -3.0), f.center() + Vec2::new(-1.0, 0.0), f.center() + Vec2::new(3.0, 3.5), f.right_bottom() + Vec2::new(-3.0, -6.0)], egui::Stroke::new(1.5, col));
            }
        }
    });
    match s.launcher_icon {
        LauncherIcon::Grid => {}
        LauncherIcon::System => note(ui, t!("set-item-opts-your-systems-logo-or-the-grid-if-the-icon-theme")),
        LauncherIcon::Custom => {
            let busy = ui.data(|d| d.get_temp::<bool>(egui::Id::unique(PICKER_BUSY))).unwrap_or(false);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if super::controls::button_if(ui, !busy, super::controls::Icon::Folder, t!("set-item-opts-choose")).clicked() {
                    let start = crate::wall::expand(s.launcher_custom.trim()).parent().map(std::path::Path::to_path_buf);
                    ui.data_mut(|d| d.insert_temp(egui::Id::unique(ASK_LAUNCHER_ICON), start));
                }
                ui.add(egui::TextEdit::singleline(&mut s.launcher_custom).hint_text(t!("set-item-opts-icon-name-or-picture")).desired_width(f32::INFINITY)).accessible_name(t!("set-item-opts-icon-name-or-picture"));
            });
            note(ui, t!("set-item-opts-an-icon-name-such-as-start-here-or-a-picture-it"));
        }
    }
}

/// The app menu item: the Rivet menu's symbol (the rivet, the system's logo, or one of one's
/// own), and how wide the item gets before menus move into ».
fn app_menu(ui: &mut egui::Ui, s: &mut Settings, accent: Color32) {
    use crate::config::RivetIcon;
    section(ui, "Rivet menu symbol");
    let choices: Vec<(RivetIcon, &str)> = RivetIcon::ALL.iter().map(|c| (*c, c.label())).collect();
    tiles(ui, &mut s.appmenu_icon, &choices, accent, |p, r, c, col| {
        let at = r.center();
        match c {
            RivetIcon::Rivet => glyph::rivet(p, at, col, accent),
            RivetIcon::System => {
                p.circle_stroke(at, 7.5, egui::Stroke::new(1.6, col));
                p.circle_filled(at, 2.8, col);
            }
            RivetIcon::Custom => {
                let f = Rect::from_center_size(at, Vec2::new(19.0, 15.0));
                p.rect_stroke(f, 2.5, egui::Stroke::new(1.5, col), egui::StrokeKind::Middle); // check-app: allow (part of a symbol, at its own scale)
                p.circle_filled(f.left_top() + Vec2::new(5.5, 5.0), 1.6, col);
                p.line(vec![f.left_bottom() + Vec2::new(3.0, -3.0), f.center() + Vec2::new(-1.0, 0.0), f.center() + Vec2::new(3.0, 3.5), f.right_bottom() + Vec2::new(-3.0, -6.0)], egui::Stroke::new(1.5, col));
            }
        }
    });
    match s.appmenu_icon {
        RivetIcon::Rivet => {}
        RivetIcon::System => note(ui, t!("set-item-opts-your-systems-logo-or-the-rivet-if-the-icon-theme")),
        RivetIcon::Custom => {
            let busy = ui.data(|d| d.get_temp::<bool>(egui::Id::unique(PICKER_BUSY))).unwrap_or(false);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if super::controls::button_if(ui, !busy, super::controls::Icon::Folder, t!("set-item-opts-choose")).clicked() {
                    let start = crate::wall::expand(s.appmenu_custom.trim()).parent().map(std::path::Path::to_path_buf);
                    ui.data_mut(|d| d.insert_temp(egui::Id::unique(ASK_RIVET_ICON), start));
                }
                ui.add(egui::TextEdit::singleline(&mut s.appmenu_custom).hint_text(t!("set-item-opts-icon-name-or-picture")).desired_width(f32::INFINITY)).accessible_name(t!("set-item-opts-icon-name-or-picture"));
            });
            note(ui, t!("set-item-opts-an-icon-name-such-as-start-here-or-a-picture-it"));
        }
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(t!("set-item-opts-widest")).font(ui_font(13.0)));
        ui.add(egui::Slider::new(&mut s.appmenu_width, 160..=1200).step_by(20.0).suffix(format!(" {}", t!("set-item-opts-pt")))).accessible_name(t!("set-item-opts-widest"));
    });
    note(ui, t!("set-item-opts-menus-that-dont-fit-go-under"));
}

fn clock(ui: &mut egui::Ui, s: &mut Settings) {
    let v = ui.visuals().clone();
    let accent = v.selection.bg_fill;
    let now = chrono::Local::now();
    controls::switch(ui, &mut s.clock_overview, t!("set-item-opts-open-the-overview-when-clicked"));
    section(ui, t!("set-item-opts-format"));
    for f in crate::config::CLOCK_PRESETS {
        let (r, resp) = ui.allocate_exact_size(Vec2::new(WIDTH, 30.0), Sense::click());
        let on = s.clock_format == f;
        let resp = resp.role(Role::RadioButton, f.to_string()).selected(on);
        let p = ui.painter();
        if on {
            p.rect_filled(r.expand2(Vec2::new(6.0, 0.0)), r_sm(), mix(v.window_fill, accent, 0.14));
        } else if resp.hovered() {
            p.rect_filled(r.expand2(Vec2::new(6.0, 0.0)), r_sm(), mix(v.window_fill, v.text_color(), 0.06));
        }
        p.text(Pos2::new(r.left() + 4.0, r.center().y), Align2::LEFT_CENTER, crate::ui::clock_text(&now, f), ui_font(13.0), if on { v.strong_text_color() } else { v.text_color() });
        if on {
            glyph::check(p, Pos2::new(r.right() - 10.0, r.center().y), accent);
        }
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            s.clock_format = f.to_string();
        }
    }
    // Any strftime pattern; taken only while it's one chrono can show.
    section(ui, t!("set-item-opts-custom"));
    let key = egui::Id::unique("shell-clock-custom");
    let mut text = ui.ctx().data(|d| d.get_temp::<String>(key)).unwrap_or_else(|| s.clock_format.clone());
    let edit = egui::TextEdit::singleline(&mut text).desired_width(WIDTH).hint_text("%a %-d  %H:%M").font(egui::TextStyle::Monospace);
    let resp = ui.add(edit).accessible_name(t!("set-item-opts-clock-format"));
    if resp.changed() && valid(&text) {
        s.clock_format = text.clone();
    }
    if !resp.has_focus() && !resp.changed() && s.clock_format != text {
        // Picked from the list above: the field follows.
        text = s.clock_format.clone();
    }
    ui.ctx().data_mut(|d| d.insert_temp(key, text.clone()));
    if valid(&text) {
        ui.add_space(4.0);
        ui.label(egui::RichText::new(t!("set-item-opts-shows-as", text = crate::ui::clock_text(&now, &text))).font(ui_font(12.5)));
        note(ui, t!("set-item-opts-h-hour-i-m-p-12-hour-m-minute-a-day-b-month-d-da"));
    } else {
        ui.add_space(6.0);
        ui.label(egui::RichText::new(t!("set-item-opts-not-a-pattern-the-clock-can-show")).font(ui_font(11.5)).color(rivet_look::theme::status(ui.ctx()).danger));
    }
}

fn media(ui: &mut egui::Ui, s: &mut Settings) {
    use crate::config::MediaText;
    section(ui, t!("set-item-opts-shows"));
    ui.add_space(4.0);
    egui::ComboBox::from_id_salt("media-text")
        .width(WIDTH - 8.0)
        .selected_text(s.media_text.label())
        .show_ui(ui, |ui| {
            for t in MediaText::ALL {
                ui.selectable_value(&mut s.media_text, t, t.label());
            }
        })
        .response
        .accessible_name(t!("set-item-opts-shows"));
    if s.media_text != MediaText::None {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(t!("set-item-opts-widest")).font(ui_font(13.0)));
            ui.add(egui::Slider::new(&mut s.media_width, 80..=480).step_by(10.0).suffix(format!(" {}", t!("set-item-opts-pt")))).accessible_name(t!("set-item-opts-widest"));
        });
    }
    ui.add_space(4.0);
    toggle(ui, t!("set-item-opts-cover"), Some(t!("set-item-opts-the-players-icon-when-a-track-has-none")), &mut s.media_art);
    toggle(ui, t!("set-item-opts-progress-line"), None, &mut s.media_progress);
    toggle(ui, t!("set-item-opts-previous-and-next-buttons"), None, &mut s.media_controls);
    if crate::sys::has("pw-record") {
        toggle(ui, t!("set-item-opts-visualizer"), Some(t!("set-item-opts-bars-that-move-with-the-sound")), &mut s.media_viz);
    } else {
        note(ui, t!("set-item-opts-install-pw-record-part-of-pipewire-to-show-a-vis"));
    }
    toggle(ui, t!("set-item-opts-hide-while-paused"), None, &mut s.media_hide_paused);
    section(ui, t!("set-item-opts-click"));
    segmented(ui, &mut s.media_click_plays, &[(false, t!("set-item-opts-opens-the-player")), (true, t!("set-item-opts-plays-or-pauses"))]);
    note(ui, t!("set-item-opts-a-middle-click-always-plays-or-pauses"));
    section(ui, t!("set-item-opts-scroll"));
    let wheel: Vec<(crate::config::MediaWheel, &str)> = crate::config::MediaWheel::ALL.iter().map(|w| (*w, w.label())).collect();
    segmented(ui, &mut s.media_wheel, &wheel);
}

fn workspaces(ui: &mut egui::Ui, s: &mut Settings, accent: Color32) {
    section(ui, t!("set-item-opts-indicator"));
    let choices: Vec<(WsStyle, &str)> = WsStyle::ALL.iter().map(|w| (*w, w.label())).collect();
    tiles(ui, &mut s.ws_style, &choices, accent, |p, r, style, col| ws_mini(p, r, style, col, accent));
    if s.ws_style != WsStyle::Dots {
        section(ui, t!("set-item-opts-each-shows-its"));
        segmented(ui, &mut s.ws_names, &[(true, t!("set-item-opts-name")), (false, t!("set-item-opts-number"))]);
        note(ui, t!("set-item-opts-workspaces-without-a-name-show-their-number"));
    }
    section(ui, t!("set-item-opts-behavior"));
    toggle(ui, t!("set-item-opts-hide-empty-workspaces"), Some(t!("set-item-opts-the-one-youre-on-always-shows")), &mut s.ws_hide_empty);
    toggle(ui, t!("set-item-opts-scroll-to-switch"), Some(t!("set-item-opts-one-workspace-per-step")), &mut s.ws_scroll);
}

fn power(ui: &mut egui::Ui, s: &mut Settings, accent: Color32) {
    section(ui, t!("set-item-opts-menu-layout"));
    let choices: Vec<(PowerStyle, &str)> = PowerStyle::ALL.iter().map(|w| (*w, w.label())).collect();
    tiles_tall(ui, &mut s.power_style, &choices, accent, 52.0, |p, r, style, col| power_mini(p, r, style, col, accent));
    note(
        ui,
        match s.power_style {
            PowerStyle::Dialog => t!("set-item-opts-a-dialog-in-the-middle-of-the-screen"),
            PowerStyle::Menu => t!("set-item-opts-a-list-under-the-item"),
            PowerStyle::Row => t!("set-item-opts-a-compact-row-of-symbols-under-the-item"),
        },
    );
    section(ui, t!("set-item-opts-behavior"));
    toggle(ui, t!("set-item-opts-ask-before-leaving"), None, &mut s.power_confirm);
    note(ui, if s.power_style == PowerStyle::Dialog { t!("set-item-opts-restart-and-shut-down-count-down") } else { t!("set-item-opts-log-out-restart-and-shut-down-need-a-second-clic") });
    section(ui, t!("set-item-opts-shows"));
    let offered = crate::power_ui::offered(s);
    for crate::power_ui::Action { key: name, label, .. } in &offered {
        let mut on = !s.power_hide.iter().any(|h| h == name);
        let was = on;
        toggle(ui, label, None, &mut on);
        // The last one showing stays.
        let showing = offered.iter().filter(|a| !s.power_hide.iter().any(|h| h == a.key)).count();
        if on && !was {
            s.power_hide.retain(|h| h != name);
        } else if !on && was && showing > 1 {
            s.power_hide.push(name.to_string());
        }
    }
}

/// Three workspaces (the second active) in a style, small.
/// A power menu layout as it opens on the screen: the panel along the top with the Power item
/// at its end, and the menu where that layout puts it.
fn power_mini(p: &egui::Painter, r: Rect, style: PowerStyle, col: Color32, accent: Color32) {
    let soft = col.gamma_multiply(0.3);
    let p = p.with_clip_rect(r);
    let bar = Rect::from_min_size(r.min, Vec2::new(r.width(), 5.0));
    p.rect_filled(bar, CornerRadius::ZERO, col.gamma_multiply(0.16));
    let item = Pos2::new(r.right() - 16.0, bar.center().y);
    p.circle_filled(item, 1.5, accent);
    match style {
        PowerStyle::Dialog => {
            // The screen dims behind it.
            p.rect_filled(r, r_sm(), Color32::from_black_alpha(50));
            let w = Rect::from_center_size(r.center() + Vec2::new(0.0, 2.0), Vec2::new(54.0, 34.0));
            p.rect_filled(w, r_xs(), col.gamma_multiply(0.22));
            let side = Rect::from_min_size(w.min, Vec2::new(15.0, w.height()));
            p.rect_filled(side, CornerRadius { nw: 3, sw: 3, ne: 0, se: 0 }, accent.gamma_multiply(0.45));
            p.circle_filled(side.center() - Vec2::new(0.0, 6.0), 3.5, accent);
            p.rect_filled(Rect::from_center_size(side.center() + Vec2::new(0.0, 2.5), Vec2::new(9.0, 2.0)), 1.0, soft);
            for k in 0..4 {
                let row = Rect::from_min_size(Pos2::new(side.right() + 4.0, w.top() + 4.0 + k as f32 * 7.0), Vec2::new(w.right() - side.right() - 8.0, 5.0));
                p.rect_filled(row, r_xs(), soft);
                p.circle_filled(row.left_center() + Vec2::new(3.0, 0.0), 1.4, if k == 0 { accent } else { col });
            }
        }
        PowerStyle::Menu => {
            let m = Rect::from_min_size(Pos2::new(r.right() - 32.0, bar.bottom() + 2.0), Vec2::new(29.0, 30.0));
            p.rect_filled(m, r_xs(), col.gamma_multiply(0.22));
            for k in 0..4 {
                let y = m.top() + 5.0 + k as f32 * 6.5;
                p.circle_filled(Pos2::new(m.left() + 5.0, y), 1.4, col);
                p.rect_filled(Rect::from_min_size(Pos2::new(m.left() + 9.0, y - 1.0), Vec2::new(15.0, 2.0)), 1.0, soft);
            }
        }
        PowerStyle::Row => {
            let m = Rect::from_min_size(Pos2::new(r.right() - 47.0, bar.bottom() + 2.0), Vec2::new(44.0, 13.0));
            p.rect_filled(m, r_xs(), col.gamma_multiply(0.22));
            for k in 0..4 {
                let c = Pos2::new(m.left() + 7.0 + k as f32 * 10.0, m.center().y);
                p.rect_filled(Rect::from_center_size(c, Vec2::splat(8.0)), 2.0, soft);
                p.circle_filled(c, 1.4, col);
            }
        }
    }
}

fn ws_mini(p: &egui::Painter, r: Rect, style: WsStyle, col: Color32, accent: Color32) {
    let c = r.center();
    let weak = col.gamma_multiply(0.45);
    match style {
        WsStyle::Pills => {
            let ws = [(-20.0, 12.0, false), (0.0, 20.0, true), (20.0, 12.0, false)];
            for (dx, w, on) in ws {
                p.rect_filled(Rect::from_center_size(c + Vec2::new(dx, 0.0), Vec2::new(w, 12.0)), 6.0, if on { accent } else { col.gamma_multiply(0.28) });
            }
        }
        WsStyle::Squares => {
            for (k, dx) in [-16.0f32, 0.0, 16.0].into_iter().enumerate() {
                p.rect_filled(Rect::from_center_size(c + Vec2::new(dx, 0.0), Vec2::splat(12.0)), 3.5, if k == 1 { accent } else { col.gamma_multiply(0.28) });
            }
        }
        WsStyle::Dots => {
            p.circle_filled(c + Vec2::new(-16.0, 0.0), 3.0, col.gamma_multiply(0.75));
            p.rect_filled(Rect::from_center_size(c, Vec2::new(16.0, 6.0)), 3.0, accent);
            p.circle_stroke(c + Vec2::new(16.0, 0.0), 2.6, Stroke::new(1.2, weak));
        }
        WsStyle::Numbers => {
            for (k, dx) in [-16.0f32, 0.0, 16.0].into_iter().enumerate() {
                let on = k == 1;
                p.text(c + Vec2::new(dx, -1.0), Align2::CENTER_CENTER, (k + 1).to_string(), ui_font(if on { 13.0 } else { 12.0 }), if on { accent } else { weak });
                if on {
                    p.rect_filled(Rect::from_center_size(c + Vec2::new(dx, 8.0), Vec2::new(9.0, 2.0)), 1.0, accent);
                }
            }
        }
    }
}

fn ai(ui: &mut egui::Ui, s: &mut Settings) {
    section(ui, t!("set-item-opts-read-the-usage-of"));
    for (pid, pname) in crate::ai::PROVIDERS {
        let mut on = s.ai_providers.iter().any(|x| x == pid);
        let was = on;
        toggle(ui, pname, None, &mut on);
        if on != was {
            if on {
                s.ai_providers.push(pid.to_string());
                // Kept in the providers' order.
                s.ai_providers.sort_by_key(|x| crate::ai::PROVIDERS.iter().position(|p| p.0 == x));
            } else {
                s.ai_providers.retain(|x| x != pid);
            }
        }
    }
    toggle(ui, t!("set-item-opts-hermes-agent"), Some(t!("set-item-opts-its-last-7-days-when-its-installed")), &mut s.ai_hermes);
    section(ui, t!("set-item-opts-the-panel-shows"));
    segmented(ui, &mut s.ai_left, &[(false, t!("set-item-opts-used")), (true, t!("set-item-opts-left"))]);
    ui.add_space(4.0);
    let n = s.ai_pins.len();
    if n > 0 {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(t!("set-item-opts-pinned-limits-first", n = n)).font(ui_font(12.5)));
            if super::controls::button(ui, super::controls::Icon::Off, t!("set-item-opts-unpin-all")).clicked() {
                s.ai_pins.clear();
            }
        });
        note(ui, t!("set-item-opts-with-none-pinned-show"));
    } else {
        note(ui, t!("set-item-opts-pin-limits-from-the-items-popup-with-none-pinned"));
    }
    egui::ComboBox::from_id_salt("ai-bar")
        .width(WIDTH - 8.0)
        .selected_text(if s.ai_bar == "auto" { t!("set-item-opts-the-most-used-limit") } else { crate::ai::name(&s.ai_bar) })
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut s.ai_bar, "auto".to_string(), t!("set-item-opts-the-most-used-limit"));
            for (pid, pname) in crate::ai::PROVIDERS {
                ui.selectable_value(&mut s.ai_bar, pid.to_string(), t!("set-item-opts-most-used-limit", provider = *pname));
            }
        })
        .response
        .accessible_name(t!("set-item-opts-with-none-pinned-show-2"));
    note(ui, &t!("set-item-opts-keys-go-in", file = crate::ai::env_file().display().to_string()));
}

#[cfg(test)]
mod tests {
    #[test]
    fn clock_patterns() {
        assert!(super::valid("%H:%M"));
        assert!(!super::valid("%Q"));
        assert!(!super::valid("  "));
    }
}
