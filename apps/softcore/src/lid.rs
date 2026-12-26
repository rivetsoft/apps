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

/// Where the pointer goes when a display has gone, given the displays left (x, y, width,
/// height): the middle of the one nearest to it. None when it is still on one of them, or
/// when none is left, and it stays where it is.
pub fn pointer_after(pos: (f64, f64), displays: &[(i32, i32, i32, i32)]) -> Option<(f64, f64)> {
    let away = |&(x, y, w, h): &(i32, i32, i32, i32)| {
        let dx = (x as f64 - pos.0).max(pos.0 - (x + w) as f64).max(0.0);
        let dy = (y as f64 - pos.1).max(pos.1 - (y + h) as f64).max(0.0);
        dx * dx + dy * dy
    };
    let on = |&(x, y, w, h): &(i32, i32, i32, i32)| pos.0 >= x as f64 && pos.0 < (x + w) as f64 && pos.1 >= y as f64 && pos.1 < (y + h) as f64;
    if displays.iter().any(on) {
        return None;
    }
    displays.iter().min_by(|a, b| away(a).total_cmp(&away(b))).map(|&(x, y, w, h)| (x as f64 + w as f64 / 2.0, y as f64 + h as f64 / 2.0))
}

/// Where a display goes as it is added, given the displays in use (x, y, width, height):
/// where its `position=` line puts it; else where it was when it went, while nothing in use
/// covers any of that; else to the right of them all, level with the top (0, 0 for the first).
pub fn place(rule: Option<(i32, i32)>, last: Option<(i32, i32)>, size: (i32, i32), others: &[(i32, i32, i32, i32)]) -> (i32, i32) {
    let free = |(x, y): (i32, i32)| others.iter().all(|&(ox, oy, ow, oh)| x >= ox + ow || ox >= x + size.0 || y >= oy + oh || oy >= y + size.1);
    rule.or(last.filter(|&p| free(p))).unwrap_or((others.iter().map(|&(x, _, w, _)| x + w).max().unwrap_or(0), 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_display_comes_back_where_it_was_when_that_is_free() {
        let right = (1280, 0, 1024, 768);
        assert_eq!(place(None, Some((0, 0)), (1280, 800), &[right]), (0, 0));
        // Its corner touching another display's edge is still free.
        assert_eq!(place(None, Some((256, 768)), (1024, 768), &[(0, 0, 1280, 768)]), (256, 768));
    }

    #[test]
    fn a_display_whose_place_is_taken_goes_right_of_the_others() {
        let there = (0, 0, 1920, 1080);
        assert_eq!(place(None, Some((0, 0)), (1280, 800), &[there]), (1920, 0));
        // Overlapping by a little is taken too.
        assert_eq!(place(None, Some((1900, 500)), (1280, 800), &[there, (3000, 0, 800, 600)]), (3800, 0));
    }

    #[test]
    fn a_position_in_the_settings_wins_and_the_first_display_starts_at_zero() {
        assert_eq!(place(Some((-1280, 200)), Some((0, 0)), (1280, 800), &[(0, 0, 1920, 1080)]), (-1280, 200));
        assert_eq!(place(None, None, (1280, 800), &[]), (0, 0));
        assert_eq!(place(None, None, (1280, 800), &[(0, 0, 1920, 1080)]), (1920, 0));
    }

    #[test]
    fn the_pointer_moves_to_the_middle_of_the_nearest_display_left() {
        let left = (0, 0, 1280, 800);
        let below = (0, 800, 1280, 1024);
        // It was on a display on the right, level with the first.
        assert_eq!(pointer_after((1500.0, 300.0), &[left, below]), Some((640.0, 400.0)));
        // Down and to the right, nearer the one below.
        assert_eq!(pointer_after((1500.0, 1500.0), &[left, below]), Some((640.0, 1312.0)));
        // At the right edge of the first, which isn't on it.
        assert_eq!(pointer_after((1280.0, 10.0), &[left]), Some((640.0, 400.0)));
    }

    #[test]
    fn the_pointer_stays_on_a_display_still_there_or_with_none_left() {
        assert_eq!(pointer_after((10.0, 10.0), &[(0, 0, 1280, 800)]), None);
        assert_eq!(pointer_after((-100.0, 900.0), &[(-1920, 0, 1920, 1080)]), None);
        assert_eq!(pointer_after((1500.0, 300.0), &[]), None);
    }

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
