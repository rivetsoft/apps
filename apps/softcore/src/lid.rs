//! The laptop's lid, and which display is which. With the lid closed and another display
//! connected, the laptop's own panel is turned off like a display unplugged: its workspaces
//! move to another display and come back when the lid opens. With nothing else connected,
//! the panel is left alone (logind suspends, as it is set to).

/// A laptop's built-in panel, by its connector's name.
pub fn is_panel(name: &str) -> bool {
    ["eDP", "LVDS", "DSI"].iter().any(|p| name.starts_with(p))
}

/// Whether the display `name` is turned off for the lid: `on` is whether the setting allows
/// it, `others` the other displays connected and not turned off in the settings.
pub fn panel_off<'a>(name: &str, closed: bool, on: bool, mut others: impl Iterator<Item = &'a str>) -> bool {
    on && closed && is_panel(name) && others.any(|o| o != name && !is_panel(o))
}

/// What a display is, whichever connector it is on: its make, model and serial number, or
/// the connector's name when it doesn't say its serial number. Workspaces find their way
/// back to a display by this, so a dock that numbers its connectors anew each time still
/// gets them home.
pub fn identity(name: &str, make: &str, model: &str, serial: &str) -> String {
    let known = |s: &str| !s.trim().is_empty() && s != "Unknown";
    if known(serial) { format!("{} {} {}", make.trim(), model.trim(), serial.trim()) } else { name.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_goes_off_only_with_the_lid_closed_and_another_display_there() {
        assert!(is_panel("eDP-1") && is_panel("LVDS-1") && is_panel("DSI-1") && !is_panel("DP-3") && !is_panel("HDMI-A-1"));
        let docked = ["eDP-1", "DP-5", "DP-6"];
        assert!(panel_off("eDP-1", true, true, docked.into_iter()));
        assert!(!panel_off("eDP-1", false, true, docked.into_iter()));
        assert!(!panel_off("eDP-1", true, false, docked.into_iter()));
        // Alone, it stays on: suspending is logind's to do.
        assert!(!panel_off("eDP-1", true, true, ["eDP-1"].into_iter()));
        // Only the panel: an external display never goes off for the lid.
        assert!(!panel_off("DP-5", true, true, docked.into_iter()));
    }

    #[test]
    fn a_display_is_known_by_its_serial_number_else_its_connector() {
        assert_eq!(identity("DP-7", "Dell Inc.", "DELL U2720Q", "7XYZ123"), "Dell Inc. DELL U2720Q 7XYZ123");
        assert_eq!(identity("DP-9", "Dell Inc.", "DELL U2720Q", "7XYZ123"), "Dell Inc. DELL U2720Q 7XYZ123");
        assert_eq!(identity("eDP-1", "BOE", "0x0BCA", "Unknown"), "eDP-1");
        assert_eq!(identity("HDMI-A-1", "Unknown", "Unknown", ""), "HDMI-A-1");
    }
}
