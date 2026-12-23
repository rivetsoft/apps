//! Plugins (docs/extensions.md, through rivet-ext): their actions in the right-click menu. Each
//! goes to the plugin's own program and comes back on a later frame.

use std::path::PathBuf;
use std::time::Duration;

use eframe::egui;
use rivet_ext::{Host, Outcome, Ticket};

use super::*;

/// The plugins Files comes with, written out where every app finds them.
const INCLUDED: &[rivet_ext::Included] = &[rivet_ext::Included { id: "checksums", files: &[("plugin.conf", include_str!("../../data/plugins/checksums/plugin.conf")), ("checksums.py", include_str!("../../data/plugins/checksums/checksums.py"))] }];

pub(crate) struct Plugins {
    pub(crate) host: Host,
    calls: Vec<(String, Ticket)>,
}

impl Plugins {
    /// The live plugins; for a screenshot, the ones Files comes with in a folder of their own,
    /// with RIVET_FILES_PLUGINS=on turning them on.
    pub(crate) fn new(checking: bool) -> Plugins {
        let host = if checking {
            let dir = std::env::temp_dir().join(format!("rivet-files-plugins-{}", std::process::id()));
            rivet_ext::places::write_included(&dir, INCLUDED);
            let mut h = Host::with("files", env!("CARGO_PKG_VERSION"), vec![dir], None);
            if std::env::var("RIVET_FILES_PLUGINS").as_deref() == Ok("on") {
                for inc in INCLUDED {
                    h.set_on(inc.id, true);
                }
            }
            h
        } else {
            Host::new("files", env!("CARGO_PKG_VERSION"), INCLUDED)
        };
        Plugins { host, calls: Vec::new() }
    }
}

impl RivetApp {
    /// The plugins' actions for these files: (plugin, action, title).
    pub(super) fn plugin_actions(&self, paths: &[PathBuf]) -> Vec<(String, String, String)> {
        self.plugins.host.actions(paths).into_iter().map(|(m, a)| (m.id.clone(), a.id.clone(), a.title.clone())).collect()
    }

    pub(super) fn plugin_action(&mut self, id: &str, action: &str, paths: &[PathBuf]) {
        let t = self.plugins.host.action(id, action, paths);
        self.plugins.calls.push((id.to_string(), t));
    }

    /// Once a frame: notices plugins turned on elsewhere, and takes the answers that came.
    pub(super) fn plugins_tick(&mut self, ctx: &egui::Context) {
        self.plugins.host.refresh();
        let mut done = Vec::new();
        self.plugins.calls.retain_mut(|(id, t)| match t.take() {
            Some(a) => {
                done.push((id.clone(), a));
                false
            }
            None => true,
        });
        for (id, a) in done {
            match a {
                Ok(v) => {
                    let Some(m) = self.plugins.host.manifest(&id).cloned() else { continue };
                    let o = Outcome::from(&v, &m);
                    if let Some(t) = o.copy {
                        ctx.copy_text(t);
                    }
                    if let Some(p) = o.open.filter(|p| p.exists()) {
                        self.pending.push(Action::Open(p));
                    }
                    if let Some(msg) = o.message {
                        self.flash(&msg);
                    }
                }
                Err(e) => self.lines.post(rivet_look::status::Line::problem(e, "", "")),
            }
        }
        if !self.plugins.calls.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }
}
