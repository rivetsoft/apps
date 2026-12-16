//! Adding an account with the setup every Rivet app shares (`rivet_accounts::ui::Setup`): an
//! account another app or the Online Accounts page added, a Google or Microsoft sign-in (Rivet's app or
//! the person's own), or an app password, kept once for every app.

use eframe::egui::{self, Vec2};
use rivet_accounts::hosts::{GOOGLE, ICLOUD, MICROSOFT, OTHER};
use rivet_accounts::ui::Picked;
use rivet_accounts::ui::setup::{Setup, sample_entry};
use rivet_accounts::{Provider, Service, passwords, verify};
use rivet_look::windows::{self, WinState};

use super::CalendarApp;

/// The setup for Calendar: a name for the account, and Burrow Bubble beside the providers.
pub fn setup() -> Setup {
    Setup::new(Some(Service::Calendar)).ask_name("Name", "Optional").extra("burrow-bubble", "Burrow Bubble")
}

/// The setup as a check shows it (`RIVET_CALENDAR_ACCOUNT`), with sample accounts.
pub fn sample_setup(which: &str) -> Setup {
    let usable = vec![sample_entry("rivet@icloud.com", ICLOUD, vec![Service::Mail], false), sample_entry("rivet@gmail.com", GOOGLE, vec![Service::Mail], true)];
    let s = setup().sample(&[Provider::Google], usable);
    match which {
        "google" => s.at(GOOGLE),
        "google-own" => s.at(GOOGLE).sample_route("own").sample_fields("", "1234567890-abc.apps.googleusercontent.com"),
        "microsoft" | "microsoft-own" => s.at(MICROSOFT).sample_route("own").sample_fields("", "8a1f2c3d-0000-4e5f-9a8b-sample"),
        "icloud" => s.at(ICLOUD).sample_fields("rivet@icloud.com", ""),
        "other" => s.at(OTHER).sample_fields("sam", ""),
        _ => s,
    }
}

impl CalendarApp {
    pub(super) fn setup_window(&mut self, ctx: &egui::Context) {
        let busy = self.job.is_some();
        let waiting = self.signing_in.is_some();
        let Some(st) = self.account_setup.as_mut() else { return };
        st.waiting = waiting;
        st.busy = busy && !waiting;
        let chrome = windows::Chrome { title: st.title(), icon: None, close: None, flush: false };
        let tall = st.height();
        let mut win = WinState::new(49, Vec2::new(480.0, tall));
        let mut picked = None;
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(440.0, tall), |ui| picked = st.show(ui));
        if !shown.open {
            picked = Some(Picked::Cancel);
        }
        let Some(picked) = picked else { return };
        let name = st.name.trim().to_string();
        let root = self.root.clone();
        let added = |d: Vec<std::path::PathBuf>| format!("Added {} calendar{}", d.len(), if d.len() == 1 { "" } else { "s" });
        let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        match picked {
            Picked::Cancel => {
                // Stop waiting for the browser and stay for another try; else close.
                match self.signing_in.take() {
                    Some(f) => f.store(true, std::sync::atomic::Ordering::Relaxed),
                    None => self.account_setup = None,
                }
            }
            Picked::Extra(_) => {
                self.account_setup = None;
                self.add_cloud_account();
            }
            Picked::Lookup(_) => {}
            Picked::Existing(e) => {
                if matches!(e.kind, rivet_accounts::store::Kind::SignIn(_)) {
                    self.signing_in = Some(flag.clone());
                }
                self.run(ctx, "Adding the account…", move || rivet_cal::caldav::add_existing(&root, &e, &name, &flag).map(added));
            }
            Picked::SignIn { provider, client, own, .. } => {
                self.signing_in = Some(flag.clone());
                self.run(ctx, "Waiting for the browser…", move || rivet_cal::caldav::add_signed_in(&root, provider, own.then_some(client), &name, &flag).map(added));
            }
            Picked::Password { account, password } => {
                self.run(ctx, "Adding the account…", move || {
                    verify::check(&account, &password, Some(Service::Calendar))?;
                    let kept = passwords::keep(&account, &password, Some(Service::Calendar))?;
                    rivet_cal::caldav::add_shared(&root, &kept, &name).inspect_err(|_| passwords::release(&kept.id, Service::Calendar)).map(added)
                });
            }
        }
    }
}
