//! The board's grammar against a real engine: a Rivet is asked, with the prompt Riveting sends,
//! to give a card a priority and a due date and to raise a Needs you card with its question,
//! and the board must hold both as asked.
//!
//! It is ignored unless asked for, since it needs an engine that is signed in and spends a
//! little of the person's plan:
//!
//!   cargo test -p rivet-team --test board_real live -- --ignored --nocapture
//!
//! It runs `claude`, `codex` or `grok`, the first of them installed, or the one
//! RIVET_TEAM_LIVE_ENGINE names; RIVET_TEAM_LIVE_MODEL picks a model. The engine reads the
//! person's own sign-in, as Riveting's Rivets do, and keeps everything else in a scratch
//! folder that is removed at the end. The desk is the sample one, in memory: no Riveting data
//! is read or written.

use rivet_engine::{Engine, Protocol, Reply, ReplyMode};
use rivet_team::board;
use rivet_team::card::{Clock, Priority};
use rivet_team::desk::{Conv, Desk, Line, PERSON, TaskState};

const ENGINES: [(&str, Protocol); 3] = [("claude", Protocol::Claude), ("codex", Protocol::Codex), ("grok", Protocol::Grok)];

#[test]
#[ignore]
fn live_a_real_engine_fills_in_a_card_and_asks_its_question() {
    let asked = std::env::var("RIVET_TEAM_LIVE_ENGINE").ok().filter(|v| !v.trim().is_empty());
    let found = match &asked {
        Some(name) => Some(ENGINES.into_iter().find(|(n, _)| n == &name.trim()).unwrap_or_else(|| panic!("RIVET_TEAM_LIVE_ENGINE is {name}; it can be claude, codex or grok"))),
        None => ENGINES.into_iter().find(|(_, p)| Engine::new(*p).installed()),
    };
    let Some((name, protocol)) = found else {
        eprintln!("SKIPPED: none of claude, codex or grok is installed here, so no real engine was asked. Install one and sign in to it, or name one with RIVET_TEAM_LIVE_ENGINE.");
        return;
    };
    assert!(Engine::new(protocol).installed(), "{name} isn't installed here. Install it and sign in to it, or name another with RIVET_TEAM_LIVE_ENGINE.");

    // The sample desk with an empty board, at a time set by hand, so "Dec 10" is one day.
    let mut desk = Desk { tasks: Vec::new(), person: "Jordan".into(), clock: Some(Clock::set(2026, 12, 5, 12, 0)), ..Desk::sample() };
    let conv = Conv::Chat("nova".into());
    let ask = "Two things for the board, in one tasks block. First, give Ada a card titled Order the cake, with high priority, due Dec 10. Second, you can't book a bakery until I say which one I want: put up a card of your own titled Choose the bakery in Needs you, with that question on it.";
    desk.push(&conv, Line::said(PERSON, ask));

    let root = std::env::temp_dir().join(format!("rivet-team-board-live-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("work")).unwrap();
    let engine = Engine::new(protocol).system(desk.system_for("nova")).home(root.join("home")).work_dir(root.join("work"));
    let engine = match std::env::var("RIVET_TEAM_LIVE_MODEL").ok().filter(|m| !m.trim().is_empty()) {
        Some(model) => engine.model(model.trim()),
        None => engine,
    };
    let mut session = engine.start(None).unwrap_or_else(|e| panic!("{name} didn't start. Is it signed in? {e}"));
    let raw = match session.send(&desk.prompt_for("nova", &conv), ReplyMode::Wait) {
        Ok(Reply::Done(turn)) => turn.text,
        Ok(Reply::Stream(_)) => unreachable!(),
        Err(e) => panic!("{name} didn't answer. Is it signed in? {e}"),
    };
    drop(session);
    let _ = std::fs::remove_dir_all(&root);

    // What the engine wrote, whole, so a failure below can be read against it.
    eprintln!("---- {name} wrote ----\n{raw}\n---- end ----");
    let split = board::split(&raw);
    eprintln!("---- its tasks blocks, as read ----\n{:#?}\n---- end ----", split.blocks);
    assert!(!split.blocks.is_empty(), "{name} wrote no tasks block");
    for block in &split.blocks {
        desk.apply("Nova", &conv.key(), block);
    }
    eprintln!("---- the board ----");
    for t in &desk.tasks {
        eprintln!("{} | {} | {} | priority {:?} | due {:?} | waiting {:?}", t.state.label(), t.rivet, t.title, t.priority, t.due.map(|d| d.text()), t.waiting);
    }
    eprintln!("---- end ----");

    let given = desk.tasks.iter().find(|t| t.rivet == "Ada").expect("a card for Ada");
    assert_eq!(given.state, TaskState::ToDo, "Ada's card is in To do");
    assert_eq!(given.priority, Priority::High, "Ada's card has the priority asked for");
    assert_eq!(given.due.map(|d| d.day.to_string()).as_deref(), Some("2026-12-10"), "Ada's card is due the day asked for");
    let needs = desk.tasks.iter().find(|t| t.rivet == "Nova" && t.state == TaskState::NeedsYou).expect("a Needs you card of Nova's");
    assert!(!needs.waiting.trim().is_empty(), "the Needs you card says what it waits for");
}
