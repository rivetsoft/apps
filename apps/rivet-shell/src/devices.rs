//! Which kinds of pointing device are plugged in, from what udev recorded about each.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plugged {
    pub touchpad: bool,
    pub touchscreen: bool,
    pub tablet: bool,
}

/// Take one device's udev record in.
fn take(into: &mut Plugged, record: &str) {
    for line in record.lines() {
        match line {
            "E:ID_INPUT_TOUCHPAD=1" => into.touchpad = true,
            "E:ID_INPUT_TOUCHSCREEN=1" => into.touchscreen = true,
            // A tablet's pad is one too; a touchpad says TABLET on some and is not.
            "E:ID_INPUT_TABLET=1" if !record.lines().any(|l| l == "E:ID_INPUT_TOUCHPAD=1") => into.tablet = true,
            _ => {}
        }
    }
}

pub fn plugged() -> Plugged {
    let mut out = Plugged::default();
    let Ok(events) = std::fs::read_dir("/sys/class/input") else { return out };
    for e in events.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("event")) {
        let Ok(number) = std::fs::read_to_string(e.path().join("dev")) else { continue };
        if let Ok(record) = std::fs::read_to_string(format!("/run/udev/data/c{}", number.trim())) {
            take(&mut out, &record);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn devices_are_told_apart() {
        let mut p = Plugged::default();
        take(&mut p, "E:ID_INPUT=1\nE:ID_INPUT_MOUSE=1\n");
        assert_eq!(p, Plugged::default());
        take(&mut p, "E:ID_INPUT=1\nE:ID_INPUT_TOUCHPAD=1\nE:ID_INPUT_TABLET=1\n");
        assert_eq!(p, Plugged { touchpad: true, ..Plugged::default() });
        take(&mut p, "E:ID_INPUT_TABLET=1\n");
        take(&mut p, "E:ID_INPUT_TOUCHSCREEN=1\n");
        assert_eq!(p, Plugged { touchpad: true, touchscreen: true, tablet: true });
    }
}
