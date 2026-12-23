//! A formatter that's a filter: a program given the text on its standard input that prints it
//! formatted, as `rustfmt --emit stdout`, `gofmt` or `shfmt` do. It runs on a thread of its
//! own, in the file's folder (so it finds the project's own settings, `rustfmt.toml` and the
//! like), with `{file}` in its arguments replaced by the file's path, and is stopped after its
//! limit.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use crate::rpc::{Answer, Ticket};

/// Runs `argv` on `text` on a thread; the formatted text comes back as a string.
pub fn run(argv: &[String], file: Option<&Path>, env: &[(String, String)], text: String, limit: Duration) -> Ticket {
    let (tx, rx) = channel();
    let argv = argv.to_vec();
    let file = file.map(Path::to_path_buf);
    let env = env.to_vec();
    let spawned = std::thread::Builder::new().name("rivet-ext filter".into()).spawn(move || {
        let _ = tx.send(filter(&argv, file.as_deref(), &env, &text, limit));
    });
    if spawned.is_err() {
        return Ticket::ready(Err("Couldn't start the formatter".into()));
    }
    Ticket::new(rx, limit + Duration::from_secs(1))
}

fn filter(argv: &[String], file: Option<&Path>, env: &[(String, String)], text: &str, limit: Duration) -> Answer {
    let prog = argv.first().ok_or("The formatter has no program")?;
    let path = crate::manifest::which(prog).ok_or_else(|| format!("{prog} isn't installed"))?;
    let fill = |a: &String| match file {
        Some(f) => a.replace("{file}", &f.to_string_lossy()),
        None => a.clone(),
    };
    let mut c = Command::new(path);
    c.args(argv[1..].iter().map(fill)).envs(env.iter().cloned()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(dir) = file.and_then(Path::parent).filter(|d| d.is_dir()) {
        c.current_dir(dir);
    }
    let mut child = c.spawn().map_err(|e| format!("Couldn't start {prog}: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("No input")?;
    let input = text.to_string();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(input.as_bytes());
    });
    let mut out_pipe = child.stdout.take().ok_or("No output")?;
    let mut err_pipe = child.stderr.take().ok_or("No output")?;
    let out_t = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = out_pipe.read_to_end(&mut b);
        b
    });
    let err_t = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = err_pipe.read_to_end(&mut b);
        b
    });
    let start = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait().map_err(|e| e.to_string())? {
            break s;
        }
        if start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{prog} took longer than {} seconds", limit.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let _ = writer.join();
    let out = out_t.join().unwrap_or_default();
    let err = err_t.join().unwrap_or_default();
    if !status.success() {
        let why = String::from_utf8_lossy(&err).lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").chars().take(200).collect::<String>();
        return Err(if why.is_empty() { format!("{prog} couldn't format this file") } else { format!("{prog}: {why}") });
    }
    String::from_utf8(out).map(Into::into).map_err(|_| format!("{prog} printed something that isn't text"))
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
    fn too_slow_is_stopped() {
        let a = run(&s(&["sleep", "5"]), None, &[], String::new(), Duration::from_millis(200)).wait();
        assert!(a.unwrap_err().contains("took longer"));
    }
}
