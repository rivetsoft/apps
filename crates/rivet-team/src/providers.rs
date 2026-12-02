//! Providers: Claude, Codex and Grok, the commands a Rivet answers through ([`rivet_engine`]).
//! The person can turn one off, give each a default model, and pick a default provider. A
//! Rivet's own setting is its `model`, which names a provider, a provider and a model
//! (`claude:sonnet`), a bare model the provider is known from (`sonnet`, `gpt-5.5`), or nothing,
//! for the default. A provider and model may end in a reasoning level (`claude:claude-opus-5-5:high`).

use std::collections::{BTreeMap, BTreeSet};

use rivet_engine::{Engine, Protocol};

/// Every provider, in the order they're offered.
pub const ALL: [Protocol; 3] = [Protocol::Claude, Protocol::Codex, Protocol::Grok];

/// A provider's id in settings: `claude`, `codex` or `grok`.
pub fn id(p: Protocol) -> &'static str {
    match p {
        Protocol::Claude => "claude",
        Protocol::Codex => "codex",
        Protocol::Grok => "grok",
    }
}

/// A provider's name as the window shows it.
pub fn label(p: Protocol) -> &'static str {
    match p {
        Protocol::Claude => "Claude",
        Protocol::Codex => "Codex",
        Protocol::Grok => "Grok",
    }
}

/// A model a provider offers, as the pickers show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Model {
    /// What the provider's command is given: `claude-opus-5-5`.
    pub id: &'static str,
    /// Its name in the window: "Claude Opus 5.5".
    pub name: &'static str,
    /// Offered under Older models rather than in the list.
    pub older: bool,
    /// Whether its reasoning level can be set.
    pub reasoning: bool,
}

/// The reasoning levels a model that has them can be given, lowest first. Unset, the provider
/// uses its own.
pub const EFFORTS: [&str; 3] = ["low", "medium", "high"];

/// A reasoning level as the window says it: "Medium".
pub fn effort_label(effort: &str) -> &'static str {
    match effort {
        "low" => "Low",
        "medium" => "Medium",
        "high" => "High",
        _ => "Default",
    }
}

/// The models a picker offers for a provider, newest first, then the older ones. Any other
/// name can still be typed.
pub fn catalog(p: Protocol) -> &'static [Model] {
    const fn m(id: &'static str, name: &'static str, older: bool, reasoning: bool) -> Model {
        Model { id, name, older, reasoning }
    }
    const CLAUDE: &[Model] =
        &[m("claude-fable-5-2", "Claude Fable 5.2", false, true), m("claude-opus-5-5", "Claude Opus 5.5", false, true), m("claude-sonnet-5-5", "Claude Sonnet 5.5", false, true), m("claude-haiku-5-5", "Claude Haiku 5.5", false, false), m("claude-fable-5-1", "Claude Fable 5.1", true, true)];
    const CODEX: &[Model] = &[m("gpt-5.5", "GPT-5.5", false, true), m("gpt-5.5-codex", "GPT-5.5 Codex", false, true), m("o4-mini", "o4-mini", true, true)];
    const GROK: &[Model] = &[m("grok-4.7", "Grok 4.7", false, false), m("grok-4.7-fast", "Grok 4.7 Fast", false, false), m("grok-4.6", "Grok 4.6", true, false), m("grok-4.5", "Grok 4.5", true, false)];
    match p {
        Protocol::Claude => CLAUDE,
        Protocol::Codex => CODEX,
        Protocol::Grok => GROK,
    }
}

/// The model a setting's model names: its id, or a short name for the newest of a family
/// (`opus` is Claude Opus 5.5). None for a model the list doesn't have.
pub fn find(p: Protocol, model: &str) -> Option<&'static Model> {
    let lower = model.trim().to_ascii_lowercase();
    let family = format!("-{lower}-");
    catalog(p).iter().find(|m| m.id == lower).or_else(|| catalog(p).iter().find(|m| !m.older && m.id.contains(&family)))
}

/// A model's name as the window shows it: "Claude Opus 5.5", the provider's name for its own
/// default, or the model as it was typed.
pub fn model_name(p: Protocol, model: &str) -> String {
    match find(p, model) {
        Some(m) => m.name.to_string(),
        None if model.trim().is_empty() => label(p).to_string(),
        None => model.trim().to_string(),
    }
}

/// Splits a reasoning level off the end of a model: `claude-opus-5-5:high`.
fn split_effort(model: &str) -> (String, String) {
    match model.rsplit_once(':') {
        Some((m, e)) if EFFORTS.contains(&e.trim().to_ascii_lowercase().as_str()) => (m.trim().to_string(), e.trim().to_ascii_lowercase()),
        _ => (model.trim().to_string(), String::new()),
    }
}

/// What a model setting names: the provider, when it names one or a model one offers, the
/// model, empty for the provider's default, and the reasoning level, empty for the provider's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pick {
    pub provider: Option<Protocol>,
    pub model: String,
    pub effort: String,
}

impl Pick {
    /// Reads a setting. An unknown model is an error that says what to pick instead.
    pub fn parse(setting: &str) -> Result<Pick, String> {
        let setting = setting.trim();
        if setting.is_empty() {
            return Ok(Pick::default());
        }
        let lower = setting.to_ascii_lowercase();
        if let Some(p) = ALL.into_iter().find(|p| lower == id(*p)) {
            return Ok(Pick { provider: Some(p), ..Pick::default() });
        }
        if let Some((head, model)) = setting.split_once(':')
            && let Some(p) = ALL.into_iter().find(|p| head.eq_ignore_ascii_case(id(*p)))
        {
            let (model, effort) = split_effort(model);
            return Ok(Pick { provider: Some(p), model, effort });
        }
        let provider = if ["claude", "opus", "sonnet", "haiku", "fable"].iter().any(|p| lower.starts_with(p)) {
            Protocol::Claude
        } else if ["codex", "gpt", "o1", "o3", "o4"].iter().any(|p| lower.starts_with(p)) {
            Protocol::Codex
        } else if lower.starts_with("grok") {
            Protocol::Grok
        } else {
            return Err(format!("No provider offers {setting}. Pick Claude, Codex or Grok, or a model one of them offers."));
        };
        let (model, effort) = split_effort(setting);
        Ok(Pick { provider: Some(provider), model, effort })
    }

    /// The setting for a provider and model: `claude`, `claude:sonnet`,
    /// `claude:claude-opus-5-5:high`, or empty. A level needs a model to go with.
    pub fn setting(&self) -> String {
        match (self.provider, self.model.trim(), self.effort.trim()) {
            (None, _, _) => String::new(),
            (Some(p), "", _) => id(p).to_string(),
            (Some(p), m, "") => format!("{}:{m}", id(p)),
            (Some(p), m, e) => format!("{}:{m}:{e}", id(p)),
        }
    }

    /// The model the list has for this pick, when it has it.
    pub fn known(&self) -> Option<&'static Model> {
        find(self.provider?, &self.model)
    }

    /// Whether the reasoning level can be set: a model the list has, that has levels.
    pub fn has_reasoning(&self) -> bool {
        self.known().is_some_and(|m| m.reasoning)
    }

    /// The pick as the model chip says it: "Claude Opus 5.5", with the reasoning level apart.
    pub fn name(&self) -> String {
        self.provider.map(|p| model_name(p, &self.model)).unwrap_or_else(|| "Default".into())
    }
}

/// The person's choices about providers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Providers {
    /// What a Rivet with no setting of its own uses, as a model setting. Empty: the first
    /// provider that is on and installed.
    pub default: String,
    /// Each provider's default model, by id. Missing: the provider's own default.
    pub models: BTreeMap<String, String>,
    /// Providers turned off, by id. They're offered nowhere and answer for no Rivet.
    pub off: BTreeSet<String>,
}

impl Providers {
    pub fn is_on(&self, p: Protocol) -> bool {
        !self.off.contains(id(p))
    }

    /// The default model set for a provider, or empty for its own.
    pub fn model(&self, p: Protocol) -> &str {
        self.models.get(id(p)).map(String::as_str).unwrap_or_default()
    }

    /// The provider and model a setting comes to, after the defaults: a Rivet's own provider,
    /// else the default one, else the first that is on and installed. None when no provider
    /// that is on is installed. A provider that is off is an error naming `who` uses it.
    pub fn resolve(&self, setting: &str, who: &str, installed: &dyn Fn(Protocol) -> bool) -> Result<Option<Pick>, String> {
        let mut pick = Pick::parse(setting)?;
        if pick.provider.is_none() {
            pick = Pick::parse(&self.default)?;
        }
        let Some(p) = pick.provider.or_else(|| ALL.into_iter().find(|p| self.is_on(*p) && installed(*p))) else {
            return if ALL.into_iter().any(|p| self.is_on(p)) { Ok(None) } else { Err("Every provider is turned off. Turn one on in Preferences, under Providers.".into()) };
        };
        if !self.is_on(p) {
            return Err(format!("{who} uses {}, which is turned off. Turn it on in Preferences, under Providers, or pick another provider for {who}.", label(p)));
        }
        let (model, effort) = if pick.model.is_empty() { split_effort(self.model(p)) } else { (pick.model, pick.effort) };
        Ok(Some(Pick { provider: Some(p), model, effort }))
    }

    /// The engine for a setting, as [`Providers::resolve`] decides it. None: no provider that is
    /// on is installed, which the Rivet's thread reports as something to install.
    pub fn engine(&self, setting: &str, who: &str) -> Result<Option<Engine>, String> {
        let Some(pick) = self.resolve(setting, who, &|p| Engine::new(p).installed())? else { return Ok(None) };
        let reasoning = pick.has_reasoning();
        let engine = Engine::new(pick.provider.unwrap_or(Protocol::Claude));
        let engine = if pick.model.is_empty() { engine } else { engine.model(pick.model) };
        Ok(Some(if reasoning && !pick.effort.is_empty() { engine.effort(pick.effort) } else { engine }))
    }

    /// The choices from a build before providers, whose one setting was a default model that
    /// named a provider or a model one offers.
    pub fn from_old_default(value: &str) -> Providers {
        Providers { default: Pick::parse(value).map(|p| p.setting()).unwrap_or_default(), ..Providers::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(_: Protocol) -> bool {
        true
    }

    #[test]
    fn a_setting_names_a_provider_and_a_model() {
        let p = |s: &str| Pick::parse(s).map(|p| (p.provider, p.model));
        assert_eq!(p(""), Ok((None, String::new())));
        assert_eq!(p("claude"), Ok((Some(Protocol::Claude), String::new())));
        assert_eq!(p("Claude:sonnet"), Ok((Some(Protocol::Claude), "sonnet".into())));
        assert_eq!(p("sonnet"), Ok((Some(Protocol::Claude), "sonnet".into())));
        assert_eq!(p("gpt-5.5"), Ok((Some(Protocol::Codex), "gpt-5.5".into())));
        assert_eq!(p("Grok-4.7"), Ok((Some(Protocol::Grok), "Grok-4.7".into())));
        assert!(p("llama").unwrap_err().starts_with("No provider offers llama."));
        assert_eq!(Pick { provider: Some(Protocol::Grok), model: "grok-4.7".into(), ..Pick::default() }.setting(), "grok:grok-4.7");
        assert_eq!(Pick::parse("grok:grok-4.7").unwrap().setting(), "grok:grok-4.7");
    }

    #[test]
    fn a_setting_can_end_in_a_reasoning_level() {
        let pick = Pick::parse("claude:claude-opus-5-5:High").unwrap();
        assert_eq!((pick.model.as_str(), pick.effort.as_str()), ("claude-opus-5-5", "high"));
        assert_eq!(pick.setting(), "claude:claude-opus-5-5:high");
        assert_eq!(pick.name(), "Claude Opus 5.5");
        assert!(pick.has_reasoning());
        assert_eq!(Pick::parse("sonnet:low").unwrap().setting(), "claude:sonnet:low");
        assert_eq!(Pick::parse("claude:opus").unwrap().name(), "Claude Opus 5.5", "a short name is the newest of its family");
        assert_eq!(Pick::parse("codex:my-model").unwrap().name(), "my-model", "a typed model keeps its name");
        assert!(!Pick::parse("grok:grok-4.7:high").unwrap().has_reasoning(), "Grok's models have no levels to set");
        let p = Providers::default();
        assert_eq!(p.resolve("claude:claude-haiku-5-5:low", "Nova", &all).unwrap().unwrap().effort, "low", "kept, though the engine leaves it out");
    }

    #[test]
    fn a_rivet_uses_its_own_provider_else_the_default_else_the_first_on() {
        let mut p = Providers::default();
        let r = |p: &Providers, s: &str| p.resolve(s, "Nova", &all).map(|x| x.map(|x| x.setting()));
        assert_eq!(r(&p, ""), Ok(Some("claude".into())), "the first installed");
        p.default = "grok".into();
        assert_eq!(r(&p, ""), Ok(Some("grok".into())), "the default provider");
        p.models.insert("grok".into(), "grok-4.7-fast".into());
        assert_eq!(r(&p, ""), Ok(Some("grok:grok-4.7-fast".into())), "with its default model");
        assert_eq!(r(&p, "codex:o4-mini"), Ok(Some("codex:o4-mini".into())), "a Rivet's own provider and model win");
        assert_eq!(r(&p, "codex"), Ok(Some("codex".into())));
        p.default.clear();
        p.off.insert("claude".into());
        assert_eq!(r(&p, ""), Ok(Some("codex".into())), "an off provider isn't the fallback");
        assert_eq!(p.resolve("", "Nova", &|x| x == Protocol::Claude), Ok(None), "nothing on is installed");
    }

    #[test]
    fn a_provider_turned_off_answers_for_no_rivet_and_says_so() {
        let p = Providers { off: ["claude".to_string()].into(), ..Providers::default() };
        let why = p.resolve("sonnet", "Nova", &all).unwrap_err();
        assert_eq!(why, "Nova uses Claude, which is turned off. Turn it on in Preferences, under Providers, or pick another provider for Nova.");
        let none = Providers { off: ALL.iter().map(|p| id(*p).to_string()).collect(), ..Providers::default() };
        assert!(none.resolve("", "Nova", &all).unwrap_err().starts_with("Every provider is turned off."));
        assert_eq!(Providers::from_old_default("sonnet").default, "claude:sonnet");
        assert_eq!(Providers::from_old_default("grok").default, "grok");
    }
}
