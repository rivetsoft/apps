//! Talking to a running shell: `rivet-shell msg launcher` (bind it to a key in your compositor),
//! `msg settings`, `msg wallpaper PATH`, `msg reload`, `msg quit`. One line over a Unix socket in
//! the session's runtime folder; one shell per Wayland session.

use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub fn socket() -> PathBuf {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let display = std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "wayland-0".into());
    dir.join(format!("rivet-shell-{}.sock", display.replace('/', "_")))
}

/// Send a command to the running shell.
pub fn send(line: &str) -> Result<(), String> {
    let mut s = UnixStream::connect(socket()).map_err(|_| rivet_i18n::t!("ipc-not-running").to_string())?;
    writeln!(s, "{line}").map_err(|e| e.to_string())
}

/// Ask the running shell something (`ask status`) and read its answer, to the end.
pub fn ask(line: &str) -> Result<String, String> {
    let mut s = UnixStream::connect(socket()).map_err(|_| rivet_i18n::t!("ipc-not-running").to_string())?;
    s.set_read_timeout(Some(Duration::from_secs(3))).map_err(|e| e.to_string())?;
    writeln!(s, "{line}").map_err(|e| e.to_string())?;
    let mut text = String::new();
    s.read_to_string(&mut text).map_err(|e| e.to_string())?;
    if text.is_empty() { Err("no answer".into()) } else { Ok(text) }
}

/// Whether a shell already answers in this session.
pub fn running() -> bool {
    UnixStream::connect(socket()).is_ok()
}

/// The longest command taken, and how long a program has to send all of it. Commands are read
/// one after another, so a program that connects and says nothing, or never ends its line,
/// would keep every later one (the launcher's key, `lock`) waiting: past either limit it's dropped.
const MAX_COMMAND: usize = 64 * 1024;
const COMMAND_WAIT: Duration = Duration::from_secs(1);

/// A command's line, without its end, or None when it isn't all here within `wait`, is longer
/// than [MAX_COMMAND] or isn't text.
fn read_command(mut stream: &UnixStream, wait: Duration) -> Option<String> {
    let deadline = Instant::now() + wait;
    let (mut line, mut chunk) = (Vec::new(), [0u8; 4096]);
    loop {
        let left = deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
        stream.set_read_timeout(Some(left)).ok()?;
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                line.extend_from_slice(&chunk[..n]);
                if let Some(end) = line.iter().position(|b| *b == b'\n') {
                    line.truncate(end);
                    break;
                }
                if line.len() > MAX_COMMAND {
                    return None;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    String::from_utf8(line).ok()
}

/// Listen for commands on a thread; each line goes to `on_line`, with the connection to answer on.
pub fn listen(on_line: impl Fn(String, UnixStream) + Send + 'static) -> Result<(), String> {
    let path = socket();
    // A socket left by a shell that didn't close cleanly.
    if path.exists() && !running() {
        let _ = std::fs::remove_file(&path);
    }
    let l = UnixListener::bind(&path).map_err(|e| format!("couldn't listen at {}: {e}", path.display()))?;
    // The person's own programs only, wherever the socket had to go.
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    std::thread::Builder::new()
        .name("rivet-shell commands".into())
        .spawn(move || {
            for c in l.incoming().flatten() {
                if let Some(line) = read_command(&c, COMMAND_WAIT).filter(|l| !l.trim().is_empty()) {
                    on_line(line.trim().to_string(), c);
                }
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Remove the socket when the shell ends.
pub fn cleanup() {
    let _ = std::fs::remove_file(socket());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program can't keep the shell's commands waiting: one that says nothing, one that sends
    /// a byte now and then, and one that never ends its line are each dropped.
    #[test]
    fn a_command_is_read_within_its_limits() {
        let wait = Duration::from_millis(200);
        let (mut theirs, ours) = UnixStream::pair().unwrap();
        writeln!(theirs, "launcher").unwrap();
        assert_eq!(read_command(&ours, wait).as_deref(), Some("launcher"));
        // A line with no end, from a program that then closed.
        let (mut theirs, ours) = UnixStream::pair().unwrap();
        write!(theirs, "lock").unwrap();
        drop(theirs);
        assert_eq!(read_command(&ours, wait).as_deref(), Some("lock"));

        let (_silent, ours) = UnixStream::pair().unwrap();
        let start = Instant::now();
        assert_eq!(read_command(&ours, wait), None);
        assert!(start.elapsed() < Duration::from_millis(900), "{:?}", start.elapsed());

        let (mut slow, ours) = UnixStream::pair().unwrap();
        let dripping = std::thread::spawn(move || {
            for _ in 0..40 {
                if slow.write_all(b"x").is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        });
        let start = Instant::now();
        assert_eq!(read_command(&ours, wait), None);
        assert!(start.elapsed() < Duration::from_millis(900), "a slow program held the read for {:?}", start.elapsed());
        drop(ours);
        dripping.join().unwrap();

        let (mut long, ours) = UnixStream::pair().unwrap();
        let flooding = std::thread::spawn(move || {
            let block = [b'x'; 8192];
            while long.write_all(&block).is_ok() {}
        });
        assert_eq!(read_command(&ours, Duration::from_secs(5)), None);
        drop(ours);
        flooding.join().unwrap();
    }
}
