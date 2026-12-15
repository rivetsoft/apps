//! Rivet Mail's settings, in `~/.config/rivet-mail/settings` as plain `key=value` lines, read and
//! written by `rivet_xdg::settings`, so keys this version doesn't know are kept when it saves. The
//! look (`rivet_look::live::Appearance`) is kept under the keys every app uses. Checks (screenshot
//! runs) never save.

use rivet_look::live::Appearance;
use rivet_look::theme::Mode;

/// The program whose settings file this is.
pub const PROGRAM: &str = "rivet-mail";

/// The accent before a person picks one.
const ACCENT: [u8; 3] = [0x3f, 0x8f, 0xe0];

/// Between the keys of the sidebar's groups, which hold folder names, in the settings file.
const SEP: &str = "\u{1f}";

fn keys(v: Option<&str>) -> Vec<String> {
    v.unwrap_or("").split(SEP).filter(|k| !k.is_empty()).map(String::from).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// The style, light or dark, the accent and the text size.
    pub look: Appearance,
    /// The menu bar above the toolbar, in place of the toolbar's menu button.
    pub show_menubar: bool,
    /// The person turned the menu bar on or off. Mail saved `show_menubar=false` on every quit
    /// while the bar was off by default, so the key counts only beside `menubar_chosen=true`.
    pub menubar_chosen: bool,
    /// A notification for new mail in an inbox.
    pub notify: bool,
    /// How often to check for new mail when the server can't say (minutes).
    pub check_minutes: u32,
    /// How many of a folder's newest messages to keep the first time.
    pub first_sync: usize,
    /// The folder open when the window last closed: the account and the folder.
    pub last: String,
    /// The folder list beside the conversations.
    pub show_sidebar: bool,
    /// The width of the folder list and of the conversation list.
    pub sidebar_width: f32,
    pub list_width: f32,
    /// The toolbar's buttons, in order.
    pub toolbar: Vec<Tool>,
    /// When pictures from the internet are fetched.
    pub pictures: Pictures,
    /// When an opened conversation is marked as read.
    pub mark_read: MarkRead,
    /// Messages of one conversation are shown together.
    pub conversations: bool,
    /// The conversation list without the preview line.
    pub compact: bool,
    /// The conversation list shows each sender's picture (their initials in a circle).
    pub sender_pictures: bool,
    /// The account new messages are written from (its id); empty for the open one.
    pub from: String,
    /// Replies quote the message replied to.
    pub quote: bool,
    /// Replies and forwards get the signature too. Each account has its own choice now
    /// (`sign-replies=` in the accounts file); this is what they start with.
    pub sign_replies: bool,
    /// Replies and forwards open in a window of their own instead of under the conversation.
    pub reply_window: bool,
    /// Accounts whose new mail shows no notification (their ids).
    pub quiet: Vec<String>,
    /// All Inboxes and the other combined views above the accounts, with two or more of them.
    pub combined: bool,
    /// Groups of the sidebar the person folded shut, and those they opened, by key (see
    /// `is_open`); a group in neither starts as it was made to.
    pub shut: Vec<String>,
    pub opened: Vec<String>,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    pub ai: rivet_tools::Switches,
    /// Each action's keys, with the person's changes (`keys.ID=` lines).
    pub keys: rivet_look::keys::Keymap,
}

/// When pictures from the internet are fetched. Ask is the default: hidden until Show Images.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pictures {
    Ask,
    /// Shown when this account has sent that person mail.
    Known,
    Always,
}

impl Pictures {
    fn key(self) -> &'static str {
        match self {
            Pictures::Ask => "ask",
            Pictures::Known => "known",
            Pictures::Always => "always",
        }
    }

    fn parse(v: &str) -> Pictures {
        match v {
            "always" => Pictures::Always,
            "known" => Pictures::Known,
            _ => Pictures::Ask,
        }
    }
}

/// When an opened conversation is marked as read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkRead {
    Now,
    Later,
    Never,
}

impl MarkRead {
    /// How long a conversation stays open before `Later` marks it as read.
    pub const DELAY: f64 = 3.0;

    fn key(self) -> &'static str {
        match self {
            MarkRead::Now => "now",
            MarkRead::Later => "later",
            MarkRead::Never => "never",
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings::parse("")
    }
}

impl Settings {
    pub fn load() -> Settings {
        Settings::from_file(&rivet_xdg::settings::Settings::load(PROGRAM))
    }

    pub fn parse(text: &str) -> Settings {
        Settings::from_file(&rivet_xdg::settings::Settings::parse(text))
    }

    fn from_file(f: &rivet_xdg::settings::Settings) -> Settings {
        let mut look = Appearance::load(f);
        // Mail opened dark, in its own blue, before the look was shared.
        if f.get("theme").is_none() {
            look.mode = Mode::Dark;
        }
        if f.get("accent").is_none() {
            look.accent = ACCENT;
        }
        let toolbar = match (f.get("toolbar_layout"), f.get("toolbar")) {
            (Some(v), _) => Tool::parse(v),
            // Saved before flexible spaces, when the search field split the toolbar.
            (None, Some(v)) => Tool::migrate(v),
            (None, None) => Tool::default_layout(),
        };
        Settings {
            look,
            show_menubar: rivet_menu::bar::shown(f.get(rivet_menu::bar::KEY).filter(|_| f.get("menubar_chosen") == Some("true")), PROGRAM),
            menubar_chosen: f.get("menubar_chosen") == Some("true"),
            notify: f.flag("notify", true),
            check_minutes: f.value("check_minutes", 10u32).clamp(1, 240),
            first_sync: f.value("first_sync", 500usize).clamp(50, 100_000),
            last: f.text_or("last", ""),
            show_sidebar: f.flag("show_sidebar", true),
            sidebar_width: f.value("sidebar_width", rivet_look::sidebar::TREE_WIDTH),
            list_width: f.value("list_width", 360.0),
            toolbar,
            pictures: Pictures::parse(f.get("remote_pictures").unwrap_or("")),
            mark_read: [MarkRead::Now, MarkRead::Later, MarkRead::Never].into_iter().find(|m| Some(m.key()) == f.get("mark_read")).unwrap_or(MarkRead::Now),
            conversations: f.get("conversations") != Some("false"),
            compact: f.get("list") == Some("compact"),
            sender_pictures: f.get("sender_pictures") != Some("false"),
            from: f.text_or("from", ""),
            quote: f.get("quote") != Some("false"),
            sign_replies: f.get("sign_replies") == Some("true"),
            reply_window: f.get("replies") == Some("window"),
            quiet: f.get("quiet").unwrap_or("").split(',').map(str::trim).filter(|x| !x.is_empty()).map(String::from).collect(),
            combined: f.get("combined") != Some("false"),
            shut: keys(f.get("sidebar_shut")),
            opened: keys(f.get("sidebar_open")),
            ai: rivet_tools::Switches::from_file(f),
            keys: rivet_look::keys::Keymap::load(crate::keys::ALL, f),
        }
    }

    /// Every key of Mail's, set in `f`; keys it doesn't name are left as they are.
    fn store(&self, f: &mut rivet_xdg::settings::Settings) {
        self.look.store(f);
        f.set(rivet_menu::bar::KEY, self.show_menubar);
        f.set("menubar_chosen", self.menubar_chosen);
        f.set("notify", self.notify);
        f.set("check_minutes", self.check_minutes);
        f.set("first_sync", self.first_sync);
        f.set("last", &self.last);
        f.set("show_sidebar", self.show_sidebar);
        f.set("sidebar_width", self.sidebar_width);
        f.set("list_width", self.list_width);
        f.set("toolbar_layout", Tool::text(&self.toolbar));
        f.set("remote_pictures", self.pictures.key());
        f.set("mark_read", self.mark_read.key());
        f.set("conversations", self.conversations);
        f.set("list", if self.compact { "compact" } else { "comfortable" });
        f.set("sender_pictures", self.sender_pictures);
        f.set("from", &self.from);
        f.set("quote", self.quote);
        f.set("sign_replies", self.sign_replies);
        f.set("replies", if self.reply_window { "window" } else { "inline" });
        f.set("quiet", self.quiet.join(","));
        f.set("combined", self.combined);
        f.set("sidebar_shut", self.shut.join(SEP));
        f.set("sidebar_open", self.opened.join(SEP));
        self.ai.store(f);
        self.keys.store(f);
    }

    /// Whether a group of the sidebar is open: an account (`account:ID`), its own folders
    /// (`folders:ID`) or a folder with folders in it (`folder:ID:PATH`).
    pub fn is_open(&self, key: &str, default: bool) -> bool {
        if self.shut.iter().any(|k| k == key) {
            false
        } else if self.opened.iter().any(|k| k == key) {
            true
        } else {
            default
        }
    }

    pub fn set_open(&mut self, key: &str, open: bool) {
        self.shut.retain(|k| k != key);
        self.opened.retain(|k| k != key);
        if open { &mut self.opened } else { &mut self.shut }.push(key.to_string());
    }

    #[cfg(test)]
    pub fn text(&self) -> String {
        let mut f = rivet_xdg::settings::Settings::default();
        self.store(&mut f);
        f.text()
    }

    /// Writes the file, keeping the lines of keys Mail doesn't know. Nothing is written in
    /// screenshot runs (`rivet_xdg::settings::hold`).
    pub fn save(&self) {
        let mut f = rivet_xdg::settings::Settings::load(PROGRAM);
        self.store(&mut f);
        if let Err(e) = f.save(PROGRAM) {
            eprintln!("{PROGRAM}: couldn't save the settings: {e}");
        }
    }
}

/// Something that can be placed on the toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Write,
    Refresh,
    /// The search field.
    Search,
    Reply,
    ReplyAll,
    Forward,
    Read,
    Star,
    Archive,
    Move,
    Junk,
    Delete,
    Gap,
    /// Takes up the free width, shared with any other flexible space.
    Flex,
    Menu,
}

impl Tool {
    pub const ALL: [Tool; 15] = [Tool::Write, Tool::Refresh, Tool::Search, Tool::Reply, Tool::ReplyAll, Tool::Forward, Tool::Read, Tool::Star, Tool::Archive, Tool::Move, Tool::Junk, Tool::Delete, Tool::Gap, Tool::Flex, Tool::Menu];

    pub fn default_layout() -> Vec<Tool> {
        use Tool::*;
        vec![Write, Refresh, Search, Flex, Reply, ReplyAll, Forward, Gap, Read, Star, Archive, Move, Delete, Menu]
    }

    pub fn id(self) -> &'static str {
        use Tool::*;
        match self {
            Write => "write",
            Refresh => "refresh",
            Search => "search",
            Reply => "reply",
            ReplyAll => "reply-all",
            Forward => "forward",
            Read => "read",
            Star => "star",
            Archive => "archive",
            Move => "move",
            Junk => "junk",
            Delete => "delete",
            Gap => "gap",
            Flex => "flex",
            Menu => "menu",
        }
    }

    /// Its icon, or None for those drawn by hand (the gap, the flexible space and the menu).
    pub fn icon(self) -> Option<&'static str> {
        use Tool::*;
        Some(match self {
            Write => "mail-message-new-symbolic",
            Refresh => "view-refresh-symbolic",
            Search => "edit-find-symbolic",
            Reply => "mail-reply-sender-symbolic",
            ReplyAll => "mail-reply-all-symbolic",
            Forward => "mail-forward-symbolic",
            Read => "mail-unread-symbolic",
            Star => "mail-mark-important-symbolic",
            Archive => "mail-archive-symbolic",
            Move => "folder-symbolic",
            Junk => "mail-mark-junk-symbolic",
            Delete => "user-trash-symbolic",
            Gap | Flex | Menu => return None,
        })
    }

    /// Reads a saved layout. The search field and the menu are always there.
    pub fn parse(v: &str) -> Vec<Tool> {
        let mut out: Vec<Tool> = Vec::new();
        for t in v.split(',').filter_map(|x| Tool::ALL.into_iter().find(|t| t.id() == x.trim())) {
            if matches!(t, Tool::Gap | Tool::Flex) || !out.contains(&t) {
                out.push(t);
            }
        }
        for must in [Tool::Search, Tool::Menu] {
            if !out.contains(&must) {
                out.push(must);
            }
        }
        out
    }

    /// Reads a layout saved when the buttons after the search field sat on the right, keeping
    /// that look with a flexible space after the search field.
    pub fn migrate(v: &str) -> Vec<Tool> {
        let mut out = Tool::parse(v);
        if let Some(i) = out.iter().position(|t| *t == Tool::Search) {
            out.insert(i + 1, Tool::Flex);
        }
        out
    }

    pub fn text(v: &[Tool]) -> String {
        v.iter().map(|t| t.id()).collect::<Vec<_>>().join(",")
    }
}

impl rivet_look::toolbar::Item for Tool {
    fn label(self) -> &'static str {
        use Tool::*;
        match self {
            Write => "Write a message",
            Refresh => "Check for new mail",
            Search => "Search field",
            Reply => "Reply",
            ReplyAll => "Reply to all",
            Forward => "Forward",
            Read => "Mark as read or unread",
            Star => "Star",
            Archive => "Archive",
            Move => "Move to a folder",
            Junk => "Junk or not junk",
            Delete => "Delete",
            Gap => "Gap",
            Flex => "Flexible space",
            Menu => "Menu",
        }
    }

    fn anchor(self) -> bool {
        false
    }

    fn fixed(self) -> bool {
        matches!(self, Tool::Search | Tool::Menu)
    }

    fn repeats(self) -> bool {
        matches!(self, Tool::Gap | Tool::Flex)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_keys_are_written_and_read_back() {
        let mut s = Settings::default();
        s.keys.set(&crate::keys::TAB_1, rivet_look::keys::parse_list("Ctrl+1").unwrap_or_default());
        let back = Settings::parse(&s.text());
        assert_eq!(back.keys.text(&crate::keys::TAB_1), "Ctrl+1");
        assert_eq!(back.keys.text(&crate::keys::TAB_2), "Alt+2");
    }

    #[test]
    fn settings_round_trip() {
        let s = Settings {
            look: Appearance { style: Some(rivet_look::style::Style::Retro), mode: Mode::Light, accent: [1, 2, 3], follow_desktop_colors: false, text_size: 15.0 },
            show_menubar: false,
            menubar_chosen: true,
            notify: false,
            check_minutes: 5,
            first_sync: 200,
            last: "rivet\tINBOX".replace('\t', ":"),
            show_sidebar: false,
            sidebar_width: 200.0,
            list_width: 300.0,
            toolbar: vec![Tool::Menu, Tool::Search, Tool::Delete, Tool::Gap, Tool::Gap, Tool::Write],
            pictures: Pictures::Always,
            mark_read: MarkRead::Later,
            conversations: false,
            compact: true,
            sender_pictures: false,
            from: "work".into(),
            quote: false,
            sign_replies: true,
            reply_window: true,
            quiet: vec!["rivet".into(), "work".into()],
            combined: false,
            shut: vec!["account:work".into(), "folder:rivet:Clients, old".into()],
            opened: vec!["folders:rivet".into()],
            ai: rivet_tools::Switches { on: true, ask: false, off: vec!["mail_send".into()] },
            keys: rivet_look::keys::Keymap::new(crate::keys::ALL),
        };
        assert_eq!(Settings::parse(&s.text()), s);
        assert_eq!(Settings::parse("unknown=1\ncheck_minutes=nonsense\n"), Settings::default());
        assert_eq!(Settings::parse("remote_pictures=known\n").pictures, Pictures::Known);
        assert_eq!(Settings::parse("remote_pictures=ask\n").pictures, Pictures::Ask);
        assert_eq!(Settings::parse("remote_pictures=nope\n").pictures, Pictures::Ask);
        assert!(!Settings::parse("replies=inline\n").reply_window);
        assert!(!Settings::parse("replies=nope\n").reply_window);
        let mut s = Settings::default();
        assert!(s.combined && s.is_open("account:a", true) && !s.is_open("folders:a", false));
        s.set_open("account:a", false);
        s.set_open("folders:a", true);
        s.set_open("folders:a", true);
        assert!(!s.is_open("account:a", true) && s.is_open("folders:a", false));
        assert_eq!((s.shut.len(), s.opened.len()), (1, 1));
    }

    #[test]
    fn an_old_file_loads_as_it_was_and_keeps_keys_it_doesnt_know() {
        let old = "theme=light\naccent=#112233\nfollow_desktop_colors=false\ntext_size=13.5\nstyle=retro\nnotify=false\ncheck_minutes=15\nlist=compact\nreplies=window\nnewer_key=kept\n";
        let s = Settings::parse(old);
        assert_eq!((s.look.mode, s.look.accent, s.look.follow_desktop_colors, s.look.text_size), (Mode::Light, [0x11, 0x22, 0x33], false, 13.5));
        assert_eq!(s.look.style, Some(rivet_look::style::Style::Retro));
        assert!(!s.notify && s.compact && s.reply_window && s.show_menubar);
        assert!(Settings::parse("show_menubar=false\n").show_menubar);
        assert!(!Settings::parse("show_menubar=false\nmenubar_chosen=true\n").show_menubar);
        assert_eq!(s.check_minutes, 15);
        let mut f = rivet_xdg::settings::Settings::parse(old);
        s.store(&mut f);
        assert_eq!(f.get("newer_key"), Some("kept"));
        assert_eq!(Settings::parse(&f.text()), s);
        // A new file opens dark, in Mail's blue.
        assert_eq!((Settings::default().look.mode, Settings::default().look.accent), (Mode::Dark, ACCENT));
    }

    #[test]
    fn toolbar_keeps_search_and_menu() {
        assert_eq!(Tool::parse("write,write,nonsense,refresh"), vec![Tool::Write, Tool::Refresh, Tool::Search, Tool::Menu]);
        assert_eq!(Tool::parse(&Tool::text(&Tool::default_layout())), Tool::default_layout());
    }

    #[test]
    fn an_old_toolbar_gets_a_flexible_space_after_the_search_field() {
        use Tool::*;
        let old = Settings::parse("toolbar=menu,write,refresh,search,reply,forward,gap,delete\n");
        assert_eq!(old.toolbar, vec![Menu, Write, Refresh, Search, Flex, Reply, Forward, Gap, Delete]);
        // Once saved in the new form it loads as it was, without a second flexible space.
        assert_eq!(Settings::parse(&old.text()).toolbar, old.toolbar);
        // A toolbar arranged with no flexible space stays that way.
        assert_eq!(Settings::parse("toolbar_layout=write,search,delete,menu\n").toolbar, vec![Write, Search, Delete, Menu]);
        assert_eq!(Settings::parse("toolbar_layout=flex,write,search,flex,flex,menu\n").toolbar, vec![Flex, Write, Search, Flex, Flex, Menu]);
    }
}
