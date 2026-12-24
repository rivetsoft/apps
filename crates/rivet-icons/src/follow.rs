//! Keeping the theme in step with the desktop: a thread that looks at the colors, the style, the
//! choices and the installed apps every two seconds, and draws the theme again once a change
//! has settled (the same for two looks in a row, so a wallpaper's burst of new color files
//! draws it once). While the theme is on it's the desktop's icon theme, for GTK, Qt and Rivet's
//! apps alike; turned off, the theme in use before it comes back.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use rivet_look::style::Style;
use rivet_xdg::places;

use crate::colors::Colors;
use crate::theme::{self, Report};
use crate::{FOLDER, Options};

/// What the theme is drawn from, read on each look.
#[derive(Clone, Debug, PartialEq)]
pub struct Inputs {
    pub options: Options,
    pub colors: Colors,
    pub style: Style,
}

impl Inputs {
    /// The person's choices, and the desktop's colors and style now (the colors only read while
    /// it's on, so a look while it's off costs one small file).
    pub fn desktop() -> Inputs {
        let options = Options::load();
        let colors = if options.on { Colors::desktop() } else { Colors::from_palette(None) };
        Inputs { options, colors, style: rivet_look::style::desktop() }
    }
}

/// A second name for the theme, a link to its folder, worn for a moment by [`reload`].
const RELOAD: &str = "Rivet-Dynamic-reload";

static DRAWN: AtomicU64 = AtomicU64::new(0);

/// How many times the theme has been drawn in this program: a change tells a window holding its
/// icons to read them again.
pub fn generation() -> u64 {
    DRAWN.load(Ordering::Relaxed)
}

/// The `icons` folder in the person's data folder, where the theme is written.
pub fn icons_home() -> PathBuf {
    places::data_home().join("icons")
}

/// Follow the desktop on a thread of its own, drawing into `icons`. With `desktop`, the theme
/// is made the desktop's icon theme while it's on, and the one before it is given back when
/// it's turned off. `drawn` is told each time the theme has been drawn.
pub fn start(icons: PathBuf, read: impl Fn() -> Inputs + Send + 'static, desktop: bool, drawn: impl Fn(&Report) + Send + 'static) {
    let _ = std::thread::Builder::new().name("rivet-icons".into()).spawn(move || run(&icons, read, desktop, drawn, None));
}

/// The loop itself; `ticks` stops it after that many looks (for checks).
pub fn run(icons: &Path, read: impl Fn() -> Inputs, desktop: bool, drawn: impl Fn(&Report), ticks: Option<usize>) {
    let mut settled: Option<String> = None;
    let mut applied = false;
    let mut apps: Option<(Vec<Option<SystemTime>>, Vec<String>)> = None;
    let mut n = 0usize;
    loop {
        if ticks.is_some_and(|t| n >= t) {
            return;
        }
        if n > 0 {
            std::thread::sleep(if ticks.is_some() { Duration::from_millis(10) } else { Duration::from_secs(2) });
        }
        n += 1;
        let Inputs { mut options, colors, style } = read();
        if !options.on {
            settled = None;
            if desktop && applied {
                applied = false;
                if [FOLDER, RELOAD].contains(&current().as_str()) {
                    set_desktop(if options.before.is_empty() { "Adwaita" } else { &options.before });
                }
            }
            continue;
        }
        // The apps are listed again only when an applications folder changed.
        let dates = app_dates();
        let list = match &apps {
            Some((d, l)) if *d == dates => l.clone(),
            _ => {
                let l = theme::app_icons();
                apps = Some((dates, l.clone()));
                l
            }
        };
        if desktop && !applied {
            let now = current();
            if now != FOLDER && now != RELOAD && now != options.before && !now.is_empty() {
                options.before = now;
                if let Err(e) = (Options { before: options.before.clone(), ..Options::load() }).save() {
                    eprintln!("rivet-icons: couldn't keep the icon theme in use before: {e}");
                }
            }
        }
        let r = options.resolve(style);
        let inherits = theme::inherits(&options.inherits, &options.before);
        let key = theme::key(&colors, &r, &inherits, &list);
        if theme::written_key(&icons.join(FOLDER)).as_deref() != Some(key.as_str()) {
            if settled.as_deref() != Some(key.as_str()) {
                settled = Some(key);
                continue;
            }
            match theme::write(icons, &colors, &r, &inherits, &list) {
                Ok(rep) => {
                    DRAWN.fetch_add(1, Ordering::Relaxed);
                    drawn(&rep);
                    if desktop && current() == FOLDER {
                        reload(icons);
                    }
                }
                Err(e) => {
                    eprintln!("rivet-icons: couldn't draw the icon theme: {e}");
                    continue;
                }
            }
        }
        if desktop && !applied {
            applied = true;
            if current() != FOLDER {
                set_desktop(FOLDER);
            }
        }
    }
}

fn app_dates() -> Vec<Option<SystemTime>> {
    let mut dirs = vec![places::data_home().join("applications")];
    let dd = std::env::var("XDG_DATA_DIRS").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    dirs.extend(dd.split(':').filter(|d| !d.is_empty()).map(|d| PathBuf::from(d).join("applications")));
    dirs.iter().map(|d| std::fs::metadata(d).and_then(|m| m.modified()).ok()).collect()
}

/// The desktop's icon theme now.
pub fn current() -> String {
    rivet_look::icons::detect_system_theme()
}

/// Have GTK windows that are already open take up a theme drawn again. GTK looks at a theme's
/// folder only when something asks it for an icon, but it loads every icon afresh when the
/// desktop's theme changes name. So the desktop names it by its second name, which looks the
/// same, and then by its own again. Only when GNOME's setting names it: another theme chosen
/// there is left alone.
pub fn reload(icons: &Path) {
    if which("gsettings") {
        // GTK takes two changes made together for none.
        reload_with(icons, get_gsettings, set_gsettings, Duration::from_millis(500));
    }
}

fn reload_with(icons: &Path, get: impl Fn() -> Option<String>, set: impl Fn(&str), pause: Duration) {
    // The second name left by a reload that was cut short counts as the theme's own.
    if !get().is_some_and(|now| now == FOLDER || now == RELOAD) {
        return;
    }
    let alias = icons.join(RELOAD);
    if alias.is_symlink() {
        let _ = std::fs::remove_file(&alias);
    }
    if let Err(e) = std::os::unix::fs::symlink(FOLDER, &alias) {
        eprintln!("rivet-icons: couldn't have open windows load the new icons: {e}");
        return;
    }
    set(RELOAD);
    std::thread::sleep(pause);
    set(FOLDER);
    let _ = std::fs::remove_file(&alias);
}

fn get_gsettings() -> Option<String> {
    let out = std::process::Command::new("gsettings").args(["get", "org.gnome.desktop.interface", "icon-theme"]).stderr(std::process::Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().trim_matches('\'').to_string())
}

fn set_gsettings(name: &str) {
    let _ = std::process::Command::new("gsettings").args(["set", "org.gnome.desktop.interface", "icon-theme", name]).stderr(std::process::Stdio::null()).status();
}

/// Make `name` the desktop's icon theme everywhere it's kept: GNOME's setting (which running
/// GTK apps follow), GTK's settings files, and KDE's and qt6ct's and qt5ct's where they're used.
pub fn set_desktop(name: &str) {
    let c = places::config_home();
    if which("gsettings") {
        set_gsettings(name);
    }
    set_line(&c.join("gtk-3.0/settings.ini"), "Settings", "gtk-icon-theme-name", name, true);
    set_line(&c.join("gtk-4.0/settings.ini"), "Settings", "gtk-icon-theme-name", name, false);
    set_line(&c.join("kdeglobals"), "Icons", "Theme", name, false);
    for qt in ["qt6ct/qt6ct.conf", "qt5ct/qt5ct.conf"] {
        set_line(&c.join(qt), "Appearance", "icon_theme", name, false);
    }
}

fn which(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
}

/// Set `key` in `[section]` of an INI file, keeping every other line. A file that isn't there
/// is made only when `make`.
fn set_line(path: &Path, section: &str, key: &str, value: &str, make: bool) {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) if make => String::new(),
        Err(_) => return,
    };
    let new = with_line(&text, section, key, value);
    if new == text {
        return;
    }
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let tmp = path.with_extension("rivet-icons.tmp");
    if std::fs::write(&tmp, &new).is_ok() && std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

pub fn with_line(text: &str, section: &str, key: &str, value: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let (mut inside, mut found, mut seen_section) = (false, false, false);
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            if inside && !found {
                let at = out.iter().rposition(|l| !l.trim().is_empty()).map_or(0, |i| i + 1);
                out.insert(at, format!("{key}={value}"));
                found = true;
            }
            inside = t == format!("[{section}]");
            seen_section |= inside;
        } else if inside && !found && t.split_once('=').is_some_and(|(k, _)| k.trim() == key) {
            out.push(format!("{key}={value}"));
            found = true;
            continue;
        }
        out.push(line.to_string());
    }
    if inside && !found {
        out.push(format!("{key}={value}"));
    } else if !seen_section {
        if !out.is_empty() && !out.last().is_some_and(|l| l.is_empty()) {
            out.push(String::new());
        }
        out.push(format!("[{section}]"));
        out.push(format!("{key}={value}"));
    }
    let mut s = out.join("\n");
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_one_line_and_keeps_the_rest() {
        let t = "[Settings]\ngtk-theme-name=Adwaita\ngtk-icon-theme-name=Papirus\n\n[Other]\na=b\n";
        assert_eq!(with_line(t, "Settings", "gtk-icon-theme-name", "Rivet-Dynamic"), "[Settings]\ngtk-theme-name=Adwaita\ngtk-icon-theme-name=Rivet-Dynamic\n\n[Other]\na=b\n");
        assert_eq!(with_line("[Settings]\ngtk-theme-name=Adwaita\n\n[Other]\n", "Settings", "gtk-icon-theme-name", "X"), "[Settings]\ngtk-theme-name=Adwaita\ngtk-icon-theme-name=X\n\n[Other]\n");
        assert_eq!(with_line("", "Icons", "Theme", "X"), "[Icons]\nTheme=X\n");
        assert_eq!(with_line("[General]\nx=1\n", "Icons", "Theme", "X"), "[General]\nx=1\n\n[Icons]\nTheme=X\n");
    }

    #[test]
    fn reloading_names_the_same_theme_twice() {
        let icons = std::env::temp_dir().join(format!("rivet-icons-reload-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&icons);
        std::fs::create_dir_all(icons.join(FOLDER)).unwrap();
        std::fs::write(icons.join(FOLDER).join("index.theme"), "new").unwrap();
        let named = std::cell::RefCell::new(Vec::new());
        let set = |name: &str| named.borrow_mut().push((name.to_string(), std::fs::read_to_string(icons.join(name).join("index.theme")).unwrap()));
        reload_with(&icons, || Some(FOLDER.into()), set, Duration::ZERO);
        assert_eq!(*named.borrow(), [(RELOAD.to_string(), "new".to_string()), (FOLDER.to_string(), "new".to_string())]);
        assert!(!icons.join(RELOAD).is_symlink(), "the second name doesn't stay");
        // A cut-short reload is finished; another theme, or no GNOME setting, is left alone.
        named.borrow_mut().clear();
        reload_with(&icons, || Some(RELOAD.into()), set, Duration::ZERO);
        assert_eq!(named.borrow().last().map(|(n, _)| n.as_str()), Some(FOLDER));
        for other in [Some("Papirus".to_string()), None] {
            named.borrow_mut().clear();
            reload_with(&icons, || other.clone(), set, Duration::ZERO);
            assert!(named.borrow().is_empty(), "{other:?} was changed");
        }
        let _ = std::fs::remove_dir_all(&icons);
    }

    #[test]
    fn draws_once_a_change_settles() {
        let icons = std::env::temp_dir().join(format!("rivet-icons-follow-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&icons);
        let count = std::cell::Cell::new(0);
        let inputs = || Inputs { options: Options { on: true, inherits: vec!["hicolor".into()], ..Options::default() }, colors: Colors::from_palette(None), style: Style::Glass };
        run(&icons, inputs, false, |_| count.set(count.get() + 1), Some(4));
        assert_eq!(count.get(), 1, "drawn on the second look, then left alone");
        assert!(icons.join(FOLDER).join("index.theme").is_file());
        let off = || Inputs { options: Options::default(), colors: Colors::from_palette(None), style: Style::Glass };
        run(&icons, off, false, |_| count.set(count.get() + 1), Some(3));
        assert_eq!(count.get(), 1);
        let _ = std::fs::remove_dir_all(&icons);
    }
}
