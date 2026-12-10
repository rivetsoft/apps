//! Preferences, laid out as in every Rivet app: a sidebar of pages, and the page's settings on
//! cards beside it under its title. Every change is saved at once.

use eframe::egui::{self, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::theme::paint_tex;
use rivet_look::{prefs, windows};
use rivet_mailbox::account::{self, Account, Auth, Security};

use super::status::{Fix, Level};
use super::{MailApp, Setup};
use crate::settings::{MarkRead, Pictures, Tool};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Accounts,
    Reading,
    Writing,
    Notifications,
    Appearance,
    Toolbar,
    Tools,
    Keyboard,
    About,
}

impl Page {
    const ALL: [Page; 9] = [Page::Accounts, Page::Reading, Page::Writing, Page::Notifications, Page::Appearance, Page::Toolbar, Page::Tools, Page::Keyboard, Page::About];

    fn label(self) -> &'static str {
        match self {
            Page::Accounts => "Accounts",
            Page::Reading => "Reading",
            Page::Writing => "Writing",
            Page::Notifications => "Notifications",
            Page::Appearance => "Appearance",
            Page::Toolbar => "Toolbar",
            Page::Tools => "AI Tools",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }

    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::Accounts => "Your mail accounts, and how often Mail checks them",
            Page::Reading => "Pictures in mail, marking as read, and conversations",
            Page::Writing => "Which account new mail is from, and how replies are written",
            Page::Notifications => "When Mail tells you new mail has arrived",
            Page::Appearance => "Colors, style, text size and the conversation list",
            Page::Toolbar => "The buttons on the toolbar, and their order",
            Page::Tools => "What AI assistants can use, and when they ask",
            Page::Keyboard => "Keys and what they do",
            Page::About => "",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Page::Accounts => "system-users-symbolic",
            Page::Reading => "mail-unread-symbolic",
            Page::Writing => "mail-message-new-symbolic",
            Page::Notifications => "preferences-system-notifications-symbolic",
            Page::Appearance => "preferences-desktop-appearance-symbolic",
            Page::Toolbar => "open-menu-symbolic",
            Page::Tools => "system-run-symbolic",
            Page::Keyboard => "input-keyboard-symbolic",
            Page::About => "help-about-symbolic",
        }
    }

    /// A page by its name, for the screenshot hook ("look" is Appearance's old name); Accounts
    /// for any other name.
    pub fn from_name(n: &str) -> Page {
        match n.trim().to_ascii_lowercase().as_str() {
            "look" => return Page::Appearance,
            "tools" | "ai" => return Page::Tools,
            _ => {}
        }
        Page::ALL.into_iter().find(|p| p.label().eq_ignore_ascii_case(n.trim())).unwrap_or(Page::Accounts)
    }
}

/// The keys, for the Keyboard page. Keep it in step with `keys`, the menus and the toolbar.
const KEYS: &[(&str, &str)] = &[
    ("Write a message", "Ctrl+N"),
    ("Check for mail", "F5"),
    ("Search", "Ctrl+F"),
    ("Select all", "Ctrl+A"),
    ("Reply", "Ctrl+R"),
    ("Reply to all", "Ctrl+Shift+R"),
    ("Forward", "Ctrl+L"),
    ("Send the message", "Ctrl+Enter"),
    ("Next or previous conversation", "J / K"),
    ("Archive", "E"),
    ("Delete", "#"),
    ("Move to a folder", "V"),
    ("Star or unstar", "S"),
    ("Mark as read", "Shift+I"),
    ("Mark as unread", "Shift+U"),
    ("Junk or not junk", "!"),
    ("New tab", "Ctrl+T"),
    ("Close the tab", "Ctrl+W"),
    ("Next or previous tab", "Ctrl+Tab / Ctrl+Shift+Tab"),
    ("Go to a tab", "Ctrl+1 to Ctrl+9"),
    ("Open a conversation or folder in a new tab", "Middle-click"),
    ("Split right", "F3 / Ctrl+Shift+Enter"),
    ("Split down", "Shift+F3"),
    ("Close the split", "Ctrl+Shift+W"),
    ("Next or previous split", "F6 / Shift+F6"),
    ("Move the split", "Ctrl+Alt+Shift+. / ,"),
    ("Show or hide the menu bar", "Ctrl+M"),
    ("Preferences", "Ctrl+,"),
    ("Quit", "Ctrl+Q"),
];

/// The Preferences window while it's open: its page, where it is, the account picked on the
/// Accounts page and a new password typed there.
pub struct Prefs {
    page: Page,
    win: windows::WinState,
    pub(super) acct: usize,
    password: String,
    about_icon: Option<egui::TextureHandle>,
    /// The check hooks (RIVET_MAIL_PREFS_SCROLL, RIVET_MAIL_PREFS_SEARCH) have been applied.
    scrolled: bool,
    /// The signature being edited on the Accounts page.
    pub(super) sig: Option<super::signatures::SigEdit>,
}

/// What a click on the Accounts page asks for, done once the window is drawn.
enum AccountAct {
    Add,
    Remove(usize),
    SignInAgain(usize),
    SavePassword(usize),
}

impl MailApp {
    pub(super) fn open_prefs(&mut self, page: Page) {
        match self.prefs.as_mut() {
            Some(p) => p.page = page,
            None => self.prefs = Some(Prefs { page, win: windows::WinState::new(73, Vec2::new(800.0, 720.0)), acct: self.acct, password: String::new(), about_icon: None, scrolled: false, sig: None }),
        }
    }

    pub(super) fn prefs_window(&mut self, ctx: &egui::Context) {
        let Some(mut pr) = self.prefs.take() else { return };
        // Icon themes without a keyboard symbol show the find symbol there, as Notes does.
        let tab_icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| self.icon(ctx, p.icon()).or_else(|| (*p == Page::Keyboard).then(|| self.icon(ctx, "edit-find-symbolic")).flatten())).collect();
        if pr.page == Page::About && pr.about_icon.is_none() {
            pr.about_icon = rivet_look::icons::render_svg(super::ICON_SVG.as_bytes(), 192).map(|img| ctx.load_texture("rivet-mail-about", img, egui::TextureOptions::LINEAR));
        }
        pr.acct = pr.acct.min(self.accounts.len().saturating_sub(1));
        let page_now = pr.page;
        let before = self.s.clone();
        let pal = self.look.palette().cloned();
        let mut pick: Option<Page> = None;
        let mut edited: Option<Account> = None;
        let mut act: Option<AccountAct> = None;
        let mut win = std::mem::replace(&mut pr.win, windows::WinState::new(0, Vec2::ZERO));
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&tab_icons).map(|(p, icon)| prefs::Tab::new(p.label(), icon.as_ref()).about(p.about()).apart(*p == Page::About)).collect();
        // Checks: RIVET_MAIL_PREFS_SCROLL=PX opens the page scrolled down.
        let first = self.checking && !std::mem::replace(&mut pr.scrolled, true);
        let scroll = std::env::var("RIVET_MAIL_PREFS_SCROLL").ok().filter(|_| first).and_then(|v| v.parse::<f32>().ok());
        // Checks: RIVET_MAIL_PREFS_SEARCH=WORDS types them into the sidebar's search.
        if let Some(q) = std::env::var("RIVET_MAIL_PREFS_SEARCH").ok().filter(|_| first) {
            prefs::set_search(ctx, &win, &q);
        }
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page_now).unwrap_or(0), page_now != Page::About, |ui| {
            if let Some(px) = scroll {
                ui.scroll_with_delta_animation(Vec2::new(0.0, -px), egui::style::ScrollAnimation::none());
            }
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            let card = v.faint_bg_color;
            let section = |ui: &mut egui::Ui, title: &str, body: &mut dyn FnMut(&mut egui::Ui)| prefs::card(ui, title, |ui| body(ui));
            let hint = |ui: &mut egui::Ui, text: &str| {
                ui.add(egui::Label::new(egui::RichText::new(text).small().color(weak)).wrap());
            };
            let grid = |ui: &mut egui::Ui, id: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
                egui::Grid::new(id).num_columns(2).spacing([24.0, 14.0]).min_col_width(120.0).show(ui, |ui| body(ui));
            };
            match page_now {
                Page::Accounts => {
                    section(ui, "Accounts", &mut |ui| {
                        if self.accounts.is_empty() {
                            hint(ui, "No accounts yet. Add one to read and send your mail here.");
                        }
                        for (i, a) in self.accounts.iter().enumerate() {
                            let sel = i == pr.acct;
                            let kind = match a.provider() {
                                Some(p) => format!("Signed in with {}", p.name()),
                                None => a.imap.host.clone(),
                            };
                            let resp = rivet_look::list::Row::new(&a.email).second(&kind).selected(sel).on(card).show(ui).role(Role::RadioButton, a.email.as_str()).selected(sel);
                            if resp.clicked() {
                                pr.acct = i;
                                pr.password.clear();
                            }
                        }
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui.button("Add Account…").clicked() {
                                act = Some(AccountAct::Add);
                            }
                            if ui.add_enabled(!self.accounts.is_empty(), egui::Button::new("Remove Account…")).clicked() {
                                act = Some(AccountAct::Remove(pr.acct));
                            }
                        });
                    });
                    if let Some(a) = self.accounts.get(pr.acct) {
                        let mut a = a.clone();
                        let old = a.clone();
                        section(ui, &a.email.clone(), &mut |ui| {
                            grid(ui, "mail-account", &mut |ui| {
                                ui.label("Name");
                                ui.add(egui::TextEdit::singleline(&mut a.name).desired_width(280.0)).accessible_name("Name");
                                ui.end_row();
                            });
                            ui.add_space(4.0);
                            hint(ui, "People see your mail come from this name.");
                        });
                        let mut replies = a.sign_replies.unwrap_or(false);
                        let (mut add_picture, mut import) = (false, false);
                        let accent = v.hyperlink_color;
                        section(ui, "Signature", &mut |ui| self.signature_card(ui, &mut pr.sig, pr.acct, accent, &mut replies, &mut add_picture, &mut import));
                        if replies != a.sign_replies.unwrap_or(false) {
                            a.sign_replies = Some(replies);
                        }
                        if add_picture {
                            self.chooser.ask(super::Want::SignaturePicture, rivet_look::chooser::Ask::open("Add a Picture").filter(rivet_xdg::portal::Filter::pictures()));
                        }
                        if import {
                            self.chooser.ask(super::Want::SignatureHtml, rivet_look::chooser::Ask::open("Import a Signature").filter(rivet_xdg::portal::Filter::new("HTML").exts(&["html", "htm"])));
                        }
                        section(ui, "Newsletters and promotions", &mut |ui| {
                            let mut apart = !a.no_sort;
                            ui.checkbox(&mut apart, "Show them apart from the inbox");
                            a.no_sort = !apart;
                            let mut moving = !a.bulk_folder.is_empty();
                            ui.add_enabled_ui(apart, |ui| {
                                ui.horizontal(|ui| {
                                    if ui.checkbox(&mut moving, "Move to a folder").changed() {
                                        a.bulk_folder = if moving { "Newsletters".into() } else { String::new() };
                                    }
                                    if moving {
                                        let mut name = a.bulk_folder.clone();
                                        ui.add(egui::TextEdit::singleline(&mut name).desired_width(170.0)).accessible_name("Folder");
                                        if !name.trim().is_empty() {
                                            a.bulk_folder = name;
                                        }
                                    }
                                });
                            });
                            ui.add_space(4.0);
                            hint(ui, if moving && apart { "Mail moves them on the server too, so other mail apps see the folder." } else { "They stay in the inbox on the server; only Mail shows them apart." });
                        });
                        match a.auth.clone() {
                            Auth::SignIn(p) => {
                                section(ui, "Sign-in", &mut |ui| {
                                    ui.label(format!("Signed in with {}.", p.name()));
                                    ui.add_space(4.0);
                                    if ui.button("Sign In Again…").clicked() {
                                        act = Some(AccountAct::SignInAgain(pr.acct));
                                    }
                                    hint(ui, &format!("Sign in again if {} stops letting Mail check this account.", p.name()));
                                });
                            }
                            Auth::Password(mut user) => {
                                section(ui, "Servers", &mut |ui| {
                                    grid(ui, "mail-servers", &mut |ui| {
                                        ui.label("User name");
                                        ui.add(egui::TextEdit::singleline(&mut user).hint_text(a.email.as_str()).desired_width(280.0)).accessible_name("User name");
                                        ui.end_row();
                                        for (label, srv) in [("Incoming (IMAP)", &mut a.imap), ("Outgoing (SMTP)", &mut a.smtp)] {
                                            ui.label(label);
                                            ui.horizontal(|ui| {
                                                ui.add(egui::TextEdit::singleline(&mut srv.host).desired_width(170.0)).accessible_name(format!("{label} server"));
                                                ui.add(egui::DragValue::new(&mut srv.port).range(1..=65535)).accessible_name(format!("{label} port"));
                                                egui::ComboBox::from_id_salt(("mail-security", label)).selected_text(srv.security.label()).width(100.0).show_ui(ui, |ui| {
                                                    for s in [Security::Tls, Security::StartTls, Security::Plain] {
                                                        ui.selectable_value(&mut srv.security, s, s.label());
                                                    }
                                                });
                                            });
                                            ui.end_row();
                                        }
                                        ui.label("Password");
                                        ui.horizontal(|ui| {
                                            ui.add(egui::TextEdit::singleline(&mut pr.password).password(true).hint_text("New password").desired_width(170.0)).accessible_name("New password");
                                            if ui.add_enabled(!pr.password.is_empty(), egui::Button::new("Save Password")).clicked() {
                                                act = Some(AccountAct::SavePassword(pr.acct));
                                            }
                                        });
                                        ui.end_row();
                                    });
                                    ui.add_space(4.0);
                                    hint(ui, "Mail uses these from its next check for mail.");
                                });
                                a.auth = Auth::Password(user.trim().to_string());
                            }
                        }
                        if a != old {
                            edited = Some(a);
                        }
                    }
                    section(ui, "Checking for mail", &mut |ui| {
                        grid(ui, "mail-check", &mut |ui| {
                            ui.label("Check every");
                            ui.horizontal(|ui| {
                                for m in [5, 10, 15, 30, 60] {
                                    ui.selectable_value(&mut self.s.check_minutes, m, format!("{m} min"));
                                }
                            });
                            ui.end_row();
                            ui.label("First check brings down");
                            ui.horizontal(|ui| {
                                for (n, label) in [(200, "200"), (500, "500"), (2000, "2,000"), (10_000, "10,000")] {
                                    ui.selectable_value(&mut self.s.first_sync, n, label);
                                }
                            });
                            ui.end_row();
                        });
                        ui.add_space(4.0);
                        hint(ui, "The first check of a folder brings down this many of its newest messages.");
                    });
                }
                Page::Reading => {
                    section(ui, "Pictures from the internet", &mut |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.selectable_value(&mut self.s.pictures, Pictures::Ask, "Ask each time");
                            ui.selectable_value(&mut self.s.pictures, Pictures::Known, "From people I write to");
                            ui.selectable_value(&mut self.s.pictures, Pictures::Always, "Always show");
                        });
                        ui.add_space(4.0);
                        hint(
                            ui,
                            match self.s.pictures {
                                Pictures::Always => "Showing them lets a sender see when you open a message, though trackers are still removed.",
                                Pictures::Known => "People you've written to can see when you open a message; everyone else's pictures stay hidden.",
                                Pictures::Ask => "Hidden pictures can't tell a sender you opened the message, and Show Images shows them for one.",
                            },
                        );
                    });
                    section(ui, "Mark as read", &mut |ui| {
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.s.mark_read, MarkRead::Now, "Right away");
                            ui.selectable_value(&mut self.s.mark_read, MarkRead::Later, "After 3 seconds");
                            ui.selectable_value(&mut self.s.mark_read, MarkRead::Never, "Never");
                        });
                        if self.s.mark_read == MarkRead::Never {
                            ui.add_space(4.0);
                            hint(ui, "Use Mark as Read on the toolbar.");
                        }
                    });
                    section(ui, "Conversations", &mut |ui| {
                        ui.checkbox(&mut self.s.conversations, "Show messages as conversations");
                        ui.add_space(4.0);
                        hint(ui, "A conversation shows a message with its replies, your own from Sent included.");
                    });
                    if self.accounts.len() >= 2 {
                        section(ui, "Accounts", &mut |ui| {
                            ui.checkbox(&mut self.s.combined, "Show All Inboxes above your accounts");
                            ui.add_space(4.0);
                            hint(ui, "Drafts, Sent and Spam are combined there too, and Mail opens on All Inboxes.");
                        });
                    }
                }
                Page::Writing => {
                    section(ui, "New messages", &mut |ui| {
                        grid(ui, "mail-from", &mut |ui| {
                            ui.label("Write from");
                            let shown = self.accounts.iter().find(|a| a.id == self.s.from).map(|a| a.email.clone()).unwrap_or_else(|| "The account that's open".into());
                            egui::ComboBox::from_id_salt("mail-from-pick").selected_text(shown).width(260.0).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.s.from, String::new(), "The account that's open");
                                for a in &self.accounts {
                                    ui.selectable_value(&mut self.s.from, a.id.clone(), a.email.as_str());
                                }
                            });
                            ui.end_row();
                        });
                    });
                    section(ui, "Replies", &mut |ui| {
                        ui.checkbox(&mut self.s.quote, "Quote the message you reply to");
                        ui.add_space(6.0);
                        ui.label("Write replies and forwards");
                        ui.horizontal_wrapped(|ui| {
                            ui.selectable_value(&mut self.s.reply_window, false, "Under the conversation");
                            ui.selectable_value(&mut self.s.reply_window, true, "In a window");
                        });
                        ui.add_space(4.0);
                        hint(ui, "The Pop out and Pop in buttons on a reply move it between the two while you write.");
                    });
                }
                Page::Notifications => {
                    section(ui, "New mail", &mut |ui| {
                        ui.checkbox(&mut self.s.notify, "Show a notification for new mail");
                        ui.add_space(4.0);
                        hint(ui, "Only new mail in an inbox shows one.");
                    });
                    if self.accounts.len() > 1 {
                        section(ui, "Accounts", &mut |ui| {
                            ui.add_enabled_ui(self.s.notify, |ui| {
                                for a in &self.accounts {
                                    let mut on = !self.s.quiet.contains(&a.id);
                                    if ui.checkbox(&mut on, a.email.as_str()).changed() {
                                        if on {
                                            self.s.quiet.retain(|q| *q != a.id);
                                        } else {
                                            self.s.quiet.push(a.id.clone());
                                        }
                                    }
                                }
                            });
                        });
                    }
                }
                Page::Appearance => {
                    prefs::appearance(ui, pal.as_ref(), &mut self.s.look);
                    section(ui, "Conversation list", &mut |ui| {
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.s.compact, false, "Comfortable");
                            ui.selectable_value(&mut self.s.compact, true, "Compact");
                        });
                        ui.add_space(4.0);
                        hint(ui, "Compact leaves out the line of each conversation's newest message.");
                        ui.add_space(6.0);
                        ui.checkbox(&mut self.s.sender_pictures, "Show sender pictures");
                        hint(ui, "Each conversation shows its sender's initials in a circle, colored as beside their messages.");
                    });
                }
                Page::Toolbar => {
                    section(ui, "Toolbar", &mut |ui| {
                        let icons = &mut self.icons;
                        rivet_look::toolbar::editor(ui, &mut self.s.toolbar, &Tool::ALL, &Tool::default_layout(), |ui, r, t| {
                            let fg = ui.visuals().text_color();
                            let p = ui.painter();
                            match t.icon().and_then(|name| icons.symbolic(ui.ctx(), name, 32)) {
                                Some(tex) => paint_tex(p, &tex, r.shrink(1.0), fg),
                                None if t == Tool::Menu => rivet_look::glyphs::paint(p, r, rivet_look::glyphs::Glyph::Menu, fg),
                                None if t == Tool::Flex => rivet_look::toolbar::paint_flexible_space(p, r, ui.visuals().weak_text_color()),
                                None => {
                                    let c = r.center();
                                    p.line_segment([c - Vec2::new(0.0, 7.0), c + Vec2::new(0.0, 7.0)], Stroke::new(1.5, ui.visuals().weak_text_color()));
                                }
                            }
                        });
                    });
                }
                Page::Tools => {
                    if prefs::tools(ui, "Rivet Mail", "mail", &crate::mcp::tools(), &mut self.s.ai) {
                        self.s.save();
                    }
                }
                Page::Keyboard => section(ui, "Keys", &mut |ui| prefs::keys(ui, "mail-keys", KEYS)),
                Page::About => prefs::about(ui, pr.about_icon.as_ref(), "Rivet Mail", &format!("{}, early alpha", env!("CARGO_PKG_VERSION")), "Mail from Google, Microsoft and any IMAP server, kept on this computer."),
            }
        });
        pr.win = win;
        if let Some(i) = shown.picked {
            pick = Some(Page::ALL[i]);
        }
        if let Some(p) = pick {
            pr.page = p;
        }
        if let Some(a) = edited {
            match account::add(a.clone(), None) {
                Ok(_) => {
                    if let Some(x) = self.accounts.get_mut(pr.acct) {
                        *x = a;
                    }
                }
                Err(e) => {
                    let who = a.email.clone();
                    self.say(&who, Level::Problem, "Couldn't save the account's changes. Try again.", e, Fix::None);
                }
            }
        }
        match act {
            Some(AccountAct::Add) => self.setup = Some(Setup::new()),
            Some(AccountAct::Remove(i)) => self.remove_ask = Some(i),
            Some(AccountAct::SignInAgain(i)) => self.sign_in_again(i),
            Some(AccountAct::SavePassword(i)) => {
                if let Some(a) = self.accounts.get(i).cloned() {
                    match account::set_password(&a.id, &a.email, &pr.password) {
                        Ok(()) => {
                            self.say(&a.email, Level::Done, "Saved the password.", "", Fix::None);
                            self.sync(i);
                        }
                        Err(e) => self.say(&a.email, Level::Problem, "Couldn't save the password, so Mail still uses the old one.", e, Fix::None),
                    }
                    pr.password.clear();
                }
            }
            None => {}
        }
        if self.s.look.style != before.look.style {
            self.look.set_style(self.s.look.style);
        }
        if self.s.conversations != before.conversations {
            self.changed();
        }
        if !self.s.combined && self.combined.is_some() {
            let ai = self.acct;
            let name = self.caches.get(ai).and_then(|c| c.by_role(rivet_mailbox::imap::Role::Inbox).map(|i| c.folders[i].folder.name.clone())).unwrap_or_else(|| "INBOX".into());
            self.open_folder(ai, name);
        }
        if self.s != before {
            self.s.save();
        }
        if shown.open {
            self.prefs = Some(pr);
        }
    }
}
