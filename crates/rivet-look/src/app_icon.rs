//! An app's own icon in both styles: `data/PROGRAM.svg` is the Retro sticker and
//! `data/PROGRAM-modern.svg` its Modern version. The window, About and Preferences show the one
//! for the style the window is drawn in. The copy in the person's icon folder, which launchers
//! and docks read, follows the desktop's style: it's written by `--install-desktop-entry` and
//! written again when the desktop's style changes, but only where the copy there is one of ours.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use eframe::egui;
use rivet_xdg::places;

use crate::style::{self, Style};

/// Icons whose Retro picture isn't drawn below 64 px.
const RETRO_FROM_64: &[&str] = &["burrow-bubble"];

/// An app's icon: its program's name (the icon's name) and its picture in each style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppIcon {
    pub program: &'static str,
    pub retro: &'static str,
    pub modern: &'static str,
}

impl AppIcon {
    /// The picture for `style`.
    pub fn svg(&self, style: Style) -> &'static str {
        match style {
            Style::Modern | Style::Glass | Style::Mono | Style::Blueprint => self.modern,
            Style::Retro | Style::Pixel => self.retro,
        }
    }

    /// The picture for `style` drawn `px` pixels square. Burrow Bubble's Retro icon is drawn for 64 px
    /// and up; below that its Modern one stands in.
    pub fn svg_at(&self, style: Style, px: u32) -> &'static str {
        if style == Style::Retro && px < 64 && RETRO_FROM_64.contains(&self.program) { self.modern } else { self.svg(style) }
    }

    /// The picture for the desktop's style: the launcher entry's icon, and the window's until it
    /// is themed.
    pub fn desktop(&self) -> &'static str {
        self.svg(style::desktop())
    }

    /// The picture for the style the window is drawn in.
    pub fn drawn(&self, ctx: &egui::Context) -> &'static str {
        self.svg(style::of(ctx))
    }

    /// Whether `text` is this icon, in either style.
    pub fn is_ours(&self, text: &str) -> bool {
        text == self.retro || text == self.modern
    }

    /// The picture for `style` as a window's icon, `px` pixels square.
    pub fn window_icon(&self, style: Style, px: u32) -> Option<egui::IconData> {
        let img = crate::icons::render_svg(self.svg_at(style, px).as_bytes(), px)?;
        let rgba = img.pixels.iter().flat_map(|p| p.to_srgba_unmultiplied()).collect();
        Some(egui::IconData { rgba, width: px, height: px })
    }
}

static WINDOW: Mutex<Option<AppIcon>> = Mutex::new(None);

/// The app's window icon, for its `ViewportBuilder`, in the desktop's style. Every frame of a live
/// look (`LiveLook::frame`) then keeps the window's icon in the window's style and the installed
/// copy in the desktop's.
pub fn start(icon: &AppIcon) -> Option<egui::IconData> {
    *WINDOW.lock().unwrap_or_else(|e| e.into_inner()) = Some(*icon);
    icon.window_icon(style::desktop(), 128)
}

/// The icon `start` was given, if any.
pub(crate) fn window() -> Option<AppIcon> {
    *WINDOW.lock().unwrap_or_else(|e| e.into_inner())
}

/// The icon as a texture `px` pixels square, for the window's style, made once per style and size.
pub fn texture(ctx: &egui::Context, icon: &AppIcon, px: u32) -> Option<egui::TextureHandle> {
    texture_in(ctx, icon, style::of(ctx), px)
}

/// The icon as a texture `px` pixels square, for `style`, made once per style and size.
pub fn texture_in(ctx: &egui::Context, icon: &AppIcon, style: Style, px: u32) -> Option<egui::TextureHandle> {
    let id = egui::Id::unique(("rivet-app-icon", icon.program, style, px));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t);
    }
    let t = crate::icons::svg_texture(ctx, &format!("{}-{}-icon", icon.program, style.name()), icon.svg_at(style, px), px)?;
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}

/// Where `--install-desktop-entry` puts an app's icon.
pub fn installed_path(program: &str) -> PathBuf {
    places::data_home().join(format!("icons/hicolor/scalable/apps/{program}.svg"))
}

/// Make the person's installed copy of the icon the one for `style`. Only a copy that is one of
/// ours (either style) is written, never one put there by a package, by hand or by an icon theme,
/// and never from a build. Fixed sizes beside it (Rivet Files' PNGs) are drawn again. True when
/// something changed.
pub fn restyle_installed(icon: &AppIcon, style: Style) -> bool {
    if rivet_xdg::install::is_dev_build() {
        return false;
    }
    restyle_in(&places::data_home().join("icons/hicolor"), icon, style)
}

fn restyle_in(hicolor: &Path, icon: &AppIcon, style: Style) -> bool {
    let svg = hicolor.join(format!("scalable/apps/{}.svg", icon.program));
    let want = icon.svg(style);
    match std::fs::read_to_string(&svg) {
        Ok(have) if have != want && icon.is_ours(&have) => {}
        _ => return false,
    }
    if write_atomic(&svg, want.as_bytes()).is_err() {
        return false;
    }
    if let Ok(dirs) = std::fs::read_dir(hicolor) {
        for d in dirs.flatten() {
            let name = d.file_name().to_string_lossy().into_owned();
            let Some(px) = name.split_once('x').filter(|(a, b)| a == b).and_then(|(a, _)| a.parse::<u32>().ok()) else { continue };
            let png = d.path().join(format!("apps/{}.png", icon.program));
            if !png.is_file() {
                continue;
            }
            if let Some(img) = crate::icons::render_svg(want.as_bytes(), px) {
                let rgba: Vec<u8> = img.pixels.iter().flat_map(|p| p.to_srgba_unmultiplied()).collect();
                let mut bytes = Vec::new();
                if image::write_buffer_with_format(&mut std::io::Cursor::new(&mut bytes), &rgba, px, px, image::ExtendedColorType::Rgba8, image::ImageFormat::Png).is_ok() {
                    let _ = write_atomic(&png, &bytes);
                }
            }
        }
    }
    refresh_cache(hicolor);
    true
}

fn write_atomic(p: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = p.with_extension(format!("rivet-new-{}", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, p).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

/// Tell icon lookups the folder changed: its time moves on, and a GTK icon cache, where there is
/// one, is made again.
fn refresh_cache(hicolor: &Path) {
    if let Ok(f) = std::fs::File::open(hicolor) {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
    if hicolor.join("icon-theme.cache").is_file() {
        let _ = std::process::Command::new("gtk-update-icon-cache").arg("-q").arg("-t").arg(hicolor).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    }
}

/// The Rivet apps' icons, by program, for what shows other apps' icons (Rivet Shell's dock and
/// launcher) and puts them in place for the desktop's style.
#[cfg(feature = "app-icons")]
pub fn known(program: &str) -> Option<AppIcon> {
    KNOWN.iter().find(|i| i.program == program).copied()
}

/// Keep every Rivet app's installed icon in the desktop's style (see `restyle_installed`), for
/// what runs all the time (Rivet Shell): call it every frame; it looks again only when the
/// desktop's style changed, and puts the icons in place on a thread of its own.
#[cfg(feature = "app-icons")]
pub fn follow_desktop() {
    static DONE: Mutex<Option<Style>> = Mutex::new(None);
    let style = style::desktop();
    let mut done = DONE.lock().unwrap_or_else(|e| e.into_inner());
    if *done == Some(style) {
        return;
    }
    *done = Some(style);
    std::thread::spawn(move || {
        for icon in KNOWN {
            restyle_installed(icon, style);
        }
    });
}

#[cfg(feature = "app-icons")]
macro_rules! known {
    ($($dir:literal / $program:literal),* $(,)?) => {
        &[$(AppIcon {
            program: $program,
            retro: include_str!(concat!("../../../apps/", $dir, "/data/", $program, ".svg")),
            modern: include_str!(concat!("../../../apps/", $dir, "/data/", $program, "-modern.svg")),
        }),*]
    };
}

#[cfg(feature = "app-icons")]
pub const KNOWN: &[AppIcon] = known![
    "rivet-bookmarks" / "rivet-bookmarks",
    "rivet-calendar" / "rivet-calendar",
    "rivet-cinema" / "rivet-cinema",
    "burrow-bubble" / "burrow-bubble",
    "rivet-color" / "rivet-color",
    "rivet-contacts" / "rivet-contacts",
    "rivet-edit" / "rivet-edit",
    "rivet-fetch" / "rivet-fetch",
    "rivet-files" / "rivet-files",
    "rivet-ftp" / "rivet-ftp",
    "rivet-greeter" / "rivet-greeter",
    "rivet-longshot" / "rivet-longshot",
    "rivet-mail" / "rivet-mail",
    "rivet-manager" / "rivet-manager",
    "rivet-notes" / "rivet-notes",
    "rivet-reader" / "rivet-reader",
    "rivet-recap" / "rivet-recap",
    "rivet-shell" / "rivet-shell",
    "rivet-snip" / "rivet-snip",
    "rivet-terminal" / "rivet-terminal",
    "rivet-vice" / "rivet-vice",
    "rivetctl" / "rivetctl",
    "riveting" / "riveting",
    "softcore" / "softcore",
];

#[cfg(test)]
mod tests {
    use super::*;

    const ICON: AppIcon = AppIcon { program: "rivet-test", retro: "<svg id=\"retro\"/>", modern: "<svg id=\"modern\"/>" };

    fn hicolor(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rivet-app-icon-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("scalable/apps")).unwrap();
        d
    }

    #[test]
    fn restyles_only_our_copy() {
        let h = hicolor("ours");
        let svg = h.join("scalable/apps/rivet-test.svg");
        std::fs::write(&svg, ICON.retro).unwrap();
        assert!(restyle_in(&h, &ICON, Style::Modern));
        assert_eq!(std::fs::read_to_string(&svg).unwrap(), ICON.modern);
        assert!(!restyle_in(&h, &ICON, Style::Modern), "already Modern: nothing to write");
        std::fs::write(&svg, "<svg id=\"a-theme\"/>").unwrap();
        assert!(!restyle_in(&h, &ICON, Style::Retro), "someone else's icon stays");
        assert_eq!(std::fs::read_to_string(&svg).unwrap(), "<svg id=\"a-theme\"/>");
        std::fs::remove_file(&svg).unwrap();
        assert!(!restyle_in(&h, &ICON, Style::Retro), "no copy: none is made");
        assert!(!svg.exists());
        let _ = std::fs::remove_dir_all(&h);
    }

    #[test]
    fn picks_by_style() {
        assert_eq!(ICON.svg(Style::Retro), ICON.retro);
        assert_eq!(ICON.svg(Style::Modern), ICON.modern);
        assert!(ICON.is_ours(ICON.modern) && !ICON.is_ours("<svg/>"));
        assert_eq!(ICON.svg_at(Style::Retro, 16), ICON.retro, "other icons draw Retro at any size");
        let bb = AppIcon { program: "burrow-bubble", ..ICON };
        assert_eq!((bb.svg_at(Style::Retro, 48), bb.svg_at(Style::Retro, 64)), (bb.modern, bb.retro));
    }
}
