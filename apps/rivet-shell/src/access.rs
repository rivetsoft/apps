//! Rivet Shell's surfaces in the screen reader's tree. The panels, dock, pop-ups and
//! notifications are layer-shell surfaces drawn without winit, so each gets an adapter of its own
//! (`rivet_look::access_surface`), named here in the shell's words.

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
        PopupKind::Launcher { .. } => "Launcher",
        PopupKind::Calendar { .. } => "Calendar",
        PopupKind::Power { .. } => "Power",
        PopupKind::Control { .. } => "Quick settings",
        PopupKind::Hud { .. } => "Widgets",
        PopupKind::WidgetEdit => "Arrange widgets",
        PopupKind::DockMenu { .. } => "Dock menu",
        PopupKind::Downloads => "Downloads",
        PopupKind::TrashMenu { .. } => "Trash",
        PopupKind::Network { .. } => "Wi-Fi",
        PopupKind::Bluetooth => "Bluetooth",
        PopupKind::Ai => "AI usage",
        PopupKind::Softcore { .. } => "Softcore",
        PopupKind::Weather => "Weather",
        PopupKind::Notifications => "Notifications",
        PopupKind::Sound { .. } => "Sound",
        PopupKind::Battery => "Battery",
        PopupKind::Plugin { .. } => "Plugin menu",
        PopupKind::TrayMenu { .. } => "Tray menu",
        PopupKind::AppMenu { .. } => "Menu",
        PopupKind::About => "About This Computer",
        PopupKind::Media => "Now playing",
        PopupKind::Auth { .. } => "Authentication",
        PopupKind::Clipboard { .. } => "Clipboard history",
    }
}
