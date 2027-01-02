//! What an app's tests share: its program run in a throwaway home ([Fixture], made with
//! [fixture!](crate::fixture)), and its window drawn and held to the picture it was drawn as
//! ([Fixture::shot_matches]).
//!
//! ```ignore
//! // apps/rivet-example/tests/smoke.rs
//! #[test]
//! fn the_window_draws_as_it_did() {
//!     rivet_app::fixture!().shot_matches("main").unwrap();
//! }
//! ```
//!
//! A picture is held in `tests/shots/NAME.png` beside the app's Cargo.toml, and snapset compares
//! it. The first run (except in CI, where it fails) and any run with `SNAPSET_UPDATE=1` draws it
//! there; later runs fail when more than [CHANGED_AT_MOST] of the pixels changed, and leave what
//! they drew as `NAME.new.png` and where it differs, in red, as `NAME.diff.png`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

use eframe::egui::ColorImage;
use snapset::{Check, Outcome, Picture};

/// The share of pixels that may differ before a picture counts as changed: fonts and
/// antialiasing move a few pixels from one computer to the next.
pub const CHANGED_AT_MOST: f64 = 0.002;

/// How far apart two pixels' channels may be and still count as the same.
pub const CHANNEL_SLACK: u8 = 24;

/// A folder that's gone when the test ends, even when it fails.
pub struct TempDir(PathBuf);

impl TempDir {
    /// A new empty folder of this process's own, readable by this account only.
    pub fn new(label: &str) -> TempDir {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("rivet-test-{label}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut b = std::fs::DirBuilder::new();
        std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
        b.recursive(true).create(&dir).unwrap_or_else(|e| panic!("couldn't make {}: {e}", dir.display()));
        TempDir(dir)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The app's program, run with a home of its own: `HOME` and the XDG folders point into a
/// [TempDir], so nothing of the person's is read or written.
pub struct Fixture {
    program: PathBuf,
    manifest_dir: PathBuf,
    home: TempDir,
    env: Vec<(String, String)>,
}

/// A [Fixture] for the package whose test this is, running its program.
#[macro_export]
macro_rules! fixture {
    () => {
        $crate::test::Fixture::new(env!(concat!("CARGO_BIN_EXE_", env!("CARGO_PKG_NAME"))), env!("CARGO_MANIFEST_DIR"))
    };
}

impl Fixture {
    /// `program` is the built program; `manifest_dir` the folder with its Cargo.toml, where
    /// `tests/shots` is.
    pub fn new(program: impl Into<PathBuf>, manifest_dir: impl Into<PathBuf>) -> Fixture {
        let program = program.into();
        let label = program.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "app".into());
        let home = TempDir::new(&label);
        for d in ["home", "config", "data", "cache", "state", "run"] {
            let _ = std::fs::create_dir_all(home.path().join(d));
        }
        Fixture { program, manifest_dir: manifest_dir.into(), home, env: vec![("RIVET_SHOT_SIZE".into(), "1280x800".into())] }
    }

    /// The throwaway home's top folder; `home`, `config`, `data`, `cache` and `state` are in it.
    pub fn root(&self) -> &Path {
        self.home.path()
    }

    /// Adds a variable to every run (a scene: `RIVET_EXAMPLE_SCENE=prefs`).
    pub fn env(mut self, key: &str, value: &str) -> Fixture {
        self.env.retain(|(k, _)| k != key);
        self.env.push((key.into(), value.into()));
        self
    }

    /// Writes a file under the throwaway home's top folder, such as `config/rivet-example/settings`.
    pub fn file(self, path: &str, text: &str) -> Fixture {
        let p = self.home.path().join(path);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).unwrap_or_else(|e| panic!("couldn't make {}: {e}", d.display()));
        }
        std::fs::write(&p, text).unwrap_or_else(|e| panic!("couldn't write {}: {e}", p.display()));
        self
    }

    /// The program, ready to run in the throwaway home.
    pub fn command(&self) -> Command {
        let h = self.home.path();
        let mut c = Command::new(&self.program);
        c.env("HOME", h.join("home")).env("XDG_CONFIG_HOME", h.join("config")).env("XDG_DATA_HOME", h.join("data")).env("XDG_CACHE_HOME", h.join("cache")).env("XDG_STATE_HOME", h.join("state")).env("TMPDIR", h).env_remove("RIVET_SESSION_RESTORE").envs(self.env.iter().map(|(k, v)| (k, v)));
        c
    }

    /// Runs the program with these arguments and gives what it printed.
    pub fn run(&self, args: &[&str]) -> Output {
        self.command().args(args).output().unwrap_or_else(|e| panic!("couldn't run {}: {e}", self.program.display()))
    }

    /// The window drawn with its sample data, as `--screenshot` draws it.
    pub fn draw(&self, args: &[&str]) -> Result<ColorImage, String> {
        let out = self.home.path().join("shot.png");
        let _ = std::fs::remove_file(&out);
        let o = self.command().arg("--screenshot").arg(&out).args(args).output().map_err(|e| format!("couldn't run {}: {e}", self.program.display()))?;
        if !o.status.success() {
            return Err(format!("{} --screenshot failed: {}", self.program.display(), String::from_utf8_lossy(&o.stderr).trim()));
        }
        let bytes = std::fs::read(&out).map_err(|e| format!("{} drew no picture: {e}", self.program.display()))?;
        rivet_kit::png_image(&bytes).ok_or_else(|| format!("{} isn't a PNG", out.display()))
    }

    /// The window drawn as [Fixture::draw] does, held to `tests/shots/NAME.png`: made there the
    /// first time or with `SNAPSET_UPDATE=1`, and otherwise an error when it changed.
    pub fn shot_matches(&self, name: &str) -> Result<(), String> {
        self.shot_matches_with(name, &[])
    }

    /// [Fixture::shot_matches] with arguments for the program.
    pub fn shot_matches_with(&self, name: &str, args: &[&str]) -> Result<(), String> {
        held(&self.manifest_dir.join("tests/shots"), name, self.draw(args)?)
    }
}

/// Holds `now` to `DIR/NAME.png`, with [CHANNEL_SLACK] and [CHANGED_AT_MOST] allowed.
fn held(dir: &Path, name: &str, now: ColorImage) -> Result<(), String> {
    let most = (CHANGED_AT_MOST * now.pixels.len() as f64) as usize;
    let check = Check::new(name).dir(dir).tolerance(CHANNEL_SLACK).max_pixels(most);
    match check.run(&Picture::from(now))? {
        Outcome::Same => Ok(()),
        Outcome::Created | Outcome::Updated => {
            eprintln!("drew {}", check.reference().display());
            Ok(())
        }
        o => Err(format!("{name}: {o}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Color32;

    fn picture(size: [usize; 2], color: Color32) -> ColorImage {
        ColorImage::new(size, vec![color; size[0] * size[1]])
    }

    /// `was` kept as the picture `main`, in a folder of its own.
    fn kept(was: &ColorImage) -> TempDir {
        let t = TempDir::new("held");
        Picture::from(was.clone()).save(&t.path().join("main.png")).unwrap();
        t
    }

    #[test]
    fn a_few_pixels_or_a_small_shift_pass() {
        let was = picture([100, 100], Color32::from_gray(100));
        let t = kept(&was);
        let mut now = picture([100, 100], Color32::from_gray(110));
        // 20 of 10000 is the most that may change.
        now.pixels[..20].fill(Color32::WHITE);
        held(t.path(), "main", now.clone()).unwrap();
        now.pixels[20] = Color32::WHITE;
        assert!(held(t.path(), "main", now).unwrap_err().contains("21 pixels"));
    }

    #[test]
    fn a_changed_picture_or_size_fails() {
        let was = picture([100, 100], Color32::from_gray(100));
        let t = kept(&was);
        assert!(held(t.path(), "main", picture([100, 100], Color32::from_gray(200))).is_err());
        assert!(t.path().join("main.new.png").is_file() && t.path().join("main.diff.png").is_file());
        let e = held(t.path(), "main", picture([100, 50], Color32::from_gray(100))).unwrap_err();
        assert!(e.contains("the picture is 100x50, the reference 100x100"), "{e}");
        // The same again clears what the failures left.
        held(t.path(), "main", was).unwrap();
        assert!(!t.path().join("main.new.png").exists() && !t.path().join("main.diff.png").exists());
    }

    #[test]
    fn a_temporary_folder_goes_even_when_a_test_fails() {
        let kept = std::panic::catch_unwind(|| {
            let t = TempDir::new("gone");
            std::fs::write(t.path().join("a"), "a").unwrap();
            let p = t.path().to_path_buf();
            std::panic::panic_any(p);
        });
        let p = *kept.unwrap_err().downcast::<PathBuf>().unwrap();
        assert!(!p.exists());
    }
}
