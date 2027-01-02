//! The derives, as an app uses them.

use rivet_app::settings::{File, Keymap};
use rivet_look::live::Appearance;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, rivet_app::Keyed)]
pub enum View {
    #[default]
    Grid,
    List,
    #[key("two-pages")]
    TwoPages,
}

mod places {
    use rivet_app::settings::File;

    /// "auto" for none, at most 10.
    pub fn read(file: &File, key: &str) -> Option<Option<u32>> {
        match file.get(key)? {
            "auto" => Some(None),
            v => v.parse().ok().filter(|p| *p <= 10).map(Some),
        }
    }

    pub fn write(v: &Option<u32>, file: &mut File, key: &str) {
        file.set(key, v.map_or_else(|| "auto".to_string(), |p| p.to_string()));
    }
}

static HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

static ACTIONS: &[rivet_look::keys::Action] = &[];

#[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
#[settings(program = "rivet-example", hold = HELD)]
pub struct Settings {
    #[look(accent = [1, 2, 3])]
    pub look: Appearance,
    #[menubar]
    pub show_menubar: bool,
    #[key("history", default = 200, range = 0..=10_000)]
    pub history: u32,
    #[key("show_sidebar", default = true)]
    pub show_sidebar: bool,
    #[key("view", sync)]
    pub view: View,
    #[key("zoom", default = 1.0, sync)]
    pub zoom: f32,
    #[key("recent")]
    pub recent: Vec<String>,
    #[key("folder")]
    pub folder: Option<String>,
    #[key("places", default = Some(2), with = places)]
    pub places: Option<u32>,
    #[ai]
    pub ai: rivet_tools::Switches,
    #[keys(ACTIONS)]
    pub keys: Keymap,
    /// Never kept: only while the app runs.
    pub searching: bool,
    #[file]
    file: File,
}

#[test]
fn keyed_names_each_value_once() {
    assert_eq!(View::ALL, [View::Grid, View::List, View::TwoPages]);
    assert_eq!(View::TwoPages.name(), "two-pages");
    assert_eq!(View::parse("list"), Some(View::List));
    assert_eq!(View::parse("List"), None);
    assert_eq!(<View as rivet_app::settings::Keyed>::ALL.len(), 3);
}

#[test]
fn a_missing_file_gives_the_defaults() {
    let s = Settings::default();
    assert!(s.show_sidebar);
    assert_eq!(s.view, View::Grid);
    assert_eq!(s.zoom, 1.0);
    assert!(s.recent.is_empty());
    assert_eq!(s.folder, None);
    assert_eq!(s.places, Some(2));
    assert!(!s.searching);
    assert_eq!(s.look.accent, [1, 2, 3]);
    assert!(!s.show_menubar);
    assert_eq!(s.history, 200);
    assert_eq!(Settings::PROGRAM, "rivet-example");
    assert_eq!(Settings::SYNCED, ["view", "zoom"]);
}

#[test]
fn each_setting_is_read_and_a_bad_value_is_its_default() {
    let s = Settings::from_file(File::parse("show_sidebar=false\nview=two-pages\nzoom=NaN\nrecent=/a\nrecent=/b\nfolder=\nplaces=auto\n"));
    assert!(!s.show_sidebar);
    assert_eq!(s.view, View::TwoPages);
    assert_eq!(s.zoom, 1.0);
    assert_eq!(s.recent, ["/a", "/b"]);
    assert_eq!(s.folder, Some(None).flatten());
    assert_eq!(s.places, None);
    let s = Settings::from_file(File::parse("view=sideways\nplaces=11\nfolder=/home/x\n"));
    assert_eq!(s.view, View::Grid);
    assert_eq!(s.places, Some(2));
    assert_eq!(s.folder.as_deref(), Some("/home/x"));
}

#[test]
fn what_this_version_doesnt_know_is_written_back() {
    let mut s = Settings::from_file(File::parse("from_a_newer_version=yes\nview=list\n"));
    s.view = View::TwoPages;
    s.zoom = 1.5;
    s.recent = vec!["/c".into()];
    s.places = None;
    s.store();
    let text = s.file().text();
    assert!(text.contains("from_a_newer_version=yes"), "{text}");
    assert!(text.contains("view=two-pages"), "{text}");
    assert!(text.contains("zoom=1.5"), "{text}");
    assert!(text.contains("recent=/c"), "{text}");
    assert!(text.contains("places=auto"), "{text}");
    let again = Settings::from_file(File::parse(&text));
    assert_eq!(again.view, View::TwoPages);
    assert_eq!(again.zoom, 1.5);
    assert_eq!(again.places, None);
}

#[test]
fn a_number_stays_in_its_range_and_the_menubar_is_written_once_set() {
    let s = Settings::from_file(File::parse("history=99999\naccent=#0a0b0c\n"));
    assert_eq!(s.history, 10_000);
    assert_eq!(s.look.accent, [10, 11, 12]);
    let mut s = Settings::default();
    s.store();
    assert!(!s.file().text().contains("show_menubar"));
    s.show_menubar = true;
    s.store();
    assert!(s.file().text().contains("show_menubar=true"));
}

#[derive(Clone, Debug, rivet_app::Settings)]
#[settings(program = "rivet-example-shared", reload)]
pub struct Shared {
    #[key("count")]
    pub count: u32,
    #[file]
    file: File,
}

fn elsewhere() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("rivet-app-elsewhere-{}", std::process::id())).join("settings")
}

#[derive(Clone, Debug, rivet_app::Settings)]
#[settings(program = "rivet-example-elsewhere", reload, path = elsewhere)]
pub struct Elsewhere {
    #[key("count")]
    pub count: u32,
    #[file]
    file: File,
}

#[test]
fn a_file_kept_somewhere_of_its_own() {
    let mut s = Elsewhere::load();
    s.count = 7;
    s.save();
    rivet_xdg::settings::write_key(&elsewhere(), "other", 1).unwrap();
    s.count = 8;
    s.save();
    assert_eq!(std::fs::read_to_string(elsewhere()).unwrap(), "count=8\nother=1\n");
    assert_eq!(Elsewhere::load().count, 8);
    std::fs::remove_dir_all(elsewhere().parent().unwrap()).unwrap();
}

/// Dark until a mode is picked.
fn dark_first(file: &File) -> Appearance {
    let mut look = Appearance::load(file);
    if file.get("theme").is_none() {
        look.mode = rivet_look::theme::Mode::Dark;
    }
    look
}

#[derive(Clone, Debug, rivet_app::Settings)]
#[settings(program = "rivet-example-lists")]
pub struct Lists {
    #[look(with = dark_first)]
    pub look: Appearance,
    #[key("groups", with = rivet_app::settings::commas)]
    pub groups: Vec<String>,
    #[key("recent", with = rivet_app::settings::units)]
    pub recent: Vec<std::path::PathBuf>,
    #[file]
    file: File,
}

#[test]
fn lists_on_one_line_and_a_look_read_its_own_way() {
    use rivet_look::theme::Mode;
    assert_eq!(Lists::default().look.mode, Mode::Dark);
    let mut s = Lists::from_file(File::parse("theme=light\ngroups= Friends,, Work\nrecent=/a\u{1f}/b, c\n"));
    assert_eq!(s.look.mode, Mode::Light);
    assert_eq!(s.groups, ["Friends", "Work"]);
    assert_eq!(s.recent, [std::path::PathBuf::from("/a"), "/b, c".into()]);
    s.groups.push("Family".into());
    s.recent.remove(0);
    s.store();
    assert!(s.file().text().contains("groups=Friends,Work,Family\nrecent=/b, c\n"), "{}", s.file().text());
}

#[test]
fn saving_is_held_or_keeps_what_others_wrote() {
    let dir = rivet_app::test::TempDir::new("held");
    // SAFETY: the other tests in this file read no variables.
    unsafe { std::env::set_var("XDG_CONFIG_HOME", dir.path()) };
    let mut s = Settings::default();
    s.save();
    assert!(!dir.path().join("rivet-example").exists());

    // Another program writes its own key after this one read the file: reload keeps it.
    let mut shared = Shared::load();
    rivet_xdg::settings::write_key(&rivet_xdg::settings::path(Shared::PROGRAM), "format", "rgb").unwrap();
    shared.count = 3;
    shared.save();
    let back = Shared::load();
    assert_eq!((back.count, back.file().get("format")), (3, Some("rgb")));
}
