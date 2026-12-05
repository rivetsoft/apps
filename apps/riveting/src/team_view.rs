//! Teams in the sidebar: a section with a lead is a team, and one Rivet can lead every team.
//! The lead's menu items, the tags on the leads' rows, and the screenshot scenes. Routing is
//! `rivet_team`'s: a lead hands parts on in side conversations, and each part is a card.

use eframe::egui;
use rivet_team::desk::{Aside, Conv, Desk, Line, Side, Task, TaskState};

use crate::gui::App;

/// The tag on a Rivet's row: it leads every team, or its own.
pub(crate) fn tag(desk: &Desk, id: &str) -> Option<&'static str> {
    if desk.overall_lead().is_some_and(|o| o.id == id) {
        return Some("Leads all");
    }
    desk.team_of(id).and_then(|s| desk.team_lead(s)).filter(|l| l.id == id).map(|_| "Lead")
}

/// A section's heading: its name, and who leads it when it is a team.
pub(crate) fn heading(desk: &Desk, id: &str) -> Option<String> {
    let s = desk.layout.sections.iter().find(|s| s.id == id)?;
    Some(match desk.team_lead(s) {
        Some(l) => format!("{}, led by {}", s.name, l.name),
        None => s.name.clone(),
    })
}

impl App {
    /// The section menu's Lead submenu: one of its Rivets makes it a team, No Lead a plain section.
    pub(crate) fn lead_menu(&mut self, ui: &mut egui::Ui, section: &str) {
        let desk = &self.settings.desk;
        let Some(s) = desk.layout.sections.iter().find(|s| s.id == section) else { return };
        let lead = desk.team_lead(s).map(|l| l.id.clone());
        let members: Vec<(String, String)> = s.rivets.iter().filter_map(|r| desk.visible().find(|x| &x.id == r)).map(|r| (r.id.clone(), r.name.clone())).collect();
        ui.menu_button("Lead", |ui| {
            if members.is_empty() {
                ui.label("Add a Rivet to this section first.");
            }
            for (id, name) in &members {
                if ui.add(egui::Button::selectable(lead.as_ref() == Some(id), name.as_str())).on_hover_text(format!("{name} splits the work handed to this team")).clicked() {
                    self.settings.desk.set_team_lead(section, Some(id));
                    self.save();
                    ui.close();
                }
            }
            if lead.is_some() && ui.button("No Lead").clicked() {
                self.settings.desk.set_team_lead(section, None);
                self.save();
                ui.close();
            }
        });
    }

    /// The Rivet menu's Lead Every Team, or Stop Leading Every Team for the Rivet that does.
    pub(crate) fn overall_button(&mut self, ui: &mut egui::Ui, id: &str) {
        let leads = self.settings.desk.overall_lead().is_some_and(|o| o.id == id);
        let teams = !self.settings.desk.teams().is_empty();
        let label = if leads { "Stop Leading Every Team" } else { "Lead Every Team" };
        let tip = if teams { "Hands each team's part of a job to that team's lead" } else { "Give a section a lead first to make it a team" };
        if ui.add_enabled(leads || teams, egui::Button::new(label)).on_hover_text(tip).on_disabled_hover_text(tip).clicked() {
            self.settings.desk.set_overall(if leads { None } else { Some(id) });
            self.save();
            ui.close();
        }
    }

    /// Screenshot scenes teams, teams-board and teams-menu: Nova leads every team, Ada the
    /// Planning team with Milo, and Kai the Errands team with Juno. Nova's chat has Nova
    /// splitting a job by team, and the board the cards it made. teams-menu opens Nova's menu.
    pub(crate) fn sample_teams(&mut self, scene: &str) {
        let desk = &mut self.settings.desk;
        let _ = desk.add(rivet_team::desk::NewRivet { name: "Juno".into(), title: "Reviews".into(), soul: String::new(), model: String::new() });
        for (name, lead, rivets) in [("Planning", "ada", &["ada", "milo"][..]), ("Errands", "kai", &["kai", "juno"][..])] {
            if let Ok(id) = desk.add_section(name) {
                for r in rivets {
                    desk.put_in_section(r, Some(&id), usize::MAX);
                }
                desk.set_team_lead(&id, Some(lead));
            }
        }
        desk.set_overall(Some("nova"));
        let chat = Conv::Chat("nova".into());
        let lines = desk.chats.entry("nova".into()).or_default();
        let at = lines.last().map_or(0, |l| l.at) + 3600;
        let t = |line: Line, min: u64| Line { at: at + min * 60, ..line };
        let said = |s: &str, text: &str| Line::said(s, text);
        let mut sides = Vec::new();
        let mut push_side = |chat_lines: &mut Vec<Line>, from: &str, to: &str, from_name: &str, to_name: &str, ask: &str, answer: &str, min: u64| {
            let id = Side::id_for("nova", from, to);
            sides.push(Side { id: id.clone(), chat: "nova".into(), from: from.into(), to: to.into(), lines: vec![t(said(from_name, ask), min), t(Line { secs: 6, ..said(to_name, answer) }, min + 1)] });
            chat_lines.push(t(Line { aside: Some(Aside { side: id, from: 0 }), ..Line::note(format!("{from_name} messaged {to_name}")) }, min));
        };
        lines.push(t(said(rivet_team::desk::PERSON, "Sam's party is Saturday. Can the teams take it from here?"), 0));
        lines.push(t(Line { secs: 5, reasoning: "Planning has the words and the page, Errands the things to fetch.".into(), ..said("Nova", "Planning takes the invite and the RSVP page, Errands the cake and the balloons.") }, 1));
        push_side(lines, "nova", "ada", "Nova", "Ada", "Send the invite and put up the RSVP page.", "Milo has the page up and the invite is out. Six of eight said yes.", 1);
        push_side(lines, "nova", "kai", "Nova", "Kai", "Pick up the cake and the balloons on Saturday.", "Juno found the quietest bakery. I'll collect the cake at 5.", 1);
        push_side(lines, "ada", "milo", "Ada", "Milo", "Put up the RSVP page for Sam's party.", "It's up. Six of eight said yes.", 2);
        push_side(lines, "kai", "juno", "Kai", "Juno", "Which bakery near Lilia has the best reviews?", "Ess-a-Bagel's bakery counter: quiet, and 4.8 stars.", 2);
        lines.push(t(Line { secs: 4, ..said("Nova", "Both teams are on it. Invite's out with six yeses, and Kai collects the cake at 5.") }, 4));
        desk.sides.extend(sides);
        let key = chat.key();
        desk.tasks = vec![
            Task { title: "Send the invite and put up the RSVP page.".into(), rivet: "Ada".into(), state: TaskState::Done, conv: key.clone(), ..Task::default() },
            Task { title: "Put up the RSVP page for Sam's party.".into(), rivet: "Milo".into(), state: TaskState::Done, conv: key.clone(), ..Task::default() },
            Task { title: "Pick up the cake and the balloons on Saturday.".into(), rivet: "Kai".into(), state: TaskState::Working, conv: key.clone(), ..Task::default() },
            Task { title: "Which bakery near Lilia has the best reviews?".into(), rivet: "Juno".into(), state: TaskState::Done, conv: key.clone(), ..Task::default() },
            Task { title: "Book the table".into(), rivet: "Nova".into(), state: TaskState::NeedsYou, conv: key, ..Task::default() },
        ];
        self.open = Some(chat);
        if scene == "teams-menu" {
            self.shot_menu = Some("nova".into());
        }
    }
}
