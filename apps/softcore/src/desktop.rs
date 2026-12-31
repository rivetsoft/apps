//! The desktop this session is to the programs in it (XDG_CURRENT_DESKTOP and
//! XDG_SESSION_DESKTOP). On its own Softcore is `softcore`. Started as the Rivetsoft desktop
//! (rivetsoft-session, or a login manager reading its entry's DesktopNames), it is
//! `Rivetsoft:softcore`, and keeps that: Rivetsoft first, so the desktop's own lists
//! (rivetsoft-mimeapps.list) win, and softcore after it, so everything made for Softcore (its
//! portals.conf, autostart entries with OnlyShowIn=softcore) still finds it. Any other names it
//! was started with are another desktop's (Softcore in a window of GNOME), which its programs
//! aren't part of, so they're replaced.

use std::sync::OnceLock;

/// What Softcore gives the programs it starts, and tells systemd and D-Bus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names {
    /// XDG_CURRENT_DESKTOP: desktop names, most specific first, separated by colons.
    pub current: String,
    /// XDG_SESSION_DESKTOP: the session's one name, in lower case.
    pub session: String,
}

/// This Softcore's, from what it was started with.
pub fn names() -> &'static Names {
    static NAMES: OnceLock<Names> = OnceLock::new();
    NAMES.get_or_init(|| from(std::env::var("XDG_CURRENT_DESKTOP").ok().as_deref(), std::env::var("XDG_SESSION_DESKTOP").ok().as_deref()))
}

fn from(current: Option<&str>, session: Option<&str>) -> Names {
    let list: Vec<&str> = current.unwrap_or_default().split(':').map(str::trim).filter(|d| !d.is_empty()).collect();
    if !list.iter().any(|d| d.eq_ignore_ascii_case("softcore")) {
        return Names { current: "softcore".into(), session: "softcore".into() };
    }
    let session = session.map(str::trim).filter(|s| !s.is_empty() && !s.contains(['/', ':'])).map(str::to_lowercase).unwrap_or_else(|| list[0].to_lowercase());
    Names { current: list.join(":"), session }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(current: Option<&str>, session: Option<&str>) -> (String, String) {
        let n = from(current, session);
        (n.current, n.session)
    }

    #[test]
    fn on_its_own_it_is_softcore() {
        let own = ("softcore".to_string(), "softcore".to_string());
        assert_eq!(names(None, None), own);
        assert_eq!(names(Some(""), Some("")), own);
        assert_eq!(names(Some("softcore"), Some("softcore")), own);
        // In a window of another desktop, that desktop's names aren't this session's.
        assert_eq!(names(Some("GNOME"), Some("gnome")), own);
        assert_eq!(names(Some("Rivetsoft"), Some("rivetsoft")), own);
    }

    #[test]
    fn the_rivetsoft_desktop_keeps_its_names() {
        let desktop = ("Rivetsoft:softcore".to_string(), "rivetsoft".to_string());
        assert_eq!(names(Some("Rivetsoft:softcore"), Some("rivetsoft")), desktop);
        // A login manager that sets only XDG_CURRENT_DESKTOP, from the entry's DesktopNames.
        assert_eq!(names(Some("Rivetsoft:softcore"), None), desktop);
        assert_eq!(names(Some("Rivetsoft:softcore:"), Some("")), desktop);
        // Names are kept as they're written: XDG_CURRENT_DESKTOP's are matched exactly.
        assert_eq!(names(Some("Rivetsoft:Softcore"), Some("Rivetsoft")), ("Rivetsoft:Softcore".to_string(), "rivetsoft".to_string()));
    }
}
