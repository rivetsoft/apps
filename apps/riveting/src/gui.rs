//! The window, drawn the way Rivet Mail and Rivet Notes are: a toolbar, the sidebar, the open
//! conversation or the task board in the middle, a status bar while there's a notice, and in-app windows for Add a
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
use rivet_look::dialog::{self, Answer, Question};
use rivet_look::fonts::ui_font;
use rivet_look::icons::IconTheme;
use rivet_look::live::{Choice, LiveLook};
use rivet_look::palette::mix;
use rivet_look::theme::{self, Mode, r_button, r_lg, r_md, r_sm};
use rivet_look::{ink, toolbar, windows};

use rivet_engine::{Protocol, Token, TokenAsk};

use crate::add::Draft;
use crate::desk::{Conv, Desk, Face, Line, LineState, NewRivet, PERSON, Rivet, RoomEdit, Section, Task, TaskState};
use crate::face::Faces;
use crate::markdown;
use crate::memory::{Memories, Whose};
use crate::memory_view::{self, Shown};
use crate::prefs::{Page, Prefs};
use crate::provider_view::{self, Keys, SignIn};
use crate::settings::{self, Settings};
use crate::talk::{self, Job};
use crate::team::{self, Notice, Team};

/// The reactions the picker offers, with the names its search matches.
const REACTIONS: [(&str, &str); 16] = [
    ("👍", "thumbs up yes good"),
    ("❤", "heart love"),
    ("😂", "laugh funny"),
    ("🎉", "party celebrate"),
    ("😮", "wow surprised"),
    ("😢", "sad cry"),
    ("🙏", "thanks please"),
    ("👀", "eyes looking"),
    ("✅", "done check yes"),
    ("❌", "no cross"),
    ("🔥", "fire great"),
    ("👏", "clap applause"),
    ("🤔", "thinking hmm"),
    ("💡", "idea"),
    ("⭐", "star favorite"),
    ("👎", "thumbs down no bad"),
];

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "riveting", retro: include_str!("../data/riveting.svg"), modern: include_str!("../data/riveting-modern.svg") };

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// The open chat or room.
    Chat,
    Tasks,
    /// The memory of the open chat's Rivet, or the open room's, and the shared one, which shows
    /// alone when no chat is open.
    Memory,
    /// Every file attached in a conversation or made by a Rivet.
    Files,
    /// Every Rivet's routines, and the webhooks while they run on Burrow Bubble.
    Routines,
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
/// The toolbar's search at its widest, as wide as Rivet Files' location bar is in a window of
/// the same size.
const SEARCH_WIDTH: f32 = 520.0;
/// The chat at its widest: the lines and the composer, in the middle of a wider window.
pub(crate) const CHAT_WIDTH: f32 = 760.0;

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
    pub(crate) view: View,
    pub(crate) add: Option<Draft>,
    /// The Rivet to archive, and whether the details' Destroy this Rivet asked, which names it so.
    pub(crate) archive: Option<(String, windows::WinState, bool)>,
    delete: Option<(String, windows::WinState)>,
    room_win: Option<RoomDraft>,
    delete_room: Option<(String, windows::WinState)>,
    pub(crate) prefs: Option<Prefs>,
    /// A problem to show in the status bar, said once and moved to [`App::status_lines`].
    pub(crate) note: Option<String>,
    /// News to show in the status bar for a few seconds, said once and moved to [`App::status_lines`].
    pub(crate) done: Option<String>,
    /// The status bar's lines: problems stay until dismissed, news goes after a few seconds.
    status_lines: rivet_look::status::Lines,
    shot: Option<rivet_kit::Shot>,
    /// The menus on the panel's App Menu, while a panel shows them.
    appmenu: rivet_menu::AppMenu,
    wl_drops_started: bool,
    pub(crate) checking: bool,
    /// What is typed in each conversation's composer, by [`Conv::key`].
    pub(crate) composers: HashMap<String, String>,
    /// The conversations at work: each Rivet's engine thread, started with its first message,
    /// and the messages between them. Screenshot runs start none.
    pub(crate) team: Team,
    form: Option<Form>,
    /// Lines whose reasoning is open, and "Nova messaged Kai" lines that are open, by
    /// conversation key and line.
    open_reasoning: HashSet<(String, usize)>,
    open_asides: HashSet<(String, usize)>,
    /// The board shows the cards of this conversation only, by key.
    /// The Board view: its filters, the open card and New Card.
    pub(crate) board: crate::board_view::Board,
    /// Clicks on late-card notifications, for the next frame to open.
    pub(crate) late_clicks: crate::late_view::Clicks,
    /// Clicks on notifications that a reminder came due.
    pub(crate) due_clicks: crate::late_view::Clicks,
    show_archived: bool,
    /// A section's name being typed in the sidebar.
    section_edit: Option<SectionEdit>,
    /// Screenshots only: the right-click menu of this Rivet, drawn open.
    pub(crate) shot_menu: Option<String>,
    /// Where the memory files are, and each memory the window shows as last read.
    pub(crate) memories: Memories,
    pub(crate) shown: HashMap<Whose, Shown>,
    /// The Memory view shows the shared memory rather than the conversation's own.
    pub(crate) memory_shared: bool,
    /// The line the Memory view was opened on from a Rivet's details, until it has the focus.
    pub(crate) memory_at: Option<(Whose, usize)>,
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
    /// The list of Rivets offered for the @name being typed in a room's message field.
    mention: Option<Mention>,
    /// The @ whose list Escape closed, by conversation key and the @'s byte index.
    mention_closed: Option<(String, usize)>,
    /// Jump to the latest was pressed: the open conversation scrolls to its end.
    jump: bool,
    /// Riveting crashed last time: the report, shown once.
    crash: Option<Box<rivet_look::crash::Notice>>,
    /// API keys the person chose to remember: the keyring, or memory in screenshot runs.
    pub(crate) keys: Box<dyn Keys>,
    /// Where each provider stands, and when that was last looked at.
    pub(crate) status: Vec<(Protocol, SignIn)>,
    /// The model picker under the message field.
    pub(crate) picker: crate::model_picker::Picker,
    /// Plan usage, read on its own thread. None in screenshot runs, which show sample numbers.
    usage: Option<rivet_usage::AiLive>,
    pub(crate) usage_open: bool,
    /// The open Rivet's details, in the sidebar on the right, and whether it shows.
    pub(crate) details: crate::details::Details,
    pub(crate) details_open: bool,
    /// In a window too narrow for the details beside the chat, whether they show in the roster's place.
    pub(crate) details_over: bool,
    /// The Computer section's Advanced is unfolded: its size, network and shared folder.
    pub(crate) computer_advanced: bool,
    status_at: Option<std::time::Instant>,
    /// Rivets given a saved key this session: when one asks again, the key didn't work.
    pub(crate) tried_keys: HashSet<String>,
    /// OpenCode's model service on the Providers page: its list of models and the key test.
    pub(crate) services: crate::service_view::ServiceView,
    /// What is typed in the toolbar's search, and the line a result opened, by conversation key.
    search: String,
    /// The pointer is over the search results, so they stay while the field lets go of focus.
    search_hover: bool,
    found: Option<(String, usize)>,
    scroll_found: bool,
    /// Whether Podman or Docker is here, and which Rivets' computers are awake.
    pub(crate) computers: rivet_computer::Watch,
    /// Burrow Bubble: the paired server, and the Rivets on it when they run there.
    pub(crate) cloud: crate::remote::Cloud,
    /// What the Rivets can reach outside Riveting, and the changes waiting to be allowed.
    pub(crate) integrations: crate::integrations_view::Integrations,
    pub(crate) routines: crate::routines_view::Routines,
    /// Screenshot runs: how far down Preferences starts, in points.
    pub(crate) prefs_scroll: Option<f32>,
    pub(crate) ctx: egui::Context,
    /// Thumbnails for pictures in chips and the Files view.
    pub(crate) thumbs: rivet_media::thumbs::Thumbnailer,
    /// Pictures attached to messages, shown in place under them.
    pub(crate) pictures: crate::pictures::Pictures,
    /// The light box, while a picture attached to a message is open in it.
    pub(crate) viewer: Option<rivet_media::lightbox::LightBox>,
    /// A Rivet's computer screen being watched, over the whole window.
    pub(crate) screen: Option<crate::screen_view::ScreenView>,
    /// A terminal in a server Rivet's computer, over the whole window.
    pub(crate) terminal: Option<crate::terminal::TerminalView>,
    /// The folders shown of server Rivets' computers, for the Files view.
    pub(crate) server_files: crate::server_files::ServerFiles,
    /// Files waiting in each composer, by conversation key, copied in when the message is sent.
    pub(crate) pending: HashMap<String, Vec<PathBuf>>,
    /// The line each composer replies to, by conversation key.
    replying: HashMap<String, usize>,
    pub(crate) picked_tx: std::sync::mpsc::Sender<crate::files_view::Picked>,
    /// The file picker: the desktop's, or Rivet's own.
    pub(crate) chooser: rivet_look::chooser::Chooser<crate::files_view::Pick>,
    pub(crate) picked_rx: std::sync::mpsc::Receiver<crate::files_view::Picked>,
    pub(crate) files_by_rivet: bool,
    /// Each Rivet's computer files for the Files view.
    pub(crate) computer_files: crate::files_view::ComputerFiles,
    /// The line whose reaction picker is open, and what is typed in its search.
    react: Option<(String, usize)>,
    react_search: String,
    /// The line whose hover bar the keyboard brought up (Ctrl+Up from an empty composer).
    bar: Option<(String, usize)>,
    /// Quick Actions (Ctrl+Shift+P) while it's open.
    actions_panel: Option<rivet_look::quick::QuickPanel>,
    focus_bar: bool,
    /// The line whose More menu is open.
    more: Option<(String, usize)>,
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
        // memory, empty, add, archive, destroy (the same asked from the details), archived, delete, delete-memory, prefs, new-room,
        // room-settings, delete-room, streaming, token, install, handoff, paused, shared or
        // shared-edit. shared opens a room someone shares to read, shared-edit one to talk in. streaming,
        // token and install draw a Rivet answering in its chat from sample pieces, handoff the
        // room's lead splitting the work with two Rivets answering, and paused the room after
        // too many hand-offs: no engine starts. archived shows Kai archived, its chat open.
        // new-rivet shows Nova's card suggesting a new Rivet, new-rivet-made the same chat once
        // Juno is made.
        let scene = hook("RIVET_RIVETING_VIEW").unwrap_or_else(|| "chat".into());
        if checking {
            // Test hook: RIVET_RIVETING_THEME=light|dark (dark by default), with the app's own
            // colors, so a render doesn't follow this computer's desktop.
            // RIVET_RIVETING_COLORS=desktop follows the desktop's colors instead, for renders
            // in a palette.
            settings.follow_desktop_colors = hook("RIVET_RIVETING_COLORS").as_deref() == Some("desktop");
            settings.theme = if hook("RIVET_RIVETING_THEME").as_deref() == Some("light") { Mode::Light } else { Mode::Dark };
            settings.desk = if scene == "empty" { Desk::empty() } else { Desk::sample() };
            // Test hook: RIVET_RIVETING_BUBBLES=rivet turns on Look's "Your messages in the
            // Rivet's color", so your bubbles in a Rivet's chat take its color.
            settings.rivet_bubbles = hook("RIVET_RIVETING_BUBBLES").as_deref() == Some("rivet");
        }
        // Screenshot runs show sample memories from a folder of their own. Test hook:
        // RIVET_RIVETING_NOTES=missing draws the editors as they are without Rivet Notes.
        let memories = if checking { App::sample_memories() } else { rivet_team::memory::Memories::at(settings.data_folder().join("memory")) };
        // Test hook: RIVET_RIVETING_MEMORIES=none|one|many gives Nova no memories, one, or more
        // than its details list.
        if let Some(n) = hook("RIVET_RIVETING_MEMORIES") {
            let whose = Whose::Rivet("nova".into());
            let mut m = memories.read(&whose);
            match n.as_str() {
                "none" => m.items.clear(),
                "one" => m.items.truncate(1),
                _ => m.items.extend(["Jo is bringing the cake.", "The florist closes at 5 on Fridays.", "Sam's sister lands at JFK on Friday at 3."].map(|text| crate::memory::Item { text: text.into(), pinned: false })),
            }
            let _ = memories.write(&whose, "Nova's memory", &m);
        }
        if let Some(id) = settings.migrated.clone().filter(|_| !checking) {
            memories.migrate_room(&id);
        }
        let notes_app = if checking { (hook("RIVET_RIVETING_NOTES").as_deref() != Some("missing")).then(|| PathBuf::from("rivet-notes")) } else { memory_view::notes_app() };
        let wake = (!checking).then(|| {
            let ctx = cc.egui_ctx.clone();
            std::sync::Arc::new(move || ctx.request_repaint()) as rivet_team::Wake
        });
        let mut team = Team::new(memories.clone(), wake);
        team.picture = crate::face::picture_face;
        let picked = std::sync::mpsc::channel();
        let mut app = App {
            settings,
            look: LiveLook::new(),
            icons: IconTheme::new("hicolor"),
            faces: Faces::default(),
            app_icon: None,
            open: None,
            selected: None,
            view: match scene.as_str() {
                "tasks" | "teams-board" => View::Tasks,
                "memory" => View::Memory,
                "files" => View::Files,
                "routines" => View::Routines,
                _ => View::Chat,
            },
            add: None,
            archive: None,
            delete: None,
            room_win: None,
            delete_room: None,
            prefs: None,
            note: None,
            done: None,
            status_lines: rivet_look::status::Lines::new(),
            // Screenshots: RIVET_APPMENU=1 draws the window as it is with its menus on the panel.
            appmenu: match &screenshot {
                Some(_) if std::env::var("RIVET_APPMENU").as_deref() == Ok("1") => rivet_menu::AppMenu::shown_for_check(),
                Some(_) => rivet_menu::AppMenu::inert(),
                None => rivet_menu::AppMenu::start(),
            },
            wl_drops_started: false,
            shot: screenshot.map(rivet_kit::Shot::new),
            checking,
            composers: HashMap::new(),
            team,
            form: None,
            open_reasoning: HashSet::new(),
            open_asides: HashSet::new(),
            board: Default::default(),
            late_clicks: Default::default(),
            due_clicks: Default::default(),
            show_archived: false,
            section_edit: None,
            shot_menu: None,
            memories,
            shown: HashMap::new(),
            // Test hook: RIVET_RIVETING_MEMORY=shared opens the Memory view at the shared memory.
            memory_shared: hook("RIVET_RIVETING_MEMORY").as_deref() == Some("shared"),
            memory_at: None,
            notes_app,
            delete_memory: None,
            clock: if checking { SAMPLE_NOW } else { 0 },
            copied: None,
            retry: false,
            focus_composer: !checking,
            mention: None,
            mention_closed: None,
            jump: false,
            // Test hook: RIVET_RIVETING_RUNTIME=missing draws the window with no Podman or Docker.
            computers: if checking {
                let runtime = (hook("RIVET_RIVETING_RUNTIME").as_deref() != Some("missing")).then(|| rivet_computer::Runtime::new(rivet_computer::Kind::Podman, "podman"));
                rivet_computer::Watch::fixed(runtime, &[("nova", rivet_computer::State::Awake), ("ada", rivet_computer::State::Asleep)])
            } else {
                let ctx = cc.egui_ctx.clone();
                rivet_computer::Watch::start(move || ctx.request_repaint())
            },
            cloud: crate::remote::Cloud::new(checking),
            // Test hook: RIVET_RIVETING_CRASH shows the newest crash report.
            keys: if checking { Box::new(provider_view::Held::default()) } else { Box::new(provider_view::Keyring) },
            status: Vec::new(),
            usage: (!checking).then(|| {
                let ctx = cc.egui_ctx.clone();
                rivet_usage::start(move || ctx.request_repaint())
            }),
            usage_open: hook("RIVET_RIVETING_USAGE").is_some(),
            details: Default::default(),
            details_open: true,
            details_over: false,
            computer_advanced: false,
            ctx: cc.egui_ctx.clone(),
            thumbs: rivet_media::thumbs::Thumbnailer::new(cc.egui_ctx.clone()),
            pictures: crate::pictures::Pictures::new(cc.egui_ctx.clone()),
            viewer: None,
            screen: None,
            terminal: None,
            server_files: Default::default(),
            pending: HashMap::new(),
            replying: HashMap::new(),
            picked_tx: picked.0,
            chooser: Default::default(),
            picked_rx: picked.1,
            files_by_rivet: false,
            computer_files: Default::default(),
            // Screenshot runs show sample integrations, and the scene picks the page.
            integrations: if checking {
                crate::integrations_view::Integrations::sample(&scene)
            } else {
                let ctx = cc.egui_ctx.clone();
                crate::integrations_view::Integrations::load(move || ctx.request_repaint())
            },
            // Screenshot runs show sample routines; otherwise they're this computer's.
            routines: if checking { crate::routines_view::Routines::sample(SAMPLE_NOW as i64, &scene) } else { crate::routines_view::Routines::load(&settings::data_dir()) },
            react: None,
            prefs_scroll: None,
            react_search: String::new(),
            bar: None,
            actions_panel: None,
            focus_bar: false,
            more: None,
            status_at: None,
            picker: Default::default(),
            tried_keys: HashSet::new(),
            services: if checking { crate::service_view::ServiceView::sample(&rivet_engine::SERVICES[0]) } else { Default::default() },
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
        // Test hook: RIVET_RIVETING_NOTE=TEXT shows TEXT as a problem in the status bar.
        // Test hooks: RIVET_RIVETING_SIDEBAR=hidden hides the sidebar, and
        // RIVET_RIVETING_DETAILS=hidden the open Rivet's details.
        if hook("RIVET_RIVETING_SIDEBAR").as_deref() == Some("hidden") {
            app.settings.show_sidebar = false;
        }
        if hook("RIVET_RIVETING_DETAILS").as_deref() == Some("hidden") {
            app.settings.show_details = false;
        }
        app.details_open = app.settings.show_details;
        if let Some(n) = hook("RIVET_RIVETING_NOTE") {
            app.note = Some(n);
        }
        if checking {
            // Sample providers: Claude signed in, Codex not installed, Grok with a saved key and
            // turned off, OpenCode with its service's key saved and two of the sample models on.
            app.status = vec![(Protocol::Claude, SignIn::Account), (Protocol::Codex, SignIn::NotInstalled), (Protocol::Grok, SignIn::SavedKey), (Protocol::OpenCode, SignIn::SavedKey)];
            for id in ["openrouter/z-ai/glm-5.4", "openrouter/minimax/minimax-m4"] {
                if let Some(m) = app.services.listed(id) {
                    app.settings.providers.turn_on(Protocol::OpenCode, m.kept());
                }
            }
            app.status_at = Some(std::time::Instant::now());
            app.sample_files();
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
        // How the person tells the time, from this computer's locale; screenshots are 12-hour.
        app.settings.desk.twelve = if checking { Some(true) } else { rivet_team::routines::local_twelve() };
        app.cloud_base();
        app.cloud_sync();
        // Test hook: RIVET_RIVETING_CLOUD=here|server|offline|pair draws Burrow Bubble with a
        // sample server: paired with the Rivets here, the Rivets on it (an engine signing in),
        // the server out of reach, or the pairing window open.
        if let Some(c) = hook("RIVET_RIVETING_CLOUD") {
            app.sample_cloud(&c);
            // The Files view on a server then shows Nova's computer there, and Ada's asleep.
            if checking && scene == "files" && c == "server" {
                app.sample_server_files();
            }
        }
        // Test hook: RIVET_RIVETING_EVENTS=list|states|editor, with RIVET_RIVETING_CLOUD=server,
        // gives the sample server app events: list shows the Routines view with three routines that
        // start with one (on, paused at the hourly cap, its app disconnected), states only Ada's,
        // where the two that aren't running are, and editor opens New Routine
        // with Gmail's new message chosen and its settings filled in.
        if let Some(e) = hook("RIVET_RIVETING_EVENTS").filter(|_| app.settings.on_cloud) {
            app.sample_events(&e);
        }
        // Test hook: RIVET_RIVETING_MODELS_OFF=ID,ID turns those models off, here or on the
        // sample server. A Rivet set to one moves to its provider's default on the first frame.
        if checking && let Some(off) = hook("RIVET_RIVETING_MODELS_OFF") {
            for id in off.split(',').map(str::trim) {
                if let Some(p) = crate::providers::ALL.into_iter().find(|p| crate::providers::find(*p, id).is_some()) {
                    let _ = app.settings.providers.set_model_on(p, id, false);
                }
                for m in app.cloud.engines.iter_mut().filter_map(|e| e["models"].as_array_mut()).flatten().filter(|m| m["id"] == id) {
                    m["on"] = serde_json::json!(false);
                }
            }
        }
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
        // Test hook: RIVET_RIVETING_VIEW=sections lays the sidebar out with pins and three
        // sections, sections-folded folds one of them, and sections-menu opens Kai's menu.
        if checking && scene.starts_with("sections") {
            app.sample_sections(&scene);
        }
        // Test hook: RIVET_RIVETING_VIEW=teams shows two teams and Nova leading both, splitting a
        // job in its chat; teams-board shows the board that split made; teams-menu Nova's menu.
        if checking && scene.starts_with("teams") {
            app.sample_teams(&scene);
        }
        if checking && scene.starts_with("shared") {
            app.sample_shared(&scene);
        }
        // Test hook: RIVET_RIVETING_PICTURE=FILE makes that picture Nova's face, cut as Choose a
        // Picture… cuts it, kept in the sample's own folder.
        if checking && let Some(file) = hook("RIVET_RIVETING_PICTURE") {
            app.settings.desk.files = app.data().join("files");
            if let Err(e) = crate::face::picture_face(std::path::Path::new(&file)).and_then(|png| app.settings.desk.set_picture("nova", &png)) {
                eprintln!("RIVET_RIVETING_PICTURE: {e}");
            }
        }
        // Test hook: RIVET_RIVETING_DETAILS=name|soul|advanced shows the open Rivet's details
        // with its name being edited in place, the Soul editor open, or Advanced unfolded.
        match hook("RIVET_RIVETING_DETAILS").as_deref() {
            Some("name") if checking => app.details.inline = Some(crate::details::Inline::Name),
            Some("soul") if checking => app.details.soul_open = true,
            Some("advanced") if checking => {
                app.details.advanced = true;
                app.details.to_advanced = true;
            }
            _ => {}
        }
        if scene == "new-rivet" || scene == "new-rivet-made" {
            app.sample_offer();
        }
        if scene == "new-rivet-made" {
            let _ = app.settings.desk.answer_offer("juno", true);
        }
        // Test hook: RIVET_RIVETING_VIEW=change shows Nova's card asking to rename Kai and give it a
        // new face, and change-made the same made at once, with Nova's switch on.
        if checking && (scene == "change" || scene == "change-made") {
            app.sample_change(&scene);
        }
        // Test hooks: RIVET_RIVETING_CARD and RIVET_RIVETING_BOARD set the Board view up; see
        // `sample_board`.
        if checking {
            app.sample_board(hook("RIVET_RIVETING_CARD"), hook("RIVET_RIVETING_BOARD"));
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
        // Test hook: RIVET_RIVETING_MODEL=SETTING gives the open chat's Rivet that model
        // (claude:claude-opus-5-5:medium), RIVET_RIVETING_FAVORITES=A,B makes those models
        // favorites, and RIVET_RIVETING_PICKER=open|older opens the model picker (older with
        // Older models beside it), with RIVET_RIVETING_PICKER_SEARCH=TEXT typed in its search,
        // RIVET_RIVETING_PICKER_FLAT=1 with "By provider" off, and RIVET_RIVETING_PICKER_CARD=
        // PROVIDER:MODEL showing that model's card.
        if let Some(model) = hook("RIVET_RIVETING_MODEL")
            && let Some(Conv::Chat(id)) = &app.open
            && let Some(r) = app.settings.desk.rivets.iter_mut().find(|r| &r.id == id)
        {
            r.model = model;
        }
        if let Some(f) = hook("RIVET_RIVETING_FAVORITES") {
            app.settings.favorite_models = f.split(',').map(str::to_string).collect();
        }
        if let Some(how) = hook("RIVET_RIVETING_PICKER") {
            app.picker.open = true;
            app.picker.older = how == "older";
            app.picker.search = hook("RIVET_RIVETING_PICKER_SEARCH").unwrap_or_default();
            app.picker.flat = hook("RIVET_RIVETING_PICKER_FLAT").is_some();
            app.picker.card = hook("RIVET_RIVETING_PICKER_CARD").and_then(|k| {
                let pick = crate::providers::Pick::parse(&k).ok()?;
                Some((pick.provider?, pick.known()?.id))
            });
        }
        // Test hook: RIVET_RIVETING_DRAFT=TEXT is typed in the open conversation's message field,
        // so in a room an @name at its end shows its list.
        if let Some(draft) = hook("RIVET_RIVETING_DRAFT")
            && let Some(c) = &app.open
        {
            app.composers.insert(c.key(), draft);
        }
        let room_id = room.and_then(|c| if let Conv::Room(id) = c { Some(id) } else { None });
        match scene.as_str() {
            "delete-memory" => app.delete_memory = app.selected.clone().map(|id| (id, windows::WinState::new(85, Vec2::new(380.0, 150.0)))),
            "archive" => app.archive = app.selected.clone().map(|id| (id, windows::WinState::new(82, Vec2::new(400.0, 160.0)), false)),
            "destroy" => app.archive = app.selected.clone().map(|id| (id, windows::WinState::new(82, Vec2::new(400.0, 160.0)), true)),
            "delete" => app.delete = app.selected.clone().map(|id| (id, windows::WinState::new(86, Vec2::new(400.0, 170.0)))),
            "new-room" => app.open_room_window(None),
            // Routine scenes: Nova's chat with a run and a suggestion, the editor reviewing the
            // suggestion, and a new webhook's address shown once.
            "routine-chat" => app.sample_routine_run(),
            // Nova's chat with a reminder Nova set ten minutes ago, which has just come due.
            "reminder-chat" => app.sample_reminder(),
            "routine-editor" => {
                app.view = View::Routines;
                app.open_routine_editor(None, Some("nova".into()));
                if let Some(i) = app.routines.proposals.iter().position(|p| p.rivet == "nova") {
                    app.review_sample(i);
                }
            }
            "routine-secret" => {
                app.view = View::Routines;
                app.routines.secret = Some((serde_json::json!({ "path": "/hooks/7f3e/c9d0e1f2/kQ8vX2mN4pR7tY1wZ5bH3jL6", "auth": "signature", "secret": "whsec_4f9a1c7e2b8d6035" }), windows::WinState::new(93, Vec2::new(460.0, 260.0))));
            }
            "room-settings" => app.open_room_window(room_id),
            "delete-room" => app.delete_room = room_id.map(|id| (id, windows::WinState::new(87, Vec2::new(400.0, 160.0)))),
            // Test hook: computer is Nova's details with its computer on and a folder shared,
            // scrolled to it.
            // Test hook: the Files view shows Nova's computer awake, with a few files, and Ada's asleep.
            "files" if checking => {
                for r in app.settings.desk.rivets.iter_mut().filter(|r| r.id == "nova" || r.id == "ada") {
                    r.computer.on = true;
                }
                let at = app.now();
                let made = |path: &str, size: u64, ago: u64| rivet_computer::HomeFile { path: path.into(), size, at: at - ago };
                let list = vec![made("site/index.html", 4_812, 600), made("site/rsvp.js", 1_930, 660), made("places.csv", 412, 5_400), made("notes/menu-ideas.md", 2_204, 90_000)];
                if let Ok(mut all) = app.computer_files.lock() {
                    all.insert("nova".into(), (std::time::Instant::now(), Some(Ok(list))));
                }
            }
            "details" => app.show_details("nova"),
            // Test hook: computer-hidden is the same with a shared folder that is hidden from AI.
            // Both unfold the section's Advanced, unless RIVET_RIVETING_COMPUTER=folded.
            "computer" | "computer-hidden" => {
                let path: PathBuf = if scene == "computer" { "/home/you/Projects/trip".into() } else { "/home/you/Notes/Work".into() };
                if let Some(r) = app.settings.desk.rivets.iter_mut().find(|r| r.id == "nova") {
                    r.computer = rivet_computer::Settings { on: true, shared: Some(rivet_computer::Shared { path: path.clone(), writable: true }), ..Default::default() };
                }
                app.show_details("nova");
                app.details.to_computer = true;
                app.computer_advanced = hook("RIVET_RIVETING_COMPUTER").as_deref() != Some("folded");
                if scene == "computer-hidden" {
                    app.details.computer.sample_hidden(&path);
                }
            }
            // Test hook: terminal opens a terminal in Nova's computer on the server.
            // RIVET_RIVETING_TERMINAL says what shows (open by default, starting, asleep, ended).
            "terminal" if checking => app.sample_terminal(&hook("RIVET_RIVETING_TERMINAL").unwrap_or_default()),
            // Test hook: screen opens the viewer on Nova's computer screen. RIVET_RIVETING_SCREEN
            // says who has it or what shows instead (watching by default, mine, elsewhere,
            // starting, asleep, ended), and RIVET_RIVETING_SCREEN_FRAME=FILE is a PNG of the
            // screen to show (a plain sample desktop without it).
            "screen" if checking => {
                let frame = hook("RIVET_RIVETING_SCREEN_FRAME").and_then(|f| std::fs::read(f).ok()).and_then(|b| rivet_kit::png_image(&b)).unwrap_or_else(crate::screen_view::sample_frame);
                app.sample_screen(&hook("RIVET_RIVETING_SCREEN").unwrap_or_default(), frame);
            }
            // Test hook: computer-tools shows Nova's computer among its integrations, unfolded at
            // its screen and Rivet Notes, with run, run_in_terminal and notes_write_note off;
            // computer-tools-none before it listed its tools; computer-tools-browser unfolded at
            // its web browser instead, with browser_download off too.
            "computer-tools" | "computer-tools-none" | "computer-tools-browser" => {
                if let Some(r) = app.settings.desk.rivets.iter_mut().find(|r| r.id == "nova") {
                    r.computer = rivet_computer::Settings { on: true, blocked: vec!["run".into(), "run_in_terminal".into(), "notes_write_note".into()], ..Default::default() };
                }
                app.show_details("nova");
                app.details.to_tools = true;
                let list = (scene != "computer-tools-none").then(crate::computer_tools_view::sample_list);
                if scene == "computer-tools-browser" {
                    if let Some(r) = app.settings.desk.rivets.iter_mut().find(|r| r.id == "nova") {
                        r.computer.blocked.push("browser_download".into());
                    }
                    app.details.tools.sample(list, &[rivet_computer::mcp::BROWSER_APP]);
                } else {
                    app.details.tools.sample(list, &[rivet_computer::mcp::SCREEN_APP, "Rivet Notes"]);
                }
            }
            // Test hook: RIVET_RIVETING_PREFS=memory|providers|profile|look|rivet cloud|integrations|keyboard|about
            // opens that page. The integration scenes open Preferences at Integrations.
            "integrations"
            | "integration-key"
            | "integration-added"
            | "integration-signin"
            | "integration-signed-in"
            | "integration-1password"
            | "integration-1password-cli"
            | "integration-1password-added"
            | "integration-from-1password"
            | "integration-google"
            | "integration-google-added"
            | "integration-composio"
            | "integration-composio-added"
            | "integration-activepieces"
            | "integration-activepieces-added"
            | "integration-api"
            | "integration-api-added"
            | "integration-local"
            | "integration-local-added"
            | "integration-composio-library"
            | "integration-composio-search"
            | "integration-composio-app"
            | "integration-composio-connecting"
            | "integration-composio-setup"
            | "integration-composio-connected"
            | "integration-composio-connect-key" => {
                app.open_prefs(Page::Integrations);
                // Test hook: RIVET_RIVETING_PREFS_SCROLL=POINTS starts Composio's pages scrolled down.
                app.prefs_scroll = hook("RIVET_RIVETING_PREFS_SCROLL").and_then(|s| s.parse().ok());
            }
            // Test hook: integration-composio-tools is GitHub's page through Composio scrolled to
            // its tools; integration-composio-rivet shows Nova's details at its integrations.
            "integration-composio-tools" => {
                app.open_prefs(Page::Integrations);
                app.prefs_scroll = Some(300.0);
            }
            // Test hook: integration-composio-server, -server-key, -server-app, -server-tools,
            // -server-nokey and -server-nokey-owner are Composio through the sample server, with
            // RIVET_RIVETING_CLOUD=server. The library starts at Composio's part, and -server-tools
            // at GitHub's tools, unless RIVET_RIVETING_PREFS_SCROLL says otherwise.
            s if s.starts_with("integration-composio-server") => {
                app.open_prefs(Page::Integrations);
                let start = match s {
                    "integration-composio-server" | "integration-composio-server-key" => Some(240.0),
                    "integration-composio-server-tools" => Some(300.0),
                    _ => None,
                };
                app.prefs_scroll = hook("RIVET_RIVETING_PREFS_SCROLL").and_then(|s| s.parse().ok()).or(start);
            }
            "integration-composio-rivet" => {
                app.show_details("nova");
                app.details.to_tools = true;
            }
            "prefs" => {
                app.open_prefs(Page::from_name(&hook("RIVET_RIVETING_PREFS").unwrap_or_default()));
                // Test hook: RIVET_RIVETING_MODELS=open opens every provider's Models list.
                if hook("RIVET_RIVETING_MODELS").is_some()
                    && let Some(p) = app.prefs.as_mut()
                {
                    p.open_models();
                }
                // Test hook: RIVET_RIVETING_PREFS_SCROLL=POINTS starts the page scrolled down.
                app.prefs_scroll = hook("RIVET_RIVETING_PREFS_SCROLL").and_then(|s| s.parse().ok());
            }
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
        self.app_icon = rivet_look::app_icon::texture(ctx, &ICON, (96.0 * ctx.pixels_per_point()) as u32);
        self.app_icon.clone()
    }

    pub(crate) fn ask_archive(&mut self, id: String, destroy: bool) {
        self.archive = Some((id, windows::WinState::new(82, Vec2::new(400.0, 160.0)), destroy));
    }

    /// Opens a chat or a room in the middle, on its conversation.
    pub(crate) fn open_conv(&mut self, conv: Conv) {
        self.close_shared();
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
        self.add.is_some() || self.archive.is_some() || self.delete.is_some() || self.room_win.is_some() || self.delete_room.is_some() || self.prefs.is_some() || self.form.is_some() || self.delete_memory.is_some() || self.board_window_open()
    }

    fn open_room_window(&mut self, id: Option<String>) {
        let edit = match id.as_deref().and_then(|id| self.settings.desk.room(id)) {
            Some(r) => RoomEdit { name: r.name.clone(), members: r.members.clone(), lead: r.lead.clone() },
            None => RoomEdit { name: String::new(), members: self.selected.iter().cloned().collect(), lead: None },
        };
        self.room_win = Some(RoomDraft { id, edit, error: String::new(), win: windows::WinState::new(88, Vec2::new(440.0, 360.0)) });
    }

    /// What time it is, for the times on lines.
    /// Sample files, a reply, a reaction and a noted line in Nova's chat, for screenshot runs.
    /// Test hooks: RIVET_RIVETING_REPLYING=1 starts a reply with a file waiting in the composer,
    /// RIVET_RIVETING_REACT=1 opens the reaction picker and RIVET_RIVETING_BAR=1 the hover bar,
    /// both on Nova's last answer. RIVET_RIVETING_PICTURE=SETTING has a picture waiting in Nova's
    /// composer, with Nova answering with that provider or model ("codex", "claude").
    /// RIVET_RIVETING_PASTED=1 has a pasted picture waiting there, saved as a paste is.
    /// RIVET_RIVETING_SENT=FILE ends the chat with Nova sending a picture of its computer's
    /// screen, the PNG in FILE (or the sample picture when it can't be read), and a file.
    /// RIVET_RIVETING_VIEWER=1 opens that picture in the light box, and
    /// RIVET_RIVETING_SENT_BROKEN=1 sends a third file named as a picture that isn't one.
    fn sample_files(&mut self) {
        let hook = |name: &str| std::env::var(name).ok();
        let data = self.data();
        let chat = Conv::Chat("nova".into());
        let dir = rivet_team::files::folder(&data.join("files"), &chat);
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("guest list.txt"), "Sam\nJordan\nLee\nPriya\nAlex\nMina\nTom\nRuth\n");
        let _ = std::fs::write(dir.join("Lilia menu.pdf"), vec![b'%'; 48 * 1024]);
        let _ = std::fs::create_dir_all(data.join("rivets/nova"));
        let _ = std::fs::write(data.join("rivets/nova/shortlist.md"), "# Saturday\n\n1. Lilia, 7:00, table for 8\n");
        let desk = &mut self.settings.desk;
        let Some(asked) = desk.lines(&chat).iter().rposition(|l| l.speaker == "Nova") else { return };
        let at = desk.lines(&chat)[asked].at;
        if let Some(l) = desk.lines_mut(&chat).and_then(|l| l.get_mut(asked)) {
            l.reactions = vec!["👍".into()];
        }
        desk.push(&chat, Line { at: at + 60, reply: Some(asked), files: vec!["Lilia menu.pdf".into(), "guest list.txt".into()], ..Line::said(PERSON, "Yes, hold it. Here's the menu and who's coming.") });
        let answer = desk.push(&chat, Line { at: at + 120, secs: 4, ..Line::said("Nova", "Held for 7. Two of the eight don't eat meat, so I asked Lilia for the set menu with a vegetarian main.") });
        // Test hook: RIVET_RIVETING_NOTED=TEXT is what Nova noted, to check a long one wraps.
        let noted = std::env::var("RIVET_RIVETING_NOTED").ok().unwrap_or_else(|| "Sam's dinner is at Lilia, Saturday at 7.".into());
        desk.push(&chat, Line { at: at + 120, noted: Some(rivet_team::desk::Noted { whose: "rivet:nova".into(), text: noted.clone(), undone: false }), ..Line::note(format!("Nova noted: {noted}")) });
        if let Some(file) = hook("RIVET_RIVETING_SENT") {
            if std::fs::copy(&file, dir.join("screen.png")).is_err() {
                let _ = rivet_kit::save_png(&dir.join("screen.png"), &sample_cake());
            }
            let _ = std::fs::write(dir.join("shortlist.md"), "# Saturday\n\n1. Lilia, 7:00, table for 8\n2. Misi, 7:30, bar seats only\n3. Olmsted, 6:45, garden table\n");
            desk.push(&chat, Line { at: at + 300, ..Line::said(PERSON, "Send me a screenshot of your screen, and the shortlist.") });
            let mut files = vec!["screen.png".to_string(), "shortlist.md".to_string()];
            if hook("RIVET_RIVETING_SENT_BROKEN").is_some() {
                let _ = std::fs::write(dir.join("table plan.png"), b"not a picture");
                files.push("table plan.png".into());
            }
            desk.push(&chat, Line { at: at + 360, secs: 9, files, ..Line::said("Nova", "Here's my screen, and the shortlist as a file.") });
            if hook("RIVET_RIVETING_VIEWER").is_some() {
                self.view_pictures(&[(dir.join("screen.png"), "screen.png".to_string())], &dir.join("screen.png"));
            }
        }
        let key = chat.key();
        if hook("RIVET_RIVETING_REPLYING").is_some()
            && let Some(i) = answer
        {
            self.replying.insert(key.clone(), i);
            self.pending.insert(key.clone(), vec![dir.join("guest list.txt")]);
        }
        if hook("RIVET_RIVETING_PASTED").is_some()
            && let Ok(path) = crate::files_view::save_pasted(&sample_cake())
        {
            self.pending.insert(key.clone(), vec![path]);
        }
        if let Some(setting) = hook("RIVET_RIVETING_PICTURE") {
            let cake = dir.join("cake.png");
            let _ = rivet_kit::save_png(&cake, &sample_cake());
            if let Some(r) = self.settings.desk.rivets.iter_mut().find(|r| r.id == "nova") {
                r.model = setting;
            }
            self.pending.insert(key.clone(), vec![cake]);
        }
        if let Some(i) = answer {
            if hook("RIVET_RIVETING_REACT").is_some() {
                self.react = Some((key.clone(), i));
            }
            if hook("RIVET_RIVETING_BAR").is_some() {
                self.bar = Some((key, i));
            }
        }
    }

    /// The data folder: Riveting's own, or a sample one in screenshot runs.
    pub(crate) fn data(&self) -> PathBuf {
        if self.checking { std::env::temp_dir().join(format!("riveting-sample-{}", std::process::id())) } else { self.settings.data_folder() }
    }

    pub(crate) fn now(&self) -> u64 {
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
            desk.tasks.push(Task { title: title.into(), rivet: rivet.into(), state, conv: room.clone(), ..Task::default() });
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
            Task { title: "Book a table for 8".into(), rivet: "Kai".into(), state: TaskState::Done, conv: room.clone(), ..Task::default() },
            Task { title: "Write the invite".into(), rivet: "Ada".into(), state: TaskState::Done, conv: room.clone(), ..Task::default() },
            Task { title: "Pay the $50 deposit".into(), rivet: "Nova".into(), state: TaskState::NeedsYou, conv: room.clone(), ..Task::default() },
            Task { title: "Keep the plan".into(), rivet: "Nova".into(), state: TaskState::Working, conv: room, ..Task::default() },
        ];
    }

    /// How each Rivet's turn runs, from the settings as they are now.
    pub(crate) fn pick(&self) -> impl Fn(&Rivet) -> Result<Job, String> + 'static {
        let (providers, stream) = (self.settings.providers.clone(), self.settings.stream_replies);
        let (integrations, socket) = (self.integrations.list.clone(), self.integrations.socket.clone());
        move |r: &Rivet| {
            let mut job = team::job_for(r, &providers, stream, None, &settings::data_dir())?;
            job.confine = crate::kept_from_ai();
            if let Some(tools) = crate::integrations_view::tools_for(&integrations, &r.id, socket.as_deref(), r.computer.on.then(|| r.computer.record())) {
                job.tools.push(tools);
            }
            // A model that can't call tools would leave the integrations unused without saying so.
            if !job.tools.is_empty()
                && let Some(why) = providers.cant_use_tools(&r.model, &r.name)
            {
                return Err(why);
            }
            job.system = rivet_integrations::system_line(&integrations, &r.id);
            Ok(job)
        }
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
    pub(crate) fn send(&mut self) {
        let Some(conv) = self.open.clone() else { return };
        let key = conv.key();
        let text = self.composers.get(&key).map(|t| t.trim().to_string()).unwrap_or_default();
        let waiting = self.pending.get(&key).cloned().unwrap_or_default();
        if (text.is_empty() && waiting.is_empty()) || self.checking {
            return;
        }
        // A key pasted into a message would be in the chat for good: offer the secure field first.
        if rivet_team::keys::looks_like_key(&text) && !std::mem::take(&mut self.integrations.key_ok) {
            self.integrations.key_warn = Some(key);
            return;
        }
        self.integrations.key_warn = None;
        if self.settings.on_cloud {
            if self.cloud_send(&conv, text, waiting) {
                self.composers.remove(&key);
                self.pending.remove(&key);
                self.replying.remove(&key);
            }
            return;
        }
        let root = self.data().join("files");
        let mut names = Vec::new();
        for path in &waiting {
            match rivet_team::files::attach(&root, &conv, path) {
                Ok(name) => names.push(name),
                Err(e) => {
                    self.note = Some(format!("{} couldn't be attached: {e}.", path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()));
                    return;
                }
            }
        }
        let line = Line { reply: self.replying.get(&key).copied(), files: names, ..Line::said(PERSON, text) };
        let pick = self.pick();
        match self.team.send_with(&mut self.settings.desk, &conv, line, &pick) {
            Ok(()) => {
                self.composers.remove(&key);
                self.pending.remove(&key);
                self.replying.remove(&key);
                self.save();
            }
            Err(why) => self.note = Some(why),
        }
    }

    /// What the engine threads said since the last frame.
    fn poll(&mut self) {
        self.integrations_poll();
        self.cloud_poll();
        self.routines_tick();
        if self.settings.on_cloud {
            return;
        }
        let pick = self.pick();
        let notices = self.team.poll(&mut self.settings.desk, &pick);
        self.notices(notices);
    }

    /// What the engine threads said, carried out: a reply that ended is saved.
    pub(crate) fn notices(&mut self, notices: Vec<Notice>) {
        let mut changed = false;
        for n in notices {
            match n {
                Notice::Ended(..) => changed = true,
                Notice::Token(rivet, ask) => self.ask_token(rivet, ask),
                Notice::Missing(rivet, engine) => self.form = Some(Form::new(rivet, FormKind::Install(engine))),
                Notice::Refused(name, detail) => self.note = Some(format!("{name} asked to run {detail}. Rivets can't run commands yet, so it didn't run.")),
                Notice::Integration(rivet, conv, proposal) => self.integrations.propose(rivet, conv, proposal),
                Notice::Routine(rivet, conv, ask) => self.routine_proposed(rivet, conv, ask),
                Notice::Ran { key, ok, detail, .. } => {
                    changed = true;
                    self.routine_ran(&key, ok, &detail);
                }
                Notice::Offer(..) | Notice::Change(..) => changed = true,
            }
        }
        if changed {
            self.save();
        }
    }

    /// An engine asked for a token: a key saved for it goes once, else the form opens.
    pub(crate) fn ask_token(&mut self, rivet: String, ask: TokenAsk) {
        let saved = provider_view::by_label(&ask.engine).filter(|_| ask.id == "login").and_then(|p| self.keys.get(p));
        match saved {
            Some(key) if self.tried_keys.insert(rivet.clone()) => {
                if self.settings.on_cloud {
                    self.cloud_token(&rivet, key);
                } else {
                    self.team.give(&rivet, Token::new(key));
                }
            }
            // The server sends a waiting request again when the window reconnects: keep what's typed.
            _ if self.form.as_ref().is_some_and(|f| f.rivet == rivet) => {}
            _ => self.form = Some(Form::new(rivet, FormKind::Token(ask))),
        }
    }

    /// A Rivet's request was answered on another device: its form here closes.
    pub(crate) fn answered(&mut self, rivet: &str) {
        if self.form.as_ref().is_some_and(|f| f.rivet == rivet) {
            self.form = None;
        }
    }

    /// Stop: every Rivet answering in the open conversation ends, its side conversations too,
    /// and the ones waiting don't start.
    fn stop_open(&mut self) {
        let open = self.open.clone();
        if self.settings.on_cloud {
            if let Some(conv) = &open {
                self.cloud_stop(conv);
            }
            return;
        }
        self.team.stop(&mut self.settings.desk, open.as_ref());
        self.save();
    }

    fn keys(&mut self, ctx: &egui::Context) {
        if let Some((k, i)) = self.bar.clone()
            && let Some(conv) = self.open.clone().filter(|c| c.key() == k)
        {
            let lines = self.settings.desk.lines(&conv);
            let worth = |j: usize| lines.get(j).is_some_and(|l| !l.text.is_empty() && l.state != LineState::Working);
            if ctx.input_mut(|inp| inp.consume_key(egui::Modifiers::COMMAND, egui::Key::ArrowUp)) {
                if let Some(j) = (0..i).rev().find(|&j| worth(j)) {
                    self.bar = Some((k.clone(), j));
                    self.focus_bar = true;
                }
            } else if ctx.input_mut(|inp| inp.consume_key(egui::Modifiers::COMMAND, egui::Key::ArrowDown)) {
                match (i + 1..lines.len()).find(|&j| worth(j)) {
                    Some(j) => {
                        self.bar = Some((k.clone(), j));
                        self.focus_bar = true;
                    }
                    None => {
                        self.bar = None;
                        self.focus_composer = true;
                    }
                }
            } else if ctx.input(|inp| inp.key_pressed(egui::Key::Escape)) && self.react.is_none() {
                self.bar = None;
                self.focus_composer = true;
            }
        }
        self.appmenu.keys(ctx);
        for id in self.settings.keys.take(ctx, |_| true) {
            self.run_action(ctx, id);
        }
        let busy = self.open.as_ref().is_some_and(|c| self.busy_in(c));
        let searching = ctx.memory(|m| m.has_focus(egui::Id::unique(SEARCH_FIELD)));
        if busy && !searching && !self.window_open() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.stop_open();
        }
    }

    /// Do what an action does: from its keys, a menu or Quick Actions.
    pub(crate) fn run_action(&mut self, ctx: &egui::Context, id: &str) {
        match id {
            "add_rivet" => self.add = Some(Draft::new(&self.settings.desk)),
            "new_room" => self.open_room_window(None),
            "integrations" => self.open_integrations(),
            "quit" => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            "view_chat" if self.open.is_some() => self.view = View::Chat,
            "view_board" => self.view = View::Tasks,
            "view_memories" => self.show_memory(None),
            "view_files" => self.view = View::Files,
            "view_routines" => self.show_routines(None),
            "sidebar" => {
                self.settings.show_sidebar = !self.settings.show_sidebar;
                self.save();
            }
            "menu_bar" => self.toggle_menubar(),
            "previous_conversation" => self.step(-1),
            "next_conversation" => self.step(1),
            "find" => ctx.memory_mut(|m| m.request_focus(egui::Id::unique(SEARCH_FIELD))),
            "quick_actions" => self.actions_panel = Some(rivet_look::quick::QuickPanel::new()),
            "preferences" => self.open_prefs(Page::Providers),
            "keyboard_shortcuts" => self.open_prefs(Page::Keyboard),
            "about" => self.open_prefs(Page::About),
            _ => {}
        }
    }

    /// A tooltip's words, with the action's key now after them when it has one.
    pub(crate) fn tip(&self, text: &str, a: &rivet_look::keys::Action) -> String {
        match self.settings.keys.shown(a) {
            k if k.is_empty() => text.to_string(),
            k => format!("{text} ({k})"),
        }
    }

    /// Quick Actions: every action, with its keys now.
    fn actions_panel(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.actions_panel.take() else { return };
        let (sidebar, bar, view) = (self.settings.show_sidebar, self.settings.show_menubar, self.view);
        let state = |a: &rivet_look::keys::Action| match a.id {
            "sidebar" => Some(sidebar),
            "menu_bar" => Some(bar),
            "view_chat" => Some(view == View::Chat),
            "view_board" => Some(view == View::Tasks),
            "view_memories" => Some(view == View::Memory),
            "view_files" => Some(view == View::Files),
            "view_routines" => Some(view == View::Routines),
            _ => None,
        };
        let mut leave_out = vec!["quick_actions"];
        if self.open.is_none() {
            leave_out.push("view_chat");
        }
        match rivet_look::keys::quick_actions(ctx, &mut panel, &self.settings.keys, &leave_out, state) {
            Some(rivet_look::keys::Quick::Run(id)) => self.run_action(ctx, id),
            Some(rivet_look::keys::Quick::Close) => {}
            None => self.actions_panel = Some(panel),
        }
    }

    /// The open conversation is read: its lines are no longer unread.
    fn mark_read(&mut self) {
        let Some(conv) = self.open.clone() else { return };
        if self.view == View::Chat && self.settings.desk.mark_seen(&conv) && !self.busy_in(&conv) {
            self.save();
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Files dragged in from other apps: the toolkit only reports them on X11, so listen on
        // Wayland too.
        if !self.wl_drops_started && !self.checking {
            self.wl_drops_started = true;
            rivet_kit::wldrop::start_for(frame, &ctx);
        }
        self.chooser.watch(frame);
        let c = self.choice();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.settings.style);
        self.look.frame(&ctx, &c, !self.checking);
        self.poll();
        self.late_cards(&ctx);
        self.fall_back();
        self.computers.want(self.settings.desk.rivets.iter().filter(|r| r.computer.on).map(|r| r.id.clone()).collect());
        if self.busy() && !self.checking {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        // A Rivet's screen takes the whole window, and the keys with it.
        if self.screen_view(ui) || self.terminal_view(ui) {
            if let Some(shot) = self.shot.as_mut() {
                shot.step(&ctx);
            }
            return;
        }
        // Before the window's own keys, so the light box takes the ones it uses.
        self.picture_viewer(&ctx);
        self.keys(&ctx);
        self.board_keys(&ctx);
        self.take_files(&ctx);
        let files = self.data().join("files");
        if self.settings.desk.files != files {
            self.settings.desk.files = files;
        }
        self.faces.know(&self.settings.desk);
        if self.settings.desk.person != self.settings.profile.address() {
            self.settings.desk.person = self.settings.profile.address();
        }
        let gone = match &self.open {
            Some(Conv::Chat(id)) => self.settings.desk.rivet(id).is_none(),
            Some(Conv::Room(id)) => self.settings.desk.room(id).is_none(),
            Some(Conv::Side(_)) => true,
            None => self.cloud.shared.open.is_none(),
        };
        if gone {
            self.open = self.settings.desk.visible().next().map(|r| Conv::Chat(r.id.clone())).or_else(|| self.settings.desk.rooms.first().map(|r| Conv::Room(r.id.clone())));
        }
        self.mark_read();
        let v = ctx.global_style().visuals.clone();
        // As in Rivet Files: the toolbar and the sidebars are one surface, and the chat sits in
        // it on a lower one, its corners rounded where it meets them.
        let chrome = v.panel_fill;
        let appmenu = self.appmenu.clone();
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        if appmenu.placement(self.settings.show_menubar) == rivet_menu::Placement::Bar {
            egui::Panel::top("riveting-menubar").show_separator_line(false).frame(egui::Frame::NONE.fill(chrome).inner_margin(egui::Margin::symmetric(6, 2))).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut rivet_menu::Menus::draw(ui), &ctx));
            });
        }
        egui::Panel::top("riveting-toolbar").show_separator_line(false).frame(toolbar::frame(chrome)).show(ui, |ui| self.toolbar(ui));
        // The status bar is there only while a notice is, so the window has no bar to read past
        // the rest of the time.
        if let Some(n) = self.note.take() {
            self.status_lines.say(&ctx, rivet_look::status::Line::problem(n, "", ""));
        }
        if let Some(n) = self.done.take() {
            self.status_lines.say(&ctx, rivet_look::status::Line::done(n));
        }
        if !self.status_lines.is_empty() {
            self.status_lines.panel(ui, "riveting-status");
        }
        let details = matches!(self.view, View::Chat | View::Memory) && self.details_rivet().is_some() && self.details_shown(&ctx);
        let narrow = !crate::details::fits(&ctx);
        // An open card's panel is at the right of the board, in the roster's place when the
        // window has no room for both.
        let (card, card_over) = self.card_panel_shown(&ctx);
        let roster = self.settings.show_sidebar && !(details && narrow) && !card_over;
        if roster {
            egui::Panel::left("riveting-roster").show_separator_line(false).resizable(false).exact_size(rivet_look::sidebar::TREE_WIDTH).frame(egui::Frame::NONE.fill(chrome).inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 10 })).show(ui, |ui| self.sidebar(ui, chrome));
        }
        if details {
            egui::Panel::right("riveting-details").show_separator_line(false).resizable(false).exact_size(crate::details::WIDTH).frame(egui::Frame::NONE.fill(chrome).inner_margin(egui::Margin { left: 14, right: 14, top: 6, bottom: 10 })).show(ui, |ui| self.details_panel(ui));
        }
        if card {
            egui::Panel::right("riveting-card").show_separator_line(false).resizable(false).exact_size(crate::board_view::WIDTH).frame(egui::Frame::NONE.fill(chrome).inner_margin(egui::Margin { left: 14, right: 14, top: 6, bottom: 10 })).show(ui, |ui| self.card_panel(ui));
        }
        let mut corner = egui::CornerRadius { nw: theme::r_lg(), ne: if details || card { theme::r_lg() } else { 0 }, sw: if !self.status_lines.is_empty() { theme::r_lg() } else { 0 }, se: if !self.status_lines.is_empty() && (details || card) { theme::r_lg() } else { 0 } };
        let mut outer = egui::Frame::NONE.fill(chrome);
        let mut inner = egui::Frame::NONE.fill(v.extreme_bg_color).inner_margin(egui::Margin { left: 22, right: 22, top: 12, bottom: 12 });
        // Retro: the chat sits on a card with an outline and a hard shadow, clear of the
        // window's edges so both show.
        if theme::retro() {
            corner = egui::CornerRadius::same(r_button());
            outer = outer.inner_margin(egui::Margin { left: if roster { 0 } else { 10 }, top: 0, right: 10, bottom: 10 });
            inner = inner.stroke(v.window_stroke).shadow(egui::Shadow { offset: [5, 5], ..v.window_shadow });
        }
        egui::CentralPanel::no_frame().frame(outer).show(ui, |ui| {
            inner.corner_radius(corner).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                match (self.view, self.open.clone()) {
                    (View::Tasks, _) => self.board(ui),
                    (View::Files, _) => self.files_view(ui),
                    (View::Routines, _) => self.routines_view(ui),
                    (View::Memory, Some(conv)) => {
                        self.conv_header(ui);
                        self.conv_memory(ui, Some(&conv))
                    }
                    (_, None) if self.cloud.shared.open.is_some() => self.shared_room(ui),
                    (View::Memory, None) => self.conv_memory(ui, None),
                    _ => {
                        self.conv_header(ui);
                        self.conversation(ui)
                    }
                }
            });
        });
        self.add_window(&ctx);
        self.archive_window(&ctx);
        self.delete_window(&ctx);
        self.room_window(&ctx);
        self.delete_room_window(&ctx);
        self.new_card_window(&ctx);
        self.delete_card_window(&ctx);
        self.prefs_window(&ctx);
        self.actions_panel(&ctx);
        self.delete_memory_window(&ctx);
        self.form_window(&ctx);
        self.routine_windows(&ctx);
        self.shot_menu(&ctx);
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
        // Links in chats and the sign-in page's address open in the desktop's browser.
        let urls: Vec<String> = ctx.output_mut(|o| {
            let (open, rest) = std::mem::take(&mut o.commands).into_iter().partition(|c| matches!(c, egui::OutputCommand::OpenUrl(_)));
            o.commands = rest;
            open.into_iter().filter_map(|c: egui::OutputCommand| if let egui::OutputCommand::OpenUrl(u) = c { Some(u.url) } else { None }).collect()
        });
        for url in urls {
            if let Err(e) = rivet_xdg::launch::open_url(&url) {
                eprintln!("Riveting: opening {url} failed: {e}");
            }
        }
    }
}

/// A column at most `most` wide in the middle of `ui`, for the chat's lines and its composer, so
/// a wide window keeps them together where they're read.
pub(crate) fn column<R>(ui: &mut egui::Ui, most: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let w = ui.available_width().min(most);
    let pad = ((ui.available_width() - w) / 2.0).floor();
    let at = Rect::from_min_size(ui.cursor().min + Vec2::new(pad, 0.0), Vec2::new(w, ui.available_height().max(0.0)));
    ui.scope_builder(egui::UiBuilder::new().max_rect(at).layout(egui::Layout::top_down(egui::Align::Min)), add).inner
}

/// A line saying what a Rivet noted, naming the Rivet as it's called now: a line kept from
/// before it was renamed still has the old name in its words.
fn noted_text(desk: &Desk, line: &Line) -> String {
    if let Some(n) = &line.noted
        && let Some(r) = n.whose.strip_prefix("rivet:").and_then(|id| desk.rivet(id))
        && let Some(at) = line.text.find(" noted")
        && !line.text[..at].contains(':')
    {
        return format!("{}{}", r.name, &line.text[at..]);
    }
    line.text.clone()
}

fn corner(modern: u8) -> u8 {
    if theme::retro() { r_button() } else { modern }
}

/// The text of a line as one row of a sidebar preview.
fn preview(desk: &Desk, conv: &Conv) -> String {
    let Some(l) = desk.lines(conv).iter().rev().find(|l| l.state != LineState::Working && l.noted.is_none() && (!l.text.is_empty() || !l.files.is_empty())) else { return String::new() };
    let attached = match l.files.len() {
        0 => String::new(),
        1 => l.files[0].clone(),
        n => format!("{n} files"),
    };
    let first = l.text.lines().find(|t| !t.trim().is_empty()).unwrap_or(&attached).trim();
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
/// A section's name as it is typed in the sidebar: a new section (no id), which takes the Rivet
/// it was made for, if any, or one being renamed.
struct SectionEdit {
    id: Option<String>,
    rivet: Option<String>,
    name: String,
    error: Option<String>,
    focus: bool,
}

/// Where a Rivet's row is in the sidebar, for dragging it somewhere else.
#[derive(Clone, PartialEq)]
enum Group {
    Pinned,
    Section(String),
    Unsorted,
}

/// A Rivet being dragged in the sidebar, by id.
struct DragRivet(String);

pub(crate) struct Row {
    /// The group and place of a Rivet's row that can be dragged.
    place: Option<(Group, usize)>,
    conv: Conv,
    pub(crate) name: String,
    pub(crate) title: String,
    pub(crate) preview: String,
    pub(crate) at: u64,
    unread: usize,
    writing: bool,
    pub(crate) faces: Vec<Face>,
    dim: bool,
    /// A room someone shares with this person, by its share: it opens through Burrow Bubble.
    pub(crate) share: Option<String>,
    /// A small tag after the name: Lead for a team's lead, Leads all for the Rivet leading every team.
    tag: Option<&'static str>,
}

impl Row {
    pub(crate) fn shared(share: String, name: String, title: String, preview: String, at: u64, writing: bool, faces: Vec<Face>) -> Row {
        Row { place: None, conv: Conv::Room(format!("share:{share}")), name, title, preview, at, unread: 0, writing, faces, dim: false, share: Some(share), tag: None }
    }
}

impl App {
    pub(crate) fn tool(&mut self, ui: &mut egui::Ui, icon: &str, fallback: &str, tip: &str, enabled: bool, selected: bool) -> bool {
        let tex = self.icon(ui.ctx(), icon);
        toolbar::icon_button(ui, tex.as_ref(), fallback, tip, enabled, selected, true, toolbar::BUTTON).clicked()
    }

    /// The menus, written once: the menu button's, the menu bar's and the panel's App Menu.
    pub(crate) fn menus(&mut self, m: &mut rivet_menu::Menus, ctx: &egui::Context) {
        use crate::keys;
        let rooms_ok = self.settings.desk.visible().count() >= 2;
        let map = self.settings.keys.clone();
        let mut asked: Vec<&'static str> = Vec::new();
        let mut run = |m: &mut rivet_menu::Menus, a: &rivet_look::keys::Action, on: bool, state: Option<(bool, bool)>| {
            let picked = match state {
                Some((true, on)) => m.radio(a.label, &map.shown(a), on),
                Some((false, on)) => m.action_check(&map, a, on),
                None => m.action(&map, a, on),
            };
            if picked {
                asked.push(a.id);
            }
        };
        m.menu("File", |m| {
            run(m, &keys::ADD_RIVET, true, None);
            run(m, &keys::NEW_ROOM, rooms_ok, None);
            m.separator();
            run(m, &keys::INTEGRATIONS, true, None);
            run(m, &keys::PREFERENCES, true, None);
            m.separator();
            run(m, &keys::QUIT, true, None);
        });
        m.menu("View", |m| {
            for (a, view) in [(keys::SHOW_CHAT, View::Chat), (keys::SHOW_BOARD, View::Tasks), (keys::SHOW_MEMORIES, View::Memory), (keys::SHOW_FILES, View::Files), (keys::SHOW_ROUTINES, View::Routines)] {
                run(m, &a, true, Some((true, self.view == view)));
            }
            m.separator();
            run(m, &keys::SIDEBAR, true, Some((false, self.settings.show_sidebar)));
            // The menu bar can't be turned back on from the panel, so only the window's own has it.
            if !m.recording() {
                run(m, &keys::MENU_BAR, true, Some((false, self.settings.show_menubar)));
            }
        });
        m.menu("Go", |m| {
            run(m, &keys::PREVIOUS_CONVERSATION, true, None);
            run(m, &keys::NEXT_CONVERSATION, true, None);
            run(m, &keys::SEARCH, true, None);
        });
        m.menu("Help", |m| {
            run(m, &keys::QUICK_ACTIONS, true, None);
            run(m, &keys::KEYBOARD_SHORTCUTS, true, None);
            run(m, &keys::ABOUT, true, None);
        });
        for id in asked {
            self.run_action(ctx, id);
        }
    }

    fn toggle_menubar(&mut self) {
        self.settings.show_menubar = !self.settings.show_menubar;
        self.save();
    }

    /// The toolbar, as Rivet Files': the menu and the sidebar's switch at the left, the search
    /// in the middle of the window, and the details' switch at the right.
    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let middle = ui.max_rect().center().x;
        let row = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = toolbar::SPACING;
            if self.appmenu.placement(self.settings.show_menubar) == rivet_menu::Placement::Hamburger {
                let ctx = ui.ctx().clone();
                rivet_menu::hamburger(ui, "Menu", |m| self.menus(m, &ctx));
            }
            let on = self.settings.show_sidebar;
            if self.tool(ui, "sidebar-show-symbolic", "◧", &self.tip(if on { "Hide the sidebar" } else { "Show the sidebar" }, &crate::keys::SIDEBAR), true, false) {
                self.settings.show_sidebar = !on;
                self.save();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let has = matches!(self.view, View::Chat | View::Memory) && self.details_rivet().is_some();
                let shown = has && self.details_shown(ui.ctx());
                if self.tool(ui, "sidebar-show-right-symbolic", "◨", if shown { "Hide the details" } else { "Show the details" }, has, false) {
                    self.toggle_details(ui.ctx());
                }
                if let Some(s) = self.cloud_sync_status() {
                    match burrow_bubble_client::ui::sync_status::show(ui, &s) {
                        Some(burrow_bubble_client::ui::sync_status::Pressed::SyncNow) => self.cloud_sync(),
                        Some(burrow_bubble_client::ui::sync_status::Pressed::Preferences) => self.open_prefs(Page::Cloud),
                        _ => {}
                    }
                }
            });
        });
        // The buttons at each side keep their room, and the search has the rest up to its widest.
        let r = row.response.rect;
        let room = (middle - r.left()).min(r.right() - middle) - (2.0 * toolbar::BUTTON.x + toolbar::SPACING + 24.0);
        let w = (2.0 * room).clamp(140.0, SEARCH_WIDTH);
        let at = Rect::from_center_size(Pos2::new(middle, r.center().y), Vec2::new(w, rivet_look::search::HEIGHT));
        ui.scope_builder(egui::UiBuilder::new().max_rect(at).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| self.search_field(ui, w));
    }

    /// Shows or hides the open Rivet's details: beside the chat in a window wide enough, else in
    /// the sidebar's place.
    fn toggle_details(&mut self, ctx: &egui::Context) {
        if crate::details::fits(ctx) {
            self.details_open = !self.details_open;
            self.settings.show_details = self.details_open;
            self.save();
        } else {
            self.details_over = !self.details_over;
        }
    }

    /// The open conversation's name at the top of the chat, in a raised pill in the middle: the
    /// face, the name and the title. A Rivet's pill, with its arrow, shows and hides its details;
    /// a room's has Room Settings and its memory at the right.
    fn conv_header(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let Some(open) = self.open.clone() else { return };
        let desk = &self.settings.desk;
        let mut faces: Vec<Face> = Vec::new();
        let (title, sub) = match &open {
            Conv::Chat(id) => {
                faces = desk.rivet(id).map(|r| vec![r.face.clone()]).unwrap_or_default();
                (desk.title(&open), desk.rivet(id).map(|r| r.title.clone()).unwrap_or_default())
            }
            Conv::Room(id) => {
                let members = desk.members(id);
                faces = members.iter().take(4).map(|r| r.face.clone()).collect();
                let mut sub = if members.len() == 1 { "1 Rivet".to_string() } else { format!("{} Rivets", members.len()) };
                if let Some(lead) = desk.lead(id) {
                    sub.push_str(&format!(" · led by {}", lead.name));
                }
                (desk.title(&open), sub)
            }
            Conv::Side(_) => (desk.title(&open), String::new()),
        };
        let computer = match &open {
            Conv::Chat(id) => self.settings.desk.rivet(id).filter(|r| r.computer.on).map(|r| match self.computers.state(id) {
                Some(rivet_computer::State::Awake) => (theme::status(ui.ctx()).success, format!("{}'s computer is on", r.name)),
                _ => (v.weak_text_color(), format!("{}'s computer is asleep, and starts when {} uses it", r.name, r.name)),
            }),
            _ => None,
        };
        let toggles = matches!(open, Conv::Chat(_)) && self.details_rivet().is_some();
        let shown = self.details_shown(ui.ctx());
        let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::hover());
        // What goes in the pill, measured first so it can sit in the middle.
        let face = if faces.len() == 1 { 32.0 } else { 26.0 };
        let step = if faces.len() > 1 { 17.0 } else { 0.0 };
        let faces_w = if faces.is_empty() { 0.0 } else { face + step * (faces.len() - 1) as f32 + 10.0 };
        let p = ui.painter().clone();
        let most = (row.width() - 120.0).max(120.0);
        let name = p.layout(title.clone(), ui_font(15.0), v.strong_text_color(), f32::INFINITY);
        let under = (!sub.is_empty()).then(|| p.layout(sub.clone(), ui_font(12.0), v.weak_text_color(), f32::INFINITY));
        let extra = if computer.is_some() { 14.0 } else { 0.0 } + if toggles { 16.0 } else { 0.0 };
        let text_w = name.size().x.max(under.as_ref().map_or(0.0, |g| g.size().x)).min(most - faces_w - extra - 28.0);
        let pill_w = 8.0 + faces_w + text_w + extra + 16.0;
        let pill = Rect::from_center_size(Pos2::new(row.center().x, row.center().y), Vec2::new(pill_w, 42.0));
        let resp = ui.interact(pill, egui::Id::unique("riveting-conv-name"), if toggles { Sense::click() } else { Sense::hover() });
        let hovered = toggles && resp.hovered();
        if theme::retro() {
            let fill = if hovered { mix(v.window_fill, v.text_color(), 0.09) } else { mix(v.window_fill, v.text_color(), 0.04) };
            ink::sticker(&p, pill, &ink::Sticker { fill, ink: theme::retro_frame(&v), shadow: theme::retro_ink(&v), radius: r_button() as f32, tilt: 0.0, lift: 3.0, line: 1.5 });
        } else {
            let fill = if hovered { mix(v.window_fill, v.text_color(), 0.09) } else { mix(v.window_fill, v.text_color(), 0.04) };
            let radius = egui::CornerRadius::same((pill.height() / 2.0) as u8);
            let shadow = egui::Shadow { offset: [0, 1], blur: 6, spread: 0, color: Color32::from_black_alpha(if v.dark_mode { 90 } else { 40 }) };
            p.add(shadow.as_shape(pill, radius));
            p.rect_filled(pill, radius, fill);
        }
        let mut x = pill.left() + 8.0;
        for (k, c) in faces.iter().enumerate() {
            self.faces.small_face(ui, Rect::from_min_size(Pos2::new(x + step * k as f32, pill.center().y - face / 2.0), Vec2::splat(face)), c);
        }
        x += faces_w;
        let clip = Rect::from_min_max(Pos2::new(x, pill.top()), Pos2::new(x + text_w, pill.bottom()));
        let tp = p.with_clip_rect(clip);
        match &under {
            Some(u) => {
                let top = pill.center().y - (name.size().y + u.size().y) / 2.0;
                tp.galley(Pos2::new(x, top), name.clone(), v.strong_text_color());
                tp.galley(Pos2::new(x, top + name.size().y), u.clone(), v.weak_text_color());
            }
            None => tp.galley(Pos2::new(x, pill.center().y - name.size().y / 2.0), name.clone(), v.strong_text_color()),
        }
        x += text_w + 6.0;
        if let Some((color, tip)) = &computer {
            let dot = Rect::from_center_size(Pos2::new(x + 4.0, pill.center().y), Vec2::splat(12.0));
            p.circle_filled(dot.center(), 4.0, *color);
            ui.interact(dot, egui::Id::unique("riveting-conv-computer"), Sense::hover()).on_hover_text(tip);
            x += 14.0;
        }
        if toggles {
            let c = Pos2::new(x + 6.0, pill.center().y);
            let pts = if shown { vec![c + Vec2::new(-2.0, -4.0), c + Vec2::new(-2.0, 4.0), c + Vec2::new(3.0, 0.0)] } else { vec![c + Vec2::new(-4.0, -2.0), c + Vec2::new(4.0, -2.0), c + Vec2::new(0.0, 3.0)] };
            p.add(egui::Shape::convex_polygon(pts, v.weak_text_color(), Stroke::NONE));
            let tip = if shown { "Hide details" } else { "Show details" };
            let resp = resp.role(Role::Button, format!("{title}. {tip}")).on_hover_text(tip);
            if resp.clicked() {
                self.toggle_details(ui.ctx());
            }
        } else {
            let _ = resp.role(Role::Label, title.clone());
        }
        if let Conv::Room(id) = &open {
            let at = Rect::from_min_max(Pos2::new(pill.right() + 8.0, row.top()), row.max);
            ui.scope_builder(egui::UiBuilder::new().max_rect(at).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
                if self.tool(ui, "document-properties-symbolic", "i", "Room Settings", true, false) {
                    self.open_room_window(Some(id.clone()));
                }
                // A room has no details, so its memory opens from here, and closes again.
                let on = self.view == View::Memory;
                if self.tool(ui, "rivet-memory-symbolic", "M", &self.tip("Room memory", &crate::keys::SHOW_MEMORIES), true, on) {
                    if on {
                        self.view = View::Chat;
                    } else {
                        self.show_memory(None);
                    }
                }
            });
        }
        ui.add_space(6.0);
    }

    /// The toolbar's search, and its results under it while there's something typed.
    fn search_field(&mut self, ui: &mut egui::Ui, w: f32) {
        let v = ui.visuals().clone();
        let find = self.icon(ui.ctx(), "edit-find-symbolic");
        let hint = self.tip("Search", &crate::keys::SEARCH);
        let out = rivet_look::search::SearchBox::new(&mut self.search, SEARCH_FIELD, &hint).width(w).icon(find.as_ref()).show(ui);
        let resp = out.response.accessible_name("Search conversations");
        // Esc empties the box first, and then lets go of it.
        if resp.has_focus() && self.search.is_empty() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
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
        let boxed = ui.min_rect();
        let at = Pos2::new((boxed.center().x - 190.0).min(ui.ctx().content_rect().right() - 388.0).max(8.0), boxed.bottom() + 6.0);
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
                        p.text(Pos2::new(r.left() + 8.0, r.top() + 13.0), Align2::LEFT_CENTER, format!("{place} · {}", h.speaker), ui_font(12.0), v.weak_text_color());
                        if h.at > 0 {
                            p.text(Pos2::new(r.right() - 8.0, r.top() + 13.0), Align2::RIGHT_CENTER, when(h.at, self.now()), ui_font(11.5), v.weak_text_color());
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

    /// Marks line `line` of `conv` and scrolls to it, as a search hit is.
    pub(crate) fn reveal_line(&mut self, conv: &Conv, line: usize) {
        self.found = Some((conv.key(), line));
        self.scroll_found = true;
    }

    /// A section heading in the sidebar, with a button at its right when there is one.
    fn heading(&mut self, ui: &mut egui::Ui, text: &str, i: usize, button: Option<(&str, &str, bool)>) -> bool {
        let buttons: Vec<(&str, &str, &str, bool)> = button.into_iter().map(|(icon, tip, enabled)| (icon, "+", tip, enabled)).collect();
        self.heading_with(ui, text, i, &buttons).is_some()
    }

    /// A sidebar heading with buttons at its right, the first rightmost. Returns which was clicked.
    fn heading_with(&mut self, ui: &mut egui::Ui, text: &str, i: usize, buttons: &[(&str, &str, &str, bool)]) -> Option<usize> {
        let v = ui.visuals().clone();
        let mut clicked = None;
        ui.horizontal(|ui| {
            if theme::retro() {
                ink::tag_heading(ui, text, 12.0, rivet_look::style::drawn(ui.ctx()).bold(i), i);
            } else {
                ui.label(RichText::new(text).size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color()).strong());
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (n, (icon, fallback, tip, enabled)) in buttons.iter().enumerate() {
                    let tex = self.icon(ui.ctx(), icon);
                    if toolbar::icon_button(ui, tex.as_ref(), fallback, tip, *enabled, false, true, Vec2::splat(24.0)).clicked() {
                        clicked = Some(n);
                    }
                }
            });
        });
        clicked
    }

    /// The Rivets in the sidebar: the pinned ones under Pinned, then each section under its
    /// heading, then the rest with no heading. With no pins and no sections that is the plain list.
    fn rivet_rows(&mut self, ui: &mut egui::Ui, side_fill: Color32) {
        let v = ui.visuals().clone();
        let desk = &self.settings.desk;
        let row_of = |r: &Rivet, group: Group, i: usize| {
            let conv = Conv::Chat(r.id.clone());
            Row {
                place: Some((group, i)),
                name: r.name.clone(),
                title: r.title.clone(),
                preview: preview(desk, &conv),
                at: last_at(desk, &conv),
                unread: desk.unread(&conv),
                writing: self.busy_in(&conv),
                faces: vec![r.face.clone()],
                dim: false,
                conv,
                share: None,
                tag: crate::team_view::tag(desk, &r.id),
            }
        };
        let pinned: Vec<Row> = desk.pinned().into_iter().enumerate().map(|(i, r)| row_of(r, Group::Pinned, i)).collect();
        let sections: Vec<(Section, Vec<Row>)> = desk.layout.sections.iter().map(|s| (s.clone(), desk.in_section(&s.id).into_iter().enumerate().map(|(i, r)| row_of(r, Group::Section(s.id.clone()), i)).collect())).collect();
        let unsorted: Vec<Row> = desk.unsorted().into_iter().enumerate().map(|(i, r)| row_of(r, Group::Unsorted, i)).collect();
        if !pinned.is_empty() {
            let resp = ui.add(egui::Label::new(RichText::new("Pinned").size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color())).sense(Sense::hover()));
            if let Some(d) = resp.dnd_release_payload::<DragRivet>() {
                self.drop_rivet(&d.0, Group::Pinned, usize::MAX);
            }
            for row in pinned {
                self.row(ui, row, side_fill);
            }
        }
        for (s, rows) in sections {
            if self.section_edit.as_ref().is_some_and(|e| e.id.as_deref() == Some(&s.id)) {
                self.section_field(ui);
            } else {
                self.section_heading(ui, &s, rows.len());
            }
            if !s.collapsed {
                if rows.is_empty() {
                    ui.add(egui::Label::new(RichText::new("Drag a Rivet here, or right-click one and pick Move to Section.").size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color())).wrap());
                }
                for row in rows {
                    self.row(ui, row, side_fill);
                }
            }
        }
        if self.section_edit.as_ref().is_some_and(|e| e.id.is_none()) {
            self.section_field(ui);
        }
        if !unsorted.is_empty() && (!self.settings.desk.layout.sections.is_empty() || !self.settings.desk.layout.pinned.is_empty()) {
            ui.add_space(4.0);
            ui.separator();
        }
        for row in unsorted {
            self.row(ui, row, side_fill);
        }
    }

    /// A section's heading: its name, which folds and unfolds it, and its menu on right-click.
    fn section_heading(&mut self, ui: &mut egui::Ui, s: &Section, count: usize) {
        let v = ui.visuals().clone();
        ui.add_space(6.0);
        let name = crate::team_view::heading(&self.settings.desk, &s.id).unwrap_or_else(|| s.name.clone());
        let label = if s.collapsed && count > 0 { format!("{name} ({count})") } else { name };
        let resp = disclosure(ui, !s.collapsed, RichText::new(label).size(12.0 * rivet_look::fonts::scale()).strong(), v.weak_text_color());
        let resp = resp.role(Role::Button, s.name.clone()).expanded(!s.collapsed).on_hover_text(if s.collapsed { "Show its Rivets" } else { "Hide its Rivets" });
        if resp.clicked() && self.settings.desk.collapse(&s.id, !s.collapsed) {
            self.save();
        }
        if let Some(d) = resp.dnd_release_payload::<DragRivet>() {
            self.drop_rivet(&d.0, Group::Section(s.id.clone()), usize::MAX);
        }
        rivet_menu::context(&resp, |m| self.section_menu(m, &s.id));
    }

    fn section_menu(&mut self, m: &mut rivet_menu::Menus, id: &str) {
        let sections = &self.settings.desk.layout.sections;
        let Some(i) = sections.iter().position(|s| s.id == id) else { return };
        let last = sections.len() - 1;
        let name = sections[i].name.clone();
        if m.item("Rename…", "", true) {
            self.section_edit = Some(SectionEdit { id: Some(id.to_string()), rivet: None, name, error: None, focus: true });
        }
        if m.item("Move Up", "", i > 0) {
            self.settings.desk.move_section(id, i - 1);
            self.save();
        }
        if m.item("Move Down", "", i < last) {
            self.settings.desk.move_section(id, i + 1);
            self.save();
        }
        self.lead_menu(m, id);
        m.separator();
        if m.item("Delete Section", "", true) {
            self.settings.desk.delete_section(id);
            self.save();
        }
    }

    /// The field a section's name is typed in. Enter keeps it and Escape leaves it as it was.
    fn section_field(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let Some(edit) = self.section_edit.as_mut() else { return };
        ui.add_space(6.0);
        let resp = ui.add(egui::TextEdit::singleline(&mut edit.name).hint_text("Section name").desired_width(f32::INFINITY).background_color(v.widgets.inactive.weak_bg_fill)).accessible_name("Section name");
        if std::mem::take(&mut edit.focus) {
            resp.request_focus();
        }
        if let Some(e) = &edit.error {
            ui.add(egui::Label::new(RichText::new(e).size(12.0 * rivet_look::fonts::scale()).color(theme::status(ui.ctx()).danger)).wrap());
        }
        let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if escape || (resp.lost_focus() && !enter) {
            self.section_edit = None;
            return;
        }
        if !enter {
            return;
        }
        let Some(edit) = self.section_edit.take() else { return };
        let desk = &mut self.settings.desk;
        let done = match &edit.id {
            Some(id) => desk.rename_section(id, &edit.name),
            None => desk.add_section(&edit.name).map(|id| {
                if let Some(r) = &edit.rivet {
                    desk.put_in_section(r, Some(&id), usize::MAX);
                }
            }),
        };
        match done {
            Ok(()) => self.save(),
            Err(e) => self.section_edit = Some(SectionEdit { error: Some(e), focus: true, ..edit }),
        }
    }

    /// A Rivet dropped on a group, before the row that was at `at` in it.
    fn drop_rivet(&mut self, id: &str, group: Group, at: usize) {
        let desk = &mut self.settings.desk;
        let shown: Vec<String> = match &group {
            Group::Pinned => desk.pinned().iter().map(|r| r.id.clone()).collect(),
            Group::Section(s) => desk.in_section(s).iter().map(|r| r.id.clone()).collect(),
            Group::Unsorted => Vec::new(),
        };
        let at = match shown.iter().position(|r| r == id) {
            Some(from) if from < at => at - 1,
            _ => at,
        };
        let others: Vec<&String> = shown.iter().filter(|r| *r != id).collect();
        let before = others.get(at).map(|r| r.to_string());
        let changed = match &group {
            Group::Pinned => {
                let list: Vec<&String> = desk.layout.pinned.iter().filter(|r| *r != id).collect();
                let i = before.and_then(|b| list.iter().position(|r| **r == b)).unwrap_or(list.len());
                desk.pin(id, i)
            }
            Group::Section(s) => {
                let list: Vec<String> = desk.layout.sections.iter().find(|x| &x.id == s).map(|x| x.rivets.iter().filter(|r| *r != id).cloned().collect()).unwrap_or_default();
                let i = before.and_then(|b| list.iter().position(|r| *r == b)).unwrap_or(list.len());
                desk.put_in_section(id, Some(s), i)
            }
            Group::Unsorted => desk.put_in_section(id, None, 0),
        };
        if changed {
            self.save();
        }
    }

    /// A Rivet's right-click menu in the sidebar.
    fn rivet_menu(&mut self, m: &mut rivet_menu::Menus, id: &str) {
        let desk = &self.settings.desk;
        let pinned = desk.is_pinned(id);
        let current = desk.section_of(id).map(|s| s.id.clone());
        let sections: Vec<(String, String)> = desk.layout.sections.iter().map(|s| (s.id.clone(), s.name.clone())).collect();
        if m.item(if pinned { "Unpin" } else { "Pin" }, "", true) {
            let desk = &mut self.settings.desk;
            if pinned {
                desk.unpin(id)
            } else {
                desk.pin(id, usize::MAX)
            };
            self.save();
        }
        m.menu("Move to Section", |m| {
            for (sid, name) in &sections {
                if m.radio(name, "", current.as_ref() == Some(sid) && !pinned) {
                    self.settings.desk.put_in_section(id, Some(sid), usize::MAX);
                    self.save();
                }
            }
            if current.is_some() && m.item("No Section", "", true) {
                self.settings.desk.put_in_section(id, None, 0);
                self.save();
            }
            if !sections.is_empty() {
                m.separator();
            }
            if m.item("New Section…", "", true) {
                self.section_edit = Some(SectionEdit { id: None, rivet: Some(id.to_string()), name: String::new(), error: None, focus: true });
            }
        });
        self.overall_button(m, id);
        m.separator();
        if m.item("Show Details", "", true) {
            self.show_details(id);
        }
        m.separator();
        if m.item("Archive…", "", true) {
            self.ask_archive(id.to_string(), false);
        }
    }

    /// Sample pins and sections for screenshots: more Rivets, two pinned, and General, Dev and
    /// Clients, with Dev folded for sections-folded and Kai's menu open for sections-menu.
    fn sample_sections(&mut self, scene: &str) {
        let desk = &mut self.settings.desk;
        for (name, title) in [("Rex", "Builds"), ("Juno", "Acme account"), ("Pia", "Reviews"), ("Lou", "Reading list")] {
            let _ = desk.add(NewRivet { name: name.into(), title: title.into(), soul: String::new(), model: String::new() });
        }
        desk.pin("nova", 0);
        desk.pin("ada", 1);
        for (name, rivets) in [("General", &["kai"][..]), ("Dev", &["milo", "rex"][..]), ("Clients", &["juno", "pia"][..])] {
            if let Ok(id) = desk.add_section(name) {
                for r in rivets {
                    desk.put_in_section(r, Some(&id), usize::MAX);
                }
            }
        }
        if scene == "sections-folded" {
            desk.collapse("dev", true);
        }
        if scene == "sections-menu" {
            self.shot_menu = Some("kai".into());
        }
    }

    /// Screenshots only: a Rivet's menu drawn open beside its row, as a right-click opens it.
    fn shot_menu(&mut self, ctx: &egui::Context) {
        let Some(id) = self.shot_menu.clone() else { return };
        let Some(rect) = ctx.data(|d| d.get_temp::<Rect>(egui::Id::unique(("riveting-row", id.as_str())))) else {
            ctx.request_repaint();
            return;
        };
        egui::Area::new(egui::Id::unique("riveting-shot-menu")).order(egui::Order::Foreground).fixed_pos(rect.center()).show(ctx, |ui| {
            egui::Frame::menu(ui.style()).show(ui, |ui| {
                egui::containers::menu::menu_style(ui.style_mut());
                self.rivet_menu(&mut rivet_menu::Menus::popup(ui), &id);
            });
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, side_fill: Color32) {
        let v = ui.visuals().clone();
        self.views_nav(ui);
        ui.add_space(12.0);
        let (add_tip, room_tip) = (self.tip("Add a Rivet", &crate::keys::ADD_RIVET), self.tip("New Room", &crate::keys::NEW_ROOM));
        egui::ScrollArea::vertical().id_salt("sidebar").max_height((ui.available_height() - 40.0).max(40.0)).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            match self.heading_with(ui, "Rivets", 0, &[("list-add-symbolic", "+", add_tip.as_str(), true), ("folder-new-symbolic", "▤", "New Section", true)]) {
                Some(0) => self.add = Some(Draft::new(&self.settings.desk)),
                Some(_) => self.section_edit = Some(SectionEdit { id: None, rivet: None, name: String::new(), error: None, focus: true }),
                None => {}
            }
            if self.settings.desk.visible().next().is_none() {
                ui.add(egui::Label::new(RichText::new("No Rivets yet. Add one to start a chat.").size(12.5 * rivet_look::fonts::scale()).color(v.weak_text_color())).wrap());
            }
            self.rivet_rows(ui, side_fill);
            ui.add_space(14.0);
            let rooms_ok = self.settings.desk.visible().count() >= 2;
            if self.heading(ui, "Rooms", 1, Some(("list-add-symbolic", if rooms_ok { room_tip.as_str() } else { "A room needs two Rivets or more" }, rooms_ok))) {
                self.open_room_window(None);
            }
            let desk = &self.settings.desk;
            let rooms: Vec<Row> = desk
                .rooms
                .iter()
                .map(|room| {
                    let conv = Conv::Room(room.id.clone());
                    let members = desk.members(&room.id);
                    let mut faces: Vec<Face> = desk.lead(&room.id).into_iter().chain(members.iter().copied()).map(|r| r.face.clone()).collect();
                    faces.dedup();
                    Row { place: None, name: room.name.clone(), title: String::new(), preview: preview(desk, &conv), at: last_at(desk, &conv), unread: desk.unread(&conv), writing: self.busy_in(&conv), faces, dim: false, conv, share: None, tag: None }
                })
                .collect();
            if rooms.is_empty() {
                ui.add(egui::Label::new(RichText::new("No rooms yet. A room is a chat with several Rivets at once.").size(12.5 * rivet_look::fonts::scale()).color(v.weak_text_color())).wrap());
            }
            for row in rooms {
                self.row(ui, row, side_fill);
            }
            let shared: Vec<Row> = self.cloud.shared.list.iter().filter_map(crate::shared_view::row).collect();
            if !shared.is_empty() {
                ui.add_space(14.0);
                self.heading(ui, "Shared with you", 2, None);
                for row in shared {
                    self.row(ui, row, side_fill);
                }
            }
            let archived: Vec<Row> =
                self.settings.desk.archived().map(|r| Row { place: None, conv: Conv::Chat(r.id.clone()), name: r.name.clone(), title: r.title.clone(), preview: String::new(), at: 0, unread: 0, writing: false, faces: vec![r.face.clone()], dim: true, share: None, tag: None }).collect();
            if archived.is_empty() {
                return;
            }
            ui.add_space(14.0);
            let resp = disclosure(ui, self.show_archived, RichText::new(format!("Archived ({})", archived.len())).size(12.0 * rivet_look::fonts::scale()).strong(), v.weak_text_color());
            let resp = resp.role(Role::Button, "Archived Rivets").expanded(self.show_archived).on_hover_text(if self.show_archived { "Hide archived Rivets" } else { "Show archived Rivets" });
            if resp.clicked() {
                self.show_archived = !self.show_archived;
            }
            if self.show_archived {
                for row in archived {
                    self.row(ui, row, side_fill);
                }
            }
        });
        ui.add_space(6.0);
        self.sidebar_foot(ui);
    }

    /// The views, a row of icon buttons across the top of the sidebar: Chat, Board and Files, each
    /// named with its shortcut in its tooltip. The open one is drawn selected, and Board carries
    /// how many cards are late. Memory and Routines open from a Rivet's details and from Menu.
    fn views_nav(&mut self, ui: &mut egui::Ui) {
        let open = self.open.is_some();
        let late = self.late_shown();
        let views = [(View::Chat, "rivet-chat-symbolic", "C", self.tip("Chat", &crate::keys::SHOW_CHAT)), (View::Tasks, "rivet-board-symbolic", "B", self.tip("Board", &crate::keys::SHOW_BOARD)), (View::Files, "document-open-symbolic", "F", self.tip("Files", &crate::keys::SHOW_FILES))];
        let gap = 4.0;
        let w = ((ui.available_width() - gap * (views.len() - 1) as f32) / views.len() as f32).max(28.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (view, icon, fallback, tip) in views {
                let enabled = view != View::Chat || open;
                let sel = self.view == view;
                let tex = self.icon(ui.ctx(), icon);
                let resp = toolbar::icon_button(ui, tex.as_ref(), fallback, &tip, enabled, sel, !sel, Vec2::new(w, 30.0));
                let resp = resp.on_disabled_hover_text(format!("{tip}: open a chat or room first"));
                let resp = match late.filter(|_| view == View::Tasks) {
                    Some(n) => {
                        // A pill at the button's corner with the count in it, in the late tag's colors.
                        let warn = theme::status(ui.ctx()).warning;
                        let fg = crate::board_view::warn_text(ui);
                        let p = ui.painter();
                        let g = p.layout_no_wrap(n.min(99).to_string(), ui_font(11.0), fg);
                        let w = (g.size().x + 10.0).max(18.0);
                        let pill = Rect::from_min_size(Pos2::new(resp.rect.right() - w - 2.0, resp.rect.top() - 4.0), Vec2::new(w, 18.0));
                        p.rect(pill, 9.0, mix(ui.visuals().window_fill, warn, 0.22), Stroke::new(1.0, warn), egui::StrokeKind::Inside);
                        p.galley(pill.center() - g.size() / 2.0, g, fg);
                        let cards = if n == 1 { "1 late card".to_string() } else { format!("{n} late cards") };
                        resp.role(egui::accesskit::Role::Button, format!("Board, {cards}"))
                    }
                    None => resp,
                };
                if resp.clicked() {
                    self.view = view;
                }
            }
        });
    }

    /// The foot of the sidebar: the usage meter, archiving or restoring the open Rivet,
    /// Integrations (Preferences, open at that page) and Preferences.
    fn sidebar_foot(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            self.usage_button(ui);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if self.tool(ui, "rivet-sliders-symbolic", "⚙", &self.tip("Preferences", &crate::keys::PREFERENCES), true, self.prefs.is_some()) {
                    self.open_prefs(Page::Providers);
                }
                let on_integrations = self.prefs.as_ref().is_some_and(|p| p.page() == Page::Integrations);
                if self.tool(ui, "application-x-addon-symbolic", "I", "Integrations", true, on_integrations) {
                    self.open_integrations();
                }
                let Some(Conv::Chat(id)) = self.open.clone() else { return };
                let Some(r) = self.settings.desk.rivet(&id).cloned() else { return };
                if !r.archived {
                    if self.tool(ui, "mail-archive-symbolic", "⬇", &format!("Archive {}…", r.name), true, false) {
                        self.ask_archive(r.id.clone(), false);
                    }
                    return;
                }
                if self.tool(ui, "user-trash-symbolic", "✕", &format!("Delete {}…", r.name), true, false) {
                    self.delete = Some((r.id.clone(), windows::WinState::new(86, Vec2::new(400.0, 170.0))));
                }
                if ui.button("Restore").on_hover_text(format!("Put {} back in the sidebar", r.name)).clicked() && self.settings.desk.restore(&r.id) {
                    self.save();
                }
            });
        });
    }

    /// One conversation in the sidebar: faces, the name and title, the time of the last line,
    /// that line, and how many lines are unread, or that a Rivet is writing.
    fn row(&mut self, ui: &mut egui::Ui, row: Row, side_fill: Color32) {
        let v = ui.visuals().clone();
        let selected = match &row.share {
            Some(s) => self.cloud.shared.open.as_ref() == Some(s) && self.view != View::Tasks,
            None => self.open.as_ref() == Some(&row.conv) && self.view != View::Tasks,
        };
        let h = if row.dim { 40.0 } else { 54.0 };
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), if row.place.is_some() { Sense::click_and_drag() } else { Sense::click() });
        let p = ui.painter_at(r.expand(4.0));
        if let (Some((group, i)), Conv::Chat(id)) = (&row.place, &row.conv) {
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(("riveting-row", id.as_str())), r));
            resp.dnd_set_drag_payload(DragRivet(id.clone()));
            if resp.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            }
            let below = ui.ctx().pointer_hover_pos().is_some_and(|pos| pos.y > r.center().y);
            if resp.dnd_hover_payload::<DragRivet>().is_some_and(|d| &d.0 != id) {
                let y = if below { r.bottom() + 2.0 } else { r.top() - 2.0 };
                p.hline(r.x_range(), y, Stroke::new(2.0, v.selection.bg_fill));
            }
            if let Some(d) = resp.dnd_release_payload::<DragRivet>() {
                self.drop_rivet(&d.0, group.clone(), i + below as usize);
            }
        }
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
            [one] => self.faces.small_face(ui, Rect::from_min_size(Pos2::new(r.left() + 7.0, top), Vec2::splat(face)), one),
            [a, b, ..] => {
                let small = face * 0.72;
                self.faces.small_face(ui, Rect::from_min_size(Pos2::new(r.left() + 7.0, top), Vec2::splat(small)), a);
                self.faces.small_face(ui, Rect::from_min_size(Pos2::new(r.left() + 7.0 + face - small, top + face - small), Vec2::splat(small)), b);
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
        let fg = if row.unread > 0 && !selected { v.strong_text_color() } else { fg };
        let name = p.layout_no_wrap(row.name.clone(), ui_font(14.0), fg);
        let name_w = name.size().x.min(name_right - x);
        p.with_clip_rect(Rect::from_min_max(Pos2::new(x, r.top()), Pos2::new(x + name_w, r.bottom()))).galley(Pos2::new(x, line1_y), name.clone(), fg);
        let mut after = x + name_w;
        if let Some(tag) = row.tag {
            let g = p.layout_no_wrap(tag.to_string(), ui_font(10.5), weak);
            let pill = Rect::from_min_size(Pos2::new(after + 6.0, line1_y + 2.0), Vec2::new(g.size().x + 10.0, g.size().y + 1.0));
            if pill.right() < name_right {
                p.rect_stroke(pill, r_sm(), Stroke::new(1.0, weak.gamma_multiply(0.7)), egui::StrokeKind::Inside);
                p.galley(Pos2::new(pill.left() + 5.0, pill.top() + 0.5), g, weak);
                after = pill.right();
            }
        }
        if after + 8.0 < name_right && !row.title.is_empty() {
            let tx = after + 7.0;
            let title = p.layout_no_wrap(row.title.clone(), ui_font(12.0), weak);
            p.with_clip_rect(Rect::from_min_max(Pos2::new(tx, r.top()), Pos2::new(name_right, r.bottom()))).galley(Pos2::new(tx, line1_y + 2.0), title, weak);
        }
        if !row.dim {
            let mut text_right = right;
            if row.unread > 0 {
                let accent = v.selection.bg_fill;
                let n = p.layout_no_wrap(row.unread.min(99).to_string(), ui_font(11.0), theme::on(accent));
                let w = (n.size().x + 12.0).max(20.0);
                let pill = Rect::from_min_size(Pos2::new(right - w, r.top() + 29.0), Vec2::new(w, 18.0));
                p.rect_filled(pill, pill.height() / 2.0, accent);
                p.galley(pill.center() - n.size() / 2.0, n, theme::on(accent));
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
        if let Some(share) = &row.share {
            if resp.clicked() {
                self.open_shared(share);
            }
            return;
        }
        if resp.clicked() {
            self.open_conv(row.conv.clone());
        }
        rivet_menu::context(&resp, |m| match &row.conv {
            Conv::Chat(id) if row.dim => {
                if m.item("Restore", "", true) && self.settings.desk.restore(id) {
                    self.save();
                }
                if m.item("Delete…", "", true) {
                    self.delete = Some((id.clone(), windows::WinState::new(86, Vec2::new(400.0, 170.0))));
                }
            }
            Conv::Chat(id) => self.rivet_menu(m, id),
            Conv::Room(id) => {
                if m.item("Room Settings…", "", true) {
                    self.open_room_window(Some(id.clone()));
                }
                m.separator();
                if m.item("Delete Room…", "", true) {
                    self.delete_room = Some((id.clone(), windows::WinState::new(87, Vec2::new(400.0, 160.0))));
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
            ui.add(egui::Label::new(RichText::new("Rivets are helpers you chat with, answering through Claude, Codex or Grok with your own sign-in.").color(v.weak_text_color())).wrap());
            ui.add_space(18.0);
            ui.label(RichText::new("What should your Rivets call you?").strong());
            ui.add_space(4.0);
            let hint = self.settings.profile.address();
            ui.add(egui::TextEdit::singleline(&mut self.settings.profile.call_me).hint_text(hint).desired_width(260.0).background_color(v.widgets.inactive.weak_bg_fill)).accessible_name("What Rivets call you");
            if self.settings.profile.name.trim().is_empty() && !fallback.is_empty() {
                ui.label(RichText::new(format!("Your lines show as {fallback}. Change it in Preferences, Profile.")).small().color(v.weak_text_color()));
            }
            ui.add_space(18.0);
            if ui.add(egui::Button::new(RichText::new("Add Your First Rivet…").color(theme::on(accent))).fill(accent)).clicked() {
                self.save();
                self.add = Some(Draft::new(&self.settings.desk));
            }
        });
    }

    /// A page's empty state: the first sentence of `text` as its title, the rest under it.
    pub(crate) fn empty(ui: &mut egui::Ui, text: &str) {
        let (title, line) = text.split_once(". ").unwrap_or((text.trim_end_matches('.'), ""));
        rivet_look::empty::page(ui, None, title, line, "");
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
        egui::Panel::bottom("riveting-composer").show_separator_line(false).frame(egui::Frame::NONE.inner_margin(egui::Margin { left: 0, right: 0, top: 10, bottom: 0 })).show(ui, |ui| {
            column(ui, CHAT_WIDTH, |ui| match &archived {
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
                                    self.show_details(id);
                                }
                            });
                        });
                        ui.add_space(8.0);
                    }
                    let off = self.cloud_status(ui);
                    ui.add_enabled_ui(!off, |ui| self.composer(ui, &conv));
                }
            })
        });
        let lines = self.settings.desk.lines(&conv).to_vec();
        if lines.is_empty() {
            // An empty conversation introduces who is in it, and what to say first.
            let desk = &self.settings.desk;
            let (faces, name, sub, text): (Vec<Face>, String, String, String) = match &conv {
                Conv::Chat(id) => match desk.rivet(id) {
                    Some(r) if r.archived => (vec![r.face.clone()], r.name.clone(), r.title.clone(), format!("You and {} have no messages.", r.name)),
                    Some(r) => (vec![r.face.clone()], r.name.clone(), r.title.clone(), format!("Nothing here yet. Say what {} is for, and it takes it from there.", r.name)),
                    None => (Vec::new(), String::new(), String::new(), String::new()),
                },
                Conv::Room(id) => {
                    let members = desk.members(id);
                    let sub = desk.lead(id).map(|l| format!("Led by {}", l.name)).unwrap_or_default();
                    (members.iter().take(4).map(|r| r.face.clone()).collect(), desk.title(&conv), sub, "Nothing here yet. Name a Rivet with @, or write @everyone and the lead will split it.".into())
                }
                Conv::Side(_) => (Vec::new(), String::new(), String::new(), String::new()),
            };
            let v = ui.visuals().clone();
            ui.add_space((ui.available_height() * 0.25).max(24.0));
            ui.vertical_centered(|ui| {
                ui.set_max_width(420.0);
                if !faces.is_empty() {
                    let size = if faces.len() == 1 { 72.0 } else { 52.0 };
                    let step = size * 0.72;
                    let (row, _) = ui.allocate_exact_size(Vec2::new(size + step * (faces.len() - 1) as f32, size), Sense::hover());
                    for (k, c) in faces.iter().enumerate() {
                        self.faces.small_face(ui, Rect::from_min_size(Pos2::new(row.left() + step * k as f32, row.top()), Vec2::splat(size)), c);
                    }
                    ui.add_space(10.0);
                }
                ui.label(RichText::new(name).font(ui_font(20.0)).color(v.strong_text_color()));
                if !sub.is_empty() {
                    ui.label(RichText::new(sub).size(13.0 * rivet_look::fonts::scale()).color(v.weak_text_color()));
                }
                ui.add_space(10.0);
                ui.add(egui::Label::new(RichText::new(text).color(v.weak_text_color())).wrap());
            });
            return;
        }
        let asking = self.form.as_ref().filter(|f| matches!(f.kind, FormKind::Token(_))).map(|f| f.rivet.clone());
        let key = conv.key();
        let now = self.now();
        let jump = std::mem::take(&mut self.jump);
        let out = egui::ScrollArea::vertical().id_salt(("conversation", key.clone())).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
            column(ui, CHAT_WIDTH, |ui| {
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
                        if let Some(key) = &line.run {
                            self.run_line(ui, &line.text, key);
                            continue;
                        }
                        let color = if line.state == LineState::Note { ui.visuals().weak_text_color() } else { theme::status(ui.ctx()).danger };
                        let mut undo = false;
                        let change = line.change.as_ref().and_then(|id| self.settings.desk.change(id)).map(|c| (c.id.clone(), c.state));
                        let said = noted_text(&self.settings.desk, line);
                        ui.horizontal(|ui| {
                            ui.add_space(48.0);
                            let text = match (&line.noted, &change) {
                                (Some(n), _) if n.undone => format!("{said} (undone)"),
                                (_, Some((_, rivet_team::changes::State::Undone))) => format!("{said} (undone)"),
                                _ => said,
                            };
                            // The words wrap in the column, and Undo follows the last of them.
                            ui.vertical(|ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.add(egui::Label::new(RichText::new(text).size(13.0 * rivet_look::fonts::scale()).italics().color(color)).wrap());
                                    if line.noted.as_ref().is_some_and(|n| !n.undone) {
                                        undo = ui.small_button("Undo").on_hover_text("Take this back out of the memory").clicked();
                                    }
                                    if let Some((_, rivet_team::changes::State::Applied)) = &change {
                                        undo = ui.small_button("Undo").on_hover_text("Put the Rivet back as it was").clicked();
                                    }
                                });
                            });
                        });
                        match (&change, undo) {
                            (Some((id, _)), true) => self.undo_change(id),
                            (None, true) => self.undo_noted(&conv, i),
                            _ => {}
                        }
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
                self.needs_you(ui, &conv);
                self.integration_asks(ui, &conv);
                self.routine_cards(ui, &conv);
                self.offer_cards(ui, &conv);
                self.change_cards(ui, &conv);
                ui.add_space(12.0);
                if jump {
                    ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
                }
            })
        });
        let below = out.content_size.y - out.state.clamped_offset().y - out.inner_rect.height();
        if below > 120.0 {
            let r = Rect::from_center_size(Pos2::new(out.inner_rect.center().x, out.inner_rect.bottom() - 22.0), Vec2::new(150.0, 28.0));
            let v = ui.visuals().clone();
            let resp = ui.interact(r, egui::Id::unique(("riveting-jump", &key)), Sense::click()).on_hover_text("Scroll to the newest message").role(Role::Button, "Jump to the latest");
            let fill = if resp.hovered() { v.widgets.hovered.bg_fill } else { v.window_fill };
            ui.painter().rect(r, corner(14), fill, v.widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "↓ Jump to the latest", ui_font(12.5), v.text_color());
            if resp.clicked() {
                self.jump = true;
                ui.ctx().request_repaint();
            }
        }
    }

    /// Your bubbles' color in `conv` when it isn't the accent: the Rivet's, in its own chat, with
    /// Look's Chat setting on. Rooms and side conversations keep the accent.
    fn my_color(&self, conv: &Conv) -> Option<Color32> {
        let Conv::Chat(id) = conv else { return None };
        let [r, g, b] = self.settings.desk.rivet(id).filter(|_| self.settings.rivet_bubbles)?.face.color;
        Some(Color32::from_rgb(r, g, b))
    }

    /// One said line. Yours sit on the right in the accent; a Rivet's sit on the left in a
    /// raised bubble, with its face, name and time over the first of a run of lines. Pointing
    /// at a bubble shows its time, and for a Rivet the provider and model it answers with.
    #[allow(clippy::too_many_arguments)]
    fn said(&mut self, ui: &mut egui::Ui, conv: &Conv, i: usize, line: &Line, follows: bool, face: f32, asking: Option<&str>) {
        let rivet = self.settings.desk.by_name(&line.speaker).cloned();
        let mine = line.speaker == PERSON;
        let weak = ui.visuals().weak_text_color();
        ui.add_space(if follows { 3.0 } else { 14.0 * face / 36.0 });
        let max_w = (ui.available_width() * 0.78).min(580.0);
        let working = (line.state == LineState::Working).then(|| self.team.elapsed(conv, i).unwrap_or(0));
        // The keyboard's hover bar (Ctrl+Up) shows the same details as pointing does.
        let pointed = self.bar.as_ref().is_some_and(|(k, l)| *k == conv.key() && *l == i);
        let shown = if mine {
            ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                if let Some(r) = line.reply
                    && let Some(q) = self.settings.desk.lines(conv).get(r).cloned()
                {
                    self.quote(ui, conv, r, &q);
                }
                if !line.text.is_empty() {
                    // A right-aligned bubble can't shrink to its text by itself, so measure it.
                    let g = ui.painter().layout(markdown::plain_text(&line.text), ui_font(14.0), weak, max_w - 24.0);
                    let w = (g.size().x + 30.0).min(max_w);
                    let b = bubble(ui, true, self.my_color(conv), !follows, w, |ui| markdown::show(ui, &line.text, 14.0, None));
                    if line.at > 0 && (pointed || ui.rect_contains_pointer(b)) {
                        ui.painter().text(Pos2::new(b.left() - 8.0, b.center().y), Align2::RIGHT_CENTER, clock(line.at), ui_font(11.0), weak);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| self.extras(ui, conv, i, line));
            })
        } else {
            ui.horizontal_top(|ui| {
                let (fr, _) = ui.allocate_exact_size(Vec2::new(face + 4.0, if follows { 4.0 } else { face + 4.0 }), Sense::hover());
                if !follows {
                    let fr = Rect::from_min_size(fr.min, Vec2::splat(face));
                    match &rivet {
                        Some(r) => self.faces.small_face(ui, fr, &r.face),
                        None => person_face(ui, fr, &self.me()),
                    }
                }
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    if !follows {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(line.speaker.clone()).font(ui_font(14.0 * face.max(30.0) / 36.0)).color(ui.visuals().strong_text_color()));
                            let lead = matches!(conv, Conv::Room(id) if rivet.as_ref().is_some_and(|r| self.settings.desk.room(id).and_then(|room| room.lead.as_deref()) == Some(r.id.as_str())));
                            if lead {
                                chip(ui, "Lead");
                            }
                            let what = match &rivet {
                                Some(r) if r.archived => format!("{}, archived", r.title),
                                Some(r) => r.title.clone(),
                                None => String::new(),
                            };
                            ui.label(RichText::new(what).size(12.0 * rivet_look::fonts::scale()).color(weak));
                            if line.at > 0 && line.state != LineState::Working {
                                ui.label(RichText::new(clock(line.at)).size(11.5 * rivet_look::fonts::scale()).color(weak));
                            }
                        });
                    }
                    if let Some(r) = line.reply
                        && let Some(q) = self.settings.desk.lines(conv).get(r).cloned()
                    {
                        self.quote(ui, conv, r, &q);
                    }
                    self.reasoning_line(ui, conv, i, line, working, asking.is_some() && asking == rivet.as_ref().map(|r| r.id.as_str()));
                    if working.is_some() && line.text.is_empty() {
                        bubble(ui, false, None, !follows, 80.0, |ui| typing(ui, weak));
                    }
                    if !line.text.is_empty() {
                        let failed = (line.state == LineState::Failed).then(|| theme::status(ui.ctx()).danger);
                        let b = bubble(ui, false, None, !follows, max_w, |ui| markdown::show(ui, &line.text, 14.0, failed));
                        if (pointed || ui.rect_contains_pointer(b)) && line.state != LineState::Working {
                            let mut about = rivet.as_ref().map(|r| self.answers_with(r)).unwrap_or_default();
                            if follows && line.at > 0 {
                                about = if about.is_empty() { clock(line.at) } else { format!("{about} · {}", clock(line.at)) };
                            }
                            // Beside the bubble where the column has room for it, else just under its end.
                            let g = ui.painter().layout_no_wrap(about, ui_font(11.0), weak);
                            let at = if b.right() + 8.0 + g.size().x <= ui.max_rect().right() { Pos2::new(b.right() + 8.0, b.bottom() - 2.0 - g.size().y) } else { Pos2::new(b.right() - g.size().x, b.bottom() + 2.0) };
                            ui.painter().galley(at, g, weak);
                        }
                    }
                    self.extras(ui, conv, i, line);
                    let last = !matches!(conv, Conv::Side(_)) && self.settings.desk.lines(conv).len() == i + 1;
                    if line.state == LineState::Failed && last && !self.team.busy_in(conv) && self.settings.desk.last_ask(conv).is_some() && ui.button("Try Again").on_hover_text("Send your last message again").clicked() {
                        self.retry = true;
                    }
                });
            })
        };
        if line.state == LineState::Working || line.text.is_empty() && line.files.is_empty() {
            return;
        }
        let key = (conv.key(), i);
        let by_keys = self.bar.as_ref() == Some(&key);
        let picking = self.react.as_ref() == Some(&key) || self.more.as_ref() == Some(&key);
        if !(ui.rect_contains_pointer(shown.response.rect.expand(4.0)) || by_keys || picking) {
            return;
        }
        let v = ui.visuals().clone();
        let now = ui.input(|inp| inp.time);
        let copied = self.copied.as_ref().is_some_and(|(k, t)| *k == key && now - t < 1.5);
        if copied {
            ui.ctx().request_repaint_after(Duration::from_millis(300));
        }
        // The hover bar: React, Reply, and more. Side conversations are the Rivets', so only Copy.
        let side = matches!(conv, Conv::Side(_));
        let size = Vec2::new(30.0, 24.0);
        let buttons: Vec<(&str, &str, &str)> = if side { vec![("more", "⋯", "More")] } else { vec![("react", "☺", "React"), ("reply", "↩", "Reply"), ("more", "⋯", "More")] };
        let w = buttons.len() as f32 * size.x + 6.0;
        let bar = Rect::from_min_size(Pos2::new(shown.response.rect.right() - w, shown.response.rect.top() - 6.0), Vec2::new(w, size.y + 6.0));
        ui.painter().rect(bar, corner(8), v.window_fill, v.widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);
        let mut clicked = None;
        let mut more_rect = bar;
        for (n, (id, glyph, tip)) in buttons.iter().enumerate() {
            let r = Rect::from_min_size(Pos2::new(bar.left() + 3.0 + n as f32 * size.x, bar.top() + 3.0), size);
            let resp = ui.interact(r, egui::Id::unique(("riveting-bar", id, &key)), Sense::click()).on_hover_text(*tip).role(Role::Button, *tip);
            if by_keys && n == 0 && std::mem::take(&mut self.focus_bar) {
                resp.request_focus();
            }
            if resp.hovered() || resp.has_focus() {
                ui.painter().rect_filled(r, corner(6), v.widgets.hovered.weak_bg_fill);
            }
            if *id == "more" {
                for dx in [-5.0, 0.0, 5.0] {
                    ui.painter().circle_filled(r.center() + Vec2::new(dx, 0.0), 1.6, v.text_color());
                }
            } else {
                ui.painter().text(r.center(), Align2::CENTER_CENTER, *glyph, ui_font(15.0), v.text_color());
            }
            if *id == "more" {
                more_rect = r;
            }
            if resp.clicked() {
                clicked = Some(*id);
            }
        }
        let more_id = egui::Id::unique(("riveting-more", &key));
        match clicked {
            Some("react") => {
                self.react = if picking { None } else { Some(key.clone()) };
                self.react_search.clear();
            }
            Some("reply") => {
                self.replying.insert(conv.key(), i);
                self.focus_composer = true;
                self.bar = None;
            }
            Some("more") => self.more = if self.more.as_ref() == Some(&key) { None } else { Some(key.clone()) },
            _ => {}
        }
        if self.more.as_ref() == Some(&key) {
            let mut close = false;
            let ctx = ui.ctx().clone();
            let at = Pos2::new(more_rect.right() - rivet_menu::MENU_WIDTH, more_rect.bottom() + 4.0);
            let open = rivet_menu::context_at(&ctx, more_id, at, ui.layer_id(), clicked == Some("more"), |m| {
                if m.item(if copied { "Copied" } else { "Copy" }, "", true) {
                    ctx.copy_text(markdown::plain_text(&line.text));
                    self.copied = Some((key.clone(), now));
                    close = true;
                }
                if m.item("Copy as Markdown", "", true) {
                    ctx.copy_text(line.text.clone());
                    self.copied = Some((key.clone(), now));
                    close = true;
                }
                if !side && m.item("Reply", "", true) {
                    self.replying.insert(conv.key(), i);
                    self.focus_composer = true;
                    close = true;
                }
            });
            close |= !open;
            if close || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.more = None;
            }
        }
        if self.react.as_ref() == Some(&key) {
            self.react_picker(ui, conv, i, Pos2::new(bar.left() - 200.0, bar.bottom() + 4.0));
        }
    }

    /// The cards on the board that wait on you from this conversation, at its end, so an ask
    /// isn't lost above newer lines.
    fn needs_you(&mut self, ui: &mut egui::Ui, conv: &Conv) {
        let key = conv.key();
        let asks: Vec<Task> = self.settings.desk.tasks.iter().filter(|t| t.conv == key && t.state == TaskState::NeedsYou).cloned().collect();
        let v = ui.visuals().clone();
        let warn = theme::status(ui.ctx()).warning;
        let retro = theme::retro();
        for t in asks {
            let who = self.settings.desk.rivet(&t.rivet).or_else(|| self.settings.desk.by_name(&t.rivet)).map(|r| (r.name.clone(), r.face.clone()));
            ui.add_space(12.0);
            let shadow = ui.painter().add(egui::Shape::Noop);
            let frame = egui::Frame::NONE.fill(mix(v.extreme_bg_color, warn, if v.dark_mode { 0.12 } else { 0.1 })).corner_radius(if retro { r_button() } else { r_md() }).inner_margin(egui::Margin::symmetric(14, 10));
            let frame = if retro { frame.stroke(Stroke::new(1.5, theme::retro_frame(&v))) } else { frame.stroke(Stroke::new(1.0, warn.gamma_multiply(0.5))) };
            let mut open = false;
            let shown = frame.show(ui, |ui| {
                ui.set_width(ui.available_width().min(580.0));
                ui.horizontal(|ui| {
                    if let Some((_, color)) = &who {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                        self.faces.small_face(ui, r, color);
                    }
                    // The text wraps in the room the button leaves, so the button never covers it.
                    let button = ui.painter().layout_no_wrap("Open the Board".into(), egui::TextStyle::Button.resolve(ui.style()), v.text_color()).size().x + ui.spacing().button_padding.x * 2.0;
                    let text_w = (ui.available_width() - button - ui.spacing().item_spacing.x * 2.0).max(60.0);
                    ui.vertical(|ui| {
                        ui.set_max_width(text_w);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(RichText::new("Needs you").size(12.0 * rivet_look::fonts::scale()).strong().color(if v.dark_mode { mix(warn, Color32::WHITE, 0.2) } else { mix(warn, Color32::BLACK, 0.3) }));
                        let line = match &who {
                            Some((name, _)) => format!("{name} is waiting on you: {}", t.title),
                            None => t.title.clone(),
                        };
                        ui.add(egui::Label::new(RichText::new(line).color(v.strong_text_color())).wrap());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        open = ui.button("Open the Board").on_hover_text("See this card on the board").clicked();
                    });
                });
            });
            if retro {
                let ink = if v.dark_mode { Color32::BLACK } else { ink::INK };
                ui.painter().set(shadow, egui::Shape::rect_filled(shown.response.rect.translate(Vec2::splat(3.0)), r_button(), ink));
            }
            if open {
                self.board.filter.conv = Some(key.clone());
                self.open_card(&t.id);
            }
        }
    }

    /// A line's attachments and reactions, under its bubble.
    fn extras(&mut self, ui: &mut egui::Ui, conv: &Conv, i: usize, line: &Line) {
        if !line.files.is_empty() {
            let dir = rivet_team::files::folder(&self.data().join("files"), conv);
            let files: Vec<(PathBuf, String)> = line.files.iter().map(|name| (dir.join(name), name.clone())).collect();
            for (path, name) in &files {
                if !path.is_file() {
                    self.cloud_fetch(conv, name, path);
                }
            }
            self.attachments(ui, &files, "line");
        }
        if line.reactions.is_empty() {
            return;
        }
        let mut drop = None;
        ui.horizontal(|ui| {
            for (k, e) in line.reactions.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(Vec2::new(36.0, 26.0), Sense::click());
                let vis = ui.visuals();
                let fill = if resp.hovered() { vis.widgets.hovered.weak_bg_fill } else { vis.faint_bg_color };
                ui.painter().rect(r, corner(13), fill, Stroke::new(1.0, vis.selection.bg_fill.gamma_multiply(0.6)), egui::StrokeKind::Inside);
                crate::emoji::paint(ui, ui.painter(), e, Rect::from_center_size(r.center(), Vec2::splat(20.0)));
                if resp.on_hover_text("Your reaction. Click to take it back.").role(Role::Button, format!("Your reaction {e}. Click to take it back.")).clicked() {
                    drop = Some(k);
                }
            }
        });
        if let Some(k) = drop {
            self.react_to(conv, i, &line.reactions[k].clone());
        }
    }

    /// The provider and model a Rivet answers with, after the defaults: "Claude Sonnet 5.5".
    pub(crate) fn answers_with(&self, r: &Rivet) -> String {
        self.pick_of(r).map(|pick| provider_view::pick_label(&pick)).unwrap_or_default()
    }

    /// The provider and model a Rivet answers with, where the providers stand as last read;
    /// before the first read, any could answer.
    pub(crate) fn pick_of(&self, r: &Rivet) -> Option<crate::providers::Pick> {
        let installed = |x: Protocol| self.status.is_empty() || self.status.iter().any(|(q, s)| *q == x && *s != SignIn::NotInstalled);
        self.providers().resolve(&r.model, &r.name, &installed).ok().flatten()
    }

    /// The person's provider choices as the pickers read them. While the Rivets run on Rivet
    /// Cloud, the models turned off are the server's.
    pub(crate) fn providers(&self) -> crate::providers::Providers {
        let mut p = self.settings.providers.clone();
        if self.settings.on_cloud {
            p.models_off = self
                .cloud
                .engines
                .iter()
                .filter_map(|e| {
                    let off: std::collections::BTreeSet<String> = e["models"].as_array()?.iter().filter(|m| m["on"] == false).filter_map(|m| m["id"].as_str().map(str::to_string)).collect();
                    (!off.is_empty()).then(|| (e["id"].as_str().unwrap_or_default().to_string(), off))
                })
                .collect();
        }
        p
    }

    /// Here, moves Rivets set to a model that's turned off to their provider's default, and
    /// says so in their chats. On Burrow Bubble the server does it.
    fn fall_back(&mut self) {
        if self.settings.on_cloud || self.settings.providers.models_off.is_empty() {
            return;
        }
        if rivet_team::providers::fall_back(&mut self.settings.desk, &self.settings.providers) {
            self.save();
        }
    }

    /// What a picture waiting in a conversation's composer can't do: one sentence naming the
    /// Rivets there whose provider can't see pictures, or None when every one can.
    fn pictures_note(&self, conv: &Conv) -> Option<String> {
        let desk = &self.settings.desk;
        let rivets = match conv {
            Conv::Chat(id) => desk.rivet(id).into_iter().collect(),
            Conv::Room(id) => desk.members(id),
            Conv::Side(_) => Vec::new(),
        };
        let blind: Vec<(&str, Protocol)> = rivets.iter().filter_map(|r| self.pick_of(r)?.provider.filter(|p| !p.sees_pictures()).map(|p| (r.name.as_str(), p))).collect();
        let (_, provider) = *blind.first()?;
        let names: Vec<&str> = blind.iter().map(|(n, _)| *n).collect();
        Some(match names.as_slice() {
            [one] => format!("{one} answers with {}, which can't see pictures, so it's told only the file names.", provider.name()),
            [rest @ .., last] => format!("{} and {last} answer with {}, which can't see pictures, so they're told only the file names.", rest.join(", "), provider.name()),
            [] => return None,
        })
    }

    /// The common reactions, with a search by name. Choosing one adds it to the line, or takes
    /// it off when it's already there.
    fn react_picker(&mut self, ui: &mut egui::Ui, conv: &Conv, i: usize, at: Pos2) {
        let mut chosen = None;
        let mut close = false;
        let area = egui::Area::new(egui::Id::unique("riveting-react")).order(egui::Order::Foreground).fixed_pos(Pos2::new(at.x.max(8.0), at.y)).show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width(330.0);
                let focus = !self.checking && ui.ctx().memory(|m| m.focused().is_none());
                let field = rivet_look::search::SearchBox::new(&mut self.react_search, "riveting-react-search", "Search reactions").focus(focus).show(ui).response;
                let q = self.react_search.trim().to_lowercase();
                let shown: Vec<&(&str, &str)> = REACTIONS.iter().filter(|(_, name)| q.is_empty() || name.contains(q.as_str())).collect();
                if shown.is_empty() {
                    ui.label(RichText::new("No reaction has that name.").size(12.0 * rivet_look::fonts::scale()).color(ui.visuals().weak_text_color()));
                }
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
                    for (e, name) in shown {
                        let (r, resp) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::click());
                        if resp.hovered() || resp.has_focus() {
                            ui.painter().rect_filled(r, corner(8), ui.visuals().widgets.hovered.weak_bg_fill);
                        }
                        crate::emoji::paint(ui, ui.painter(), e, Rect::from_center_size(r.center(), Vec2::splat(28.0)));
                        let label = name.split_whitespace().next().unwrap_or(name);
                        if resp.on_hover_text(label).role(Role::Button, label).clicked() {
                            chosen = Some(e.to_string());
                        }
                    }
                });
                if field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    chosen = REACTIONS.iter().find(|(_, name)| q.is_empty() || name.contains(q.as_str())).map(|(e, _)| e.to_string());
                }
            });
        });
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) || (ui.input(|i| i.pointer.any_click()) && !area.response.contains_pointer() && chosen.is_none() && !self.checking) {
            close = true;
        }
        if let Some(e) = chosen {
            self.react_to(conv, i, &e);
            close = true;
        }
        if close {
            self.react = None;
        }
    }

    /// Adds a reaction to a line, or takes it off. No Rivet is sent anything.
    fn react_to(&mut self, conv: &Conv, i: usize, emoji: &str) {
        if self.cloud_react(conv, i, emoji) {
            return;
        }
        let Some(line) = self.settings.desk.lines_mut(conv).and_then(|l| l.get_mut(i)) else { return };
        match line.reactions.iter().position(|e| e == emoji) {
            Some(k) => {
                line.reactions.remove(k);
            }
            None => line.reactions.push(emoji.to_string()),
        }
        self.save();
    }

    /// The strip above a reply: who said the line replied to and how it starts. Click jumps
    /// to it.
    fn quote(&mut self, ui: &mut egui::Ui, conv: &Conv, at: usize, q: &Line) {
        let v = ui.visuals().clone();
        let who = if q.speaker == PERSON { self.settings.profile.name() } else { q.speaker.clone() };
        let text = format!("{who}: {}", rivet_team::desk::short(&q.text, 90));
        let resp = egui::Frame::NONE.inner_margin(egui::Margin { left: 10, right: 6, top: 2, bottom: 2 }).show(ui, |ui| ui.add(egui::Label::new(RichText::new(text).size(12.5 * rivet_look::fonts::scale()).color(v.weak_text_color())).truncate().sense(Sense::click()))).inner;
        let r = resp.rect;
        ui.painter().line_segment([Pos2::new(r.left() - 8.0, r.top()), Pos2::new(r.left() - 8.0, r.bottom())], Stroke::new(2.0, v.selection.bg_fill));
        if resp.on_hover_text("Go to this message").role(Role::Button, format!("Replying to {who}")).clicked() {
            self.found = Some((conv.key(), at));
            self.scroll_found = true;
        }
    }

    /// Takes a noted line back out of the memory it went into, and marks the line.
    fn undo_noted(&mut self, conv: &Conv, i: usize) {
        if self.cloud_undo(conv, i) {
            return;
        }
        let Some(n) = self.settings.desk.lines(conv).get(i).and_then(|l| l.noted.clone()) else { return };
        if let Some(whose) = Whose::parse(&n.whose) {
            let name = self.settings.desk.memory_name(&whose).unwrap_or_default();
            let mut memory = self.memories.read(&whose);
            if memory.forget(&n.text) && !self.checking {
                let _ = self.memories.write(&whose, &rivet_team::memory::title(&whose, &name), &memory);
            }
        }
        if let Some(noted) = self.settings.desk.lines_mut(conv).and_then(|l| l.get_mut(i)).and_then(|l| l.noted.as_mut()) {
            noted.undone = true;
        }
        self.save();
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
        let mut label = format!("{} messaged {}", names.0, names.1);
        if answering {
            label.push_str(&format!(". {} is answering", names.1));
        } else if line.at > 0 {
            label.push_str(&format!("  {}", when(line.at, self.now())));
        }
        let resp = ui.horizontal(|ui| {
            ui.add_space(48.0);
            disclosure(ui, open, RichText::new(label).size(13.0 * rivet_look::fonts::scale()), weak)
        });
        let tip = if open { format!("Hide what {} and {} said", names.0, names.1) } else { format!("Show what {} and {} said", names.0, names.1) };
        let resp = resp.inner.on_hover_text(tip).role(Role::Button, format!("{} messaged {}", names.0, names.1)).expanded(open);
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
        let resp = ui.horizontal(|ui| if has { disclosure(ui, open, RichText::new(&label).size(12.5 * rivet_look::fonts::scale()), weak) } else { ui.label(RichText::new(&label).size(12.5 * rivet_look::fonts::scale()).color(weak)) }).inner;
        if has {
            let resp = resp.on_hover_text(if open { "Hide the reasoning" } else { "Show the reasoning" }).role(Role::Button, label.clone()).expanded(open);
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
                ui.add(egui::Label::new(RichText::new(line.reasoning.trim()).size(13.0 * rivet_look::fonts::scale()).italics().color(weak)).wrap());
            });
            let r = shown.response.rect;
            ui.painter().line_segment([Pos2::new(r.left() + 1.0, r.top() + 2.0), Pos2::new(r.left() + 1.0, r.bottom() - 4.0)], Stroke::new(2.0, mix(weak, ui.visuals().extreme_bg_color, 0.5)));
        }
    }

    /// One field: Enter sends, Shift+Enter adds a line. While a Rivet answers here, the button
    /// is Stop.
    fn composer(&mut self, ui: &mut egui::Ui, conv: &Conv) {
        let busy = self.busy_in(conv);
        let v = ui.visuals().clone();
        let hint = match conv {
            Conv::Chat(id) => format!("Message {}", self.settings.desk.rivet(id).map(|r| r.name.as_str()).unwrap_or("this Rivet")),
            _ => "Message the room. The lead answers, or name a Rivet with @.".to_string(),
        };
        let mut send = false;
        let key = conv.key();
        if let Some(&r) = self.replying.get(&key) {
            match self.settings.desk.lines(conv).get(r).cloned() {
                Some(q) => {
                    let who = if q.speaker == PERSON { self.settings.profile.name() } else { q.speaker.clone() };
                    let mut cancel = false;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("Replying to {who}: {}", rivet_team::desk::short(&q.text, 70))).size(12.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
                        cancel = ui.small_button("×").on_hover_text("Don't reply to this message").clicked();
                    });
                    if cancel {
                        self.replying.remove(&key);
                    }
                }
                None => {
                    self.replying.remove(&key);
                }
            }
        }
        let waiting = self.pending.get(&key).cloned().unwrap_or_default();
        if !waiting.is_empty() {
            let mut drop = None;
            ui.horizontal_wrapped(|ui| {
                for (k, path) in waiting.iter().enumerate() {
                    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    self.file_chip(ui, path, &name, "pending");
                    if ui.small_button("×").on_hover_text(format!("Don't attach {name}")).clicked() {
                        drop = Some(k);
                    }
                    ui.add_space(6.0);
                }
            });
            if let Some(k) = drop
                && let Some(list) = self.pending.get_mut(&key)
            {
                list.remove(k);
            }
            if waiting.iter().any(|p| rivet_team::files::kind(&p.to_string_lossy()) == rivet_team::files::Kind::Picture)
                && let Some(note) = self.pictures_note(conv)
            {
                ui.label(RichText::new(note).size(12.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
            }
            ui.add_space(4.0);
        }
        let mut attach = false;
        let mut go_bar = false;
        let mut pasted_files: Vec<PathBuf> = Vec::new();
        let mut pasted_pictures = Vec::new();
        let retro = theme::retro();
        let accent = v.selection.bg_fill;
        let fill = mix(v.extreme_bg_color, v.text_color(), if v.dark_mode { 0.05 } else { 0.03 });
        let frame = if retro { egui::Frame::NONE.fill(fill).stroke(Stroke::new(2.0, theme::retro_line(&v))).corner_radius(r_button()) } else { egui::Frame::NONE.fill(fill).stroke(Stroke::new(1.0, mix(fill, v.text_color(), 0.16))).corner_radius(r_lg()) };
        let about = match conv {
            Conv::Chat(_) | Conv::Side(_) => String::new(),
            Conv::Room(id) => self.settings.desk.lead(id).map(|r| format!("{} · {}", r.name, self.answers_with(r))).unwrap_or_default(),
        };
        let last = self.settings.desk.last_ask(conv).map(str::to_string);
        let mut focus = std::mem::take(&mut self.focus_composer);
        let mut text = std::mem::take(self.composers.entry(conv.key()).or_default());
        // The @name list takes the arrow keys, Tab, Enter and Escape before the field sees them.
        let mut completed = None;
        if let Some(mut m) = self.mention.take().filter(|m| m.key == key) {
            let n = m.names.len();
            ui.input_mut(|i| {
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
                    m.pick = (m.pick + 1) % n;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
                    m.pick = (m.pick + n - 1) % n;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Tab) || i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
                    m.chosen = true;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                    self.mention_closed = Some((key.clone(), m.at));
                }
            });
            if m.chosen {
                completed = complete_mention(&mut text, m.at, m.end, &m.names[m.pick].0);
                focus = true;
            } else if self.mention_closed.as_ref() != Some(&(key.clone(), m.at)) {
                self.mention = Some(m);
            }
        }
        ui.set_max_width(ui.available_width().min(CHAT_WIDTH));
        let shadow = ui.painter().add(egui::Shape::Noop);
        let shown = frame.inner_margin(egui::Margin { left: 14, right: 10, top: 10, bottom: 8 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::vertical().id_salt(("composer-scroll", conv.key())).max_height(ui_font(14.0).size * 9.0).stick_to_bottom(true).show(ui, |ui| {
                let edit = egui::TextEdit::multiline(&mut text).id_salt(("composer", conv.key())).hint_text(hint).frame(egui::Frame::NONE).desired_rows(1).desired_width(ui.available_width()).return_key(Some(egui::KeyboardShortcut::new(egui::Modifiers::SHIFT, egui::Key::Enter))).font(ui_font(14.0));
                let mut out = edit.show(ui);
                let resp = (*out.response).clone().accessible_name("Message");
                if focus {
                    resp.request_focus();
                }
                if let Some(at) = completed {
                    out.state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(at))));
                    out.state.clone().store(ui.ctx(), resp.id);
                }
                let cursor = completed.or_else(|| out.cursor_range.map(|r| r.primary.index.0)).unwrap_or(text.chars().count());
                let typing = match conv {
                    Conv::Room(room) if resp.has_focus() || self.checking => text.char_indices().nth(cursor).map_or(Some(text.len()), |(b, _)| Some(b)).and_then(|end| mention_at(&text, end).map(|(at, typed)| (room, at, end, typed))),
                    _ => None,
                };
                let offered = typing.and_then(|(room, at, end, typed)| {
                    let names = mention_names(&self.settings.desk.members(room).iter().map(|r| (r.name.clone(), r.title.clone())).collect::<Vec<_>>(), typed);
                    (!names.is_empty() && self.mention_closed.as_ref() != Some(&(key.clone(), at))).then(|| {
                        let pick = self.mention.as_ref().filter(|m| m.at == at).map_or(0, |m| m.pick.min(names.len() - 1));
                        Mention { key: key.clone(), names, pick, at, end, chosen: false }
                    })
                });
                if offered.is_none() && resp.has_focus() {
                    self.mention_closed = self.mention_closed.take().filter(|(k, at)| *k == key && typing.is_some_and(|t| t.1 == *at));
                }
                self.mention = offered;
                if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift) {
                    send = true;
                }
                // A picture on the clipboard, with no text beside it, is attached as a PNG.
                if resp.has_focus() {
                    for image in ui.input(|i| i.events.iter().filter_map(|e| if let egui::Event::PasteImage(img) = e { Some(img.clone()) } else { None }).collect::<Vec<_>>()) {
                        pasted_pictures.push(image);
                    }
                }
                // Files copied in a file manager paste as file: addresses; those are attached.
                if resp.has_focus() {
                    for pasted in ui.input(|i| i.events.iter().filter_map(|e| if let egui::Event::Paste(t) = e { Some(t.clone()) } else { None }).collect::<Vec<_>>()) {
                        let paths: Vec<PathBuf> = pasted.lines().filter_map(|l| l.trim().strip_prefix("file://")).map(|p| PathBuf::from(percent_decode(p))).collect();
                        if !paths.is_empty() && paths.len() == pasted.lines().filter(|l| !l.trim().is_empty()).count() {
                            if let Some(at) = text.find(pasted.trim_end()) {
                                text.replace_range(at..at + pasted.trim_end().len(), "");
                            }
                            pasted_files.extend(paths);
                        }
                    }
                }
                if resp.has_focus() && text.is_empty() && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::ArrowUp)) {
                    go_bar = true;
                }
                if resp.has_focus()
                    && text.is_empty()
                    && ui.input(|i| i.key_pressed(egui::Key::ArrowUp) && i.modifiers.is_none())
                    && let Some(last) = last
                {
                    text = last;
                    let end = egui::text::CCursor::new(text.chars().count());
                    out.state.cursor.set_char_range(Some(egui::text::CCursorRange::one(end)));
                    out.state.store(ui.ctx(), resp.id);
                }
            });
            ui.add_space(6.0);
            let ready = !text.trim().is_empty() || !waiting.is_empty();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if self.tool(ui, "mail-attachment-symbolic", "+", "Attach files", !busy, false) {
                    attach = true;
                }
                if let Conv::Chat(id) = conv
                    && let Some(r) = self.settings.desk.rivet(id).cloned()
                {
                    self.model_chip(ui, &r);
                } else if !about.is_empty() {
                    ui.add(egui::Button::new(RichText::new(&about).size(12.0 * rivet_look::fonts::scale()).color(v.text_color())).fill(v.widgets.inactive.weak_bg_fill).corner_radius(if retro { r_button() } else { 11 }).small()).on_hover_text("The room's lead, and the provider and model it answers with");
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                    let enabled = ui.is_enabled() && (busy || ready);
                    let resp = resp.on_hover_text(if busy { "Stop every Rivet answering here" } else { "Send (Enter)" }).role(Role::Button, if busy { "Stop" } else { "Send" });
                    let tint = if busy { theme::status(ui.ctx()).danger } else { accent };
                    let tint = if !enabled {
                        tint.gamma_multiply(0.4)
                    } else if resp.hovered() {
                        mix(tint, Color32::WHITE, 0.12)
                    } else {
                        tint
                    };
                    let on = theme::on(accent);
                    if retro {
                        ui.painter().rect(r, r_button(), tint, Stroke::new(1.5, theme::retro_line(&v)), egui::StrokeKind::Inside);
                    } else {
                        ui.painter().circle_filled(r.center(), 15.0, tint);
                    }
                    let c = r.center();
                    if busy {
                        ui.painter().rect_filled(Rect::from_center_size(c, Vec2::splat(9.0)), 2.0, Color32::WHITE);
                    } else {
                        let line = Stroke::new(2.0, on);
                        ui.painter().line_segment([c + Vec2::new(0.0, 6.5), c + Vec2::new(0.0, -6.0)], line);
                        ui.painter().line_segment([c + Vec2::new(-5.0, -1.0), c + Vec2::new(0.0, -6.0)], line);
                        ui.painter().line_segment([c + Vec2::new(5.0, -1.0), c + Vec2::new(0.0, -6.0)], line);
                    }
                    if resp.clicked() && enabled {
                        if busy {
                            self.stop_open();
                        } else {
                            send = true;
                        }
                    }
                    ui.label(RichText::new(if busy { "Answering…" } else { "Enter to send" }).size(11.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
                });
            });
        });
        *self.composers.entry(conv.key()).or_default() = text;
        if let Some(m) = self.mention.as_mut() {
            let field = shown.response.rect;
            egui::Area::new(egui::Id::unique("riveting-mention")).order(egui::Order::Foreground).pivot(egui::Align2::LEFT_BOTTOM).fixed_pos(field.left_top() - Vec2::new(0.0, 6.0)).show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(260.0);
                    for (k, (name, title)) in m.names.iter().enumerate() {
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
                        if k == m.pick || resp.hovered() {
                            ui.painter().rect_filled(r, theme::r_sm(), if k == m.pick { v.selection.bg_fill.gamma_multiply(0.35) } else { v.widgets.hovered.weak_bg_fill });
                        }
                        let name_g = ui.painter().layout_no_wrap(format!("@{name}"), ui_font(14.0), v.text_color());
                        let name_w = name_g.size().x;
                        ui.painter().galley(Pos2::new(r.left() + 10.0, r.center().y - name_g.size().y / 2.0), name_g, v.text_color());
                        ui.painter().text(Pos2::new(r.left() + 20.0 + name_w, r.center().y), egui::Align2::LEFT_CENTER, title, ui_font(12.5), v.weak_text_color());
                        if resp.role(Role::Button, format!("Name {name}")).clicked() {
                            m.pick = k;
                            m.chosen = true;
                            ui.ctx().request_repaint();
                        }
                    }
                });
            });
        }
        if retro {
            let ink = if v.dark_mode { Color32::BLACK } else { ink::INK };
            ui.painter().set(shadow, egui::Shape::rect_filled(shown.response.rect.translate(Vec2::splat(4.0)), r_button(), ink));
        }
        ui.add_space(8.0);
        if attach {
            self.pick_attachments(conv.key());
        }
        for image in pasted_pictures {
            self.paste_picture(key.clone(), image);
        }
        if !pasted_files.is_empty() {
            self.add_pending(key.clone(), pasted_files);
        }
        if go_bar && let Some(last) = self.settings.desk.lines(conv).iter().rposition(|l| !l.text.is_empty() && l.state != LineState::Working) {
            self.bar = Some((key, last));
            self.focus_bar = true;
        }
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
                        let b = egui::Button::new(RichText::new("Use Token").color(theme::on(accent))).fill(accent);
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
            if self.settings.on_cloud {
                self.cloud_token(&f.rivet, value);
            } else {
                self.team.give(&f.rivet, Token::new(value));
            }
            return;
        }
        // Overwrite the typed bytes before the string is freed.
        let mut bytes = std::mem::take(&mut value).into_bytes();
        bytes.fill(0);
        if self.settings.on_cloud {
            self.cloud_token(&f.rivet, String::new());
            return;
        }
        let pick = self.pick();
        self.team.forget(&mut self.settings.desk, &f.rivet, &pick);
        self.save();
    }

    fn archive_window(&mut self, ctx: &egui::Context) {
        let Some((id, win, destroy)) = self.archive.take() else { return };
        let Some(name) = self.settings.desk.rivets.iter().find(|r| r.id == id && !r.archived).map(|r| r.name.clone()) else { return };
        let mut body = format!("{name} leaves the sidebar. Its chat and memory are kept, and you can restore it.");
        for (room, next) in self.settings.desk.leads(&id) {
            match next {
                Some(next) => body.push_str(&format!(" {next} leads {room} instead.")),
                None => body.push_str(&format!(" {room} has no one else to lead it.")),
            }
        }
        let title = if destroy { format!("Destroy {name}?") } else { format!("Archive {name}?") };
        let line = body;
        let answer = dialog::confirm(ctx, "riveting-archive", &Question::danger(&title, if destroy { "Destroy Rivet" } else { "Archive" }).line(&line));
        let go = answer == Some(Answer::Yes);
        let keep = answer.is_some();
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
        if !keep {
            self.archive = Some((id, win, destroy));
        }
    }

    /// Delete a Rivet, after this confirmation: its chat, its messages with other Rivets, its
    /// cards, its memory and its engine's folders.
    fn delete_window(&mut self, ctx: &egui::Context) {
        let Some((id, win)) = self.delete.take() else { return };
        let Some(name) = self.settings.desk.rivet(&id).map(|r| r.name.clone()) else { return };
        let title = format!("Delete {name}?");
        let line = format!("{name}'s chat, its messages with other Rivets, its cards and its memory are deleted. This can't be undone.");
        let answer = dialog::confirm(ctx, "riveting-delete-rivet", &Question::danger(&title, "Delete Rivet").line(&line));
        let go = answer == Some(Answer::Yes);
        let keep = answer.is_some();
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
        if !keep {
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
                    let b = egui::Button::new(RichText::new(if d.id.is_some() { "Save" } else { "Make Room" }).color(theme::on(accent))).fill(accent);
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
        let Some((id, win)) = self.delete_room.take() else { return };
        let Some(name) = self.settings.desk.room(&id).map(|r| r.name.clone()) else { return };
        let title = format!("Delete {name}?");
        let line = "Everything said in the room and its memory are deleted. This can't be undone.";
        let answer = dialog::confirm(ctx, "riveting-delete-room", &Question::danger(&title, "Delete Room").line(line));
        let go = answer == Some(Answer::Yes);
        let keep = answer.is_some();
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
        if !keep {
            self.delete_room = Some((id, win));
        }
    }
}

/// A message's bubble, as wide as its text up to max_w: the accent for yours (or `color`, the
/// Rivet's, when Look's Chat setting asks for it), a raised surface for a Rivet's, with the
/// corner nearest the sender squared on the first of a run. A sticker with a hard shadow in
/// Retro. Returns where it was drawn.
pub(crate) fn bubble(ui: &mut egui::Ui, mine: bool, color: Option<Color32>, first: bool, max_w: f32, add: impl FnOnce(&mut egui::Ui)) -> Rect {
    let v = ui.visuals().clone();
    let retro = theme::retro();
    let accent = color.unwrap_or(v.selection.bg_fill);
    let fill = if mine {
        accent
    } else if retro && !v.dark_mode {
        Color32::WHITE
    } else {
        mix(v.extreme_bg_color, v.text_color(), if v.dark_mode { 0.07 } else { 0.045 })
    };
    let mut cr = egui::CornerRadius::same(if retro { r_button() } else { 14 });
    if first && !retro {
        if mine {
            cr.ne = 4;
        } else {
            cr.nw = 4;
        }
    }
    let stroke = if retro { Stroke::new(1.5, theme::retro_frame(&v)) } else { Stroke::NONE };
    let shadow = ui.painter().add(egui::Shape::Noop);
    let r = ui
        .scope(|ui| {
            ui.set_max_width(max_w);
            egui::Frame::NONE
                .fill(fill)
                .stroke(stroke)
                .corner_radius(cr)
                .inner_margin(egui::Margin::symmetric(12, 7))
                .show(ui, |ui| {
                    if mine {
                        let on = if color.is_some() { rivet_look::palette::on_fill(accent) } else { theme::on(accent) };
                        let vis = ui.visuals_mut();
                        vis.override_text_color = Some(on);
                        vis.hyperlink_color = on;
                        vis.code_bg_color = on.gamma_multiply(0.15);
                    }
                    add(ui);
                })
                .response
                .rect
        })
        .inner;
    if retro {
        let ink = if v.dark_mode { Color32::BLACK } else { ink::INK };
        ui.painter().set(shadow, egui::Shape::rect_filled(r.translate(Vec2::splat(3.0)), cr, ink));
    }
    r
}

/// A small tag beside a name, such as a room's Lead.
/// The Rivets offered for an @name being typed in a room's message field: names and titles,
/// which one is chosen, and where the @ and the cursor are (byte indexes into the text).
struct Mention {
    key: String,
    names: Vec<(String, String)>,
    pick: usize,
    at: usize,
    end: usize,
    /// Clicked, or taken with Tab or Enter: it goes in the field next frame.
    chosen: bool,
}

/// The @name being typed just before byte `end`: where its @ is and what follows it. An @ inside
/// a word (an email address) or a space after the name ends it.
fn mention_at(text: &str, end: usize) -> Option<(usize, &str)> {
    let before = text.get(..end)?;
    let at = before.rfind('@')?;
    let typed = &before[at + 1..];
    let starts = before[..at].chars().next_back().is_none_or(|p| !p.is_alphanumeric());
    (starts && typed.chars().count() <= 40 && typed.chars().all(|c| c.is_alphanumeric() || "-_'.".contains(c))).then_some((at, typed))
}

/// The Rivets whose name fits what was typed, best first, six at most.
fn mention_names(rivets: &[(String, String)], typed: &str) -> Vec<(String, String)> {
    let mut scored: Vec<(i32, &(String, String))> = rivets.iter().filter_map(|r| Some((rivet_look::quick::fuzzy_score(&r.0, typed)?, r))).collect();
    scored.sort_by_key(|(s, _)| std::cmp::Reverse(*s));
    scored.into_iter().take(6).map(|(_, r)| r.clone()).collect()
}

/// Puts `@NAME` and a space in place of the @name being typed, from byte `at` to `end`, keeping
/// a space already after it. Returns where the cursor goes, past the space, in characters, or
/// None when the text has changed under it.
fn complete_mention(text: &mut String, at: usize, end: usize, name: &str) -> Option<usize> {
    if end > text.len() || !text.is_char_boundary(at) || !text.is_char_boundary(end) || !text[at..].starts_with('@') {
        return None;
    }
    let with = if text[end..].starts_with(char::is_whitespace) { format!("@{name}") } else { format!("@{name} ") };
    text.replace_range(at..end, &with);
    Some(text[..at].chars().count() + name.chars().count() + 2)
}

/// A drawn picture of a birthday cake, for the sample picture in screenshot runs.
pub(crate) fn sample_cake() -> egui::ColorImage {
    let (w, h) = (480usize, 360usize);
    let mut img = egui::ColorImage::filled([w, h], Color32::from_rgb(0xf4, 0xe9, 0xdc)); // check-app: allow a drawn sample picture for screenshots
    let mut fill = |x0: usize, y0: usize, x1: usize, y1: usize, c: Color32| {
        for y in y0..y1.min(h) {
            for x in x0..x1.min(w) {
                img.pixels[y * w + x] = c;
            }
        }
    };
    fill(0, 290, w, h, Color32::from_rgb(0xc9, 0xa8, 0x86)); // check-app: allow a drawn sample picture for screenshots
    fill(110, 290, 370, 300, Color32::from_rgb(0xee, 0xee, 0xee)); // check-app: allow a drawn sample picture for screenshots
    fill(130, 170, 350, 290, Color32::from_rgb(0xe0, 0x7a, 0xab)); // check-app: allow a drawn sample picture for screenshots
    fill(130, 170, 350, 192, Color32::from_rgb(0xfd, 0xf6, 0xf0)); // check-app: allow a drawn sample picture for screenshots
    fill(130, 230, 350, 240, Color32::from_rgb(0xfd, 0xf6, 0xf0)); // check-app: allow a drawn sample picture for screenshots
    for x in [180, 236, 292] {
        fill(x, 120, x + 10, 170, Color32::from_rgb(0x40, 0xa3, 0xca)); // check-app: allow a drawn sample picture for screenshots
        fill(x + 2, 104, x + 8, 120, Color32::from_rgb(0xff, 0xc2, 0x3d)); // check-app: allow a drawn sample picture for screenshots
    }
    img
}

fn chip(ui: &mut egui::Ui, text: &str) {
    let v = ui.visuals().clone();
    let accent = v.selection.bg_fill;
    let retro = theme::retro();
    let frame = egui::Frame::NONE.fill(if retro { accent } else { accent.gamma_multiply(0.2) }).corner_radius(if retro { r_button() } else { 9 }).inner_margin(egui::Margin::symmetric(7, 1));
    let frame = if retro { frame.stroke(Stroke::new(1.0, theme::retro_line(&v))) } else { frame };
    let color = if retro {
        theme::on(accent)
    } else if v.dark_mode {
        mix(accent, Color32::WHITE, 0.35)
    } else {
        accent
    };
    frame.show(ui, |ui| {
        ui.label(RichText::new(text).size(11.0 * rivet_look::fonts::scale()).color(color));
    });
}

/// A label behind a drawn triangle that folds something open or shut, as in Notes and Files.
/// Drawn rather than typed, because the font's arrow glyphs vary and some fonts lack them.
pub(crate) fn disclosure(ui: &mut egui::Ui, open: bool, text: RichText, color: Color32) -> egui::Response {
    let galley = egui::WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Truncate), (ui.available_width() - 14.0).max(20.0), egui::TextStyle::Body);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(14.0 + galley.size().x, galley.size().y.max(16.0)), Sense::click());
    let col = if resp.hovered() { ui.visuals().strong_text_color() } else { color };
    let c = Pos2::new(rect.left() + 5.0, rect.center().y);
    let pts = if open { vec![c + Vec2::new(-4.0, -2.0), c + Vec2::new(4.0, -2.0), c + Vec2::new(0.0, 3.0)] } else { vec![c + Vec2::new(-2.0, -4.0), c + Vec2::new(-2.0, 4.0), c + Vec2::new(3.0, 0.0)] };
    ui.painter().add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
    ui.painter().galley_with_override_text_color(Pos2::new(rect.left() + 14.0, rect.center().y - galley.size().y / 2.0), galley, col);
    resp
}

/// When a line was said, as the sidebar and the conversation show it, the way Rivet Mail's
/// list does: the time today, the day this week, else the date.
pub(crate) fn when(at: u64, now: u64) -> String {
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
pub(crate) fn typing(ui: &mut egui::Ui, color: Color32) {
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
pub(crate) fn clock(at: u64) -> String {
    use chrono::{Local, TimeZone};
    Local.timestamp_opt(at as i64, 0).single().map(|d| d.format("%H:%M").to_string()).unwrap_or_default()
}

/// The day a line was said, for the rule between days: Today, Yesterday, the weekday this
/// week, else the date.
pub(crate) fn day(at: u64, now: u64) -> String {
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
pub(crate) fn day_rule(ui: &mut egui::Ui, text: &str) {
    ui.add_space(14.0);
    let weak = ui.visuals().weak_text_color();
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::hover());
    let galley = ui.painter().layout_no_wrap(text.to_string(), ui_font(11.5), weak);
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
pub(crate) fn person_face(ui: &egui::Ui, r: Rect, me: &(String, [u8; 3])) {
    let v = ui.visuals();
    let p = ui.painter();
    let fill = Color32::from_rgb(me.1[0], me.1[1], me.1[2]);
    if theme::retro() {
        ink::sticker(p, r, &ink::Sticker { fill, ink: theme::retro_frame(v), shadow: theme::retro_ink(v), radius: r_button() as f32, tilt: 0.0, lift: 2.0, line: 1.5 });
    } else {
        p.rect_filled(r, theme::r_sm(), fill);
    }
    p.text(r.center(), Align2::CENTER_CENTER, &me.0, ui_font(r.height() * 0.45), theme::on(fill));
}

/// A file: address's path with its %XX escapes undone.
fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16)
        {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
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

    #[test]
    fn an_at_name_being_typed_offers_the_rivets_it_fits_and_completes() {
        assert_eq!(mention_at("Can @Ad", 7), Some((4, "Ad")));
        assert_eq!(mention_at("@", 1), Some((0, "")));
        assert_eq!(mention_at("mail jo@example", 15), None, "an @ in a word isn't a name");
        assert_eq!(mention_at("@Ada thanks", 11), None, "a space ends the name");
        assert_eq!(mention_at("@Ada thanks", 4), Some((0, "Ada")), "the cursor decides");
        let room = [("Nova".to_string(), "Travel".to_string()), ("Ada".to_string(), "Invites".to_string()), ("Milo".to_string(), "Pages".to_string())];
        assert_eq!(mention_names(&room, "").len(), 3, "a bare @ offers everyone in the room");
        assert_eq!(mention_names(&room, "a")[0].0, "Ada", "a name that starts with it comes first");
        assert!(mention_names(&room, "zz").is_empty());
        let mut text = "Can @Ad book it?".to_string();
        assert_eq!(complete_mention(&mut text, 4, 7, "Ada"), Some(9));
        assert_eq!(text, "Can @Ada book it?", "a space already there is kept, not doubled");
        let mut end = "Hi @N".to_string();
        assert_eq!(complete_mention(&mut end, 3, 5, "Nova"), Some(9));
        assert_eq!(end, "Hi @Nova ");
        let mut short = "@".to_string();
        assert_eq!(complete_mention(&mut short, 0, 5, "Ada"), None, "a text that changed is left alone");
    }

    #[test]
    fn a_pasted_picture_is_saved_as_a_png_of_its_own() {
        let cake = sample_cake();
        let (a, b) = (crate::files_view::save_pasted(&cake).unwrap(), crate::files_view::save_pasted(&cake).unwrap());
        assert_ne!(a, b, "two pastes don't share a file");
        assert_eq!(a.file_name().unwrap(), "Pasted picture.png");
        assert_eq!(rivet_engine::Picture::read(&a).map(|p| p.media_type), Some("image/png"), "a PNG, so a Rivet with Claude or Grok sees it");
        for p in [a, b] {
            let _ = std::fs::remove_dir_all(p.parent().unwrap());
        }
    }

    #[test]
    fn a_pasted_file_address_is_its_path_and_copy_drops_the_marks() {
        assert_eq!(percent_decode("/home/jordan/Lilia%20menu.pdf"), "/home/jordan/Lilia menu.pdf");
        assert_eq!(crate::markdown::plain_text("## Plan\n**Lilia** at 7, see [the menu](https://lilia.example/menu).\n> `Book` it"), "Plan\nLilia at 7, see the menu (https://lilia.example/menu).\nBook it");
    }
}
