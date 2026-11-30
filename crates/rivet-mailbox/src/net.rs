//! A connection to a mail server: plain TCP, TLS from the start (IMAP on 993, SMTP on 465), or
//! TLS after STARTTLS. Certificates are checked against the system's authorities; a file of extra
//! ones (a server of one's own with its own authority) can be named in `RIVET_MAIL_CA`.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName};

enum Stream {
    Plain(TcpStream),
    Tls(Box<rustls::StreamOwned<rustls::ClientConnection, TcpStream>>),
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Stream::Plain(s) => s.read(buf),
            Stream::Tls(s) => s.read(buf),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Stream::Plain(s) => s.write(buf),
            Stream::Tls(s) => s.write(buf),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Stream::Plain(s) => s.flush(),
            Stream::Tls(s) => s.flush(),
        }
    }
}

impl Stream {
    fn tcp(&self) -> &TcpStream {
        match self {
            Stream::Plain(s) => s,
            Stream::Tls(s) => s.get_ref(),
        }
    }
}

/// A line-based connection, read through a buffer.
pub struct Conn {
    io: BufReader<Stream>,
    /// A line begun when a read timed out, finished by the next read.
    partial: Vec<u8>,
    pub secure: bool,
}

/// The TLS settings: the system's authorities, and any named in `RIVET_MAIL_CA`.
fn tls_config() -> Result<Arc<rustls::ClientConfig>, String> {
    static C: OnceLock<Result<Arc<rustls::ClientConfig>, String>> = OnceLock::new();
    C.get_or_init(|| {
        let mut roots = rustls::RootCertStore::empty();
        for c in rustls_native_certs::load_native_certs().certs {
            let _ = roots.add(c);
        }
        if let Some(p) = std::env::var_os("RIVET_MAIL_CA") {
            for c in CertificateDer::pem_file_iter(&p).map_err(|e| format!("Couldn't read {}: {e}", p.to_string_lossy()))?.flatten() {
                let _ = roots.add(c);
            }
        }
        if roots.is_empty() {
            return Err("This computer has no certificate authorities to check servers with: install ca-certificates.".into());
        }
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let cfg = rustls::ClientConfig::builder_with_provider(provider).with_safe_default_protocol_versions().map_err(|e| e.to_string())?.with_root_certificates(roots).with_no_client_auth();
        Ok(Arc::new(cfg))
    })
    .clone()
}

fn wrap(tcp: TcpStream, host: &str) -> Result<Stream, String> {
    let name = ServerName::try_from(host.to_string()).map_err(|_| format!("{host} isn't a server name."))?;
    let mut conn = rustls::ClientConnection::new(tls_config()?, name).map_err(|e| e.to_string())?;
    let mut tcp = tcp;
    while conn.is_handshaking() {
        conn.complete_io(&mut tcp).map_err(|e| tls_problem(host, &e))?;
    }
    Ok(Stream::Tls(Box::new(rustls::StreamOwned::new(conn, tcp))))
}

/// A TLS failure said plainly.
fn tls_problem(host: &str, e: &std::io::Error) -> String {
    let s = e.to_string();
    if s.contains("certificate") || s.contains("Certificate") { format!("{host}'s certificate couldn't be trusted ({s}).") } else { format!("Couldn't set up a secure connection with {host} ({s}).") }
}

impl Conn {
    /// Connect, with TLS from the start when `tls`.
    pub fn open(host: &str, port: u16, tls: bool) -> Result<Conn, String> {
        let addrs: Vec<_> = (host, port).to_socket_addrs().map_err(|_| format!("Couldn't find {host}: check the server's name and the network."))?.collect();
        let mut last = format!("Couldn't reach {host}.");
        for a in addrs {
            match TcpStream::connect_timeout(&a, Duration::from_secs(15)) {
                Ok(tcp) => {
                    let _ = tcp.set_read_timeout(Some(Duration::from_secs(60)));
                    let _ = tcp.set_write_timeout(Some(Duration::from_secs(60)));
                    let s = if tls { wrap(tcp, host)? } else { Stream::Plain(tcp) };
                    return Ok(Conn { io: BufReader::new(s), partial: Vec::new(), secure: tls });
                }
                Err(e) => last = format!("Couldn't reach {host} on port {port} ({e})."),
            }
        }
        Err(last)
    }

    /// Turn on TLS on a plain connection, after the server agreed to STARTTLS.
    pub fn start_tls(self, host: &str) -> Result<Conn, String> {
        let Stream::Plain(tcp) = self.io.into_inner() else { return Err("This connection is secure already.".into()) };
        Ok(Conn { io: BufReader::new(wrap(tcp, host)?), partial: Vec::new(), secure: true })
    }

    /// How long a read waits before giving up (IDLE waits in short steps to stay stoppable).
    pub fn set_timeout(&self, d: Duration) {
        let _ = self.io.get_ref().tcp().set_read_timeout(Some(d));
    }

    /// One line, with its CRLF; an error when the server closed the connection.
    pub fn line(&mut self) -> std::io::Result<Vec<u8>> {
        let n = self.io.read_until(b'\n', &mut self.partial)?;
        if n == 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "the server closed the connection"));
        }
        Ok(std::mem::take(&mut self.partial))
    }

    pub fn exact(&mut self, n: usize) -> std::io::Result<Vec<u8>> {
        let mut buf = vec![0; n];
        self.io.read_exact(&mut buf)?;
        Ok(buf)
    }

    pub fn send(&mut self, data: &[u8]) -> std::io::Result<()> {
        let s = self.io.get_mut();
        s.write_all(data)?;
        s.flush()
    }
}

/// Whether an error is a read that timed out (rather than the connection failing).
pub fn timed_out(e: &std::io::Error) -> bool {
    matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut)
}
