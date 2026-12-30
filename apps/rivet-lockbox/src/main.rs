//! Rivet Lockbox: Rivetsoft's own keyring. With no arguments (or `serve`) it's the daemon that
//! answers as the freedesktop Secret Service; `status` and `lock` talk to a running one. The
//! design is docs/keyring.md.

mod handoff;
mod import;
mod keyring;
mod portal;
mod prompt;
mod service;
mod settings;
mod transport;

use futures_lite::StreamExt;
use rivet_lockbox_store::Store;
use service::{BASE, OWN_NAME, OWN_PATH, OwnObj, SECRETS, ServiceObj, Shared};
use std::process::ExitCode;
use std::sync::Arc;
use zbus::fdo::{RequestNameFlags, RequestNameReply};

const USAGE: &str = "Usage: rivet-lockbox [serve | status | lock | import]

  serve    Run the keyring (what the session starts)
  status   Show whether it answers as the Secret Service, and each collection
  lock     Lock every collection
  import   Copy every password from the keyring that answers now into Rivet Lockbox";

fn main() -> ExitCode {
    rivet_lockbox_store::harden_process();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        None | Some("serve") => zbus::block_on(serve()),
        Some("status") => zbus::block_on(status()),
        Some("lock") => zbus::block_on(lock()),
        Some("import") => zbus::block_on(import()),
        // Run by pam_rivet_lockbox.so as the person, with passwords on standard input.
        Some("login") => data_dir().and_then(handoff::login),
        Some("rewrap") => data_dir().and_then(handoff::rewrap),
        Some("--version" | "version") => {
            println!("rivet-lockbox {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("--help" | "-h" | "help") => {
            println!("{USAGE}");
            Ok(())
        }
        Some(other) => Err(format!("unknown command {other}\n\n{USAGE}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-lockbox: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Where the collection files are: `$XDG_DATA_HOME/rivet-lockbox`.
fn data_dir() -> Result<std::path::PathBuf, String> {
    let data = std::env::var_os("XDG_DATA_HOME").map(std::path::PathBuf::from).filter(|p| p.is_absolute()).or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".local/share"))).ok_or("HOME isn't set")?;
    Ok(data.join("rivet-lockbox"))
}

/// The keyring whose passwords Rivet Lockbox would hide by answering for them: another one with
/// files in the data folder (only that they're there; never what's in them) while Rivet Lockbox
/// has no collection of its own. `ours` is Rivet Lockbox's own folder.
fn waits_for(ours: &std::path::Path) -> Option<&'static str> {
    let has = |dir: &std::path::Path, ext: &str| std::fs::read_dir(dir).is_ok_and(|d| d.flatten().any(|e| e.file_name().to_string_lossy().ends_with(ext)));
    if has(ours, ".lockbox") {
        return None;
    }
    let data = ours.parent()?;
    [("keyrings", ".keyring", "GNOME Keyring"), ("kwalletd", ".kwl", "KWallet")].into_iter().find(|(dir, ext, _)| has(&data.join(dir), ext)).map(|(.., name)| name)
}

async fn serve() -> Result<(), String> {
    let store = Store::open(data_dir()?).map_err(|e| format!("can't open the keyring folder: {e}"))?;
    let (keyring, problems) = keyring::Keyring::load(store).map_err(|e| format!("can't read the keyring folder: {e}"))?;
    for p in problems {
        eprintln!("rivet-lockbox: left alone, can't be read: {p}");
    }
    let shared = Shared::new(keyring, settings::Settings::load());
    let conn = zbus::connection::Builder::session().map_err(|e| e.to_string())?.build().await.map_err(|e| format!("can't reach the session bus: {e}"))?;
    let server = conn.object_server();
    server.at(BASE, ServiceObj { shared: shared.clone() }).await.map_err(|e| e.to_string())?;
    server.at(OWN_PATH, OwnObj { shared: shared.clone() }).await.map_err(|e| e.to_string())?;
    server.at(portal::PATH, portal::PortalObj { shared: shared.clone() }).await.map_err(|e| e.to_string())?;
    service::sync(&conn, &shared).await;
    // The Secret Service's name first, so the first Status after starting for OWN_NAME (bus
    // activation) already says who answers. A second copy gives it back when it exits.
    take_secrets(&conn, &shared).await;
    match conn.request_name_with_flags(OWN_NAME, RequestNameFlags::DoNotQueue.into()).await {
        Ok(RequestNameReply::PrimaryOwner) => {}
        _ => return Err("Rivet Lockbox is already running in this session".into()),
    }
    let watch = watch_names(conn.clone(), shared.clone());
    conn.executor().spawn(watch, "rivet-lockbox names").detach();
    let suspend = watch_suspend(conn.clone(), shared.clone());
    conn.executor().spawn(suspend, "rivet-lockbox suspend").detach();
    // The session bus going away ends the session (dbus-run-session, a logout without systemd):
    // the stream ends when the connection closes, and the daemon goes with it.
    let mut messages = zbus::MessageStream::from(&conn);
    while messages.next().await.is_some() {}
    eprintln!("rivet-lockbox: the session bus went away, so Rivet Lockbox stops");
    Ok(())
}

/// Asks for org.freedesktop.secrets without queueing behind anyone. When another program has
/// it, this one says which and serves only its own name until that program leaves. It leaves
/// the name alone while another keyring keeps passwords here, Rivet Lockbox has none of its own
/// yet (`waits_for`) and that keyring is running or can be started, so taking it never hides
/// them; an import ends that.
async fn take_secrets(conn: &zbus::Connection, shared: &Arc<Shared>) {
    if let Some(keyring) = data_dir().ok().and_then(|d| waits_for(&d))
        && let owner = owner_of(conn, SECRETS).await
        && (!owner.is_empty() || activatable(conn, SECRETS).await)
    {
        eprintln!("rivet-lockbox: {keyring} keeps passwords here and Rivet Lockbox has none yet, so it serves only {OWN_NAME} until they're imported");
        *shared.serving.lock().unwrap_or_else(|e| e.into_inner()) = (false, if owner.is_empty() { keyring.to_string() } else { owner });
        return;
    }
    let got = matches!(conn.request_name_with_flags(SECRETS, RequestNameFlags::DoNotQueue.into()).await, Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner));
    let other = if got { String::new() } else { owner_of(conn, SECRETS).await };
    if !got {
        eprintln!("rivet-lockbox: {} already answers as the Secret Service, so Rivet Lockbox serves only {OWN_NAME} until it stops", if other.is_empty() { "another program" } else { &other });
    }
    *shared.serving.lock().unwrap_or_else(|e| e.into_inner()) = (got, other);
}

/// Whether the bus can start a program for a name (its activation file is installed).
async fn activatable(conn: &zbus::Connection, name: &str) -> bool {
    let Ok(proxy) = zbus::fdo::DBusProxy::new(conn).await else { return false };
    proxy.list_activatable_names().await.is_ok_and(|names| names.iter().any(|n| n.as_str() == name))
}

/// The process name of whoever owns a bus name.
async fn owner_of(conn: &zbus::Connection, name: &str) -> String {
    let Ok(proxy) = zbus::fdo::DBusProxy::new(conn).await else { return String::new() };
    let Ok(bus_name) = zbus::names::BusName::try_from(name) else { return String::new() };
    match proxy.get_connection_unix_process_id(bus_name).await {
        Ok(pid) => std::fs::read_to_string(format!("/proc/{pid}/comm")).map(|s| s.trim().to_string()).unwrap_or_default(),
        Err(_) => String::new(),
    }
}

/// Ends what clients that leave the bus had open, and takes org.freedesktop.secrets when the
/// program that had it goes.
async fn watch_names(conn: zbus::Connection, shared: Arc<Shared>) {
    let Ok(proxy) = zbus::fdo::DBusProxy::new(&conn).await else { return };
    let Ok(mut changes) = proxy.receive_name_owner_changed().await else { return };
    while let Some(change) = changes.next().await {
        let Ok(args) = change.args() else { continue };
        if args.new_owner().is_some() {
            continue;
        }
        let name = args.name().to_string();
        if name == SECRETS {
            if !shared.serving.lock().unwrap_or_else(|e| e.into_inner()).0 {
                take_secrets(&conn, &shared).await;
            }
        } else if name.starts_with(':') {
            shared.forget(&conn, &name).await;
        }
    }
}

/// Locks every collection before the computer suspends, when the settings say so.
async fn watch_suspend(conn: zbus::Connection, shared: Arc<Shared>) {
    let Ok(system) = zbus::Connection::system().await else { return };
    let Ok(proxy) = zbus::Proxy::new(&system, "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager").await else { return };
    let Ok(mut signals) = proxy.receive_signal("PrepareForSleep").await else { return };
    while let Some(msg) = signals.next().await {
        if msg.body().deserialize::<bool>().unwrap_or(false) && shared.settings.lock().unwrap_or_else(|e| e.into_inner()).lock_on_suspend {
            service::lock_all(&conn, &shared).await;
        }
    }
}

async fn own_proxy(conn: &zbus::Connection) -> Result<zbus::Proxy<'_>, String> {
    zbus::Proxy::new(conn, OWN_NAME, OWN_PATH, OWN_NAME).await.map_err(|e| e.to_string())
}

async fn status() -> Result<(), String> {
    let conn = zbus::Connection::session().await.map_err(|e| format!("can't reach the session bus: {e}"))?;
    let proxy = own_proxy(&conn).await?;
    let (serving, other, cols): (bool, String, Vec<(String, String, bool)>) = match proxy.call("Status", &()).await {
        Ok(s) => s,
        Err(_) => {
            let owner = owner_of(&conn, SECRETS).await;
            return Err(if owner.is_empty() { "Rivet Lockbox isn't running, and nothing answers as the Secret Service".into() } else { format!("Rivet Lockbox isn't running; {owner} answers as the Secret Service") });
        }
    };
    if serving {
        println!("Rivet Lockbox answers as the Secret Service.");
    } else {
        println!("{} answers as the Secret Service, not Rivet Lockbox.", if other.is_empty() { "Another program" } else { &other });
    }
    for (id, label, locked) in cols {
        println!("{id}\t{label}\t{}", if locked { "locked" } else { "unlocked" });
    }
    Ok(())
}

async fn import() -> Result<(), String> {
    let conn = zbus::Connection::session().await.map_err(|e| format!("can't reach the session bus: {e}"))?;
    let (added, skipped): (u32, u32) = own_proxy(&conn).await?.call("Import", &()).await.map_err(|e| match e {
        zbus::Error::MethodError(_, Some(why), _) => why,
        e => e.to_string(),
    })?;
    println!("Imported {added}, skipped {skipped} already here");
    Ok(())
}

async fn lock() -> Result<(), String> {
    let conn = zbus::Connection::session().await.map_err(|e| format!("can't reach the session bus: {e}"))?;
    let locked: Vec<String> = own_proxy(&conn).await?.call("Lock", &()).await.map_err(|_| "Rivet Lockbox isn't running".to_string())?;
    println!("Locked: {}", if locked.is_empty() { "nothing was unlocked".to_string() } else { locked.join(", ") });
    Ok(())
}
