//! Where each app is. An assistant's settings need a command that runs, and that depends on how
//! the app got here: a package puts it in `/usr/bin`, an installer in `~/.local/bin`, and an
//! AppImage has no command on the PATH at all, only the file the person downloaded. So each app
//! writes down its own command when it starts ([Registry::announce], [Entry::here]): one small JSON file
//! per app in `~/.local/share/FAMILY/apps`, with its version and its tools. `PROGRAM mcp --all`
//! ([crate::hub]) reads the folder to serve every app's tools, and an entry whose command is gone
//! is removed by the next app that starts.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::{Tool, full_name, valid_name};

/// How an app got here, as far as its path tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Install {
    /// An AppImage: the command is the AppImage file itself (`$APPIMAGE`).
    AppImage,
    /// Outside the person's home: a distribution's package, or an image that ships the app.
    System,
    /// In the person's home: an installer, `cargo install`, a build from source put there.
    User,
    /// In a cargo `target` folder: a build being worked on. Not written to the registry.
    Build,
}

impl Install {
    pub fn word(self) -> &'static str {
        match self {
            Install::AppImage => "appimage",
            Install::System => "system",
            Install::User => "user",
            Install::Build => "build",
        }
    }

    fn parse(word: &str) -> Option<Install> {
        [Install::AppImage, Install::System, Install::User, Install::Build].into_iter().find(|i| i.word() == word)
    }
}

/// What a running program knows about where it is: what [Here::now] reads from the process, or
/// made up for a check.
#[derive(Clone, Debug, Default)]
pub struct Here {
    /// The program's own file (`std::env::current_exe`).
    pub exe: PathBuf,
    /// `$APPIMAGE`: the AppImage file, when the program runs from one.
    pub appimage: Option<PathBuf>,
    /// `$APPDIR`: where that AppImage is mounted.
    pub appdir: Option<PathBuf>,
    /// The folders of `$PATH`.
    pub path: Vec<PathBuf>,
    /// The person's home folder.
    pub home: Option<PathBuf>,
}

impl Here {
    pub fn now() -> Here {
        let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        Here { exe: std::env::current_exe().unwrap_or_default(), appimage: var("APPIMAGE"), appdir: var("APPDIR"), path: std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default(), home: var("HOME") }
    }

    /// The command that runs this program again, and how it was installed.
    ///
    /// From an AppImage it is the AppImage file, but only when this program is inside it: a
    /// program an AppImage started inherits `$APPIMAGE` without being in it. Otherwise it is the
    /// program's place on the PATH when that leads to this same file (`~/.local/bin/notes`, which
    /// stays put when an update swaps what it points at), else the file itself.
    pub fn command(&self, program: &str) -> (PathBuf, Install) {
        if let (Some(image), Some(dir)) = (&self.appimage, &self.appdir)
            && image.is_absolute()
            && self.exe.starts_with(dir)
        {
            return (image.clone(), Install::AppImage);
        }
        let real = std::fs::canonicalize(&self.exe).unwrap_or_else(|_| self.exe.clone());
        let names = [Some(program), self.exe.file_name().and_then(|n| n.to_str())];
        let on_path = self.path.iter().filter(|d| d.is_absolute()).flat_map(|d| names.iter().flatten().map(move |n| d.join(n))).find(|p| std::fs::canonicalize(p).is_ok_and(|c| c == real));
        let command = on_path.unwrap_or_else(|| self.exe.clone());
        let parts: Vec<&str> = command.components().filter_map(|c| c.as_os_str().to_str()).collect();
        let install = if parts.windows(2).any(|w| w[0] == "target" && matches!(w[1], "debug" | "release")) || parts.windows(3).any(|w| w[0] == "target" && matches!(w[2], "debug" | "release")) {
            Install::Build
        } else if self.home.as_ref().is_some_and(|h| command.starts_with(h)) {
            Install::User
        } else {
            Install::System
        };
        (command, install)
    }
}

/// One app in the registry.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// The front of its tools' names: `notes`.
    pub id: String,
    /// Its program's name: `rivet-notes`.
    pub program: String,
    /// Its name for a person: `Rivet Notes`.
    pub name: String,
    pub version: String,
    /// The command that runs it, an absolute path: `COMMAND mcp` is its tool server.
    pub command: String,
    pub install: Install,
    /// Its tools as it declares them: each one's full name, title, first sentence and effect.
    pub tools: Vec<Value>,
}

impl Entry {
    /// This running program's entry.
    pub fn here(id: &str, program: &str, name: &str, version: &str, tools: &[Tool]) -> Option<Entry> {
        Entry::at(&Here::now(), id, program, name, version, tools)
    }

    /// The entry of a program that is where `here` says. None when its path isn't text.
    pub fn at(here: &Here, id: &str, program: &str, name: &str, version: &str, tools: &[Tool]) -> Option<Entry> {
        let (command, install) = here.command(program);
        let tools = tools.iter().map(|t| json!({ "name": full_name(id, t.name), "title": t.title, "about": t.about(), "effect": t.effect.word() })).collect();
        Some(Entry { id: id.into(), program: program.into(), name: name.into(), version: version.into(), command: command.to_str()?.to_string(), install, tools })
    }

    fn json(&self) -> Value {
        json!({ "id": self.id, "program": self.program, "name": self.name, "version": self.version, "command": self.command, "install": self.install.word(), "tools": self.tools })
    }

    /// An entry from its file's text. None unless it has an id an assistant can be given and a
    /// command that is an absolute path.
    pub fn parse(text: &str) -> Option<Entry> {
        let v: Value = serde_json::from_str(text).ok()?;
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        let (id, command) = (s("id")?, s("command")?);
        if !valid_name(&id) || !Path::new(&command).is_absolute() {
            return None;
        }
        Some(Entry {
            program: s("program").unwrap_or_else(|| id.clone()),
            name: s("name").unwrap_or_else(|| id.clone()),
            version: s("version").unwrap_or_default(),
            install: s("install").and_then(|i| Install::parse(&i)).unwrap_or(Install::System),
            tools: v.get("tools").and_then(Value::as_array).cloned().unwrap_or_default(),
            id,
            command,
        })
    }
}

/// The XDG data folder: `$XDG_DATA_HOME`, or `~/.local/share`.
fn data_home() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share"))
}

/// The registry's folder.
#[derive(Clone, Debug)]
pub struct Registry {
    pub dir: PathBuf,
}

impl Registry {
    /// A family's registry: `~/.local/share/FAMILY/apps`.
    pub fn of(family: &str) -> Registry {
        Registry { dir: data_home().join(family).join("apps") }
    }

    pub fn at(dir: impl Into<PathBuf>) -> Registry {
        Registry { dir: dir.into() }
    }

    fn file(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }

    /// Writes an app's entry, when it isn't there already as it is, and removes the entries whose
    /// command is gone. A build in a cargo `target` folder is left out.
    pub fn announce(&self, entry: &Entry) -> std::io::Result<()> {
        if entry.install == Install::Build || !valid_name(&entry.id) {
            return Ok(());
        }
        self.write(entry)?;
        self.prune();
        Ok(())
    }

    /// Writes an entry whatever its install, in one step, so a reader never sees half of one.
    pub fn write(&self, entry: &Entry) -> std::io::Result<()> {
        let text = format!("{:#}\n", entry.json());
        let file = self.file(&entry.id);
        if std::fs::read_to_string(&file).is_ok_and(|t| t == text) {
            return Ok(());
        }
        std::fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(format!(".{}.{}.tmp", entry.id, std::process::id()));
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, file)
    }

    /// Removes the entries that can't be read or whose command is gone.
    pub fn prune(&self) {
        let Ok(dir) = std::fs::read_dir(&self.dir) else { return };
        for f in dir.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "json")) {
            let entry = std::fs::read_to_string(&f).ok().and_then(|t| Entry::parse(&t));
            if !entry.is_some_and(|e| Path::new(&e.command).is_file()) {
                let _ = std::fs::remove_file(f);
            }
        }
    }

    /// The apps whose command is still there, by id. An entry is taken at its file's name, so
    /// two files can't claim one id.
    pub fn entries(&self) -> Vec<Entry> {
        let Ok(dir) = std::fs::read_dir(&self.dir) else { return Vec::new() };
        let mut all: Vec<Entry> = dir
            .flatten()
            .map(|f| f.path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .filter_map(|p| {
                let e = Entry::parse(&std::fs::read_to_string(&p).ok()?)?;
                (p.file_stem().and_then(|s| s.to_str()) == Some(e.id.as_str()) && Path::new(&e.command).is_file()).then_some(e)
            })
            .collect();
        all.sort_by(|a, b| a.id.cmp(&b.id));
        all
    }

    /// One app's entry, if its command is still there.
    pub fn entry(&self, id: &str) -> Option<Entry> {
        self.entries().into_iter().find(|e| e.id == id)
    }
}

/// The first place on the PATH with a file called `program`.
pub fn on_path(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).filter(|d| d.is_absolute()).map(|d| d.join(program)).find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Temp(PathBuf);

    impl Temp {
        fn new(name: &str) -> Temp {
            let dir = std::env::temp_dir().join(format!("driftpin-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Temp(std::fs::canonicalize(dir).unwrap())
        }

        fn file(&self, path: &str) -> PathBuf {
            let p = self.0.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, "#!/bin/sh\n").unwrap();
            p
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_command_follows_how_the_app_was_installed() {
        let t = Temp::new("command");
        let home = t.0.join("home/me");
        // A distribution's package, and an image that ships the app: /usr/bin, on the PATH.
        let usr = t.file("usr/bin/rivet-notes");
        let here = Here { exe: usr.clone(), path: vec![t.0.join("usr/bin")], home: Some(home.clone()), ..Here::default() };
        assert_eq!(here.command("rivet-notes"), (usr.clone(), Install::System));
        // An installer's link in ~/.local/bin to a folder of its own: the link, which an update keeps.
        let kept = t.file("home/me/.local/share/installer/notes/1.2.0/rivet-notes");
        std::fs::create_dir_all(home.join(".local/bin")).unwrap();
        let link = home.join(".local/bin/rivet-notes");
        std::os::unix::fs::symlink(&kept, &link).unwrap();
        let here = Here { exe: kept.clone(), path: vec![t.0.join("usr/bin"), home.join(".local/bin")], home: Some(home.clone()), ..Here::default() };
        assert_eq!(here.command("rivet-notes"), (link.clone(), Install::User));
        // Not on the PATH at all: the file itself.
        let here = Here { exe: kept.clone(), path: Vec::new(), home: Some(home.clone()), ..Here::default() };
        assert_eq!(here.command("rivet-notes"), (kept.clone(), Install::User));
        // An AppImage: the file the person downloaded, not the program inside its mount.
        let image = t.file("home/me/Apps/Rivet Notes.AppImage");
        let mount = t.0.join("tmp/.mount_RivetAbc");
        let inside = t.file("tmp/.mount_RivetAbc/usr/bin/rivet-notes");
        let here = Here { exe: inside, appimage: Some(image.clone()), appdir: Some(mount.clone()), path: vec![mount.join("usr/bin")], home: Some(home.clone()) };
        assert_eq!(here.command("rivet-notes"), (image.clone(), Install::AppImage));
        // A program that AppImage started isn't in it, whatever the environment it was handed says.
        let here = Here { exe: usr.clone(), appimage: Some(image), appdir: Some(mount), path: vec![t.0.join("usr/bin")], home: Some(home.clone()) };
        assert_eq!(here.command("rivet-notes"), (usr, Install::System));
        // A build being worked on.
        let built = t.file("home/me/src/apps/target/debug/rivet-notes");
        let cross = t.file("home/me/src/apps/target/x86_64-unknown-linux-gnu/release/rivet-notes");
        for exe in [built, cross] {
            assert_eq!(Here { exe: exe.clone(), home: Some(home.clone()), ..Here::default() }.command("rivet-notes"), (exe, Install::Build));
        }
    }

    #[test]
    fn apps_write_themselves_down_and_stale_entries_go() {
        let t = Temp::new("registry");
        let r = Registry::at(t.0.join("share/family/apps"));
        assert!(r.entries().is_empty());
        let tools = [Tool::reads("search", "Search notes", "Find notes. By their words.", json!({})), Tool::destroys("write_note", "Write a note", "Replace a note.", json!({}))];
        let usr = t.file("usr/bin/rivet-notes");
        let here = Here { exe: usr.clone(), path: vec![t.0.join("usr/bin")], ..Here::default() };
        let notes = Entry::at(&here, "notes", "rivet-notes", "Rivet Notes", "1.2.0", &tools).unwrap();
        assert_eq!(notes.tools, [json!({ "name": "notes_search", "title": "Search notes", "about": "Find notes.", "effect": "reads" }), json!({ "name": "notes_write_note", "title": "Write a note", "about": "Replace a note.", "effect": "destroys" })]);
        r.announce(&notes).unwrap();
        let written = std::fs::metadata(r.file("notes")).unwrap().modified().unwrap();
        r.announce(&notes).unwrap();
        assert_eq!(std::fs::metadata(r.file("notes")).unwrap().modified().unwrap(), written, "an entry that hasn't changed isn't written again");
        assert_eq!(r.entries(), std::slice::from_ref(&notes));
        assert_eq!(r.entry("notes").map(|e| e.command), Some(usr.to_str().unwrap().to_string()));
        // An AppImage that was moved away, a build, a file that isn't an entry, and one under another's name.
        let image = t.file("Apps/Files.AppImage");
        let files = Entry { id: "files".into(), program: "rivet-files".into(), name: "Rivet Files".into(), version: "2.0.0".into(), command: image.to_str().unwrap().into(), install: Install::AppImage, tools: Vec::new() };
        r.announce(&files).unwrap();
        r.announce(&Entry { id: "edit".into(), install: Install::Build, ..files.clone() }).unwrap();
        std::fs::write(r.dir.join("broken.json"), "{").unwrap();
        std::fs::write(r.dir.join("calendar.json"), format!("{}", notes.json())).unwrap();
        assert_eq!(r.entries().iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["files", "notes"]);
        std::fs::remove_file(&image).unwrap();
        assert_eq!(r.entries(), std::slice::from_ref(&notes), "an entry whose command is gone isn't offered");
        r.announce(&notes).unwrap();
        assert!(!r.file("files").exists() && !r.dir.join("broken.json").exists(), "the next app to start removes it");
        assert!(Entry::parse(r#"{"id":"notes","command":"rivet-notes"}"#).is_none(), "a command is an absolute path");
        assert!(Entry::parse(r#"{"id":"no tes","command":"/usr/bin/rivet-notes"}"#).is_none());
    }
}
