//! A provider that keeps its computers in memory, for tests: no container, no network and no
//! bill. It makes and finds computers by their tags as a real one does, keeps each one's files,
//! writes down every call, and can be told to fail a call or to lose `create`'s answer.
//!
//! A computer made for the Rivet image gets the version file that image has
//! ([Fake::image_version], [VERSION] at first), and reprovisioning makes it again from the
//! image as it is then, keeping only its home folder, unless [Fake::cant_reprovision] was said.
//!
//! A program [Provider::spawn] starts in a fake computer is a program on this machine that
//! [Fake::spawning] names, so a test can stand in for one that streams, as the live view does.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;

use crate::image::{Image, VERSION, VERSION_FILE};
use crate::provider::{Made, Provider, Spec, Tagged};
use crate::{HOME, Ran, State};

/// What a program run in a fake computer answers: its arguments and standard input in.
pub type Script = Box<dyn Fn(&[&str], Option<&[u8]>) -> Ran + Send + Sync>;
/// The files a program run in a fake computer writes, by its arguments: each a path (from the
/// home folder when relative) and its bytes.
pub type Writes = Box<dyn Fn(&[&str]) -> Vec<(String, Vec<u8>)> + Send + Sync>;
/// The program on this machine that stands in for one started in a fake computer, by its arguments.
pub type Spawns = Box<dyn Fn(&[&str]) -> std::process::Command + Send + Sync>;

/// One computer a [Fake] holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FakeComputer {
    pub spec: Spec,
    pub running: bool,
    /// Its files by full path, which outlive a stop and new settings as a home folder does.
    pub files: BTreeMap<String, Vec<u8>>,
}

#[derive(Default)]
pub struct Fake {
    inner: Mutex<Inner>,
    script: Option<Script>,
    writes: Option<Writes>,
    spawns: Option<Spawns>,
}

#[derive(Default)]
struct Inner {
    computers: BTreeMap<String, FakeComputer>,
    made: u32,
    calls: Vec<String>,
    fail: Option<(String, String)>,
    lose: bool,
    /// The version the Rivet image has now. None until [Fake::image_version] is said: [VERSION].
    version: Option<String>,
    cant_reprovision: bool,
    own_words: bool,
}

impl std::fmt::Debug for Fake {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Fake")
    }
}

/// Writes a program for a test to run, such as a stand-in for a command.
///
/// A shell writes it, not this process: while a file is open for writing here, a test on another
/// thread that starts a program takes a copy of that open file with it, and running the new file
/// then fails as busy ("Text file busy") until that other program has started.
pub fn program(path: &std::path::Path, text: &str) {
    let mut writer = std::process::Command::new("sh").args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"]).arg(path).stdin(std::process::Stdio::piped()).spawn().expect("sh runs");
    std::io::Write::write_all(&mut writer.stdin.take().expect("its input is piped"), text.as_bytes()).expect("the program is written");
    assert!(writer.wait().expect("sh ends").success(), "{} couldn't be written", path.display());
}

impl Fake {
    pub fn new() -> Fake {
        Fake::default()
    }

    /// A fake whose programs answer what `script` says, instead of printing their arguments.
    pub fn scripted(script: impl Fn(&[&str], Option<&[u8]>) -> Ran + Send + Sync + 'static) -> Fake {
        Fake { inner: Mutex::default(), script: Some(Box::new(script)), writes: None, spawns: None }
    }

    /// This fake, with its programs also writing the files `writes` says, as a program that saves
    /// a picture does.
    pub fn writing(self, writes: impl Fn(&[&str]) -> Vec<(String, Vec<u8>)> + Send + Sync + 'static) -> Fake {
        Fake { writes: Some(Box::new(writes)), ..self }
    }

    /// This fake, starting the program `spawns` gives for each [Provider::spawn], with its
    /// standard input and output piped. Without it, spawn isn't available, as at a provider
    /// that can't stream.
    pub fn spawning(self, spawns: impl Fn(&[&str]) -> std::process::Command + Send + Sync + 'static) -> Fake {
        Fake { spawns: Some(Box::new(spawns)), ..self }
    }

    /// Every call so far, oldest first: "create ada", "start fake-1", "exec fake-1 ls -l".
    pub fn calls(&self) -> Vec<String> {
        self.lock().calls.clone()
    }

    /// The next call named `call` ("create", "start", "stop", "exec", "delete", "list") fails
    /// with `error`, having done nothing.
    pub fn fail_next(&self, call: &str, error: &str) {
        self.lock().fail = Some((call.to_string(), error.to_string()));
    }

    /// The next `create` makes its computer and then fails, as when the answer is lost on
    /// the way back.
    pub fn lose_next_answer(&self) {
        self.lock().lose = true;
    }

    /// The version file computers made for the Rivet image get from now on.
    pub fn image_version(&self, version: &str) {
        self.lock().version = Some(version.to_string());
    }

    /// From now on, this fake can't reprovision a computer, as a provider that has no way to.
    pub fn cant_reprovision(&self) {
        self.lock().cant_reprovision = true;
    }

    /// From now on, what this fake fails with is taken as a runtime's own line, as Podman's is
    /// ([Provider::fails_in_its_own_words]).
    pub fn fails_in_its_own_words(&self) {
        self.lock().own_words = true;
    }

    pub fn computer(&self, id: &str) -> Option<FakeComputer> {
        self.lock().computers.get(id).cloned()
    }

    /// Every computer held, by id.
    pub fn computers(&self) -> BTreeMap<String, FakeComputer> {
        self.lock().computers.clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Writes the call down, and fails it if it was told to.
    fn called(&self, call: &str, detail: &str) -> Result<std::sync::MutexGuard<'_, Inner>, String> {
        let mut inner = self.lock();
        inner.calls.push(format!("{call} {detail}"));
        if inner.fail.as_ref().is_some_and(|(c, _)| c == call) {
            return Err(inner.fail.take().map(|(_, e)| e).unwrap_or_default());
        }
        Ok(inner)
    }
}

fn full(path: &str) -> String {
    if path.starts_with('/') { path.to_string() } else { format!("{HOME}/{path}") }
}

/// A new computer's files: its home folder's, and the version file of the image it's made from.
fn made_files(inner: &Inner, spec: &Spec, home: BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Vec<u8>> {
    let mut files: BTreeMap<String, Vec<u8>> = home.into_iter().filter(|(path, _)| path.starts_with(&format!("{HOME}/"))).collect();
    if matches!(spec.image, Image::Rivet { .. }) {
        files.insert(VERSION_FILE.to_string(), format!("{}\n", inner.version.as_deref().unwrap_or(VERSION)).into_bytes());
    }
    files
}

fn gone(id: &str) -> String {
    format!("There's no computer {id} here.")
}

impl Provider for Fake {
    fn name(&self) -> &'static str {
        "Fake"
    }

    fn create(&self, spec: &Spec) -> Result<Made, String> {
        let mut inner = self.called("create", &spec.rivet)?;
        let found = inner.computers.iter().find(|(_, c)| c.spec.server == spec.server && c.spec.rivet == spec.rivet).map(|(id, _)| id.clone());
        let id = match found {
            Some(id) => {
                let c = inner.computers.get_mut(&id).expect("just found");
                if c.spec.settings != spec.settings {
                    c.spec = spec.clone();
                    c.running = false;
                }
                id
            }
            None => {
                inner.made += 1;
                let id = format!("fake-{}", inner.made);
                let files = made_files(&inner, spec, BTreeMap::new());
                inner.computers.insert(id.clone(), FakeComputer { spec: spec.clone(), running: false, files });
                id
            }
        };
        if std::mem::take(&mut inner.lose) {
            return Err("The answer was lost.".into());
        }
        let state = if inner.computers[&id].running { State::Awake } else { State::Asleep };
        Ok(Made { id, state })
    }

    fn reprovision(&self, id: &str, spec: &Spec) -> Result<Made, String> {
        let mut inner = self.called("reprovision", id)?;
        if inner.cant_reprovision {
            drop(inner);
            return Err(crate::provider::cant_update(self.name()));
        }
        let home = inner.computers.get(id).map(|c| c.files.clone()).ok_or_else(|| gone(id))?;
        let files = made_files(&inner, spec, home);
        inner.computers.insert(id.to_string(), FakeComputer { spec: spec.clone(), running: false, files });
        Ok(Made { id: id.to_string(), state: State::Asleep })
    }

    fn has_rivet_apps(&self, spec: &Spec) -> bool {
        matches!(spec.image, Image::Rivet { .. })
    }

    fn fails_in_its_own_words(&self) -> bool {
        self.lock().own_words
    }

    fn start(&self, id: &str) -> Result<(), String> {
        let mut inner = self.called("start", id)?;
        inner.computers.get_mut(id).map(|c| c.running = true).ok_or_else(|| gone(id))
    }

    fn stop(&self, id: &str) -> Result<(), String> {
        let mut inner = self.called("stop", id)?;
        inner.computers.get_mut(id).map(|c| c.running = false).ok_or_else(|| gone(id))
    }

    fn status(&self, id: &str) -> State {
        match self.lock().computers.get(id) {
            None => State::None,
            Some(c) if c.running => State::Awake,
            Some(_) => State::Asleep,
        }
    }

    fn exec(&self, id: &str, argv: &[&str], input: Option<&[u8]>, _env: &[(String, String)], _limit: Duration) -> Result<Ran, String> {
        let inner = self.called("exec", &format!("{id} {}", argv.join(" ")))?;
        match inner.computers.get(id) {
            None => return Err(gone(id)),
            Some(c) if !c.running => return Err(format!("The computer {id} isn't running.")),
            Some(_) => {}
        }
        drop(inner);
        let written = self.writes.as_ref().map(|w| w(argv)).unwrap_or_default();
        if !written.is_empty()
            && let Some(c) = self.lock().computers.get_mut(id)
        {
            c.files.extend(written.into_iter().map(|(path, bytes)| (full(&path), bytes)));
        }
        Ok(match &self.script {
            Some(script) => script(argv, input),
            None => Ran { code: Some(0), output: argv.join(" ") },
        })
    }

    fn read_file(&self, id: &str, path: &str, _limit: Duration) -> Result<Ran, String> {
        let inner = self.called("read_file", &format!("{id} {path}"))?;
        let c = inner.computers.get(id).filter(|c| c.running).ok_or_else(|| gone(id))?;
        Ok(match c.files.get(&full(path)) {
            Some(bytes) => Ran { code: Some(0), output: String::from_utf8_lossy(bytes).to_string() },
            None => Ran { code: Some(1), output: format!("cat: {path}: No such file or directory") },
        })
    }

    fn write_file(&self, id: &str, path: &str, content: &[u8], _limit: Duration) -> Result<Ran, String> {
        let mut inner = self.called("write_file", &format!("{id} {path}"))?;
        let c = inner.computers.get_mut(id).filter(|c| c.running).ok_or_else(|| gone(id))?;
        c.files.insert(full(path), content.to_vec());
        Ok(Ran { code: Some(0), output: String::new() })
    }

    fn copy_out(&self, id: &str, file: &str, to: &std::path::Path) -> Result<(), String> {
        let inner = self.called("copy_out", &format!("{id} {file}"))?;
        let bytes = inner.computers.get(id).ok_or_else(|| gone(id))?.files.get(&full(file)).cloned().ok_or_else(|| format!("There's no {file} in the computer {id}."))?;
        drop(inner);
        std::fs::write(to, bytes).map_err(|e| e.to_string())
    }

    fn spawn(&self, id: &str, argv: &[&str], _env: &[(String, String)]) -> Result<std::process::Child, String> {
        let inner = self.called("spawn", &format!("{id} {}", argv.join(" ")))?;
        match inner.computers.get(id) {
            None => return Err(gone(id)),
            Some(c) if !c.running => return Err(format!("The computer {id} isn't running.")),
            Some(_) => {}
        }
        drop(inner);
        let spawns = self.spawns.as_ref().ok_or(crate::provider::NOT_HERE)?;
        spawns(argv).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn().map_err(|e| e.to_string())
    }

    fn delete(&self, id: &str) -> Result<(), String> {
        self.called("delete", id)?.computers.remove(id);
        Ok(())
    }

    fn list_tagged(&self, server: &str) -> Result<Vec<Tagged>, String> {
        let inner = self.called("list", server)?;
        Ok(inner.computers.iter().filter(|(_, c)| c.spec.server == server).map(|(id, c)| Tagged { id: id.clone(), rivet: c.spec.rivet.clone(), state: if c.running { State::Awake } else { State::Asleep }, stopped_at: None }).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Settings;

    fn spec(server: &str, rivet: &str) -> Spec {
        Spec { server: server.into(), rivet: rivet.into(), settings: Settings::default(), image: Image::Plain }
    }

    #[test]
    fn asking_twice_makes_one_computer_even_when_the_answer_is_lost() {
        let fake = Fake::new();
        fake.lose_next_answer();
        assert!(fake.create(&spec("home", "ada")).is_err());
        let made = fake.create(&spec("home", "ada")).unwrap();
        assert_eq!(fake.create(&spec("home", "ada")).unwrap(), made);
        assert_eq!(fake.computers().len(), 1, "the lost answer left no second computer");
        assert_ne!(fake.create(&spec("other", "ada")).unwrap().id, made.id, "another server's Rivet of the same name is another computer");
    }

    #[test]
    fn a_servers_computers_are_listed_by_its_tag_until_deleted() {
        let fake = Fake::new();
        let ada = fake.create(&spec("home", "ada")).unwrap().id;
        let kai = fake.create(&spec("home", "kai")).unwrap().id;
        fake.create(&spec("other", "nova")).unwrap();
        fake.start(&kai).unwrap();
        assert_eq!(fake.list_tagged("home").unwrap(), [Tagged { id: ada.clone(), rivet: "ada".into(), state: State::Asleep, stopped_at: None }, Tagged { id: kai.clone(), rivet: "kai".into(), state: State::Awake, stopped_at: None }]);
        fake.delete(&ada).unwrap();
        fake.delete(&ada).unwrap();
        assert_eq!(fake.list_tagged("home").unwrap().len(), 1);
        assert_eq!(fake.status(&ada), State::None);
    }

    #[test]
    fn files_outlive_a_stop_and_new_settings() {
        let fake = Fake::new();
        let id = fake.create(&spec("", "ada")).unwrap().id;
        assert!(fake.exec(&id, &["ls"], None, &[], Duration::from_secs(1)).is_err(), "nothing runs in a stopped computer");
        fake.start(&id).unwrap();
        fake.write_file(&id, "notes/plan.md", b"ship it", Duration::from_secs(1)).unwrap();
        fake.stop(&id).unwrap();
        let bigger = Spec { settings: Settings { memory_mb: 4096, ..Settings::default() }, ..spec("", "ada") };
        assert_eq!(fake.create(&bigger).unwrap(), Made { id: id.clone(), state: State::Asleep });
        fake.start(&id).unwrap();
        assert_eq!(fake.read_file(&id, "/home/rivet/notes/plan.md", Duration::from_secs(1)).unwrap().output, "ship it");
        assert_eq!(fake.read_file(&id, "nope", Duration::from_secs(1)).unwrap().code, Some(1));
    }

    #[test]
    fn a_call_told_to_fail_fails_once() {
        let fake = Fake::new();
        fake.fail_next("create", "The provider is out of room.");
        assert_eq!(fake.create(&spec("", "ada")).unwrap_err(), "The provider is out of room.");
        assert!(fake.computers().is_empty());
        assert!(fake.create(&spec("", "ada")).is_ok());
        assert_eq!(fake.calls(), ["create ada", "create ada"]);
    }
}
