//! What a plugin's program sends, and what it's sent, is held to a size.

use super::*;

fn input() -> (Input, Receiver<String>) {
    let (lines, queued) = channel();
    (Input { lines, unread: Arc::default() }, queued)
}

#[test]
fn a_line_too_long_is_read_past_not_kept() {
    let mut r = BufReader::with_capacity(8, &b"0123456789abcdef\nnext\n"[..]);
    assert!(skip_line(&mut r));
    let mut rest = String::new();
    r.read_line(&mut rest).unwrap();
    assert_eq!(rest, "next\n");
    assert!(!skip_line(&mut BufReader::new(&b"no end"[..])));
}

#[test]
fn what_a_plugin_sends_waits_only_up_to_a_size() {
    let waiting: Waiting = Arc::new(Mutex::new(Some(HashMap::new())));
    let notes = Mutex::new(Notes::default());
    let (input, queued) = input();
    let mut said = String::new();
    for i in 0..MAX_NOTES + 10 {
        said.push_str(&json!({"jsonrpc": "2.0", "method": "window/message", "params": {"text": i.to_string()}}).to_string());
        said.push('\n');
    }
    said.push_str(&json!({"jsonrpc": "2.0", "id": "r1", "method": "document/read"}).to_string());
    said.push('\n');
    read(said.as_bytes(), &waiting, &notes, &input, None);
    let mut n = notes.lock().unwrap();
    assert_eq!(n.waiting.len(), MAX_NOTES);
    assert_eq!(n.waiting[0].params["text"], "0");
    // The request that found no room was answered, so the plugin isn't left waiting.
    let answer: Value = serde_json::from_str(&queued.try_recv().unwrap()).unwrap();
    assert_eq!(answer["id"], "r1");
    assert!(answer["error"]["message"].is_string());
    assert!(waiting.lock().unwrap().is_none(), "the calls waiting fail once the output ends");
    // One message is kept however long it is; a second waits for room.
    *n = Notes::default();
    let big = Message { method: "m".into(), params: Value::Null, id: None };
    assert!(n.keep(big.clone(), MAX_NOTE_BYTES + 1));
    assert!(!n.keep(big, 1));
}

#[test]
fn a_long_error_is_cut() {
    let (tx, rx) = channel();
    let waiting: Waiting = Arc::new(Mutex::new(Some(HashMap::from([(0, tx)]))));
    let said = json!({"jsonrpc": "2.0", "id": 0, "error": {"code": 1, "message": "x".repeat(5000)}}).to_string();
    read(said.as_bytes(), &waiting, &Mutex::new(Notes::default()), &input().0, None);
    assert_eq!(rx.try_recv().unwrap().unwrap_err().chars().count(), MAX_ERROR);
}

#[test]
fn a_program_that_isnt_reading_is_given_no_more() {
    let (input, _queued) = input();
    let half = "x".repeat(MAX_INPUT_BYTES / 2);
    assert!(matches!(input.send(half.clone()), Sent::Yes));
    assert!(matches!(input.send(half), Sent::Yes));
    assert!(matches!(input.send("y".into()), Sent::Full));
    input.unread.fetch_sub(MAX_INPUT_BYTES, Ordering::Relaxed);
    assert!(matches!(input.send("y".into()), Sent::Yes));
}
