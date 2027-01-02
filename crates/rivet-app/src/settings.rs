//! What `#[derive(Settings)]` and `#[derive(Keyed)]` are written against.
//!
//! A setting is one field with one attribute, read from and written to the app's
//! `~/.config/PROGRAM/settings` through `rivet_xdg::settings`, which keeps the lines this version
//! doesn't know, comments included, where they were:
//!
//! ```ignore
//! #[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
//! #[settings(program = "rivet-example")]
//! pub struct Settings {
//!     #[look] pub look: Appearance,                      // #[look(accent = [R, G, B])]: its own first accent
//!     #[menubar] pub show_menubar: bool,
//!     #[key("show_sidebar", default = true)] pub show_sidebar: bool,
//!     #[key("history", default = 200, range = 0..=10_000)] pub history: u32,
//!     #[key("view", sync)] pub view: View,                // View: #[derive(rivet_app::Keyed)]
//!     #[ai] pub ai: rivet_tools::Switches,
//!     #[keys(crate::keys::ALL)] pub keys: Keymap,
//!     #[file] file: rivet_app::settings::File,
//! }
//! ```
//!
//! A value that doesn't parse reads as the field's default, as a missing one does. A value written
//! another way than these (a number kept to a range, "auto" for none) takes `with = path`: a
//! module with `read(&File, &str) -> Option<T>` and `write(&T, &mut File, &str)`.

pub use rivet_look::keys::Keymap;
/// The settings file as read: every line, in order, the ones this version doesn't know included.
pub use rivet_xdg::settings::Settings as File;

/// A value kept under one key.
pub trait Value: Sized {
    /// The value under `key`, or None when it's missing or doesn't parse.
    fn read(file: &File, key: &str) -> Option<Self>;
    fn write(&self, file: &mut File, key: &str);
}

/// A value written as one word or line of text.
pub trait Text: Sized {
    fn from_text(text: &str) -> Option<Self>;
    fn to_text(&self) -> String;
}

/// An enum kept by name (`#[derive(rivet_app::Keyed)]` writes it).
pub trait Keyed: Sized + Copy + 'static {
    const ALL: &'static [Self];
    /// The word it's written as, which never changes once shipped.
    fn name(self) -> &'static str;
    fn parse(word: &str) -> Option<Self>;
}

/// A part of the settings that reads and writes its own keys: the look, the AI Tools switches.
pub trait Section {
    fn load(file: &File) -> Self;
    fn store(&self, file: &mut File);
}

impl<T: Text> Value for T {
    fn read(file: &File, key: &str) -> Option<Self> {
        file.get(key).and_then(T::from_text)
    }
    fn write(&self, file: &mut File, key: &str) {
        file.set(key, self.to_text());
    }
}

/// A list is the key written once per item, in order.
impl<T: Text> Value for Vec<T> {
    fn read(file: &File, key: &str) -> Option<Self> {
        let all: Vec<&str> = file.all(key).collect();
        (!all.is_empty()).then(|| all.into_iter().filter_map(T::from_text).collect())
    }
    fn write(&self, file: &mut File, key: &str) {
        file.set_all(key, self.iter().map(Text::to_text));
    }
}

/// None is the key with nothing after the `=`, so a choice of none outlives a later default.
impl<T: Text> Value for Option<T> {
    fn read(file: &File, key: &str) -> Option<Self> {
        let v = file.get(key)?;
        if v.is_empty() { Some(None) } else { T::from_text(v).map(Some) }
    }
    fn write(&self, file: &mut File, key: &str) {
        file.set(key, self.as_ref().map(Text::to_text).unwrap_or_default());
    }
}

impl<T: Keyed> Text for T {
    fn from_text(text: &str) -> Option<Self> {
        T::parse(text)
    }
    fn to_text(&self) -> String {
        self.name().to_string()
    }
}

/// `true` and `false`, with `1` and `0`, and `yes` and `no`, read as them too.
impl Text for bool {
    fn from_text(text: &str) -> Option<Self> {
        match text {
            "true" | "1" | "yes" => Some(true),
            "false" | "0" | "no" => Some(false),
            _ => None,
        }
    }
    fn to_text(&self) -> String {
        self.to_string()
    }
}

impl Text for String {
    fn from_text(text: &str) -> Option<Self> {
        Some(text.to_string())
    }
    fn to_text(&self) -> String {
        self.clone()
    }
}

macro_rules! text_by_parse {
    ($($t:ty),*) => {$(
        impl Text for $t {
            fn from_text(text: &str) -> Option<Self> {
                text.trim().parse().ok()
            }
            fn to_text(&self) -> String {
                self.to_string()
            }
        }
    )*};
}

text_by_parse!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);

impl Text for std::path::PathBuf {
    fn from_text(text: &str) -> Option<Self> {
        (!text.is_empty()).then(|| std::path::PathBuf::from(text))
    }
    fn to_text(&self) -> String {
        self.to_string_lossy().into_owned()
    }
}

/// A number that isn't a number (NaN, infinity) reads as missing.
macro_rules! text_by_parse_finite {
    ($($t:ty),*) => {$(
        impl Text for $t {
            fn from_text(text: &str) -> Option<Self> {
                text.trim().parse::<$t>().ok().filter(|v| v.is_finite())
            }
            fn to_text(&self) -> String {
                self.to_string()
            }
        }
    )*};
}

text_by_parse_finite!(f32, f64);

impl Section for rivet_look::live::Appearance {
    fn load(file: &File) -> Self {
        rivet_look::live::Appearance::load(file)
    }
    fn store(&self, file: &mut File) {
        rivet_look::live::Appearance::store(self, file);
    }
}

impl Section for rivet_tools::Switches {
    fn load(file: &File) -> Self {
        rivet_tools::Switches::from_file(file)
    }
    fn store(&self, file: &mut File) {
        rivet_tools::Switches::store(self, file);
    }
}

/// The look, with `accent` in place of the shared default until the person picks one: an app
/// that had its own color before the accent could be picked keeps it.
pub fn look(file: &File, accent: Option<[u8; 3]>) -> rivet_look::live::Appearance {
    let mut look = rivet_look::live::Appearance::load(file);
    if let Some(a) = accent
        && file.get("accent").is_none()
    {
        look.accent = a;
    }
    look
}

/// A list kept on one line with commas between (`with = rivet_app::settings::commas`), for names
/// that hold none. Spaces around a name and empty ones are left out.
pub mod commas {
    use super::{File, Text};

    pub fn read<T: Text>(file: &File, key: &str) -> Option<Vec<T>> {
        Some(file.get(key)?.split(',').map(str::trim).filter(|x| !x.is_empty()).filter_map(T::from_text).collect())
    }

    pub fn write<T: Text>(list: &[T], file: &mut File, key: &str) {
        file.set(key, list.iter().map(Text::to_text).collect::<Vec<_>>().join(","));
    }
}

/// A list kept on one line with the unit separator between, which no one types
/// (`with = rivet_app::settings::units`): for paths, and names a person gives.
pub mod units {
    use super::{File, Text};

    const SEP: char = '\u{1f}';

    pub fn read<T: Text>(file: &File, key: &str) -> Option<Vec<T>> {
        Some(file.get(key)?.split(SEP).filter(|x| !x.is_empty()).filter_map(T::from_text).collect())
    }

    pub fn write<T: Text>(list: &[T], file: &mut File, key: &str) {
        file.set(key, list.iter().map(|x| x.to_text().replace(['\n', SEP], " ")).collect::<Vec<_>>().join(&SEP.to_string()));
    }
}

/// The in-window menu bar (`#[menubar]`), on or off by default as `rivet_menu::bar` says for
/// the program, and written only once it's been set or differs from that default.
pub mod menubar {
    use super::File;

    pub fn read(file: &File, program: &str) -> bool {
        rivet_menu::bar::shown(file.get(rivet_menu::bar::KEY), program)
    }

    pub fn write(shown: bool, file: &mut File, program: &str) {
        if file.get(rivet_menu::bar::KEY).is_some() || shown != rivet_menu::bar::default_for(program) {
            file.set(rivet_menu::bar::KEY, shown);
        }
    }
}
