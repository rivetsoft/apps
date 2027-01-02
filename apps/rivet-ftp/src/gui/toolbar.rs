//! The toolbar, laid out from the person's list like Rivet's: buttons on the left, the
//! quick-connect field taking the room in the middle, more buttons on the right. Right-click it
//! to customize. With the menu bar hidden, a menu button holds every menu.

use super::draw::corner;
use eframe::egui::{self, Key, Pos2, Sense, Stroke, Vec2};
use rivet_connections::Connection;
use rivet_i18n::t;
use rivet_look::theme::r_md;
use rivet_look::toolbar;
use rivet_menu::Placement;

use super::menus::Cmd;
use super::*;
use crate::settings::Tool;
use eframe::egui::accesskit::Role;
use rivet_look::a11y::Access;

impl FtpApp {
    pub(super) fn toolbar(&mut self, ui: &mut egui::Ui, placement: Placement) {
        let ctx = ui.ctx().clone();
        let mut layout = self.s.toolbar.clone();
        // The menus must stay reachable: without a menu bar, the menu button is always there.
        if placement == Placement::Hamburger && !layout.contains(&Tool::Menu) {
            layout.insert(0, Tool::Menu);
        }
        let split = layout.iter().position(|t| *t == Tool::QuickConnect).unwrap_or(layout.len());
        let (left, right) = (layout[..split].to_vec(), layout[(split + 1).min(layout.len())..].to_vec());
        let bg = ui.interact(ui.max_rect(), egui::Id::unique("ftp-toolbar-bg"), Sense::CLICK).role(Role::GenericContainer, t!("toolbar-name"));
        rivet_menu::context(&bg, |m| {
            if m.item(t!("toolbar-customize"), "", true) {
                self.prefs_page = super::prefs::Page::Toolbar;
                self.prefs_open = true;
            }
            if m.item(t!("toolbar-reset"), "", true) {
                self.s.toolbar = Tool::default_layout();
                self.s.save();
            }
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = toolbar::SPACING;
            for t in &left {
                self.tool(ui, &ctx, *t, placement);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Right to left: drawn in reverse so the saved order reads left to right; the
                // field, drawn last, takes whatever room is left.
                for t in right.iter().rev() {
                    self.tool(ui, &ctx, *t, placement);
                }
                if split < layout.len() {
                    self.quick_connect(ui, &ctx);
                }
            });
        });
    }

    /// The quick-connect field and its Connect button (drawn right to left).
    fn quick_connect(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let v = ui.visuals().clone();
        let busy = self.connecting;
        let can = !busy && !self.quick.trim().is_empty();
        let (fill, fg) = if can { (v.selection.bg_fill, v.selection.stroke.color) } else { (v.widgets.inactive.weak_bg_fill, v.weak_text_color()) };
        let retro = rivet_look::style::retro(ctx);
        let connect = egui::Button::new(egui::RichText::new(t!("conn-connect")).color(fg)).fill(fill).corner_radius(corner(retro, r_md())).min_size(Vec2::new(80.0, 32.0));
        let clicked = ui
            .add_enabled(can, connect)
            .on_hover_text(match self.shortcut_for(Cmd::QuickConnect) {
                k if k.is_empty() => t!("quick-tip").to_string(),
                k => t!("quick-tip-keys", keys = k),
            })
            .clicked();
        // A link: the field takes an address (the server icon is the Saved Connections button).
        let server = self.named_icon(ctx, &["insert-link-symbolic", "emblem-symbolic-link", "network-workgroup-symbolic"]);
        let mut go = false;
        // The same raised surface as Rivet's location bar.
        let w = ui.available_width().max(160.0);
        ui.allocate_ui_with_layout(Vec2::new(w, 32.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            toolbar::location_frame(&v, None).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    if let Some(t) = &server {
                        ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(14.0)).tint(v.weak_text_color()));
                    }
                    let r = ui.add(egui::TextEdit::singleline(&mut self.quick).id(egui::Id::unique("quick-connect")).frame(egui::Frame::NONE).hint_text(t!("quick-hint")).desired_width(f32::INFINITY)).accessible_name(t!("quick-name"));
                    if self.focus_quick {
                        self.focus_quick = false;
                        r.request_focus();
                    }
                    go = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                });
            });
        });
        if clicked || (go && can) {
            match Connection::from_url("Quick connect", self.quick.trim()) {
                Ok(c) => {
                    // A connected tab stays as it is: this one gets its own tab.
                    if self.conn.is_some() {
                        self.new_tab();
                    }
                    self.connect(c, ctx)
                }
                Err(e) => self.say(e, true),
            }
        }
    }

    /// One toolbar item.
    fn tool(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, t: Tool, placement: Placement) {
        let connected = self.browse.is_some() && !self.connecting;
        let focus = self.focus;
        match t {
            Tool::QuickConnect => {}
            Tool::Separator => {
                let (r, _) = ui.allocate_exact_size(Vec2::new(8.0, 22.0), Sense::hover());
                let c = ui.visuals().weak_text_color().gamma_multiply(0.5);
                ui.painter().line_segment([Pos2::new(r.center().x, r.top()), Pos2::new(r.center().x, r.bottom())], Stroke::new(1.0, c));
            }
            Tool::Menu => {
                if placement == Placement::Hamburger {
                    let ctx = ctx.clone();
                    rivet_menu::hamburger(ui, t!("menu-button"), |m| self.menus(m, &ctx));
                }
            }
            Tool::Disconnect => {
                if self.tool_button(ui, t, self.conn.is_some(), false, &self.tip(t!("tip-disconnect"), Cmd::Disconnect)).clicked() {
                    self.run(Cmd::Disconnect, ctx);
                }
            }
            Tool::Connections => {
                if self.tool_button(ui, t, true, false, &self.tip(t!("tip-connections"), Cmd::ToggleSidebar)).toggled(self.s.show_sidebar).clicked() {
                    self.run(Cmd::ToggleSidebar, ctx);
                }
            }
            Tool::Transfers => {
                if self.tool_button(ui, t, true, false, &self.tip(t!("tip-transfers"), Cmd::ToggleQueue)).toggled(self.s.show_queue).clicked() {
                    self.run(Cmd::ToggleQueue, ctx);
                }
            }
            Tool::ShowHidden => {
                if self.tool_button(ui, t, true, self.s.show_hidden, &self.tip(t!("tip-hidden"), Cmd::ToggleHidden)).toggled(self.s.show_hidden).clicked() {
                    self.run(Cmd::ToggleHidden, ctx);
                }
            }
            Tool::NewConnection => {
                if self.tool_button(ui, t, true, false, &self.tip(t!("tip-new-connection"), Cmd::NewConnection)).clicked() {
                    self.run(Cmd::NewConnection, ctx);
                }
            }
            Tool::Up => {
                if self.tool_button(ui, t, focus == Side::Local || connected, false, &self.tip(t!("tip-up-active"), Cmd::Up)).clicked() {
                    self.run(Cmd::Up, ctx);
                }
            }
            Tool::Refresh => {
                if self.tool_button(ui, t, focus == Side::Local || connected, false, &self.tip(t!("tip-reload-active"), Cmd::Refresh)).clicked() {
                    self.run(Cmd::Refresh, ctx);
                }
            }
            Tool::Home => {
                if self.tool_button(ui, t, true, false, &self.tip(t!("tip-home"), Cmd::LocalHome)).clicked() {
                    self.run(Cmd::LocalHome, ctx);
                }
            }
            Tool::ServerHome => {
                if self.tool_button(ui, t, connected, false, t!("tip-server-home")).clicked() {
                    self.run(Cmd::ServerHome, ctx);
                }
            }
            Tool::NewFolder => {
                if self.tool_button(ui, t, focus == Side::Local || connected, false, &self.tip(t!("tip-new-folder"), Cmd::NewFolder)).clicked() {
                    self.run(Cmd::NewFolder, ctx);
                }
            }
            Tool::Upload => {
                let can = connected && !self.local.selected.is_empty();
                if self.tool_button(ui, t, can, false, &self.tip(t!("tip-upload"), Cmd::Upload)).clicked() {
                    self.run(Cmd::Upload, ctx);
                }
            }
            Tool::Download => {
                let can = connected && !self.remote.selected.is_empty();
                if self.tool_button(ui, t, can, false, &self.tip(t!("tip-download"), Cmd::Download)).clicked() {
                    self.run(Cmd::Download, ctx);
                }
            }
            Tool::EditRemote => {
                let can = connected && self.remote.selected.len() == 1 && self.remote.selected_entries().first().is_some_and(|e| !e.is_dir);
                if self.tool_button(ui, t, can, false, &self.tip(t!("tip-edit"), Cmd::EditRemote)).clicked() {
                    self.focus = Side::Remote;
                    self.run(Cmd::EditRemote, ctx);
                }
            }
            Tool::Properties => {
                let can = !self.pane_ref(focus).selected.is_empty() && (focus == Side::Local || connected);
                if self.tool_button(ui, t, can, false, &self.tip(t!("item-properties"), Cmd::Properties)).clicked() {
                    self.run(Cmd::Properties, ctx);
                }
            }
            Tool::Preferences => {
                if self.tool_button(ui, t, true, self.prefs_open, &self.tip(t!("toolbar-preferences"), Cmd::Preferences)).toggled(self.prefs_open).clicked() {
                    self.run(Cmd::Preferences, ctx);
                }
            }
        }
    }

    /// A flat icon button like Rivet's toolbar buttons, with the icon theme's icon or Rivet's
    /// glyph; `on` shows it as switched on.
    fn tool_button(&mut self, ui: &mut egui::Ui, t: Tool, enabled: bool, on: bool, tip: &str) -> egui::Response {
        let ctx = ui.ctx().clone();
        let (names, fallback) = t.icons();
        let tex = self.named_icon(&ctx, names);
        let icon: toolbar::Icon = match (&tex, t.shared_icon()) {
            (Some(tx), _) => tx.into(),
            (None, Some(g)) => g.into(),
            (None, None) => toolbar::Icon::None,
        };
        toolbar::icon_button(ui, icon, fallback, tip, enabled, on, true, toolbar::BUTTON).on_disabled_hover_text(tip)
    }
}
