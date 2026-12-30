//! The system services the Settings pages talk to, over the system D-Bus: whether one is
//! there, its properties, and calls polkit may ask a password for.

use rivet_i18n::t;
use zbus::blocking::Connection;
use zbus::zvariant::{DynamicType, OwnedValue};

const BUS: &str = "org.freedesktop.DBus";
const BUS_PATH: &str = "/org/freedesktop/DBus";

pub fn connect() -> Result<Connection, String> {
    Connection::system().map_err(said)
}

/// Whether `name` is running on the system bus, or can be started when called.
pub fn there(name: &str) -> bool {
    let Ok(conn) = Connection::system() else { return false };
    let names = |method: &str| -> Vec<String> { conn.call_method(Some(BUS), BUS_PATH, Some(BUS), method, &()).ok().and_then(|m| m.body().deserialize().ok()).unwrap_or_default() };
    names("ListActivatableNames").iter().chain(names("ListNames").iter()).any(|n| n == name)
}

pub fn call<B>(conn: &Connection, dest: &str, path: &str, iface: &str, method: &str, body: &B) -> Result<zbus::Message, String>
where
    B: zbus::export::serde::ser::Serialize + DynamicType,
{
    conn.call_method(Some(dest), path, Some(iface), method, body).map_err(said)
}

pub fn property<T: TryFrom<OwnedValue>>(conn: &Connection, dest: &str, path: &str, iface: &str, name: &str) -> Result<T, String> {
    let reply = call(conn, dest, path, "org.freedesktop.DBus.Properties", "Get", &(iface, name))?;
    let value: OwnedValue = reply.body().deserialize().map_err(|e| e.to_string())?;
    T::try_from(value).map_err(|_| format!("{name}: unexpected value"))
}

/// What went wrong, in the person's words when the password wasn't given.
fn said(e: zbus::Error) -> String {
    match &e {
        zbus::Error::MethodError(name, why, _) => {
            let name = name.as_str();
            if name.ends_with("AccessDenied") || name.ends_with("NotAuthorized") || name.ends_with("InteractiveAuthorizationRequired") || name.ends_with("PermissionDenied") || name.ends_with("Cancelled") {
                t!("sysbus-not-allowed").to_string()
            } else {
                why.clone().unwrap_or_else(|| name.to_string())
            }
        }
        _ => e.to_string(),
    }
}
