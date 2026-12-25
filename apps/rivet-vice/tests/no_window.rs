//! `rivet-vice --extract-to` with no window has nobody to ask, so an archive that unpacks to
//! more than the limit is left, unless `--no-limit` is there.

use std::path::Path;
use std::process::Command;

fn vice(args: &[&str], files: &[&Path]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_rivet-vice")).args(args).args(files).env("LC_ALL", "C").output().expect("rivet-vice runs")
}

#[test]
fn an_archive_past_the_limit_is_left_without_no_limit() {
    // GNU tar stores a file that is mostly holes as its holes, and lists its full size.
    let gnu = Command::new("tar").arg("--version").output().is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("GNU tar"));
    if !gnu {
        return;
    }
    let dir = std::env::temp_dir().join(format!("rivet-vice-no-window-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("out")).unwrap();
    // Eleven gigabytes that take no room: a file with nothing written in it.
    std::fs::File::create(dir.join("huge.bin")).unwrap().set_len(11_000_000_000).unwrap();
    std::fs::write(dir.join("small.txt"), "hello").unwrap();
    let tar = |name: &str, member: &str| assert!(Command::new("tar").arg("-C").arg(&dir).args(["-S", "-cf"]).arg(dir.join(name)).arg(member).status().unwrap().success());
    tar("huge.tar", "huge.bin");
    tar("small.tar", "small.txt");
    std::fs::remove_file(dir.join("huge.bin")).unwrap();
    assert!(std::fs::metadata(dir.join("huge.tar")).unwrap().len() < 1 << 20);

    let out = dir.join("out");
    let left = vice(&["--extract-to", out.to_str().unwrap()], &[&dir.join("huge.tar")]);
    assert!(!left.status.success());
    assert!(String::from_utf8_lossy(&left.stderr).contains("--no-limit"), "{}", String::from_utf8_lossy(&left.stderr));
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);

    // One within the limit extracts either way.
    assert!(vice(&["--extract-to", out.to_str().unwrap()], &[&dir.join("small.tar")]).status.success());
    assert_eq!(std::fs::read_to_string(out.join("small.txt")).unwrap(), "hello");
    std::fs::remove_file(out.join("small.txt")).unwrap();
    assert!(vice(&["--no-limit", "--extract-to", out.to_str().unwrap()], &[&dir.join("small.tar")]).status.success());
    assert_eq!(std::fs::read_to_string(out.join("small.txt")).unwrap(), "hello");
    let _ = std::fs::remove_dir_all(&dir);
}
