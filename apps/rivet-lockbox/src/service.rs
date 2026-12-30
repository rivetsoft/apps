//! The Secret Service on the bus: the service, collection, item, session and prompt objects of
//! the freedesktop Secret Service API (version 0.2), at the spec's paths, and Rivet Lockbox's own
//! interface. Every call is turned into a `Keyring` operation; anything that needs a password
//! goes through a prompt, which runs on a thread of its own.

use crate::keyring::{Fail, Keyring, SESSION};
use crate::prompt::{self, Kind, Prompter};
use crate::transport::{self, Transport};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{ObjectPath, OwnedFd, OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, interface};
use zeroize::Zeroizing;

pub const BASE: &str = "/org/freedesktop/secrets";
pub const SECRETS: &str = "org.freedesktop.secrets";
pub const OWN_NAME: &str = "org.rivetsoft.Lockbox1";
pub const OWN_PATH: &str = "/org/rivetsoft/Lockbox1";

/// The Secret type: session, parameters, value, content type.
pub type Secret = (OwnedObjectPath, Vec<u8>, Vec<u8>, String);

/// The errors the Secret Service answers with, and D-Bus's own through `ZBus`.
#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.freedesktop.Secret.Error")]
pub enum Error {
    #[zbus(error)]
    ZBus(zbus::Error),
    IsLocked(String),
    NoSession(String),
    NoSuchObject(String),
}

impl From<Fail> for Error {
    fn from(f: Fail) -> Self {
        match f {
            Fail::IsLocked => Error::IsLocked("unlock it first".into()),
            Fail::NoSuchObject => Error::NoSuchObject("no such item or collection".into()),
            Fail::Invalid(what) => fdo(zbus::fdo::Error::InvalidArgs(what.into())),
            f => fdo(zbus::fdo::Error::Failed(f.to_string())),
        }
    }
}

fn fdo(e: zbus::fdo::Error) -> Error {
    Error::ZBus(zbus::Error::FDO(Box::new(e)))
}

type Result<T> = std::result::Result<T, Error>;

fn root() -> OwnedObjectPath {
    OwnedObjectPath::try_from("/").expect("/ is a path")
}

fn path(s: String) -> OwnedObjectPath {
    OwnedObjectPath::try_from(s).expect("ids are path-safe")
}

pub fn collection_path(id: &str) -> OwnedObjectPath {
    path(format!("{BASE}/collection/{id}"))
}

pub fn item_path(id: &str, item: u32) -> OwnedObjectPath {
    path(format!("{BASE}/collection/{id}/{item}"))
}

fn alias_path(name: &str) -> OwnedObjectPath {
    path(format!("{BASE}/aliases/{name}"))
}

/// What an object path names.
#[derive(Debug, PartialEq, Eq)]
enum Target {
    Collection(String),
    Item(String, u32),
}

fn target(k: &Keyring, p: &str) -> Option<Target> {
    let rest = p.strip_prefix(BASE)?;
    let (id, item) = if let Some(rest) = rest.strip_prefix("/collection/") {
        match rest.split_once('/') {
            Some((id, n)) => (id.to_string(), Some(n.parse::<u32>().ok()?)),
            None => (rest.to_string(), None),
        }
    } else {
        let rest = rest.strip_prefix("/aliases/")?;
        let (name, n) = rest.split_once('/').map(|(a, n)| (a, Some(n))).unwrap_or((rest, None));
        (k.alias(name)?.to_string(), n.map(|n| n.parse::<u32>()).transpose().ok()?)
    };
    let c = k.get(&id)?;
    match item {
        Some(n) if c.has_item(n) => Some(Target::Item(id, n)),
        Some(_) => None,
        None => Some(Target::Collection(id)),
    }
}

struct Session {
    owner: String,
    transport: Transport,
}

/// A prompt waiting for its Prompt call, or running.
struct PendingPrompt {
    owner: String,
    job: Job,
    /// Whether Prompt was called.
    started: bool,
    /// The prompter while it runs, so Dismiss can stop it.
    running: Option<prompt::Stop>,
    dismissed: bool,
}

#[derive(Clone)]
enum Job {
    /// Collections to unlock, and the objects the caller asked for, which the result lists.
    Unlock {
        collections: Vec<String>,
        objects: Vec<OwnedObjectPath>,
    },
    Create {
        label: String,
        alias: String,
    },
    /// A new password for a collection.
    Change {
        collection: String,
    },
}

/// Everything the objects share.
pub struct Shared {
    keyring: Mutex<Keyring>,
    sessions: Mutex<HashMap<String, Session>>,
    prompts: Mutex<HashMap<String, PendingPrompt>>,
    /// The paths of the collection, alias and item objects on the bus, and the collection each
    /// stands for.
    objects: Mutex<BTreeMap<String, (String, Option<u32>)>>,
    next: AtomicU64,
    /// Wrong passwords in a row, for waiting longer before the next try.
    failures: Mutex<u32>,
    /// Whether this daemon owns org.freedesktop.secrets, and who does when it doesn't.
    pub serving: Mutex<(bool, String)>,
    pub settings: Mutex<crate::settings::Settings>,
    /// The registered prompter agent: its bus name and object path.
    prompter: Mutex<Option<(String, String)>>,
}

impl Shared {
    pub fn new(keyring: Keyring, settings: crate::settings::Settings) -> Arc<Self> {
        Arc::new(Self { keyring: Mutex::new(keyring), sessions: Mutex::default(), prompts: Mutex::default(), objects: Mutex::default(), next: AtomicU64::new(1), failures: Mutex::new(0), serving: Mutex::new((false, String::new())), settings: Mutex::new(settings), prompter: Mutex::default() })
    }

    pub fn keyring(&self) -> MutexGuard<'_, Keyring> {
        self.keyring.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn agent(&self, conn: &Connection) -> Option<prompt::Agent> {
        let p = self.prompter.lock().unwrap_or_else(|e| e.into_inner()).clone()?;
        Some(prompt::Agent { conn: conn.clone(), name: p.0, path: p.1 })
    }

    fn next(&self) -> u64 {
        self.next.fetch_add(1, Ordering::Relaxed)
    }

    /// Decodes a secret sent by `sender` in one of its own sessions.
    fn decode(&self, sender: &str, secret: &Secret) -> Result<Zeroizing<Vec<u8>>> {
        let sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        let s = sessions.get(secret.0.as_str()).filter(|s| s.owner == sender).ok_or_else(|| Error::NoSession("open a session first".into()))?;
        s.transport.decode(&secret.1, &secret.2).ok_or_else(|| fdo(zbus::fdo::Error::InvalidArgs("the secret doesn't decode in its session".into())))
    }

    fn encode(&self, sender: &str, session: &str, secret: &[u8], content_type: &str) -> Result<Secret> {
        let sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        let s = sessions.get(session).filter(|s| s.owner == sender).ok_or_else(|| Error::NoSession("open a session first".into()))?;
        let (params, value) = s.transport.encode(secret);
        Ok((path(session.to_string()), params, value, content_type.to_string()))
    }

    /// Ends what a client that left the bus had open.
    pub async fn forget(&self, conn: &Connection, name: &str) {
        let server = conn.object_server();
        {
            let mut prompter = self.prompter.lock().unwrap_or_else(|e| e.into_inner());
            if prompter.as_ref().is_some_and(|p| p.0 == name) {
                *prompter = None;
            }
        }
        let gone: Vec<String> = {
            let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
            let gone: Vec<String> = sessions.iter().filter(|(_, s)| s.owner == name).map(|(p, _)| p.clone()).collect();
            gone.iter().for_each(|p| {
                sessions.remove(p);
            });
            gone
        };
        for p in gone {
            let _ = server.remove::<SessionObj, _>(p.as_str()).await;
        }
        let prompts: Vec<(String, Option<prompt::Stop>)> = {
            let mut prompts = self.prompts.lock().unwrap_or_else(|e| e.into_inner());
            let gone: Vec<String> = prompts.iter().filter(|(_, p)| p.owner == name).map(|(k, _)| k.clone()).collect();
            gone.into_iter().filter_map(|k| prompts.remove(&k).map(|p| (k, p.running))).collect()
        };
        for (p, running) in prompts {
            stop(running).await;
            let _ = server.remove::<PromptObj, _>(p.as_str()).await;
        }
    }
}

/// Stops a running prompter: the program is ended, the agent told to take the question away.
async fn stop(running: Option<prompt::Stop>) {
    match running {
        // SAFETY: a signal to the prompter this daemon started and hasn't reaped yet.
        Some(prompt::Stop::Pid(pid)) => unsafe {
            libc::kill(pid as i32, libc::SIGTERM);
        },
        Some(prompt::Stop::Agent(a, id)) => a.cancel(&id).await,
        None => {}
    }
}

/// Puts the collection, alias and item objects on the bus as the keyring has them, and takes
/// away those that are gone.
pub async fn sync(conn: &Connection, shared: &Arc<Shared>) {
    let server = conn.object_server();
    let want: BTreeMap<String, (String, Option<u32>)> = {
        let k = shared.keyring();
        let mut want = BTreeMap::new();
        for id in k.ids() {
            want.insert(collection_path(&id).to_string(), (id.clone(), None));
            for n in k.get(&id).map(|c| c.item_ids()).unwrap_or_default() {
                want.insert(item_path(&id, n).to_string(), (id.clone(), Some(n)));
            }
        }
        for (name, id) in k.aliases() {
            want.insert(alias_path(name).to_string(), (id.clone(), None));
        }
        want
    };
    let have = std::mem::take(&mut *shared.objects.lock().unwrap_or_else(|e| e.into_inner()));
    for (p, what) in &have {
        if want.get(p) != Some(what) {
            match what.1 {
                Some(_) => drop(server.remove::<ItemObj, _>(p.as_str()).await),
                None => drop(server.remove::<CollectionObj, _>(p.as_str()).await),
            }
        }
    }
    for (p, (id, item)) in &want {
        if have.get(p) == Some(&(id.clone(), *item)) {
            continue;
        }
        let _ = match item {
            Some(n) => server.at(p.as_str(), ItemObj { shared: shared.clone(), id: id.clone(), item: *n }).await,
            None => server.at(p.as_str(), CollectionObj { shared: shared.clone(), id: id.clone() }).await,
        };
    }
    *shared.objects.lock().unwrap_or_else(|e| e.into_inner()) = want;
}

/// Tells clients that collections were locked or unlocked: the Locked property of each and of
/// its items changed, and so did what an item shows.
pub async fn announce(conn: &Connection, shared: &Arc<Shared>, ids: &[String]) {
    let server = conn.object_server();
    let objects = shared.objects.lock().unwrap_or_else(|e| e.into_inner()).clone();
    for (p, (id, item)) in objects {
        if !ids.contains(&id) {
            continue;
        }
        match item {
            Some(_) => {
                if let Ok(r) = server.interface::<_, ItemObj>(p.as_str()).await {
                    let o = r.get().await;
                    let e = r.signal_emitter();
                    let _ = o.locked_changed(e).await;
                    let _ = o.label_changed(e).await;
                    let _ = o.attributes_changed(e).await;
                }
            }
            None => {
                if let Ok(r) = server.interface::<_, CollectionObj>(p.as_str()).await {
                    let o = r.get().await;
                    let _ = o.locked_changed(r.signal_emitter()).await;
                    let _ = o.items_changed(r.signal_emitter()).await;
                    let _ = o.label_changed(r.signal_emitter()).await;
                }
            }
        }
    }
    if let Ok(e) = SignalEmitter::new(conn, BASE) {
        for id in ids {
            let _ = ServiceObj::collection_changed(&e, collection_path(id).as_ref()).await;
        }
    }
}

/// Locks every collection: for suspend, the screen locking, and Lock Now.
pub async fn lock_all(conn: &Connection, shared: &Arc<Shared>) -> Vec<String> {
    let locked: Vec<String> = {
        let mut k = shared.keyring();
        k.unlocked().into_iter().filter(|id| k.lock(id).unwrap_or(false)).collect()
    };
    announce(conn, shared, &locked).await;
    locked
}

/// The name of the program behind a bus name, for the prompt: its process's name.
async fn app_name(conn: &Connection, sender: &str) -> String {
    let Ok(proxy) = zbus::fdo::DBusProxy::new(conn).await else { return String::new() };
    let Ok(name) = zbus::names::BusName::try_from(sender) else { return String::new() };
    match proxy.get_connection_unix_process_id(name).await {
        Ok(pid) => std::fs::read_to_string(format!("/proc/{pid}/comm")).map(|s| s.trim().to_string()).unwrap_or_default(),
        Err(_) => String::new(),
    }
}

fn sender(hdr: &Header<'_>) -> String {
    hdr.sender().map(|s| s.to_string()).unwrap_or_default()
}

pub struct ServiceObj {
    pub shared: Arc<Shared>,
}

impl ServiceObj {
    async fn new_prompt(&self, conn: &Connection, owner: String, job: Job) -> Result<OwnedObjectPath> {
        new_prompt(&self.shared, conn, owner, job).await
    }
}

/// A prompt object for `owner` to call Prompt on.
async fn new_prompt(shared: &Arc<Shared>, conn: &Connection, owner: String, job: Job) -> Result<OwnedObjectPath> {
    let p = path(format!("{BASE}/prompt/p{}", shared.next()));
    shared.prompts.lock().unwrap_or_else(|e| e.into_inner()).insert(p.to_string(), PendingPrompt { owner, job, started: false, running: None, dismissed: false });
    conn.object_server().at(p.as_str(), PromptObj { shared: shared.clone() }).await?;
    Ok(p)
}

#[interface(name = "org.freedesktop.Secret.Service")]
impl ServiceObj {
    async fn open_session(&self, algorithm: &str, input: OwnedValue, #[zbus(header)] hdr: Header<'_>, #[zbus(connection)] conn: &Connection) -> Result<(OwnedValue, OwnedObjectPath)> {
        let bytes: Vec<u8> = Vec::<u8>::try_from(input).unwrap_or_default();
        let (output, transport) = transport::open(algorithm, &bytes).map_err(|e| match e {
            transport::Refused::Unsupported => fdo(zbus::fdo::Error::NotSupported(format!("algorithm {algorithm} isn't supported"))),
            transport::Refused::BadInput => fdo(zbus::fdo::Error::InvalidArgs("unusable public key".into())),
        })?;
        let p = path(format!("{BASE}/session/s{}", self.shared.next()));
        self.shared.sessions.lock().unwrap_or_else(|e| e.into_inner()).insert(p.to_string(), Session { owner: sender(&hdr), transport });
        conn.object_server().at(p.as_str(), SessionObj { shared: self.shared.clone() }).await?;
        let output = if algorithm == transport::PLAIN { OwnedValue::from(zbus::zvariant::Str::from("")) } else { OwnedValue::try_from(Value::from(output)).map_err(zbus::Error::from)? };
        Ok((output, p))
    }

    async fn create_collection(&self, properties: HashMap<String, OwnedValue>, alias: String, #[zbus(header)] hdr: Header<'_>, #[zbus(connection)] conn: &Connection) -> Result<(OwnedObjectPath, OwnedObjectPath)> {
        if !alias.is_empty()
            && let Some(id) = self.shared.keyring().alias(&alias)
        {
            return Ok((collection_path(id), root()));
        }
        let label = properties.get("org.freedesktop.Secret.Collection.Label").and_then(|v| String::try_from(v.try_clone().ok()?).ok()).unwrap_or_default();
        let p = self.new_prompt(conn, sender(&hdr), Job::Create { label, alias }).await?;
        Ok((root(), p))
    }

    async fn search_items(&self, attributes: HashMap<String, String>) -> (Vec<OwnedObjectPath>, Vec<OwnedObjectPath>) {
        let wanted: Vec<(&str, &str)> = attributes.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (unlocked, locked) = self.shared.keyring().search(&wanted);
        let paths = |v: Vec<crate::keyring::Found>| v.into_iter().map(|(id, n)| item_path(&id, n)).collect();
        (paths(unlocked), paths(locked))
    }

    async fn unlock(&self, objects: Vec<OwnedObjectPath>, #[zbus(header)] hdr: Header<'_>, #[zbus(connection)] conn: &Connection) -> Result<(Vec<OwnedObjectPath>, OwnedObjectPath)> {
        let (mut done, mut waiting, mut collections) = (Vec::new(), Vec::new(), Vec::<String>::new());
        {
            let k = self.shared.keyring();
            for o in objects {
                let id = match target(&k, o.as_str()) {
                    Some(Target::Collection(id)) | Some(Target::Item(id, _)) => id,
                    None => continue,
                };
                if k.get(&id).is_some_and(|c| c.locked()) {
                    if !collections.contains(&id) {
                        collections.push(id);
                    }
                    waiting.push(o);
                } else {
                    done.push(o);
                }
            }
        }
        if collections.is_empty() {
            return Ok((done, root()));
        }
        let p = self.new_prompt(conn, sender(&hdr), Job::Unlock { collections, objects: waiting }).await?;
        Ok((done, p))
    }

    async fn lock(&self, objects: Vec<OwnedObjectPath>, #[zbus(connection)] conn: &Connection) -> Result<(Vec<OwnedObjectPath>, OwnedObjectPath)> {
        let mut locked = Vec::new();
        let mut ids = Vec::new();
        {
            let mut k = self.shared.keyring();
            for o in objects {
                let id = match target(&k, o.as_str()) {
                    Some(Target::Collection(id)) | Some(Target::Item(id, _)) => id,
                    None => continue,
                };
                if id == SESSION {
                    continue;
                }
                k.lock(&id)?;
                if !ids.contains(&id) {
                    ids.push(id);
                }
                locked.push(o);
            }
        }
        announce(conn, &self.shared, &ids).await;
        Ok((locked, root()))
    }

    async fn get_secrets(&self, items: Vec<OwnedObjectPath>, session: OwnedObjectPath, #[zbus(header)] hdr: Header<'_>) -> Result<HashMap<OwnedObjectPath, Secret>> {
        let who = sender(&hdr);
        let k = self.shared.keyring();
        let mut out = HashMap::new();
        for o in items {
            if let Some(Target::Item(id, n)) = target(&k, o.as_str())
                && let Some(item) = k.get(&id).and_then(|c| c.item(n))
            {
                out.insert(o, self.shared.encode(&who, session.as_str(), &item.secret, &item.content_type)?);
            }
        }
        Ok(out)
    }

    async fn read_alias(&self, name: &str) -> OwnedObjectPath {
        self.shared.keyring().alias(name).map(collection_path).unwrap_or_else(root)
    }

    async fn set_alias(&self, name: &str, collection: OwnedObjectPath, #[zbus(connection)] conn: &Connection) -> Result<()> {
        {
            let mut k = self.shared.keyring();
            let id = match collection.as_str() {
                "/" => None,
                p => match target(&k, p) {
                    Some(Target::Collection(id)) => Some(id),
                    _ => return Err(Fail::NoSuchObject.into()),
                },
            };
            k.set_alias(name, id.as_deref())?;
        }
        sync(conn, &self.shared).await;
        Ok(())
    }

    #[zbus(property)]
    async fn collections(&self) -> Vec<OwnedObjectPath> {
        self.shared.keyring().ids().iter().map(|id| collection_path(id)).collect()
    }

    #[zbus(signal)]
    async fn collection_created(emitter: &SignalEmitter<'_>, collection: ObjectPath<'_>) -> zbus::Result<()>;
    #[zbus(signal)]
    async fn collection_deleted(emitter: &SignalEmitter<'_>, collection: ObjectPath<'_>) -> zbus::Result<()>;
    #[zbus(signal)]
    pub async fn collection_changed(emitter: &SignalEmitter<'_>, collection: ObjectPath<'_>) -> zbus::Result<()>;
}

pub struct CollectionObj {
    shared: Arc<Shared>,
    id: String,
}

fn item_changed_signal(id: &str) -> String {
    collection_path(id).to_string()
}

#[interface(name = "org.freedesktop.Secret.Collection")]
impl CollectionObj {
    async fn delete(&self, #[zbus(connection)] conn: &Connection) -> Result<OwnedObjectPath> {
        self.shared.keyring().delete_collection(&self.id)?;
        sync(conn, &self.shared).await;
        if let Ok(e) = SignalEmitter::new(conn, BASE) {
            let _ = ServiceObj::collection_deleted(&e, collection_path(&self.id).as_ref()).await;
        }
        Ok(root())
    }

    async fn search_items(&self, attributes: HashMap<String, String>) -> Result<Vec<OwnedObjectPath>> {
        let wanted: Vec<(&str, &str)> = attributes.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        Ok(self.shared.keyring().search_in(&self.id, &wanted)?.into_iter().map(|n| item_path(&self.id, n)).collect())
    }

    async fn create_item(&self, properties: HashMap<String, OwnedValue>, secret: Secret, replace: bool, #[zbus(header)] hdr: Header<'_>, #[zbus(connection)] conn: &Connection) -> Result<(OwnedObjectPath, OwnedObjectPath)> {
        let value = self.shared.decode(&sender(&hdr), &secret)?;
        let label = properties.get("org.freedesktop.Secret.Item.Label").and_then(|v| String::try_from(v.try_clone().ok()?).ok()).unwrap_or_default();
        let mut attributes: Vec<(String, String)> = properties.get("org.freedesktop.Secret.Item.Attributes").and_then(|v| HashMap::<String, String>::try_from(v.try_clone().ok()?).ok()).unwrap_or_default().into_iter().collect();
        attributes.sort();
        let (n, new) = self.shared.keyring().create_item(&self.id, &label, attributes, value, &secret.3, replace)?;
        sync(conn, &self.shared).await;
        let p = item_path(&self.id, n);
        if let Ok(e) = SignalEmitter::new(conn, item_changed_signal(&self.id)) {
            let _ = if new { CollectionObj::item_created(&e, p.as_ref()).await } else { CollectionObj::item_changed(&e, p.as_ref()).await };
        }
        Ok((p, root()))
    }

    #[zbus(property)]
    async fn items(&self) -> Vec<OwnedObjectPath> {
        self.shared.keyring().get(&self.id).map(|c| c.item_ids()).unwrap_or_default().into_iter().map(|n| item_path(&self.id, n)).collect()
    }

    #[zbus(property)]
    async fn label(&self) -> String {
        self.shared.keyring().get(&self.id).map(|c| c.label().to_string()).unwrap_or_default()
    }

    #[zbus(property)]
    async fn set_label(&self, label: String) -> zbus::fdo::Result<()> {
        self.shared.keyring().set_label(&self.id, &label).map_err(|e| zbus::fdo::Error::Failed(e.to_string()))
    }

    #[zbus(property)]
    async fn locked(&self) -> bool {
        self.shared.keyring().get(&self.id).is_none_or(|c| c.locked())
    }

    #[zbus(property)]
    async fn created(&self) -> u64 {
        self.shared.keyring().get(&self.id).map(|c| c.created()).unwrap_or(0)
    }

    #[zbus(property)]
    async fn modified(&self) -> u64 {
        self.shared.keyring().get(&self.id).map(|c| c.modified()).unwrap_or(0)
    }

    #[zbus(signal)]
    async fn item_created(emitter: &SignalEmitter<'_>, item: ObjectPath<'_>) -> zbus::Result<()>;
    #[zbus(signal)]
    async fn item_deleted(emitter: &SignalEmitter<'_>, item: ObjectPath<'_>) -> zbus::Result<()>;
    #[zbus(signal)]
    async fn item_changed(emitter: &SignalEmitter<'_>, item: ObjectPath<'_>) -> zbus::Result<()>;
}

pub struct ItemObj {
    shared: Arc<Shared>,
    id: String,
    item: u32,
}

impl ItemObj {
    async fn changed(&self, conn: &Connection) {
        if let Ok(e) = SignalEmitter::new(conn, item_changed_signal(&self.id)) {
            let _ = CollectionObj::item_changed(&e, item_path(&self.id, self.item).as_ref()).await;
        }
    }
}

#[interface(name = "org.freedesktop.Secret.Item")]
impl ItemObj {
    async fn delete(&self, #[zbus(connection)] conn: &Connection) -> Result<OwnedObjectPath> {
        self.shared.keyring().delete_item(&self.id, self.item)?;
        sync(conn, &self.shared).await;
        if let Ok(e) = SignalEmitter::new(conn, item_changed_signal(&self.id)) {
            let _ = CollectionObj::item_deleted(&e, item_path(&self.id, self.item).as_ref()).await;
        }
        Ok(root())
    }

    /// One output, the Secret struct (a bare tuple would be four).
    async fn get_secret(&self, session: OwnedObjectPath, #[zbus(header)] hdr: Header<'_>) -> Result<(Secret,)> {
        let k = self.shared.keyring();
        let c = k.get(&self.id).ok_or(Fail::NoSuchObject)?;
        let item = c.item(self.item).ok_or(if c.locked() { Fail::IsLocked } else { Fail::NoSuchObject })?;
        Ok((self.shared.encode(&sender(&hdr), session.as_str(), &item.secret, &item.content_type)?,))
    }

    async fn set_secret(&self, secret: Secret, #[zbus(header)] hdr: Header<'_>, #[zbus(connection)] conn: &Connection) -> Result<()> {
        let value = self.shared.decode(&sender(&hdr), &secret)?;
        let content_type = secret.3.clone();
        self.shared.keyring().change_item(&self.id, self.item, move |i| {
            i.secret = value;
            i.content_type = content_type;
        })?;
        self.changed(conn).await;
        Ok(())
    }

    #[zbus(property)]
    async fn locked(&self) -> bool {
        self.shared.keyring().get(&self.id).is_none_or(|c| c.locked())
    }

    #[zbus(property)]
    async fn attributes(&self) -> HashMap<String, String> {
        self.shared.keyring().get(&self.id).and_then(|c| c.item(self.item)).map(|i| i.attributes.iter().cloned().collect()).unwrap_or_default()
    }

    #[zbus(property)]
    async fn set_attributes(&self, attributes: HashMap<String, String>) -> zbus::fdo::Result<()> {
        let mut attributes: Vec<(String, String)> = attributes.into_iter().collect();
        attributes.sort();
        self.shared.keyring().change_item(&self.id, self.item, move |i| i.attributes = attributes).map_err(|e| zbus::fdo::Error::Failed(e.to_string()))
    }

    #[zbus(property)]
    async fn label(&self) -> String {
        self.shared.keyring().get(&self.id).and_then(|c| c.item(self.item)).map(|i| i.label.clone()).unwrap_or_default()
    }

    #[zbus(property)]
    async fn set_label(&self, label: String) -> zbus::fdo::Result<()> {
        self.shared.keyring().change_item(&self.id, self.item, move |i| i.label = label).map_err(|e| zbus::fdo::Error::Failed(e.to_string()))
    }

    #[zbus(property)]
    async fn created(&self) -> u64 {
        self.shared.keyring().get(&self.id).and_then(|c| c.item(self.item)).map(|i| i.created).unwrap_or(0)
    }

    #[zbus(property)]
    async fn modified(&self) -> u64 {
        self.shared.keyring().get(&self.id).and_then(|c| c.item(self.item)).map(|i| i.modified).unwrap_or(0)
    }
}

pub struct SessionObj {
    shared: Arc<Shared>,
}

#[interface(name = "org.freedesktop.Secret.Session")]
impl SessionObj {
    async fn close(&self, #[zbus(header)] hdr: Header<'_>, #[zbus(connection)] conn: &Connection) -> Result<()> {
        let p = hdr.path().map(|p| p.to_string()).unwrap_or_default();
        let mine = {
            let mut sessions = self.shared.sessions.lock().unwrap_or_else(|e| e.into_inner());
            match sessions.get(&p) {
                Some(s) if s.owner == sender(&hdr) => sessions.remove(&p).is_some(),
                _ => false,
            }
        };
        if !mine {
            return Err(Error::NoSession("not your session".into()));
        }
        conn.object_server().remove::<SessionObj, _>(p.as_str()).await?;
        Ok(())
    }
}

pub struct PromptObj {
    shared: Arc<Shared>,
}

#[interface(name = "org.freedesktop.Secret.Prompt")]
impl PromptObj {
    async fn prompt(&self, _window_id: &str, #[zbus(header)] hdr: Header<'_>, #[zbus(connection)] conn: &Connection) -> Result<()> {
        let p = hdr.path().map(|p| p.to_string()).unwrap_or_default();
        let who = sender(&hdr);
        let job = {
            let mut prompts = self.shared.prompts.lock().unwrap_or_else(|e| e.into_inner());
            match prompts.get_mut(&p) {
                Some(pp) if pp.owner == who && !pp.started => {
                    pp.started = true;
                    pp.job.clone()
                }
                _ => return Err(fdo(zbus::fdo::Error::AccessDenied("not your prompt, or it's already showing".into()))),
            }
        };
        let app = app_name(conn, &who).await;
        let agent = self.shared.agent(conn);
        let shared = self.shared.clone();
        let conn = conn.clone();
        std::thread::spawn(move || run(shared, conn, p, job, app, agent));
        Ok(())
    }

    async fn dismiss(&self, #[zbus(header)] hdr: Header<'_>, #[zbus(connection)] conn: &Connection) -> Result<()> {
        let p = hdr.path().map(|p| p.to_string()).unwrap_or_default();
        let (waiting, running) = {
            let mut prompts = self.shared.prompts.lock().unwrap_or_else(|e| e.into_inner());
            match prompts.get_mut(&p) {
                Some(pp) if pp.owner == sender(&hdr) => {
                    pp.dismissed = true;
                    (!pp.started, pp.running.clone())
                }
                _ => return Ok(()),
            }
        };
        stop(running).await;
        // A prompt that never showed completes now; a running one completes when its thread
        // sees the prompter go.
        if waiting {
            let job = self.shared.prompts.lock().unwrap_or_else(|e| e.into_inner()).remove(&p).map(|pp| pp.job);
            if let Some(job) = job {
                complete(conn, &p, true, empty_result(&job)).await;
            }
        }
        Ok(())
    }

    #[zbus(signal)]
    async fn completed(emitter: &SignalEmitter<'_>, dismissed: bool, result: Value<'_>) -> zbus::Result<()>;
}

fn empty_result(job: &Job) -> OwnedValue {
    match job {
        Job::Unlock { .. } => OwnedValue::try_from(Value::from(Vec::<OwnedObjectPath>::new())).expect("an array of paths"),
        Job::Create { .. } => OwnedValue::try_from(Value::from(root().into_inner())).expect("a path"),
        Job::Change { .. } => OwnedValue::from(false),
    }
}

async fn complete(conn: &Connection, p: &str, dismissed: bool, result: OwnedValue) {
    if let Ok(e) = SignalEmitter::new(conn, p.to_string()) {
        let _ = PromptObj::completed(&e, dismissed, Value::from(result)).await;
    }
    let _ = conn.object_server().remove::<PromptObj, _>(p).await;
}

/// Makes sure the login collection is there and unlocked, asking the person when it isn't:
/// Some(whether it was unlocked or made now), or None when they said no. `id` names the
/// question for the prompter; `app` is who it's for.
pub(crate) fn open_login(shared: &Shared, conn: &Connection, agent: Option<prompt::Agent>, id: &str, app: &str) -> Option<bool> {
    let job = match shared.keyring().get(crate::keyring::LOGIN) {
        None => Job::Create { label: "Login".into(), alias: "default".into() },
        Some(c) if c.locked() => Job::Unlock { collections: vec![crate::keyring::LOGIN.to_string()], objects: Vec::new() },
        Some(_) => return Some(false),
    };
    let agent = agent.or_else(|| wait_for_agent(shared, conn));
    let mut pr = Prompter::start(agent, id)?;
    match work(shared, &mut pr, &job, app)? {
        Done::Unlocked(_) | Done::Created(_) => Some(true),
        Done::Changed => None,
    }
}

/// The unique name that owns a bus name, or empty.
pub(crate) async fn owner(conn: &Connection, name: &str) -> String {
    let Ok(proxy) = zbus::fdo::DBusProxy::new(conn).await else { return String::new() };
    let Ok(n) = zbus::names::BusName::try_from(name) else { return String::new() };
    proxy.get_name_owner(n).await.map(|o| o.to_string()).unwrap_or_default()
}

/// Started by an app's call at login, the daemon can be asked before Rivet Shell has registered:
/// it gets 3 seconds, unless a prompter program is set.
pub(crate) fn wait_for_agent(shared: &Shared, conn: &Connection) -> Option<prompt::Agent> {
    if prompt::program_set() {
        return None;
    }
    (0..30).find_map(|_| {
        std::thread::sleep(std::time::Duration::from_millis(100));
        shared.agent(conn)
    })
}

/// A prompt's work, on its own thread: ask, check, ask again after a wrong password, and finish
/// on the bus.
fn run(shared: Arc<Shared>, conn: Connection, p: String, job: Job, app: String, agent: Option<prompt::Agent>) {
    let agent = agent.or_else(|| wait_for_agent(&shared, &conn));
    let mut prompter = Prompter::start(agent, &p);
    if let Some(pr) = &prompter {
        let mut prompts = shared.prompts.lock().unwrap_or_else(|e| e.into_inner());
        match prompts.get_mut(&p) {
            Some(pp) if !pp.dismissed => pp.running = Some(pr.stop()),
            _ => prompter = None,
        }
    }
    let outcome = prompter.as_mut().and_then(|pr| work(&shared, pr, &job, &app));
    drop(prompter);
    shared.prompts.lock().unwrap_or_else(|e| e.into_inner()).remove(&p);
    zbus::block_on(async {
        let (dismissed, result) = match outcome {
            None => (true, empty_result(&job)),
            Some(Done::Unlocked(ids)) => {
                sync(&conn, &shared).await;
                announce(&conn, &shared, &ids).await;
                let Job::Unlock { objects, .. } = &job else { unreachable!() };
                (false, OwnedValue::try_from(Value::from(objects.clone())).expect("an array of paths"))
            }
            Some(Done::Created(id)) => {
                sync(&conn, &shared).await;
                if let Ok(e) = SignalEmitter::new(&conn, BASE) {
                    let _ = ServiceObj::collection_created(&e, collection_path(&id).as_ref()).await;
                }
                (false, OwnedValue::try_from(Value::from(collection_path(&id).into_inner())).expect("a path"))
            }
            Some(Done::Changed) => (false, OwnedValue::from(true)),
        };
        complete(&conn, &p, dismissed, result).await;
    });
}

enum Done {
    Unlocked(Vec<String>),
    Created(String),
    Changed,
}

fn work(shared: &Shared, pr: &mut Prompter, job: &Job, app: &str) -> Option<Done> {
    match job {
        Job::Unlock { collections, .. } => {
            let mut unlocked = Vec::new();
            for id in collections {
                let label = shared.keyring().get(id).map(|c| c.label().to_string())?;
                let mut wrong = false;
                loop {
                    if !shared.keyring().get(id).is_some_and(|c| c.locked()) {
                        break;
                    }
                    let answer = pr.ask(Kind::Unlock, &label, app, wrong)?;
                    match try_unlock(shared, id, &answer.password) {
                        Ok(()) => break,
                        Err(Fail::WrongPassword) => wrong = true,
                        Err(e) => {
                            eprintln!("rivet-lockbox: can't unlock {id}: {e}");
                            return None;
                        }
                    }
                }
                unlocked.push(id.clone());
            }
            Some(Done::Unlocked(unlocked))
        }
        Job::Create { label, alias } => {
            // The collection libsecret asks for first becomes the login one, called Login.
            let makes_login = (alias == "default" || alias == crate::keyring::LOGIN) && shared.keyring().get(crate::keyring::LOGIN).is_none();
            let answer = pr.ask(Kind::Create, if makes_login { "Login" } else { label }, app, false)?;
            match shared.keyring().create_collection(label, alias, &answer.password) {
                Ok(id) => Some(Done::Created(id)),
                Err(e) => {
                    eprintln!("rivet-lockbox: can't make a collection: {e}");
                    None
                }
            }
        }
        Job::Change { collection } => {
            let label = shared.keyring().get(collection).map(|c| c.label().to_string())?;
            let store = shared.keyring().store().clone();
            let mut wrong = false;
            loop {
                let answer = pr.ask(Kind::Change, &label, app, wrong)?;
                let new = answer.new_password.as_ref()?;
                std::thread::sleep(prompt::backoff(*shared.failures.lock().unwrap_or_else(|e| e.into_inner())));
                match crate::keyring::change_password(&store, collection, &answer.password, new) {
                    Ok(key) => {
                        shared.keyring().rekey(collection, key);
                        *shared.failures.lock().unwrap_or_else(|e| e.into_inner()) = 0;
                        return Some(Done::Changed);
                    }
                    Err(Fail::WrongPassword) => {
                        *shared.failures.lock().unwrap_or_else(|e| e.into_inner()) += 1;
                        wrong = true;
                    }
                    Err(e) => {
                        eprintln!("rivet-lockbox: can't change the password of {collection}: {e}");
                        return None;
                    }
                }
            }
        }
    }
}

/// Unlocks with a password, waiting first after wrong ones in a row. Argon2id runs without the
/// keyring's lock held, so other clients go on meanwhile.
pub fn try_unlock(shared: &Shared, id: &str, password: &[u8]) -> std::result::Result<(), Fail> {
    std::thread::sleep(prompt::backoff(*shared.failures.lock().unwrap_or_else(|e| e.into_inner())));
    let store = shared.keyring().store().clone();
    match crate::keyring::open_with_password(&store, id, password) {
        Ok((collection, key)) => {
            *shared.failures.lock().unwrap_or_else(|e| e.into_inner()) = 0;
            shared.keyring().install(id, collection, key)
        }
        Err(Fail::WrongPassword) => {
            *shared.failures.lock().unwrap_or_else(|e| e.into_inner()) += 1;
            Err(Fail::WrongPassword)
        }
        Err(e) => Err(e),
    }
}

/// Rivet Lockbox's own interface, on its own name: what Settings and the lock screen use.
pub struct OwnObj {
    pub shared: Arc<Shared>,
}

#[interface(name = "org.rivetsoft.Lockbox1")]
impl OwnObj {
    /// Whether this daemon answers as the Secret Service, the program that does when it
    /// doesn't, and each collection: id, label, locked.
    async fn status(&self) -> (bool, String, Vec<(String, String, bool)>) {
        let (serving, other) = self.shared.serving.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let k = self.shared.keyring();
        let cols = k.ids().into_iter().filter_map(|id| k.get(&id).map(|c| (id.clone(), c.label().to_string(), c.locked()))).collect();
        (serving, other, cols)
    }

    /// Locks every collection.
    async fn lock(&self, #[zbus(connection)] conn: &Connection) -> Vec<String> {
        lock_all(conn, &self.shared).await
    }

    /// The screen locked: locks every collection when the settings say so.
    async fn screen_locked(&self, #[zbus(connection)] conn: &Connection) {
        if self.shared.settings.lock().unwrap_or_else(|e| e.into_inner()).lock_with_screen {
            lock_all(conn, &self.shared).await;
        }
    }

    /// Unlocks the login collection with the password read from `fd`, as the lock screen does
    /// after PAM accepted it. Through a descriptor, so the password is never in a bus message.
    async fn unlock_with_password(&self, fd: OwnedFd, #[zbus(connection)] conn: &Connection) -> bool {
        if self.shared.keyring().adopt(crate::keyring::LOGIN) {
            sync(conn, &self.shared).await;
        }
        let shared = self.shared.clone();
        let fd: std::os::fd::OwnedFd = fd.into();
        let ok = blocking::unblock(move || {
            let password = read_password(fd)?;
            try_unlock(&shared, crate::keyring::LOGIN, &password).ok()
        })
        .await
        .is_some();
        if ok {
            announce(conn, &self.shared, &[crate::keyring::LOGIN.to_string()]).await;
        }
        ok
    }

    /// A prompt that asks for a collection's password and a new one, and changes it. Its
    /// `Completed` result is true once changed.
    async fn change_password(&self, collection: &str, #[zbus(header)] hdr: Header<'_>, #[zbus(connection)] conn: &Connection) -> Result<OwnedObjectPath> {
        if collection == crate::keyring::SESSION || self.shared.keyring().get(collection).is_none() {
            return Err(fdo(zbus::fdo::Error::InvalidArgs("no such collection".into())));
        }
        new_prompt(&self.shared, conn, sender(&hdr), Job::Change { collection: collection.to_string() }).await
    }

    /// Moves every password over from the keyring that answers as the Secret Service now, as its
    /// client: (added, already here). Its own prompt unlocks it; Rivet Lockbox's unlocks (or
    /// makes) the login collection first.
    async fn import(&self, #[zbus(header)] hdr: Header<'_>, #[zbus(connection)] conn: &Connection) -> Result<(u32, u32)> {
        let mut other = owner(conn, crate::import::SECRETS_NAME).await;
        if other.is_empty() {
            // Waiting for an import, nothing has asked for the other keyring yet: the bus starts it.
            if let Ok(bus) = zbus::fdo::DBusProxy::new(conn).await
                && let Ok(name) = zbus::names::WellKnownName::try_from(crate::import::SECRETS_NAME)
            {
                let _ = bus.start_service_by_name(name, 0).await;
            }
            other = owner(conn, crate::import::SECRETS_NAME).await;
        }
        if other.is_empty() || other == conn.unique_name().map(|n| n.to_string()).unwrap_or_default() {
            return Err(fdo(zbus::fdo::Error::Failed("no other keyring answers as the Secret Service".into())));
        }
        let (shared, c, who) = (self.shared.clone(), conn.clone(), sender(&hdr));
        let app = app_name(conn, &who).await;
        let agent = shared.agent(conn);
        let opened = blocking::unblock(move || open_login(&shared, &c, agent, &format!("{OWN_PATH}/import"), &app)).await;
        let Some(opened) = opened else { return Err(fdo(zbus::fdo::Error::Failed("the keyring stayed locked".into()))) };
        let found = crate::import::read_all(conn, &other).await.map_err(|e| fdo(zbus::fdo::Error::Failed(e)))?;
        let shared = self.shared.clone();
        let counts = blocking::unblock(move || crate::import::add(&shared, found)).await.map_err(|e| fdo(zbus::fdo::Error::Failed(e)))?;
        sync(conn, &self.shared).await;
        if opened {
            announce(conn, &self.shared, &[crate::keyring::LOGIN.to_string()]).await;
        }
        Ok(counts)
    }

    /// Makes the caller the prompter that draws password questions
    /// (`org.rivetsoft.Lockbox1.Prompter` at `path`), until it leaves the bus. The first one
    /// keeps the job while it's there.
    async fn register_prompter(&self, path: zbus::zvariant::ObjectPath<'_>, #[zbus(header)] hdr: Header<'_>) -> Result<()> {
        let who = sender(&hdr);
        let mut prompter = self.shared.prompter.lock().unwrap_or_else(|e| e.into_inner());
        match &*prompter {
            Some((name, _)) if *name != who => Err(fdo(zbus::fdo::Error::AccessDenied("another prompter is registered".into()))),
            _ => {
                *prompter = Some((who, path.to_string()));
                Ok(())
            }
        }
    }

    /// Reads the settings file again.
    async fn reload(&self) {
        *self.shared.settings.lock().unwrap_or_else(|e| e.into_inner()) = crate::settings::Settings::load();
    }
}

/// A password from a descriptor: at most 4 KiB, without a final newline.
pub fn read_password(fd: std::os::fd::OwnedFd) -> Option<Zeroizing<Vec<u8>>> {
    use std::io::Read;
    let mut f = std::fs::File::from(fd);
    let mut buf = Zeroizing::new(vec![0u8; 4097]);
    let mut n = 0;
    while n < buf.len() {
        match f.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    if n == 0 || n > 4096 {
        return None;
    }
    if buf[n - 1] == b'\n' {
        n -= 1;
    }
    Some(Zeroizing::new(buf[..n].to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_lockbox_store::Store;

    #[test]
    fn paths_name_collections_items_and_aliases() {
        let dir = std::env::temp_dir().join(format!("rivet-lockbox-paths-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (mut k, _) = Keyring::load(Store::open(&dir).unwrap()).unwrap();
        k.create_collection("", "default", b"pw-for-tests").unwrap();
        let (n, _) = k.create_item("login", "x", vec![], Zeroizing::new(b"s".to_vec()), "", false).unwrap();
        assert_eq!(target(&k, "/org/freedesktop/secrets/collection/login"), Some(Target::Collection("login".into())));
        assert_eq!(target(&k, &format!("/org/freedesktop/secrets/collection/login/{n}")), Some(Target::Item("login".into(), n)));
        assert_eq!(target(&k, "/org/freedesktop/secrets/aliases/default"), Some(Target::Collection("login".into())));
        assert_eq!(target(&k, &format!("/org/freedesktop/secrets/aliases/default/{n}")), Some(Target::Item("login".into(), n)));
        assert_eq!(target(&k, "/org/freedesktop/secrets/collection/login/999"), None);
        assert_eq!(target(&k, "/org/freedesktop/secrets/collection/nope"), None);
        assert_eq!(target(&k, "/org/freedesktop/secrets/aliases/nope"), None);
        assert_eq!(target(&k, "/elsewhere"), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_password_is_read_whole_from_a_pipe() {
        let (r, w) = std::io::pipe().unwrap();
        let mut w = w;
        std::io::Write::write_all(&mut w, b"pass word\n").unwrap();
        drop(w);
        assert_eq!(&read_password(r.into()).unwrap()[..], b"pass word");
        let (r, w) = std::io::pipe().unwrap();
        drop(w);
        assert!(read_password(r.into()).is_none());
    }
}
