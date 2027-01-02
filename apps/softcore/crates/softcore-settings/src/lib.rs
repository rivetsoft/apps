//! Softcore's settings: one `key=value` file that people and a settings window both edit.
//!
//! - Every plain setting is in [`SETTINGS`], with its type, range, default, label and group:
//!   the reader checks values against it and a window can be drawn from it.
//! - Things there are many of are keyed by name, so each has one line that can be found and
//!   changed: `bind.Mod+T=spawn foot`, `output.DP-5=scale=1.5`, `env.NAME=VALUE`.
//! - [`SettingsFile`] changes one line in place and leaves comments, order and lines it
//!   doesn't know alone, so a change made in a window and one made in an editor never undo
//!   each other.
//!
//! Nothing here depends on the compositor or on a toolkit: Softcore reads with it, a settings
//! window reads and writes with it.

#![forbid(unsafe_code)]

mod file;
mod rules;
mod schema;

pub use file::SettingsFile;
pub use rules::{InputRule, LayerRule, Match, ScratchpadRule, WindowRule, WorkspaceRef, WorkspaceRule, glob, parse_input_rule};
pub use schema::{Accel, ClickBy, Config, EdgeSwipe, Group, Kind, SETTINGS, Setting, check, config_file, setting};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Left,
    Right,
    Up,
    Down,
}

/// What the settings give the layout.
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    /// Between windows.
    pub gaps: i32,
    /// Between windows and the edges of the screen.
    pub gaps_out: i32,
    /// The border's width, drawn outside the window.
    pub border: i32,
    /// Column widths that `switch-preset-column-width` steps through, as parts of the screen.
    pub presets: Vec<f64>,
    /// A new column's width.
    pub default_width: f64,
    /// How fast things slide into place: 1 is usual, 2 twice as fast, 0 no sliding at all.
    pub animation_speed: f64,
    /// Things sliding into place go a little past it and settle back; off, they ease in.
    pub spring: bool,
    /// How far past, with `spring` on.
    pub spring_strength: SpringStrength,
    /// A column whose windows don't fill the screen's height sits in the middle of it
    /// (else at the top).
    pub center_short_columns: bool,
    /// How much of the screen a window shown from the scratchpad takes, each way.
    pub scratchpad_size: f64,
    /// Which way the strip of windows runs.
    pub scroll: Scroll,
    /// How thick the strip of tabs over a tabbed column is.
    pub tab_bar: i32,
    /// How a workspace places its windows, unless its display or its own line says.
    pub layout: WindowLayout,
    /// Which windows have Softcore's title bar over them.
    pub title_bars: TitleBars,
    /// How tall a title bar is; 0 in the settings: as tall as the Rivet look's (Softcore fills
    /// it in before the layout sees it).
    pub title_bar: i32,
}

/// How a workspace places its windows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowLayout {
    /// In columns on a strip that scrolls.
    #[default]
    Scrolling,
    /// Every window floats where it is put, at the size it is given.
    Floating,
}

impl WindowLayout {
    pub fn parse(v: &str) -> Option<WindowLayout> {
        match v {
            "scrolling" => Some(WindowLayout::Scrolling),
            "floating" => Some(WindowLayout::Floating),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            WindowLayout::Scrolling => "scrolling",
            WindowLayout::Floating => "floating",
        }
    }
}

/// Which windows Softcore draws a title bar over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitleBars {
    /// None: Softcore's border is all a window has around it.
    #[default]
    Off,
    /// Floating windows only, which are the ones moved by their title bar.
    Floating,
    /// Every window.
    On,
}

/// How a window's border is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BorderStyle {
    /// One color, or a gradient where a second color is set.
    #[default]
    Solid,
    /// A gradient, to the second color or else to one made from the first.
    Gradient,
    /// A gradient that slowly turns round the window.
    Turning,
    /// A soft glow of the border's color around it.
    Glow,
    /// The border, and a thin second line a little way outside it.
    Double,
}

impl BorderStyle {
    pub const NAMES: &'static [&'static str] = &["solid", "gradient", "turning", "glow", "double"];

    pub fn parse(v: &str) -> Option<BorderStyle> {
        match v {
            "solid" => Some(BorderStyle::Solid),
            "gradient" => Some(BorderStyle::Gradient),
            "turning" => Some(BorderStyle::Turning),
            "glow" => Some(BorderStyle::Glow),
            "double" => Some(BorderStyle::Double),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }
}

/// When a light runs round the focused window's border.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sweep {
    #[default]
    Off,
    /// Once round, as a window takes the focus.
    Focus,
    /// Round and round.
    Loop,
}

impl Sweep {
    pub const NAMES: &'static [&'static str] = &["off", "focus", "loop"];

    pub fn parse(v: &str) -> Option<Sweep> {
        match v {
            "off" => Some(Sweep::Off),
            "focus" => Some(Sweep::Focus),
            "loop" => Some(Sweep::Loop),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }
}

/// Whether the windows open when the session ended are opened again when the next one starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SessionRestore {
    Off,
    /// A notification asks first.
    #[default]
    Ask,
    Always,
}

impl SessionRestore {
    pub const NAMES: &'static [&'static str] = &["off", "ask", "always"];

    pub fn parse(v: &str) -> Option<SessionRestore> {
        match v {
            "off" => Some(SessionRestore::Off),
            "ask" => Some(SessionRestore::Ask),
            "always" => Some(SessionRestore::Always),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }
}

/// How a window appears, closes or is minimized.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowEffect {
    /// The usual: a quick fade, growing a little as it opens and shrinking as it goes.
    #[default]
    Default,
    /// A longer, softer scale and fade.
    Fade,
    /// It breaks into specks that drift off (and gather, opening).
    Vaporize,
    /// It sags and drips down (and rises back up, opening).
    Melt,
    /// An edge of fire eats across it (and burns it in, opening).
    Burn,
}

impl WindowEffect {
    pub const NAMES: &'static [&'static str] = &["default", "fade", "vaporize", "melt", "burn"];

    pub fn parse(v: &str) -> Option<WindowEffect> {
        Self::NAMES.iter().position(|n| *n == v).map(|i| [WindowEffect::Default, WindowEffect::Fade, WindowEffect::Vaporize, WindowEffect::Melt, WindowEffect::Burn][i])
    }

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }
}

/// How much a dragged floating window bends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wobbly {
    #[default]
    Off,
    Subtle,
    Bouncy,
}

impl Wobbly {
    pub const NAMES: &'static [&'static str] = &["off", "subtle", "bouncy"];

    pub fn parse(v: &str) -> Option<Wobbly> {
        match v {
            "off" => Some(Wobbly::Off),
            "subtle" => Some(Wobbly::Subtle),
            "bouncy" => Some(Wobbly::Bouncy),
            _ => None,
        }
    }
}

/// How far the spring goes past a thing's place before it settles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpringStrength {
    Soft,
    #[default]
    Medium,
    Bouncy,
}

impl SpringStrength {
    pub const NAMES: &'static [&'static str] = &["soft", "medium", "bouncy"];

    pub fn parse(v: &str) -> Option<SpringStrength> {
        match v {
            "soft" => Some(SpringStrength::Soft),
            "medium" => Some(SpringStrength::Medium),
            "bouncy" => Some(SpringStrength::Bouncy),
            _ => None,
        }
    }
}

/// Which way a strip of windows runs, and so which way it scrolls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scroll {
    /// Columns side by side, scrolling left and right.
    #[default]
    Horizontal,
    /// Rows one under the other, scrolling up and down.
    Vertical,
    /// Up and down on a display taller than it is wide, sideways on the others.
    Auto,
}

impl Scroll {
    pub fn parse(v: &str) -> Option<Scroll> {
        match v {
            "horizontal" => Some(Scroll::Horizontal),
            "vertical" => Some(Scroll::Vertical),
            "auto" => Some(Scroll::Auto),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Scroll::Horizontal => "horizontal",
            Scroll::Vertical => "vertical",
            Scroll::Auto => "auto",
        }
    }
}

impl Default for Options {
    fn default() -> Self {
        Options {
            gaps: 12,
            gaps_out: 12,
            border: 3,
            presets: vec![1.0 / 3.0, 0.5, 2.0 / 3.0],
            default_width: 0.5,
            animation_speed: 1.0,
            spring: true,
            spring_strength: SpringStrength::Medium,
            center_short_columns: true,
            scratchpad_size: 0.7,
            scroll: Scroll::Horizontal,
            tab_bar: 8,
            layout: WindowLayout::Scrolling,
            title_bars: TitleBars::Off,
            title_bar: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Spawn(String),
    Quit {
        confirm: bool,
    },
    CloseWindow,
    Focus(Dir),
    FocusColumnFirst,
    FocusColumnLast,
    MoveColumn(Dir),
    ConsumeOrExpel(Dir),
    SwitchPresetWidth,
    SetColumnWidth(WidthChange),
    SetWindowHeight(WidthChange),
    ResetWindowHeight,
    MaximizeColumn,
    /// A column's windows one over the other, one showing at a time, or side by side again.
    ToggleTabbed,
    /// Which way the workspace in view scrolls, whatever its display does. `Some(None)`:
    /// as its display does again. None: the other way from now.
    WorkspaceScroll(Option<Option<Scroll>>),
    /// How the workspace in view places its windows, whatever its display does. `Some(None)`:
    /// as its display does again. None: floating if it scrolls, scrolling if it floats.
    WorkspaceLayout(Option<Option<WindowLayout>>),
    FullscreenWindow,
    /// The window is told it has the whole screen, and stays where it is.
    WindowedFullscreen,
    CenterColumn,
    ToggleFloating,
    /// None: the scratchpad without a name.
    MoveToScratchpad(Option<String>),
    ToggleScratchpad(Option<String>),
    SwitchFloatingFocus,
    FocusWorkspace(WorkspaceRef),
    FocusWorkspaceBy(i32),
    MoveToWorkspace {
        to: WorkspaceRef,
        column: bool,
    },
    MoveToWorkspaceBy {
        by: i32,
        column: bool,
    },
    FocusMonitor(i32),
    MoveColumnToMonitor(i32),
    ShowHotkeyOverlay,
    /// Every workspace at once, drawn small. None: open if shut, shut if open.
    Overview(Option<bool>),
    ToggleShortcutsInhibit,
    /// Give the focused window every key, or take them back, whatever had them: for a window
    /// that asks while it waits for new keys.
    ShortcutsInhibit(bool),
    /// An app's own shortcut, by the app's id and the shortcut's (the global shortcuts portal).
    AppShortcut(String, String),
    PowerOffMonitors,
    PowerOnMonitors,
    ReloadConfig,
    /// Choose what to take a picture of, on screen.
    Screenshot,
    /// A picture of the display, at once. With a file: only saved there.
    ScreenshotScreen(Option<String>),
    /// A picture of the focused window, at once.
    ScreenshotWindow(Option<String>),
    ChangeVt(i32),
    /// The window switcher. `back` goes the other way. `app` is only the windows of the
    /// focused app, on this workspace. Releasing the binding's modifier (not Shift) switches
    /// to the window the selection landed on.
    SwitchWindows {
        back: bool,
        app: bool,
    },
    /// The magnifier: the whole display drawn larger around the pointer or the focus.
    Zoom(ZoomChange),
}

/// What a zoom key or `softcore msg zoom` does to the magnifier.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ZoomChange {
    /// Larger by `zoom_step`, up to `zoom_max`.
    In,
    /// Smaller by `zoom_step`, down to off.
    Out,
    Off,
    /// Off when on, else back to the last level it had.
    Toggle,
    /// This many times larger; 1 is off.
    To(f64),
}

impl ZoomChange {
    /// `softcore msg zoom`'s words: `in`, `out`, `off`, `toggle` or `set N`.
    pub fn parse(words: &[&str]) -> Result<ZoomChange, String> {
        match words {
            ["in"] => Ok(ZoomChange::In),
            ["out"] => Ok(ZoomChange::Out),
            ["off"] => Ok(ZoomChange::Off),
            ["toggle"] => Ok(ZoomChange::Toggle),
            ["set", n] => n.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 1.0).map(ZoomChange::To).ok_or(format!("zoom set needs a number from 1 up, not {n:?}")),
            _ => Err("zoom: in, out, off, toggle or set N".into()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WidthChange {
    /// Part of the screen, 0–1.
    To(f64),
    By(f64),
}

impl Action {
    /// From its name and what follows it.
    pub fn parse(text: &str) -> Result<Action, String> {
        let text = text.trim();
        let (name, rest) = text.split_once(char::is_whitespace).map(|(a, b)| (a, b.trim())).unwrap_or((text, ""));
        let num = |what: &str| rest.parse::<usize>().ok().filter(|n| *n >= 1).ok_or(format!("{name} needs {what}"));
        let ws = || WorkspaceRef::parse(rest).ok_or(format!("{name} needs a workspace's number or name"));
        let named = || (!rest.is_empty()).then(|| rest.to_string());
        Ok(match name {
            "spawn" | "spawn-sh" if !rest.is_empty() => Action::Spawn(rest.to_string()),
            "spawn" | "spawn-sh" => return Err("spawn needs a command".into()),
            "quit" => Action::Quit { confirm: rest != "--skip-confirmation" && rest != "now" },
            "close-window" => Action::CloseWindow,
            "focus-column-left" => Action::Focus(Dir::Left),
            "focus-column-right" => Action::Focus(Dir::Right),
            "focus-window-up" => Action::Focus(Dir::Up),
            "focus-window-down" => Action::Focus(Dir::Down),
            "focus-column-first" => Action::FocusColumnFirst,
            "focus-column-last" => Action::FocusColumnLast,
            "move-column-left" => Action::MoveColumn(Dir::Left),
            "move-column-right" => Action::MoveColumn(Dir::Right),
            "move-window-up" => Action::MoveColumn(Dir::Up),
            "move-window-down" => Action::MoveColumn(Dir::Down),
            "consume-or-expel-window-left" => Action::ConsumeOrExpel(Dir::Left),
            "consume-or-expel-window-right" => Action::ConsumeOrExpel(Dir::Right),
            "switch-preset-column-width" => Action::SwitchPresetWidth,
            "set-column-width" => Action::SetColumnWidth(parse_width(name, rest)?),
            "set-window-height" => Action::SetWindowHeight(parse_width(name, rest)?),
            "reset-window-height" => Action::ResetWindowHeight,
            "maximize-column" => Action::MaximizeColumn,
            "toggle-column-tabbed-display" => Action::ToggleTabbed,
            "toggle-workspace-scroll" => Action::WorkspaceScroll(None),
            "set-workspace-scroll" => Action::WorkspaceScroll(Some(match rest {
                "default" => None,
                v => Some(Scroll::parse(v).ok_or(format!("{name} needs horizontal, vertical, auto or default"))?),
            })),
            "toggle-workspace-floating" => Action::WorkspaceLayout(None),
            "set-workspace-layout" => Action::WorkspaceLayout(Some(match rest {
                "default" => None,
                v => Some(WindowLayout::parse(v).ok_or(format!("{name} needs scrolling, floating or default"))?),
            })),
            "fullscreen-window" => Action::FullscreenWindow,
            "toggle-windowed-fullscreen" => Action::WindowedFullscreen,
            "center-column" => Action::CenterColumn,
            "toggle-window-floating" => Action::ToggleFloating,
            "move-window-to-scratchpad" => Action::MoveToScratchpad(named()),
            "toggle-scratchpad" => Action::ToggleScratchpad(named()),
            "switch-focus-between-floating-and-tiling" => Action::SwitchFloatingFocus,
            "focus-workspace" => Action::FocusWorkspace(ws()?),
            "focus-workspace-down" => Action::FocusWorkspaceBy(1),
            "focus-workspace-up" => Action::FocusWorkspaceBy(-1),
            "move-column-to-workspace" => Action::MoveToWorkspace { to: ws()?, column: true },
            "move-window-to-workspace" => Action::MoveToWorkspace { to: ws()?, column: false },
            "move-column-to-workspace-down" => Action::MoveToWorkspaceBy { by: 1, column: true },
            "move-column-to-workspace-up" => Action::MoveToWorkspaceBy { by: -1, column: true },
            "move-window-to-workspace-down" => Action::MoveToWorkspaceBy { by: 1, column: false },
            "move-window-to-workspace-up" => Action::MoveToWorkspaceBy { by: -1, column: false },
            "focus-monitor-left" | "focus-monitor-previous" => Action::FocusMonitor(-1),
            "focus-monitor-right" | "focus-monitor-next" => Action::FocusMonitor(1),
            "move-column-to-monitor-left" | "move-column-to-monitor-previous" => Action::MoveColumnToMonitor(-1),
            "move-column-to-monitor-right" | "move-column-to-monitor-next" => Action::MoveColumnToMonitor(1),
            "show-hotkey-overlay" => Action::ShowHotkeyOverlay,
            "toggle-overview" => Action::Overview(None),
            "open-overview" => Action::Overview(Some(true)),
            "close-overview" => Action::Overview(Some(false)),
            "toggle-keyboard-shortcuts-inhibit" => Action::ToggleShortcutsInhibit,
            "keyboard-shortcuts-inhibit-on" => Action::ShortcutsInhibit(true),
            "keyboard-shortcuts-inhibit-off" => Action::ShortcutsInhibit(false),
            "power-off-monitors" => Action::PowerOffMonitors,
            "power-on-monitors" => Action::PowerOnMonitors,
            "reload-config" | "load-config-file" => Action::ReloadConfig,
            "change-vt" => Action::ChangeVt(num("a TTY's number")? as i32),
            "screenshot" => Action::Screenshot,
            "app-shortcut" => match rest.split_once(char::is_whitespace) {
                Some((app, id)) if !id.trim().is_empty() => Action::AppShortcut(app.to_string(), id.trim().to_string()),
                _ => return Err("app-shortcut needs an app's id and the shortcut's".into()),
            },
            "screenshot-screen" => Action::ScreenshotScreen((!rest.is_empty()).then(|| rest.to_string())),
            "screenshot-window" => Action::ScreenshotWindow((!rest.is_empty()).then(|| rest.to_string())),
            "switch-windows" => Action::SwitchWindows { back: false, app: false },
            "switch-windows-previous" => Action::SwitchWindows { back: true, app: false },
            "switch-app-windows" => Action::SwitchWindows { back: false, app: true },
            "switch-app-windows-previous" => Action::SwitchWindows { back: true, app: true },
            "zoom-in" => Action::Zoom(ZoomChange::In),
            "zoom-out" => Action::Zoom(ZoomChange::Out),
            "zoom-off" => Action::Zoom(ZoomChange::Off),
            "toggle-zoom" => Action::Zoom(ZoomChange::Toggle),
            "set-zoom" => Action::Zoom(ZoomChange::parse(&["set", rest]).map_err(|_| format!("{name} needs a number from 1 up"))?),
            _ => return Err(format!("no action called {name}")),
        })
    }

    /// What the keys panel calls it.
    pub fn label(&self) -> String {
        match self {
            Action::Spawn(c) => format!("Run {c}"),
            Action::Quit { .. } => "Leave Softcore".into(),
            Action::CloseWindow => "Close the window".into(),
            Action::Focus(d) => format!("Focus {}", dir_name(*d)),
            Action::FocusColumnFirst => "Focus the first column".into(),
            Action::FocusColumnLast => "Focus the last column".into(),
            Action::MoveColumn(d) => format!("Move {}", dir_name(*d)),
            Action::ConsumeOrExpel(d) => format!("Into or out of the column on the {}", dir_name(*d)),
            Action::SwitchPresetWidth => "Next column width".into(),
            Action::SetColumnWidth(WidthChange::By(b)) if *b < 0.0 => "Narrower column".into(),
            Action::SetColumnWidth(_) => "Wider column".into(),
            Action::SetWindowHeight(WidthChange::By(b)) if *b < 0.0 => "Shorter window".into(),
            Action::SetWindowHeight(_) => "Taller window".into(),
            Action::ResetWindowHeight => "Window as tall as there is room".into(),
            Action::MaximizeColumn => "Column as wide as the screen".into(),
            Action::WorkspaceScroll(None) => "This workspace scrolls the other way".into(),
            Action::WorkspaceScroll(Some(None)) => "This workspace scrolls as its display does".into(),
            Action::WorkspaceScroll(Some(Some(s))) => format!(
                "This workspace scrolls {}",
                match s {
                    Scroll::Horizontal => "sideways",
                    Scroll::Vertical => "up and down",
                    Scroll::Auto => "by the shape of its display",
                }
            ),
            Action::WorkspaceLayout(None) => "This workspace floats its windows, or scrolls them".into(),
            Action::WorkspaceLayout(Some(None)) => "This workspace places windows as its display does".into(),
            Action::WorkspaceLayout(Some(Some(WindowLayout::Scrolling))) => "This workspace puts windows in columns".into(),
            Action::WorkspaceLayout(Some(Some(WindowLayout::Floating))) => "This workspace floats every window".into(),
            Action::ToggleTabbed => "The windows of the column as tabs, or all showing".into(),
            Action::FullscreenWindow => "Full screen".into(),
            Action::WindowedFullscreen => "Full screen as the program sees it, in its place".into(),
            Action::CenterColumn => "Center the column".into(),
            Action::ToggleFloating => "Float the window, or put it back".into(),
            Action::MoveToScratchpad(None) => "Put the window away in the scratchpad".into(),
            Action::MoveToScratchpad(Some(n)) => format!("Put the window away in the {n} scratchpad"),
            Action::ToggleScratchpad(None) => "Show the scratchpad, or put it away".into(),
            Action::ToggleScratchpad(Some(n)) => format!("Show the {n} scratchpad, or put it away"),
            Action::SwitchFloatingFocus => "Between floating windows and columns".into(),
            Action::FocusWorkspace(w) => format!("Workspace {}", w.label()),
            Action::FocusWorkspaceBy(b) => format!("Workspace {}", if *b > 0 { "below" } else { "above" }),
            Action::MoveToWorkspace { to, .. } => format!("Move to workspace {}", to.label()),
            Action::MoveToWorkspaceBy { by, .. } => format!("Move to the workspace {}", if *by > 0 { "below" } else { "above" }),
            Action::FocusMonitor(b) => format!("{} display", if *b > 0 { "Next" } else { "Previous" }),
            Action::MoveColumnToMonitor(b) => format!("Move to the {} display", if *b > 0 { "next" } else { "previous" }),
            Action::ShowHotkeyOverlay => "Show these keys".into(),
            Action::Overview(None) => "Overview: every workspace at once".into(),
            Action::Overview(Some(true)) => "Open the overview".into(),
            Action::Overview(Some(false)) => "Close the overview".into(),
            Action::ToggleShortcutsInhibit => "Give this window every key, or take them back".into(),
            Action::ShortcutsInhibit(true) => "Give this window every key".into(),
            Action::ShortcutsInhibit(false) => "Take the keys back from this window".into(),
            Action::PowerOffMonitors => "Displays off".into(),
            Action::PowerOnMonitors => "Displays on".into(),
            Action::ReloadConfig => "Read the settings again".into(),
            Action::Screenshot => "Take a picture of part of the screen".into(),
            Action::AppShortcut(app, id) => format!("{id} in {app}"),
            Action::ScreenshotScreen(_) => "Take a picture of the screen".into(),
            Action::ScreenshotWindow(_) => "Take a picture of the window".into(),
            Action::ChangeVt(n) => format!("TTY {n}"),
            Action::SwitchWindows { app: false, back: false } => "Next window on this workspace".into(),
            Action::SwitchWindows { app: false, back: true } => "Previous window on this workspace".into(),
            Action::SwitchWindows { app: true, back: false } => "Next window of this app".into(),
            Action::SwitchWindows { app: true, back: true } => "Previous window of this app".into(),
            Action::Zoom(ZoomChange::In) => "Zoom in".into(),
            Action::Zoom(ZoomChange::Out) => "Zoom out".into(),
            Action::Zoom(ZoomChange::Off) => "Zoom off".into(),
            Action::Zoom(ZoomChange::Toggle) => "Zoom on or off".into(),
            Action::Zoom(ZoomChange::To(n)) => format!("Zoom to {n}×"),
        }
    }
}

fn dir_name(d: Dir) -> &'static str {
    match d {
        Dir::Left => "left",
        Dir::Right => "right",
        Dir::Up => "up",
        Dir::Down => "down",
    }
}

fn parse_width(name: &str, t: &str) -> Result<WidthChange, String> {
    let bad = || format!("{name} needs a size like 50%, +10% or -10%, not {t:?}");
    let pct = t.strip_suffix('%').ok_or_else(bad)?;
    let v: f64 = pct.parse().map_err(|_| bad())?;
    Ok(if pct.starts_with('+') || pct.starts_with('-') { WidthChange::By(v / 100.0) } else { WidthChange::To(v / 100.0) })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Mods {
    /// The window-manager key: Super on a real screen, Alt in a window (see `mod_key`).
    pub modkey: bool,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub logo: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bind {
    pub mods: Mods,
    /// The key's xkb name, lower case ("return", "left", "xf86audiomute").
    pub key: String,
    /// As written, for the keys panel.
    pub shown: String,
    pub action: Action,
    /// Works while the screen is locked.
    pub locked: bool,
    /// What the keys panel says it does, in place of the action's own words. Empty: left
    /// out of the panel.
    pub title: Option<String>,
    /// The keys pressed after the first, one at a time, for a chord: `Mod+G,T` is Mod+G and
    /// then T. Empty for a plain binding.
    pub then: Vec<(Mods, String)>,
}

/// `Mod+G,T,2` into its keys, in the order they are pressed.
pub fn parse_keys(text: &str) -> Result<Vec<(Mods, String)>, String> {
    text.split(',').map(parse_combo).collect()
}

/// The one spelling of a run of keys.
pub fn keys_id(keys: &[(Mods, String)]) -> String {
    keys.iter().map(|(m, k)| m.combo(k)).collect::<Vec<_>>().join(",")
}

impl Bind {
    /// Every key of the binding, the first included.
    pub fn keys(&self) -> Vec<(Mods, String)> {
        std::iter::once((self.mods, self.key.clone())).chain(self.then.iter().cloned()).collect()
    }
}

/// The key a bare `Super` binds: Super pressed and let go on its own, with nothing in between.
pub const SUPER_TAP: &str = "super";

/// Whether a binding's key is Super tapped alone (`Super`, or one side's `Super_L`/`Super_R`),
/// which runs when it's let go rather than pressed.
pub fn is_tap(key: &str) -> bool {
    matches!(key, SUPER_TAP | "super_l" | "super_r")
}

/// `Mod+Shift+Q` into its parts. `Super` alone is Super tapped on its own (`SUPER_TAP`).
pub fn parse_combo(text: &str) -> Result<(Mods, String), String> {
    if matches!(text.trim().to_ascii_lowercase().as_str(), "super" | "win" | "logo") {
        return Ok((Mods::default(), SUPER_TAP.to_string()));
    }
    let mut mods = Mods::default();
    let mut key = None;
    for part in text.split('+').map(str::trim) {
        match part.to_ascii_lowercase().as_str() {
            "mod" => mods.modkey = true,
            "ctrl" | "control" => mods.ctrl = true,
            "shift" => mods.shift = true,
            "alt" => mods.alt = true,
            "super" | "win" | "logo" => mods.logo = true,
            "" => return Err(format!("{text:?} isn't a key")),
            k => key = Some(k.to_string()),
        }
    }
    key.map(|k| (mods, k)).ok_or(format!("{text:?} names no key"))
}

/// A binding from its keys and what follows them.
pub fn parse_bind(combo: &str, action: &str) -> Result<Bind, String> {
    let mut keys = parse_keys(combo)?;
    let (mods, key) = keys.remove(0);
    let mut action = action.trim();
    let mut locked = false;
    let mut title = None;
    // What may stand before the action, in either order.
    loop {
        if let Some(a) = action.strip_prefix("allow-when-locked ") {
            locked = true;
            action = a.trim();
        } else if let Some(a) = action.strip_prefix("title=\"") {
            let (t, rest) = a.split_once('"').ok_or("a title needs a closing quote")?;
            title = Some(t.trim().to_string());
            action = rest.trim();
        } else {
            break;
        }
    }
    Ok(Bind { mods, key, shown: combo.split(',').map(str::trim).collect::<Vec<_>>().join(", "), action: Action::parse(action)?, locked, title, then: keys })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModKey {
    /// Super on a real screen, Alt when Softcore runs in a window of another desktop (whose
    /// own Super bindings would get there first).
    Auto,
    Super,
    Alt,
}

/// A display's settings: `output.NAME=mode=2560x1440@59.951 scale=1 position=0,0 vrr=on`, or
/// `output.NAME=off`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct OutputRule {
    pub name: String,
    pub off: bool,
    /// Width, height and, when given, the refresh rate in mHz.
    pub mode: Option<(i32, i32, Option<i32>)>,
    pub scale: Option<f64>,
    pub position: Option<(i32, i32)>,
    /// Turned by 0, 90, 180 or 270 degrees, and mirrored. None: as it is.
    pub transform: Option<(u32, bool)>,
    /// Which way this display's windows scroll. None: as the `scroll` setting says.
    pub scroll: Option<Scroll>,
    /// How this display's workspaces place their windows. None: as the `layout` setting says.
    pub layout: Option<WindowLayout>,
    /// Variable refresh rate. None: off.
    pub vrr: Option<Vrr>,
    /// Whether a game that asks to tear (tearing-control) may, while it has the whole display.
    pub tearing: bool,
    /// HDR: shown in BT.2100 PQ, when the display and the GPU can. None: off.
    pub hdr: Option<bool>,
    /// A color profile (ICC) made for this display, applied to everything on it.
    pub icc: Option<String>,
    /// How bright SDR white is on it while it shows HDR, in cd/m². None: as `sdr_white` says.
    pub sdr_white: Option<f64>,
}

/// When a display's refresh rate follows what is drawn (VRR, FreeSync, Adaptive-Sync).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Vrr {
    #[default]
    Off,
    On,
    /// Only while a window has the whole display.
    Fullscreen,
}

impl Vrr {
    pub fn parse(v: &str) -> Option<Vrr> {
        match v {
            "off" | "false" => Some(Vrr::Off),
            "on" | "true" => Some(Vrr::On),
            "fullscreen" => Some(Vrr::Fullscreen),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Vrr::Off => "off",
            Vrr::On => "on",
            Vrr::Fullscreen => "fullscreen",
        }
    }
}

/// A display's line: its name, and what follows it.
pub fn parse_output(name: &str, value: &str) -> Result<OutputRule, String> {
    parse_output_onto(None, name, value)
}

/// A display's line read over an earlier one for the same display: what it names is changed,
/// the rest is kept. A line says whether the display is on, so one without `off` turns it on.
pub fn parse_output_onto(before: Option<OutputRule>, name: &str, value: &str) -> Result<OutputRule, String> {
    let mut r = before.unwrap_or_default();
    r.name = name.to_string();
    r.off = false;
    let words = rules::words(value).map_err(|e| format!("output.{name}={value}: {e}"))?;
    for p in words.iter().map(String::as_str) {
        let bad = || format!("output.{name}={value}: couldn't read {p:?}");
        match p.split_once('=') {
            None if p == "off" => r.off = true,
            Some(("mode", m)) => {
                let (size, hz) = m.split_once('@').map(|(s, h)| (s, Some(h))).unwrap_or((m, None));
                let (w, h) = size.split_once('x').ok_or_else(bad)?;
                let hz = match hz {
                    Some(h) => Some((h.parse::<f64>().map_err(|_| bad())? * 1000.0).round() as i32),
                    None => None,
                };
                r.mode = Some((w.parse().map_err(|_| bad())?, h.parse().map_err(|_| bad())?, hz));
            }
            Some(("scale", s)) => r.scale = Some(s.parse::<f64>().ok().filter(|s| (0.5..=4.0).contains(s)).ok_or_else(bad)?),
            Some(("position", s)) => {
                let (x, y) = s.split_once(',').ok_or_else(bad)?;
                r.position = Some((x.parse().map_err(|_| bad())?, y.parse().map_err(|_| bad())?));
            }
            // normal, 90, 180, 270, flipped, flipped-90, flipped-180, flipped-270.
            Some(("transform", t)) => {
                let (flip, turn) = match t.strip_prefix("flipped") {
                    Some(rest) => (true, rest.trim_start_matches('-')),
                    None => (false, t),
                };
                let turn = match turn {
                    "" | "normal" => 0,
                    "90" => 90,
                    "180" => 180,
                    "270" => 270,
                    _ => return Err(bad()),
                };
                r.transform = Some((turn, flip));
            }
            Some(("scroll", v)) => r.scroll = Some(Scroll::parse(v).ok_or_else(bad)?),
            Some(("layout", v)) => r.layout = Some(WindowLayout::parse(v).ok_or_else(bad)?),
            Some(("vrr", v)) => r.vrr = Some(Vrr::parse(v).ok_or_else(bad)?),
            Some(("tearing", "on" | "true")) => r.tearing = true,
            Some(("tearing", "off" | "false")) => r.tearing = false,
            Some(("hdr", "on" | "true")) => r.hdr = Some(true),
            Some(("hdr", "off" | "false")) => r.hdr = Some(false),
            Some(("icc", "")) => r.icc = None,
            Some(("icc", path)) => r.icc = Some(path.to_string()),
            Some(("sdr-white", v)) => r.sdr_white = Some(v.parse::<f64>().ok().filter(|v| (80.0..=600.0).contains(v)).ok_or_else(bad)?),
            _ => return Err(bad()),
        }
    }
    Ok(r)
}

impl Mods {
    /// The one spelling of a key combination, so `mod+shift+q` and `Shift+Mod+Q` are the
    /// same binding: `Mod+Ctrl+Shift+Alt+Super+key`.
    pub fn combo(&self, key: &str) -> String {
        let mut out = String::new();
        for (on, name) in [(self.modkey, "Mod"), (self.ctrl, "Ctrl"), (self.shift, "Shift"), (self.alt, "Alt"), (self.logo, "Super")] {
            if on {
                out.push_str(name);
                out.push('+');
            }
        }
        out.push_str(key);
        out
    }
}

/// The bindings Softcore starts with, as `KEYS ACTION` lines. `default_binds=false` drops
/// them; a `bind.KEYS` line replaces one, and an empty one (`bind.Mod+E=`) removes it.
pub const DEFAULT_BINDS: &str = "\
Mod+Return title=\"Open Rivet Terminal\" spawn rivet-terminal
Mod+Space title=\"Open the launcher\" spawn rivet-shell msg launcher
Mod+E title=\"Open Rivet Files\" spawn rivet-files
Mod+Q close-window
Mod+Left focus-column-left
Mod+Right focus-column-right
Mod+Up focus-window-up
Mod+Down focus-window-down
Mod+H focus-column-left
Mod+L focus-column-right
Mod+K focus-window-up
Mod+J focus-window-down
Mod+Home focus-column-first
Mod+End focus-column-last
Mod+Shift+Left move-column-left
Mod+Shift+Right move-column-right
Mod+Shift+Up move-window-up
Mod+Shift+Down move-window-down
Mod+Shift+H move-column-left
Mod+Shift+L move-column-right
Mod+Shift+K move-window-up
Mod+Shift+J move-window-down
Mod+BracketLeft consume-or-expel-window-left
Mod+BracketRight consume-or-expel-window-right
Mod+R switch-preset-column-width
Mod+Minus set-column-width -10%
Mod+Equal set-column-width +10%
Mod+Shift+Minus set-window-height -10%
Mod+Shift+Equal set-window-height +10%
Mod+Ctrl+R reset-window-height
Mod+F maximize-column
Mod+W toggle-column-tabbed-display
Mod+Shift+W toggle-workspace-scroll
Mod+Ctrl+V toggle-workspace-floating
Mod+Shift+F fullscreen-window
Mod+Ctrl+Shift+F toggle-windowed-fullscreen
Mod+C center-column
Mod+V toggle-window-floating
Mod+Shift+V switch-focus-between-floating-and-tiling
Mod+grave toggle-scratchpad
Mod+O toggle-overview
Super+Tab switch-windows
Super+Shift+Tab switch-windows-previous
Mod+Shift+grave move-window-to-scratchpad
Alt+grave switch-app-windows
Alt+Shift+grave switch-app-windows-previous
Mod+Page_Down focus-workspace-down
Mod+Page_Up focus-workspace-up
Mod+U focus-workspace-down
Mod+I focus-workspace-up
Mod+Ctrl+Page_Down move-column-to-workspace-down
Mod+Ctrl+Page_Up move-column-to-workspace-up
Mod+1 focus-workspace 1
Mod+2 focus-workspace 2
Mod+3 focus-workspace 3
Mod+4 focus-workspace 4
Mod+5 focus-workspace 5
Mod+6 focus-workspace 6
Mod+7 focus-workspace 7
Mod+8 focus-workspace 8
Mod+9 focus-workspace 9
Mod+Ctrl+1 move-column-to-workspace 1
Mod+Ctrl+2 move-column-to-workspace 2
Mod+Ctrl+3 move-column-to-workspace 3
Mod+Ctrl+4 move-column-to-workspace 4
Mod+Ctrl+5 move-column-to-workspace 5
Mod+Ctrl+6 move-column-to-workspace 6
Mod+Ctrl+7 move-column-to-workspace 7
Mod+Ctrl+8 move-column-to-workspace 8
Mod+Ctrl+9 move-column-to-workspace 9
Mod+Ctrl+Left focus-monitor-left
Mod+Ctrl+Right focus-monitor-right
Mod+Shift+Ctrl+Left move-column-to-monitor-left
Mod+Shift+Ctrl+Right move-column-to-monitor-right
Mod+Shift+Slash show-hotkey-overlay
Mod+Shift+Escape toggle-keyboard-shortcuts-inhibit
Mod+Shift+E quit
Mod+Alt+8 toggle-zoom
Mod+Alt+Equal zoom-in
Mod+Alt+Minus zoom-out
Mod+Alt+K title=\"Show or hide the on-screen keyboard\" spawn rivet-shell msg osk
Print screenshot
Mod+S screenshot
Ctrl+Print screenshot-screen
Alt+Print screenshot-window
Mod+Escape allow-when-locked title=\"Lock the screen\" spawn rivet-shell msg lock
XF86AudioRaiseVolume allow-when-locked spawn rivet-shell msg volume up
XF86AudioLowerVolume allow-when-locked spawn rivet-shell msg volume down
XF86AudioMute allow-when-locked spawn rivet-shell msg volume mute
XF86AudioMicMute allow-when-locked spawn rivet-shell msg mic mute
XF86MonBrightnessUp allow-when-locked spawn rivet-shell msg brightness up
XF86MonBrightnessDown allow-when-locked spawn rivet-shell msg brightness down
XF86AudioPlay allow-when-locked spawn rivet-shell msg media play-pause
XF86AudioNext allow-when-locked spawn rivet-shell msg media next
XF86AudioPrev allow-when-locked spawn rivet-shell msg media previous
";

pub fn parse_color(v: &str) -> Option<[u8; 3]> {
    let h = v.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(h, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn rivet_calc_floats_unless_a_rule_tiles_it() {
        assert_eq!(Config::from_text("").window_rule("rivet-calc", "").floating, Some(true));
        assert_eq!(Config::from_text("rule.calc=app-id=rivet-calc tiled\n").window_rule("rivet-calc", "").floating, Some(false));
        assert_eq!(Config::from_text("rule.all=app-id=* tiled\n").window_rule("rivet-calc", "").floating, Some(false), "a rule for every window wins too");
        for other in ["rivet-calculator", "rivet-calc-x", "Rivet-Calc", "rivet-files", ""] {
            assert_eq!(Config::from_text("").window_rule(other, "Rivet Calc").floating, None, "{other} floats only as it asks");
        }
    }

    #[test]
    fn scroll_and_layout_names_read_back() {
        for s in [Scroll::Horizontal, Scroll::Vertical, Scroll::Auto] {
            assert_eq!(Scroll::parse(s.name()), Some(s));
        }
        for l in [WindowLayout::Scrolling, WindowLayout::Floating] {
            assert_eq!(WindowLayout::parse(l.name()), Some(l));
        }
    }

    #[test]
    fn border_styles_and_the_sweep_read_from_the_file_and_rules() {
        for (i, name) in BorderStyle::NAMES.iter().enumerate() {
            assert_eq!(BorderStyle::parse(name).map(|s| s as usize), Some(i));
            assert_eq!(BorderStyle::parse(name).unwrap().name(), *name);
        }
        let d = Config::default();
        assert_eq!((d.border_style, d.border_style_inactive, d.border_sweep), (BorderStyle::Solid, BorderStyle::Solid, Sweep::Off), "every effect starts off");
        let c = Config::from_text("border_style=turning\nborder_style_inactive=glow\nborder_sweep=loop\nrule.term=app-id=foot border-style=double border-style-inactive=solid sweep=off\n");
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        assert_eq!((c.border_style, c.border_style_inactive, c.border_sweep), (BorderStyle::Turning, BorderStyle::Glow, Sweep::Loop));
        let r = c.window_rule("foot", "");
        assert_eq!((r.border_style, r.border_style_inactive, r.sweep), (Some(BorderStyle::Double), Some(BorderStyle::Solid), Some(Sweep::Off)));
        assert_eq!(c.window_rule("other", "").border_style, None);
        assert!(!Config::from_text("border_style=wavy\n").errors.is_empty());
        assert!(!Config::from_text("rule.x=app-id=x sweep=always\n").errors.is_empty());
        assert_eq!(Config::default().wobbly, Wobbly::Off);
        assert_eq!(Config::from_text("wobbly=bouncy\n").wobbly, Wobbly::Bouncy);
        assert_eq!(Config::default().layout.spring_strength, SpringStrength::Medium);
        assert_eq!(Config::from_text("spring_strength=bouncy\n").layout.spring_strength, SpringStrength::Bouncy);
    }

    #[test]
    fn window_effects_read_from_the_file_and_rules() {
        for (i, name) in WindowEffect::NAMES.iter().enumerate() {
            assert_eq!(WindowEffect::parse(name).map(|e| e as usize), Some(i));
            assert_eq!(WindowEffect::parse(name).unwrap().name(), *name);
        }
        let d = Config::default();
        assert_eq!((d.open_effect, d.close_effect, d.minimize_effect), (WindowEffect::Default, WindowEffect::Default, WindowEffect::Default));
        let c = Config::from_text("open_effect=burn\nclose_effect=vaporize\nminimize_effect=melt\nrule.t=app-id=foot open-effect=fade close-effect=default minimize-effect=burn\n");
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        assert_eq!((c.open_effect, c.close_effect, c.minimize_effect), (WindowEffect::Burn, WindowEffect::Vaporize, WindowEffect::Melt));
        let r = c.window_rule("foot", "");
        assert_eq!((r.open_effect, r.close_effect, r.minimize_effect), (Some(WindowEffect::Fade), Some(WindowEffect::Default), Some(WindowEffect::Burn)));
        assert!(!Config::from_text("close_effect=explode\n").errors.is_empty());
    }

    #[test]
    fn the_retro_outline_can_be_turned_off() {
        assert!(Config::default().retro_outline);
        assert!(!Config::from_text("retro_outline=false\n").retro_outline);
    }

    #[test]
    fn the_schema_is_the_defaults() {
        let c = Config::default();
        for s in SETTINGS {
            assert_eq!(c.value(s.key), Some(s.default), "{}", s.key);
            assert!(check(s, s.default).is_ok(), "{}", s.key);
        }
        assert_eq!((c.layout.gaps, c.layout.gaps_out, c.layout.border), (12, 12, 3));
        // Rivet Shell's, so a new desktop has one accent.
        assert_eq!(c.accent, [0xe6, 0x61, 0x00]);
        assert!(c.binds.len() > 50 && c.errors.is_empty());
        let tab = |keys: &str| c.binds.iter().find(|b| b.shown == keys).map(|b| b.action.clone());
        assert_eq!(tab("Super+Tab"), Some(Action::SwitchWindows { back: false, app: false }));
        assert_eq!(tab("Super+Shift+Tab"), Some(Action::SwitchWindows { back: true, app: false }));
        assert_eq!(tab("Alt+grave"), Some(Action::SwitchWindows { back: false, app: true }));
        assert_eq!(tab("Alt+Shift+grave"), Some(Action::SwitchWindows { back: true, app: true }));
        // Ctrl+Tab is the apps' own, for their tabs.
        assert_eq!(tab("Ctrl+Tab"), None);
    }

    #[test]
    fn reads_values_and_reports_bad_ones() {
        let c = Config::from_text("# look\ngaps=8\nborder=2\nradius=10\nborder_active=#e66100\nfuture_key=1\ncolumn_widths=0.5, 0.25\ntheme=dark\n");
        assert_eq!((c.layout.gaps, c.layout.gaps_out, c.layout.border, c.radius), (8, 8, 2, Some(10)));
        assert_eq!((c.border_active, c.theme), (Some([0xe6, 0x61, 0x00]), Theme::Dark));
        assert_eq!(c.layout.presets, vec![0.25, 0.5]);
        assert!(c.errors.is_empty());
        // The edges can be set apart, in either order.
        assert_eq!(Config::from_text("gaps_out=20\ngaps=6\n").layout.gaps_out, 20);
        let bad = Config::from_text("gaps=many\nborder=4\nbind.Mod+T=fly\nnonsense\ntheme=purple\n");
        assert_eq!((bad.layout.border, bad.layout.gaps, bad.errors.len()), (4, 12, 4));
        assert!(bad.errors[0].contains("a whole number from 0 to 200"));
    }

    #[test]
    fn a_display_says_when_its_refresh_rate_follows_the_picture() {
        let c = Config::from_text("output.DP-1=vrr=on\noutput.DP-2=mode=2560x1440@165 vrr=fullscreen\noutput.HDMI-A-1=vrr=off\noutput.DP-3=vrr=sometimes\n");
        let vrr = |n: &str| c.outputs.iter().find(|o| o.name == n).and_then(|o| o.vrr);
        assert_eq!((vrr("DP-1"), vrr("DP-2"), vrr("HDMI-A-1")), (Some(Vrr::On), Some(Vrr::Fullscreen), Some(Vrr::Off)));
        assert!(vrr("DP-3").is_none() && c.errors.len() == 1);
    }

    #[test]
    fn a_display_lets_games_tear_only_when_its_line_says_so() {
        let c = Config::from_text("output.DP-1=tearing=on vrr=fullscreen\noutput.DP-2=tearing=off\noutput.DP-3=scale=2\noutput.DP-4=tearing=maybe\n");
        let tearing = |n: &str| c.outputs.iter().find(|o| o.name == n).map(|o| o.tearing);
        assert_eq!((tearing("DP-1"), tearing("DP-2"), tearing("DP-3"), tearing("DP-4")), (Some(true), Some(false), Some(false), None));
        assert_eq!(c.errors.len(), 1);
    }

    #[test]
    fn a_display_has_hdr_a_color_profile_and_its_own_sdr_white() {
        let c = Config::from_text("output.DP-1=hdr=on sdr-white=240 icc=\"/home/me/My Profiles/u27.icc\"\noutput.DP-2=hdr=off icc=~/dell.icc\noutput.DP-3=scale=2\noutput.DP-4=sdr-white=5000\nsdr_white=180\n");
        let o = |n: &str| c.outputs.iter().find(|o| o.name == n).cloned();
        let one = o("DP-1").unwrap();
        assert_eq!((one.hdr, one.sdr_white, one.icc.as_deref()), (Some(true), Some(240.0), Some("/home/me/My Profiles/u27.icc")));
        let two = o("DP-2").unwrap();
        assert_eq!((two.hdr, two.icc.as_deref()), (Some(false), Some("~/dell.icc")));
        let three = o("DP-3").unwrap();
        assert_eq!((three.hdr, three.icc, three.sdr_white), (None, None, None));
        assert!(o("DP-4").is_none() && c.errors.len() == 1);
        assert_eq!((c.sdr_white, Config::from_text("").sdr_white), (180.0, 203.0));
    }

    #[test]
    fn input_settings_out_of_range_are_refused() {
        let c = Config::from_text("mouse_speed=5\ntouchpad_speed=NaN\nscroll_speed=0\nmouse_accel=fast\nclick_method=corners\nscroll_method=circle\nmouse_natural_scroll=yes\nnumlock=maybe\n");
        let d = Config::default();
        assert_eq!((c.mouse_speed, c.touchpad_speed, c.scroll_speed), (d.mouse_speed, d.touchpad_speed, d.scroll_speed));
        assert_eq!((c.mouse_accel, c.click_method, c.edge_scroll, c.mouse_natural_scroll, c.numlock), (d.mouse_accel, d.click_method, d.edge_scroll, d.mouse_natural_scroll, d.numlock));
        assert_eq!(c.errors.len(), 8, "{:?}", c.errors);
        let c = Config::from_text("mouse_speed=-0.5\nscroll_speed=2\nmouse_accel=flat\nclick_method=fingers\nscroll_method=edge\nmouse_natural_scroll=off\n");
        assert_eq!((c.mouse_speed, c.scroll_speed, c.mouse_accel, c.click_method, c.edge_scroll, c.mouse_natural_scroll), (-0.5, 2.0, Some(Accel::Flat), ClickBy::Fingers, true, Some(false)));
    }

    #[test]
    fn a_later_line_for_a_display_keeps_what_it_doesnt_name() {
        // Rivet Shell's Displays page writes resolution and place; HDR and VRR set by hand stay.
        let c = Config::from_text("output.DP-1=hdr=on vrr=on tearing=on icc=/p.icc scale=2\noutput.DP-1=mode=2560x1440@144 scale=1.5 position=0,0 transform=normal\noutput.DP-1=sdr-white=9\n");
        let o = c.outputs.iter().find(|o| o.name == "DP-1").unwrap();
        assert_eq!((o.hdr, o.vrr, o.tearing, o.icc.as_deref(), o.scale, o.mode), (Some(true), Some(Vrr::On), true, Some("/p.icc"), Some(1.5), Some((2560, 1440, Some(144000)))));
        // A line says whether the display is on.
        let c = Config::from_text("output.DP-1=off\noutput.DP-1=scale=1\noutput.DP-2=scale=1\noutput.DP-2=off\n");
        let off = |n: &str| c.outputs.iter().find(|o| o.name == n).map(|o| o.off);
        assert_eq!((off("DP-1"), off("DP-2"), c.outputs.len()), (Some(false), Some(true), 2));
    }

    #[test]
    fn bindings_outputs_and_env_are_keyed() {
        let c = Config::from_text("bind.Mod+Q=spawn foot\nbind.mod+e=\nbind.Shift+Mod+T=allow-when-locked spawn true\noutput.DP-5=mode=2560x1440@59.951 scale=1.5 position=2560,0\noutput.eDP-1=off\nenv.A=1\nenv.A=2\nspawn=rivet-shell\n");
        let q: Vec<&Bind> = c.binds.iter().filter(|b| b.key == "q").collect();
        assert_eq!((q.len(), &q[0].action), (1, &Action::Spawn("foot".into())));
        assert!(!c.binds.iter().any(|b| b.key == "e" && !b.mods.shift));
        assert!(c.binds.last().unwrap().locked && c.binds.last().unwrap().mods.shift);
        assert_eq!((c.outputs[0].mode, c.outputs[0].scale, c.outputs[0].position), (Some((2560, 1440, Some(59951))), Some(1.5), Some((2560, 0))));
        assert!(c.outputs[1].off);
        assert_eq!((c.env.clone(), c.spawn.clone()), (vec![("A".to_string(), "2".to_string())], vec!["rivet-shell".to_string()]));
        // A title of its own for the keys panel, before or after allow-when-locked.
        let t = Config::from_text("bind.Mod+T=title=\"Terminal\" spawn foot\nbind.Mod+B=allow-when-locked title=\"\" spawn x\nbind.Mod+N=title=\"oops spawn x\n");
        let b = |k: &str| t.binds.iter().find(|b| b.key == k).cloned();
        assert_eq!(b("t").map(|b| (b.title, b.action)), Some((Some("Terminal".into()), Action::Spawn("foot".into()))));
        assert_eq!(b("b").map(|b| (b.title, b.locked)), Some((Some(String::new()), true)));
        assert!(b("n").is_none() && t.errors.len() == 1);
        // Wherever default_binds=false stands, the file's own bindings stay.
        let only = Config::from_text("bind.Mod+T=spawn foot\ndefault_binds=false\n");
        assert_eq!(only.binds.len(), 1);
    }

    #[test]
    fn rules_chords_and_names_are_keyed() {
        let c = Config::from_text(
            "rule.a=app-id=mpv floating opacity=0.5\nrule.b=title=*film* opacity=1\nrule.a=app-id=mpv tiled\nworkspace.chat=scroll=vertical layout=floating\nscratchpad.term=app-id=scratch command=foot\nlayer.rivet-*=opacity=0.8\nblur_layers=rivet-panel\nbind.Mod+G,T=spawn foot\nbind.mod+g, shift+w=title=\"Web\" spawn firefox\nchord.Mod+G=Go to\nrule.bad=sideways\n",
        );
        assert_eq!(c.errors.len(), 1, "{:?}", c.errors);
        // A line written again replaces the first, and later lines lie over earlier ones.
        let r = c.window_rule("mpv", "a film");
        assert_eq!((c.rules.len(), r.floating, r.opacity), (2, Some(false), Some(1.0)));
        assert_eq!(c.window_rule("scratch", "").scratchpad.as_deref(), Some("term"));
        assert_eq!(c.window_rule("foot", ""), WindowRule::default());
        assert_eq!((c.workspaces[0].name.as_str(), c.workspaces[0].scroll, c.workspaces[0].layout), ("chat", Some(Scroll::Vertical), Some(WindowLayout::Floating)));
        let l = c.layer_rule("rivet-panel");
        assert_eq!((l.opacity, l.blur, c.layer_rule("other").opacity), (Some(0.8), Some(true), None));
        // A chord is its first keys and the ones after.
        let chords: Vec<&Bind> = c.binds.iter().filter(|b| !b.then.is_empty()).collect();
        assert_eq!(chords.len(), 2);
        assert_eq!((chords[0].key.as_str(), chords[0].then[0].1.as_str(), chords[0].shown.as_str()), ("g", "t", "Mod+G, T"));
        assert!(chords[1].then[0].0.shift && chords[1].title.as_deref() == Some("Web"));
        assert_eq!(c.chords[0].1, "Go to");
        // The plain binding on the same first keys is still there for whoever wants it.
        assert!(Config::default().binds.iter().all(|b| b.then.is_empty()));
    }

    #[test]
    fn gestures_read_and_touchscreens_find_their_display() {
        let d = Config::default();
        assert!(d.gestures && !d.gesture_up_down_overview && d.gesture_speed == 1.0 && d.touch_gestures && d.touch_clicks && d.inputs.is_empty());
        let c = Config::from_text("gestures=off\ngesture_up_down=overview\ngesture_speed=1.5\ntouch_clicks=false\ninput.ELAN Touchscreen=output=eDP-1\ninput.*Wacom*=output=DP-2\ninput.*Wacom*Pen*=output=HDMI-A-1\ninput.bad=sideways\n");
        assert_eq!(c.errors.len(), 1, "{:?}", c.errors);
        assert!(!c.gestures && c.gesture_up_down_overview && c.gesture_speed == 1.5 && c.touch_gestures && !c.touch_clicks);
        assert_eq!(c.input_output("elan touchscreen"), Some("eDP-1"));
        // The last line that fits wins.
        assert_eq!((c.input_output("Wacom Intuos Pro M Pen"), c.input_output("Wacom Intuos Pro M Pad")), (Some("HDMI-A-1"), Some("DP-2")));
        assert_eq!(c.input_output("Some Mouse"), None);
        assert_eq!(Config::from_text("gesture_up_down=sideways\n").errors.len(), 1);
    }

    #[test]
    fn edges_pens_and_the_display_for_every_touchscreen_read() {
        let d = Config::default();
        assert_eq!((d.touch_edge_top, d.touch_edge_bottom, d.pen_buttons), (EdgeSwipe::Overview, EdgeSwipe::Launcher, [Some(0x111), Some(0x112)]));
        assert_eq!((d.device_output("Any Touchscreen", false), d.device_output("Any Pen", true)), (None, None));
        let c = Config::from_text("touch_edge_top=nothing\ntouch_edge_bottom=overview\ntouch_output=eDP-1\npen_output=DP-2\npen_button_1=middle\npen_button_2=nothing\ninput.*Wacom*=output=HDMI-A-1\n");
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        assert_eq!((c.touch_edge_top, c.touch_edge_bottom, c.pen_buttons), (EdgeSwipe::Nothing, EdgeSwipe::Overview, [Some(0x112), None]));
        // A device's own line first, then the display for them all.
        assert_eq!((c.device_output("ELAN Touchscreen", false), c.device_output("Huion Pen", true), c.device_output("Wacom One Pen", true)), (Some("eDP-1"), Some("DP-2"), Some("HDMI-A-1")));
        assert_eq!(Config::from_text("pen_button_1=left\ntouch_edge_top=sideways\n").errors.len(), 2);
    }

    #[test]
    fn access_keys_read() {
        let d = Config::default();
        assert!(!d.sticky_keys && !d.slow_keys && !d.bounce_keys && d.slow_keys_delay == 300 && d.bounce_keys_delay == 300);
        let c = Config::from_text("sticky_keys=true\nslow_keys=on\nslow_keys_delay=500\nbounce_keys=yes\nbounce_keys_delay=150\n");
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        assert!(c.sticky_keys && c.slow_keys && c.bounce_keys && c.slow_keys_delay == 500 && c.bounce_keys_delay == 150);
        assert_eq!(Config::from_text("slow_keys_delay=10\nbounce_keys_delay=9000\nsticky_keys=maybe\n").errors.len(), 3);
    }

    #[test]
    fn super_alone_is_a_tap() {
        assert_eq!(parse_combo("Super"), Ok((Mods::default(), SUPER_TAP.to_string())));
        assert_eq!(parse_combo("Super+E"), Ok((Mods { logo: true, ..Default::default() }, "e".to_string())));
        let c = Config::from_text("bind.Super=spawn rivet-shell msg plugin start-menu\n");
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        assert!(c.binds.iter().any(|b| is_tap(&b.key) && b.mods == Mods::default()));
        assert!(is_tap("super_l") && !is_tap("e"));
    }

    #[test]
    fn actions_parse() {
        assert_eq!(Action::parse("focus-workspace 3"), Ok(Action::FocusWorkspace(WorkspaceRef::Index(2))));
        assert_eq!(Action::parse("move-column-to-workspace chat"), Ok(Action::MoveToWorkspace { to: WorkspaceRef::Name("chat".into()), column: true }));
        assert_eq!(Action::parse("toggle-scratchpad term"), Ok(Action::ToggleScratchpad(Some("term".into()))));
        assert_eq!(Action::parse("set-column-width -10%"), Ok(Action::SetColumnWidth(WidthChange::By(-0.1))));
        assert_eq!(Action::parse("quit --skip-confirmation"), Ok(Action::Quit { confirm: false }));
        assert!(Action::parse("focus-workspace").is_err());
        assert_eq!(Action::parse("toggle-zoom"), Ok(Action::Zoom(ZoomChange::Toggle)));
        assert_eq!(Action::parse("set-zoom 2.5"), Ok(Action::Zoom(ZoomChange::To(2.5))));
        assert!(Action::parse("set-zoom 0.5").is_err() && Action::parse("set-zoom").is_err());
    }

    #[test]
    fn zoom_words_parse() {
        assert_eq!(ZoomChange::parse(&["in"]), Ok(ZoomChange::In));
        assert_eq!(ZoomChange::parse(&["out"]), Ok(ZoomChange::Out));
        assert_eq!(ZoomChange::parse(&["off"]), Ok(ZoomChange::Off));
        assert_eq!(ZoomChange::parse(&["toggle"]), Ok(ZoomChange::Toggle));
        assert_eq!(ZoomChange::parse(&["set", "2"]), Ok(ZoomChange::To(2.0)));
        for bad in [&["set", "0.9"][..], &["set", "big"], &["set", "NaN"], &["sideways"], &[]] {
            assert!(ZoomChange::parse(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn zoom_settings_read() {
        let d = Config::default();
        assert!(d.zoom_follows_pointer && d.zoom_follows_focus && d.zoom_step == 0.5 && d.zoom_max == 8.0);
        let c = Config::from_text("zoom_follows=pointer\nzoom_step=1\nzoom_max=4\n");
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        assert!(c.zoom_follows_pointer && !c.zoom_follows_focus && c.zoom_step == 1.0 && c.zoom_max == 4.0);
        let f = Config::from_text("zoom_follows=focus\n");
        assert!(!f.zoom_follows_pointer && f.zoom_follows_focus);
        assert_eq!(Config::from_text("zoom_follows=eyes\nzoom_max=100\nzoom_step=0\n").errors.len(), 3);
    }

    #[test]
    fn zoom_keys_are_gnomes_and_take_no_other_binding() {
        let c = Config::default();
        let action = |keys: &str| c.binds.iter().find(|b| b.shown == keys).map(|b| b.action.clone());
        assert_eq!(action("Mod+Alt+8"), Some(Action::Zoom(ZoomChange::Toggle)));
        assert_eq!(action("Mod+Alt+Equal"), Some(Action::Zoom(ZoomChange::In)));
        assert_eq!(action("Mod+Alt+Minus"), Some(Action::Zoom(ZoomChange::Out)));
        // The column width keys are still there, without Alt.
        assert_eq!(action("Mod+Equal"), Some(Action::SetColumnWidth(WidthChange::By(0.1))));
        let mut seen = std::collections::HashSet::new();
        for b in &c.binds {
            assert!(seen.insert(keys_id(&b.keys())), "{} is bound twice", b.shown);
        }
    }

    #[test]
    fn a_change_touches_one_line_and_nothing_else() {
        let text = "# My Softcore\n\n# Look\ngaps=8\nborder=2   \n\n# Keys\nbind.Mod+T=spawn foot\nsome_future_key=kept\n";
        let mut f = SettingsFile::from_text(Path::new("settings"), text);
        f.set("border", "5");
        f.set("bind.mod+t", "spawn kitty");
        f.set("radius", "14");
        assert_eq!(f.text(), "# My Softcore\n\n# Look\ngaps=8\nborder=5\n\n# Keys\nbind.mod+t=spawn kitty\nsome_future_key=kept\nradius=14\n");
        assert_eq!((f.get("border"), f.get("bind.Mod+T"), f.get("shadows")), (Some("5"), Some("spawn kitty"), None));
        assert!(f.unset("radius") && !f.unset("radius"));
        // What the window wrote is what Softcore reads, and back.
        let c = Config::from_text(&f.text());
        assert_eq!((c.value("border"), c.layout.gaps), (Some("5"), 8));
        assert_eq!(f.entries("bind."), vec![("bind.mod+t".to_string(), "spawn kitty".to_string())]);
    }

    #[test]
    fn a_change_wins_over_an_included_file_and_repeats_collapse() {
        let mut f = SettingsFile::from_text(Path::new("settings"), "gaps=4\ngaps=6\ninclude=other.conf\nborder=2\n");
        f.set("border", "3");
        f.set("gaps", "9");
        assert_eq!(f.text(), "include=other.conf\nborder=3\ngaps=9\n");
        f.set_list("spawn", &["rivet-shell".into(), "foot".into()]);
        f.set_list("spawn", &["rivet-shell".into()]);
        assert_eq!((f.list("spawn"), f.text().lines().count()), (vec!["rivet-shell".to_string()], 4));
    }

    #[test]
    fn includes_are_read_in_place_and_changes_are_seen() {
        let dir = std::env::temp_dir().join(format!("softcore-settings-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let main = dir.join("settings");
        std::fs::write(&main, "gaps=4\ninclude=more.conf\nborder=9\n").unwrap();
        std::fs::write(dir.join("more.conf"), "gaps=20\nborder=1\n").unwrap();
        let c = Config::load_from(&main);
        assert_eq!((c.layout.gaps, c.layout.border, c.files.len()), (20, 9, 2));
        assert!(!c.changed_on_disk());
        let mut f = SettingsFile::load(&main).unwrap();
        f.set("gaps", "30");
        f.save().unwrap();
        assert_eq!(Config::load_from(&main).layout.gaps, 30);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
