//! The words, colors and view names Rivet Calendar and Burrow Bubble's web Calendar share.
//! The web page asks the server for this, so it doesn't keep a second copy.

/// Calendar colors, in the order a new calendar takes the next one.
pub const COLORS: [[u8; 3]; 8] = [[0xe0, 0x57, 0x3f], [0x72, 0x87, 0xfd], [0x40, 0xa0, 0x2b], [0xdf, 0x8e, 0x1d], [0x88, 0x39, 0xef], [0x17, 0x92, 0x99], [0xea, 0x76, 0xcb], [0x7c, 0x7f, 0x93]];

/// How tall an hour is in the day and week views, in pixels.
pub const HOUR: u32 = 48;

/// A view: its id, the menu label, and the shortcut key.
pub struct ViewFace {
    pub id: &'static str,
    pub label: &'static str,
    pub key: &'static str,
}

pub const VIEWS: [ViewFace; 4] = [ViewFace { id: "day", label: "Day", key: "D" }, ViewFace { id: "week", label: "Week", key: "W" }, ViewFace { id: "month", label: "Month", key: "M" }, ViewFace { id: "agenda", label: "Agenda", key: "A" }];

/// A repeat the editor offers: its id, the menu label, and the rule, when it makes one.
pub struct RepeatFace {
    pub id: &'static str,
    pub label: &'static str,
    pub rule: Option<&'static str>,
}

pub const REPEATS: [RepeatFace; 7] = [
    RepeatFace { id: "never", label: "Doesn't repeat", rule: None },
    RepeatFace { id: "daily", label: "Every day", rule: Some("FREQ=DAILY") },
    RepeatFace { id: "weekly", label: "Every week", rule: Some("FREQ=WEEKLY") },
    RepeatFace { id: "weekdays", label: "Every weekday", rule: Some("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR") },
    RepeatFace { id: "monthly", label: "Every month", rule: Some("FREQ=MONTHLY") },
    RepeatFace { id: "yearly", label: "Every year", rule: Some("FREQ=YEARLY") },
    RepeatFace { id: "custom", label: "Custom", rule: None },
];

/// The repeat id for a rule, or `custom` when it isn't one of the offered ones.
pub fn repeat_id(rule: Option<&str>) -> &'static str {
    let Some(rule) = rule.map(|r| r.trim().trim_start_matches("RRULE:").to_ascii_uppercase()) else { return "never" };
    REPEATS.iter().find(|r| r.rule == Some(rule.as_str())).map(|r| r.id).unwrap_or("custom")
}

/// The rule for a repeat id. `custom` keeps `kept`.
pub fn repeat_rule(id: &str, kept: Option<&str>) -> Option<String> {
    if id == "custom" {
        return kept.map(str::to_string).filter(|r| !r.is_empty());
    }
    REPEATS.iter().find(|r| r.id == id).and_then(|r| r.rule.map(str::to_string))
}

/// What the web Calendar asks for, so its labels are these and not a copy.
pub fn json() -> serde_json::Value {
    serde_json::json!({
        "colors": COLORS.iter().map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}")).collect::<Vec<_>>(),
        "hour": HOUR,
        "views": VIEWS.iter().map(|v| serde_json::json!({"id": v.id, "label": v.label, "key": v.key})).collect::<Vec<_>>(),
        "repeats": REPEATS.iter().map(|r| serde_json::json!({"id": r.id, "label": r.label})).collect::<Vec<_>>(),
        "new_event": "New Event",
        "today": "Today",
        "save": "Save",
        "delete": "Delete",
        "change": "Change",
        "this_event": "This Event",
        "all_events": "All Events",
        "all_repeats": "All Repeats",
        "keep": "Keep It",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offered_repeats_round_trip_and_a_stranger_stays_custom() {
        assert_eq!(repeat_id(Some("FREQ=WEEKLY")), "weekly");
        assert_eq!(repeat_rule("weekly", None).as_deref(), Some("FREQ=WEEKLY"));
        assert_eq!(repeat_id(Some("FREQ=WEEKLY;INTERVAL=2")), "custom");
        assert_eq!(repeat_rule("custom", Some("FREQ=WEEKLY;INTERVAL=2")).as_deref(), Some("FREQ=WEEKLY;INTERVAL=2"));
        assert_eq!(repeat_id(None), "never");
    }
}
