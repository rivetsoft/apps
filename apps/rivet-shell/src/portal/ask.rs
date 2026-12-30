//! What the portal asks its windows, and what it makes of their answers: each question is one
//! line of JSON with a `kind`, and each answer one line with `answer` ("yes" or "no") and
//! what was chosen. Kept apart from the bus and the window so both sides can be checked.

use serde_json::{Value as Json, json};
use zbus::zvariant::{OwnedValue, Value};

/// One of an Access question's extra choices: id, label, options as (id, label), and the
/// initial value. No options is a check box, "true" or "false".
pub type AccessChoice = (String, String, Vec<(String, String)>, String);

/// The most choices and options taken from an app, so a question stays a size a window can show.
const MOST: usize = 64;

fn clip(s: &str, most: usize) -> String {
    s.chars().take(most).collect()
}

/// May this app do something? `choices` are the extra questions the app adds.
#[allow(clippy::too_many_arguments)]
pub fn access(app: &str, title: &str, subtitle: &str, body: &str, grant: Option<String>, deny: Option<String>, icon: Option<String>, choices: &[AccessChoice]) -> Json {
    let choices: Vec<Json> = choices.iter().take(MOST).map(|(id, label, options, initial)| json!({ "id": id, "label": clip(label, 200), "options": options.iter().take(MOST).map(|(i, l)| json!([i, clip(l, 200)])).collect::<Vec<_>>(), "initial": initial })).collect();
    json!({
        "kind": "access",
        "app": app,
        "title": clip(title, 200),
        "line": clip(subtitle, 400),
        "body": clip(body, 2000),
        "grant": grant.map(|g| clip(&g.replace('_', ""), 40)),
        "deny": deny.map(|d| clip(&d.replace('_', ""), 40)),
        "icon": icon,
        "choices": choices,
    })
}

/// What each of the app's choices was set to, in the portal's terms: every choice the app
/// asked, with the window's answer where it gave a valid one and the initial value otherwise.
pub fn chosen(answer: &Json, asked: &[AccessChoice]) -> Vec<(String, String)> {
    let given = answer.get("choices").and_then(Json::as_object);
    asked
        .iter()
        .take(MOST)
        .map(|(id, _, options, initial)| {
            let said = given.and_then(|g| g.get(id)).and_then(Json::as_str).map(str::to_string);
            let valid = |v: &String| if options.is_empty() { v == "true" || v == "false" } else { options.iter().any(|(o, _)| o == v) };
            (id.clone(), said.filter(valid).unwrap_or_else(|| initial.clone()))
        })
        .collect()
}

/// Which app opens this? `choices` are desktop ids without ".desktop".
pub fn apps(app: &str, choices: &[String], last: Option<String>, content_type: Option<String>, uri: Option<String>, filename: Option<String>) -> Json {
    json!({
        "kind": "apps",
        "app": app,
        "choices": choices.iter().take(MOST * 4).collect::<Vec<_>>(),
        "last": last,
        "type": content_type,
        "uri": uri,
        "file": filename.map(|f| clip(&f, 200)),
    })
}

/// The person, as the Account portal tells an app.
#[derive(Clone, Debug, PartialEq)]
pub struct Me {
    pub id: String,
    pub name: String,
    /// The picture's file, when there is one.
    pub picture: Option<std::path::PathBuf>,
}

impl Me {
    pub fn now() -> Me {
        Me { id: std::env::var("USER").unwrap_or_default(), name: crate::sys::user_name(), picture: crate::user::face() }
    }

    /// The portal's results: `id`, `name` and `image`, a file:// URI ("" only when not even a
    /// stand-in picture could be made). xdg-desktop-portal needs all three, fails the request
    /// without `image`, and drops an `image` that isn't a file for a sandboxed app.
    pub fn results(&self) -> Vec<(&'static str, String)> {
        vec![("id", self.id.clone()), ("name", self.name.clone()), ("image", self.picture.as_deref().map(file_uri).unwrap_or_default())]
    }
}

pub fn file_uri(path: &std::path::Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut uri = String::from("file://");
    for &b in path.as_os_str().as_bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            uri.push(b as char);
        } else {
            uri.push_str(&format!("%{b:02X}"));
        }
    }
    uri
}

/// May this app have your name and picture?
pub fn account(app: &str, reason: Option<String>, me: &Me) -> Json {
    json!({
        "kind": "account",
        "app": app,
        "reason": reason.map(|r| clip(&r, 400)),
        "id": me.id,
        "name": me.name,
    })
}

/// Add this launcher to your apps? `picture` is its icon's bytes (PNG, JPEG or SVG).
pub fn launcher(app: &str, name: &str, picture: Option<&[u8]>, kind: u32, target: Option<String>, editable: bool) -> Json {
    use base64::Engine as _;
    json!({
        "kind": "launcher",
        "app": app,
        "name": clip(name, 200),
        "picture": picture.map(|b| base64::engine::general_purpose::STANDARD.encode(b)),
        "web": kind == 2,
        "target": target.map(|t| clip(&t, 400)),
        "editable": editable,
    })
}

/// Print this: the queues to choose from, and the job as it stands.
pub fn print(app: &str, title: &str, printers: &[crate::printers::Printer], job: &super::print::Job) -> Json {
    json!({
        "kind": "print",
        "app": app,
        "title": clip(title, 200),
        "printers": printers.iter().take(MOST).map(|p| json!({ "name": p.name, "title": p.title() })).collect::<Vec<_>>(),
        "job": job.to_json(),
    })
}

/// An icon as the portal sends one (a serialized GIcon): `("bytes", <ay>)`. Other kinds of
/// icon (a themed name, a file) aren't what DynamicLauncher sends, and give None.
pub fn icon_bytes(v: &OwnedValue) -> Option<Vec<u8>> {
    fn inner<'a>(v: &'a Value<'a>) -> &'a Value<'a> {
        match v {
            Value::Value(b) => inner(b),
            other => other,
        }
    }
    let Value::Structure(s) = inner(v) else { return None };
    let [kind, data] = s.fields() else { return None };
    if !matches!(inner(kind), Value::Str(k) if k.as_str() == "bytes") {
        return None;
    }
    match inner(data) {
        Value::Array(a) => a.iter().map(|b| if let Value::U8(b) = b { Some(*b) } else { None }).collect(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(id: &str, options: &[&str], initial: &str) -> AccessChoice {
        (id.into(), id.into(), options.iter().map(|o| (o.to_string(), o.to_uppercase())).collect(), initial.into())
    }

    #[test]
    fn choices_come_back_valid_or_as_they_started() {
        let asked = [choice("remember", &[], "true"), choice("size", &["small", "big"], "small"), choice("quality", &["low", "high"], "low")];
        let answer = json!({ "answer": "yes", "choices": { "remember": "false", "size": "huge", "quality": "high" } });
        assert_eq!(chosen(&answer, &asked), vec![("remember".into(), "false".into()), ("size".into(), "small".into()), ("quality".into(), "high".into())]);
        assert_eq!(chosen(&json!({}), &asked[..1]), vec![("remember".to_string(), "true".to_string())]);
    }

    #[test]
    fn labels_lose_their_mnemonics_and_long_words_are_cut() {
        let q = access("org.example.App", &"t".repeat(500), "", "", Some("_Allow".into()), None, None, &[]);
        assert_eq!(q["grant"], "Allow");
        assert_eq!(q["title"].as_str().unwrap().len(), 200);
        assert!(q["deny"].is_null());
    }

    #[test]
    fn an_icon_is_read_from_its_bytes() {
        let icon = OwnedValue::try_from(Value::from(("bytes", Value::from(vec![1u8, 2, 3])))).unwrap();
        assert_eq!(icon_bytes(&icon), Some(vec![1, 2, 3]));
        let themed = OwnedValue::try_from(Value::from(("themed", Value::from(vec!["x"])))).unwrap();
        assert_eq!(icon_bytes(&themed), None);
    }

    #[test]
    fn the_account_gives_a_picture_only_when_there_is_one() {
        let me = Me { id: "sam".into(), name: "Sam Example".into(), picture: Some("/home/sam/.face".into()) };
        assert_eq!(me.results(), vec![("id", "sam".into()), ("name", "Sam Example".into()), ("image", "file:///home/sam/.face".into())]);
        assert_eq!(Me { picture: None, ..me }.results()[2], ("image", String::new()));
        assert_eq!(file_uri(std::path::Path::new("/a b/ü")), "file:///a%20b/%C3%BC");
    }
}
