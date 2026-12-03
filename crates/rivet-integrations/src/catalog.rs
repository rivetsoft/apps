//! The integrations library: every integration Riveting offers, from one file, `catalog` beside
//! this crate, compiled in. The window shows it as a library; Rivet Cloud's web app will show the
//! same file. Each entry says how the person gets in and what runs its tools.

/// How the person gets in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Auth {
    /// A key, typed into the secure form.
    #[default]
    ApiKey,
    /// Signing in through an OAuth app.
    OAuth,
    /// The MCP server's own sign-in.
    McpOAuth,
    None,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub category: String,
    /// One sentence: what a Rivet can reach through it.
    pub about: String,
    pub auth: Auth,
    /// Whose OAuth app it signs in through, for [Auth::OAuth].
    pub app: String,
    /// What runs its tools: `mcp`, `account`, `api`, `local-mcp` or `activepieces`.
    pub engine: String,
    /// The MCP server's address. Empty when the person types one in.
    pub address: String,
    /// `cloud` when it only works with a Rivet Cloud server paired.
    pub needs: String,
    /// What the key is called, and one sentence on where to get it.
    pub key: String,
    pub key_help: String,
    /// One sentence the person needs before adding it, or empty.
    pub note: String,
    /// The tile's color, as `#rrggbb`.
    pub color: String,
}

/// Whether an entry can be added here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ready {
    Yes,
    /// It needs a Rivet Cloud server, and none is paired.
    NeedsCloud,
}

impl Entry {
    /// Whether it can be added, given whether a Rivet Cloud server is paired.
    pub fn ready(&self, cloud: bool) -> Ready {
        if self.needs == "cloud" && !cloud { Ready::NeedsCloud } else { Ready::Yes }
    }

    /// The person types the address in.
    pub fn asks_address(&self) -> bool {
        self.address.is_empty() && self.needs != "cloud" && (self.engine == "mcp" || self.engine == crate::api::SOURCE)
    }

    /// What its key is called inside a sentence: "the access token", "the API key". Words
    /// written in capitals, such as API, keep them.
    pub fn key_in_sentence(&self) -> String {
        self.key.split(' ').map(|w| if w.chars().filter(char::is_ascii_uppercase).count() > 1 { w.to_string() } else { w.to_lowercase() }).collect::<Vec<_>>().join(" ")
    }

    /// Up to two letters for its tile.
    pub fn letters(&self) -> String {
        let words: Vec<&str> = self.name.split_whitespace().filter(|w| w.chars().next().is_some_and(char::is_alphanumeric)).collect();
        match words.as_slice() {
            [] => "?".into(),
            [one] => one.chars().take(2).collect(),
            [.., last] if words[0].eq_ignore_ascii_case("your") => last.chars().take(2).collect(),
            [first, second, ..] => [first.chars().next(), second.chars().next()].into_iter().flatten().collect(),
        }
    }

    /// The tile's color as red, green and blue.
    pub fn rgb(&self) -> [u8; 3] {
        let hex = self.color.trim_start_matches('#');
        let byte = |i: usize| hex.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok()).unwrap_or(0x55);
        [byte(0), byte(2), byte(4)]
    }

    /// Whether it matches what's typed in the library's search.
    pub fn matches(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        q.is_empty() || [&self.name, &self.category, &self.about].iter().any(|s| s.to_lowercase().contains(&q))
    }
}

const FILE: &str = include_str!("../catalog");

/// Every entry, in the file's order.
pub fn all() -> Vec<Entry> {
    parse(FILE)
}

/// The entry with this id.
pub fn get(id: &str) -> Option<Entry> {
    all().into_iter().find(|e| e.id == id)
}

/// The categories, in the order their first entry comes.
pub fn categories(entries: &[Entry]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for e in entries {
        if !out.contains(&e.category) {
            out.push(e.category.clone());
        }
    }
    out
}

fn parse(text: &str) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(id) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            out.push(Entry { id: id.to_string(), ..Default::default() });
            continue;
        }
        let (Some(e), Some((k, v))) = (out.last_mut(), line.split_once('=')) else { continue };
        let v = v.to_string();
        match k {
            "name" => e.name = v,
            "category" => e.category = v,
            "about" => e.about = v,
            "auth" => {
                e.auth = match v.as_str() {
                    "oauth" => Auth::OAuth,
                    "mcp_oauth" => Auth::McpOAuth,
                    "none" => Auth::None,
                    _ => Auth::ApiKey,
                }
            }
            "app" => e.app = v,
            "engine" => e.engine = v,
            "address" => e.address = v,
            "needs" => e.needs = v,
            "key" => e.key = v,
            "key_help" => e.key_help = v,
            "note" => e.note = v,
            "color" => e.color = v,
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_is_whole() {
        let all = all();
        assert!(all.len() >= 5);
        for e in &all {
            assert!(crate::record::safe_id(&e.id), "{}", e.id);
            assert!(!e.name.is_empty() && !e.category.is_empty() && e.about.ends_with('.') && e.color.len() == 7, "{e:?}");
            assert_eq!(all.iter().filter(|x| x.id == e.id).count(), 1, "{} twice", e.id);
            assert!(crate::record::SOURCES.contains(&e.engine.as_str()), "{} has an engine this version can't run", e.id);
            if e.auth == Auth::ApiKey {
                assert!(!e.key.is_empty() && e.key_help.ends_with('.'), "{e:?}");
            }
            assert!(e.note.is_empty() || e.note.ends_with('.'), "{e:?}");
            if !e.address.is_empty() {
                assert!(e.address.starts_with("https://"), "{e:?}");
            }
        }
    }

    #[test]
    fn rivet_cloud_waits_for_a_server_and_the_rest_dont() {
        assert_eq!(get("rivet-cloud").unwrap().ready(false), Ready::NeedsCloud);
        assert_eq!(get("rivet-cloud").unwrap().ready(true), Ready::Yes);
        assert_eq!(get("github").unwrap().ready(false), Ready::Yes);
        assert!(get("api").unwrap().asks_address() && !get("local-mcp").unwrap().asks_address());
        assert!(get("mcp").unwrap().asks_address() && !get("rivet-cloud").unwrap().asks_address() && !get("1password").unwrap().asks_address());
        let ap = get("activepieces").unwrap();
        assert_eq!((ap.ready(false), ap.ready(true), ap.asks_address(), ap.auth), (Ready::NeedsCloud, Ready::Yes, false, Auth::McpOAuth), "its address comes from the server");
    }

    #[test]
    fn tiles_and_search() {
        let e = |name: &str| Entry { name: name.into(), ..Default::default() };
        assert_eq!((e("GitHub").letters(), e("Hugging Face").letters(), e("Your Rivet Cloud").letters()), ("Gi".into(), "HF".into(), "Cl".into()));
        assert_eq!(get("stripe").unwrap().rgb(), [0x63, 0x5b, 0xff]);
        assert!(get("stripe").unwrap().matches("payments") && get("stripe").unwrap().matches("FIN") && !get("stripe").unwrap().matches("issues"));
        assert_eq!((get("composio").unwrap().key_in_sentence(), get("github").unwrap().key_in_sentence()), ("API key".to_string(), "personal access token".to_string()));
    }
}
