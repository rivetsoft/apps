//! greetd's settings (/etc/greetd/config.toml), read and changed with every other line kept.
//! A broken file means nobody can sign in, so a change is checked before it's written, the file
//! before it is kept beside it, and the new one moves into place whole.
//!
//! greetd doesn't read the file as TOML. It takes it a line at a time: a `[section]`, a
//! `key = value` or a whole line of comment, and a comment after a value is part of the value.
//! Reading, changing and checking here go by those rules, since a file that is good TOML can
//! still stop greetd from starting.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// The settings file (RIVET_GREETD_CONFIG names another, for checks; pkexec drops it).
/// greetd reads greetd.conf when there is one, and config.toml only without it.
pub fn path() -> PathBuf {
    if let Some(p) = std::env::var_os("RIVET_GREETD_CONFIG") {
        return PathBuf::from(p);
    }
    let conf = PathBuf::from("/etc/greetd/greetd.conf");
    if conf.is_file() { conf } else { PathBuf::from("/etc/greetd/config.toml") }
}

/// Where the file from before the last change is kept.
pub fn backup_path(config: &Path) -> PathBuf {
    let mut name = config.file_name().unwrap_or_default().to_os_string();
    name.push(".rivet-backup");
    config.with_file_name(name)
}

/// A session greetd starts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub command: String,
    pub user: String,
}

/// What the file says: the login screen, and who is signed in without one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Read {
    pub greeter: Run,
    pub automatic: Option<Run>,
}

impl Read {
    /// Whether the login screen greetd shows is Rivet Greeter.
    pub fn uses_rivet_greeter(&self) -> bool {
        self.greeter.command.contains("rivet-greeter") || self.greeter.command.contains("rivet-shell greeter")
    }
}

/// A change to the file.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// Show this login screen (a command for greetd's default session).
    Greeter(String),
    /// Sign this person in when the computer starts, without asking.
    Automatic(Run),
    NoAutomatic,
}

enum Line<'a> {
    Section(&'a str),
    Value(&'a str, &'a str),
    /// A comment or nothing.
    Other,
}

fn line(text: &str) -> Result<Line<'_>, String> {
    let t = text.trim();
    if t.is_empty() || t.starts_with('#') {
        return Ok(Line::Other);
    }
    if let Some(rest) = t.strip_prefix('[') {
        return rest.strip_suffix(']').map(|name| Line::Section(name.trim())).ok_or_else(|| format!("greetd can't read this line: {t}"));
    }
    t.split_once('=').map(|(k, v)| Line::Value(k.trim(), v.trim_matches('=').trim())).ok_or_else(|| format!("greetd can't read this line: {t}"))
}

/// A value without its quotes, if it has them: the closing one ends the line, and one inside
/// is written with a backslash.
fn unquote(value: &str) -> Result<String, String> {
    let Some(quote) = value.chars().next().filter(|c| ['"', '\''].contains(c)) else { return Ok(value.to_string()) };
    let bad = || format!("greetd can't read this value: {value}");
    let inner = value.strip_prefix(quote).and_then(|v| v.strip_suffix(quote)).ok_or_else(bad)?;
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next().ok_or_else(bad)? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                c @ ('\\' | '"' | '\'') => out.push(c),
                _ => return Err(bad()),
            },
            c if c == quote => return Err(bad()),
            c => out.push(c),
        }
    }
    Ok(out)
}

fn quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

type Sections = std::collections::HashMap<String, std::collections::HashMap<String, String>>;

/// The file as greetd takes it in: a later line wins, and a section named twice starts over.
fn sections(text: &str) -> Result<Sections, String> {
    let mut all = Sections::new();
    let mut at = String::new();
    for l in text.lines() {
        match line(l)? {
            Line::Section(name) => {
                at = name.to_string();
                all.insert(at.clone(), Default::default());
            }
            Line::Value(k, v) => {
                all.entry(at.clone()).or_default().insert(k.to_string(), v.to_string());
            }
            Line::Other => {}
        }
    }
    Ok(all)
}

fn run_in(all: &Sections, name: &str) -> Result<Option<Run>, String> {
    let Some(s) = all.get(name) else { return Ok(None) };
    let get = |k: &str| s.get(k).map_or(Ok(String::new()), |v| unquote(v));
    Ok(Some(Run { command: get("command")?, user: get("user")? }))
}

pub fn read(text: &str) -> Result<Read, String> {
    let all = sections(text)?;
    let mut greeter = run_in(&all, "default_session")?.unwrap_or_default();
    // greetd's own default for a login screen with no account named.
    if greeter.user.is_empty() {
        greeter.user = "greeter".into();
    }
    Ok(Read { greeter, automatic: run_in(&all, "initial_session")? })
}

/// Where section `name`'s lines are: its header, and the line after the last of them.
fn span(lines: &[String], name: &str) -> Option<(usize, usize)> {
    let header = |l: &String| matches!(line(l), Ok(Line::Section(_)));
    let start = lines.iter().rposition(|l| matches!(line(l), Ok(Line::Section(n)) if n == name))?;
    let mut end = lines[start + 1..].iter().position(header).map_or(lines.len(), |i| start + 1 + i);
    // Comments and space above the next section are its own.
    while end > start + 1 && matches!(line(&lines[end - 1]), Ok(Line::Other)) {
        end -= 1;
    }
    Some((start, end))
}

fn set(lines: &mut Vec<String>, section: &str, key: &str, to: &str) {
    let new = format!("{key} = {to}");
    let Some((start, end)) = span(lines, section) else {
        if lines.last().is_some_and(|l| !l.trim().is_empty()) {
            lines.push(String::new());
        }
        lines.extend([format!("[{section}]"), new]);
        return;
    };
    match lines[start + 1..end].iter().rposition(|l| matches!(line(l), Ok(Line::Value(k, _)) if k == key)) {
        Some(i) => lines[start + 1 + i] = new,
        None => lines.insert(end, new),
    }
}

/// The file with `change` made.
pub fn apply(text: &str, change: &Change) -> Result<String, String> {
    let all = sections(text)?;
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    match change {
        Change::Greeter(command) => {
            set(&mut lines, "default_session", "command", &quote(command));
            if run_in(&all, "default_session")?.is_none_or(|r| r.user.is_empty()) {
                set(&mut lines, "default_session", "user", &quote("greeter"));
            }
            if !all.contains_key("terminal") {
                set(&mut lines, "terminal", "vt", "1");
            }
        }
        Change::Automatic(run) => {
            set(&mut lines, "initial_session", "command", &quote(&run.command));
            set(&mut lines, "initial_session", "user", &quote(&run.user));
        }
        Change::NoAutomatic => {
            while let Some((start, mut end)) = span(&lines, "initial_session") {
                // The blank line that set it apart goes with it.
                let start = if start > 0 && lines[start - 1].trim().is_empty() {
                    start - 1
                } else {
                    if lines.get(end).is_some_and(|l| l.trim().is_empty()) {
                        end += 1;
                    }
                    start
                };
                lines.drain(start..end);
            }
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    Ok(out)
}

/// What greetd needs to start and let someone in. `has_user`, `has_program` and `has_pam`
/// (a PAM service's file) look on this computer.
pub fn check(text: &str, has_user: impl Fn(&str) -> bool, has_program: impl Fn(&str) -> bool, has_pam: impl Fn(&str) -> bool) -> Result<(), String> {
    let all = sections(text)?;
    // greetd won't start without its own PAM service.
    let service = all.get("general").and_then(|s| s.get("service")).map_or(Ok("greetd".to_string()), |v| unquote(v))?;
    if !has_pam(&service) {
        return Err(format!("greetd's settings name a PAM service that isn't here: {service}"));
    }
    let terminal = all.get("terminal").ok_or("greetd's settings name no terminal to use")?;
    let vt = unquote(terminal.get("vt").map_or("", String::as_str))?;
    if !["next", "current", "none"].contains(&vt.as_str()) && !vt.parse::<u8>().is_ok_and(|n| (1..=63).contains(&n)) {
        return Err("greetd's settings name no terminal to use".into());
    }
    for (section, key) in [("terminal", "switch"), ("general", "source_profile")] {
        if let Some(v) = all.get(section).and_then(|s| s.get(key))
            && v != "true"
            && v != "false"
        {
            return Err(format!("greetd can't read {key} = {v}"));
        }
    }
    for s in all.values() {
        for v in s.values() {
            unquote(v)?;
        }
    }
    let session = |name: &str, run: Run| -> Result<(), String> {
        if run.command.trim().is_empty() {
            return Err(format!("{name} in greetd's settings has no command"));
        }
        if !has_user(&run.user) {
            return Err(format!("{name} in greetd's settings names an account that isn't here: {}", run.user));
        }
        // Past `env NAME=VALUE`, the program itself.
        let program = run.command.split_whitespace().find(|w| *w != "env" && *w != "exec" && !w.contains('=')).unwrap_or_default().trim_matches(['\'', '"']);
        if !has_program(program) {
            return Err(format!("{program} isn't installed"));
        }
        Ok(())
    };
    let parsed = read(text)?;
    session("default_session", run_in(&all, "default_session")?.map(|_| parsed.greeter).ok_or("greetd's settings have no login screen")?)?;
    match parsed.automatic {
        Some(run) => session("initial_session", run),
        None => Ok(()),
    }
}

/// Put `text` in the file's place, keeping what was there as the backup.
pub fn write(config: &Path, text: &str) -> Result<(), String> {
    let said = |e: std::io::Error| format!("Couldn't write {}: {e}", config.display());
    let mode = std::fs::metadata(config).map(|m| m.permissions().mode() & 0o777).unwrap_or(0o644);
    let put = |to: &Path, body: &[u8]| -> std::io::Result<()> {
        use std::io::Write;
        let tmp = to.with_extension("rivet-new");
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(body)?;
        f.set_permissions(std::fs::Permissions::from_mode(mode))?;
        f.sync_all()?;
        std::fs::rename(&tmp, to)
    };
    match std::fs::read(config) {
        Ok(before) => put(&backup_path(config), &before).map_err(said)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(said(e)),
    }
    put(config, text.as_bytes()).map_err(said)
}

#[cfg(test)]
mod tests;
