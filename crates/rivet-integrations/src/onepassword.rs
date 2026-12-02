//! 1Password, through its `op` command (2.18 or later) and a service account: a token scoped to
//! the vaults the person chose when they made it. There's no official Rust SDK, so this runs
//! `op` the way `rivet-git` runs `git`. The token goes to `op` in its environment, never on a
//! command line, and no value is ever written anywhere.
//!
//! It does two jobs. Any integration's key can be a reference (`op://Rivets/Stripe/credential`)
//! that the tool server reads when a call needs it, and holds for [HOLD]. And 1Password is an
//! integration of its own, whose tools ([tools]) let a Rivet work with references: list them,
//! run a command on its computer with their values in its environment, save a new item, and,
//! only when the person turns it on, read a value into the chat.

use std::collections::HashMap;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// The source of the 1Password integration itself, in the integrations file.
pub const SOURCE: &str = "onepassword";
/// How long a value read from 1Password is held, so a busy Rivet doesn't use up the service
/// account's hourly limit. A change in 1Password reaches Rivets within this.
pub const HOLD: Duration = Duration::from_secs(10 * 60);
/// What's said when `op` isn't installed.
pub const MISSING: &str = "The 1Password CLI isn't installed on this computer, so 1Password can't be reached.";
/// Where to get the CLI.
pub const INSTALL: &str = "https://developer.1password.com/docs/cli/get-started/";
/// The tools a new 1Password integration has turned off until the person turns them on.
pub const OFF_AT_FIRST: &[&str] = &["save_item", "read_secret"];

/// Runs `op` with these arguments, the token in its environment and this on its standard input.
/// What it printed, or what went wrong in a sentence.
pub type Run = Box<dyn Fn(&[&str], &str, Option<&[u8]>) -> Result<String, String> + Send + Sync>;

pub struct Op {
    run: Run,
}

/// An item's field, by name and reference. Its value is never kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub label: String,
    pub reference: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub vault: String,
    pub title: String,
    /// "login", "api credential" and so on.
    pub category: String,
    pub fields: Vec<Field>,
}

impl Default for Op {
    fn default() -> Self {
        Op::system()
    }
}

impl Op {
    /// The `op` on this computer.
    pub fn system() -> Op {
        Op { run: Box::new(run_op) }
    }

    pub fn with(run: Run) -> Op {
        Op { run }
    }

    /// Whether `op` is installed here.
    pub fn installed() -> bool {
        Command::new("op").arg("--version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
    }

    /// The vaults the token reaches, by name. This is also how a token is checked.
    pub fn vaults(&self, token: &str) -> Result<Vec<String>, String> {
        let out = (self.run)(&["vault", "list", "--format", "json"], token, None)?;
        let list: Value = serde_json::from_str(&out).map_err(|_| "1Password's answer couldn't be read.".to_string())?;
        Ok(list.as_array().into_iter().flatten().filter_map(|v| v.get("name").and_then(Value::as_str)).map(str::to_string).collect())
    }

    /// Every item the token reaches, with its fields' names and references and no values. Two
    /// requests, however many items there are.
    pub fn items(&self, token: &str) -> Result<Vec<Item>, String> {
        let list = (self.run)(&["item", "list", "--format", "json"], token, None)?;
        if serde_json::from_str::<Value>(&list).ok().and_then(|v| v.as_array().map(Vec::is_empty)).unwrap_or(true) {
            return Ok(Vec::new());
        }
        let got = (self.run)(&["item", "get", "-", "--format", "json"], token, Some(list.as_bytes()))?;
        Ok(parse_items(&got))
    }

    /// The value a reference points to.
    pub fn read(&self, token: &str, reference: &str) -> Result<String, String> {
        if !is_reference(reference) {
            return Err(format!("{reference} isn't a 1Password reference, which looks like op://vault/item/field."));
        }
        (self.run)(&["read", "--no-newline", reference], token, None)
    }

    /// Saves a login in `vault`, with a password 1Password makes when none is given. The
    /// reference to its password.
    pub fn save(&self, token: &str, vault: &str, title: &str, username: &str, password: &str, website: &str) -> Result<String, String> {
        let mut fields = vec![json!({"id": "username", "type": "STRING", "purpose": "USERNAME", "label": "username", "value": username})];
        if !password.is_empty() {
            fields.push(json!({"id": "password", "type": "CONCEALED", "purpose": "PASSWORD", "label": "password", "value": password}));
        }
        let mut template = json!({"title": title, "category": "LOGIN", "fields": fields});
        if !website.is_empty() {
            template["urls"] = json!([{"href": website, "primary": true}]);
        }
        let mut args = vec!["item", "create", "--vault", vault, "--format", "json"];
        if password.is_empty() {
            args.push("--generate-password");
        }
        args.push("-");
        let out = (self.run)(&args, token, Some(template.to_string().as_bytes()))?;
        let saved: Value = serde_json::from_str(&out).unwrap_or(Value::Null);
        let field = saved.get("fields").and_then(Value::as_array).into_iter().flatten().find(|f| f.get("id").and_then(Value::as_str) == Some("password"));
        Ok(field.and_then(|f| f.get("reference")).and_then(Value::as_str).map_or_else(|| format!("op://{vault}/{title}/password"), str::to_string))
    }
}

/// The items in what `op item get --format json` prints: one JSON object per item, one after
/// another. Every value is dropped here.
pub fn parse_items(text: &str) -> Vec<Item> {
    let mut out = Vec::new();
    for v in serde_json::Deserializer::from_str(text).into_iter::<Value>().map_while(Result::ok) {
        let all = if let Value::Array(a) = v { a } else { vec![v] };
        for it in all {
            let s = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            let vault = it.get("vault").map(|v| s(v, "name")).unwrap_or_default();
            let title = s(&it, "title");
            let fields = it
                .get("fields")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter(|f| f.get("value").is_some_and(|v| !v.is_null() && v.as_str() != Some("")))
                .filter_map(|f| {
                    let label = s(f, "label");
                    let reference = s(f, "reference");
                    (!label.is_empty() && is_reference(&reference)).then_some(Field { label, reference })
                })
                .collect();
            out.push(Item { vault, title, category: s(&it, "category").to_lowercase().replace('_', " "), fields });
        }
    }
    out
}

/// Whether `s` is a reference: `op://`, then a vault, an item and a field, with nothing that
/// would make it a second argument.
pub fn is_reference(s: &str) -> bool {
    s.strip_prefix("op://").is_some_and(|rest| rest.split('/').filter(|p| !p.is_empty()).count() >= 3) && s.len() <= 512 && !s.chars().any(|c| c.is_control() || (c.is_whitespace() && c != ' '))
}

/// A reference's vault and item, to name it without its field: `Rivets/npm`.
pub fn label(reference: &str) -> String {
    let rest = reference.trim_start_matches("op://");
    rest.split('/').take(2).collect::<Vec<_>>().join("/")
}

/// Values read from 1Password, each kept for [HOLD] and then read again.
#[derive(Default)]
pub struct Held(HashMap<String, (String, Instant)>);

impl Held {
    /// The value for a reference: held, or fetched and held.
    pub fn get(&mut self, reference: &str, now: Instant, fetch: impl FnOnce() -> Result<String, String>) -> Result<String, String> {
        if let Some((v, at)) = self.0.get(reference)
            && now.duration_since(*at) < HOLD
        {
            return Ok(v.clone());
        }
        let v = fetch()?;
        self.0.insert(reference.to_string(), (v.clone(), now));
        Ok(v)
    }
}

/// The 1Password integration's tools. `run_with_secrets` needs the Rivet's computer.
pub fn tools(computer: bool) -> Vec<Value> {
    let mut out = vec![json!({
        "name": "list_items",
        "description": "List the items in the vaults the person shared, with each field's op:// reference. Values are never shown: use a reference with run_with_secrets, or as an integration's key.",
        "inputSchema": {"type": "object", "properties": {"vault": {"type": "string", "description": "Only this vault, by name."}, "search": {"type": "string", "description": "Only items whose title has this in it."}}},
        "annotations": {"readOnlyHint": true}
    })];
    if computer {
        out.push(json!({
            "name": "run_with_secrets",
            "description": "Run a shell command on your computer with environment variables set from op:// references, such as {\"command\": \"npm publish\", \"env\": {\"NPM_TOKEN\": \"op://Rivets/npm/credential\"}}. You never see the values: they are taken out of what the command prints.",
            "inputSchema": {"type": "object", "properties": {"command": {"type": "string"}, "env": {"type": "object", "additionalProperties": {"type": "string"}, "description": "Variable names and the op:// reference each is read from."}}, "required": ["command", "env"]}
        }));
    }
    out.push(json!({
        "name": "save_item",
        "description": "Save a login in a vault, such as one for an account you signed up for. Leave password out and 1Password makes a strong one. Returns the password's op:// reference.",
        "inputSchema": {"type": "object", "properties": {"vault": {"type": "string"}, "title": {"type": "string"}, "username": {"type": "string"}, "password": {"type": "string"}, "website": {"type": "string"}}, "required": ["vault", "title"]}
    }));
    out.push(json!({
        "name": "read_secret",
        "description": "Read one value into the chat, where the person and your provider see it. Only when a task needs the value itself: run_with_secrets covers using one.",
        "inputSchema": {"type": "object", "properties": {"reference": {"type": "string", "description": "An op:// reference from list_items."}}, "required": ["reference"]}
    }));
    out
}

/// Items as a Rivet reads them: each title, category and vault, and its fields' references.
pub fn listing(items: &[Item], vault: &str, search: &str) -> String {
    let search = search.to_lowercase();
    let shown: Vec<String> = items
        .iter()
        .filter(|i| vault.is_empty() || i.vault.eq_ignore_ascii_case(vault))
        .filter(|i| search.is_empty() || i.title.to_lowercase().contains(&search))
        .map(|i| {
            let fields: Vec<String> = i.fields.iter().map(|f| format!("  {}: {}", f.label, f.reference)).collect();
            format!("{} ({}, {} vault)\n{}", i.title, i.category, i.vault, fields.join("\n"))
        })
        .collect();
    if shown.is_empty() { "No items match. The person may need to move the item into a vault this integration reaches.".into() } else { shown.join("\n") }
}

fn run_op(args: &[&str], token: &str, input: Option<&[u8]>) -> Result<String, String> {
    let mut child = Command::new("op")
        .args(args)
        .env("OP_SERVICE_ACCOUNT_TOKEN", token)
        .env_remove("OP_CONNECT_HOST")
        .env_remove("OP_CONNECT_TOKEN")
        .stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { MISSING.to_string() } else { format!("The 1Password CLI couldn't be run: {e}.") })?;
    let writer = child.stdin.take().map(|mut s| {
        let bytes = input.map(<[u8]>::to_vec).unwrap_or_default();
        std::thread::spawn(move || {
            let _ = s.write_all(&bytes);
        })
    });
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if let Some(w) = writer {
        let _ = w.join();
    }
    if out.status.success() { Ok(String::from_utf8_lossy(&out.stdout).to_string()) } else { Err(said(&String::from_utf8_lossy(&out.stderr))) }
}

/// One sentence from what `op` printed on failure: its last line, without `[ERROR]` and the time.
pub fn said(stderr: &str) -> String {
    let line = stderr.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("");
    let mut words = line.strip_prefix("[ERROR]").map_or(line, str::trim_start);
    if let Some((date, rest)) = words.split_once(' ')
        && date.chars().filter(|c| *c == '/').count() == 2
    {
        words = rest.split_once(' ').map_or(rest, |(_, r)| r);
    }
    let words = words.trim().trim_end_matches('.');
    if words.is_empty() { "1Password didn't answer.".into() } else { format!("1Password said: {words}.") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    const LIST: &str = r#"[{"id":"a1","title":"npm","vault":{"id":"v1","name":"Rivets"},"category":"API_CREDENTIAL"},{"id":"a2","title":"Stripe","vault":{"id":"v1","name":"Rivets"},"category":"LOGIN"}]"#;
    const GOT: &str = r#"{"id":"a1","title":"npm","vault":{"id":"v1","name":"Rivets"},"category":"API_CREDENTIAL","fields":[{"id":"credential","label":"credential","value":"npm_sample-value-not-a-key","reference":"op://Rivets/npm/credential"},{"id":"notesPlain","label":"notesPlain","value":"","reference":"op://Rivets/npm/notesPlain"}]}
{"id":"a2","title":"Stripe","vault":{"id":"v1","name":"Rivets"},"category":"LOGIN","fields":[{"id":"username","label":"username","value":"me@example.org","reference":"op://Rivets/Stripe/username"},{"id":"password","label":"password","value":"sample-password","reference":"op://Rivets/Stripe/password"}]}"#;

    type Calls = Arc<Mutex<Vec<(Vec<String>, String, Option<String>)>>>;

    /// An `op` that answers from the samples above, and records every call.
    pub(crate) fn fake() -> (Op, Calls) {
        let calls: Calls = Arc::default();
        let log = calls.clone();
        let op = Op::with(Box::new(move |args: &[&str], token: &str, input: Option<&[u8]>| {
            log.lock().unwrap().push((args.iter().map(|s| s.to_string()).collect(), token.to_string(), input.map(|b| String::from_utf8_lossy(b).to_string())));
            match args {
                ["vault", "list", ..] => Ok(r#"[{"id":"v1","name":"Rivets"}]"#.into()),
                ["item", "list", ..] => Ok(LIST.into()),
                ["item", "get", "-", ..] => Ok(GOT.into()),
                ["read", _, r] if *r == "op://Rivets/npm/credential" => Ok("npm_sample-value-not-a-key".into()),
                ["item", "create", ..] => Ok(r#"{"title":"Shop","fields":[{"id":"password","reference":"op://Rivets/Shop/password"}]}"#.into()),
                _ => Err(said("[ERROR] 2026/12/02 10:00:00 \"Nope\" isn't an item in any vault.\n")),
            }
        }));
        (op, calls)
    }

    #[test]
    fn items_come_with_references_and_never_values() {
        let (op, calls) = fake();
        let items = op.items("sample-token").unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0], Item { vault: "Rivets".into(), title: "npm".into(), category: "api credential".into(), fields: vec![Field { label: "credential".into(), reference: "op://Rivets/npm/credential".into() }] }, "an empty field is left out");
        assert!(!format!("{items:?}").contains("sample-password") && !format!("{items:?}").contains("npm_sample"));
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2, "two requests for every item");
        assert_eq!(calls[1].2.as_deref(), Some(LIST), "the list goes to item get on its standard input");
        assert!(calls.iter().all(|c| c.1 == "sample-token" && !c.0.iter().any(|a| a.contains("sample-token"))), "the token is never an argument");
        let text = listing(&items, "", "str");
        assert!(text.starts_with("Stripe (login, Rivets vault)\n  username: op://Rivets/Stripe/username"));
    }

    #[test]
    fn a_read_takes_only_a_reference_and_says_what_went_wrong() {
        let (op, _) = fake();
        assert_eq!(op.read("t", "op://Rivets/npm/credential").unwrap(), "npm_sample-value-not-a-key");
        assert!(op.read("t", "--help").unwrap_err().contains("isn't a 1Password reference"));
        assert!(op.read("t", "op://Rivets/npm").is_err(), "a field is needed");
        assert_eq!(op.read("t", "op://Rivets/Nope/x").unwrap_err(), "1Password said: \"Nope\" isn't an item in any vault.");
        assert_eq!(said(""), "1Password didn't answer.");
    }

    #[test]
    fn saving_a_login_lets_1password_make_the_password() {
        let (op, calls) = fake();
        assert_eq!(op.save("t", "Rivets", "Shop", "me@example.org", "", "https://shop.example.org").unwrap(), "op://Rivets/Shop/password");
        let calls = calls.lock().unwrap();
        let (args, _, input) = &calls[0];
        assert!(args.contains(&"--generate-password".to_string()) && args.last().unwrap() == "-");
        let template: Value = serde_json::from_str(input.as_deref().unwrap()).unwrap();
        assert_eq!((template["title"].as_str(), template["urls"][0]["href"].as_str()), (Some("Shop"), Some("https://shop.example.org")));
    }

    #[test]
    fn a_value_is_held_for_ten_minutes() {
        let mut held = Held::default();
        let t0 = Instant::now();
        let mut reads = 0;
        for at in [t0, t0 + Duration::from_secs(60), t0 + HOLD + Duration::from_secs(1)] {
            held.get("op://Rivets/npm/credential", at, || {
                reads += 1;
                Ok("v".into())
            })
            .unwrap();
        }
        assert_eq!(reads, 2);
    }

    #[test]
    fn references_and_labels() {
        assert!(is_reference("op://Rivets/My Item/password") && !is_reference("op://Rivets/x") && !is_reference("op://a/b/c\n--x") && !is_reference("https://a/b/c"));
        assert_eq!(label("op://Rivets/npm/credential"), "Rivets/npm");
        assert_eq!(tools(false).iter().filter_map(|t| t["name"].as_str()).collect::<Vec<_>>(), ["list_items", "save_item", "read_secret"]);
        assert_eq!(tools(true)[1]["name"], "run_with_secrets");
    }
}
