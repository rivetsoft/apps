//! Where a Rivet's computer runs. A [Provider] makes computers, starts and stops them, runs
//! programs in them and removes them: [crate::Local] does it with Podman or Docker on this
//! machine, [crate::boat::Boat] at Boat with a key the person brings, and [crate::fake::Fake]
//! keeps them in memory for tests. [crate::Computer] is one
//! Rivet's computer at a provider, and the only thing the rest of Rivet talks to.
//!
//! A computer carries two tags, the server that made it and its Rivet, so a server can list
//! its own computers at a provider and remove the ones whose Rivets are gone. A desktop's
//! computers carry no server.

use std::fmt::Debug;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::Duration;

use crate::image::{Image, VERSION};
use crate::{Ran, Settings, State};

/// What a computer is made from: whose it is, its settings, and its image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spec {
    /// The server that owns it. Empty on a desktop.
    pub server: String,
    pub rivet: String,
    pub settings: Settings,
    pub image: Image,
}

/// The computer [Provider::create] made or found: the provider's id for it, and whether it runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    pub id: String,
    pub state: State,
}

/// A computer at a provider that carries a server's tag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tagged {
    pub id: String,
    pub rivet: String,
    pub state: State,
    /// When it last stopped, in seconds since 1970, when the provider says.
    pub stopped_at: Option<i64>,
}

/// What a provider says for something it can't do, such as [Provider::spawn] at one that can't
/// stream.
pub const NOT_HERE: &str = "That isn't available for this computer yet.";

/// What a Rivet is told when its computer has the Rivet apps from another version and
/// `provider` can't make it again.
pub fn cant_update(provider: &str) -> String {
    format!("Your computer has the Rivet apps from another version, and {provider} can't update them to version {VERSION}. Tell the person.")
}

/// The plain user a Rivet's programs run as in its computer, and its numbers there. It holds no
/// capability and can't become root, so system packages come from the image.
pub const USER: &str = "rivet";
pub const USER_IDS: &str = "1000:1000";

/// What a provider runs as root each time a computer starts, before any of the Rivet's programs:
/// the user is there, the folder the screen session keeps its files in is the user's, and so is
/// the home folder. A home folder a computer made before this kept as root is handed over once:
/// only what isn't the user's yet is changed and the folder itself comes last, so a run that
/// stopped partway picks up where it left off, and the shared folder is never touched.
pub const SETTLE: &str = r#"id -u rivet >/dev/null 2>&1 || useradd --uid 1000 --user-group --home-dir /home/rivet --shell /bin/bash rivet || exit 1; mkdir -p /home/rivet /run/rivet-computer && chown 1000:1000 /run/rivet-computer && chmod 700 /run/rivet-computer || exit 1; [ "$(stat -c %u:%g /home/rivet)" = 1000:1000 ] && exit 0; find /home/rivet -xdev -mindepth 1 -path /home/rivet/Shared -prune -o ! -user 1000 -exec chown -h 1000:1000 {} + && chown 1000:1000 /home/rivet"#;

/// What [crate::Computer::pipe] answers for a computer that isn't awake.
pub const ASLEEP: &str = "The computer is asleep.";

/// The variable a provider sets to "base64" for a program started with [Provider::pipe] when it
/// can carry only text out of the computer. The program then writes each of its messages as one
/// line of base64, and the provider gives the reader the bytes.
pub const PIPE_ENV: &str = "RIVET_COMPUTER_PIPE";

/// Ends a program started with [Provider::pipe] when it's dropped.
pub struct Stop(Option<Box<dyn FnOnce() + Send>>);

impl Stop {
    pub fn new(end: impl FnOnce() + Send + 'static) -> Stop {
        Stop(Some(Box::new(end)))
    }
}

impl Drop for Stop {
    fn drop(&mut self) {
        if let Some(end) = self.0.take() {
            end();
        }
    }
}

/// A program running in a computer for someone following it live, with what it reads and writes
/// carried here however the provider carries it.
pub struct Piped {
    /// Lines for the program's standard input.
    pub input: Box<dyn Write + Send>,
    /// What the program writes to its standard output, as it writes it.
    pub output: Box<dyn Read + Send>,
    /// Ends the program when dropped. Drop [Piped::input] first.
    pub stop: Stop,
}

impl Piped {
    /// A child with its standard input and output piped. With its input closed it has three
    /// seconds to end by itself, and is then stopped.
    pub fn of(mut child: Child) -> Result<Piped, String> {
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err("The program started without its input and output.".into());
        };
        let stop = Stop::new(move || {
            for _ in 0..30 {
                if matches!(child.try_wait(), Ok(Some(_))) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            let _ = child.kill();
            let _ = child.wait();
        });
        Ok(Piped { input: Box::new(stdin), output: Box::new(stdout), stop })
    }
}

/// How much of a file [read_out] asks for at a time, in bytes: as base64 it stays under what
/// one call's output keeps ([crate::OUTPUT_LIMIT]).
const PIECE: u64 = 18_000;

/// Copies the file at `path` in a running computer to `to` on this machine through
/// [Provider::exec] alone, a piece at a time as base64, for a provider with no quicker way.
/// Slow for a big file: one call for each 18 KB.
pub fn read_out<P: Provider + ?Sized>(provider: &P, id: &str, path: &str, to: &Path) -> Result<(), String> {
    use std::io::Write;
    let limit = Duration::from_secs(60);
    let cant = |why: &str| format!("{path} couldn't be copied out of the computer: {why}");
    let ran = provider.exec(id, &["stat", "-c", "%s", "--", path], None, &[], limit)?;
    let size: u64 = ran.output.trim().parse().ok().filter(|_| ran.code == Some(0)).ok_or_else(|| cant(&crate::last_line(&ran.output)))?;
    let mut out = std::fs::File::create(to).map_err(|e| cant(&e.to_string()))?;
    for n in 0..size.div_ceil(PIECE) {
        let ran = provider.exec(id, &["sh", "-c", r#"dd if="$1" bs="$2" skip="$3" count=1 2>/dev/null | base64 -w 0"#, "sh", path, &PIECE.to_string(), &n.to_string()], None, &[], limit)?;
        let piece = crate::boat::unbase64(ran.output.trim()).filter(|p| ran.code == Some(0) && p.len() as u64 == PIECE.min(size - n * PIECE)).ok_or_else(|| cant("it changed or couldn't be read while it was copied."))?;
        out.write_all(&piece).map_err(|e| cant(&e.to_string()))?;
    }
    Ok(())
}

pub trait Provider: Debug + Send + Sync {
    /// The provider's name, for a sentence: "Podman".
    fn name(&self) -> &'static str;

    /// The id a computer for `spec` has or would have, for a provider that names its computers
    /// itself. None when the id comes back from [Provider::create] and has to be kept.
    fn id_for(&self, _spec: &Spec) -> Option<String> {
        None
    }

    /// Makes the computer for this server and Rivet, or finds the one already there, so asking
    /// twice never makes two. One made from other settings is made again from these, keeping
    /// its home folder.
    fn create(&self, spec: &Spec) -> Result<Made, String>;

    /// Fetches the image computers are made from again, where one is pulled by its name, and says
    /// whether a newer build of it came. A computer made from the older build is made again the
    /// next time it wakes from sleep ([Provider::create]), keeping its home folder.
    fn refresh(&self, _image: &Image) -> bool {
        false
    }

    /// Makes the computer again from the image `spec` names, keeping its home folder, when it
    /// has the Rivet apps from another version or none: a container is made again from the
    /// right image, a virtual machine is set up again. Changes nothing when it's already made
    /// from the image it would be made from now. Err is a sentence for the Rivet.
    fn reprovision(&self, _id: &str, _spec: &Spec) -> Result<Made, String> {
        Err(cant_update(self.name()))
    }

    /// Whether a computer made for `spec` has the Rivet apps, as far as it's known without
    /// making or waking it.
    fn has_rivet_apps(&self, _spec: &Spec) -> bool {
        false
    }

    fn start(&self, id: &str) -> Result<(), String>;

    /// Whether what [Provider::create], [Provider::reprovision] and [Provider::start] fail with
    /// is the runtime's own line, which means nothing to a Rivet or a person by itself, rather
    /// than a sentence. [crate::Computer] then says that the computer couldn't start and who
    /// needs to look, puts the line after, and keeps it ([crate::Computer::last_start]).
    fn fails_in_its_own_words(&self) -> bool {
        false
    }

    /// Stops the computer. Its files and what was installed stay.
    fn stop(&self, id: &str) -> Result<(), String>;

    fn status(&self, id: &str) -> State;

    /// Runs a program in a running computer, in its home folder, with `input` on its standard
    /// input and `env` set for that one program, and stops it after `limit`. A provider never
    /// puts a value of `env` on a command line.
    fn exec(&self, id: &str, argv: &[&str], input: Option<&[u8]>, env: &[(String, String)], limit: Duration) -> Result<Ran, String>;

    /// A text file's content, as what reading it printed.
    fn read_file(&self, id: &str, path: &str, limit: Duration) -> Result<Ran, String> {
        self.exec(id, &["cat", "--", path], None, &[], limit)
    }

    /// Writes a file, making its folders and replacing it if it's there.
    fn write_file(&self, id: &str, path: &str, content: &[u8], limit: Duration) -> Result<Ran, String> {
        self.exec(id, &["sh", "-c", r#"mkdir -p -- "$(dirname -- "$1")" && cat > "$1""#, "sh", path], Some(content), &[], limit)
    }

    /// Removes the computer and its home folder.
    fn delete(&self, id: &str) -> Result<(), String>;

    /// Every computer here that carries this server's tag, running or not.
    fn list_tagged(&self, server: &str) -> Result<Vec<Tagged>, String>;

    /// Starts a program in a running computer with its standard input and output piped, to run
    /// until it ends or the child is stopped, as a tool server does.
    fn spawn(&self, _id: &str, _argv: &[&str], _env: &[(String, String)]) -> Result<Child, String> {
        Err(NOT_HERE.into())
    }

    /// [Provider::spawn] for a program someone follows live, such as the view of a screen: what it
    /// writes arrives as it writes it and lines written to it reach it, until it ends or
    /// [Piped::stop] is dropped. A provider with no pipe into the computer carries both another
    /// way, and one that carries only text sets [PIPE_ENV] for the program.
    fn pipe(&self, id: &str, argv: &[&str], env: &[(String, String)]) -> Result<Piped, String> {
        Piped::of(self.spawn(id, argv, env)?)
    }

    /// A login shell in the computer, for a terminal: the program and its arguments. Empty
    /// when this machine can't open one.
    fn shell_command(&self, _id: &str) -> Vec<String> {
        Vec::new()
    }

    /// Copies `file`, a path under the home folder, to `to` on this machine. A provider with a
    /// way of its own does it running or not; one without reads the file through
    /// [Provider::exec] ([read_out]), which needs the computer running.
    fn copy_out(&self, id: &str, file: &str, to: &Path) -> Result<(), String> {
        read_out(self, id, &format!("{}/{file}", crate::HOME), to)
    }

    /// Where the home folder is on this machine, when it is.
    fn home_on_disk(&self, _id: &str) -> Option<PathBuf> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A provider that can only run programs, here on this machine, and counts them.
    #[derive(Debug, Default)]
    struct OnlyRuns(std::sync::atomic::AtomicUsize);

    impl Provider for OnlyRuns {
        fn name(&self) -> &'static str {
            "Only runs"
        }
        fn create(&self, _spec: &Spec) -> Result<Made, String> {
            Err(NOT_HERE.into())
        }
        fn start(&self, _id: &str) -> Result<(), String> {
            Ok(())
        }
        fn stop(&self, _id: &str) -> Result<(), String> {
            Ok(())
        }
        fn status(&self, _id: &str) -> State {
            State::Awake
        }
        fn exec(&self, _id: &str, argv: &[&str], _input: Option<&[u8]>, _env: &[(String, String)], _limit: Duration) -> Result<Ran, String> {
            self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let out = std::process::Command::new(argv[0]).args(&argv[1..]).output().map_err(|e| e.to_string())?;
            Ok(Ran { code: out.status.code(), output: crate::tail(&format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)), crate::OUTPUT_LIMIT) })
        }
        fn delete(&self, _id: &str) -> Result<(), String> {
            Ok(())
        }
        fn list_tagged(&self, _server: &str) -> Result<Vec<Tagged>, String> {
            Ok(Vec::new())
        }
    }

    #[test]
    fn a_provider_that_only_runs_programs_copies_a_file_out_in_pieces() {
        let dir = std::env::temp_dir().join(format!("rivet-computer-read-out-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // Every byte value, over more than two pieces and not a whole number of them.
        let bytes: Vec<u8> = (0..PIECE * 2 + 4321).map(|n| (n * 7 % 256) as u8).collect();
        let (from, to) = (dir.join("a file's name.bin"), dir.join("out.bin"));
        std::fs::write(&from, &bytes).unwrap();
        let p = OnlyRuns::default();
        read_out(&p, "id", &from.to_string_lossy(), &to).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), bytes);
        assert_eq!(p.0.load(std::sync::atomic::Ordering::Relaxed), 4, "its size, then three pieces");
        std::fs::write(&from, b"").unwrap();
        read_out(&p, "id", &from.to_string_lossy(), &to).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), b"", "an empty file is copied too");
        let why = read_out(&p, "id", &dir.join("none").to_string_lossy(), &to).unwrap_err();
        assert!(why.contains("couldn't be copied out of the computer") && why.contains("No such file"), "{why}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
