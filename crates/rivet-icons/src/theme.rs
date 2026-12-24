//! Writing the theme: every app's icon, the folders, places and file types, and an
//! `index.theme`, drawn into a new folder beside the old one and swapped in at once, so a
//! program reading the theme never sees it half written. A folder is only ever replaced when
//! its `index.theme` says this wrote it.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::art::Finder;
use crate::colors::{Colors, in_tune};
use crate::drawn::{FILES, FOLDER_COLORS, PLACES, Painter, Place};
use crate::{FOLDER, NAME, Resolved};

/// The line in `index.theme` that marks a folder as written here, with what it was drawn from.
pub const MARK: &str = "X-Rivet-Icons";

/// What was written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    pub dir: PathBuf,
    /// Apps framed from their own artwork, and those drawn with the tile's own mark.
    pub framed: usize,
    pub unframed: usize,
    /// Folders, places and file types.
    pub drawn: usize,
    pub millis: u128,
}

/// The icon names of the installed apps' entries (each once), for apps shown in menus.
pub fn app_icons() -> Vec<String> {
    let mut names: BTreeSet<String> = BTreeSet::new();
    for a in rivet_xdg::launch::all_apps() {
        // An icon given as a path is read from there by every program, never from a theme.
        if !a.icon.is_empty() && !a.icon.starts_with('/') && !a.icon.contains("..") && !a.icon.contains('/') {
            names.insert(a.icon);
        }
    }
    names.into_iter().collect()
}

/// The themes it inherits: the ones asked for (or the one in use before it), then Adwaita and
/// hicolor, only those installed, and never itself.
pub fn inherits(asked: &[String], before: &str) -> Vec<String> {
    let installed = rivet_look::icons::installed_themes();
    let mut out: Vec<String> = Vec::new();
    let wanted = if asked.is_empty() { vec![before.to_string()] } else { asked.to_vec() };
    for n in wanted.into_iter().chain(["Adwaita".into(), "hicolor".into()]) {
        if n.is_empty() || n == FOLDER || out.contains(&n) {
            continue;
        }
        if n == "hicolor" || installed.contains(&n) {
            out.push(n);
        }
    }
    out
}

/// A short text that differs whenever the theme would be drawn differently.
pub fn key(colors: &Colors, r: &Resolved, inherits: &[String], apps: &[String]) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    apps.hash(&mut h);
    format!("1/{}/{}/{}/{:016x}", colors.key(), r.key(), inherits.join(","), h.finish())
}

/// The key a written theme was drawn with, or None when the folder isn't one this wrote.
pub fn written_key(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("index.theme")).ok()?;
    text.lines().find_map(|l| l.strip_prefix(MARK).and_then(|v| v.trim_start().strip_prefix('=')).map(|v| v.trim().to_string()))
}

fn index_theme(inherits: &[String], key: &str) -> String {
    let dirs = ["scalable/apps", "scalable/places", "scalable/mimetypes"];
    let mut t = format!("[Icon Theme]\nName={NAME}\nComment=Apps on matching tiles, in the desktop's colors\nInherits={}\nDirectories={}\nExample=folder\n{MARK}={key}\n", inherits.join(","), dirs.join(","));
    for (d, context) in dirs.iter().zip(["Applications", "Places", "MimeTypes"]) {
        t.push_str(&format!("\n[{d}]\nContext={context}\nSize=128\nMinSize=8\nMaxSize=1024\nType=Scalable\n"));
    }
    t
}

/// Draw the theme into `icons/Rivet-Dynamic` for these apps' icon names.
pub fn write(icons: &Path, colors: &Colors, r: &Resolved, inherits: &[String], apps: &[String]) -> io::Result<Report> {
    let start = Instant::now();
    let dir = icons.join(FOLDER);
    if dir.exists() && written_key(&dir).is_none() {
        return Err(io::Error::other(format!("{} wasn't made by rivet-icons, so it's left as it is", dir.display())));
    }
    std::fs::create_dir_all(icons)?;
    let tmp = icons.join(format!(".{FOLDER}.new-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    for d in ["scalable/apps", "scalable/places", "scalable/mimetypes"] {
        std::fs::create_dir_all(tmp.join(d))?;
    }
    let result = fill(&tmp, colors, r, inherits, apps);
    let mut report = match result {
        Ok(r) => r,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(e);
        }
    };
    std::fs::write(tmp.join("index.theme"), index_theme(inherits, &key(colors, r, inherits, apps)))?;
    // The old theme moves aside and the new one takes its place: two renames.
    let old = icons.join(format!(".{FOLDER}.old-{}", std::process::id()));
    let had = dir.exists();
    if had {
        std::fs::rename(&dir, &old)?;
    }
    if let Err(e) = std::fs::rename(&tmp, &dir) {
        if had {
            let _ = std::fs::rename(&old, &dir);
        }
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(e);
    }
    if had {
        let _ = std::fs::remove_dir_all(&old);
    }
    // The icons folder's date tells GTK's and Rivet's readers to look again.
    touch(icons);
    report.dir = dir;
    report.millis = start.elapsed().as_millis();
    Ok(report)
}

fn touch(dir: &Path) {
    if let Ok(f) = std::fs::File::open(dir) {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
}

fn fill(tmp: &Path, colors: &Colors, r: &Resolved, inherits: &[String], apps: &[String]) -> io::Result<Report> {
    let painter = Painter::new(*colors, *r);
    let mut report = Report::default();
    let places = tmp.join("scalable/places");
    for (name, p) in PLACES {
        std::fs::write(places.join(format!("{name}.svg")), painter.place(*p, None))?;
        report.drawn += 1;
    }
    for (name, hue) in FOLDER_COLORS {
        let fill = match hue {
            Some(h) => in_tune(*h, colors.accent),
            None => crate::colors::mix(colors.quiet(), colors.on_surface, 0.35),
        };
        let fill = if *name == "brown" { crate::colors::shade(fill, -0.35) } else { fill };
        std::fs::write(places.join(format!("folder-{name}.svg")), painter.place(Place::Folder(None), Some(fill)))?;
        std::fs::write(places.join(format!("folder-{name}-open.svg")), painter.place(Place::Open, Some(fill)))?;
        report.drawn += 2;
    }
    let mime = tmp.join("scalable/mimetypes");
    for kind in FILES {
        let svg = painter.file(kind);
        let first = format!("{}.svg", kind.names[0]);
        std::fs::write(mime.join(&first), svg)?;
        for n in &kind.names[1..] {
            std::os::unix::fs::symlink(&first, mime.join(format!("{n}.svg")))?;
        }
        report.drawn += kind.names.len();
    }
    // Apps, on a few threads: each finds and draws its share.
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 8);
    let chunk = apps.len().div_ceil(threads).max(1);
    let dir = tmp.join("scalable/apps");
    let results: Vec<io::Result<(usize, usize)>> = std::thread::scope(|s| {
        let handles: Vec<_> = apps
            .chunks(chunk)
            .map(|share| {
                let (dir, painter) = (&dir, &painter);
                s.spawn(move || -> io::Result<(usize, usize)> {
                    let mut finder = Finder::new(inherits, r.style);
                    let (mut framed, mut unframed) = (0, 0);
                    for icon in share {
                        let found = finder.app(icon);
                        let needs_glyph = !matches!(r.apps, crate::AppStyle::Color | crate::AppStyle::Tinted);
                        let symbolic = if needs_glyph { finder.symbolic(icon) } else { None };
                        if found.is_some() {
                            framed += 1
                        } else {
                            unframed += 1
                        }
                        std::fs::write(dir.join(format!("{icon}.svg")), painter.app(found.as_ref(), symbolic.as_ref()))?;
                    }
                    Ok((framed, unframed))
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap_or_else(|_| Err(io::Error::other("a drawing thread stopped")))).collect()
    });
    for r in results {
        let (f, u) = r?;
        report.framed += f;
        report.unframed += u;
    }
    Ok(report)
}

/// Take the theme away from `icons`, if this wrote it.
pub fn remove(icons: &Path) -> io::Result<Option<PathBuf>> {
    let dir = icons.join(FOLDER);
    if written_key(&dir).is_none() {
        return Ok(None);
    }
    std::fs::remove_dir_all(&dir)?;
    touch(icons);
    Ok(Some(dir))
}

/// One icon drawn alone, for a preview: an app by its icon name, or a folder, place or file type
/// by its name in the theme.
pub fn preview(finder: &mut Finder, painter: &Painter, name: &str) -> String {
    if let Some((_, p)) = PLACES.iter().find(|(n, _)| *n == name) {
        return painter.place(*p, None);
    }
    if let Some(k) = FILES.iter().find(|k| k.names.contains(&name)) {
        return painter.file(k);
    }
    let found = finder.app(name);
    let symbolic = if matches!(painter.r.apps, crate::AppStyle::Color | crate::AppStyle::Tinted) { None } else { finder.symbolic(name) };
    painter.app(found.as_ref(), symbolic.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Options;
    use rivet_look::style::Style;

    #[test]
    fn writes_swaps_and_removes_only_its_own() {
        let icons = std::env::temp_dir().join(format!("rivet-icons-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&icons);
        let colors = Colors::from_palette(None);
        let r = Options::default().resolve(Style::Modern);
        let apps = vec!["rivet-files".to_string(), "no-such-app-icon".to_string()];
        let rep = write(&icons, &colors, &r, &["hicolor".into()], &apps).unwrap();
        assert_eq!((rep.framed, rep.unframed), (1, 1));
        let dir = icons.join(FOLDER);
        assert!(dir.join("scalable/apps/rivet-files.svg").is_file());
        assert!(dir.join("scalable/mimetypes/image-png.svg").is_file(), "a link to image-x-generic");
        assert!(dir.join("scalable/places/folder-red.svg").is_file());
        assert_eq!(written_key(&dir), Some(key(&colors, &r, &["hicolor".into()], &apps)));
        // Again, in Retro: swapped in place, nothing left beside it.
        write(&icons, &colors, &Options::default().resolve(Style::Retro), &["hicolor".into()], &apps).unwrap();
        assert_eq!(std::fs::read_dir(&icons).unwrap().count(), 1);
        assert!(remove(&icons).unwrap().is_some());
        // A folder of the same name that isn't ours is never written over.
        std::fs::create_dir_all(icons.join(FOLDER)).unwrap();
        std::fs::write(icons.join(FOLDER).join("index.theme"), "[Icon Theme]\nName=Someone's\n").unwrap();
        assert!(write(&icons, &colors, &r, &[], &apps).is_err());
        assert!(remove(&icons).unwrap().is_none());
        let _ = std::fs::remove_dir_all(&icons);
    }
}
