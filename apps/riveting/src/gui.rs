//! The window, drawn the way Rivet Mail and Rivet Notes are: a toolbar, the sidebar, the open
//! conversation or the task board in the middle, a status bar, and in-app windows for Add a
//! Rivet, rooms, Archive, Delete and Preferences.
//!
//! The sidebar lists each Rivet as a chat, like a messaging app, then the rooms. A message in a
//! chat goes to that Rivet; one in a room goes to the Rivets it names, or the lead. When a
//! Rivet messages another, its chat shows a line saying so, which opens that exchange in place.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Duration;

use eframe::egui::{self, Align2, Color32, Pos2, Rect, RichText, Sense, Stroke, TextureHandle, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::icons::IconTheme;
use rivet_look::live::{Choice, LiveLook};
use rivet_look::palette::mix;
use rivet_look::theme::{self, Mode, r_button, r_md};
use rivet_look::{ink, toolbar, windows};

use rivet_engine::{Protocol, Token, TokenAsk};

use crate::add::Draft;
use crate::desk::{Conv, Desk, Line, LineState, PERSON, Rivet, RoomEdit, Task, TaskState};
use crate::face::Faces;
use crate::markdown;
use crate::memory::{Memories, Whose};
use crate::memory_view::{self, Shown};
use crate::prefs::{Page, Prefs};
use crate::provider_view::{self, Keys, SignIn};
use crate::settings::{self, Settings};
use crate::talk::{self, Job};
use crate::team::{self, Notice, Team};

pub const ICON_SVG: &str = include_str!("../data/riveting.svg");

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// The open chat or room.
    Chat,
    Tasks,
    /// The memory of the open chat's Rivet, or the open room's.
    Memory,
}

/// New Room, or Room Settings for the room `id`, while it's open.
pub struct RoomDraft {
    id: Option<String>,
    edit: RoomEdit,
    error: String,
    win: windows::WinState,
}

/// The secure form: a token an engine asked for, or the command to install. The value typed
/// here goes to the engine once and is never saved, shown or logged.
pub struct Form {
    rivet: String,
    kind: FormKind,
    value: String,
    /// Keep the key in the system keyring for next time. Off until the person ticks it.
    remember: bool,
    win: windows::WinState,
}

enum FormKind {
    Token(TokenAsk),
    Install(Option<Protocol>),
}

impl Form {
    fn new(rivet: String, kind: FormKind) -> Form {
        Form { rivet, kind, value: String::new(), remember: false, win: windows::WinState::new(84, Vec2::new(440.0, 210.0)) }
    }
}

const TOKEN_FIELD: &str = "riveting-token";
const SEARCH_FIELD: &str = "riveting-search";

/// When screenshot runs say it is: half an hour after the sample's first line.
const SAMPLE_NOW: u64 = 1_795_888_800 + 30 * 60;

pub struct App {
    pub(crate) settings: Settings,
    pub(crate) look: LiveLook,
    pub(crate) icons: IconTheme,
    pub(crate) faces: Faces,
    pub(crate) app_icon: Option<TextureHandle>,
    /// The chat or room in the middle.
    pub(crate) open: Option<Conv>,
    /// The Rivet Preferences edits: the open chat's, or the last one opened.
    pub(crate) selected: Option<String>,
    view: View,
    pub(crate) add: Option<Draft>,
    pub(crate) archive: Option<(String, windows::WinState)>,
    delete: Option<(String, windows::WinState)>,
    room_win: Option<RoomDraft>,
    delete_room: Option<(String, windows::WinState)>,
    pub(crate) prefs: Option<Prefs>,
    pub(crate) note: Option<String>,
    shot: Option<rivet_kit::Shot>,
    pub(crate) checking: bool,
    /// What is typed in each conversation's composer, by [`Conv::key`].
    composers: HashMap<String, String>,
    /// The conversations at work: each Rivet's engine thread, started with its first message,
    /// and the messages between them. Screenshot runs start none.
    team: Team,
    form: Option<Form>,
    /// Lines whose reasoning is open, and "Nova messaged Kai" lines that are open, by
    /// conversation key and line.
    open_reasoning: HashSet<(String, usize)>,
    open_asides: HashSet<(String, usize)>,
    /// The board shows the cards of this conversation only, by key.
    board_filter: Option<String>,
    show_archived: bool,
    /// Where the memory files are, and each memory the window shows as last read.
    pub(crate) memories: Memories,
    pub(crate) shown: HashMap<Whose, Shown>,
    /// Rivet Notes, when it is installed: the memory editors offer to open their file in it.
    pub(crate) notes_app: Option<PathBuf>,
    /// Delete a Rivet's memory, by id, while that confirmation is open.
    pub(crate) delete_memory: Option<(String, windows::WinState)>,
    /// What time it is for the times shown: fixed in screenshot runs, 0 for the clock.
    clock: u64,
    /// The line last copied, and when, so its button says Copied for a moment.
    copied: Option<((String, usize), f64)>,
    /// Try Again was pressed: the open conversation's last message goes again.
    retry: bool,
    /// A conversation was opened: its composer takes the keyboard.
    focus_composer: bool,
    /// Jump to the latest was pressed: the open conversation scrolls to its end.
    jump: bool,
    /// Riveting crashed last time: the report, shown once.
    crash: Option<Box<rivet_look::crash::Notice>>,
    /// API keys the person chose to remember: the keyring, or memory in screenshot runs.
    pub(crate) keys: Box<dyn Keys>,
    /// Where each provider stands, and when that was last looked at.
    status: Vec<(Protocol, SignIn)>,
    /// Plan usage, read on its own thread. None in screenshot runs, which show sample numbers.
    usage: Option<rivet_usage::AiLive>,
    pub(crate) usage_open: bool,
    status_at: Option<std::time::Instant>,
    /// Rivets given a saved key this session: when one asks again, the key didn't work.
    tried_keys: HashSet<String>,
    /// What is typed in the toolbar's search, and the line a result opened, by conversation key.
    search: String,
    /// The pointer is over the search results, so they stay while the field lets go of focus.
    search_hover: bool,
    found: Option<(String, usize)>,
    scroll_found: bool,
    /// Whether Podman or Docker is here, and which Rivets' computers are awake.
    pub(crate) computers: rivet_computer::Watch,
}

impl App {
    pub fn new(cc: &eframe::CreationContext, screenshot: Option<PathBuf>) -> App {
        let checking = screenshot.is_some();
        if checking {
            settings::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        let hook = |name: &str| std::env::var(name).ok().filter(|_| checking);
        let mut settings = if checking { Settings::default() } else { Settings::load() };
        // Test hook: RIVET_RIVETING_VIEW picks the scene: chat (the default), room, tasks,
        // memory, empty, add, archive, archived, delete, delete-memory, prefs, new-room,
        // room-settings, delete-room, streaming, token, install, handoff or paused. streaming,
        // token and install draw a Rivet answering in its chat from sample pieces, handoff the
        // room's lead splitting the work with two Rivets answering, and paused the room after
        // too many hand-offs: no engine starts. archived shows Kai archived, its chat open.
        let scene = hook("RIVET_RIVETING_VIEW").unwrap_or_else(|| "chat".into());
        if checking {
            // Test hook: RIVET_RIVETING_THEME=light|dark (dark by default), with the app's own
            // colors, so a render doesn't follow this computer's desktop.
            // RIVET_RIVETING_COLORS=desktop follows the desktop's colors instead, for renders
            // in a palette.
            settings.follow_desktop_colors = hook("RIVET_RIVETING_COLORS").as_deref() == Some("desktop");
            settings.theme = if hook("RIVET_RIVETING_THEME").as_deref() == Some("light") { Mode::Light } else { Mode::Dark };
            settings.desk = if scene == "empty" { Desk::empty() } else { Desk::sample() };
        }
        // Screenshot runs show sample memories from a folder of their own. Test hook:
        // RIVET_RIVETING_NOTES=missing draws the editors as they are without Rivet Notes.
        let memories = if checking { App::sample_memories() } else { settings::memories() };
        if let Some(id) = settings.migrated.clone().filter(|_| !checking) {
            memories.migrate_room(&id);
        }
        let notes_app = if checking { (hook("RIVET_RIVETING_NOTES").as_deref() != Some("missing")).then(|| PathBuf::from("rivet-notes")) } else { memory_view::notes_app() };
        let wake = (!checking).then(|| {
            let ctx = cc.egui_ctx.clone();
            std::sync::Arc::new(move || ctx.request_repaint()) as rivet_team::Wake
        });
        let team = Team::new(memories.clone(), wake);
        let mut app = App {
            settings,
            look: LiveLook::new(),
            icons: IconTheme::new("hicolor"),
            faces: Faces::default(),
            app_icon: None,
            open: None,
            selected: None,
            view: match scene.as_str() {
                "tasks" => View::Tasks,
                "memory" => View::Memory,
                _ => View::Chat,
            },
            add: None,
            archive: None,
            delete: None,
            room_win: None,
            delete_room: None,
            prefs: None,
            note: None,
            shot: screenshot.map(rivet_kit::Shot::new),
            checking,
            composers: HashMap::new(),
            team,
            form: None,
            open_reasoning: HashSet::new(),
            open_asides: HashSet::new(),
            board_filter: None,
            show_archived: false,
            memories,
            shown: HashMap::new(),
            notes_app,
            delete_memory: None,
            clock: if checking { SAMPLE_NOW } else { 0 },
            copied: None,
            retry: false,
            focus_composer: !checking,
            jump: false,
            // Test hook: RIVET_RIVETING_RUNTIME=missing draws the window with no Podman or Docker.
            computers: if checking {
                let runtime = (hook("RIVET_RIVETING_RUNTIME").as_deref() != Some("missing")).then(|| rivet_computer::Runtime { kind: rivet_computer::Kind::Podman, program: "podman".into() });
                rivet_computer::Watch::fixed(runtime, &[("nova", rivet_computer::State::Awake)])
            } else {
                let ctx = cc.egui_ctx.clone();
                rivet_computer::Watch::start(move || ctx.request_repaint())
            },
            // Test hook: RIVET_RIVETING_CRASH shows the newest crash report.
            keys: if checking { Box::new(provider_view::Held::default()) } else { Box::new(provider_view::Keyring) },
            status: Vec::new(),
            usage: (!checking).then(|| {
                let ctx = cc.egui_ctx.clone();
                rivet_usage::start(move || ctx.request_repaint())
            }),
            usage_open: hook("RIVET_RIVETING_USAGE").is_some(),
            status_at: None,
            tried_keys: HashSet::new(),
            // Test hook: RIVET_RIVETING_SEARCH=WORDS types them into the search.
            search: hook("RIVET_RIVETING_SEARCH").unwrap_or_default(),
            search_hover: false,
            found: None,
            scroll_found: false,
            crash: if checking { hook("RIVET_RIVETING_CRASH").and_then(|_| rivet_look::crash::Notice::latest(crate::CRASH)).map(Box::new) } else { rivet_look::crash::Notice::unseen(crate::CRASH).map(Box::new) },
        };
        if scene == "add" {
            app.add = Some(Draft::new(&app.settings.desk));
        }
        if checking {
            // Sample providers: Claude signed in, Codex not installed, Grok with a saved key and
            // turned off.
            app.status = vec![(Protocol::Claude, SignIn::Account), (Protocol::Codex, SignIn::NotInstalled), (Protocol::Grok, SignIn::SavedKey)];
            app.status_at = Some(std::time::Instant::now());
            app.settings.providers.models.insert("claude".into(), "sonnet".into());
            app.settings.profile = crate::profile::Profile { name: "Jordan Lee".into(), call_me: "Jordan".into(), color: crate::desk::FACE_COLORS[4] };
            // Test hook: RIVET_RIVETING_OFF=grok turns that provider off, and Ada uses it.
            if let Some(off) = hook("RIVET_RIVETING_OFF") {
                app.settings.providers.off.insert(off.clone());
                if let Some(r) = app.settings.desk.rivets.iter_mut().find(|r| r.id == "ada") {
                    r.model = off;
                }
            }
        }
        app.settings.desk.person = app.settings.profile.address();
        let first = app.settings.desk.visible().next().map(|r| Conv::Chat(r.id.clone()));
        let room = app.settings.desk.rooms.first().map(|r| Conv::Room(r.id.clone()));
        app.open = if matches!(scene.as_str(), "room" | "handoff" | "paused" | "room-settings" | "delete-room") { room.clone() } else { first };
        // Test hook: RIVET_RIVETING_OPEN=chat:ID or room:ID opens that conversation.
        if let Some(c) = hook("RIVET_RIVETING_OPEN").and_then(|k| Conv::parse(&k)) {
            app.open = Some(c);
        }
        if let Some(Conv::Chat(id)) = &app.open {
            app.selected = Some(id.clone());
        }
        if checking && matches!(scene.as_str(), "streaming" | "token" | "install") {
            app.sample_answer(&scene);
        }
        if checking && matches!(scene.as_str(), "handoff" | "paused") {
            app.sample_handoff(&scene);
        }
        if scene == "archived" {
            app.settings.desk.archive("kai");
            app.show_archived = true;
            app.open = Some(Conv::Chat("kai".into()));
        }
        // Test hook: RIVET_RIVETING_REASONING=open opens every line's reasoning, and
        // RIVET_RIVETING_ASIDE=open every "messaged" line, in the open conversation.
        if let Some(c) = app.open.clone() {
            let n = app.settings.desk.lines(&c).len();
            if hook("RIVET_RIVETING_REASONING").as_deref() == Some("open") {
                app.open_reasoning = (0..n).map(|i| (c.key(), i)).collect();
            }
            if hook("RIVET_RIVETING_ASIDE").as_deref() == Some("open") {
                app.open_asides = (0..n).map(|i| (c.key(), i)).collect();
            }
        }
        let room_id = room.and_then(|c| if let Conv::Room(id) = c { Some(id) } else { None });
        match scene.as_str() {
            "delete-memory" => app.delete_memory = app.selected.clone().map(|id| (id, windows::WinState::new(85, Vec2::new(380.0, 150.0)))),
            "archive" => app.archive = app.selected.clone().map(|id| (id, windows::WinState::new(82, Vec2::new(400.0, 160.0)))),
            "delete" => app.delete = app.selected.clone().map(|id| (id, windows::WinState::new(86, Vec2::new(400.0, 170.0)))),
            "new-room" => app.open_room_window(None),
            "room-settings" => app.open_room_window(room_id),
            "delete-room" => app.delete_room = room_id.map(|id| (id, windows::WinState::new(87, Vec2::new(400.0, 160.0)))),
            // Test hook: computer is the Rivet page with Nova's computer on and a folder shared,
            // scrolled to it.
            "computer" => {
                if let Some(r) = app.settings.desk.rivets.iter_mut().find(|r| r.id == "nova") {
                    r.computer = rivet_computer::Settings { on: true, shared: Some(rivet_computer::Shared { path: "/home/you/Projects/trip".into(), writable: true }), ..Default::default() };
                }
                app.open = Some(Conv::Chat("nova".into()));
                app.selected = Some("nova".into());
                app.open_prefs(Page::Rivet);
                app.prefs_to_computer();
            }
            // Test hook: RIVET_RIVETING_PREFS=rivet|memory|engines|look|about opens that page.
            "prefs" => app.open_prefs(Page::from_name(&hook("RIVET_RIVETING_PREFS").unwrap_or_default())),
            _ => {}
        }
        app
    }

    fn choice(&self) -> Choice {
        Choice { mode: self.settings.theme, accent: self.settings.accent, follow_desktop_colors: self.settings.follow_desktop_colors, text_size: self.settings.text_size }
    }

    pub(crate) fn save(&mut self) {
        if let Err(e) = self.settings.save() {
            self.note = Some(e);
        }
    }

    pub(crate) fn selected_rivet(&self) -> Option<&Rivet> {
        self.selected.as_ref().and_then(|id| self.settings.desk.visible().find(|r| &r.id == id))
    }

    pub(crate) fn icon(&mut self, ctx: &egui::Context, name: &str) -> Option<TextureHandle> {
        self.icons.symbolic(ctx, name, 32)
    }

    pub(crate) fn app_icon(&mut self, ctx: &egui::Context) -> Option<TextureHandle> {
        if self.app_icon.is_none() {
            let px = (96.0 * ctx.pixels_per_point()) as u32;
            self.app_icon = rivet_look::icons::render_svg(ICON_SVG.as_bytes(), px).map(|img| ctx.load_texture("riveting-icon", img, egui::TextureOptions::LINEAR));
        }
        self.app_icon.clone()
    }

    pub(crate) fn ask_archive(&mut self, id: String) {
        self.archive = Some((id, windows::WinState::new(82, Vec2::new(400.0, 160.0))));
    }

    /// Opens a chat or a room in the middle, on its conversation.
    pub(crate) fn open_conv(&mut self, conv: Conv) {
        if let Conv::Chat(id) = &conv {
            self.selected = Some(id.clone());
        }
        if self.view == View::Memory || self.open.as_ref() != Some(&conv) {
            self.view = View::Chat;
        }
        self.open = Some(conv);
        self.focus_composer = !self.checking;
    }

    /// The conversations in the order the sidebar lists them: the chats, then the rooms.
    fn order(&self) -> Vec<Conv> {
        let desk = &self.settings.desk;
        desk.visible().map(|r| Conv::Chat(r.id.clone())).chain(desk.rooms.iter().map(|r| Conv::Room(r.id.clone()))).collect()
    }

    /// Opens the conversation above or below the open one in the sidebar.
    fn step(&mut self, by: isize) {
        let order = self.order();
        if order.is_empty() {
            return;
        }
        let at = self.open.as_ref().and_then(|c| order.iter().position(|o| o == c));
        let next = match at {
            Some(at) => (at as isize + by).rem_euclid(order.len() as isize) as usize,
            None => 0,
        };
        self.open_conv(order[next].clone());
    }

    /// Whether an in-app window is open over the conversation, so Esc is the window's.
    fn window_open(&self) -> bool {
        self.add.is_some() || self.archive.is_some() || self.delete.is_some() || self.room_win.is_some() || self.delete_room.is_some() || self.prefs.is_some() || self.form.is_some() || self.delete_memory.is_some()
    }

    fn open_room_window(&mut self, id: Option<String>) {
        let edit = match id.as_deref().and_then(|id| self.settings.desk.room(id)) {
            Some(r) => RoomEdit { name: r.name.clone(), members: r.members.clone(), lead: r.lead.clone() },
            None => RoomEdit { name: String::new(), members: self.selected.iter().cloned().collect(), lead: None },
        };
        self.room_win = Some(RoomDraft { id, edit, error: String::new(), win: windows::WinState::new(88, Vec2::new(440.0, 360.0)) });
    }

    /// What time it is, for the times on lines.
    fn now(&self) -> u64 {
        if self.clock > 0 { self.clock } else { crate::desk::now() }
    }

    /// Screenshot scenes of a Rivet answering in its chat, from sample pieces. Starts nothing.
    fn sample_answer(&mut self, scene: &str) {
        let conv = Conv::Chat("nova".into());
        let at = SAMPLE_NOW - 60;
        self.settings.desk.push(&conv, Line { at, ..Line::said(PERSON, "Can you book a table for 8 at 7?") });
        let (text, reasoning, state) = match scene {
            "streaming" => ("Two of the three take eight at 7. Lilia has a long table by the window, and Misi", "Checking which of the three places take a party of eight on a Saturday, then which has a table at 7.", LineState::Working),
            "install" => ("", "", LineState::Failed),
            _ => ("", "", LineState::Working),
        };
        let text = if scene == "install" { talk::install_sentence(Some(Protocol::Grok)) } else { text.to_string() };
        let i = self.settings.desk.push(&conv, Line { reasoning: reasoning.into(), state, at, ..Line::said("Nova", text) }).unwrap_or(0);
        if state == LineState::Working {
            self.team.show_answering("nova", conv.clone(), i, 9);
        }
        self.open = Some(conv);
        self.selected = Some("nova".into());
        self.form = match scene {
            "token" => Some(Form { value: "sample-value".into(), ..Form::new("nova".into(), FormKind::Token(TokenAsk { id: "login".into(), engine: "Claude".into(), sentence: "Claude needs a token, and it stays out of the chat.".into() })) }),
            "install" => Some(Form::new("nova".into(), FormKind::Install(Some(Protocol::Grok)))),
            _ => None,
        };
    }

    /// Screenshot scenes of the room handing work on, from sample lines. Starts nothing.
    fn sample_handoff(&mut self, scene: &str) {
        let desk = &mut self.settings.desk;
        let conv = Conv::Room(desk.rooms[0].id.clone());
        desk.rooms[0].members.push("kai".into());
        let room = Conv::Room(desk.rooms[0].id.clone()).key();
        let lines = &mut desk.rooms[0].lines;
        lines.truncate(1);
        lines[0].text = "Book dinner for Sam's 30th on Saturday, and send the invite.".into();
        let at = lines[0].at;
        desk.tasks.clear();
        let split = Line {
            reasoning: "Two parts: the table and the invite. Kai books, Ada writes, and the date is the one thing to ask about.".into(),
            secs: 7,
            at,
            ..Line::said("Nova", "Two parts. @Kai, book a table for 8 at 7 on Saturday. @Ada, write the invite once Kai has a place. I'll keep the plan.")
        };
        desk.push(&conv, split);
        for (rivet, title, state) in [("Kai", "Book a table for 8", TaskState::Working), ("Ada", "Write the invite", TaskState::ToDo), ("Nova", "Keep the plan", TaskState::Working)] {
            desk.tasks.push(Task { title: title.into(), rivet: rivet.into(), state, conv: room.clone() });
        }
        if scene == "handoff" {
            let i = desk.push(&conv, Line { state: LineState::Working, at, ..Line::said("Kai", "Lilia has a long table at 7. Holding it under Sam's name, and Misi") }).unwrap_or(0);
            self.team.show_answering("kai", conv.clone(), i, 12);
            let i = desk.push(&conv, Line { state: LineState::Working, at, ..Line::said("Ada", "") }).unwrap_or(0);
            self.team.show_answering("ada", conv, i, 4);
            return;
        }
        for (who, text) in [
            ("Kai", "Lilia has a table for 8 at 7. @Ada, it's yours to put in the invite."),
            ("Ada", "Draft's ready, but Lilia closes at 10. @Kai, can they do 6:30?"),
            ("Kai", "They can do 6:30. @Ada, over to you."),
            ("Ada", "Invite says 6:30. @Kai, does Lilia want a deposit?"),
            ("Kai", "Yes, $50. @Nova, that needs Rivet."),
            ("Nova", "Holding the deposit for Rivet. @Kai, anything else?"),
        ] {
            desk.push(&conv, Line { at, ..Line::said(who, text) });
        }
        desk.push(&conv, Line { at, ..Line::note(format!("Paused: the Rivets went back and forth {} times. Write to the room to carry on.", team::HOPS)) });
        desk.tasks = vec![
            Task { title: "Book a table for 8".into(), rivet: "Kai".into(), state: TaskState::Done, conv: room.clone() },
            Task { title: "Write the invite".into(), rivet: "Ada".into(), state: TaskState::Done, conv: room.clone() },
            Task { title: "Pay the $50 deposit".into(), rivet: "Nova".into(), state: TaskState::NeedsYou, conv: room.clone() },
            Task { title: "Keep the plan".into(), rivet: "Nova".into(), state: TaskState::Working, conv: room },
        ];
    }

    /// How each Rivet's turn runs, from the settings as they are now.
    fn pick(&self) -> impl Fn(&Rivet) -> Result<Job, String> + 'static {
        let (providers, stream) = (self.settings.providers.clone(), self.settings.stream_replies);
        move |r: &Rivet| team::job_for(r, &providers, stream, None, &settings::data_dir())
    }

    /// Your letter and color, for your face.
    pub(crate) fn me(&self) -> (String, [u8; 3]) {
        (self.settings.profile.initial(), self.settings.profile.color)
    }

    /// Where each provider stands, looked at again every few seconds while a window that shows
    /// it is open. Screenshot runs keep their sample.
    pub(crate) fn provider_status(&mut self) -> Vec<(Protocol, SignIn)> {
        let stale = self.status_at.is_none_or(|t| t.elapsed() > Duration::from_secs(4));
        if stale && !self.checking {
            self.status = crate::providers::ALL.into_iter().map(|p| (p, provider_view::status(p, self.keys.as_ref()))).collect();
            self.status_at = Some(std::time::Instant::now());
        }
        self.status.clone()
    }

    /// Plan usage for the providers that are on: sample numbers in screenshot runs.
    pub(crate) fn quotas(&self) -> rivet_usage::Quotas {
        match &self.usage {
            Some(live) => {
                live.set(true, &crate::usage::enabled(&self.settings.providers));
                live.get()
            }
            None => crate::usage::sample(chrono::Local::now().timestamp()),
        }
    }

    /// Reads where the providers stand again at the next frame.
    pub(crate) fn refresh_status(&mut self) {
        self.status_at = None;
    }

    /// Why the open chat's Rivet can't answer, when its provider is turned off: the sentence,
    /// and the provider to turn back on.
    fn provider_off(&self, id: &str) -> Option<(String, Protocol)> {
        let r = self.settings.desk.rivet(id)?;
        let setting = if crate::providers::Pick::parse(&r.model).ok()?.provider.is_some() { r.model.clone() } else { self.settings.providers.default.clone() };
        let p = crate::providers::Pick::parse(&setting).ok()?.provider?;
        let why = self.settings.providers.resolve(&r.model, &r.name, &|_| true).err()?;
        (!self.settings.providers.is_on(p)).then_some((why, p))
    }

    /// Sends what is in the open conversation's composer. Each Rivet answers on its own
    /// thread; this only queues the turn.
    fn send(&mut self) {
        let Some(conv) = self.open.clone() else { return };
        let text = self.composers.get(&conv.key()).map(|t| t.trim().to_string()).unwrap_or_default();
        if text.is_empty() || self.checking {
            return;
        }
        let pick = self.pick();
        match self.team.send(&mut self.settings.desk, &conv, &text, &pick) {
            Ok(()) => {
                self.composers.remove(&conv.key());
                self.save();
            }
            Err(why) => self.note = Some(why),
        }
    }

    /// What the engine threads said since the last frame.
    fn poll(&mut self) {
        let pick = self.pick();
        let notices = self.team.poll(&mut self.settings.desk, &pick);
        let mut changed = false;
        for n in notices {
            match n {
                Notice::Ended(..) => changed = true,
                Notice::Token(rivet, ask) => {
                    let saved = provider_view::by_label(&ask.engine).filter(|_| ask.id == "login").and_then(|p| self.keys.get(p));
                    match saved {
                        Some(key) if self.tried_keys.insert(rivet.clone()) => self.team.give(&rivet, Token::new(key)),
                        _ => self.form = Some(Form::new(rivet, FormKind::Token(ask))),
                    }
                }
                Notice::Missing(rivet, engine) => self.form = Some(Form::new(rivet, FormKind::Install(engine))),
                Notice::Refused(name, detail) => self.note = Some(format!("{name} asked to run {detail}. Rivets can't run commands yet, so it didn't run.")),
            }
        }
        if changed {
            self.save();
        }
    }

    /// Stop: every Rivet answering in the open conversation ends, its side conversations too,
    /// and the ones waiting don't start.
    fn stop_open(&mut self) {
        let open = self.open.clone();
        self.team.stop(&mut self.settings.desk, open.as_ref());
        self.save();
    }

    fn keys(&mut self, ctx: &egui::Context) {
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Comma)) {
            self.open_prefs(Page::Rivet);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::N)) {
            self.open_room_window(None);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) {
            self.add = Some(Draft::new(&self.settings.desk));
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp) || i.consume_key(egui::Modifiers::COMMAND, egui::Key::PageUp)) {
            self.step(-1);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown) || i.consume_key(egui::Modifiers::COMMAND, egui::Key::PageDown)) {
            self.step(1);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
            ctx.memory_mut(|m| m.request_focus(egui::Id::unique(SEARCH_FIELD)));
        }
        for (key, view) in [(egui::Key::Num1, View::Chat), (egui::Key::Num2, View::Tasks), (egui::Key::Num3, View::Memory)] {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, key)) && (view == View::Tasks || self.open.is_some()) {
                self.view = view;
            }
        }
        let busy = self.open.as_ref().is_some_and(|c| self.team.busy_in(c));
        let searching = ctx.memory(|m| m.has_focus(egui::Id::unique(SEARCH_FIELD)));
        if busy && !searching && !self.window_open() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.stop_open();
        }
    }

    /// The open conversation is read: its lines are no longer unread.
    fn mark_read(&mut self) {
        let Some(conv) = self.open.clone() else { return };
        if self.view == View::Chat && self.settings.desk.mark_seen(&conv) && !self.team.busy_in(&conv) {
            self.save();
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let c = self.choice();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.settings.style);
        self.look.frame(&ctx, &c, !self.checking);
        self.poll();
        self.computers.want(self.settings.desk.rivets.iter().filter(|r| r.computer.on).map(|r| r.id.clone()).collect());
        if self.team.busy() && !self.checking {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        self.keys(&ctx);
        if self.settings.desk.person != self.settings.profile.address() {
            self.settings.desk.person = self.settings.profile.address();
        }
        let gone = match &self.open {
            Some(Conv::Chat(id)) => self.settings.desk.rivet(id).is_none(),
            Some(Conv::Room(id)) => self.settings.desk.room(id).is_none(),
            Some(Conv::Side(_)) => true,
            None => true,
        };
        if gone {
            self.open = self.settings.desk.visible().next().map(|r| Conv::Chat(r.id.clone())).or_else(|| self.settings.desk.rooms.first().map(|r| Conv::Room(r.id.clone())));
        }
        self.mark_read();
        let v = ctx.global_style().visuals.clone();
        let side_fill = mix(v.window_fill, v.panel_fill, 0.6);
        egui::Panel::top("riveting-toolbar").show_separator_line(false).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 12, right: 12, top: 10, bottom: 8 })).show(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("riveting-status").show_separator_line(false).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: toolbar::SIDE_PAD, right: toolbar::SIDE_PAD, top: 5, bottom: 6 })).show(ui, |ui| self.status_bar(ui));
        egui::Panel::left("riveting-roster").show_separator_line(false).resizable(false).exact_size(270.0).frame(egui::Frame::NONE.fill(side_fill).inner_margin(egui::Margin { left: 10, right: 10, top: 12, bottom: 10 })).show(ui, |ui| self.sidebar(ui, side_fill));
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(v.extreme_bg_color).inner_margin(egui::Margin { left: 22, right: 22, top: 16, bottom: 12 })).show(ui, |ui| match (self.view, self.open.clone()) {
            (View::Tasks, _) => self.board(ui),
            (View::Memory, Some(conv)) => self.conv_memory(ui, &conv),
            _ => self.conversation(ui),
        });
        self.add_window(&ctx);
        self.archive_window(&ctx);
        self.delete_window(&ctx);
        self.room_window(&ctx);
        self.delete_room_window(&ctx);
        self.prefs_window(&ctx);
        self.delete_memory_window(&ctx);
        self.form_window(&ctx);
        if self.crash.as_mut().is_some_and(|n| n.show(&ctx)) {
            self.crash = None;
        }
        if std::mem::take(&mut self.retry)
            && let Some(conv) = self.open.clone()
            && let Some(text) = self.settings.desk.last_ask(&conv).map(str::to_string)
        {
            let typed = self.composers.insert(conv.key(), text);
            self.send();
            if let Some(typed) = typed {
                self.composers.insert(conv.key(), typed);
            }
        }
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}

fn corner(modern: u8) -> u8 {
    if theme::retro() { r_button() } else { modern }
}

/// The text of a line as one row of a sidebar preview.
fn preview(desk: &Desk, conv: &Conv) -> String {
    let Some(l) = desk.lines(conv).iter().rev().find(|l| l.state != LineState::Working && !l.text.is_empty()) else { return String::new() };
    let first = l.text.lines().find(|t| !t.trim().is_empty()).unwrap_or_default().trim();
    match conv {
        _ if l.speaker.is_empty() => first.to_string(),
        _ if l.speaker == PERSON => format!("You: {first}"),
        Conv::Room(_) => format!("{}: {first}", l.speaker),
        _ => first.to_string(),
    }
}

/// When the conversation last had a line, in seconds since 1970; 0 when never.
fn last_at(desk: &Desk, conv: &Conv) -> u64 {
    desk.lines(conv).iter().rev().map(|l| l.at).find(|t| *t > 0).unwrap_or(0)
}

/// What a sidebar row shows for a conversation.
struct Row {
    conv: Conv,
    name: String,
    title: String,
    preview: String,
    at: u64,
    unread: usize,
    writing: bool,
    faces: Vec<[u8; 3]>,
    dim: bool,
}

impl App {
    fn tool(&mut self, ui: &mut egui::Ui, icon: &str, fallback: &str, tip: &str, enabled: bool, selected: bool) -> bool {
        let tex = self.icon(ui.ctx(), icon);
        toolbar::icon_button(ui, tex.as_ref(), fallback, tip, enabled, selected, true, toolbar::BUTTON).clicked()
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let open = self.open.clone();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let rooms_ok = self.settings.desk.visible().count() >= 2;
            toolbar::menu_button(ui, "Menu", |ui| {
                if ui.add(egui::Button::new("Add a Rivet…").shortcut_text("Ctrl+N")).clicked() {
                    self.add = Some(Draft::new(&self.settings.desk));
                    ui.close();
                }
                if ui.add_enabled(rooms_ok, egui::Button::new("New Room…").shortcut_text("Ctrl+Shift+N")).on_disabled_hover_text("A room needs two Rivets or more.").clicked() {
                    self.open_room_window(None);
                    ui.close();
                }
                ui.separator();
                if ui.add(egui::Button::new("Preferences…").shortcut_text("Ctrl+,")).clicked() {
                    self.open_prefs(Page::Rivet);
                    ui.close();
                }
                if ui.button("About Riveting").clicked() {
                    self.open_prefs(Page::About);
                    ui.close();
                }
            });
            if self.tool(ui, "list-add-symbolic", "+", "Add a Rivet (Ctrl+N)", true, false) {
                self.add = Some(Draft::new(&self.settings.desk));
            }
            ui.add_space(toolbar::GROUP_GAP + 6.0);
            // The right side first, so the title takes what is left and never pushes it off.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                // The views, as icons, the way Rivet Files shows its views.
                for (view, icon, fallback, tip) in [(View::Memory, "rivet-memory-symbolic", "M", "Memory (Ctrl+3)"), (View::Tasks, "rivet-board-symbolic", "T", "Tasks (Ctrl+2)"), (View::Chat, "rivet-chat-symbolic", "C", "Chat (Ctrl+1)")] {
                    let enabled = view == View::Tasks || open.is_some();
                    let tex = self.icon(ui.ctx(), icon);
                    let resp = toolbar::icon_button(ui, tex.as_ref(), fallback, tip, enabled, self.view == view, true, toolbar::BUTTON);
                    let name = tip.split(" (").next().unwrap_or(tip);
                    if resp.role(Role::Tab, name).selected(self.view == view).clicked() {
                        self.view = view;
                    }
                }
                ui.add_space(toolbar::GROUP_GAP);
                self.search_field(ui);
                ui.add_space(toolbar::GROUP_GAP);
                self.usage_button(ui);
                ui.add_space(toolbar::GROUP_GAP);
                match &open {
                    Some(Conv::Chat(id)) => {
                        if let Some(r) = self.settings.desk.rivet(id).cloned() {
                            if r.archived {
                                if self.tool(ui, "user-trash-symbolic", "✕", &format!("Delete {}…", r.name), true, false) {
                                    self.delete = Some((r.id.clone(), windows::WinState::new(86, Vec2::new(400.0, 170.0))));
                                }
                                if ui.button("Restore").on_hover_text(format!("Put {} back in the sidebar", r.name)).clicked() && self.settings.desk.restore(&r.id) {
                                    self.save();
                                }
                            } else {
                                if self.tool(ui, "preferences-system-symbolic", "⚙", &format!("Preferences for {} (Ctrl+,)", r.name), true, false) {
                                    self.open_prefs(Page::Rivet);
                                }
                                if self.tool(ui, "mail-archive-symbolic", "⬇", &format!("Archive {}…", r.name), true, false) {
                                    self.ask_archive(r.id.clone());
                                }
                            }
                        }
                    }
                    Some(Conv::Room(id)) if self.tool(ui, "preferences-system-symbolic", "⚙", "Room Settings", true, false) => self.open_room_window(Some(id.clone())),
                    _ => {}
                }
                ui.add_space(toolbar::GROUP_GAP);
                let desk = &self.settings.desk;
                let (title, sub) = match &open {
                    Some(Conv::Chat(id)) => (desk.title(&Conv::Chat(id.clone())), desk.rivet(id).map(|r| r.title.clone()).unwrap_or_default()),
                    Some(Conv::Room(id)) => {
                        let names: Vec<String> = desk.members(id).iter().map(|r| r.name.clone()).collect();
                        let sub = if names.len() <= 3 { and_list(&names) } else { format!("{} Rivets", names.len()) };
                        (desk.title(&Conv::Room(id.clone())), sub)
                    }
                    _ => ("Riveting".to_string(), String::new()),
                };
                ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(title).font(ui_font(18.0)).color(v.strong_text_color())).truncate());
                    if let Some(Conv::Chat(id)) = &open
                        && let Some(r) = self.settings.desk.rivet(id).filter(|r| r.computer.on)
                    {
                        let (color, tip) = match self.computers.state(id) {
                            Some(rivet_computer::State::Awake) => (theme::status(ui.ctx()).success, format!("{}'s computer is on", r.name)),
                            _ => (v.weak_text_color(), format!("{}'s computer is asleep, and starts when {} uses it", r.name, r.name)),
                        };
                        ui.add_space(6.0);
                        let (dot, resp) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                        ui.painter().circle_filled(dot.center(), 4.0, color);
                        resp.on_hover_text(tip);
                    }
                    if !sub.is_empty() {
                        ui.add_space(6.0);
                        ui.add(egui::Label::new(RichText::new(sub).size(12.5).color(v.weak_text_color())).truncate());
                    }
                });
            });
        });
    }

    /// The toolbar's search, and its results under it while there's something typed.
    fn search_field(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let w = if ui.available_width() > 760.0 { 220.0 } else { 150.0 };
        let id = egui::Id::unique(SEARCH_FIELD);
        let field = egui::TextEdit::singleline(&mut self.search).id(id).hint_text("Search (Ctrl+F)").desired_width(w);
        let resp = ui.add(field).accessible_name("Search conversations");
        if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.search.clear();
            resp.surrender_focus();
        }
        let query = self.search.trim().to_string();
        if query.is_empty() || !(resp.has_focus() || self.checking || self.search_hover) {
            return;
        }
        let you = self.settings.profile.name();
        let hits = crate::search::find(&self.settings.desk, &query, &you, 30);
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let mut chosen = enter.then(|| hits.first().cloned()).flatten();
        let at = Pos2::new((resp.rect.right() - 380.0).max(8.0), resp.rect.bottom() + 6.0);
        let area = egui::Area::new(egui::Id::unique("riveting-search-results")).order(egui::Order::Foreground).fixed_pos(at).show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).inner_margin(egui::Margin::symmetric(8, 8)).show(ui, |ui| {
                ui.set_width(380.0);
                if hits.is_empty() {
                    ui.label(RichText::new(format!("No line says {query}.")).color(v.weak_text_color()));
                    return;
                }
                egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                    for h in &hits {
                        let place = match &h.conv {
                            Conv::Side(sid) => self.settings.desk.side(sid).map(|s| format!("{} messaged {}", self.settings.desk.rivet(&s.from).map(|r| r.name.as_str()).unwrap_or_default(), self.settings.desk.rivet(&s.to).map(|r| r.name.as_str()).unwrap_or_default())).unwrap_or_default(),
                            c => self.settings.desk.title(c),
                        };
                        let (r, row) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.0), Sense::click());
                        if row.hovered() {
                            ui.painter().rect_filled(r, theme::r_sm(), v.widgets.hovered.weak_bg_fill);
                        }
                        let p = ui.painter();
                        p.text(Pos2::new(r.left() + 8.0, r.top() + 13.0), Align2::LEFT_CENTER, format!("{place} · {}", h.speaker), egui::FontId::proportional(12.0), v.weak_text_color());
                        if h.at > 0 {
                            p.text(Pos2::new(r.right() - 8.0, r.top() + 13.0), Align2::RIGHT_CENTER, when(h.at, self.now()), egui::FontId::proportional(11.5), v.weak_text_color());
                        }
                        let galley = p.layout(h.piece.clone(), ui_font(13.5), v.text_color(), r.width() - 16.0);
                        let row1 = galley.rows.first().map(|r| r.text()).unwrap_or_default();
                        p.text(Pos2::new(r.left() + 8.0, r.top() + 33.0), Align2::LEFT_CENTER, row1, ui_font(13.5), v.text_color());
                        if row.role(Role::Button, format!("{place}, {}: {}", h.speaker, h.piece)).clicked() {
                            chosen = Some(h.clone());
                        }
                    }
                });
            });
        });
        self.search_hover = area.response.contains_pointer();
        if let Some(h) = chosen {
            self.search_hover = false;
            self.open_hit(&h);
            self.search.clear();
        }
    }

    /// Opens the conversation a search result is in, at its line. A side conversation's line
    /// opens its "messaged" line in the chat it started from.
    fn open_hit(&mut self, h: &crate::search::Hit) {
        let (conv, line) = match &h.conv {
            Conv::Side(sid) => {
                let Some(side) = self.settings.desk.side(sid).cloned() else { return };
                let chat = Conv::Chat(side.chat.clone());
                let at = self.settings.desk.lines(&chat).iter().rposition(|l| l.aside.as_ref().is_some_and(|a| a.side == *sid && a.from <= h.line)).unwrap_or(0);
                self.open_asides.insert((chat.key(), at));
                (chat, at)
            }
            c => (c.clone(), h.line),
        };
        self.open_conv(conv.clone());
        self.view = View::Chat;
        self.found = Some((conv.key(), line));
        self.scroll_found = true;
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        ui.horizontal(|ui| {
            let desk = &self.settings.desk;
            let n = desk.visible().count();
            let mut text = match n {
                0 => "No Rivets".to_string(),
                1 => "1 Rivet".to_string(),
                n => format!("{n} Rivets"),
            };
            match desk.rooms.len() {
                0 => {}
                1 => text.push_str(", 1 room"),
                r => text.push_str(&format!(", {r} rooms")),
            }
            if self.view == View::Tasks {
                let open = desk.tasks.iter().filter(|t| t.state != TaskState::Done).count();
                text.push_str(&format!(". {open} of {} tasks open", desk.tasks.len()));
            }
            ui.label(RichText::new(text).size(12.0).color(v.weak_text_color()));
            if let Some(note) = self.note.clone() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Label::new(RichText::new(&note).size(12.0).color(theme::status(ui.ctx()).danger)).truncate().sense(Sense::click())).on_hover_text(format!("{note} Click to dismiss.")).role(Role::Button, format!("{note}. Dismiss")).clicked() {
                        self.note = None;
                    }
                });
            }
        });
    }

    /// A section heading in the sidebar, with a button at its right when there is one.
    fn heading(&mut self, ui: &mut egui::Ui, text: &str, i: usize, button: Option<(&str, &str, bool)>) -> bool {
        let v = ui.visuals().clone();
        let mut clicked = false;
        ui.horizontal(|ui| {
            if theme::retro() {
                ink::tag_heading(ui, text, 12.0, rivet_look::style::drawn(ui.ctx()).bold(i), i);
            } else {
                ui.label(RichText::new(text).size(12.0).color(v.weak_text_color()).strong());
            }
            if let Some((icon, tip, enabled)) = button {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let tex = self.icon(ui.ctx(), icon);
                    clicked = toolbar::icon_button(ui, tex.as_ref(), "+", tip, enabled, false, true, Vec2::splat(24.0)).clicked();
                });
            }
        });
        clicked
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, side_fill: Color32) {
        let v = ui.visuals().clone();
        egui::ScrollArea::vertical().id_salt("sidebar").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            if self.heading(ui, "Rivets", 0, Some(("list-add-symbolic", "Add a Rivet (Ctrl+N)", true))) {
                self.add = Some(Draft::new(&self.settings.desk));
            }
            let desk = &self.settings.desk;
            let rows: Vec<Row> = desk
                .visible()
                .map(|r| {
                    let conv = Conv::Chat(r.id.clone());
                    Row { name: r.name.clone(), title: r.title.clone(), preview: preview(desk, &conv), at: last_at(desk, &conv), unread: desk.unread(&conv), writing: self.team.busy_in(&conv), faces: vec![r.face.color], dim: false, conv }
                })
                .collect();
            if rows.is_empty() {
                ui.add(egui::Label::new(RichText::new("No Rivets yet. Add one to start a chat.").size(12.5).color(v.weak_text_color())).wrap());
            }
            for row in rows {
                self.row(ui, row, side_fill);
            }
            ui.add_space(14.0);
            let rooms_ok = self.settings.desk.visible().count() >= 2;
            if self.heading(ui, "Rooms", 1, Some(("list-add-symbolic", if rooms_ok { "New Room (Ctrl+Shift+N)" } else { "A room needs two Rivets or more" }, rooms_ok))) {
                self.open_room_window(None);
            }
            let desk = &self.settings.desk;
            let rooms: Vec<Row> = desk
                .rooms
                .iter()
                .map(|room| {
                    let conv = Conv::Room(room.id.clone());
                    let members = desk.members(&room.id);
                    let mut faces: Vec<[u8; 3]> = desk.lead(&room.id).into_iter().chain(members.iter().copied()).map(|r| r.face.color).collect();
                    faces.dedup();
                    Row { name: room.name.clone(), title: String::new(), preview: preview(desk, &conv), at: last_at(desk, &conv), unread: desk.unread(&conv), writing: self.team.busy_in(&conv), faces, dim: false, conv }
                })
                .collect();
            if rooms.is_empty() {
                ui.add(egui::Label::new(RichText::new("No rooms yet. A room is a chat with several Rivets at once.").size(12.5).color(v.weak_text_color())).wrap());
            }
            for row in rooms {
                self.row(ui, row, side_fill);
            }
            let archived: Vec<Row> = self.settings.desk.archived().map(|r| Row { conv: Conv::Chat(r.id.clone()), name: r.name.clone(), title: r.title.clone(), preview: String::new(), at: 0, unread: 0, writing: false, faces: vec![r.face.color], dim: true }).collect();
            if archived.is_empty() {
                return;
            }
            ui.add_space(14.0);
            let label = format!("{} Archived ({})", if self.show_archived { "▾" } else { "▸" }, archived.len());
            let resp = ui.add(egui::Label::new(RichText::new(label).size(12.0).strong().color(v.weak_text_color())).sense(Sense::click()));
            let resp = resp.role(Role::Button, "Archived Rivets").selected(self.show_archived).on_hover_text(if self.show_archived { "Hide archived Rivets" } else { "Show archived Rivets" });
            if resp.clicked() {
                self.show_archived = !self.show_archived;
            }
            if self.show_archived {
                for row in archived {
                    self.row(ui, row, side_fill);
                }
            }
        });
    }

    /// One conversation in the sidebar: faces, the name and title, the time of the last line,
    /// that line, and how many lines are unread, or that a Rivet is writing.
    fn row(&mut self, ui: &mut egui::Ui, row: Row, side_fill: Color32) {
        let v = ui.visuals().clone();
        let selected = self.open.as_ref() == Some(&row.conv) && self.view != View::Tasks;
        let h = if row.dim { 40.0 } else { 54.0 };
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());
        let p = ui.painter_at(r.expand(4.0));
        let fg = if selected {
            theme::paint_selected(&p, r, corner(r_md()), &v, side_fill, false)
        } else {
            if resp.hovered() || resp.has_focus() {
                p.rect_filled(r, corner(r_md()), v.widgets.hovered.weak_bg_fill);
            }
            if row.dim { v.weak_text_color() } else { v.text_color() }
        };
        let weak = if selected { fg.gamma_multiply(0.75) } else { v.weak_text_color() };
        let face = if row.dim { 26.0 } else { 34.0 };
        let top = r.top() + (h - face) / 2.0;
        match row.faces.as_slice() {
            [] => person_face(ui, Rect::from_min_size(Pos2::new(r.left() + 7.0, top), Vec2::splat(face)), &self.me()),
            [one] => self.faces.small(ui, Rect::from_min_size(Pos2::new(r.left() + 7.0, top), Vec2::splat(face)), *one),
            [a, b, ..] => {
                let small = face * 0.72;
                self.faces.small(ui, Rect::from_min_size(Pos2::new(r.left() + 7.0, top), Vec2::splat(small)), *a);
                self.faces.small(ui, Rect::from_min_size(Pos2::new(r.left() + 7.0 + face - small, top + face - small), Vec2::splat(small)), *b);
            }
        }
        let x = r.left() + face + 16.0;
        let right = r.right() - 8.0;
        let mut name_right = right;
        if row.at > 0 {
            let t = p.layout_no_wrap(when(row.at, self.now()), ui_font(11.5), weak);
            name_right = right - t.size().x - 6.0;
            p.galley(Pos2::new(right - t.size().x, r.top() + 9.0), t, weak);
        }
        let line1_y = if row.dim { r.center().y - 8.0 } else { r.top() + 7.0 };
        let name = p.layout_no_wrap(row.name.clone(), ui_font(14.0), fg);
        let name_w = name.size().x.min(name_right - x);
        p.with_clip_rect(Rect::from_min_max(Pos2::new(x, r.top()), Pos2::new(x + name_w, r.bottom()))).galley(Pos2::new(x, line1_y), name.clone(), fg);
        if name_w + 8.0 < name_right - x && !row.title.is_empty() {
            let tx = x + name_w + 7.0;
            let title = p.layout_no_wrap(row.title.clone(), ui_font(12.0), weak);
            p.with_clip_rect(Rect::from_min_max(Pos2::new(tx, r.top()), Pos2::new(name_right, r.bottom()))).galley(Pos2::new(tx, line1_y + 2.0), title, weak);
        }
        if !row.dim {
            let mut text_right = right;
            if row.unread > 0 {
                let accent = v.selection.bg_fill;
                let n = p.layout_no_wrap(row.unread.min(99).to_string(), ui_font(11.0), theme::StatusColors::on(accent));
                let w = (n.size().x + 12.0).max(20.0);
                let pill = Rect::from_min_size(Pos2::new(right - w, r.top() + 29.0), Vec2::new(w, 18.0));
                p.rect_filled(pill, 9.0, accent);
                p.galley(pill.center() - n.size() / 2.0, n, theme::StatusColors::on(accent));
                text_right = pill.left() - 6.0;
            }
            let (text, color) = if row.writing {
                ("Writing…".to_string(), v.selection.bg_fill)
            } else if row.preview.is_empty() {
                ("No messages yet".to_string(), weak)
            } else {
                (row.preview.clone(), weak)
            };
            let color = if row.writing && selected { fg } else { color };
            let g = p.layout_no_wrap(text, ui_font(12.5), if row.unread > 0 { fg } else { color });
            p.with_clip_rect(Rect::from_min_max(Pos2::new(x, r.top()), Pos2::new(text_right, r.bottom()))).galley(Pos2::new(x, r.top() + 30.0), g, color);
        }
        let mut label = if row.title.is_empty() { row.name.clone() } else { format!("{}, {}", row.name, row.title) };
        if row.unread > 0 {
            label.push_str(&format!(", {} unread", row.unread));
        }
        if row.writing {
            label.push_str(", writing");
        }
        let resp = resp.role(egui::accesskit::Role::ListItem, label).selected(selected);
        if resp.clicked() {
            self.open_conv(row.conv.clone());
        }
        resp.context_menu(|ui| match &row.conv {
            Conv::Chat(id) if row.dim => {
                if ui.button("Restore").clicked() {
                    if self.settings.desk.restore(id) {
                        self.save();
                    }
                    ui.close();
                }
                if ui.button("Delete…").clicked() {
                    self.delete = Some((id.clone(), windows::WinState::new(86, Vec2::new(400.0, 170.0))));
                    ui.close();
                }
            }
            Conv::Chat(id) => {
                if ui.button("Preferences…").clicked() {
                    self.open_conv(row.conv.clone());
                    self.open_prefs(Page::Rivet);
                    ui.close();
                }
                ui.separator();
                if ui.button("Archive…").clicked() {
                    self.ask_archive(id.clone());
                    ui.close();
                }
            }
            Conv::Room(id) => {
                if ui.button("Room Settings…").clicked() {
                    self.open_room_window(Some(id.clone()));
                    ui.close();
                }
                ui.separator();
                if ui.button("Delete Room…").clicked() {
                    self.delete_room = Some((id.clone(), windows::WinState::new(87, Vec2::new(400.0, 160.0))));
                    ui.close();
                }
            }
            Conv::Side(_) => {}
        });
    }

    /// The first run: who you are, and the first Rivet, made in Add a Rivet.
    fn welcome(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let accent = v.selection.bg_fill;
        let fallback = crate::profile::system_name();
        ui.add_space((ui.available_height() * 0.22).max(24.0));
        ui.vertical_centered(|ui| {
            ui.set_max_width(420.0);
            ui.label(RichText::new("Welcome to Riveting").font(ui_font(22.0)).color(v.strong_text_color()));
            ui.add_space(6.0);
            ui.add(egui::Label::new(RichText::new("Rivets are helpers you chat with. They answer through Claude, Codex or Grok on this computer, with your own sign-in.").color(v.weak_text_color())).wrap());
            ui.add_space(18.0);
            ui.label(RichText::new("What should your Rivets call you?").strong());
            ui.add_space(4.0);
            let hint = self.settings.profile.address();
            ui.add(egui::TextEdit::singleline(&mut self.settings.profile.call_me).hint_text(hint).desired_width(260.0)).accessible_name("What Rivets call you");
            if self.settings.profile.name.trim().is_empty() && !fallback.is_empty() {
                ui.label(RichText::new(format!("Your lines show as {fallback}. Change it in Preferences, Profile.")).small().color(v.weak_text_color()));
            }
            ui.add_space(18.0);
            if ui.add(egui::Button::new(RichText::new("Add Your First Rivet…").color(theme::StatusColors::on(accent))).fill(accent)).clicked() {
                self.save();
                self.add = Some(Draft::new(&self.settings.desk));
            }
        });
    }

    fn empty(ui: &mut egui::Ui, text: &str) {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.add(egui::Label::new(RichText::new(text).size(14.0).color(ui.visuals().weak_text_color())).wrap());
        });
    }

    /// The open chat or room: its lines, a Rivet messaging another as a line that opens in
    /// place, and the composer.
    fn conversation(&mut self, ui: &mut egui::Ui) {
        if self.settings.desk.rivets.is_empty() && self.settings.desk.rooms.is_empty() {
            self.welcome(ui);
            return;
        }
        let Some(conv) = self.open.clone() else {
            Self::empty(ui, "Open a Rivet or a room in the sidebar.");
            return;
        };
        let archived = match &conv {
            Conv::Chat(id) => self.settings.desk.rivet(id).filter(|r| r.archived).map(|r| (r.id.clone(), r.name.clone())),
            _ => None,
        };
        egui::Panel::bottom("riveting-composer").show_separator_line(false).frame(egui::Frame::NONE.inner_margin(egui::Margin { left: 0, right: 0, top: 10, bottom: 0 })).show(ui, |ui| match &archived {
            Some((id, name)) => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{name} is archived. Restore it to write to it.")).color(ui.visuals().weak_text_color()));
                    if ui.button("Restore").clicked() && self.settings.desk.restore(id) {
                        self.save();
                    }
                });
            }
            None => {
                if let Conv::Chat(id) = &conv
                    && let Some((why, p)) = self.provider_off(id)
                {
                    let warn = theme::status(ui.ctx()).warning;
                    egui::Frame::NONE.stroke(Stroke::new(1.0, warn)).corner_radius(corner(8)).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(egui::Label::new(why).wrap());
                        ui.horizontal(|ui| {
                            if ui.button(format!("Turn {} On", crate::providers::label(p))).clicked() {
                                self.settings.providers.off.remove(crate::providers::id(p));
                                self.save();
                            }
                            if ui.button("Choose Another Provider…").clicked() {
                                self.selected = Some(id.clone());
                                self.open_prefs(Page::Rivet);
                            }
                        });
                    });
                    ui.add_space(8.0);
                }
                self.composer(ui, &conv);
            }
        });
        let lines = self.settings.desk.lines(&conv).to_vec();
        if lines.is_empty() {
            let text = match &conv {
                Conv::Chat(id) => match self.settings.desk.rivet(id) {
                    Some(r) if r.archived => format!("You and {} have no messages.", r.name),
                    Some(r) => format!("Nothing here yet. Say what {} is for.", r.name),
                    None => String::new(),
                },
                _ => "Nothing here yet. Name a Rivet with @, or write @everyone and the lead will split it.".into(),
            };
            Self::empty(ui, &text);
            return;
        }
        let asking = self.form.as_ref().filter(|f| matches!(f.kind, FormKind::Token(_))).map(|f| f.rivet.clone());
        let key = conv.key();
        let now = self.now();
        let jump = std::mem::take(&mut self.jump);
        let out = egui::ScrollArea::vertical().id_salt(("conversation", key.clone())).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(760.0));
            let mut shown_day = None;
            for (i, line) in lines.iter().enumerate() {
                if line.at > 0 && line.state != LineState::Working {
                    let d = day(line.at, now);
                    if shown_day.as_ref() != Some(&d) {
                        day_rule(ui, &d);
                        shown_day = Some(d);
                    }
                }
                if line.speaker.is_empty() {
                    ui.add_space(10.0);
                    if line.aside.is_some() {
                        self.aside(ui, &conv, i, line);
                        continue;
                    }
                    let color = if line.state == LineState::Note { ui.visuals().weak_text_color() } else { theme::status(ui.ctx()).danger };
                    ui.horizontal(|ui| {
                        ui.add_space(48.0);
                        ui.add(egui::Label::new(RichText::new(&line.text).size(13.0).italics().color(color)).wrap());
                    });
                    continue;
                }
                let found = self.found.as_ref().is_some_and(|(k, l)| *k == key && *l == i);
                let slot = ui.painter().add(egui::Shape::Noop);
                let top = ui.cursor().top();
                let follows = !found && i > 0 && lines[i - 1].speaker == line.speaker && line.at.saturating_sub(lines[i - 1].at) < 600 && (line.at == 0 || day(lines[i - 1].at, now) == day(line.at, now));
                self.said(ui, &conv, i, line, follows, 36.0, asking.as_deref());
                if found {
                    let r = Rect::from_x_y_ranges(ui.max_rect().x_range(), top - 4.0..=ui.cursor().top() + 2.0);
                    let sel = ui.visuals().selection.bg_fill;
                    ui.painter().set(slot, egui::Shape::rect_filled(r, r_md(), sel.gamma_multiply(0.18)));
                    if std::mem::take(&mut self.scroll_found) {
                        ui.scroll_to_rect(r, Some(egui::Align::Center));
                    }
                }
            }
            ui.add_space(12.0);
            if jump {
                ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
            }
        });
        let below = out.content_size.y - out.state.clamped_offset().y - out.inner_rect.height();
        if below > 120.0 {
            let r = Rect::from_center_size(Pos2::new(out.inner_rect.center().x.min(out.inner_rect.left() + 380.0), out.inner_rect.bottom() - 22.0), Vec2::new(150.0, 28.0));
            let v = ui.visuals().clone();
            let resp = ui.interact(r, egui::Id::unique(("riveting-jump", &key)), Sense::click()).on_hover_text("Scroll to the newest message").role(Role::Button, "Jump to the latest");
            let fill = if resp.hovered() { v.widgets.hovered.bg_fill } else { v.window_fill };
            ui.painter().rect(r, corner(14), fill, v.widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "↓ Jump to the latest", egui::FontId::proportional(12.5), v.text_color());
            if resp.clicked() {
                self.jump = true;
                ui.ctx().request_repaint();
            }
        }
    }

    /// One said line: the face, the name and title over the first of a run of lines, the
    /// reasoning line, and the text.
    #[allow(clippy::too_many_arguments)]
    fn said(&mut self, ui: &mut egui::Ui, conv: &Conv, i: usize, line: &Line, follows: bool, face: f32, asking: Option<&str>) {
        let rivet = self.settings.desk.by_name(&line.speaker).cloned();
        ui.add_space(if follows { 2.0 } else { 14.0 * face / 36.0 });
        let shown = ui.horizontal_top(|ui| {
            let (fr, _) = ui.allocate_exact_size(Vec2::new(face + 4.0, if follows { 4.0 } else { face + 4.0 }), Sense::hover());
            if !follows {
                let fr = Rect::from_min_size(fr.min, Vec2::splat(face));
                match &rivet {
                    Some(r) => self.faces.small(ui, fr, r.face.color),
                    None => person_face(ui, fr, &self.me()),
                }
            }
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                if !follows {
                    ui.horizontal(|ui| {
                        let who = if line.speaker == PERSON { self.settings.profile.name() } else { line.speaker.clone() };
                        ui.label(RichText::new(who).font(ui_font(14.0 * face.max(30.0) / 36.0)).color(ui.visuals().strong_text_color()));
                        let lead = matches!(conv, Conv::Room(id) if rivet.as_ref().is_some_and(|r| self.settings.desk.room(id).and_then(|room| room.lead.as_deref()) == Some(r.id.as_str())));
                        let what = match &rivet {
                            Some(r) if r.archived => format!("{}, archived", r.title),
                            Some(r) if lead => format!("{}, lead", r.title),
                            Some(r) => r.title.clone(),
                            None if line.speaker == PERSON => "You".into(),
                            None => String::new(),
                        };
                        ui.label(RichText::new(what).size(12.0).color(ui.visuals().weak_text_color()));
                        if line.at > 0 && line.state != LineState::Working {
                            ui.label(RichText::new(clock(line.at)).size(11.5).color(ui.visuals().weak_text_color()));
                        }
                    });
                }
                let working = (line.state == LineState::Working).then(|| self.team.elapsed(conv, i).unwrap_or(0));
                self.reasoning_line(ui, conv, i, line, working, asking.is_some() && asking == rivet.as_ref().map(|r| r.id.as_str()));
                if !line.text.is_empty() {
                    let failed = (line.state == LineState::Failed).then(|| theme::status(ui.ctx()).danger);
                    markdown::show(ui, &line.text, 14.0, failed);
                }
                let last = !matches!(conv, Conv::Side(_)) && self.settings.desk.lines(conv).len() == i + 1;
                if line.state == LineState::Failed && last && !self.team.busy_in(conv) && self.settings.desk.last_ask(conv).is_some() && ui.button("Try Again").on_hover_text("Send your last message again").clicked() {
                    self.retry = true;
                }
            });
        });
        if line.state == LineState::Working || line.text.is_empty() || !ui.rect_contains_pointer(shown.response.rect) {
            return;
        }
        let v = ui.visuals().clone();
        let key = (conv.key(), i);
        let now = ui.input(|inp| inp.time);
        let copied = self.copied.as_ref().is_some_and(|(k, t)| *k == key && now - t < 1.5);
        if copied {
            ui.ctx().request_repaint_after(Duration::from_millis(300));
        }
        let galley = ui.painter().layout_no_wrap(if copied { "Copied" } else { "Copy" }.into(), egui::FontId::proportional(12.0), v.text_color());
        let r = Rect::from_min_size(Pos2::new(shown.response.rect.right() - galley.size().x - 16.0, shown.response.rect.top()), galley.size() + Vec2::new(16.0, 8.0));
        let resp = ui.interact(r, egui::Id::unique(("riveting-copy", &key)), Sense::click()).on_hover_text("Copy this message").role(Role::Button, "Copy");
        let fill = if resp.hovered() { v.widgets.hovered.bg_fill } else { v.widgets.inactive.bg_fill };
        ui.painter().rect(r, corner(6), fill, v.widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);
        ui.painter().galley(r.min + Vec2::new(8.0, 4.0), galley, v.text_color());
        if resp.clicked() {
            ui.ctx().copy_text(line.text.clone());
            self.copied = Some((key, now));
        }
    }

    /// "Nova messaged Kai": a line that opens, in place, what the two said to each other from
    /// there until the next time Nova messaged Kai in this chat.
    fn aside(&mut self, ui: &mut egui::Ui, conv: &Conv, i: usize, line: &Line) {
        let Some(aside) = line.aside.clone() else { return };
        let desk = &self.settings.desk;
        let Some(side) = desk.side(&aside.side).cloned() else { return };
        let names = (desk.rivet(&side.from).map(|r| r.name.clone()).unwrap_or_default(), desk.rivet(&side.to).map(|r| r.name.clone()).unwrap_or_default());
        let end = desk.lines(conv).iter().skip(i + 1).filter_map(|l| l.aside.as_ref()).find(|a| a.side == aside.side).map(|a| a.from).unwrap_or(side.lines.len());
        let key = (conv.key(), i);
        let open = self.open_asides.contains(&key);
        let answering = side.lines[aside.from.min(side.lines.len())..end.min(side.lines.len())].iter().any(|l| l.state == LineState::Working);
        let weak = ui.visuals().weak_text_color();
        let mut label = format!("{} {} messaged {}", if open { "▾" } else { "▸" }, names.0, names.1);
        if answering {
            label.push_str(&format!(". {} is answering", names.1));
        } else if line.at > 0 {
            label.push_str(&format!("  {}", when(line.at, self.now())));
        }
        let resp = ui.horizontal(|ui| {
            ui.add_space(48.0);
            ui.add(egui::Label::new(RichText::new(label).size(13.0).color(weak)).sense(Sense::click()))
        });
        let tip = if open { format!("Hide what {} and {} said", names.0, names.1) } else { format!("Show what {} and {} said", names.0, names.1) };
        let resp = resp.inner.on_hover_text(tip).role(Role::Button, format!("{} messaged {}", names.0, names.1)).selected(open);
        if resp.clicked() {
            if open {
                self.open_asides.remove(&key);
            } else {
                self.open_asides.insert(key);
            }
        }
        if !open {
            return;
        }
        let side_conv = Conv::Side(side.id.clone());
        let shown = ui.horizontal(|ui| {
            ui.add_space(52.0);
            egui::Frame::NONE.inner_margin(egui::Margin { left: 12, right: 0, top: 0, bottom: 6 }).show(ui, |ui| {
                ui.vertical(|ui| {
                    for j in aside.from..end.min(side.lines.len()) {
                        let l = &side.lines[j];
                        let follows = j > aside.from && side.lines[j - 1].speaker == l.speaker;
                        self.said(ui, &side_conv, j, l, follows, 24.0, None);
                    }
                });
            })
        });
        let r = shown.inner.response.rect;
        ui.painter().line_segment([Pos2::new(r.left() + 1.0, r.top() + 4.0), Pos2::new(r.left() + 1.0, r.bottom() - 6.0)], Stroke::new(2.0, mix(weak, ui.visuals().extreme_bg_color, 0.5)));
    }

    /// The collapsed line above an answer: how long it took, and what the engine thought on
    /// the way when it said. Click to open the reasoning. While answering, it counts up.
    fn reasoning_line(&mut self, ui: &mut egui::Ui, conv: &Conv, i: usize, line: &Line, working: Option<u64>, asking: bool) {
        let key = (conv.key(), i);
        let open = self.open_reasoning.contains(&key);
        let has = !line.reasoning.trim().is_empty();
        let label = match working {
            Some(_) if asking => "Waiting for a token".to_string(),
            Some(s) if has => format!("Thinking, {}", duration(s)),
            Some(s) => format!("Working, {}", duration(s)),
            None if has => format!("Thought for {}", duration(line.secs as u64)),
            None => return,
        };
        let weak = ui.visuals().weak_text_color();
        let arrow = if !has {
            ""
        } else if open {
            "▾ "
        } else {
            "▸ "
        };
        let resp = ui
            .horizontal(|ui| {
                let resp = ui.add(egui::Label::new(RichText::new(format!("{arrow}{label}")).size(12.5).color(weak)).sense(if has { Sense::click() } else { Sense::hover() }));
                if working.is_some() && line.text.is_empty() {
                    typing(ui, weak);
                }
                resp
            })
            .inner;
        if has {
            let resp = resp.on_hover_text(if open { "Hide the reasoning" } else { "Show the reasoning" }).role(Role::Button, label.clone()).selected(open);
            if resp.clicked() {
                if open {
                    self.open_reasoning.remove(&key);
                } else {
                    self.open_reasoning.insert(key);
                }
            }
        }
        if has && open {
            let shown = egui::Frame::NONE.inner_margin(egui::Margin { left: 10, right: 0, top: 2, bottom: 4 }).show(ui, |ui| {
                ui.add(egui::Label::new(RichText::new(line.reasoning.trim()).size(13.0).italics().color(weak)).wrap());
            });
            let r = shown.response.rect;
            ui.painter().line_segment([Pos2::new(r.left() + 1.0, r.top() + 2.0), Pos2::new(r.left() + 1.0, r.bottom() - 4.0)], Stroke::new(2.0, mix(weak, ui.visuals().extreme_bg_color, 0.5)));
        }
    }

    /// One field: Enter sends, Shift+Enter adds a line. While a Rivet answers here, the button
    /// is Stop.
    fn composer(&mut self, ui: &mut egui::Ui, conv: &Conv) {
        let busy = self.team.busy_in(conv);
        let v = ui.visuals().clone();
        let hint = match conv {
            Conv::Chat(id) => format!("Message {}", self.settings.desk.rivet(id).map(|r| r.name.as_str()).unwrap_or("this Rivet")),
            _ => "Message the room. The lead answers, or name a Rivet with @.".to_string(),
        };
        let mut send = false;
        ui.horizontal(|ui| {
            let button_w = 84.0;
            let field_w = ui.available_width() - button_w - 12.0;
            let fill = mix(v.window_fill, v.extreme_bg_color, 0.35);
            let frame = if theme::retro() { egui::Frame::NONE.fill(fill).stroke(Stroke::new(1.5, theme::retro_line(&v))).corner_radius(r_button()) } else { egui::Frame::NONE.fill(fill).stroke(v.widgets.noninteractive.bg_stroke).corner_radius(r_md()) };
            let last = self.settings.desk.last_ask(conv).map(str::to_string);
            let focus = std::mem::take(&mut self.focus_composer);
            let text = self.composers.entry(conv.key()).or_default();
            frame.inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt(("composer-scroll", conv.key())).max_height(ui_font(14.0).size * 9.0).stick_to_bottom(true).show(ui, |ui| {
                    let edit = egui::TextEdit::multiline(text).id_salt(("composer", conv.key())).hint_text(hint).frame(egui::Frame::NONE).desired_rows(2).desired_width(field_w - 20.0).return_key(Some(egui::KeyboardShortcut::new(egui::Modifiers::SHIFT, egui::Key::Enter))).font(ui_font(14.0));
                    let mut out = edit.show(ui);
                    let resp = (*out.response).clone().accessible_name("Message");
                    if focus {
                        resp.request_focus();
                    }
                    if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift) {
                        send = true;
                    }
                    if resp.has_focus()
                        && text.is_empty()
                        && ui.input(|i| i.key_pressed(egui::Key::ArrowUp) && i.modifiers.is_none())
                        && let Some(last) = last
                    {
                        *text = last;
                        let end = egui::text::CCursor::new(text.chars().count());
                        out.state.cursor.set_char_range(Some(egui::text::CCursorRange::one(end)));
                        out.state.store(ui.ctx(), resp.id);
                    }
                });
            });
            let ready = !text.trim().is_empty();
            ui.allocate_ui_with_layout(Vec2::new(button_w, 34.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if busy {
                    let tip = "Stop every Rivet answering here";
                    if rivet_look::widgets::danger_button(ui, "Stop").on_hover_text(tip).clicked() {
                        self.stop_open();
                    }
                } else {
                    let accent = v.selection.bg_fill;
                    let b = egui::Button::new(RichText::new("Send").color(theme::StatusColors::on(accent))).fill(accent).min_size(Vec2::new(button_w, 30.0));
                    if ui.add_enabled(ready, b).clicked() {
                        send = true;
                    }
                }
            });
        });
        if send {
            self.send();
        }
    }

    /// The secure form for a token, or what to install. The token goes to the engine once.
    fn form_window(&mut self, ctx: &egui::Context) {
        let Some(mut f) = self.form.take() else { return };
        let name = self.settings.desk.rivets.iter().find(|r| r.id == f.rivet).map(|r| r.name.clone()).unwrap_or_default();
        let title = match &f.kind {
            FormKind::Token(ask) => format!("{} needs a token", ask.engine),
            FormKind::Install(Some(p)) => format!("{} isn't installed", p.name()),
            FormKind::Install(None) => "No provider is installed".to_string(),
        };
        let chrome = windows::Chrome { title, icon: None, close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let accent = ctx.global_style().visuals.selection.bg_fill;
        let mut give = false;
        let mut cancel = false;
        let mut win = std::mem::replace(&mut f.win, windows::WinState::new(0, Vec2::ZERO));
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(380.0, 170.0), |ui| {
            let weak = ui.visuals().weak_text_color();
            match &f.kind {
                FormKind::Token(ask) => {
                    ui.add(egui::Label::new(format!("{name} can't answer until {} has a token.", ask.engine)).wrap());
                    ui.add_space(8.0);
                    let field = egui::TextEdit::singleline(&mut f.value).id(egui::Id::unique(TOKEN_FIELD)).password(true).hint_text("Paste the token").desired_width(f32::INFINITY);
                    let resp = ui.add(field).accessible_name("Token");
                    if !self.checking && resp.ctx.memory(|m| m.focused().is_none()) {
                        resp.request_focus();
                    }
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !f.value.is_empty() {
                        give = true;
                    }
                    let keeps = ask.id == "login" && provider_view::by_label(&ask.engine).is_some();
                    if keeps {
                        ui.checkbox(&mut f.remember, "Remember this key");
                    }
                    let note = if f.remember { format!("It goes to {} and into your system keyring, nowhere else.", ask.engine) } else { format!("It goes to {} for this session and isn't saved.", ask.engine) };
                    ui.add(egui::Label::new(RichText::new(note).small().color(weak)).wrap());
                    ui.add_space(10.0);
                    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let b = egui::Button::new(RichText::new("Use Token").color(theme::StatusColors::on(accent))).fill(accent);
                        if ui.add_enabled(!f.value.is_empty(), b).clicked() {
                            give = true;
                        }
                        if ui.button("Cancel").clicked() {
                            cancel = true;
                        }
                    });
                }
                FormKind::Install(engine) => {
                    ui.add(egui::Label::new(talk::install_sentence(*engine)).wrap());
                    ui.add_space(12.0);
                    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            cancel = true;
                        }
                    });
                }
            }
        });
        f.win = win;
        if shown.open && !give && !cancel {
            self.form = Some(f);
            return;
        }
        // The field's own copy, for undo, goes with the form.
        egui::text_edit::TextEditState::default().store(ctx, egui::Id::unique(TOKEN_FIELD));
        let mut value = std::mem::take(&mut f.value);
        if !matches!(f.kind, FormKind::Token(_)) || self.checking {
            return;
        }
        if give {
            if f.remember
                && let FormKind::Token(ask) = &f.kind
                && let Some(p) = provider_view::by_label(&ask.engine)
            {
                if let Err(e) = self.keys.save(p, &value) {
                    self.note = Some(e);
                }
                self.tried_keys.insert(f.rivet.clone());
                self.refresh_status();
            }
            self.team.give(&f.rivet, Token::new(value));
            return;
        }
        // Overwrite the typed bytes before the string is freed.
        let mut bytes = std::mem::take(&mut value).into_bytes();
        bytes.fill(0);
        let pick = self.pick();
        self.team.forget(&mut self.settings.desk, &f.rivet, &pick);
        self.save();
    }

    fn board(&mut self, ui: &mut egui::Ui) {
        let desk = &self.settings.desk;
        if desk.tasks.is_empty() && desk.visible().next().is_none() {
            Self::empty(ui, "No tasks yet. Add a Rivet, and the work it takes on shows here.");
            return;
        }
        // The conversations that have cards, for the filter, by key and name.
        let mut convs: Vec<(String, String)> = Vec::new();
        for t in &desk.tasks {
            if t.conv.is_empty() || convs.iter().any(|(k, _)| *k == t.conv) {
                continue;
            }
            let name = Conv::parse(&t.conv).map(|c| desk.title(&c)).filter(|n| !n.is_empty());
            if let Some(name) = name {
                convs.push((t.conv.clone(), name));
            }
        }
        if self.board_filter.as_ref().is_some_and(|f| !convs.iter().any(|(k, _)| k == f)) {
            self.board_filter = None;
        }
        let tasks: Vec<Task> = desk.tasks.iter().filter(|t| self.board_filter.as_ref().is_none_or(|f| *f == t.conv)).cloned().collect();
        if convs.len() > 1 {
            let shown = self.board_filter.as_ref().and_then(|f| convs.iter().find(|(k, _)| k == f)).map(|(_, n)| n.clone()).unwrap_or_else(|| "Every conversation".into());
            ui.horizontal(|ui| {
                ui.label("Show cards from");
                egui::ComboBox::from_id_salt("board-filter").selected_text(shown).width(220.0).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.board_filter, None, "Every conversation");
                    for (k, n) in &convs {
                        ui.selectable_value(&mut self.board_filter, Some(k.clone()), n);
                    }
                });
            });
            ui.add_space(12.0);
        }
        let gap = 16.0;
        let cols = TaskState::ALL.len() as f32;
        let w = ((ui.available_width() - gap * (cols - 1.0)) / cols).max(150.0);
        let retro = theme::retro();
        egui::ScrollArea::both().id_salt("board").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (i, state) in TaskState::ALL.into_iter().enumerate() {
                    let here: Vec<&Task> = tasks.iter().filter(|t| t.state == state).collect();
                    ui.vertical(|ui| {
                        ui.set_width(w);
                        ui.spacing_mut().item_spacing.y = 10.0;
                        ui.horizontal(|ui| {
                            if retro {
                                let fill = if state == TaskState::NeedsYou { theme::status(ui.ctx()).warning } else { rivet_look::style::drawn(ui.ctx()).bold(i) };
                                ink::tag_heading(ui, state.label(), 12.0, fill, i);
                            } else {
                                ui.label(RichText::new(state.label()).font(ui_font(14.0)).color(ui.visuals().strong_text_color()));
                            }
                            ui.label(RichText::new(here.len().to_string()).size(12.0).color(ui.visuals().weak_text_color()));
                        });
                        if here.is_empty() {
                            ui.label(RichText::new("No tasks here.").size(12.5).color(ui.visuals().weak_text_color()));
                        }
                        for t in here {
                            self.card(ui, t, w);
                        }
                    });
                }
            });
        });
    }

    /// One task: its title, and the Rivet doing it with that Rivet's face. A sticker in Retro.
    fn card(&mut self, ui: &mut egui::Ui, t: &Task, w: f32) {
        let v = ui.visuals().clone();
        let retro = theme::retro();
        let pad = 12.0;
        let title = ui.painter().layout(t.title.clone(), ui_font(14.0), v.strong_text_color(), w - 2.0 * pad);
        let h = pad + title.size().y + 10.0 + 22.0 + pad;
        let (r, resp) = ui.allocate_exact_size(Vec2::new(w - if retro { 4.0 } else { 0.0 }, h), Sense::hover());
        let p = ui.painter();
        let fill = mix(v.window_fill, v.extreme_bg_color, 0.25);
        if retro {
            ink::sticker(p, r, &ink::Sticker { fill, ink: theme::retro_line(&v), shadow: theme::retro_ink(&v), radius: r_button() as f32, tilt: 0.0, lift: 3.0, line: 1.5 });
        } else {
            p.rect(r, r_md(), fill, v.widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);
        }
        if t.state == TaskState::NeedsYou {
            let warn = theme::status(ui.ctx()).warning;
            p.line_segment([Pos2::new(r.left() + 1.5, r.top() + 8.0), Pos2::new(r.left() + 1.5, r.bottom() - 8.0)], Stroke::new(3.0, warn));
        }
        p.galley(r.min + Vec2::splat(pad), title, v.strong_text_color());
        let row_y = r.bottom() - pad - 22.0;
        match self.settings.desk.by_name(&t.rivet).map(|x| x.face.color) {
            Some(c) => self.faces.small(ui, Rect::from_min_size(Pos2::new(r.left() + pad, row_y), Vec2::splat(22.0)), c),
            None => person_face(ui, Rect::from_min_size(Pos2::new(r.left() + pad, row_y), Vec2::splat(22.0)), &self.me()),
        }
        ui.painter().text(Pos2::new(r.left() + pad + 30.0, row_y + 11.0), Align2::LEFT_CENTER, &t.rivet, ui_font(12.5), v.text_color());
        resp.role(egui::accesskit::Role::ListItem, format!("{}, {}, {}", t.title, t.rivet, t.state.label()));
    }

    fn archive_window(&mut self, ctx: &egui::Context) {
        let Some((id, mut win)) = self.archive.take() else { return };
        let Some(name) = self.settings.desk.rivets.iter().find(|r| r.id == id && !r.archived).map(|r| r.name.clone()) else { return };
        let mut body = format!("{name} leaves the sidebar. Its chat and memory are kept, and you can restore it.");
        for (room, next) in self.settings.desk.leads(&id) {
            match next {
                Some(next) => body.push_str(&format!(" {next} leads {room} instead.")),
                None => body.push_str(&format!(" {room} has no one else to lead it.")),
            }
        }
        let chrome = windows::Chrome { title: format!("Archive {name}?"), icon: None, close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let mut go = false;
        let mut keep = false;
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(360.0, 140.0), |ui| {
            ui.add(egui::Label::new(body).wrap());
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if rivet_look::widgets::danger_button(ui, "Archive").clicked() {
                    go = true;
                }
                if ui.button("Keep").clicked() {
                    keep = true;
                }
            });
        });
        if go {
            self.team.close(&mut self.settings.desk, &id);
            if self.settings.desk.archive(&id).is_some() {
                if self.open.as_ref() == Some(&Conv::Chat(id.clone())) {
                    self.open = self.settings.desk.visible().next().map(|r| Conv::Chat(r.id.clone()));
                    self.selected = self.settings.desk.visible().next().map(|r| r.id.clone());
                }
                self.save();
            }
            return;
        }
        if shown.open && !keep {
            self.archive = Some((id, win));
        }
    }

    /// Delete a Rivet, after this confirmation: its chat, its messages with other Rivets, its
    /// cards, its memory and its engine's folders.
    fn delete_window(&mut self, ctx: &egui::Context) {
        let Some((id, mut win)) = self.delete.take() else { return };
        let Some(name) = self.settings.desk.rivet(&id).map(|r| r.name.clone()) else { return };
        let chrome = windows::Chrome { title: format!("Delete {name}?"), icon: None, close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let mut go = false;
        let mut keep = false;
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(380.0, 150.0), |ui| {
            ui.add(egui::Label::new(format!("{name}'s chat, its messages with other Rivets, its cards and its memory are deleted. Rooms keep what {name} said. This can't be undone.")).wrap());
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                go = rivet_look::widgets::danger_button(ui, "Delete Rivet").clicked();
                keep = ui.button("Keep It").clicked();
            });
        });
        if go {
            if self.checking {
                return;
            }
            self.team.close(&mut self.settings.desk, &id);
            self.settings.desk.delete(&id);
            let _ = self.memories.delete(&Whose::Rivet(id.clone()));
            self.shown.remove(&Whose::Rivet(id.clone()));
            let data = settings::data_dir();
            for dir in ["engines", "rivets"] {
                let path = data.join(dir).join(&id);
                if path.exists() && std::fs::remove_dir_all(&path).is_err() {
                    self.note = Some(format!("{name} is deleted, but its folder in {dir} couldn't be removed."));
                }
            }
            if self.selected.as_deref() == Some(id.as_str()) {
                self.selected = None;
            }
            self.save();
            return;
        }
        if shown.open && !keep {
            self.delete = Some((id, win));
        }
    }

    /// New Room, or Room Settings: the name, who is in it, and who leads it.
    fn room_window(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.room_win.take() else { return };
        let title = if d.id.is_some() { "Room Settings" } else { "New Room" };
        let chrome = windows::Chrome { title: title.into(), icon: self.icon(ctx, if d.id.is_some() { "preferences-system-symbolic" } else { "list-add-symbolic" }), close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let accent = ctx.global_style().visuals.selection.bg_fill;
        let rivets: Vec<(String, String, String)> = self.settings.desk.visible().map(|r| (r.id.clone(), r.name.clone(), r.title.clone())).collect();
        let mut submit = false;
        let mut cancel = false;
        let mut delete = false;
        let mut win = std::mem::replace(&mut d.win, windows::WinState::new(0, Vec2::ZERO));
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(420.0, 320.0), |ui| {
            let weak = ui.visuals().weak_text_color();
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            ui.horizontal(|ui| {
                ui.label("Name");
                ui.add(egui::TextEdit::singleline(&mut d.edit.name).hint_text("What the room is for").desired_width(f32::INFINITY)).accessible_name("Name");
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Rivets in the room").strong());
            egui::ScrollArea::vertical().id_salt("room-members").max_height(150.0).show(ui, |ui| {
                for (id, name, title) in &rivets {
                    let mut on = d.edit.members.contains(id);
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut on, name.as_str()).changed() {
                            if on {
                                d.edit.members.push(id.clone());
                            } else {
                                d.edit.members.retain(|m| m != id);
                            }
                        }
                        ui.label(RichText::new(title).color(weak));
                    });
                }
            });
            let chosen: Vec<&(String, String, String)> = rivets.iter().filter(|(id, _, _)| d.edit.members.contains(id)).collect();
            if d.edit.lead.as_ref().is_none_or(|l| !d.edit.members.contains(l)) {
                d.edit.lead = chosen.first().map(|(id, _, _)| id.clone());
            }
            ui.horizontal(|ui| {
                ui.label("Lead");
                let shown = chosen.iter().find(|(id, _, _)| Some(id) == d.edit.lead.as_ref()).map(|(_, n, _)| n.clone()).unwrap_or_else(|| "Pick Rivets first".into());
                ui.add_enabled_ui(!chosen.is_empty(), |ui| {
                    egui::ComboBox::from_id_salt("room-lead").selected_text(shown).width(200.0).show_ui(ui, |ui| {
                        for (id, name, _) in &chosen {
                            ui.selectable_value(&mut d.edit.lead, Some(id.clone()), name);
                        }
                    });
                });
            });
            ui.add(egui::Label::new(RichText::new("The lead answers a message that names no one, and splits the work.").small().color(weak)).wrap());
            if !d.error.is_empty() {
                ui.label(RichText::new(&d.error).color(theme::status(ui.ctx()).danger));
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if d.id.is_some() && rivet_look::widgets::danger_button(ui, "Delete Room…").clicked() {
                    delete = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let b = egui::Button::new(RichText::new(if d.id.is_some() { "Save" } else { "Make Room" }).color(theme::StatusColors::on(accent))).fill(accent);
                    if ui.add(b).clicked() {
                        submit = true;
                    }
                    if ui.button("Cancel").clicked() {
                        cancel = true;
                    }
                });
            });
        });
        d.win = win;
        if delete {
            self.delete_room = d.id.clone().map(|id| (id, windows::WinState::new(87, Vec2::new(400.0, 160.0))));
            return;
        }
        if submit {
            let done = match &d.id {
                Some(id) => self.settings.desk.edit_room(id, d.edit.clone()).map(|()| id.clone()),
                None => self.settings.desk.add_room(d.edit.clone()),
            };
            match done {
                Ok(id) => {
                    self.open_conv(Conv::Room(id));
                    self.save();
                    return;
                }
                Err(e) => d.error = e,
            }
        }
        if shown.open && !cancel {
            self.room_win = Some(d);
        }
    }

    fn delete_room_window(&mut self, ctx: &egui::Context) {
        let Some((id, mut win)) = self.delete_room.take() else { return };
        let Some(name) = self.settings.desk.room(&id).map(|r| r.name.clone()) else { return };
        let chrome = windows::Chrome { title: format!("Delete {name}?"), icon: None, close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let mut go = false;
        let mut keep = false;
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(380.0, 150.0), |ui| {
            ui.add(egui::Label::new("Everything said in the room and its memory are deleted. Its cards stay on the board, and each Rivet keeps its chat. This can't be undone.").wrap());
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                go = rivet_look::widgets::danger_button(ui, "Delete Room").clicked();
                keep = ui.button("Keep It").clicked();
            });
        });
        if go {
            if self.checking {
                return;
            }
            let conv = Conv::Room(id.clone());
            self.team.stop(&mut self.settings.desk, Some(&conv));
            self.settings.desk.delete_room(&id);
            let _ = self.memories.delete(&Whose::Room(id.clone()));
            self.shown.remove(&Whose::Room(id));
            self.save();
            return;
        }
        if shown.open && !keep {
            self.delete_room = Some((id, win));
        }
    }
}

/// "Nova", "Nova and Ada", "Nova, Ada and Milo".
fn and_list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// When a line was said, as the sidebar and the conversation show it, the way Rivet Mail's
/// list does: the time today, the day this week, else the date.
fn when(at: u64, now: u64) -> String {
    use chrono::{Datelike, Local, TimeZone};
    let (Some(d), Some(now)) = (Local.timestamp_opt(at as i64, 0).single(), Local.timestamp_opt(now as i64, 0).single()) else { return String::new() };
    if d.date_naive() == now.date_naive() {
        d.format("%H:%M").to_string()
    } else if (now.date_naive() - d.date_naive()).num_days() < 7 {
        d.format("%a").to_string()
    } else if d.year() == now.year() {
        d.format("%b %-d").to_string()
    } else {
        d.format("%b %-d, %Y").to_string()
    }
}

/// Three dots that rise in turn while a Rivet is writing and nothing has come yet. Screenshot
/// runs draw them at their first frame.
fn typing(ui: &mut egui::Ui, color: Color32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(26.0, 12.0), Sense::hover());
    let t = ui.input(|i| i.time) as f32;
    for k in 0..3 {
        let phase = (t * 5.0 - k as f32 * 0.9).sin().max(0.0);
        let c = Pos2::new(r.left() + 5.0 + k as f32 * 8.0, r.center().y + 1.0 - phase * 3.0);
        ui.painter().circle_filled(c, 2.4, color.gamma_multiply(0.55 + 0.45 * phase));
    }
    ui.ctx().request_repaint_after(Duration::from_millis(50));
}

/// The time of a line in the conversation; the day is on the rule above it.
fn clock(at: u64) -> String {
    use chrono::{Local, TimeZone};
    Local.timestamp_opt(at as i64, 0).single().map(|d| d.format("%H:%M").to_string()).unwrap_or_default()
}

/// The day a line was said, for the rule between days: Today, Yesterday, the weekday this
/// week, else the date.
fn day(at: u64, now: u64) -> String {
    use chrono::{Datelike, Local, TimeZone};
    let (Some(d), Some(now)) = (Local.timestamp_opt(at as i64, 0).single(), Local.timestamp_opt(now as i64, 0).single()) else { return String::new() };
    match (now.date_naive() - d.date_naive()).num_days() {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        2..7 => d.format("%A").to_string(),
        _ if d.year() == now.year() => d.format("%A, %B %-d").to_string(),
        _ => d.format("%B %-d, %Y").to_string(),
    }
}

/// A thin rule across the conversation with the day in the middle.
fn day_rule(ui: &mut egui::Ui, text: &str) {
    ui.add_space(14.0);
    let weak = ui.visuals().weak_text_color();
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::hover());
    let galley = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(11.5), weak);
    let half = galley.size().x / 2.0 + 10.0;
    let line = Stroke::new(1.0, mix(weak, ui.visuals().extreme_bg_color, 0.6));
    ui.painter().line_segment([Pos2::new(r.left(), r.center().y), Pos2::new(r.center().x - half, r.center().y)], line);
    ui.painter().line_segment([Pos2::new(r.center().x + half, r.center().y), Pos2::new(r.right(), r.center().y)], line);
    ui.painter().galley(r.center() - galley.size() / 2.0, galley, weak);
}

/// "9 seconds", "2 minutes".
fn duration(secs: u64) -> String {
    match secs {
        1 => "1 second".into(),
        s if s < 60 => format!("{s} seconds"),
        s if s < 120 => "1 minute".into(),
        s => format!("{} minutes", s / 60),
    }
}

/// The person's own face: the letter of their name on their color, no mascot.
fn person_face(ui: &egui::Ui, r: Rect, me: &(String, [u8; 3])) {
    let v = ui.visuals();
    let p = ui.painter();
    let fill = Color32::from_rgb(me.1[0], me.1[1], me.1[2]);
    if theme::retro() {
        ink::sticker(p, r, &ink::Sticker { fill, ink: theme::retro_line(v), shadow: theme::retro_ink(v), radius: r_button() as f32, tilt: 0.0, lift: 2.0, line: 1.5 });
    } else {
        p.rect_filled(r, theme::r_sm(), fill);
    }
    p.text(r.center(), Align2::CENTER_CENTER, &me.0, ui_font(r.height() * 0.45), theme::StatusColors::on(fill));
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Local, TimeZone};

    fn noon(y: i32, m: u32, d: u32) -> u64 {
        Local.with_ymd_and_hms(y, m, d, 12, 0, 0).single().unwrap().timestamp() as u64
    }

    #[test]
    fn the_rule_between_days_names_the_day_the_way_people_say_it() {
        let now = noon(2026, 12, 1);
        assert_eq!(day(now - 3600, now), "Today");
        assert_eq!(day(noon(2026, 11, 30), now), "Yesterday");
        assert_eq!(day(noon(2026, 11, 27), now), "Friday");
        assert_eq!(day(noon(2026, 10, 2), now), "Friday, October 2");
        assert_eq!(day(noon(2025, 12, 25), now), "December 25, 2025");
    }
}
