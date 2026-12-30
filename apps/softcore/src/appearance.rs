//! The desktop's appearance for apps that aren't Rivet's: `org.freedesktop.impl.portal.Settings`,
//! answered by `softcore portal`. GTK 4, libadwaita, Qt, Firefox and Electron apps ask
//! xdg-desktop-portal whether to be dark, which accent to use and whether to raise the
//! contrast, and change when told the answer changed.
//!
//! The answers come from where Rivet's own apps and Softcore's panels take theirs: the light or
//! dark choice is Softcore's `theme` setting, and with `system` the desktop's GTK settings
//! (dark when they don't say, as in Rivet); the accent is the desktop's generated colors when
//! they are followed (~/.config/rivet/colors.css, then the GTK color files), else `accent`.
//!
//! Apps that read GNOME's settings through the portal (GTK 4, libadwaita, Firefox, Chromium,
//! Electron) get those keys from here too (`Desktop`), from Rivet's own settings: the font and
//! text size Rivet Shell's Appearance page sets, Softcore's cursor, the shell's clock, and the
//! GTK theme, icon theme and title bar buttons Rivet writes to GTK's settings files. So no other
//! desktop's backend is needed for them.

use std::collections::HashMap;

use zbus::object_server::SignalEmitter;
use zbus::zvariant::{OwnedValue, Value};

pub const NAMESPACE: &str = "org.freedesktop.appearance";

/// What apps are told, in the portal's terms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appearance {
    /// 1: prefer dark, 2: prefer light (0, no preference, is never said: Rivet always has one).
    pub color_scheme: u32,
    /// Red, green and blue from 0 to 1.
    pub accent: (f64, f64, f64),
    /// 1: higher contrast.
    pub contrast: u32,
    /// 1: things should appear and go at once.
    pub reduced_motion: u32,
}

impl Appearance {
    pub fn now() -> Appearance {
        let c = softcore_settings::Config::load();
        let dark = match c.theme {
            softcore_settings::Theme::Dark => true,
            softcore_settings::Theme::Light => false,
            softcore_settings::Theme::System => rivet_look::palette::prefers_dark(),
        };
        let (palette, _) = rivet_look::palette::load();
        let accent = rivet_look::palette::shown(palette.as_ref(), c.follow_desktop_colors).and_then(|p| p.accent).map(|a| [a.r(), a.g(), a.b()]).unwrap_or(c.accent);
        let f = |v: u8| v as f64 / 255.0;
        Appearance { color_scheme: if dark { 1 } else { 2 }, accent: (f(accent[0]), f(accent[1]), f(accent[2])), contrast: high_contrast() as u32, reduced_motion: !rivet_look::palette::animations_enabled() as u32 }
    }

    /// Each key and its value.
    pub fn values(&self) -> [(&'static str, OwnedValue); 4] {
        [("color-scheme", OwnedValue::from(self.color_scheme)), ("accent-color", owned(Value::from(self.accent))), ("contrast", OwnedValue::from(self.contrast)), ("reduced-motion", OwnedValue::from(self.reduced_motion))]
    }
}

pub const GNOME_INTERFACE: &str = "org.gnome.desktop.interface";
pub const GNOME_WM: &str = "org.gnome.desktop.wm.preferences";
pub const GNOME_A11Y: &str = "org.gnome.desktop.a11y.interface";

/// What apps that read GNOME's settings are told, besides the appearance.
#[derive(Clone, Debug, PartialEq)]
pub struct Desktop {
    /// "Family Size", as GNOME writes it.
    pub font: String,
    pub mono_font: String,
    pub cursor_theme: String,
    pub cursor_size: i32,
    pub clock_24h: bool,
    pub gtk_theme: String,
    pub icon_theme: String,
    /// GTK's title bar buttons, as `appmenu:minimize,maximize,close`.
    pub button_layout: String,
}

/// A value from GTK's settings files, which Rivet writes the icon theme and the title bar
/// buttons to: GTK 4's first, then GTK 3's.
fn gtk_setting(key: &str) -> Option<String> {
    let c = rivet_xdg::places::config_home();
    ["gtk-4.0/settings.ini", "gtk-3.0/settings.ini"].iter().filter_map(|f| std::fs::read_to_string(c.join(f)).ok()).find_map(|t| t.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == key).map(|(_, v)| v.trim().trim_matches('"').to_string()).filter(|v| !v.is_empty()))
}

/// Whether a strftime format shows the hour on a 24-hour clock.
fn is_24h(format: &str) -> bool {
    !["%I", "%l", "%p", "%P", "%r"].iter().any(|f| format.contains(f))
}

impl Desktop {
    pub fn now(c: &softcore_settings::Config) -> Desktop {
        let shell = rivet_xdg::settings::Settings::load("rivet-shell");
        // Rivet Shell's text size, else the desktop's, else 11 points.
        let desktop = rivet_look::fonts::desktop_font_cached();
        let size = Some(shell.value("text_size", 0.0f32)).filter(|s| *s > 0.0).or(desktop.as_ref().map(|(_, s)| *s)).unwrap_or(11.0);
        let family = shell.get("font").filter(|f| !f.is_empty()).map(str::to_string).or(desktop.map(|(f, _)| f)).or_else(|| rivet_look::fonts::resolve("").map(|(f, _)| f)).unwrap_or_else(|| "Sans".into());
        let mono = rivet_look::fonts::resolve_mono("").map(|(f, _)| f).unwrap_or_else(|| "Monospace".into());
        let look = rivet_cursor::Look::parse(rivet_look::style::desktop().name()).unwrap_or_default();
        let cursor_theme = crate::cursor::xcursor_theme(&rivet_cursor::Choice::parse(&c.cursor_theme), look).or_else(|| std::env::var("XCURSOR_THEME").ok().filter(|t| !t.is_empty())).unwrap_or_else(|| "Adwaita".into());
        let size_text = |s: f32| if s.fract() == 0.0 { format!("{}", s as i32) } else { format!("{s:.1}") };
        Desktop {
            font: format!("{family} {}", size_text(size)),
            mono_font: format!("{mono} {}", size_text(size)),
            cursor_theme,
            cursor_size: c.cursor_size as i32,
            clock_24h: is_24h(shell.get("clock_format").unwrap_or("%H:%M")),
            gtk_theme: gtk_setting("gtk-theme-name").unwrap_or_else(|| "Adwaita".into()),
            icon_theme: gtk_setting("gtk-icon-theme-name").unwrap_or_else(|| "Adwaita".into()),
            button_layout: gtk_setting("gtk-decoration-layout").map(|l| l.replace("icon", "appmenu")).unwrap_or_else(|| "appmenu:close".into()),
        }
    }
}

/// GNOME's named accents and their colors; Rivet's accent is told as the nearest.
const GNOME_ACCENTS: [(&str, [u8; 3]); 9] =
    [("blue", [0x35, 0x84, 0xe4]), ("teal", [0x21, 0x90, 0xa4]), ("green", [0x3a, 0x94, 0x4a]), ("yellow", [0xc8, 0x88, 0x00]), ("orange", [0xed, 0x5b, 0x00]), ("red", [0xe6, 0x2d, 0x42]), ("pink", [0xd5, 0x61, 0x99]), ("purple", [0x91, 0x41, 0xac]), ("slate", [0x6f, 0x83, 0x96])];

fn gnome_accent(rgb: (f64, f64, f64)) -> &'static str {
    let c = [rgb.0 * 255.0, rgb.1 * 255.0, rgb.2 * 255.0];
    let far = |a: &[u8; 3]| (0..3).map(|i| (c[i] - a[i] as f64).powi(2)).sum::<f64>();
    GNOME_ACCENTS.iter().min_by(|a, b| far(&a.1).total_cmp(&far(&b.1))).map(|(n, _)| *n).unwrap_or("blue")
}

/// Every setting apps are told, by namespace and key.
pub fn all(a: &Appearance, d: &Desktop) -> Vec<(&'static str, &'static str, OwnedValue)> {
    let s = |v: &str| owned(Value::from(v));
    let mut out: Vec<(&'static str, &'static str, OwnedValue)> = a.values().into_iter().map(|(k, v)| (NAMESPACE, k, v)).collect();
    out.extend([
        (GNOME_INTERFACE, "color-scheme", s(if a.color_scheme == 1 { "prefer-dark" } else { "default" })),
        (GNOME_INTERFACE, "accent-color", s(gnome_accent(a.accent))),
        (GNOME_INTERFACE, "gtk-theme", s(&d.gtk_theme)),
        (GNOME_INTERFACE, "icon-theme", s(&d.icon_theme)),
        (GNOME_INTERFACE, "cursor-theme", s(&d.cursor_theme)),
        (GNOME_INTERFACE, "cursor-size", OwnedValue::from(d.cursor_size)),
        (GNOME_INTERFACE, "font-name", s(&d.font)),
        (GNOME_INTERFACE, "document-font-name", s(&d.font)),
        (GNOME_INTERFACE, "monospace-font-name", s(&d.mono_font)),
        (GNOME_INTERFACE, "text-scaling-factor", OwnedValue::from(1.0f64)),
        (GNOME_INTERFACE, "clock-format", s(if d.clock_24h { "24h" } else { "12h" })),
        (GNOME_INTERFACE, "enable-animations", OwnedValue::from(a.reduced_motion == 0)),
        (GNOME_WM, "button-layout", s(&d.button_layout)),
        (GNOME_A11Y, "high-contrast", OwnedValue::from(a.contrast == 1)),
    ]);
    out
}

/// Everything, as it is now.
fn everything() -> Vec<(&'static str, &'static str, OwnedValue)> {
    let c = softcore_settings::Config::load();
    all(&Appearance::now(), &Desktop::now(&c))
}

fn owned(v: Value<'_>) -> OwnedValue {
    v.try_to_owned().expect("a value with no file descriptors can be kept")
}

/// Whether the desktop asks for high contrast: Rivet's own switch (the look file's
/// `contrast=high`), or a high-contrast GTK theme.
pub(crate) fn high_contrast() -> bool {
    if rivet_look::a11y::desktop().high_contrast {
        return true;
    }
    let c = rivet_xdg::places::config_home();
    ["gtk-4.0/settings.ini", "gtk-3.0/settings.ini"]
        .iter()
        .filter_map(|f| std::fs::read_to_string(c.join(f)).ok())
        .flat_map(|t| t.lines().map(str::to_string).collect::<Vec<_>>())
        .any(|l| l.trim().strip_prefix("gtk-theme-name").is_some_and(|v| v.trim_start_matches([' ', '=']).trim().to_lowercase().contains("highcontrast")))
}

/// Whether `namespace` is one asked for (`ReadAll`'s list, where a trailing `*` matches the rest).
fn wanted(patterns: &[String], namespace: &str) -> bool {
    patterns.is_empty() || patterns.iter().any(|p| p.is_empty() || p == namespace || p.strip_suffix('*').is_some_and(|start| namespace.starts_with(start)))
}

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.freedesktop.portal.Error")]
pub enum Error {
    #[zbus(error)]
    ZBus(zbus::Error),
    NotFound(String),
}

pub struct Settings;

#[zbus::interface(name = "org.freedesktop.impl.portal.Settings")]
impl Settings {
    async fn read_all(&self, namespaces: Vec<String>) -> HashMap<String, HashMap<String, OwnedValue>> {
        let mut out: HashMap<String, HashMap<String, OwnedValue>> = HashMap::new();
        for (ns, k, v) in blocking::unblock(everything).await {
            if wanted(&namespaces, ns) {
                out.entry(ns.to_string()).or_default().insert(k.to_string(), v);
            }
        }
        out
    }

    async fn read(&self, namespace: String, key: String) -> Result<OwnedValue, Error> {
        match blocking::unblock(everything).await.into_iter().find(|(ns, k, _)| *ns == namespace && *k == key) {
            Some((_, _, v)) => Ok(v),
            None => Err(Error::NotFound(format!("{namespace} {key} isn't a setting Softcore has"))),
        }
    }

    #[zbus(signal)]
    pub async fn setting_changed(emitter: &SignalEmitter<'_>, namespace: &str, key: &str, value: Value<'_>) -> zbus::Result<()>;

    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        2
    }
}

/// Look again every two seconds, as Rivet's apps do, and tell apps what changed. Returns when
/// the session's bus has gone, so the service goes with the session.
pub fn watch(connection: zbus::Connection) {
    let Ok(emitter) = SignalEmitter::new(&connection, crate::portal::PATH) else { return };
    let Ok(bus) = zbus::blocking::fdo::DBusProxy::new(&zbus::blocking::Connection::from(connection.clone())) else { return };
    let mut last = everything();
    let mut motion = rivet_look::a11y::desktop().reduced_motion;
    tell_gnome(motion);
    loop {
        std::thread::sleep(std::time::Duration::from_secs(2));
        if bus.get_id().is_err() {
            return;
        }
        let reduced = rivet_look::a11y::desktop().reduced_motion;
        if reduced != motion {
            motion = reduced;
            tell_gnome(motion);
        }
        let now = everything();
        for (ns, key, value) in changed(&last, &now) {
            let _ = zbus::block_on(Settings::setting_changed(&emitter, ns, key, Value::from(value)));
        }
        last = now;
    }
}

/// The settings in `now` whose value isn't what it was in `last`.
fn changed(last: &[(&'static str, &'static str, OwnedValue)], now: &[(&'static str, &'static str, OwnedValue)]) -> Vec<(&'static str, &'static str, OwnedValue)> {
    now.iter().filter(|(ns, k, v)| !last.iter().any(|(lns, lk, lv)| lns == ns && lk == k && lv == v)).filter_map(|(ns, k, v)| Some((*ns, *k, v.try_clone().ok()?))).collect()
}

/// Rivet's Reduce motion told to GNOME's `enable-animations`, which Firefox and GTK apps read
/// without asking the portal: off while the switch is on, and on again once it's off, unless the
/// person changed it themselves in between, or had it off before.
fn tell_gnome(reduced: bool) {
    let mark = rivet_xdg::places::state_home().join("softcore/enable-animations-off");
    let read = || {
        let out = std::process::Command::new("gsettings").args(["get", "org.gnome.desktop.interface", "enable-animations"]).stderr(std::process::Stdio::null()).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim() == "true")
    };
    let set = |on: bool| {
        let _ = std::process::Command::new("gsettings").args(["set", "org.gnome.desktop.interface", "enable-animations", if on { "true" } else { "false" }]).stderr(std::process::Stdio::null()).status();
    };
    match motion_step(reduced, mark.exists(), read()) {
        Step::None => {}
        Step::TurnOff => {
            let _ = std::fs::create_dir_all(mark.parent().unwrap_or(&mark));
            if std::fs::write(&mark, "").is_ok() {
                set(false);
            }
        }
        Step::Forget => {
            let _ = std::fs::remove_file(&mark);
        }
        Step::TurnOn => {
            set(true);
            let _ = std::fs::remove_file(&mark);
        }
    }
}

#[derive(Debug, PartialEq)]
enum Step {
    None,
    TurnOff,
    Forget,
    TurnOn,
}

/// What to do with `enable-animations` (`now`, when it could be read), given Rivet's switch and
/// whether Softcore is the one that turned it off.
fn motion_step(reduced: bool, marked: bool, now: Option<bool>) -> Step {
    match (reduced, marked, now) {
        (_, _, None) => Step::None,
        (true, false, Some(true)) => Step::TurnOff,
        (true, _, _) => Step::None,
        (false, true, Some(false)) => Step::TurnOn,
        (false, true, Some(true)) => Step::Forget,
        (false, false, _) => Step::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gnome_animations_follow_reduce_motion_without_undoing_the_persons_choice() {
        assert_eq!(motion_step(true, false, Some(true)), Step::TurnOff);
        assert_eq!(motion_step(true, false, Some(false)), Step::None, "already off by the person: not ours to turn back on");
        assert_eq!(motion_step(true, true, Some(true)), Step::None, "turned on again by the person while reduced");
        assert_eq!(motion_step(false, true, Some(false)), Step::TurnOn);
        assert_eq!(motion_step(false, true, Some(true)), Step::Forget);
        assert_eq!(motion_step(false, false, Some(false)), Step::None);
        assert_eq!(motion_step(true, false, None), Step::None);
    }

    #[test]
    fn namespaces_are_matched_whole_or_by_what_they_start_with() {
        let w = |p: &[&str], ns: &str| wanted(&p.iter().map(|s| s.to_string()).collect::<Vec<_>>(), ns);
        assert!(w(&[], NAMESPACE));
        assert!(w(&[""], NAMESPACE));
        assert!(w(&["org.freedesktop.appearance"], NAMESPACE));
        assert!(w(&["org.freedesktop.*"], NAMESPACE));
        assert!(w(&["org.gnome.desktop.interface", "org.freedesktop.appearance"], NAMESPACE));
        assert!(!w(&["org.gnome.*"], NAMESPACE));
        assert!(w(&["org.gnome.*"], GNOME_WM));
        assert!(!w(&["org.freedesktop.appearance.more"], NAMESPACE));
    }

    fn sample() -> (Appearance, Desktop) {
        let a = Appearance { color_scheme: 1, accent: (0xe6 as f64 / 255.0, 0x61 as f64 / 255.0, 0.0), contrast: 0, reduced_motion: 1 };
        let d = Desktop { font: "Inter 11".into(), mono_font: "JetBrains Mono 11".into(), cursor_theme: "rivet-modern".into(), cursor_size: 24, clock_24h: false, gtk_theme: "adw-gtk3-dark".into(), icon_theme: "Rivet-Dynamic".into(), button_layout: "appmenu:close".into() };
        (a, d)
    }

    fn find(v: &[(&str, &str, OwnedValue)], ns: &str, key: &str) -> OwnedValue {
        v.iter().find(|(n, k, _)| *n == ns && *k == key).map(|(_, _, v)| v.try_clone().unwrap()).unwrap_or_else(|| panic!("{ns} {key}"))
    }

    #[test]
    fn gnome_apps_are_told_rivets_settings() {
        let (a, d) = sample();
        let v = all(&a, &d);
        let s = |ns, k| String::try_from(find(&v, ns, k)).unwrap();
        assert_eq!(s(GNOME_INTERFACE, "color-scheme"), "prefer-dark");
        assert_eq!(s(GNOME_INTERFACE, "accent-color"), "orange");
        assert_eq!(s(GNOME_INTERFACE, "font-name"), "Inter 11");
        assert_eq!(s(GNOME_INTERFACE, "monospace-font-name"), "JetBrains Mono 11");
        assert_eq!(s(GNOME_INTERFACE, "cursor-theme"), "rivet-modern");
        assert_eq!(i32::try_from(find(&v, GNOME_INTERFACE, "cursor-size")).unwrap(), 24);
        assert_eq!(s(GNOME_INTERFACE, "clock-format"), "12h");
        assert!(!bool::try_from(find(&v, GNOME_INTERFACE, "enable-animations")).unwrap());
        assert_eq!(s(GNOME_WM, "button-layout"), "appmenu:close");
        assert!(!bool::try_from(find(&v, GNOME_A11Y, "high-contrast")).unwrap());
        assert_eq!(u32::try_from(find(&v, NAMESPACE, "color-scheme")).unwrap(), 1);
    }

    #[test]
    fn only_what_changed_is_told() {
        let (a, d) = sample();
        let before = all(&a, &d);
        let after = all(&Appearance { color_scheme: 2, ..a }, &Desktop { cursor_size: 32, ..d });
        let keys: Vec<(&str, &str)> = changed(&before, &after).into_iter().map(|(n, k, _)| (n, k)).collect();
        assert_eq!(keys, [(NAMESPACE, "color-scheme"), (GNOME_INTERFACE, "color-scheme"), (GNOME_INTERFACE, "cursor-size")]);
        assert!(changed(&before, &before).is_empty());
    }

    #[test]
    fn accents_and_clocks_are_read_as_gnome_reads_them() {
        assert_eq!(gnome_accent((0.2, 0.52, 0.9)), "blue");
        assert_eq!(gnome_accent((0.57, 0.25, 0.67)), "purple");
        assert!(is_24h("%a %b %-d  %H:%M"));
        assert!(!is_24h("%-I:%M %p"));
    }
}
