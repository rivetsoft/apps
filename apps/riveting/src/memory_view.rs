//! The memory editor the window shows: a Rivet's own on its Memory page in Preferences and in
//! the Memory view of its chat, and a room's in the Memory view of that room. Both edit the plain files in [`crate::memory`] directly,
//! and pick up an edit made outside the window within a second.

use std::path::PathBuf;
use std::time::{Instant, SystemTime};

use eframe::egui::{self, RichText, Sense, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::{theme, windows};

use crate::gui::{App, View};
use crate::memory::{FILE_MAX, Kept, Memories, Memory, SHARED_TITLE, Whose, title};

/// How many of a Rivet's memories its details list.
const SIDE_ROWS: usize = 4;

/// The lines a Rivet's details list, pinned ones before the newest, and how many more there are.
fn side_rows(memory: &Memory) -> (Vec<usize>, usize) {
    let order = memory.order();
    let more = order.len().saturating_sub(SIDE_ROWS);
    (order.into_iter().take(SIDE_ROWS).collect(), more)
}

/// One memory as the window shows it: the file as last read, what is typed in each line's
/// field and the add field, and the last error.
#[derive(Default)]
pub struct Shown {
    memory: Memory,
    stamp: Option<SystemTime>,
    checked: Option<Instant>,
    loaded: bool,
    drafts: Vec<String>,
    add: String,
    error: String,
    editing: bool,
}

/// "1.2 KB of 4 KB".
fn size(bytes: usize) -> String {
    format!("{:.1} KB of {} KB", bytes as f32 / 1024.0, FILE_MAX / 1024)
}

impl App {
    /// The sample memories screenshot runs show, in a folder of their own.
    pub(crate) fn sample_memories() -> Memories {
        let mems = Memories::at(std::env::temp_dir().join(format!("riveting-sample-{}", std::process::id())).join("memory"));
        let item = |text: &str, pinned: bool| crate::memory::Item { text: text.into(), pinned };
        let nova = Memory { items: vec![item("Rivet doesn't eat shellfish.", true), item("Lilia holds a table for 8 with a $50 deposit.", false), item("Rivet likes places a short walk from the G train.", false), item("Sam's dinner is Saturday at 7, for 8 people.", false)], ..Default::default() };
        let room = Memory { items: vec![item("Sam turns 30 on Saturday.", true), item("No gifts, no fuss.", false), item("The guest list is on the RSVP page Milo made.", false), item("Kai books, Ada writes, Nova keeps the plan.", false)], ..Default::default() };
        let shared = Memory { items: vec![item("Rivet's GitHub handle is rivet-dev.", true), item("Rivet works from Brooklyn, on New York time.", false), item("Rivet writes in American English.", false)], readers: Some(vec!["nova".into(), "ada".into(), "milo".into()]), ..Default::default() };
        let _ = mems.write(&Whose::Shared, crate::memory::SHARED_TITLE, &shared);
        let _ = mems.write(&Whose::Rivet("nova".into()), "Nova's memory", &nova);
        let room_whose = Whose::Room("sams-birthday".into());
        let _ = mems.write(&room_whose, &title(&room_whose, "Sam's birthday"), &room);
        mems
    }

    /// Re-reads the file when it changed on disk, at most once a second, and never while one of
    /// its fields is being typed in.
    fn refresh(&mut self, whose: &Whose) {
        let mems = self.memories.clone();
        let s = self.shown.entry(whose.clone()).or_default();
        if s.editing || s.checked.is_some_and(|t| t.elapsed().as_secs_f32() < 1.0) {
            return;
        }
        s.checked = Some(Instant::now());
        let stamp = mems.stamp(whose);
        if s.loaded && stamp == s.stamp {
            return;
        }
        s.memory = mems.read(whose);
        s.drafts = s.memory.items.iter().map(|i| i.text.clone()).collect();
        s.stamp = stamp;
        s.loaded = true;
    }

    fn put(&mut self, whose: &Whose, name: &str, memory: Memory) {
        let mems = self.memories.clone();
        let s = self.shown.entry(whose.clone()).or_default();
        match mems.write(whose, &title(whose, name), &memory) {
            Ok(()) => s.error.clear(),
            Err(e) => s.error = e,
        }
        s.drafts = memory.items.iter().map(|i| i.text.clone()).collect();
        s.memory = memory;
        s.stamp = mems.stamp(whose);
    }

    /// Opens the memory folder as a vault in Rivet Notes, on this file.
    fn open_in_notes(&mut self, whose: &Whose, name: &str) {
        let Some(program) = self.notes_app.clone() else { return };
        if self.checking {
            return;
        }
        if !self.memories.path(whose).exists() {
            let memory = self.shown.get(whose).map(|s| s.memory.clone()).unwrap_or_default();
            self.put(whose, name, memory);
        }
        let args = [self.memories.dir.to_string_lossy().to_string(), "--note".into(), Memories::relative(whose).to_string_lossy().to_string()];
        if rivet_xdg::launch::spawn(&program, &args).is_err() {
            self.note = Some("Rivet Notes didn't open. Open the memory folder in it yourself.".into());
        }
    }

    /// The editor: its size, each line with Pin and Forget, a field to add one, and Open in
    /// Rivet Notes when Notes is installed. `name` is the Rivet's or the room's, for the file's
    /// title and the empty state.
    pub(crate) fn memory_editor(&mut self, ui: &mut egui::Ui, whose: &Whose, name: &str) {
        self.refresh(whose);
        let weak = ui.visuals().weak_text_color();
        let danger = theme::status(ui.ctx()).danger;
        let title_text = title(whose, name);
        let (memory, used) = {
            let s = &self.shown[whose];
            (s.memory.clone(), s.memory.text(&title_text).len())
        };
        let mut open_notes = false;
        ui.horizontal(|ui| {
            ui.label(RichText::new(size(used)).size(12.5).color(weak));
            if self.notes_app.is_some() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    open_notes = ui.button("Open in Rivet Notes").clicked();
                });
            }
        });
        ui.add_space(6.0);
        let salt = match whose {
            Whose::Rivet(id) => format!("memory-{id}"),
            Whose::Room(id) => format!("memory-room-{id}"),
            Whose::Shared => "memory-shared".into(),
        };
        let mut change: Option<Memory> = None;
        let mut editing = false;
        if memory.items.is_empty() {
            let who = match whose {
                Whose::Room(_) => "a Rivet in it",
                Whose::Shared => "a Rivet that reads it",
                Whose::Rivet(_) => name,
            };
            ui.add(egui::Label::new(RichText::new(format!("Nothing remembered yet. Add a line here, or {who} adds one while it works.")).color(weak)).wrap());
        }
        let order = memory.order();
        let field_w = (ui.available_width() - 150.0).max(160.0);
        let at = self.memory_at.take_if(|(w, _)| w == whose).map(|(_, i)| i);
        for (n, &i) in order.iter().enumerate() {
            let item = &memory.items[i];
            if n == 0 || item.pinned != memory.items[order[n - 1]].pinned {
                ui.add_space(if n == 0 { 0.0 } else { 6.0 });
                ui.label(RichText::new(if item.pinned { "Pinned" } else { "Newest first" }).size(12.0).strong().color(weak));
            }
            ui.horizontal(|ui| {
                let s = self.shown.get_mut(whose).expect("refreshed above");
                let Some(draft) = s.drafts.get_mut(i) else { return };
                let resp = ui.add(egui::TextEdit::singleline(draft).id_salt((&salt, i)).desired_width(field_w).font(ui_font(13.5))).accessible_name("Memory line");
                editing |= resp.has_focus();
                if at == Some(i) {
                    resp.request_focus();
                    resp.scroll_to_me(Some(egui::Align::Center));
                }
                if resp.lost_focus() && draft.trim() != item.text {
                    let mut m = memory.clone();
                    let text = draft.split_whitespace().collect::<Vec<_>>().join(" ");
                    if text.is_empty() {
                        m.items.remove(i);
                    } else {
                        m.items[i].text = text;
                    }
                    change = Some(m);
                }
                let pin = if item.pinned { "Unpin" } else { "Pin" };
                let tip = if item.pinned { "Stop putting this line first" } else { "Show this line first, and keep Rivets from forgetting it" };
                if ui.small_button(pin).on_hover_text(tip).clicked() {
                    let mut m = memory.clone();
                    m.items[i].pinned = !item.pinned;
                    change = Some(m);
                }
                if ui.small_button("Forget").on_hover_text("Take this line out of the memory").clicked() {
                    let mut m = memory.clone();
                    m.items.remove(i);
                    change = Some(m);
                }
            });
        }
        ui.add_space(8.0);
        let mut add = false;
        ui.horizontal(|ui| {
            let s = self.shown.get_mut(whose).expect("refreshed above");
            let resp = ui.add(egui::TextEdit::singleline(&mut s.add).id_salt((&salt, "add")).hint_text("Something to remember").desired_width(field_w).font(ui_font(13.5)).background_color(ui.visuals().widgets.inactive.weak_bg_fill)).accessible_name("New memory line");
            editing |= resp.has_focus();
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                add = true;
            }
            add |= ui.add_enabled(!s.add.trim().is_empty(), egui::Button::new("Add")).clicked();
        });
        let s = self.shown.get_mut(whose).expect("refreshed above");
        s.editing = editing;
        if add {
            let text = s.add.split_whitespace().collect::<Vec<_>>().join(" ");
            let mut m = memory.clone();
            match m.keep(&text, &title_text) {
                Kept::Full => s.error = "This memory is full. Forget a line, then add this one.".into(),
                Kept::Already => s.add.clear(),
                Kept::Added => {
                    s.add.clear();
                    change = Some(m);
                }
            }
        }
        let error = s.error.clone();
        if !error.is_empty() {
            ui.label(RichText::new(error).color(danger));
        }
        if let Some(m) = change {
            self.put(whose, name, m);
        }
        if open_notes {
            self.open_in_notes(whose, name);
        }
    }

    /// A Rivet's memories in its details: the first few lines, pinned ones before the newest, each
    /// a row that opens the Memory view on that line, how many more there are, and See All
    /// Memories.
    pub(crate) fn memories_section(&mut self, ui: &mut egui::Ui, rivet: &str, name: &str) {
        let whose = Whose::Rivet(rivet.to_string());
        self.refresh(&whose);
        let memory = self.shown[&whose].memory.clone();
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let (rows, more) = side_rows(&memory);
        let mut open = None;
        let mut all = false;
        if rows.is_empty() {
            ui.add(egui::Label::new(RichText::new(format!("Nothing remembered yet. {name} adds a line while it works.")).size(12.5).color(weak)).wrap());
        }
        for (k, &i) in rows.iter().enumerate() {
            if k > 0 {
                ui.separator();
            }
            let item = &memory.items[i];
            let top = ui.cursor().min;
            let width = ui.available_width();
            let slot = ui.painter().add(egui::Shape::Noop);
            let text = ui
                .allocate_ui_with_layout(Vec2::new(width, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    if item.pinned {
                        ui.add(egui::Label::new(RichText::new("Pinned").size(11.0).strong().color(weak)).selectable(false));
                    }
                    // Two lines of it at most; the rest is in the Memory view.
                    let mut job = egui::text::LayoutJob::simple(item.text.clone(), egui::FontId::proportional(13.0), v.text_color(), width);
                    job.wrap.max_rows = 2;
                    ui.add(egui::Label::new(job).wrap().selectable(false));
                })
                .response
                .rect;
            let rect = egui::Rect::from_min_max(top, egui::pos2(top.x + width, text.bottom()));
            let resp = ui.interact(rect, ui.scope_id().with(("memory-side", i)), Sense::click()).on_hover_text(format!("Open this line in {name}'s memory")).role(Role::Button, item.text.clone());
            if resp.hovered() {
                ui.painter().set(slot, egui::Shape::rect_filled(rect.expand2(Vec2::new(4.0, 2.0)), theme::r_sm(), v.widgets.hovered.weak_bg_fill));
            }
            if resp.clicked() {
                open = Some(i);
            }
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if more > 0 {
                ui.label(RichText::new(format!("{more} more")).size(12.0).color(weak));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                all = ui.link(RichText::new("See All Memories").size(12.5)).on_hover_text(format!("{name}'s whole memory, and the one your Rivets share")).clicked();
            });
        });
        if all || open.is_some() {
            self.show_memory(open.map(|i| (whose, i)));
        }
    }

    /// How many lines a Rivet remembers, for its details.
    pub(crate) fn memory_count(&mut self, rivet: &str) -> usize {
        let whose = Whose::Rivet(rivet.to_string());
        self.refresh(&whose);
        self.shown[&whose].memory.items.len()
    }

    /// The Memory view, on the open conversation's own memory, or the shared one when no chat is
    /// open. `at` is a line to bring into view and put the keyboard in.
    pub(crate) fn show_memory(&mut self, at: Option<(Whose, usize)>) {
        self.memory_shared = false;
        self.memory_at = at;
        self.view = View::Memory;
    }

    /// The Memory view: the open chat's Rivet's own memory, or the open room's, which every Rivet
    /// in the room reads, and beside it the shared memory. With no chat open it's the shared one
    /// alone.
    pub(crate) fn conv_memory(&mut self, ui: &mut egui::Ui, conv: Option<&crate::desk::Conv>) {
        let desk = &self.settings.desk;
        let own = match conv {
            Some(crate::desk::Conv::Room(id)) => {
                let name = desk.room(id).map(|r| r.name.clone()).unwrap_or_default();
                Some((Whose::Room(id.clone()), name, "Room".to_string(), "Room memory".to_string(), "Every Rivet in the room reads this before it answers there, pinned and newest lines first.".to_string()))
            }
            Some(crate::desk::Conv::Chat(id) | crate::desk::Conv::Side(id)) => {
                let name = desk.rivet(id).map(|r| r.name.clone()).unwrap_or_default();
                Some((Whose::Rivet(id.clone()), name.clone(), name.clone(), format!("{name}'s memory"), format!("{name} reads this before every answer, pinned and newest lines first.")))
            }
            None => None,
        };
        let shared = (Whose::Shared, String::new(), SHARED_TITLE.to_string(), "The Rivets you choose read this before every answer, for what all of them should know.".to_string());
        let tab = own.as_ref().map(|o| o.2.clone());
        let (whose, name, heading, hint) = match own {
            Some((whose, name, _, heading, hint)) if !self.memory_shared => (whose, name, heading, hint),
            _ => shared,
        };
        egui::ScrollArea::vertical().id_salt(("memory", conv.map(|c| c.key()))).auto_shrink([false, false]).show(ui, |ui| {
            // At most 760 wide, and never wider than what shows, so the buttons stay clear of the details.
            ui.set_max_width(ui.available_width().min(760.0));
            if let Some(tab) = tab {
                ui.horizontal(|ui| {
                    if ui.selectable_label(!self.memory_shared, tab).on_hover_text("This conversation's own memory").clicked() {
                        self.memory_shared = false;
                    }
                    if ui.selectable_label(self.memory_shared, "Shared").on_hover_text("The memory your Rivets share").clicked() {
                        self.memory_shared = true;
                    }
                });
            }
            ui.add_space(8.0);
            ui.label(RichText::new(heading).font(ui_font(18.0)).color(ui.visuals().strong_text_color()));
            ui.add(egui::Label::new(RichText::new(hint).size(13.0).color(ui.visuals().weak_text_color())).wrap());
            ui.add_space(14.0);
            ui.spacing_mut().item_spacing.y = 6.0;
            if whose == Whose::Shared {
                self.shared_readers(ui);
                ui.add_space(10.0);
            }
            self.memory_editor(ui, &whose, &name);
        });
    }

    /// Whether one Rivet reads the shared memory, for its Memory page.
    pub(crate) fn reads_shared(&mut self, ui: &mut egui::Ui, rivet: &str) {
        self.refresh(&Whose::Shared);
        let memory = self.shown[&Whose::Shared].memory.clone();
        let mut on = memory.read_by(rivet);
        if ui.checkbox(&mut on, "Reads the shared memory").on_hover_text("What your Rivets share, in the Memory view's Shared tab").changed() {
            let others: Vec<String> = self.settings.desk.visible().map(|r| r.id.clone()).collect();
            let mut m = memory;
            m.set_reader(rivet, on, &others);
            self.put(&Whose::Shared, "", m);
        }
    }

    /// Who reads the shared memory: every Rivet, or the ones chosen.
    fn shared_readers(&mut self, ui: &mut egui::Ui) {
        self.refresh(&Whose::Shared);
        let memory = self.shown[&Whose::Shared].memory.clone();
        ui.label(RichText::new("Who reads it").size(12.0).strong().color(ui.visuals().weak_text_color()));
        let mut chosen = memory.readers.is_some();
        let mut change: Option<Memory> = None;
        if ui.radio_value(&mut chosen, false, "Every Rivet, and new ones").changed() | ui.radio_value(&mut chosen, true, "Chosen Rivets").changed() {
            let mut m = memory.clone();
            m.readers = chosen.then(|| self.settings.desk.visible().map(|r| r.id.clone()).collect());
            change = Some(m);
        }
        if memory.readers.is_some() {
            let rivets: Vec<(String, String, [u8; 3])> = self.settings.desk.visible().map(|r| (r.id.clone(), r.name.clone(), r.face.color)).collect();
            for (id, name, color) in rivets {
                ui.horizontal(|ui| {
                    ui.add_space(22.0);
                    let mut on = memory.read_by(&id);
                    if ui.checkbox(&mut on, "").changed() {
                        let mut m = change.clone().unwrap_or_else(|| memory.clone());
                        m.set_reader(&id, on, &[]);
                        change = Some(m);
                    }
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
                    self.faces.small(ui, r, color);
                    ui.label(name);
                });
            }
        }
        if let Some(m) = change {
            self.put(&Whose::Shared, "", m);
        }
    }

    /// Delete a Rivet's memory, after this confirmation.
    pub(crate) fn delete_memory_window(&mut self, ctx: &egui::Context) {
        let Some((id, mut win)) = self.delete_memory.take() else { return };
        let Some(name) = self.settings.desk.rivets.iter().find(|r| r.id == id).map(|r| r.name.clone()) else { return };
        let chrome = windows::Chrome { title: format!("Delete {name}'s memory?"), icon: None, close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let mut go = false;
        let mut keep = false;
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(380.0, 150.0), |ui| {
            ui.add(egui::Label::new(format!("Every line {name} remembers goes, pinned ones too. This can't be undone.")).wrap());
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                go = rivet_look::widgets::danger_button(ui, "Delete Memory").clicked();
                keep = ui.button("Keep It").clicked();
            });
        });
        if go {
            if self.checking {
                return;
            }
            let whose = Whose::Rivet(id);
            match self.memories.delete(&whose) {
                Ok(()) => {
                    self.shown.remove(&whose);
                }
                Err(e) => self.note = Some(e),
            }
            return;
        }
        if shown.open && !keep {
            self.delete_memory = Some((id, win));
        }
    }
}

/// Rivet Notes, when it is installed.
pub fn notes_app() -> Option<PathBuf> {
    rivet_xdg::launch::rivet_program("rivet-notes")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::Item;

    #[test]
    fn a_rivets_details_list_the_pinned_lines_then_the_newest_and_count_the_rest() {
        let line = |text: &str, pinned: bool| Item { text: text.into(), pinned };
        let mut memory = Memory { items: vec![line("first", false), line("kept", true), line("second", false)], ..Default::default() };
        let texts = |m: &Memory| side_rows(m).0.iter().map(|&i| m.items[i].text.clone()).collect::<Vec<_>>();
        assert_eq!((texts(&memory), side_rows(&memory).1), (vec!["kept".to_string(), "second".into(), "first".into()], 0));
        memory.items.extend([line("third", false), line("fourth", false), line("fifth", false)]);
        assert_eq!((texts(&memory), side_rows(&memory).1), (vec!["kept".to_string(), "fifth".into(), "fourth".into(), "third".into()], 2));
        assert_eq!(side_rows(&Memory::default()), (vec![], 0));
    }
}
