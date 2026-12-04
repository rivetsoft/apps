//! Providers as the window shows them: whether each is installed and signed in, read without
//! opening a sign-in file (only whether it is there, and whether an API key is set in the
//! environment); API keys the person chose to remember, in the system keyring and nowhere else;
//! and the provider and model pickers the Providers page, a Rivet's page and Add a Rivet share.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

use eframe::egui;
use rivet_engine::{Engine, Protocol};

use crate::providers::{self, ALL, Pick, Providers};

/// Where a provider stands, with what to do about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignIn {
    /// The command isn't on this computer.
    NotInstalled,
    /// Signed in with the person's own account.
    Account,
    /// An API key from the environment, by the variable's name.
    EnvKey(&'static str),
    /// An API key the person saved in the keyring.
    SavedKey,
    /// Installed, with no sign-in found.
    Needed,
}

impl SignIn {
    pub fn ready(&self) -> bool {
        matches!(self, SignIn::Account | SignIn::EnvKey(_) | SignIn::SavedKey)
    }

    /// One line for a provider's card and pickers.
    pub fn label(&self, p: Protocol) -> String {
        let name = providers::label(p);
        match self {
            SignIn::NotInstalled => "Not installed".into(),
            SignIn::Account => format!("Signed in with your {name} account"),
            SignIn::EnvKey(var) => format!("API key from {var}"),
            SignIn::SavedKey if p == Protocol::OpenCode => format!("{} key (saved)", rivet_engine::SERVICES[0].name),
            SignIn::SavedKey => "API key (saved)".into(),
            SignIn::Needed if p == Protocol::OpenCode => format!("Needs your {} key", rivet_engine::SERVICES[0].name),
            SignIn::Needed => "Needs sign-in".into(),
        }
    }

    /// What to do next, when there is something to do.
    pub fn next(&self, p: Protocol) -> Option<String> {
        let command = providers::id(p);
        match self {
            SignIn::NotInstalled => Some(match p {
                Protocol::Claude => "Install Claude Code, then come back.".into(),
                Protocol::Codex => "Install the Codex CLI, then come back.".into(),
                Protocol::Grok => "Install Grok Build, then come back.".into(),
                Protocol::OpenCode => format!("Install OpenCode {} or later, then come back.", rivet_engine::OPENCODE_SINCE),
            }),
            // OpenCode's key form is right under this on the Providers page.
            SignIn::Needed if p == Protocol::OpenCode => None,
            SignIn::Needed => Some(format!("Run {command} in a terminal and sign in, or paste an API key the first time a Rivet asks.")),
            _ => None,
        }
    }
}

/// The sign-in file a provider keeps in the person's own folder. Only whether it exists is read.
fn account_file(p: Protocol) -> PathBuf {
    let home = std::env::home_dir().unwrap_or_default();
    let var = |names: &[&str]| names.iter().find_map(|v| std::env::var_os(v).filter(|v| !v.is_empty())).map(PathBuf::from);
    match p {
        Protocol::Claude => var(&["CLAUDE_SECURESTORAGE_CONFIG_DIR", "CLAUDE_CONFIG_DIR"]).unwrap_or(home.join(".claude")).join(".credentials.json"),
        Protocol::Codex => var(&["CODEX_HOME"]).unwrap_or(home.join(".codex")).join("auth.json"),
        Protocol::Grok => var(&["GROK_HOME"]).unwrap_or(home.join(".grok")).join("auth.json"),
        // OpenCode has no account a Rivet uses: only a key for a model service.
        Protocol::OpenCode => PathBuf::new(),
    }
}

fn env_key(p: Protocol) -> &'static str {
    match p {
        Protocol::Claude => "ANTHROPIC_API_KEY",
        Protocol::Codex => "OPENAI_API_KEY",
        Protocol::Grok => "XAI_API_KEY",
        Protocol::OpenCode => rivet_engine::SERVICES[0].env,
    }
}

/// Where each provider stands on this computer.
pub fn status(p: Protocol, keys: &dyn Keys) -> SignIn {
    if !Engine::new(p).installed() {
        return SignIn::NotInstalled;
    }
    if account_file(p).is_file() {
        return SignIn::Account;
    }
    if std::env::var_os(env_key(p)).is_some_and(|v| !v.is_empty()) {
        return SignIn::EnvKey(env_key(p));
    }
    if keys.has(p) { SignIn::SavedKey } else { SignIn::Needed }
}

/// API keys the person chose to remember. Only the keyring holds them.
pub trait Keys {
    fn get(&self, p: Protocol) -> Option<String>;
    fn has(&self, p: Protocol) -> bool {
        self.get(p).is_some()
    }
    fn save(&self, p: Protocol, key: &str) -> Result<(), String>;
    fn forget(&self, p: Protocol);
}

/// The system keyring.
pub struct Keyring;

/// OpenCode's key is its model service's, so it's kept under the service's name too.
fn attrs(p: Protocol) -> [(&'static str, &'static str); 3] {
    [("service", "riveting"), ("provider", if p == Protocol::OpenCode { "opencode-openrouter" } else { providers::id(p) }), ("kind", "api-key")]
}

impl Keys for Keyring {
    fn get(&self, p: Protocol) -> Option<String> {
        rivet_xdg::keyring::lookup(&attrs(p)).filter(|k| !k.is_empty())
    }
    fn save(&self, p: Protocol, key: &str) -> Result<(), String> {
        rivet_xdg::keyring::store(&format!("Riveting: {} API key", if p == Protocol::OpenCode { rivet_engine::SERVICES[0].name } else { providers::label(p) }), &attrs(p), key).map_err(|_| "The key couldn't be saved in your keyring, so it's used for this session only.".to_string())
    }
    fn forget(&self, p: Protocol) {
        rivet_xdg::keyring::clear(&attrs(p));
    }
}

/// Keys held in memory: screenshot runs and checks, which never touch the keyring.
#[derive(Default)]
pub struct Held(RefCell<HashMap<&'static str, String>>);

impl Keys for Held {
    fn get(&self, p: Protocol) -> Option<String> {
        self.0.borrow().get(providers::id(p)).cloned()
    }
    fn save(&self, p: Protocol, key: &str) -> Result<(), String> {
        self.0.borrow_mut().insert(providers::id(p), key.to_string());
        Ok(())
    }
    fn forget(&self, p: Protocol) {
        self.0.borrow_mut().remove(providers::id(p));
    }
}

/// The provider a token form's ask names (`TokenAsk::engine`, "Claude").
pub fn by_label(name: &str) -> Option<Protocol> {
    ALL.into_iter().find(|p| providers::label(*p).eq_ignore_ascii_case(name) || providers::id(*p).eq_ignore_ascii_case(name))
}

/// What the default comes to, as a picker's first choice says it: "Use the default (Claude,
/// sonnet)".
pub fn default_label(p: &Providers, status: &[(Protocol, SignIn)]) -> String {
    let installed = |x: Protocol| status.iter().any(|(q, s)| *q == x && *s != SignIn::NotInstalled);
    match p.resolve("", "", &installed) {
        Ok(Some(pick)) => format!("Use the default ({})", pick_label(&pick)),
        _ => "Use the default".into(),
    }
}

/// "Claude", or "Claude Sonnet 5.5", with the reasoning level when one is set: "Claude Opus
/// 5.5, High".
pub fn pick_label(pick: &Pick) -> String {
    match (pick.has_reasoning(), pick.effort.as_str()) {
        (true, e) if !e.is_empty() => format!("{}, {}", pick.name(), providers::effort_label(e)),
        _ => pick.name(),
    }
}

/// A model setting in a few words, for a row that shows it: "Default (Claude Sonnet 5.5)",
/// "Claude", or the model's name. The default is plain "Default provider" when nothing resolves.
pub fn short(setting: &str, p: &Providers, status: &[(Protocol, SignIn)]) -> String {
    let pick = Pick::parse(setting).unwrap_or_default();
    let installed = |x: Protocol| status.iter().any(|(q, s)| *q == x && *s != SignIn::NotInstalled);
    match pick.provider {
        None => match p.resolve("", "", &installed) {
            Ok(Some(pick)) => format!("Default ({})", pick_label(&pick)),
            _ => "Default provider".into(),
        },
        Some(x) if pick.model.is_empty() => providers::label(x).to_string(),
        Some(x) => providers::model_name(x, &pick.model),
    }
}

/// The provider and model as one menu, for a row that opens it: the default first, then each
/// provider that's on with its own default and its models that are on. Returns true when it
/// changed.
pub fn menu(ui: &mut egui::Ui, setting: &mut String, p: &Providers, status: &[(Protocol, SignIn)], default: &str) -> bool {
    let pick = Pick::parse(setting).unwrap_or_default();
    let mut chosen: Option<Pick> = None;
    if ui.selectable_label(pick.provider.is_none(), default).clicked() {
        chosen = Some(Pick::default());
    }
    for x in ALL.into_iter().filter(|x| p.is_on(*x) || pick.provider == Some(*x)) {
        let s = status.iter().find(|(q, _)| *q == x).map(|(_, s)| s.clone()).unwrap_or(SignIn::Needed);
        let text = if s.ready() { providers::label(x).to_string() } else { format!("{}, {}", providers::label(x), s.label(x).to_lowercase()) };
        ui.menu_button(text, |ui| {
            let own = p.model(x);
            let first = if own.is_empty() { format!("{}'s default", providers::label(x)) } else { format!("The default for {} ({})", providers::label(x), providers::model_name(x, own)) };
            let here = pick.provider == Some(x);
            if ui.selectable_label(here && pick.model.is_empty(), first).clicked() {
                chosen = Some(Pick { provider: Some(x), ..Pick::default() });
            }
            for m in p.offered(x) {
                if ui.selectable_label(here && pick.model == m.id, m.name).clicked() {
                    chosen = Some(Pick { provider: Some(x), model: m.id.to_string(), ..Pick::default() });
                }
            }
        });
    }
    match chosen {
        Some(c) if (c.provider, &c.model) != (pick.provider, &pick.model) => {
            *setting = c.setting();
            true
        }
        _ => false,
    }
}

/// The provider and model pickers for a model setting. `default` is the first choice's words,
/// or None where there is no default to fall back on (the default itself). Off providers and
/// models aren't offered, except the provider already set, which says it is off. Returns true
/// when it changed.
pub fn picker(ui: &mut egui::Ui, salt: &str, setting: &mut String, p: &Providers, status: &[(Protocol, SignIn)], default: Option<&str>, width: f32) -> bool {
    let mut pick = Pick::parse(setting).unwrap_or_default();
    let before = pick.clone();
    let shown = match pick.provider {
        None => default.unwrap_or("The first one that's ready").to_string(),
        Some(x) if !p.is_on(x) => format!("{} (turned off)", providers::label(x)),
        Some(x) => providers::label(x).to_string(),
    };
    egui::ComboBox::from_id_salt((salt, "provider")).selected_text(shown).width(width).show_ui(ui, |ui| {
        ui.selectable_value(&mut pick.provider, None, default.unwrap_or("The first one that's ready"));
        for x in ALL.into_iter().filter(|x| p.is_on(*x)) {
            let s = status.iter().find(|(q, _)| *q == x).map(|(_, s)| s.clone()).unwrap_or(SignIn::Needed);
            let text = if s.ready() { providers::label(x).to_string() } else { format!("{}, {}", providers::label(x), s.label(x).to_lowercase()) };
            if ui.selectable_label(pick.provider == Some(x), text).clicked() && pick.provider != Some(x) {
                pick = Pick { provider: Some(x), ..Pick::default() };
            }
        }
    });
    if let Some(x) = pick.provider {
        let own = p.model(x);
        let first = if own.is_empty() { format!("{}'s default", providers::label(x)) } else { format!("The default for {} ({})", providers::label(x), providers::model_name(x, own)) };
        let shown = if pick.model.is_empty() { first.clone() } else { providers::model_name(x, &pick.model) };
        egui::ComboBox::from_id_salt((salt, "model")).selected_text(shown).width(width).show_ui(ui, |ui| {
            ui.selectable_value(&mut pick.model, String::new(), first);
            for m in p.offered(x) {
                ui.selectable_value(&mut pick.model, m.id.to_string(), m.name);
            }
            if !pick.model.is_empty() && providers::find(x, &pick.model).is_none() {
                let m = pick.model.clone();
                ui.selectable_value(&mut pick.model, m.clone(), m);
            }
        });
    }
    if pick != before {
        *setting = pick.setting();
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_form_names_its_provider() {
        assert_eq!(by_label("Claude"), Some(Protocol::Claude));
        assert_eq!(by_label("grok"), Some(Protocol::Grok));
        assert_eq!(by_label("Llama"), None);
    }

    #[test]
    fn a_remembered_key_is_in_the_keyring_only() {
        let keys = Held::default();
        let secret = "sk-test-0123456789-remembered";
        keys.save(Protocol::Claude, secret).unwrap();
        assert_eq!(keys.get(Protocol::Claude).as_deref(), Some(secret));
        let dir = std::env::temp_dir().join(format!("riveting-keys-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut s = crate::settings::Settings { desk: crate::desk::Desk::sample(), ..crate::settings::Settings::default() };
        s.providers.default = "claude".into();
        s.write(&dir.join("config/settings"), &dir.join("data")).unwrap();
        let mut found = Vec::new();
        let mut stack = vec![dir.clone()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let path = e.path();
                if path.is_dir() {
                    stack.push(path);
                } else if std::fs::read(&path).unwrap().windows(secret.len()).any(|w| w == secret.as_bytes()) {
                    found.push(path);
                }
            }
        }
        assert!(found.is_empty(), "a saved key is in no settings, data or memory file: {found:?}");
        keys.forget(Protocol::Claude);
        assert!(!keys.has(Protocol::Claude));
    }
}
