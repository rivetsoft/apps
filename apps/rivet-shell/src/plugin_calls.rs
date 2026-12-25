//! The shell's services a plugin can call (Shell plugin API 2). A stream plugin writes a line
//! with `call` (and an `id` of its own to match the answer by); the shell answers on its input
//! with `{"reply":ID,"call":NAME,…}`. Every call is answered, with `"error"` when it can't be done,
//! `"not-permitted"` when its plugin.conf's `permissions=` doesn't allow it (`needs`).
//!
//! | Call | With | Answer |
//! | --- | --- | --- |
//! | `apps` | | `apps`: each app's `id`, `name`, `icon`, `categories`, `hidden` (left out of the launcher) |
//! | `launch` | `app` (a desktop id), or `path` (a file, opened with its app) | |
//! | `pins` | | `pins`: the dock's pinned apps, in order |
//! | `pin`, `unpin` | `app`: pinned to the dock, or taken off it | |
//! | `recent` | | `files` (`path`, `name`, `icon`), newest first; `apps`, the apps started from the shell, newest first |
//! | `user` | | `name`, `login`, `avatar` (a picture's path, or empty) |
//! | `power` | `action`: `lock`, `suspend`, `logout`, `restart`, `shutdown` | refused with `"not-offered"` where the power menu doesn't offer it; the last three open the power menu asking the person (`asked`) |
//! | `open`, `close` | | the plugin's popup (or menu) opened from its item, or closed |
//! | `key` | `keys`: `Super` (empty: none) | a key that opens the plugin's popup, on Softcore; `"not-softcore"` elsewhere |

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::sys::Compositor;
use crate::ui::{Act, find_app};

/// What the shell does for a call: its answer, and what it asks the shell to do.
#[derive(Debug, Default)]
pub struct Answer {
    pub reply: Value,
    pub acts: Vec<Act>,
    /// Open (true) or close (false) the plugin's own popup.
    pub popup: Option<bool>,
}

fn err(why: &str) -> Value {
    json!({ "error": why })
}

/// The permission a call needs (`permissions=` in its plugin.conf), or None for one it may always
/// make: its own popup's opening and closing.
pub fn needs(call: &str) -> Option<&'static str> {
    match call {
        "apps" => Some("apps"),
        "launch" => Some("launch"),
        "pins" | "pin" | "unpin" => Some("pins"),
        "recent" => Some("recent"),
        "user" => Some("user"),
        "power" => Some("power"),
        "key" => Some("keys"),
        _ => None,
    }
}

/// The answer to one call from plugin `pid`, which may make the calls its `perms` allow.
pub fn answer(pid: &str, perms: &[String], call: &Value, s: &crate::config::Settings, apps: &[rivet_xdg::launch::DesktopApp], comp: Compositor) -> Answer {
    let name = call.get("call").and_then(Value::as_str).unwrap_or("");
    let arg = |k: &str| call.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let mut a = Answer::default();
    let allowed = needs(name).is_none_or(|p| perms.iter().any(|x| x == p));
    a.reply = match name {
        _ if !allowed => err("not-permitted"),
        "apps" => {
            let hidden = crate::launcher::hidden(s, apps);
            let list: Vec<Value> = apps.iter().map(|x| json!({"id": x.id.trim_end_matches(".desktop"), "name": x.name, "icon": x.icon, "categories": x.categories, "hidden": hidden.contains(&x.id.as_str())})).collect();
            json!({ "apps": list })
        }
        "launch" => {
            let (app, path) = (arg("app"), arg("path"));
            if !app.is_empty() {
                match find_app(apps, &app) {
                    Some(x) => {
                        a.acts.push(Act::Launch(x.id.clone()));
                        json!({})
                    }
                    None => err("no-such-app"),
                }
            } else if path.starts_with('/') && std::path::Path::new(&path).exists() && !runs(std::path::Path::new(&path)) {
                let mime = rivet_xdg::mime::MimeDb::load().guess(std::path::Path::new(&path), std::path::Path::new(&path).is_dir(), false);
                a.acts.push(Act::OpenFile(PathBuf::from(&path), mime));
                a.acts.push(Act::Close);
                json!({})
            } else {
                err("nothing-to-launch")
            }
        }
        "pins" => json!({ "pins": s.dock_apps.iter().filter_map(|d| find_app(apps, d)).map(|x| x.id.trim_end_matches(".desktop").to_string()).collect::<Vec<_>>() }),
        "pin" | "unpin" => match find_app(apps, &arg("app")) {
            Some(x) => {
                let id = x.id.trim_end_matches(".desktop").to_string();
                a.acts.push(if name == "pin" { Act::Pin(id) } else { Act::Unpin(id) });
                json!({})
            }
            None => err("no-such-app"),
        },
        "recent" => json!({ "files": recent_files(12), "apps": recent_apps().into_iter().filter(|r| find_app(apps, r).is_some()).take(12).collect::<Vec<_>>() }),
        "user" => {
            let login = crate::auth::login_name();
            let avatar = crate::lock::avatar_path(&login).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
            json!({ "name": crate::sys::user_name(), "login": login, "avatar": avatar })
        }
        // What ends the session is the person's to choose: the power menu opens asking them,
        // whatever their own clicks are set to ask.
        "power" => match crate::plugin_view::power_named(&arg("action")) {
            Some(p) if crate::power_ui::offered(s).iter().any(|o| o.0 == p) => {
                if crate::power_ui::actions().iter().any(|x| x.0 == p && x.3) {
                    a.acts.push(Act::Open(crate::ui::Popup::at(crate::ui::PopupKind::Power { confirm: Some(p) }, f32::NAN, "")));
                    json!({ "asked": true })
                } else {
                    a.acts.push(Act::Power(p));
                    json!({})
                }
            }
            Some(_) => err("not-offered"),
            None => err("no-such-action"),
        },
        "open" | "close" => {
            a.popup = Some(name == "open");
            json!({})
        }
        "key" => {
            let keys = arg("keys");
            if comp != Compositor::Softcore {
                err("not-softcore")
            } else if !rivet_ext::manifest::valid_id(pid) {
                // Its id goes into a command Softcore runs: only plain ids get one.
                err("bad-id")
            } else if !matches!(keys.as_str(), "" | "Super") {
                err("unsupported-keys")
            } else {
                let action = format!("spawn rivet-shell msg plugin {pid}");
                let pid = pid.to_string();
                // Softcore checks and writes its own file; it can take a moment.
                std::thread::spawn(move || {
                    let ours = |v: &str| v.trim() == action;
                    let now = crate::softcore::get("bind.Super").unwrap_or_default();
                    let done = if keys.is_empty() {
                        if ours(&now) { crate::softcore::unset("bind.Super") } else { Ok(()) }
                    } else if now.trim().is_empty() || ours(&now) {
                        crate::softcore::set("bind.Super", &action)
                    } else {
                        Err(format!("Super already runs {now}"))
                    };
                    if let Err(e) = done {
                        eprintln!("rivet-shell: plugin {pid}: {e}");
                    }
                });
                json!({})
            }
        }
        _ => err("no-such-call"),
    };
    if let Value::Object(o) = &mut a.reply {
        o.insert("reply".into(), call.get("id").cloned().unwrap_or(Value::Null));
        o.insert("call".into(), name.into());
    }
    a
}

/// A file that opening would run: a program, a script or a launcher (`.desktop`). A plugin opens
/// documents and folders, never something that runs.
fn runs(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let Ok(meta) = std::fs::metadata(path) else { return true };
    if meta.is_dir() {
        return false;
    }
    let ext = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
    meta.permissions().mode() & 0o111 != 0 || matches!(ext.as_str(), "desktop" | "sh" | "appimage" | "run" | "bin" | "exe" | "jar" | "flatpakref")
}

/// The newest files from the desktop's history, with their names and icons.
fn recent_files(most: usize) -> Vec<Value> {
    let db = rivet_xdg::mime::MimeDb::load();
    rivet_xdg::places::recent_files()
        .into_iter()
        .filter(|p| p.is_file())
        .take(most)
        .map(|p| {
            let mime = db.guess_by_name(&p).unwrap_or_else(|| "application/octet-stream".into());
            let icon = db.icon_names(&mime).into_iter().next().unwrap_or_else(|| "text-x-generic".into());
            json!({"path": p.to_string_lossy(), "name": p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), "icon": icon})
        })
        .collect()
}

/// Where the apps started from the shell are kept, newest first.
fn recent_path() -> PathBuf {
    rivet_xdg::places::state_home().join("rivet-shell/recent-apps")
}

/// The apps started from the shell, by desktop id, newest first.
pub fn recent_apps() -> Vec<String> {
    std::fs::read_to_string(recent_path()).unwrap_or_default().lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

/// An app was started from the shell: first in its recent apps.
pub fn record_launch(id: &str) {
    if cfg!(test) || std::env::var_os("RIVET_SHELL_SCREENSHOT").is_some() {
        return;
    }
    let id = id.trim_end_matches(".desktop");
    let list = remember(recent_apps(), id);
    let path = recent_path();
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(path, list.join("\n") + "\n");
}

/// `id` put first in `list`, which keeps the newest 30.
fn remember(mut list: Vec<String>, id: &str) -> Vec<String> {
    list.retain(|x| x != id);
    list.insert(0, id.to_string());
    list.truncate(30);
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sys::Power;
    use rivet_xdg::launch::DesktopApp;

    fn all() -> Vec<String> {
        rivet_ext::manifest::SHELL_PERMISSIONS.iter().map(|p| p.to_string()).collect()
    }

    fn app(id: &str) -> DesktopApp {
        DesktopApp { id: format!("{id}.desktop"), name: id.to_uppercase(), exec: id.into(), icon: String::new(), mimes: Vec::new(), categories: Vec::new(), terminal: false }
    }

    #[test]
    fn answers_calls_with_their_id() {
        let s = crate::config::Settings::default();
        let apps = [app("rivet-files"), app("firefox")];
        let a = answer("start-menu", &all(), &json!({"call":"apps","id":7}), &s, &apps, Compositor::Niri);
        assert_eq!(a.reply["reply"], 7);
        assert_eq!(a.reply["call"], "apps");
        assert_eq!(a.reply["apps"][0]["id"], "rivet-files");
        let a = answer("p", &all(), &json!({"call":"launch","app":"firefox"}), &s, &apps, Compositor::Niri);
        assert_eq!(a.acts, [Act::Launch("firefox.desktop".into())]);
        let a = answer("p", &all(), &json!({"call":"launch","app":"nope"}), &s, &apps, Compositor::Niri);
        assert_eq!(a.reply["error"], "no-such-app");
        assert!(a.acts.is_empty());
        assert_eq!(answer("p", &all(), &json!({"call":"pin","app":"firefox"}), &s, &apps, Compositor::Niri).acts, [Act::Pin("firefox".into())]);
        assert_eq!(answer("p", &all(), &json!({"call":"power","action":"lock"}), &s, &apps, Compositor::Niri).acts, [Act::Power(Power::Lock)]);
        // What ends the session opens the power menu asking, even with its own asking off.
        let s2 = crate::config::Settings { power_confirm: false, ..Default::default() };
        for (ends, p) in [("logout", Power::LogOut), ("restart", Power::Restart), ("shutdown", Power::ShutDown)] {
            let a = answer("p", &all(), &json!({"call":"power","action":ends}), &s2, &apps, Compositor::Niri);
            assert_eq!(a.reply["asked"], true, "{ends}");
            assert!(matches!(a.acts.as_slice(), [Act::Open(pop)] if pop.kind == crate::ui::PopupKind::Power { confirm: Some(p) }), "{ends}");
        }
        assert_eq!(answer("p", &all(), &json!({"call":"power","action":"fly"}), &s, &apps, Compositor::Niri).reply["error"], "no-such-action");
        assert_eq!(answer("p", &all(), &json!({"call":"key","keys":"Super"}), &s, &apps, Compositor::Niri).reply["error"], "not-softcore");
        assert_eq!(answer("p", &all(), &json!({"call":"open"}), &s, &apps, Compositor::Niri).popup, Some(true));
        assert_eq!(answer("p", &all(), &json!({"call":"what"}), &s, &apps, Compositor::Niri).reply["error"], "no-such-call");
    }

    #[test]
    fn a_call_needs_its_permission() {
        let s = crate::config::Settings::default();
        let apps = [app("firefox")];
        let some = vec!["apps".to_string()];
        assert!(answer("p", &some, &json!({"call":"apps"}), &s, &apps, Compositor::Niri).reply.get("error").is_none());
        for call in ["launch", "pins", "pin", "unpin", "recent", "user", "power", "key"] {
            let a = answer("p", &some, &json!({"call":call,"app":"firefox","action":"lock","keys":"Super"}), &s, &apps, Compositor::Softcore);
            assert_eq!((a.reply["error"].as_str(), a.acts.len()), (Some("not-permitted"), 0), "{call}");
        }
        // Its own popup needs none.
        assert_eq!(answer("p", &[], &json!({"call":"open"}), &s, &apps, Compositor::Niri).popup, Some(true));
        // Only a plain id gets a key: it goes into a command.
        assert_eq!(answer("x; rm -rf ~", &all(), &json!({"call":"key","keys":"Super"}), &s, &apps, Compositor::Softcore).reply["error"], "bad-id");
    }

    #[test]
    fn opens_documents_but_nothing_that_runs() {
        let s = crate::config::Settings::default();
        let dir = std::env::temp_dir().join(format!("rivet-plugin-calls-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let doc = dir.join("notes.txt");
        let launcher = dir.join("evil.desktop");
        std::fs::write(&doc, "hi").unwrap();
        std::fs::write(&launcher, "[Desktop Entry]").unwrap();
        let open = |p: &std::path::Path| answer("p", &all(), &json!({"call":"launch","path":p.to_string_lossy()}), &s, &[], Compositor::Niri);
        assert!(open(&doc).reply.get("error").is_none());
        assert!(open(&dir).reply.get("error").is_none());
        assert_eq!(open(&launcher).reply["error"], "nothing-to-launch");
        assert_eq!(open(std::path::Path::new("/bin/sh")).reply["error"], "nothing-to-launch");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn recent_apps_keep_the_newest_first() {
        let l = remember(vec!["a".into(), "b".into()], "b");
        assert_eq!(l, ["b", "a"]);
        let many = (0..40).fold(Vec::new(), |l, k| remember(l, &k.to_string()));
        assert_eq!((many.len(), many[0].as_str()), (30, "39"));
    }
}
