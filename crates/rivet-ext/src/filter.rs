//! A formatter that's a filter: a program given the text on its standard input that prints it
//! formatted, as `rustfmt --emit stdout`, `gofmt` or `shfmt` do. It runs on a thread of its
//! own, in the file's folder (so it finds the project's own settings, `rustfmt.toml` and the
//! like), with `{file}` in its arguments replaced by the file's path, and is stopped after its
//! limit.

use rivet_i18n::t;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use crate::rpc::{Answer, Ticket};

/// Runs `argv` on `text` on a thread, as the person, with nothing holding it: for a command line
/// or a test. An app's formatters go through [run_command], in the plugin's sandbox.
pub fn run(argv: &[String], file: Option<&Path>, env: &[(String, String)], text: String, limit: Duration) -> Ticket {
    let Some(prog) = argv.first().cloned() else { return Ticket::ready(Err(t!("formatter-no-program").into())) };
    let Some(path) = crate::manifest::which(&prog) else { return Ticket::ready(Err(t!("not-installed", program = prog.as_str()))) };
    let mut c = Command::new(path);
    c.args(fill(&argv[1..], file)).envs(env.iter().cloned());
    if let Some(dir) = file.and_then(Path::parent).filter(|d| d.is_dir()) {
        c.current_dir(dir);
    }
    run_command(c, prog, text, limit)
}

/// A filter's arguments, with `{file}` replaced by the file's path.
pub fn fill(args: &[String], file: Option<&Path>) -> Vec<String> {
    args.iter()
        .map(|a| match file {
            Some(f) => a.replace("{file}", &f.to_string_lossy()),
            None => a.clone(),
        })
        .collect()
}

/// Runs `c`, the command for the filter `prog`, on `text` on a thread; the formatted text comes
/// back as a string.
pub fn run_command(c: Command, prog: String, text: String, limit: Duration) -> Ticket {
    let (tx, rx) = channel();
    let spawned = std::thread::Builder::new().name("rivet-ext filter".into()).spawn(move || {
        let _ = tx.send(filter(c, &prog, &text, limit));
    });
    if spawned.is_err() {
        return Ticket::ready(Err(t!("formatter-cant-start").into()));
    }
    Ticket::new(rx, limit + Duration::from_secs(1))
}

/// The most a filter may print, and the most of its errors that's read: a file formatted is
/// about as long as it was, and only an error's first line is shown.
const MAX_OUTPUT: u64 = 64 << 20;
const MAX_ERRORS: u64 = 64 << 10;

/// Reads at most `most` bytes of what a filter prints, then reads past the rest without
/// keeping it, so it never waits on a full pipe. True when there was more.
fn read_some(mut pipe: impl Read, most: u64) -> (Vec<u8>, bool) {
    let mut b = Vec::new();
    let _ = pipe.by_ref().take(most).read_to_end(&mut b);
    let more = std::io::copy(&mut pipe, &mut std::io::sink()).is_ok_and(|n| n > 0);
    (b, more)
}

fn filter(mut c: Command, prog: &str, text: &str, limit: Duration) -> Answer {
    c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = c.spawn().map_err(|e| t!("cant-start", program = prog, error = e.to_string()))?;
    let mut stdin = child.stdin.take().ok_or(t!("no-pipe"))?;
    let input = text.to_string();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(input.as_bytes());
    });
    let out_pipe = child.stdout.take().ok_or(t!("no-pipe"))?;
    let err_pipe = child.stderr.take().ok_or(t!("no-pipe"))?;
    let out_t = std::thread::spawn(move || read_some(out_pipe, MAX_OUTPUT));
    let err_t = std::thread::spawn(move || read_some(err_pipe, MAX_ERRORS));
    let start = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait().map_err(|e| e.to_string())? {
            break s;
        }
        if start.elapsed() > limit {
            crate::sandbox::stop(&mut child);
            let _ = child.wait();
            return Err(t!("formatter-too-long", program = prog, seconds = limit.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let _ = writer.join();
    let (out, more) = out_t.join().unwrap_or_default();
    let (err, _) = err_t.join().unwrap_or_default();
    if more {
        return Err(t!("cant-format", program = prog));
    }
    if !status.success() {
        let why = String::from_utf8_lossy(&err).lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").chars().take(200).collect::<String>();
        return Err(if why.is_empty() { t!("cant-format", program = prog) } else { t!("formatter-said", program = prog, why = why.as_str()) });
    }
    String::from_utf8(out).map(Into::into).map_err(|_| t!("not-text", program = prog))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn filters_through_a_program() {
        let a = run(&s(&["tr", "a-z", "A-Z"]), None, &[], "hello\n".into(), Duration::from_secs(10)).wait();
        assert_eq!(a, Ok("HELLO\n".into()));
    }

    #[test]
    fn a_failure_says_why() {
        let a = run(&s(&["sh", "-c", "echo 'line 3: bad' >&2; exit 1"]), None, &[], String::new(), Duration::from_secs(10)).wait();
        assert_eq!(a, Err("sh: line 3: bad".into()));
        let a = run(&s(&["rivet-ext-no-such-program"]), None, &[], String::new(), Duration::from_secs(10)).wait();
        assert_eq!(a, Err("rivet-ext-no-such-program isn't installed".into()));
    }

    #[test]
    fn file_is_filled_in() {
        let a = run(&s(&["sh", "-c", "cat >/dev/null; printf %s \"$0\"", "{file}"]), Some(Path::new("/tmp/x.rs")), &[], "text".into(), Duration::from_secs(10)).wait();
        assert_eq!(a, Ok("/tmp/x.rs".into()));
    }

    #[test]
    fn what_a_filter_prints_is_read_only_so_far() {
        let (kept, more) = read_some(&b"0123456789"[..], 4);
        assert_eq!((kept.as_slice(), more), (&b"0123"[..], true));
        let (kept, more) = read_some(&b"0123"[..], 4);
        assert_eq!((kept.as_slice(), more), (&b"0123"[..], false));
    }

    #[test]
    fn too_slow_is_stopped() {
        let a = run(&s(&["sleep", "5"]), None, &[], String::new(), Duration::from_millis(200)).wait();
        assert!(a.unwrap_err().contains("took longer"));
    }
}
