//! Preferences, laid out like Rivet Files' and Rivet Notes': a list of pages on the left, the
//! page's settings on cards on the right. Every change is saved at once.

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::theme::{ACCENTS, Mode, paint_tex, r_lg, r_md, r_sm, r_xs, selected_tile};
use rivet_look::{fonts, palette, windows};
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
    Look,
    Toolbar,
    About,
}

impl Page {
    const ALL: [Page; 7] = [Page::Accounts, Page::Reading, Page::Writing, Page::Notifications, Page::Look, Page::Toolbar, Page::About];

    fn label(self) -> &'static str {
        match self {
            Page::Accounts => "Accounts",
            Page::Reading => "Reading",
            Page::Writing => "Writing",
            Page::Notifications => "Notifications",
            Page::Look => "Look",
            Page::Toolbar => "Toolbar",
            Page::About => "About",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Page::Accounts => "system-users-symbolic",
            Page::Reading => "mail-unread-symbolic",
            Page::Writing => "mail-message-new-symbolic",
            Page::Notifications => "preferences-system-notifications-symbolic",
            Page::Look => "preferences-desktop-appearance-symbolic",
            Page::Toolbar => "open-menu-symbolic",
            Page::About => "help-about-symbolic",
        }
    }

    /// A page by its name, for the screenshot hook; Accounts for any other name.
    pub fn from_name(n: &str) -> Page {
        Page::ALL.into_iter().find(|p| p.label().eq_ignore_ascii_case(n.trim())).unwrap_or(Page::Accounts)
    }
}

/// The Preferences window while it's open: its page, where it is, the account picked on the
/// Accounts page and a new password typed there.
pub struct Prefs {
    page: Page,
    win: windows::WinState,
    pub(super) acct: usize,
    password: String,
    about_icon: Option<egui::TextureHandle>,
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
            None => self.prefs = Some(Prefs { page, win: windows::WinState::new(73, Vec2::new(800.0, 720.0)), acct: self.acct, password: String::new(), about_icon: None }),
        }
    }

    pub(super) fn prefs_window(&mut self, ctx: &egui::Context) {
        let Some(mut pr) = self.prefs.take() else { return };
        let chrome = windows::Chrome { title: "Preferences".into(), icon: self.icon(ctx, "preferences-system-symbolic"), close: None, flush: true };
        let tab_icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| self.icon(ctx, p.icon())).collect();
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
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(6.0), Vec2::new(620.0, 400.0), |ui| {
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            let full_h = ui.available_height();
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                // ---- the pages
                let side_fill = palette::mix(v.window_fill, v.panel_fill, 0.6);
                egui::Frame::NONE.fill(side_fill).corner_radius(egui::CornerRadius { sw: r_lg(), ..Default::default() }).inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 4 }).show(ui, |ui| {
                    ui.set_width(168.0);
                    ui.set_min_height(full_h - 10.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        for (i, p) in Page::ALL.iter().enumerate() {
                            if *p == Page::About {
                                ui.add_space(10.0);
                            }
                            let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
                            let sel = *p == page_now;
                            let resp = resp.role(Role::Tab, p.label()).selected(sel);
                            if sel {
                                let (fill, stroke) = selected_tile(&v, side_fill);
                                ui.painter().rect_filled(r, r_sm(), fill);
                                ui.painter().rect_stroke(r, r_sm(), stroke, egui::StrokeKind::Inside);
                            } else if resp.hovered() {
                                ui.painter().rect_filled(r, r_sm(), v.widgets.hovered.weak_bg_fill);
                            }
                            let fg = if sel { v.strong_text_color() } else { v.text_color() };
                            if let Some(t) = &tab_icons[i] {
                                paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(r.left() + 20.0, r.center().y), Vec2::splat(16.0)), fg);
                            }
                            ui.painter().text(Pos2::new(r.left() + 40.0, r.center().y), egui::Align2::LEFT_CENTER, p.label(), fonts::ui_font(13.5), fg);
                            if resp.clicked() {
                                pick = Some(*p);
                            }
                        }
                    });
                });
                // ---- the page
                ui.vertical(|ui| {
                    let mut scroll = egui::ScrollArea::vertical().id_salt(("mail-prefs", page_now as u8)).auto_shrink([false, false]);
                    // Checks: RIVET_MAIL_PREFS_SCROLL=PX opens the page scrolled down.
                    if let Some(px) = std::env::var("RIVET_MAIL_PREFS_SCROLL").ok().filter(|_| self.checking).and_then(|v| v.parse::<f32>().ok()) {
                        scroll = scroll.vertical_scroll_offset(px);
                    }
                    scroll.show(ui, |ui| {
                        egui::Frame::NONE.inner_margin(egui::Margin { left: 26, right: 22, top: 18, bottom: 22 }).show(ui, |ui| {
                            ui.set_width(ui.available_width().max(360.0));
                            ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
                            ui.spacing_mut().button_padding = Vec2::new(10.0, 4.0);
                            let card = v.faint_bg_color;
                            let section = |ui: &mut egui::Ui, title: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
                                ui.label(egui::RichText::new(title).strong().size(14.5));
                                ui.add_space(4.0);
                                egui::Frame::NONE.fill(card).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(18, 16)).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    body(ui);
                                });
                                ui.add_space(22.0);
                            };
                            let hint = |ui: &mut egui::Ui, text: &str| {
                                ui.add(egui::Label::new(egui::RichText::new(text).small().color(weak)).wrap());
                            };
                            let grid = |ui: &mut egui::Ui, id: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
                                egui::Grid::new(id).num_columns(2).spacing([24.0, 14.0]).min_col_width(120.0).show(ui, |ui| body(ui));
                            };
                            if page_now != Page::About {
                                ui.label(egui::RichText::new(page_now.label()).size(20.0).strong());
                                ui.add_space(14.0);
                            }
                            match page_now {
                                Page::Accounts => {
                                    section(ui, "Accounts", &mut |ui| {
                                        if self.accounts.is_empty() {
                                            hint(ui, "No accounts yet. Add one to read and send your mail here.");
                                        }
                                        for (i, a) in self.accounts.iter().enumerate() {
                                            let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
                                            let sel = i == pr.acct;
                                            let resp = resp.role(Role::RadioButton, a.email.as_str()).selected(sel);
                                            if sel {
                                                let (fill, stroke) = selected_tile(&v, card);
                                                ui.painter().rect_filled(r, r_sm(), fill);
                                                ui.painter().rect_stroke(r, r_sm(), stroke, egui::StrokeKind::Inside);
                                            } else if resp.hovered() {
                                                ui.painter().rect_filled(r, r_sm(), v.widgets.hovered.weak_bg_fill);
                                            }
                                            let kind = match a.provider() {
                                                Some(p) => format!("Signed in with {}", p.name()),
                                                None => a.imap.host.clone(),
                                            };
                                            ui.painter().text(Pos2::new(r.left() + 10.0, r.top() + 12.0), egui::Align2::LEFT_CENTER, &a.email, fonts::ui_font(13.5), v.text_color());
                                            ui.painter().text(Pos2::new(r.left() + 10.0, r.top() + 29.0), egui::Align2::LEFT_CENTER, kind, fonts::ui_font(12.0), weak);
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
                                                ui.label("Signature");
                                                ui.add(egui::TextEdit::multiline(&mut a.signature).desired_rows(3).desired_width(280.0)).accessible_name("Signature");
                                                ui.end_row();
                                            });
                                            ui.add_space(4.0);
                                            hint(ui, "People see your mail come from this name, and the signature goes at the end of new messages.");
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
                                        hint(ui, "Servers that can say when mail arrives send it right away, and the first check of a folder brings down this many of its newest messages.");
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
                                        ui.checkbox(&mut self.s.sign_replies, "Add your signature to replies and forwards");
                                        ui.add_space(6.0);
                                        ui.label("Write replies and forwards");
                                        ui.horizontal_wrapped(|ui| {
                                            ui.selectable_value(&mut self.s.reply_window, false, "Under the conversation");
                                            ui.selectable_value(&mut self.s.reply_window, true, "In a window of their own");
                                        });
                                        ui.add_space(4.0);
                                        hint(ui, "Pop Out and Pop In on a reply move it between the two while you write.");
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
                                Page::Look => {
                                    section(ui, "Style", &mut |ui| {
                                        rivet_look::style::choice(ui, &mut self.s.style);
                                    });
                                    section(ui, "Desktop colors", &mut |ui| {
                                        ui.checkbox(&mut self.s.follow_desktop_colors, "Follow desktop colors");
                                        match (&pal, palette::follows(pal.as_ref(), self.s.follow_desktop_colors)) {
                                            (Some(p), true) => {
                                                ui.add_space(4.0);
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 6.0;
                                                    for c in [p.accent, p.window_bg, p.view_bg, p.window_fg].into_iter().flatten() {
                                                        let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                                        ui.painter().rect_filled(r, r_xs(), c);
                                                        ui.painter().rect_stroke(r, r_xs(), Stroke::new(1.0, weak), egui::StrokeKind::Inside);
                                                    }
                                                    ui.label(egui::RichText::new(p.source_label()).small().color(weak));
                                                });
                                            }
                                            (None, true) => hint(ui, "No desktop color file was found, so Light or dark and Accent below are used."),
                                            _ => hint(ui, "Light or dark and Accent below are used."),
                                        }
                                    });
                                    let manual = palette::shown(pal.as_ref(), self.s.follow_desktop_colors).is_none();
                                    section(ui, "Colors", &mut |ui| {
                                        grid(ui, "mail-look", &mut |ui| {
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
                                                None if t == Tool::Menu => {
                                                    let c = r.center();
                                                    for dy in [-4.0f32, 0.0, 4.0] {
                                                        p.line_segment([c + Vec2::new(-6.0, dy), c + Vec2::new(6.0, dy)], Stroke::new(1.6, fg));
                                                    }
                                                }
                                                None if t == Tool::Flex => rivet_look::toolbar::paint_flexible_space(p, r, ui.visuals().weak_text_color()),
                                                None => {
                                                    let c = r.center();
                                                    p.line_segment([c - Vec2::new(0.0, 7.0), c + Vec2::new(0.0, 7.0)], Stroke::new(1.5, ui.visuals().weak_text_color()));
                                                }
                                            }
                                        });
                                    });
                                }
                                Page::About => {
                                    ui.vertical_centered(|ui| {
                                        ui.add_space(24.0);
                                        if let Some(t) = &pr.about_icon {
                                            ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(96.0)));
                                        }
                                        ui.add_space(10.0);
                                        ui.label(egui::RichText::new("Rivet Mail").size(22.0).strong());
                                        ui.label(egui::RichText::new(format!("Version {}, early alpha", env!("CARGO_PKG_VERSION"))).color(weak));
                                        ui.add_space(14.0);
                                        ui.label("Mail from Google, Microsoft and any IMAP server, kept on this computer.");
                                        ui.label(egui::RichText::new("Not there yet: saving drafts, rich text in the composer and PGP.").color(weak));
                                        ui.add_space(14.0);
                                        ui.hyperlink_to("Source code", "https://github.com/rivetsoft/apps");
                                    });
                                }
                            }
                        });
                    });
                });
            });
        });
        pr.win = win;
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
        if self.s.style != before.style {
            self.look.set_style(self.s.style);
        }
        if self.s.conversations != before.conversations {
            self.changed();
        }
        if self.s != before {
            self.s.save();
        }
        if shown.open {
            self.prefs = Some(pr);
        }
    }
}
