//! Rivet Shell's surfaces in the screen reader's tree. The panels, dock, pop-ups and
//! notifications are layer-shell surfaces drawn without winit, so each gets an adapter of its own
//! (`rivet_look::access_surface`), named here in the shell's words.

use rivet_i18n::t;
use calloop::channel::Sender;
use rivet_look::access_surface::SurfAccess;

use crate::ui::PopupKind;
use crate::wl::Msg;

/// An adapter for one of the shell's surfaces: what a screen reader asks wakes the shell.
pub fn surface(tx: &Sender<Msg>) -> SurfAccess {
    let tx = tx.clone();
    SurfAccess::new(move || {
        let _ = tx.send(Msg::Access);
    })
}

/// What a screen reader calls a pop-up, in the words the shell uses for it.
pub fn popup_name(kind: &PopupKind) -> &'static str {
    match kind {
        PopupKind::Launcher { .. } => t!("access-launcher"),
        PopupKind::Calendar { .. } => t!("access-calendar"),
        PopupKind::Power { .. } => t!("access-power"),
        PopupKind::Control { .. } => t!("access-quick-settings"),
        PopupKind::Hud { .. } => t!("access-widgets"),
        PopupKind::WidgetEdit => t!("access-arrange-widgets"),
        PopupKind::DockMenu { .. } => t!("access-dock-menu"),
        PopupKind::Downloads => t!("access-downloads"),
        PopupKind::TrashMenu { .. } => t!("access-trash"),
        PopupKind::Network { .. } => t!("access-wi-fi"),
        PopupKind::Bluetooth => "Bluetooth",
        PopupKind::Ai => t!("access-ai-usage"),
        PopupKind::Softcore { .. } => "Softcore",
        PopupKind::Weather => t!("access-weather"),
        PopupKind::Notifications => t!("access-notifications"),
        PopupKind::Sound { .. } => t!("access-sound"),
        PopupKind::Battery => t!("access-battery"),
        PopupKind::Plugin { .. } | PopupKind::PluginView { .. } => t!("access-plugin-menu"),
        PopupKind::TrayMenu { .. } => t!("access-tray-menu"),
        PopupKind::AppMenu { .. } => t!("access-menu"),
        PopupKind::About => t!("access-about-this-computer"),
        PopupKind::Media => t!("access-now-playing"),
        PopupKind::Wallpaper => t!("item-wallpaper"),
        PopupKind::Overview { .. } => t!("access-overview"),
        PopupKind::Auth { .. } => t!("access-authentication"),
        PopupKind::Clipboard { .. } => t!("access-clipboard-history"),
    }
}
