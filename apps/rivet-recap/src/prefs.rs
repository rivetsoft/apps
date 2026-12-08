//! Preferences: a sidebar of pages (Recording, Transcription, Summaries, Notes, Appearance,
//! Privacy and About), drawn with `rivet_look::prefs` as in the other apps.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use eframe::egui::{self, Color32, Sense, Stroke, Vec2};
use rivet_capture::{Device, Devices};
use rivet_look::a11y::{Access, Role};
use rivet_look::palette;
use rivet_look::prefs::{self, card, grid};
use rivet_look::theme::{ACCENTS, Mode};
use rivet_look::windows::WinState;

use crate::gui::RecapApp;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Recording,
    Transcription,
    Summaries,
    Notes,
    People,
    Appearance,
    Privacy,
    About,
}

impl Page {
    const ALL: [Page; 8] = [Page::Recording, Page::Transcription, Page::Summaries, Page::Notes, Page::People, Page::Appearance, Page::Privacy, Page::About];

    fn label(self) -> &'static str {
        match self {
            Page::Recording => "Recording",
            Page::Transcription => "Transcription",
            Page::Summaries => "Summaries",
            Page::Notes => "Notes",
            Page::People => "People",
            Page::Appearance => "Appearance",
            Page::Privacy => "Privacy",
            Page::About => "About",
        }
    }

    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::Recording => "The microphone, the tray, and when to start recording",
            Page::Transcription => "Where speech becomes text, its language and models",
            Page::Summaries => "A summary after each meeting, and the server that writes it",
            Page::Notes => "The Rivet Notes vault and folder meetings go to",
            Page::People => "Your name, and the voices Recap knows",
            Page::Appearance => "Light or dark, the accent, and the desktop's colors",
            Page::Privacy => "The recording notice, and where meetings are kept",
            Page::About => "",
        }
    }

    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::Recording => &["audio-input-microphone-symbolic", "media-record-symbolic"],
            Page::Transcription => &["audio-x-generic-symbolic", "text-x-generic-symbolic"],
            Page::Summaries => &["document-edit-symbolic", "text-x-generic-symbolic"],
            Page::Notes => &["folder-documents-symbolic", "folder-symbolic"],
            Page::People => &["system-users-symbolic", "avatar-default-symbolic"],
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic"],
            Page::Privacy => &["preferences-system-privacy-symbolic", "security-high-symbolic"],
            Page::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }

    /// The page a name picks, for RIVET_RECAP_PREFS.
    pub fn from_name(n: &str) -> Page {
        Page::ALL.into_iter().find(|p| p.label().eq_ignore_ascii_case(n)).unwrap_or_default()
    }
}

/// The microphones and outputs, asked for on a thread when Preferences opens.
#[derive(Default)]
pub struct State {
    devices: Option<Result<Devices, String>>,
    asking: Option<Receiver<Result<Devices, String>>>,
    looked: Option<Instant>,
    /// A key being typed, never written to the settings file.
    pub key: String,
    pub key_saved: bool,
    pub key_note: String,
    /// Which service the saved-key line was checked for.
    key_for: String,
    /// The summary server's key, kept apart from the transcription key.
    pub summary_key: String,
    pub summary_key_saved: bool,
    pub summary_key_note: String,
    /// A model download in progress, by id.
    pub download: Option<String>,
    /// The vaults Rivet Notes knows, the one it has open first, asked for when the Notes page opens.
    pub vaults: Option<Vec<PathBuf>>,
    vaults_asking: Option<Receiver<Vec<PathBuf>>>,
}

impl State {
    pub fn sample() -> State {
        let d = |name: &str, label: &str| Device { name: name.into(), label: label.into() };
        let devices = Devices {
            microphones: vec![d("alsa_input.analog", "Built-in Audio Analog Stereo"), d("alsa_input.usb-headset", "USB Headset")],
            outputs: vec![d("alsa_output.analog", "Built-in Audio Analog Stereo"), d("alsa_output.usb-headset", "USB Headset")],
            default_microphone: Some("alsa_input.analog".into()),
            default_output: Some("alsa_output.analog".into()),
        };
        State {
            devices: Some(Ok(devices)),
            asking: None,
            looked: Some(Instant::now()),
            key: String::new(),
            key_saved: true,
            key_note: String::new(),
            key_for: "openai".into(),
            summary_key: String::new(),
            summary_key_saved: false,
            summary_key_note: String::new(),
            download: None,
            vaults: Some(sample_vaults()),
            vaults_asking: None,
        }
    }

    /// Ask Rivet Notes for its vaults, once each time the Notes page opens.
    fn ask_vaults(&mut self, ctx: &egui::Context, live: bool) {
        if let Some(rx) = &self.vaults_asking
            && let Ok(v) = rx.try_recv()
        {
            self.vaults = Some(v);
            self.vaults_asking = None;
        }
        if !live || self.vaults.is_some() || self.vaults_asking.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(crate::note::vaults());
            ctx.request_repaint();
        });
        self.vaults_asking = Some(rx);
    }

    fn refresh(&mut self, ctx: &egui::Context, live: bool) {
        if let Some(rx) = &self.asking
            && let Ok(r) = rx.try_recv()
        {
            self.devices = Some(r);
            self.asking = None;
        }
        if !live || self.asking.is_some() || self.looked.is_some_and(|t| t.elapsed().as_secs() < 5) {
            return;
        }
        self.looked = Some(Instant::now());
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(rivet_capture::devices());
            ctx.request_repaint();
        });
        self.asking = Some(rx);
    }
}

/// Checks: Notes' vaults, or none with RIVET_RECAP_VAULTS=none.
fn sample_vaults() -> Vec<PathBuf> {
    if std::env::var("RIVET_RECAP_VAULTS").is_ok_and(|v| v == "none") {
        return Vec::new();
    }
    vec![PathBuf::from("/home/you/Notes"), PathBuf::from("/home/you/Work notes")]
}

/// A folder as a person reads it: its name, and its place with ~ for the home folder.
fn folder_words(p: &Path) -> (String, String) {
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string());
    let home = rivet_xdg::places::home();
    let place = match p.strip_prefix(&home) {
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => p.display().to_string(),
    };
    (name, place)
}

fn hint(ui: &mut egui::Ui, text: &str) {
    let weak = ui.visuals().weak_text_color();
    ui.add(egui::Label::new(egui::RichText::new(text).small().color(weak)).wrap());
}

/// A choice of device, with "Default" first.
fn device_choice(ui: &mut egui::Ui, id: &str, value: &mut String, list: &[Device], default: Option<&String>) -> bool {
    let default_label = default.and_then(|n| list.iter().find(|d| &d.name == n)).map(|d| format!("Default ({})", d.label)).unwrap_or_else(|| "Default".into());
    let shown = if value.is_empty() { default_label.clone() } else { list.iter().find(|d| d.name == *value).map(|d| d.label.clone()).unwrap_or_else(|| format!("{value} (not connected)")) };
    let before = value.clone();
    egui::ComboBox::from_id_salt(id).selected_text(shown).width(300.0).show_ui(ui, |ui| {
        ui.selectable_value(value, String::new(), default_label);
        for d in list {
            ui.selectable_value(value, d.name.clone(), &d.label);
        }
    });
    *value != before
}

impl RecapApp {
    pub(crate) fn prefs_window(&mut self, ctx: &egui::Context) {
        if !self.prefs_open {
            return;
        }
        let px = (16.0 * ctx.pixels_per_point()).round() as u32;
        let tab_icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| self.icons.texture(ctx, p.icons(), px)).collect();
        if self.app_icon.is_none() {
            let px = (96.0 * ctx.pixels_per_point()) as u32;
            self.app_icon = rivet_look::icons::render_svg(crate::gui::ICON_SVG.as_bytes(), px).map(|img| ctx.load_texture("rivet-recap-icon", img, egui::TextureOptions::LINEAR));
        }
        let page_now = self.prefs_page;
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&tab_icons).map(|(p, icon)| prefs::Tab::new(p.label(), icon.as_ref()).about(p.about()).apart(*p == Page::About)).collect();
        let mut win = std::mem::replace(&mut self.prefs_win, WinState::new(83, Vec2::ZERO));
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page_now).unwrap_or(0), page_now != Page::About, |ui| self.prefs_page(ui, ctx, page_now));
        self.prefs_win = win;
        if let Some(i) = shown.picked {
            self.prefs_page = Page::ALL[i];
        }
        if !shown.open {
            self.prefs_open = false;
        }
    }

    fn prefs_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, page: Page) {
        let before = self.s.clone();
        match page {
            Page::Recording => self.recording_page_prefs(ui, ctx),
            Page::Transcription => self.transcription_page(ui, ctx),
            Page::Summaries => self.summaries_page(ui),
            Page::Notes => self.notes_page(ui, ctx),
            Page::People => self.people_page(ui),
            Page::Appearance => self.appearance_page(ui),
            Page::Privacy => self.privacy_page(ui),
            Page::About => {
                let weak = ui.visuals().weak_text_color();
                ui.vertical_centered(|ui| {
                    ui.add_space(24.0);
                    if let Some(t) = &self.app_icon {
                        ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(96.0)));
                    }
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Rivet Recap").size(22.0).strong());
                    ui.label(egui::RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION"))).color(weak));
                    ui.add_space(14.0);
                    ui.label("Records meetings on this computer, with notes typed as they happen.");
                    ui.label(egui::RichText::new("Early alpha. No GTK or Qt.").color(weak));
                    ui.add_space(14.0);
                    ui.hyperlink_to("Source code", "https://github.com/rivetsoft/apps");
                });
            }
        }
        if self.s != before {
            if self.s.tray != before.tray
                && let Err(e) = crate::settings::set_autostart(self.s.tray)
            {
                eprintln!("rivet-recap: {e}");
            }
            self.s.save();
        }
    }

    fn recording_page_prefs(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let live = self.shot_free();
        self.ps.refresh(ctx, live);
        card(ui, "Sound", |ui| match &self.ps.devices {
            None => hint(ui, "Looking for microphones and outputs…"),
            Some(Err(e)) => hint(ui, &format!("Couldn't list the microphones and outputs: {e}. Recap records the system's default ones.")),
            Some(Ok(d)) => {
                let d = d.clone();
                grid(ui, "recap-sound", |ui| {
                    ui.label("Microphone");
                    device_choice(ui, "recap-mic", &mut self.s.microphone, &d.microphones, d.default_microphone.as_ref());
                    ui.end_row();
                    ui.label("Call sound from");
                    device_choice(ui, "recap-output", &mut self.s.output, &d.outputs, d.default_output.as_ref());
                    ui.end_row();
                });
                ui.add_space(6.0);
                hint(ui, "The call's sound is what this output plays, recorded even with the speakers muted. Changes apply to the next recording.");
            }
        });
        card(ui, "Tray", |ui| {
            ui.horizontal(|ui| {
                rivet_look::widgets::switch(ui, &mut self.s.tray, true, "Start Recap in the tray when you log in");
                ui.label("Start Recap in the tray when you log in");
            });
            ui.add_space(4.0);
            hint(ui, "The tray icon turns red while a meeting records, and its menu starts and stops recordings. Some desktops, such as GNOME without an extension, show no tray icons.");
        });
        card(ui, "When an app uses the microphone", |ui| {
            ui.horizontal(|ui| {
                rivet_look::widgets::switch(ui, &mut self.s.ask_on_microphone, true, "Ask when an app uses the microphone");
                ui.label("Ask when an app uses the microphone");
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                rivet_look::widgets::switch(ui, &mut self.s.stop_when_released, true, "Stop when the meeting app lets go of the microphone");
                ui.label("Stop when the meeting app lets go of the microphone");
            });
            ui.add_space(4.0);
            hint(ui, "Recap waits a minute after the app lets go, then stops. Recording never starts without a click.");
        });
    }

    fn transcription_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let id = self.s.transcriber.clone();
        let local = id == "whisper";
        card(ui, "Where it's transcribed", |ui| {
            ui.horizontal_wrapped(|ui| {
                for (pid, label) in [("whisper", "On this computer"), ("openai", "OpenAI"), ("deepgram", "Deepgram"), ("assemblyai", "AssemblyAI"), ("elevenlabs", "ElevenLabs")] {
                    if ui.selectable_label(id == pid, label).clicked() {
                        self.s.transcriber = pid.into();
                    }
                }
            });
            ui.add_space(6.0);
            hint(ui, service_hint(self.s.transcriber.as_str()));
        });
        if !local && self.ps.key_for != self.s.transcriber {
            self.ps.key_for = self.s.transcriber.clone();
            self.ps.key_saved = crate::transcribe::have_key(&self.s.transcriber);
            self.ps.key.clear();
            self.ps.key_note.clear();
        }
        if local {
            self.model_card(ui, ctx);
        } else {
            let name = service_name(self.s.transcriber.as_str());
            card(ui, name, |ui| {
                if self.s.transcriber == "openai" {
                    grid(ui, "recap-service", |ui| {
                        ui.label("Address");
                        ui.add(egui::TextEdit::singleline(&mut self.s.openai_base).desired_width(280.0));
                        ui.end_row();
                        ui.label("Model");
                        ui.add(egui::TextEdit::singleline(&mut self.s.openai_model).desired_width(180.0));
                        ui.end_row();
                    });
                    ui.add_space(8.0);
                }
                let have = self.ps.key_saved;
                ui.label(if have {
                    "A key is saved in the keyring."
                } else if self.s.transcriber == "openai" {
                    "No key yet. A server that doesn't ask for one can be left blank."
                } else {
                    "No key yet."
                });
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.ps.key).password(true).hint_text("Key").desired_width(220.0));
                    if ui.button("Save Key").clicked() && !self.ps.key.is_empty() {
                        let provider = self.s.transcriber.clone();
                        match rivet_xdg::keyring::store("Rivet Recap transcription", &[("service", "rivet-recap"), ("kind", "transcription"), ("provider", &provider)], &self.ps.key) {
                            Ok(()) => {
                                self.ps.key.clear();
                                self.ps.key_saved = true;
                            }
                            Err(e) => self.ps.key_note = e,
                        }
                    }
                });
                if !self.ps.key_note.is_empty() {
                    ui.label(egui::RichText::new(&self.ps.key_note).color(rivet_look::theme::status(ui.ctx()).danger));
                }
            });
        }
        card(ui, "Language", |ui| {
            ui.horizontal(|ui| {
                if ui.selectable_label(self.s.language == "en", "English").clicked() {
                    self.s.language = "en".into();
                }
                if ui.selectable_label(self.s.language == "auto", "Detect").clicked() {
                    self.s.language = "auto".into();
                }
            });
            ui.add_space(8.0);
            ui.label("Words to listen for");
            ui.add(egui::TextEdit::singleline(&mut self.s.prompt).hint_text("Names, product words").desired_width(320.0));
        });
    }

    fn model_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        card(ui, "Models", |ui| {
            let dir = crate::transcribe::models_dir();
            grid(ui, "recap-models", |ui| {
                ui.label("While it records");
                model_choice(ui, "live", &mut self.s.live_model);
                ui.end_row();
                ui.label("After it stops");
                model_choice(ui, "final", &mut self.s.final_model);
                ui.end_row();
            });
            ui.add_space(8.0);
            for id in ["base.en", "small.en"] {
                let Some(model) = rivet_transcribe::models::get(id) else { continue };
                let have = rivet_transcribe::models::have(&dir, model).is_some();
                ui.horizontal(|ui| {
                    let state = if have { "Downloaded".to_string() } else { format!("Not downloaded, {}", rivet_transcribe::models::size_words(model.bytes)) };
                    ui.label(format!("{}: {state}", model.label));
                    if !have && ui.button("Download").clicked() {
                        self.ps.download = Some(id.to_string());
                        let ctx = ctx.clone();
                        let id = id.to_string();
                        std::thread::spawn(move || {
                            let _ = std::fs::create_dir_all(crate::transcribe::models_dir());
                            if let Some(model) = rivet_transcribe::models::get(&id) {
                                let _ = rivet_transcribe::models::download(&crate::transcribe::models_dir(), model, &|_| ctx.request_repaint());
                            }
                            ctx.request_repaint();
                        });
                    }
                });
            }
            if self.ps.download.is_some() {
                hint(ui, "Downloading. This can take a few minutes.");
            }
            ui.add_space(4.0);
            let found = rivet_transcribe::whisper::find().is_some() || !self.s.whisper_program.is_empty();
            if !found {
                hint(ui, "Install whisper-cpp to transcribe on this computer, or choose a service.");
            }
        });
    }

    fn summaries_page(&mut self, ui: &mut egui::Ui) {
        card(ui, "After the meeting", |ui| {
            ui.horizontal(|ui| {
                rivet_look::widgets::switch(ui, &mut self.s.summaries, true, "Summarize a meeting after it stops");
                ui.label("Summarize a meeting after it stops");
            });
            ui.add_space(4.0);
            hint(ui, "The transcript and your notes are sent to the server below. Off, the note still has what you typed and the transcript.");
        });
        if self.s.summaries {
            card(ui, "Server", |ui| {
                grid(ui, "recap-summary", |ui| {
                    ui.label("Address");
                    ui.add(egui::TextEdit::singleline(&mut self.s.summary_base).hint_text("http://127.0.0.1:11434/v1").desired_width(280.0));
                    ui.end_row();
                    ui.label("Model");
                    ui.add(egui::TextEdit::singleline(&mut self.s.summary_model).hint_text("llama3.2").desired_width(180.0));
                    ui.end_row();
                });
                ui.add_space(8.0);
                ui.label(if self.ps.summary_key_saved { "A key is saved in the keyring." } else { "No key yet. A server that doesn't ask for one can be left blank." });
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.ps.summary_key).password(true).hint_text("Key").desired_width(220.0));
                    if ui.button("Save Key").clicked() && !self.ps.summary_key.is_empty() {
                        match rivet_xdg::keyring::store("Rivet Recap summary", &[("service", "rivet-recap"), ("kind", "summary")], &self.ps.summary_key) {
                            Ok(()) => {
                                self.ps.summary_key.clear();
                                self.ps.summary_key_saved = true;
                            }
                            Err(e) => self.ps.summary_key_note = e,
                        }
                    }
                });
                if !self.ps.summary_key_note.is_empty() {
                    ui.label(egui::RichText::new(&self.ps.summary_key_note).color(rivet_look::theme::status(ui.ctx()).danger));
                }
            });
        }
    }

    fn notes_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let live = self.shot_free();
        self.ps.ask_vaults(ctx, live);
        let known = self.ps.vaults.clone().unwrap_or_default();
        let current = if self.s.vault.is_empty() { known.first().cloned() } else { Some(PathBuf::from(&self.s.vault)) };
        let mut choose = false;
        card(ui, "Vault", |ui| {
            match &current {
                None => {
                    ui.label(crate::note::NO_VAULT);
                    ui.add_space(6.0);
                    if ui.button("Choose Folder…").clicked() {
                        choose = true;
                    }
                }
                Some(cur) => {
                    ui.label("Vault");
                    let (name, place) = folder_words(cur);
                    egui::ComboBox::from_id_salt("recap-vault").selected_text(name).width(320.0).show_ui(ui, |ui| {
                        let mut list = known.clone();
                        if !list.contains(cur) {
                            list.push(cur.clone());
                        }
                        for v in &list {
                            let (name, place) = folder_words(v);
                            if ui.selectable_label(v == cur, name).on_hover_text(place).clicked() {
                                self.s.vault = v.to_string_lossy().into_owned();
                            }
                        }
                        ui.separator();
                        if ui.button("Choose Folder…").clicked() {
                            choose = true;
                            ui.close();
                        }
                    });
                    hint(ui, &place);
                }
            }
            ui.add_space(6.0);
            ui.label("Folder");
            ui.add(egui::TextEdit::singleline(&mut self.s.meetings_folder).desired_width(180.0));
            ui.add_space(4.0);
            hint(ui, "The note is written once, into this folder of the vault. A later edit in Notes is left alone.");
        });
        if choose && live {
            self.chooser.ask((), rivet_look::chooser::Ask::folder("Choose a Vault").in_folder(current.as_deref().or(Some(rivet_xdg::places::home().as_path()))));
        }
        card(ui, "Recording", |ui| {
            ui.horizontal(|ui| {
                rivet_look::widgets::switch(ui, &mut self.s.keep_audio, true, "Keep the audio after the note is saved");
                ui.label("Keep the audio after the note is saved");
            });
            ui.add_space(4.0);
            hint(ui, "Off, the recording is deleted once the note is saved.");
        });
    }

    fn people_page(&mut self, ui: &mut egui::Ui) {
        card(ui, "You", |ui| {
            ui.label("Your name");
            ui.add(egui::TextEdit::singleline(&mut self.s.your_name).hint_text("What the note calls you").desired_width(220.0));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                rivet_look::widgets::switch(ui, &mut self.s.separate_speakers, true, "Separate speakers on the call");
                ui.label("Separate speakers on the call");
            });
        });
        card(ui, "Voices", |ui| {
            ui.horizontal(|ui| {
                rivet_look::widgets::switch(ui, &mut self.s.voices, true, "Recognize a voice next time");
                ui.label("Recognize a voice next time");
            });
            ui.add_space(4.0);
            hint(ui, "Off until you turn it on. A voice stays on this computer, and Delete removes it.");
            ui.add_space(8.0);
            let names = crate::people::voices();
            if names.is_empty() {
                ui.label("No voices saved.");
            }
            for name in names {
                ui.horizontal(|ui| {
                    ui.label(&name);
                    if ui.button("Delete").clicked() && self.shot_free() {
                        let _ = crate::people::delete_voice(&name);
                    }
                });
            }
            if ui.button("Delete All Voices").clicked() && self.shot_free() {
                crate::people::delete_all_voices();
            }
        });
    }

    fn shot_free(&self) -> bool {
        !crate::meeting::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed)
    }

    fn privacy_page(&mut self, ui: &mut egui::Ui) {
        card(ui, "Recording notice", |ui| {
            ui.add(egui::Label::new("Recording laws differ by place, and some require everyone on the call to agree. Recap shows this before your first recording.").wrap());
            ui.add_space(6.0);
            if ui.button("Copy a Notice").on_hover_text(crate::gui::NOTICE).clicked() {
                ui.ctx().copy_text(crate::gui::NOTICE.into());
            }
        });
        card(ui, "Where meetings are kept", |ui| {
            ui.add(egui::Label::new("Meetings stay on this computer. Recap never joins a meeting or sends anything to it.").wrap());
            ui.add_space(6.0);
            let root = crate::meeting::root();
            if ui.button("Show Folder").clicked() && self.shot_free() {
                let _ = std::fs::create_dir_all(&root);
                let _ = rivet_xdg::launch::open_url(&format!("file://{}", root.display()));
            }
        });
    }

    fn appearance_page(&mut self, ui: &mut egui::Ui) {
        let weak = ui.visuals().weak_text_color();
        card(ui, "Style", |ui| {
            rivet_look::style::choice(ui, &mut self.s.style);
        });
        let pal = self.look.palette().cloned();
        card(ui, "Desktop colors", |ui| {
            ui.checkbox(&mut self.s.follow_desktop_colors, "Follow desktop colors");
            match (&pal, palette::follows(pal.as_ref(), self.s.follow_desktop_colors)) {
                (Some(p), true) => {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for c in [p.accent, p.window_bg, p.view_bg, p.window_fg].into_iter().flatten() {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            ui.painter().rect_filled(r, rivet_look::theme::r_xs(), c);
                            ui.painter().rect_stroke(r, rivet_look::theme::r_xs(), Stroke::new(1.0, weak), egui::StrokeKind::Inside);
                        }
                        ui.label(egui::RichText::new(p.source_label()).small().color(weak));
                    });
                }
                (None, true) => hint(ui, "No desktop color file was found, so Light or dark and Accent below are used."),
                _ => hint(ui, "Light or dark and Accent below are used."),
            }
        });
        let manual = palette::shown(pal.as_ref(), self.s.follow_desktop_colors).is_none();
        card(ui, "Colors", |ui| {
            grid(ui, "recap-look", |ui| {
                ui.label("Light or dark");
                ui.add_enabled_ui(manual, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.s.theme, Mode::System, "Follow system");
                        ui.selectable_value(&mut self.s.theme, Mode::Light, "Light");
                        ui.selectable_value(&mut self.s.theme, Mode::Dark, "Dark");
                    });
                });
                ui.end_row();
                ui.label("Accent");
                ui.add_enabled_ui(manual, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        for (c, name) in ACCENTS {
                            let (r, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                            let col = Color32::from_rgb(c[0], c[1], c[2]);
                            ui.painter().circle_filled(r.center(), 9.0, if manual { col } else { col.gamma_multiply(0.4) });
                            if self.s.accent == c {
                                ui.painter().circle_stroke(r.center(), 11.0, Stroke::new(2.0, ui.visuals().strong_text_color()));
                            }
                            if resp.role(Role::RadioButton, name).selected(self.s.accent == c).on_hover_text(name).clicked() && manual {
                                self.s.accent = c;
                            }
                        }
                    });
                });
                ui.end_row();
                ui.label("Text size");
                ui.horizontal(|ui| {
                    if ui.selectable_label(self.s.text_size == 0.0, "Like the desktop").clicked() {
                        self.s.text_size = 0.0;
                    }
                    for (pt, label) in [(12.5, "Small"), (13.5, "Medium"), (15.0, "Large")] {
                        if ui.selectable_label(self.s.text_size == pt, label).clicked() {
                            self.s.text_size = pt;
                        }
                    }
                });
                ui.end_row();
            });
            if !manual {
                ui.add_space(10.0);
                hint(ui, "Your desktop colors are in charge. Turn off Follow desktop colors to choose light or dark and an accent here.");
            }
        });
    }
}

fn service_name(id: &str) -> &'static str {
    match id {
        "deepgram" => "Deepgram",
        "assemblyai" => "AssemblyAI",
        "elevenlabs" => "ElevenLabs",
        _ => "Service",
    }
}

fn service_hint(id: &str) -> &'static str {
    match id {
        "whisper" => "Nothing is sent. whisper.cpp transcribes the meeting on this computer.",
        "deepgram" => "The audio is sent to Deepgram to be transcribed.",
        "assemblyai" => "The audio is sent to AssemblyAI to be transcribed.",
        "elevenlabs" => "The audio is sent to ElevenLabs to be transcribed.",
        _ => "The audio is sent to the service to be transcribed.",
    }
}

fn model_choice(ui: &mut egui::Ui, id: &str, value: &mut String) {
    let shown = rivet_transcribe::models::get(value).map(|m| m.label.to_string()).unwrap_or_else(|| value.clone());
    egui::ComboBox::from_id_salt(id).selected_text(shown).width(180.0).show_ui(ui, |ui| {
        for m in rivet_transcribe::models::MODELS {
            ui.selectable_value(value, m.id.to_string(), m.label);
        }
    });
}
