//! OpenCode's model service on the Providers page: the service's list of models with a search and
//! a switch for each, and whether the saved key works. The list is asked for with no key, on a
//! thread of its own, and kept beside Riveting's data so the page has it next time. Every model
//! is off until the person turns it on.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui::{self, RichText};
use rivet_engine::{Protocol, Service};
use rivet_team::services::{self, KeyInfo, Listed};

use crate::providers::Providers;

/// How many of a service's models are drawn at once; the search finds the rest.
const ROWS: usize = 40;

#[derive(Default)]
pub struct ServiceView {
    /// The service's models, once read from the saved list or fetched.
    list: Option<Vec<Listed>>,
    /// Whether the saved list was looked for.
    read: bool,
    search: String,
    fetching: Option<Receiver<Result<String, String>>>,
    error: String,
    testing: Option<Receiver<Result<KeyInfo, String>>>,
    /// What the last key test said, and whether the key worked.
    tested: Option<Result<String, String>>,
}

/// Where a service's list is kept between runs.
fn file(service: &Service) -> PathBuf {
    crate::settings::data_dir().join(format!("{}-models.json", service.id))
}

/// What one receive comes to: the answer, or whether to keep waiting.
fn take<T>(rx: &mut Option<Receiver<T>>) -> Option<T> {
    match rx.as_ref()?.try_recv() {
        Ok(v) => {
            *rx = None;
            Some(v)
        }
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => {
            *rx = None;
            None
        }
    }
}

impl ServiceView {
    /// Sample models for screenshot runs, which ask no network and keep no file.
    pub fn sample(service: &Service) -> ServiceView {
        ServiceView { list: Some(services::sample(service)), read: true, ..ServiceView::default() }
    }

    /// The models the person has on come from here when one is turned on.
    pub fn listed(&self, id: &str) -> Option<&Listed> {
        self.list.as_ref()?.iter().find(|m| m.id == id)
    }

    fn poll(&mut self, service: &Service) {
        if let Some(got) = take(&mut self.fetching) {
            match got.and_then(|body| services::parse(service, &body).map(|list| (list, body))) {
                Ok((list, body)) => {
                    let _ = services::keep(&file(service), &body);
                    self.list = Some(list);
                    self.error.clear();
                }
                Err(e) => self.error = e,
            }
        }
        if let Some(got) = take(&mut self.testing) {
            self.tested = Some(got.map(|info| info.sentence(service)));
        }
    }

    fn fetch(&mut self, service: &'static Service, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(services::fetch(service));
            ctx.request_repaint();
        });
        self.fetching = Some(rx);
    }

    /// Asks the service whether a key works, which costs nothing. The answer shows under the key.
    pub fn test(&mut self, service: &'static Service, key: String, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(services::test(service, &key));
            ctx.request_repaint();
        });
        self.testing = Some(rx);
        self.tested = None;
    }

    pub fn testing(&self) -> bool {
        self.testing.is_some()
    }

    /// What the last test said: the sentence, and whether the key worked.
    pub fn tested(&self) -> Option<(&str, bool)> {
        self.tested.as_ref().map(|t| match t {
            Ok(s) => (s.as_str(), true),
            Err(s) => (s.as_str(), false),
        })
    }

    /// A key was saved or forgotten, so what the last test said is about another key.
    pub fn key_changed(&mut self) {
        self.tested = None;
        self.testing = None;
    }

    /// The service's models with a search and a switch each, the ones on first. Returns the model
    /// whose switch was flipped, and what to.
    pub fn models(&mut self, ui: &mut egui::Ui, service: &'static Service, providers: &Providers) -> Option<(Listed, bool)> {
        let weak = ui.visuals().weak_text_color();
        let status = rivet_look::theme::status(ui.ctx());
        self.poll(service);
        if !self.read {
            self.read = true;
            self.list = services::saved(service, &file(service));
        }
        if self.list.is_none() && self.fetching.is_none() && self.error.is_empty() {
            self.fetch(service, ui.ctx());
        }
        let Some(list) = &self.list else {
            if self.fetching.is_some() {
                ui.label(RichText::new(format!("Getting {}'s models…", service.name)).small().color(weak));
            } else {
                ui.add(egui::Label::new(RichText::new(&self.error).small().color(status.danger)).wrap());
                if ui.button("Try Again").clicked() {
                    self.error.clear();
                }
            }
            return None;
        };
        let mut refresh = false;
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(format!("Search {} models", list.len())).desired_width(240.0)).accessible_name(format!("Search {}'s models", service.name));
            refresh = ui.add_enabled(self.fetching.is_none(), egui::Button::new("Refresh")).on_hover_text(format!("Ask {} for its models again", service.name)).clicked();
        });
        if !self.error.is_empty() {
            ui.add(egui::Label::new(RichText::new(&self.error).small().color(status.warning)).wrap());
        }
        let p = Protocol::OpenCode;
        let hits: Vec<&Listed> = list.iter().filter(|m| m.matches(&self.search)).collect();
        let on = |m: &Listed| providers.find(p, &m.id).is_some();
        let shown: Vec<&Listed> = hits.iter().copied().filter(|m| on(m)).chain(hits.iter().copied().filter(|m| !on(m))).take(ROWS).collect();
        let mut flipped = None;
        for m in &shown {
            let lit = on(m);
            let locked = providers.locked(p, &m.id).filter(|_| lit);
            ui.horizontal(|ui| {
                let mut want = lit;
                let resp = ui.add_enabled(locked.is_none(), egui::Checkbox::new(&mut want, &m.name));
                if let Some(why) = &locked {
                    resp.on_disabled_hover_text(why);
                } else if want != lit {
                    flipped = Some(((*m).clone(), want));
                }
                ui.label(RichText::new(m.price()).small().color(weak));
                if !m.tools {
                    ui.label(RichText::new("Can't call tools").small().color(status.warning)).on_hover_text("It isn't for a Rivet with a computer or integrations.");
                }
            });
        }
        if hits.is_empty() {
            ui.label(RichText::new("No model matches. Try fewer words.").small().color(weak));
        } else if hits.len() > shown.len() {
            ui.label(RichText::new(format!("Showing {} of {}. Search to find the rest.", shown.len(), hits.len())).small().color(weak));
        }
        if refresh {
            self.fetch(service, ui.ctx());
        }
        flipped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_list_has_free_priced_and_wordless_models() {
        let view = ServiceView::sample(&rivet_engine::SERVICES[0]);
        let list = view.list.as_ref().unwrap();
        assert_eq!(list.len(), 12);
        assert!(list.iter().any(|m| m.price() == "Free") && list.iter().any(|m| !m.tools) && list.iter().all(|m| m.id.starts_with("openrouter/")));
        assert!(view.listed("openrouter/z-ai/glm-5.4").is_some_and(|m| m.tools));
    }
}
