//! Rivet's dynamic icon theme, with no interface (docs/dynamic-icons.md). Installed apps' own
//! artwork framed on matching tiles, folders, the trash and the common file types drawn here, and all of
//! it painted in the desktop's live colors, then written out as an ordinary freedesktop icon theme
//! of scalable SVGs, so GTK, Qt and Rivet's apps read it like any other. Names it doesn't draw
//! (toolbar and menu icons) come from the themes it inherits.
//!
//! - [Options]: how it's drawn (tile shape, finish, tile color, app style, folder style), each
//!   following the desktop's style until chosen, kept in `~/.config/rivet-icons/settings`.
//! - [colors::Colors]: the colors it's painted in, read from `rivet-look`'s live palette.
//! - [theme::write]: draws every icon and puts the theme in place.
//! - [follow]: draws it again when the colors, the style or the apps change, and makes it the
//!   desktop's icon theme while it's on. Rivet Shell runs it; so does `rivet-icons follow`.

#![forbid(unsafe_code)]

pub mod art;
pub mod colors;
pub mod drawn;
pub mod follow;
pub mod svg;
pub mod theme;
pub mod tile;

use rivet_look::style::Style;
use rivet_xdg::settings::Settings;

/// The theme's folder in an `icons` folder, and the name desktops list it under.
pub const FOLDER: &str = "Rivet-Dynamic";
pub const NAME: &str = "Rivet Dynamic";

/// The settings file's program folder: `~/.config/rivet-icons/settings`.
pub const PROGRAM: &str = "rivet-icons";

macro_rules! choice {
    ($(#[$m:meta])* $name:ident { $($(#[$vm:meta])* $v:ident = $word:literal),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name { $($(#[$vm])* $v),* }

        impl $name {
            pub const ALL: &[$name] = &[$($name::$v),*];

            /// Its word in the settings file and on the command line.
            pub fn name(self) -> &'static str {
                match self { $($name::$v => $word),* }
            }

            pub fn parse(v: &str) -> Option<$name> {
                $name::ALL.iter().copied().find(|c| c.name().eq_ignore_ascii_case(v.trim()))
            }
        }
    };
}

choice!(
    /// The tile every app, and the Standard folders and files, sit on.
    Shape {
        /// A square with a superellipse's continuous corners: Modern's.
        Squircle = "squircle",
        /// Glass's.
        Circle = "circle",
        /// A square with round corners.
        Rounded = "rounded",
        /// A square with small corners: Retro's sticker.
        Square = "square",
        /// A square with sharp corners: Aged Beige's.
        Block = "block",
    }
);

choice!(
    /// How a tile is lit.
    Finish {
        Flat = "flat",
        /// Lighter at the top, darker at the bottom: Modern's.
        Shaded = "shaded",
        /// A lit edge: Glass's.
        Rim = "rim",
        /// A slab with depth and a soft shadow.
        Raised = "raised",
        /// An ink outline and a hard shadow, as Retro draws everything.
        Ink = "ink",
        /// Two-tone beveled edges, light on the top and left and dark on the bottom and right,
        /// as Aged Beige draws its buttons.
        Bevel = "bevel",
    }
);

choice!(
    /// The color a tile is painted.
    Tiles {
        /// The desktop's accent.
        Theme = "theme",
        /// The app's own: its logo's background where it has one, else a tone of its main color.
        Logo = "logo",
        /// A quiet tile with a ring in the app's own color.
        Ring = "ring",
    }
);

choice!(
    /// How an app's artwork is drawn on its tile.
    AppStyle {
        /// The artwork in its own colors.
        Color = "color",
        /// The artwork in two tones of its tile's color.
        Tinted = "tinted",
    }
);

impl AppStyle {
    /// A word from the settings file or the command line. The one-color styles it once had
    /// (`themed`, `monochrome`, `glass`) are full color now.
    pub fn read(v: &str) -> Option<AppStyle> {
        AppStyle::parse(v).or_else(|| ["themed", "monochrome", "glass"].iter().any(|w| w.eq_ignore_ascii_case(v.trim())).then_some(AppStyle::Color))
    }
}

choice!(
    /// How folders and files are drawn.
    Folders {
        /// On the apps' tile, with a mark.
        Standard = "standard",
        /// As folders and pages in full color, each file type in its own hue.
        Color = "color",
    }
);

/// What a person chose: None follows the desktop's style ([Options::resolve]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Options {
    /// The theme is drawn, kept up to date and used as the desktop's icon theme.
    pub on: bool,
    pub shape: Option<Shape>,
    pub finish: Option<Finish>,
    /// How strong the finish is, from 0 to 1.
    pub strength: Option<f32>,
    pub tiles: Option<Tiles>,
    pub apps: Option<AppStyle>,
    pub folders: Option<Folders>,
    /// Themes for the names it doesn't draw, first first. Empty: the icon theme in use before it,
    /// then Adwaita and hicolor.
    pub inherits: Vec<String>,
    /// The desktop's icon theme before this one was put in its place, given back when it's
    /// turned off.
    pub before: String,
}

/// Every choice made, for one style.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resolved {
    pub style: Style,
    pub shape: Shape,
    pub finish: Finish,
    pub strength: f32,
    pub tiles: Tiles,
    pub apps: AppStyle,
    pub folders: Folders,
}

impl Resolved {
    /// What each style draws when nothing is chosen: Modern's soft squircles, Retro's inked
    /// stickers, Glass's lit bubbles (see-through, [Resolved::see_through]), Aged Beige's beveled
    /// blocks.
    pub fn of_style(style: Style) -> Resolved {
        match style {
            Style::Modern => Resolved { style, shape: Shape::Squircle, finish: Finish::Shaded, strength: 0.5, tiles: Tiles::Theme, apps: AppStyle::Color, folders: Folders::Color },
            Style::Retro => Resolved { style, shape: Shape::Square, finish: Finish::Ink, strength: 0.5, tiles: Tiles::Theme, apps: AppStyle::Color, folders: Folders::Color },
            Style::Glass => Resolved { style, shape: Shape::Circle, finish: Finish::Rim, strength: 0.6, tiles: Tiles::Theme, apps: AppStyle::Color, folders: Folders::Standard },
            Style::Beige => Resolved { style, shape: Shape::Block, finish: Finish::Bevel, strength: 0.5, tiles: Tiles::Theme, apps: AppStyle::Color, folders: Folders::Color },
        }
    }

    /// Its tiles are see-through glass: Glass's.
    pub fn see_through(&self) -> bool {
        self.style == Style::Glass
    }

    /// A short text that differs whenever the drawing would.
    pub fn key(&self) -> String {
        format!("{}/{}/{}/{:.2}/{}/{}/{}", self.style.name(), self.shape.name(), self.finish.name(), self.strength, self.tiles.name(), self.apps.name(), self.folders.name())
    }
}

/// A choice's word in the settings file: `match` for None.
fn word<T: Copy>(v: Option<T>, name: impl Fn(T) -> &'static str) -> &'static str {
    v.map_or("match", name)
}

impl Options {
    /// The choices for a style.
    pub fn resolve(&self, style: Style) -> Resolved {
        let d = Resolved::of_style(style);
        Resolved { style, shape: self.shape.unwrap_or(d.shape), finish: self.finish.unwrap_or(d.finish), strength: self.strength.unwrap_or(d.strength).clamp(0.0, 1.0), tiles: self.tiles.unwrap_or(d.tiles), apps: self.apps.unwrap_or(d.apps), folders: self.folders.unwrap_or(d.folders) }
    }

    pub fn from_settings(s: &Settings) -> Options {
        Options {
            on: s.flag("on", false),
            shape: s.get("shape").and_then(Shape::parse),
            finish: s.get("finish").and_then(Finish::parse),
            strength: s.get("strength").and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0)),
            tiles: s.get("tiles").and_then(Tiles::parse),
            apps: s.get("apps").and_then(AppStyle::read),
            folders: s.get("folders").and_then(Folders::parse),
            inherits: s.get("inherits").map(|v| v.split(',').map(str::trim).filter(|n| !n.is_empty()).map(String::from).collect()).unwrap_or_default(),
            before: s.get("before").unwrap_or_default().to_string(),
        }
    }

    /// Its lines, set in `s` (keeping the lines it doesn't know).
    pub fn to_settings(&self, s: &mut Settings) {
        s.set("on", self.on);
        s.set("shape", word(self.shape, Shape::name));
        s.set("finish", word(self.finish, Finish::name));
        s.set("strength", self.strength.map_or("match".to_string(), |v| format!("{v:.2}")));
        s.set("tiles", word(self.tiles, Tiles::name));
        s.set("apps", word(self.apps, AppStyle::name));
        s.set("folders", word(self.folders, Folders::name));
        s.set("inherits", self.inherits.join(","));
        s.set("before", &self.before);
    }

    /// The person's choices, from `~/.config/rivet-icons/settings`.
    pub fn load() -> Options {
        Options::from_settings(&Settings::load(PROGRAM))
    }

    /// Write them to `~/.config/rivet-icons/settings`.
    pub fn save(&self) -> std::io::Result<()> {
        let path = settings_path();
        let mut s = Settings::read(&path);
        self.to_settings(&mut s);
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, s.text())?;
        std::fs::rename(&tmp, &path)
    }
}

pub fn settings_path() -> std::path::PathBuf {
    rivet_xdg::settings::path(PROGRAM)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_style_has_its_own_tile() {
        let all = Style::ALL.map(Resolved::of_style);
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert!(a.shape != b.shape && a.finish != b.finish, "{:?} and {:?}", a.style, b.style);
            }
        }
        assert_eq!(Options::default().resolve(Style::Retro), all[1]);
        assert_eq!(Options::default().resolve(Style::Beige), all[3]);
    }

    #[test]
    fn settings_round_trip() {
        let o = Options { on: true, shape: Some(Shape::Circle), finish: None, strength: Some(0.25), tiles: Some(Tiles::Ring), apps: Some(AppStyle::Tinted), folders: Some(Folders::Standard), inherits: vec!["Papirus".into(), "hicolor".into()], before: "Adwaita".into() };
        let mut s = Settings::default();
        o.to_settings(&mut s);
        assert_eq!(Options::from_settings(&Settings::parse(&s.text())), o);
        let chosen = o.resolve(Style::Modern);
        assert_eq!((chosen.shape, chosen.finish, chosen.strength), (Shape::Circle, Finish::Shaded, 0.25));
        assert_eq!(Options::from_settings(&Settings::parse("shape=blob\nstrength=7\n")).strength, Some(1.0));
        assert_eq!(Options::from_settings(&Settings::parse("shape=blob\n")).shape, None);
    }

    #[test]
    fn the_one_color_app_styles_read_as_full_color() {
        for w in ["themed", "monochrome", "Glass"] {
            assert_eq!(Options::from_settings(&Settings::parse(&format!("apps={w}\n"))).apps, Some(AppStyle::Color));
        }
        assert_eq!(Options::from_settings(&Settings::parse("apps=tinted\n")).apps, Some(AppStyle::Tinted));
        assert_eq!(Options::from_settings(&Settings::parse("apps=blob\n")).apps, None);
        assert_eq!(Options::default().resolve(Style::Glass).apps, AppStyle::Color);
    }
}
