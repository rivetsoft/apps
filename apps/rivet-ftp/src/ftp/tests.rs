//! FTP and FTPS against real servers on this computer: pyftpdlib from `testdata/ftp-server.py`,
//! and vsftpd run as this user. Each test is skipped, saying so, when its server can't run here.
//! `RIVET_FTP_TEST_PYTHON` names a Python that has pyftpdlib and pyOpenSSL (`python3` otherwise),
//! and `RIVET_FTP_TEST_VSFTPD` the vsftpd program (`vsftpd` on the PATH otherwise).

use std::io::BufRead;
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;

use rustls::pki_types::pem::PemObject;

use super::*;
use crate::session::{Reply, Request, Session};

fn python() -> Option<String> {
    let python = std::env::var("RIVET_FTP_TEST_PYTHON").unwrap_or_else(|_| "python3".into());
    let ok = Command::new(&python).args(["-I", "-c", "import pyftpdlib, OpenSSL"]).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    if !ok {
        eprintln!("skipped: {python} can't import pyftpdlib and OpenSSL");
    }
    ok.then_some(python)
}

fn vsftpd() -> Option<PathBuf> {
    let found = std::env::var_os("RIVET_FTP_TEST_VSFTPD").map(PathBuf::from).or_else(|| std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join("vsftpd")).find(|f| f.is_file())));
    if found.is_none() {
        eprintln!("skipped: no vsftpd (set RIVET_FTP_TEST_VSFTPD)");
    }
    found
}

struct Certs {
    ca: PathBuf,
    cert: PathBuf,
    key: PathBuf,
    /// A certificate from an authority nobody trusts.
    stranger: PathBuf,
}

/// An authority and a certificate for 127.0.0.1, made once for the test run.
fn certs() -> &'static Certs {
    static CERTS: OnceLock<Certs> = OnceLock::new();
    CERTS.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("rivet-ftp-certs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let openssl = |args: &str| assert!(Command::new("openssl").args(args.split_whitespace()).current_dir(&dir).stderr(Stdio::null()).stdout(Stdio::null()).status().unwrap().success(), "openssl {args}");
        std::fs::write(dir.join("ext"), "subjectAltName=IP:127.0.0.1\nbasicConstraints=CA:FALSE\nextendedKeyUsage=serverAuth\n").unwrap();
        openssl("req -x509 -newkey rsa:2048 -nodes -keyout ca.key -out ca.pem -days 2 -subj /CN=rivet-test-ca");
        openssl("req -newkey rsa:2048 -nodes -keyout server.key -out server.csr -subj /CN=127.0.0.1");
        openssl("x509 -req -in server.csr -CA ca.pem -CAkey ca.key -CAcreateserial -out server.pem -days 2 -extfile ext");
        openssl("req -x509 -newkey rsa:2048 -nodes -keyout stranger.key -out stranger.pem -days 2 -subj /CN=127.0.0.1 -addext subjectAltName=IP:127.0.0.1");
        Certs { ca: dir.join("ca.pem"), cert: dir.join("server.pem"), key: dir.join("server.key"), stranger: dir.join("stranger.pem") }
    })
}

/// The extra authority `net::tls_config` trusts under test.
pub fn test_authority() -> Option<PathBuf> {
    Some(certs().ca.clone())
}

#[derive(Clone, Copy, PartialEq)]
enum Tls {
    None,
    Explicit,
    Implicit,
}

struct TestServer {
    child: Child,
    port: u16,
    /// The server's starting folder, on disk and as the server names it.
    root: PathBuf,
    home: String,
    /// The folder for this computer's side.
    local: PathBuf,
    dir: PathBuf,
    /// A user and password, or anonymous.
    user: Option<&'static str>,
    vsftpd: bool,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn folders(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("rivet-ftp-server-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (root, local) = (dir.join("server"), dir.join("local"));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&local).unwrap();
    (dir, root, local)
}

fn server(name: &str, extra: &[&str], stranger: bool) -> Option<TestServer> {
    let python = python()?;
    let (dir, root, local) = folders(name);
    let c = certs();
    let (cert, key) = if stranger { (c.stranger.clone(), c.stranger.with_extension("key")) } else { (c.cert.clone(), c.key.clone()) };
    let mut child = Command::new(python)
        .arg("-I")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/ftp-server.py"))
        .arg(&root)
        .arg("--cert")
        .arg(cert)
        .arg("--key")
        .arg(key)
        .args(extra)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(if std::env::var_os("FTP_SERVER_LOG").is_some() { Stdio::inherit() } else { Stdio::null() })
        .spawn()
        .unwrap();
    let mut line = String::new();
    std::io::BufReader::new(child.stdout.take().unwrap()).read_line(&mut line).unwrap();
    let port = line.trim().strip_prefix("PORT ").expect("the server's port").parse().unwrap();
    Some(TestServer { child, port, root, home: "/".into(), local, dir, user: Some("rivet"), vsftpd: false })
}

/// vsftpd as this user (`run_as_launching_user`), so anonymous logins only, writing in its folder.
fn vsftpd_server(name: &str, tls: Tls) -> Option<TestServer> {
    let program = vsftpd()?;
    let (dir, root, local) = folders(name);
    let empty = dir.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut conf = format!(
        "listen=YES\nlisten_address=127.0.0.1\nlisten_port={port}\nbackground=NO\nrun_as_launching_user=YES\nseccomp_sandbox=NO\n\
         anonymous_enable=YES\nlocal_enable=NO\nanon_root={root}\nwrite_enable=YES\nanon_upload_enable=YES\nanon_mkdir_write_enable=YES\n\
         anon_other_write_enable=YES\nanon_world_readable_only=NO\nanon_umask=022\nsecure_chroot_dir={empty}\nxferlog_enable=NO\n",
        root = root.display(),
        empty = empty.display()
    );
    if tls != Tls::None {
        let c = certs();
        // require_ssl_reuse is on by default: data connections must resume the control one's session.
        conf += &format!("ssl_enable=YES\nallow_anon_ssl=YES\nforce_anon_logins_ssl=YES\nforce_anon_data_ssl=YES\nrequire_ssl_reuse=YES\nrsa_cert_file={}\nrsa_private_key_file={}\nimplicit_ssl={}\n", c.cert.display(), c.key.display(), if tls == Tls::Implicit { "YES" } else { "NO" });
    }
    std::fs::write(dir.join("vsftpd.conf"), conf).unwrap();
    let child = Command::new(program).arg(dir.join("vsftpd.conf")).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    // It says nothing when it's ready, so wait until it takes connections.
    let ready = (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(50));
        TcpStream::connect(("127.0.0.1", port)).is_ok()
    });
    assert!(ready, "vsftpd didn't start on port {port}");
    let home = root.to_string_lossy().into_owned();
    Some(TestServer { child, port, root, home, local, dir, user: None, vsftpd: true })
}

impl TestServer {
    fn connection(&self, protocol: Protocol) -> Connection {
        let user = self.user.map(|u| format!("{u}@")).unwrap_or_default();
        let mut c = Connection::from_url("test", &format!("{}://{user}127.0.0.1:{}", protocol.scheme(), self.port)).unwrap();
        c.protocol = protocol;
        c
    }

    /// A path inside the server's starting folder, as the server names it.
    fn at(&self, p: &str) -> String {
        join(&self.home, p.trim_start_matches('/'))
    }

    fn login(&self, c: &Connection) -> Result<Ftp, OpenError> {
        login(c, self.user.map(|_| "secret pass"))
    }
}

fn login(c: &Connection, password: Option<&str>) -> Result<Ftp, OpenError> {
    login_trusting(c, password, None)
}

fn login_trusting(c: &Connection, password: Option<&str>, trusted: Option<String>) -> Result<Ftp, OpenError> {
    Ftp::login(c.clone(), password.map(str::to_string), 0, Arc::new(AtomicBool::new(false)), trusted)
}

/// Bytes that a text-mode transfer would change.
fn payload(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i * 31 + i / 7) as u8).chain(*b"\r\n\n\r").collect()
}

/// Everything the panes can ask of a server.
fn round_trip(s: &TestServer, conn: &Connection) {
    let mut ftp = s.login(conn).map_err(|e| format!("{e:?}")).unwrap();
    assert_eq!(ftp.home().unwrap(), s.home);
    let (root, local) = (&s.root, &s.local);
    let mut nothing = |_: u64| {};

    ftp.mkdir(&s.at("dir with space")).unwrap();
    let data = payload(3 * 1024 * 1024);
    let name = "-odd nàme [1] ü.bin";
    std::fs::write(local.join(name), &data).unwrap();
    let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    File::options().write(true).open(local.join(name)).unwrap().set_modified(old).unwrap();
    let remote = s.at(&format!("dir with space/{name}"));
    ftp.put(&local.join(name), &remote, false, false, &mut nothing).unwrap();
    assert_eq!(std::fs::read(root.join("dir with space").join(name)).unwrap(), data);

    std::fs::write(local.join("empty"), "").unwrap();
    ftp.put(&local.join("empty"), &s.at("dir with space/empty"), false, false, &mut nothing).unwrap();
    std::fs::write(root.join("dir with space/.hidden"), "h").unwrap();

    let mut names: Vec<(String, u64, bool)> = ftp.list(&s.at("dir with space")).unwrap().into_iter().map(|e| (e.name, e.size, e.is_dir)).collect();
    names.sort();
    assert_eq!(names, [(name.to_string(), data.len() as u64, false), (".hidden".to_string(), 1, false), ("empty".to_string(), 0, false)]);
    let e = ftp.stat(&remote).unwrap().unwrap();
    assert_eq!((e.name.as_str(), e.size), (name, data.len() as u64));
    assert!(ftp.stat(&s.at("dir with space/nothing")).unwrap().is_none());

    let back = local.join("back.bin");
    ftp.get(&remote, &back, false, false, &mut nothing).unwrap();
    assert_eq!(std::fs::read(&back).unwrap(), data);
    let time = |p: &Path| std::fs::metadata(p).unwrap().modified().unwrap().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();
    // vsftpd can't be told a file's date (no MFMT), so only the way down keeps it there.
    if !s.vsftpd {
        assert_eq!(time(&back), 1_700_000_000, "the date comes along both ways");
    }
    assert_eq!(time(&back), time(&root.join("dir with space").join(name)), "a download keeps the server's date");

    // A part that got there is carried on, not sent again: the first bytes are left as they are.
    let mut part = data[..1000].to_vec();
    part[0] ^= 0xff;
    std::fs::write(&back, &part).unwrap();
    let mut there = 0;
    ftp.get(&remote, &back, false, true, &mut |n| there = n).unwrap();
    assert_eq!(there, 1000, "a resumed download says what was already there");
    let got = std::fs::read(&back).unwrap();
    assert!(got.len() == data.len() && got[0] == part[0] && got[1..] == data[1..], "resumed download");
    std::fs::write(root.join("part.bin"), &part).unwrap();
    ftp.put(&local.join(name), &s.at("part.bin"), false, true, &mut |n| there = n).unwrap();
    assert_eq!(there, 1000, "and so does a resumed upload");
    let got = std::fs::read(root.join("part.bin")).unwrap();
    assert!(got.len() == data.len() && got[0] == part[0] && got[1..] == data[1..], "resumed upload");
    // Without resume it's sent whole.
    ftp.put(&local.join(name), &s.at("part.bin"), false, false, &mut nothing).unwrap();
    assert_eq!(std::fs::read(root.join("part.bin")).unwrap(), data);

    // A refused download leaves the local file alone.
    std::fs::write(local.join("kept"), "mine").unwrap();
    assert!(ftp.get(&s.at("no such file"), &local.join("kept"), false, false, &mut nothing).is_err());
    assert_eq!(std::fs::read_to_string(local.join("kept")).unwrap(), "mine");

    ftp.rename(&s.at("part.bin"), &s.at("dir with space/renamed.bin")).unwrap();
    assert!(root.join("dir with space/renamed.bin").exists());
    // vsftpd never lets anonymous logins change permissions.
    if !s.vsftpd {
        ftp.chmod(&s.at("dir with space/renamed.bin"), 0o600, false).unwrap();
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(root.join("dir with space/renamed.bin")).unwrap().permissions().mode() & 0o777, 0o600);
    }

    let tree = local.join("tree");
    std::fs::create_dir_all(tree.join("sub dir/deeper")).unwrap();
    std::fs::write(tree.join("a.txt"), "a").unwrap();
    std::fs::write(tree.join("sub dir/deeper/.b"), "bee").unwrap();
    ftp.put(&tree, &s.at("tree"), true, false, &mut nothing).unwrap();
    // Sending a folder that's there already merges into it.
    ftp.put(&tree, &s.at("tree"), true, false, &mut nothing).unwrap();
    ftp.get(&s.at("tree"), &local.join("copy"), true, false, &mut nothing).unwrap();
    assert_eq!(std::fs::read_to_string(local.join("copy/sub dir/deeper/.b")).unwrap(), "bee");
    assert_eq!(std::fs::read_to_string(local.join("copy/a.txt")).unwrap(), "a");
    if !s.vsftpd {
        ftp.chmod(&s.at("tree"), 0o750, true).unwrap();
    }
    ftp.remove(&s.at("tree"), true).unwrap();
    assert!(!root.join("tree").exists());
    ftp.remove(&s.at("dir with space/empty"), false).unwrap();
    assert!(!root.join("dir with space/empty").exists());

    assert!(ftp.mkdir(&s.at("a\r\nDELE /x")).is_err(), "a line break would start another command");
    ftp.idle();
    assert!(!ftp.control.broken);
    if conn.protocol == Protocol::Ftps {
        assert!(ftp.control.resumed, "data connections resume the control connection's TLS session");
    }
    Box::new(ftp).quit();
}

#[test]
fn ftp_passive() {
    let Some(s) = server("plain", &[], false) else { return };
    round_trip(&s, &s.connection(Protocol::Ftp));
}

#[test]
fn ftp_active() {
    let Some(s) = server("active", &[], false) else { return };
    let mut c = s.connection(Protocol::Ftp);
    c.active = true;
    round_trip(&s, &c);
}

#[test]
fn ftp_without_mlsd() {
    let Some(s) = server("list", &["--no-mlsd"], false) else { return };
    let c = s.connection(Protocol::Ftp);
    assert!(!s.login(&c).ok().unwrap().mlst, "the server offers no MLSD");
    round_trip(&s, &c);
}

/// A server that offers MLST but doesn't understand MLSD: LIST takes over.
#[test]
fn ftp_mlsd_refused() {
    let Some(s) = server("refused-mlsd", &["--refuse-mlsd"], false) else { return };
    std::fs::write(s.root.join("there.txt"), "x").unwrap();
    let mut ftp = s.login(&s.connection(Protocol::Ftp)).ok().unwrap();
    assert!(ftp.mlst);
    let names: Vec<String> = ftp.list("/").unwrap().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["there.txt"]);
    assert!(!ftp.mlst && !ftp.control.broken);
}

#[test]
fn ftps_explicit() {
    let Some(s) = server("explicit", &["--tls", "explicit"], false) else { return };
    round_trip(&s, &s.connection(Protocol::Ftps));
    // A plain FTP connection to a server that insists on TLS is refused, not downgraded.
    assert!(s.login(&s.connection(Protocol::Ftp)).is_err());
}

#[test]
fn ftps_explicit_active() {
    let Some(s) = server("explicit-active", &["--tls", "explicit"], false) else { return };
    let mut c = s.connection(Protocol::Ftps);
    c.active = true;
    round_trip(&s, &c);
}

#[test]
fn ftps_implicit() {
    let Some(s) = server("implicit", &["--tls", "implicit"], false) else { return };
    let mut c = s.connection(Protocol::Ftps);
    c.implicit = true;
    round_trip(&s, &c);
}

#[test]
fn vsftpd_passive() {
    let Some(s) = vsftpd_server("vsftpd-plain", Tls::None) else { return };
    round_trip(&s, &s.connection(Protocol::Ftp));
}

#[test]
fn vsftpd_active() {
    let Some(s) = vsftpd_server("vsftpd-active", Tls::None) else { return };
    let mut c = s.connection(Protocol::Ftp);
    c.active = true;
    round_trip(&s, &c);
}

#[test]
fn vsftpd_explicit_with_session_reuse() {
    let Some(s) = vsftpd_server("vsftpd-explicit", Tls::Explicit) else { return };
    round_trip(&s, &s.connection(Protocol::Ftps));
    assert!(s.login(&s.connection(Protocol::Ftp)).is_err(), "it insists on TLS");
}

#[test]
fn vsftpd_explicit_active() {
    let Some(s) = vsftpd_server("vsftpd-explicit-active", Tls::Explicit) else { return };
    let mut c = s.connection(Protocol::Ftps);
    c.active = true;
    round_trip(&s, &c);
}

#[test]
fn vsftpd_implicit() {
    let Some(s) = vsftpd_server("vsftpd-implicit", Tls::Implicit) else { return };
    let mut c = s.connection(Protocol::Ftps);
    c.implicit = true;
    round_trip(&s, &c);
}

/// The fingerprint of the certificate in a PEM file.
fn fingerprint_of(pem: &Path) -> String {
    let der = rustls::pki_types::CertificateDer::pem_file_iter(pem).unwrap().next().unwrap().unwrap();
    net::fingerprint(&der)
}

/// A certificate no authority vouches for: refused with its fingerprint until the person trusts
/// it, then accepted, and a different one later is refused again, naming both.
#[test]
fn ftps_trust_on_first_use() {
    let Some(s) = server("stranger", &["--tls", "explicit"], true) else { return };
    let c = s.connection(Protocol::Ftps);
    let seen = fingerprint_of(&certs().stranger);
    match login_trusting(&c, Some("secret pass"), None) {
        Err(OpenError::Certificate(fp, None)) => assert_eq!(fp, seen),
        other => panic!("an untrusted certificate must be asked about: {:?}", other.err()),
    }
    let mut ftp = login_trusting(&c, Some("secret pass"), Some(seen.clone())).unwrap_or_else(|_| panic!("the trusted certificate"));
    std::fs::write(s.root.join("a"), "a").unwrap();
    assert_eq!(ftp.list("/").unwrap().len(), 1, "data connections take the trusted certificate too");
    assert!(ftp.control.resumed);
    let before = "00".repeat(32);
    match login_trusting(&c, Some("secret pass"), Some(before.clone())) {
        Err(OpenError::Certificate(fp, Some(old))) => assert_eq!((fp, old), (seen, before.clone())),
        other => panic!("a changed certificate must be refused: {:?}", other.err()),
    }
    // A certificate an authority vouches for needs no trust, whatever was trusted before.
    let Some(good) = server("vouched", &["--tls", "explicit"], false) else { return };
    assert!(login_trusting(&good.connection(Protocol::Ftps), Some("secret pass"), Some(before)).is_ok());
}

/// Stopping (the window disconnecting) ends a download within moments, even a slow one, and
/// the part that arrived is kept for the retry.
#[test]
fn a_stopped_download_ends_quickly_and_resumes() {
    let Some(s) = server("stop", &[], false) else { return };
    let data = payload(4 * 1024 * 1024);
    std::fs::write(s.root.join("big"), &data).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let c = s.connection(Protocol::Ftp);
    // 2000 Kbit/s: about 17 seconds for the whole file.
    let mut ftp = Ftp::login(c.clone(), Some("secret pass".into()), 2000, stop.clone(), None).ok().unwrap();
    let stopper = stop.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(700));
        stopper.store(true, Ordering::Relaxed);
    });
    let started = Instant::now();
    let to = s.local.join("big");
    assert!(ftp.get("/big", &to, false, false, &mut |_| {}).is_err());
    assert!(started.elapsed() < Duration::from_secs(4), "took {:?}", started.elapsed());
    let part = std::fs::metadata(&to).unwrap().len();
    assert!(part > 0 && part < data.len() as u64, "{part}");
    let mut again = s.login(&c).ok().unwrap();
    again.get("/big", &to, false, true, &mut |_| {}).unwrap();
    assert_eq!(std::fs::read(&to).unwrap(), data);
}

#[test]
fn logins() {
    let Some(s) = server("logins", &[], false) else { return };
    let mut c = s.connection(Protocol::Ftp);
    assert!(matches!(login(&c, None), Err(OpenError::Auth(_))), "a password is asked for");
    assert!(matches!(login(&c, Some("wrong")), Err(OpenError::Auth(_))));
    c.user = None;
    assert!(login(&c, None).is_ok(), "anonymous");
}

/// The session the window uses: replies, and a lost connection made again.
#[test]
fn through_a_session() {
    let Some(s) = server("session", &["--tls", "explicit"], false) else { return };
    std::fs::write(s.root.join("hello.txt"), "hello").unwrap();
    let secret = Secret { password: Some("secret pass".into()), passphrase: None };
    let mut session = Session::open(&s.connection(Protocol::Ftps), eframe::egui::Context::default(), Some(secret), 0);
    let next = |session: &Session| session.rx.recv_timeout(Duration::from_secs(20)).expect("a reply");
    assert!(matches!(next(&session), Reply::Connected(home) if home == "/"));
    session.send(Request::List("/".into()));
    assert!(matches!(next(&session), Reply::Listing(_, entries) if entries.len() == 1));
    assert!(matches!(next(&session), Reply::Done(_, None)));
    let to = s.local.join("hello.txt");
    let id = session.send(Request::Get("/hello.txt".into(), to.clone(), false, false));
    assert!(matches!(next(&session), Reply::Started(i, 0) if i == id));
    assert!(matches!(next(&session), Reply::Done(i, None) if i == id));
    assert_eq!(std::fs::read_to_string(to).unwrap(), "hello");
    session.send(Request::Remove("/missing".into(), false));
    assert!(matches!(next(&session), Reply::Done(_, Some(e)) if e.starts_with("550")));
}

#[test]
fn a_lost_connection_is_made_again() {
    let Some(s) = server("lost", &[], false) else { return };
    let mut ftp = s.login(&s.connection(Protocol::Ftp)).ok().unwrap();
    ftp.control.broken = true;
    assert!(ftp.list("/").is_ok() && !ftp.control.broken && !ftp.dead());
}

#[test]
fn a_disconnected_session_starts_nothing() {
    let Some(s) = server("stopped", &[], false) else { return };
    std::fs::write(s.root.join("file"), "theirs").unwrap();
    std::fs::write(s.local.join("file"), "mine").unwrap();
    let mut ftp = s.login(&s.connection(Protocol::Ftp)).ok().unwrap();
    ftp.stop.store(true, Ordering::Relaxed);
    assert!(ftp.get("/file", &s.local.join("file"), false, false, &mut |_| {}).is_err());
    assert_eq!(std::fs::read_to_string(s.local.join("file")).unwrap(), "mine");
}

#[test]
fn reads_the_current_folder() {
    assert_eq!(quoted(r#""/home/me" is the current directory"#).as_deref(), Some("/home/me"));
    assert_eq!(quoted(r#""/a ""b""" x"#).as_deref(), Some(r#"/a "b""#));
    assert!(quoted("none").is_none());
}
