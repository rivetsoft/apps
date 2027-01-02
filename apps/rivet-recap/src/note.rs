//! The meeting as a Rivet Notes note: summary and todos first, then what was typed, then the
//! transcript. Recap writes it once. A later edit in Notes is left alone.

use std::path::{Path, PathBuf};

use crate::meeting::Meeting;
#[cfg(test)]
use crate::transcribe::Line;
use crate::transcribe::Saved;

/// The sections a summary is asked to return.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summary {
    pub summary: String,
    pub decisions: Vec<String>,
    pub todos: Vec<String>,
    pub questions: Vec<String>,
    /// Why there is no summary, when the model wasn't asked or didn't answer.
    pub problem: String,
}

/// One note's text, in the shape Notes already reads.
pub fn render(meeting: &Meeting, notes: &str, transcript: &Saved, summary: &Summary, todo_tag: &str, attendees: &[String]) -> String {
    let when = meeting.started_local();
    let attendees = attendees.iter().map(|n| n.replace('\n', " ")).collect::<Vec<_>>().join(", ");
    let mut out = format!(
        "---\ntitle: {}\ncreated: {}\ndate: {}\nduration: {}\nattendees: [{}]\ntags: [meeting]\n---\n",
        meeting.title.replace('\n', " "),
        when.format("%Y-%m-%d %H:%M"),
        when.format("%Y-%m-%d"),
        crate::meeting::length_words(meeting.length(meeting.ended.unwrap_or(meeting.started))),
        attendees,
    );
    out.push_str("## Summary\n\n");
    if summary.summary.trim().is_empty() {
        if summary.problem.is_empty() {
            out.push_str("No summary yet.\n");
        } else {
            out.push_str(summary.problem.trim());
            out.push('\n');
        }
    } else {
        out.push_str(summary.summary.trim());
        out.push('\n');
    }
    out.push_str("\n## Decisions\n\n");
    push_list(&mut out, &summary.decisions);
    out.push_str("\n## Todos\n\n");
    if summary.todos.is_empty() {
        out.push_str("None noted.\n");
    } else {
        for t in &summary.todos {
            out.push_str(&format!("- [ ] {} #{todo_tag}\n", t.trim().trim_start_matches("- [ ]").trim()));
        }
    }
    out.push_str("\n## Open questions\n\n");
    push_list(&mut out, &summary.questions);
    out.push_str("\n## My notes\n\n");
    let notes = notes.trim();
    out.push_str(if notes.is_empty() { "Nothing typed during the call.\n" } else { notes });
    if !notes.is_empty() && !notes.ends_with('\n') {
        out.push('\n');
    }
    out.push_str("\n## Transcript\n\n");
    let lines = transcript.merged();
    if lines.is_empty() {
        out.push_str("No transcript.\n");
    } else {
        for (who, line) in lines {
            out.push_str(&format!("**{who}** {}\n{}\n\n", crate::transcribe::stamp(line.start_ms), line.text));
        }
    }
    out
}

fn push_list(out: &mut String, items: &[String]) {
    if items.is_empty() {
        out.push_str("None noted.\n");
    } else {
        for item in items {
            out.push_str(&format!("- {}\n", item.trim().trim_start_matches("- ").trim()));
        }
    }
}

/// Where the note goes: `vault/Meetings/YYYY-MM-DD Title.md`. A file already there is left alone.
pub fn write(vault: &Path, folder: &str, meeting: &Meeting, body: &str) -> Result<PathBuf, String> {
    let dir = vault.join(folder);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Couldn't make {} ({e})", dir.display()))?;
    let name = format!("{} {}.md", meeting.started_local().format("%Y-%m-%d"), slug(&meeting.title));
    let path = dir.join(name);
    if path.is_file() {
        return Ok(path);
    }
    std::fs::write(&path, body).map_err(|e| format!("Couldn't write {} ({e})", path.display()))?;
    Ok(path)
}

fn slug(title: &str) -> String {
    let s: String = title.chars().map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' { c } else { ' ' }).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.is_empty() { "Meeting".into() } else { s.chars().take(60).collect() }
}

/// Write the note after the final transcript, then delete the recording unless Keep the audio
/// is on. A note already there is left alone.
pub fn publish(dir: &Path) {
    let Some(mut meeting) = crate::meeting::Meeting::load(dir) else { return };
    if !meeting.note.is_empty() && Path::new(&meeting.note).is_file() {
        return;
    }
    let settings = crate::settings::Settings::load();
    let notes = std::fs::read_to_string(meeting.notes_path()).unwrap_or_default();
    let mut transcript = crate::transcribe::Saved::load(dir).unwrap_or_default();
    let speakers = if settings.separate_speakers { 4 } else { 0 };
    crate::people::apply(&mut transcript, &settings.your_name, speakers);
    transcript.save(dir);
    let attendees = crate::people::split_names(&meeting.people);
    let summary = if settings.summaries {
        match summarize_meeting(&settings, &transcript, &notes) {
            Ok(s) => s,
            Err(e) => Summary { problem: e, ..Summary::default() },
        }
    } else {
        Summary { problem: "Summaries are off. Turn them on in Preferences to add one.".into(), ..Summary::default() }
    };
    let body = render(&meeting, &notes, &transcript, &summary, &todo_tag(), &attendees);
    match vault_dir(&settings) {
        Ok(vault) => match write(&vault, &settings.meetings_folder, &meeting, &body) {
            Ok(path) => {
                meeting.note = path.display().to_string();
                meeting.note_problem.clear();
                if !settings.keep_audio {
                    delete_audio(dir);
                }
            }
            Err(e) => meeting.note_problem = e,
        },
        Err(e) => meeting.note_problem = e,
    }
    let _ = meeting.save();
}

fn summarize_meeting(s: &crate::settings::Settings, transcript: &crate::transcribe::Saved, notes: &str) -> Result<Summary, String> {
    let key = rivet_xdg::keyring::lookup(&[("service", "rivet-recap"), ("kind", "summary")]).unwrap_or_default();
    let parts = chunks(transcript);
    if parts.is_empty() && notes.trim().is_empty() {
        return Ok(Summary { problem: "No transcript to summarize.".into(), ..Summary::default() });
    }
    if parts.len() <= 1 {
        return summarize(&s.summary_base, &key, &s.summary_model, parts.first().map(String::as_str).unwrap_or(""), notes);
    }
    let mut got = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        got.push(summarize(&s.summary_base, &key, &s.summary_model, part, if i == 0 { notes } else { "" })?);
    }
    let joined = got.iter().enumerate().map(|(i, s)| format!("Part {}:\n{}\n", i + 1, s.summary)).collect::<Vec<_>>().join("\n");
    summarize(&s.summary_base, &key, &s.summary_model, &joined, "These are summaries of parts of one meeting. Combine them into the four sections.").or_else(|_| Ok(merge_parts(&got)))
}

/// Fifteen-minute stretches, so a small local model is not handed the whole hour at once.
pub fn chunks(transcript: &crate::transcribe::Saved) -> Vec<String> {
    const SPAN: u64 = 15 * 60 * 1000;
    let lines = transcript.merged();
    if lines.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut from = lines[0].1.start_ms;
    for (who, line) in &lines {
        if line.start_ms >= from + SPAN && !buf.is_empty() {
            out.push(std::mem::take(&mut buf));
            from = line.start_ms;
        }
        buf.push_str(&format!("{who}: {}\n", line.text));
    }
    if !buf.is_empty() {
        out.push(buf);
    }
    out
}

fn merge_parts(parts: &[Summary]) -> Summary {
    Summary {
        summary: parts.iter().map(|p| p.summary.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n"),
        decisions: parts.iter().flat_map(|p| p.decisions.clone()).collect(),
        todos: parts.iter().flat_map(|p| p.todos.clone()).collect(),
        questions: parts.iter().flat_map(|p| p.questions.clone()).collect(),
        problem: String::new(),
    }
}

/// Why a note wasn't written when the trouble is the vault, so the meeting's page can offer to
/// choose one.
pub const VAULT_GONE: &str = "The vault chosen for notes isn't a folder any more. Choose another.";
pub const NO_VAULT: &str = "Choose the Rivet Notes vault meeting notes go into.";

fn vault_dir(s: &crate::settings::Settings) -> Result<PathBuf, String> {
    if !s.vault.is_empty() {
        let p = PathBuf::from(&s.vault);
        if p.is_dir() {
            return Ok(p);
        }
        return Err(VAULT_GONE.into());
    }
    vaults().into_iter().next().ok_or_else(|| NO_VAULT.into())
}

/// The vaults Rivet Notes knows, the one it has open first, as `rivet-notes vaults` lists them.
/// Empty when Notes isn't installed or knows none.
pub fn vaults() -> Vec<PathBuf> {
    vaults_json().and_then(|v| v["vaults"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).map(PathBuf::from).filter(|p| p.is_dir()).collect())).unwrap_or_default()
}

/// Rivet Notes, when it's installed.
pub fn notes_program() -> Option<PathBuf> {
    rivet_xdg::launch::rivet_program("rivet-notes")
}

/// The vault a note is in and its path from the top of the vault: the deepest of `vaults` that
/// holds it, else the folder above `folder` (where Recap writes notes).
pub fn place_in_vault(note: &Path, vaults: &[PathBuf], folder: &str) -> Option<(PathBuf, PathBuf)> {
    let held = vaults.iter().filter(|v| note.starts_with(v)).max_by_key(|v| v.components().count());
    let vault = match held {
        Some(v) => v.clone(),
        None => {
            let parent = note.parent()?;
            let depth = Path::new(folder.trim_matches('/')).components().count();
            parent.ancestors().nth(depth)?.to_path_buf()
        }
    };
    let rel = note.strip_prefix(&vault).ok()?.to_path_buf();
    Some((vault, rel))
}

/// Open a meeting's note in Rivet Notes.
pub fn open_in_notes(note: &Path, settings: &crate::settings::Settings) -> Result<(), String> {
    let program = notes_program().ok_or("Rivet Notes isn't installed.")?;
    let mut known = vaults();
    if !settings.vault.is_empty() {
        known.push(PathBuf::from(&settings.vault));
    }
    let (vault, rel) = place_in_vault(note, &known, &settings.meetings_folder).ok_or("Couldn't find the note's vault.")?;
    rivet_xdg::launch::spawn(&program, &[vault.to_string_lossy().into_owned(), "--note".into(), rel.to_string_lossy().into_owned()])
}

fn todo_tag() -> String {
    vaults_json().and_then(|v| v["todo_tag"].as_str().map(|t| t.to_string())).filter(|t| !t.is_empty()).unwrap_or_else(|| "task".into())
}

fn vaults_json() -> Option<serde_json::Value> {
    let out = std::process::Command::new(notes_program()?).args(["vaults", "--json"]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    serde_json::from_slice(&out.stdout).ok()
}

fn delete_audio(dir: &Path) {
    let Ok(read) = std::fs::read_dir(dir) else { return };
    for e in read.flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "wav") {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// Ask an OpenAI-compatible chat server for the four sections. `base` is like
/// `http://127.0.0.1:11434/v1`. The key, if any, goes to curl on its input, never on a command line.
pub fn summarize(base: &str, key: &str, model: &str, transcript: &str, notes: &str) -> Result<Summary, String> {
    let base = base.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err("Set a summary server in Preferences, or leave summaries off.".into());
    }
    if model.trim().is_empty() {
        return Err("Set the summary model in Preferences.".into());
    }
    let prompt = format!(
        "Turn this meeting into four Markdown sections and nothing else.\n## Summary\nTwo or three short paragraphs.\n## Decisions\n- one line each\n## Todos\n- Owner: what they will do\n## Open questions\n- one line each\n\nNotes typed during the call:\n{notes}\n\nTranscript:\n{transcript}"
    );
    let body = serde_json::json!({
        "model": model.trim(),
        "messages": [{"role": "user", "content": prompt}],
        "temperature": 0.2,
    });
    let url = format!("{base}/chat/completions");
    let tmp = std::env::temp_dir().join(format!("rivet-recap-summary-{}.json", std::process::id()));
    std::fs::write(&tmp, body.to_string()).map_err(|e| e.to_string())?;
    let mut cfg = format!("url = {}\nheader = \"Content-Type: application/json\"\n", quoted(&url));
    if !key.is_empty() {
        cfg.push_str(&format!("header = {}\n", quoted(&format!("Authorization: Bearer {key}"))));
    }
    cfg.push_str(&format!("data-binary = {}\nsilent\nshow-error\nwrite-out = \"\\n%{{http_code}}\"\n", quoted(&format!("@{}", tmp.display()))));
    let mut child = std::process::Command::new("curl").args(["-K", "-"]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().map_err(|_| "A summary needs curl, which isn't installed.".to_string())?;
    {
        use std::io::Write;
        child.stdin.take().ok_or("no stdin")?.write_all(cfg.as_bytes()).map_err(|e| e.to_string())?;
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&tmp);
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().trim_start_matches("curl: ").to_string());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, status) = text.rsplit_once('\n').unwrap_or((text.as_ref(), ""));
    let code: u16 = status.trim().parse().unwrap_or(0);
    let v: serde_json::Value = serde_json::from_str(body).map_err(|_| "The summary server didn't answer with JSON.".to_string())?;
    if let Some(err) = v["error"]["message"].as_str() {
        return Err(err.to_string());
    }
    if !(200..300).contains(&code) {
        return Err("The summary server didn't answer.".into());
    }
    let content = v["choices"][0]["message"]["content"].as_str().unwrap_or("").to_string();
    Ok(parse_sections(&content))
}

/// A value for curl's config: in double quotes, with what needs it escaped. A line break is
/// written as `\n`, so the value stays one option; other control characters are left out.
fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Read the four headings back out of a model's reply.
pub fn parse_sections(text: &str) -> Summary {
    let mut summary = Summary::default();
    let mut current = "";
    let mut buf = String::new();
    let flush = |current: &str, buf: &str, summary: &mut Summary| {
        let body = buf.trim();
        match current {
            "summary" => summary.summary = body.to_string(),
            "decisions" => summary.decisions = items(body),
            "todos" => summary.todos = items(body),
            "questions" => summary.questions = items(body),
            _ => {}
        }
    };
    for line in text.lines() {
        let head = line.trim().trim_start_matches('#').trim().to_lowercase();
        let next = if head.starts_with("summary") {
            "summary"
        } else if head.starts_with("decision") {
            "decisions"
        } else if head.starts_with("todo") {
            "todos"
        } else if head.starts_with("open question") {
            "questions"
        } else {
            ""
        };
        if !next.is_empty() && line.trim().starts_with('#') {
            flush(current, &buf, &mut summary);
            current = next;
            buf.clear();
        } else {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    flush(current, &buf, &mut summary);
    summary
}

fn items(body: &str) -> Vec<String> {
    body.lines().map(|l| l.trim().trim_start_matches('-').trim().trim_start_matches("[ ]").trim().trim_start_matches("[x]").trim()).filter(|l| !l.is_empty() && !l.eq_ignore_ascii_case("none") && !l.eq_ignore_ascii_case("none noted.")).map(|l| l.to_string()).collect()
}

/// A clock line for tests.
#[cfg(test)]
pub fn sample_line(start: u64, text: &str) -> Line {
    Line { start_ms: start, end_ms: start + 1000, text: text.into(), speaker: String::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meeting::{Meeting, State};
    use crate::transcribe::Saved;
    use chrono::{Local, TimeZone};

    #[test]
    fn a_curl_value_stays_one_option() {
        let v = quoted("gpt\nsilent\r\"q\" \\ \u{7}");
        assert_eq!(v, "\"gpt\\nsilent\\r\\\"q\\\" \\\\ \"");
        assert!(!v.chars().any(char::is_control));
    }

    #[test]
    fn a_note_is_found_in_its_vault() {
        let p = PathBuf::from;
        let note = p("/home/you/Notes/Work/Meetings/2026-12-07 Weekly sync.md");
        assert_eq!(place_in_vault(&note, &[p("/home/you/Notes"), p("/home/you/Notes/Work")], "Meetings"), Some((p("/home/you/Notes/Work"), p("Meetings/2026-12-07 Weekly sync.md"))));
        assert_eq!(place_in_vault(&note, &[p("/home/you/Other")], "Meetings"), Some((p("/home/you/Notes/Work"), p("Meetings/2026-12-07 Weekly sync.md"))));
        assert_eq!(place_in_vault(&note, &[], "Work/Meetings/"), Some((p("/home/you/Notes"), p("Work/Meetings/2026-12-07 Weekly sync.md"))));
    }

    #[test]
    fn the_note_leads_with_the_summary_and_a_todo_tag() {
        let started = Local.with_ymd_and_hms(2026, 12, 7, 14, 0, 0).unwrap().timestamp();
        let meeting = Meeting { dir: PathBuf::from("/m"), title: "Weekly sync".into(), started, ended: Some(started + 42 * 60), state: State::Recorded, note: String::new(), note_problem: String::new(), people: String::new() };
        let mut transcript = Saved::default();
        transcript.others = vec![sample_line(72_000, "Let's start with the beta.")];
        transcript.you = vec![sample_line(80_000, "Friday works.")];
        let summary = Summary { summary: "The beta ships Friday.".into(), decisions: vec!["Ship Friday.".into()], todos: vec!["Sam: send the pricing draft".into()], questions: vec!["Who owns the migration?".into()], problem: String::new() };
        let text = render(&meeting, "legal needs pricing", &transcript, &summary, "task", &["Jo Park".into(), "Sam Ortiz".into()]);
        assert!(text.contains("title: Weekly sync"));
        assert!(text.find("## Summary").unwrap() < text.find("## Transcript").unwrap());
        assert!(text.contains("- [ ] Sam: send the pricing draft #task"));
        assert!(text.contains("**Others**"));
        assert!(text.contains("legal needs pricing"));
    }

    #[test]
    fn a_model_reply_splits_into_sections() {
        let s = parse_sections("## Summary\nTwo lines.\n\n## Decisions\n- Ship Friday\n## Todos\n- [ ] Sam: send it\n## Open questions\n- Who owns it?\n");
        assert_eq!(s.summary, "Two lines.");
        assert_eq!(s.decisions, vec!["Ship Friday".to_string()]);
        assert_eq!(s.todos, vec!["Sam: send it".to_string()]);
        assert_eq!(s.questions, vec!["Who owns it?".to_string()]);
    }

    #[test]
    fn a_long_transcript_is_split_and_a_note_already_there_is_left_alone() {
        let mut transcript = Saved::default();
        transcript.others = vec![sample_line(0, "First."), sample_line(16 * 60 * 1000, "Second.")];
        let parts = chunks(&transcript);
        assert_eq!(parts.len(), 2);
        assert!(parts[0].contains("First."));
        assert!(parts[1].contains("Second."));
        let dir = std::env::temp_dir().join(format!("rivet-recap-note-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let started = Local.with_ymd_and_hms(2026, 12, 7, 14, 0, 0).unwrap().timestamp();
        let meeting = Meeting { dir: PathBuf::from("/m"), title: "Weekly sync".into(), started, ended: Some(started + 60), state: State::Recorded, note: String::new(), note_problem: String::new(), people: String::new() };
        let path = write(&dir, "Meetings", &meeting, "first").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "first");
        write(&dir, "Meetings", &meeting, "second").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "first");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
