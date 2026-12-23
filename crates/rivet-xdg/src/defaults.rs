//! Default apps by role (web browser, email, terminal…): the file types each role covers, the
//! installed apps that can take it, and choosing one. Choices go in the desktop's own lists,
//! `mimeapps.list` and, for the terminal, `xdg-terminals.list` (the xdg-terminal-exec
//! standard), so every app and desktop sees them.

use std::path::{Path, PathBuf};

use crate::launch::{self, DesktopApp};
use crate::places;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Browser,
    Email,
    Files,
    Terminal,
    Editor,
    Music,
    Video,
    Pictures,
    Documents,
    Archives,
    Calendar,
}

impl Role {
    pub const ALL: [Role; 11] = [Role::Browser, Role::Email, Role::Files, Role::Terminal, Role::Editor, Role::Music, Role::Video, Role::Pictures, Role::Documents, Role::Archives, Role::Calendar];

    pub fn label(self) -> &'static str {
        match self {
            Role::Browser => rivet_i18n::t!("role-browser"),
            Role::Email => rivet_i18n::t!("role-email"),
            Role::Files => rivet_i18n::t!("role-files"),
            Role::Terminal => rivet_i18n::t!("role-terminal"),
            Role::Editor => rivet_i18n::t!("role-editor"),
            Role::Music => rivet_i18n::t!("role-music"),
            Role::Video => rivet_i18n::t!("role-video"),
            Role::Pictures => rivet_i18n::t!("role-pictures"),
            Role::Documents => rivet_i18n::t!("role-documents"),
            Role::Archives => rivet_i18n::t!("role-archives"),
            Role::Calendar => rivet_i18n::t!("role-calendar"),
        }
    }

    /// The types set when an app is chosen, the first being the one that says which app has the
    /// role now. Music, video and pictures also take every other type of theirs the app lists.
    fn types(self) -> &'static [&'static str] {
        match self {
            Role::Browser => &["x-scheme-handler/http", "x-scheme-handler/https", "text/html", "application/xhtml+xml"],
            Role::Email => &["x-scheme-handler/mailto", "message/rfc822"],
            Role::Files => &["inode/directory"],
            Role::Terminal => &[],
            Role::Editor => &[
                "text/plain",
                "text/markdown",
                "text/x-csrc",
                "text/x-chdr",
                "text/x-c++src",
                "text/x-c++hdr",
                "text/x-rust",
                "text/x-python",
                "text/x-go",
                "text/x-java",
                "text/javascript",
                "application/javascript",
                "text/css",
                "application/json",
                "application/xml",
                "text/xml",
                "application/toml",
                "application/x-yaml",
                "text/x-shellscript",
                "application/x-shellscript",
                "text/x-log",
                "text/x-makefile",
                "text/x-cmake",
                "text/x-diff",
                "text/x-patch",
            ],
            Role::Music => &["audio/mpeg", "audio/flac", "audio/x-flac", "audio/ogg", "audio/x-vorbis+ogg", "audio/opus", "audio/x-opus+ogg", "audio/wav", "audio/x-wav", "audio/mp4", "audio/x-m4a", "audio/aac", "audio/webm"],
            Role::Video => &["video/mp4", "video/x-matroska", "video/webm", "video/quicktime", "video/x-msvideo", "video/mpeg", "video/ogg", "video/x-flv", "video/3gpp", "video/x-ms-wmv"],
            Role::Pictures => &["image/png", "image/jpeg", "image/gif", "image/webp", "image/bmp", "image/tiff", "image/svg+xml", "image/avif", "image/heif", "image/jxl"],
            Role::Documents => &["application/pdf", "application/x-pdf", "application/epub+zip", "image/vnd.djvu", "application/vnd.comicbook+zip", "application/x-cbz", "application/vnd.comicbook-rar", "application/x-cbr", "application/x-cb7", "application/oxps"],
            Role::Archives => &[
                "application/zip",
                "application/x-tar",
                "application/x-compressed-tar",
                "application/x-xz-compressed-tar",
                "application/x-bzip-compressed-tar",
                "application/x-bzip2-compressed-tar",
                "application/x-zstd-compressed-tar",
                "application/x-7z-compressed",
                "application/vnd.rar",
                "application/x-rar",
                "application/gzip",
                "application/x-xz",
                "application/x-bzip2",
                "application/zstd",
            ],
            Role::Calendar => &["text/calendar", "x-scheme-handler/webcal", "x-scheme-handler/webcals"],
        }
    }

    /// The media type whose every type an app lists goes with the role.
    fn media(self) -> Option<&'static str> {
        match self {
            Role::Music => Some("audio/"),
            Role::Video => Some("video/"),
            Role::Pictures => Some("image/"),
            _ => None,
        }
    }

    /// Whether the app can open this type: it lists it or its whole media type (`video/*`). An
    /// editor listing plain text opens every text type of the role, since they are all plain text.
    fn opens(self, app: &DesktopApp, mime: &str) -> bool {
        let wild = format!("{}/*", mime.split('/').next().unwrap_or(""));
        app.mimes.iter().any(|m| m == mime || *m == wild) || (self == Role::Editor && app.mimes.iter().any(|m| m == "text/plain"))
    }

    /// The installed apps that can take the role, in the order given.
    pub fn apps(self, all: &[DesktopApp]) -> Vec<&DesktopApp> {
        match self {
            Role::Terminal => all.iter().filter(|a| a.categories.iter().any(|c| c == "TerminalEmulator")).collect(),
            _ => all.iter().filter(|a| self.opens(a, self.types()[0])).collect(),
        }
    }

    /// The app that has the role now, if one of these.
    pub fn current(self, all: &[DesktopApp]) -> Option<&DesktopApp> {
        match self {
            Role::Terminal => launch::terminal_app(all),
            _ => launch::default_app(all, self.types()[0]),
        }
    }

    /// Every type choosing this app sets: the role's types it opens, and for music, video and
    /// pictures the other types of theirs it lists.
    pub fn types_for(self, app: &DesktopApp) -> Vec<String> {
        let mut v: Vec<String> = self.types().iter().filter(|t| self.opens(app, t)).map(|t| t.to_string()).collect();
        if let Some(media) = self.media() {
            for m in app.mimes.iter().filter(|m| m.starts_with(media) && !m.ends_with("/*")) {
                if !v.contains(m) {
                    v.push(m.clone());
                }
            }
        }
        v
    }

    /// Give the role to this app, in the person's own lists.
    pub fn choose(self, app: &DesktopApp) -> Result<(), String> {
        match self {
            Role::Terminal => set_terminal(&app.id),
            _ => set_defaults(&app.id, &self.types_for(app)),
        }
    }
}

/// The desktops named in `XDG_CURRENT_DESKTOP`, in lower case, as their own lists are named.
pub(crate) fn desktops() -> Vec<String> {
    std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().split(':').filter(|d| !d.is_empty()).map(str::to_lowercase).collect()
}

/// Write a file whole, so no other program reads it half-written.
fn write_whole(path: &Path, text: &str) -> Result<(), String> {
    let tmp = path.with_extension("rivet-new");
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| format!("Couldn't save {}: {e}", path.display()))
}

/// Make `app` the default for each of `types` in the person's own mimeapps.list. A desktop's own
/// list beside it (`gnome-mimeapps.list`) is read first, so a type it names changes there too.
pub fn set_defaults(app: &str, types: &[String]) -> Result<(), String> {
    set_defaults_in(&places::config_home(), &desktops(), app, types)
}

fn set_defaults_in(dir: &Path, desktops: &[String], app: &str, types: &[String]) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("Couldn't make {}: {e}", dir.display()))?;
    let main = dir.join("mimeapps.list");
    write_whole(&main, &with_defaults(&std::fs::read_to_string(&main).unwrap_or_default(), app, types))?;
    for de in desktops {
        let f = dir.join(format!("{de}-mimeapps.list"));
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        let named = launch::parse_defaults(&text);
        let named: Vec<String> = types.iter().filter(|t| named.contains_key(t.as_str())).cloned().collect();
        if !named.is_empty() {
            write_whole(&f, &with_defaults(&text, app, &named))?;
        }
    }
    Ok(())
}

/// A mimeapps.list with `app` the default for each of `types`: a type already there keeps its
/// place (later lines for it go), the rest go at the end of [Default Applications], and every
/// other line stays as it was.
fn with_defaults(text: &str, app: &str, types: &[String]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut done: Vec<&str> = Vec::new();
    let mut in_default = false;
    let mut had_section = false;
    let rest = |done: &[&str], out: &mut Vec<String>| {
        // Before the blank lines that end the section, so they still part it from the next.
        let at = out.len() - out.iter().rev().take_while(|l| l.trim().is_empty()).count();
        let lines: Vec<String> = types.iter().filter(|t| !done.contains(&t.as_str())).map(|t| format!("{t}={app};")).collect();
        out.splice(at..at, lines);
    };
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            if in_default {
                rest(&done, &mut out);
            }
            in_default = t == "[Default Applications]";
            had_section |= in_default;
            out.push(line.to_string());
            continue;
        }
        if in_default
            && let Some((k, _)) = t.split_once('=')
            && let Some(ty) = types.iter().find(|ty| ty.as_str() == k.trim())
        {
            if !done.contains(&ty.as_str()) {
                done.push(ty);
                out.push(format!("{ty}={app};"));
            }
            continue;
        }
        out.push(line.to_string());
    }
    if in_default {
        rest(&done, &mut out);
    }
    if !had_section {
        if out.last().is_some_and(|l| !l.trim().is_empty()) {
            out.push(String::new());
        }
        out.push("[Default Applications]".into());
        rest(&done, &mut out);
    }
    let mut s = out.join("\n");
    s.push('\n');
    s
}

/// The terminals chosen in the xdg-terminals.list files, the person's first and then the
/// system's, each desktop's own list before the shared one. A terminal turned off (`-id`) in an
/// earlier list stays off, whatever later lists say.
pub fn chosen_terminals() -> Vec<String> {
    let mut dirs = vec![places::config_home()];
    let sys = std::env::var("XDG_CONFIG_DIRS").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/etc/xdg".into());
    dirs.extend(sys.split(':').map(PathBuf::from));
    chosen_terminals_in(&dirs, &desktops())
}

fn chosen_terminals_in(dirs: &[PathBuf], desktops: &[String]) -> Vec<String> {
    let mut on: Vec<String> = Vec::new();
    let mut off: Vec<String> = Vec::new();
    for dir in dirs {
        let names = desktops.iter().map(|d| format!("{d}-xdg-terminals.list")).chain(["xdg-terminals.list".to_string()]);
        for name in names {
            let Ok(text) = std::fs::read_to_string(dir.join(name)) else { continue };
            for (enabled, id) in terminal_entries(&text) {
                if on.contains(&id) || off.contains(&id) {
                    continue;
                }
                if enabled { on.push(id) } else { off.push(id) }
            }
        }
    }
    on
}

/// A terminals list's entries: whether each is turned on, and its desktop id (without an
/// `:action`).
fn terminal_entries(text: &str) -> Vec<(bool, String)> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (on, l) = match l.strip_prefix('-') {
                Some(rest) => (false, rest),
                None => (true, l.strip_prefix('+').unwrap_or(l)),
            };
            (on, l.split(':').next().unwrap_or(l).trim().to_string())
        })
        .filter(|(_, id)| !id.is_empty())
        .collect()
}

/// Make this terminal the first choice in the person's own xdg-terminals.list, and in a
/// desktop's own list beside it (read first) when there is one.
pub fn set_terminal(id: &str) -> Result<(), String> {
    set_terminal_in(&places::config_home(), &desktops(), id)
}

fn set_terminal_in(dir: &Path, desktops: &[String], id: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("Couldn't make {}: {e}", dir.display()))?;
    let main = dir.join("xdg-terminals.list");
    write_whole(&main, &with_terminal(&std::fs::read_to_string(&main).unwrap_or_default(), id))?;
    for de in desktops {
        let f = dir.join(format!("{de}-xdg-terminals.list"));
        if let Ok(text) = std::fs::read_to_string(&f) {
            write_whole(&f, &with_terminal(&text, id))?;
        }
    }
    Ok(())
}

/// A terminals list with `id` first: its other lines for that terminal go, and the comments at
/// the top and every other entry stay.
fn with_terminal(text: &str, id: &str) -> String {
    let mut out: Vec<String> = text.lines().filter(|l| terminal_entries(l).first().is_none_or(|(_, e)| e != id)).map(String::from).collect();
    let at = out.iter().position(|l| !l.trim().is_empty() && !l.trim().starts_with('#')).unwrap_or(out.len());
    out.insert(at, id.to_string());
    let mut s = out.join("\n");
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, mimes: &[&str]) -> DesktopApp {
        DesktopApp { id: id.into(), name: id.into(), exec: String::new(), icon: String::new(), mimes: mimes.iter().map(|m| m.to_string()).collect(), categories: Vec::new(), terminal: false }
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rivet-xdg-defaults-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn choosing_keeps_every_other_line() {
        let before = "# mine\n[Added Associations]\nvideo/mp4=old.desktop;\n\n[Default Applications]\nimage/png=view.desktop\nvideo/mp4=old.desktop;\nvideo/mp4=older.desktop\n\n[Removed Associations]\ntext/plain=nope.desktop;\n";
        let after = with_defaults(before, "play.desktop", &["video/mp4".into(), "video/webm".into()]);
        assert_eq!(after, "# mine\n[Added Associations]\nvideo/mp4=old.desktop;\n\n[Default Applications]\nimage/png=view.desktop\nvideo/mp4=play.desktop;\nvideo/webm=play.desktop;\n\n[Removed Associations]\ntext/plain=nope.desktop;\n");
        assert_eq!(with_defaults(&after, "play.desktop", &["video/mp4".into(), "video/webm".into()]), after);
    }

    #[test]
    fn a_list_without_defaults_gets_the_section() {
        assert_eq!(with_defaults("", "web.desktop", &["text/html".into()]), "[Default Applications]\ntext/html=web.desktop;\n");
        assert_eq!(with_defaults("[Added Associations]\na/b=x.desktop;", "web.desktop", &["text/html".into()]), "[Added Associations]\na/b=x.desktop;\n\n[Default Applications]\ntext/html=web.desktop;\n");
    }

    #[test]
    fn a_role_sets_only_what_the_app_opens() {
        let cinema = app("cinema.desktop", &["video/mp4", "video/x-matroska", "video/dv", "audio/flac"]);
        assert_eq!(Role::Video.types_for(&cinema), ["video/mp4", "video/x-matroska", "video/dv"]);
        assert_eq!(Role::Music.types_for(&cinema), ["audio/flac"]);
        let wild = app("all.desktop", &["image/*"]);
        assert!(Role::Pictures.types_for(&wild).contains(&"image/webp".to_string()));
        let edit = app("edit.desktop", &["text/plain"]);
        assert!(Role::Editor.types_for(&edit).contains(&"application/json".to_string()));
        assert!(Role::Browser.types_for(&edit).is_empty());
        let apps = [cinema, edit, app("web.desktop", &["x-scheme-handler/http", "text/html"])];
        assert_eq!(Role::Browser.apps(&apps).iter().map(|a| a.id.as_str()).collect::<Vec<_>>(), ["web.desktop"]);
    }

    #[test]
    fn defaults_round_trip_through_a_temporary_list() {
        let dir = temp("mime");
        std::fs::write(dir.join("mimeapps.list"), "[Default Applications]\nx-scheme-handler/capy=capy.desktop\ntext/html=old.desktop\n").unwrap();
        std::fs::write(dir.join("sway-mimeapps.list"), "[Default Applications]\ntext/html=old.desktop\nimage/png=view.desktop\n").unwrap();
        let types: Vec<String> = ["x-scheme-handler/http", "text/html"].map(String::from).to_vec();
        set_defaults_in(&dir, &["sway".into(), "gnome".into()], "web.desktop", &types).unwrap();
        let main = launch::parse_defaults(&std::fs::read_to_string(dir.join("mimeapps.list")).unwrap());
        assert_eq!(main.get("text/html").map(String::as_str), Some("web.desktop"));
        assert_eq!(main.get("x-scheme-handler/http").map(String::as_str), Some("web.desktop"));
        assert_eq!(main.get("x-scheme-handler/capy").map(String::as_str), Some("capy.desktop"));
        let sway = std::fs::read_to_string(dir.join("sway-mimeapps.list")).unwrap();
        assert_eq!(sway, "[Default Applications]\ntext/html=web.desktop;\nimage/png=view.desktop\n");
        assert!(!dir.join("gnome-mimeapps.list").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_chosen_terminal_goes_first_and_the_rest_stay() {
        let before = "# terminals\n+kitty.desktop\nfoot.desktop:server\n-xterm.desktop\nrivet-terminal.desktop\n";
        assert_eq!(with_terminal(before, "foot.desktop"), "# terminals\nfoot.desktop\n+kitty.desktop\n-xterm.desktop\nrivet-terminal.desktop\n");
        assert_eq!(with_terminal("", "foot.desktop"), "foot.desktop\n");
    }

    #[test]
    fn terminals_round_trip_through_temporary_lists() {
        let home = temp("term-home");
        let sys = temp("term-sys");
        std::fs::write(sys.join("xdg-terminals.list"), "-kitty.desktop\nxterm.desktop\n").unwrap();
        std::fs::write(home.join("niri-xdg-terminals.list"), "kitty.desktop\n").unwrap();
        let dirs = [home.clone(), sys.clone()];
        let niri = ["niri".to_string()];
        assert_eq!(chosen_terminals_in(&dirs, &niri), ["kitty.desktop", "xterm.desktop"]);
        assert_eq!(chosen_terminals_in(&dirs, &[]), ["xterm.desktop"]);
        set_terminal_in(&home, &niri, "rivet-terminal.desktop").unwrap();
        assert_eq!(chosen_terminals_in(&dirs, &niri), ["rivet-terminal.desktop", "kitty.desktop", "xterm.desktop"]);
        assert_eq!(chosen_terminals_in(&dirs, &[]), ["rivet-terminal.desktop", "xterm.desktop"]);
        std::fs::remove_dir_all(&home).unwrap();
        std::fs::remove_dir_all(&sys).unwrap();
    }
}
