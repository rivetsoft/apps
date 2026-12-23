//! FTP and FTPS against a real server on this computer: pyftpdlib from `testdata/ftp-server.py`.
//! Each test is skipped, saying so, when the server can't run here. `RIVET_FTP_TEST_PYTHON`
//! names a Python that has pyftpdlib and pyOpenSSL (`python3` otherwise).

use std::io::BufRead;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;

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

struct TestServer {
    child: Child,
    port: u16,
    /// The server's "/" and the folder for this computer's side.
    root: PathBuf,
    local: PathBuf,
    dir: PathBuf,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn server(name: &str, extra: &[&str], stranger: bool) -> Option<TestServer> {
    let python = python()?;
    let dir = std::env::temp_dir().join(format!("rivet-ftp-server-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (root, local) = (dir.join("server"), dir.join("local"));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&local).unwrap();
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
    Some(TestServer { child, port, root, local, dir })
}

impl TestServer {
    fn connection(&self, protocol: Protocol) -> Connection {
        let mut c = Connection::from_url("test", &format!("{}://rivet@127.0.0.1:{}", protocol.scheme(), self.port)).unwrap();
        c.protocol = protocol;
        c
    }
}

fn login(c: &Connection, password: Option<&str>) -> Result<Ftp, OpenError> {
    Ftp::login(c.clone(), password.map(str::to_string), 0, Arc::new(AtomicBool::new(false)))
}

/// Bytes that a text-mode transfer would change.
fn payload(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i * 31 + i / 7) as u8).chain(*b"\r\n\n\r").collect()
}

/// Everything the panes can ask of a server.
fn round_trip(s: &TestServer, conn: &Connection) {
    let mut ftp = login(conn, Some("secret pass")).map_err(|e| format!("{e:?}")).unwrap();
    assert_eq!(ftp.home().unwrap(), "/");
    let (root, local) = (&s.root, &s.local);
    let mut nothing = || {};

    ftp.mkdir("/dir with space").unwrap();
    let data = payload(3 * 1024 * 1024);
    let name = "-odd nàme [1] ü.bin";
    std::fs::write(local.join(name), &data).unwrap();
    let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    File::options().write(true).open(local.join(name)).unwrap().set_modified(old).unwrap();
    let remote = format!("/dir with space/{name}");
    ftp.put(&local.join(name), &remote, false, false, &mut nothing).unwrap();
    assert_eq!(std::fs::read(root.join("dir with space").join(name)).unwrap(), data);

    std::fs::write(local.join("empty"), "").unwrap();
    ftp.put(&local.join("empty"), "/dir with space/empty", false, false, &mut nothing).unwrap();
    std::fs::write(root.join("dir with space/.hidden"), "h").unwrap();

    let mut names: Vec<(String, u64, bool)> = ftp.list("/dir with space").unwrap().into_iter().map(|e| (e.name, e.size, e.is_dir)).collect();
    names.sort();
    assert_eq!(names, [(name.to_string(), data.len() as u64, false), (".hidden".to_string(), 1, false), ("empty".to_string(), 0, false)]);
    let e = ftp.stat(&remote).unwrap().unwrap();
    assert_eq!((e.name.as_str(), e.size), (name, data.len() as u64));
    assert!(ftp.stat("/dir with space/nothing").unwrap().is_none());

    let back = local.join("back.bin");
    ftp.get(&remote, &back, false, false, &mut nothing).unwrap();
    assert_eq!(std::fs::read(&back).unwrap(), data);
    let time = |p: &Path| std::fs::metadata(p).unwrap().modified().unwrap().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();
    assert_eq!(time(&back), 1_700_000_000, "the date comes along both ways");

    // A part that got there is carried on, not sent again: the first bytes are left as they are.
    let mut part = data[..1000].to_vec();
    part[0] ^= 0xff;
    std::fs::write(&back, &part).unwrap();
    ftp.get(&remote, &back, false, true, &mut nothing).unwrap();
    let got = std::fs::read(&back).unwrap();
    assert!(got.len() == data.len() && got[0] == part[0] && got[1..] == data[1..], "resumed download");
    std::fs::write(root.join("part.bin"), &part).unwrap();
    ftp.put(&local.join(name), "/part.bin", false, true, &mut nothing).unwrap();
    let got = std::fs::read(root.join("part.bin")).unwrap();
    assert!(got.len() == data.len() && got[0] == part[0] && got[1..] == data[1..], "resumed upload");
    // Without resume it's sent whole.
    ftp.put(&local.join(name), "/part.bin", false, false, &mut nothing).unwrap();
    assert_eq!(std::fs::read(root.join("part.bin")).unwrap(), data);

    // A refused download leaves the local file alone.
    std::fs::write(local.join("kept"), "mine").unwrap();
    assert!(ftp.get("/no such file", &local.join("kept"), false, false, &mut nothing).is_err());
    assert_eq!(std::fs::read_to_string(local.join("kept")).unwrap(), "mine");

    ftp.rename("/part.bin", "/dir with space/renamed.bin").unwrap();
    ftp.chmod("/dir with space/renamed.bin", 0o600, false).unwrap();
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(std::fs::metadata(root.join("dir with space/renamed.bin")).unwrap().permissions().mode() & 0o777, 0o600);

    let tree = local.join("tree");
    std::fs::create_dir_all(tree.join("sub dir/deeper")).unwrap();
    std::fs::write(tree.join("a.txt"), "a").unwrap();
    std::fs::write(tree.join("sub dir/deeper/.b"), "bee").unwrap();
    ftp.put(&tree, "/tree", true, false, &mut nothing).unwrap();
    // Sending a folder that's there already merges into it.
    ftp.put(&tree, "/tree", true, false, &mut nothing).unwrap();
    ftp.get("/tree", &local.join("copy"), true, false, &mut nothing).unwrap();
    assert_eq!(std::fs::read_to_string(local.join("copy/sub dir/deeper/.b")).unwrap(), "bee");
    assert_eq!(std::fs::read_to_string(local.join("copy/a.txt")).unwrap(), "a");
    ftp.chmod("/tree", 0o640, true).unwrap();
    ftp.remove("/tree", true).unwrap();
    assert!(!root.join("tree").exists());
    ftp.remove("/dir with space/empty", false).unwrap();
    assert!(!root.join("dir with space/empty").exists());

    assert!(ftp.mkdir("/a\r\nDELE /x").is_err(), "a line break would start another command");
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
    assert!(!login(&c, Some("secret pass")).ok().unwrap().mlst, "the server offers no MLSD");
    round_trip(&s, &c);
}

#[test]
fn ftps_explicit() {
    let Some(s) = server("explicit", &["--tls", "explicit"], false) else { return };
    round_trip(&s, &s.connection(Protocol::Ftps));
    // A plain FTP connection to a server that insists on TLS is refused, not downgraded.
    assert!(login(&s.connection(Protocol::Ftp), Some("secret pass")).is_err());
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
fn ftps_refuses_an_untrusted_certificate() {
    let Some(s) = server("stranger", &["--tls", "explicit"], true) else { return };
    let Err(OpenError::Failed(why)) = login(&s.connection(Protocol::Ftps), Some("secret pass")) else { panic!("an untrusted certificate must fail") };
    assert!(why.contains("certificate"), "{why}");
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
    assert!(matches!(next(&session), Reply::Started(i) if i == id));
    assert!(matches!(next(&session), Reply::Done(i, None) if i == id));
    assert_eq!(std::fs::read_to_string(to).unwrap(), "hello");
    session.send(Request::Remove("/missing".into(), false));
    assert!(matches!(next(&session), Reply::Done(_, Some(e)) if e.starts_with("550")));
}

#[test]
fn a_lost_connection_is_made_again() {
    let Some(s) = server("lost", &[], false) else { return };
    let mut ftp = login(&s.connection(Protocol::Ftp), Some("secret pass")).ok().unwrap();
    ftp.control.broken = true;
    assert!(ftp.list("/").is_ok() && !ftp.control.broken && !ftp.dead());
}

#[test]
fn a_disconnected_session_starts_nothing() {
    let Some(s) = server("stopped", &[], false) else { return };
    std::fs::write(s.root.join("file"), "theirs").unwrap();
    std::fs::write(s.local.join("file"), "mine").unwrap();
    let mut ftp = login(&s.connection(Protocol::Ftp), Some("secret pass")).ok().unwrap();
    ftp.stop.store(true, Ordering::Relaxed);
    assert!(ftp.get("/file", &s.local.join("file"), false, false, &mut || {}).is_err());
    assert_eq!(std::fs::read_to_string(s.local.join("file")).unwrap(), "mine");
}

#[test]
fn reads_the_current_folder() {
    assert_eq!(quoted(r#""/home/me" is the current directory"#).as_deref(), Some("/home/me"));
    assert_eq!(quoted(r#""/a ""b""" x"#).as_deref(), Some(r#"/a "b""#));
    assert!(quoted("none").is_none());
}
