//! Rivet Manager's tray at sign-in: its autostart entry, which Manager writes and Rivet Shell's
//! Settings turns on and off.

use std::path::Path;

use rivet_i18n::t;

/// Start `manager`'s tray when you sign in, or don't.
pub fn set_autostart(on: bool, manager: Option<&Path>) -> Result<(), String> {
    let p = crate::paths::tray_autostart();
    // Rivet Welcome's entry, from before the rename, is replaced either way.
    let old = crate::paths::old_tray_autostart();
    if let Err(e) = std::fs::remove_file(&old)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        return Err(t!("error-remove", path = old.display().to_string(), error = e.to_string()));
    }
    if !on {
        return match std::fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(t!("error-remove", path = p.display().to_string(), error = e.to_string())),
            _ => Ok(()),
        };
    }
    let exe = manager.ok_or(t!("error-no-program"))?;
    let text = include_str!("../../../apps/rivet-manager/data/rivet-manager-tray.desktop").replace("Exec=rivet-manager", &format!("Exec=\"{}\"", exe.display()));
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(&p, text).map_err(|e| t!("error-write", path = p.display().to_string(), error = e.to_string()))
}
