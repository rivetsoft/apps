//! The program that marks pictures up (crops them, adds arrows, blurs what shouldn't be read):
//! the one the person names, else the first of Rivet Snip, Satty and Swappy that is installed.
//! A picture reaches it as a file, or as its bytes on standard input with `-` in place of the
//! file, which each of those reads. Shells and apps offer Edit Image only when one is found.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::launch::{self, DesktopApp};

/// The editors looked for, in this order: desktop id, name, program, and the arguments that go
/// before the picture.
const KNOWN: &[(&str, &str, &str, &[&str])] = &[("rivet-snip.desktop", "Rivet Snip", "rivet-snip", &[]), ("com.gabm.satty.desktop", "Satty", "satty", &["--filename"]), ("swappy.desktop", "Swappy", "swappy", &["-f"])];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Editor {
    /// What to call it in the interface ("Rivet Snip").
    pub name: String,
    /// The command line the picture is added to the end of.
    argv: Vec<String>,
}

/// The editor to use. `chosen` is a command line from the person's settings, the picture added
/// to its end (`swappy -f`); empty, or naming a program that isn't installed, means the first of
/// the known ones that is. A known one is found by its program (beside this one, or on the path),
/// else by its desktop entry, whose program may be anywhere (an AppImage).
pub fn find(apps: &[DesktopApp], chosen: &str) -> Option<Editor> {
    let words = launch::split_exec(chosen.trim());
    if let Some(first) = words.first()
        && let Some(program) = installed(first)
    {
        let name = KNOWN.iter().find(|k| k.2 == base(first)).map_or_else(|| base(first).to_string(), |k| k.1.to_string());
        let mut argv = vec![program.to_string_lossy().to_string()];
        argv.extend(words[1..].iter().cloned());
        return Some(Editor { name, argv });
    }
    KNOWN.iter().find_map(|(id, name, program, args)| {
        let entry = apps.iter().find(|a| a.id == *id);
        let found = launch::rivet_program(program).or_else(|| entry.and_then(|a| launch::split_exec(&a.exec).into_iter().next()).and_then(|p| installed(&p)))?;
        let mut argv = vec![found.to_string_lossy().to_string()];
        argv.extend(args.iter().map(|a| a.to_string()));
        Some(Editor { name: entry.map_or_else(|| name.to_string(), |a| a.name.clone()), argv })
    })
}

/// A program's own name, without its folder.
fn base(program: &str) -> &str {
    program.rsplit('/').next().unwrap_or(program)
}

/// The program, when it is there: a path to a file, or a name found on the path.
fn installed(program: &str) -> Option<PathBuf> {
    if program.contains('/') {
        return Some(PathBuf::from(program)).filter(|p| p.is_file());
    }
    launch::rivet_program(program)
}

impl Editor {
    /// The command line that opens `picture` (`-`: standard input).
    pub fn args(&self, picture: &str) -> Vec<String> {
        let mut v = self.argv.clone();
        v.push(picture.to_string());
        v
    }

    /// Open a picture file. What the editor saves goes where it decides (Rivet Snip makes a
    /// new file beside it).
    pub fn open(&self, file: &Path) -> Result<(), String> {
        let args = self.args(&file.to_string_lossy());
        launch::spawn(Path::new(&args[0]), &args[1..])
    }

    /// Open a picture that isn't a file (one from the clipboard), handed over on standard input.
    pub fn open_bytes(&self, bytes: Vec<u8>) -> Result<(), String> {
        let args = self.args("-");
        let mut cmd = Command::new(&args[0]);
        cmd.args(&args[1..]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
        cmd.envs(launch::ENV.read().unwrap_or_else(|e| e.into_inner()).iter().map(|(k, v)| (k, v)));
        let mut child = cmd.spawn().map_err(|e| rivet_i18n::t!("cant-start", program = self.name.as_str(), error = e.to_string()))?;
        let stdin = child.stdin.take();
        // Written and waited for off to the side: the editor reads it all before it shows.
        let _ = std::thread::Builder::new().name("picture editor".into()).stack_size(64 * 1024).spawn(move || {
            if let Some(mut s) = stdin {
                let _ = s.write_all(&bytes);
            }
            let _ = child.wait();
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_goes_last() {
        let e = Editor { name: "Swappy".into(), argv: vec!["/usr/bin/swappy".into(), "-f".into()] };
        assert_eq!(e.args("/p/Screenshot 1.png"), ["/usr/bin/swappy", "-f", "/p/Screenshot 1.png"]);
        assert_eq!(e.args("-"), ["/usr/bin/swappy", "-f", "-"]);
    }

    #[test]
    fn a_chosen_program_comes_first_and_a_missing_one_is_passed_over() {
        let sh = installed("sh").expect("sh is on the path");
        let e = find(&[], "sh -c").unwrap();
        assert_eq!((e.name.as_str(), e.args("x")), ("sh", vec![sh.to_string_lossy().to_string(), "-c".into(), "x".into()]));
        let other = find(&[], "no-such-editor-here --flag");
        assert!(other.is_none_or(|e| KNOWN.iter().any(|k| k.1 == e.name)));
    }
}
