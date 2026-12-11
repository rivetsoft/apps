//! The integrations library: every integration Riveting offers, from one file, `catalog` beside
//! this crate, compiled in. The window shows it as a library; Burrow Bubble's web app will show the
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
    /// `cloud` when it only works with a Burrow Bubble server paired.
    pub needs: String,
    /// What the key is called, and one sentence on where to get it.
    pub key: String,
    pub key_help: String,
    /// One sentence the person needs before adding it, or empty.
    pub note: String,
    /// The tile's color, as `#rrggbb`.
    pub color: String,
    /// Its service's mark: a file in `icons/` beside this crate, named without `.svg`. Empty
    /// for a tile with its letters.
    pub icon: String,
}

include!(concat!(env!("OUT_DIR"), "/icons.rs"));

/// A tile's colors: its fill, and the mark or letters drawn on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    pub fill: [u8; 3],
    pub ink: [u8; 3],
}

/// The dark tile a light brand color is drawn on, as the mark, so it stays readable.
const DARK_TILE: [u8; 3] = [0x1c, 0x1b, 0x22];

/// The SVG of a mark in `icons/`, by its file name without `.svg`.
pub fn icon(name: &str) -> Option<&'static str> {
    ICONS.iter().find(|(n, _)| *n == name).map(|(_, svg)| *svg)
}

/// Whether an entry can be added here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ready {
    Yes,
    /// It needs a Burrow Bubble server, and none is paired.
    NeedsCloud,
}

impl Entry {
    /// Whether it can be added, given whether a Burrow Bubble server is paired.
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

    /// Its mark's SVG, a single shape drawn in one color, when it has one.
    pub fn mark(&self) -> Option<&'static str> {
        icon(&self.icon)
    }

    /// Its tile: a white mark on its color, or, where white wouldn't read on a light color, the
    /// mark in its color on a dark tile. A tile with letters keeps its color.
    pub fn tile(&self) -> Tile {
        let fill = self.rgb();
        let lum = |c: [u8; 3]| {
            let lin = |v: u8| {
                let s = f32::from(v) / 255.0;
                if s <= 0.039_28 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
        };
        let white_contrast = 1.05 / (lum(fill) + 0.05);
        match (self.mark().is_some(), white_contrast >= 2.2) {
            (_, true) => Tile { fill, ink: [0xff; 3] },
            (true, false) => Tile { fill: DARK_TILE, ink: fill },
            (false, false) => Tile { fill, ink: [0x24, 0x12, 0x1b] },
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
    // Burrow Bubble's entry was rivet-cloud, and integrations added then still name it so.
    let id = if id == "rivet-cloud" { "burrow-bubble" } else { id };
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
            "icon" => e.icon = v,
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
    fn every_icon_is_there_and_used() {
        let all = all();
        for e in all.iter().filter(|e| !e.icon.is_empty()) {
            let svg = e.mark().unwrap_or_else(|| panic!("{} names icons/{}.svg, which isn't there", e.id, e.icon));
            assert!(svg.starts_with("<svg") && svg.contains("viewBox=\"0 0 24 24\"") && !svg.contains("fill="), "icons/{}.svg should be a Simple Icons mark, unchanged", e.icon);
        }
        for (name, _) in ICONS {
            assert!(all.iter().any(|e| e.icon == *name), "icons/{name}.svg isn't used by any entry");
        }
        let lettered: Vec<&str> = all.iter().filter(|e| e.mark().is_none()).map(|e| e.id.as_str()).collect();
        assert_eq!(lettered, ["composio", "activepieces", "canva", "monday", "burrow-bubble", "api"], "an entry without a mark should be listed in icons/NOTICE");
    }

    #[test]
    fn marks_read_on_their_tiles() {
        assert_eq!(get("github").unwrap().tile(), Tile { fill: [0x24, 0x29, 0x2f], ink: [0xff; 3] });
        assert_eq!(get("neon").unwrap().tile(), Tile { fill: DARK_TILE, ink: [0x00, 0xe5, 0x99] }, "white doesn't read on Neon's green");
        assert_eq!(get("canva").unwrap().tile().fill, get("canva").unwrap().rgb(), "letters keep their tile's color");
    }

    #[test]
    fn burrow_bubble_waits_for_a_server_and_the_rest_dont() {
        assert_eq!(get("burrow-bubble").unwrap().ready(false), Ready::NeedsCloud);
        assert_eq!(get("burrow-bubble").unwrap().ready(true), Ready::Yes);
        assert_eq!(get("rivet-cloud").unwrap().id, "burrow-bubble", "an integration added while it was Rivet Cloud");
        assert_eq!(get("github").unwrap().ready(false), Ready::Yes);
        assert!(get("api").unwrap().asks_address() && !get("local-mcp").unwrap().asks_address());
        assert!(get("mcp").unwrap().asks_address() && !get("burrow-bubble").unwrap().asks_address() && !get("1password").unwrap().asks_address());
        let ap = get("activepieces").unwrap();
        assert_eq!((ap.ready(false), ap.ready(true), ap.asks_address(), ap.auth), (Ready::NeedsCloud, Ready::Yes, false, Auth::McpOAuth), "its address comes from the server");
    }

    #[test]
    fn tiles_and_search() {
        let e = |name: &str| Entry { name: name.into(), ..Default::default() };
        assert_eq!((e("GitHub").letters(), e("Hugging Face").letters(), e("Your Burrow").letters()), ("Gi".into(), "HF".into(), "Cl".into()));
        assert_eq!(get("stripe").unwrap().rgb(), [0x63, 0x5b, 0xff]);
        assert!(get("stripe").unwrap().matches("payments") && get("stripe").unwrap().matches("FIN") && !get("stripe").unwrap().matches("issues"));
        assert_eq!((get("composio").unwrap().key_in_sentence(), get("github").unwrap().key_in_sentence()), ("API key".to_string(), "personal access token".to_string()));
    }
}
