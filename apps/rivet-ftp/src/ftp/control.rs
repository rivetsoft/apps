//! The control connection (commands and replies) and the data connections opened from it.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rivet_i18n::t;

use super::net::{self, Stream};

/// The longest reply line, and the most lines, a server may send.
const MAX_LINE: u64 = 16 * 1024;
const MAX_LINES: usize = 4096;

const CONNECT: Duration = Duration::from_secs(15);

#[derive(Debug)]
pub struct Reply {
    pub code: u16,
    /// Every line, the code taken off the first and last.
    pub lines: Vec<String>,
}

impl Reply {
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.code)
    }

    /// The server's own words, as an error.
    pub fn error(&self) -> String {
        let text = self.lines.iter().map(|l| l.trim()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ");
        format!("{} {text}", self.code)
    }
}

pub struct Control {
    /// None only while TLS is being turned on.
    io: Option<BufReader<Stream>>,
    host: String,
    pub peer: SocketAddr,
    local: IpAddr,
    tls: Option<Arc<rustls::ClientConfig>>,
    /// The fingerprint of a certificate the person chose to trust for this server.
    pub trusted: Option<String>,
    /// The fingerprint of a certificate that was refused, so the person can be asked.
    refused: Arc<Mutex<Option<String>>>,
    /// Data connections are encrypted too (after `PROT P`).
    private: bool,
    pub active: bool,
    /// Names are UTF-8 (the server said so), or bytes to be taken one by one.
    pub utf8: bool,
    latin1: bool,
    no_epsv: bool,
    /// A reply was lost or the socket failed: nothing more can be asked on this connection.
    pub broken: bool,
    /// How the latest data connection's TLS session began (for checks).
    #[cfg(test)]
    pub resumed: bool,
}

impl Control {
    /// Connect to the server; nothing is read yet.
    pub fn connect(host: &str, port: u16) -> Result<Control, String> {
        let addrs: Vec<_> = (host, port).to_socket_addrs().map_err(|_| t!("sftp-no-server").to_string())?.collect();
        let mut last = t!("sftp-no-server").to_string();
        for a in addrs {
            match TcpStream::connect_timeout(&a, CONNECT) {
                Ok(tcp) => {
                    net::timeouts(&tcp);
                    let local = tcp.local_addr().map_err(|e| e.to_string())?.ip();
                    return Ok(Control {
                        io: Some(BufReader::new(Stream::Plain(tcp))),
                        host: host.to_string(),
                        peer: a,
                        local,
                        tls: None,
                        trusted: None,
                        refused: Arc::default(),
                        private: false,
                        active: false,
                        utf8: false,
                        latin1: false,
                        no_epsv: false,
                        broken: false,
                        #[cfg(test)]
                        resumed: false,
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => last = t!("sftp-timed-out").into(),
                Err(_) => last = t!("sftp-refused").into(),
            }
        }
        Err(last)
    }

    /// Turn on TLS: at once (implicit), or after the server agreed to `AUTH TLS`.
    pub fn start_tls(&mut self) -> Result<(), String> {
        let (config, refused) = net::tls_config(self.trusted.clone())?;
        self.refused = refused;
        let Some(io) = self.io.take() else { return Err(t!("sftp-closed").into()) };
        // Anything sent before TLS began could have been slipped in by someone in between.
        if !io.buffer().is_empty() {
            return Err(t!("ftp-tls-failed", error = "unexpected data before TLS"));
        }
        let Stream::Plain(tcp) = io.into_inner() else { return Err(t!("sftp-closed").into()) };
        self.io = Some(BufReader::new(net::wrap(tcp, &self.host, config.clone())?));
        self.tls = Some(config);
        Ok(())
    }

    /// The certificate TLS was refused over, when no authority vouched for it.
    pub fn refused_certificate(&self) -> Option<String> {
        self.refused.lock().ok()?.clone()
    }

    /// Encrypt data connections from now on (the server accepted `PROT P`).
    pub fn protect_data(&mut self) {
        self.private = true;
    }

    fn lost(&mut self, e: Option<std::io::Error>) -> String {
        self.broken = true;
        match e {
            Some(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => t!("sftp-timed-out").into(),
            _ => t!("sftp-closed").into(),
        }
    }

    /// Bytes from the server as text: UTF-8, else one character a byte, which `encode` undoes.
    pub fn decode(&mut self, bytes: &[u8]) -> String {
        match std::str::from_utf8(bytes) {
            Ok(s) => s.to_string(),
            Err(_) => {
                self.latin1 = !self.utf8;
                bytes.iter().map(|&b| b as char).collect()
            }
        }
    }

    fn encode(&self, s: &str) -> Vec<u8> {
        if self.latin1 && s.chars().all(|c| (c as u32) < 256) { s.chars().map(|c| c as u8).collect() } else { s.as_bytes().to_vec() }
    }

    fn line(&mut self) -> Result<String, String> {
        let Some(io) = self.io.as_mut() else { return Err(self.lost(None)) };
        let mut buf = Vec::new();
        match io.take(MAX_LINE).read_until(b'\n', &mut buf) {
            Ok(_) if buf.ends_with(b"\n") => {}
            Ok(_) => return Err(self.lost(None)),
            Err(e) => return Err(self.lost(Some(e))),
        }
        while matches!(buf.last(), Some(b'\n' | b'\r')) {
            buf.pop();
        }
        Ok(self.decode(&buf))
    }

    /// The next reply, however many lines it runs to.
    pub fn reply(&mut self) -> Result<Reply, String> {
        let first = self.line()?;
        let code = first.get(..3).and_then(|c| c.parse::<u16>().ok()).filter(|c| (100..600).contains(c));
        let Some(code) = code else {
            self.broken = true;
            return Err(t!("ftp-not-ftp").into());
        };
        let mut lines = vec![first.get(4..).unwrap_or("").to_string()];
        if first.as_bytes().get(3) == Some(&b'-') {
            let end = format!("{code} ");
            loop {
                let l = self.line()?;
                if let Some(rest) = l.strip_prefix(&end) {
                    lines.push(rest.to_string());
                    break;
                }
                lines.push(l);
                if lines.len() > MAX_LINES {
                    return Err(self.lost(None));
                }
            }
        }
        // 421: the server is closing the connection.
        if code == 421 {
            self.broken = true;
        }
        Ok(Reply { code, lines })
    }

    pub fn send(&mut self, command: &str) -> Result<(), String> {
        // A line break would end the command and start another.
        if command.contains(['\r', '\n', '\0']) {
            return Err(t!("ftp-bad-name").into());
        }
        let mut bytes = self.encode(command);
        bytes.extend_from_slice(b"\r\n");
        let Some(io) = self.io.as_mut() else { return Err(self.lost(None)) };
        let s = io.get_mut();
        match s.write_all(&bytes).and_then(|_| s.flush()) {
            Ok(()) => Ok(()),
            Err(e) => Err(self.lost(Some(e))),
        }
    }

    pub fn command(&mut self, command: &str) -> Result<Reply, String> {
        self.send(command)?;
        self.reply()
    }

    /// A command that has to succeed.
    pub fn expect(&mut self, command: &str) -> Result<Reply, String> {
        let r = self.command(command)?;
        if r.ok() { Ok(r) } else { Err(r.error()) }
    }

    /// Where the server listens for the next data connection. The address it names in `PASV` is
    /// ignored for the server's own, which is right behind a router and can't be pointed elsewhere.
    fn passive(&mut self) -> Result<SocketAddr, String> {
        if !self.no_epsv {
            let r = self.command("EPSV")?;
            if r.code == 229
                && let Some(port) = epsv_port(&r.lines.join(" "))
            {
                return Ok(SocketAddr::new(self.peer.ip(), port));
            }
            self.no_epsv = true;
            if self.peer.is_ipv6() {
                return Err(r.error());
            }
        }
        let r = self.expect("PASV")?;
        let port = pasv_port(&r.lines.join(" ")).ok_or_else(|| r.error())?;
        Ok(SocketAddr::new(self.peer.ip(), port))
    }

    /// Listen on this computer and tell the server where to connect (active mode).
    fn listen(&mut self) -> Result<TcpListener, String> {
        let failed = |e: std::io::Error| t!("ftp-data", error = e.to_string());
        let listener = TcpListener::bind(SocketAddr::new(self.local, 0)).map_err(failed)?;
        let port = listener.local_addr().map_err(failed)?.port();
        let command = match self.local {
            IpAddr::V4(ip) => {
                let [a, b, c, d] = ip.octets();
                format!("PORT {a},{b},{c},{d},{},{}", port >> 8, port & 255)
            }
            IpAddr::V6(ip) => format!("EPRT |2|{ip}|{port}|"),
        };
        self.expect(&command)?;
        Ok(listener)
    }

    /// Open a data connection for `command`, starting `rest` bytes in. Reading or writing it is
    /// the transfer; `done` ends it.
    pub fn data(&mut self, command: &str, rest: u64) -> Result<Stream, String> {
        let failed = |e: std::io::Error| t!("ftp-data", error = e.to_string());
        let (mut tcp, listener) = if self.active {
            (None, Some(self.listen()?))
        } else {
            let at = self.passive()?;
            (Some(TcpStream::connect_timeout(&at, CONNECT).map_err(failed)?), None)
        };
        if rest > 0 {
            let r = self.command(&format!("REST {rest}"))?;
            if r.code != 350 {
                return Err(r.error());
            }
        }
        let r = self.command(command)?;
        if !(100..200).contains(&r.code) {
            return Err(r.error());
        }
        // From here the server owes a closing reply, so a failure leaves the connection unusable.
        if let Some(l) = listener {
            tcp = Some(accept(&l, self.peer.ip()).map_err(|e| {
                self.broken = true;
                failed(e)
            })?);
        }
        let Some(tcp) = tcp else { return Err(self.lost(None)) };
        net::timeouts(&tcp);
        match self.tls.clone().filter(|_| self.private) {
            Some(config) => {
                let s = net::wrap(tcp, &self.host, config).inspect_err(|_| self.broken = true)?;
                #[cfg(test)]
                if let Stream::Tls(t) = &s {
                    self.resumed = t.conn.handshake_kind() == Some(rustls::HandshakeKind::Resumed);
                }
                Ok(s)
            }
            None => Ok(Stream::Plain(tcp)),
        }
    }

    /// The reply that closes a transfer.
    pub fn done(&mut self) -> Result<(), String> {
        let r = self.reply()?;
        if r.ok() { Ok(()) } else { Err(r.error()) }
    }
}

/// Wait for the server's connection; anyone else who finds the port is turned away.
fn accept(listener: &TcpListener, from: IpAddr) -> std::io::Result<TcpStream> {
    listener.set_nonblocking(true)?;
    let until = Instant::now() + CONNECT;
    loop {
        match listener.accept() {
            Ok((s, a)) if a.ip() == from => {
                s.set_nonblocking(false)?;
                return Ok(s);
            }
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(10)),
            Err(e) => return Err(e),
        }
        if Instant::now() > until {
            return Err(std::io::ErrorKind::TimedOut.into());
        }
    }
}

/// `Entering Extended Passive Mode (|||6446|)`
fn epsv_port(text: &str) -> Option<u16> {
    let inside = &text[text.find('(')? + 1..text.rfind(')')?];
    let d = inside.chars().next()?;
    inside.split(d).nth(3)?.parse().ok()
}

/// `Entering Passive Mode (h1,h2,h3,h4,p1,p2)`: the port.
fn pasv_port(text: &str) -> Option<u16> {
    let numbers: Vec<&str> = text.split(|c: char| !(c.is_ascii_digit() || c == ',')).find(|w| w.matches(',').count() == 5)?.split(',').collect();
    let (hi, lo): (u8, u8) = (numbers.get(4)?.parse().ok()?, numbers.get(5)?.parse().ok()?);
    Some(u16::from(hi) << 8 | u16::from(lo))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_passive_replies() {
        assert_eq!(epsv_port("Entering Extended Passive Mode (|||6446|)."), Some(6446));
        assert_eq!(pasv_port("Entering Passive Mode (10,0,0,1,195,80)."), Some(50000));
        assert_eq!(pasv_port("=10,0,0,1,4,1"), Some(1025));
        assert!(epsv_port("nothing").is_none() && pasv_port("Passive (1,2,3)").is_none());
    }
}
