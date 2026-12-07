//! "Remind me in 10 minutes" against a real engine: a Rivet sent the prompt Riveting sends, with
//! the person's time on it, must answer with a routine block Riveting sets as a reminder ten
//! minutes on, and must not ask what time it is.
//!
//! It is ignored unless asked for, since it needs an engine that is signed in and spends a
//! little of the person's plan:
//!
//!   cargo test -p rivet-team --test reminder_real live -- --ignored --nocapture
//!
//! It runs `claude`, `codex` or `grok`, the first of them installed, or the one
//! RIVET_TEAM_LIVE_ENGINE names; RIVET_TEAM_LIVE_MODEL picks a model. The engine reads the
//! person's own sign-in and keeps everything else in a scratch folder that is removed at the
//! end. The desk is the sample one, in memory, with its clock set by hand to 8:02 PM on
//! Sunday, December 6, 2026 in Detroit: no Riveting data is read or written.

use rivet_engine::{Engine, Protocol, Reply, ReplyMode};
use rivet_team::board;
use rivet_team::card::Clock;
use rivet_team::desk::{Conv, Desk, Line, PERSON};
use rivet_team::routines::{self, Book, Schedule, Taken};

const ENGINES: [(&str, Protocol); 3] = [("claude", Protocol::Claude), ("codex", Protocol::Codex), ("grok", Protocol::Grok)];

#[test]
#[ignore]
fn live_a_real_engine_sets_a_reminder_ten_minutes_on_without_asking_the_time() {
    let asked = std::env::var("RIVET_TEAM_LIVE_ENGINE").ok().filter(|v| !v.trim().is_empty());
    let found = match &asked {
        Some(name) => Some(ENGINES.into_iter().find(|(n, _)| n == &name.trim()).unwrap_or_else(|| panic!("RIVET_TEAM_LIVE_ENGINE is {name}; it can be claude, codex or grok"))),
        None => ENGINES.into_iter().find(|(_, p)| Engine::new(*p).installed()),
    };
    let Some((name, protocol)) = found else {
        eprintln!("SKIPPED: none of claude, codex or grok is installed here, so no real engine was asked. Install one and sign in to it, or name one with RIVET_TEAM_LIVE_ENGINE.");
        return;
    };

    let zone = "America/Detroit";
    let eight = routines::resolve(routines::zone(zone), chrono::NaiveDate::from_ymd_opt(2026, 12, 6).unwrap().and_hms_opt(20, 2, 0).unwrap()).unwrap();
    let mut desk = Desk { tasks: Vec::new(), person: "Jordan".into(), clock: Some(Clock::in_zone(eight as u64, zone)), zone: Some(zone.into()), twelve: Some(true), ..Desk::sample() };
    let conv = Conv::Chat("nova".into());
    desk.push(&conv, Line::said(PERSON, "Remind me in 10 minutes to check my mail"));

    let root = std::env::temp_dir().join(format!("rivet-team-reminder-live-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("work")).unwrap();
    let engine = Engine::new(protocol).system(desk.system_for("nova")).home(root.join("home")).work_dir(root.join("work"));
    let engine = match std::env::var("RIVET_TEAM_LIVE_MODEL").ok().filter(|m| !m.trim().is_empty()) {
        Some(model) => engine.model(model.trim()),
        None => engine,
    };
    let mut session = engine.start(None).unwrap_or_else(|e| panic!("{name} didn't start. Is it signed in? {e}"));
    // What the team sends: the time line, then the conversation.
    let text = format!("{}{}", desk.time_line(), desk.prompt_for("nova", &conv));
    let raw = match session.send(&text, ReplyMode::Wait) {
        Ok(Reply::Done(turn)) => turn.text,
        Ok(Reply::Stream(_)) => unreachable!(),
        Err(e) => panic!("{name} didn't answer. Is it signed in? {e}"),
    };
    drop(session);
    let _ = std::fs::remove_dir_all(&root);

    eprintln!("---- {name} wrote ----\n{raw}\n---- end ----");
    let split = board::split(&raw);
    let lower = split.text.to_lowercase();
    assert!(!lower.contains("what time") && !lower.contains("can't see a clock"), "{name} asked the time");
    let [a] = split.routines.as_slice() else { panic!("{name} wrote {} routine blocks, not one", split.routines.len()) };
    let a = routines::Ask { own_chat: true, ..a.clone() };
    let mut book = Book::default();
    let Taken::Set(id, _) = routines::take(&mut book, &mut desk, "nova", &conv, &a) else { panic!("\"{}\" wasn't set as a reminder", a.when) };
    let at = chrono::NaiveDate::from_ymd_opt(2026, 12, 6).unwrap().and_hms_opt(20, 12, 0).unwrap();
    assert_eq!(book.get(&id).map(|r| r.schedule), Some(Schedule::Once(at)), "set for 8:12 PM that day, from \"{}\"", a.when);
}
