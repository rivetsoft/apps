//! The Profile page: the person's picture, name and password, the place the weather is for,
//! and for an administrator, the other people's accounts.

use rivet_i18n::t;
use rivet_look::chooser::{Ask, Filter};

use eframe::egui::{self, Sense, Vec2};

use super::controls::{self, Icon};
use super::datetime_page::failed;
use super::remote::Remote;
use super::{SettingsApp, hint, section, weather_opts};
use crate::accounts::{self, Accounts, User};

#[derive(Default)]
struct NewUser {
    full_name: String,
    /// None: suggested from the full name until typed.
    login: Option<String>,
    password: String,
    repeat: String,
    admin: bool,
}

pub(super) struct State {
    /// What went wrong with the last picture.
    pub(super) said: Option<String>,
    accounts: Remote<Accounts>,
    /// The name as typed, until saved.
    name: Option<String>,
    password: [String; 3],
    changing: Remote<()>,
    /// A password change was asked for and hasn't been answered for.
    asked: bool,
    changed: bool,
    removing: Option<u32>,
    adding: bool,
    new: NewUser,
}

impl State {
    pub(super) fn new(shot: bool) -> State {
        let user = |uid, login: &str, full_name: &str, admin| User { uid, login: login.into(), full_name: full_name.into(), admin };
        let sample = || Accounts { me: Some(user(1000, "rivet", "Rivet", true)), others: vec![user(1001, "sam", "Sam Rivers", false), user(1002, "alex", "Alex Chen", true)] };
        State {
            said: None,
            accounts: if shot { Remote::sample(sample()) } else { Remote::default() },
            name: None,
            password: Default::default(),
            changing: Remote::default(),
            asked: false,
            changed: false,
            removing: None,
            // Screenshots: RIVET_SHELL_USERS=add opens the form for a new one.
            adding: shot && std::env::var("RIVET_SHELL_USERS").as_deref() == Ok("add"),
            new: NewUser::default(),
        }
    }
}

fn nothing() -> Result<(), String> {
    Ok(())
}

fn secret(ui: &mut egui::Ui, text: &mut String, name: &str) {
    ui.add(egui::TextEdit::singleline(text).password(true).desired_width(260.0)).accessible_name(name);
}

impl SettingsApp {
    pub(super) fn user_page(&mut self, ui: &mut egui::Ui, accent: egui::Color32) {
        let shot = self.shot.is_some();
        let ctx = ui.ctx().clone();
        self.user.accounts.tend(&ctx, accounts::read);
        let found = self.user.accounts.value.clone().unwrap_or_default();
        let name = match &found.me {
            Some(me) if !me.full_name.is_empty() => me.full_name.clone(),
            _ if shot => "Rivet".to_string(),
            _ => crate::sys::user_name(),
        };
        section(ui, "You", &mut |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(88.0), Sense::hover());
                crate::user::draw(ui, r.center(), 88.0, &name, accent);
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.add_space(8.0);
                    if found.me.is_some() {
                        ui.horizontal(|ui| {
                            let kept = found.me.as_ref().map(|m| m.full_name.clone()).unwrap_or_default();
                            let mut typed = self.user.name.clone().unwrap_or_else(|| kept.clone());
                            let field = ui.add(egui::TextEdit::singleline(&mut typed).desired_width(220.0)).accessible_name(t!("set-user-page-name"));
                            let differs = typed.trim() != kept && !typed.trim().is_empty() && !typed.contains([':', ',', '\n']);
                            let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            let save = controls::button_if(ui, differs && !self.user.accounts.busy(), Icon::Check, t!("set-user-page-save")).clicked();
                            self.user.name = (typed != kept).then(|| typed.clone());
                            if (save || entered) && differs {
                                self.user.accounts.change(&ctx, accounts::read, move || accounts::set_own_name(typed.trim()));
                                self.user.name = None;
                            }
                        });
                    } else {
                        ui.label(egui::RichText::new(&name).size(18.0 * rivet_look::fonts::scale()).strong());
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if controls::button_if(ui, !self.file_picker.busy(), Icon::Picture, t!("set-user-page-choose-a-picture")).clicked() && !shot {
                            self.file_picker.ask(super::Want::Face, Ask::open(t!("set-user-page-your-picture")).filter(Filter::pictures()).in_folder(Some(&rivet_xdg::places::home())));
                        }
                        if !shot && crate::user::own_face() && controls::button(ui, Icon::Off, t!("set-user-page-remove")).clicked() {
                            self.user.said = crate::user::remove_face().err().map(|e| t!("set-user-page-picture-couldnt-be-removed", e = e.to_string()));
                            if self.user.said.is_none() {
                                self.share_picture(&ctx);
                            }
                        }
                    });
                });
            });
            ui.add_space(6.0);
            hint(ui, t!("set-user-page-your-picture-shows-on-the-lock-screen-the-login"));
            if let Some(e) = &self.user.said {
                failed(ui, &format!("{e}."));
            }
            if let Some(e) = &self.user.accounts.error {
                failed(ui, e);
            }
        });
        if shot || accounts::can_change_password() {
            self.password_card(ui);
        }
        if found.me.as_ref().is_some_and(|m| m.admin) {
            self.users_card(ui, &found.others);
        }
        section(ui, "Weather", &mut |ui| {
            weather_opts::options(ui, &mut self.s, 360.0);
        });
    }

    /// Tell login screens about the picture that's now the person's own.
    pub(super) fn share_picture(&mut self, ctx: &egui::Context) {
        let face = crate::user::own_face().then(crate::user::face).flatten();
        self.user.accounts.change(ctx, accounts::read, move || accounts::set_own_picture(face.as_deref()));
    }

    fn password_card(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let state = &mut self.user;
        if state.asked {
            state.changing.tend(&ctx, nothing);
            if !state.changing.busy() {
                state.asked = false;
                state.changed = state.changing.error.is_none();
                if state.changed {
                    state.password = Default::default();
                }
            }
        }
        section(ui, "Password", &mut |ui| {
            let [current, new, repeat] = &mut state.password;
            rivet_look::prefs::grid(ui, "shell-password", |ui| {
                ui.label(t!("set-user-page-current-password"));
                secret(ui, current, t!("set-user-page-current-password"));
                ui.end_row();
                ui.label(t!("set-user-page-change-to"));
                secret(ui, new, t!("set-user-page-change-to"));
                ui.end_row();
                ui.label(t!("set-user-page-new-password-again"));
                secret(ui, repeat, t!("set-user-page-new-password-again"));
                ui.end_row();
            });
            let differs = !repeat.is_empty() && new != repeat;
            if differs {
                hint(ui, t!("set-user-page-passwords-differ"));
            }
            ui.add_space(8.0);
            let ready = !current.is_empty() && !new.is_empty() && new == repeat && !state.asked;
            if controls::button_if(ui, ready, Icon::Check, t!("set-user-page-change-password")).clicked() {
                let (current, new) = (current.clone(), new.clone());
                state.changing = Remote::default();
                state.changing.change(&ctx, nothing, move || accounts::change_password(&current, &new));
                (state.asked, state.changed) = (true, false);
            }
            if state.changed {
                hint(ui, t!("set-user-page-password-changed"));
            }
            if let Some(e) = &state.changing.error {
                failed(ui, e);
            }
        });
    }

    fn users_card(&mut self, ui: &mut egui::Ui, others: &[User]) {
        let ctx = ui.ctx().clone();
        let state = &mut self.user;
        section(ui, "Other users", &mut |ui| {
            let busy = state.accounts.busy();
            if others.is_empty() {
                hint(ui, t!("set-user-page-no-other-users"));
            }
            for u in others {
                let shown = if u.full_name.is_empty() { u.login.clone() } else { u.full_name.clone() };
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(200.0);
                        ui.label(&shown);
                        hint(ui, &u.login);
                    });
                    let mut admin = u.admin;
                    if ui.add_enabled_ui(!busy, |ui| controls::switch(ui, &mut admin, t!("set-user-page-administrator"))).inner.changed() {
                        let uid = u.uid;
                        state.accounts.change(&ctx, accounts::read, move || accounts::set_admin(uid, admin));
                    }
                    if controls::trash(ui, !busy, &t!("set-user-page-remove-user", name = shown.clone())).clicked() {
                        state.removing = Some(u.uid);
                    }
                });
                if state.removing == Some(u.uid) {
                    ui.label(t!("set-user-page-remove-question", name = shown.clone()));
                    ui.horizontal(|ui| {
                        let mut files = None;
                        if controls::button(ui, Icon::Folder, t!("set-user-page-keep-files")).clicked() {
                            files = Some(false);
                        }
                        if controls::danger(ui, t!("set-user-page-delete-files")).clicked() {
                            files = Some(true);
                        }
                        if controls::button(ui, Icon::Off, t!("set-user-page-cancel")).clicked() {
                            state.removing = None;
                        }
                        if let Some(files) = files {
                            let uid = u.uid;
                            state.accounts.change(&ctx, accounts::read, move || accounts::remove(uid, files));
                            state.removing = None;
                        }
                    });
                }
            }
            if !accounts::can_add() {
                return;
            }
            controls::rule(ui);
            controls::fold(ui, &mut state.adding, t!("set-user-page-add-user"));
            if !state.adding {
                return;
            }
            let new = &mut state.new;
            let mut login = new.login.clone().unwrap_or_else(|| accounts::login_from(&new.full_name));
            rivet_look::prefs::grid(ui, "shell-new-user", |ui| {
                ui.label(t!("set-user-page-name"));
                ui.add(egui::TextEdit::singleline(&mut new.full_name).desired_width(260.0)).accessible_name(t!("set-user-page-name"));
                ui.end_row();
                ui.label(t!("set-user-page-username"));
                if ui.add(egui::TextEdit::singleline(&mut login).desired_width(260.0)).accessible_name(t!("set-user-page-username")).changed() {
                    new.login = Some(login.clone());
                }
                ui.end_row();
                ui.label(t!("set-user-page-new-password"));
                secret(ui, &mut new.password, t!("set-user-page-new-password"));
                ui.end_row();
                ui.label(t!("set-user-page-new-password-again"));
                secret(ui, &mut new.repeat, t!("set-user-page-new-password-again"));
                ui.end_row();
            });
            controls::switch(ui, &mut new.admin, t!("set-user-page-administrator"));
            let taken = others.iter().any(|u| u.login == login);
            if !login.is_empty() && (!accounts::login_allowed(&login) || taken) {
                hint(ui, if taken { t!("set-user-page-username-taken") } else { t!("set-user-page-username-rule") });
            }
            if !new.repeat.is_empty() && new.password != new.repeat {
                hint(ui, t!("set-user-page-passwords-differ"));
            }
            ui.add_space(8.0);
            let ready = accounts::login_allowed(&login) && !taken && !new.password.is_empty() && new.password == new.repeat && !new.full_name.contains([':', ',']) && !busy;
            if controls::button_if(ui, ready, Icon::Plus, t!("set-user-page-add")).clicked() {
                let (full, password, admin) = (new.full_name.trim().to_string(), new.password.clone(), new.admin);
                state.accounts.change(&ctx, accounts::read, move || accounts::add(&full, &login, &password, admin));
                (state.new, state.adding) = (NewUser::default(), false);
            }
        });
    }
}
