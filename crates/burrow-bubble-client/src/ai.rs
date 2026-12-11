//! Which of the person's items AI can read, as the server keeps it: one switch per app (notes,
//! calendar, contacts, bookmarks) and one per item (a vault, a calendar, an address book, a
//! bookmark group). An item's own switch wins when it is set, else the app's, else off. The
//! server decides every read; apps show the switches, change them, and mark the folders of
//! synced items AI can't see (`rivet_xdg::ai`).

use crate::{Server, Wake};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// One app's switch: whether it is on, and whether the person set it (else it follows the
/// default).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Switch {
    pub on: bool,
    pub set: bool,
}

/// One item, as the server lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    /// The vault's name, the calendar's or address book's folder name, or the group's id.
    pub id: String,
    pub name: String,
    /// Whether AI can read it, after the app's switch and the default.
    pub ai: bool,
    /// Whether its own switch is set.
    pub set: bool,
    /// The Rivet memories vault: the person's Rivets always read it, AI agents never do.
    pub memories: bool,
}

/// The server's answer for every app.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Access {
    pub apps: BTreeMap<String, Switch>,
    pub items: BTreeMap<String, Vec<Item>>,
}

impl Access {
    pub fn read(v: &Value) -> Access {
        let apps = v["apps"].as_object().into_iter().flatten().map(|(k, s)| (k.clone(), Switch { on: s["on"].as_bool().unwrap_or(false), set: s["set"].as_bool().unwrap_or(false) })).collect();
        let items = v["items"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, list)| {
                let list = list
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|i| Some(Item { id: i["id"].as_str()?.into(), name: i["name"].as_str().unwrap_or_default().into(), ai: i["ai"].as_bool().unwrap_or(false), set: i["set"].as_bool().unwrap_or(false), memories: i["memories"].as_bool().unwrap_or(false) }))
                    .collect();
                (k.clone(), list)
            })
            .collect();
        Access { apps, items }
    }

    pub fn app(&self, app: &str) -> Switch {
        self.apps.get(app).copied().unwrap_or_default()
    }

    pub fn item(&self, app: &str, id: &str) -> Option<&Item> {
        self.items.get(app)?.iter().find(|i| i.id == id)
    }

    /// Whether the item's folder is kept from AI on this computer: None while the server
    /// doesn't list it. The memories vault is read by the person's Rivets, so it isn't.
    pub fn hidden(&self, app: &str, id: &str) -> Option<bool> {
        self.item(app, id).map(|i| !i.ai && !i.memories)
    }

    /// For screenshots: one app's switch and its items as (id, AI can read it, memories).
    pub fn sample(app: &str, on: bool, items: &[(&str, bool, bool)]) -> Access {
        let list = items.iter().map(|(id, ai, memories)| Item { id: id.to_string(), name: id.to_string(), ai: *ai, set: *ai != on, memories: *memories }).collect();
        Access { apps: BTreeMap::from([(app.to_string(), Switch { on, set: true })]), items: BTreeMap::from([(app.to_string(), list)]) }
    }
}

fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub fn get(server: &Server) -> Result<Access, String> {
    server.call("GET", "/api/v1/ai", None).map(|v| Access::read(&v))
}

/// Sets an app's switch, which clears every item's own switch in that app.
pub fn set_app(server: &Server, app: &str, on: bool) -> Result<Access, String> {
    server.call("PUT", &format!("/api/v1/ai/{}", enc(app)), Some(json!({ "on": on }))).map(|v| Access::read(&v))
}

/// Sets an item's own switch, or clears it (None) so it follows the app's.
pub fn set_item(server: &Server, app: &str, id: &str, on: Option<bool>) -> Result<Access, String> {
    server.call("PUT", &format!("/api/v1/ai/{}/{}", enc(app), enc(id)), Some(json!({ "on": on }))).map(|v| Access::read(&v))
}

#[derive(Default)]
struct State {
    access: Option<Access>,
    busy: bool,
    error: Option<String>,
    sample: bool,
}

/// What an app does with each new answer on the thread that heard it, such as marking the
/// folders AI can't see.
pub type Heard = Arc<dyn Fn(&Access) + Send + Sync>;

/// The server's answer as an app last heard it, shared by its window and its sync thread.
/// Changes run on a thread of their own, then `heard` runs and `wake` tells the window.
#[derive(Clone, Default)]
pub struct Shared {
    state: Arc<Mutex<State>>,
    wake: Option<Wake>,
    heard: Option<Heard>,
}

impl Shared {
    pub fn new(wake: Option<Wake>, heard: Option<Heard>) -> Shared {
        Shared { state: Arc::default(), wake, heard }
    }

    /// For screenshots: this answer, and changes that go nowhere.
    pub fn sample(access: Access) -> Shared {
        Shared { state: Arc::new(Mutex::new(State { access: Some(access), sample: true, ..State::default() })), wake: None, heard: None }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn access(&self) -> Option<Access> {
        self.lock().access.clone()
    }

    pub fn busy(&self) -> bool {
        self.lock().busy
    }

    pub fn error(&self) -> Option<String> {
        self.lock().error.clone()
    }

    /// Keeps the answer a sync pass heard, after `heard` has run on it.
    pub fn put(&self, access: Access) {
        if self.lock().sample {
            return;
        }
        if let Some(h) = &self.heard {
            h(&access);
        }
        let mut s = self.lock();
        if s.access.as_ref() != Some(&access) {
            s.access = Some(access);
            drop(s);
            self.tell();
        }
    }

    /// Asks the server again, on a thread.
    pub fn refresh(&self) {
        self.run(get);
    }

    /// Turns an app's switch on or off, on a thread.
    pub fn set_app(&self, app: &str, on: bool) {
        let app = app.to_string();
        self.run(move |s| set_app(s, &app, on));
    }

    /// Sets or clears an item's own switch, on a thread.
    pub fn set_item(&self, app: &str, id: &str, on: Option<bool>) {
        let (app, id) = (app.to_string(), id.to_string());
        self.run(move |s| set_item(s, &app, &id, on));
    }

    fn run(&self, call: impl FnOnce(&Server) -> Result<Access, String> + Send + 'static) {
        {
            let mut s = self.lock();
            if s.sample || s.busy {
                return;
            }
            s.busy = true;
        }
        let me = self.clone();
        std::thread::spawn(move || {
            let r = Server::saved().ok_or_else(|| "This computer isn't paired with a Burrow Bubble server any more. Pair it again.".to_string()).and_then(|s| call(&s));
            if let (Ok(a), Some(h)) = (&r, &me.heard) {
                h(a);
            }
            {
                let mut s = me.lock();
                s.busy = false;
                match r {
                    Ok(a) => (s.access, s.error) = (Some(a), None),
                    Err(e) => s.error = Some(e),
                }
            }
            me.tell();
        });
    }

    fn tell(&self) {
        if let Some(w) = &self.wake {
            w();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_is_read_with_each_item() {
        let v = json!({
            "apps": { "notes": { "on": false, "set": true }, "calendar": { "on": true, "set": false } },
            "items": {
                "notes": [
                    { "id": "Work", "name": "Work", "ai": true, "set": true, "memories": false },
                    { "id": "Journal", "name": "Journal", "ai": false, "set": false, "memories": false },
                    { "id": "Rivet memories", "name": "Rivet memories", "ai": false, "set": false, "memories": true }
                ],
                "bookmarks": [{ "id": "g1", "name": "Reading", "ai": true, "set": false }]
            }
        });
        let a = Access::read(&v);
        assert_eq!(a.app("notes"), Switch { on: false, set: true });
        assert_eq!(a.app("contacts"), Switch::default(), "an app the server leaves out is off");
        assert_eq!(a.hidden("notes", "Work"), Some(false));
        assert_eq!(a.hidden("notes", "Journal"), Some(true));
        assert_eq!(a.hidden("notes", "Rivet memories"), Some(false), "the memories vault is read by Rivets");
        assert_eq!(a.hidden("notes", "Recipes"), None, "an item the server doesn't list is left alone");
        assert_eq!(a.item("bookmarks", "g1").map(|i| i.name.as_str()), Some("Reading"));
    }

    #[test]
    fn an_id_is_one_part_of_the_address() {
        assert_eq!(enc("Trip planning/2027"), "Trip%20planning%2F2027");
    }
}
