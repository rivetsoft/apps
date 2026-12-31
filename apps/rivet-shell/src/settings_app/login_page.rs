//! The Login Screen page, there when Rivet Greeter is installed: setting it up, the look it
//! takes from this person, the desktop it offers, signing in without it, and who it lists.

use eframe::egui;
use rivet_i18n::t;
use rivet_lockscreen::{greetd_config, handoff};

use super::datetime_page::failed;
use super::remote::Remote;
use super::{SettingsApp, controls, hint, section};
use crate::login_screen::{self, Login};

pub(super) struct State {
    login: Remote<Login>,
    demo: bool,
}

fn sample(how: &str) -> Login {
    let session = |name: &str, exec: &str| handoff::Session { name: name.into(), desktops: Vec::new(), exec: exec.into(), x11: false };
    let greeter = |command: &str| greetd_config::Run { command: command.into(), user: "greeter".into() };
    let new = how == "new";
    Login {
        configures: true,
        set_up: !new,
        greetd: Ok(greetd_config::Read { greeter: greeter(if new { "agreety --cmd /bin/sh" } else { "cage -s -- rivet-greeter" }), automatic: None }),
        other_manager: how == "other",
        undo: !new,
        sessions: vec![session("Rivetsoft", "rivetsoft-session"), session("GNOME", "gnome-session")],
        accounts: vec![("sam".into(), "Sam Rivers".into()), ("kim".into(), "Kim Vale".into())],
        hidden: Vec::new(),
        me: "sam".into(),
        session: Some("rivetsoft-session".into()),
    }
}

impl State {
    pub(super) fn new(shot: bool) -> State {
        if !shot {
            return State { login: Remote::default(), demo: false };
        }
        // Checks: RIVET_SHELL_LOGIN=new shows a login screen not set up yet, =other another
        // program as the computer's login screen.
        State { login: Remote::sample(sample(&std::env::var("RIVET_SHELL_LOGIN").unwrap_or_default())), demo: true }
    }
}

/// What a press asked for.
enum Ask {
    Root(Vec<&'static str>, Vec<String>),
    Session(String),
}

impl SettingsApp {
    pub(super) fn login_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let demo = self.login.demo;
        let remote = &mut self.login.login;
        remote.tend(&ctx, login_screen::read);
        let Some(l) = remote.value.clone() else { return };
        let busy = remote.busy();
        let error = remote.error.clone();
        let s = &mut self.s;
        let mut ask = None;
        let uses = l.greetd.as_ref().is_ok_and(|g| g.uses_rivet_greeter());
        section(ui, "Login screen", &mut |ui| {
            if let Err(e) = &l.greetd {
                failed(ui, e);
            }
            if !l.configures {
                hint(ui, t!("set-login-update"));
            } else {
                if !l.set_up && controls::button_if(ui, !busy, controls::Icon::Check, t!("set-login-set-up")).clicked() {
                    ask = Some(Ask::Root(vec!["--setup"], Vec::new()));
                }
                if l.set_up && l.greetd.is_ok() && !uses && controls::button_if(ui, !busy, controls::Icon::Check, t!("set-login-use")).clicked() {
                    ask = Some(Ask::Root(vec!["configure", "--use"], Vec::new()));
                }
            }
            if l.set_up && uses && !l.other_manager {
                hint(ui, t!("set-login-on"));
            }
            if l.other_manager {
                hint(ui, t!("set-login-other"));
            }
            if l.undo && l.configures && controls::button_if(ui, !busy, controls::Icon::Reset, t!("set-login-undo")).clicked() {
                ask = Some(Ask::Root(vec!["configure", "--undo"], Vec::new()));
            }
            if let Some(e) = &error {
                failed(ui, e);
            }
        });
        if l.set_up {
            section(ui, "Look", &mut |ui| {
                controls::switch(ui, &mut s.greeter_follow, t!("set-login-follow"));
            });
        }
        let desktop = |exec: &str| l.sessions.iter().find(|x| x.exec == exec).map(|x| x.name.clone());
        let automatic = l.greetd.as_ref().ok().and_then(|g| g.automatic.as_ref());
        section(ui, "Signing in", &mut |ui| {
            if l.set_up {
                rivet_look::prefs::grid(ui, "shell-login-desktop", |ui| {
                    ui.label(t!("set-login-desktop"));
                    let shown = desktop(&s.greeter_session).unwrap_or_else(|| t!("set-login-last-used").to_string());
                    egui::ComboBox::from_id_salt("shell-login-session")
                        .selected_text(shown)
                        .width(240.0)
                        .show_ui(ui, |ui| {
                            let choices = std::iter::once((String::new(), t!("set-login-last-used").to_string())).chain(l.sessions.iter().map(|x| (x.exec.clone(), x.name.clone())));
                            for (exec, name) in choices {
                                if ui.selectable_label(exec == s.greeter_session, name).clicked() && exec != s.greeter_session {
                                    ask = Some(Ask::Session(exec));
                                }
                            }
                        })
                        .response
                        .accessible_name(t!("set-login-desktop"));
                    ui.end_row();
                });
                ui.add_space(8.0);
            }
            let mine = automatic.is_some_and(|a| a.user == l.me);
            let mut on = automatic.is_some();
            let label = match automatic.filter(|_| !mine) {
                Some(a) => t!("set-login-auto-other", name = l.accounts.iter().find(|(login, _)| *login == a.user).map_or(a.user.clone(), |(_, n)| n.clone())),
                None => t!("set-login-auto").to_string(),
            };
            ui.add_enabled_ui(l.configures && l.greetd.is_ok() && !l.other_manager && !busy, |ui| {
                if controls::switch(ui, &mut on, label).changed() {
                    let exec = Some(s.greeter_session.clone()).filter(|x| desktop(x).is_some()).or_else(|| l.session.clone()).or_else(|| handoff::default_session(&l.sessions).map(|x| x.exec.clone()));
                    ask = match (on, exec) {
                        (true, Some(exec)) => Some(Ask::Root(vec!["configure", "--auto"], vec![l.me.clone(), exec])),
                        (false, _) => Some(Ask::Root(vec!["configure", "--no-auto"], Vec::new())),
                        (true, None) => None,
                    };
                }
            });
        });
        if l.set_up && l.accounts.len() > 1 {
            section(ui, "People", &mut |ui| {
                let shown = l.accounts.iter().filter(|(login, _)| !l.hidden.contains(login)).count();
                for (login, name) in &l.accounts {
                    let mut on = !l.hidden.contains(login);
                    // Someone has to stay.
                    ui.add_enabled_ui(l.configures && !busy && !(on && shown == 1), |ui| {
                        if controls::switch(ui, &mut on, t!("set-login-show", name = name.clone())).changed() {
                            let hidden: Vec<String> = l.accounts.iter().map(|(a, _)| a).filter(|a| if *a == login { !on } else { l.hidden.contains(a) }).cloned().collect();
                            ask = Some(Ask::Root(vec!["configure", "--hide"], vec![hidden.join(",")]));
                        }
                    });
                }
            });
        }
        match ask {
            Some(Ask::Root(flags, values)) if !demo => {
                let words: Vec<String> = flags.iter().map(|w| w.to_string()).chain(values).collect();
                self.login.login.change(&ctx, login_screen::read, move || login_screen::as_root(words));
            }
            Some(Ask::Session(exec)) => {
                self.s.greeter_session = exec.clone();
                // Left at once; the shell leaves it again with each wallpaper.
                let now = Some(exec).filter(|x| !x.is_empty()).or(l.session);
                if let Some(now) = now.filter(|_| !demo)
                    && let Err(e) = handoff::leave_session(&now)
                {
                    self.login.login.error = Some(e);
                }
            }
            _ => {}
        }
    }
}
