//! The Notification portal's notifications, sent on as the desktop's own: each becomes a
//! `Notify` call to `org.freedesktop.Notifications` (Rivet Shell's cards, or whichever service
//! has the name), and a click on one comes back as the portal's `ActionInvoked`. Kept apart
//! from the bus so the translation can be checked.

use std::collections::HashMap;
use std::path::PathBuf;

use zbus::zvariant::{OwnedValue, Value};

use super::{Dict, get};

/// What the app asked for when one of a notification's actions is pressed: the action's name
/// and its target, if it gave one.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub name: String,
    pub target: Option<OwnedValueEq>,
}

/// An action's target, compared by its value (OwnedValue can hold a file descriptor, which
/// has no equality of its own).
#[derive(Debug)]
pub struct OwnedValueEq(pub OwnedValue);

impl Clone for OwnedValueEq {
    fn clone(&self) -> Self {
        OwnedValueEq(self.0.try_clone().unwrap_or_else(|_| OwnedValue::from(0u8)))
    }
}

impl PartialEq for OwnedValueEq {
    fn eq(&self, other: &Self) -> bool {
        format!("{:?}", self.0) == format!("{:?}", other.0)
    }
}

/// One notification, as the desktop's service is sent it.
#[derive(Debug, Default)]
pub struct Out {
    pub summary: String,
    pub body: String,
    pub icon: String,
    /// Key and label, in turn, as `Notify` takes them.
    pub actions: Vec<String>,
    pub hints: HashMap<String, OwnedValue>,
    /// -1: the service's own time; 0: until closed.
    pub expire: i32,
    /// What each action key stands for.
    pub keys: HashMap<String, Action>,
}

/// The button keys sent on: `portal-0`, `portal-1`… The card's own click is `default`.
fn button_key(i: usize) -> String {
    format!("portal-{i}")
}

/// The notification in `n`, from `app_id`, as the desktop's service is sent it. `icon_file`
/// keeps an icon sent as bytes or a file descriptor, and gives the path to show it from.
pub fn translate(app_id: &str, n: &Dict, mut icon_file: impl FnMut(&OwnedValue) -> Option<PathBuf>) -> Out {
    let mut out = Out { summary: get::<String>(n, "title").unwrap_or_default(), expire: -1, ..Default::default() };
    // Markup is the few tags the desktop's service reads too; it shows the rest as text.
    out.body = get::<String>(n, "markup-body").or_else(|| get::<String>(n, "body").map(|b| escape(&b))).unwrap_or_default();
    out.icon = n.get("icon").and_then(|v| icon(v, &mut icon_file)).unwrap_or_default();
    if let Some(default) = get::<String>(n, "default-action") {
        out.actions.extend(["default".to_string(), String::new()]);
        out.keys.insert("default".into(), Action { name: default, target: n.get("default-action-target").and_then(|t| t.try_clone().ok()).map(OwnedValueEq) });
    }
    let buttons: Vec<HashMap<String, OwnedValue>> = get(n, "buttons").unwrap_or_default();
    for (i, b) in buttons.iter().take(8).enumerate() {
        let (Some(label), Some(action)) = (get::<String>(b, "label"), get::<String>(b, "action")) else { continue };
        let key = button_key(i);
        out.actions.extend([key.clone(), label]);
        out.keys.insert(key, Action { name: action, target: b.get("target").and_then(|t| t.try_clone().ok()).map(OwnedValueEq) });
    }
    let urgency: u8 = match get::<String>(n, "priority").as_deref() {
        Some("low") => 0,
        Some("urgent") => 2,
        _ => 1,
    };
    out.hints.insert("urgency".into(), OwnedValue::from(urgency));
    if !app_id.is_empty() {
        out.hints.insert("desktop-entry".into(), owned(app_id));
    }
    if let Some(c) = get::<String>(n, "category") {
        out.hints.insert("category".into(), owned(&c));
    }
    let display: Vec<String> = get(n, "display-hint").unwrap_or_default();
    if display.iter().any(|d| d == "transient") {
        out.hints.insert("transient".into(), OwnedValue::from(true));
    }
    if display.iter().any(|d| d == "persistent") {
        out.expire = 0;
        out.hints.insert("resident".into(), OwnedValue::from(true));
    }
    match n.get("sound").and_then(|s| String::try_from(s.try_clone().ok()?).ok()).as_deref() {
        Some("silent") => {
            out.hints.insert("suppress-sound".into(), OwnedValue::from(true));
        }
        Some("default") => {
            out.hints.insert("sound-name".into(), owned("message-new-instant"));
        }
        _ => {}
    }
    out
}

fn owned(s: &str) -> OwnedValue {
    super::owned(Value::from(s))
}

/// Text as the notification spec's markup, so a `<` in plain text shows as itself.
fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// The icon to show: a themed name, or a file kept by `icon_file` for one sent as bytes or a
/// file descriptor.
fn icon(v: &OwnedValue, icon_file: &mut impl FnMut(&OwnedValue) -> Option<PathBuf>) -> Option<String> {
    fn inner<'a>(v: &'a Value<'a>) -> &'a Value<'a> {
        match v {
            Value::Value(b) => inner(b),
            other => other,
        }
    }
    let Value::Structure(s) = inner(v) else { return None };
    let [kind, data] = s.fields() else { return None };
    match inner(kind) {
        Value::Str(k) if k.as_str() == "themed" => match inner(data) {
            Value::Array(names) => names.iter().find_map(|n| if let Value::Str(s) = n { Some(s.to_string()) } else { None }),
            _ => None,
        },
        Value::Str(k) if k.as_str() == "file" => match inner(data) {
            Value::Str(s) => Some(s.as_str().strip_prefix("file://").unwrap_or(s.as_str()).to_string()),
            _ => None,
        },
        Value::Str(k) if k.as_str() == "bytes" || k.as_str() == "file-descriptor" => {
            let data = OwnedValue::try_from(inner(data).try_clone().ok()?).ok()?;
            icon_file(&data).map(|p| p.display().to_string())
        }
        _ => None,
    }
}

/// What the portal tells the app when `key` was pressed: the action's name, and its target
/// (when it has one) and the platform data, as the portal's `parameter`.
pub fn invoked(keys: &HashMap<String, Action>, key: &str) -> Option<(String, Vec<OwnedValue>)> {
    let a = keys.get(key)?;
    let mut parameter = Vec::new();
    if let Some(t) = &a.target {
        parameter.push(t.0.try_clone().ok()?);
    }
    parameter.push(super::owned(Value::from(HashMap::<String, Value>::new())));
    Some((a.name.clone(), parameter))
}

/// The options this backend reads: no categories or button purposes of its own (they go on
/// to the desktop's service as they are).
pub fn supported() -> Dict {
    let mut d = Dict::new();
    d.insert("category".into(), super::owned(Value::from(Vec::<String>::new())));
    d.insert("button-purpose".into(), super::owned(Value::from(Vec::<String>::new())));
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dict(pairs: Vec<(&str, Value)>) -> Dict {
        pairs.into_iter().map(|(k, v)| (k.to_string(), super::super::owned(v))).collect()
    }

    #[test]
    fn a_notification_becomes_the_desktops() {
        let button = |label: &'static str, action: &'static str| HashMap::from([("label".to_string(), Value::from(label)), ("action".to_string(), Value::from(action))]);
        let n = dict(vec![
            ("title", Value::from("New message")),
            ("body", Value::from("Lunch <today>?")),
            ("icon", Value::from(("themed", Value::from(vec!["mail-unread", "mail"])))),
            ("priority", Value::from("urgent")),
            ("default-action", Value::from("app.open")),
            ("default-action-target", Value::from("chat-7")),
            ("buttons", Value::from(vec![button("Reply", "app.reply"), button("Mark Read", "app.read")])),
            ("display-hint", Value::from(vec!["persistent"])),
            ("category", Value::from("im.received")),
            ("sound", Value::from("silent")),
        ]);
        let out = translate("org.example.Chat", &n, |_| None);
        assert_eq!((out.summary.as_str(), out.body.as_str(), out.icon.as_str(), out.expire), ("New message", "Lunch &lt;today&gt;?", "mail-unread", 0));
        assert_eq!(out.actions, ["default", "", "portal-0", "Reply", "portal-1", "Mark Read"]);
        assert_eq!(get::<u8>(&out.hints, "urgency"), Some(2));
        assert_eq!(get::<String>(&out.hints, "desktop-entry").as_deref(), Some("org.example.Chat"));
        assert_eq!(get::<String>(&out.hints, "category").as_deref(), Some("im.received"));
        assert_eq!(get::<bool>(&out.hints, "suppress-sound"), Some(true));
        let (name, parameter) = invoked(&out.keys, "default").unwrap();
        assert_eq!((name.as_str(), parameter.len()), ("app.open", 2));
        assert_eq!(String::try_from(parameter[0].try_clone().unwrap()).unwrap(), "chat-7");
        let (name, parameter) = invoked(&out.keys, "portal-1").unwrap();
        assert_eq!((name.as_str(), parameter.len()), ("app.read", 1));
        assert!(invoked(&out.keys, "portal-9").is_none());
    }

    #[test]
    fn markup_goes_on_as_it_is_and_icons_as_files() {
        let n = dict(vec![("markup-body", Value::from("<b>Done</b>")), ("icon", Value::from(("bytes", Value::from(vec![1u8, 2]))))]);
        let out = translate("", &n, |_| Some(PathBuf::from("/run/user/1000/icon.png")));
        assert_eq!((out.body.as_str(), out.icon.as_str(), out.expire), ("<b>Done</b>", "/run/user/1000/icon.png", -1));
        assert!(out.actions.is_empty());
        assert!(!out.hints.contains_key("desktop-entry"));
    }
}
