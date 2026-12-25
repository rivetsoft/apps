//! Signatures in the app: which one each address signs with (read from `signature`'s files, or
//! the sample's in checks), the Signature card on an account's page in Preferences with its
//! editor, its HTML view and its preview, and pictures added from a file, pasted or fetched.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, channel};

use eframe::egui::{self, Color32};
use rivet_mailbox::html::Doc;
use rivet_mailbox::mime::Attachment;
use rivet_mailbox::signature::{self, Choice, MAX_PICTURE, MAX_PICTURES, Picture, Signature};

use super::{MailApp, editor};

/// The widest a picture added to a signature is kept, in pixels; wider ones are made smaller.
const KEEP_WIDTH: u32 = 600;

/// Pictures from the internet that were fetched: each address and what came back.
type Fetched = Vec<(String, Result<Vec<u8>, String>)>;

/// The signature being edited on the Accounts page.
pub(super) struct SigEdit {
    /// The address it's for.
    pub email: String,
    pub choice: Choice,
    /// The signature's own text and pictures, kept while None or Same as Account is chosen, so
    /// choosing it again brings them back.
    pub own: Signature,
    /// The HTML view's text, while it's open.
    pub html: Option<String>,
    /// A short line about the last thing done (a picture too big, trackers left out).
    pub note: Option<String>,
    /// Pictures from the internet being fetched: each address and what came back.
    fetching: Option<Receiver<Fetched>>,
}

impl SigEdit {
    pub fn new(email: &str, choice: Choice) -> SigEdit {
        let own = match &choice {
            Choice::Own(s) => s.clone(),
            _ => Signature::default(),
        };
        SigEdit { email: email.to_string(), choice, own, html: None, note: None, fetching: None }
    }

    fn taken(&self) -> Vec<String> {
        self.own.pictures.iter().map(|p| p.name.clone()).collect()
    }

    /// HTML pasted, imported or typed in the HTML view, taken as the signature's.
    fn take_html(&mut self, html: &str, replace: bool) -> String {
        let got = signature::from_html(html, &self.taken());
        self.own.pictures.extend(got.pictures);
        self.note = match (got.trackers, got.dropped) {
            (0, 0) => None,
            (t, 0) => Some(format!("Left out {t} tracking {}.", if t == 1 { "picture" } else { "pictures" })),
            (_, d) => Some(format!("Left out {d} {} Mail can't keep.", if d == 1 { "picture" } else { "pictures" })),
        };
        if replace {
            self.own.text = got.text.clone();
        }
        got.text
    }
}

/// A picture from a file or pasted, ready to keep with a signature: a PNG, JPEG or GIF no wider
/// than `KEEP_WIDTH` and no heavier than `MAX_PICTURE`.
pub(super) fn picture(stem: &str, data: &[u8], taken: &[String]) -> Result<Picture, String> {
    let kept = signature::picture_type(data).filter(|_| signature::size(data).is_some_and(|(w, _)| w <= KEEP_WIDTH) && data.len() <= MAX_PICTURE);
    let (mime, bytes) = match kept {
        Some(m) => (m, data.to_vec()),
        None => {
            let img = image::load_from_memory(data).map_err(|_| "Mail can't read that picture. Choose a PNG, JPEG or GIF.".to_string())?;
            let img = if img.width() > KEEP_WIDTH { img.resize(KEEP_WIDTH, u32::MAX, image::imageops::FilterType::Lanczos3) } else { img };
            let mut out = std::io::Cursor::new(Vec::new());
            img.write_to(&mut out, image::ImageFormat::Png).map_err(|e| e.to_string())?;
            let png = out.into_inner();
            if png.len() <= MAX_PICTURE {
                ("image/png", png)
            } else {
                let mut out = std::io::Cursor::new(Vec::new());
                image::DynamicImage::ImageRgb8(img.to_rgb8()).write_to(&mut out, image::ImageFormat::Jpeg).map_err(|e| e.to_string())?;
                ("image/jpeg", out.into_inner())
            }
        }
    };
    if bytes.len() > MAX_PICTURE {
        return Err(format!("That picture is too big. Choose one under {} KB.", MAX_PICTURE / 1024));
    }
    Ok(Picture { name: signature::free_name(stem, mime, taken), mime: mime.into(), data: bytes })
}

/// HTML on the clipboard, when what was copied was formatted (from a browser or another mail
/// program): Wayland's `wl-paste`, else X11's `xclip`.
fn clipboard_html() -> Option<String> {
    let run = |cmd: &str, args: &[&str]| std::process::Command::new(cmd).args(args).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        run("wl-paste", &["--list-types"]).filter(|t| t.lines().any(|l| l.trim() == "text/html"))?;
        run("wl-paste", &["--no-newline", "--type", "text/html"])
    } else {
        run("xclip", &["-selection", "clipboard", "-target", "TARGETS", "-out"]).filter(|t| t.lines().any(|l| l.trim() == "text/html"))?;
        run("xclip", &["-selection", "clipboard", "-target", "text/html", "-out"])
    }
}

/// A picture's Content-ID for showing it in the window: the same for the same bytes.
fn shown_cid(p: &Picture) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    p.data.hash(&mut h);
    format!("signature-{}-{:x}", p.name, h.finish())
}

/// A signature as it's sent, made into the form the window draws mail in, with its pictures
/// named as `pictures` holds them (`load`).
pub(super) fn doc(sig: &Signature) -> Doc {
    let att: Vec<Attachment> = sig.pictures.iter().map(|p| Attachment { name: p.name.clone(), mime: p.mime.clone(), data: p.data.clone(), inline: true, cid: shown_cid(p) }).collect();
    rivet_mailbox::html::convert(&signature::to_html(&sig.text, &att))
}

/// The signature's pictures loaded for drawing, by the address `doc` names them with.
pub(super) fn load(ctx: &egui::Context, sig: &Signature, pictures: &mut HashMap<String, Option<egui::TextureHandle>>) {
    for p in &sig.pictures {
        let key = format!("cid:{}", shown_cid(p));
        pictures.entry(key).or_insert_with_key(|key| crate::worker::decode(&p.data).map(|img| ctx.load_texture(format!("mail:{key}"), img, egui::TextureOptions::LINEAR)));
    }
}

/// The sample's signatures, for checks: Rivet's with a logo, its alias signing the same, and the
/// work account's without one.
pub(super) fn sample() -> HashMap<String, Choice> {
    let logo = rivet_look::icons::render_svg(super::ICON.modern.as_bytes(), 44).and_then(|img| super::composer::png(&img)).unwrap_or_default();
    let mut out = HashMap::new();
    out.insert("rivet@example.com".to_string(), Choice::Own(Signature { text: "**Rivet**\nRivetsoft · [rivetsoft.org](https://rivetsoft.org)\n![Rivet Mail](logo.png)".into(), pictures: vec![Picture { name: "logo.png".into(), mime: "image/png".into(), data: logo }] }));
    out.insert("rivet@work.example".to_string(), Choice::Own(Signature::plain("Rivet\n*Design team*, Work Example\n+1 555 0100")));
    out
}

impl MailApp {
    /// Read every address's signature, after moving any still in the accounts file to its own.
    pub(super) fn load_signatures(&mut self) {
        if self.checking {
            self.signatures = sample();
            return;
        }
        let root = signature::root();
        let mut changed = signature::migrate(&root, &mut self.accounts).unwrap_or(false);
        // Signing replies was one setting for every account before; each account starts with it.
        for a in self.accounts.iter_mut().filter(|a| a.sign_replies.is_none()) {
            a.sign_replies = Some(self.s.sign_replies);
            changed = true;
        }
        if changed {
            let _ = rivet_mailbox::account::save(&self.accounts);
        }
        self.signatures = self.accounts.iter().flat_map(|a| a.addresses()).map(|x| (x.email.to_lowercase(), signature::read(&root, &x.email))).collect();
    }

    pub(super) fn signature_choice(&self, email: &str) -> Choice {
        self.signatures.get(&email.to_lowercase()).cloned().unwrap_or(Choice::Account)
    }

    /// What mail from `email` with account `acct` signs with: its own, or its account's for an
    /// alias that has none. Empty for none.
    pub(super) fn signature_for(&self, acct: usize, email: &str) -> Signature {
        let Some(a) = self.accounts.get(acct) else { return Signature::default() };
        match self.signature_choice(email) {
            Choice::Own(s) => s,
            Choice::Account if !email.eq_ignore_ascii_case(&a.email) => match self.signature_choice(&a.email) {
                Choice::Own(s) => s,
                _ => Signature::default(),
            },
            _ => Signature::default(),
        }
    }

    /// The signature a message gets when it's written: a new message always, a reply or forward
    /// when its account signs those.
    pub(super) fn signature_on(&self, acct: usize, email: &str, new: bool) -> Signature {
        if new || self.accounts.get(acct).is_some_and(|a| a.sign_replies.unwrap_or(false)) { self.signature_for(acct, email) } else { Signature::default() }
    }

    fn keep_signature(&mut self, email: &str, choice: Choice) {
        if !self.checking
            && let Err(e) = signature::write(&signature::root(), email, &choice)
        {
            self.say(email, super::status::Level::Problem, "Couldn't save the signature. Try again.", e, super::status::Fix::None);
        }
        self.signatures.insert(email.to_lowercase(), choice);
    }

    /// A picture file chosen for the signature being edited.
    pub(super) fn signature_picture_chosen(&mut self, path: &std::path::Path) {
        let Some(ed) = self.prefs.as_mut().and_then(|p| p.sig.as_mut()) else { return };
        let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let made = std::fs::read(path).map_err(|_| "Mail couldn't open that file. Check you can open it.".to_string()).and_then(|d| add_picture(ed, &stem, &d));
        ed.note = made.err();
        self.signature_edited();
    }

    /// An HTML file chosen to import as the signature being edited.
    pub(super) fn signature_html_chosen(&mut self, path: &std::path::Path) {
        let Some(ed) = self.prefs.as_mut().and_then(|p| p.sig.as_mut()) else { return };
        match std::fs::read(path) {
            Ok(d) => {
                ed.take_html(&String::from_utf8_lossy(&d), true);
                ed.choice = Choice::Own(ed.own.clone());
                ed.html = None;
            }
            Err(_) => ed.note = Some("Mail couldn't open that file. Check you can open it.".into()),
        }
        self.signature_edited();
    }

    /// The edited signature saved, as it's changed.
    fn signature_edited(&mut self) {
        let Some(ed) = self.prefs.as_mut().and_then(|p| p.sig.as_mut()) else { return };
        if let Choice::Own(_) = ed.choice {
            ed.choice = Choice::Own(ed.own.clone());
        }
        let (email, choice) = (ed.email.clone(), ed.choice.clone());
        if self.signature_choice(&email) != choice {
            self.keep_signature(&email, choice);
        }
    }

    /// The Signature card of an account's page: which address, whether it signs, the editor
    /// with its formatting bar and HTML view, and the preview as it's sent.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn signature_card(&mut self, ui: &mut egui::Ui, sig: &mut Option<SigEdit>, acct: usize, accent: Color32, replies: &mut bool, add_picture: &mut bool, import: &mut bool) {
        let Some(a) = self.accounts.get(acct).cloned() else { return };
        let addresses = a.addresses();
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let ctx = ui.ctx().clone();
        let link_icon = self.icons.symbolic(&ctx, "insert-link-symbolic", 32);
        let bullets = self.icons.symbolic(&ctx, "format-list-bulleted-symbolic", 32);
        let numbers = self.icons.symbolic(&ctx, "format-list-numbered-symbolic", 32);
        let picture_icon = self.icons.symbolic(&ctx, "insert-image-symbolic", 32);
        let fmt_tips: Vec<String> = crate::keys::FORMATS.iter().map(|(a, _)| self.tip(a.label, a)).collect();
        // The address being edited: the account's own, until another of its addresses is picked.
        let pick = sig.as_ref().map(|e| e.email.clone()).filter(|e| addresses.iter().any(|x| x.email.eq_ignore_ascii_case(e))).unwrap_or_else(|| a.email.clone());
        // Checks: RIVET_MAIL_SIG=html opens the HTML view, alias picks the account's alias.
        let asked = if self.checking && sig.is_none() { std::env::var("RIVET_MAIL_SIG").unwrap_or_default() } else { String::new() };
        let pick = match addresses.get(1).filter(|_| asked.split(',').any(|w| w == "alias")) {
            Some(x) => x.email.clone(),
            None => pick,
        };
        if sig.as_ref().is_none_or(|e| e.email != pick) {
            let mut ed = SigEdit::new(&pick, self.signature_choice(&pick));
            if asked.split(',').any(|w| w == "html") {
                ed.html = Some(signature::edit_html(&ed.own.text));
            }
            *sig = Some(ed);
        }
        let mut chosen_address: Option<String> = None;
        let mut changed = false;
        let mut fetch = false;
        let Some(ed) = sig.as_mut() else { return };
        // Pictures from the internet that came back.
        if let Some(got) = ed.fetching.as_ref().and_then(|rx| rx.try_recv().ok()) {
            ed.fetching = None;
            let mut failed = 0;
            for (url, r) in got {
                let alt = signature::remote(&ed.own.text).into_iter().find(|(_, u)| *u == url).map(|(a, _)| a).unwrap_or_default();
                match r.map_err(|_| String::new()).and_then(|d| picture(if alt.is_empty() { "picture" } else { &alt }, &d, &ed.taken())) {
                    Ok(p) if ed.own.pictures.len() < MAX_PICTURES => {
                        ed.own.text = ed.own.text.replace(&format!("]({url})"), &format!("]({})", p.name));
                        ed.own.pictures.push(p);
                    }
                    _ => {
                        failed += 1;
                        ed.own.text = signature::without(&ed.own.text, &url);
                    }
                }
            }
            ed.note = (failed > 0).then(|| format!("Couldn't fetch {failed} {}, so {} left out.", if failed == 1 { "picture" } else { "pictures" }, if failed == 1 { "it was" } else { "they were" }));
            changed = true;
        }
        let alias = !pick.eq_ignore_ascii_case(&a.email);
        if addresses.len() > 1 {
            ui.horizontal(|ui| {
                ui.label("For");
                egui::ComboBox::from_id_salt("mail-signature-for").selected_text(&pick).width(260.0).show_ui(ui, |ui| {
                    for x in &addresses {
                        if ui.selectable_label(x.email.eq_ignore_ascii_case(&pick), x.email.as_str()).clicked() {
                            chosen_address = Some(x.email.clone());
                        }
                    }
                });
            });
            ui.add_space(6.0);
        }
        ui.horizontal(|ui| {
            let own = matches!(ed.choice, Choice::Own(_));
            if alias && ui.selectable_label(ed.choice == Choice::Account, "Same as Account").on_hover_text(a.email.as_str()).clicked() {
                ed.choice = Choice::Account;
                changed = true;
            }
            if ui.selectable_label(ed.choice == Choice::None, "None").clicked() {
                ed.choice = Choice::None;
                changed = true;
            }
            if ui.selectable_label(own, if alias { "Own Signature" } else { "Signature" }).clicked() && !own {
                ed.choice = Choice::Own(ed.own.clone());
                changed = true;
            }
        });
        if let Choice::Own(_) = ed.choice {
            ui.add_space(8.0);
            let body_id = egui::Id::unique(("mail-signature-text", &ed.email));
            let html_open = ed.html.is_some();
            // The formatting bar, as the composer has it, with pictures and the HTML view.
            let mut fmt = None;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let fg = v.text_color();
                ui.add_enabled_ui(!html_open, |ui| {
                    if editor::fmt_button(ui, None, egui::RichText::new("B").size(15.0 * rivet_look::fonts::scale()).family(rivet_look::live::editor_bold_family()).color(fg), &fmt_tips[0]) {
                        fmt = Some(editor::Fmt::Bold);
                    }
                    if editor::fmt_button(ui, None, egui::RichText::new("I").size(15.0 * rivet_look::fonts::scale()).italics().color(fg), &fmt_tips[1]) {
                        fmt = Some(editor::Fmt::Italic);
                    }
                    if editor::fmt_button(ui, link_icon.as_ref(), egui::RichText::new("Link"), &fmt_tips[2]) {
                        fmt = Some(editor::Fmt::Link);
                    }
                    if editor::fmt_button(ui, bullets.as_ref(), egui::RichText::new("•"), &fmt_tips[3]) {
                        fmt = Some(editor::Fmt::Bullet);
                    }
                    if editor::fmt_button(ui, numbers.as_ref(), egui::RichText::new("1."), &fmt_tips[4]) {
                        fmt = Some(editor::Fmt::Numbered);
                    }
                    ui.add_space(4.0);
                    let full = ed.own.pictures.len() >= MAX_PICTURES;
                    let tip = if full { format!("A signature holds up to {MAX_PICTURES} pictures") } else { format!("Add Picture (up to {} KB)", MAX_PICTURE / 1024) };
                    if ui.add_enabled_ui(!full, |ui| editor::fmt_button(ui, picture_icon.as_ref(), egui::RichText::new("Picture"), &tip)).inner {
                        *add_picture = true;
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut open = html_open;
                    if ui.toggle_value(&mut open, "Edit HTML").on_hover_text("Write or paste the signature as HTML").changed() {
                        ed.html = open.then(|| signature::edit_html(&ed.own.text));
                    }
                    if ui.button("Import…").on_hover_text("Import a signature saved as an HTML file").clicked() {
                        *import = true;
                    }
                });
            });
            if let Some(f) = fmt {
                editor::apply(ui.ctx(), body_id, &mut ed.own.text, f);
                changed = true;
            }
            let frame = egui::Frame::NONE.fill(v.extreme_bg_color).stroke(v.widgets.inactive.bg_stroke).corner_radius(rivet_look::theme::r_sm()).inner_margin(egui::Margin::symmetric(10, 6));
            if let Some(h) = ed.html.as_mut() {
                let mut edited = false;
                frame.show(ui, |ui| {
                    edited = ui.add(egui::TextEdit::multiline(h).code_editor().frame(egui::Frame::NONE).desired_rows(6).desired_width(f32::INFINITY).id_salt(("mail-signature-html", &pick))).accessible_name("Signature HTML").changed();
                });
                if edited {
                    let h = h.clone();
                    ed.take_html(&h, true);
                    changed = true;
                }
            } else {
                // Formatted HTML pasted from a browser or another mail program keeps its look.
                if !self_checking() && ui.memory(|m| m.has_focus(body_id)) {
                    let pasted = ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Paste(_))));
                    if pasted && let Some(html) = clipboard_html() {
                        let text = ed.take_html(&html, false);
                        ui.input_mut(|i| {
                            for e in i.events.iter_mut() {
                                if let egui::Event::Paste(t) = e {
                                    *t = text.clone();
                                }
                            }
                        });
                    }
                }
                if ui.memory(|m| m.has_focus(body_id))
                    && let Some(f) = editor::keys(&self.s.keys.take(ui.ctx(), |s| s == rivet_look::keys::Scope::Text))
                {
                    editor::apply(ui.ctx(), body_id, &mut ed.own.text, f);
                    changed = true;
                }
                let raw = if ui.memory(|m| m.has_focus(body_id)) { egui::TextEdit::load_state(ui.ctx(), body_id).and_then(|s| s.cursor.char_range()).map(|r| editor::line_of(&ed.own.text, r.primary.index.0)) } else { None };
                let look = editor::Look::of(ui, accent);
                frame.show(ui, |ui| {
                    let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
                        let mut job = editor::job(buf.as_str(), false, raw, &look);
                        job.wrap.max_width = wrap;
                        ui.fonts_mut(|f| f.layout_job(job))
                    };
                    let out = egui::TextEdit::multiline(&mut ed.own.text).id(body_id).frame(egui::Frame::NONE).desired_rows(4).desired_width(f32::INFINITY).lock_focus(true).hint_text(egui::RichText::new("Your name, and how to reach you").color(weak)).layouter(&mut layouter).show(ui);
                    editor::decorate(ui, &ed.own.text, false, raw, &out, &look);
                    if out.response.has_focus() {
                        rivet_look::a11y::takes_tab(ui.ctx(), out.response.id);
                    }
                    if out.response.changed() {
                        changed = true;
                    }
                    let _ = (*out.response).clone().accessible_name("Signature");
                });
            }
            let waiting = signature::remote(&ed.own.text);
            if !waiting.is_empty() {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    let n = waiting.len();
                    ui.label(egui::RichText::new(format!("{n} {} from the internet won't be sent.", if n == 1 { "picture" } else { "pictures" })).small().color(weak));
                    if ed.fetching.is_some() {
                        rivet_look::widgets::spinner(ui);
                    } else {
                        if ui.small_button("Fetch and Keep").clicked() {
                            fetch = true;
                        }
                        if ui.small_button("Remove").clicked() {
                            for (_, u) in &waiting {
                                ed.own.text = signature::without(&ed.own.text, u);
                            }
                            changed = true;
                        }
                    }
                });
            }
            if fetch {
                let (tx, rx) = channel();
                let urls: Vec<String> = waiting.iter().map(|(_, u)| u.clone()).collect();
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let got = urls.into_iter().map(|u| (u.clone(), rivet_accounts::http::download(&u, 4 * MAX_PICTURE as u64))).collect();
                    let _ = tx.send(got);
                    ctx.request_repaint();
                });
                ed.fetching = Some(rx);
            }
            if let Some(n) = &ed.note {
                ui.add_space(2.0);
                ui.label(egui::RichText::new(n).small().color(weak));
            }
        }
        if changed {
            if let Choice::Own(_) = ed.choice {
                ed.choice = Choice::Own(ed.own.clone());
            }
            let (email, choice) = (ed.email.clone(), ed.choice.clone());
            self.keep_signature(&email, choice);
        }
        // The preview: the signature as it's sent, under its line.
        let shown = self.signature_for(acct, &pick);
        ui.add_space(10.0);
        ui.label(egui::RichText::new("Preview").small().color(weak));
        ui.add_space(2.0);
        load(ui.ctx(), &shown, &mut self.pictures);
        let doc = doc(&shown);
        egui::Frame::NONE.fill(v.panel_fill).stroke(v.widgets.noninteractive.bg_stroke).corner_radius(rivet_look::theme::r_sm()).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if shown.is_empty() {
                ui.label(egui::RichText::new("No signature").color(weak));
            } else {
                ui.label(egui::RichText::new("-- ").color(weak));
                let mut open = false;
                super::draw_doc(ui, &doc, &self.pictures, false, accent, &mut open);
            }
        });
        ui.add_space(8.0);
        ui.checkbox(replies, "Sign replies and forwards too");
        if let Some(e) = chosen_address {
            *sig = Some(SigEdit::new(&e, self.signature_choice(&e)));
        }
    }
}

/// Add a picture to the signature being edited, at the end of its text.
fn add_picture(ed: &mut SigEdit, stem: &str, data: &[u8]) -> Result<(), String> {
    if ed.own.pictures.len() >= MAX_PICTURES {
        return Err(format!("A signature holds up to {MAX_PICTURES} pictures."));
    }
    let p = picture(stem, data, &ed.taken())?;
    let line = format!("![{}]({})", stem.replace([']', '['], ""), p.name);
    ed.own.text = if ed.own.text.trim().is_empty() { line } else { format!("{}\n{line}", ed.own.text.trim_end()) };
    ed.own.pictures.push(p);
    if let Some(h) = ed.html.as_mut() {
        *h = signature::edit_html(&ed.own.text);
    }
    Ok(())
}

/// Checks never read the clipboard.
fn self_checking() -> bool {
    rivet_xdg::settings::held()
}
