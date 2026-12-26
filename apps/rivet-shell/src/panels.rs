//! Panels: as many as wanted, each on an edge of every screen or of one, with three zones (left,
//! center, right) of items. Items are named by id ("clock", "volume"…), so plugins can add their
//! own later ("plugin:NAME"); an id the shell doesn't know takes no room.
//!
//! In the settings file each panel is one line:
//! `panel.0=edge=top;floating=true;screen=;left=launcher,workspaces;center=clock;right=power`.

use rivet_i18n::t;
use eframe::egui::{Pos2, Rect, Vec2};

use crate::config::{Along, DockHide, Edge};

/// The panel's bar height, and the room around a floating one.
pub const BAR: f32 = 36.0;
pub const MARGIN: f32 = 6.0;
/// The most a panel's offset from its edge, or its room before windows, can be set to.
pub const SPACE_MAX: u32 = 64;
/// How thick a bar can be made, and the room between its items, in points.
pub const SIZE: std::ops::RangeInclusive<u32> = 24..=72;
pub const SPACING: f32 = 2.0;
pub const SPACING_MAX: u32 = 24;

/// The zones, left to right; and top to bottom on a panel down the screen's side.
pub fn zones(down: bool) -> [&'static str; 3] {
    if down { [t!("panels-top"), t!("panels-middle"), t!("panels-bottom")] } else { [t!("panels-left"), t!("panels-center"), t!("panels-right")] }
}
/// The shortest a panel can be made, in percent of its edge.
pub const MIN_LENGTH: u32 = 5;
/// The length of a panel as long as its items need (`length=fit` in the settings file).
pub const FIT: u32 = 0;
/// Hidden, a panel keeps this much of the screen's edge to bring it back.
pub const STRIP: f32 = 3.0;
/// A rolled-up sub panel's strip is thicker: it's found by resting the pointer on it, just
/// past its host, where there's no screen edge to stop the pointer.
pub const SUB_STRIP: f32 = 14.0;

/// The items the shell has: id, name, what it is.
pub const ITEMS: &[(&str, &str, &str)] = &[
    ("launcher", "Apps", "Opens the launcher"),
    ("workspaces", "Workspaces", "niri, Hyprland or Sway's workspaces"),
    ("window-title", "Window Title", "The focused window's title"),
    ("app-menu", "App Menu", "The Rivet menu, then the focused app's menus"),
    ("clock", "Clock", "Click for a calendar"),
    ("media", "Now Playing", "What's playing, with its cover. Click for the player."),
    ("system", "Processor and Memory", "How busy the computer is"),
    ("volume", "Volume", "Click to mute, scroll to change the volume"),
    ("brightness", "Brightness", "Scroll to change the brightness (laptops)"),
    ("network", "Network", "Wi-Fi or wired. Click to pick a network."),
    ("bluetooth", "Bluetooth", "Click to connect or pair devices"),
    ("battery", "Battery", "Click for the charge, time left and power mode"),
    ("ai", "AI Usage", "Claude, Codex and other plans' limits"),
    ("softcore", "Softcore", "This workspace's layout, title bars, gaps and display. Only on Softcore."),
    ("weather", "Weather", "The sky and the temperature. Click for the forecast."),
    ("wallpaper", "Wallpaper", "Click for the wallpaper's pictures."),
    ("user", "User", "Your picture. Click to lock, log out or shut down."),
    ("dock", "Dock", "Pinned and open apps, the same as the dock's"),
    ("tray", "System Tray", "Apps' status icons (chat, sync, games…)"),
    ("notifications", "Notifications", "A bell, with a dot when there are new notifications"),
    ("clipboard", "Clipboard", "What you copied lately. Click to copy something again."),
    ("keyboard", "Keyboard", "Shows or hides the on-screen keyboard."),
    ("input-source", "Input Source", "The input method or keyboard layout in use. Click to switch."),
    ("quick-settings", "Quick Settings", "Sliders, toggles and the notification history"),
    ("power", "Power Menu", "Lock, suspend, log out, restart, shut down"),
    ("spacer", "Spacer", "Blank space between items. Add as many as you like, each with its own width."),
];

/// A spacer's size in points: its id is `spacer:24` (as many on a panel as wanted).
pub const SPACER: std::ops::RangeInclusive<u32> = 2..=600;
pub fn spacer(id: &str) -> Option<u32> {
    let rest = id.strip_prefix("spacer")?;
    match rest.strip_prefix(':') {
        Some(n) => n.parse::<u32>().ok().map(|n| n.clamp(*SPACER.start(), *SPACER.end())),
        None => rest.is_empty().then_some(16),
    }
}

/// An item's name for people.
pub fn label(id: &str) -> String {
    if spacer(id).is_some() {
        return t!("panels-spacer").into();
    }
    if let Some(name) = id.strip_prefix("sub:") {
        return name.to_string();
    }
    match ITEMS.iter().find(|i| i.0 == id) {
        Some(i) => crate::word(&format!("item-{}", i.0), i.1).to_string(),
        None => match id.strip_prefix("plugin:") {
            // Its own name when it's installed.
            Some(p) => match crate::plugins::found_cached().into_iter().find(|m| m.id == p) {
                Some(m) => m.name,
                None => t!("panels-plugin-id", id = p),
            },
            None => t!("panels-unknown-id", id = id),
        },
    }
}

/// A colour for a group of items: left to the shell, one of the theme's (kept as its role, so
/// it follows the wallpaper), or its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Paint {
    /// A background: a soft lift off the panel; text: whatever reads on the background.
    #[default]
    Auto,
    Role(crate::style::Role),
    Custom([u8; 3]),
}

impl Paint {
    pub fn text(self) -> String {
        match self {
            Paint::Auto => "auto".into(),
            Paint::Role(r) => r.name().into(),
            Paint::Custom([r, g, b]) => format!("{r:02x}{g:02x}{b:02x}"),
        }
    }
    pub fn parse(v: &str) -> Paint {
        match v.trim() {
            h if h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit()) => u32::from_str_radix(h, 16).map(|n| Paint::Custom([(n >> 16) as u8, (n >> 8) as u8, n as u8])).unwrap_or(Paint::Auto),
            v => crate::style::Role::from(v).map_or(Paint::Auto, Paint::Role),
        }
    }
}

/// Items drawn together on a panel, in their own colours: the ones of a group that sit side
/// by side in a zone share a background. A group can show only its first few items, the rest
/// folded behind an arrow.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    /// The ids of its items (each item is in one group at most).
    pub items: Vec<String>,
    /// The background (None: none, only the text's colour changes).
    pub bg: Option<Paint>,
    /// The text and symbols.
    pub fg: Paint,
    /// How many items show before the rest fold away (0: all of them).
    pub show: u32,
    /// The background fades along the panel to a darker shade of its colour.
    pub gradient: bool,
    /// How tall its background is (how wide, on a side panel), in points. None: it follows the
    /// panel, as tall as the panel's items.
    pub height: Option<u32>,
    /// How big its items are drawn, and its background with them.
    pub size: GroupSize,
    /// How solid its background is: 0.1 to 1.
    pub opacity: f32,
    /// The least its background (its room, without one) is along the panel, in points, its
    /// items in the middle (0: as long as its items).
    pub min: u32,
    /// Where its items sit in the room a Min width leaves.
    pub align: GroupAlign,
}

impl Default for Group {
    fn default() -> Self {
        Group { items: Vec::new(), bg: None, fg: Paint::Auto, show: 0, gradient: false, height: None, size: GroupSize::Normal, opacity: 1.0, min: 0, align: GroupAlign::Center }
    }
}

/// Where a group's items sit when its Min width makes it longer than they are: at its start
/// (left, or top on a side panel), in its middle, or at its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GroupAlign {
    Start,
    #[default]
    Center,
    End,
}

impl GroupAlign {
    pub const ALL: [GroupAlign; 3] = [GroupAlign::Start, GroupAlign::Center, GroupAlign::End];
    pub fn name(self) -> &'static str {
        match self {
            GroupAlign::Start => "start",
            GroupAlign::Center => "center",
            GroupAlign::End => "end",
        }
    }
    pub fn label(self, side: bool) -> &'static str {
        match (self, side) {
            (GroupAlign::Start, false) => t!("panels-start"),
            (GroupAlign::Center, false) => t!("panels-center"),
            (GroupAlign::End, false) => t!("panels-end"),
            (GroupAlign::Start, true) => t!("panels-top"),
            (GroupAlign::Center, true) => t!("panels-middle"),
            (GroupAlign::End, true) => t!("panels-bottom"),
        }
    }
    pub fn from(v: &str) -> GroupAlign {
        match v.trim() {
            "start" => GroupAlign::Start,
            "end" => GroupAlign::End,
            _ => GroupAlign::Center,
        }
    }
    /// How the room past its items is split between its start and its end, in whole points:
    /// in the middle, the odd one at the end.
    pub fn split(self, more: f32) -> (f32, f32) {
        match self {
            GroupAlign::Start => (0.0, more),
            GroupAlign::Center => ((more / 2.0).floor(), more - (more / 2.0).floor()),
            GroupAlign::End => (more, 0.0),
        }
    }
}

/// A group's size: its items, and its pill, smaller or larger than the panel's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GroupSize {
    Compact,
    #[default]
    Normal,
    Large,
}

impl GroupSize {
    pub const ALL: [GroupSize; 3] = [GroupSize::Compact, GroupSize::Normal, GroupSize::Large];
    pub fn name(self) -> &'static str {
        match self {
            GroupSize::Compact => "compact",
            GroupSize::Normal => "normal",
            GroupSize::Large => "large",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            GroupSize::Compact => t!("panels-compact"),
            GroupSize::Normal => t!("panels-normal"),
            GroupSize::Large => t!("panels-large"),
        }
    }
    pub fn from(v: &str) -> GroupSize {
        match v.trim() {
            "compact" => GroupSize::Compact,
            "large" => GroupSize::Large,
            _ => GroupSize::Normal,
        }
    }
    /// How much its items' symbols and text are scaled.
    pub fn scale(self) -> f32 {
        match self {
            GroupSize::Compact => 0.78,
            GroupSize::Normal => 1.0,
            GroupSize::Large => 1.18,
        }
    }
}

/// The room around a group's pill's items, along the panel; and between islands.
pub const ISLAND_IN: f32 = 6.0;
pub const ISLAND_GAP: f32 = 8.0;

/// The least a group's own height can be.
pub const GROUP_MIN: u32 = 12;
/// What a group's background's opacity and its least length can be set to.
pub const GROUP_OPACITY: std::ops::RangeInclusive<f32> = 0.1..=1.0;
pub const GROUP_MIN_LEN: std::ops::RangeInclusive<u32> = 0..=800;

/// The shade a group's gradient fades to: the colour, darker.
pub fn darker(c: [u8; 3]) -> [u8; 3] {
    c.map(|x| (x as f32 * 0.58).round() as u8)
}

impl Group {
    /// `a+b+c/bg:primary/fg:auto/show:2/fade:true`
    pub fn text(&self) -> String {
        let mut t = self.items.join("+");
        t.push_str(&format!("/bg:{}", self.bg.map(Paint::text).unwrap_or_else(|| "none".into())));
        if self.fg != Paint::Auto {
            t.push_str(&format!("/fg:{}", self.fg.text()));
        }
        if self.show > 0 {
            t.push_str(&format!("/show:{}", self.show));
        }
        if self.gradient {
            t.push_str("/fade:true");
        }
        if let Some(h) = self.height {
            t.push_str(&format!("/h:{h}"));
        }
        if self.size != GroupSize::Normal {
            t.push_str(&format!("/size:{}", self.size.name()));
        }
        if self.opacity < 1.0 {
            t.push_str(&format!("/opacity:{}", self.opacity));
        }
        if self.min > 0 {
            t.push_str(&format!("/min:{}", self.min));
        }
        if self.align != GroupAlign::Center {
            t.push_str(&format!("/align:{}", self.align.name()));
        }
        t
    }
    pub fn parse(v: &str) -> Group {
        let mut parts = v.split('/');
        let mut g = Group { items: parts.next().unwrap_or("").split('+').map(str::trim).filter(|x| !x.is_empty()).map(String::from).collect(), bg: Some(Paint::Auto), ..Group::default() };
        for part in parts {
            let Some((k, x)) = part.split_once(':') else { continue };
            match k.trim() {
                "bg" => g.bg = (x.trim() != "none").then(|| Paint::parse(x)),
                "fg" => g.fg = Paint::parse(x),
                "show" => g.show = x.trim().parse().unwrap_or(0).min(12),
                "fade" => g.gradient = x.trim() == "true",
                "h" => g.height = x.trim().parse::<u32>().ok().map(|h| h.clamp(GROUP_MIN, *SIZE.end())),
                "size" => g.size = GroupSize::from(x),
                "opacity" => g.opacity = x.trim().parse::<f32>().ok().filter(|o| o.is_finite()).map_or(1.0, |o| o.clamp(*GROUP_OPACITY.start(), *GROUP_OPACITY.end())),
                "min" => g.min = x.trim().parse::<u32>().unwrap_or(0).min(*GROUP_MIN_LEN.end()),
                "align" => g.align = GroupAlign::from(x),
                _ => {}
            }
        }
        g
    }
}

/// What makes a panel a sub panel: one kept rolled up under another panel (its host) until it's
/// asked for, for things wanted close by but not always in view. It's asked for by its item on
/// a panel (`sub:NAME`), by `rivet-shell msg subpanel NAME` (a key binding), or by resting the
/// pointer along the host's inner edge. It takes its edge and screen from its host.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub {
    /// What it's called: "Shortcuts".
    pub name: String,
    /// The panel it's attached to, by its place in the list (None: to none, so it isn't shown).
    pub host: Option<usize>,
    /// Left open until it's closed (true), or rolling back up by itself (false).
    pub stay: bool,
    /// Open now, for one that stays.
    pub open: bool,
    /// Resting the pointer along its edge of the host opens it.
    pub reveal: bool,
    /// How long one that rolls up stays after the pointer leaves it, in seconds.
    pub secs: f32,
    /// As long as its host's bar and in line with it, whatever its own length says.
    pub fit: bool,
    /// Joined to its host like a drawer pulled out of it: no room between the two, square
    /// corners on the host's side, and filled in under the host's rounded corners.
    pub drawer: bool,
    /// The handle shown past the host while it's rolled up (when resting the pointer opens it):
    /// whether it shows, how long and thick it is in points, where along the host it sits, and
    /// its colour (None: the panel's own).
    pub handle: Handle,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Handle {
    pub show: bool,
    pub length: u32,
    pub thick: u32,
    pub along: Along,
    pub color: Option<crate::style::Role>,
    pub shape: HandleShape,
    /// How solid it is: 0.15 to 1.
    pub opacity: f32,
    /// How far from the host's bar it sits, in points (below zero: over the bar's edge).
    pub offset: i32,
}

/// What a handle is drawn as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum HandleShape {
    /// A rounded bar.
    #[default]
    Bar,
    /// A plain line with square ends.
    Line,
    /// An arrow pointing the way the sub panel rolls out.
    Arrow,
    /// A row of dots.
    Dots,
}

impl HandleShape {
    pub fn all() -> [(HandleShape, &'static str); 4] {
        [(HandleShape::Bar, t!("panels-bar")), (HandleShape::Line, t!("panels-line")), (HandleShape::Arrow, t!("panels-arrow")), (HandleShape::Dots, t!("panels-dots"))]
    }
    fn name(self) -> &'static str {
        match self {
            HandleShape::Bar => "bar",
            HandleShape::Line => "line",
            HandleShape::Arrow => "arrow",
            HandleShape::Dots => "dots",
        }
    }
    fn from(v: &str) -> HandleShape {
        match v {
            "line" => HandleShape::Line,
            "arrow" => HandleShape::Arrow,
            "dots" => HandleShape::Dots,
            _ => HandleShape::Bar,
        }
    }
}

pub const HANDLE_OFFSET: std::ops::RangeInclusive<i32> = -8..=40;
pub const HANDLE_OPACITY: std::ops::RangeInclusive<f32> = 0.15..=1.0;

/// How long and thick a handle can be made.
pub const HANDLE_LENGTH: std::ops::RangeInclusive<u32> = 12..=400;
pub const HANDLE_THICK: std::ops::RangeInclusive<u32> = 2..=10;

impl Default for Handle {
    fn default() -> Self {
        Handle { show: true, length: 44, thick: 5, along: Along::Center, color: None, shape: HandleShape::Bar, opacity: 1.0, offset: 7 }
    }
}

impl Handle {
    /// `true,44,5,center,auto,bar,1,7`
    fn text(&self) -> String {
        format!("{},{},{},{},{},{},{},{}", self.show, self.length, self.thick, self.along.name(), self.color.map_or("auto", |r| r.name()), self.shape.name(), self.opacity, self.offset)
    }

    /// How much room it takes: along the panel, and across (an arrow is as tall as it's pointed).
    pub fn size(&self) -> Vec2 {
        let (len, thick) = (self.length as f32, self.thick as f32);
        match self.shape {
            HandleShape::Arrow => Vec2::new(len, (len * 0.28).clamp(4.0, 14.0) + thick * 0.5),
            _ => Vec2::new(len, thick),
        }
    }
    fn parse(v: &str) -> Handle {
        let d = Handle::default();
        let mut it = v.split(',').map(str::trim);
        Handle {
            show: it.next().is_none_or(|x| x != "false"),
            length: it.next().and_then(|x| x.parse().ok()).unwrap_or(d.length).clamp(*HANDLE_LENGTH.start(), *HANDLE_LENGTH.end()),
            thick: it.next().and_then(|x| x.parse().ok()).unwrap_or(d.thick).clamp(*HANDLE_THICK.start(), *HANDLE_THICK.end()),
            along: Along::from(it.next().unwrap_or("center")),
            color: it.next().and_then(crate::style::Role::from).filter(|r| *r != crate::style::Role::Surface),
            shape: HandleShape::from(it.next().unwrap_or("bar")),
            opacity: it.next().and_then(|x| x.parse::<f32>().ok()).unwrap_or(1.0).clamp(*HANDLE_OPACITY.start(), *HANDLE_OPACITY.end()),
            offset: it.next().and_then(|x| x.parse::<i32>().ok()).unwrap_or(d.offset).clamp(*HANDLE_OFFSET.start(), *HANDLE_OFFSET.end()),
        }
    }
}

/// How long a sub panel can be asked to stay, in seconds.
pub const SUB_SECS: std::ops::RangeInclusive<f32> = 1.0..=30.0;

impl Sub {
    pub fn new(name: &str, host: usize) -> Sub {
        Sub { name: name.to_string(), host: Some(host), stay: false, open: false, reveal: true, secs: 4.0, fit: true, drawer: true, handle: Handle::default() }
    }

    /// The panel item that opens it.
    pub fn item(&self) -> String {
        format!("sub:{}", self.name)
    }
}

/// A sub panel's name as it can be kept in the settings file and in an item's id.
pub fn sub_name(v: &str) -> String {
    v.replace([';', ',', '=', '+', '/', ':', '\n'], " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Debug, PartialEq)]
pub struct PanelCfg {
    pub edge: Edge,
    /// A floating bar with rounded corners, or one that spans the edge.
    pub floating: bool,
    /// No bar of its own: each group, and each run of items outside a group, floats as its own
    /// pill (an island) in the panel's look. Always floating.
    pub islands: bool,
    /// The screen it's on (an output name such as DP-1); empty: every screen.
    pub screen: String,
    /// Item ids in the left, center and right zones, each in order left to right (top to
    /// bottom on a side panel).
    pub zones: [Vec<String>; 3],
    /// The center item kept in the panel's middle (`anchor=ID`), the others growing out from it
    /// on either side; empty: the center zone as a whole is in the middle.
    pub anchor: String,
    /// How much of its edge it takes, in percent, and where along the edge a shorter one sits.
    pub length: u32,
    pub along: Along,
    /// Whether it slides away (like the dock).
    pub hide: DockHide,
    /// Its own look, over Appearance's.
    pub look: crate::style::Style,
    /// Items grouped, each group in its own colours.
    pub groups: Vec<Group>,
    /// Groups that sit side by side join into one shape.
    pub fuse: bool,
    /// How far a floating bar sits from the screen's edge, and the room kept between the bar
    /// and windows, in points (None: 6 and 6 floating; none edge to edge).
    pub offset: Option<u32>,
    pub gap: Option<u32>,
    /// Its own font, a family's name (empty: Appearance's).
    pub font: String,
    /// The bar's thickness (its height, or a side panel's width) and the room between its
    /// items, in points (None: 36 and 2).
    pub size: Option<u32>,
    pub spacing: Option<u32>,
    /// Set on a sub panel (see `Sub`).
    pub sub: Option<Sub>,
    /// A drawer's reach up under its host's rounded corners, in points: the host's radius.
    /// Worked out from the look when the settings are read (`Settings::tidy_panels`), not kept.
    pub lead: f32,
    /// A Fit panel's length as its items need it, measured when it's drawn: in points, and in
    /// percent of the edge it was drawn on (for sharing a row). Not kept.
    pub fitted: Option<(f32, f32)>,
}

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

impl Default for PanelCfg {
    /// The panel the shell starts with.
    fn default() -> Self {
        PanelCfg {
            edge: Edge::Top,
            floating: true,
            islands: false,
            screen: String::new(),
            zones: [list(&["launcher", "workspaces", "window-title"]), list(&["clock"]), list(&["media", "tray", "volume", "brightness", "network", "bluetooth", "battery", "notifications", "quick-settings", "power"])],
            anchor: String::new(),
            length: 100,
            along: Along::Center,
            hide: DockHide::Never,
            look: Default::default(),
            groups: Vec::new(),
            fuse: false,
            offset: None,
            gap: None,
            font: String::new(),
            size: None,
            spacing: None,
            sub: None,
            lead: 0.0,
            fitted: None,
        }
    }
}

impl PanelCfg {
    /// A new panel's start: the clock in the middle.
    pub fn new_bottom() -> PanelCfg {
        PanelCfg { edge: Edge::Bottom, zones: [Vec::new(), list(&["clock"]), Vec::new()], ..PanelCfg::bare() }
    }

    /// Whether it shows on this screen ("" when the screen's name isn't known: shown).
    pub fn on(&self, output: &str) -> bool {
        // A sub panel attached to nothing has nowhere to be.
        self.sub.as_ref().is_none_or(|s| s.host.is_some()) && (self.screen.is_empty() || output.is_empty() || self.screen == output)
    }

    /// A sub panel that's been left open: it keeps its room, as its host does.
    pub fn kept(&self) -> bool {
        self.sub.as_ref().is_some_and(|s| s.stay && s.open)
    }

    /// A panel with nothing on it.
    pub fn bare() -> PanelCfg {
        PanelCfg { zones: Default::default(), ..PanelCfg::default() }
    }

    /// The surface's thickness: its height, or a side panel's width.
    pub fn height(&self) -> f32 {
        self.off() + self.bar() + self.gap()
    }

    /// A sub panel joined to its host like a drawer.
    pub fn drawer(&self) -> bool {
        self.sub.as_ref().is_some_and(|s| s.drawer)
    }

    /// The bar's own thickness.
    pub fn bar(&self) -> f32 {
        self.size.map(|s| s.clamp(*SIZE.start(), *SIZE.end()) as f32).unwrap_or(BAR)
    }

    /// The room between its items.
    pub fn spacing(&self) -> f32 {
        self.spacing.map(|s| s.min(SPACING_MAX) as f32).unwrap_or(SPACING)
    }

    /// How far the bar sits from the screen's edge (an edge to edge one sits on it).
    pub fn off(&self) -> f32 {
        // A drawer starts under its host's corners.
        if self.drawer() {
            return self.lead;
        }
        if self.floating { self.offset.map(|o| o.min(SPACE_MAX) as f32).unwrap_or(MARGIN) } else { 0.0 }
    }

    /// The room between the bar and windows.
    pub fn gap(&self) -> f32 {
        self.gap.map(|g| g.min(SPACE_MAX) as f32).unwrap_or(if self.floating { MARGIN } else { 0.0 })
    }

    /// The room it keeps from windows (none when it hides; a sub panel's is kept by its host).
    pub fn reserved(&self) -> f32 {
        if self.sub.is_none() && self.hide == DockHide::Never { self.height() } else { 0.0 }
    }

    pub fn vertical(&self) -> bool {
        self.edge.vertical()
    }

    /// Sized to its items (see `FIT`).
    pub fn fits(&self) -> bool {
        self.length == FIT
    }

    /// A Fit panel's length in points: as measured, or, before it's drawn, about what its items take.
    pub fn fit_points(&self) -> f32 {
        self.fitted.map_or_else(|| self.zones.iter().map(Vec::len).sum::<usize>() as f32 * (self.bar() - 8.0 + self.spacing()) + 12.0, |f| f.0)
    }

    /// How much of its edge it takes, in percent.
    pub fn share(&self) -> f32 {
        if !self.fits() {
            return self.length.clamp(MIN_LENGTH, 100) as f32;
        }
        // Unmeasured: its guess over a common screen.
        let guess = || self.fit_points() * 100.0 / if self.vertical() { 1080.0 } else { 1920.0 };
        self.fitted.map_or_else(guess, |f| f.1).clamp(1.0, 100.0)
    }

    /// The part of its edge it takes, in percent (0 to 100): its length, where it's placed.
    pub fn span(&self) -> (f32, f32) {
        let len = self.share();
        match self.along {
            Along::Start => (0.0, len),
            Along::Center => (50.0 - len / 2.0, 50.0 + len / 2.0),
            Along::End => (100.0 - len, 100.0),
        }
    }

    /// Whether two panels would cover part of the same stretch of their edge.
    pub fn overlaps(&self, other: &PanelCfg) -> bool {
        let (a, b) = (self.span(), other.span());
        a.0 < b.1 && b.0 < a.1
    }

    /// The bar within its surface (which spans the edge): against the edge, a floating one
    /// with room around it, as long as its length asks and placed along the edge.
    pub fn bar_rect(&self, full: Rect) -> Rect {
        // In from the edge by its offset (and as much at its ends), the gap on its other side.
        let (o, g) = (self.off(), self.gap());
        let inner = match self.edge {
            Edge::Top => Rect::from_min_max(full.min + Vec2::new(o, o), full.max - Vec2::new(o, g)),
            Edge::Bottom => Rect::from_min_max(full.min + Vec2::new(o, g), full.max - Vec2::new(o, o)),
            Edge::Left => Rect::from_min_max(full.min + Vec2::new(o, o), full.max - Vec2::new(g, o)),
            Edge::Right => Rect::from_min_max(full.min + Vec2::new(g, o), full.max - Vec2::new(o, o)),
        };
        let whole = if self.vertical() { inner.height() } else { inner.width() };
        let len = if self.fits() { self.fit_points().min(whole) } else { whole * self.share() / 100.0 }.round();
        let off = match self.along {
            Along::Start => 0.0,
            Along::Center => ((whole - len) / 2.0).round(),
            Along::End => whole - len,
        };
        if self.vertical() {
            Rect::from_min_size(Pos2::new(inner.left(), inner.top() + off), Vec2::new(inner.width(), len))
        } else {
            Rect::from_min_size(Pos2::new(inner.left() + off, inner.top()), Vec2::new(len, inner.height()))
        }
    }

    /// The part of its surface that takes the pointer: the bar out to the screen's edge, or,
    /// hidden, a thin strip along the edge (None: all of it).
    #[cfg(test)]
    pub fn pointer_rect(&self, full: Rect, hidden: bool) -> Option<Rect> {
        self.pointer_rect_for(full, self.bar_rect(full), self.length, hidden, 0.0, SUB_STRIP)
    }

    /// The same for a bar placed by `bar_rect` below (a sub panel's follows its host's).
    /// `skip`: how far into its surface a sub panel's strip begins (clear of its host's surface).
    /// `sub_strip`: how thick that strip is (enough to take in its handle).
    fn pointer_rect_for(&self, full: Rect, bar: Rect, length: u32, hidden: bool, skip: f32, sub_strip: f32) -> Option<Rect> {
        if !hidden && length >= 100 {
            return None;
        }
        // A rolled-up sub panel that only opens when asked takes no pointer at all.
        if hidden && self.sub.as_ref().is_some_and(|s| s.stay || !s.reveal) {
            return Some(Rect::from_min_size(full.min, Vec2::ZERO));
        }
        let mut r = if self.vertical() { Rect::from_x_y_ranges(full.x_range(), bar.y_range()) } else { Rect::from_x_y_ranges(bar.x_range(), full.y_range()) };
        if hidden {
            let (lead, strip) = (skip, if self.sub.is_some() { sub_strip } else { STRIP });
            match self.edge {
                Edge::Top => (r.min.y, r.max.y) = (r.min.y + lead, r.min.y + lead + strip),
                Edge::Bottom => (r.min.y, r.max.y) = (r.max.y - lead - strip, r.max.y - lead),
                Edge::Left => (r.min.x, r.max.x) = (r.min.x + lead, r.min.x + lead + strip),
                Edge::Right => (r.min.x, r.max.x) = (r.max.x - lead - strip, r.max.x - lead),
            }
        }
        Some(r)
    }

    /// How far it's moved as it slides away (`slide` 0 shown, 1 out of sight).
    pub fn slide(&self, slide: f32) -> Vec2 {
        let d = slide * self.height();
        match self.edge {
            Edge::Top => Vec2::new(0.0, -d),
            Edge::Bottom => Vec2::new(0.0, d),
            Edge::Left => Vec2::new(-d, 0.0),
            Edge::Right => Vec2::new(d, 0.0),
        }
    }

    pub fn has(&self, id: &str) -> bool {
        self.zones.iter().any(|z| z.iter().any(|i| i == id))
    }

    /// The group an item is in.
    pub fn group_of(&self, id: &str) -> Option<usize> {
        self.groups.iter().position(|g| g.items.iter().any(|i| i == id))
    }

    /// Put an item in a group (None: in none), beside the group's other items in its zone.
    pub fn set_group(&mut self, id: &str, group: Option<usize>) {
        for g in &mut self.groups {
            g.items.retain(|i| i != id);
        }
        if let Some(g) = group.and_then(|g| self.groups.get_mut(g)) {
            g.items.push(id.to_string());
            let members = g.items.clone();
            if let Some(zone) = self.zones.iter_mut().find(|z| z.iter().any(|i| i == id))
                && let Some(from) = zone.iter().position(|i| i == id)
            {
                // Beside the group's others in this zone: after the last of them, unless it
                // already touches one.
                let member = |k: usize| zone.get(k).is_some_and(|i| i != id && members.contains(i));
                let touches = member(from + 1) || (from > 0 && member(from - 1));
                let last = (0..zone.len()).rev().find(|k| member(*k));
                if let Some(last) = last
                    && !touches
                {
                    let it = zone.remove(from);
                    zone.insert(if from < last { last } else { last + 1 }, it);
                }
            }
        }
        self.tidy_groups();
    }

    /// Drop items no longer on the panel from their groups, groups left with none, and the
    /// anchor once it's out of the center zone.
    pub fn tidy_groups(&mut self) {
        if !self.zones[1].contains(&self.anchor) {
            self.anchor.clear();
        }
        let zones = &self.zones;
        for g in &mut self.groups {
            g.items.retain(|i| zones.iter().any(|z| z.contains(i)));
        }
        self.groups.retain(|g| !g.items.is_empty());
    }

    pub fn text(&self) -> String {
        let mut t = format!(
            "edge={};floating={};screen={};left={};center={};right={}",
            self.edge.name(),
            self.floating,
            self.screen.replace([';', '\n'], ""),
            self.zones[0].join(","),
            self.zones[1].join(","),
            self.zones[2].join(",")
        );
        if !self.anchor.is_empty() && self.zones[1].contains(&self.anchor) {
            t.push_str(&format!(";anchor={}", self.anchor));
        }
        if self.fits() {
            t.push_str(&format!(";length=fit;along={}", self.along.name()));
        } else if self.length < 100 {
            t.push_str(&format!(";length={};along={}", self.length.max(MIN_LENGTH), self.along.name()));
        }
        if self.hide != DockHide::Never {
            t.push_str(&format!(";hide={}", self.hide.name()));
        }
        if !self.look.is_empty() {
            t.push_str(&format!(";look={}", self.look.text(':', ',')));
        }
        for g in self.groups.iter().filter(|g| !g.items.is_empty()) {
            t.push_str(&format!(";group={}", g.text().replace([';', '\n'], "")));
        }
        if self.fuse {
            t.push_str(";fuse=true");
        }
        if self.islands {
            t.push_str(";islands=true");
        }
        if let Some(o) = self.offset {
            t.push_str(&format!(";offset={o}"));
        }
        if let Some(g) = self.gap {
            t.push_str(&format!(";gap={g}"));
        }
        if let Some(s) = self.size {
            t.push_str(&format!(";size={s}"));
        }
        if let Some(s) = self.spacing {
            t.push_str(&format!(";spacing={s}"));
        }
        if !self.font.is_empty() {
            t.push_str(&format!(";font={}", crate::config::font_name(&self.font)));
        }
        if let Some(s) = &self.sub {
            let host = s.host.map(|h| h.to_string()).unwrap_or_else(|| "none".into());
            t.push_str(&format!(";sub={};host={host};stay={};open={};reveal={};linger={};fit={};drawer={}", sub_name(&s.name), s.stay, s.open, s.reveal, s.secs, s.fit, s.drawer));
            if s.handle != Handle::default() {
                t.push_str(&format!(";handle={}", s.handle.text()));
            }
        }
        t
    }

    pub fn parse(v: &str) -> PanelCfg {
        let mut p = PanelCfg::bare();
        let mut sub = Sub { name: String::new(), host: None, stay: false, open: false, reveal: true, secs: 4.0, fit: true, drawer: true, handle: Handle::default() };
        let items = |s: &str| s.split(',').map(str::trim).filter(|x| !x.is_empty()).map(String::from).collect::<Vec<_>>();
        for part in v.split(';') {
            let Some((k, val)) = part.split_once('=') else { continue };
            let val = val.trim();
            match k.trim() {
                "edge" => p.edge = Edge::from(val),
                "length" => p.length = parse_length(val),
                "along" => p.along = Along::from(val),
                "hide" => p.hide = DockHide::from(val),
                "floating" => p.floating = val != "false",
                "screen" => p.screen = val.to_string(),
                "left" => p.zones[0] = items(val),
                "center" => p.zones[1] = items(val),
                "right" => p.zones[2] = items(val),
                "anchor" => p.anchor = val.to_string(),
                "look" => p.look = crate::style::Style::parse(val, ':', ','),
                "group" => p.groups.push(Group::parse(val)),
                "fuse" => p.fuse = val == "true",
                "islands" => p.islands = val == "true",
                "offset" => p.offset = val.parse::<u32>().ok().map(|o| o.min(SPACE_MAX)),
                "gap" => p.gap = val.parse::<u32>().ok().map(|g| g.min(SPACE_MAX)),
                "font" => p.font = crate::config::font_name(val),
                "size" => p.size = val.parse::<u32>().ok().map(|s| s.clamp(*SIZE.start(), *SIZE.end())),
                "spacing" => p.spacing = val.parse::<u32>().ok().map(|s| s.min(SPACING_MAX)),
                "sub" => sub.name = sub_name(val),
                "host" => sub.host = val.parse().ok(),
                "stay" => sub.stay = val == "true",
                "open" => sub.open = val == "true",
                "reveal" => sub.reveal = val != "false",
                "fit" => sub.fit = val != "false",
                "drawer" => sub.drawer = val != "false",
                "handle" => sub.handle = Handle::parse(val),
                "linger" => sub.secs = val.parse::<f32>().unwrap_or(4.0).clamp(*SUB_SECS.start(), *SUB_SECS.end()),
                _ => {}
            }
        }
        if !sub.name.is_empty() {
            p.sub = Some(sub);
        }
        // Islands float; a sub panel is a drawer or a bar, never islands.
        p.islands &= p.sub.is_none();
        p.floating |= p.islands;
        p
    }

    /// How thick a group's pill is, across the panel (its own height when it has one). Outside
    /// a group, items' pills follow the panel: the bar's thickness as islands, and the items'
    /// own on a bar.
    pub fn pill(&self, group: Option<&Group>) -> f32 {
        let bar = self.bar();
        let size = group.map_or(GroupSize::Normal, |g| g.size);
        let pill = match (size, self.islands) {
            (GroupSize::Compact, _) => (bar * 0.7).round(),
            (GroupSize::Normal, true) => bar,
            (GroupSize::Normal, false) => (bar - 8.0).max(12.0),
            // Out into the room around a floating bar, as far as it goes.
            (GroupSize::Large, true) => (bar * 1.2).round().min(bar + 2.0 * self.off().min(self.gap())),
            (GroupSize::Large, false) => bar,
        };
        match group.and_then(|g| g.height) {
            Some(h) => (h as f32).min(if self.islands { pill.max(bar) } else { bar }),
            None => pill,
        }
    }
}

/// Islands' rects as what takes the pointer: each across its whole surface.
pub fn island_input(full: Rect, islands: &[Rect], vertical: bool) -> Vec<Rect> {
    islands.iter().map(|r| if vertical { Rect::from_x_y_ranges(full.x_range(), r.y_range()) } else { Rect::from_x_y_ranges(r.x_range(), full.y_range()) }).collect()
}

/// A length as the settings file has it: a percent, or `fit`.
pub fn parse_length(v: &str) -> u32 {
    if v.trim() == "fit" { FIT } else { v.trim().parse().unwrap_or(100).clamp(MIN_LENGTH, 100) }
}

/// Carry Fit panels' measured lengths over to the panels read again from the file, so they
/// keep their place until they're drawn and measured again.
pub fn keep_fitted(old: &[PanelCfg], new: &mut [PanelCfg]) {
    for (o, n) in old.iter().zip(new.iter_mut()) {
        if n.fits() && n.fitted.is_none() && o.fits() {
            n.fitted = o.fitted;
        }
    }
}

/// The panel a sub panel is attached to (never a sub panel itself).
fn host_of(panels: &[PanelCfg], idx: usize) -> Option<usize> {
    panels.get(idx)?.sub.as_ref()?.host.filter(|h| panels.get(*h).is_some_and(|p| p.sub.is_none()))
}

/// Where a host's sub panels sit, as (panel, how far from the screen's edge its bar begins, how
/// far its room ends): the ones left open one after another from the host, then each of the
/// rest in the same place after those (they roll out one at a time). `end` is where the host
/// ends. A drawer right under the host starts at the host's bar, with no room between them.
fn stack(panels: &[PanelCfg], host: usize, end: f32) -> Vec<(usize, f32, f32)> {
    let Some(h) = panels.get(host) else { return Vec::new() };
    let subs = || panels.iter().enumerate().filter(move |(i, _)| host_of(panels, *i) == Some(host));
    let place = |p: &PanelCfg, at: f32| {
        let bar = if p.drawer() { if at == end { end - h.gap() } else { at } } else { at + p.off() };
        (bar, bar + p.bar() + p.gap())
    };
    let mut out = Vec::new();
    let mut at = end;
    for (i, p) in subs().filter(|(_, p)| p.kept()) {
        let (bar, to) = place(p, at);
        out.push((i, bar, to));
        at = to.max(at);
    }
    for (i, p) in subs().filter(|(_, p)| !p.kept()) {
        let (bar, to) = place(p, at);
        out.push((i, bar, to));
    }
    out
}

/// The room a host keeps for its sub panels that are left open: they sit between it and windows.
fn held(panels: &[PanelCfg], host: usize) -> f32 {
    if panels.get(host).is_none_or(|h| h.sub.is_some() || h.hide != DockHide::Never) {
        return 0.0;
    }
    // (Measured from the host's end, wherever on the edge that is.)
    stack(panels, host, 0.0).iter().filter(|x| panels[x.0].kept()).map(|x| x.2).fold(0.0, f32::max)
}

/// The room panel `idx` keeps from windows, with its open sub panels' (none when it hides).
pub fn reserved(panels: &[PanelCfg], idx: usize) -> f32 {
    panels.get(idx).map_or(0.0, |p| p.reserved()) + held(panels, idx)
}

/// A row of panels along an edge: the panels in it, how far from the edge it begins, and the
/// room it keeps from windows (its tallest panel's, with its open sub panels).
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub panels: Vec<usize>,
    pub start: f32,
    pub room: f32,
}

/// The rows of panels along an edge of a screen, nearest the edge first.
///
/// Panels share a row when they fit side by side. In the list's order, a panel joins the row of
/// the panel before it on that edge when it covers none of the stretch the panels already there
/// take (by their length and where they're placed); else it starts the next row. So two panels
/// that would overlap never do: the later one moves out to a row of its own, and moving a panel
/// up or down the list is what puts it in another row. A sub panel takes no place in a row: it
/// rolls out of its host. Rows that keep room come first; a row of panels that all hide keeps
/// none, so it sits past those, where windows are.
pub fn rows(panels: &[PanelCfg], output: &str, edge: Edge) -> Vec<Row> {
    let mut runs: Vec<Vec<usize>> = Vec::new();
    for (i, p) in panels.iter().enumerate().filter(|(_, p)| p.sub.is_none() && p.edge == edge && p.on(output)) {
        match runs.last_mut() {
            Some(run) if run.iter().all(|j| !panels[*j].overlaps(p)) => run.push(i),
            _ => runs.push(vec![i]),
        }
    }
    let keeps = |run: &Vec<usize>| run.iter().any(|i| panels[*i].hide == DockHide::Never);
    let mut out = Vec::new();
    let mut at = 0.0;
    for run in runs.iter().filter(|r| keeps(r)) {
        let room = run.iter().map(|i| reserved(panels, *i)).fold(0.0, f32::max);
        out.push(Row { panels: run.clone(), start: at, room });
        at += room;
    }
    for run in runs.iter().filter(|r| !keeps(r)) {
        out.push(Row { panels: run.clone(), start: at, room: 0.0 });
        at += run.iter().map(|i| panels[*i].height()).fold(0.0, f32::max);
    }
    out
}

/// The row panel `idx` is in on this screen, and which one it is (0: nearest the edge).
pub fn row_of(panels: &[PanelCfg], idx: usize, output: &str) -> Option<(usize, Row)> {
    let p = panels.get(idx).filter(|p| p.sub.is_none())?;
    rows(panels, output, p.edge).into_iter().enumerate().find(|(_, r)| r.panels.contains(&idx))
}

/// The room panels keep along an edge of a screen (ones that hide keep none): each row's.
pub fn room(panels: &[PanelCfg], output: &str, edge: Edge) -> f32 {
    rows(panels, output, edge).iter().map(|r| r.room).sum()
}

/// How a panel's surface keeps its place: the room it keeps from windows (-1: it pays no heed
/// to others' room) and how far from the edge it begins. The first panel of a row that keeps
/// room keeps the row's, and the compositor puts it past the rows before; the rest of the row
/// sit beside it, in the same place, keeping none. The first of the panels that hide sits where
/// windows begin, as it always has; other ones that hide are placed beside or past it.
pub fn layer_place(panels: &[PanelCfg], idx: usize, output: &str) -> (i32, f32) {
    let Some(p) = panels.get(idx) else { return (0, 0.0) };
    if p.sub.is_some() {
        return (-1, sub_start(panels, idx, output));
    }
    let Some((_, row)) = row_of(panels, idx, output) else { return (-1, 0.0) };
    if row.room > 0.0 {
        if row.panels.iter().find(|i| panels[**i].hide == DockHide::Never) == Some(&idx) {
            return (row.room.round() as i32, 0.0);
        }
    } else if row.panels.first() == Some(&idx) && row.start == room(panels, output, p.edge) {
        return (0, 0.0);
    }
    (-1, row.start)
}

/// A sub panel's place under its host: how far from the screen's edge its bar begins, and its
/// room ends.
fn sub_place(panels: &[PanelCfg], idx: usize, output: &str) -> Option<(f32, f32)> {
    let host = host_of(panels, idx)?;
    stack(panels, host, reach(panels, host, output)).into_iter().find(|x| x.0 == idx).map(|x| (x.1, x.2))
}

/// How far from the screen's edge a sub panel's surface begins: its bar, less the room before
/// it (a drawer's reach under its host's corners).
pub fn sub_start(panels: &[PanelCfg], idx: usize, output: &str) -> f32 {
    sub_place(panels, idx, output).map_or(0.0, |(bar, _)| bar - panels[idx].off())
}

/// Whether a sub panel is a drawer right under its host just now: the two drawn as one shape.
pub fn joined(panels: &[PanelCfg], idx: usize, output: &str) -> bool {
    let Some(host) = host_of(panels, idx).filter(|_| panels[idx].drawer()) else { return false };
    let end = reach(panels, host, output);
    sub_place(panels, idx, output).is_some_and(|(bar, _)| bar == end - panels[host].gap())
}

/// Whether the pointer, at `pos` on panel `idx`'s surface, is on the side of the panel its sub
/// panels roll out from: the last few points of its bar and the room it keeps beyond. Pausing
/// there opens a sub panel that asks for it, as pausing on the sub panel's own handle does.
pub fn on_reveal_side(panels: &[PanelCfg], idx: usize, full: Rect, pos: Pos2) -> bool {
    let Some(p) = panels.get(idx).filter(|p| p.sub.is_none()) else { return false };
    if !panels.iter().enumerate().any(|(i, x)| host_of(panels, i) == Some(idx) && x.sub.as_ref().is_some_and(|s| s.reveal && !s.stay)) {
        return false;
    }
    let bar = p.bar_rect(full);
    const IN: f32 = 5.0;
    match p.edge {
        Edge::Top => pos.y >= bar.bottom() - IN && bar.x_range().contains(pos.x),
        Edge::Bottom => pos.y <= bar.top() + IN && bar.x_range().contains(pos.x),
        Edge::Left => pos.x >= bar.right() - IN && bar.y_range().contains(pos.y),
        Edge::Right => pos.x <= bar.left() + IN && bar.y_range().contains(pos.y),
    }
}

/// Where a rolled-up sub panel's handle is drawn, in its surface: along its host's bar, as far
/// from it as asked (as near as the surface reaches, for one that begins past the host's room).
pub fn handle_rect(panels: &[PanelCfg], idx: usize, full: Rect, output: &str) -> Option<Rect> {
    let p = panels.get(idx)?;
    let h = p.sub.as_ref().filter(|s| s.reveal && !s.stay).map(|s| s.handle).filter(|h| h.show)?;
    let host = host_of(panels, idx)?;
    let bar = bar_rect(panels, idx, full);
    // No longer than the bar, less the host's rounded ends.
    let whole = if p.vertical() { bar.height() } else { bar.width() };
    let mut size = h.size();
    size.x = size.x.min((whole - 24.0).max(12.0));
    let (lo, hi) = if p.vertical() { (bar.top(), bar.bottom()) } else { (bar.left(), bar.right()) };
    let mid = match h.along {
        Along::Start => lo + 12.0 + size.x / 2.0,
        Along::Center => (lo + hi) / 2.0,
        Along::End => hi - 12.0 - size.x / 2.0,
    };
    // Across: from where the host's bar ends, which may be before this surface begins.
    let thick = if p.vertical() { full.width() } else { full.height() };
    let host_end = reach(panels, host, output) - panels[host].gap() - sub_start(panels, idx, output);
    let near = (host_end + h.offset as f32).clamp(0.0, (thick - size.y).max(0.0));
    let across = near + size.y / 2.0;
    let (c, size) = match p.edge {
        Edge::Top => (Pos2::new(mid, full.top() + across), size),
        Edge::Bottom => (Pos2::new(mid, full.bottom() - across), size),
        Edge::Left => (Pos2::new(full.left() + across, mid), Vec2::new(size.y, size.x)),
        Edge::Right => (Pos2::new(full.right() - across, mid), Vec2::new(size.y, size.x)),
    };
    Some(Rect::from_center_size(c, size))
}

/// A panel's bar within its surface. A sub panel's can follow its host's: as long, and in line.
pub fn bar_rect(panels: &[PanelCfg], idx: usize, full: Rect) -> Rect {
    let Some(p) = panels.get(idx) else { return full };
    let mut r = p.bar_rect(full);
    let follows = p.sub.as_ref().is_some_and(|s| s.fit || s.drawer);
    let Some(h) = host_of(panels, idx).map(|h| &panels[h]) else { return r };
    // (Both surfaces run the same length of the edge.)
    let hr = h.bar_rect(full);
    let (lo, hi, hlo, hhi) = if p.vertical() { (full.top(), full.bottom(), hr.top(), hr.bottom()) } else { (full.left(), full.right(), hr.left(), hr.right()) };
    let (from, len) = if follows {
        (hlo, hhi - hlo)
    } else if h.length < 100 {
        // Its own length, placed along its host's bar wherever that sits: from the bar's start,
        // in its middle or to its end, kept on the screen.
        let len = if p.vertical() { r.height() } else { r.width() };
        let from = match p.along {
            Along::Start => hlo,
            Along::Center => ((hlo + hhi - len) / 2.0).round(),
            Along::End => hhi - len,
        };
        (from.clamp(lo, (hi - len).max(lo)), len)
    } else {
        return r;
    };
    if p.vertical() { (r.min.y, r.max.y) = (from, from + len) } else { (r.min.x, r.max.x) = (from, from + len) }
    r
}

/// The part of a panel's surface that takes the pointer (see `PanelCfg::pointer_rect`).
pub fn pointer_rect(panels: &[PanelCfg], idx: usize, full: Rect, hidden: bool, output: &str) -> Option<Rect> {
    let p = panels.get(idx)?;
    let follows = p.sub.as_ref().is_some_and(|s| s.fit || s.drawer);
    let length = host_of(panels, idx).filter(|_| follows).map_or(p.length, |h| panels[h].length);
    // A drawer's surface begins under its host's bar: its strip is past the host's own surface
    // (the bar's corners, then the room the host keeps), where the pointer reaches it.
    let skip = host_of(panels, idx).filter(|_| p.drawer()).map_or(0.0, |h| p.lead + panels[h].gap());
    // With a handle drawn, the pointer reaches it anywhere from where the host's bar ends to a
    // little past the handle, so the handle and the space around it are easy to hit.
    let thick = if p.vertical() { full.width() } else { full.height() };
    let (start, end) = handle_rect(panels, idx, full, output).map_or((skip, skip + SUB_STRIP), |r| {
        let (near, far) = match p.edge {
            Edge::Top => (r.top() - full.top(), r.bottom() - full.top()),
            Edge::Bottom => (full.bottom() - r.bottom(), full.bottom() - r.top()),
            Edge::Left => (r.left() - full.left(), r.right() - full.left()),
            Edge::Right => (full.right() - r.right(), full.right() - r.left()),
        };
        let host_end = host_of(panels, idx).map_or(0.0, |h| reach(panels, h, output) - panels[h].gap() - sub_start(panels, idx, output));
        (host_end.clamp(0.0, skip).min(near), (far + 8.0).max(skip + SUB_STRIP))
    });
    let end = end.min(thick);
    p.pointer_rect_for(full, bar_rect(panels, idx, full), length, hidden, start, (end - start).max(0.0))
}

/// How far from its edge panel `idx` ends (its row, then its own thickness; see `rows`): where
/// its popups open.
pub fn reach(panels: &[PanelCfg], idx: usize, output: &str) -> f32 {
    let Some(me) = panels.get(idx) else { return 0.0 };
    if me.sub.is_some() {
        return sub_place(panels, idx, output).map_or(me.height(), |x| x.1);
    }
    // Where its row begins: past the rows before it (one that hides, past every row that keeps room).
    row_of(panels, idx, output).map_or(0.0, |(_, r)| r.start) + me.height()
}

/// Checks (`RIVET_SHELL_ROW=3`, `=over` or `=fit`): three floating panels along the top instead
/// of the first, its items shared out: status at the end (first, so a sub panel goes under it),
/// the launcher and workspaces at the start, the clock in the middle. `over`: the middle one too
/// long to fit beside the others, so it moves to the next row. `fit`: each as long as its items.
pub fn demo_row(panels: &mut Vec<PanelCfg>, over: bool, fit: bool) {
    let mut first = panels.first().cloned().unwrap_or_default();
    (first.edge, first.floating, first.screen, first.groups, first.hide) = (Edge::Top, true, String::new(), Vec::new(), DockHide::Never);
    let one = |length: u32, along: Along, zones: [Vec<String>; 3]| PanelCfg { length: if fit { FIT } else { length }, along, zones, sub: None, ..first.clone() };
    let start = if fit { list(&["launcher", "workspaces"]) } else { list(&["launcher", "workspaces", "window-title"]) };
    let row = [
        one(36, Along::End, [Vec::new(), Vec::new(), list(&["tray", "volume", "network", "bluetooth", "battery", "notifications", "quick-settings", "power"])]),
        one(28, Along::Start, [start, Vec::new(), Vec::new()]),
        one(if over { 44 } else { 16 }, Along::Center, [Vec::new(), list(&["clock"]), Vec::new()]),
    ];
    panels.retain(|p| p.sub.is_none() && p.edge != Edge::Top);
    panels.splice(0..0, row);
}

/// Put the list right after a change: a sub panel takes its host's edge and screen, one whose
/// host is gone (or isn't a panel that can have one) is attached to nothing, and no two share
/// a name.
pub fn tidy(panels: &mut [PanelCfg]) {
    let mut names: Vec<String> = Vec::new();
    for i in 0..panels.len() {
        let Some(mut sub) = panels[i].sub.clone() else { continue };
        sub.host = sub.host.filter(|h| *h != i && panels.get(*h).is_some_and(|p| p.sub.is_none()));
        if let Some(h) = sub.host {
            panels[i].edge = panels[h].edge;
            panels[i].screen = panels[h].screen.clone();
        }
        let base = if sub_name(&sub.name).is_empty() { t!("panels-sub-panel").to_string() } else { sub_name(&sub.name) };
        let mut name = base.clone();
        let mut n = 2;
        while names.contains(&name) {
            name = format!("{base} {n}");
            n += 1;
        }
        names.push(name.clone());
        sub.name = name;
        panels[i].sub = Some(sub);
    }
}

/// Take a panel out. Its sub panels stay, attached to nothing until they're given another.
pub fn remove(panels: &mut Vec<PanelCfg>, idx: usize) {
    if idx >= panels.len() {
        return;
    }
    let gone = panels.remove(idx);
    for s in panels.iter_mut().filter_map(|p| p.sub.as_mut()) {
        s.host = match s.host {
            Some(h) if h == idx => None,
            Some(h) if h > idx => Some(h - 1),
            h => h,
        };
    }
    // A sub panel's item goes with it.
    if let Some(s) = &gone.sub {
        let id = s.item();
        for p in panels.iter_mut() {
            p.zones.iter_mut().for_each(|z| z.retain(|i| *i != id));
            p.tidy_groups();
        }
    }
    tidy(panels);
}

/// Swap two panels' places in the list, their sub panels following them.
pub fn swap(panels: &mut [PanelCfg], a: usize, b: usize) {
    if a >= panels.len() || b >= panels.len() {
        return;
    }
    panels.swap(a, b);
    for s in panels.iter_mut().filter_map(|p| p.sub.as_mut()) {
        s.host = s.host.map(|h| if h == a { b } else if h == b { a } else { h });
    }
}

/// A new sub panel for `host`, at the list's end, with its item on the host. Its place in the list.
pub fn add_sub(panels: &mut Vec<PanelCfg>, host: usize) -> Option<usize> {
    let h = panels.get(host).filter(|p| p.sub.is_none())?.clone();
    // Floating like its host, close under it: the host's own gap is the room between them.
    let sub = PanelCfg { floating: h.floating, offset: h.floating.then_some(0), edge: h.edge, screen: h.screen.clone(), size: h.size, sub: Some(Sub::new(t!("panels-sub-panel"), host)), ..PanelCfg::bare() };
    panels.push(sub);
    tidy(panels);
    let idx = panels.len() - 1;
    let id = panels[idx].sub.as_ref().map(Sub::item)?;
    // Before quick settings and the power menu, which close a panel's end.
    let zone = &mut panels[host].zones[2];
    let at = zone.iter().position(|i| i == "quick-settings" || i == "power").unwrap_or(zone.len());
    zone.insert(at, id);
    Some(idx)
}

/// Give a sub panel another name: its item on any panel, and in any group, follows.
pub fn rename_sub(panels: &mut [PanelCfg], idx: usize, name: &str) {
    let Some(old) = panels.get(idx).and_then(|p| p.sub.as_ref()).map(Sub::item) else { return };
    if let Some(s) = panels[idx].sub.as_mut() {
        s.name = sub_name(name);
    }
    tidy(panels);
    let Some(new) = panels[idx].sub.as_ref().map(Sub::item) else { return };
    for p in panels.iter_mut() {
        for id in p.zones.iter_mut().flatten().chain(p.groups.iter_mut().flat_map(|g| g.items.iter_mut())) {
            if *id == old {
                *id = new.clone();
            }
        }
    }
}

/// The sub panel with this name (any case), by its place in the list.
pub fn find_sub(panels: &[PanelCfg], name: &str) -> Option<usize> {
    let want = name.trim().to_lowercase();
    panels.iter().position(|p| p.sub.as_ref().is_some_and(|s| s.name.to_lowercase() == want))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::Role;

    #[test]
    fn anchor_is_kept_and_older_lines_have_none() {
        let p = PanelCfg::parse("edge=top;floating=true;screen=;left=launcher;center=weather,clock;right=power;anchor=clock");
        assert_eq!(p.anchor, "clock");
        assert_eq!(PanelCfg::parse(&p.text()).anchor, "clock");
        // Lines from before anchors: the center zone as a whole in the middle, written as before.
        let old = "edge=top;floating=true;screen=;left=launcher;center=weather,clock;right=power";
        let p = PanelCfg::parse(old);
        assert!(p.anchor.is_empty());
        assert_eq!(p.text(), old);
        // An anchor that isn't in the center zone isn't written.
        let p = PanelCfg::parse("edge=top;floating=true;screen=;left=launcher;center=clock;right=power;anchor=power");
        assert!(!p.text().contains("anchor"));
    }

    #[test]
    fn sub_panels() {
        // A top panel, a bottom one, and a sub panel under the first: it takes the host's edge,
        // has its button on the host, and comes back from the settings file as it was.
        let mut ps = vec![PanelCfg::default(), PanelCfg { floating: false, ..PanelCfg::new_bottom() }];
        let i = add_sub(&mut ps, 0).unwrap();
        assert_eq!((i, ps[i].edge, ps[0].has("sub:Sub Panel")), (2, Edge::Top, true));
        assert_eq!(add_sub(&mut ps, i), None);
        rename_sub(&mut ps, i, "Short;cuts");
        assert!(ps[0].has("sub:Short cuts") && find_sub(&ps, "short CUTS") == Some(i));
        assert_eq!(PanelCfg::parse(&ps[i].text()), ps[i]);
        // Its handle, changed: kept in the line; at the bar's start, in from the corner.
        ps[i].sub.as_mut().unwrap().handle = Handle { show: true, length: 80, thick: 3, along: Along::Start, color: Some(crate::style::Role::Tertiary), shape: HandleShape::Dots, opacity: 0.5, offset: 20 };
        assert_eq!(PanelCfg::parse(&ps[i].text()), ps[i]);
        // (No reach under the host's corners yet: its surface begins where the host's bar ends.)
        let strip = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, ps[i].height()));
        assert_eq!(handle_rect(&ps, i, strip, "").map(|r| (r.left(), r.top(), r.width(), r.height())), Some((MARGIN + 12.0, 20.0, 80.0, 3.0)));
        // The strip that takes the pointer runs from the host's bar to a little past the handle,
        // so the whole handle can be pointed at.
        let hit = pointer_rect(&ps, i, strip, true, "").unwrap();
        assert_eq!((hit.top(), hit.bottom()), (0.0, 31.0));
        assert!(hit.contains_rect(handle_rect(&ps, i, strip, "").unwrap()));
        ps[i].sub.as_mut().unwrap().handle.show = false;
        assert_eq!(handle_rect(&ps, i, strip, ""), None);
        // A drawer: its bar begins where the host's ends, with no room between, and its surface
        // reaches under the host's corners by their radius. It's as long as the host's bar.
        ps[0].length = 60;
        ps[i].lead = 10.0;
        let (end, full) = (BAR + MARGIN * 2.0, Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, ps[i].height())));
        assert_eq!((ps[i].height(), sub_start(&ps, i, ""), reach(&ps, i, ""), joined(&ps, i, "")), (10.0 + BAR + MARGIN, end - MARGIN - 10.0, end - MARGIN + BAR + MARGIN, true));
        let (bar, host) = (bar_rect(&ps, i, full), ps[0].bar_rect(full));
        assert_eq!((bar.x_range(), bar.top()), (host.x_range(), 10.0));
        assert_eq!(pointer_rect(&ps, i, full, true, "").map(|r| (r.top(), r.height(), r.x_range())), Some((10.0 + MARGIN, SUB_STRIP, host.x_range())));
        // Not a drawer, and not matching: its own length, after the host's room.
        let sub = ps[i].sub.as_mut().unwrap();
        (sub.drawer, sub.fit) = (false, false);
        (ps[0].length, ps[i].lead) = (100, 0.0);
        assert!(!joined(&ps, i, "") && bar_rect(&ps, i, full).width() == 1000.0);
        // Rolled up it keeps no room, and sits where its host ends; left open, the host keeps
        // its room and popups under the top panels open below it.
        let host = BAR + MARGIN * 2.0;
        let h = ps[i].height();
        assert_eq!((room(&ps, "", Edge::Top), sub_start(&ps, i, ""), reach(&ps, i, ""), reach(&ps, 0, "")), (host, host, host + h, host));
        let sub = ps[i].sub.as_mut().unwrap();
        (sub.stay, sub.open) = (true, true);
        assert_eq!((room(&ps, "", Edge::Top), reserved(&ps, 0), ps[i].reserved(), reach(&ps, 0, "")), (host + h, host + h, 0.0, host));
        // Rolled up, it takes the pointer along its edge only when resting there opens it.
        let full = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, h));
        assert_eq!(ps[i].pointer_rect(full, true).map(|r| r.height()), Some(0.0));
        ps[i].sub.as_mut().unwrap().stay = false;
        assert_eq!(ps[i].pointer_rect(full, true).map(|r| r.height()), Some(SUB_STRIP));
        // A second one gets a name of its own; moving the host to the bottom takes both along.
        let j = add_sub(&mut ps, 0).unwrap();
        rename_sub(&mut ps, j, "Short cuts");
        assert_eq!(ps[j].sub.as_ref().unwrap().name, "Short cuts 2");
        ps[0].edge = Edge::Bottom;
        tidy(&mut ps);
        assert_eq!((ps[i].edge, ps[j].edge), (Edge::Bottom, Edge::Bottom));
        // Swapping the two panels: the sub panels follow their host.
        swap(&mut ps, 0, 1);
        assert_eq!(ps[i].sub.as_ref().unwrap().host, Some(1));
        // The host removed: they stay, attached to nothing and on no screen, until given another.
        remove(&mut ps, 1);
        assert_eq!((ps.len(), ps[1].sub.as_ref().unwrap().host, ps[1].on("DP-1")), (3, None, false));
        ps[1].sub.as_mut().unwrap().host = Some(0);
        tidy(&mut ps);
        assert!(ps[1].on("DP-1") && ps[1].edge == ps[0].edge);
        // One removed: its button goes from the panels.
        ps[0].zones[0].push("sub:Short cuts".into());
        remove(&mut ps, 1);
        assert!(!ps[0].has("sub:Short cuts") && ps.len() == 2);
    }

    #[test]
    fn rows_share() {
        // Three floating panels along the top, at its start, middle and end, one of them taller:
        // they share one row, which keeps the tallest one's room, not the three added up.
        let top = |length: u32, along: Along| PanelCfg { length, along, ..PanelCfg::bare() };
        let mut ps = vec![top(30, Along::End), PanelCfg { size: Some(48), ..top(30, Along::Start) }, top(30, Along::Center), PanelCfg { screen: "HDMI-A-1".into(), ..PanelCfg::bare() }];
        for p in &ps {
            assert_eq!(PanelCfg::parse(&p.text()), *p);
        }
        let (short, tall) = (BAR + MARGIN * 2.0, 48.0 + MARGIN * 2.0);
        let r = rows(&ps, "DP-1", Edge::Top);
        assert_eq!(r, vec![Row { panels: vec![0, 1, 2], start: 0.0, room: tall }]);
        assert_eq!(room(&ps, "DP-1", Edge::Top), tall);
        assert_eq!((reach(&ps, 0, "DP-1"), reach(&ps, 1, "DP-1"), reach(&ps, 2, "DP-1")), (short, tall, short));
        // The first keeps the row's room; the others sit beside it, keeping none.
        assert_eq!((layer_place(&ps, 0, "DP-1"), layer_place(&ps, 1, "DP-1"), layer_place(&ps, 2, "DP-1")), ((tall as i32, 0.0), (-1, 0.0), (-1, 0.0)));
        // On the other screen, the full-length panel there doesn't fit beside them: a row of its own.
        assert_eq!(rows(&ps, "HDMI-A-1", Edge::Top).iter().map(|r| (r.panels.clone(), r.start)).collect::<Vec<_>>(), vec![(vec![0, 1, 2], 0.0), (vec![3], tall)]);
        assert_eq!(layer_place(&ps, 3, "HDMI-A-1"), (short as i32, 0.0));
        // The pointer goes through the room between them, to the windows.
        let full = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, tall));
        let gap = Pos2::new(325.0, 20.0);
        let hits: Vec<Rect> = (0..3).map(|i| pointer_rect(&ps, i, full, false, "DP-1").unwrap()).collect();
        assert!(hits.iter().all(|h| !h.contains(gap)) && hits.iter().all(|h| h.contains(Pos2::new(h.center().x, 20.0))));
        assert!(hits[1].right() <= hits[2].left() && hits[2].right() <= hits[0].left());
        // One that hides shares the row; it keeps no room, and hides on its own.
        ps[0].hide = DockHide::Auto;
        assert_eq!((rows(&ps, "DP-1", Edge::Top)[0].panels.len(), layer_place(&ps, 1, "DP-1"), layer_place(&ps, 0, "DP-1")), (3, (tall as i32, 0.0), (-1, 0.0)));
        assert_eq!(ps[0].pointer_rect(full, true).map(|r| (r.left(), r.height())), Some((ps[0].bar_rect(full).left(), STRIP)));
        ps[0].hide = DockHide::Never;
        // One that would overlap the panel in the middle goes to the next row, past the first.
        ps.insert(3, top(50, Along::Start));
        let r = rows(&ps, "DP-1", Edge::Top);
        assert_eq!(r.iter().map(|r| (r.panels.clone(), r.start, r.room)).collect::<Vec<_>>(), vec![(vec![0, 1, 2], 0.0, tall), (vec![3], tall, short)]);
        assert_eq!((reach(&ps, 3, "DP-1"), layer_place(&ps, 3, "DP-1"), room(&ps, "DP-1", Edge::Top)), (tall + short, (short as i32, 0.0), tall + short));
        // A panel only joins the row of the panel before it: this one goes beside the 50% one.
        ps.insert(4, top(30, Along::End));
        assert_eq!(rows(&ps, "DP-1", Edge::Top)[1].panels, vec![3, 4]);
        ps.truncate(3);
        // A sub panel stays with its own host, at the row's end: as long as the host and in line
        // with it, rolling out from where that host ends (the end panel, the shorter one).
        let s = add_sub(&mut ps, 0).unwrap();
        ps[s].lead = 10.0;
        let sub_full = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, ps[s].height()));
        assert_eq!((bar_rect(&ps, s, sub_full).x_range(), joined(&ps, s, "DP-1")), (ps[0].bar_rect(sub_full).x_range(), true));
        assert_eq!(sub_start(&ps, s, "DP-1"), short - MARGIN - 10.0);
        // (Pausing just past the end panel opens it; past the start one, which has none, nothing.)
        let own = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, short));
        assert!(on_reveal_side(&ps, 0, own, Pos2::new(ps[0].bar_rect(own).center().x, short - MARGIN - 2.0)));
        assert!(!on_reveal_side(&ps, 0, own, Pos2::new(ps[1].bar_rect(own).center().x, short - MARGIN - 2.0)));
        let hit = pointer_rect(&ps, s, sub_full, true, "DP-1").unwrap();
        assert_eq!(hit.x_range(), ps[0].bar_rect(sub_full).x_range());
        // Its own length, not a drawer: placed from its host's start, middle or end, on the screen.
        let sub = ps[s].sub.as_mut().unwrap();
        (sub.fit, sub.drawer, ps[s].lead) = (false, false, 0.0);
        (ps[s].length, ps[s].along) = (20, Along::Start);
        let host = ps[0].bar_rect(sub_full);
        assert_eq!(bar_rect(&ps, s, sub_full).left(), host.left());
        ps[s].along = Along::Center;
        assert_eq!(bar_rect(&ps, s, sub_full).center().x.round(), host.center().x.round());
        (ps[s].length, ps[s].along) = (60, Along::End);
        assert_eq!(bar_rect(&ps, s, sub_full).right(), host.right());
        // Left open, the row keeps room for it too, but only once: the tallest wins.
        let sub = ps[s].sub.as_mut().unwrap();
        (sub.stay, sub.open) = (true, true);
        let open = short + ps[s].height();
        assert_eq!((room(&ps, "DP-1", Edge::Top), layer_place(&ps, 0, "DP-1")), (open.max(tall), (open.max(tall) as i32, 0.0)));
    }

    /// Short and Fit panels: kept in the panel's line, three Fit ones share a row, a sub panel
    /// with its own length is placed along its Fit host.
    #[test]
    fn fit_and_short() {
        let clear = PanelCfg { length: FIT, along: Along::End, look: crate::style::Style { opacity: Some(0.0), ..Default::default() }, ..PanelCfg::new_bottom() };
        assert!(clear.text().contains("length=fit"));
        assert_eq!(PanelCfg::parse(&clear.text()), clear);
        let short = PanelCfg { length: MIN_LENGTH, along: Along::Start, ..PanelCfg::default() };
        assert_eq!(PanelCfg::parse(&short.text()), short);
        assert_eq!((parse_length("2"), parse_length("fit"), parse_length("x")), (MIN_LENGTH, FIT, 100));
        // Three Fit panels, measured, share one row; the bar is as long as its items.
        let fit = |along: Along, len: f32| PanelCfg { length: FIT, along, fitted: Some((len, len / 10.0)), ..PanelCfg::bare() };
        let mut ps = vec![fit(Along::End, 300.0), fit(Along::Start, 160.0), fit(Along::Center, 90.0)];
        assert_eq!(rows(&ps, "DP-1", Edge::Top).iter().map(|r| r.panels.clone()).collect::<Vec<_>>(), vec![vec![0, 1, 2]]);
        let full = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0 + 2.0 * MARGIN, 48.0));
        let bars: Vec<Rect> = (0..3).map(|i| ps[i].bar_rect(full)).collect();
        assert_eq!(bars.iter().map(|b| b.width()).collect::<Vec<_>>(), vec![300.0, 160.0, 90.0]);
        assert_eq!((bars[0].right(), bars[1].left(), bars[2].center().x), (1000.0 + MARGIN, MARGIN, full.center().x));
        // Grown past the middle one, the start panel moves to the next row.
        ps[1].fitted = Some((500.0, 50.0));
        assert_eq!(rows(&ps, "DP-1", Edge::Top).len(), 2);
        ps[1].fitted = Some((160.0, 16.0));
        // A sub panel with its own length, along its Fit host's bar.
        let s = add_sub(&mut ps, 0).unwrap();
        let sub = ps[s].sub.as_mut().unwrap();
        (sub.fit, sub.drawer) = (false, false);
        (ps[s].length, ps[s].along) = (5, Along::Start);
        let sub_full = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0 + 2.0 * MARGIN, ps[s].height()));
        let host = ps[0].bar_rect(sub_full);
        assert_eq!((bar_rect(&ps, s, sub_full).left(), bar_rect(&ps, s, sub_full).width()), (host.left(), (sub_full.width() * 0.05).round()));
        ps[s].along = Along::End;
        assert_eq!(bar_rect(&ps, s, sub_full).right(), host.right());
        // Read again from the file, a Fit panel keeps its measured length until it's drawn.
        let mut again: Vec<PanelCfg> = ps.iter().map(|p| PanelCfg::parse(&p.text())).collect();
        keep_fitted(&ps, &mut again);
        assert_eq!(again[0].fitted, ps[0].fitted);
    }

    #[test]
    fn round_trips_and_stacks() {
        let p = PanelCfg { screen: "DP-1".into(), look: crate::style::Style { radius: Some(6.0), fill: Some(crate::style::Role::Primary), ..Default::default() }, ..PanelCfg::default() };
        assert_eq!(PanelCfg::parse(&p.text()), p);
        let b = PanelCfg { floating: false, ..PanelCfg::new_bottom() };
        assert_eq!(PanelCfg::parse(&b.text()), b);
        let all = [PanelCfg::default(), b.clone(), PanelCfg { screen: "HDMI-A-1".into(), ..PanelCfg::default() }];
        assert!(all[2].on("HDMI-A-1") && !all[2].on("DP-1") && all[2].on(""));
        assert_eq!(room(&all, "DP-1", Edge::Top), BAR + MARGIN * 2.0);
        assert_eq!(room(&all, "HDMI-A-1", Edge::Top), 2.0 * (BAR + MARGIN * 2.0));
        assert_eq!(reach(&all, 2, "HDMI-A-1"), 2.0 * (BAR + MARGIN * 2.0));
        assert_eq!(reach(&all, 1, "DP-1"), BAR);
        assert_eq!(label("plugin:weather"), "weather (plugin)");
        assert_eq!((spacer("spacer:24"), spacer("spacer"), spacer("spacer:9999"), spacer("spacers"), label("spacer:24").as_str()), (Some(24), Some(16), Some(600), None, "Spacer"));
        // Groups: kept in the panel's line; an item joins beside the group's others.
        let mut g = PanelCfg::default();
        g.groups.push(Group { items: list(&["volume", "brightness"]), bg: Some(Paint::Role(Role::Primary)), fg: Paint::Custom([255, 0, 128]), show: 1, gradient: true, height: Some(30), size: GroupSize::Compact, opacity: 0.6, min: 120, align: GroupAlign::Start });
        g.groups.push(Group { items: list(&["clock"]), bg: None, fg: Paint::Role(Role::TertiaryContainer), show: 0, gradient: false, height: None, size: GroupSize::Large, opacity: 1.0, min: 0, align: GroupAlign::Center });
        g.fuse = true;
        (g.offset, g.gap) = (Some(14), Some(0));
        assert_eq!((g.height(), g.bar_rect(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 50.0)))), (50.0, Rect::from_min_max(Pos2::new(14.0, 14.0), Pos2::new(986.0, 50.0))));
        g.groups.push(Group { items: list(&["power"]), bg: Some(Paint::Role(Role::Surface)), ..Group::default() });
        assert_eq!(PanelCfg::parse(&g.text()), g);
        g.set_group("power", Some(0));
        assert_eq!(g.group_of("power"), Some(0));
        let right = &g.zones[2];
        assert_eq!(right.iter().position(|i| i == "power"), right.iter().position(|i| i == "brightness").map(|k| k + 1));
        g.set_group("clock", None);
        assert_eq!(g.groups.len(), 1);
        // A side panel, 60% of its edge at the end, that hides: it keeps no room, and opens its
        // popups from inside the panels that do.
        let side = PanelCfg { edge: Edge::Left, length: 60, along: Along::End, hide: DockHide::Auto, ..PanelCfg::new_bottom() };
        assert_eq!(PanelCfg::parse(&side.text()), side);
        let full = Rect::from_min_size(Pos2::ZERO, Vec2::new(BAR + MARGIN * 2.0, 1012.0));
        let bar = side.bar_rect(full);
        assert_eq!((bar.width(), bar.height(), bar.bottom()), (BAR, 600.0, 1012.0 - MARGIN));
        assert_eq!(side.pointer_rect(full, true).map(|r| (r.width(), r.height())), Some((STRIP, 600.0)));
        assert_eq!(PanelCfg::default().pointer_rect(full, false), None);
        let two = [PanelCfg { edge: Edge::Left, ..PanelCfg::default() }, side];
        assert_eq!(room(&two, "", Edge::Left), BAR + MARGIN * 2.0);
        assert_eq!(reach(&two, 1, ""), 2.0 * (BAR + MARGIN * 2.0));
    }

    /// A group's colours are kept as the palette's roles, so they follow the wallpaper; its
    /// own colour as its code. Its opacity and least length are kept only when set.
    #[test]
    fn group_colors_and_min() {
        for role in Role::ALL {
            assert_eq!(Paint::parse(&Paint::Role(role).text()), Paint::Role(role));
        }
        assert_eq!(Paint::parse("primary-container"), Paint::Role(Role::PrimaryContainer));
        assert_eq!((Paint::parse("b6c9d8"), Paint::parse("bogus"), Paint::parse("outlin")), (Paint::Custom([0xb6, 0xc9, 0xd8]), Paint::Auto, Paint::Auto));
        let g = Group::parse("clock/bg:surface-high/fg:error/opacity:0.45/min:180");
        assert_eq!((g.bg, g.fg, g.opacity, g.min), (Some(Paint::Role(Role::SurfaceHigh)), Paint::Role(Role::Error), 0.45, 180));
        assert_eq!(Group::parse(&g.text()), g);
        let plain = Group::parse("clock");
        assert_eq!((plain.opacity, plain.min), (1.0, 0));
        assert!(!plain.text().contains("opacity") && !plain.text().contains("min"));
        assert_eq!((Group::parse("a/opacity:0").opacity, Group::parse("a/opacity:x").opacity, Group::parse("a/min:5000").min), (0.1, 1.0, 800));
    }

    /// A group's alignment is kept by name, and only when it isn't the middle.
    #[test]
    fn group_align_round_trip() {
        for align in GroupAlign::ALL {
            let g = Group { items: vec!["app-menu".into()], bg: Some(Paint::Auto), min: 300, align, ..Group::default() };
            assert_eq!(Group::parse(&g.text()), g);
            let mut p = PanelCfg::default();
            p.groups.push(g);
            assert_eq!(PanelCfg::parse(&p.text()).groups[0].align, align);
        }
        assert_eq!(Group::parse("a/min:200/align:end").align, GroupAlign::End);
        assert_eq!((Group::parse("a").align, Group::parse("a/align:sideways").align), (GroupAlign::Center, GroupAlign::Center));
        assert!(!Group::parse("a/min:200").text().contains("align"));
        assert_eq!((GroupAlign::Start.split(9.0), GroupAlign::Center.split(9.0), GroupAlign::End.split(9.0)), ((0.0, 9.0), (4.0, 5.0), (9.0, 0.0)));
    }

    #[test]
    fn islands_and_group_sizes() {
        // Islands: kept in the line, always floating, one row's room; never on a sub panel.
        let mut p = PanelCfg { islands: true, fuse: true, ..PanelCfg::default() };
        p.groups.push(Group { items: list(&["clock"]), size: GroupSize::Compact, ..Group::default() });
        assert!(p.text().contains(";islands=true") && p.text().contains("/size:compact"));
        assert_eq!(PanelCfg::parse(&p.text()), p);
        let q = PanelCfg::parse("edge=top;floating=false;islands=true");
        assert!(q.islands && q.floating && q.reserved() == BAR + MARGIN * 2.0);
        assert!(!PanelCfg::parse("islands=true;sub=Tools;host=0").islands);
        assert!(!PanelCfg::parse(&PanelCfg::default().text()).islands);
        // Each size, written and read back; an unknown one is Normal, which isn't written.
        for size in GroupSize::ALL {
            let g = Group { items: list(&["a", "b"]), size, ..Group::default() };
            assert_eq!(Group::parse(&g.text()).size, size);
            assert_eq!(g.text().contains("/size:"), size != GroupSize::Normal);
        }
        assert_eq!(Group::parse("a/size:huge").size, GroupSize::Normal);
        // Pills across the panel: Compact about 70% of the bar, Large past it into the room
        // around a floating bar (as far as there is), items outside a group as the panel.
        let g = |size| Group { size, ..Group::default() };
        assert_eq!((p.pill(None), p.pill(Some(&g(GroupSize::Normal))), p.pill(Some(&g(GroupSize::Compact))), p.pill(Some(&g(GroupSize::Large)))), (36.0, 36.0, 25.0, 43.0));
        p.offset = Some(2);
        assert_eq!(p.pill(Some(&g(GroupSize::Large))), 40.0);
        let bar = PanelCfg::default();
        assert_eq!((bar.pill(None), bar.pill(Some(&g(GroupSize::Compact))), bar.pill(Some(&g(GroupSize::Large)))), (28.0, 25.0, 36.0));
        assert_eq!(bar.pill(Some(&Group { height: Some(20), ..g(GroupSize::Normal) })), 20.0);
    }
}
