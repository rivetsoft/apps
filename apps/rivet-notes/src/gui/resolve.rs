//! Resolving conflict copies in the window: the banner on a note that has one, the two
//! versions side by side with the parts that differ marked, and the line that says what was
//! done, with Undo. The files and what's safe to do with them are `crate::conflicts`.

use eframe::egui::{self, Align2, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::theme::{r_md, r_sm, status};
use rivet_look::{fonts, palette};
use rivet_merge::compare::Relation;

use super::*;
use crate::conflicts::{self, Compare, Conflict, Keep};

/// A window narrower than this shows the two versions one above the other.
const STACK_UNDER: f32 = 720.0;
/// A run of shared lines longer than this shows its first and last few.
const FOLD_OVER: usize = 8;
/// How long the line about what was done stays, in seconds.
const NOTICE_FOR: f64 = 12.0;

/// What a resolution did, in a line, and how to undo it.
pub(super) struct Notice {
    pub(super) text: String,
    pub(super) undo: Option<conflicts::Undo>,
    at: f64,
    /// What the notice says once Undo is pressed.
    undone: &'static str,
}

impl Notice {
    pub(super) fn new(text: String, undo: Option<conflicts::Undo>, at: f64, undone: &'static str) -> Self {
        Notice { text, undo, at, undone }
    }
}

/// Whose a version is, and when it's from.
struct Head {
    who: String,
    when: String,
}

impl Head {
    /// "this computer's version", "Pixel's version".
    fn whose(&self) -> String {
        match self.who.as_str() {
            "This computer" => "this computer's version".into(),
            "Another device" => "the other device's version".into(),
            who => format!("{who}'s version"),
        }
    }
}

fn when(t: std::time::SystemTime) -> String {
    chrono::DateTime::<chrono::Local>::from(t).format("%b %-d, %H:%M").to_string()
}

/// A day as the copy's name has it (2026-12-01), in words.
fn day_words(day: &str) -> String {
    chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").map(|d| d.format("%b %-d").to_string()).unwrap_or_else(|_| day.to_string())
}

/// The one line for a conflict settled with nothing lost.
fn obvious_words(c: &Conflict) -> &'static str {
    match c.relation {
        Some(Relation::Same) => "Both versions were the same, so the copy went to the Trash.",
        Some(Relation::FirstHasAll) => "The note already had everything in the copy, so the copy went to the Trash.",
        Some(Relation::SecondHasAll) => "The copy had everything in the note and more, so it's the note now.",
        _ => "The note was gone, so its copy is the note now.",
    }
}

enum Act {
    Keep(Keep, Option<String>),
    Close,
}

impl NotesApp {
    /// Looks for conflict copies among the vault's notes, after each scan.
    pub(super) fn find_conflicts(&mut self) {
        let Some(root) = self.vault.clone() else { return };
        self.conflicts = conflicts::find(&root, self.notes.iter().map(|n| n.rel.clone()), &self.conflicts);
        // The two versions being compared changed underneath (a sync): compare them again.
        if let Some(open) = &self.comparing
            && !self.conflicts.contains(&open.conflict)
        {
            let copy = open.conflict.copy.clone();
            self.comparing = self.conflicts.iter().find(|c| c.copy == copy && c.obvious().is_none()).and_then(|c| Compare::open(c).ok());
        }
    }

    /// The conflicts for the sync popover, and how many settle with nothing lost.
    pub(super) fn conflict_rows(&self) -> (Vec<burrow_bubble_client::status::Conflict>, usize) {
        let rows = self.conflicts.iter().map(|c| burrow_bubble_client::status::Conflict { name: c.name(), detail: format!("{}'s version from {} was set aside.", c.device, day_words(&c.day)), path: Some(c.copy.clone()) }).collect();
        (rows, self.conflicts.iter().filter(|c| c.obvious().is_some()).count())
    }

    /// Whose each version is and when it's from: the note's (as the server said when it was
    /// taken, else its file's time), then the copy's (by its name).
    fn heads(&self, c: &Conflict) -> (Head, Head) {
        let me = self.cloud.device();
        let name = |device: &str| if !me.is_empty() && device == me { "This computer".to_string() } else { device.to_string() };
        let from = self.vault.as_deref().and_then(crate::cloud::journal).and_then(|j| j.from.get(&c.note_rel).cloned());
        let file_time = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
        let note = match from {
            Some((device, at)) => Head { who: name(&device), when: when(std::time::UNIX_EPOCH + std::time::Duration::from_secs(at.max(0) as u64)) },
            None => Head { who: "Another device".into(), when: file_time(&c.note).map(when).unwrap_or_default() },
        };
        // The copy's file has the time it was set aside on the computer that made it; on any
        // other it has the time it arrived, so its name's day is what's known.
        let made = file_time(&c.copy).filter(|t| chrono::DateTime::<chrono::Local>::from(*t).format("%Y-%m-%d").to_string() == c.day);
        (note, Head { who: name(&c.device), when: made.map(when).unwrap_or_else(|| day_words(&c.day)) })
    }

    /// Resolve pressed on a conflict: one that settles with nothing lost is settled at once;
    /// any other opens with its two versions side by side.
    pub(super) fn start_resolve(&mut self, copy: &Path) {
        let Some(c) = self.conflicts.iter().find(|c| c.copy == copy).cloned() else { return };
        if !self.save_now() {
            return;
        }
        if let Some(keep) = c.obvious() {
            self.settle(&c, keep, Some(obvious_words(&c).to_string()));
            return;
        }
        match Compare::open(&c) {
            Ok(cmp) => {
                self.comparing = Some(cmp);
                self.todo_page = false;
            }
            Err(e) => self.note_msg = Some((e, true)),
        }
    }

    /// Settles every conflict that can be with nothing lost, and says how many are left.
    pub(super) fn resolve_all(&mut self, now: f64) {
        if !self.save_now() {
            return;
        }
        let easy: Vec<Conflict> = self.conflicts.iter().filter(|c| c.obvious().is_some()).cloned().collect();
        let left = self.conflicts.len() - easy.len();
        let mut undo = conflicts::Undo::default();
        let mut done = 0;
        if !crate::settings::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) {
            for c in &easy {
                match conflicts::resolve(c, &c.obvious().expect("one that settles")) {
                    Ok((u, _)) => {
                        undo = undo.and(u);
                        done += 1;
                    }
                    Err(e) => self.note_msg = Some((e, true)),
                }
            }
            self.after_change(None);
        } else {
            done = easy.len();
        }
        if done == 0 {
            return;
        }
        let n = |k: usize, one: &str, many: &str| if k == 1 { format!("1 {one}") } else { format!("{k} {many}") };
        let mut text = format!("Resolved {} where nothing would be lost.", n(done, "conflict", "conflicts"));
        if left > 0 {
            text.push_str(&format!(" {}.", n(left, "needs your choice", "need your choice")));
        }
        self.resolved = Some(Notice { text, undo: Some(undo), at: now, undone: "Put both versions back." });
    }

    /// Carries out a choice and says what happened. `said` None words it from where the kept
    /// copy went (Keep Both).
    fn settle(&mut self, c: &Conflict, keep: Keep, said: Option<String>) {
        let now = self.clock;
        if crate::settings::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) {
            self.comparing = None;
            self.resolved = Some(Notice { text: said.unwrap_or_else(|| "Kept both. The other version is a note of its own now.".into()), undo: None, at: now, undone: "" });
            return;
        }
        match conflicts::resolve(c, &keep) {
            Ok((undo, at)) => {
                self.comparing = None;
                let text = said.unwrap_or_else(|| format!("Kept both. The other version is now the note {}.", at.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()));
                self.after_change(Some(&at));
                self.resolved = Some(Notice { text, undo: Some(undo), at: now, undone: "Put both versions back." });
            }
            Err(e) => self.note_msg = Some((e, true)),
        }
    }

    /// The vault's files changed under the window: read them again, show `open` (or the open
    /// note again, if it's still there), and sync.
    fn after_change(&mut self, open: Option<&Path>) {
        let was = self.doc.take().map(|d| d.path);
        self.rescan();
        if let Some(p) = open.map(Path::to_path_buf).or(was).filter(|p| p.exists()) {
            self.open_note(&p);
        }
        self.cloud.kick();
    }

    /// The banner over a note that has a conflict copy, or is one.
    pub(super) fn conflict_banner(&mut self, ui: &mut egui::Ui) {
        let Some(path) = self.doc.as_ref().map(|d| d.path.clone()) else { return };
        let Some(c) = self.conflicts.iter().find(|c| c.note == path || c.copy == path).cloned() else { return };
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let warn = status(&ctx).warning;
        let text = if c.copy == path { format!("This is {}, kept when the note changed on two devices.", self.heads(&c).1.whose()) } else { "This note was changed on two devices, and both versions were kept.".to_string() };
        let mut go = false;
        ui.add_space(6.0);
        egui::Frame::new().fill(palette::mix(v.extreme_bg_color, warn, 0.12)).stroke(Stroke::new(1.0, palette::mix(v.extreme_bg_color, warn, 0.55))).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_width(ui.available_width());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    go = ui.add(egui::Button::new("Resolve").corner_radius(r_sm())).clicked();
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(egui::Label::new(text).wrap()).announce();
                    });
                });
            });
        });
        ui.add_space(4.0);
        if go {
            self.start_resolve(&c.copy);
        }
    }

    /// The two versions side by side (one above the other in a narrow window), in place of
    /// the note.
    pub(super) fn resolve_view(&mut self, ui: &mut egui::Ui) {
        let Some(cmp) = self.comparing.as_ref() else { return };
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let conflict = cmp.conflict.clone();
        let (left, right) = self.heads(&conflict);
        let mut ticks = cmp.ticks.clone();
        let mut act: Option<Act> = None;
        let stacked = ui.available_width() < STACK_UNDER;
        let kept = |h: &Head| Some(format!("Kept {}. The other is in the Trash.", h.whose()));

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new("Not Now").corner_radius(r_sm())).clicked() {
                    act = Some(Act::Close);
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(format!("Two versions of {}", conflict.name())).font(fonts::ui_font(18.0)).strong()).truncate());
                });
            });
        });
        ui.add(egui::Label::new(RichText::new("Keep one version, keep both, or tick the parts to keep from each.").color(weak)).wrap());
        ui.add_space(10.0);

        // Each version's head: whose it is, when it's from, and the button that keeps it whole.
        let head = |ui: &mut egui::Ui, h: &Head, keep: Keep, act: &mut Option<Act>| {
            egui::Frame::new().fill(palette::mix(v.extreme_bg_color, v.text_color(), 0.05)).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&h.who).strong());
                    ui.label(RichText::new(&h.when).color(weak));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new("Keep This One").corner_radius(r_sm())).role(Role::Button, format!("Keep {}", h.whose())).clicked() {
                            *act = Some(Act::Keep(keep, kept(h)));
                        }
                    });
                });
            });
        };
        let gap = 12.0;
        if stacked {
            head(ui, &left, Keep::Note, &mut act);
            ui.add_space(4.0);
            head(ui, &right, Keep::Copy, &mut act);
        } else {
            ui.spacing_mut().item_spacing.x = gap;
            ui.columns(2, |cols| {
                head(&mut cols[0], &left, Keep::Note, &mut act);
                head(&mut cols[1], &right, Keep::Copy, &mut act);
            });
        }
        ui.add_space(8.0);

        let cmp = self.comparing.as_ref().expect("comparing");
        let (a, b) = (rivet_merge::lines(&cmp.note), rivet_merge::lines(&cmp.copy));
        let text_of = |l: &[&str]| l.concat().trim_end_matches(['\n', '\r']).to_string();
        let font = fonts::ui_font(13.5);
        let footer = if stacked { 76.0 } else { 46.0 };
        egui::ScrollArea::vertical().id_salt("resolve-blocks").max_height((ui.available_height() - footer).max(80.0)).auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            let w = ui.available_width();
            let col = if stacked { w } else { (w - gap) / 2.0 };
            let pad = Vec2::new(10.0, 7.0);
            let mut k = 0;
            for block in &cmp.blocks {
                if block.same {
                    let l = &a[block.first.clone()];
                    let text = if l.len() > FOLD_OVER { format!("{}\n· · ·  {} more lines the same  · · ·\n{}", text_of(&l[..3]), l.len() - 6, text_of(&l[l.len() - 3..])) } else { text_of(l) };
                    let g = ui.painter().layout(text, font.clone(), palette::mix(v.extreme_bg_color, v.text_color(), 0.72), col - pad.x * 2.0);
                    let (r, _) = ui.allocate_exact_size(Vec2::new(w, g.size().y + pad.y * 2.0), Sense::hover());
                    ui.painter().galley(r.min + pad, g.clone(), v.text_color());
                    if !stacked {
                        ui.painter().galley(r.min + pad + Vec2::new(col + gap, 0.0), g, v.text_color());
                    }
                    continue;
                }
                let (ta, tb) = (text_of(&a[block.first.clone()]), text_of(&b[block.second.clone()]));
                let ticked = ticks[k];
                let undecided = ticked == (false, false);
                let accent = v.selection.bg_fill;
                let box_w = 26.0;
                // One side of a differing block: its text, ticked or not, with whose it is when stacked.
                let side = |text: &str, who: &str, on: bool| {
                    let label = stacked.then(|| ui.painter().layout_no_wrap(who.to_string(), fonts::ui_font(11.5), weak));
                    let color = if on || undecided { v.text_color() } else { weak };
                    let body = if text.is_empty() { ui.painter().layout("Not in this version".into(), font.clone(), weak, col - pad.x * 2.0 - box_w) } else { ui.painter().layout(text.to_string(), font.clone(), color, col - pad.x * 2.0 - box_w) };
                    let h = body.size().y + label.as_ref().map_or(0.0, |l| l.size().y + 2.0);
                    (label, body, h)
                };
                let (sa, sb) = (side(&ta, &left.who, ticked.0), side(&tb, &right.who, ticked.1));
                let paint = |ui: &mut egui::Ui, r: Rect, s: (Option<std::sync::Arc<egui::Galley>>, std::sync::Arc<egui::Galley>, f32), on: bool, id: (usize, u8), who: &str| -> bool {
                    let resp = ui.interact(r, ui.scope_id().with(("resolve-part", id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).role(Role::CheckBox, format!("Keep this part from {who}")).toggled(on);
                    let fill = if on {
                        palette::mix(v.extreme_bg_color, accent, 0.26)
                    } else if undecided {
                        palette::mix(v.extreme_bg_color, status(&ctx).warning, 0.12)
                    } else {
                        palette::mix(v.extreme_bg_color, v.text_color(), 0.03)
                    };
                    let line = if on {
                        accent
                    } else if resp.hovered() {
                        palette::mix(v.extreme_bg_color, v.text_color(), 0.4)
                    } else {
                        palette::mix(v.extreme_bg_color, v.text_color(), 0.14)
                    };
                    ui.painter().rect(r, r_sm(), fill, Stroke::new(1.0, line), egui::StrokeKind::Inside);
                    // The tick box.
                    let tick = Rect::from_min_size(r.min + Vec2::new(pad.x, pad.y + 1.0), Vec2::splat(15.0));
                    ui.painter().rect(tick, 4, if on { accent } else { v.extreme_bg_color }, Stroke::new(1.2, if on { accent } else { weak }), egui::StrokeKind::Inside);
                    if on {
                        let p = |x: f32, y: f32| tick.min + Vec2::new(x, y);
                        ui.painter().add(egui::Shape::line(vec![p(3.5, 7.8), p(6.4, 10.6), p(11.6, 4.6)], Stroke::new(1.7, v.selection.stroke.color)));
                    }
                    let mut at = r.min + pad + Vec2::new(box_w, 0.0);
                    if let Some(l) = s.0 {
                        let h = l.size().y;
                        ui.painter().galley(at, l, weak);
                        at.y += h + 2.0;
                    }
                    ui.painter().galley(at, s.1, v.text_color());
                    resp.clicked()
                };
                if stacked {
                    let (ra, _) = ui.allocate_exact_size(Vec2::new(w, sa.2 + pad.y * 2.0), Sense::hover());
                    let (rb, _) = ui.allocate_exact_size(Vec2::new(w, sb.2 + pad.y * 2.0), Sense::hover());
                    ticks[k].0 ^= paint(ui, ra, sa, ticked.0, (k, 0), &left.who);
                    ticks[k].1 ^= paint(ui, rb, sb, ticked.1, (k, 1), &right.who);
                    ui.add_space(4.0);
                } else {
                    let h = sa.2.max(sb.2) + pad.y * 2.0;
                    let (r, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
                    ticks[k].0 ^= paint(ui, Rect::from_min_size(r.min, Vec2::new(col, h)), sa, ticked.0, (k, 0), &left.who);
                    ticks[k].1 ^= paint(ui, Rect::from_min_size(Pos2::new(r.min.x + col + gap, r.min.y), Vec2::new(col, h)), sb, ticked.1, (k, 1), &right.who);
                }
                k += 1;
            }
        });

        // What's left to choose, and the choices that keep more than one version.
        let waiting = ticks.iter().filter(|t| **t == (false, false)).count();
        let chosen = Compare { conflict: conflict.clone(), note: cmp.note.clone(), copy: cmp.copy.clone(), blocks: cmp.blocks.clone(), ticks: ticks.clone() }.chosen();
        ui.add_space(8.0);
        let line = match (ticks.len(), waiting) {
            (1, 1) => "1 part differs. Tick the side to keep, or both.".to_string(),
            (_, 0) => "Every part that differs has a choice.".to_string(),
            (n, w) if n == w => format!("{n} parts differ. Tick the side to keep of each, or both."),
            (n, w) => format!("{w} of {n} parts that differ still need a choice."),
        };
        if stacked {
            ui.add(egui::Label::new(RichText::new(&line).color(weak)).truncate());
        }
        ui.horizontal(|ui| {
            if !stacked {
                ui.label(RichText::new(&line).color(weak));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().button_padding = Vec2::new(14.0, 6.0);
                let parts = egui::Button::new(RichText::new("Keep Chosen Parts").color(if chosen.is_some() { v.selection.stroke.color } else { weak })).corner_radius(r_sm());
                let parts = if chosen.is_some() { parts.fill(v.selection.bg_fill) } else { parts };
                if ui.add_enabled(chosen.is_some(), parts).on_disabled_hover_text("Tick a side of every part that differs first.").clicked()
                    && let Some(text) = chosen.clone()
                {
                    act = Some(Act::Keep(Keep::Parts(text), Some("Kept the parts you chose. Both earlier versions are in the Trash.".into())));
                }
                if ui.add(egui::Button::new("Keep Both").corner_radius(r_sm())).on_hover_text(format!("Keeps {} as a note of its own.", right.whose())).clicked() {
                    act = Some(Act::Keep(Keep::Both, None));
                }
            });
        });
        if let Some(open) = self.comparing.as_mut() {
            open.ticks = ticks;
        }
        match act {
            Some(Act::Close) => self.comparing = None,
            Some(Act::Keep(keep, said)) => self.settle(&conflict, keep, said),
            None => {}
        }
    }

    /// The line about the last resolution, over the bottom of the window, with Undo.
    pub(super) fn resolved_notice(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        self.clock = now;
        let Some(n) = &self.resolved else { return };
        if now - n.at > NOTICE_FOR && self.shot.is_none() {
            self.resolved = None;
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
        let (mut undo, mut hide) = (false, false);
        egui::Area::new(egui::Id::unique("notes-resolved")).order(rivet_look::windows::OVER_CONTENT).anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -44.0)).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.label(&n.text).announce();
                    if (n.undo.is_some() || self.shot.is_some()) && ui.add(egui::Button::new("Undo").corner_radius(r_sm())).clicked() {
                        undo = true;
                    }
                    hide = ui.add(egui::Button::new("×").frame(false)).role(Role::Button, "Hide message").clicked();
                });
            });
        });
        if undo && let Some((u, said)) = self.resolved.take().and_then(|n| Some((n.undo?, n.undone))) {
            match u.undo() {
                Ok(()) => {
                    self.after_change(None);
                    self.resolved = Some(Notice { text: said.into(), undo: None, at: now, undone: "" });
                }
                Err(e) => self.note_msg = Some((e, true)),
            }
        } else if hide {
            self.resolved = None;
        }
    }

    /// For screenshots: RIVET_NOTES_RESOLVE=compare opens the first conflict that needs a
    /// choice with one part ticked, =obvious settles the first that doesn't, and =all presses
    /// Resolve All. Nothing is written in a screenshot run; the line about it shows.
    pub(super) fn resolve_hook(&mut self) {
        match std::env::var("RIVET_NOTES_RESOLVE").unwrap_or_default().as_str() {
            "compare" => {
                if let Some(c) = self.conflicts.iter().find(|c| c.obvious().is_none()).cloned() {
                    self.start_resolve(&c.copy);
                    if let Some(first) = self.comparing.as_mut().and_then(|c| c.ticks.first_mut()) {
                        *first = (false, true);
                    }
                }
            }
            "obvious" => {
                if let Some(c) = self.conflicts.iter().find(|c| c.obvious().is_some()).cloned() {
                    self.start_resolve(&c.copy);
                }
            }
            "all" => self.resolve_all(0.0),
            _ => {}
        }
    }
}
