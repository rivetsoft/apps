//! The sockets under FTP: plain, or TLS through rustls. Certificates are checked against the
//! system's authorities; a file of extra ones (a server of one's own with its own authority) can
//! be named in `RIVET_FTP_CA`.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use rivet_i18n::t;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName};

/// How long a read or write waits before the connection counts as lost.
const WAIT: Duration = Duration::from_secs(90);

pub enum Stream {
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
    pub fn tcp(&self) -> &TcpStream {
        match self {
            Stream::Plain(s) => s,
            Stream::Tls(s) => s.get_ref(),
        }
    }

    /// End what was sent so the server has all of it: TLS says goodbye first, and what the
    /// server still has to say is read, since closing on unread bytes would reset the connection.
    pub fn finish(mut self) -> std::io::Result<()> {
        if let Stream::Tls(s) = &mut self {
            s.conn.send_close_notify();
        }
        self.flush()?;
        self.tcp().shutdown(Shutdown::Write)?;
        let _ = self.tcp().set_read_timeout(Some(Duration::from_secs(10)));
        let mut rest = [0; 1024];
        while matches!(self.read(&mut rest), Ok(n) if n > 0) {}
        Ok(())
    }
}

pub fn timeouts(tcp: &TcpStream) {
    let _ = tcp.set_read_timeout(Some(WAIT));
    let _ = tcp.set_write_timeout(Some(WAIT));
}

/// The TLS settings for one session: its control and data connections share them, so data
/// connections resume the control connection's TLS session (many servers insist).
pub fn tls_config() -> Result<Arc<rustls::ClientConfig>, String> {
    let mut roots = rustls::RootCertStore::empty();
    for c in rustls_native_certs::load_native_certs().certs {
        let _ = roots.add(c);
    }
    if let Some(p) = std::env::var_os("RIVET_FTP_CA") {
        for c in CertificateDer::pem_file_iter(&p).map_err(|e| t!("ftp-tls-failed", error = format!("{}: {e}", p.to_string_lossy())))?.flatten() {
            let _ = roots.add(c);
        }
    }
    #[cfg(test)]
    if let Some(p) = super::tests::test_authority() {
        for c in CertificateDer::pem_file_iter(&p).into_iter().flatten().flatten() {
            let _ = roots.add(c);
        }
    }
    if roots.is_empty() {
        return Err(t!("ftp-no-authorities").into());
    }
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider).with_safe_default_protocol_versions().map_err(|e| t!("ftp-tls-failed", error = e.to_string()))?.with_root_certificates(roots).with_no_client_auth();
    Ok(Arc::new(config))
}

/// Turn TLS on over a connected socket, checking the server is who `host` says.
pub fn wrap(mut tcp: TcpStream, host: &str, config: Arc<rustls::ClientConfig>) -> Result<Stream, String> {
    let failed = |e: String| t!("ftp-tls-failed", error = e);
    let name = ServerName::try_from(host.to_string()).map_err(|e| failed(e.to_string()))?;
    let mut conn = rustls::ClientConnection::new(config, name).map_err(|e| failed(e.to_string()))?;
    while conn.is_handshaking() {
        conn.complete_io(&mut tcp).map_err(|e| {
            let e = e.to_string();
            if e.to_lowercase().contains("certificate") { t!("ftp-tls-untrusted", error = e) } else { failed(e) }
        })?;
    }
    Ok(Stream::Tls(Box::new(rustls::StreamOwned::new(conn, tcp))))
}
