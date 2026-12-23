//! Sending mail over SMTP (RFC 5321): TLS from the start or STARTTLS, signing in with a password
//! (PLAIN or LOGIN) or a token (XOAUTH2), then the message to each person.

use rivet_accounts::{Error, ErrorKind};

use crate::account::{Credential, Security, Server};
use crate::codec;
use crate::net::Conn;

struct Smtp {
    conn: Conn,
}

/// A reply: its code and its lines' text.
fn reply(conn: &mut Conn) -> Result<(u16, Vec<String>), String> {
    let mut lines = Vec::new();
    loop {
        let l = conn.line().map_err(|e| format!("The mail server stopped answering ({e})."))?;
        let s = String::from_utf8_lossy(&l).trim_end().to_string();
        let code = s.get(..3).and_then(|c| c.parse().ok()).unwrap_or(0);
        let last = s.as_bytes().get(3) != Some(&b'-');
        lines.push(s.get(4..).unwrap_or("").to_string());
        if last {
            return Ok((code, lines));
        }
    }
}

impl Smtp {
    fn cmd(&mut self, line: &str, want: u16) -> Result<Vec<String>, String> {
        self.conn.send(format!("{line}\r\n").as_bytes()).map_err(|e| e.to_string())?;
        self.expect(want)
    }

    fn expect(&mut self, want: u16) -> Result<Vec<String>, String> {
        let (code, lines) = reply(&mut self.conn)?;
        if code / 100 != want / 100 {
            return Err(format!("{code} {}", lines.join(" ")));
        }
        Ok(lines)
    }
}

/// The message with lines that start with a dot doubled, CRLF line ends, and the end mark.
pub fn dot_stuff(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + 64);
    let mut start = true;
    let mut i = 0;
    while i < data.len() {
        let c = data[i];
        if start && c == b'.' {
            out.push(b'.');
        }
        if c == b'\n' && (i == 0 || data[i - 1] != b'\r') {
            out.push(b'\r');
        }
        out.push(c);
        start = c == b'\n';
        i += 1;
    }
    if !out.ends_with(b"\r\n") {
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(b".\r\n");
    out
}

/// Send a message to everyone in `to` (To, Cc and Bcc together), from `from`. A sign-in the
/// server turns down is an error of kind `Refused`.
pub fn send(server: &Server, cred: &Credential, from: &str, to: &[String], message: &[u8]) -> Result<(), Error> {
    if server.security == Security::Plain && !crate::imap::is_local(&server.host) {
        return Err("Rivet Mail only connects without TLS to a server on this computer.".into());
    }
    if to.is_empty() {
        return Err("Add someone to send it to.".into());
    }
    let conn = Conn::open(&server.host, server.port, server.security == Security::Tls)?;
    let mut s = Smtp { conn };
    s.expect(220).map_err(|e| format!("{} turned the connection away: {e}", server.host))?;
    let me = "rivet-mail.localdomain";
    let mut caps = s.cmd(&format!("EHLO {me}"), 250)?;
    if server.security == Security::StartTls {
        if !caps.iter().any(|c| c.eq_ignore_ascii_case("STARTTLS")) {
            return Err(format!("{} can't make the connection secure: choose TLS in the account's settings.", server.host).into());
        }
        s.cmd("STARTTLS", 220)?;
        s.conn = s.conn.start_tls(&server.host)?;
        caps = s.cmd(&format!("EHLO {me}"), 250)?;
    }
    let auth: Vec<String> = caps.iter().filter_map(|c| c.strip_prefix("AUTH ").or_else(|| c.strip_prefix("AUTH="))).flat_map(|m| m.split_whitespace().map(|x| x.to_ascii_uppercase())).collect();
    let signed = match cred {
        Credential::Token { user, token } => s.cmd(&format!("AUTH XOAUTH2 {}", codec::b64(rivet_accounts::oauth::xoauth2(user, token).as_bytes())), 235).map(|_| ()).inspect_err(|_| {
            // A turned-down token gets a 334 with the reason; an empty line ends the exchange.
            let _ = s.conn.send(b"\r\n");
        }),
        Credential::Password { user, pass } if auth.iter().any(|m| m == "PLAIN") || auth.is_empty() => s.cmd(&format!("AUTH PLAIN {}", codec::b64(format!("\0{user}\0{pass}").as_bytes())), 235).map(|_| ()),
        Credential::Password { user, pass } => s.cmd("AUTH LOGIN", 334).and_then(|_| s.cmd(&codec::b64(user.as_bytes()), 334)).and_then(|_| s.cmd(&codec::b64(pass.as_bytes()), 235)).map(|_| ()),
    };
    signed.map_err(|e| Error::new(ErrorKind::Refused, format!("The mail server didn't take the sign-in: {e}")))?;
    let smtputf8 = caps.iter().any(|c| c.eq_ignore_ascii_case("SMTPUTF8")) && (!from.is_ascii() || to.iter().any(|t| !t.is_ascii()));
    s.cmd(&format!("MAIL FROM:<{from}>{}", if smtputf8 { " SMTPUTF8" } else { "" }), 250).map_err(|e| format!("The mail server won't send from {from}: {e}"))?;
    for t in to {
        s.cmd(&format!("RCPT TO:<{t}>"), 250).map_err(|e| format!("The mail server won't send to {t}: {e}"))?;
    }
    s.cmd("DATA", 354)?;
    s.conn.send(&dot_stuff(message)).map_err(|e| e.to_string())?;
    s.expect(250).map_err(|e| format!("The mail server didn't take the message: {e}"))?;
    let _ = s.cmd("QUIT", 221);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dots_are_doubled_and_lines_end_in_crlf() {
        assert_eq!(dot_stuff(b"a\n.b\r\n..c"), b"a\r\n..b\r\n...c\r\n.\r\n");
        assert_eq!(dot_stuff(b".\r\n"), b"..\r\n.\r\n");
    }
}
