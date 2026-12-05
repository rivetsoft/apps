//! Softcore's install.sh, run the way Rivet Welcome before 0.5.0 runs an app's installer: no
//! terminal, from its downloads folder. It must get a sentence back rather than a sudo.

use std::path::Path;
use std::process::{Command, Stdio};

fn release_folder(dir: &Path) {
    std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/install.sh"), dir.join("install.sh")).unwrap();
    std::fs::write(dir.join("softcore"), "#!/bin/sh\necho softcore \"$@\" >> \"$LOG\"\n").unwrap();
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("sudo"), "#!/bin/sh\necho sudo \"$@\" >> \"$LOG\"\n").unwrap();
    for f in [dir.join("softcore"), bin.join("sudo")] {
        Command::new("chmod").arg("+x").arg(f).status().unwrap();
    }
}

fn run(dir: &Path, bin_home: Option<&Path>) -> (bool, String, String) {
    let log = dir.join("log");
    let _ = std::fs::remove_file(&log);
    let path = format!("{}:{}", dir.join("bin").display(), std::env::var("PATH").unwrap_or_default());
    let mut cmd = Command::new("sh");
    cmd.arg(dir.join("install.sh")).env("PATH", path).env("LOG", &log).env_remove("XDG_BIN_HOME").stdin(Stdio::null());
    if let Some(b) = bin_home {
        cmd.env("XDG_BIN_HOME", b);
    }
    let out = cmd.output().unwrap();
    (out.status.success(), String::from_utf8_lossy(&out.stderr).into_owned(), std::fs::read_to_string(&log).unwrap_or_default())
}

fn folder(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("softcore-install-sh-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn root() -> bool {
    Command::new("id").arg("-u").output().map(|o| o.stdout.trim_ascii() == b"0").unwrap_or(false)
}

#[test]
fn an_old_welcome_gets_a_sentence_and_no_sudo() {
    let top = folder("welcome");
    let dir = top.join(".cache/rivet-welcome/downloads/softcore/unpacked/softcore-0.2.0-x86_64-linux");
    std::fs::create_dir_all(&dir).unwrap();
    release_folder(&dir);
    let bin_home = top.join(".local/bin");
    let (ok, err, log) = run(&dir, Some(&bin_home));
    assert!(!ok);
    assert_eq!(err.trim(), "Update Rivet Welcome first: it becomes Rivet Manager, which installs Softcore.");
    assert_eq!(log, "", "nothing may run, sudo least of all");
    assert!(!bin_home.exists());
    let _ = std::fs::remove_dir_all(&top);
}

#[test]
fn a_script_with_no_terminal_still_installs_for_everyone() {
    if root() {
        return;
    }
    let dir = folder("script");
    release_folder(&dir);
    let (ok, err, log) = run(&dir, Some(&dir.join("bin-home")));
    assert!(ok, "{err}");
    assert_eq!(log, "sudo ./softcore install --system\n");
    let _ = std::fs::remove_dir_all(&dir);
}
