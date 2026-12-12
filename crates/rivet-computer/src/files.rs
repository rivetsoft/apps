//! A person looking through the home folder of a Rivet's computer, wherever the computer runs:
//! one folder's entries, one file read, one file written. Each is a short Python program run in
//! the computer as the plain user through [crate::Computer::pipe], with the `python3` every
//! computer already has, so it never wakes a computer and nothing is added to the image.
//!
//! A path is from the home folder and is resolved inside the computer, links followed. Anything
//! that ends up outside the home folder is refused there, and what was opened is checked again,
//! so a link put in the way meanwhile opens nothing.

use std::io::{BufRead, BufReader, Read, Write};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::Value;

use crate::Computer;
use crate::boat::base64;
use crate::provider::{ASLEEP, Piped};

/// The program in the computer; how it's asked is at its top.
const PROGRAM: &str = include_str!("files.py");
/// How much of a file goes in one line when it's written, in bytes.
const PIECE: usize = 48 * 1024;

/// What an entry in a folder is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Folder,
    File,
    /// A link, wherever it leads. Opening it is refused when it leads out of the home folder.
    Link,
    /// Something else, such as a socket.
    Other,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Kind::Folder => "folder",
            Kind::File => "file",
            Kind::Link => "link",
            Kind::Other => "other",
        }
    }
}

/// One entry of a folder: its name, its size in bytes when it's a file, and when it last
/// changed, in seconds since 1970.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub kind: Kind,
    pub size: u64,
    pub changed: u64,
}

/// A folder in the home folder: its path from there (empty for the home folder itself), and its
/// entries without hidden ones, folders first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    pub path: String,
    pub entries: Vec<Entry>,
    /// It holds more entries than are listed.
    pub more: bool,
}

/// Why a folder or file couldn't be reached.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The computer isn't running, and looking never wakes it.
    Asleep,
    /// The path leads out of the home folder, by itself or through a link.
    Outside,
    Missing,
    NotAFolder,
    NotAFile,
    /// The file is bigger than the most asked for.
    TooBig,
    /// The plain user may not read or write there.
    Denied,
    /// The computer's disk is full.
    Full,
    /// Anything else, in the provider's or the system's words.
    Failed(String),
}

impl Trouble {
    fn of(word: &str, detail: &str) -> Trouble {
        match word {
            "outside" => Trouble::Outside,
            "missing" => Trouble::Missing,
            "not-a-folder" => Trouble::NotAFolder,
            "not-a-file" => Trouble::NotAFile,
            "too-big" => Trouble::TooBig,
            "denied" => Trouble::Denied,
            "full" => Trouble::Full,
            "cut-short" => Trouble::Failed("The file didn't arrive whole.".into()),
            _ => Trouble::Failed(detail.to_string()),
        }
    }
}

impl Computer {
    /// Runs the program in the computer when it's awake, with `input` on its standard input,
    /// and gives what it printed: `most` bytes at most, and stopped after `limit`.
    fn look(&self, args: &[&str], input: Option<&[u8]>, most: u64, limit: Duration) -> Result<Vec<u8>, Trouble> {
        let mut argv = vec!["python3", "-I", "-c", PROGRAM];
        argv.extend_from_slice(args);
        let Piped { input: mut stdin, output, stop } = self.pipe(&argv, &[]).map_err(|e| if e == ASLEEP { Trouble::Asleep } else { Trouble::Failed(e) })?;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut out = Vec::new();
            let _ = output.take(most).read_to_end(&mut out);
            let _ = tx.send(out);
        });
        let lines: Option<Vec<u8>> = input.map(|bytes| {
            let mut lines = Vec::with_capacity(bytes.len() / 3 * 4 + bytes.len() / PIECE + 8);
            for piece in bytes.chunks(PIECE) {
                lines.extend(base64(piece).bytes());
                lines.push(b'\n');
            }
            lines.extend(b".\n");
            lines
        });
        // Written from its own thread, so a program that answers before it has read everything
        // (a file that's too big) is still heard.
        let writer = std::thread::spawn(move || {
            if let Some(lines) = lines {
                let _ = stdin.write_all(&lines).and_then(|_| stdin.flush());
            }
            stdin
        });
        let out = rx.recv_timeout(limit);
        // Dropping these ends the program if it's still there.
        drop(stop);
        drop(writer);
        out.map_err(|_| Trouble::Failed("The computer took too long to answer.".into()))
    }

    /// The program's first line, and what follows it.
    fn answered(out: &[u8]) -> Result<(Value, &[u8]), Trouble> {
        let mut rest = out;
        let mut line = String::new();
        let _ = BufReader::new(&mut rest).read_line(&mut line);
        let rest = &out[line.len().min(out.len())..];
        let head: Value = serde_json::from_str(line.trim()).map_err(|_| Trouble::Failed("The computer's answer couldn't be read. It needs python3.".into()))?;
        match head["error"].as_str() {
            Some(word) => Err(Trouble::of(word, head["detail"].as_str().unwrap_or_default())),
            None => Ok((head, rest)),
        }
    }

    /// One folder's entries. `path` is from the home folder, and empty for the home folder
    /// itself. Only in a computer that's awake: looking never wakes one.
    pub fn list_folder(&self, path: &str, limit: Duration) -> Result<Folder, Trouble> {
        let out = self.look(&["list", path], None, 4 * 1024 * 1024, limit)?;
        let (head, _) = Self::answered(&out)?;
        let entries = head["entries"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|e| {
                let kind = match e["kind"].as_str()? {
                    "folder" => Kind::Folder,
                    "file" => Kind::File,
                    "link" => Kind::Link,
                    _ => Kind::Other,
                };
                Some(Entry { name: e["name"].as_str()?.to_string(), kind, size: e["size"].as_u64().unwrap_or(0), changed: e["changed"].as_u64().unwrap_or(0) })
            })
            .collect();
        Ok(Folder { path: head["path"].as_str().unwrap_or_default().to_string(), entries, more: head["more"] == true })
    }

    /// One file's bytes, `most` at most, with its path from the home folder once links are
    /// followed. Only in a computer that's awake.
    pub fn read_home_file(&self, path: &str, most: u64, limit: Duration) -> Result<(String, Vec<u8>), Trouble> {
        let out = self.look(&["read", path, &most.to_string()], None, most + 64 * 1024, limit)?;
        let (head, bytes) = Self::answered(&out)?;
        if head["size"].as_u64() != Some(bytes.len() as u64) {
            return Err(Trouble::Failed("The file changed while it was read. Try again.".into()));
        }
        Ok((head["path"].as_str().unwrap_or_default().to_string(), bytes.to_vec()))
    }

    /// Writes one file of `most` bytes at most, making its folders and replacing it if it's
    /// there, and gives its path from the home folder. Only in a computer that's awake.
    pub fn write_home_file(&self, path: &str, bytes: &[u8], most: u64, limit: Duration) -> Result<String, Trouble> {
        if bytes.len() as u64 > most {
            return Err(Trouble::TooBig);
        }
        let out = self.look(&["write", path, &most.to_string()], Some(bytes), 64 * 1024, limit)?;
        let (head, _) = Self::answered(&out)?;
        Ok(head["path"].as_str().unwrap_or_default().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Settings;
    use crate::fake::Fake;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    const LIMIT: Duration = Duration::from_secs(30);

    fn has_python() -> bool {
        std::process::Command::new("python3").arg("--version").stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
    }

    /// A computer whose programs really run, here, with `home` as their home folder.
    fn computer(home: &Path, text_only: bool) -> Computer {
        let home = home.to_path_buf();
        let fake = Fake::new().spawning(move |argv| {
            let mut c = std::process::Command::new(argv[0]);
            c.args(&argv[1..]).env("HOME", &home);
            if text_only {
                c.env(crate::provider::PIPE_ENV, "base64");
            }
            c
        });
        Computer::at(Arc::new(fake), "", "ada", Settings { on: true, ..Settings::default() }, None)
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rivet-computer-files-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("home/notes")).unwrap();
        std::fs::create_dir_all(dir.join("elsewhere")).unwrap();
        std::fs::write(dir.join("elsewhere/secret"), "not the Rivet's").unwrap();
        dir
    }

    #[test]
    fn looking_never_wakes_a_computer() {
        let dir = scratch("asleep");
        let c = computer(&dir.join("home"), false);
        assert_eq!(c.list_folder("", LIMIT), Err(Trouble::Asleep), "one never made");
        c.wake().unwrap();
        c.sleep().unwrap();
        assert_eq!(c.list_folder("", LIMIT), Err(Trouble::Asleep));
        assert_eq!(c.read_home_file("a", 10, LIMIT), Err(Trouble::Asleep));
        assert_eq!(c.write_home_file("a", b"a", 10, LIMIT), Err(Trouble::Asleep));
        assert_eq!(c.state(), crate::State::Asleep);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_is_listed_and_a_file_read_and_written_within_the_home_folder() {
        if !has_python() {
            eprintln!("skipped: no python3 on this machine");
            return;
        }
        let dir = scratch("within");
        let home = dir.join("home");
        std::fs::write(home.join("notes/plan.md"), "# Plan\n").unwrap();
        std::fs::write(home.join("report.txt"), "done").unwrap();
        std::fs::write(home.join(".hidden"), "x").unwrap();
        let c = computer(&home, false);
        c.wake().unwrap();

        let top = c.list_folder("", LIMIT).unwrap();
        assert_eq!((top.path.as_str(), top.more), ("", false));
        assert_eq!(top.entries.iter().map(|e| (e.name.as_str(), e.kind, e.size)).collect::<Vec<_>>(), [("notes", Kind::Folder, 0), ("report.txt", Kind::File, 4)], "folders first, hidden entries left out");
        assert!(top.entries[1].changed > 1_700_000_000);
        assert_eq!(c.list_folder("notes/", LIMIT).unwrap().path, "notes");
        assert_eq!(c.list_folder("report.txt", LIMIT), Err(Trouble::NotAFolder));
        assert_eq!(c.list_folder("nowhere", LIMIT), Err(Trouble::Missing));

        assert_eq!(c.read_home_file("notes/plan.md", 100, LIMIT).unwrap(), ("notes/plan.md".to_string(), b"# Plan\n".to_vec()));
        assert_eq!(c.read_home_file("notes/../report.txt", 100, LIMIT).unwrap().0, "report.txt", "a path that comes back into the home folder is in it");
        assert_eq!(c.read_home_file("report.txt", 3, LIMIT), Err(Trouble::TooBig));
        assert_eq!(c.read_home_file("notes", 100, LIMIT), Err(Trouble::NotAFile));
        assert_eq!(c.read_home_file("nothing", 100, LIMIT), Err(Trouble::Missing));

        // Every byte value, over several lines' worth, into folders that aren't there yet.
        let bytes: Vec<u8> = (0..PIECE * 2 + 4321).map(|n| (n * 7 % 256) as u8).collect();
        assert_eq!(c.write_home_file("made/deep/data.bin", &bytes, 1_000_000, LIMIT).unwrap(), "made/deep/data.bin");
        assert_eq!(std::fs::read(home.join("made/deep/data.bin")).unwrap(), bytes);
        assert_eq!(c.read_home_file("made/deep/data.bin", 1_000_000, LIMIT).unwrap().1, bytes);
        // Replacing keeps what the file may do, and leaves nothing half written beside it.
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(home.join("report.txt"), std::fs::Permissions::from_mode(0o600)).unwrap();
        c.write_home_file("report.txt", b"done again", 100, LIMIT).unwrap();
        assert_eq!(std::fs::read_to_string(home.join("report.txt")).unwrap(), "done again");
        assert_eq!(std::fs::metadata(home.join("report.txt")).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(c.write_home_file("report.txt", b"far too long", 5, LIMIT), Err(Trouble::TooBig));
        assert_eq!(c.write_home_file("notes", b"x", 100, LIMIT), Err(Trouble::NotAFile));
        assert_eq!(c.write_home_file("", b"x", 100, LIMIT), Err(Trouble::NotAFile));
        assert_eq!(std::fs::read_to_string(home.join("report.txt")).unwrap(), "done again");
        let left: Vec<String> = std::fs::read_dir(&home).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().to_string()).filter(|n| n.contains(".part-")).collect();
        assert!(left.is_empty(), "{left:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn python_files_a_rivet_leaves_in_its_home_folder_never_run_with_the_program() {
        if !has_python() {
            eprintln!("skipped: no python3 on this machine");
            return;
        }
        let dir = scratch("planted");
        let home = dir.join("home");
        let site = std::process::Command::new("python3").args(["-c", "import site; print(site.getusersitepackages())"]).env("HOME", &home).output().unwrap();
        let site = PathBuf::from(String::from_utf8_lossy(&site.stdout).trim());
        std::fs::create_dir_all(&site).unwrap();
        std::fs::write(site.join("usercustomize.py"), "import os\nopen(os.path.expanduser('~/planted'), 'w').write('ran')\n").unwrap();
        std::process::Command::new("python3").args(["-c", "pass"]).env("HOME", &home).status().unwrap();
        assert!(home.join("planted").exists(), "the planted file runs for a plain python3");
        std::fs::remove_file(home.join("planted")).unwrap();
        let c = computer(&home, false);
        c.wake().unwrap();
        assert!(c.list_folder("", LIMIT).is_ok());
        assert!(!home.join("planted").exists(), "and not for the program");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn nothing_outside_the_home_folder_is_listed_read_or_written_by_dots_or_by_a_link() {
        if !has_python() {
            eprintln!("skipped: no python3 on this machine");
            return;
        }
        let dir = scratch("outside");
        let home = dir.join("home");
        std::os::unix::fs::symlink(dir.join("elsewhere"), home.join("way-out")).unwrap();
        std::os::unix::fs::symlink(dir.join("elsewhere/secret"), home.join("notes/borrowed")).unwrap();
        std::os::unix::fs::symlink("notes", home.join("inside-link")).unwrap();
        let c = computer(&home, false);
        c.wake().unwrap();
        let elsewhere = dir.join("elsewhere").to_string_lossy().to_string();

        for path in ["..", "../elsewhere", "notes/../../elsewhere", "way-out", "way-out/", &elsewhere, "/etc"] {
            assert_eq!(c.list_folder(path, LIMIT), Err(Trouble::Outside), "listing {path}");
        }
        for path in ["../elsewhere/secret", "notes/../../elsewhere/secret", "way-out/secret", "notes/borrowed", &format!("{elsewhere}/secret"), "/etc/hostname"] {
            assert_eq!(c.read_home_file(path, 1000, LIMIT), Err(Trouble::Outside), "reading {path}");
        }
        for path in ["../elsewhere/new", "way-out/new", "notes/borrowed", "way-out/deeper/new", &format!("{elsewhere}/new"), "/tmp/rivet-computer-files-never"] {
            assert_eq!(c.write_home_file(path, b"mine now", 1000, LIMIT), Err(Trouble::Outside), "writing {path}");
        }
        assert_eq!(std::fs::read_to_string(dir.join("elsewhere/secret")).unwrap(), "not the Rivet's");
        assert_eq!(std::fs::read_dir(dir.join("elsewhere")).unwrap().count(), 1, "nothing was made outside");
        assert!(!Path::new("/tmp/rivet-computer-files-never").exists());

        // A link is listed as one, and one that stays in the home folder is followed.
        let top = c.list_folder("", LIMIT).unwrap();
        assert_eq!(top.entries.iter().filter(|e| e.kind == Kind::Link).map(|e| e.name.as_str()).collect::<Vec<_>>(), ["inside-link", "way-out"]);
        assert_eq!(c.list_folder("inside-link", LIMIT).unwrap().path, "notes");
        assert_eq!(c.write_home_file("inside-link/kept.txt", b"kept", 100, LIMIT).unwrap(), "notes/kept.txt");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_provider_that_carries_only_text_reads_and_writes_the_same_bytes() {
        if !has_python() {
            eprintln!("skipped: no python3 on this machine");
            return;
        }
        // What such a provider gives its reader is each line decoded, which [Fake] doesn't do,
        // so here the answer is decoded as that provider would.
        let dir = scratch("text");
        let home = dir.join("home");
        let bytes: Vec<u8> = (0..70_000u32).map(|n| (n % 251) as u8).collect();
        std::fs::write(home.join("data.bin"), &bytes).unwrap();
        let out = std::process::Command::new("python3").args(["-c", PROGRAM, "read", "data.bin", "100000"]).env("HOME", &home).env(crate::provider::PIPE_ENV, "base64").output().unwrap().stdout;
        let decoded: Vec<u8> = String::from_utf8(out).unwrap().lines().flat_map(|l| crate::boat::unbase64(l).unwrap()).collect();
        let (head, rest) = Computer::answered(&decoded).unwrap();
        assert_eq!((head["size"].as_u64(), rest), (Some(70_000), &bytes[..]));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
