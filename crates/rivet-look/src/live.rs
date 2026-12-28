//! What every Rivet app does to look like the others: the desktop's UI font, the theme built
//! from a light/dark choice and an accent, and the desktop's generated colors followed live
//! (their files are checked every two seconds, on a thread that wakes the window only when one
//! changed).

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use eframe::egui::{self, Color32};

use crate::{fonts, palette, theme};

#[derive(Default)]
pub struct LiveLook {
    palette: Option<palette::Palette>,
    watched: Vec<(PathBuf, Option<SystemTime>)>,
    checked: f64,
    /// The thread looking at the color files, once a live frame has started it.
    watcher: Option<Arc<Watcher>>,
    /// No thread: something else redraws when the colors change (see `without_watcher`).
    no_watcher: bool,
    key: Option<String>,
    fonts_set: bool,
    /// The app's own colors for dark and for light, and what they were made for (see `set_own`).
    own: [Option<palette::Palette>; 2],
    own_key: String,
    /// The fonts last loaded by `set_fonts` (interface, editor, monospace).
    font_key: Option<(String, String, String)>,
    /// The app's own style (None: the desktop's; see `set_style`).
    style: Option<crate::style::Style>,
    /// The interface font's weights the app draws in (see `set_weights`).
    weights: Vec<fonts::Weight>,
    /// The style the window's icon was last set for, and the desktop style the installed icon
    /// was last put in place for (see `app_icon::start`).
    icon_styles: (Option<crate::style::Style>, Option<crate::style::Style>),
}

fn mtime(p: &std::path::Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// What the color-file thread shares with the window: the files and their times as last read,
/// and whether one changed since.
struct Watcher {
    files: Mutex<Vec<(PathBuf, Option<SystemTime>)>>,
    changed: AtomicBool,
}

impl Watcher {
    /// Look at `files` every two seconds and wake the window when one changed; stops when the
    /// `LiveLook` is gone.
    fn start(files: Vec<(PathBuf, Option<SystemTime>)>, ctx: egui::Context) -> Arc<Watcher> {
        let w = Arc::new(Watcher { files: Mutex::new(files), changed: AtomicBool::new(false) });
        let shared = w.clone();
        std::thread::spawn(move || {
            while Arc::strong_count(&shared) > 1 {
                std::thread::sleep(std::time::Duration::from_secs(2));
                let mut files = shared.files.lock().unwrap_or_else(|e| e.into_inner());
                let mut moved = false;
                for (p, t) in files.iter_mut() {
                    let now = mtime(p);
                    if now != *t {
                        *t = now;
                        moved = true;
                    }
                }
                drop(files);
                if moved {
                    shared.changed.store(true, Ordering::Relaxed);
                    ctx.request_repaint();
                }
            }
        });
        w
    }
}

/// The app's choices.
#[derive(Clone, Copy, Debug)]
pub struct Choice {
    pub mode: theme::Mode,
    pub accent: [u8; 3],
    pub follow_desktop_colors: bool,
    /// Text size in points; 0 follows the desktop's.
    pub text_size: f32,
}

/// The look a person picks in an app's Appearance page (`prefs::appearance`): the style, light or
/// dark, the accent, whether to follow the desktop's colors, and the text size. Kept in the app's
/// settings file as `style`, `theme`, `accent`, `follow_desktop_colors` and `text_size`, the
/// keys every app uses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appearance {
    /// None follows the desktop's style.
    pub style: Option<crate::style::Style>,
    pub mode: theme::Mode,
    pub accent: [u8; 3],
    pub follow_desktop_colors: bool,
    /// Text size in points; 0 follows the desktop's.
    pub text_size: f32,
}

impl Default for Appearance {
    fn default() -> Self {
        Appearance { style: None, mode: theme::Mode::System, accent: theme::ACCENTS[0].0, follow_desktop_colors: true, text_size: 0.0 }
    }
}

impl Appearance {
    pub fn load(s: &rivet_xdg::settings::Settings) -> Appearance {
        let d = Appearance::default();
        let accent = s.get("accent").and_then(|v| v.strip_prefix('#')).filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok()).map(|n| [(n >> 16) as u8, (n >> 8) as u8, n as u8]);
        Appearance {
            style: s.get("style").and_then(crate::style::parse_override),
            mode: match s.get("theme") {
                Some("light") => theme::Mode::Light,
                Some("dark") => theme::Mode::Dark,
                _ => theme::Mode::System,
            },
            accent: accent.unwrap_or(d.accent),
            follow_desktop_colors: s.flag("follow_desktop_colors", d.follow_desktop_colors),
            text_size: s.value("text_size", 0.0f32).clamp(0.0, 24.0),
        }
    }

    pub fn store(&self, s: &mut rivet_xdg::settings::Settings) {
        let [r, g, b] = self.accent;
        s.set("style", crate::style::override_name(self.style));
        s.set(
            "theme",
            match self.mode {
                theme::Mode::Light => "light",
                theme::Mode::Dark => "dark",
                theme::Mode::System => "system",
            },
        );
        s.set("accent", format!("#{r:02x}{g:02x}{b:02x}"));
        s.set("follow_desktop_colors", self.follow_desktop_colors);
        s.set("text_size", self.text_size);
    }

    /// What `LiveLook::frame` takes.
    pub fn choice(&self) -> Choice {
        Choice { mode: self.mode, accent: self.accent, follow_desktop_colors: self.follow_desktop_colors, text_size: self.text_size }
    }

    /// For screenshots: `light` or `dark` picks that mode with the accent here, anything else
    /// leaves it as it is.
    pub fn for_shot(&mut self, theme: &str) {
        match theme {
            "light" => (self.mode, self.follow_desktop_colors) = (theme::Mode::Light, false),
            "dark" => (self.mode, self.follow_desktop_colors) = (theme::Mode::Dark, false),
            _ => {}
        }
    }
}

/// For a surface's first frame, run `apply` (what sets its theme and fonts) in an empty pass
/// of its own. egui takes a frame's root style and fonts from before the frame starts, so set
/// inside the first one they only show from the second, after a flash of egui's own dark look.
/// The textures returned are the painter's to take in.
pub fn dress(ctx: &egui::Context, raw: &egui::RawInput, mut apply: impl FnMut(&egui::Context)) -> egui::TexturesDelta {
    // The input's events are left for the frame that draws.
    let first = egui::RawInput { viewport_id: raw.viewport_id, viewports: raw.viewports.clone(), screen_rect: raw.screen_rect, time: raw.time, focused: raw.focused, ..Default::default() };
    ctx.run_ui(first, |ui| apply(ui.ctx())).textures_delta
}

/// The font family for an app's editor text (set up by `LiveLook::set_fonts`).
pub fn editor_family() -> egui::FontFamily {
    egui::FontFamily::Name("editor".into())
}

/// The editor font's bold face (the regular one when it has none).
pub fn editor_bold_family() -> egui::FontFamily {
    egui::FontFamily::Name("editor-bold".into())
}

impl LiveLook {
    /// Load the interface font in these weights too, for `fonts::ui_font_weight`. Call before
    /// `set_fonts` or the first `frame`; the faces are read only for the weights asked for.
    pub fn set_weights(&mut self, weights: &[fonts::Weight]) {
        if self.weights != weights {
            self.weights = weights.to_vec();
            self.font_key = None;
            self.fonts_set = false;
        }
    }

    /// Use these fonts (family names; empty: the interface follows the desktop, the editor
    /// follows the interface, monospace follows the system's). Loaded only when they change.
    /// Families: Proportional (interface), `editor_family()`, Monospace.
    pub fn set_fonts(&mut self, ctx: &egui::Context, ui_font: &str, editor_font: &str, mono_font: &str) {
        let key = (ui_font.to_string(), editor_font.to_string(), mono_font.to_string());
        if self.font_key.as_ref() == Some(&key) {
            return;
        }
        self.font_key = Some(key);
        self.fonts_set = true;
        let mut defs = egui::FontDefinitions::default();
        let mut load = |name: &str, font: Option<fonts::FontFile>| -> bool {
            match font.and_then(|f| fonts::data(&f)) {
                Some(data) => {
                    defs.font_data.insert(name.into(), data);
                    true
                }
                None => false,
            }
        };
        let ui = fonts::resolve(ui_font);
        let ui_ok = load("ui-font", ui.as_ref().map(|(_, f)| f.clone()));
        let ed_ok = !editor_font.is_empty() && load("editor-font", fonts::file_for(editor_font));
        let mono_ok = load("mono-font", fonts::resolve_mono(mono_font).map(|(_, f)| f));
        let base: Vec<String> = defs.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
        if ui_ok {
            defs.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "ui-font".into());
        }
        if mono_ok {
            defs.families.entry(egui::FontFamily::Monospace).or_default().insert(0, "mono-font".into());
        }
        // The editor: its own font, else the interface's; the usual fallbacks after it.
        let mut ed: Vec<String> = Vec::new();
        if ed_ok {
            ed.push("editor-font".into());
        }
        if ui_ok {
            ed.push("ui-font".into());
        }
        ed.extend(base);
        // Its bold face, found by family name (the editor's, else the interface's).
        let (fam, regular) = if ed_ok { (Some(editor_font.to_string()), defs.font_data.get("editor-font").cloned()) } else { (ui.as_ref().filter(|_| ui_ok).map(|(f, _)| f.clone()), defs.font_data.get("ui-font").cloned()) };
        let bold_ok = fonts::weight_face(fam.as_deref(), regular.as_deref(), fonts::Weight::Bold).map(|data| {
            defs.font_data.insert("editor-bold".into(), data);
        });
        let mut bold = ed.clone();
        if bold_ok.is_some() {
            bold.insert(0, "editor-bold".into());
        }
        defs.families.insert(editor_family(), ed);
        defs.families.insert(editor_bold_family(), bold);
        let regular = ui_ok.then(|| defs.font_data.get("ui-font").cloned()).flatten();
        fonts::add_weights(&mut defs, ui.as_ref().filter(|_| ui_ok).map(|(f, _)| f.as_str()), regular.as_deref(), &self.weights);
        fonts::add_cjk(&mut defs);
        ctx.set_fonts(defs);
        fonts::install_fallback(ctx);
    }

    /// Colors of the app's own, for its dark style and its light one, shown in place of any
    /// desktop palette (both None: none). `make` runs only when `key` changes.
    pub fn set_own(&mut self, key: &str, make: impl FnOnce() -> [Option<palette::Palette>; 2]) {
        if self.own_key != key {
            self.own_key = key.to_string();
            self.own = make();
            self.key = None;
        }
    }

    /// The app's own style, from its settings' `style=` line (None follows the desktop's).
    pub fn set_style(&mut self, style: Option<crate::style::Style>) {
        self.style = style;
    }

    /// The window's icon in the window's style, and the installed icon in the desktop's, for an
    /// app that gave its icon to `app_icon::start`.
    fn follow_app_icon(&mut self, ctx: &egui::Context, style: crate::style::Style) {
        let Some(icon) = crate::app_icon::window() else { return };
        if self.icon_styles.0 != Some(style) {
            if self.icon_styles.0.is_some() || style != crate::style::desktop() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Icon(icon.window_icon(style, 128).map(Arc::new)));
            }
            self.icon_styles.0 = Some(style);
        }
        let desktop = crate::style::desktop();
        if self.icon_styles.1 != Some(desktop) {
            self.icon_styles.1 = Some(desktop);
            std::thread::spawn(move || crate::app_icon::restyle_installed(&icon, desktop));
        }
    }

    fn has_own(&self) -> bool {
        self.own.iter().any(|p| p.is_some())
    }

    /// The app's own palette for the mode in effect.
    fn own_palette(&self, ctx: &egui::Context, mode: theme::Mode) -> Option<&palette::Palette> {
        let dark = match mode {
            theme::Mode::Dark => true,
            theme::Mode::Light => false,
            theme::Mode::System => ctx.system_theme().map(|t| t == egui::Theme::Dark).unwrap_or_else(palette::prefers_dark),
        };
        self.own[if dark { 0 } else { 1 }].as_ref()
    }

    pub fn new() -> LiveLook {
        let (pal, watched) = palette::load();
        LiveLook {
            palette: pal,
            watched: watched
                .into_iter()
                .map(|p| {
                    let t = mtime(&p);
                    (p, t)
                })
                .collect(),
            ..Default::default()
        }
    }

    /// No thread watching the color files, for a program that already watches them and redraws
    /// (Rivet Shell's surfaces): a live frame still looks at them every two seconds.
    pub fn without_watcher(mut self) -> LiveLook {
        self.no_watcher = true;
        self
    }

    /// The desktop's colors, when there are any.
    pub fn palette(&self) -> Option<&palette::Palette> {
        self.palette.as_ref()
    }

    /// The accent in use: the desktop's when followed, else the chosen one.
    pub fn accent(&self, c: &Choice) -> Color32 {
        // The app's own colors: its own accent (a color file written from them may be a moment old).
        if self.has_own() {
            return Color32::from_rgb(c.accent[0], c.accent[1], c.accent[2]);
        }
        let pal = palette::shown(self.palette.as_ref(), c.follow_desktop_colors);
        pal.and_then(|p| p.accent).unwrap_or(Color32::from_rgb(c.accent[0], c.accent[1], c.accent[2]))
    }

    /// Call once per frame, first. `live`: keep checking the desktop's colors (not in checks).
    pub fn frame(&mut self, ctx: &egui::Context, c: &Choice, live: bool) {
        if !self.fonts_set {
            self.fonts_set = true;
            let mut defs = egui::FontDefinitions::default();
            let mut ui = None;
            if let Some((family, font)) = fonts::resolve("")
                && let Some(data) = fonts::data(&font)
            {
                defs.font_data.insert("ui-font".into(), data.clone());
                defs.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "ui-font".into());
                ui = Some((family, data));
            }
            // Bold always, and the editor's families, for what draws with them before (or without)
            // `set_fonts`: Softcore's Retro title bars are `ink::heavy`.
            let mut weights = self.weights.clone();
            if !weights.contains(&fonts::Weight::Bold) {
                weights.push(fonts::Weight::Bold);
            }
            fonts::add_weights(&mut defs, ui.as_ref().map(|(f, _)| f.as_str()), ui.as_ref().map(|(_, d)| d.as_ref()), &weights);
            let regular = defs.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
            let bold = defs.families.get(&fonts::Weight::Bold.family()).cloned().unwrap_or_else(|| regular.clone());
            defs.families.insert(editor_family(), regular);
            defs.families.insert(editor_bold_family(), bold);
            fonts::add_cjk(&mut defs);
            ctx.set_fonts(defs);
            fonts::install_fallback(ctx);
        }
        crate::a11y::setup(ctx, live);
        let now = ctx.input(|i| i.time);
        if live {
            // Watched also when not following: a palette chosen in Rivet is taken up all the same.
            if self.watcher.is_none() && !self.no_watcher {
                self.watcher = Some(Watcher::start(self.watched.clone(), ctx.clone()));
            }
            let woken = self.watcher.as_ref().is_some_and(|w| w.changed.swap(false, Ordering::Relaxed));
            if woken || now - self.checked >= 2.0 || self.checked == 0.0 {
                self.checked = now;
                if self.watched.iter().any(|(p, t)| mtime(p) != *t) {
                    *self = LiveLook {
                        fonts_set: true,
                        key: self.key.take(),
                        font_key: self.font_key.take(),
                        own: std::mem::take(&mut self.own),
                        own_key: std::mem::take(&mut self.own_key),
                        style: self.style,
                        weights: std::mem::take(&mut self.weights),
                        icon_styles: self.icon_styles,
                        checked: now,
                        watcher: self.watcher.take(),
                        no_watcher: self.no_watcher,
                        ..LiveLook::new()
                    };
                    if let Some(w) = &self.watcher {
                        *w.files.lock().unwrap_or_else(|e| e.into_inner()) = self.watched.clone();
                    }
                }
            }
        }
        let size = if c.text_size > 0.0 { c.text_size } else { fonts::desktop_font_cached().map(|(_, pt)| fonts::points_to_ui(pt)).unwrap_or(fonts::BASE_SIZE) };
        let size = size * crate::a11y::text_scale();
        fonts::set_scale(size / fonts::BASE_SIZE);
        let accent = self.accent(c);
        let pal = if self.has_own() { self.own_palette(ctx, c.mode) } else { palette::shown(self.palette.as_ref(), c.follow_desktop_colors) }.cloned();
        let pal = pal.as_ref();
        let style = crate::style::current(self.style);
        if live {
            self.follow_app_icon(ctx, style);
        }
        let key = format!("{:?}{accent:?}{pal:?}{size}{style:?}{:?}{}{}{}{}", c.mode, crate::style::strength(), crate::a11y::generation(), crate::a11y::high_contrast(), crate::a11y::reduced_motion(), crate::glass::key());
        if self.key.as_ref() == Some(&key) {
            return;
        }
        self.key = Some(key);
        theme::apply(ctx, &theme::Look { mode: c.mode, accent, palette: pal, terminal: false, style });
    }
}
