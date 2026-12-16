//! Signing in through greetd: its protocol over $GREETD_SOCK, JSON messages each after its
//! length (four bytes, in this computer's byte order).

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;

use serde_json::json;

fn send(sock: &mut UnixStream, msg: &serde_json::Value) -> Result<serde_json::Value, String> {
    let body = msg.to_string();
    sock.write_all(&(body.len() as u32).to_ne_bytes()).and_then(|_| sock.write_all(body.as_bytes())).map_err(|_| "Couldn't sign in. The login service stopped answering. Try again.")?;
    let mut len = [0u8; 4];
    sock.read_exact(&mut len).map_err(|_| "Couldn't sign in. The login service stopped answering. Try again.")?;
    let mut buf = vec![0u8; u32::from_ne_bytes(len) as usize];
    sock.read_exact(&mut buf).map_err(|_| "Couldn't sign in. The login service stopped answering. Try again.")?;
    serde_json::from_slice(&buf).map_err(|_| "Couldn't sign in. The login service sent something unexpected. Try again.".to_string())
}

/// Sign in as `login` with `password`, then have greetd start `session`. On success greetd
/// starts it when the greeter leaves; on failure the attempt is cancelled, ready for another.
pub fn sign_in(login: &str, password: &str, session: &[String]) -> Result<(), String> {
    let path = std::env::var("GREETD_SOCK").map_err(|_| "This isn't running as the login screen, so it can't sign anyone in.".to_string())?;
    sign_in_at(Path::new(&path), login, password, session)?;
    crate::handoff::remember(login, session);
    Ok(())
}

fn sign_in_at(path: &Path, login: &str, password: &str, session: &[String]) -> Result<(), String> {
    let mut sock = UnixStream::connect(path).map_err(|_| "Couldn't reach the login service. Try again.")?;
    let mut reply = send(&mut sock, &json!({ "type": "create_session", "username": login }))?;
    let mut answered = false;
    // What the system said along the way, such as an account locked after too many wrong
    // passwords ("The account is locked due to 3 failed logins." "(10 minutes left to unlock)"),
    // shown in place of "Wrong password" when it refuses. greetd passes PAM's errors on as
    // information too.
    let mut said: Vec<String> = Vec::new();
    loop {
        match reply["type"].as_str() {
            Some("success") => break,
            Some("auth_message") => {
                // The password once; information and errors are acknowledged with no answer.
                let text = reply["auth_message"].as_str().unwrap_or_default().trim();
                if matches!(reply["auth_message_type"].as_str(), Some("info" | "error")) && !text.is_empty() {
                    said.push(text.to_string());
                }
                let secret = matches!(reply["auth_message_type"].as_str(), Some("secret" | "visible"));
                let response = if secret && !answered {
                    answered = true;
                    json!(password)
                } else if secret {
                    // A second question (a code, say) this screen can't ask.
                    let _ = send(&mut sock, &json!({ "type": "cancel_session" }));
                    return Err("This account asks for more than a password".into());
                } else {
                    serde_json::Value::Null
                };
                reply = send(&mut sock, &json!({ "type": "post_auth_message_response", "response": response }))?;
            }
            _ => {
                let _ = send(&mut sock, &json!({ "type": "cancel_session" }));
                return Err(if reply["error_type"].as_str() == Some("auth_error") { if said.is_empty() { "Wrong password".into() } else { said.join(" ") } } else { reply["description"].as_str().unwrap_or("Sign-in was refused. Try again.").to_string() });
            }
        }
    }
    if session.is_empty() {
        let _ = send(&mut sock, &json!({ "type": "cancel_session" }));
        return Err("No session to start: install a Wayland desktop".into());
    }
    let (cmd, env) = crate::handoff::launch(session);
    let reply = send(&mut sock, &json!({ "type": "start_session", "cmd": cmd, "env": env }))?;
    if reply["type"].as_str() == Some("success") { Ok(()) } else { Err(reply["description"].as_str().unwrap_or("Couldn't start the session. Try again.").to_string()) }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    /// A greetd that wants `password` (and, with `code`, a one-time code after it), and
    /// answers each message as greetd would. Gives back the kinds of message it was sent.
    pub fn fake_greetd(path: &Path, password: &'static str, code: bool) -> std::thread::JoinHandle<Vec<String>> {
        fake(path, Some(password), code)
    }

    /// A greetd for an account that asks for nothing (no password, as PAM's nullok allows):
    /// it lets them in as soon as the session is created.
    pub fn fake_greetd_open(path: &Path) -> std::thread::JoinHandle<Vec<String>> {
        fake(path, None, false)
    }

    /// A greetd for an account pam_faillock has locked: it says so (as information, as greetd
    /// passes it on), asks for the password anyway, and refuses even the right one.
    fn fake_greetd_locked(path: &Path) -> std::thread::JoinHandle<Vec<String>> {
        let listener = UnixListener::bind(path).unwrap();
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut seen = Vec::new();
            let replies = [
                json!({ "type": "auth_message", "auth_message_type": "info", "auth_message": "The account is locked due to 3 failed logins." }),
                json!({ "type": "auth_message", "auth_message_type": "info", "auth_message": "(10 minutes left to unlock)" }),
                json!({ "type": "auth_message", "auth_message_type": "secret", "auth_message": "Password:" }),
                json!({ "type": "error", "error_type": "auth_error", "description": "pam_authenticate: AUTH_ERR" }),
            ];
            let mut replies = replies.into_iter();
            loop {
                let mut len = [0u8; 4];
                if s.read_exact(&mut len).is_err() {
                    return seen;
                }
                let mut buf = vec![0u8; u32::from_ne_bytes(len) as usize];
                s.read_exact(&mut buf).unwrap();
                let m: serde_json::Value = serde_json::from_slice(&buf).unwrap();
                seen.push(m["type"].as_str().unwrap().to_string());
                let body = replies.next().unwrap_or(json!({ "type": "success" })).to_string();
                s.write_all(&(body.len() as u32).to_ne_bytes()).unwrap();
                s.write_all(body.as_bytes()).unwrap();
            }
        })
    }

    fn fake(path: &Path, password: Option<&'static str>, code: bool) -> std::thread::JoinHandle<Vec<String>> {
        let listener = UnixListener::bind(path).unwrap();
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut seen = Vec::new();
            let mut asked = 0;
            loop {
                let mut len = [0u8; 4];
                if s.read_exact(&mut len).is_err() {
                    return seen;
                }
                let mut buf = vec![0u8; u32::from_ne_bytes(len) as usize];
                s.read_exact(&mut buf).unwrap();
                let m: serde_json::Value = serde_json::from_slice(&buf).unwrap();
                let kind = m["type"].as_str().unwrap().to_string();
                let reply = match kind.as_str() {
                    "create_session" if password.is_none() => json!({ "type": "success" }),
                    "create_session" => json!({ "type": "auth_message", "auth_message_type": "info", "auth_message": "" }),
                    "post_auth_message_response" if asked == 0 => {
                        asked += 1;
                        json!({ "type": "auth_message", "auth_message_type": "secret", "auth_message": "Password:" })
                    }
                    "post_auth_message_response" if m["response"] != password.unwrap_or_default() && asked == 1 => json!({ "type": "error", "error_type": "auth_error", "description": "pam" }),
                    "post_auth_message_response" if code && asked == 1 => {
                        asked += 1;
                        json!({ "type": "auth_message", "auth_message_type": "secret", "auth_message": "Code:" })
                    }
                    "start_session" if m["cmd"].as_array().is_none_or(|c| c.is_empty()) => json!({ "type": "error", "error_type": "error", "description": "no command" }),
                    _ => json!({ "type": "success" }),
                };
                seen.push(kind);
                let body = reply.to_string();
                s.write_all(&(body.len() as u32).to_ne_bytes()).unwrap();
                s.write_all(body.as_bytes()).unwrap();
            }
        })
    }

    fn sock(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("rivet-greetd-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        (dir.join("sock"), dir)
    }

    #[test]
    fn signs_in_and_starts_the_session() {
        let (sock, dir) = sock("ok");
        let server = fake_greetd(&sock, "right", false);
        assert_eq!(sign_in_at(&sock, "sam", "right", &["niri-session".into()]), Ok(()));
        assert_eq!(server.join().unwrap(), ["create_session", "post_auth_message_response", "post_auth_message_response", "start_session"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_password_is_answered_as_empty() {
        let (sock, dir) = sock("empty");
        let server = fake_greetd(&sock, "", false);
        assert_eq!(sign_in_at(&sock, "liveuser", "", &["softcore".into()]), Ok(()));
        assert_eq!(server.join().unwrap(), ["create_session", "post_auth_message_response", "post_auth_message_response", "start_session"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_password_for_an_account_with_one_is_wrong() {
        let (sock, dir) = sock("empty-bad");
        let server = fake_greetd(&sock, "right", false);
        assert_eq!(sign_in_at(&sock, "sam", "", &["niri-session".into()]), Err("Wrong password".into()));
        assert_eq!(server.join().unwrap().last().map(String::as_str), Some("cancel_session"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_account_with_no_question_starts_at_once() {
        for typed in ["", "anything"] {
            let (sock, dir) = sock("open");
            let server = fake_greetd_open(&sock);
            assert_eq!(sign_in_at(&sock, "liveuser", typed, &["softcore".into()]), Ok(()));
            assert_eq!(server.join().unwrap(), ["create_session", "start_session"]);
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn a_wrong_password_cancels() {
        let (sock, dir) = sock("bad");
        let server = fake_greetd(&sock, "right", false);
        assert_eq!(sign_in_at(&sock, "sam", "wrong", &["niri-session".into()]), Err("Wrong password".into()));
        assert_eq!(server.join().unwrap(), ["create_session", "post_auth_message_response", "post_auth_message_response", "cancel_session"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_locked_account_says_so_instead_of_wrong_password() {
        let (sock, dir) = sock("locked");
        let server = fake_greetd_locked(&sock);
        assert_eq!(sign_in_at(&sock, "sam", "right", &["niri-session".into()]), Err("The account is locked due to 3 failed logins. (10 minutes left to unlock)".into()));
        assert_eq!(server.join().unwrap().last().map(String::as_str), Some("cancel_session"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_second_question_cancels() {
        let (sock, dir) = sock("code");
        let server = fake_greetd(&sock, "right", true);
        assert_eq!(sign_in_at(&sock, "sam", "right", &["niri-session".into()]), Err("This account asks for more than a password".into()));
        assert_eq!(server.join().unwrap().last().map(String::as_str), Some("cancel_session"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn no_session_cancels() {
        let (sock, dir) = sock("none");
        let server = fake_greetd(&sock, "right", false);
        assert_eq!(sign_in_at(&sock, "sam", "right", &[]), Err("No session to start: install a Wayland desktop".into()));
        assert_eq!(server.join().unwrap().last().map(String::as_str), Some("cancel_session"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
