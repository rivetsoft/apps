//! The keys Softcore has for the shell's commands, shown in place of the commands themselves:
//! under Softcore nothing needs binding, so a Keys card says which keys are already there.

use std::sync::OnceLock;

use eframe::egui::{self, Pos2, Sense, Vec2};
use rivet_i18n::t;
use rivet_look::theme::r_sm;
use softcore_settings::{Action, Config, ModKey};

use super::{controls, hint};

/// Softcore's bindings that run a command, as (keys, command), read once. Screenshots get
/// the ones Softcore starts with.
fn binds() -> &'static [(String, String)] {
    static BINDS: OnceLock<Vec<(String, String)>> = OnceLock::new();
    BINDS.get_or_init(|| {
        if !super::softcore_page::available() {
            return Vec::new();
        }
        let c = if std::env::args().any(|a| a == "--screenshot") { Config::default() } else { Config::load() };
        let held = if c.mod_key == ModKey::Alt { "Alt" } else { "Super" };
        c.binds
            .iter()
            .filter_map(|b| match &b.action {
                Action::Spawn(cmd) => Some((shown(&b.shown, held), cmd.trim().to_string())),
                _ => None,
            })
            .collect()
    })
}

/// Keys as a person reads them: Softcore's Mod by the key it is, and the rest as written.
fn shown(keys: &str, held: &str) -> String {
    keys.split('+').map(|k| if k.trim().eq_ignore_ascii_case("mod") { held } else { k.trim() }).collect::<Vec<_>>().join("+")
}

/// The keys that run `cmd`, leaving out a keyboard's own volume, brightness and media keys.
pub(super) fn keys_for(cmd: &str) -> Vec<&'static str> {
    binds().iter().filter(|(keys, c)| c == cmd && !keys.contains("XF86")).map(|(keys, _)| keys.as_str()).collect()
}

/// Whether Softcore has keys for any of these commands.
pub(super) fn any(cmds: &[&str]) -> bool {
    cmds.iter().any(|c| !keys_for(c).is_empty())
}

/// The line over a card's rows: Softcore's keys when it has some for them, else `bind`.
pub(super) fn lead(ui: &mut egui::Ui, cmds: &[&str], bind: &str) {
    hint(ui, if any(cmds) { t!("set-shortcuts-softcore-has-these-keys") } else { bind });
}

/// A row of a Keys card: what it does and Softcore's keys for it, or, with none, the command
/// to bind (which Simple leaves out).
pub(super) fn row(ui: &mut egui::Ui, simple: bool, what: &str, cmd: &str) {
    let keys = keys_for(cmd);
    if keys.is_empty() {
        if !simple {
            controls::command(ui, what, cmd);
        }
        return;
    }
    let v = ui.visuals().clone();
    ui.horizontal(|ui| {
        let g = crate::ui::wrapped(ui.painter(), what, egui::TextStyle::Body.resolve(ui.style()), v.text_color(), 180.0, 2);
        let (r, _) = ui.allocate_exact_size(Vec2::new(184.0, g.size().y.max(28.0)), Sense::hover());
        ui.painter().galley(Pos2::new(r.left(), r.center().y - g.size().y / 2.0), g, v.text_color());
        for k in keys {
            egui::Frame::NONE.fill(v.widgets.inactive.weak_bg_fill).corner_radius(r_sm()).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(k).size(12.5 * rivet_look::fonts::scale())).selectable(false));
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mod_reads_as_the_key_it_is() {
        assert_eq!(shown("Mod+Space", "Super"), "Super+Space");
        assert_eq!(shown("Mod+Shift+Escape", "Alt"), "Alt+Shift+Escape");
        assert_eq!(shown("XF86AudioMute", "Super"), "XF86AudioMute");
    }

    #[test]
    fn softcore_starts_with_keys_for_the_launcher_and_the_lock() {
        let c = Config::default();
        let has = |cmd: &str| c.binds.iter().any(|b| matches!(&b.action, Action::Spawn(s) if s.trim() == cmd));
        assert!(has("rivet-shell msg launcher") && has("rivet-shell msg lock"));
    }
}
