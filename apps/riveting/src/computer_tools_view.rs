//! A Rivet's computer among its integrations, in its details: the computer's tools grouped by
//! app, a switch for each, and one for all of an app's tools. A tool switched off is blocked
//! ([`rivet_computer::Settings::blocked`]): the Rivet doesn't get it. The list is the one the
//! computer's tool server saved the last time it listed its tools, so nothing here wakes it.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use eframe::egui::{self, RichText, Vec2};
use rivet_computer::mcp::Listed;
use rivet_look::widgets::switch;

use crate::desk::Rivet;
use crate::gui::{App, disclosure};

/// How often the saved list is read again while the entry is open.
const REREAD: Duration = Duration::from_secs(2);

/// What the entry keeps between frames.
#[derive(Clone, Default)]
pub struct ToolsUi {
    /// The computer's entry is unfolded.
    pub(crate) open: bool,
    /// The groups unfolded, by app.
    pub(crate) apps: BTreeSet<String>,
    /// The saved list and when it was read; None inside when the computer never listed its tools.
    list: Option<(Instant, Option<Vec<Listed>>)>,
    /// The list is a sample for a screenshot, never read from disk.
    fixed: bool,
}

impl ToolsUi {
    /// For screenshots: the entry unfolded, with `apps` unfolded, and `list` as the computer's
    /// saved list (None: it never listed its tools).
    pub(crate) fn sample(&mut self, list: Option<Vec<Listed>>, apps: &[&str]) {
        *self = ToolsUi { open: true, apps: apps.iter().map(|a| a.to_string()).collect(), list: Some((Instant::now(), list)), fixed: true };
    }

    /// The list as a server gave it for a Rivet's computer there, in place of the saved one.
    pub(crate) fn given(&mut self, list: Option<Vec<Listed>>) {
        self.list = Some((Instant::now(), list));
    }
}

/// A saved list like the one a computer with the Rivet apps writes, for screenshots.
pub(crate) fn sample_list() -> Vec<Listed> {
    let t = |app: &str, name: &str, about: &str| Listed { app: app.into(), name: name.into(), about: about.into() };
    vec![
        t("", "run", "Run a bash command in your computer, in your home folder, and get what it printed and its exit status."),
        t("", "read_file", "Read a text file in your computer."),
        t("", "write_file", "Write a text file in your computer, making its folders."),
        t("", "screenshot", "Draw a Rivetsoft app's window to a picture, as it looks with nothing else on the screen."),
        t("Screen", "screen", "A picture of your screen, 1280×800: the desktop in your computer with the windows open on it."),
        t("Screen", "list_windows", "The windows on your screen: each one's number, title and app, which one is focused, and where it is in the screen picture."),
        t("Screen", "focus_window", "Focus a window by its number from list_windows, which brings it into view."),
        t("Screen", "open_app", "Open a Rivetsoft app in a window on your screen and say where the window is."),
        t("Screen", "click", "Click at a place on your screen."),
        t("Screen", "type", "Type text into the focused window, as if on a keyboard."),
        t("Screen", "key", "Press keys in the focused window: combinations split by spaces, like ctrl+s, alt+Left, shift+Tab, Return or Escape."),
        t("Screen", "scroll", "Turn the mouse wheel at a place on your screen."),
        t("Screen", "drag", "Hold the left button down at one place on your screen, move to another, and let go."),
        t("Screen", "run_in_terminal", "Run a bash command in a new Rivet Terminal window on your screen, where a person watching sees it, and get what it printed and its exit status."),
        t("Web browser", "browser_open", "Open a web page in your browser and get its text: its title and address, then what it says, with a number after each link and on each button and field."),
        t("Web browser", "browser_read", "Read the page in the current tab as text again, or the next part of a long page."),
        t("Web browser", "browser_click", "Follow a link or press a button by its number on the page, and get the page it leads to."),
        t("Web browser", "browser_fill", "Put text in a field by its number on the page, replacing what it holds."),
        t("Web browser", "browser_back", "Go back to the page before this one in the current tab."),
        t("Web browser", "browser_tabs", "The tabs open in your browser: each one's number, title and address, and which is the current one."),
        t("Web browser", "browser_switch_tab", "Make another tab the current one, by its number from browser_tabs, and get its page."),
        t("Web browser", "browser_close_tab", "Close a tab by its number from browser_tabs, which frees its memory."),
        t("Web browser", "browser_picture", "A picture of the page in the current tab, as the browser draws it."),
        t("Web browser", "browser_download", "Save what's at an address as a file in your home folder, signed in as your browser is."),
        t("Rivet Notes", "notes_list_vaults", "The vaults Rivet Notes knows, latest first, with each one's folder and how many notes it has."),
        t("Rivet Notes", "notes_search", "Find notes in a vault by words in their title, path or text, by tag, or both."),
        t("Rivet Notes", "notes_open_note", "A note's Markdown as written, frontmatter included, with its title, tags and todos (each with its line number)."),
        t("Rivet Notes", "notes_write_note", "Make a note, or replace a note's whole text, with this Markdown."),
        t("Rivet Notes", "notes_tick_todo", "Mark one todo in a note as done, or as not done."),
        t("Rivet Files", "files_list", "What is in a folder, folders first: each entry's name, kind (folder, file or link), size in bytes, when it last changed and its file type."),
        t("Rivet Files", "files_move", "Move a file or folder into another folder, or to a new path, which renames it."),
        t("Rivet Files", "files_copy", "Copy a file, or a folder with everything in it, into another folder or to a new path."),
        t("Rivet Files", "files_trash", "Move a file or folder to the trash, where the person can restore it from Rivet Files or another file manager."),
        t("Rivet Files", "files_open_with", "Without app: the apps that can open a file, the default one first, with their ids."),
        t("Rivet Edit", "edit_open_file", "A text file's text as it is on disk, every space kept, so a part of it can be given to apply_edit."),
        t("Rivet Edit", "edit_apply_edit", "Replace exact text in a file and save it."),
        t("Rivet Edit", "edit_save", "Write a file whole with this text, making its folders."),
        t("Rivet Calendar", "calendar_list_events", "The events from a day on, earliest first, a repeating event once for each time it happens, and the calendars there are."),
        t("Rivet Calendar", "calendar_add_event", "Make an event."),
        t("Rivet Calendar", "calendar_change_event", "Change what's given of an event, by its uid from list_events; the rest stays."),
        t("Rivet Bookmarks", "bookmarks_list_groups", "The groups of bookmarks, in the order they're shown, with how many links each has."),
        t("Rivet Bookmarks", "bookmarks_list_group", "The links in one group, in order: each one's name, address, note, tags and whether it's a favorite."),
        t("Rivet Bookmarks", "bookmarks_add_link", "Keep a link at the end of a group, making the group when there's none by that name."),
    ]
}

/// The name of the group of the computer's own tools, which belong to no app.
pub(crate) const OWN: &str = "Shell and files";

/// A tool's name in words, without its app's part: `notes_write_note` is "Write note". The
/// screen's tools have no app part: `list_windows` is "List windows".
pub(crate) fn label(t: &Listed) -> String {
    let own = t.name.split_once('_').filter(|_| !t.app.is_empty() && t.app != rivet_computer::mcp::SCREEN_APP).map_or(t.name.as_str(), |(_, rest)| rest);
    let words = own.replace(['_', '-'], " ");
    let mut c = words.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// The tools by group, in the order they were listed: the computer's own first.
pub(crate) fn groups(list: &[Listed]) -> Vec<(&str, Vec<&Listed>)> {
    let mut out: Vec<(&str, Vec<&Listed>)> = Vec::new();
    for t in list {
        let name = if t.app.is_empty() { OWN } else { t.app.as_str() };
        match out.iter_mut().find(|(g, _)| *g == name) {
            Some((_, tools)) => tools.push(t),
            None => out.push((name, vec![t])),
        }
    }
    out
}

/// `blocked` after a switch is turned: one `tool` of a group, or the whole `group`. A group with
/// every tool off is kept as its one entry ([`rivet_computer::Settings::whole`]), so a tool it
/// gets later starts off too. Names the list doesn't have stay as they are.
pub(crate) fn switched(blocked: &[String], group: &[&Listed], tool: Option<&Listed>, on: bool) -> Vec<String> {
    let Some(first) = group.first() else { return blocked.to_vec() };
    let mark = rivet_computer::Settings::whole(&first.name);
    let was = rivet_computer::Settings { blocked: blocked.to_vec(), ..Default::default() };
    let off: Vec<&Listed> = group.iter().copied().filter(|t| if tool.is_some_and(|one| one.name != t.name) { was.blocks(&t.name) } else { !on }).collect();
    let mut out: Vec<String> = blocked.iter().filter(|b| **b != mark && !group.iter().any(|t| &t.name == *b)).cloned().collect();
    if off.len() == group.len() {
        out.push(mark);
    } else {
        out.extend(off.iter().map(|t| t.name.clone()));
    }
    out
}

impl App {
    /// The computer's entry under a Rivet's integrations, when its computer is on. Returns the
    /// new list of blocked tools when the person turned a switch.
    pub(crate) fn computer_tools_entry(&mut self, ui: &mut egui::Ui, r: &Rivet, tu: &mut ToolsUi, title: &str) -> Option<Vec<String>> {
        if !r.computer.on {
            return None;
        }
        if !tu.fixed && tu.list.as_ref().is_none_or(|(at, _)| at.elapsed() > REREAD) {
            let path = rivet_team::store::computer_tools(&self.data(), &r.id);
            tu.list = Some((Instant::now(), rivet_computer::mcp::load_list(&path)));
        }
        if tu.open && !tu.fixed {
            ui.ctx().request_repaint_after(REREAD);
        }
        let list = tu.list.as_ref().and_then(|(_, l)| l.clone());
        let weak = ui.visuals().weak_text_color();
        let strong = ui.visuals().strong_text_color();
        let small = |ui: &mut egui::Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).small().color(weak)).wrap());
        };
        let summary = match &list {
            None => "Not listed yet".to_string(),
            Some(l) => match l.iter().filter(|t| r.computer.blocks(&t.name)).count() {
                0 => format!("All {} tools on", l.len()),
                n => format!("{n} of {} tools off", l.len()),
            },
        };
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if disclosure(ui, tu.open, RichText::new(title), strong).clicked() {
                tu.open = !tu.open;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(summary).small().color(weak));
            });
        });
        if !tu.open {
            return None;
        }
        let Some(list) = list else {
            small(ui, &format!("{0}'s computer hasn't listed its tools yet. They show here after {0} answers a message.", r.name));
            return None;
        };
        small(ui, &format!("{} doesn't get a tool that's off.", r.name));
        let mut changed = None;
        for (app, tools) in groups(&list) {
            let off = tools.iter().filter(|t| r.computer.blocks(&t.name)).count();
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let unfolded = tu.apps.contains(app);
                if disclosure(ui, unfolded, RichText::new(app), strong).clicked() {
                    if unfolded {
                        tu.apps.remove(app);
                    } else {
                        tu.apps.insert(app.to_string());
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut on = off == 0;
                    if switch(ui, &mut on, true, &format!("All of {app}")).on_hover_text(format!("Turn all of {app} on or off")).changed() {
                        changed = Some(switched(&r.computer.blocked, &tools, None, on));
                    }
                    if off > 0 && off < tools.len() {
                        ui.label(RichText::new(format!("{off} off")).small().color(weak));
                    }
                });
            });
            if !tu.apps.contains(app) {
                continue;
            }
            for t in &tools {
                let name = label(t);
                ui.horizontal(|ui| {
                    ui.add_space(18.0);
                    let w = (ui.available_width() - 44.0).max(60.0);
                    ui.allocate_ui_with_layout(Vec2::new(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_width(w);
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.add(egui::Label::new(&name).wrap());
                        if !t.about.is_empty() {
                            small(ui, &t.about);
                        }
                    });
                    let mut on = !r.computer.blocks(&t.name);
                    if switch(ui, &mut on, true, &name).changed() {
                        changed = Some(switched(&r.computer.blocked, &tools, Some(*t), on));
                    }
                });
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tools_are_grouped_by_app_and_switched_by_name() {
        let list = sample_list();
        let g = groups(&list);
        assert_eq!(g.iter().map(|(a, t)| (*a, t.len())).collect::<Vec<_>>(), [(OWN, 4), ("Screen", 10), ("Web browser", 10), ("Rivet Notes", 5), ("Rivet Files", 5), ("Rivet Edit", 3), ("Rivet Calendar", 3), ("Rivet Bookmarks", 3)]);
        assert_eq!((label(&list[0]), label(&list[27]), label(&list[37])), ("Run".to_string(), "Write note".to_string(), "List events".to_string()));
        assert_eq!((label(&list[14]), label(&list[20])), ("Open".to_string(), "Switch tab".to_string()), "a browser tool's name is said without the browser in front");
        assert!(list.iter().filter(|t| t.app == rivet_computer::mcp::BROWSER_APP).map(|t| t.name.as_str()).eq(rivet_computer::mcp::BROWSER_TOOLS), "the sample has every browser tool");
        assert_eq!((label(&list[5]), label(&list[13])), ("List windows".to_string(), "Run in terminal".to_string()), "a screen tool's name is whole");
        assert!(list.iter().filter(|t| t.app == rivet_computer::mcp::SCREEN_APP).map(|t| t.name.as_str()).eq(rivet_computer::mcp::SCREEN_TOOLS), "the sample has every screen tool");
        let kept = vec!["gone_tool".to_string(), "notes_search".to_string()];
        let notes = &g[3].1;
        let browser = switched(&[], &g[2].1, None, false);
        assert_eq!(browser, [rivet_computer::BROWSER_GROUP], "all of the web browser off is one entry");
        let all_off = rivet_computer::Settings { blocked: browser.clone(), ..Default::default() };
        assert!(all_off.blocks("browser_open") && all_off.blocks("browser_a_tool_it_gets_later") && !all_off.blocks("click") && !all_off.blocks("run"));
        assert_eq!(switched(&browser, &g[2].1, Some(g[2].1[9]), true).len(), 9, "one back on leaves the other nine off by name");
        let off = switched(&kept, notes, None, false);
        assert_eq!(off, ["gone_tool", "notes_"], "all of Notes is one entry, and a name no longer listed stays");
        let all_off = rivet_computer::Settings { blocked: off.clone(), ..Default::default() };
        assert!(all_off.blocks("notes_a_tool_notes_gets_later"), "so a tool Notes gets later starts off");
        assert_eq!(switched(&off, notes, None, true), ["gone_tool"]);
        assert_eq!(switched(&[], notes, Some(notes[3]), false), ["notes_write_note"]);
        let one_on = switched(&off, notes, Some(notes[3]), true);
        assert_eq!(one_on.len(), 5, "one tool back on leaves the other four off by name: {one_on:?}");
        assert!(!one_on.contains(&"notes_".to_string()) && !one_on.contains(&"notes_write_note".to_string()));
        assert_eq!(switched(&one_on, notes, Some(notes[3]), false), off, "and the last one off makes it the whole group again");
        assert_eq!(switched(&[], &g[0].1, None, false), [rivet_computer::OWN_TOOLS]);
        let screen = switched(&[], &g[1].1, None, false);
        assert_eq!(screen, [rivet_computer::SCREEN_GROUP], "all of the screen off is one entry");
        let all_off = rivet_computer::Settings { blocked: screen.clone(), ..Default::default() };
        assert!(all_off.blocks("click") && !all_off.blocks("run"), "and leaves the computer's own tools on");
        assert_eq!(switched(&screen, &g[1].1, Some(g[1].1[4]), true).len(), 9, "one back on leaves the other nine off by name");
    }
}
