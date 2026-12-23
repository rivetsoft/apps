//! A cursor theme from a plugin: a folder in the plugin with one SVG per cursor and a
//! `cursors.conf` naming them, added by a `cursor.ID=softcore|Name|FOLDER` line in its
//! `plugin.conf`. It runs nothing, so it needs no program and no permissions.
//!
//! ```ini
//! # NAME=FILE|X,Y: the cursor's picture and its hot spot, in the SVG's own width and height
//! default=default.svg|4.5,2.5
//! pointer=pointer.svg|9.3,2.2
//! # NAME=FILE FILE…|X,Y|MS: frames, each shown MS milliseconds
//! wait=wait-1.svg wait-2.svg wait-3.svg wait-4.svg|12,12|90
//! # NAME=@OTHER: the same picture as another
//! e-resize=@ew-resize
//! # drawn without smoothing, in whole pixels (as Rivet Retro's are)
//! crisp=true
//! ```
//!
//! Names are CSS's (`default`, `pointer`, `text`, `ew-resize`…). One a theme leaves out is
//! looked for under the name it's an alias of ([crate::ALIASES]), then as `default`.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

/// The file in the folder that names its cursors.
pub const CONF: &str = "cursors.conf";

/// The largest SVG read, so a broken file can't take the compositor's memory.
const MOST: u64 = 512 * 1024;

#[derive(Clone, Debug, PartialEq)]
enum Spec {
    /// Its frames (one for a still cursor), hot spot and milliseconds a frame.
    Files(Vec<PathBuf>, (f32, f32), u32),
    Same(String),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Folder {
    cursors: HashMap<String, Spec>,
    pub crisp: bool,
}

impl Folder {
    pub fn open(dir: &Path) -> Option<Folder> {
        Some(Folder::parse(dir, &std::fs::read_to_string(dir.join(CONF)).ok()?))
    }

    pub fn parse(dir: &Path, text: &str) -> Folder {
        let mut f = Folder::default();
        for line in text.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            if k == "crisp" {
                f.crisp = v == "true";
                continue;
            }
            if k.is_empty() {
                continue;
            }
            if let Some(other) = v.strip_prefix('@') {
                f.cursors.insert(k.to_string(), Spec::Same(other.trim().to_string()));
                continue;
            }
            let mut parts = v.split('|');
            let files: Vec<&str> = parts.next().unwrap_or("").split_whitespace().collect();
            let hot = parts.next().and_then(|h| h.split_once(',')).and_then(|(x, y)| Some((x.trim().parse().ok()?, y.trim().parse().ok()?))).unwrap_or((0.0, 0.0));
            let delay = parts.next().and_then(|d| d.trim().parse::<u32>().ok()).unwrap_or(100);
            let inside = |rel: &str| Path::new(rel).components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
            if !files.is_empty() && files.len() <= 64 && files.iter().all(|r| inside(r)) {
                f.cursors.insert(k.to_string(), Spec::Files(files.iter().map(|r| dir.join(r)).collect(), hot, delay));
            }
        }
        f
    }

    /// The names it has a picture for.
    pub fn names(&self) -> Vec<&str> {
        let mut n: Vec<&str> = self.cursors.keys().map(String::as_str).collect();
        n.sort();
        n
    }

    /// A cursor's first frame as SVG, and its hot spot.
    pub fn svg(&self, name: &str) -> Option<(String, (f32, f32))> {
        self.frames(name).and_then(|(mut f, hot, _)| (!f.is_empty()).then(|| (f.swap_remove(0), hot)))
    }

    /// A cursor's frames as SVG, its hot spot and the milliseconds a frame shows.
    pub fn frames(&self, name: &str) -> Option<(Vec<String>, (f32, f32), u32)> {
        let mut name = name;
        for _ in 0..4 {
            match self.cursors.get(name)? {
                Spec::Same(other) => name = other,
                Spec::Files(paths, hot, delay) => {
                    let read = |p: &PathBuf| (std::fs::metadata(p).ok()?.len() <= MOST).then(|| std::fs::read_to_string(p).ok()).flatten();
                    let svgs: Vec<String> = paths.iter().map(read).collect::<Option<_>>()?;
                    return Some((svgs, *hot, *delay));
                }
            }
        }
        None
    }
}

/// A cursor theme a plugin adds.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginTheme {
    /// `PLUGIN/ID`.
    pub id: String,
    pub name: String,
    /// The plugin's name.
    pub plugin: String,
    pub dir: PathBuf,
}

/// The cursor themes the installed plugins add for Softcore. Choosing one is what turns it on:
/// a theme is pictures and runs nothing, so it doesn't wait for the plugin's switch.
pub fn plugins() -> Vec<PluginTheme> {
    let mut out = Vec::new();
    for m in rivet_ext::places::scan(&rivet_ext::places::dirs()) {
        for c in m.cursors.iter().filter(|c| c.apps.iter().any(|a| a == "softcore")) {
            out.push(PluginTheme { id: format!("{}/{}", m.id, c.id), name: c.name.clone(), plugin: m.name.clone(), dir: c.dir.clone() });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_folder() {
        let t = std::env::temp_dir().join(format!("rivet-cursor-folder-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(&t).unwrap();
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><rect x="2" y="2" width="20" height="20" fill="red"/></svg>"#;
        std::fs::write(t.join("arrow.svg"), svg).unwrap();
        std::fs::write(t.join(CONF), "# mine\ndefault=arrow.svg|2,2\npointer=@default\nwait=arrow.svg arrow.svg|1,1|80\nescape=../../etc/passwd|0,0\ncrisp=true\n").unwrap();
        let f = Folder::open(&t).unwrap();
        assert!(f.crisp);
        assert_eq!(f.names(), ["default", "pointer", "wait"]);
        let (frames, hot, delay) = f.frames("wait").unwrap();
        assert_eq!((frames.len(), hot, delay), (2, (1.0, 1.0), 80));
        assert_eq!(f.svg("pointer").unwrap().1, (2.0, 2.0));
        let img = crate::render(&f.svg("default").unwrap().0, (2.0, 2.0), 48, false).unwrap();
        // 32 units to 48 pixels: the hot spot at 3, the square's inside red and opaque.
        assert_eq!((img.width, img.hot), (48, (3, 3)));
        assert_eq!(&img.pixels[((10 * 48 + 10) * 4) as usize..((10 * 48 + 10) * 4 + 4) as usize], &[0, 0, 255, 255]);
        let _ = std::fs::remove_dir_all(&t);
    }
}
