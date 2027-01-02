//! `rivet-build check`: the one command to run before pushing. Each step gives findings, each with its
//! file, line and fix, printed as one list; `--json` prints the same list as JSON for CI's
//! summary. docs/cli.md lists the steps.
//!
//! | Step | What | Skipped by |
//! |---|---|---|
//! | metadata | `[package.metadata.rivet]` (project.rs) | |
//! | app | check-app: drift from the shared crates, and the words | |
//! | format | rustfmt on the Rust files changed since origin/main | |
//! | changelog | a fragment in changes/ when src/ changed | `--skip changelog` |
//! | words | every language has every word (i18n = true apps) | |
//! | clippy | `cargo clippy -p APP --all-targets`, warnings as errors | `--fast` |
//! | shots | the app's scenes drawn again and held to their pictures | on with `--shots` |

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use serde::Serialize;

use crate::Result;
use crate::forward;
use crate::project::{AppKind, Mode, Project, Workspace};

/// One thing to fix, from one step.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Finding {
    pub step: &'static str,
    pub app: Option<String>,
    pub file: Option<String>,
    pub line: u32,
    pub rule: String,
    pub text: String,
    pub fix: String,
    /// False for what's only reported: an app on check-app's report-only list, words waiting
    /// for a headline.
    pub fails: bool,
}

impl Finding {
    fn new(step: &'static str, app: &Project, file: Option<String>, line: u32, rule: &str, text: String, fix: &str) -> Finding {
        Finding { step, app: Some(app.meta.id.clone()), file, line, rule: rule.into(), text, fix: fix.into(), fails: true }
    }
}

/// What to run, from the command line.
#[derive(Debug, Default, PartialEq)]
pub struct Options {
    pub strict: bool,
    pub fast: bool,
    pub shots: bool,
    pub json: bool,
    pub skip: BTreeSet<String>,
    pub base: Option<String>,
}

pub const STEPS: &[&str] = &["metadata", "app", "format", "changelog", "words", "clippy", "shots"];

impl Options {
    /// The options, and the words that aren't options (the apps).
    pub fn parse(args: &[String]) -> Result<(Options, Vec<String>)> {
        let mut o = Options::default();
        let mut names = Vec::new();
        let mut words = args.iter();
        while let Some(a) = words.next() {
            match a.as_str() {
                "--strict" => o.strict = true,
                "--fast" => o.fast = true,
                "--shots" => o.shots = true,
                "--json" => o.json = true,
                "--skip" => {
                    let list = words.next().ok_or("--skip STEP[,STEP…]")?;
                    for s in list.split(',') {
                        if !STEPS.contains(&s) {
                            return Err(format!("--skip: no step {s} (one of: {})", STEPS.join(", ")));
                        }
                        o.skip.insert(s.to_string());
                    }
                }
                "--base" => o.base = Some(words.next().ok_or("--base REF: what changed files are counted from (origin/main)")?.clone()),
                w if w.starts_with('-') => return Err(format!("rivet-build check: {w}? (--fast, --shots, --json, --skip STEP, --base REF or --strict)")),
                w => names.push(w.to_string()),
            }
        }
        Ok((o, names))
    }

    fn runs(&self, step: &str) -> bool {
        !self.skip.contains(step) && (step != "clippy" || !self.fast) && (step != "shots" || self.shots)
    }
}

/// Runs every step for these apps and prints what it found.
pub fn run(ws: &Workspace, picked: &[&Project], every: bool, o: &Options) -> Result<ExitCode> {
    let mut all: Vec<Finding> = Vec::new();
    let mut ran: Vec<&str> = Vec::new();
    let mut step = |name: &'static str, all: &mut Vec<Finding>, f: &mut dyn FnMut() -> Result<Vec<Finding>>| -> Result<()> {
        if o.runs(name) {
            if !o.json {
                eprintln!("rivet-build check: {name}…");
            }
            all.extend(f()?);
            ran.push(name);
        }
        Ok(())
    };
    step("metadata", &mut all, &mut || Ok(metadata(ws, picked)))?;
    let workspace = ws.mode == Mode::Workspace;
    if workspace {
        step("app", &mut all, &mut || app_rules(ws, picked, every, o.strict))?;
    }
    let changed = changed_files(&ws.root, o.base.as_deref());
    step("format", &mut all, &mut || Ok(format(ws, picked, &changed)))?;
    step("changelog", &mut all, &mut || Ok(run_changelog(ws, picked, &changed)))?;
    step("words", &mut all, &mut || Ok(words(ws, picked)))?;
    step("clippy", &mut all, &mut || Ok(clippy(ws, picked)))?;
    if workspace {
        step("shots", &mut all, &mut || Ok(shots(ws, picked)))?;
    }
    let failing = all.iter().filter(|f| f.fails).count();
    let out = ws.root.join("target/rivet-check/findings.json");
    if let Some(d) = out.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let json = serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?;
    let _ = std::fs::write(&out, &json);
    if o.json {
        println!("{json}");
    } else {
        print!("{}", list(&all));
        let who = if picked.len() == 1 { picked[0].meta.id.clone() } else { format!("{} apps", picked.len()) };
        println!("{who}: {} ({})", if failing == 0 { "clean".to_string() } else { format!("{failing} to fix") }, ran.join(", "));
    }
    Ok(if failing == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

/// The findings as people read them: FILE:LINE: step/rule: text, then the fix under it.
pub fn list(all: &[Finding]) -> String {
    let mut out = String::new();
    for f in all {
        let where_ = match (&f.file, f.line) {
            (Some(p), 0) => p.clone(),
            (Some(p), l) => format!("{p}:{l}"),
            (None, _) => f.app.clone().unwrap_or_default(),
        };
        out.push_str(&format!("{where_}: {}/{}: {}{}\n", f.step, f.rule, f.text, if f.fails { "" } else { " (report-only)" }));
        if !f.fix.is_empty() {
            out.push_str(&format!("    fix: {}\n", f.fix));
        }
    }
    out
}

fn metadata(ws: &Workspace, picked: &[&Project]) -> Vec<Finding> {
    let problems = ws.problems();
    let mut out = Vec::new();
    for line in problems {
        let owner = picked.iter().find(|p| line.starts_with(&format!("{}:", p.rel)));
        if owner.is_none() && !line.starts_with("rivet.toml") {
            continue;
        }
        let (file, text) = line.split_once(": ").map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((String::new(), line.clone()));
        let file = if file.ends_with("Cargo.toml") || file == "rivet.toml" { file } else { format!("{file}/Cargo.toml") };
        out.push(Finding { step: "metadata", app: owner.map(|p| p.meta.id.clone()), file: Some(file), line: 0, rule: "metadata".into(), text, fix: "docs/cli.md describes each field of [package.metadata.rivet]".into(), fails: true });
    }
    out
}

#[derive(serde::Deserialize)]
struct AppFinding {
    app: Option<String>,
    file: Option<String>,
    line: u32,
    rule: String,
    text: String,
    fix: String,
    fails: bool,
}

/// check-app's rules and check-copy's words, through `check-app --json`.
fn app_rules(ws: &Workspace, picked: &[&Project], every: bool, strict: bool) -> Result<Vec<Finding>> {
    let mut args: Vec<String> = if every { vec!["all".into()] } else { picked.iter().map(|p| p.meta.id.clone()).collect() };
    args.push("--json".into());
    if strict {
        args.push("--strict".into());
    }
    let text = forward::output_any(ws, "check-app", &args)?;
    let found: Vec<AppFinding> = serde_json::from_str(&text).map_err(|e| format!("check-app --json gave what rivet-build check can't read ({e})"))?;
    Ok(found
        .into_iter()
        .map(|f| {
            let app = f.app.and_then(|d| ws.projects.iter().find(|p| p.rel.ends_with(&format!("/{d}")) || p.meta.id == d).map(|p| p.meta.id.clone()));
            Finding { step: "app", app, file: f.file, line: f.line, rule: f.rule, text: f.text, fix: f.fix, fails: f.fails }
        })
        .collect())
}

/// The files changed since where this branch left `base` (origin/main), committed or not, as
/// paths from the top of the repository. Empty outside git.
pub fn changed_files(root: &Path, base: Option<&str>) -> Vec<String> {
    let git = |args: &[&str]| -> Option<String> {
        let o = Command::new("git").current_dir(root).args(args).stderr(Stdio::null()).output().ok()?;
        o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
    };
    let base = base.unwrap_or("origin/main");
    let mut out = BTreeSet::new();
    if let Some(fork) = git(&["merge-base", base, "HEAD"]) {
        for l in git(&["diff", "--name-only", "--diff-filter=ACMR", fork.trim()]).unwrap_or_default().lines() {
            out.insert(l.to_string());
        }
    }
    for l in git(&["ls-files", "--others", "--exclude-standard"]).unwrap_or_default().lines() {
        out.insert(l.to_string());
    }
    out.into_iter().collect()
}

/// The changed files inside an app's folder.
fn changed_in<'a>(p: &Project, changed: &'a [String]) -> Vec<&'a String> {
    let prefix = if p.rel == "." || p.rel.is_empty() { String::new() } else { format!("{}/", p.rel) };
    changed.iter().filter(|f| f.starts_with(&prefix)).collect()
}

/// rustfmt's check on the app's changed Rust files, with the repository's rustfmt.toml.
fn format(ws: &Workspace, picked: &[&Project], changed: &[String]) -> Vec<Finding> {
    let mut out = Vec::new();
    for p in picked {
        let files: Vec<&String> = changed_in(p, changed).into_iter().filter(|f| f.ends_with(".rs") && ws.root.join(f).is_file()).collect();
        if files.is_empty() {
            continue;
        }
        let mut c = Command::new("rustfmt");
        c.current_dir(&ws.root).args(["--check", "--edition", "2024"]);
        // Until the repository has a rustfmt.toml, the settings it's formatted with (CREW.md).
        if !ws.root.join("rustfmt.toml").is_file() && !ws.root.join(".rustfmt.toml").is_file() {
            c.args(["--config", "max_width=300,use_small_heuristics=Max"]);
        }
        let o = match c.args(files.iter().map(|f| f.as_str())).output() {
            Ok(o) => o,
            Err(e) => {
                // Reported, not failed: a computer without rustfmt can still check the rest.
                out.push(Finding { fails: false, ..Finding::new("format", p, None, 0, "rustfmt", format!("couldn't run rustfmt: {e}"), "rustup component add rustfmt") });
                continue;
            }
        };
        let text = String::from_utf8_lossy(&o.stdout);
        let mut seen = BTreeSet::new();
        for l in text.lines() {
            let Some((path, line)) = rustfmt_diff(l) else { continue };
            let rel = Path::new(&path).strip_prefix(&ws.root).map(|r| r.to_string_lossy().into_owned()).unwrap_or(path);
            // rustfmt follows mod lines into files this branch didn't change: those aren't ours.
            if !files.iter().any(|f| **f == rel) || !seen.insert(rel.clone()) {
                continue;
            }
            out.push(Finding::new("format", p, Some(rel.clone()), line, "rustfmt", "not formatted".into(), &format!("rustfmt --edition 2024 {rel}")));
        }
        if !o.status.success() && seen.is_empty() && text.trim().is_empty() {
            let err = String::from_utf8_lossy(&o.stderr);
            out.push(Finding::new("format", p, None, 0, "rustfmt", format!("rustfmt couldn't read the files: {}", err.lines().next().unwrap_or("").trim()), "fix the syntax error it names"));
        }
    }
    out
}

/// The file and line of one of rustfmt --check's "Diff in /path/src/x.rs:12:" lines (older
/// rustfmt: "Diff in /path/src/x.rs at line 12:").
pub fn rustfmt_diff(line: &str) -> Option<(String, u32)> {
    let rest = line.strip_prefix("Diff in ")?.trim_end_matches(':');
    if let Some((path, n)) = rest.rsplit_once(':')
        && let Ok(n) = n.parse()
    {
        return Some((path.to_string(), n));
    }
    Some(match rest.split_once(" at line ") {
        Some((path, n)) => (path.to_string(), n.parse().unwrap_or(0)),
        None => (rest.to_string(), 0),
    })
}

/// A change to an app's src/ comes with a fragment in its changes/ (AGENTS.md), unless it's
/// skipped (--skip changelog; CI's label does the same) for a change nobody would notice.
pub fn run_changelog(ws: &Workspace, picked: &[&Project], changed: &[String]) -> Vec<Finding> {
    let mut out = Vec::new();
    for p in picked {
        if ws.mode == Mode::Workspace && !p.rel.starts_with("apps/") {
            continue;
        }
        let mine = changed_in(p, changed);
        let src = format!("{}src/", if p.rel == "." { String::new() } else { format!("{}/", p.rel) });
        let changes = format!("{}changes/", if p.rel == "." { String::new() } else { format!("{}/", p.rel) });
        let touched = mine.iter().any(|f| f.starts_with(&src));
        // A new app's first notes are its CHANGELOG.md.
        let log = format!("{}CHANGELOG.md", if p.rel == "." { String::new() } else { format!("{}/", p.rel) });
        let noted = mine.iter().any(|f| (f.starts_with(&changes) && f.ends_with(".md")) || **f == log);
        if touched && !noted {
            out.push(Finding::new(
                "changelog",
                p,
                Some(changes.trim_end_matches('/').to_string()),
                0,
                "fragment",
                format!("{}src/ changed with no fragment in {changes}", p.rel.trim_end_matches('/').to_string() + "/"),
                &format!("add {changes}SHORT-NAME.md with a bullet on what a person notices, or --skip changelog when nobody would"),
            ));
        }
    }
    out
}

/// Every language has every word: the program answers RIVET_CHECK_WORDS when it starts through
/// rivet_app::run; before that, the app's own every_word_is_translated test.
fn words(ws: &Workspace, picked: &[&Project]) -> Vec<Finding> {
    let mut out = Vec::new();
    for p in picked {
        if !p.meta.i18n {
            continue;
        }
        let main = std::fs::read_to_string(p.dir.join("src/main.rs")).unwrap_or_default();
        let layer = main.contains(".words(") && main.contains("rivet_app::");
        let (ok, text) = if layer {
            let built = Command::new("cargo").current_dir(&ws.root).args(["build", "-q", "-p", &p.package, "--bin", &p.meta.program]).status();
            if !built.is_ok_and(|s| s.success()) {
                out.push(Finding::new("words", p, None, 0, "build", "the build failed".into(), &format!("cargo build -p {}", p.package)));
                continue;
            }
            let bin = target_dir(ws).join("debug").join(&p.meta.program);
            match Command::new(bin).env(crate_layer::CHECK_WORDS, "1").output() {
                Ok(o) => (o.status.success(), String::from_utf8_lossy(&o.stdout).into_owned()),
                Err(e) => (false, format!("couldn't run {}: {e}", p.meta.program)),
            }
        } else {
            match Command::new("cargo").current_dir(&ws.root).args(["test", "-q", "-p", &p.package, "every_word_is_translated"]).output() {
                Ok(o) => {
                    let text = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
                    let problems: Vec<String> = text.lines().filter(|l| l.contains("left:") || l.trim_start().starts_with('"')).map(|l| l.trim().trim_end_matches(',').trim_matches('"').to_string()).collect();
                    (o.status.success(), if problems.is_empty() { text.lines().rev().find(|l| l.contains("error")).unwrap_or("").to_string() } else { problems.join("\n") })
                }
                Err(e) => (false, format!("couldn't run cargo: {e}")),
            }
        };
        if !ok {
            for l in text.lines().filter(|l| !l.trim().is_empty()).take(50) {
                out.push(Finding::new("words", p, Some(format!("{}/locales", p.rel)), 0, "translation", l.to_string(), "add the message to each locales/LANG file, or take it out of every one (docs/i18n.md)"));
            }
            if text.trim().is_empty() {
                out.push(Finding::new("words", p, Some(format!("{}/locales", p.rel)), 0, "translation", "the words aren't complete".into(), "docs/i18n.md"));
            }
        }
    }
    out
}

/// The name rivet_app gives the words check, kept here so rivet-build check needs no window crates.
mod crate_layer {
    pub const CHECK_WORDS: &str = "RIVET_CHECK_WORDS";
}

fn target_dir(ws: &Workspace) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or_else(|| ws.root.join("target"))
}

/// Clippy for the app's own package, warnings as errors, as CI runs it.
fn clippy(ws: &Workspace, picked: &[&Project]) -> Vec<Finding> {
    let mut out = Vec::new();
    for p in picked {
        let o = Command::new("cargo").current_dir(&ws.root).args(["clippy", "-q", "-p", &p.package, "--all-targets", "--message-format=json", "--", "-D", "warnings"]).stderr(Stdio::null()).output();
        let o = match o {
            Ok(o) => o,
            Err(e) => {
                out.push(Finding::new("clippy", p, None, 0, "clippy", format!("couldn't run cargo clippy: {e}"), "rustup component add clippy"));
                continue;
            }
        };
        let mut seen = BTreeSet::new();
        for l in String::from_utf8_lossy(&o.stdout).lines() {
            if let Some(f) = clippy_finding(l, p)
                && seen.insert((f.file.clone(), f.line, f.text.clone()))
            {
                out.push(f);
            }
        }
        if !o.status.success() && seen.is_empty() {
            out.push(Finding::new("clippy", p, None, 0, "clippy", "cargo clippy failed".into(), &format!("cargo clippy -p {} --all-targets -- -D warnings", p.package)));
        }
    }
    out
}

/// One of cargo's JSON messages as a finding, when it's a warning or an error.
pub fn clippy_finding(line: &str, p: &Project) -> Option<Finding> {
    let v: serde_json::Value = serde_json::from_str(line).ok()?;
    if v["reason"] != "compiler-message" {
        return None;
    }
    let m = &v["message"];
    let level = m["level"].as_str()?;
    if level != "warning" && level != "error" {
        return None;
    }
    let text = m["message"].as_str()?.to_string();
    if text.starts_with("aborting due to") || text.contains("warnings emitted") || text.contains("warning emitted") {
        return None;
    }
    let span = m["spans"].as_array()?.iter().find(|s| s["is_primary"] == true);
    let file = span.and_then(|s| s["file_name"].as_str()).map(str::to_string);
    let line = span.and_then(|s| s["line_start"].as_u64()).unwrap_or(0) as u32;
    let rule = m["code"]["code"].as_str().unwrap_or(level).trim_start_matches("clippy::").to_string();
    let fix = m["children"].as_array().and_then(|c| c.iter().find_map(|c| c["message"].as_str().filter(|s| s.starts_with("for further information") || s.starts_with("try") || s.starts_with("consider")))).unwrap_or("").to_string();
    Some(Finding::new("clippy", p, file, line, &rule, text, &fix))
}

/// The share of pixels that may change before a picture counts as changed (rivet_app::test
/// holds tests to the same).
const CHANGED_AT_MOST: f64 = 0.002;
const CHANNEL_SLACK: u8 = 24;

/// The app's scenes drawn again, each held to its picture in the repository; what it draws now
/// is kept in target/rivet-check/shots for a look.
fn shots(ws: &Workspace, picked: &[&Project]) -> Vec<Finding> {
    let mut out = Vec::new();
    for p in picked {
        if p.meta.kind != AppKind::Gui {
            continue;
        }
        for s in &p.meta.scene {
            // A scene drawn in every style is held to its first style's picture.
            let rel = s.out.replace("{style}", "");
            let reference = ws.root.join(&rel);
            if s.out.contains("{style}") || !reference.is_file() {
                continue;
            }
            let now = target_dir(ws).join("rivet-check/shots").join(&p.meta.id).join(Path::new(&rel).file_name().unwrap_or_default());
            if let Some(d) = now.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let mut pass = vec![p.meta.id.clone(), now.to_string_lossy().into_owned()];
            pass.extend(s.env.iter().map(|(k, v)| format!("{k}={v}")));
            if let Err(e) = forward::output(ws, "app-shot", &pass) {
                out.push(Finding::new("shots", p, Some(rel.clone()), 0, "draw", format!("couldn't draw it: {e}"), &format!("rivet-build shot {} {}", p.meta.id, rel)));
                continue;
            }
            match compare(&reference, &now) {
                Ok(None) => {}
                Ok(Some(d)) => out.push(Finding::new("shots", p, Some(rel.clone()), 0, "changed", format!("{d}; it draws as {} now", now.strip_prefix(&ws.root).unwrap_or(&now).display()), &format!("if the change is meant, draw it again: rivet-build shot {}", p.meta.id))),
                Err(e) => out.push(Finding::new("shots", p, Some(rel.clone()), 0, "draw", e, "")),
            }
        }
    }
    out
}

/// How `now` differs from `was`, or None when at most CHANGED_AT_MOST of its pixels changed.
pub fn compare(was: &Path, now: &Path) -> Result<Option<String>> {
    let read = |p: &Path| image::open(p).map(|i| i.to_rgba8()).map_err(|e| format!("couldn't read {}: {e}", p.display()));
    let (a, b) = (read(was)?, read(now)?);
    Ok(differs(a.dimensions(), a.as_raw(), b.dimensions(), b.as_raw()))
}

/// The pixel comparison of two RGBA pictures, with CHANNEL_SLACK in each channel.
pub fn differs(was_size: (u32, u32), was: &[u8], now_size: (u32, u32), now: &[u8]) -> Option<String> {
    if was_size != now_size {
        return Some(format!("it was {}x{} and is {}x{} now", was_size.0, was_size.1, now_size.0, now_size.1));
    }
    let total = (now.len() / 4).max(1);
    let changed = was.as_chunks::<4>().0.iter().zip(now.as_chunks::<4>().0).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > CHANNEL_SLACK)).count();
    ((changed as f64) > CHANGED_AT_MOST * total as f64).then(|| format!("{changed} of {total} pixels changed ({:.2}%)", 100.0 * changed as f64 / total as f64))
}
