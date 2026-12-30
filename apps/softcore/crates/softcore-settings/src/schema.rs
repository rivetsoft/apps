//! What each setting is, and the settings read into values.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::{Bind, BorderStyle, SessionRestore, DEFAULT_BINDS, InputRule, LayerRule, ModKey, Options, OutputRule, ScratchpadRule, Scroll, SpringStrength, Sweep, Theme, WindowEffect, Wobbly, TitleBars, WindowLayout, WindowRule, WorkspaceRule, parse_bind, parse_color};

/// The page of a settings window a key belongs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Windows,
    Columns,
    Look,
    Motion,
    Keyboard,
    Pointer,
    Gestures,
    Pen,
    Zoom,
    Session,
}

impl Group {
    pub const ALL: [Group; 10] = [Group::Windows, Group::Columns, Group::Look, Group::Motion, Group::Keyboard, Group::Pointer, Group::Gestures, Group::Pen, Group::Zoom, Group::Session];

    pub fn label(self) -> &'static str {
        match self {
            Group::Windows => "Windows",
            Group::Columns => "Columns",
            Group::Look => "Look",
            Group::Motion => "Motion",
            Group::Keyboard => "Keyboard",
            Group::Pointer => "Pointer",
            Group::Gestures => "Gestures",
            Group::Pen => "Pen",
            Group::Zoom => "Zoom",
            Group::Session => "Session",
        }
    }
}

/// What one finger swiped in from an edge of a touchscreen does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeSwipe {
    Nothing,
    /// Opens the overview, or closes it.
    Overview,
    /// Opens the launcher (`rivet-shell msg launcher`).
    Launcher,
}

impl EdgeSwipe {
    fn named(v: &str) -> EdgeSwipe {
        match v {
            "overview" => EdgeSwipe::Overview,
            "launcher" => EdgeSwipe::Launcher,
            _ => EdgeSwipe::Nothing,
        }
    }
}

/// The pointer's button a pen's button clicks as, as Linux numbers it.
fn pen_button(v: &str) -> Option<u32> {
    Some(match v {
        "right" => 0x111,
        "middle" => 0x112,
        "back" => 0x116,
        "forward" => 0x115,
        _ => return None,
    })
}

/// What kind of value a key takes, which is also what control edits it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// A whole number: a slider or a stepper.
    Int { min: i32, max: i32 },
    /// A whole number, or empty to follow something else (said in the help).
    OptInt { min: i32, max: i32 },
    /// A number with a fraction: a slider.
    Float { min: f64, max: f64, step: f64 },
    /// `true` or `false`: a switch.
    Bool,
    /// `#rrggbb`: a color well.
    Color,
    /// `#rrggbb`, or empty to follow the Rivet colors.
    OptColor,
    /// One of a few words: a menu.
    Choice(&'static [&'static str]),
    /// Anything: a text field.
    Text,
    /// Numbers between 0.1 and 1 with commas between: a list of widths.
    Widths,
}

/// One plain setting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setting {
    pub key: &'static str,
    pub group: Group,
    pub label: &'static str,
    pub help: &'static str,
    pub kind: Kind,
    /// As it would be written in the file.
    pub default: &'static str,
}

const fn s(key: &'static str, group: Group, label: &'static str, help: &'static str, kind: Kind, default: &'static str) -> Setting {
    Setting { key, group, label, help, kind, default }
}

/// Every plain setting, in the order a window would show them. The defaults here are the
/// defaults: `Config::default()` is built by reading them.
pub const SETTINGS: &[Setting] = &[
    s("gaps", Group::Windows, "Gaps between windows", "In pixels.", Kind::Int { min: 0, max: 200 }, "12"),
    s("gaps_out", Group::Windows, "Gaps at the screen's edges", "In pixels. Empty: the same as between windows.", Kind::OptInt { min: 0, max: 400 }, ""),
    s("border", Group::Windows, "Border width", "In pixels; 0 for none. The border also rounds the window's corners.", Kind::Int { min: 0, max: 40 }, "3"),
    s("radius", Group::Windows, "Corner radius", "In pixels. Empty: Rivet's.", Kind::OptInt { min: 0, max: 100 }, ""),
    s("border_active", Group::Windows, "Focused window's border", "Empty: the Rivet accent.", Kind::OptColor, ""),
    s("border_inactive", Group::Windows, "Other windows' border", "Empty: the Rivet theme's outline.", Kind::OptColor, ""),
    s("border_active_to", Group::Windows, "Focused window's border runs to", "A second color makes the border a gradient from the first to this one. Empty: one color.", Kind::OptColor, ""),
    s("border_inactive_to", Group::Windows, "Other windows' border runs to", "Empty: one color.", Kind::OptColor, ""),
    s("border_angle", Group::Windows, "Border gradient angle", "The way a gradient runs, in degrees: 0 is upwards, 90 to the right, 180 downwards.", Kind::Int { min: 0, max: 360 }, "135"),
    s(
        "border_style",
        Group::Windows,
        "Focused window's border style",
        "solid: one color, or a gradient when a second color is set. gradient: always a gradient. turning: a gradient that slowly turns. glow: a soft glow around it. double: a thin second line outside it.",
        Kind::Choice(BorderStyle::NAMES),
        "solid",
    ),
    s("border_style_inactive", Group::Windows, "Other windows' border style", "The same styles as the focused window's.", Kind::Choice(BorderStyle::NAMES), "solid"),
    s("retro_outline", Group::Windows, "Retro outline", "In the Retro style, an ink line round each window's border.", Kind::Bool, "true"),
    s("inactive_opacity", Group::Windows, "Unfocused windows' opacity", "1 is solid.", Kind::Float { min: 0.1, max: 1.0, step: 0.05 }, "1"),
    s("shadows", Group::Windows, "Shadows", "A soft shadow under each window.", Kind::Bool, "true"),
    s("shadow_size", Group::Windows, "Shadow size", "How far a shadow reaches past its window, in pixels. Larger is also softer.", Kind::Int { min: 1, max: 120 }, "28"),
    s("shadow_offset", Group::Windows, "Shadow offset", "How far below its window a shadow sits, in pixels.", Kind::Int { min: -60, max: 60 }, "7"),
    s("shadow_opacity", Group::Windows, "Shadow strength", "0 is none, 1 is solid at the window's edge.", Kind::Float { min: 0.0, max: 1.0, step: 0.05 }, "0.4"),
    s("shadow_color", Group::Windows, "Shadow color", "", Kind::Color, "#000000"),
    s("title_bars", Group::Windows, "Title bars", "A bar over a window with its name and buttons to close, maximize and float it; drag it to move the window. off: none, the border is all. floating: on floating windows. on: on every window.", Kind::Choice(&["off", "floating", "on"]), "off"),
    s("title_bar_height", Group::Windows, "Title bar height", "In pixels. Empty: as tall as the Rivet look's title bars.", Kind::OptInt { min: 16, max: 64 }, ""),
    s("title_bar_active", Group::Windows, "Focused window's title bar", "Empty: from the Rivet theme.", Kind::OptColor, ""),
    s("title_bar_inactive", Group::Windows, "Other windows' title bars", "Empty: from the Rivet theme.", Kind::OptColor, ""),
    s("title_bar_text", Group::Windows, "Title bar text", "Empty: from the Rivet theme.", Kind::OptColor, ""),
    s("title_bar_buttons", Group::Windows, "Title bar buttons", "Which side of the bar the buttons sit on. auto: where the Rivet look puts them.", Kind::Choice(&["auto", "right", "left"]), "auto"),
    s("snap", Group::Windows, "Floating windows snap", "A floating window moved by the pointer lines up with the screen's edges and other floating windows, and fills half or a quarter of the screen when the pointer reaches an edge or a corner, or all of it at the top.", Kind::Bool, "true"),
    s(
        "freeze_background",
        Group::Windows,
        "Freeze apps in the background",
        "An app is paused once none of its windows has been in sight for a while, and wakes the moment one shows. Apps playing sound, media players and full-screen windows keep running. A window rule's freeze=off keeps an app running; freeze=on pauses it even with this off.",
        Kind::Bool,
        "false",
    ),
    s("freeze_after", Group::Windows, "Freeze after", "How long an app's windows stay out of sight before it's paused, in seconds.", Kind::Int { min: 10, max: 3600 }, "120"),
    s("xwayland", Group::Windows, "X11 programs", "Programs written for X11 open through xwayland-satellite, started when the first one asks. Read when Softcore starts.", Kind::Bool, "true"),
    s("blur", Group::Windows, "Blur behind see-through windows", "What shows through a window that isn't solid is blurred.", Kind::Bool, "true"),
    s("blur_strength", Group::Windows, "Blur strength", "1 is slight, 10 is heavy.", Kind::Int { min: 1, max: 10 }, "5"),
    s("blur_layers", Group::Windows, "Shell surfaces to blur behind", "Their names, with commas between; all of a named surface's rectangle is blurred behind, so name only ones that fill theirs. A surface that asks for blur itself gets it without being named.", Kind::Text, ""),
    s("layout", Group::Columns, "Windows are placed", "scrolling: in columns on a strip that scrolls. floating: every window floats where it is put, at the size it is given. A display or a workspace can say otherwise.", Kind::Choice(&["scrolling", "floating"]), "scrolling"),
    s("scroll", Group::Columns, "Windows scroll", "horizontal: columns side by side, scrolling left and right. vertical: rows one under the other, scrolling up and down. auto: vertical on a display taller than it is wide.", Kind::Choice(&["horizontal", "vertical", "auto"]), "horizontal"),
    s("column_widths", Group::Columns, "Column widths", "The widths the next-width key steps through, as parts of the screen.", Kind::Widths, "0.3333,0.5,0.6667"),
    s("default_width", Group::Columns, "A new column's width", "As a part of the screen.", Kind::Float { min: 0.1, max: 1.0, step: 0.05 }, "0.5"),
    s("center_short_columns", Group::Columns, "Center short columns", "A column made shorter than the screen sits in the middle of its height. Off: at the top.", Kind::Bool, "true"),
    s("overview_zoom", Group::Columns, "Overview size", "How small the workspaces are drawn in the overview, as a part of their usual size.", Kind::Float { min: 0.2, max: 0.9, step: 0.05 }, "0.5"),
    s("tab_bar", Group::Columns, "Tab strip thickness", "The strip over a tabbed column, a piece for each of its windows.", Kind::Int { min: 2, max: 40 }, "8"),
    s("scratchpad_size", Group::Columns, "Scratchpad window size", "How much of the screen a window shown from the scratchpad takes, each way.", Kind::Float { min: 0.2, max: 1.0, step: 0.05 }, "0.7"),
    s("theme", Group::Look, "Theme", "For Softcore's own panels, the colors it takes from Rivet, and the dark or light apps are told.", Kind::Choice(&["system", "light", "dark"]), "system"),
    s("accent", Group::Look, "Accent", "Used when the desktop's colors aren't followed.", Kind::Color, "#e66100"),
    s("follow_desktop_colors", Group::Look, "Follow the desktop's colors", "The colors Rivet Shell makes from the wallpaper.", Kind::Bool, "true"),
    s("background", Group::Look, "Behind everything", "Where no wallpaper is drawn. Empty: from the Rivet colors.", Kind::OptColor, ""),
    s("animations", Group::Motion, "Animations", "Windows fade in and out and slide to their places. Off: everything is where it belongs at once.", Kind::Bool, "true"),
    s("animation_speed", Group::Motion, "Animation speed", "1 is usual, 2 twice as fast.", Kind::Float { min: 0.25, max: 4.0, step: 0.25 }, "1"),
    s("spring", Group::Motion, "Spring", "Columns, workspaces and the overview go a little past their place and settle back.", Kind::Bool, "true"),
    s("spring_strength", Group::Motion, "Spring strength", "How far things bounce past their place while Spring is on.", Kind::Choice(SpringStrength::NAMES), "medium"),
    s("border_sweep", Group::Motion, "Light sweep", "A light runs around the focused window's border. focus: once, as a window takes the focus. loop: round and round, resting on battery, under full-screen windows and while you're away.", Kind::Choice(Sweep::NAMES), "off"),
    s("wobbly", Group::Motion, "Wobbly floating windows", "A floating window you drag bends behind the pointer and settles like jelly. subtle: a little. bouncy: more.", Kind::Choice(Wobbly::NAMES), "off"),
    s("open_effect", Group::Motion, "Opening windows", "default: a quick fade as it grows into place. fade: a slower, softer fade. vaporize: it gathers from specks. melt: it forms out of a puddle. burn: it burns in.", Kind::Choice(WindowEffect::NAMES), "default"),
    s("close_effect", Group::Motion, "Closing windows", "default: a quick fade as it shrinks. fade: a slower, softer fade. vaporize: it breaks into specks that drift off. melt: it melts into a puddle. burn: an edge of fire eats across it.", Kind::Choice(WindowEffect::NAMES), "default"),
    s("minimize_effect", Group::Motion, "Minimizing windows", "The same effects, as a window is put away in the scratchpad, and backwards as it comes back.", Kind::Choice(WindowEffect::NAMES), "default"),
    s("mod", Group::Keyboard, "The Mod key", "auto: Super on displays of its own, Alt in a window of another desktop.", Kind::Choice(&["auto", "super", "alt"]), "auto"),
    s("chord_panel", Group::Keyboard, "Show what can follow a chord's first keys", "A binding of several keys, one after another (bind.Mod+G,T=…), opens a list of what the next key can be. Off: the keys work the same with nothing shown.", Kind::Bool, "true"),
    s("chord_vim", Group::Keyboard, "H, J, K and L go about a chord's list", "Down, up, back a step and on, as in Vim, beside the arrow keys. A step of the chord on one of those letters still wins.", Kind::Bool, "false"),
    s("default_binds", Group::Keyboard, "Softcore's own key bindings", "Off: only the bindings in this file.", Kind::Bool, "true"),
    s("xkb_layout", Group::Keyboard, "Layout", "As xkb names it: us, de, us,ru. Empty: the system's.", Kind::Text, ""),
    s("xkb_variant", Group::Keyboard, "Layout variant", "As xkb names it: dvorak, colemak.", Kind::Text, ""),
    s("xkb_options", Group::Keyboard, "Layout options", "As xkb names them: caps:escape,grp:alt_shift_toggle.", Kind::Text, ""),
    s("repeat_delay", Group::Keyboard, "Delay before a held key repeats", "In milliseconds.", Kind::Int { min: 50, max: 5000 }, "600"),
    s("repeat_rate", Group::Keyboard, "Repeats a second", "", Kind::Int { min: 1, max: 200 }, "25"),
    s("sticky_keys", Group::Keyboard, "Sticky keys", "Shift, Ctrl, Alt and Super pressed alone apply to the next key; pressed twice, they stay on until pressed again.", Kind::Bool, "false"),
    s("slow_keys", Group::Keyboard, "Slow keys", "A key counts only once it has been held for a moment.", Kind::Bool, "false"),
    s("slow_keys_delay", Group::Keyboard, "Slow keys delay", "How long a key is held before it counts, in milliseconds.", Kind::Int { min: 50, max: 2000 }, "300"),
    s("bounce_keys", Group::Keyboard, "Bounce keys", "A key pressed again right after it was let go is ignored.", Kind::Bool, "false"),
    s("bounce_keys_delay", Group::Keyboard, "Bounce keys delay", "How long after a key is let go a second press of it is ignored, in milliseconds.", Kind::Int { min: 50, max: 2000 }, "300"),
    s("numlock", Group::Keyboard, "Num Lock on", "Num Lock is on when you sign in.", Kind::Bool, "false"),
    s("layout_per_window", Group::Keyboard, "A layout for each window", "Each window keeps the keyboard layout it was last typed in with. Off: one layout for everything.", Kind::Bool, "false"),
    s("lid_off_when_docked", Group::Windows, "Closing the lid turns the laptop's screen off", "When another display is connected: its workspaces move there until the lid opens.", Kind::Bool, "true"),
    s("tap_to_click", Group::Pointer, "Tap to click", "On touchpads.", Kind::Bool, "true"),
    s("natural_scroll", Group::Pointer, "Natural scrolling", "The page moves with your fingers. Mice too, unless the next setting says otherwise.", Kind::Bool, "false"),
    s("mouse_natural_scroll", Group::Pointer, "Natural scrolling with a mouse", "same: as Natural scrolling is set.", Kind::Choice(&["same", "on", "off"]), "same"),
    s("tap_and_drag", Group::Pointer, "Tap and drag", "On a touchpad, tap, then touch again and move to drag.", Kind::Bool, "true"),
    s("disable_while_typing", Group::Pointer, "Ignore the touchpad while typing", "", Kind::Bool, "true"),
    s("click_method", Group::Pointer, "Clicking a touchpad", "default: the touchpad's own. areas: where it's pressed picks the button. fingers: how many fingers press picks it.", Kind::Choice(&["default", "areas", "fingers"]), "default"),
    s("scroll_method", Group::Pointer, "Scrolling on a touchpad", "two-finger: with two fingers. edge: with one finger along the right edge.", Kind::Choice(&["two-finger", "edge"]), "two-finger"),
    s("mouse_speed", Group::Pointer, "Mouse speed", "0 is usual, -1 slowest, 1 fastest.", Kind::Float { min: -1.0, max: 1.0, step: 0.05 }, "0"),
    s("mouse_accel", Group::Pointer, "Mouse acceleration", "default: the mouse's own. adaptive: faster moves go farther. flat: the same distance at any speed.", Kind::Choice(&["default", "adaptive", "flat"]), "default"),
    s("touchpad_speed", Group::Pointer, "Touchpad speed", "0 is usual, -1 slowest, 1 fastest.", Kind::Float { min: -1.0, max: 1.0, step: 0.05 }, "0"),
    s("touchpad_accel", Group::Pointer, "Touchpad acceleration", "The same choices as the mouse's.", Kind::Choice(&["default", "adaptive", "flat"]), "default"),
    s("left_handed", Group::Pointer, "Left-handed buttons", "The right button clicks and the left one opens menus.", Kind::Bool, "false"),
    s("middle_click_paste", Group::Pointer, "Middle-click paste", "The middle button pastes what is selected.", Kind::Bool, "true"),
    s("scroll_speed", Group::Pointer, "Mouse wheel speed", "1 is usual, 2 twice as far.", Kind::Float { min: 0.25, max: 4.0, step: 0.25 }, "1"),
    s("screenshot_dir", Group::Look, "Where screenshots go", "A folder. Empty: Screenshots in your Pictures.", Kind::Text, ""),
    s("screenshot_edit", Group::Look, "Marks screenshots up", "The program E opens a screenshot in, as it is chosen. The picture's file is added to the end. Empty: none.", Kind::Text, "rivet-snip --replace"),
    s("cursor_theme", Group::Pointer, "Cursor theme", "Empty: Rivet's own for the style. system: the desktop's. Or a theme's name, such as rivet-retro.", Kind::Text, ""),
    s("cursor_size", Group::Pointer, "Cursor size", "In pixels.", Kind::Int { min: 8, max: 256 }, "24"),
    s("sdr_white", Group::Look, "White on HDR displays", "How bright white is, in nits, in windows that aren't HDR while a display shows HDR. 203 is usual.", Kind::Int { min: 80, max: 600 }, "203"),
    s("gestures", Group::Gestures, "Touchpad gestures", "Three and four fingers on the touchpad move the strip, the workspaces and the overview. Off: the app under the pointer gets them.", Kind::Bool, "true"),
    s("gesture_up_down", Group::Gestures, "Three fingers up and down", "workspaces: the workspaces follow the fingers. overview: up opens the overview, down closes it. Four fingers do the other.", Kind::Choice(&["workspaces", "overview"]), "workspaces"),
    s("gesture_speed", Group::Gestures, "Gesture speed", "How far things move for how far the fingers go on the touchpad. 1 is one to one.", Kind::Float { min: 0.25, max: 4.0, step: 0.25 }, "1"),
    s("touch_gestures", Group::Gestures, "Touchscreen gestures", "Three fingers on a touchscreen move the strip, the workspaces and the overview. Off: apps get every finger.", Kind::Bool, "true"),
    s("touch_clicks", Group::Gestures, "Taps click in apps without touch", "A finger on an app that doesn't take touch works as the pointer: a tap is a click, a drag is a drag.", Kind::Bool, "true"),
    s("touch_edge_top", Group::Gestures, "Swipe down from the top edge", "A swipe from the top edge of a touchscreen. overview: opens and closes the overview. launcher: opens the launcher.", Kind::Choice(&["nothing", "overview", "launcher"]), "overview"),
    s("touch_edge_bottom", Group::Gestures, "Swipe up from the bottom edge", "A swipe from the bottom edge of a touchscreen.", Kind::Choice(&["nothing", "overview", "launcher"]), "launcher"),
    s("touch_output", Group::Gestures, "Touchscreen's display", "The display a touchscreen lies over, by its name, such as eDP-1. Empty: the laptop's own screen, else the first.", Kind::Text, ""),
    s("pen_output", Group::Pen, "Tablet's display", "The display a pen tablet draws on, by its name, such as DP-1. Empty: the laptop's own screen, else the first.", Kind::Text, ""),
    s("pen_button_1", Group::Pen, "First pen button", "What the button nearer the tip clicks as in apps that don't take pens. Apps that take pens get the button itself.", Kind::Choice(&["right", "middle", "back", "forward", "nothing"]), "right"),
    s("pen_button_2", Group::Pen, "Second pen button", "What the button farther from the tip clicks as in apps that don't take pens.", Kind::Choice(&["right", "middle", "back", "forward", "nothing"]), "middle"),
    s("zoom_follows", Group::Zoom, "Zoom follows", "pointer: the view moves when the pointer nears its edge. focus: it jumps to a window as it takes the focus. both: whichever moved last.", Kind::Choice(&["both", "pointer", "focus"]), "both"),
    s("zoom_step", Group::Zoom, "Zoom step", "How much each zoom in or out adds to the size, where 1 is the usual size.", Kind::Float { min: 0.1, max: 2.0, step: 0.1 }, "0.5"),
    s("zoom_max", Group::Zoom, "Maximum zoom", "How many times larger the screen can get.", Kind::Float { min: 1.5, max: 20.0, step: 0.5 }, "8"),
    s("session_restore", Group::Session, "Reopen windows when you log in", "The apps that were open when you logged out start again, each window back in its place. ask: a notification asks first. always: without asking.", Kind::Choice(SessionRestore::NAMES), "ask"),
];

pub fn setting(key: &str) -> Option<&'static Setting> {
    SETTINGS.iter().find(|s| s.key == key)
}

fn parse_bool(v: &str) -> Option<bool> {
    match v.trim().to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" | "1" => Some(true),
        "false" | "no" | "off" | "0" => Some(false),
        _ => None,
    }
}

fn widths(v: &str) -> Option<Vec<f64>> {
    let mut w: Vec<f64> = v.split(',').map(|p| p.trim().parse::<f64>().ok().filter(|p| (0.1..=1.0).contains(p))).collect::<Option<_>>()?;
    w.sort_by(|a, b| a.total_cmp(b));
    (!w.is_empty()).then_some(w)
}

/// Whether a value suits a setting; the message says what would.
pub fn check(s: &Setting, v: &str) -> Result<(), String> {
    let v = v.trim();
    let err = |want: String| Err(format!("{}={v}: {want}", s.key));
    match s.kind {
        Kind::OptInt { .. } | Kind::OptColor if v.is_empty() => Ok(()),
        Kind::Int { min, max } | Kind::OptInt { min, max } => match v.parse::<i32>() {
            Ok(n) if (min..=max).contains(&n) => Ok(()),
            _ => err(format!("a whole number from {min} to {max}")),
        },
        Kind::Float { min, max, .. } => match v.parse::<f64>() {
            Ok(n) if (min..=max).contains(&n) => Ok(()),
            _ => err(format!("a number from {min} to {max}")),
        },
        Kind::Bool => parse_bool(v).map(|_| ()).ok_or(format!("{}={v}: true or false", s.key)),
        Kind::Color | Kind::OptColor => parse_color(v).map(|_| ()).ok_or(format!("{}={v}: a color like #3584e4", s.key)),
        Kind::Choice(words) if words.contains(&v) => Ok(()),
        Kind::Choice(words) => err(format!("one of {}", words.join(", "))),
        Kind::Text => Ok(()),
        Kind::Widths => widths(v).map(|_| ()).ok_or(format!("{}={v}: widths from 0.1 to 1 with commas between, like 0.3333,0.5,0.6667", s.key)),
    }
}

pub fn config_file() -> PathBuf {
    let var = |k: &str| std::env::var_os(k).map(PathBuf::from).filter(|p| !p.as_os_str().is_empty());
    var("SOFTCORE_CONFIG").unwrap_or_else(|| var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config"))).unwrap_or_else(|| PathBuf::from(".config")).join("softcore/settings"))
}

/// How the pointer's speed follows the hand's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accel {
    Adaptive,
    Flat,
}

impl Accel {
    fn named(v: &str) -> Option<Accel> {
        match v {
            "adaptive" => Some(Accel::Adaptive),
            "flat" => Some(Accel::Flat),
            _ => None,
        }
    }
}

/// How a touchpad that presses as one piece tells which button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ClickBy {
    #[default]
    Default,
    Areas,
    Fingers,
}

/// The settings as values.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub layout: Options,
    /// Corner radius of the border; None follows Rivet's.
    pub radius: Option<i32>,
    /// None: the Rivet accent, and the theme's outline.
    pub border_active: Option<[u8; 3]>,
    pub border_inactive: Option<[u8; 3]>,
    /// The color each border runs to as a gradient; None: one color.
    pub border_active_to: Option<[u8; 3]>,
    pub border_inactive_to: Option<[u8; 3]>,
    /// Degrees: 0 upwards, 90 to the right.
    pub border_angle: i32,
    /// How the focused window's border is drawn, and the others'.
    pub border_style: BorderStyle,
    pub border_style_inactive: BorderStyle,
    /// When a light runs round the focused window's border.
    pub border_sweep: Sweep,
    /// How much a dragged floating window bends.
    pub wobbly: Wobbly,
    /// How windows open, close and are minimized.
    pub open_effect: WindowEffect,
    pub close_effect: WindowEffect,
    pub minimize_effect: WindowEffect,
    /// In Retro, the ink outline round each window's border.
    pub retro_outline: bool,
    pub inactive_opacity: f32,
    pub shadows: bool,
    pub xwayland: bool,
    /// Whether last session's windows are opened again, each where it was.
    pub session_restore: SessionRestore,
    /// Pause apps none of whose windows has been in sight for `freeze_after` seconds.
    pub freeze_background: bool,
    pub freeze_after: u32,
    /// How far a shadow reaches, how far below the window it sits, and how strong it is.
    pub shadow_size: i32,
    pub shadow_offset: i32,
    pub shadow_opacity: f32,
    pub overview_zoom: f64,
    pub shadow_color: [u8; 3],
    pub blur: bool,
    pub blur_strength: i32,
    /// None: from the Rivet colors.
    pub title_bar_active: Option<[u8; 3]>,
    pub title_bar_inactive: Option<[u8; 3]>,
    pub title_bar_text: Option<[u8; 3]>,
    /// The buttons on the bar's left, else its right.
    /// The buttons on the bar's left (Some(true)) or right; None: where the Rivet look puts them.
    pub title_bar_buttons_left: Option<bool>,
    pub snap: bool,
    /// Shell surfaces (by the name each gives itself) to blur behind.
    pub blur_layers: Vec<String>,
    pub animations: bool,
    /// 1 is usual. `layout.animation_speed` is this, or 0 with animations off.
    pub animation_speed: f64,
    /// None: from the Rivet colors.
    pub background: Option<[u8; 3]>,
    pub theme: Theme,
    pub accent: [u8; 3],
    pub follow_desktop_colors: bool,
    pub mod_key: ModKey,
    pub repeat_delay: i32,
    pub repeat_rate: i32,
    /// Sticky, slow and bounce keys, and the delays of the last two in milliseconds.
    pub sticky_keys: bool,
    pub slow_keys: bool,
    pub slow_keys_delay: u32,
    pub bounce_keys: bool,
    pub bounce_keys_delay: u32,
    pub xkb_layout: String,
    pub xkb_variant: String,
    pub xkb_options: String,
    pub natural_scroll: bool,
    pub tap_to_click: bool,
    /// None: as `natural_scroll`.
    pub mouse_natural_scroll: Option<bool>,
    pub tap_and_drag: bool,
    pub disable_while_typing: bool,
    pub click_method: ClickBy,
    /// Scrolling with a finger along the edge, not two fingers.
    pub edge_scroll: bool,
    pub mouse_speed: f64,
    /// None: the device's own.
    pub mouse_accel: Option<Accel>,
    pub touchpad_speed: f64,
    pub touchpad_accel: Option<Accel>,
    pub left_handed: bool,
    pub middle_click_paste: bool,
    pub scroll_speed: f64,
    pub numlock: bool,
    pub layout_per_window: bool,
    pub lid_off_when_docked: bool,
    /// Three and four fingers on a touchpad are Softcore's.
    pub gestures: bool,
    /// Three fingers up and down open and close the overview (four move the workspaces),
    /// rather than the other way round.
    pub gesture_up_down_overview: bool,
    /// How far things move for each unit the fingers go on a touchpad.
    pub gesture_speed: f64,
    /// Three fingers on a touchscreen are Softcore's.
    pub touch_gestures: bool,
    /// A finger on an app that doesn't take touch works as the pointer.
    pub touch_clicks: bool,
    /// What one finger from a touchscreen's top edge and its bottom edge does.
    pub touch_edge_top: EdgeSwipe,
    pub touch_edge_bottom: EdgeSwipe,
    /// The display touchscreens lie over and the one pen tablets draw on, where no
    /// `input.NAME` line says. Empty: the laptop's own screen, else the first.
    pub touch_output: String,
    pub pen_output: String,
    /// The pointer's button each of a pen's two buttons clicks as in an app that doesn't
    /// take pens, as Linux numbers them. None: nothing.
    pub pen_buttons: [Option<u32>; 2],
    /// What the magnifier's view follows: the pointer, the focused window, or both.
    pub zoom_follows_pointer: bool,
    pub zoom_follows_focus: bool,
    /// How much a zoom key changes the level, and the highest level.
    pub zoom_step: f64,
    pub zoom_max: f64,
    /// Which display each touchscreen and pen tablet lies over, in the order their lines stand.
    pub inputs: Vec<InputRule>,
    pub cursor_theme: String,
    pub screenshot_dir: String,
    pub screenshot_edit: String,
    pub cursor_size: u32,
    /// How bright SDR white is on a display showing HDR, in cd/m².
    pub sdr_white: f64,
    pub spawn: Vec<String>,
    pub env: Vec<(String, String)>,
    pub binds: Vec<Bind>,
    pub outputs: Vec<OutputRule>,
    /// How particular windows, workspaces, scratchpads and shell surfaces are treated, in
    /// the order their lines stand.
    /// What the keys that begin a chord are called in its panel: `chord.Mod+G=Go to`.
    pub chords: Vec<(Vec<(crate::Mods, String)>, String)>,
    pub chord_panel: bool,
    pub chord_vim: bool,
    pub rules: Vec<WindowRule>,
    pub workspaces: Vec<WorkspaceRule>,
    pub scratchpads: Vec<ScratchpadRule>,
    pub layers: Vec<LayerRule>,
    /// Lines that couldn't be used, for the panel that says so.
    pub errors: Vec<String>,
    /// Every file read, and when each was last changed.
    pub files: Vec<(PathBuf, Option<SystemTime>)>,
    /// Each plain setting as written (the default where the files don't say).
    values: BTreeMap<&'static str, String>,
    default_binds: bool,
    /// Bindings from the files, by their keys; None: unbound.
    user_binds: Vec<(String, Option<Bind>)>,
}

impl Default for Config {
    fn default() -> Self {
        let mut c = Config {
            layout: Options::default(),
            radius: None,
            border_active: None,
            border_inactive: None,
            border_active_to: None,
            border_inactive_to: None,
            border_angle: 135,
            border_style: BorderStyle::Solid,
            border_style_inactive: BorderStyle::Solid,
            border_sweep: Sweep::Off,
            wobbly: Wobbly::Off,
            open_effect: WindowEffect::Default,
            close_effect: WindowEffect::Default,
            minimize_effect: WindowEffect::Default,
            retro_outline: true,
            inactive_opacity: 1.0,
            shadows: true,
            xwayland: true,
            session_restore: SessionRestore::Ask,
            freeze_background: false,
            freeze_after: 120,
            shadow_size: 28,
            shadow_offset: 7,
            shadow_opacity: 0.4,
            overview_zoom: 0.5,
            shadow_color: [0, 0, 0],
            blur: true,
            blur_strength: 5,
            title_bar_active: None,
            title_bar_inactive: None,
            title_bar_text: None,
            title_bar_buttons_left: None,
            snap: true,
            blur_layers: Vec::new(),
            animations: true,
            animation_speed: 1.0,
            background: None,
            theme: Theme::System,
            accent: [0, 0, 0],
            follow_desktop_colors: true,
            mod_key: ModKey::Auto,
            repeat_delay: 600,
            repeat_rate: 25,
            sticky_keys: false,
            slow_keys: false,
            slow_keys_delay: 300,
            bounce_keys: false,
            bounce_keys_delay: 300,
            xkb_layout: String::new(),
            xkb_variant: String::new(),
            xkb_options: String::new(),
            natural_scroll: false,
            tap_to_click: true,
            mouse_natural_scroll: None,
            tap_and_drag: true,
            disable_while_typing: true,
            click_method: ClickBy::Default,
            edge_scroll: false,
            mouse_speed: 0.0,
            mouse_accel: None,
            touchpad_speed: 0.0,
            touchpad_accel: None,
            left_handed: false,
            middle_click_paste: true,
            scroll_speed: 1.0,
            numlock: false,
            layout_per_window: false,
            lid_off_when_docked: true,
            gestures: true,
            gesture_up_down_overview: false,
            gesture_speed: 1.0,
            touch_gestures: true,
            touch_clicks: true,
            touch_edge_top: EdgeSwipe::Overview,
            touch_edge_bottom: EdgeSwipe::Launcher,
            touch_output: String::new(),
            pen_output: String::new(),
            pen_buttons: [Some(0x111), Some(0x112)],
            zoom_follows_pointer: true,
            zoom_follows_focus: true,
            zoom_step: 0.5,
            zoom_max: 8.0,
            inputs: Vec::new(),
            cursor_theme: String::new(),
            screenshot_dir: String::new(),
            screenshot_edit: "rivet-snip --replace".into(),
            cursor_size: 24,
            sdr_white: 203.0,
            spawn: Vec::new(),
            env: Vec::new(),
            binds: Vec::new(),
            outputs: Vec::new(),
            chords: Vec::new(),
            chord_panel: true,
            chord_vim: false,
            rules: Vec::new(),
            workspaces: Vec::new(),
            scratchpads: Vec::new(),
            layers: Vec::new(),
            errors: Vec::new(),
            files: Vec::new(),
            values: BTreeMap::new(),
            default_binds: true,
            user_binds: Vec::new(),
        };
        for s in SETTINGS {
            c.set_plain(s, s.default).expect("the defaults are valid");
        }
        c.finish();
        c
    }
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// Apps made to be small floating windows, by app id exactly: they float unless a rule says
/// `tiled`, as dialogs and windows of a fixed size do.
pub const FLOATS: &[&str] = &["rivet-calc"];

impl Config {
    /// The settings on disk (the defaults where there are none).
    pub fn load() -> Config {
        Config::load_from(&config_file())
    }

    pub fn load_from(path: &Path) -> Config {
        let mut c = Config::default();
        c.read_file(path, 0);
        c.finish();
        c
    }

    pub fn from_text(text: &str) -> Config {
        let mut c = Config::default();
        c.read_text(text, Path::new("."), 0);
        c.finish();
        c
    }

    /// Whether any file read has changed since (or one that was missing has appeared).
    pub fn changed_on_disk(&self) -> bool {
        self.files.iter().any(|(p, t)| mtime(p) != *t)
    }

    /// What the lines that fit a window give it between them, later lines over earlier.
    pub fn window_rule(&self, app_id: &str, title: &str) -> WindowRule {
        self.window_rule_tagged(app_id, title, None)
    }

    /// The same, for a window whose program gave it a tag (xdg-toplevel-tag).
    pub fn window_rule_tagged(&self, app_id: &str, title: &str, tag: Option<&str>) -> WindowRule {
        let mut out = WindowRule { floating: FLOATS.contains(&app_id).then_some(true), ..Default::default() };
        for r in self.rules.iter().filter(|r| r.matches.fits_tagged(app_id, title, tag)) {
            out.take(r);
        }
        // A scratchpad's own line says which windows are its.
        if let Some(s) = self.scratchpads.iter().rev().find(|s| !s.matches.is_empty() && s.matches.fits_tagged(app_id, title, tag)) {
            out.scratchpad = Some(s.name.clone());
        }
        out
    }

    /// The display a touchscreen or pen tablet lies over, by the device's name, when a line
    /// says: the last line that fits.
    pub fn input_output(&self, device: &str) -> Option<&str> {
        self.inputs.iter().rev().find(|r| crate::rules::glob(&r.device, device)).and_then(|r| r.output.as_deref())
    }

    /// The display this touchscreen (or pen tablet: `pen`) lies over: what its own line
    /// says, else what `touch_output` or `pen_output` says for them all. None: the laptop's
    /// own screen, else the first.
    pub fn device_output(&self, device: &str, pen: bool) -> Option<&str> {
        let all = if pen { &self.pen_output } else { &self.touch_output };
        self.input_output(device).or((!all.is_empty()).then_some(all.as_str()))
    }

    /// What the lines that fit a shell surface's name give it between them.
    pub fn layer_rule(&self, namespace: &str) -> LayerRule {
        let mut out = LayerRule { namespace: namespace.to_string(), ..Default::default() };
        if self.blur_layers.iter().any(|n| n == namespace) {
            out.blur = Some(true);
        }
        for r in self.layers.iter().filter(|r| crate::rules::glob(&r.namespace, namespace)) {
            out.opacity = r.opacity.or(out.opacity);
            out.blur = r.blur.or(out.blur);
            out.shadow = r.shadow.or(out.shadow);
        }
        out
    }

    /// A plain setting as it would be written: what a window shows for it.
    pub fn value(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    fn read_file(&mut self, path: &Path, depth: u32) {
        self.files.push((path.to_path_buf(), mtime(path)));
        match std::fs::read_to_string(path) {
            Ok(text) => self.read_text(&text, path.parent().unwrap_or(Path::new(".")), depth),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => self.errors.push(format!("{}: {e}", path.display())),
        }
    }

    fn read_text(&mut self, text: &str, dir: &Path, depth: u32) {
        for line in text.lines() {
            let Some((key, value)) = crate::file::entry(line) else {
                let line = line.trim();
                if !line.is_empty() && !line.starts_with('#') {
                    self.errors.push(format!("{line:?} isn't key=value"));
                }
                continue;
            };
            if key == "include" {
                if depth < 8 {
                    self.read_file(&dir.join(value), depth + 1);
                }
                continue;
            }
            if let Err(e) = self.set(key, value) {
                self.errors.push(e);
            }
        }
    }

    /// One line of the file.
    fn set(&mut self, key: &str, v: &str) -> Result<(), String> {
        if let Some(s) = setting(key) {
            return self.set_plain(s, v);
        }
        if let Some(combo) = key.strip_prefix("bind.") {
            let id = crate::keys_id(&crate::parse_keys(combo)?);
            let bind = if v.is_empty() { None } else { Some(parse_bind(combo, v).map_err(|e| format!("{key}={v}: {e}"))?) };
            self.user_binds.retain(|(i, _)| *i != id);
            self.user_binds.push((id, bind));
        } else if let Some(name) = key.strip_prefix("output.") {
            // A later line for the same display changes what it names and keeps the rest, so
            // a line written by a settings window (resolution and place) and one written by
            // hand (HDR, a color profile) both count.
            let before = self.outputs.iter().find(|o| o.name == name).cloned();
            let r = crate::parse_output_onto(before, name, v)?;
            self.outputs.retain(|o| o.name != name);
            self.outputs.push(r);
        } else if let Some(keys) = key.strip_prefix("chord.") {
            let keys = crate::parse_keys(keys)?;
            self.chords.retain(|(k, _)| *k != keys);
            self.chords.push((keys, v.to_string()));
        } else if let Some(name) = key.strip_prefix("rule.") {
            let r = crate::rules::parse_window_rule(name, v)?;
            self.rules.retain(|o| o.name != r.name);
            self.rules.push(r);
        } else if let Some(name) = key.strip_prefix("workspace.") {
            let r = crate::rules::parse_workspace_rule(name, v)?;
            self.workspaces.retain(|o| o.name != r.name);
            self.workspaces.push(r);
        } else if let Some(name) = key.strip_prefix("scratchpad.") {
            let r = crate::rules::parse_scratchpad_rule(name, v)?;
            self.scratchpads.retain(|o| o.name != r.name);
            self.scratchpads.push(r);
        } else if let Some(name) = key.strip_prefix("layer.") {
            let r = crate::rules::parse_layer_rule(name, v)?;
            self.layers.retain(|o| o.namespace != r.namespace);
            self.layers.push(r);
        } else if let Some(name) = key.strip_prefix("input.") {
            let r = crate::rules::parse_input_rule(name, v)?;
            self.inputs.retain(|o| o.device != r.device);
            self.inputs.push(r);
        } else if let Some(name) = key.strip_prefix("env.") {
            self.env.retain(|(k, _)| k != name);
            self.env.push((name.to_string(), v.to_string()));
        } else if key == "spawn" {
            self.spawn.push(v.to_string());
        }
        // Anything else is a newer Softcore's key, or a typo: skipped, so the rest still loads.
        Ok(())
    }

    fn set_plain(&mut self, s: &'static Setting, v: &str) -> Result<(), String> {
        check(s, v)?;
        let v = v.trim();
        let int = || v.parse::<i32>().ok();
        let boolean = || parse_bool(v).unwrap_or_default();
        let color = || parse_color(v);
        match s.key {
            "gaps" => self.layout.gaps = int().unwrap_or_default(),
            // Kept as written; `finish` makes empty follow `gaps`.
            "gaps_out" => {}
            "border" => self.layout.border = int().unwrap_or_default(),
            "radius" => self.radius = int(),
            "border_active" => self.border_active = color(),
            "border_inactive" => self.border_inactive = color(),
            "border_active_to" => self.border_active_to = color(),
            "border_inactive_to" => self.border_inactive_to = color(),
            "border_angle" => self.border_angle = int().unwrap_or(135),
            "border_style" => self.border_style = BorderStyle::parse(v).unwrap_or_default(),
            "border_style_inactive" => self.border_style_inactive = BorderStyle::parse(v).unwrap_or_default(),
            "border_sweep" => self.border_sweep = Sweep::parse(v).unwrap_or_default(),
            "wobbly" => self.wobbly = Wobbly::parse(v).unwrap_or_default(),
            "open_effect" => self.open_effect = WindowEffect::parse(v).unwrap_or_default(),
            "close_effect" => self.close_effect = WindowEffect::parse(v).unwrap_or_default(),
            "minimize_effect" => self.minimize_effect = WindowEffect::parse(v).unwrap_or_default(),
            "retro_outline" => self.retro_outline = boolean(),
            "background" => self.background = color(),
            "inactive_opacity" => self.inactive_opacity = v.parse().unwrap_or(1.0),
            "shadows" => self.shadows = boolean(),
            "xwayland" => self.xwayland = boolean(),
            "session_restore" => self.session_restore = SessionRestore::parse(v).unwrap_or_default(),
            "freeze_background" => self.freeze_background = boolean(),
            "freeze_after" => self.freeze_after = int().unwrap_or(120).max(10) as u32,
            "shadow_size" => self.shadow_size = int().unwrap_or(28),
            "shadow_offset" => self.shadow_offset = int().unwrap_or(7),
            "overview_zoom" => self.overview_zoom = v.parse::<f64>().unwrap_or(0.5).clamp(0.2, 0.9),
            "shadow_opacity" => self.shadow_opacity = v.parse().unwrap_or(0.4),
            "shadow_color" => self.shadow_color = color().unwrap_or_default(),
            "blur" => self.blur = boolean(),
            "blur_strength" => self.blur_strength = int().unwrap_or(5),
            "blur_layers" => self.blur_layers = v.split(',').map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect(),
            "animations" => self.animations = boolean(),
            "animation_speed" => self.animation_speed = v.parse().unwrap_or(1.0),
            "spring" => self.layout.spring = boolean(),
            "spring_strength" => self.layout.spring_strength = SpringStrength::parse(v).unwrap_or_default(),
            "column_widths" => self.layout.presets = widths(v).unwrap_or_default(),
            "scroll" => self.layout.scroll = Scroll::parse(v).unwrap_or_default(),
            "layout" => self.layout.layout = WindowLayout::parse(v).unwrap_or_default(),
            "title_bars" => {
                self.layout.title_bars = match v {
                    "floating" => TitleBars::Floating,
                    "on" => TitleBars::On,
                    _ => TitleBars::Off,
                }
            }
            "title_bar_height" => self.layout.title_bar = int().map_or(0, |n| n.clamp(16, 64)),
            "title_bar_active" => self.title_bar_active = color(),
            "title_bar_inactive" => self.title_bar_inactive = color(),
            "title_bar_text" => self.title_bar_text = color(),
            "title_bar_buttons" => {
                self.title_bar_buttons_left = match v {
                    "left" => Some(true),
                    "right" => Some(false),
                    _ => None,
                }
            }
            "snap" => self.snap = boolean(),
            "tab_bar" => self.layout.tab_bar = int().unwrap_or(8).clamp(2, 40),
            "center_short_columns" => self.layout.center_short_columns = boolean(),
            "scratchpad_size" => self.layout.scratchpad_size = v.parse().unwrap_or(0.7),
            "default_width" => self.layout.default_width = v.parse().unwrap_or(0.5),
            "theme" => {
                self.theme = match v {
                    "dark" => Theme::Dark,
                    "light" => Theme::Light,
                    _ => Theme::System,
                }
            }
            "accent" => self.accent = color().unwrap_or_default(),
            "follow_desktop_colors" => self.follow_desktop_colors = boolean(),
            "mod" => {
                self.mod_key = match v {
                    "super" => ModKey::Super,
                    "alt" => ModKey::Alt,
                    _ => ModKey::Auto,
                }
            }
            "default_binds" => self.default_binds = boolean(),
            "chord_panel" => self.chord_panel = boolean(),
            "chord_vim" => self.chord_vim = boolean(),
            "xkb_layout" => self.xkb_layout = v.to_string(),
            "xkb_variant" => self.xkb_variant = v.to_string(),
            "xkb_options" => self.xkb_options = v.to_string(),
            "repeat_delay" => self.repeat_delay = int().unwrap_or(600),
            "repeat_rate" => self.repeat_rate = int().unwrap_or(25),
            "sticky_keys" => self.sticky_keys = boolean(),
            "slow_keys" => self.slow_keys = boolean(),
            "slow_keys_delay" => self.slow_keys_delay = int().unwrap_or(300) as u32,
            "bounce_keys" => self.bounce_keys = boolean(),
            "bounce_keys_delay" => self.bounce_keys_delay = int().unwrap_or(300) as u32,
            "tap_to_click" => self.tap_to_click = boolean(),
            "lid_off_when_docked" => self.lid_off_when_docked = boolean(),
            "natural_scroll" => self.natural_scroll = boolean(),
            "mouse_natural_scroll" => self.mouse_natural_scroll = (v != "same").then(|| v == "on"),
            "tap_and_drag" => self.tap_and_drag = boolean(),
            "disable_while_typing" => self.disable_while_typing = boolean(),
            "click_method" => {
                self.click_method = match v {
                    "areas" => ClickBy::Areas,
                    "fingers" => ClickBy::Fingers,
                    _ => ClickBy::Default,
                }
            }
            "scroll_method" => self.edge_scroll = v == "edge",
            "mouse_speed" => self.mouse_speed = v.parse().unwrap_or(0.0),
            "mouse_accel" => self.mouse_accel = Accel::named(v),
            "touchpad_speed" => self.touchpad_speed = v.parse().unwrap_or(0.0),
            "touchpad_accel" => self.touchpad_accel = Accel::named(v),
            "left_handed" => self.left_handed = boolean(),
            "middle_click_paste" => self.middle_click_paste = boolean(),
            "scroll_speed" => self.scroll_speed = v.parse().unwrap_or(1.0),
            "numlock" => self.numlock = boolean(),
            "layout_per_window" => self.layout_per_window = boolean(),
            "cursor_theme" => self.cursor_theme = v.to_string(),
            "screenshot_dir" => self.screenshot_dir = v.to_string(),
            "screenshot_edit" => self.screenshot_edit = v.to_string(),
            "cursor_size" => self.cursor_size = int().unwrap_or(24) as u32,
            "sdr_white" => self.sdr_white = int().unwrap_or(203).clamp(80, 600) as f64,
            "gestures" => self.gestures = boolean(),
            "gesture_up_down" => self.gesture_up_down_overview = v == "overview",
            "gesture_speed" => self.gesture_speed = v.parse().unwrap_or(1.0),
            "touch_gestures" => self.touch_gestures = boolean(),
            "touch_clicks" => self.touch_clicks = boolean(),
            "touch_edge_top" => self.touch_edge_top = EdgeSwipe::named(v),
            "touch_edge_bottom" => self.touch_edge_bottom = EdgeSwipe::named(v),
            "touch_output" => self.touch_output = v.to_string(),
            "pen_output" => self.pen_output = v.to_string(),
            "pen_button_1" => self.pen_buttons[0] = pen_button(v),
            "pen_button_2" => self.pen_buttons[1] = pen_button(v),
            "zoom_follows" => (self.zoom_follows_pointer, self.zoom_follows_focus) = (v != "focus", v != "pointer"),
            "zoom_step" => self.zoom_step = v.parse().unwrap_or(0.5),
            "zoom_max" => self.zoom_max = v.parse().unwrap_or(8.0),
            other => unreachable!("{other} is in SETTINGS but not read"),
        }
        self.values.insert(s.key, v.to_string());
        Ok(())
    }

    /// What depends on more than one line, once every line is read.
    fn finish(&mut self) {
        self.layout.gaps_out = self.value("gaps_out").and_then(|v| v.parse().ok()).unwrap_or(self.layout.gaps);
        self.layout.animation_speed = if self.animations { self.animation_speed } else { 0.0 };
        self.binds.clear();
        if self.default_binds {
            for line in DEFAULT_BINDS.lines() {
                let (combo, action) = line.split_once(' ').expect("a default binding is keys and an action");
                self.binds.push(parse_bind(combo, action).expect("the default bindings parse"));
            }
        }
        for (id, bind) in &self.user_binds {
            self.binds.retain(|b| crate::keys_id(&b.keys()) != *id);
            self.binds.extend(bind.clone());
        }
    }
}
