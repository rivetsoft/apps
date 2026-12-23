//! Everything a key can do in Rivet Cinema, each declared once: the menus, the controls' tips,
//! Quick Actions, the Keyboard page and the keys themselves read these (rivet_look::keys). The
//! keys follow YouTube's (K pauses, J and L seek). The ids are written in the settings file
//! (`keys.play_pause=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

const FILE: &str = "File";
const EDIT: &str = "Edit";
const PLAYBACK: &str = "Playback";
const SEEK: &str = "Seek";
const TRACKS: &str = "Audio and subtitles";
const VIEW: &str = "View";
const WINDOW: &str = "Window";

pub const OPEN: Action = standard::OPEN.titled("Open File…"); // check-app: allow (its words are action-ID in locales)
pub const OPEN_FOLDER: Action = standard::OPEN_FOLDER.titled("Open Folder…"); // check-app: allow (its words are action-ID in locales)
pub const DETAILS: Action = Action::new("details", "Details", FILE, "I").browse();
pub const CLOSE_WINDOW: Action = standard::CLOSE_WINDOW.keys("Ctrl+W");
pub const QUIT: Action = standard::QUIT;

pub const PREFERENCES: Action = standard::PREFERENCES.group(EDIT);

pub const PLAY_PAUSE: Action = Action::new("play_pause", "Play or Pause", PLAYBACK, "Space, K").browse();
pub const PREVIOUS: Action = Action::new("previous", "Previous", PLAYBACK, "P, PgUp").browse();
pub const NEXT: Action = Action::new("next", "Next", PLAYBACK, "N, PgDn").browse();
pub const START_OVER: Action = Action::new("start_over", "Start Over", PLAYBACK, "Home").browse();
pub const SLOWER: Action = Action::new("slower", "Slower", PLAYBACK, "[").browse();
pub const FASTER: Action = Action::new("faster", "Faster", PLAYBACK, "]").browse();
pub const NORMAL_SPEED: Action = Action::new("normal_speed", "Normal Speed", PLAYBACK, "Backspace").browse();
pub const VOLUME_UP: Action = Action::new("volume_up", "Volume Up", PLAYBACK, "Up").browse();
pub const VOLUME_DOWN: Action = Action::new("volume_down", "Volume Down", PLAYBACK, "Down").browse();
pub const MUTE: Action = Action::new("mute", "Mute", PLAYBACK, "M").browse();

pub const BACK_5: Action = Action::new("back_5", "Back 5 Seconds", SEEK, "Left").browse();
pub const FORWARD_5: Action = Action::new("forward_5", "Forward 5 Seconds", SEEK, "Right").browse();
pub const BACK_10: Action = Action::new("back_10", "Back 10 Seconds", SEEK, "J").browse();
pub const FORWARD_10: Action = Action::new("forward_10", "Forward 10 Seconds", SEEK, "L").browse();
pub const BACK_1: Action = Action::new("back_1", "Back 1 Second", SEEK, "Shift+Left").browse();
pub const FORWARD_1: Action = Action::new("forward_1", "Forward 1 Second", SEEK, "Shift+Right").browse();
pub const BACK_30: Action = Action::new("back_30", "Back 30 Seconds", SEEK, "Ctrl+Left").browse();
pub const FORWARD_30: Action = Action::new("forward_30", "Forward 30 Seconds", SEEK, "Ctrl+Right").browse();
pub const FRAME_BACK: Action = Action::new("frame_back", "A Frame Back", SEEK, ",").browse();
pub const FRAME_FORWARD: Action = Action::new("frame_forward", "A Frame Forward", SEEK, ".").browse();

pub const AUDIO_TRACK: Action = Action::new("next_audio", "Next Audio Track", TRACKS, "A").browse();
pub const SUBTITLES: Action = Action::new("next_subtitles", "Next Subtitles", TRACKS, "S").browse();
pub const SUBTITLES_EARLIER: Action = Action::new("subtitles_earlier", "Subtitles Earlier", TRACKS, "Z").browse();
pub const SUBTITLES_LATER: Action = Action::new("subtitles_later", "Subtitles Later", TRACKS, "X").browse();

pub const QUEUE: Action = Action::new("queue", "Queue", VIEW, "Q").browse();
pub const ON_TOP: Action = Action::new("on_top", "Keep on Top", VIEW, "T").browse();
pub const FULL_SCREEN: Action = standard::FULL_SCREEN.keys("F, F11").titled("Full Screen").browse(); // check-app: allow (rivet-look's action-full_screen has these words)
pub const MENU_BAR: Action = standard::MENU_BAR.titled("Show Menu Bar").group(VIEW); // check-app: allow (its words are action-ID in locales)

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS;
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS;
pub const ABOUT: Action = Action::new("about", "About Rivet Cinema", WINDOW, "");

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[
    OPEN,
    OPEN_FOLDER,
    DETAILS,
    CLOSE_WINDOW,
    QUIT,
    PREFERENCES,
    PLAY_PAUSE,
    PREVIOUS,
    NEXT,
    START_OVER,
    SLOWER,
    FASTER,
    NORMAL_SPEED,
    VOLUME_UP,
    VOLUME_DOWN,
    MUTE,
    BACK_5,
    FORWARD_5,
    BACK_10,
    FORWARD_10,
    BACK_1,
    FORWARD_1,
    BACK_30,
    FORWARD_30,
    FRAME_BACK,
    FRAME_FORWARD,
    AUDIO_TRACK,
    SUBTITLES,
    SUBTITLES_EARLIER,
    SUBTITLES_LATER,
    QUEUE,
    ON_TOP,
    FULL_SCREEN,
    MENU_BAR,
    QUICK_ACTIONS,
    KEYBOARD_SHORTCUTS,
    ABOUT,
];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[Fixed { group: SEEK, label: "Go to a tenth of the way", keys: "0 to 9" }, Fixed { group: VIEW, label: "Leave full screen or the small window", keys: "Esc" }];

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Key, Modifiers};
    use rivet_look::keys::Keymap;

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    fn press(key: Key, modifiers: Modifiers) -> Vec<&'static str> {
        let mut events = vec![Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers }];
        Keymap::new(ALL).take_from(&mut events, modifiers, |_| true)
    }

    #[test]
    fn seeking_follows_the_modifiers() {
        assert_eq!(press(Key::ArrowLeft, Modifiers::NONE), ["back_5"]);
        assert_eq!(press(Key::ArrowLeft, Modifiers::SHIFT), ["back_1"]);
        assert_eq!(press(Key::ArrowRight, Modifiers::COMMAND), ["forward_30"]);
        assert_eq!(press(Key::Comma, Modifiers::NONE), ["frame_back"]);
        assert_eq!(press(Key::CloseBracket, Modifiers::NONE), ["faster"]);
    }

    #[test]
    fn f11_fills_the_screen_beside_f_and_page_keys_change_files() {
        assert_eq!(press(Key::F11, Modifiers::NONE), ["full_screen"]);
        assert_eq!(press(Key::F, Modifiers::NONE), ["full_screen"]);
        assert_eq!(press(Key::PageDown, Modifiers::NONE), ["next"]);
        assert_eq!(press(Key::W, Modifiers::COMMAND), ["close_window"]);
    }
}
