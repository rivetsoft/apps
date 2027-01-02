//! What `bluetoothctl` can't do for the Bluetooth page, asked of BlueZ over D-Bus: each
//! device's battery and whether it is trusted, pairing with a device that shows or asks for a
//! code (the shell is BlueZ's agent while it pairs), and sending a file (BlueZ's OBEX service,
//! on the session bus). A headset's sound profile is PipeWire's card profile, set with `pactl`.
//! Everything here waits for the bus or a program: call it from a thread.

use rivet_i18n::t;
use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use zbus::blocking::{Connection, MessageIterator};
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};

const BLUEZ: &str = "org.bluez";
const AGENT_PATH: &str = "/org/rivet/Shell/BluetoothAgent";
const AGENT: &str = "org.bluez.Agent1";
const OBEX: &str = "org.bluez.obex";
const PROPS: &str = "org.freedesktop.DBus.Properties";

type Props = HashMap<String, OwnedValue>;
type Objects = HashMap<OwnedObjectPath, HashMap<String, Props>>;

fn flag(p: &Props, k: &str) -> bool {
    p.get(k).and_then(|v| bool::try_from(&**v).ok()).unwrap_or(false)
}

fn text(p: &Props, k: &str) -> String {
    p.get(k).and_then(|v| <&str>::try_from(&**v).ok()).unwrap_or_default().to_string()
}

fn why(e: &zbus::Error) -> String {
    match e {
        zbus::Error::MethodError(name, detail, _) => detail.clone().filter(|d| !d.is_empty()).unwrap_or_else(|| name.to_string()),
        _ => e.to_string(),
    }
}

/// What BlueZ knows of a device beyond its name.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Extra {
    /// Where it is on the bus.
    pub path: String,
    /// Its battery in percent, when it tells.
    pub battery: Option<u8>,
    /// It may connect by itself, without asking.
    pub trusted: bool,
    /// What kind of thing it is, as an icon's name (`audio-headset`, `input-keyboard`).
    pub icon: String,
}

fn objects(conn: &Connection) -> Option<Objects> {
    conn.call_method(Some(BLUEZ), "/", Some("org.freedesktop.DBus.ObjectManager"), "GetManagedObjects", &()).ok()?.body().deserialize().ok()
}

fn extras_from(all: &Objects) -> HashMap<String, Extra> {
    all.iter()
        .filter_map(|(path, ifaces)| {
            let d = ifaces.get("org.bluez.Device1")?;
            let battery = ifaces.get("org.bluez.Battery1").and_then(|b| b.get("Percentage")).and_then(|v| u8::try_from(&**v).ok()).map(|p| p.min(100));
            Some((text(d, "Address"), Extra { path: path.to_string(), battery, trusted: flag(d, "Trusted"), icon: text(d, "Icon") }))
        })
        .collect()
}

/// Every device BlueZ knows, by its address.
pub fn extras_on(conn: &Connection) -> HashMap<String, Extra> {
    objects(conn).map(|o| extras_from(&o)).unwrap_or_default()
}

pub fn extras() -> HashMap<String, Extra> {
    Connection::system().map(|c| extras_on(&c)).unwrap_or_default()
}

// ------------------------------------------------------------------ pairing

/// What pairing needs of the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Both sides show this number: is it the same?
    Confirm(String),
    /// Type this on the device.
    Show(String),
    /// The device has a PIN of its own to type here.
    Pin,
    /// The device shows a number to type here.
    Passkey,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
    Code(String),
}

enum Ev {
    Call(zbus::Message),
    Paired(Result<(), zbus::Error>),
}

/// Pair with the device at `mac`, being BlueZ's agent meanwhile: `ask` is told what the person
/// has to do (None: nothing more), and their answers come through `answers`.
pub fn pair_on(conn: &Connection, mac: &str, ask: &dyn Fn(Option<Ask>), answers: &Receiver<Answer>) -> Result<(), String> {
    let path = extras_on(conn).remove(mac).map(|e| e.path).ok_or(t!("bt-the-device-is-no-longer-in-range"))?;
    let me = conn.unique_name().map(|n| n.to_string()).unwrap_or_default();
    let agent = ObjectPath::try_from(AGENT_PATH).map_err(|e| e.to_string())?;
    // Listening before registering, so the first question isn't missed.
    let calls = MessageIterator::from(conn);
    conn.call_method(Some(BLUEZ), "/org/bluez", Some("org.bluez.AgentManager1"), "RegisterAgent", &(&agent, "KeyboardDisplay")).map_err(|e| why(&e))?;
    let (tx, rx) = channel::<Ev>();
    let (c, t2, mine) = (conn.clone(), tx.clone(), me.clone());
    let listening = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let still = listening.clone();
    std::thread::spawn(move || {
        for msg in calls {
            let Ok(msg) = msg else { break };
            let h = msg.header();
            if h.message_type() != zbus::message::Type::MethodCall || h.interface().map(|i| i.as_str()) != Some(AGENT) {
                continue;
            }
            // This thread's own goodbye, sent once pairing is over.
            if h.member().map(|m| m.as_str()) == Some("Release") && h.sender().map(|s| s.as_str()) == Some(mine.as_str()) {
                let _ = c.reply(&h, &());
                break;
            }
            if t2.send(Ev::Call(msg)).is_err() {
                break;
            }
        }
        still.store(false, std::sync::atomic::Ordering::Relaxed);
    });
    let (c, p) = (conn.clone(), path.clone());
    std::thread::spawn(move || {
        let r = c.call_method(Some(BLUEZ), p.as_str(), Some("org.bluez.Device1"), "Pair", &()).map(|_| ());
        let _ = tx.send(Ev::Paired(r));
    });
    let mut waiting: Option<(zbus::Message, Ask)> = None;
    let refuse = |m: &zbus::Message| {
        let _ = conn.reply_error(&m.header(), "org.bluez.Error.Rejected", &"Rejected");
    };
    let result = loop {
        if let Ok(a) = answers.try_recv()
            && let Some((m, asked)) = waiting.take()
        {
            let h = m.header();
            match (asked, a) {
                (Ask::Confirm(_), Answer::Yes) => drop(conn.reply(&h, &())),
                (Ask::Pin, Answer::Code(code)) if !code.is_empty() => drop(conn.reply(&h, &(code,))),
                (Ask::Passkey, Answer::Code(code)) => match code.trim().parse::<u32>() {
                    Ok(n) => drop(conn.reply(&h, &(n,))),
                    Err(_) => refuse(&m),
                },
                _ => refuse(&m),
            }
            ask(None);
        }
        let msg = match rx.recv_timeout(Duration::from_millis(80)) {
            Ok(Ev::Paired(r)) => break r,
            Ok(Ev::Call(m)) => m,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break Ok(()),
        };
        let h = msg.header();
        // Only BlueZ itself is answered, so no other program can put a question on the page.
        let from = h.sender().map(|s| s.to_string()).unwrap_or_default();
        let owner: String = conn.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "GetNameOwner", &(BLUEZ,)).ok().and_then(|m| m.body().deserialize().ok()).unwrap_or_default();
        if from.is_empty() || from != owner {
            let _ = conn.reply_error(&h, "org.freedesktop.DBus.Error.AccessDenied", &"Only BlueZ may ask");
            continue;
        }
        let code = |n: u32| format!("{n:06}");
        let asked = match h.member().map(|m| m.as_str()) {
            Some("RequestConfirmation") => msg.body().deserialize::<(OwnedObjectPath, u32)>().ok().map(|(_, n)| Ask::Confirm(code(n))),
            Some("RequestPinCode") => Some(Ask::Pin),
            Some("RequestPasskey") => Some(Ask::Passkey),
            Some("DisplayPinCode") => {
                if let Ok((_, pin)) = msg.body().deserialize::<(OwnedObjectPath, String)>() {
                    ask(Some(Ask::Show(pin)));
                }
                let _ = conn.reply(&h, &());
                continue;
            }
            Some("DisplayPasskey") => {
                if let Ok((_, n, _)) = msg.body().deserialize::<(OwnedObjectPath, u32, u16)>() {
                    ask(Some(Ask::Show(code(n))));
                }
                let _ = conn.reply(&h, &());
                continue;
            }
            // The person asked for this pairing, so the device is let in.
            Some("RequestAuthorization") | Some("AuthorizeService") | Some("Release") => {
                let _ = conn.reply(&h, &());
                continue;
            }
            Some("Cancel") => {
                waiting = None;
                ask(None);
                let _ = conn.reply(&h, &());
                continue;
            }
            _ => {
                let _ = conn.reply_error(&h, "org.freedesktop.DBus.Error.UnknownMethod", &"No such method");
                continue;
            }
        };
        match asked {
            Some(a) => {
                ask(Some(a.clone()));
                waiting = Some((msg, a));
            }
            None => refuse(&msg),
        }
    };
    ask(None);
    let _ = conn.call_method(Some(BLUEZ), "/org/bluez", Some("org.bluez.AgentManager1"), "UnregisterAgent", &(&agent,));
    // Nobody would answer the goodbye if the listening thread had already gone.
    if listening.load(std::sync::atomic::Ordering::Relaxed) {
        let _ = conn.call_method(Some(me.as_str()), AGENT_PATH, Some(AGENT), "Release", &());
    }
    result.or_else(|e| match &e {
        zbus::Error::MethodError(name, _, _) => match name.as_str().rsplit('.').next().unwrap_or_default() {
            "AlreadyExists" => Ok(()),
            "AuthenticationCanceled" | "AuthenticationRejected" => Err(t!("bt-pairing-was-turned-down").to_string()),
            "AuthenticationFailed" => Err(t!("bt-the-code-didnt-match").to_string()),
            "AuthenticationTimeout" | "ConnectionAttemptFailed" => Err(t!("bt-the-device-didnt-answer").to_string()),
            _ => Err(why(&e)),
        },
        _ => Err(e.to_string()),
    })
}

pub fn pair(mac: &str, ask: &dyn Fn(Option<Ask>), answers: &Receiver<Answer>) -> Result<(), String> {
    pair_on(&Connection::system().map_err(|e| e.to_string())?, mac, ask, answers)
}

// ------------------------------------------------------------------ sending a file

/// Whether BlueZ's OBEX service is running or can be started (it is a package of its own on
/// most systems).
pub fn can_send_on(conn: &Connection) -> bool {
    let names = |member: &str| conn.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), member, &()).ok().and_then(|m| m.body().deserialize::<Vec<String>>().ok()).unwrap_or_default();
    names("ListNames").iter().chain(names("ListActivatableNames").iter()).any(|n| n == OBEX)
}

pub fn can_send() -> bool {
    Connection::session().is_ok_and(|c| can_send_on(&c))
}

/// Send `file` to the device at `mac`; `progress` hears how many bytes of how many have gone.
pub fn send_file_on(conn: &Connection, mac: &str, file: &Path, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    let failed = || t!("bt-the-file-wasnt-sent").to_string();
    let rule = zbus::MatchRule::builder().msg_type(zbus::message::Type::Signal).interface(PROPS).and_then(|b| b.member("PropertiesChanged")).and_then(|b| b.path_namespace("/org/bluez/obex")).map_err(|e| e.to_string())?.build();
    let signals = MessageIterator::for_match_rule(rule, conn, Some(64)).map_err(|e| e.to_string())?;
    let session: OwnedObjectPath =
        conn.call_method(Some(OBEX), "/org/bluez/obex", Some("org.bluez.obex.Client1"), "CreateSession", &(mac, HashMap::from([("Target", Value::from("opp"))]))).map_err(|e| t!("bt-the-device-didnt-take-the-file", why = why(&e)))?.body().deserialize().map_err(|e| e.to_string())?;
    let done = |r: Result<(), String>| {
        let _ = conn.call_method(Some(OBEX), "/org/bluez/obex", Some("org.bluez.obex.Client1"), "RemoveSession", &(&session,));
        r
    };
    let transfer: OwnedObjectPath = match conn
        .call_method(Some(OBEX), session.as_str(), Some("org.bluez.obex.ObjectPush1"), "SendFile", &(file.to_string_lossy().as_ref(),))
        .map_err(|e| t!("bt-the-device-didnt-take-the-file", why = why(&e)))
        .and_then(|m| m.body().deserialize::<(OwnedObjectPath, Props)>().map_err(|e| e.to_string()))
    {
        Ok((path, _)) => path,
        Err(e) => return done(Err(e)),
    };
    let size = std::fs::metadata(file).map(|m| m.len()).unwrap_or(0);
    for msg in signals {
        let Ok(msg) = msg else { break };
        if msg.header().path().map(|p| p.as_str()) != Some(transfer.as_str()) {
            continue;
        }
        let Ok((iface, changed, _)) = msg.body().deserialize::<(String, Props, Vec<String>)>() else { continue };
        if iface != "org.bluez.obex.Transfer1" {
            continue;
        }
        if let Some(sent) = changed.get("Transferred").and_then(|v| u64::try_from(&**v).ok()) {
            progress(sent, size);
        }
        match text(&changed, "Status").as_str() {
            "complete" => return done(Ok(())),
            "error" => return done(Err(failed())),
            _ => {}
        }
    }
    done(Err(failed()))
}

pub fn send_file(mac: &str, file: &Path, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    send_file_on(&Connection::session().map_err(|e| e.to_string())?, mac, file, progress)
}

// ------------------------------------------------------------------ a headset's sound

/// One way a headset can be used.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Profile {
    /// PipeWire's name for it.
    pub name: String,
    pub label: String,
}

/// A connected headset's or speaker's sound card.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sound {
    pub card: String,
    pub active: String,
    pub profiles: Vec<Profile>,
}

/// A profile in the person's words: what it is for, and the codec when PipeWire names one.
fn profile_label(name: &str, description: &str) -> String {
    let codec = description.split_once("codec ").map(|(_, c)| c.trim_end_matches(')').trim()).filter(|c| !c.is_empty());
    let what = if name == "off" {
        return t!("bt-sound-off").to_string();
    } else if name.starts_with("a2dp") {
        t!("bt-sound-music")
    } else if name.starts_with("headset") || name.starts_with("hfp") || name.starts_with("hsp") {
        t!("bt-sound-calls")
    } else if name.starts_with("bap") {
        t!("bt-sound-le-audio")
    } else {
        return description.to_string();
    };
    match codec {
        Some(c) => format!("{what} ({c})"),
        None => what.to_string(),
    }
}

/// The device's card in `pactl -f json list cards`, with the profiles that can be used now.
pub fn sound_from(json: &str, mac: &str) -> Option<Sound> {
    let cards: serde_json::Value = serde_json::from_str(json).ok()?;
    let want = format!("bluez_card.{}", mac.replace(':', "_"));
    let card = cards.as_array()?.iter().find(|c| c.get("name").and_then(|n| n.as_str()) == Some(want.as_str()))?;
    let mut profiles: Vec<(i64, Profile)> = card
        .get("profiles")?
        .as_object()?
        .iter()
        .filter(|(_, p)| p.get("available").and_then(|a| a.as_bool()) != Some(false))
        .map(|(name, p)| (p.get("priority").and_then(|n| n.as_i64()).unwrap_or(0), Profile { name: name.clone(), label: profile_label(name, p.get("description").and_then(|d| d.as_str()).unwrap_or(name)) }))
        .collect();
    profiles.sort_by_key(|(priority, p)| (p.name == "off", std::cmp::Reverse(*priority)));
    Some(Sound { card: want, active: card.get("active_profile").and_then(|a| a.as_str()).unwrap_or_default().to_string(), profiles: profiles.into_iter().map(|(_, p)| p).collect() })
}

pub fn sound(mac: &str) -> Option<Sound> {
    sound_from(&crate::radio::run("pactl", &["-f", "json", "list", "cards"]).ok()?, mac)
}

pub fn set_sound(card: &str, profile: &str) -> Result<(), String> {
    crate::radio::run("pactl", &["set-card-profile", card, profile]).map(|_| ()).map_err(|e| crate::radio::short(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_headsets_profiles() {
        let json = r#"[{"name":"alsa_card.pci-0000_37_00.1","active_profile":"off","profiles":{"off":{"description":"Off","priority":0,"available":true}}},
            {"name":"bluez_card.00_11_22_33_44_0A","active_profile":"a2dp-sink","profiles":{
                "off":{"description":"Off","priority":0,"available":true},
                "a2dp-sink-sbc":{"description":"High Fidelity Playback (A2DP Sink, codec SBC)","priority":18,"available":true},
                "a2dp-sink":{"description":"High Fidelity Playback (A2DP Sink, codec AAC)","priority":20,"available":true},
                "headset-head-unit":{"description":"Headset Head Unit (HSP/HFP, codec mSBC)","priority":3,"available":true},
                "headset-head-unit-cvsd":{"description":"Headset Head Unit (HSP/HFP, codec CVSD)","priority":2,"available":false}}}]"#;
        let s = sound_from(json, "00:11:22:33:44:0A").unwrap();
        assert_eq!((s.card.as_str(), s.active.as_str()), ("bluez_card.00_11_22_33_44_0A", "a2dp-sink"));
        assert_eq!(s.profiles.iter().map(|p| (p.name.as_str(), p.label.as_str())).collect::<Vec<_>>(), [("a2dp-sink", "Music (AAC)"), ("a2dp-sink-sbc", "Music (SBC)"), ("headset-head-unit", "Calls, with its microphone (mSBC)"), ("off", "Off")]);
        assert_eq!(sound_from(json, "00:11:22:33:44:0B"), None);
        assert_eq!(sound_from("pactl: not json", "00:11:22:33:44:0A"), None);
    }

    const KEYBOARD: &str = "/org/bluez/hci0/dev_00_11_22_33_44_0A";
    const OLD_MOUSE: &str = "/org/bluez/hci0/dev_00_11_22_33_44_0B";
    const HEADPHONES: &str = "/org/bluez/hci0/dev_00_11_22_33_44_0C";

    /// A fake BlueZ on `bus`: three devices, and `Pair` asks the registered agent what a real
    /// device of that kind has BlueZ ask (compare a number, type a PIN, show a number).
    fn fake_bluez(bus: &crate::testbus::Bus) {
        let conn = bus.connect();
        let calls = MessageIterator::from(&conn);
        conn.request_name(BLUEZ).unwrap();
        std::thread::spawn(move || {
            let mut agent: Option<(String, OwnedObjectPath)> = None;
            for msg in calls.flatten() {
                let h = msg.header();
                if h.message_type() != zbus::message::Type::MethodCall {
                    continue;
                }
                let path = h.path().map(|p| p.to_string()).unwrap_or_default();
                match h.member().map(|m| m.as_str()) {
                    Some("GetManagedObjects") => {
                        let device = |mac: &str, trusted: bool, icon: &str| HashMap::from([("Address", Value::from(mac.to_string())), ("Trusted", Value::from(trusted)), ("Icon", Value::from(icon.to_string()))]);
                        let mut all: HashMap<ObjectPath, HashMap<&str, HashMap<&str, Value>>> = HashMap::new();
                        all.insert(ObjectPath::try_from("/org/bluez/hci0").unwrap(), HashMap::from([("org.bluez.Adapter1", HashMap::from([("Powered", Value::from(true))]))]));
                        all.insert(ObjectPath::try_from(KEYBOARD).unwrap(), HashMap::from([("org.bluez.Device1", device("00:11:22:33:44:0A", false, "input-keyboard"))]));
                        all.insert(ObjectPath::try_from(OLD_MOUSE).unwrap(), HashMap::from([("org.bluez.Device1", device("00:11:22:33:44:0B", false, "input-mouse"))]));
                        all.insert(ObjectPath::try_from(HEADPHONES).unwrap(), HashMap::from([("org.bluez.Device1", device("00:11:22:33:44:0C", true, "audio-headset")), ("org.bluez.Battery1", HashMap::from([("Percentage", Value::from(80u8))]))]));
                        let _ = conn.reply(&h, &(all,));
                    }
                    Some("RegisterAgent") => {
                        let (at, _): (OwnedObjectPath, String) = msg.body().deserialize().unwrap();
                        agent = Some((h.sender().unwrap().to_string(), at));
                        let _ = conn.reply(&h, &());
                    }
                    Some("UnregisterAgent") => {
                        agent = None;
                        let _ = conn.reply(&h, &());
                    }
                    Some("Pair") => {
                        let Some((who, at)) = agent.clone() else {
                            let _ = conn.reply_error(&h, "org.bluez.Error.AuthenticationFailed", &"No agent");
                            continue;
                        };
                        let device = ObjectPath::try_from(path.as_str()).unwrap();
                        let said = match path.as_str() {
                            KEYBOARD => conn.call_method(Some(who.as_str()), at.as_str(), Some(AGENT), "RequestConfirmation", &(&device, 482913u32)).map(|_| true),
                            OLD_MOUSE => conn.call_method(Some(who.as_str()), at.as_str(), Some(AGENT), "RequestPinCode", &(&device,)).map(|m| m.body().deserialize::<String>().is_ok_and(|pin| pin == "0000")),
                            _ => conn.call_method(Some(who.as_str()), at.as_str(), Some(AGENT), "DisplayPasskey", &(&device, 7u32, 0u16)).map(|_| true),
                        };
                        let _ = match said {
                            Ok(true) => conn.reply(&h, &()),
                            Ok(false) => conn.reply_error(&h, "org.bluez.Error.AuthenticationFailed", &"Authentication Failed"),
                            Err(_) => conn.reply_error(&h, "org.bluez.Error.AuthenticationRejected", &"Authentication Rejected"),
                        };
                    }
                    _ => drop(conn.reply_error(&h, "org.freedesktop.DBus.Error.UnknownMethod", &"No such method")),
                }
            }
        });
    }

    /// Pair, answering each question with `answer`; what was asked comes back with the result.
    fn pair_answering(conn: &Connection, mac: &str, answer: Option<Answer>) -> (Result<(), String>, Vec<Ask>) {
        let (tx, rx) = channel();
        let asked = std::sync::Mutex::new(Vec::new());
        let r = pair_on(
            conn,
            mac,
            &|ask| {
                if let Some(a) = ask {
                    asked.lock().unwrap().push(a);
                    if let Some(answer) = answer.clone() {
                        let _ = tx.send(answer);
                    }
                }
            },
            &rx,
        );
        (r, asked.into_inner().unwrap())
    }

    /// Against a fake BlueZ on a bus of the test's own.
    #[test]
    fn pairing_with_codes() {
        let Some(bus) = crate::testbus::Bus::start() else {
            eprintln!("no dbus-daemon here: not checked");
            return;
        };
        fake_bluez(&bus);
        let conn = bus.connect();
        let x = extras_on(&conn);
        assert_eq!(x.len(), 3);
        assert_eq!(x["00:11:22:33:44:0C"], Extra { path: HEADPHONES.into(), battery: Some(80), trusted: true, icon: "audio-headset".into() });
        assert_eq!((x["00:11:22:33:44:0A"].battery, x["00:11:22:33:44:0A"].trusted), (None, false));

        // A keyboard that shows a number: yes pairs, no doesn't.
        assert_eq!(pair_answering(&conn, "00:11:22:33:44:0A", Some(Answer::Yes)), (Ok(()), vec![Ask::Confirm("482913".into())]));
        let (r, asked) = pair_answering(&conn, "00:11:22:33:44:0A", Some(Answer::No));
        assert_eq!((r, asked), (Err("the pairing was turned down".to_string()), vec![Ask::Confirm("482913".into())]));
        // An old mouse with a PIN of its own.
        assert_eq!(pair_answering(&conn, "00:11:22:33:44:0B", Some(Answer::Code("0000".into()))), (Ok(()), vec![Ask::Pin]));
        assert_eq!(pair_answering(&conn, "00:11:22:33:44:0B", Some(Answer::Code("1234".into()))).0, Err("the code didn't match".to_string()));
        // One that has a number typed on it: shown, with leading zeros, and nothing to answer.
        assert_eq!(pair_answering(&conn, "00:11:22:33:44:0C", None), (Ok(()), vec![Ask::Show("000007".into())]));
        // A device that has gone.
        assert_eq!(pair_answering(&conn, "00:11:22:33:44:FF", None).0, Err("the device is no longer in range".to_string()));
    }

    /// Against a fake OBEX service on a bus of the test's own.
    #[test]
    fn sending_a_file() {
        let Some(bus) = crate::testbus::Bus::start() else {
            eprintln!("no dbus-daemon here: not checked");
            return;
        };
        let conn = bus.connect();
        let obex = bus.connect();
        let calls = MessageIterator::from(&obex);
        obex.request_name(OBEX).unwrap();
        std::thread::spawn(move || {
            for msg in calls.flatten() {
                let h = msg.header();
                if h.message_type() != zbus::message::Type::MethodCall {
                    continue;
                }
                match h.member().map(|m| m.as_str()) {
                    Some("CreateSession") => {
                        let (mac, _): (String, Props) = msg.body().deserialize().unwrap();
                        let _ = if mac.ends_with("FF") { obex.reply_error(&h, "org.bluez.obex.Error.Failed", &"Unable to find service record") } else { obex.reply(&h, &(ObjectPath::try_from("/org/bluez/obex/client/session0").unwrap(),)) };
                    }
                    Some("SendFile") => {
                        let file: String = msg.body().deserialize().unwrap();
                        let transfer = "/org/bluez/obex/client/session0/transfer0";
                        let _ = obex.reply(&h, &(ObjectPath::try_from(transfer).unwrap(), HashMap::<&str, Value>::new()));
                        let tell = |changed: HashMap<&str, Value>| drop(obex.emit_signal(None::<&str>, transfer, PROPS, "PropertiesChanged", &("org.bluez.obex.Transfer1", changed, Vec::<String>::new())));
                        tell(HashMap::from([("Status", Value::from("active")), ("Transferred", Value::from(4u64))]));
                        tell(HashMap::from([("Status", Value::from(if file.contains("refused") { "error" } else { "complete" }))]));
                    }
                    _ => drop(obex.reply(&h, &())),
                }
            }
        });
        assert!(can_send_on(&conn));
        let file = std::env::temp_dir().join(format!("rivet-shell-send-{}.txt", std::process::id()));
        std::fs::write(&file, "12345678").unwrap();
        let progress = std::sync::Mutex::new(Vec::new());
        assert_eq!(send_file_on(&conn, "00:11:22:33:44:0C", &file, &|sent, size| progress.lock().unwrap().push((sent, size))), Ok(()));
        assert_eq!(*progress.lock().unwrap(), [(4, 8)]);
        let _ = std::fs::remove_file(&file);
        assert_eq!(send_file_on(&conn, "00:11:22:33:44:0C", std::path::Path::new("/tmp/refused.txt"), &|_, _| {}), Err("The file wasn't sent".to_string()));
        assert_eq!(send_file_on(&conn, "00:11:22:33:44:FF", std::path::Path::new("/tmp/a.txt"), &|_, _| {}), Err("The device didn't take the file: Unable to find service record".to_string()));
    }
}

#[cfg(test)]
mod live_tests {
    #[test]
    #[ignore = "reads this computer's Bluetooth devices"]
    fn reads_here() {
        let x = super::extras();
        eprintln!("{} devices, {} with a battery, {} trusted; files can be sent: {}", x.len(), x.values().filter(|e| e.battery.is_some()).count(), x.values().filter(|e| e.trusted).count(), super::can_send());
    }
}
