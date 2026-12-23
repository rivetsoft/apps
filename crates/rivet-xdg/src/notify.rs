//! A notification through the desktop's notification service (org.freedesktop.Notifications),
//! for a program with no window to say something in. Whatever shows notifications shows it:
//! Rivet Shell, or another desktop's. Behind the `portal` feature, which brings the D-Bus code.
//!
//! `Note` says everything a notification can carry; `notify`, `notify_and_wait` and `ask` are
//! the short ways to send the usual ones.

use std::collections::HashMap;

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::Value;

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

/// One notification, built up and then sent.
///
/// ```ignore
/// let id = Note::new("Rivet Manager", "2 updates for the Rivet apps").icon("rivet-manager").body("Rivet Files, Rivet Notes").desktop_entry("rivet-manager").action("default", "Open").replaces(last).send()?;
/// ```
#[derive(Clone, Debug, Default)]
pub struct Note<'a> {
    app: &'a str,
    icon: &'a str,
    summary: &'a str,
    body: &'a str,
    ms: i32,
    transient: bool,
    replaces: u32,
    desktop_entry: Option<&'a str>,
    actions: Vec<(&'a str, &'a str)>,
}

impl<'a> Note<'a> {
    /// A notification from `app` ("Rivet Mail") saying `summary`, shown for the desktop's usual
    /// time.
    pub fn new(app: &'a str, summary: &'a str) -> Self {
        Self { app, summary, ms: -1, ..Self::default() }
    }

    /// An icon's name, or a picture's path.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    pub fn body(mut self, body: &'a str) -> Self {
        self.body = body;
        self
    }

    /// How long it stays, in milliseconds (-1 for the desktop's usual time, 0 until closed).
    pub fn ms(mut self, ms: i32) -> Self {
        self.ms = ms;
        self
    }

    /// Not kept in the notification list once it's gone.
    pub fn transient(mut self, on: bool) -> Self {
        self.transient = on;
        self
    }

    /// Take the place of an earlier notification (the id its `send` returned) instead of
    /// adding another. 0 replaces nothing.
    pub fn replaces(mut self, id: u32) -> Self {
        self.replaces = id;
        self
    }

    /// The app's `.desktop` file name without `.desktop` ("rivet-manager"), so the desktop can
    /// group the app's notifications and show its icon.
    pub fn desktop_entry(mut self, name: &'a str) -> Self {
        self.desktop_entry = Some(name);
        self
    }

    /// A button: `key` is what comes back when it's chosen, `label` what it says. The key
    /// `"default"` is a click on the notification itself.
    pub fn action(mut self, key: &'a str, label: &'a str) -> Self {
        self.actions.push((key, label));
        self
    }

    fn hints(&self) -> HashMap<&'static str, Value<'a>> {
        let mut hints = HashMap::new();
        if self.transient {
            hints.insert("transient", Value::from(true));
        }
        if let Some(e) = self.desktop_entry {
            hints.insert("desktop-entry", Value::from(e));
        }
        hints
    }

    fn flat_actions(&self) -> Vec<&'a str> {
        self.actions.iter().flat_map(|(k, label)| [*k, *label]).collect()
    }

    fn call(&self, n: &Proxy) -> Result<u32, String> {
        n.call("Notify", &(self.app, self.replaces, self.icon, self.summary, self.body, self.flat_actions(), self.hints(), self.ms)).map_err(|e| format!("nothing shows notifications ({e})"))
    }

    /// Show it, on a session bus connection of its own. Returns its id, for `replaces` and
    /// `close`.
    pub fn send(&self) -> Result<u32, String> {
        let conn = session()?;
        self.send_on(&conn)
    }

    /// Show it on a connection the program already holds, so the service's signals about it
    /// (`ActionInvoked`, `NotificationClosed`) arrive where the program listens.
    pub fn send_on(&self, conn: &Connection) -> Result<u32, String> {
        self.call(&proxy(conn)?)
    }

    /// Show it and wait for what became of it: the key of the action chosen, or None when it
    /// closed. It waits as long as the notification is shown, so call it on a thread of its own.
    pub fn send_and_wait(&self) -> Result<Option<String>, String> {
        let conn = session()?;
        let n = proxy(&conn)?;
        // Listening starts before the notification shows, so a quick click isn't missed.
        let signals = n.receive_all_signals().map_err(|e| e.to_string())?;
        let id = self.call(&n)?;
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
}

/// Take a notification away (the id its `send` returned).
pub fn close(id: u32) -> Result<(), String> {
    let conn = session()?;
    proxy(&conn)?.call::<_, _, ()>("CloseNotification", &(id,)).map_err(|e| e.to_string())
}

fn session() -> Result<Connection, String> {
    Connection::session().map_err(|e| format!("no session bus ({e})"))
}

fn proxy(conn: &Connection) -> Result<Proxy<'static>, String> {
    Proxy::new(conn, NAME, PATH, NAME).map_err(|e| e.to_string())
}

/// Show a notification. `icon` is an icon's name or a picture's path; `ms` how long it stays
/// (-1 for the desktop's usual time). `transient` ones aren't kept in the notification list.
pub fn notify(app: &str, icon: &str, summary: &str, body: &str, ms: i32, transient: bool) -> Result<u32, String> {
    Note::new(app, summary).icon(icon).body(body).ms(ms).transient(transient).send()
}

/// Show a notification whose click opens something, and wait to hear what became of it: true
/// when it was clicked, false when it closed or the service offers no clicks. It waits as long
/// as the notification is shown, so call it on a thread of its own.
pub fn notify_and_wait(app: &str, icon: &str, summary: &str, body: &str) -> Result<bool, String> {
    Note::new(app, summary).icon(icon).body(body).action("default", rivet_i18n::t!("notify-open")).send_and_wait().map(|k| k.as_deref() == Some("default"))
}

/// Show a notification with buttons and wait for one. `actions` are `(key, label)` pairs.
/// Returns the key that was chosen, or None when it closed. Call it on a thread of its own.
pub fn ask(app: &str, icon: &str, summary: &str, body: &str, actions: &[(&str, &str)]) -> Result<Option<String>, String> {
    let mut note = Note::new(app, summary).icon(icon).body(body);
    for (k, label) in actions {
        note = note.action(k, label);
    }
    note.send_and_wait()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_carries_what_it_was_given() {
        let n = Note::new("Rivet Manager", "2 updates").icon("rivet-manager").body("Files, Notes").replaces(7).desktop_entry("rivet-manager").action("default", "Open").action("later", "Later").transient(true);
        assert_eq!((n.app, n.summary, n.icon, n.body, n.replaces, n.ms), ("Rivet Manager", "2 updates", "rivet-manager", "Files, Notes", 7, -1));
        assert_eq!(n.flat_actions(), ["default", "Open", "later", "Later"]);
        let hints = n.hints();
        assert_eq!(hints.get("desktop-entry"), Some(&Value::from("rivet-manager")));
        assert_eq!(hints.get("transient"), Some(&Value::from(true)));
    }

    #[test]
    fn a_plain_note_has_no_extras() {
        let n = Note::new("Rivet Mail", "New mail");
        assert_eq!((n.replaces, n.ms, n.transient), (0, -1, false));
        assert!(n.hints().is_empty() && n.flat_actions().is_empty());
    }
}
