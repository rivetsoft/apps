//! Rivet Mail's settings, in `~/.config/rivet-mail/settings` as plain `key=value` lines. Unknown
//! keys are skipped, so a newer file still loads. Checks (screenshot runs) never save.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use rivet_look::style::Style;
use rivet_look::theme::Mode;

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub theme: Mode,
    pub accent: [u8; 3],
    pub follow_desktop_colors: bool,
    pub text_size: f32,
    /// The app's own style; None follows the desktop's.
    pub style: Option<Style>,
    /// A notification for new mail in an inbox.
    pub notify: bool,
    /// How often to check for new mail when the server can't say (minutes).
    pub check_minutes: u32,
    /// How many of a folder's newest messages to keep the first time.
    pub first_sync: usize,
    /// The folder open when the window last closed: the account and the folder.
    pub last: String,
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
        Settings {
            theme: Mode::Dark,
            accent: [0x3f, 0x8f, 0xe0],
            follow_desktop_colors: true,
            text_size: 0.0,
            style: None,
            notify: true,
            check_minutes: 10,
            first_sync: 500,
            last: String::new(),
            sidebar_width: 220.0,
            list_width: 360.0,
            toolbar: Tool::default_layout(),
            pictures: Pictures::Ask,
            mark_read: MarkRead::Now,
            conversations: true,
            compact: false,
            sender_pictures: true,
            from: String::new(),
            quote: true,
            sign_replies: false,
            reply_window: false,
            quiet: Vec::new(),
        }
    }
}

fn path() -> PathBuf {
    rivet_xdg::places::config_home().join("rivet-mail/settings")
}

fn color(v: &str) -> Option<[u8; 3]> {
    let h = v.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(h, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

impl Settings {
    pub fn load() -> Settings {
        std::fs::read_to_string(path()).map(|t| Settings::parse(&t)).unwrap_or_default()
    }

    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        let mut layout = false;
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "theme" => {
                    s.theme = match v {
                        "light" => Mode::Light,
                        "system" => Mode::System,
                        _ => Mode::Dark,
                    }
                }
                "accent" => s.accent = color(v).unwrap_or(s.accent),
                "follow_desktop_colors" => s.follow_desktop_colors = v == "true",
                "text_size" => s.text_size = v.parse().unwrap_or(0.0),
                "style" => s.style = rivet_look::style::parse_override(v),
                "notify" => s.notify = v == "true",
                "check_minutes" => s.check_minutes = v.parse().unwrap_or(10).clamp(1, 240),
                "first_sync" => s.first_sync = v.parse().unwrap_or(500).clamp(50, 100_000),
                "last" => s.last = v.to_string(),
                "sidebar_width" => s.sidebar_width = v.parse().unwrap_or(220.0),
                "list_width" => s.list_width = v.parse().unwrap_or(360.0),
                "toolbar_layout" => {
                    s.toolbar = Tool::parse(v);
                    layout = true;
                }
                // Saved before flexible spaces, when the search field split the toolbar.
                "toolbar" if !layout => s.toolbar = Tool::migrate(v),
                "remote_pictures" => s.pictures = Pictures::parse(v),
                "mark_read" => s.mark_read = [MarkRead::Now, MarkRead::Later, MarkRead::Never].into_iter().find(|m| m.key() == v).unwrap_or(MarkRead::Now),
                "conversations" => s.conversations = v != "false",
                "list" => s.compact = v == "compact",
                "sender_pictures" => s.sender_pictures = v != "false",
                "from" => s.from = v.to_string(),
                "quote" => s.quote = v != "false",
                "sign_replies" => s.sign_replies = v == "true",
                "replies" => s.reply_window = v == "window",
                "quiet" => s.quiet = v.split(',').map(str::trim).filter(|x| !x.is_empty()).map(String::from).collect(),
                _ => {}
            }
        }
        s
    }

    pub fn text(&self) -> String {
        let [r, g, b] = self.accent;
        format!(
            "theme={}\naccent=#{r:02x}{g:02x}{b:02x}\nfollow_desktop_colors={}\ntext_size={}\nstyle={}\nnotify={}\ncheck_minutes={}\nfirst_sync={}\nlast={}\nsidebar_width={}\nlist_width={}\ntoolbar_layout={}\nremote_pictures={}\nmark_read={}\nconversations={}\nlist={}\nsender_pictures={}\nfrom={}\nquote={}\nsign_replies={}\nreplies={}\nquiet={}\n",
            match self.theme {
                Mode::Light => "light",
                Mode::System => "system",
                Mode::Dark => "dark",
            },
            self.follow_desktop_colors,
            self.text_size,
            rivet_look::style::override_name(self.style),
            self.notify,
            self.check_minutes,
            self.first_sync,
            self.last,
            self.sidebar_width,
            self.list_width,
            Tool::text(&self.toolbar),
            self.pictures.key(),
            self.mark_read.key(),
            self.conversations,
            if self.compact { "compact" } else { "comfortable" },
            self.sender_pictures,
            self.from,
            self.quote,
            self.sign_replies,
            if self.reply_window { "window" } else { "inline" },
            self.quiet.join(",")
        )
    }

    pub fn save(&self) {
        if NO_SAVE.load(Ordering::Relaxed) {
            return;
        }
        let p = path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, self.text());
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
    fn settings_round_trip() {
        let s = Settings {
            theme: Mode::Light,
            accent: [1, 2, 3],
            follow_desktop_colors: false,
            text_size: 15.0,
            style: Some(Style::Retro),
            notify: false,
            check_minutes: 5,
            first_sync: 200,
            last: "rivet\tINBOX".replace('\t', ":"),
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
        };
        assert_eq!(Settings::parse(&s.text()), s);
        assert_eq!(Settings::parse("unknown=1\ncheck_minutes=nonsense\n"), Settings::default());
        assert_eq!(Settings::parse("remote_pictures=known\n").pictures, Pictures::Known);
        assert_eq!(Settings::parse("remote_pictures=ask\n").pictures, Pictures::Ask);
        assert_eq!(Settings::parse("remote_pictures=nope\n").pictures, Pictures::Ask);
        assert!(!Settings::parse("replies=inline\n").reply_window);
        assert!(!Settings::parse("replies=nope\n").reply_window);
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
