//! A person's terminal in a Rivet's computer, wherever the computer runs: a login shell as the
//! plain user in a pseudo-terminal inside the computer, followed live through
//! [crate::Computer::pipe]. The pseudo-terminal is made by a short Python program that is handed
//! to the `python3` every computer already has, so nothing is added to the image and no
//! computer is made again for it. Both directions are lines of text, so they cross a provider
//! that carries only text, as Boat's command call does.
//!
//! This is the same for whoever shows the terminal: Burrow Bubble runs it for a paired computer's
//! window, and passes the bytes on.

use std::io::BufRead;

use crate::boat::{base64, unbase64};

/// The program in the computer ([argv]); how it talks is at its top.
const PROGRAM: &str = include_str!("terminal.py");
/// The most typing taken in one line, in bytes: a paste is sent in pieces.
pub const INPUT_MAX: usize = 64 * 1024;
/// The line that says the other end is still there. The program ends its shell when it hears
/// nothing for 30 seconds.
pub const STILL: &str = "p\n";
/// The longest line the program says, its line break included. It prints at most 16 KB at a
/// time, which is under 22 KB as base64.
pub const LINE_MAX: usize = 64 * 1024;

/// What to start with [crate::Computer::pipe] for a terminal of `cols` by `rows`: a login
/// shell, in the home folder, as the user the provider runs programs as.
pub fn argv(cols: u16, rows: u16) -> Vec<String> {
    ["python3", "-I", "-c", PROGRAM, &cols.to_string(), &rows.to_string(), "bash", "-l"].map(str::to_string).to_vec()
}

/// The line that types `bytes` in the shell.
pub fn typing(bytes: &[u8]) -> String {
    format!("i {}\n", base64(bytes))
}

/// The line that makes the terminal `cols` by `rows`.
pub fn resizing(cols: u16, rows: u16) -> String {
    format!("r {cols} {rows}\n")
}

/// What the program says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// The shell is started.
    Started,
    /// What it printed.
    Out(Vec<u8>),
    /// It ended, with its exit status.
    Exited(i32),
}

/// The next thing the program said. None when it ended without a word, or said something else,
/// such as a line longer than [LINE_MAX].
pub fn read(from: &mut impl BufRead) -> Option<Said> {
    let line = crate::line(from, LINE_MAX)?;
    let (word, rest) = line.trim_end().split_once(' ').unwrap_or((line.trim_end(), ""));
    match word {
        "s" => Some(Said::Started),
        "o" => unbase64(rest).map(Said::Out),
        "x" => rest.parse().ok().map(Said::Exited),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufReader, Write};
    use std::process::{Command, Stdio};

    /// Whether this machine has the `python3` the program needs and the `bash` it runs, as every
    /// computer does.
    pub(crate) fn has_python() -> bool {
        ["python3", "bash"].iter().all(|p| Command::new(p).arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success()))
    }

    /// The program run here with a plain `bash` as its shell, as text or as a provider that carries only
    /// text asks for it.
    fn started(cols: u16, rows: u16, text_only: bool) -> std::process::Child {
        let mut c = Command::new("python3");
        c.args(["-c", PROGRAM, &cols.to_string(), &rows.to_string(), "bash", "--norc", "--noprofile"]).env("PS1", "$ ").env_remove("ENV").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        if text_only {
            c.env(crate::provider::PIPE_ENV, "base64");
        }
        c.spawn().unwrap()
    }

    /// Everything printed until the shell ended, and its exit status.
    fn until_exit(from: &mut impl BufRead) -> (String, Option<i32>) {
        let mut printed = Vec::new();
        loop {
            match read(from) {
                Some(Said::Out(bytes)) => printed.extend(bytes),
                Some(Said::Exited(code)) => return (String::from_utf8_lossy(&printed).to_string(), Some(code)),
                Some(Said::Started) => {}
                None => return (String::from_utf8_lossy(&printed).to_string(), None),
            }
        }
    }

    #[test]
    fn the_lines_are_read_and_written_as_the_program_takes_them() {
        assert_eq!(typing(b"ls\r"), "i bHMN\n");
        assert_eq!(resizing(120, 40), "r 120 40\n");
        let mut said: &[u8] = b"s\no aGkNCg==\nx 3\nwhat\n";
        assert_eq!([read(&mut said), read(&mut said), read(&mut said)], [Some(Said::Started), Some(Said::Out(b"hi\r\n".to_vec())), Some(Said::Exited(3))]);
        assert_eq!(read(&mut said), None);
        let a = argv(80, 24);
        assert_eq!((a[0].as_str(), a[1].as_str(), a[2].as_str(), &a[4..]), ("python3", "-I", "-c", &["80", "24", "bash", "-l"].map(str::to_string)[..]), "kept from the home folder's Python files");
    }

    #[test]
    fn a_shell_runs_in_a_real_pseudo_terminal_of_the_size_asked_and_follows_a_new_size() {
        if !has_python() {
            eprintln!("skipped: no python3 or bash on this machine");
            return;
        }
        let mut child = started(90, 30, false);
        let mut stdin = child.stdin.take().unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        assert_eq!(read(&mut out), Some(Said::Started));
        stdin.write_all(typing(b"tty >/dev/null && echo a-terminal; stty size\n").as_bytes()).unwrap();
        stdin.flush().unwrap();
        let mut printed = Vec::new();
        while !String::from_utf8_lossy(&printed).contains("a-terminal\r\n30 90\r\n") {
            match read(&mut out) {
                Some(Said::Out(bytes)) => printed.extend(bytes),
                other => panic!("{other:?} after {:?}", String::from_utf8_lossy(&printed)),
            }
        }
        stdin.write_all(resizing(132, 43).as_bytes()).unwrap();
        stdin.write_all(typing(b"stty size; echo $TERM; exit 7\n").as_bytes()).unwrap();
        stdin.flush().unwrap();
        let (printed, code) = until_exit(&mut out);
        assert!(printed.contains("43 132\r\nxterm-256color\r\n"), "{printed:?}");
        assert_eq!(code, Some(7));
        assert!(child.wait().unwrap().success());
    }

    #[test]
    fn a_line_longer_than_the_program_ever_says_ends_the_reading() {
        let long = format!("o {}\n", "A".repeat(LINE_MAX));
        assert_eq!(read(&mut long.as_bytes()), None);
        assert_eq!(read(&mut BufReader::new(std::io::repeat(b'A'))), None, "an endless one is never held whole");
        let fits = format!("o {}\n", "QUFB".repeat(LINE_MAX / 4 - 1));
        assert!(matches!(read(&mut fits.as_bytes()), Some(Said::Out(_))));
    }

    #[test]
    fn a_big_paste_goes_in_whole_and_text_only_carrying_gives_the_same_lines() {
        if !has_python() {
            eprintln!("skipped: no python3 or bash on this machine");
            return;
        }
        let mut child = started(80, 24, true);
        let mut stdin = child.stdin.take().unwrap();
        // What a provider that carries only text gives its reader: each line, decoded.
        let lines = BufReader::new(child.stdout.take().unwrap());
        let decoded: std::sync::mpsc::Receiver<Vec<u8>> = {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                for line in lines.lines().map_while(Result::ok) {
                    let _ = tx.send(unbase64(&line).unwrap());
                }
            });
            rx
        };
        // More than a pseudo-terminal holds at once, echoed back while it's still being typed.
        let paste = format!("stty -echo; cat > /dev/null <<'END'\n{}END\necho pasted; exit\n", "0123456789abcdef\n".repeat(20_000));
        for piece in paste.as_bytes().chunks(INPUT_MAX) {
            stdin.write_all(typing(piece).as_bytes()).unwrap();
        }
        stdin.flush().unwrap();
        let mut all = Vec::new();
        while let Ok(bytes) = decoded.recv_timeout(std::time::Duration::from_secs(60)) {
            all.extend(bytes);
        }
        let (printed, code) = until_exit(&mut &all[..]);
        assert!(printed.contains("pasted\r\n"), "{:?}", &printed[printed.len().saturating_sub(300)..]);
        assert_eq!(code, Some(0));
        assert!(child.wait().unwrap().success());
    }

    #[test]
    fn the_shell_and_what_runs_in_it_end_when_the_viewer_goes() {
        if !has_python() {
            eprintln!("skipped: no python3 or bash on this machine");
            return;
        }
        let mark = std::env::temp_dir().join(format!("rivet-computer-terminal-{}", std::process::id()));
        let _ = std::fs::remove_file(&mark);
        let mut child = started(80, 24, false);
        let mut stdin = child.stdin.take().unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        assert_eq!(read(&mut out), Some(Said::Started));
        // A program in front that leaves a mark when it's hung up on.
        let run = format!("trap 'echo hung-up > {}; exit' HUP; echo ready; while :; do sleep 0.1; done\n", mark.display());
        stdin.write_all(typing(run.as_bytes()).as_bytes()).unwrap();
        stdin.flush().unwrap();
        let mut printed = Vec::new();
        while !String::from_utf8_lossy(&printed).contains("ready\r\n") {
            match read(&mut out) {
                Some(Said::Out(bytes)) => printed.extend(bytes),
                other => panic!("{other:?} after {:?}", String::from_utf8_lossy(&printed)),
            }
        }
        drop(stdin);
        assert!(child.wait().unwrap().success());
        assert_eq!(std::fs::read_to_string(&mark).unwrap_or_default().trim(), "hung-up", "the shell got a hangup, as when a terminal window closes");
        let _ = std::fs::remove_file(&mark);
    }
}
