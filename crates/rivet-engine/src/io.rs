//! The child process: one stdin, one stdout, stderr kept off to the side so a full pipe
//! cannot stall the turn. Nothing here opens a socket.

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use serde_json::Value;

use crate::{Error, Result};

/// A kill handle another thread can use while a turn is blocked in a read.
#[derive(Clone)]
pub(crate) struct Kill {
    pid: Arc<std::sync::atomic::AtomicU32>,
    stopping: Arc<std::sync::atomic::AtomicBool>,
}

impl Kill {
    pub(crate) fn new() -> Self {
        Self { pid: Arc::new(std::sync::atomic::AtomicU32::new(0)), stopping: Arc::new(std::sync::atomic::AtomicBool::new(false)) }
    }

    pub(crate) fn set_pid(&self, pid: u32) {
        self.pid.store(pid, std::sync::atomic::Ordering::SeqCst);
    }

    pub(crate) fn reset(&self) {
        self.stopping.store(false, std::sync::atomic::Ordering::SeqCst);
    }

    pub(crate) fn stopping(&self) -> bool {
        self.stopping.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Signal the process group. Does not wait: the thread that owns the child reaps it.
    pub(crate) fn signal(&self) {
        self.stopping.store(true, std::sync::atomic::Ordering::SeqCst);
        let pid = self.pid.load(std::sync::atomic::Ordering::SeqCst);
        if pid == 0 {
            return;
        }
        signal_group(pid);
    }

    /// Kill the process group outright, for when [`Kill::signal`] wasn't enough in time.
    pub(crate) fn force(&self) {
        self.stopping.store(true, std::sync::atomic::Ordering::SeqCst);
        let pid = self.pid.load(std::sync::atomic::Ordering::SeqCst);
        if pid != 0 {
            kill_group(pid);
        }
    }
}

pub(crate) struct Pipes {
    pub stdin: ChildStdin,
    pub stdout: BufReader<ChildStdout>,
    stderr: Arc<Mutex<String>>,
    stderr_thread: Option<JoinHandle<()>>,
}

impl Pipes {
    pub(crate) fn write_line(&mut self, line: &str) -> Result<()> {
        self.stdin.write_all(line.as_bytes()).map_err(|_| Error::Failed("The engine stopped taking input.".into()))?;
        self.stdin.write_all(b"\n").map_err(|_| Error::Failed("The engine stopped taking input.".into()))?;
        self.stdin.flush().map_err(|_| Error::Failed("The engine stopped taking input.".into()))?;
        Ok(())
    }

    /// Write one line that holds a secret, then zero the buffer. The line is not logged.
    pub(crate) fn write_secret(&mut self, mut bytes: Vec<u8>) -> Result<()> {
        if !bytes.ends_with(b"\n") {
            bytes.push(b'\n');
        }
        let wrote = self.stdin.write_all(&bytes).and_then(|_| self.stdin.flush());
        bytes.fill(0);
        wrote.map_err(|_| Error::Failed("The engine stopped taking input.".into()))
    }

    pub(crate) fn read_value(&mut self) -> Result<Option<Value>> {
        let mut skipped = 0;
        loop {
            let mut line = String::new();
            let n = self.stdout.read_line(&mut line).map_err(|_| Error::Failed("The engine stopped.".into()))?;
            if n == 0 {
                return Ok(None);
            }
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            match serde_json::from_str::<Value>(trimmed) {
                Ok(v) => return Ok(Some(v)),
                Err(_) => {
                    skipped += 1;
                    if skipped > 20 {
                        return Err(Error::Failed("The engine stopped. Send the message again.".into()));
                    }
                }
            }
        }
    }

    pub(crate) fn stderr_tail(&self) -> String {
        self.stderr.lock().map(|g| scrub(&g)).unwrap_or_default()
    }

    pub(crate) fn join_stderr(&mut self) {
        if let Some(handle) = self.stderr_thread.take() {
            let _ = handle.join();
        }
    }
}

pub(crate) struct Spawned {
    pub child: Child,
    pub pipes: Pipes,
    pub kill: Kill,
}

/// What an engine gets of this process's environment, by name: where things are, the language,
/// the session bus, proxies and certificates, and the engines' own settings. Nothing else, so
/// the secrets of whatever runs the engine (a server's sealing key, a deployment's passwords)
/// never reach it, nor the tool servers it starts.
const PASSED: &[&str] = &[
    "PATH",
    "HOME",
    "USER",
    "LOGNAME",
    "SHELL",
    "TERM",
    "COLORTERM",
    "TMPDIR",
    "TZ",
    "LANG",
    "LANGUAGE",
    "DBUS_SESSION_BUS_ADDRESS",
    "CONTAINER_HOST",
    "DOCKER_HOST",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "NODE_EXTRA_CA_CERTS",
    "REQUESTS_CA_BUNDLE",
    "CURL_CA_BUNDLE",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
    "http_proxy",
    "https_proxy",
    "all_proxy",
    "no_proxy",
];
/// The same, by the start of the name.
const PASSED_PREFIXES: &[&str] = &["LC_", "XDG_", "ANTHROPIC_", "CLAUDE_", "CODEX_", "OPENAI_", "XAI_", "GROK_", "OPENCODE_", "OPENROUTER_"];

/// Whether a variable of this process's environment is passed on to an engine.
pub(crate) fn passed(name: &str) -> bool {
    PASSED.contains(&name) || PASSED_PREFIXES.iter().any(|p| name.starts_with(p))
}

/// A command for an engine, with only what [passed] lets through of this process's environment.
pub(crate) fn engine_command(program: &std::ffi::OsStr) -> Command {
    let mut cmd = Command::new(program);
    cmd.env_clear().envs(std::env::vars_os().filter(|(k, _)| k.to_str().is_some_and(passed)));
    cmd
}

pub(crate) fn spawn(program: &std::ffi::OsStr, args: &[String], env: &[(&str, std::ffi::OsString)], env_key: Option<(&str, &str)>, work_dir: Option<&std::path::Path>, confine: Option<&crate::confine::Ruleset>, kill: Kill) -> Result<Spawned> {
    let mut cmd = engine_command(program);
    cmd.args(args).envs(env.iter().map(|(k, v)| (k, v))).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(dir) = work_dir {
        cmd.current_dir(dir);
    }
    if let Some((key, value)) = env_key {
        cmd.env(key, value);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    die_with_parent(&mut cmd);
    #[cfg(target_os = "linux")]
    if let Some(rules) = confine {
        use std::os::unix::process::CommandExt;
        let fd = rules.fd();
        // SAFETY: restrict makes only system calls between fork and exec.
        unsafe {
            cmd.pre_exec(move || crate::confine::restrict(fd));
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = confine;
    let mut child = cmd.spawn().map_err(map_spawn)?;
    kill.set_pid(child.id());
    let stdin = child.stdin.take().ok_or_else(|| Error::Failed("The engine didn't start.".into()))?;
    let stdout = child.stdout.take().ok_or_else(|| Error::Failed("The engine didn't start.".into()))?;
    let stderr = child.stderr.take().ok_or_else(|| Error::Failed("The engine didn't start.".into()))?;
    let stderr_buf = Arc::new(Mutex::new(String::new()));
    let buf = stderr_buf.clone();
    let stderr_thread = std::thread::spawn(move || {
        let mut reader = BufReader::new(stderr);
        let mut chunk = [0_u8; 512];
        let mut pending = String::new();
        loop {
            let n = match reader.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            pending.push_str(&String::from_utf8_lossy(&chunk[..n]));
            while let Some(i) = pending.find('\n') {
                let line: String = pending.drain(..=i).collect();
                push_stderr(&buf, &line);
            }
            if pending.len() > 1024 {
                push_stderr(&buf, &pending);
                pending.clear();
            }
        }
        if !pending.is_empty() {
            push_stderr(&buf, &pending);
        }
    });
    Ok(Spawned { child, pipes: Pipes { stdin, stdout: BufReader::new(stdout), stderr: stderr_buf, stderr_thread: Some(stderr_thread) }, kill })
}

fn push_stderr(buf: &Mutex<String>, line: &str) {
    let Ok(mut guard) = buf.lock() else {
        return;
    };
    if guard.len() >= 4096 {
        return;
    }
    guard.push_str(&scrub(line));
}

/// The child is killed if this program dies without stopping it (a crash, SIGKILL, SIGTERM),
/// so an engine never outlives the app that started it. Linux sends the signal when the thread
/// that started the child ends, and a Rivet's engine is started and kept by one thread.
pub(crate) fn die_with_parent(cmd: &mut Command) {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        let parent = std::process::id() as libc::pid_t;
        // SAFETY: only async-signal-safe calls (prctl, getppid) run between fork and exec.
        unsafe {
            cmd.pre_exec(move || {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                // The parent may have died before the call above took effect.
                if libc::getppid() != parent {
                    return Err(std::io::Error::other("the app that started this engine has ended"));
                }
                Ok(())
            });
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = cmd;
}

pub(crate) fn reap(child: &mut Child, kill: &Kill) {
    kill.signal();
    let _ = child.kill();
    let _ = child.wait();
}

fn signal_group(pid: u32) {
    let _ = Command::new("kill").args(["-TERM", &format!("-{pid}")]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

/// SIGKILL to the process group, for an engine that didn't end when asked.
fn kill_group(pid: u32) {
    let _ = Command::new("kill").args(["-KILL", &format!("-{pid}")]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

fn map_spawn(err: std::io::Error) -> Error {
    if err.kind() == std::io::ErrorKind::NotFound { Error::Failed("missing".into()) } else { Error::Failed("didn't start".into()) }
}

/// Drop anything that looks like a key before a line can be shown or kept.
pub(crate) fn scrub(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        if looks_secret(line) {
            out.push_str("[redacted]\n");
        } else {
            out.push_str(line);
        }
    }
    out
}

fn looks_secret(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    if lower.contains("sk-ant-") || lower.contains("sk-") || lower.contains("xai-") || lower.contains("bearer ") {
        return true;
    }
    line.split_whitespace().any(|w| w.len() >= 28 && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.'))
}

pub(crate) fn is_auth(text: &str) -> bool {
    let t = text.to_ascii_lowercase();
    ["not logged in", "not signed in", "sign in", "log in", "api key", "api_key", "unauthorized", "authentication", "missing token", "needs a token", "/login", "run `grok login`", "grok login"].iter().any(|p| t.contains(p))
}

pub(crate) fn as_str<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

pub(crate) fn json_string(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| "\"\"".into())
}

/// Standard base64 with padding, for pictures in a prompt.
pub(crate) fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() { ABC[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

#[cfg(test)]
mod scrub_tests {
    #[test]
    fn a_key_does_not_survive() {
        let scrubbed = super::scrub("failed sk-ant-secretvalue here\n");
        assert!(!scrubbed.contains("sk-ant-secretvalue"));
        assert!(scrubbed.contains("[redacted]"));
    }

    #[test]
    fn base64_pads_like_the_standard() {
        let cases: [(&[u8], &str); 4] = [(b"", ""), (b"M", "TQ=="), (b"Ma", "TWE="), (b"Man?", "TWFuPw==")];
        for (bytes, want) in cases {
            assert_eq!(super::base64(bytes), want);
        }
        assert_eq!(super::base64(&[0xfb, 0xff]), "+/8=");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_engine_gets_only_the_environment_it_needs() {
        // SAFETY: only this test reads or writes these names.
        unsafe {
            std::env::set_var("BURROW_BUBBLE_SECRET_KEY", "a sealing key no engine sees");
            std::env::set_var("SERVICE_PASSWORD_ENGINE_TEST", "hunter2");
            std::env::set_var("OPENROUTER_ENGINE_TEST", "kept");
        }
        let out = engine_command(std::ffi::OsStr::new("env")).env("CLAUDE_CONFIG_DIR", "/given").stdin(Stdio::null()).output().expect("env runs");
        let seen = String::from_utf8_lossy(&out.stdout);
        let names: Vec<&str> = seen.lines().filter_map(|l| l.split_once('=').map(|(k, _)| k)).collect();
        assert!(!names.contains(&"BURROW_BUBBLE_SECRET_KEY") && !names.contains(&"SERVICE_PASSWORD_ENGINE_TEST"), "the server's secrets stay behind: {names:?}");
        assert!(names.contains(&"PATH") && names.contains(&"OPENROUTER_ENGINE_TEST"), "where programs are, and the engines' own settings, come through");
        assert!(seen.lines().any(|l| l == "CLAUDE_CONFIG_DIR=/given"), "and what the engine is given");
        assert!(names.iter().all(|n| passed(n)), "nothing else: {names:?}");
    }
}
