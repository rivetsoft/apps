//! The Region & Language page: the person's language and formats, and the whole computer's.

use eframe::egui;
use rivet_i18n::t;

use super::datetime_page::failed;
use super::remote::Remote;
use super::search_menu::search_menu;
use super::{SettingsApp, controls, hint, section};
use crate::region::{self, Choice, Region};

pub(super) struct State {
    region: Remote<Region>,
}

impl State {
    pub(super) fn new(shot: bool) -> State {
        if !shot {
            return State { region: Remote::default() };
        }
        let locales = [("de_DE.UTF-8", "German (Germany)"), ("en_GB.UTF-8", "English (United Kingdom)"), ("en_US.UTF-8", "English (United States)"), ("es_ES.UTF-8", "Spanish (Spain)")];
        let locales = locales.map(|(k, n)| (k.to_string(), n.to_string())).to_vec();
        let own = Choice { language: "en_US.UTF-8".into(), formats: "en_GB.UTF-8".into() };
        State { region: Remote::sample(Region { locales, own, system: Choice { language: "en_US.UTF-8".into(), ..Choice::default() }, localed: true }) }
    }
}

impl SettingsApp {
    pub(super) fn region_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let remote = &mut self.region.region;
        remote.tend(&ctx, region::read);
        let Some(r) = remote.value.clone() else {
            section(ui, "Language", &mut |ui| match &remote.error {
                Some(e) => failed(ui, e),
                None => hint(ui, t!("set-region-reading")),
            });
            return;
        };
        let name = |locale: &str| r.locales.iter().find(|(k, _)| k == locale).map_or_else(|| locale.to_string(), |(_, n)| n.clone());
        let with = |first: &str| std::iter::once((String::new(), first.to_string())).chain(r.locales.iter().cloned()).collect::<Vec<_>>();
        let mut own = r.own.clone();
        section(ui, "Language", &mut |ui| {
            rivet_look::prefs::grid(ui, "shell-language", |ui| {
                ui.label(t!("set-region-language"));
                let same = t!("set-region-computers");
                let shown = if own.language.is_empty() { same.to_string() } else { name(&own.language) };
                if let Some(picked) = search_menu(ui, "shell-language-menu", t!("set-region-language"), &shown, &with(same), &own.language) {
                    own.language = picked;
                }
                ui.end_row();
                ui.label(t!("set-region-formats"));
                let same = t!("set-region-same-as-language");
                let shown = if own.formats.is_empty() { same.to_string() } else { name(&own.formats) };
                if let Some(picked) = search_menu(ui, "shell-formats-menu", t!("set-region-formats"), &shown, &with(same), &own.formats) {
                    own.formats = picked;
                }
                ui.end_row();
            });
            ui.add_space(8.0);
            hint(ui, t!("set-region-next-sign-in"));
            hint(ui, t!("set-region-installed-only"));
            if let Some(e) = &remote.error {
                failed(ui, e);
            }
        });
        if own != r.own {
            let to = own.clone();
            remote.change(&ctx, region::read, move || region::save(&to));
            // Shown at once; the next reading says what was kept.
            if let Some(v) = remote.value.as_mut() {
                v.own = own;
            }
            return;
        }
        if !r.localed {
            return;
        }
        section(ui, "Whole computer", &mut |ui| {
            let system = if r.system.language.is_empty() { t!("set-region-not-set").to_string() } else { name(&r.system.language) };
            rivet_look::prefs::grid(ui, "shell-language-system", |ui| {
                ui.label(t!("set-region-language"));
                ui.label(system);
                ui.end_row();
            });
            ui.add_space(8.0);
            let differs = r.own != Choice::default() && r.own != r.system;
            if controls::button_if(ui, differs && !remote.busy(), controls::Icon::Check, t!("set-region-use-for-everyone")).clicked() {
                let to = r.own.clone();
                remote.change(&ctx, region::read, move || region::save_system(&to));
            }
            hint(ui, t!("set-region-everyone-about"));
        });
    }
}
