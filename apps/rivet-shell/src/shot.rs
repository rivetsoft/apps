//! `rivet-shell --screenshot FILE`: the whole desktop in one picture (a demo wallpaper, the
//! widgets, the panel, the dock, a popup when asked), drawn by the same code as the real shell,
//! with made-up status, so checks never show the person's wallpaper or machine.
//!
//! Hooks: RIVET_SHELL_POPUP=launcher|calendar|power|control|notifications|dock-menu|downloads|trash|auth (the password dialog)|keyring (the keyring's), RIVET_SHELL_THEME=light|dark,
//! RIVET_SHELL_POPUP=battery (RIVET_SHELL_BATTERY, RIVET_SHELL_PROFILES: see demo_power), RIVET_SHELL_EDGE=bottom, RIVET_SHELL_ACCENT=rrggbb, RIVET_SHELL_CARDS=1|screenshot (notification cards),
//! RIVET_SHELL_OSD=1|caps (the volume or Caps Lock display), RIVET_SHELL_POPUP=sound, RIVET_SHELL_QUERY=text (typed into the launcher), RIVET_SHELL_FILES=1 (files it found),
//! RIVET_SHELL_WS=pills|dots|numbers (the workspaces item's style), RIVET_SHELL_LEVELS=both|icon|text
//! (RIVET_SHELL_POWER=dialog|menu|row: the power menu's style; with the dialog, RIVET_SHELL_CONFIRM=logout|restart|shutdown and RIVET_SHELL_SEL=N); RIVET_SHELL_POPUP=media with
//! RIVET_SHELL_PLAYERS=2 (a second player) and RIVET_SHELL_PAUSED=1
//! (what volume, brightness and battery show); RIVET_SHELL_POPUP=ai also puts
//! the AI item on the panel (RIVET_SHELL_AI_PINS=claude:5-hour,codex:Weekly pins limits), and
//! RIVET_SHELL_POPUP=softcore the Softcore item, as on Softcore.

use rivet_i18n::t;
use std::time::Duration;

use chrono::Local;
use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use rivet_look::theme::Mode;

use crate::config::{Board, Edge, Placed, Settings, WidgetKind};
use crate::notes::Note;
use crate::sys::{Compositor, Media, Net, Status, Workspace};
use crate::ui::{self, Act, Extra, Kit, Model, OsdKind, Popup, PopupKind};

pub struct ShotApp {
    s: Settings,
    kit: Kit,
    status: Status,
    extra: Extra,
    apps: Vec<rivet_xdg::launch::DesktopApp>,
    wall: Option<egui::TextureHandle>,
    /// The wallpaper's picture, until the first frame makes its texture (a large one needs the
    /// frame's own size limit, not the one before any frame).
    wall_img: Option<egui::ColorImage>,
    popup: Option<Popup>,
    shot: rivet_kit::Shot,
    /// Glass: the wallpaper as the compositor shows it behind a glass surface, and the glass
    /// shapes the last frame drew, so this frame shows the blur under them.
    behind: Option<(bool, egui::TextureHandle)>,
    behind_img: Option<egui::ColorImage>,
    glass: Vec<ui::Glass>,
    /// RIVET_SHELL_OSK=1|symbols|float|shift: the on-screen keyboard, in RIVET_SHELL_OSK_LAYOUT's
    /// layout (us without it).
    osk: Option<crate::osk::Osk>,
}

/// RIVET_SHELL_BATTERY=none (a desktop) | charging | full | plugged | PERCENT (on battery): the
/// battery, with a wireless mouse and headphones (76% on battery without it).
fn demo_power() -> Option<crate::upower::Battery> {
    use crate::upower::{Battery, Charge, Gadget, GadgetKind};
    let (pct, charge) = match std::env::var("RIVET_SHELL_BATTERY").as_deref() {
        Ok("none") => return None,
        Ok("charging") => (64, Charge::Charging),
        Ok("full") => (100, Charge::Full),
        Ok("plugged") => (80, Charge::NotCharging),
        Ok(n) => (n.parse().unwrap_or(76), Charge::Discharging),
        Err(_) => (76, Charge::Discharging),
    };
    let devices = vec![Gadget { name: t!("shot-wireless-mouse").into(), kind: GadgetKind::Mouse, pct: 64, charging: false }, Gadget { name: t!("shot-headphones").into(), kind: GadgetKind::Headset, pct: 12, charging: false }];
    Some(Battery { pct, charge, to_full: if charge == Charge::Charging { 65 * 60 } else { 0 }, to_empty: if charge == Charge::Discharging { pct as u64 * 330 } else { 0 }, health: Some(91), devices })
}

/// RIVET_SHELL_PROFILES=none (no power mode daemon) | power-saver | balanced | performance (the
/// mode in use; balanced without it).
fn demo_profiles() -> Option<crate::upower::Profiles> {
    let active = match std::env::var("RIVET_SHELL_PROFILES") {
        Ok(p) if p == "none" => return None,
        Ok(p) => p,
        Err(_) => "balanced".into(),
    };
    Some(crate::upower::Profiles { active, offered: crate::upower::MODES.iter().map(|s| s.to_string()).collect() })
}

fn demo_ai() -> crate::ai::Quotas {
    use crate::ai::{Provider, Quotas, State, Window};
    let now = Local::now().timestamp();
    let w = |name: &str, used: f32, hours: i64| Window { name: name.into(), used, reset: if hours > 0 { now + hours * 3600 + 600 } else { 0 } };
    Quotas {
        providers: vec![
            Provider { id: "claude", state: State::Ok, plan: "Max 5x".into(), windows: vec![w("5-hour", 34.0, 3), w("Weekly", 78.0, 50), w("Weekly · Fable", 12.0, 50)], balance: None, at: now - 40, ..Default::default() },
            Provider { id: "codex", state: State::Ok, plan: "Plus".into(), windows: vec![w("5-hour", 8.0, 4), w("Weekly", 21.0, 120)], balance: None, at: now - 70, ..Default::default() },
            Provider { id: "openrouter", state: State::Ok, plan: String::new(), windows: vec![w("Credits", 58.0, 0)], balance: Some(crate::ai::dollars_left(4.2, 10.0)), at: now - 70, ..Default::default() },
            Provider {
                id: "hermes",
                state: State::Ok,
                plan: t!("shot-last-7-days").into(),
                facts: [(t!("shot-sessions"), "83"), (t!("shot-messages"), "447"), (t!("shot-tool-calls"), "306"), (t!("shot-tokens"), "6,238,657"), (t!("shot-active"), "~15h 36m"), (t!("shot-cost"), "~$3.55")].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
                at: now - 300,
                ..Default::default()
            },
            Provider { id: "deepseek", state: State::Missing(crate::ai::set_key("DEEPSEEK_API_KEY")), ..Default::default() },
        ],
        claude_code: true,
        claude_sessions: 2,
        claude_busy: true,
    }
}

pub fn demo_radios() -> crate::radio::Radios {
    use crate::radio::{BtDevice, Radios, WifiNet};
    let net = |ssid: &str, signal, secure, active, saved| WifiNet { ssid: ssid.into(), signal, secure, active, saved, enterprise: false };
    let dev = |name: &str, paired, connected: bool| BtDevice { mac: format!("00:11:22:33:44:{:02X}", name.len()), name: name.into(), paired, connected, battery: connected.then_some(80), trusted: paired, audio: connected };
    Radios {
        wifi: vec![net(t!("shot-home"), 82, true, true, true), net(t!("shot-home-5g"), 64, true, false, true), net(t!("shot-corner-caf"), 51, false, false, false), net(t!("shot-neighbours"), 40, true, false, false), net(t!("shot-library-guest"), 22, true, false, false)],
        wired: vec![crate::radio::Wired { device: "enp3s0".into(), name: t!("shot-wired-connection-1").into(), link: crate::radio::Link::Connected, address: "192.168.1.24".into(), speed: 1000 }],
        bt: vec![dev(t!("shot-headphones"), true, true), dev(t!("shot-keyboard"), true, false), dev(t!("shot-speaker-in-the-kitchen"), false, false)],
        wifi_read: true,
        bt_read: true,
        ..Default::default()
    }
}

/// RIVET_SHELL_POPUP=appmenu (the Rivet menu) or appmenu:N (the app's Nth menu, from 1): the
/// app menu item opens it under its button on the first frame, as a key would.
fn appmenu_want() -> Option<i32> {
    let v = std::env::var("RIVET_SHELL_POPUP").ok()?;
    let rest = v.strip_prefix("appmenu")?;
    Some(rest.strip_prefix(':').and_then(|n| n.parse().ok()).unwrap_or(0))
}

pub fn demo_status() -> Status {
    // RIVET_SHELL_FLOATING=on|off: the workspace in view says whether it floats its windows,
    // as Softcore's do, so quick settings shows its switch; =rows: it tiles them in rows.
    let floating = std::env::var("RIVET_SHELL_FLOATING").ok().map(|v| v == "on");
    let rows = std::env::var("RIVET_SHELL_FLOATING").as_deref() == Ok("rows");
    let ws = |k: &str, active: bool, busy: bool| Workspace { key: k.into(), id: k.into(), label: k.into(), active, busy, output: String::new(), focused: active, floating: floating.filter(|_| active), vertical: rows.then_some(true).filter(|_| active) };
    // RIVET_SHELL_APPMENU=away: the workspace in view is empty and the focused window is on
    // another, so the app menu item shows the Rivet menu alone.
    let away = std::env::var("RIVET_SHELL_APPMENU").as_deref() == Ok("away");
    // RIVET_SHELL_WS_LIST=1,2*,3~: the workspaces (* the one in view, ~ an empty one).
    let list = std::env::var("RIVET_SHELL_WS_LIST").ok().map(|l| l.split(',').map(|k| ws(k.trim_end_matches(['*', '~']), k.ends_with('*'), !k.ends_with('~'))).collect());
    let mut st = Status {
        workspaces: list.unwrap_or_else(|| vec![ws("1", false, true), ws("2", true, !away), ws("3", false, true), ws("4", false, false)]),
        fullscreen: false,
        running: vec!["rivet-files".into(), "rivet-terminal".into()],
        window: "Rivet Files — Documents".into(),
        focus_app: "rivet-files".into(),
        focus_pid: Some(4242),
        focus_ws: Some(if away { "3" } else { "2" }.into()),
        volume: Some((45, false)),
        mic: Some((80, false)),
        brightness: Some(70),
        media: Some(Media {
            player: "Rivet Cinema".into(),
            title: "Low Tide".into(),
            artist: "The Harbor Lights".into(),
            playing: std::env::var("RIVET_SHELL_PAUSED").is_err(),
            album: "Shorelines".into(),
            art: std::env::var("RIVET_SHELL_COVER").unwrap_or_default(),
            bus: "org.mpris.MediaPlayer2.rivet_cinema".into(),
            app: "rivet-cinema".into(),
            can_prev: true,
            can_next: true,
            can_seek: true,
            shuffle: Some(false),
            repeat: Some(crate::mpris::Repeat::All),
            volume: Some(70),
            ..Default::default()
        }),
        media_pos: (87, 241),
        media_clock: crate::mpris::Clock { at: 87.0, len: 241.0, rate: 1.0, since: None },
        // RIVET_SHELL_PLAYERS=2: a second player (a browser tab) to switch to.
        players: {
            let tab = |bus: &str, name: &str, app: &str, title: &str, playing| crate::sys::PlayerTab { bus: bus.into(), name: name.into(), app: app.into(), title: title.into(), playing };
            let mut v = vec![tab("org.mpris.MediaPlayer2.rivet_cinema", "Rivet Cinema", "rivet-cinema", "Low Tide", true)];
            if std::env::var("RIVET_SHELL_PLAYERS").is_ok_and(|n| n != "1" && n != "0") {
                v.push(tab("org.mpris.MediaPlayer2.firefox.instance_1_7", "youtube.com", "firefox", t!("shot-lighthouse-keeping-explained"), false));
            }
            v
        },
        net: Net::Wifi(t!("shot-home").into()),
        wifi_on: Some(true),
        bluetooth: Some(false),
        vpns: crate::vpn::demo().list,
        profile: demo_profiles().map(|p| p.active),
        profiles: demo_profiles().map(|p| p.offered).unwrap_or_default(),
        battery: demo_power().map(|b| (b.pct, b.charging())),
        power: demo_power(),
        cpu: 23.0,
        mem: (6_700_000_000, 16_000_000_000),
        input: Some(crate::input_source::fcitx_sources(&[("keyboard-us".into(), String::new()), ("pinyin".into(), String::new()), ("mozc".into(), String::new())], &[], "pinyin")),
    };
    // RIVET_SHELL_PLAYERS=0: nothing playing.
    if std::env::var("RIVET_SHELL_PLAYERS").as_deref() == Ok("0") {
        (st.media, st.players, st.media_pos, st.media_clock) = (None, Vec::new(), (0, 0), Default::default());
    }
    st
}

pub fn demo_notes() -> Vec<Note> {
    let now = Local::now();
    let note = |id: u32, app: &str, icon: &str, summary: &str, body: &str, mins: i64, actions: &[(&str, &str)]| Note {
        id,
        app: app.into(),
        icon: icon.into(),
        desktop: String::new(),
        summary: summary.into(),
        body: body.into(),
        actions: actions.iter().map(|(k, l)| (k.to_string(), l.to_string())).collect(),
        urgency: 1,
        show_for: Some(Duration::from_secs(6)),
        own_time: false,
        at: now - chrono::Duration::minutes(mins),
    };
    vec![
        note(3, "Rivet Files", "rivet-files", t!("shot-copy-finished"), t!("shot-42-files-copied-to-backups"), 0, &[("open", t!("shot-open-folder"))]),
        note(2, t!("shot-calendar"), "x-office-calendar", t!("shot-team-check-in-in-10-minutes"), "", 4, &[]),
        note(1, t!("shot-updates"), "system-software-update", t!("shot-updates-are-ready"), t!("shot-restart-when-it-suits-you-to-finish-installing-t"), 62, &[]),
    ]
}

/// A screenshot's notification as Softcore sends it, the picture from the source tree, with the
/// shell's Edit Image button.
pub fn demo_screenshot_note() -> Note {
    let mut n = Note {
        id: 4,
        app: "Softcore".into(),
        icon: concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/screenshots/shell-wide.jpg").into(),
        desktop: String::new(),
        summary: t!("shot-screenshot-saved").into(),
        body: "/home/me/Pictures/Screenshots/Screenshot from 2026-11-30 10-22-33.png, and on the clipboard".into(),
        actions: Vec::new(),
        urgency: 1,
        show_for: Some(Duration::from_secs(6)),
        own_time: false,
        at: Local::now(),
    };
    n.offer_edit();
    n
}

impl ShotApp {
    pub fn new(cc: &eframe::CreationContext, path: std::path::PathBuf) -> ShotApp {
        crate::config::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
        let mut s = Settings::default();
        // Only Rivet's own apps in the dock: pictures of the shell show no other project's icon.
        s.dock_apps.retain(|a| a.starts_with("rivet-"));
        match std::env::var("RIVET_SHELL_THEME").as_deref() {
            Ok("light") => (s.theme, s.follow_desktop_colors, s.color_mode) = (Mode::Light, false, Mode::Light),
            Ok("dark") => (s.theme, s.follow_desktop_colors) = (Mode::Dark, false),
            _ => {}
        }
        if let Some(n) = std::env::var("RIVET_SHELL_ACCENT").ok().and_then(|h| u32::from_str_radix(h.trim_start_matches('#'), 16).ok()) {
            s.accent = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
            s.follow_desktop_colors = false;
        }
        // Checks: the on-screen keyboard floating, and its size (RIVET_SHELL_OSK=float, RIVET_SHELL_OSK_SIZE=120).
        s.osk_float = std::env::var("RIVET_SHELL_OSK").is_ok_and(|v| v.split(',').any(|w| w == "float"));
        if let Some(n) = std::env::var("RIVET_SHELL_OSK_SIZE").ok().and_then(|v| v.parse().ok()) {
            s.osk_size = crate::osk::step_size(n, 0);
        }
        // Checks: the on-screen display's place, size and bar colour (RIVET_SHELL_OSD_STYLE=top,large,tertiary).
        if let Ok(o) = std::env::var("RIVET_SHELL_OSD_STYLE") {
            let mut parts = o.split(',');
            s.osd_place = crate::config::OsdPlace::from(parts.next().unwrap_or_default());
            s.osd_size = crate::config::LaunchSize::from(parts.next().unwrap_or_default());
            s.osd_color = parts.next().and_then(crate::style::Role::from);
        }
        // Checks: the notification cards' corner and width (RIVET_SHELL_NOTE_STYLE=bottom-left,large)
        // and their own look (RIVET_SHELL_NOTE_LOOK=radius=4;opacity=0.8, as in the settings file).
        if let Ok(o) = std::env::var("RIVET_SHELL_NOTE_STYLE") {
            let mut parts = o.split(',');
            s.note_place = crate::config::NotePlace::from(parts.next().unwrap_or_default());
            s.note_width = crate::config::LaunchSize::from(parts.next().unwrap_or_default());
        }
        if let Ok(l) = std::env::var("RIVET_SHELL_NOTE_LOOK") {
            s.note_look = crate::style::Style::parse(&l, '=', ';');
        }
        // Checks: a look for the panels and dock (as in the settings file).
        if let Ok(c) = std::env::var("RIVET_SHELL_CLOCK") {
            s.clock_format = c;
        }
        if let Ok(c) = std::env::var("RIVET_SHELL_TRAY") {
            s.tray_color = crate::config::TrayColor::from(&c);
        }
        if let Ok(l) = std::env::var("RIVET_SHELL_LAUNCHER") {
            // "system", or a custom icon's name or path.
            (s.launcher_icon, s.launcher_custom) = if l == "system" { (crate::config::LauncherIcon::System, String::new()) } else { (crate::config::LauncherIcon::Custom, l) };
        }
        if let Some(n) = std::env::var("RIVET_SHELL_SURFACE").ok().and_then(|h| u32::from_str_radix(&h, 16).ok()) {
            let c = Some([(n >> 16) as u8, (n >> 8) as u8, n as u8]);
            (s.surface_dark, s.surface_light) = (c, c);
        }
        s.surface_tint = std::env::var("RIVET_SHELL_TINT").is_ok();
        if let Ok(i) = std::env::var("RIVET_SHELL_ICONS") {
            s.icon_theme = i;
        }
        if let Ok(l) = std::env::var("RIVET_SHELL_LOOK") {
            s.look = crate::style::Style::parse(&l, '=', ';');
        }
        // RIVET_SHELL_WEATHER=1: the weather widget and the panel's Weather item, with a sample
        // reading (none: no place chosen; failed: the service can't be reached; night: a clear
        // night). RIVET_SHELL_POPUP=weather opens the item's popup. RIVET_SHELL_UNITS=imperial.
        if std::env::var("RIVET_SHELL_WEATHER").is_ok() || std::env::var("RIVET_SHELL_POPUP").as_deref() == Ok("weather") {
            if !s.widgets.iter().any(|w| w.board == Board::Desktop && w.kind == WidgetKind::Weather) {
                s.widgets.push(Placed::new(WidgetKind::Weather, Board::Desktop));
            }
            (s.weather_place, s.weather_at) = ("Portland, Oregon, United States".into(), Some((45.52, -122.68)));
            s.weather_units = std::env::var("RIVET_SHELL_UNITS").ok().and_then(|u| crate::weather::Units::parse(&u)).unwrap_or(crate::weather::Units::Metric);
            let right = &mut s.panels[0].zones[2];
            let at = right.iter().position(|i| i == "network").unwrap_or(0);
            right.insert(at, "weather".into());
        }
        // RIVET_SHELL_CLIP=1: the panel's Clipboard item, with a sample history (=empty: nothing
        // copied yet). RIVET_SHELL_POPUP=clipboard opens its popup; RIVET_SHELL_QUERY=@clip
        // with RIVET_SHELL_POPUP=launcher searches it.
        let clip_on = std::env::var("RIVET_SHELL_CLIP").is_ok() || std::env::var("RIVET_SHELL_POPUP").as_deref() == Ok("clipboard");
        if clip_on {
            let right = &mut s.panels[0].zones[2];
            let at = right.iter().position(|i| i == "network").unwrap_or(0);
            right.insert(at, "clipboard".into());
        }
        // RIVET_SHELL_POPUP=softcore: the Softcore item, as on Softcore, and its popover.
        if std::env::var("RIVET_SHELL_POPUP").as_deref() == Ok("softcore") {
            let right = &mut s.panels[0].zones[2];
            let at = right.iter().position(|i| i == "network").unwrap_or(0);
            right.insert(at, "softcore".into());
        }
        if std::env::var("RIVET_SHELL_POPUP").as_deref() == Ok("ai") {
            let right = &mut s.panels[0].zones[2];
            let at = right.iter().position(|i| i == "network").unwrap_or(0);
            right.insert(at, "ai".into());
            if let Ok(p) = std::env::var("RIVET_SHELL_AI_PINS") {
                s.ai_pins = p.split(',').map(String::from).collect();
            }
        }
        if let Ok(l) = std::env::var("RIVET_SHELL_LEVELS") {
            let show = crate::config::Show::from(&l);
            (s.vol_show, s.bright_show, s.batt_show) = (show, show, show);
        }
        if let Ok(p) = std::env::var("RIVET_SHELL_POWER") {
            s.power_style = crate::config::PowerStyle::from(&p);
        }
        if let Ok(w) = std::env::var("RIVET_SHELL_WS") {
            s.ws_style = crate::config::WsStyle::from(&w);
        }
        if let Ok(e) = std::env::var("RIVET_SHELL_EDGE") {
            s.panels[0].edge = Edge::from(&e);
            if s.panels[0].vertical() {
                s.dock = false;
            }
        }
        // RIVET_SHELL_GROUPS="volume+brightness/bg:primary;network+bluetooth+battery/bg:auto/show:2": groups on the first panel.
        if let Ok(g) = std::env::var("RIVET_SHELL_GROUPS") {
            s.panels[0].groups = g.split(';').map(crate::panels::Group::parse).collect();
            // RIVET_SHELL_FUSE=1: groups side by side join.
            s.panels[0].fuse = std::env::var("RIVET_SHELL_FUSE").is_ok();
        }
        // RIVET_SHELL_LAUNCH=list:large:48:panel:6:4 (view, size, icon size, place, rows, columns):
        // the launcher's layout.
        if let Ok(l) = std::env::var("RIVET_SHELL_LAUNCH") {
            let mut it = l.split(':');
            s.launch_view = crate::config::LaunchView::from(it.next().unwrap_or(""));
            s.launch_size = crate::config::LaunchSize::from(it.next().unwrap_or(""));
            s.launch_icon = it.next().and_then(|n| n.parse().ok()).unwrap_or(42);
            s.launch_place = crate::config::LaunchPlace::from(it.next().unwrap_or(""));
            s.launch_rows = it.next().and_then(|n| n.parse().ok()).unwrap_or(0);
            s.launch_cols = it.next().and_then(|n| n.parse().ok()).unwrap_or(0);
        }
        // RIVET_SHELL_MEDIA=viz,controls,artist-title,nocover,noprogress: the Now Playing item's
        // options (on the first panel, added when it isn't there). RIVET_SHELL_COVER=file is its cover.
        if let Ok(m) = std::env::var("RIVET_SHELL_MEDIA") {
            let has = |w: &str| m.split(',').any(|x| x == w);
            (s.media_viz, s.media_controls, s.media_art, s.media_progress) = (has("viz"), has("controls"), !has("nocover"), !has("noprogress"));
            if let Some(t) = crate::config::MediaText::ALL.into_iter().find(|t| has(t.name())) {
                s.media_text = t;
            }
            if !s.panels[0].has("media") {
                s.panels[0].zones[1].insert(0, "media".into());
            }
        }
        // RIVET_SHELL_PLUGIN_ICON=text|highlight: the plugin item's icon in one colour.
        if let Ok(c) = std::env::var("RIVET_SHELL_PLUGIN_ICON") {
            s.set_plugin("disk", crate::plugins::ICON_COLOR, &c);
        }
        // RIVET_SHELL_POPUP=start-menu: the Start Menu's button at the panel's start, as turning
        // it on puts it, with the desktop's widgets put away so Glass doesn't show them through it.
        if std::env::var("RIVET_SHELL_POPUP").as_deref() == Ok("start-menu") {
            s.panels[0].zones[0].insert(0, "plugin:start-menu".into());
            s.widgets.retain(|w| w.board != Board::Desktop);
        }
        if std::env::var("RIVET_SHELL_PLUGIN").as_deref() == Ok("1") {
            // Before the power button (the start of the zone is what a narrow screen leaves out).
            let at = s.panels[0].zones[2].len().saturating_sub(1);
            s.panels[0].zones[2].insert(at, "plugin:disk".into());
        }
        // RIVET_SHELL_PLUGIN=apps: Notes, FTP and Edit on the panel (a picture of the plugins
        // that come with the shell). Before the power button, as a person would place them.
        if std::env::var("RIVET_SHELL_PLUGIN").as_deref() == Ok("apps") {
            let at = s.panels[0].zones[2].len().saturating_sub(1);
            for id in ["plugin:edit", "plugin:ftp", "plugin:notes"] {
                s.panels[0].zones[2].insert(at, id.into());
            }
        }
        // RIVET_SHELL_WIDGETS=0.5,0.5:1,1: the clock's and the system widget's dragged places (as
        // fractions of the room they move in; a part left empty stays in its usual place).
        if let Ok(w) = std::env::var("RIVET_SHELL_WIDGETS") {
            let mut it = w.split(':');
            let pair = |p: Option<&str>| p.and_then(|p| p.split_once(',')).and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)));
            for kind in [WidgetKind::Clock, WidgetKind::System] {
                let at = pair(it.next());
                if let Some(w) = s.widgets.iter_mut().find(|w| w.board == Board::Desktop && w.kind == kind) {
                    w.at = at;
                }
            }
        }
        // RIVET_SHELL_WIDGET_SIZES=0.2,0.5:0.25,0.6: the clock's and the system widget's sizes, as
        // fractions of the room (a part left empty keeps its own size), to see a resized widget.
        if let Ok(w) = std::env::var("RIVET_SHELL_WIDGET_SIZES") {
            let mut it = w.split(':');
            let pair = |p: Option<&str>| p.and_then(|p| p.split_once(',')).and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)));
            for kind in [WidgetKind::Clock, WidgetKind::System] {
                let size = pair(it.next());
                if let Some(w) = s.widgets.iter_mut().find(|w| w.board == Board::Desktop && w.kind == kind) {
                    w.size = size;
                }
            }
        }
        // RIVET_SHELL_FONTS=base:panel:launcher sets the three fonts (a part left empty follows).
        if let Ok(f) = std::env::var("RIVET_SHELL_FONTS") {
            let mut it = f.split(':').map(str::to_string);
            (s.font, s.launcher_font) = (it.next().unwrap_or_default(), {
                let p = it.next().unwrap_or_default();
                if let Some(first) = s.panels.first_mut() {
                    first.font = p;
                }
                it.next().unwrap_or_default()
            });
        }
        // RIVET_SHELL_SIZE=48:10: the first panel's thickness, and the room between its items.
        if let (Some((a, b)), Some(p)) = (std::env::var("RIVET_SHELL_SIZE").ok().and_then(|v| v.split_once(':').map(|(a, b)| (a.parse().ok(), b.parse().ok()))), s.panels.first_mut()) {
            (p.size, p.spacing) = (a, b);
        }
        // RIVET_SHELL_QUICK_STYLE=tiles: how quick settings is laid out; RIVET_SHELL_QUICK_PAGE=wifi
        // (bluetooth, sound): the Pills layout opened on that page.
        if let Ok(q) = std::env::var("RIVET_SHELL_QUICK_STYLE") {
            s.quick_style = crate::config::QuickStyle::from(&q);
        }
        if let Ok(p) = std::env::var("RIVET_SHELL_QUICK_PAGE") {
            crate::quick_alt::open_page(&cc.egui_ctx, crate::quick_alt::Page::from(&p));
        }
        // RIVET_SHELL_QUICK=toggles: the quick settings item's symbol.
        if let Ok(q) = std::env::var("RIVET_SHELL_QUICK") {
            s.quick_icon = crate::config::QuickIcon::from(&q);
        }
        // RIVET_SHELL_ROLES=3584e4:e5a50a: a style and accent of the shell's own, with this
        // secondary and tertiary (a part left empty is made from the accent).
        if let Ok(r) = std::env::var("RIVET_SHELL_ROLES") {
            let (a, b) = r.split_once(':').unwrap_or((&r, ""));
            let hex = |h: &str| u32::from_str_radix(h, 16).ok().filter(|_| h.len() == 6).map(|n| [(n >> 16) as u8, (n >> 8) as u8, n as u8]);
            (s.follow_desktop_colors, s.secondary, s.tertiary) = (false, hex(a), hex(b));
        }
        // RIVET_SHELL_COLORS=2: how much the secondary and tertiary colours are used.
        if let Some(n) = std::env::var("RIVET_SHELL_COLORS").ok().and_then(|n| n.parse().ok()) {
            s.color_use = n;
        }
        // RIVET_SHELL_SPACER=40: a spacer that size after the first panel's first item.
        if let (Some(n), Some(p)) = (std::env::var("RIVET_SHELL_SPACER").ok().and_then(|n| n.parse::<u32>().ok()), s.panels.first_mut()) {
            p.zones[0].insert(1.min(p.zones[0].len()), format!("spacer:{n}"));
        }
        // RIVET_SHELL_SPACE=20:0: the first panel's offset from its edge, and its room before windows.
        if let (Some((o, g)), Some(p)) = (std::env::var("RIVET_SHELL_SPACE").ok().and_then(|v| v.split_once(':').map(|(o, g)| (o.parse().ok(), g.parse().ok()))), s.panels.first_mut()) {
            (p.offset, p.gap) = (o, g);
        }
        // RIVET_SHELL_LEN=60 (or 60:start, or fit): a shorter panel.
        if let Ok(l) = std::env::var("RIVET_SHELL_LEN") {
            let (n, along) = l.split_once(':').unwrap_or((&l, "center"));
            s.panels[0].length = crate::panels::parse_length(n);
            s.panels[0].along = crate::config::Along::from(along);
        }
        // RIVET_SHELL_PANEL="edge=top;center=plugin:notes,clock;anchor=clock": the first panel,
        // as a line of the settings file.
        if let Ok(line) = std::env::var("RIVET_SHELL_PANEL") {
            s.panels[0] = crate::panels::PanelCfg::parse(&line);
            if s.panels[0].vertical() {
                s.dock = false;
            }
        }
        if std::env::var("RIVET_SHELL_PANELS").as_deref() == Ok("2") {
            // A second panel along the bottom, edge to edge, with other items in its zones.
            let list = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
            s.panels.push(crate::panels::PanelCfg { edge: Edge::Bottom, floating: false, zones: [list(&["workspaces", "window-title"]), list(&["media"]), list(&["system", "clock"])], ..crate::panels::PanelCfg::bare() });
            s.dock = false;
        }
        // RIVET_SHELL_APPMENU=1|none (or an app menu popup): the app menu item at the start of the
        // first panel, in place of the window title, showing Rivet Files' menus (none: an app
        // that shares no menus). RIVET_SHELL_APPMENU_ICON=system|NAME|PATH: the Rivet menu's symbol.
        if std::env::var("RIVET_SHELL_APPMENU").is_ok() || appmenu_want().is_some() || std::env::var("RIVET_SHELL_POPUP").as_deref() == Ok("about") {
            if let Some(p) = s.panels.first_mut() {
                for z in p.zones.iter_mut() {
                    z.retain(|i| i != "window-title" && i != "app-menu");
                }
                p.zones[0].insert(0, "app-menu".into());
                // The clock moves to the end and the rest of the middle goes, leaving the menus the
                // room a menu bar has.
                let middle = std::mem::take(&mut p.zones[1]);
                p.zones[2].splice(0..0, middle.into_iter().filter(|i| i == "clock"));
                p.zones[0].retain(|i| i != "launcher");
                p.zones[2].retain(|i| !matches!(i.as_str(), "media" | "tray" | "brightness"));
            }
            match std::env::var("RIVET_SHELL_APPMENU_ICON").as_deref() {
                Ok("system") => s.appmenu_icon = crate::config::RivetIcon::System,
                Ok(c) if !c.is_empty() => (s.appmenu_icon, s.appmenu_custom) = (crate::config::RivetIcon::Custom, c.to_string()),
                _ => {}
            }
        }
        // RIVET_SHELL_ROW=3|over|fit: three panels sharing the top row (see panels::demo_row).
        if let Ok(r) = std::env::var("RIVET_SHELL_ROW") {
            crate::panels::demo_row(&mut s.panels, r == "over", r == "fit");
        }
        // RIVET_SHELL_PANEL_LINES="edge=top;…|edge=top;…": the panels, as the settings file's panel lines.
        if let Ok(l) = std::env::var("RIVET_SHELL_PANEL_LINES") {
            s.panels = l.split('|').map(crate::panels::PanelCfg::parse).collect();
            s.dock = false;
        }
        // RIVET_SHELL_PANEL_LOOK=opacity=0: every panel's own look.
        if let Ok(l) = std::env::var("RIVET_SHELL_PANEL_LOOK") {
            for p in s.panels.iter_mut().filter(|p| p.sub.is_none()) {
                p.look = crate::style::Style::parse(&l, '=', ';');
            }
        }
        // RIVET_SHELL_SUB=open|stay|rolled: a sub panel under the first panel, with its button on
        // it: rolled out for a moment, left open (keeping its room), or rolled up.
        if let Ok(how) = std::env::var("RIVET_SHELL_SUB")
            && let Some(i) = crate::panels::add_sub(&mut s.panels, 0)
        {
            let list = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
            s.panels[i].zones = [list(&["dock"]), Vec::new(), list(&["system", "ai"])];
            if let Some(sub) = s.panels[i].sub.as_mut() {
                (sub.stay, sub.open) = (how == "stay", how == "stay");
            }
            crate::panels::rename_sub(&mut s.panels, i, t!("shot-shortcuts"));
            // RIVET_SHELL_SUB_PLAIN: not a drawer, and its own length.
            if let Some(sub) = s.panels[i].sub.as_mut().filter(|_| std::env::var_os("RIVET_SHELL_SUB_PLAIN").is_some()) {
                (sub.fit, sub.drawer) = (false, false);
            }
            // RIVET_SHELL_SUB_HANDLE=true,120,4,start,tertiary: its handle (as in the settings file).
            if let (Ok(h), Some(sub)) = (std::env::var("RIVET_SHELL_SUB_HANDLE"), s.panels[i].sub.as_mut()) {
                *sub = crate::panels::PanelCfg::parse(&format!("sub=x;handle={h}")).sub.map(|x| crate::panels::Sub { handle: x.handle, ..sub.clone() }).unwrap_or(sub.clone());
            }
            s.tidy_panels();
        }
        if std::env::var_os("RIVET_SHELL_TRAY_PIXMAPS").is_some() && !s.panels[0].zones.iter().flatten().any(|i| i == "tray") {
            // Real apps' tray icons: the tray at the start of the right zone, to see them.
            s.panels[0].zones[2].insert(0, "tray".into());
        }
        // RIVET_SHELL_FAVS=1: the launcher's favourites row, with a few apps in it (=empty: none).
        match std::env::var("RIVET_SHELL_FAVS").as_deref() {
            Ok("1") => {
                s.launch_favorites = true;
                s.launch_favorite_apps = vec!["firefox".into(), "rivet-files".into(), "rivet-terminal".into(), "rivet-notes".into()];
            }
            Ok("empty") => s.launch_favorites = true,
            _ => {}
        }
        // RIVET_SHELL_HIDDEN=htop,vim: apps the launcher leaves out.
        if let Ok(h) = std::env::var("RIVET_SHELL_HIDDEN") {
            s.launch_hidden_apps = h.split(',').map(String::from).collect();
        }
        if std::env::var("RIVET_SHELL_PANEL_DOCK").as_deref() == Ok("1") {
            // The dock as a panel item, in the left zone, and no dock of its own.
            s.panels[0].zones[0].push("dock".into());
            s.dock = false;
        }
        let dir = std::env::temp_dir().join(format!("rivet-shell-shot-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        // RIVET_SHELL_WALL=file: that picture as the wallpaper (documentation pictures).
        let own = std::env::var("RIVET_SHELL_WALL").ok().map(std::path::PathBuf::from).and_then(|p| crate::wall::thumbnail(&p, 3840));
        let wall_img = own.or_else(|| crate::wall::demo_png(&dir).and_then(|p| crate::wall::thumbnail(&p, 1100)));
        let _ = cc;
        let _ = std::fs::remove_dir_all(&dir);
        // The wallpaper chooser's folder: demo pictures, never the person's.
        rivet_media::thumbs::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
        let walls = std::env::temp_dir().join("rivet-shell-shot-walls");
        let _ = std::fs::create_dir_all(&walls);
        if let Some(p) = crate::wall::demo_folder(&walls) {
            (s.wallpaper, s.wallpaper_dir) = (p.to_string_lossy().into_owned(), walls.to_string_lossy().into_owned());
        }
        // RIVET_SHELL_DASH=clock:1,plugin:disk:1: the overview's dashboard.
        if let Ok(d) = std::env::var("RIVET_SHELL_DASH") {
            s.overview_items = crate::config::Settings::from_text(&format!("overview_items={d}")).overview_items;
        }
        let query = std::env::var("RIVET_SHELL_QUERY").unwrap_or_default();
        let query_clip = query.trim_start().starts_with("@clip");
        crate::launcher::SHOT_MENU.store(std::env::var("RIVET_SHELL_APP_MENU").is_ok(), std::sync::atomic::Ordering::Relaxed);
        // Checks: popups joined to the panel (with RIVET_SHELL_LOOK's `popups=attached`).
        let attached = s.look.attach == Some(true);
        let popup = match std::env::var("RIVET_SHELL_POPUP").as_deref() {
            // RIVET_SHELL_SEL=N selects an entry; RIVET_SHELL_APP_MENU=1 opens its menu.
            Ok("launcher") => Some(Popup { kind: PopupKind::Launcher { query, sel: std::env::var("RIVET_SHELL_SEL").ok().and_then(|v| v.parse().ok()).unwrap_or(0) }, anchor_x: 0.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("calendar") => Some(Popup { kind: PopupKind::Calendar { month: 0, day: None }, anchor_x: 550.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            // RIVET_SHELL_CONFIRM=logout|restart|shutdown: the dialog asking about it, six seconds
            // into its countdown; RIVET_SHELL_SEL=N: where the keyboard is.
            Ok("power") => Some(Popup {
                kind: PopupKind::Power {
                    confirm: std::env::var("RIVET_SHELL_CONFIRM").ok().and_then(|c| crate::power_ui::actions().into_iter().find(|a| a.key == c)).map(|a| a.power),
                    sel: std::env::var("RIVET_SHELL_SEL").ok().and_then(|v| v.parse().ok()).unwrap_or(0),
                    since: std::time::Instant::now().checked_sub(Duration::from_millis(5500)),
                },
                anchor_x: 1080.0,
                output: String::new(),
                focus: false,
                from: None,
                attach: None,
                panel: None,
                join: None,
                card: None,
            }),
            Ok("control") => Some(Popup { kind: PopupKind::Control { drag: None }, anchor_x: 1050.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("network") => Some(Popup { kind: PopupKind::Network { ask: std::env::var("RIVET_SHELL_ASK").ok().map(|a| (a, "secret".into())) }, anchor_x: 1000.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("bluetooth") => Some(Popup { kind: PopupKind::Bluetooth, anchor_x: 1000.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("clipboard") => Some(Popup { kind: PopupKind::Clipboard { sel: std::env::var("RIVET_SHELL_SEL").ok().and_then(|v| v.parse().ok()) }, anchor_x: 980.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("notifications") => Some(Popup { kind: PopupKind::Notifications, anchor_x: 1010.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("softcore") => Some(Popup { kind: PopupKind::Softcore { drag: None }, anchor_x: 940.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("ai") => Some(Popup { kind: PopupKind::Ai, anchor_x: 900.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("weather") => Some(Popup { kind: PopupKind::Weather, anchor_x: 900.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("sound") => Some(Popup { kind: PopupKind::Sound { drag: None }, anchor_x: 1000.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("battery") => Some(Popup { kind: PopupKind::Battery, anchor_x: 1010.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            // RIVET_SHELL_POPUP=wallpaper: the wallpaper item's chooser. overview (with
            // -media, -calendar, -quick, -weather, -wallpaper for a tab, -edit arranging it).
            Ok("wallpaper") => Some(Popup { kind: PopupKind::Wallpaper, anchor_x: 900.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok(p) if p.starts_with("overview") => {
                let rest = p.trim_start_matches("overview").trim_start_matches('-');
                let mut pop = Popup::overview(rest == "edit", "");
                if let PopupKind::Overview { tab, .. } = &mut pop.kind {
                    *tab = crate::config::OverviewTab::from(rest);
                }
                (pop.anchor_x, pop.focus) = (640.0, false);
                Some(pop)
            }
            Ok("media") => Some(Popup { kind: PopupKind::Media, anchor_x: 760.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("auth" | "keyring") => Some(Popup { kind: PopupKind::Auth { typed: "secret".into(), round: 1 }, anchor_x: 0.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("plugin") => {
                Some(Popup { kind: PopupKind::Plugin { id: if std::env::var("RIVET_SHELL_PLUGIN").as_deref() == Ok("bookmarks") { "bookmarks".into() } else { "disk".into() } }, anchor_x: 640.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None })
            }
            Ok("tray") => Some(Popup { kind: PopupKind::TrayMenu { key: ":1.chat/StatusNotifierItem".into(), path: Vec::new() }, anchor_x: 760.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("panel-dock-menu") => {
                Some(Popup { kind: PopupKind::DockMenu { app: "rivet-files".into(), pinned: true }, anchor_x: 330.0, output: String::new(), focus: false, from: Some((Edge::Top, if attached { 40.0 } else { 44.0 })), attach: attached.then_some(0), panel: Some(0), join: None, card: None })
            }
            Ok("downloads") => Some(Popup { kind: PopupKind::Downloads, anchor_x: 200.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("trash") => Some(Popup { kind: PopupKind::TrashMenu { confirm: std::env::var("RIVET_SHELL_CONFIRM").is_ok() }, anchor_x: 240.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            // RIVET_SHELL_POPUP=hud: the HUD; hud-edit: being arranged; widgets-edit: the
            // desktop's widgets being arranged (RIVET_SHELL_QUERY: typed on the HUD;
            // RIVET_SHELL_HUD_PICK=N: the app chosen with the arrow keys, counting from 0).
            Ok("hud") => Some(Popup::at(PopupKind::Hud { edit: false, query: std::env::var("RIVET_SHELL_QUERY").unwrap_or_default(), pick: std::env::var("RIVET_SHELL_HUD_PICK").ok().and_then(|n| n.parse().ok()), card: None, opened: None }, 0.0, "")),
            Ok("hud-edit") => Some(Popup::at(PopupKind::Hud { edit: true, query: String::new(), pick: None, card: None, opened: None }, 0.0, "")),
            Ok("widgets-edit") => Some(Popup::at(PopupKind::WidgetEdit, 0.0, "")),
            // The app menu item (RIVET_SHELL_APPMENU), opened by the bar itself, under its button.
            Ok(p) if p.starts_with("appmenu") => None,
            Ok("about") => Some(Popup { kind: PopupKind::About, anchor_x: f32::NAN, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            Ok("dock-menu") => Some(Popup { kind: PopupKind::DockMenu { app: "rivet-terminal".into(), pinned: true }, anchor_x: -50.0, output: String::new(), focus: false, from: None, attach: None, panel: None, join: None, card: None }),
            // The Start Menu (RIVET_SHELL_START=all: every app; RIVET_SHELL_SORT=alpha: A to Z;
            // RIVET_SHELL_QUERY: typed into its search; RIVET_SHELL_SEL=N: the Nth thing chosen),
            // opened from its button as a click opens it.
            Ok("start-menu") => {
                let st = crate::plugin_view::State { query: query.clone(), sel: std::env::var("RIVET_SHELL_SEL").ok().and_then(|v| v.parse().ok()), ..Default::default() };
                let mut p = Popup::at(PopupKind::PluginView { id: "start-menu".into(), st: Box::new(st) }, f32::NAN, "");
                if let Some((idx, from, attach, at)) = crate::launcher::home_for(&s, "", "plugin:start-menu") {
                    (p.from, p.attach, p.panel, p.anchor_x) = (Some(from), attach.then_some(idx), Some(idx), at);
                }
                p.focus = false;
                Some(p)
            }
            _ => None,
        };
        // Joined popups open from the first panel (a floating one along the top).
        let popup = popup.map(|mut p| {
            if attached && !matches!(p.kind, PopupKind::Launcher { .. }) && !(matches!(p.kind, PopupKind::DockMenu { .. }) && p.from.is_none()) {
                (p.from, p.attach) = (Some((Edge::Top, crate::panels::reach(&s.panels, 0, "") - s.panels[0].gap())), Some(0));
            }
            p
        });
        let start_menu = std::env::var("RIVET_SHELL_POPUP").as_deref() == Ok("start-menu");
        let mut apps = if start_menu { crate::start_menu::demo_apps() } else { rivet_xdg::launch::all_apps() };
        apps.sort_by_key(|a| a.name.to_lowercase());
        // The app menu names the focused app (Rivet Files) by its entry, installed or not.
        if ui::find_app(&apps, "rivet-files").is_none() {
            apps.push(rivet_xdg::launch::DesktopApp { id: "rivet-files.desktop".into(), name: "Rivet Files".into(), exec: "rivet-files".into(), icon: "rivet-files".into(), mimes: Vec::new(), categories: Vec::new(), terminal: false });
        }
        let notes = demo_notes();
        let on = |k: &str| std::env::var(k).is_ok_and(|v| v == "1");
        let extra = Extra {
            sweep: None,
            light_moves: true,
            // RIVET_SHELL_CARDS=screenshot: a screenshot's card, with its Edit Image button.
            cards: if on("RIVET_SHELL_CARDS") {
                notes[..2].to_vec()
            } else if std::env::var("RIVET_SHELL_CARDS").as_deref() == Ok("screenshot") {
                vec![demo_screenshot_note()]
            } else {
                Vec::new()
            },
            notes,
            notifying: true,
            dnd: false,
            night: Some(crate::night::Tile { on: true, kelvin: 4000, blocked: None }),
            awake: Some(false),
            osd: match std::env::var("RIVET_SHELL_OSD").as_deref() {
                Ok("1") => Some((OsdKind::Volume, 45, false)),
                Ok("caps") => Some((OsdKind::CapsLock, 1, false)),
                _ => None,
            },
            user: "Rivet".into(),
            radios: demo_radios(),
            ai: demo_ai(),
            weather: match std::env::var("RIVET_SHELL_WEATHER").as_deref() {
                Ok("none") => Default::default(),
                Ok("failed") => crate::weather::Weather { state: crate::weather::State::Failed(t!("shot-couldnt-reach-the-weather-service").into()), place: "Portland, Oregon, United States".into(), ..Default::default() },
                Ok("night") => {
                    let mut w = crate::weather::sample();
                    if let Some(n) = &mut w.now {
                        (n.day, n.code, n.temp) = (false, 0, -3.4);
                    }
                    w
                }
                _ => crate::weather::sample(),
            },
            audio: crate::audio::demo(),
            softcore: {
                // RIVET_SHELL_SOFTCORE=keep: a new resolution waiting to be kept; unset: Softcore
                // doesn't read the shell's display settings; error: a change Softcore refused.
                let how = std::env::var("RIVET_SHELL_SOFTCORE").unwrap_or_default();
                let mut n = crate::softcore_live::demo();
                if how == "keep" {
                    n.keep = Some(std::time::Instant::now() + std::time::Duration::from_secs(12));
                }
                if let Some(sc) = n.screen.as_mut().filter(|_| how == "unset" || how == "error") {
                    sc.settable = how != "unset";
                    sc.what = "Samsung Electric Company Odyssey G95NC Ultra Wide Curved".into();
                }
                if how == "error" {
                    n.error = Some("softcore msg: couldn't reach Softcore at /run/user/1000/softcore.wayland-1.4242.sock: Connection refused".into());
                }
                n
            },
            join: None,
            opened: None,
            auth: Some(if std::env::var("RIVET_SHELL_POPUP").as_deref() == Ok("keyring") { crate::keyring::demo_view() } else { crate::polkit::demo() }),
            viz: Some(crate::viz::demo()),
            drop: None,
            clip: if std::env::var("RIVET_SHELL_CLIP").as_deref() == Ok("empty") { Some(Vec::new()) } else { (clip_on || query_clip).then(crate::clip::sample) },
            // RIVET_SHELL_FILES=1: files the launcher's words found (with RIVET_SHELL_QUERY=budget).
            files: std::env::var("RIVET_SHELL_FILES").is_ok().then(|| std::sync::Arc::new(crate::find::sample(&std::env::var("RIVET_SHELL_QUERY").unwrap_or_default()))),
            can_edit: true,
            // RIVET_SHELL_PLUGIN=1: a plugin's item on the first panel (RIVET_SHELL_POPUP=plugin: its menu).
            // RIVET_SHELL_PLUGIN_SAYS=file: the "disk" item is what that file's lines say (a real
            // plugin's output, to see how the shell shows it).
            plugins: if let Some(text) = std::env::var("RIVET_SHELL_PLUGIN_SAYS").ok().and_then(|f| std::fs::read_to_string(f).ok()) {
                let mut it = crate::plugins::Item { name: std::env::var("RIVET_SHELL_PLUGIN_NAME").unwrap_or_else(|_| "Plugin".into()), keyword: std::env::var("RIVET_SHELL_PLUGIN_KEYWORD").unwrap_or_default(), ..Default::default() };
                for line in text.lines().filter(|l| !l.trim().is_empty()) {
                    crate::plugins::take(&mut it, line, false);
                }
                vec![("disk".to_string(), it)]
            } else if start_menu {
                let page = if std::env::var("RIVET_SHELL_START").as_deref() == Ok("all") { crate::start_menu::Page::All } else { crate::start_menu::Page::Home };
                let sort = if std::env::var("RIVET_SHELL_SORT").as_deref() == Ok("alpha") { crate::start_menu::Sort::Alpha } else { crate::start_menu::Sort::Category };
                let mut it = crate::plugins::Item { name: t!("plugin-start-menu-name").into(), api: crate::plugins::API, ..Default::default() };
                crate::plugins::take(&mut it, &crate::start_menu::demo(page, sort).line().to_string(), false);
                vec![("start-menu".to_string(), it)]
            } else if let Ok(t) = std::env::var("RIVET_SHELL_PLUGIN_TEXTS") {
                // RIVET_SHELL_PLUGIN_TEXTS=notes:1,mail:898,ftp: plugin items with that text on the panel.
                t.split(',').map(|p| p.split_once(':').unwrap_or((p, ""))).map(|(id, text)| (id.to_string(), crate::plugins::Item { name: id.into(), icon: "folder-symbolic".into(), text: text.into(), ..Default::default() })).collect()
            } else if std::env::var("RIVET_SHELL_PLUGIN").as_deref() == Ok("calendar") {
                // RIVET_SHELL_PLUGIN=calendar: a calendar plugin's events around today (with
                // RIVET_SHELL_POPUP=calendar, the days marked and today's listed).
                let today = Local::now().date_naive();
                let ev = |d: i64, title: &str, time: &str, color: [u8; 3]| crate::plugins::DayEvent { id: title.into(), day: Some(today + chrono::Duration::days(d)), title: title.into(), time: time.into(), color: Some(color), ..Default::default() };
                let (work, home, fam) = ([0x72, 0x87, 0xfd], [0xe0, 0x57, 0x3f], [0x40, 0xa0, 0x2b]);
                // Today's standup is on Google Meet, so its row has a Join button.
                let standup = crate::plugins::DayEvent { join: "https://meet.google.com/abc-defg-hij".into(), service: "Google Meet".into(), ..ev(0, t!("shot-standup"), "09:30", work) };
                let events = vec![
                    standup,
                    ev(0, t!("shot-lunch-with-sam"), "12:00", home),
                    ev(0, t!("shot-design-review"), "13:00", work),
                    ev(1, t!("shot-gym"), "18:00", home),
                    ev(2, t!("shot-release-planning"), "10:00", work),
                    ev(3, t!("shot-bins-out"), "", fam),
                    ev(5, t!("shot-dentist"), "08:30", home),
                    ev(8, t!("shot-trip-to-the-coast"), "", fam),
                    ev(9, t!("shot-trip-to-the-coast"), "", fam),
                    ev(-3, t!("shot-mums-birthday"), "", fam),
                    ev(-1, t!("shot-standup"), "09:30", work),
                ];
                vec![("calendar".to_string(), crate::plugins::Item { name: t!("shot-calendar").into(), hidden: true, calendar: true, events, ..Default::default() })]
            } else if std::env::var("RIVET_SHELL_PLUGIN").as_deref() == Ok("bookmarks") {
                // RIVET_SHELL_PLUGIN=bookmarks: a menu whose rows open rows of their own (with
                // RIVET_SHELL_POPUP=plugin; RIVET_SHELL_PLUGIN_SUB=N opens the Nth row's).
                let row = |id: &str, label: &str, sub: &str| crate::plugins::MenuRow { id: id.into(), label: label.into(), sub: sub.into(), icon: "web-browser-symbolic".into(), ..Default::default() };
                let group = |label: &str, links: Vec<crate::plugins::MenuRow>| crate::plugins::MenuRow { label: label.into(), sub: format!("{} links", links.len()), rows: links, ..Default::default() };
                let menu = vec![
                    crate::plugins::MenuRow { id: "start".into(), label: t!("shot-open-the-start-page").into(), icon: "go-home-symbolic".into(), ..Default::default() },
                    crate::plugins::MenuRow { heading: true, label: t!("shot-groups").into(), ..Default::default() },
                    group(t!("shot-daily"), vec![row("a", t!("shot-mail"), "mail.example.org"), row("b", t!("shot-calendar"), "calendar.example.org"), row("c", t!("shot-news"), "news.example.org")]),
                    group(t!("shot-work"), vec![row("d", t!("shot-tickets"), "tickets.example.com"), row("e", t!("shot-docs"), "docs.example.com"), row("f", t!("shot-staging"), "staging.example.com"), row("g", t!("shot-analytics"), "analytics.example.com")]),
                    group(t!("shot-projects"), vec![row("h", "Rivet Apps", "github.com"), row("i", t!("shot-crates"), "crates.io")]),
                ];
                vec![("bookmarks".to_string(), crate::plugins::Item { name: t!("shot-bookmarks").into(), icon: "bookmark-new-symbolic".into(), tooltip: t!("shot-bookmarks-9-links").into(), menu, ..Default::default() })]
            } else if std::env::var("RIVET_SHELL_PLUGIN").as_deref() == Ok("island") {
                // RIVET_SHELL_PLUGIN=island: Notes, Mail, Bookmarks and FTP, as a group of small items.
                let item = |name: &str, icon: &str, text: &str| crate::plugins::Item { name: name.into(), text: text.into(), icon: icon.into(), tooltip: name.into(), ..Default::default() };
                vec![
                    ("notes".into(), item(t!("shot-notes"), "x-office-document-symbolic", "1")),
                    ("mail".into(), item(t!("shot-mail"), "mail-unread-symbolic", "12")),
                    ("bookmarks".into(), item(t!("shot-bookmarks"), "bookmark-new-symbolic", "")),
                    ("ftp".into(), item("FTP", "folder-remote-symbolic", "")),
                ]
            } else if std::env::var("RIVET_SHELL_PLUGIN").as_deref() == Ok("apps") {
                let row = |id: &str, label: &str, sub: &str| crate::plugins::MenuRow { id: id.into(), label: label.into(), sub: sub.into(), ..Default::default() };
                let item = |name: &str, icon: &str, tip: &str, menu: Vec<crate::plugins::MenuRow>| crate::plugins::Item { name: name.into(), text: name.into(), icon: icon.into(), tooltip: tip.into(), menu, ..Default::default() };
                vec![
                    ("notes".into(), item(t!("shot-notes"), "rivet-notes", t!("shot-3-open-todos"), vec![row("a", t!("shot-reply-to-sam"), t!("shot-today")), row("b", t!("shot-ship-the-shell"), t!("shot-today")), row("new", t!("shot-new-note"), "")])),
                    ("ftp".into(), item("FTP", "rivet-ftp", t!("shot-2-connections"), vec![row("work", t!("shot-work"), "sftp"), row("photos", t!("shot-photos"), "sftp")])),
                    ("edit".into(), item(t!("shot-edit"), "rivet-edit", t!("shot-3-recent-folders"), vec![row("apps", "apps", "~/src/apps"), row("site", "site", "~/src/site")])),
                ]
            } else if on("RIVET_SHELL_PLUGIN") {
                let row = |id: &str, label: &str, sub: &str| crate::plugins::MenuRow { id: id.into(), label: label.into(), sub: sub.into(), ..Default::default() };
                vec![(
                    "disk".to_string(),
                    crate::plugins::Item {
                        name: t!("shot-disk-space").into(),
                        text: "212 GB".into(),
                        icon: "drive-harddisk".into(),
                        tooltip: "212 GB free on /".into(),
                        menu: vec![row("/", "/", t!("shot-212-gb-free-of-476-gb")), row("/home", "/home", "640 GB free of 1.8 TB"), row("/boot", "/boot", t!("shot-410-mb-free-of-1-gb"))],
                        ..Default::default()
                    },
                )]
            } else {
                Vec::new()
            },
            tray: {
                let mut t = crate::tray::demo();
                // RIVET_SHELL_TRAY_PIXMAPS=a.json,b.json: real apps' icons instead, as saved by
                // `busctl --user --json=short get-property … IconPixmap`.
                if let Ok(list) = std::env::var("RIVET_SHELL_TRAY_PIXMAPS") {
                    t.items = list.split(',').filter_map(|f| crate::tray::demo_from_busctl(std::path::Path::new(f))).collect();
                }
                if popup.as_ref().is_some_and(|p| matches!(p.kind, PopupKind::TrayMenu { .. })) {
                    t.menu = Some((":1.chat/StatusNotifierItem".into(), Some(crate::tray::demo_menu())));
                }
                t
            },
            appmenu: crate::appmenu::AppMenus { on: true, menus: if std::env::var("RIVET_SHELL_APPMENU").as_deref() == Ok("none") { Vec::new() } else { crate::appmenu::demo_files() }, asked: 0 },
            appmenu_open: appmenu_want().filter(|w| *w > 0).map(|_| crate::appmenu_ui::RIVET),
            appmenu_want: appmenu_want(),
        };
        let mut status = demo_status();
        if popup.as_ref().is_some_and(|p| p.kind == PopupKind::Bluetooth) {
            status.bluetooth = Some(true);
        }
        let osk = std::env::var("RIVET_SHELL_OSK").ok().and_then(|how| crate::osk::Osk::for_shot(&how, &std::env::var("RIVET_SHELL_OSK_LAYOUT").unwrap_or_else(|_| "us".into())));
        // Glass: as on a compositor that blurs, the wallpaper behind (RIVET_GLASS_BLUR=0 for one that doesn't).
        rivet_look::glass::set_blurs(true);
        ShotApp { s, kit: Kit::new(false), status, extra, apps, wall: None, behind_img: wall_img.clone(), wall_img, popup, shot: rivet_kit::Shot::new(path), behind: None, glass: Vec::new(), osk }
    }
}

impl eframe::App for ShotApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // One surface here, so one font: the launcher's when that's what's open, else the first panel's.
        self.kit.face = self.popup.as_ref().map(|p| p.face()).filter(|f| *f == crate::ui::Face::Launcher).unwrap_or(crate::ui::Face::Panel(0));
        self.kit.begin(&ctx, &self.s);
        let full = ui.max_rect();
        let p = ui.painter().clone();
        if let Some(img) = self.wall_img.take() {
            self.wall = Some(ctx.load_texture("demo-wallpaper", img, egui::TextureOptions::LINEAR));
        }
        match &self.wall {
            Some(t) => {
                // Covering the screen: the picture's middle, in the screen's shape.
                let [tw, th] = t.size().map(|v| v as f32);
                let (sx, sy) = if tw / th > full.width() / full.height() { (full.width() / full.height() * th / tw, 1.0) } else { (1.0, full.height() / full.width() * tw / th) };
                let uv = Rect::from_center_size(Pos2::new(0.5, 0.5), Vec2::new(sx, sy));
                p.image(t.id(), full, uv, Color32::WHITE);
            }
            None => {
                p.rect_filled(full, egui::CornerRadius::ZERO, ui.visuals().extreme_bg_color);
            }
        }
        // Glass: what Softcore draws under each see-through shape (wl.rs asks it to), blurred.
        if let Some(g) = rivet_look::glass::of(&ctx) {
            let dark = ui.visuals().dark_mode;
            if self.behind.as_ref().is_none_or(|(d, _)| *d != dark)
                && let Some(img) = self.behind_img.as_ref()
            {
                let px = [full.width().round() as usize, full.height().round() as usize];
                let shown = rivet_kit::backdrop::cover(img, px);
                let b = rivet_kit::backdrop::glass_backdrop(&shown, g.blur, dark, rivet_look::glass::banded(), g.tint == rivet_look::glass::Tint::Wallpaper);
                self.behind = Some((dark, ctx.load_texture("glass-backdrop", b, egui::TextureOptions::LINEAR)));
            }
            if let Some((_, t)) = &self.behind {
                for (r, radius, shown) in &self.glass {
                    let uv = Rect::from_min_max(Pos2::new(r.left() / full.width(), r.top() / full.height()), Pos2::new(r.right() / full.width(), r.bottom() / full.height()));
                    p.with_clip_rect(*shown).add(egui::epaint::RectShape::filled(*r, *radius, Color32::WHITE).with_texture(t.id(), uv));
                }
            }
        }
        self.extra.join = self.popup.as_ref().and_then(|p| Some((p.attach?, p.join?.0, p.join?.1)));
        self.extra.opened = self.popup.as_ref().map(|p| (p.panel.unwrap_or(0), p.anchor_x));
        // RIVET_SHELL_DROP=image/png: files of that type dragged over the dock, on its third slot.
        if let Ok(mime) = std::env::var("RIVET_SHELL_DROP") {
            let bottom = full.bottom() - crate::panels::room(&self.s.panels, "", Edge::Bottom);
            let (dsize, _) = ui::dock_size(&self.s, &ui::dock_items(&self.s, &self.apps, &self.status.running));
            let dock = Rect::from_min_size(Pos2::new(full.center().x - dsize.x / 2.0, bottom - dsize.y), dsize);
            let (_, slots, _) = ui::dock_layout(&self.s, &self.apps, &self.status.running, dock);
            let pos = slots.get(2).map(|(_, r)| r.center()).unwrap_or_default();
            self.extra.drop = Some(ui::DockDrop { pos, mimes: Some(vec![mime]) });
        }
        let mut acts: Vec<Act> = Vec::new();
        let s = self.s.clone();
        let mut m = Model { s: &s, status: &self.status, extra: &self.extra, apps: &self.apps, compositor: if std::env::var("RIVET_SHELL_POPUP").as_deref() == Ok("softcore") { Compositor::Softcore } else { Compositor::Niri }, output: "", acts: &mut acts };
        let mut at = |r: Rect, f: &mut dyn FnMut(&mut egui::Ui, &mut Model, &mut Kit)| {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
            f(&mut child, &mut m, &mut self.kit);
        };
        // As the shell does: not under the HUD.
        if !self.popup.as_ref().is_some_and(|p| matches!(p.kind, PopupKind::Hud { .. })) {
            at(full, &mut |ui, m, k| crate::board::desktop(ui, m, k));
        }
        // Each panel against its edge, after the ones before it on that edge.
        let rolled_out = std::env::var("RIVET_SHELL_SUB").as_deref() == Ok("open");
        // RIVET_SHELL_SUB_SLIDE=0.4: a sub panel that's rolled out, caught part of the way (0 out,
        // 1 rolled up), as it's drawn while it slides.
        let sub_slide = std::env::var("RIVET_SHELL_SUB_SLIDE").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0).clamp(0.0, 1.0);
        for (idx, p) in s.panels.iter().enumerate() {
            // A sub panel shows when it's left open, or asked for; rolled up, only its handle.
            let rolled = p.sub.is_some() && !p.kept() && !rolled_out;
            let h = p.height();
            // (A sub panel's surface begins where its host's bar ends, for a drawer.)
            let reach = if p.sub.is_some() { crate::panels::sub_start(&s.panels, idx, "") + h } else { crate::panels::reach(&s.panels, idx, "") };
            // Side panels run between the top and bottom ones.
            let (t, bt) = (full.top() + crate::panels::room(&s.panels, "", Edge::Top), full.bottom() - crate::panels::room(&s.panels, "", Edge::Bottom));
            let r = match p.edge {
                Edge::Top => Rect::from_min_size(Pos2::new(full.left(), full.top() + reach - h), Vec2::new(full.width(), h)),
                Edge::Bottom => Rect::from_min_size(Pos2::new(full.left(), full.bottom() - reach), Vec2::new(full.width(), h)),
                Edge::Left => Rect::from_min_max(Pos2::new(full.left() + reach - h, t), Pos2::new(full.left() + reach, bt)),
                Edge::Right => Rect::from_min_max(Pos2::new(full.right() - reach, t), Pos2::new(full.right() - reach + h, bt)),
            };
            if rolled || (p.sub.is_some() && sub_slide >= 1.0) {
                at(r, &mut |ui, m, k| ui::sub_handle(ui, m.s, k, idx, ""));
            } else if p.sub.is_some() && sub_slide > 0.0 {
                // Slid toward its host, and cut off where its host's bar ends (as the shell does).
                let mut clip = r;
                match p.edge {
                    Edge::Top => clip.min.y += p.lead,
                    Edge::Bottom => clip.max.y -= p.lead,
                    Edge::Left => clip.min.x += p.lead,
                    Edge::Right => clip.max.x -= p.lead,
                }
                at(r, &mut |ui, m, k| {
                    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r.translate(p.slide(sub_slide))));
                    c.set_clip_rect(clip);
                    crate::bar::panel(&mut c, m, k, idx);
                });
            } else {
                at(r, &mut |ui, m, k| crate::bar::panel(ui, m, k, idx));
            }
        }
        let top_room = crate::panels::room(&s.panels, "", Edge::Top);
        let bottom = full.bottom() - crate::panels::room(&s.panels, "", Edge::Bottom);
        let items = ui::dock_items(&s, &self.apps, &self.status.running);
        let (dsize, _) = ui::dock_size(&s, &items);
        let dock = Rect::from_min_size(Pos2::new(full.center().x - dsize.x / 2.0, bottom - dsize.y), dsize);
        // A docked keyboard takes the bottom edge, where the compositor would lift the dock clear.
        if s.dock && !self.osk.as_ref().is_some_and(|_| !s.osk_float) {
            at(dock, &mut |ui, m, k| ui::dock(ui, m, k));
        }
        if self.extra.osd.is_some() {
            let (w, h) = crate::cc::osd_size(&s);
            // About where the compositor puts it: clear of a top panel, the middle, or above the dock.
            let y = match s.osd_place {
                crate::config::OsdPlace::Top => full.top() + 60.0 + h / 2.0,
                crate::config::OsdPlace::Middle => full.center().y,
                crate::config::OsdPlace::Bottom => dock.top() - 12.0 - h / 2.0,
            };
            let r = Rect::from_center_size(Pos2::new(full.center().x, y), Vec2::new(w, h));
            at(r, &mut |ui, m, k| crate::cc::osd(ui, m, k));
        }
        if let Some(osk) = self.osk.as_mut() {
            let (w, h) = crate::osk::size(&s);
            let r = match w {
                Some(w) => Rect::from_min_size(Pos2::new(full.center().x - w as f32 / 2.0, bottom - h as f32 - 40.0), Vec2::new(w as f32, h as f32)),
                None => Rect::from_min_max(Pos2::new(full.left(), full.bottom() - h as f32), full.max),
            };
            at(r, &mut |ui, m, _| {
                crate::osk::ui(ui, osk, m.s);
            });
        }
        if !self.extra.cards.is_empty() {
            let h = crate::cc::cards_height(&self.extra.cards);
            use crate::config::NotePlace;
            let w = crate::cc::cards_width(&s);
            let (at_top, at_left) = match s.note_place {
                NotePlace::ByPanel => (s.panels.first().is_none_or(|p| p.edge == Edge::Top), false),
                NotePlace::TopLeft => (true, true),
                NotePlace::TopRight => (true, false),
                NotePlace::BottomLeft => (false, true),
                NotePlace::BottomRight => (false, false),
            };
            let top = if at_top { full.top() + top_room + 2.0 } else { bottom - 2.0 - h };
            let left = if at_left { full.left() + 4.0 } else { full.right() - 4.0 - w };
            let r = Rect::from_min_size(Pos2::new(left, top), Vec2::new(w, h));
            at(r, &mut |ui, m, k| crate::cc::cards(ui, m, k));
        }
        if let Some(pop) = self.popup.as_mut() {
            // From a side panel: beside it, a third of the way down.
            if let Some(p) = s.panels.first().filter(|p| p.vertical())
                && !matches!(pop.kind, PopupKind::Launcher { .. } | PopupKind::DockMenu { .. })
            {
                pop.from = Some((p.edge, crate::panels::reach(&s.panels, 0, "") + 4.0));
                pop.anchor_x = full.height() / 3.0;
            }
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(full));
            ui::popup(&mut child, pop, &mut m, &mut self.kit);
        }
        // The app menu item opened what was asked (RIVET_SHELL_POPUP=appmenu…): it shows from the
        // next frame, its button lit.
        // Fit panels measured: drawn at that length from the next frame, as in the shell.
        for a in &acts {
            if let Act::PanelFit(i, len, share) = *a
                && let Some(p) = self.s.panels.get_mut(i)
            {
                p.fitted = Some((len, share));
            }
        }
        if self.extra.appmenu_want.is_some()
            && let Some(Act::Open(p)) = acts.iter().find(|a| matches!(a, Act::Open(Popup { kind: PopupKind::AppMenu { .. }, .. })))
        {
            let mut p = p.clone();
            if let PopupKind::AppMenu { menu, sel, .. } = &mut p.kind {
                (self.extra.appmenu_open, *sel) = (Some(*menu), None);
            }
            p.focus = false;
            self.popup = Some(p);
            self.extra.appmenu_want = None;
        }
        self.glass = ui::take_glass(&ctx);
        self.shot.step(&ctx);
    }
}
