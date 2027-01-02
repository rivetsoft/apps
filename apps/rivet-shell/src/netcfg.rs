//! A saved network's settings, joining a network that isn't listed (hidden, or one that signs
//! in with a name: WPA2 and WPA3 Enterprise), sharing one as a QR code, the hotspot, and
//! importing VPN files. All of it is NetworkManager's: read and changed through `nmcli`, except
//! a new Wi-Fi network, which goes to it over D-Bus so its password is never on a command line.
//! Everything here waits for a program or the bus: call it from a thread.

use rivet_i18n::t;
use std::collections::HashMap;
use std::path::Path;

use zbus::zvariant::{OwnedObjectPath, Value};

use crate::radio::{run, short, split_terse};

/// How a connection gets its addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Method {
    /// From the network (DHCP, and router advertisements for IPv6).
    #[default]
    Auto,
    Manual,
    Off,
}

/// One protocol's half of a connection.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Ip {
    pub method: Method,
    /// As typed: `192.168.1.24/24`, several with commas between.
    pub address: String,
    pub gateway: String,
    /// Empty: the network's own.
    pub dns: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Metered {
    /// NetworkManager guesses (a phone's hotspot says so itself).
    #[default]
    Auto,
    Yes,
    No,
}

/// What the page shows and changes of one saved connection.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Details {
    pub uuid: String,
    pub name: String,
    pub wifi: bool,
    /// Wi-Fi: how it is secured, as NetworkManager names it (`wpa-psk`, `sae`, `wpa-eap`; empty: open).
    pub key_mgmt: String,
    pub autoconnect: bool,
    pub metered: Metered,
    pub v4: Ip,
    pub v6: Ip,
    /// The proxy is found through a setup file (PAC), at this address when one is given.
    pub proxy_auto: bool,
    pub pac_url: String,
}

/// A connection NetworkManager keeps.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Saved {
    pub name: String,
    pub uuid: String,
    pub wifi: bool,
}

/// The Wi-Fi and wired connections in nmcli's terse `NAME,UUID,TYPE` listing.
pub fn saved_from(listing: &str) -> Vec<Saved> {
    listing.lines().map(split_terse).filter(|f| f.len() >= 3 && matches!(f[2].as_str(), "802-11-wireless" | "802-3-ethernet")).map(|f| Saved { name: f[0].clone(), uuid: f[1].clone(), wifi: f[2] == "802-11-wireless" }).collect()
}

/// The saved connection called `name`.
pub fn find(name: &str, wifi: bool) -> Option<Saved> {
    saved_from(&run("nmcli", &["-t", "-f", "NAME,UUID,TYPE", "connection", "show"]).ok()?).into_iter().find(|s| s.wifi == wifi && s.name == name)
}

const FIELDS: &str = "connection.id,connection.uuid,connection.type,connection.autoconnect,connection.metered,ipv4.method,ipv4.addresses,ipv4.gateway,ipv4.dns,ipv6.method,ipv6.addresses,ipv6.gateway,ipv6.dns,proxy.method,proxy.pac-url,802-11-wireless-security.key-mgmt";

/// nmcli's terse `key:value` lines as a map (a value's own colons come escaped).
fn fields(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|l| {
            let f = split_terse(l);
            (f.len() >= 2).then(|| (f[0].clone(), f[1..].join(":")))
        })
        .collect()
}

/// A connection from `nmcli -t -f FIELDS connection show`.
pub fn details_from(text: &str) -> Details {
    let f = fields(text);
    let get = |k: &str| f.get(k).map(|v| v.trim().to_string()).unwrap_or_default();
    let ip = |v: &str| Ip {
        method: match get(&format!("{v}.method")).as_str() {
            "manual" => Method::Manual,
            "disabled" | "ignore" => Method::Off,
            _ => Method::Auto,
        },
        address: get(&format!("{v}.addresses")),
        gateway: get(&format!("{v}.gateway")),
        dns: get(&format!("{v}.dns")),
    };
    Details {
        uuid: get("connection.uuid"),
        name: get("connection.id"),
        wifi: get("connection.type") == "802-11-wireless",
        key_mgmt: get("802-11-wireless-security.key-mgmt"),
        autoconnect: get("connection.autoconnect") != "no",
        metered: match get("connection.metered").as_str() {
            "yes" => Metered::Yes,
            "no" => Metered::No,
            _ => Metered::Auto,
        },
        v4: ip("ipv4"),
        v6: ip("ipv6"),
        proxy_auto: get("proxy.method") == "auto",
        pac_url: get("proxy.pac-url"),
    }
}

pub fn read(uuid: &str) -> Result<Details, String> {
    run("nmcli", &["-t", "-f", FIELDS, "connection", "show", "uuid", uuid]).map(|t| details_from(&t)).map_err(|e| short(&e))
}

/// The parts of a list typed with commas or spaces between.
fn parts(list: &str) -> Vec<&str> {
    list.split([',', ' ']).map(str::trim).filter(|p| !p.is_empty()).collect()
}

/// Addresses as NetworkManager takes them: each with its prefix (24 and 64 when none is typed).
/// None when one isn't an address of this kind.
fn addresses(typed: &str, v6: bool) -> Option<String> {
    let mut out = Vec::new();
    for a in parts(typed) {
        let (ip, prefix) = a.split_once('/').unwrap_or((a, if v6 { "64" } else { "24" }));
        let prefix: u8 = prefix.parse().ok()?;
        let ok = if v6 { ip.parse::<std::net::Ipv6Addr>().is_ok() && (1..=128).contains(&prefix) } else { ip.parse::<std::net::Ipv4Addr>().is_ok() && (1..=32).contains(&prefix) };
        if !ok {
            return None;
        }
        out.push(format!("{ip}/{prefix}"));
    }
    Some(out.join(","))
}

/// Plain addresses (a gateway, DNS servers) with commas between; None when one isn't one.
fn plain(typed: &str, v6: bool) -> Option<String> {
    let all = parts(typed);
    all.iter().all(|a| if v6 { a.parse::<std::net::Ipv6Addr>().is_ok() } else { a.parse::<std::net::Ipv4Addr>().is_ok() }).then(|| all.join(","))
}

/// What is wrong with what was typed, in the person's words; None when it can be saved.
pub fn problem(d: &Details) -> Option<&'static str> {
    for (ip, v6) in [(&d.v4, false), (&d.v6, true)] {
        if ip.method == Method::Manual {
            match addresses(&ip.address, v6) {
                Some(a) if !a.is_empty() => {}
                Some(_) => return Some(t!("net-manual-needs-an-address")),
                None => return Some(t!("net-that-address-doesnt-look-right")),
            }
            if plain(&ip.gateway, v6).is_none() || parts(&ip.gateway).len() > 1 {
                return Some(t!("net-that-gateway-doesnt-look-right"));
            }
        }
        if ip.method != Method::Off && plain(&ip.dns, v6).is_none() {
            return Some(t!("net-that-dns-server-doesnt-look-right"));
        }
    }
    None
}

/// `nmcli connection modify`'s words for what differs between `before` and `after`: only what
/// the person changed is written, so a setting this page doesn't know stays as it was.
pub fn changes(before: &Details, after: &Details) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut set = |k: &str, v: &str| out.extend([k.to_string(), v.to_string()]);
    if before.autoconnect != after.autoconnect {
        set("connection.autoconnect", if after.autoconnect { "yes" } else { "no" });
    }
    if before.metered != after.metered {
        set(
            "connection.metered",
            match after.metered {
                Metered::Auto => "unknown",
                Metered::Yes => "yes",
                Metered::No => "no",
            },
        );
    }
    for (name, b, a, v6) in [("ipv4", &before.v4, &after.v4, false), ("ipv6", &before.v6, &after.v6, true)] {
        if b == a {
            continue;
        }
        let manual = a.method == Method::Manual;
        if b.method != a.method {
            set(
                &format!("{name}.method"),
                match a.method {
                    Method::Auto => "auto",
                    Method::Manual => "manual",
                    Method::Off => "disabled",
                },
            );
        }
        if b.method != a.method || b.address != a.address || b.gateway != a.gateway {
            set(&format!("{name}.addresses"), &if manual { addresses(&a.address, v6).unwrap_or_default() } else { String::new() });
            set(&format!("{name}.gateway"), &if manual { plain(&a.gateway, v6).unwrap_or_default() } else { String::new() });
        }
        if b.method != a.method || b.dns != a.dns {
            let dns = if a.method == Method::Off { String::new() } else { plain(&a.dns, v6).unwrap_or_default() };
            // Servers of the person's own replace the network's instead of joining them.
            set(&format!("{name}.ignore-auto-dns"), if dns.is_empty() { "no" } else { "yes" });
            set(&format!("{name}.dns"), &dns);
        }
    }
    if before.proxy_auto != after.proxy_auto || before.pac_url != after.pac_url {
        set("proxy.method", if after.proxy_auto { "auto" } else { "none" });
        set("proxy.pac-url", if after.proxy_auto { after.pac_url.trim() } else { "" });
    }
    out
}

/// Save what changed, and have the adapter using the connection take it up now.
pub fn apply(before: &Details, after: &Details) -> Result<(), String> {
    if let Some(p) = problem(after) {
        return Err(p.trim_end_matches('.').to_string());
    }
    let words = changes(before, after);
    if words.is_empty() {
        return Ok(());
    }
    let mut args = vec!["connection", "modify", "uuid", after.uuid.as_str()];
    args.extend(words.iter().map(String::as_str));
    run("nmcli", &args).map_err(|e| short(&e))?;
    // Addresses, DNS and the proxy only reach a connection in use when it is applied again.
    let live = words.iter().any(|w| w.starts_with("ipv") || w.starts_with("proxy.") || w == "connection.metered");
    if live && let Some(dev) = device_of(&after.uuid) {
        run("nmcli", &["device", "reapply", &dev]).or_else(|_| run("nmcli", &["connection", "up", "uuid", &after.uuid])).map_err(|e| short(&e))?;
    }
    Ok(())
}

/// The adapter a connection is in use on.
fn device_of(uuid: &str) -> Option<String> {
    run("nmcli", &["-t", "-f", "UUID,DEVICE", "connection", "show", "--active"]).ok()?.lines().map(split_terse).find(|f| f.len() >= 2 && f[0] == uuid && !f[1].is_empty()).map(|f| f[1].clone())
}

pub fn forget(uuid: &str) -> Result<(), String> {
    run("nmcli", &["connection", "delete", "uuid", uuid]).map(|_| ()).map_err(|e| short(&e))
}

// ------------------------------------------------------------------ a network that isn't listed

/// How an Enterprise network checks who is joining.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EapMethod {
    #[default]
    Peap,
    Ttls,
    /// With a certificate instead of a password.
    Tls,
}

/// What TTLS carries the password in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Inner {
    #[default]
    Mschapv2,
    Pap,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Eap {
    pub method: EapMethod,
    pub inner: Inner,
    pub identity: String,
    pub password: String,
    /// The certificate the network's server is checked against (a file; empty: not checked).
    pub ca_cert: String,
    /// TLS: this computer's certificate, its key, and the key's password.
    pub client_cert: String,
    pub private_key: String,
    pub key_password: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Security {
    Open,
    /// WPA2, and networks that take both WPA2 and WPA3.
    #[default]
    Password,
    /// WPA3 only.
    Wpa3,
    Enterprise,
}

/// A network typed in by hand.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct WifiNew {
    pub ssid: String,
    /// It doesn't announce its name, so it has to be asked for by name.
    pub hidden: bool,
    pub security: Security,
    pub password: String,
    pub eap: Eap,
}

impl WifiNew {
    /// Whether enough is typed to try joining.
    pub fn ready(&self) -> bool {
        let name = !self.ssid.is_empty() && self.ssid.len() <= 32;
        name && match self.security {
            Security::Open => true,
            Security::Password | Security::Wpa3 => (8..=63).contains(&self.password.len()),
            Security::Enterprise => {
                !self.eap.identity.trim().is_empty()
                    && match self.eap.method {
                        EapMethod::Peap | EapMethod::Ttls => !self.eap.password.is_empty(),
                        EapMethod::Tls => !self.eap.client_cert.trim().is_empty() && !self.eap.private_key.trim().is_empty(),
                    }
            }
        }
    }
}

type Settings = HashMap<&'static str, HashMap<&'static str, Value<'static>>>;

/// A certificate or key file the way NetworkManager takes one: its path as bytes with a zero after.
fn file(path: &str) -> Value<'static> {
    Value::from(format!("file://{}\0", path.trim()).into_bytes())
}

/// The connection NetworkManager is asked to add for `n`.
pub fn wifi_settings(n: &WifiNew, uuid: &str) -> Settings {
    let text = |s: &str| Value::from(s.to_string());
    let mut all: Settings = HashMap::new();
    all.insert("connection", HashMap::from([("id", text(&n.ssid)), ("uuid", text(uuid)), ("type", text("802-11-wireless"))]));
    let mut wifi = HashMap::from([("ssid", Value::from(n.ssid.as_bytes().to_vec())), ("mode", text("infrastructure"))]);
    if n.hidden {
        wifi.insert("hidden", Value::from(true));
    }
    all.insert("802-11-wireless", wifi);
    let sec = match n.security {
        Security::Open => None,
        Security::Password => Some(HashMap::from([("key-mgmt", text("wpa-psk")), ("psk", text(&n.password))])),
        Security::Wpa3 => Some(HashMap::from([("key-mgmt", text("sae")), ("psk", text(&n.password))])),
        Security::Enterprise => Some(HashMap::from([("key-mgmt", text("wpa-eap"))])),
    };
    if let Some(sec) = sec {
        all.insert("802-11-wireless-security", sec);
    }
    if n.security == Security::Enterprise {
        let e = &n.eap;
        let method = match e.method {
            EapMethod::Peap => "peap",
            EapMethod::Ttls => "ttls",
            EapMethod::Tls => "tls",
        };
        let mut x = HashMap::from([("eap", Value::from(vec![method.to_string()])), ("identity", text(e.identity.trim()))]);
        if !e.ca_cert.trim().is_empty() {
            x.insert("ca-cert", file(&e.ca_cert));
        }
        match e.method {
            EapMethod::Peap => {
                x.insert("phase2-auth", text("mschapv2"));
                x.insert("password", text(&e.password));
            }
            EapMethod::Ttls => {
                x.insert("phase2-auth", text(if e.inner == Inner::Pap { "pap" } else { "mschapv2" }));
                x.insert("password", text(&e.password));
            }
            EapMethod::Tls => {
                x.insert("client-cert", file(&e.client_cert));
                x.insert("private-key", file(&e.private_key));
                x.insert("private-key-password", text(&e.key_password));
            }
        }
        all.insert("802-1x", x);
    }
    all
}

/// A new connection's id (the kernel makes one).
fn new_uuid() -> Option<String> {
    std::fs::read_to_string("/proc/sys/kernel/random/uuid").ok().map(|u| u.trim().to_string()).filter(|u| u.len() == 36)
}

/// Hand NetworkManager a new connection; its id comes back.
pub fn add(n: &WifiNew) -> Result<String, String> {
    add_on(&zbus::blocking::Connection::system().map_err(|e| e.to_string())?, n)
}

pub fn add_on(conn: &zbus::blocking::Connection, n: &WifiNew) -> Result<String, String> {
    let uuid = new_uuid().ok_or(t!("radio-it-didnt-work"))?;
    conn.call_method(Some("org.freedesktop.NetworkManager"), "/org/freedesktop/NetworkManager/Settings", Some("org.freedesktop.NetworkManager.Settings"), "AddConnection", &(wifi_settings(n, &uuid),)).and_then(|m| m.body().deserialize::<OwnedObjectPath>()).map_err(|e| match &e {
        zbus::Error::MethodError(_, Some(why), _) => short(why),
        _ => e.to_string(),
    })?;
    Ok(uuid)
}

/// Add `n` and join it. A network that can't be joined isn't kept.
pub fn join(n: &WifiNew) -> Result<(), String> {
    let uuid = add(n)?;
    run("nmcli", &["connection", "up", "uuid", &uuid]).map(|_| ()).map_err(|e| {
        let _ = forget(&uuid);
        if e.contains("Secrets were required") { t!("radio-wrong-password", name = n.ssid.as_str()) } else { t!("radio-couldnt-join", name = n.ssid.as_str(), why = short(&e)) }
    })
}

// ------------------------------------------------------------------ sharing

/// The text phones read from a Wi-Fi QR code. `kind`: `WPA`, `SAE` or `nopass`.
pub fn qr_text(ssid: &str, kind: &str, password: &str, hidden: bool) -> String {
    let esc = |s: &str| {
        s.chars().fold(String::new(), |mut o, c| {
            if matches!(c, '\\' | ';' | ',' | ':' | '"') {
                o.push('\\');
            }
            o.push(c);
            o
        })
    };
    let mut out = format!("WIFI:T:{kind};S:{};", esc(ssid));
    if kind != "nopass" {
        out.push_str(&format!("P:{};", esc(password)));
    }
    if hidden {
        out.push_str("H:true;");
    }
    out.push(';');
    out
}

/// A network as a QR code's text, from `nmcli -t -s -f … connection show`; None for one that
/// signs in with a name, which a code can't carry.
pub fn share_from(text: &str) -> Option<String> {
    let f = fields(text);
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let ssid = get("802-11-wireless.ssid");
    let kind = match get("802-11-wireless-security.key-mgmt").as_str() {
        "" | "none" | "owe" => "nopass",
        "wpa-psk" => "WPA",
        "sae" => "SAE",
        _ => return None,
    };
    let password = get("802-11-wireless-security.psk");
    if ssid.is_empty() || (kind != "nopass" && password.is_empty()) {
        return None;
    }
    Some(qr_text(&ssid, kind, &password, get("802-11-wireless.hidden") == "yes"))
}

/// The QR text for a saved network (asks NetworkManager for its password).
pub fn share(id: &[&str]) -> Result<String, String> {
    let mut args = vec!["-t", "-s", "-f", "802-11-wireless.ssid,802-11-wireless.hidden,802-11-wireless-security.key-mgmt,802-11-wireless-security.psk", "connection", "show"];
    args.extend_from_slice(id);
    let text = run("nmcli", &args).map_err(|e| short(&e))?;
    share_from(&text).ok_or_else(|| t!("net-this-network-cant-be-shared-as-a-code").to_string())
}

/// A QR code's squares for `text`: its width, and each square dark or not, row by row.
pub fn qr(text: &str) -> Option<(usize, Vec<bool>)> {
    let code = qrcode::QrCode::with_error_correction_level(text.as_bytes(), qrcode::EcLevel::M).ok()?;
    Some((code.width(), code.to_colors().into_iter().map(|c| c == qrcode::Color::Dark).collect()))
}

// ------------------------------------------------------------------ the hotspot

/// The name NetworkManager keeps the hotspot under.
const HOTSPOT: &str = "Hotspot";

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Hotspot {
    /// The Wi-Fi adapter it runs on.
    pub device: String,
    pub on: bool,
    /// As last set up (empty: never).
    pub ssid: String,
    pub password: String,
}

/// The Wi-Fi adapter that can be a hotspot, if there is one.
pub fn hotspot_device() -> Option<String> {
    let dev = run("nmcli", &["-t", "-f", "DEVICE,TYPE", "device"]).ok()?.lines().map(split_terse).find(|f| f.len() >= 2 && f[1] == "wifi").map(|f| f[0].clone())?;
    (run("nmcli", &["-g", "WIFI-PROPERTIES.AP", "device", "show", &dev]).ok()?.trim() == "yes").then_some(dev)
}

/// The hotspot from `nmcli -t -s -f … connection show Hotspot` (nothing: not set up yet).
pub fn hotspot_from(device: &str, text: &str) -> Hotspot {
    let f = fields(text);
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    if get("802-11-wireless.mode") != "ap" {
        return Hotspot { device: device.to_string(), ..Default::default() };
    }
    Hotspot { device: device.to_string(), on: get("GENERAL.STATE") == "activated", ssid: get("802-11-wireless.ssid"), password: get("802-11-wireless-security.psk") }
}

pub fn hotspot(device: &str) -> Hotspot {
    hotspot_from(device, &run("nmcli", &["-t", "-s", "-f", "802-11-wireless.ssid,802-11-wireless.mode,802-11-wireless-security.psk,GENERAL.STATE", "connection", "show", "id", HOTSPOT]).unwrap_or_default())
}

/// Whether a hotspot can be started with this name and password.
pub fn hotspot_ready(ssid: &str, password: &str) -> bool {
    !ssid.is_empty() && ssid.len() <= 32 && (8..=63).contains(&password.len())
}

pub fn set_hotspot(device: &str, on: bool, ssid: &str, password: &str) -> Result<(), String> {
    if !on {
        return run("nmcli", &["connection", "down", "id", HOTSPOT]).map(|_| ()).map_err(|e| short(&e));
    }
    run("nmcli", &["device", "wifi", "hotspot", "ifname", device, "con-name", HOTSPOT, "ssid", ssid, "password", password]).map_err(|e| t!("net-couldnt-start-the-hotspot", why = short(&e)))?;
    // Started when asked for, never by itself at the next start.
    let _ = run("nmcli", &["connection", "modify", "id", HOTSPOT, "connection.autoconnect", "no"]);
    Ok(())
}

// ------------------------------------------------------------------ VPN files

/// What kind of VPN a file sets up, by its name: `wireguard` (.conf) or `openvpn` (.ovpn).
pub fn vpn_kind(path: &Path) -> Option<&'static str> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "conf" => Some("wireguard"),
        "ovpn" => Some("openvpn"),
        _ => None,
    }
}

/// Whether NetworkManager's OpenVPN plugin is installed.
pub fn openvpn_plugin() -> bool {
    ["/usr/lib/NetworkManager/VPN/nm-openvpn-service.name", "/etc/NetworkManager/VPN/nm-openvpn-service.name", "/usr/lib64/NetworkManager/VPN/nm-openvpn-service.name", "/usr/local/lib/NetworkManager/VPN/nm-openvpn-service.name"].iter().any(|p| Path::new(p).exists())
}

/// Have NetworkManager make a connection from a WireGuard or OpenVPN file.
pub fn import_vpn(path: &Path) -> Result<(), String> {
    let kind = vpn_kind(path).ok_or(t!("net-vpn-files-end-in-conf-or-ovpn"))?;
    if kind == "openvpn" && !openvpn_plugin() {
        return Err(t!("net-install-networkmanager-openvpn-to-import-ovpn-files").trim_end_matches('.').to_string());
    }
    run("nmcli", &["connection", "import", "type", kind, "file", &path.to_string_lossy()]).map(|_| ()).map_err(|e| short(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIRED: &str = "connection.id:Wired connection 1\nconnection.uuid:29257f12-4d8b-3ca8-b845-93cee1e36c32\nconnection.type:802-3-ethernet\nconnection.autoconnect:yes\nconnection.metered:unknown\nipv4.method:auto\nipv4.addresses:\nipv4.gateway:\nipv4.dns:\nipv6.method:auto\nipv6.addresses:\nipv6.gateway:\nipv6.dns:\nproxy.method:none\nproxy.pac-url:\n";

    #[test]
    fn reads_a_connection() {
        let d = details_from(WIRED);
        assert_eq!((d.name.as_str(), d.wifi, d.autoconnect, d.metered, d.v4.method, d.proxy_auto), ("Wired connection 1", false, true, Metered::Auto, Method::Auto, false));
        let d = details_from(
            "connection.id:Home\\: 5G\nconnection.type:802-11-wireless\nconnection.autoconnect:no\nconnection.metered:yes\nipv4.method:manual\nipv4.addresses:192.168.1.24/24, 10.0.0.2/8\nipv4.gateway:192.168.1.1\nipv4.dns:1.1.1.1,9.9.9.9\nipv6.method:ignore\nipv6.addresses:fd00\\:\\:5/64\nproxy.method:auto\nproxy.pac-url:http\\://proxy.example/setup.pac\n802-11-wireless-security.key-mgmt:wpa-psk\n",
        );
        assert_eq!((d.name.as_str(), d.wifi, d.autoconnect, d.metered), ("Home: 5G", true, false, Metered::Yes));
        assert_eq!(d.v4, Ip { method: Method::Manual, address: "192.168.1.24/24, 10.0.0.2/8".into(), gateway: "192.168.1.1".into(), dns: "1.1.1.1,9.9.9.9".into() });
        assert_eq!((d.v6.method, d.v6.address.as_str()), (Method::Off, "fd00::5/64"));
        assert_eq!((d.proxy_auto, d.pac_url.as_str(), d.key_mgmt.as_str()), (true, "http://proxy.example/setup.pac", "wpa-psk"));
    }

    #[test]
    fn only_what_changed_is_written() {
        let before = details_from(WIRED);
        assert!(changes(&before, &before).is_empty());
        let mut after = before.clone();
        after.metered = Metered::Yes;
        after.autoconnect = false;
        assert_eq!(changes(&before, &after), ["connection.autoconnect", "no", "connection.metered", "yes"]);
        let mut after = before.clone();
        after.v4 = Ip { method: Method::Manual, address: "192.168.1.24".into(), gateway: "192.168.1.1".into(), dns: "1.1.1.1 9.9.9.9".into() };
        assert_eq!(changes(&before, &after), ["ipv4.method", "manual", "ipv4.addresses", "192.168.1.24/24", "ipv4.gateway", "192.168.1.1", "ipv4.ignore-auto-dns", "yes", "ipv4.dns", "1.1.1.1,9.9.9.9"]);
        // Back to automatic: the addresses go.
        assert_eq!(changes(&after, &before), ["ipv4.method", "auto", "ipv4.addresses", "", "ipv4.gateway", "", "ipv4.ignore-auto-dns", "no", "ipv4.dns", ""]);
        let mut after = before.clone();
        after.v6.method = Method::Off;
        after.proxy_auto = true;
        after.pac_url = " http://proxy.example/setup.pac ".into();
        assert_eq!(changes(&before, &after), ["ipv6.method", "disabled", "ipv6.addresses", "", "ipv6.gateway", "", "ipv6.ignore-auto-dns", "no", "ipv6.dns", "", "proxy.method", "auto", "proxy.pac-url", "http://proxy.example/setup.pac"]);
    }

    #[test]
    fn typed_addresses_are_checked() {
        let mut d = details_from(WIRED);
        assert_eq!(problem(&d), None);
        d.v4.method = Method::Manual;
        assert!(problem(&d).is_some(), "manual with no address");
        d.v4.address = "192.168.1.300/24".into();
        assert!(problem(&d).is_some());
        d.v4.address = "192.168.1.24/33".into();
        assert!(problem(&d).is_some());
        d.v4.address = "192.168.1.24/24".into();
        assert_eq!(problem(&d), None);
        d.v4.gateway = "router".into();
        assert!(problem(&d).is_some());
        d.v4.gateway = "192.168.1.1".into();
        d.v4.dns = "1.1.1.1, fd00::1".into();
        assert!(problem(&d).is_some(), "an IPv6 server under IPv4");
        d.v4.dns.clear();
        d.v6 = Ip { method: Method::Manual, address: "fd00::5".into(), gateway: "fd00::1".into(), dns: "2606:4700:4700::1111".into() };
        assert_eq!(problem(&d), None);
        assert_eq!(addresses("fd00::5", true).as_deref(), Some("fd00::5/64"));
    }

    #[test]
    fn a_hidden_network_with_a_password() {
        let n = WifiNew { ssid: "Attic".into(), hidden: true, security: Security::Password, password: "correct horse".into(), ..Default::default() };
        assert!(n.ready());
        let s = wifi_settings(&n, "u");
        assert_eq!(s["802-11-wireless"]["hidden"], Value::from(true));
        assert_eq!(s["802-11-wireless"]["ssid"], Value::from(b"Attic".to_vec()));
        assert_eq!(s["802-11-wireless-security"]["key-mgmt"], Value::from("wpa-psk"));
        assert_eq!(s["802-11-wireless-security"]["psk"], Value::from("correct horse"));
        assert!(!s.contains_key("802-1x"));
        assert!(!WifiNew { password: "short".into(), ..n.clone() }.ready());
        assert!(!WifiNew { ssid: String::new(), ..n.clone() }.ready());
        let open = wifi_settings(&WifiNew { security: Security::Open, ..n.clone() }, "u");
        assert!(!open.contains_key("802-11-wireless-security"));
        assert_eq!(wifi_settings(&WifiNew { security: Security::Wpa3, ..n }, "u")["802-11-wireless-security"]["key-mgmt"], Value::from("sae"));
    }

    #[test]
    fn enterprise_networks() {
        let base = WifiNew { ssid: "Campus".into(), security: Security::Enterprise, ..Default::default() };
        assert!(!base.ready());
        let peap = WifiNew { eap: Eap { identity: "ada@example.edu".into(), password: "pw".into(), ca_cert: "/etc/ssl/campus.pem".into(), ..Default::default() }, ..base.clone() };
        assert!(peap.ready());
        let s = wifi_settings(&peap, "u");
        assert_eq!(s["802-11-wireless-security"]["key-mgmt"], Value::from("wpa-eap"));
        assert_eq!(s["802-1x"]["eap"], Value::from(vec!["peap".to_string()]));
        assert_eq!(s["802-1x"]["phase2-auth"], Value::from("mschapv2"));
        assert_eq!(s["802-1x"]["ca-cert"], Value::from(b"file:///etc/ssl/campus.pem\0".to_vec()));
        assert!(!s["802-11-wireless"].contains_key("hidden"));
        let ttls = WifiNew { eap: Eap { method: EapMethod::Ttls, inner: Inner::Pap, ..peap.eap.clone() }, ..base.clone() };
        assert_eq!(wifi_settings(&ttls, "u")["802-1x"]["phase2-auth"], Value::from("pap"));
        let tls = WifiNew { eap: Eap { method: EapMethod::Tls, identity: "ada".into(), client_cert: "/home/ada/ada.pem".into(), private_key: "/home/ada/ada.key".into(), key_password: "k".into(), ..Default::default() }, ..base.clone() };
        assert!(tls.ready());
        let s = wifi_settings(&tls, "u");
        assert_eq!(s["802-1x"]["private-key"], Value::from(b"file:///home/ada/ada.key\0".to_vec()));
        assert!(!s["802-1x"].contains_key("password") && !s["802-1x"].contains_key("phase2-auth"));
        assert!(!WifiNew { eap: Eap { private_key: String::new(), ..tls.eap.clone() }, ..base }.ready());
    }

    /// Against a fake NetworkManager on a bus of the test's own: the new network arrives whole,
    /// its password in the message and on no command line.
    #[test]
    fn a_new_network_goes_over_the_bus() {
        use std::sync::mpsc::channel;
        use zbus::zvariant::{ObjectPath, OwnedValue};
        let Some(bus) = crate::testbus::Bus::start() else {
            eprintln!("no dbus-daemon here: not checked");
            return;
        };
        let nm = bus.connect();
        let calls = zbus::blocking::MessageIterator::from(&nm);
        nm.request_name("org.freedesktop.NetworkManager").unwrap();
        let (got, added) = channel::<HashMap<String, HashMap<String, OwnedValue>>>();
        std::thread::spawn(move || {
            for msg in calls.flatten() {
                let h = msg.header();
                if h.member().map(|m| m.as_str()) != Some("AddConnection") {
                    continue;
                }
                match msg.body().deserialize() {
                    Ok(settings) => {
                        let _ = got.send(settings);
                        let _ = nm.reply(&h, &(ObjectPath::try_from("/org/freedesktop/NetworkManager/Settings/7").unwrap(),));
                    }
                    Err(e) => drop(nm.reply_error(&h, "org.freedesktop.NetworkManager.Settings.InvalidConnection", &e.to_string())),
                }
            }
        });
        let conn = bus.connect();
        let n = WifiNew { ssid: "Campus".into(), hidden: true, security: Security::Enterprise, eap: Eap { identity: "ada@example.edu".into(), password: "pw".into(), ..Default::default() }, ..Default::default() };
        let uuid = add_on(&conn, &n).unwrap();
        assert_eq!(uuid.len(), 36);
        let s = added.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        let text = |section: &str, key: &str| <&str>::try_from(&*s[section][key]).unwrap().to_string();
        assert_eq!((text("connection", "id"), text("connection", "uuid"), text("connection", "type")), ("Campus".to_string(), uuid, "802-11-wireless".to_string()));
        assert_eq!((text("802-11-wireless-security", "key-mgmt"), text("802-1x", "identity"), text("802-1x", "password"), text("802-1x", "phase2-auth")), ("wpa-eap".to_string(), "ada@example.edu".to_string(), "pw".to_string(), "mschapv2".to_string()));
        assert_eq!(bool::try_from(&*s["802-11-wireless"]["hidden"]), Ok(true));
    }

    #[test]
    fn qr_codes() {
        assert_eq!(qr_text("Home", "WPA", "pass;word", false), r"WIFI:T:WPA;S:Home;P:pass\;word;;");
        assert_eq!(qr_text(r#"Caf\e: "5""#, "nopass", "", true), r#"WIFI:T:nopass;S:Caf\\e\: \"5\";H:true;;"#);
        assert_eq!(share_from("802-11-wireless.ssid:Home\n802-11-wireless.hidden:no\n802-11-wireless-security.key-mgmt:wpa-psk\n802-11-wireless-security.psk:a\\:b\n").as_deref(), Some(r"WIFI:T:WPA;S:Home;P:a\:b;;"));
        assert_eq!(share_from("802-11-wireless.ssid:Guest\n802-11-wireless.hidden:no\n").as_deref(), Some("WIFI:T:nopass;S:Guest;;"));
        assert_eq!(share_from("802-11-wireless.ssid:Campus\n802-11-wireless-security.key-mgmt:wpa-eap\n"), None);
        assert_eq!(share_from("802-11-wireless.ssid:Home\n802-11-wireless-security.key-mgmt:wpa-psk\n802-11-wireless-security.psk:\n"), None, "no password came back");
        let (w, squares) = qr("WIFI:T:WPA;S:Home;P:correct horse;;").unwrap();
        assert_eq!(squares.len(), w * w);
        // The three finder squares' corners are dark.
        assert!(squares[0] && squares[w - 1] && squares[w * (w - 1)]);
    }

    #[test]
    fn the_hotspot() {
        assert_eq!(hotspot_from("wlan0", ""), Hotspot { device: "wlan0".into(), ..Default::default() });
        let h = hotspot_from("wlan0", "802-11-wireless.ssid:Den\n802-11-wireless.mode:ap\n802-11-wireless-security.psk:open sesame\nGENERAL.STATE:activated\n");
        assert_eq!(h, Hotspot { device: "wlan0".into(), on: true, ssid: "Den".into(), password: "open sesame".into() });
        assert!(!hotspot_from("wlan0", "802-11-wireless.ssid:Den\n802-11-wireless.mode:ap\n").on);
        // Someone's own connection that happens to be called Hotspot isn't one.
        assert_eq!(hotspot_from("wlan0", "802-11-wireless.ssid:Hotspot\n802-11-wireless.mode:infrastructure\n").ssid, "");
        assert!(hotspot_ready("Den", "open sesame") && !hotspot_ready("Den", "short") && !hotspot_ready("", "open sesame"));
    }

    #[test]
    fn vpn_files() {
        assert_eq!(vpn_kind(Path::new("/home/ada/office.conf")), Some("wireguard"));
        assert_eq!(vpn_kind(Path::new("travel.OVPN")), Some("openvpn"));
        assert_eq!(vpn_kind(Path::new("notes.txt")), None);
        assert_eq!(saved_from("Home:1:802-11-wireless\nlo:2:loopback\nWired connection 1:3:802-3-ethernet\nOffice:4:wireguard"), [Saved { name: "Home".into(), uuid: "1".into(), wifi: true }, Saved { name: "Wired connection 1".into(), uuid: "3".into(), wifi: false }]);
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;

    #[test]
    #[ignore = "reads this computer's saved connections"]
    fn reads_here() {
        let saved = saved_from(&run("nmcli", &["-t", "-f", "NAME,UUID,TYPE", "connection", "show"]).unwrap());
        for s in &saved {
            let d = read(&s.uuid).unwrap();
            assert_eq!((d.uuid.as_str(), d.wifi), (s.uuid.as_str(), s.wifi));
            assert_eq!(problem(&d), None, "what NetworkManager keeps reads as valid");
            assert!(changes(&d, &d).is_empty());
            eprintln!("{} wifi={} auto={} metered={:?} v4={:?} v6={:?} proxy={}", if s.wifi { "(a Wi-Fi network)" } else { s.name.as_str() }, d.wifi, d.autoconnect, d.metered, d.v4.method, d.v6.method, d.proxy_auto);
        }
        eprintln!("{} saved; hotspot adapter {:?}; OpenVPN plugin {}", saved.len(), hotspot_device(), openvpn_plugin());
    }

    /// A network nobody has, added to this computer's NetworkManager, changed, read back and
    /// forgotten. It is never in range, so nothing connects to it.
    #[test]
    #[ignore = "adds a connection to this computer's NetworkManager and removes it"]
    fn a_throwaway_network() {
        let n = WifiNew { ssid: format!("rivet-test-{}", std::process::id()), hidden: true, security: Security::Password, password: "correct horse battery".into(), ..Default::default() };
        let uuid = add(&n).unwrap();
        let check = || -> Result<(), String> {
            run("nmcli", &["connection", "modify", "uuid", &uuid, "connection.autoconnect", "no"])?;
            let before = read(&uuid)?;
            assert_eq!((before.name.as_str(), before.wifi, before.key_mgmt.as_str(), before.autoconnect, before.v4.method), (n.ssid.as_str(), true, "wpa-psk", false, Method::Auto));
            let mut after = before.clone();
            after.autoconnect = true;
            after.metered = Metered::Yes;
            after.v4 = Ip { method: Method::Manual, address: "192.168.77.24".into(), gateway: "192.168.77.1".into(), dns: "1.1.1.1, 9.9.9.9".into() };
            after.v6.method = Method::Off;
            after.proxy_auto = true;
            after.pac_url = "http://proxy.example/setup.pac".into();
            apply(&before, &after)?;
            let now = read(&uuid)?;
            assert_eq!((now.autoconnect, now.metered, now.v6.method, now.proxy_auto, now.pac_url.as_str()), (true, Metered::Yes, Method::Off, true, "http://proxy.example/setup.pac"));
            assert_eq!(now.v4, Ip { method: Method::Manual, address: "192.168.77.24/24".into(), gateway: "192.168.77.1".into(), dns: "1.1.1.1,9.9.9.9".into() });
            apply(&now, &before)?;
            assert_eq!(read(&uuid)?, before);
            assert_eq!(share(&["uuid", &uuid])?, format!("WIFI:T:WPA;S:{};P:correct horse battery;H:true;;", n.ssid));
            Ok(())
        };
        let checked = check();
        forget(&uuid).unwrap();
        assert!(find(&n.ssid, true).is_none());
        checked.unwrap();
    }
}
