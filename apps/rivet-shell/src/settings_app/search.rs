//! Searching the settings from the sidebar: an index of every setting (its page, the card it's
//! in, other words people may type for it), matched word by word as the query is typed. Picking
//! a result opens its page, scrolls to its card and outlines it for a moment; a panel item's
//! options open its gear's card.

use eframe::egui::{self, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::search::{SearchBox, SearchKey};
use rivet_look::theme::r_md;

use rivet_i18n::t;

use super::Page;

/// A setting that can be found.
pub struct Entry {
    pub page: Page,
    /// The card it's in (a `section` title on its page; empty: the page's top).
    pub section: &'static str,
    pub title: &'static str,
    /// Other words for it.
    pub words: &'static str,
    /// A panel item whose options hold it.
    pub item: Option<&'static str>,
    /// Only in the Advanced view: Simple shows no control for it.
    pub advanced: bool,
}

const fn e(page: Page, section: &'static str, title: &'static str, words: &'static str) -> Entry {
    Entry { page, section, title, words, item: None, advanced: false }
}

/// A setting only the Advanced view shows.
const fn adv(page: Page, section: &'static str, title: &'static str, words: &'static str) -> Entry {
    Entry { page, section, title, words, item: None, advanced: true }
}

const fn item(id: &'static str, title: &'static str, words: &'static str) -> Entry {
    Entry { page: Page::Panel, section: "", title, words, item: Some(id), advanced: false }
}

/// A card's title in the person's language: the message `section-SLUG`, made from the English
/// title the code and the index keep, or the English when there's none.
pub fn section_words(en: &str) -> String {
    crate::I18N.get(&format!("section-{}", rivet_i18n::slug(en))).unwrap_or(en).to_string()
}

impl Entry {
    /// Its title in the person's language: the message `find-SLUG`, from the English title.
    pub fn title_words(&self) -> &'static str {
        crate::word(&format!("find-{}", rivet_i18n::slug(self.title)), self.title)
    }

    /// Its other words in the person's language (`find-SLUG-words`), which search matches
    /// besides the English ones.
    fn words_here(&self) -> &'static str {
        crate::word(&format!("find-{}-words", rivet_i18n::slug(self.title)), self.words)
    }
}

pub const INDEX: &[Entry] = &[
    // Network, Bluetooth, Sound
    e(Page::Network, "Wi-Fi", "Wi-Fi", "wifi wireless network internet join connect password ssid forget"),
    e(Page::Network, "Wired", "Wired connection", "ethernet cable lan network address ip speed connect disconnect"),
    e(Page::Network, "Wi-Fi", "Join another network", "hidden enterprise wpa2 wpa3 peap ttls tls certificate eduroam username"),
    e(Page::Network, "Wi-Fi", "Network details", "ipv4 ipv6 dhcp manual static address gateway dns proxy metered automatic share qr code"),
    e(Page::Network, "Hotspot", "Hotspot", "share internet connection tether access point wifi qr code"),
    e(Page::Bluetooth, "Bluetooth", "Bluetooth", "wireless turn on off adapter"),
    e(Page::Bluetooth, "My devices", "Paired devices", "bluetooth headphones keyboard mouse connect disconnect forget battery trust sound profile send file"),
    e(Page::Bluetooth, "Devices nearby", "Pair a device", "bluetooth new discover scan look pin passkey code"),
    e(Page::Vpn, "Connections", "VPN connections", "wireguard openvpn networkmanager connect disconnect private tunnel import conf ovpn file forget"),
    e(Page::Vpn, "Tailscale", "Tailscale", "vpn tailnet exit node connect"),
    e(Page::Vpn, "ZeroTier", "ZeroTier networks", "vpn join leave network id"),
    adv(Page::Vpn, "Quick settings", "The VPN in quick settings", "block toggle tile switch which"),
    e(Page::Sound, "Output", "Sound output and volume", "speaker headphones audio loud mute device hdmi"),
    e(Page::Sound, "Input", "Microphone", "sound input record audio mute level"),
    e(Page::Sound, "Apps", "Volume of each app", "sound mixer audio per application move output"),
    e(Page::Passwords, "Saved passwords", "Saved passwords", "keyring secrets lockbox copy delete search unlock wallet"),
    e(Page::Passwords, "Keyring", "Keyring password", "change password lock now screen locks sleep suspend lockbox"),
    e(Page::Printers, "", "Printers", "print printing cups queue job paused offline paper default test page remove"),
    e(Page::Privacy, "App permissions", "App permissions", "privacy portal flatpak sandbox allow deny screenshot wallpaper camera microphone location background ask again reset"),
    e(Page::Privacy, "Added apps", "Added apps", "web app launcher shortcut portal browser install remove"),
    e(Page::Notifications, "Apps", "Notifications from each app", "portal flatpak app mute block allow turn off"),
    e(Page::Printers, "Add a printer", "Add a printer", "find network usb wifi ipp airprint install new"),
    // Wallpaper
    e(Page::Wallpaper, "Wallpaper", "Wallpaper", "background picture image photo desktop"),
    e(Page::Wallpaper, "Wallpaper", "Wallpaper folder", "directory pictures path choose picker browse recent"),
    e(Page::Wallpaper, "Wallpaper", "Choose a picture", "file picker browse any image"),
    e(Page::Wallpaper, "Wallpaper", "No wallpaper", "plain background solid colour color none"),
    e(Page::Appearance, "Borders", "Borders: panels, popups and menus, windows", "outline ink line edge frame stroke border panel dock popup menu window softcore retro"),
    e(Page::Appearance, "Light and motion", "Light on the panels", "glow pointer hover light tracking sweep shine bar panel eye candy effect"),
    e(Page::Appearance, "Light and motion", "How pop-ups open", "animation motion spring strength bouncy unfold blur soft focus open close popups notifications launcher quick settings calendar"),
    e(Page::Appearance, "Title bars", "Title bars", "decorations window buttons close minimize maximize traffic lights left right side height app icon unfocused gtk kde frame"),
    e(Page::Appearance, "Cursor", "Cursor theme and size", "pointer mouse arrow hand theme size bigger smaller retro modern glass xcursor"),
    e(Page::Appearance, "Style", "Style: modern or retro", "look retro modern sticker ink outline shadow tag website classic flat calm loud quiet strong border"),
    e(Page::Appearance, "Colors", "Colors from the wallpaper", "matugen colours dynamic material you scheme generate"),
    e(Page::Appearance, "Colors", "Color scheme: dark or light", "matugen colours mode theme"),
    e(Page::Appearance, "Colors", "Color scheme style", "matugen tonal spot vibrant expressive monochrome rainbow fidelity neutral content fruit salad"),
    e(Page::Wallpaper, "Wallpaper", "Wallpaper per screen", "monitor output display each different own picture multi"),
    e(Page::Wallpaper, "Transition", "Wallpaper transition", "animation fade wipe slide grow duration change effect"),
    e(Page::Appearance, "Colors", "Color contrast", "matugen colours stronger softer"),
    adv(Page::Appearance, "Colors", "Screen the colors are made from", "matugen colours primary monitor output extract source"),
    e(Page::Appearance, "Colors", "Add Rivet's colors to matugen", "template config install"),
    // Appearance
    e(Page::Appearance, "Colors", "Where the colors come from", "wallpaper palette accent follow desktop colours matugen system source theme"),
    e(Page::Appearance, "Colors", "Light or dark", "theme mode dark light system appearance style"),
    e(Page::Appearance, "Colors", "Accent color", "colour highlight tint"),
    e(Page::Appearance, "Colors", "Color palette", "colours scheme theme preset built-in nord dracula gruvbox catppuccin solarized tokyo night one dark without matugen"),
    e(Page::Appearance, "Colors", "Surface color", "background colour surface black slate navy paper custom own tint base"),
    e(Page::Appearance, "Icons", "Icon theme", "icons apps tray papirus adwaita breeze system installed set"),
    e(Page::Appearance, "Dynamic icons", "Icons drawn in your colors", "icons tiles shape squircle circle finish glass ink ring folders files colors wallpaper accent theme dynamic"),
    e(Page::Applications, "Terminals and editors", "Terminals and editors in the theme's colors", "applications apps kitty ghostty alacritty foot zed btop terminal editor colour scheme match wallpaper"),
    e(Page::Applications, "Other apps", "Discord and btop in the theme's colors", "applications apps discord betterdiscord vencord vesktop equibop btop chat system monitor colour scheme match wallpaper"),
    e(Page::Applications, "Apps built with Qt", "Apps built with Qt in the theme's colors", "applications apps qt qt6ct qt5ct kde vlc keepassxc colour scheme match wallpaper"),
    e(Page::Applications, "Browser colors", "Browsers in the theme's color", "applications apps chromium chrome brave edge helium web browser theme colour match wallpaper"),
    e(Page::Appearance, "Color use", "Secondary and tertiary colors", "other colourful colorful palette how much accent only some a lot"),
    e(Page::Appearance, "Text", "Font", "typeface family text lettering"),
    e(Page::Appearance, "Text", "Text size", "font scale bigger smaller large small zoom"),
    e(Page::Accessibility, "Seeing", "High contrast", "accessibility a11y contrast vision low sight readable outline black white strong"),
    e(Page::Accessibility, "Seeing", "Larger text", "accessibility a11y text size font scale bigger large print zoom vision every app"),
    e(Page::Accessibility, "On-screen keyboard", "On-screen keyboard", "accessibility a11y osk virtual keyboard touch type click keys pointer mouse dwell hover sticky"),
    e(Page::Keyboard, "Input methods", "Input methods", "ime fcitx5 ibus chinese japanese korean pinyin mozc hangul cjk language keyboard typing xmodifiers"),
    e(Page::Keyboard, "Layouts", "Keyboard layouts", "language variant switch qwerty azerty dvorak colemak"),
    e(Page::Keyboard, "Typing", "Key repeat", "delay rate speed hold num lock"),
    e(Page::Keyboard, "Special keys", "Caps Lock and Compose key", "escape control accents special characters"),
    e(Page::Mouse, "Pointer", "Mouse speed", "pointer sensitivity acceleration left handed primary button middle click paste"),
    e(Page::Mouse, "Scrolling", "Mouse scrolling", "natural scroll wheel speed direction reverse"),
    e(Page::Touchpad, "Clicking", "Tap to click", "touchpad trackpad tap drag right click"),
    e(Page::Touchpad, "Scrolling", "Touchpad scrolling", "natural two finger edge trackpad"),
    e(Page::Touchpad, "Gestures", "Touchpad gestures", "swipe three fingers workspaces overview trackpad"),
    e(Page::PenTouch, "Pen tablet", "Pen tablet", "drawing tablet stylus buttons screen display map"),
    e(Page::PenTouch, "Touchscreen", "Touchscreen", "touch screen display map"),
    e(Page::Accessibility, "Motion", "Reduce motion", "accessibility a11y animations animation motion sickness still stop slide fade bounce spring"),
    e(Page::Appearance, "Panels and dock", "Panel and dock look", "corners radius rounded opacity transparency outline border"),
    e(Page::Appearance, "Panels and dock", "Panel popups float or attach", "popup widget float floating attached adhere joined drawer calendar quick settings menu"),
    e(Page::Appearance, "Panels and dock", "Panel and dock colors", "background tint primary secondary tertiary highlight colour"),
    // Panels
    e(Page::Panel, "", "Panels", "bar top bottom taskbar status"),
    // Softcore (only found under Softcore)
    e(Page::Softcore, "", "Softcore", "compositor window manager windows tiling scrolling columns settings"),
    adv(Page::Softcore, "", "Key bindings", "softcore keyboard shortcuts hotkeys keys bind spawn mod super"),
    e(Page::Softcore, "", "Keyboard layout and key repeat", "softcore xkb language variant options repeat delay rate"),
    e(Page::Softcore, "", "Touchpad: tap to click and natural scrolling", "softcore pointer mouse trackpad cursor size theme"),
    e(Page::Softcore, "", "Columns and the overview", "softcore column widths scroll vertical horizontal tabs scratchpad"),
    e(Page::Softcore, "", "Blur and animations", "softcore motion speed see-through transparent shadow"),
    e(Page::Displays, "", "Displays", "screens monitors outputs arrangement position"),
    e(Page::Displays, "", "Resolution and refresh rate", "display monitor mode hz hertz size"),
    e(Page::Displays, "", "Display scale", "monitor scaling hidpi fractional zoom percent"),
    e(Page::Displays, "", "Rotate a screen", "display monitor rotation portrait turn vrr variable refresh"),
    e(Page::Displays, "", "HDR and color profile", "high dynamic range sdr white brightness nits icc icm calibration softcore"),
    e(Page::Displays, "", "Turn screens off", "blank monitor sleep power dpms now"),
    e(Page::Displays, "Night Light", "Night light", "warmth kelvin temperature blue light schedule sunset sunrise"),
    e(Page::Panel, "", "Panel position", "edge top bottom left right side vertical move"),
    e(Page::Panel, "Look", "Panel offset and room before windows", "margin distance from the screen edge reserved space gap exclusive zone"),
    e(Page::Panel, "", "Spacer", "panel item gap empty room space between items"),
    e(Page::Panel, "", "Panel length", "percent width height short narrow part of the screen placed start center end"),
    e(Page::Panel, "", "Hide the panel", "auto-hide smart hide slide away panel hiding"),
    e(Page::Panel, "", "Panel shape: floating, edge to edge or islands", "panel shape style rounded margin full width islands pills"),
    e(Page::Panel, "", "Panel screen", "monitor output display every screen"),
    e(Page::Panel, "", "Add or remove a panel", "new duplicate second panel"),
    adv(Page::Panel, "", "Sub panels", "sub panel drawer shelf extra hidden panel roll out reveal stay open attach key binding"),
    e(Page::Panel, "", "Panel items", "zones left center centre right drag reorder widgets add launcher network bluetooth media notifications power"),
    item("launcher", "Launcher icon", "apps menu start button symbol logo distro distributor grid custom picture image"),
    item("clock", "Clock format", "time date 24 hour 12 hour am pm strftime custom seconds"),
    item("workspaces", "Workspace indicator", "style look pills dots numbers names hide empty scroll switch"),
    item("ai", "AI usage", "claude codex grok openrouter deepseek limits quota usage pin keys"),
    item("weather", "Weather in the panel", "forecast temperature place city town location celsius fahrenheit units rain"),
    item("volume", "Volume in the panel", "sound audio speaker icon percent scroll mute"),
    item("brightness", "Brightness in the panel", "screen backlight icon percent scroll"),
    item("battery", "Battery in the panel", "power charge icon percent hide charged full"),
    item("power", "Power menu layout", "style shut down shutdown restart reboot log out lock suspend menu dialog row confirm ask countdown"),
    item("dock", "Dock in the panel", "pinned apps taskbar launcher favorites favourites open running panel item"),
    item("tray", "System tray", "status icons notifier appindicator tray recolor recolour monochrome passive idle"),
    e(Page::DateTime, "Clock", "Time and date format", "24 hour 12 hour am pm clock panel"),
    e(Page::DateTime, "Time", "Set the time automatically", "clock network ntp sync"),
    e(Page::DateTime, "Time zone", "Time zone", "timezone city region location daylight saving"),
    e(Page::Region, "Language", "Language", "locale translation region english german french spanish japanese chinese"),
    e(Page::Region, "Language", "Formats", "locale numbers dates currency money paper units region"),
    // Dock
    e(Page::Dock, "Dock", "Show the dock", "dock enable disable taskbar"),
    e(Page::Dock, "Dock", "Dock icon size", "bigger smaller scale"),
    e(Page::Dock, "Dock", "Hide the dock", "auto-hide autohide smart hide"),
    e(Page::Dock, "Dock", "Keep windows clear of the dock", "reserve space exclusive zone overlap"),
    e(Page::Dock, "Dock", "Dots under running apps", "indicator open windows"),
    e(Page::Dock, "Dock", "Show open apps in the dock", "running unpinned windows"),
    e(Page::Dock, "Look", "Dock look", "corners radius opacity background tint highlight outline colour primary secondary tertiary"),
    e(Page::Dock, "Pinned apps", "Pinned apps", "favourites favorites add remove reorder pin unpin"),
    // Widgets
    e(Page::Launcher, "Layout", "Launcher as a grid or a list", "apps menu view rows icons tiles"),
    e(Page::Launcher, "Layout", "Launcher in the middle or from the panel", "center centre attach affix panel position place where opens"),
    item("quick-settings", "Quick settings symbol", "icon sliders switches toggles tiles gear control center"),
    adv(Page::Launcher, "Text", "Launcher font", "typeface family text lettering own"),
    e(Page::Launcher, "Layout", "Launcher size", "small medium large width height bigger"),
    e(Page::Launcher, "Layout", "Launcher icon size", "apps icons bigger smaller"),
    e(Page::Launcher, "Hidden apps", "Hidden apps", "hide show remove visible launcher"),
    e(Page::Launcher, "As you type", "Answer sums in the launcher", "calculator calc math"),
    e(Page::Launcher, "Files", "Find files from the launcher", "search documents contents text inside pdf index folders exclude rebuild"),
    e(Page::Launcher, "Behind the launcher", "Dim the screen behind the launcher", "darken overlay background"),
    adv(Page::Launcher, "Keys", "Open the launcher with a key", "bind shortcut hotkey msg"),
    e(Page::Plugins, "Installed", "Plugins", "extensions addons add-ons third-party official panel item install enable"),
    e(Page::Tools, "", "AI Tools", "assistant mcp claude codex chatgpt agent automation allow ask permission copy setup"),
    adv(Page::Plugins, "Hooks", "Hooks", "run a command script event on lock unlock idle wallpaper notification workspace media"),
    e(Page::Widgets, "On the desktop", "Edit the desktop's widgets", "widget clock date move resize place add remove display monitor"),
    e(Page::Desktop, "HUD", "HUD", "dashboard hub hot corner key apps grid calendar events music"),
    e(Page::Desktop, "Overview", "Overview", "dashboard clock click tabs media calendar quick settings weather wallpaper"),
    e(Page::Desktop, "Overview tabs", "Overview tabs", "order show hide media calendar quick settings weather wallpaper"),
    e(Page::Desktop, "HUD", "Open the HUD from a corner", "hot corner top left right bottom"),
    e(Page::Idle, "Lock screen", "Lock screen layout", "lock screen layout widgets sidebar sticker poster desk modern retro style look"),
    e(Page::Idle, "Lock screen", "What the lock screen shows", "lock screen date picture avatar name battery music media playing player controls"),
    e(Page::Idle, "Lock screen", "Lock screen wallpaper", "lock screen wallpaper blur darken dim background"),
    e(Page::Idle, "Lock screen", "Lock screen message", "lock screen login message note text line lost found contact owner"),
    e(Page::Idle, "Lock screen", "Lock screen buttons", "lock screen suspend restart shut down power buttons"),
    e(Page::Idle, "Passwords", "Ask for the password for administrator rights", "polkit authentication agent prompt pkexec sudo root admin authorize"),
    e(Page::Widgets, "On the desktop", "Widgets side", "left right"),
    e(Page::User, "You", "Your picture", "avatar face photo profile system user account name lock login"),
    e(Page::User, "Password", "Change your password", "login passwd sign in account"),
    e(Page::User, "Other users", "Other users", "add remove account administrator admin people"),
    e(Page::User, "Weather", "Weather place and units", "city town location celsius fahrenheit forecast"),
    e(Page::Accounts, "", "Online Accounts", "accounts google gmail microsoft outlook icloud yahoo fastmail aol sign in app password mail calendar contacts"),
    e(Page::Accounts, "", "Your own Google or Microsoft app", "client id secret oauth own app sign in"),
    e(Page::BurrowBubble, "", "Burrow Bubble", "server cloud sync pair pairing code self-hosted forget disconnect devices"),
    e(Page::Profiles, "", "Import / Export", "profiles profile backup back up export import restore undo save setup copy another computer burrow bubble"),
    // Notifications
    e(Page::Notifications, "Notifications", "Notifications", "popups toasts cards history mako dunst corner position place width timeout duration seconds how many"),
    e(Page::Notifications, "Screenshots", "Screenshots", "screenshot capture edit image mark up annotate crop snip satty swappy after"),
    e(Page::Notifications, "Notification look", "Notification look", "cards corners radius opacity color background outline border style"),
    e(Page::Notifications, "Volume and brightness pop-up", "Volume and brightness pop-up", "osd on-screen display indicator popup position place top middle bottom size color primary secondary tertiary duration caps num lock"),
    e(Page::DefaultApps, "Default apps", "Default apps", "applications open with file types associations mimeapps defaults choose"),
    e(Page::DefaultApps, "Default apps", "Default web browser", "browser internet web links http firefox chrome"),
    e(Page::DefaultApps, "Default apps", "Default email app", "mail mailto client thunderbird"),
    e(Page::DefaultApps, "Default apps", "Default file manager", "files folders directory browse"),
    e(Page::DefaultApps, "Default apps", "Default terminal", "terminal emulator console shell open in terminal xdg-terminal-exec"),
    e(Page::DefaultApps, "Default apps", "Default text editor", "editor text code plain source"),
    e(Page::DefaultApps, "Default apps", "Default music and video players", "audio media player video movie songs"),
    e(Page::DefaultApps, "Default apps", "Default picture viewer", "image photo pictures viewer"),
    e(Page::DefaultApps, "Default apps", "Default PDF and document reader", "pdf documents reader comics epub"),
    e(Page::DefaultApps, "Default apps", "Default archive manager", "zip tar archives compress extract"),
    e(Page::Updates, "System updates", "System updates", "upgrade packages flatpak pacman rivet manager"),
    e(Page::Updates, "Tray", "Update tray icon", "notification check how often rivet manager"),
    e(Page::Updates, "Versions", "Update channel", "stable alpha edge nightly prerelease versions"),
    e(Page::LoginScreen, "Login screen", "Login screen", "greeter sign in greetd display manager"),
    e(Page::LoginScreen, "Look", "Login screen wallpaper", "greeter background colors theme before login"),
    e(Page::LoginScreen, "Signing in", "Automatic login", "autologin without password default session desktop"),
    e(Page::LoginScreen, "People", "Users on the login screen", "hide account list show people"),
    e(Page::Startup, "Startup apps", "Startup apps", "autostart sign in login boot launch automatically open"),
    e(Page::Startup, "Add", "Add a startup app", "autostart command script run at login"),
    e(Page::DefaultApps, "Default apps", "Default calendar", "ics calendar events webcal"),
    e(Page::Clipboard, "Clipboard history", "Clipboard history", "copy paste copies clipboard manager history pin remember keep restart save passwords"),
    adv(Page::Notifications, "Keys", "Keyboard shortcuts", "keys bind hotkeys commands msg launcher"),
    // Presets in the Simple view (the Advanced controls they set are found above too)
    e(Page::Appearance, "Window Look", "Window gaps, borders and corners", "gaps border corners rounded shadows unfocused opacity snug comfy roomy windows compositor niri hyprland sway mango"),
    e(Page::Panel, "Look", "Panel size: compact, regular or roomy", "height thickness width spacing between items compact roomy small big"),
    e(Page::Softcore, "", "Animations: off, smooth or snappy", "softcore motion speed fast slow snappy smooth off"),
    e(Page::Idle, "When idle", "When the screen dims, locks and sleeps", "idle timing dim lock suspend screens off battery saver balanced relaxed minutes"),
    // About
    e(Page::About, "", "About Rivet Shell", "version license"),
];

/// Where an entry is, for people: "Dock › Pinned apps".
pub fn place(en: &Entry) -> String {
    match (en.item, en.section) {
        (Some(id), _) => format!("{} › {}", Page::Panel.label(), crate::panels::label(id)),
        (None, "") => en.page.label().to_string(),
        (None, s) if s == en.title || section_words(s) == en.page.label() => en.page.label().to_string(),
        (None, s) => format!("{} › {}", en.page.label(), section_words(s)),
    }
}

/// The entries matching `query`, best first: every word of it is found in the entry, and
/// matches in the title rank above matches in its other words.
pub fn find(query: &str) -> Vec<&'static Entry> {
    let words: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(i32, usize, &Entry)> = INDEX.iter().enumerate().filter(|(_, en)| en.page.shown() && super::inputs::card_shown(en.page, en.section, super::inputs::plugged())).filter_map(|(i, en)| score(en, &words).map(|s| (s, i, en))).collect();
    hits.sort_by_key(|h| (-h.0, h.1));
    hits.into_iter().map(|h| h.2).collect()
}

/// How well `en` matches every one of `words` (lowercase), or None when one isn't found.
fn score(en: &Entry, words: &[String]) -> Option<i32> {
    // The person's language first; the English words are found too, ranked as other words.
    let title = en.title_words().to_lowercase();
    let rest = format!("{} {} {} {} {} {} {} {}", en.page.label(), section_words(en.section), en.words_here(), en.item.map(crate::panels::label).unwrap_or_default(), en.title, en.section, en.words, en.page.english()).to_lowercase();
    let mut score = 0;
    for w in words {
        if title.split(|c: char| !c.is_alphanumeric()).any(|t| t.starts_with(w.as_str())) {
            score += 4;
        } else if title.contains(w.as_str()) {
            score += 3;
        } else if rest.split(|c: char| !c.is_alphanumeric()).any(|t| t.starts_with(w.as_str())) {
            score += 2;
        } else if rest.contains(w.as_str()) {
            score += 1;
        } else {
            return None;
        }
    }
    if words.first().is_some_and(|w| title.starts_with(w.as_str())) {
        score += 2;
    }
    Some(score)
}

/// The card being shown after a search: its title and when it was picked.
#[derive(Clone)]
struct Reveal {
    section: String,
    at: f64,
    scrolled: bool,
    /// Outlined a moment once it's there (a search's pick; not a jump from the sidebar).
    outline: bool,
}

fn reveal_id() -> egui::Id {
    egui::Id::unique("shell-settings-reveal")
}

/// Show the card titled `section` on the next page drawn.
pub fn reveal(ctx: &egui::Context, section: &str) {
    let at = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(reveal_id(), Reveal { section: section.to_string(), at, scrolled: false, outline: true }));
}

/// Scroll to the card titled `section` on the next page drawn, without outlining it.
pub fn jump(ctx: &egui::Context, section: &str) {
    let at = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(reveal_id(), Reveal { section: section.to_string(), at, scrolled: false, outline: false }));
}

const GLOW: f64 = 1.8;

/// After a card titled `title` is drawn at `r`: scroll to it and outline it when it's the one
/// a search picked.
pub fn mark(ui: &mut egui::Ui, title: &str, r: Rect) {
    let ctx = ui.ctx().clone();
    let Some(mut rv) = ctx.data(|d| d.get_temp::<Reveal>(reveal_id())) else { return };
    if rv.section != title {
        return;
    }
    if !rv.scrolled {
        ui.scroll_to_rect(r.expand(30.0), Some(egui::Align::TOP));
        rv.scrolled = true;
        ctx.data_mut(|d| d.insert_temp(reveal_id(), rv.clone()));
    }
    let t = ctx.input(|i| i.time) - rv.at;
    if t > GLOW || !rv.outline {
        ctx.data_mut(|d| d.remove::<Reveal>(reveal_id()));
        return;
    }
    // Holds, then fades.
    let a = if t < GLOW * 0.5 { 1.0 } else { (1.0 - (t - GLOW * 0.5) / (GLOW * 0.5)) as f32 };
    let accent = ui.visuals().selection.bg_fill;
    ui.painter().rect_stroke(r.expand(3.0), r_md(), Stroke::new(2.0, accent.gamma_multiply(a)), egui::StrokeKind::Outside);
    ctx.request_repaint();
}

/// The search box's id, in the overview and the sidebar alike, so the keyboard stays in it
/// when typing in the overview brings the sidebar.
pub const FIELD: &str = "shell-settings-search";

/// The search box's id, for the keyboard to be put on it.
pub fn field_id() -> egui::Id {
    egui::Id::unique(egui::Id::unique(FIELD))
}

/// The overview's search box. Ctrl+F focuses it; Escape clears it.
pub fn field(ui: &mut egui::Ui, query: &mut String) -> egui::Response {
    SearchBox::new(query, egui::Id::unique(FIELD), t!("settings-search-settings")).show(ui).response
}

/// The results under the box; returns the one picked (clicked, or Enter for the one marked).
/// `sel` is the marked one, moved with the arrow keys the box hands on.
/// In the Simple view, a setting only Advanced shows says so on its right.
pub fn results(ui: &mut egui::Ui, hits: &[&'static Entry], sel: &mut usize, key: Option<SearchKey>, chosen: Option<&'static str>, simple: bool) -> Option<&'static Entry> {
    let v = ui.visuals().clone();
    let side = rivet_look::windows::sidebar_fill(&v);
    let mut picked = None;
    if hits.is_empty() {
        ui.add_space(8.0);
        ui.label(egui::RichText::new(t!("search-no-settings-match")).color(v.weak_text_color()).size(12.5 * rivet_look::fonts::scale()));
        return None;
    }
    *sel = (*sel).min(hits.len() - 1);
    match key {
        Some(SearchKey::Down) => *sel = (*sel + 1).min(hits.len() - 1),
        Some(SearchKey::Up) => *sel = sel.saturating_sub(1),
        Some(SearchKey::Enter) => picked = Some(hits[*sel]),
        _ => {}
    }
    let keys = ui.memory(|m| m.has_focus(field_id()));
    let n = hits.len();
    ui.label(egui::RichText::new(t!("search-results", count = n)).color(v.weak_text_color()).size(11.5 * rivet_look::fonts::scale()));
    for (k, en) in hits.iter().enumerate() {
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::click());
        let on = chosen == Some(en.title);
        let about = if simple && en.advanced { t!("search-in-advanced", place = place(en)) } else { place(en) };
        let resp = resp.role(Role::ListBoxOption, en.title_words()).selected(on).described(about);
        let ink = rivet_look::list::paint(ui.painter(), r, &v, side, on, resp.hovered() || (keys && k == *sel), None);
        let p = ui.painter();
        let mut room = r.width() - 20.0;
        if simple && en.advanced {
            let tag = p.layout_no_wrap(t!("settings-advanced").into(), rivet_look::fonts::ui_font(10.5), ink.weak);
            let tr = Rect::from_min_size(Pos2::new(r.right() - tag.size().x - 18.0, r.top() + 6.0), tag.size() + Vec2::new(8.0, 2.0));
            p.rect_stroke(tr, r_md(), Stroke::new(1.0, ink.weak.gamma_multiply(0.6)), egui::StrokeKind::Inside);
            p.galley(tr.min + Vec2::new(4.0, 1.0), tag, ink.weak);
            room -= tr.width() + 6.0;
        }
        let g = rivet_look::widgets::one_line(p, en.title_words(), rivet_look::fonts::ui_font(13.0), ink.text, room);
        p.galley(Pos2::new(r.left() + 10.0, r.top() + 6.0), g, ink.text);
        let g = rivet_look::widgets::one_line(p, &place(en), rivet_look::fonts::ui_font(11.5), ink.weak, r.width() - 20.0);
        p.galley(Pos2::new(r.left() + 10.0, r.top() + 24.0), g, ink.weak);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            *sel = k;
            picked = Some(*en);
        }
    }
    picked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds() {
        let first = |q: &str| find(q).first().map(|e| e.title);
        assert_eq!(first("accent"), Some("Accent color"));
        assert_eq!(first("dock size"), Some("Dock icon size"));
        assert_eq!(first("24 hour"), Some("Clock format"));
        assert_eq!(first("autohide"), Some("Hide the dock"));
        assert_eq!(first("default terminal"), Some("Default terminal"));
        assert_eq!(first("default browser"), Some("Default web browser"));
        assert!(find("battery").iter().any(|e| e.item == Some("battery")));
        assert!(find("zzz").is_empty());
        assert!(find("  ").is_empty());
    }

    #[test]
    fn moved_pages_found() {
        // Whether a page is shown depends on this computer, so the index is matched as is.
        let finds = |q: &str, page: Page| {
            let words: Vec<String> = q.split_whitespace().map(String::from).collect();
            INDEX.iter().any(|en| en.page == page && score(en, &words).is_some())
        };
        for q in ["keys", "windows", "key bindings"] {
            assert!(finds(q, Page::Softcore), "{q} finds Softcore");
        }
        for q in ["profile", "backup", "import", "export"] {
            assert!(finds(q, Page::Profiles), "{q} finds Import / Export");
        }
        assert!(finds("accounts", Page::Accounts));
        assert!(finds("user", Page::User));
        // Pages and cards that were renamed are still found by their old names.
        assert!(finds("system user", Page::User));
        for q in ["applications", "discord", "qt apps"] {
            assert!(finds(q, Page::Applications), "{q} finds App Colors");
        }
        assert!(finds("setup", Page::Profiles));
    }

    #[test]
    fn sections_exist() {
        // Every card an entry points to is one a page draws (checked against the source).
        let src = [
            include_str!("../settings_app.rs"),
            include_str!("wallpaper.rs"),
            include_str!("look_opts.rs"),
            include_str!("launcher.rs"),
            include_str!("plugins.rs"),
            include_str!("colors.rs"),
            include_str!("icon_pick.rs"),
            include_str!("idle_lock.rs"),
            include_str!("browser_colors.rs"),
            include_str!("themed_apps.rs"),
            include_str!("user_page.rs"),
            include_str!("connect.rs"),
            include_str!("sound.rs"),
            include_str!("vpn_page.rs"),
            include_str!("net_more.rs"),
            include_str!("printers_page.rs"),
            include_str!("passwords_page.rs"),
            include_str!("privacy_page.rs"),
            include_str!("default_apps.rs"),
            include_str!("window_look.rs"),
            include_str!("cursor_pick.rs"),
            include_str!("dynamic_icons.rs"),
            include_str!("night.rs"),
            include_str!("desktop_page.rs"),
            include_str!("title_bars.rs"),
            include_str!("access_page.rs"),
            include_str!("datetime_page.rs"),
            include_str!("region_page.rs"),
            include_str!("inputs.rs"),
            include_str!("startup_page.rs"),
            include_str!("login_page.rs"),
            include_str!("updates_page.rs"),
        ]
        .concat();
        for en in INDEX.iter().filter(|e| !e.section.is_empty()) {
            assert!(src.contains(&format!("section(ui, \"{}\"", en.section)), "no card titled {}", en.section);
        }
    }
}
