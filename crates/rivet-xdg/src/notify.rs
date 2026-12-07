//! A notification through the desktop's notification service (org.freedesktop.Notifications),
//! for a program with no window to say something in. Whatever shows notifications shows it:
//! Rivet Shell, or another desktop's. Behind the `portal` feature, which brings the D-Bus code.

use std::collections::HashMap;

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::Value;

/// Show a notification. `icon` is an icon's name or a picture's path; `ms` how long it stays
/// (-1 for the desktop's usual time). `transient` ones aren't kept in the notification list.
pub fn notify(app: &str, icon: &str, summary: &str, body: &str, ms: i32, transient: bool) -> Result<u32, String> {
    let conn = Connection::session().map_err(|e| format!("no session bus ({e})"))?;
    let n = Proxy::new(&conn, "org.freedesktop.Notifications", "/org/freedesktop/Notifications", "org.freedesktop.Notifications").map_err(|e| e.to_string())?;
    let mut hints: HashMap<&str, Value> = HashMap::new();
    if transient {
        hints.insert("transient", Value::from(true));
    }
    n.call("Notify", &(app, 0u32, icon, summary, body, Vec::<&str>::new(), hints, ms)).map_err(|e| format!("nothing shows notifications ({e})"))
}

/// Show a notification whose click opens something, and wait to hear what became of it: true
/// when it was clicked, false when it closed or the service offers no clicks. It waits as long
/// as the notification is shown, so call it on a thread of its own.
pub fn notify_and_wait(app: &str, icon: &str, summary: &str, body: &str) -> Result<bool, String> {
    let conn = Connection::session().map_err(|e| format!("no session bus ({e})"))?;
    let n = Proxy::new(&conn, "org.freedesktop.Notifications", "/org/freedesktop/Notifications", "org.freedesktop.Notifications").map_err(|e| e.to_string())?;
    // Listening starts before the notification shows, so a quick click isn't missed.
    let signals = n.receive_all_signals().map_err(|e| e.to_string())?;
    let hints: HashMap<&str, Value> = HashMap::new();
    let id: u32 = n.call("Notify", &(app, 0u32, icon, summary, body, vec!["default", "Open"], hints, -1i32)).map_err(|e| format!("nothing shows notifications ({e})"))?;
    for msg in signals {
        let header = msg.header();
        let (member, body) = (header.member().map(|m| m.as_str()).unwrap_or_default(), msg.body());
        if member == "ActionInvoked"
            && let Ok((of, key)) = body.deserialize::<(u32, String)>()
            && of == id
        {
            return Ok(key == "default");
        }
        if member == "NotificationClosed" && body.deserialize::<(u32, u32)>().is_ok_and(|(of, _)| of == id) {
            return Ok(false);
        }
    }
    Ok(false)
}

/// Show a notification with buttons and wait for one. `actions` are `(key, label)` pairs.
/// Returns the key that was chosen, or None when it closed. Call it on a thread of its own.
pub fn ask(app: &str, icon: &str, summary: &str, body: &str, actions: &[(&str, &str)]) -> Result<Option<String>, String> {
    let conn = Connection::session().map_err(|e| format!("no session bus ({e})"))?;
    let n = Proxy::new(&conn, "org.freedesktop.Notifications", "/org/freedesktop/Notifications", "org.freedesktop.Notifications").map_err(|e| e.to_string())?;
    let signals = n.receive_all_signals().map_err(|e| e.to_string())?;
    let flat: Vec<&str> = actions.iter().flat_map(|(k, label)| [*k, *label]).collect();
    let hints: HashMap<&str, Value> = HashMap::new();
    let id: u32 = n.call("Notify", &(app, 0u32, icon, summary, body, flat, hints, -1i32)).map_err(|e| format!("nothing shows notifications ({e})"))?;
    for msg in signals {
        let header = msg.header();
        let (member, body) = (header.member().map(|m| m.as_str()).unwrap_or_default(), msg.body());
        if member == "ActionInvoked"
            && let Ok((of, key)) = body.deserialize::<(u32, String)>()
            && of == id
        {
            return Ok(Some(key));
        }
        if member == "NotificationClosed" && body.deserialize::<(u32, u32)>().is_ok_and(|(of, _)| of == id) {
            return Ok(None);
        }
    }
    Ok(None)
}
