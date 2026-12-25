//! The scrolling layout: windows sit in columns on a strip that runs off both sides of the
//! screen, and each display has its own stack of workspaces, with an empty one always last.
//!
//! Nothing here knows about Wayland. Windows are numbers, rectangles are in a display's own
//! logical pixels, and the compositor asks for `tiles()` each frame. That keeps every rule of
//! the layout testable without a screen.

use std::collections::HashMap;

use crate::spring::Spring;

pub use crate::config::WorkspaceRef;

pub type WinId = u32;

/// A rectangle in a display's logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }
    pub fn intersects(&self, o: &Rect) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }
}

pub use softcore_settings::{Dir, Options, Scroll, TitleBars, WindowLayout};

/// The same rectangle with across and down changed over: a strip that runs down the screen
/// is laid out as one that runs across it, and turned.
fn turned(r: Rect) -> Rect {
    Rect::new(r.y, r.x, r.h, r.w)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub wins: Vec<WinId>,
    pub active: usize,
    /// Part of the screen's width.
    pub width: f64,
    /// As wide as the screen allows, until toggled back.
    pub maximized: bool,
    /// Its windows are tabs: each has the whole column, and only the active one shows.
    pub tabbed: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Workspace {
    pub id: u64,
    pub cols: Vec<Column>,
    pub active: usize,
    /// Where the strip is scrolled to now, and where it is heading.
    pub view: f64,
    pub view_to: f64,
    /// How fast the strip is scrolling, in pixels a second.
    pub view_speed: f64,
    /// Windows that float over the columns (dialogs, fixed-size windows), bottom first.
    pub floating: Vec<WinId>,
    /// The floating window that has the focus, when one does.
    pub float_focus: Option<WinId>,
    pub fullscreen: Option<WinId>,
    /// Floating windows drawn over the full-screen window, which stays full screen while
    /// they are open: its dialogs.
    pub over: Vec<WinId>,
    /// The display it belongs on, by that display's identity (`Monitor::ident`): where it
    /// goes back to when that display returns after being away. An empty workspace belongs
    /// wherever it is.
    pub home: String,
    /// Its place among its home display's workspaces when it last left that display, so
    /// they come back in the order they had.
    pub rank: usize,
    /// Which way it scrolls, when it was told: it keeps that wherever it goes. None: as
    /// the display it is on does.
    pub scroll: Option<Scroll>,
    /// A workspace with a name is one the settings ask for: it stays when it is empty.
    pub name: Option<String>,
    /// Which way its own line in the settings says it scrolls.
    pub named_scroll: Option<Scroll>,
    /// How it places its windows, when it was told: it keeps that wherever it goes. None: as
    /// the display it is on does.
    pub layout: Option<WindowLayout>,
    /// How its own line in the settings says it places them.
    pub named_layout: Option<WindowLayout>,
}

impl Workspace {
    fn new(id: u64) -> Workspace {
        Workspace { id, cols: Vec::new(), active: 0, view: 0.0, view_to: 0.0, view_speed: 0.0, floating: Vec::new(), float_focus: None, fullscreen: None, over: Vec::new(), home: String::new(), rank: 0, scroll: None, name: None, named_scroll: None, layout: None, named_layout: None }
    }

    pub fn is_empty(&self) -> bool {
        self.cols.is_empty() && self.floating.is_empty()
    }

    pub fn active_window(&self) -> Option<WinId> {
        if let Some(f) = self.fullscreen {
            return Some(self.float_focus.filter(|d| self.is_over(*d)).unwrap_or(f));
        }
        if let Some(f) = self.float_focus {
            return Some(f);
        }
        self.cols.get(self.active).and_then(|c| c.wins.get(c.active)).copied()
    }

    /// Whether a window is drawn over the full-screen window, as its dialog.
    pub fn is_over(&self, id: WinId) -> bool {
        self.fullscreen.is_some_and(|f| f != id) && self.over.contains(&id) && self.floating.contains(&id)
    }

    pub fn windows(&self) -> impl Iterator<Item = WinId> + '_ {
        self.cols.iter().flat_map(|c| c.wins.iter().copied()).chain(self.floating.iter().copied())
    }

    fn col_width(&self, i: usize, area: &Rect, o: &Options) -> i32 {
        let c = &self.cols[i];
        let full = area.w - 2 * o.gaps_out;
        if c.maximized {
            return full.max(1);
        }
        // Two halves, or three thirds, fill the screen exactly with the gaps between them.
        ((((full + o.gaps) as f64) * c.width).round() as i32 - o.gaps).clamp(1, full.max(1))
    }

    /// A column's left edge on the strip.
    fn col_x(&self, i: usize, area: &Rect, o: &Options) -> i32 {
        (0..i).map(|j| self.col_width(j, area, o) + o.gaps).sum()
    }

    /// Scroll just far enough that the active column is whole on screen.
    fn settle_view(&mut self, area: &Rect, o: &Options) {
        if self.cols.is_empty() {
            self.active = 0;
            self.view_to = 0.0;
            return;
        }
        self.active = self.active.min(self.cols.len() - 1);
        for c in &mut self.cols {
            c.active = c.active.min(c.wins.len().saturating_sub(1));
        }
        let x = self.col_x(self.active, area, o) as f64;
        let w = self.col_width(self.active, area, o) as f64;
        let room = (area.w - 2 * o.gaps_out) as f64;
        if x < self.view_to || w >= room {
            self.view_to = x;
        } else if x + w > self.view_to + room {
            self.view_to = x + w - room;
        }
        // Everything fits: keep it all in view. That leaves a column centered on purpose where it
        // is, and closes a hole left on the left by a column that went.
        let last = self.cols.len() - 1;
        let end = (self.col_x(last, area, o) + self.col_width(last, area, o)) as f64;
        if end <= room {
            self.view_to = self.view_to.clamp(end - room, 0.0);
        }
    }

    fn remove(&mut self, id: WinId) -> bool {
        if self.fullscreen == Some(id) {
            self.fullscreen = None;
        }
        self.over.retain(|w| *w != id);
        if let Some(i) = self.floating.iter().position(|w| *w == id) {
            self.floating.remove(i);
            if self.float_focus == Some(id) {
                self.float_focus = if self.cols.is_empty() { self.floating.last().copied() } else { None };
            }
            return true;
        }
        for ci in 0..self.cols.len() {
            if let Some(wi) = self.cols[ci].wins.iter().position(|w| *w == id) {
                let col = &mut self.cols[ci];
                col.wins.remove(wi);
                if wi < col.active || col.active >= col.wins.len() {
                    col.active = col.active.saturating_sub(1);
                }
                if col.wins.is_empty() {
                    self.cols.remove(ci);
                    // Closing a column leaves the focus on the one that slid into its place's
                    // left, like closing a tab.
                    if ci < self.active || (ci == self.active && ci > 0) {
                        self.active -= 1;
                    }
                }
                if self.cols.is_empty() && self.float_focus.is_none() {
                    self.float_focus = self.floating.last().copied();
                }
                return true;
            }
        }
        false
    }

    fn insert_column(&mut self, col: Column) {
        let at = if self.cols.is_empty() { 0 } else { self.active + 1 };
        self.cols.insert(at, col);
        self.active = at;
        self.float_focus = None;
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    pub name: String,
    /// The display itself, whichever connector it is on: its make, model and serial number,
    /// or the connector's name when it doesn't say them.
    pub ident: String,
    pub wss: Vec<Workspace>,
    pub active: usize,
    /// The workspace shown, as a number that slides from one to the next.
    pub pos: f64,
    /// How fast it slides, in screens a second.
    pub pos_speed: f64,
    /// The whole display, and the part panels leave free.
    pub size: (i32, i32),
    pub area: Rect,
    /// Its display is gone; the next one to appear takes its workspaces.
    pub orphan: bool,
    /// The workspace it had in view before one from a display that went was put in view
    /// here, to show again when that one goes home.
    pub before: Option<u64>,
    /// Which way its windows scroll, when its own line in the settings says. None: as the
    /// `scroll` setting says.
    pub scroll: Option<Scroll>,
    /// How its workspaces place their windows, when its own line says. None: as the `layout`
    /// setting says.
    pub layout: Option<WindowLayout>,
}

impl Monitor {
    /// Its strips run down the screen: rows one under the other, scrolling up and down.
    pub fn vertical(&self, o: &Options) -> bool {
        match self.scroll.unwrap_or(o.scroll) {
            Scroll::Horizontal => false,
            Scroll::Vertical => true,
            Scroll::Auto => self.size.1 > self.size.0,
        }
    }

    /// Whether one of its workspaces scrolls up and down: as the workspace was told, else
    /// as the display does.
    pub fn ws_vertical(&self, ws: &Workspace, o: &Options) -> bool {
        match ws.scroll.or(ws.named_scroll) {
            Some(Scroll::Horizontal) => false,
            Some(Scroll::Vertical) => true,
            Some(Scroll::Auto) => self.size.1 > self.size.0,
            None => self.vertical(o),
        }
    }

    /// Whether one of its workspaces floats every window: as the workspace was told, else as
    /// its line in the settings says, else as the display does.
    pub fn ws_floats(&self, ws: &Workspace, o: &Options) -> bool {
        ws.layout.or(ws.named_layout).or(self.layout).unwrap_or(o.layout) == WindowLayout::Floating
    }

    /// The room for windows as a strip sees it: along the strip is always across.
    fn strip_area(&self, vertical: bool) -> Rect {
        if vertical { turned(self.area) } else { self.area }
    }
}

/// Where a window is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    pub id: WinId,
    /// The window itself (the border goes around it).
    pub rect: Rect,
    pub border: bool,
    /// The focused window of its workspace.
    pub active: bool,
    pub floating: bool,
    pub fullscreen: bool,
    /// A dialog drawn over the window with the whole screen.
    pub above: bool,
    /// On its way to its place: drawn at this size whatever size the window itself has.
    pub moving: bool,
    /// Changing size on the way.
    pub resizing: bool,
    /// Drawn this much smaller than it is (in the overview). 1: as it is.
    pub zoom: f64,
    /// In a tabbed column: its piece of the strip of tabs.
    pub tab: Option<Rect>,
    /// How tall Softcore's title bar over it is, drawn above `rect`; 0: it has none.
    pub bar: i32,
    /// A tab that isn't the one showing: it has its size and its piece of the strip, and
    /// isn't drawn.
    pub hidden: bool,
}

/// Where a floating window was put and the size it was given, when it was: until then it
/// sits in the middle at the size it chose.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float {
    /// Its corner, from the corner of the part of the display panels leave free.
    pub pos: Option<(i32, i32)>,
    pub size: Option<(i32, i32)>,
    /// While it is resized by its left or its top edge: the right, the bottom edge is what
    /// stays put, whatever size the window itself has got to so far.
    pub hold: (bool, bool),
    /// Snapped to part of the display, or filling it: where it was and the size it had
    /// before, to go back to.
    pub before: Option<Before>,
}

/// Where a window was and the size it had, each when it was known.
pub type Before = (Option<(i32, i32)>, Option<(i32, i32)>);

/// Where a window let go of with the pointer goes: by a window that is already there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// A column of its own, before that window's column, or after it.
    Before(WinId),
    After(WinId),
    /// Into that window's column, above it or below.
    Above(WinId),
    Below(WinId),
    /// The last column of the workspace in view on a display (by its place among them).
    Last(usize),
}

/// Between two pieces of a strip of tabs.
const TAB_GAP: i32 = 4;

/// How far each window opening in the middle on a floating workspace sits from the last.
const CASCADE: i32 = 36;

/// How much of a floating window always stays on its display, to take hold of.
const HOLD: i32 = 48;

#[derive(Clone, Debug)]
pub struct Layout {
    pub mons: Vec<Monitor>,
    pub active_mon: usize,
    pub opts: Options,
    next_ws: u64,
    /// Where each tiled window stood on its strip after the last change, and its workspace.
    places: HashMap<WinId, (u64, Rect)>,
    /// How far each window still is from its place (x, y, width, height), shrinking to nothing,
    /// and how fast each of those is changing.
    offsets: HashMap<WinId, ([f64; 4], [f64; 4])>,
    /// Windows given a height of their own, as a part of the height a column has. The
    /// others share what is left.
    heights: HashMap<WinId, f64>,
    /// Windows put away in the scratchpad, the next one to show first.
    floats: HashMap<WinId, Float>,
    pub scratch: Vec<WinId>,
    /// Windows out of the scratchpad and on show: the scratchpad key puts these away again.
    shown: Vec<WinId>,
    /// The scratchpad each of those windows belongs to, when it is one with a name.
    scratch_names: HashMap<WinId, String>,
    /// How much of the screen a named scratchpad's window takes, where its line says.
    scratch_sizes: HashMap<String, f64>,
    /// Windows a rule, a key or being a dialog floated or put in a column: the others go as
    /// their workspace places windows.
    chosen: HashMap<WinId, bool>,
    /// Windows whose rule says whether they have a title bar, whatever the setting says.
    bar_rules: HashMap<WinId, bool>,
    /// Windows opened floating by their workspace while others sat in the middle already:
    /// how many steps down and to the right of the middle each opens, so none hides another.
    cascade: HashMap<WinId, i32>,
    /// Fingers on the touchpad, moving what is in view.
    swipe: Option<Swipe>,
    /// The workspace each display had in view when it went away, by its identity.
    left_active: HashMap<String, u64>,
    /// Floating windows moved to fit another display while theirs is away: that display's
    /// identity and where they stood on it, to stand there again when it comes back.
    parked: HashMap<WinId, (String, (i32, i32))>,
    /// Windows put back where a session before this one had them: the workspace each went
    /// to, and the column and row it had there, so the ones that come after find their place
    /// beside them.
    restored: HashMap<WinId, (u64, usize, usize)>,
    /// The workspaces those windows went to, by the display and the place among its
    /// workspaces each had before.
    restored_wss: HashMap<(String, usize), u64>,
}

/// Where a window stands, as a session keeps it to put the window back there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stand {
    /// Its display, by its identity (`Monitor::ident`) and by its connector's name.
    pub output: String,
    pub output_name: String,
    /// Its workspace's place among its display's, from 0, and its name when it has one.
    pub workspace: usize,
    pub workspace_name: Option<String>,
    /// In a column, or floating.
    pub column: Option<InColumn>,
    /// Where a floating window was put and the size it was given, each when it was.
    pub pos: Option<(i32, i32)>,
    pub size: Option<(i32, i32)>,
}

/// A tiled window's place: its column among its workspace's and its row in it, both from 0,
/// and how the column is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InColumn {
    pub column: usize,
    pub row: usize,
    pub width: f64,
    pub maximized: bool,
    pub tabbed: bool,
    /// The height the window was given, as a part of its column's.
    pub height: Option<f64>,
}

/// A swipe on the touchpad, from fingers down to fingers up.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Swipe {
    /// How far the fingers have gone, before it is clear which way they are going.
    moved: (f64, f64),
    /// Along the strip of windows, or across it through the workspaces. None: not yet clear.
    along: Option<bool>,
}

/// How a window opens.
#[derive(Clone, Debug, PartialEq)]
pub struct Open<'a> {
    /// None: as the workspace it opens on places windows.
    pub floating: Option<bool>,
    pub output: Option<&'a str>,
    pub workspace: Option<&'a WorkspaceRef>,
    /// Part of the screen's width.
    pub width: Option<f64>,
    pub maximized: bool,
    /// False: it opens where it is told and the focus stays where it was.
    pub focus: bool,
    /// A floating dialog of the window with the whole screen: it opens over that window,
    /// which stays full screen.
    pub over: bool,
}

impl Default for Open<'_> {
    fn default() -> Self {
        Open { floating: None, output: None, workspace: None, width: None, maximized: false, focus: true, over: false }
    }
}

/// What the scratchpad key did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scratch {
    /// What was on show is put away.
    Hidden,
    Shown(WinId),
    /// There was nothing to show.
    Empty,
}

impl Layout {
    pub fn new(opts: Options) -> Layout {
        Layout {
            chosen: HashMap::new(),
            bar_rules: HashMap::new(),
            cascade: HashMap::new(),
            mons: Vec::new(),
            active_mon: 0,
            opts,
            next_ws: 1,
            places: HashMap::new(),
            offsets: HashMap::new(),
            heights: HashMap::new(),
            floats: HashMap::new(),
            scratch: Vec::new(),
            shown: Vec::new(),
            scratch_names: HashMap::new(),
            scratch_sizes: HashMap::new(),
            swipe: None,
            left_active: HashMap::new(),
            parked: HashMap::new(),
            restored: HashMap::new(),
            restored_wss: HashMap::new(),
        }
    }

    fn new_ws(&mut self) -> Workspace {
        let id = self.next_ws;
        self.next_ws += 1;
        Workspace::new(id)
    }

    // ---- displays ----

    #[cfg(test)]
    pub fn add_monitor(&mut self, name: &str, size: (i32, i32)) {
        self.add_monitor_as(name, name, size);
    }

    /// A display came: `ident` is the display itself (`Monitor::ident`). The workspaces that
    /// belong on it and went elsewhere while it was away come back, in the order they had,
    /// with the one it had in view in view again.
    pub fn add_monitor_as(&mut self, name: &str, ident: &str, size: (i32, i32)) {
        let area = Rect::new(0, 0, size.0, size.1);
        // Two displays that say the same make, model and serial are told apart by connector.
        let ident = if self.mons.iter().any(|m| !m.orphan && m.ident == ident && m.name != name) { name } else { ident };
        if let Some(m) = self.mons.iter_mut().find(|m| m.orphan) {
            m.name = name.to_string();
            m.ident = ident.to_string();
            m.orphan = false;
            m.size = size;
            m.area = area;
            // Everything was on it already: what is in view stays in view.
            self.left_active.remove(ident);
            self.settle();
            return;
        }
        if self.mons.iter().any(|m| m.name == name) {
            self.settle();
            return;
        }
        let focused = self.active_monitor().and_then(|m| m.wss.get(m.active)).map(|w| w.id);
        let ws = self.new_ws();
        let mut new = Monitor { name: name.to_string(), ident: ident.to_string(), wss: vec![ws], active: 0, pos: 0.0, pos_speed: 0.0, size, area, orphan: false, before: None, scroll: None, layout: None };
        // Back after being away: the workspaces that went to other displays come home.
        let mut back = Vec::new();
        for m in &mut self.mons {
            let shown_left = m.wss.get(m.active).is_some_and(|w| (w.home == ident || w.home == name) && (!w.is_empty() || w.name.is_some()));
            let mut i = 0;
            while i < m.wss.len() {
                let w = &m.wss[i];
                if (w.home == ident || w.home == name) && (!w.is_empty() || w.name.is_some()) {
                    back.push(m.wss.remove(i));
                    // The one in view stays in view, or the one that took its place.
                    if i < m.active {
                        m.active -= 1;
                        m.pos = (m.pos - 1.0).max(0.0);
                    }
                } else {
                    i += 1;
                }
            }
            m.active = m.active.min(m.wss.len().saturating_sub(1));
            // What it had in view before a display that went brought its own along.
            if shown_left && let Some(wi) = m.before.take().and_then(|id| m.wss.iter().position(|w| w.id == id)) {
                m.active = wi;
                m.pos = wi as f64;
                m.pos_speed = 0.0;
            }
        }
        back.sort_by_key(|w| w.rank);
        for ws in back {
            self.unpark(&ws, ident, area);
            let at = new.wss.len() - 1;
            new.wss.insert(at, ws);
        }
        if let Some(i) = self.left_active.remove(ident).and_then(|id| new.wss.iter().position(|w| w.id == id)) {
            new.active = i;
            new.pos = i as f64;
            new.pos_speed = 0.0;
        }
        self.mons.push(new);
        // The focus stays with the workspace it was on, wherever that went.
        if let Some(id) = focused
            && let Some(mi) = self.mons.iter().position(|m| m.wss.iter().any(|w| w.id == id))
        {
            self.active_mon = mi;
            let m = &mut self.mons[mi];
            if let Some(wi) = m.wss.iter().position(|w| w.id == id) {
                m.active = wi;
                m.pos = wi as f64;
                m.pos_speed = 0.0;
            }
        }
        self.settle();
    }

    /// A display went away: its workspaces move to another, or wait for the next one.
    pub fn remove_monitor(&mut self, name: &str) {
        let Some(i) = self.mons.iter().position(|m| m.name == name) else { return };
        if self.mons.len() == 1 {
            self.mons[0].orphan = true;
            let m = &self.mons[0];
            if let Some(w) = m.wss.get(m.active) {
                self.left_active.insert(m.ident.clone(), w.id);
            }
            return;
        }
        let gone = self.mons.remove(i);
        let shown = gone.wss.get(gone.active).map(|w| w.id);
        if let Some(id) = shown {
            self.left_active.insert(gone.ident.clone(), id);
        }
        let to = if i == 0 { 0 } else { i - 1 };
        let area = self.mons[to].area;
        let mut moving: Vec<Workspace> = Vec::new();
        for (k, mut ws) in gone.wss.into_iter().enumerate() {
            if ws.is_empty() && ws.name.is_none() {
                continue;
            }
            if ws.home == gone.ident || ws.home == gone.name {
                ws.rank = k;
            }
            self.park(&ws, &gone.ident, gone.area, area);
            moving.push(ws);
        }
        let m = &mut self.mons[to];
        let at = m.wss.len() - 1;
        for (k, ws) in moving.into_iter().enumerate() {
            m.wss.insert(at + k, ws);
        }
        if self.active_mon == i {
            self.active_mon = to;
            // The person was on the display that went: what they had in view comes along in view.
            let m = &mut self.mons[to];
            if let Some(wi) = shown.and_then(|id| m.wss.iter().position(|w| w.id == id)) {
                m.before = m.before.or(m.wss.get(m.active).map(|w| w.id));
                m.active = wi;
                m.pos = wi as f64;
                m.pos_speed = 0.0;
            }
        } else if self.active_mon > i {
            self.active_mon -= 1;
        }
        self.active_mon = self.active_mon.min(self.mons.len() - 1);
        self.settle();
    }

    /// A workspace's floating windows move from a display with room `from` to one with room
    /// `to`: any that wouldn't be wholly on the new one is moved there, as far across and
    /// down as it was. Leaving its home display, where each stood there is kept.
    fn park(&mut self, ws: &Workspace, from_ident: &str, from: Rect, to: Rect) {
        let at_home = ws.home == from_ident;
        for &id in &ws.floating {
            let f = self.float(id);
            let Some((x, y)) = f.pos else { continue };
            if at_home {
                self.parked.insert(id, (from_ident.to_string(), (x, y)));
            }
            let (w, h) = f.size.unwrap_or((HOLD, HOLD));
            if x >= 0 && y >= 0 && x + w <= to.w && y + h <= to.h {
                continue;
            }
            let across = |at: i32, room: i32, len: i32, to_room: i32| {
                let part = if room > len { (at as f64 / (room - len) as f64).clamp(0.0, 1.0) } else { 0.5 };
                (part * (to_room - len.min(to_room)) as f64).round() as i32
            };
            let pos = (across(x, from.w, w, to.w), across(y, from.h, h, to.h));
            self.floats.insert(id, Float { pos: Some(pos), ..f });
        }
    }

    /// A workspace is home again: its floating windows stand where they stood before it left,
    /// unless they were moved by hand since.
    fn unpark(&mut self, ws: &Workspace, ident: &str, area: Rect) {
        for &id in &ws.floating {
            if self.parked.get(&id).is_some_and(|(home, _)| home == ident) {
                let (_, pos) = self.parked.remove(&id).unwrap_or_default();
                let f = self.float(id);
                self.floats.insert(id, Float { pos: Some(pos), ..f });
            } else if let Some((x, y)) = self.float(id).pos {
                // Never left where it can't be reached.
                let f = self.float(id);
                let (w, h) = f.size.unwrap_or((HOLD, HOLD));
                let pos = (x.min(area.w - w.min(area.w)).max(0), y.min(area.h - h.min(area.h)).max(0));
                self.floats.insert(id, Float { pos: Some(pos), ..f });
            }
        }
    }

    pub fn set_geometry(&mut self, name: &str, size: (i32, i32), area: Rect) -> bool {
        let Some(m) = self.mons.iter_mut().find(|m| m.name == name) else { return false };
        if m.size == size && m.area == area {
            return false;
        }
        m.size = size;
        m.area = area;
        self.settle();
        true
    }

    /// What a display's own line in the settings says about which way it scrolls.
    pub fn set_scroll(&mut self, name: &str, scroll: Option<Scroll>) {
        let Some(m) = self.mons.iter_mut().find(|m| m.name == name) else { return };
        if m.scroll != scroll {
            m.scroll = scroll;
            self.settle();
        }
    }

    /// What a display's own line in the settings says about how its workspaces place windows.
    pub fn set_output_layout(&mut self, name: &str, layout: Option<WindowLayout>) {
        let Some(m) = self.mons.iter_mut().find(|m| m.name == name) else { return };
        if m.layout != layout {
            m.layout = layout;
            self.settle();
        }
    }

    /// Whether the workspace in view on the focused display floats every window.
    pub fn floats(&self) -> bool {
        self.active_monitor().is_some_and(|m| m.wss.get(m.active).is_some_and(|ws| m.ws_floats(ws, &self.opts)))
    }

    /// Tell the workspace in view how to place its windows. `Some(None)`: as its display does.
    /// None: floating if it scrolls, scrolling if it floats. The windows nothing else has
    /// floated or tiled go along: floated where they stand, or put back in columns.
    pub fn set_workspace_layout(&mut self, to: Option<Option<WindowLayout>>) {
        let now = self.floats();
        let Some(ws) = self.ws() else { return };
        ws.layout = to.unwrap_or(Some(if now { WindowLayout::Scrolling } else { WindowLayout::Floating }));
        self.settle();
    }

    /// Whether the workspace in view on the focused display scrolls up and down.
    pub fn vertical(&self) -> bool {
        self.active_monitor().is_some_and(|m| m.wss.get(m.active).is_some_and(|ws| m.ws_vertical(ws, &self.opts)))
    }

    /// Tell the workspace in view which way to scroll. `Some(None)`: as its display does.
    /// None: the other way from now.
    pub fn set_workspace_scroll(&mut self, to: Option<Option<Scroll>>) {
        let now = self.vertical();
        let Some(ws) = self.ws() else { return };
        ws.scroll = to.unwrap_or(Some(if now { Scroll::Horizontal } else { Scroll::Vertical }));
        self.settle();
    }

    /// A direction on the screen as a direction on the strip, which is laid out as if it
    /// ran across: on a display that scrolls up and down, down is the next row.
    fn on_strip(&self, dir: Dir) -> Dir {
        if !self.vertical() {
            return dir;
        }
        match dir {
            Dir::Left => Dir::Up,
            Dir::Right => Dir::Down,
            Dir::Up => Dir::Left,
            Dir::Down => Dir::Right,
        }
    }

    /// The way to the next column (or row), or the one before, on the screen.
    pub fn along(&self, forward: bool) -> Dir {
        match (self.vertical(), forward) {
            (false, true) => Dir::Right,
            (false, false) => Dir::Left,
            (true, true) => Dir::Down,
            (true, false) => Dir::Up,
        }
    }

    pub fn monitor(&self, name: &str) -> Option<usize> {
        self.mons.iter().position(|m| m.name == name && !m.orphan)
    }

    pub fn active_monitor(&self) -> Option<&Monitor> {
        self.mons.get(self.active_mon)
    }

    pub fn set_active_monitor(&mut self, name: &str) {
        if let Some(i) = self.monitor(name) {
            self.active_mon = i;
        }
    }

    // ---- looking things up ----

    fn ws(&mut self) -> Option<&mut Workspace> {
        let m = self.mons.get_mut(self.active_mon)?;
        m.wss.get_mut(m.active)
    }

    pub fn active_workspace(&self) -> Option<&Workspace> {
        let m = self.mons.get(self.active_mon)?;
        m.wss.get(m.active)
    }

    /// The window that has the focus.
    pub fn active_window(&self) -> Option<WinId> {
        self.active_workspace().and_then(|w| w.active_window())
    }

    /// The display and workspace (by position) a window is on.
    pub fn find(&self, id: WinId) -> Option<(usize, usize)> {
        for (mi, m) in self.mons.iter().enumerate() {
            for (wi, ws) in m.wss.iter().enumerate() {
                if ws.windows().any(|w| w == id) {
                    return Some((mi, wi));
                }
            }
        }
        None
    }

    /// Column and row, both from 1, for a tiled window.
    pub fn position(&self, id: WinId) -> Option<(usize, usize)> {
        let (mi, wi) = self.find(id)?;
        let ws = &self.mons[mi].wss[wi];
        ws.cols.iter().enumerate().find_map(|(c, col)| col.wins.iter().position(|w| *w == id).map(|r| (c + 1, r + 1)))
    }

    /// Whether a window's column is as wide as the screen allows.
    pub fn column_maximized(&self, id: WinId) -> bool {
        self.find(id).is_some_and(|(mi, wi)| self.mons[mi].wss[wi].cols.iter().any(|c| c.maximized && c.wins.contains(&id)))
    }

    pub fn is_floating(&self, id: WinId) -> bool {
        self.find(id).is_some_and(|(mi, wi)| self.mons[mi].wss[wi].floating.contains(&id))
    }

    pub fn is_fullscreen(&self, id: WinId) -> bool {
        self.find(id).is_some_and(|(mi, wi)| self.mons[mi].wss[wi].fullscreen == Some(id))
    }

    /// Whether a window fills what it can: its column as wide as the screen, or a floating
    /// window snapped to all the room on its display.
    pub fn is_maximized(&self, id: WinId) -> bool {
        if !self.is_floating(id) {
            return self.column_maximized(id);
        }
        let Some(area) = self.area_of(id) else { return false };
        let f = self.float(id);
        let (pos, size) = self.snapped(id, self.room(area), area);
        f.before.is_some() && f.pos == Some(pos) && f.size == Some(size)
    }

    // ---- windows coming and going ----

    /// A new window: a column of its own, right of the focused one (or floating over them).
    #[cfg(test)]
    pub fn add_window(&mut self, id: WinId, floating: bool, on: Option<&str>) {
        self.open_window(id, Open { floating: floating.then_some(true), output: on, ..Default::default() });
    }

    /// The workspace a new window opens on: the one it names, else the one in view on the
    /// display it names, else the one with the focus.
    fn opens_on(&self, output: Option<&str>, workspace: Option<&WorkspaceRef>) -> Option<(usize, usize)> {
        match workspace.and_then(|w| self.workspace_at(w)) {
            Some(at) => Some(at),
            None => {
                let mi = output.and_then(|n| self.monitor(n)).unwrap_or(self.active_mon);
                self.mons.get(mi).map(|m| (mi, m.active))
            }
        }
    }

    /// Whether a window opening there would float, where nothing else says.
    pub fn floats_new(&self, output: Option<&str>, workspace: Option<&WorkspaceRef>) -> bool {
        self.opens_on(output, workspace).is_some_and(|(mi, wi)| self.mons[mi].ws_floats(&self.mons[mi].wss[wi], &self.opts))
    }

    /// The window with the whole display where a new window would open, if there is one.
    pub fn fullscreen_where(&self, output: Option<&str>, workspace: Option<&WorkspaceRef>) -> Option<WinId> {
        self.opens_on(output, workspace).and_then(|(mi, wi)| self.mons[mi].wss[wi].fullscreen)
    }

    /// A new window, where and how its rules say.
    pub fn open_window(&mut self, id: WinId, open: Open) {
        let Some((mi, wi)) = self.opens_on(open.output, open.workspace) else { return };
        let floating = match open.floating {
            Some(f) => {
                self.chosen.insert(id, f);
                f
            }
            None => self.mons[mi].ws_floats(&self.mons[mi].wss[wi], &self.opts),
        };
        if floating && open.floating.is_none() {
            let middle = self.mons[mi].wss[wi].floating.iter().filter(|w| self.float(**w).pos.is_none()).count() as i32;
            if middle > 0 {
                self.cascade.insert(id, middle % 8);
            }
        }
        let width = open.width.unwrap_or(self.opts.default_width);
        let ws = &mut self.mons[mi].wss[wi];
        let was = (ws.active, ws.float_focus, ws.cols.is_empty() && ws.floating.is_empty());
        let over = open.over && floating && ws.fullscreen.is_some();
        if open.focus && !over {
            // It is not to open out of sight behind a window that has the whole screen.
            ws.fullscreen = None;
        }
        if floating {
            ws.floating.push(id);
            ws.float_focus = Some(id);
            if over {
                ws.over.push(id);
            }
        } else {
            ws.insert_column(Column { wins: vec![id], active: 0, width, maximized: open.maximized, tabbed: false });
        }
        if open.focus {
            self.active_mon = mi;
            self.mons[mi].active = wi;
        } else if !was.2 {
            // The focus stays with what had it. The new column went in after it.
            ws.active = was.0;
            ws.float_focus = was.1;
            if floating && was.1.is_some() {
                // Under the floating window that has the focus, not over it.
                let n = ws.floating.len();
                ws.floating.swap(n - 1, n - 2);
            }
        }
        self.settle();
    }

    // ---- a session's windows, kept and put back ----

    /// Where a window stands now. None: it is on no workspace (put away in a scratchpad).
    pub fn stand(&self, id: WinId) -> Option<Stand> {
        let (mi, wi) = self.find(id)?;
        let (m, ws) = (&self.mons[mi], &self.mons[mi].wss[wi]);
        let column = ws.cols.iter().enumerate().find_map(|(ci, c)| c.wins.iter().position(|w| *w == id).map(|row| InColumn { column: ci, row, width: c.width, maximized: c.maximized, tabbed: c.tabbed, height: self.heights.get(&id).copied() }));
        let f = self.float(id);
        // A window snapped to part of the display goes back to where it was before that.
        let (pos, size) = f.before.unwrap_or((f.pos, f.size));
        Some(Stand { output: m.ident.clone(), output_name: m.name.clone(), workspace: wi, workspace_name: ws.name.clone(), column, pos, size })
    }

    /// A new window that was open in the session before this one: back on the display and
    /// the workspace it stood on, in its column among the others put back, or floating where
    /// it was. Workspaces come back in the order they had; one of them is made when it isn't
    /// there yet. `focus`: it takes the focus, and its workspace comes into view.
    pub fn open_restored(&mut self, id: WinId, at: &Stand, focus: bool) {
        let named = at.workspace_name.as_ref().and_then(|n| self.workspace_at(&WorkspaceRef::Name(n.clone())));
        let Some(mi) = named.map(|(mi, _)| mi).or_else(|| self.mons.iter().position(|m| !m.orphan && m.ident == at.output)).or_else(|| self.monitor(&at.output_name)).or_else(|| (!self.mons.is_empty()).then_some(self.active_mon.min(self.mons.len() - 1))) else { return };
        let key = (at.output.clone(), at.workspace);
        let known = self.restored_wss.get(&key).and_then(|id| self.mons.iter().enumerate().find_map(|(mi, m)| m.wss.iter().position(|w| w.id == *id).map(|wi| (mi, wi))));
        let (mi, wi) = match named.or(known) {
            Some(at) => at,
            None => {
                // Between the workspaces put back already that came before it and after it.
                let place = |ws_id: &u64| self.mons[mi].wss.iter().position(|w| w.id == *ws_id);
                let others = || self.restored_wss.iter().filter(|((o, _), _)| *o == at.output);
                let before = others().filter(|((_, n), _)| *n < at.workspace).filter_map(|(_, w)| place(w)).max();
                let after = others().filter(|((_, n), _)| *n > at.workspace).filter_map(|(_, w)| place(w)).min();
                let m = &self.mons[mi];
                let free = |i: usize| m.wss[i].is_empty() && m.wss[i].name.is_none();
                let wi = match (before, after) {
                    (Some(b), _) if free(b + 1) => b + 1,
                    (None, None) if free(m.active) => m.active,
                    (None, None) => m.wss.len() - 1,
                    (b, a) => {
                        let i = b.map_or(a.unwrap_or(0), |b| b + 1);
                        let ws = self.new_ws();
                        let m = &mut self.mons[mi];
                        m.wss.insert(i, ws);
                        if i <= m.active {
                            m.active += 1;
                            m.pos += 1.0;
                        }
                        i
                    }
                };
                (mi, wi)
            }
        };
        let floats = self.mons[mi].ws_floats(&self.mons[mi].wss[wi], &self.opts);
        let ws_id = self.mons[mi].wss[wi].id;
        self.restored_wss.insert(key, ws_id);
        match at.column {
            Some(c) if !floats => {
                let theirs = |w: &WinId| self.restored.get(w).filter(|(ws, _, _)| *ws == ws_id).map(|(_, col, row)| (*col, *row));
                let ws = &self.mons[mi].wss[wi];
                let same = ws.cols.iter().position(|col| col.wins.iter().any(|w| theirs(w).is_some_and(|(col, _)| col == c.column)));
                let (ci, row) = match same {
                    Some(ci) => (ci, ws.cols[ci].wins.iter().filter(|w| theirs(w).is_none_or(|(_, row)| row < c.row)).count()),
                    None => {
                        let before = ws.cols.iter().rposition(|col| col.wins.iter().any(|w| theirs(w).is_some_and(|(col, _)| col < c.column)));
                        let after = ws.cols.iter().position(|col| col.wins.iter().any(|w| theirs(w).is_some_and(|(col, _)| col > c.column)));
                        (before.map_or(after.unwrap_or(ws.cols.len()), |b| b + 1), 0)
                    }
                };
                let ws = &mut self.mons[mi].wss[wi];
                let was_empty = ws.cols.is_empty();
                match same {
                    Some(_) => {
                        let col = &mut ws.cols[ci];
                        col.wins.insert(row, id);
                        col.tabbed = c.tabbed;
                        if focus {
                            col.active = row;
                        } else if row <= col.active {
                            col.active += 1;
                        }
                    }
                    None => {
                        ws.cols.insert(ci, Column { wins: vec![id], active: 0, width: c.width.clamp(0.05, 1.0), maximized: c.maximized, tabbed: c.tabbed });
                        if !focus && !was_empty && ci <= ws.active {
                            ws.active += 1;
                        }
                    }
                }
                if focus {
                    ws.active = ci;
                    ws.float_focus = None;
                    ws.fullscreen = None;
                }
                if let Some(h) = c.height {
                    self.heights.insert(id, h);
                }
                self.restored.insert(id, (ws_id, c.column, c.row));
            }
            _ => {
                // A window that was tiled, on a workspace that floats every window now, floats
                // as its others do; one that floated where others are tiled was floated on
                // purpose, and stays so.
                if at.column.is_none() && !floats {
                    self.chosen.insert(id, true);
                }
                if at.pos.is_some() || at.size.is_some() {
                    self.set_float(id, Float { pos: at.pos, size: at.size, ..Float::default() });
                }
                let ws = &mut self.mons[mi].wss[wi];
                let had = ws.float_focus;
                ws.floating.push(id);
                if focus || (ws.cols.is_empty() && had.is_none()) {
                    ws.float_focus = Some(id);
                } else if had.is_some() {
                    // Under the floating window that has the focus, not over it.
                    let n = ws.floating.len();
                    ws.floating.swap(n - 1, n - 2);
                }
            }
        }
        if focus {
            self.active_mon = mi;
            self.mons[mi].active = wi;
        }
        self.settle();
    }

    /// The session's windows are all back, or given up on: what comes now opens as any
    /// window does.
    pub fn restored_done(&mut self) {
        self.restored.clear();
        self.restored_wss.clear();
    }

    // ---- workspaces with names ----

    /// The workspaces the settings name, in their order: each is made if it isn't there,
    /// on the display it asks for, and kept when empty. One whose line has gone is a
    /// workspace like any other again.
    #[allow(clippy::type_complexity)]
    pub fn set_named_workspaces(&mut self, wanted: &[(String, Option<String>, Option<Scroll>, Option<WindowLayout>)]) {
        if self.mons.is_empty() {
            return;
        }
        for ws in self.mons.iter_mut().flat_map(|m| m.wss.iter_mut()) {
            if ws.name.as_ref().is_some_and(|n| !wanted.iter().any(|w| w.0 == *n)) {
                ws.name = None;
                ws.named_scroll = None;
                ws.named_layout = None;
            }
        }
        for (name, output, scroll, layout) in wanted {
            let to = output.as_deref().and_then(|o| self.monitor(o));
            let at = self.workspace_at(&WorkspaceRef::Name(name.clone()));
            let mut ws = match at {
                // Where it should be already.
                Some((mi, wi)) if to.is_none_or(|t| t == mi) => {
                    let ws = &mut self.mons[mi].wss[wi];
                    ws.named_scroll = *scroll;
                    ws.named_layout = *layout;
                    if let Some(o) = output {
                        ws.home.clone_from(o);
                    }
                    continue;
                }
                Some((mi, wi)) => {
                    let m = &mut self.mons[mi];
                    let ws = m.wss.remove(wi);
                    if wi < m.active {
                        m.active -= 1;
                        m.pos = (m.pos - 1.0).max(0.0);
                    }
                    ws
                }
                None => {
                    let mut ws = self.new_ws();
                    ws.name = Some(name.clone());
                    ws
                }
            };
            ws.named_scroll = *scroll;
            ws.named_layout = *layout;
            ws.home = output.clone().unwrap_or_default();
            // After the named ones already there, before the rest.
            let m = &mut self.mons[to.unwrap_or(0)];
            let i = m.wss.iter().take_while(|w| w.name.is_some()).count();
            let fresh = m.wss.len() == 1 && m.wss[0].is_empty() && m.wss[0].name.is_none();
            m.wss.insert(i, ws);
            // A display that had nothing yet starts on its first named workspace.
            if i <= m.active && !fresh {
                m.active += 1;
                m.pos += 1.0;
            }
        }
        self.settle();
    }

    /// The display and place in its stack of a workspace: a number counts on the focused
    /// display, a name is looked for on all of them.
    pub fn workspace_at(&self, r: &WorkspaceRef) -> Option<(usize, usize)> {
        match r {
            WorkspaceRef::Index(i) => {
                let m = self.mons.get(self.active_mon)?;
                Some((self.active_mon, (*i).min(m.wss.len().checked_sub(1)?)))
            }
            WorkspaceRef::Name(n) => self.mons.iter().enumerate().find_map(|(mi, m)| m.wss.iter().position(|w| w.name.as_deref() == Some(n.as_str())).map(|wi| (mi, wi))),
        }
    }

    /// Show a workspace, on whichever display it is.
    pub fn focus_workspace_ref(&mut self, r: &WorkspaceRef) {
        let Some((mi, wi)) = self.workspace_at(r) else { return };
        self.active_mon = mi;
        self.mons[mi].active = wi;
        self.settle();
    }

    /// Send the focused column (or just the focused window) to a workspace, on whichever
    /// display it is; the focus goes with it.
    pub fn move_to_workspace_ref(&mut self, r: &WorkspaceRef, whole_column: bool) {
        let Some((tm, to)) = self.workspace_at(r) else { return };
        let width = self.opts.default_width;
        let from_mon = self.active_mon;
        let Some(m) = self.mons.get_mut(from_mon) else { return };
        if (tm, to) == (from_mon, m.active) {
            return;
        }
        // The target's id, to find it again if taking the window away shifts the stack.
        let target = self.mons[tm].wss[to].id;
        let m = &mut self.mons[from_mon];
        let ws = &mut m.wss[m.active];
        let moved = if let Some(f) = ws.float_focus {
            ws.remove(f);
            Err(f)
        } else {
            if ws.cols.is_empty() {
                return;
            }
            let a = ws.active;
            Ok(if whole_column || ws.cols[a].wins.len() == 1 {
                if ws.cols[a].wins.iter().any(|w| ws.fullscreen == Some(*w)) {
                    ws.fullscreen = None;
                }
                let c = ws.cols.remove(a);
                ws.active = a.saturating_sub(1);
                c
            } else {
                let id = ws.cols[a].wins[ws.cols[a].active];
                ws.remove(id);
                Column { wins: vec![id], active: 0, width, maximized: false, tabbed: false }
            })
        };
        let Some(to) = self.mons[tm].wss.iter().position(|w| w.id == target) else { return };
        let t = &mut self.mons[tm].wss[to];
        match moved {
            Ok(col) => t.insert_column(col),
            Err(f) => {
                t.floating.push(f);
                t.float_focus = Some(f);
            }
        }
        self.active_mon = tm;
        self.mons[tm].active = to;
        self.settle();
    }

    pub fn remove_window(&mut self, id: WinId) {
        self.chosen.remove(&id);
        self.bar_rules.remove(&id);
        self.cascade.remove(&id);
        self.scratch.retain(|w| *w != id);
        self.shown.retain(|w| *w != id);
        self.scratch_names.remove(&id);
        self.floats.remove(&id);
        self.parked.remove(&id);
        self.restored.remove(&id);
        for m in &mut self.mons {
            for ws in &mut m.wss {
                if ws.remove(id) {
                    self.heights.remove(&id);
                    self.settle();
                    return;
                }
            }
        }
    }

    /// Give a window the focus, switching display and workspace to where it is.
    pub fn focus_window(&mut self, id: WinId) {
        let Some((mi, wi)) = self.find(id) else { return };
        self.active_mon = mi;
        let m = &mut self.mons[mi];
        m.active = wi;
        let ws = &mut m.wss[wi];
        if ws.floating.contains(&id) {
            ws.floating.retain(|w| *w != id);
            ws.floating.push(id);
            ws.float_focus = Some(id);
        } else {
            ws.float_focus = None;
            for (ci, col) in ws.cols.iter_mut().enumerate() {
                if let Some(r) = col.wins.iter().position(|w| *w == id) {
                    col.active = r;
                    ws.active = ci;
                }
            }
        }
        if ws.fullscreen.is_some_and(|f| f != id) && !ws.is_over(id) {
            ws.fullscreen = None;
        }
        self.settle();
    }

    /// A floating window became the dialog of `parent`, which has the whole screen on its
    /// workspace: it is drawn over that window, which stays full screen.
    pub fn put_over_fullscreen(&mut self, id: WinId, parent: WinId) {
        let Some((mi, wi)) = self.find(id) else { return };
        let ws = &mut self.mons[mi].wss[wi];
        if id != parent && ws.fullscreen == Some(parent) && ws.floating.contains(&id) && !ws.over.contains(&id) {
            ws.over.push(id);
        }
    }

    // ---- moving the focus ----

    pub fn focus(&mut self, dir: Dir) {
        let dir = self.on_strip(dir);
        let Some(ws) = self.ws() else { return };
        ws.float_focus = None;
        // Going to another window leaves full screen: the focus is never out of sight.
        ws.fullscreen = None;
        if ws.cols.is_empty() {
            self.settle();
            return;
        }
        match dir {
            Dir::Left => ws.active = ws.active.saturating_sub(1),
            Dir::Right => ws.active = (ws.active + 1).min(ws.cols.len() - 1),
            Dir::Up => {
                let c = &mut ws.cols[ws.active];
                c.active = c.active.saturating_sub(1);
            }
            Dir::Down => {
                let c = &mut ws.cols[ws.active];
                c.active = (c.active + 1).min(c.wins.len() - 1);
            }
        }
        self.settle();
    }

    /// As `focus`, but where there is no window further that way in the column (the row),
    /// on to the workspace that way.
    pub fn focus_or_workspace(&mut self, dir: Dir) {
        let across = match self.on_strip(dir) {
            Dir::Up => Some(-1),
            Dir::Down => Some(1),
            _ => None,
        };
        let at_end = |ws: &Workspace, by: i32| ws.float_focus.is_some() || ws.cols.get(ws.active).is_none_or(|c| if by < 0 { c.active == 0 } else { c.active + 1 >= c.wins.len() });
        match (across, self.active_workspace()) {
            (Some(by), Some(ws)) if at_end(ws, by) => self.focus_workspace_by(by),
            _ => self.focus(dir),
        }
    }

    pub fn focus_column_edge(&mut self, last: bool) {
        let Some(ws) = self.ws() else { return };
        ws.float_focus = None;
        ws.fullscreen = None;
        ws.active = if last { ws.cols.len().saturating_sub(1) } else { 0 };
        self.settle();
    }

    /// Between the floating windows and the columns under them.
    pub fn switch_floating_focus(&mut self) {
        let Some(ws) = self.ws() else { return };
        ws.fullscreen = None;
        ws.float_focus = match ws.float_focus {
            Some(_) if !ws.cols.is_empty() => None,
            Some(f) => Some(f),
            None => ws.floating.last().copied(),
        };
    }

    // ---- moving windows ----

    pub fn move_column(&mut self, dir: Dir) {
        let dir = self.on_strip(dir);
        let Some(ws) = self.ws() else { return };
        if ws.cols.is_empty() || ws.float_focus.is_some() {
            return;
        }
        let a = ws.active;
        match dir {
            Dir::Left if a > 0 => {
                ws.cols.swap(a, a - 1);
                ws.active = a - 1;
            }
            Dir::Right if a + 1 < ws.cols.len() => {
                ws.cols.swap(a, a + 1);
                ws.active = a + 1;
            }
            Dir::Up | Dir::Down => {
                let c = &mut ws.cols[a];
                let r = c.active;
                if dir == Dir::Up && r > 0 {
                    c.wins.swap(r, r - 1);
                    c.active = r - 1;
                } else if dir == Dir::Down && r + 1 < c.wins.len() {
                    c.wins.swap(r, r + 1);
                    c.active = r + 1;
                }
            }
            _ => {}
        }
        self.settle();
    }

    /// Into the neighbouring column when the window has a column to itself; out into a
    /// column of its own when it shares one.
    pub fn consume_or_expel(&mut self, dir: Dir) {
        let width = self.opts.default_width;
        let Some(ws) = self.ws() else { return };
        if ws.cols.is_empty() || ws.float_focus.is_some() {
            return;
        }
        let a = ws.active;
        if ws.cols[a].wins.len() > 1 {
            let c = &mut ws.cols[a];
            let id = c.wins.remove(c.active);
            c.active = c.active.min(c.wins.len() - 1);
            let at = if dir == Dir::Left { a } else { a + 1 };
            ws.cols.insert(at, Column { wins: vec![id], active: 0, width, maximized: false, tabbed: false });
            ws.active = at;
        } else {
            let to = match dir {
                Dir::Left if a > 0 => a - 1,
                Dir::Right if a + 1 < ws.cols.len() => a + 1,
                _ => return,
            };
            let id = ws.cols[a].wins[0];
            ws.cols[to].wins.push(id);
            ws.cols[to].active = ws.cols[to].wins.len() - 1;
            ws.cols.remove(a);
            ws.active = if to > a { to - 1 } else { to };
        }
        self.settle();
    }

    // ---- sizes ----

    pub fn switch_preset_width(&mut self) {
        let presets = self.opts.presets.clone();
        let Some(ws) = self.ws() else { return };
        let Some(c) = ws.cols.get_mut(ws.active) else { return };
        c.maximized = false;
        let next = presets.iter().copied().find(|p| *p > c.width + 0.005).or(presets.first().copied());
        if let Some(p) = next {
            c.width = p;
        }
        self.settle();
    }

    pub fn change_width(&mut self, by: f64) {
        let Some(ws) = self.ws() else { return };
        let Some(c) = ws.cols.get_mut(ws.active) else { return };
        c.maximized = false;
        c.width = (c.width + by).clamp(0.1, 1.0);
        self.settle();
    }

    pub fn set_width(&mut self, to: f64) {
        let Some(ws) = self.ws() else { return };
        let Some(c) = ws.cols.get_mut(ws.active) else { return };
        c.maximized = false;
        c.width = to.clamp(0.1, 1.0);
        self.settle();
    }

    /// The column a window is in: how wide it is (a part of the screen along the strip), how
    /// many pixels the whole of that is, and whether the strip runs down. None for a window
    /// that isn't in a column.
    pub fn column_width_of(&self, id: WinId) -> Option<(f64, f64, bool)> {
        let (mi, wi) = self.find(id)?;
        let m = &self.mons[mi];
        let ws = &m.wss[wi];
        let c = ws.cols.iter().find(|c| c.wins.contains(&id))?;
        let vertical = m.ws_vertical(ws, &self.opts);
        let along = if vertical { m.area.h } else { m.area.w };
        let whole = (along - 2 * self.opts.gaps_out + self.opts.gaps).max(1) as f64;
        Some((if c.maximized { 1.0 } else { c.width }, whole, vertical))
    }

    /// Make the column a window is in this wide, wherever the focus is. `from_start`: its far
    /// edge (the right, or the bottom) stays where it is on the screen and the near one
    /// moves, as far as the strip can be scrolled to allow it.
    pub fn set_column_width_of(&mut self, id: WinId, to: f64, from_start: bool) {
        let Some((mi, wi)) = self.find(id) else { return };
        let o = self.opts.clone();
        let m = &mut self.mons[mi];
        let area = m.strip_area(m.ws_vertical(&m.wss[wi], &o));
        let ws = &mut m.wss[wi];
        let Some(ci) = ws.cols.iter().position(|c| c.wins.contains(&id)) else { return };
        let was = ws.col_width(ci, &area, &o);
        ws.cols[ci].maximized = false;
        ws.cols[ci].width = to.clamp(0.1, 1.0);
        if from_start {
            // The strip is scrolled by as much as the column grew, so what is after it stays put.
            let last = ws.cols.len() - 1;
            let end = (ws.col_x(last, &area, &o) + ws.col_width(last, &area, &o)) as f64;
            let room = (area.w - 2 * o.gaps_out) as f64;
            ws.view_to = (ws.view_to + (ws.col_width(ci, &area, &o) - was) as f64).clamp(0.0, (end - room).max(0.0));
        }
        self.settle();
    }

    /// Give the focused window a height of its own: a part of the column's height, or
    /// (`by`) that much more or less than it has now. None: back to sharing the room.
    pub fn set_height(&mut self, to: Option<f64>, by: bool) {
        let Some(ws) = self.active_workspace() else { return };
        let Some(col) = ws.cols.get(ws.active) else { return };
        let Some(&id) = col.wins.get(col.active) else { return };
        match to {
            None => {
                self.heights.remove(&id);
            }
            Some(v) => {
                // What it has now, when it was sharing: an equal part of what the others left.
                let (set, free): (Vec<f64>, Vec<WinId>) = (col.wins.iter().filter_map(|w| self.heights.get(w).copied()).collect(), col.wins.iter().copied().filter(|w| !self.heights.contains_key(w)).collect());
                let now = self.heights.get(&id).copied().unwrap_or_else(|| ((1.0 - set.iter().sum::<f64>()) / free.len().max(1) as f64).max(0.1));
                self.heights.insert(id, if by { now + v } else { v }.clamp(0.1, 1.0));
            }
        }
        self.settle();
    }

    /// How tall each window of a column is, and how far down the first one starts, given
    /// the height there is for windows (the gaps between them already taken off).
    fn column_heights(&self, col: &Column, room: i32) -> (Vec<i32>, i32) {
        let set: Vec<Option<f64>> = col.wins.iter().map(|w| self.heights.get(w).copied()).collect();
        let asked: f64 = set.iter().flatten().sum();
        let free = set.iter().filter(|h| h.is_none()).count();
        // More asked for than there is: everyone gives a little.
        let shrink = if asked > 1.0 || (free > 0 && asked > 0.9) { (if free > 0 { 0.9 } else { 1.0 }) / asked } else { 1.0 };
        let left = room - set.iter().flatten().map(|h| (h * shrink * room as f64).round() as i32).sum::<i32>();
        let mut out: Vec<i32> = set.iter().map(|h| h.map_or(left / free.max(1) as i32, |h| (h * shrink * room as f64).round() as i32).max(1)).collect();
        if free > 0 {
            // The last sharing window takes the pixels the division left over.
            if let Some(i) = set.iter().rposition(|h| h.is_none()) {
                out[i] = (out[i] + room - out.iter().sum::<i32>()).max(1);
            }
            return (out, 0);
        }
        let spare = (room - out.iter().sum::<i32>()).max(0);
        (out, if self.opts.center_short_columns { spare / 2 } else { 0 })
    }

    /// The focused column's windows as tabs, or all showing again.
    pub fn toggle_tabbed(&mut self) {
        let Some(ws) = self.ws() else { return };
        let Some(c) = ws.cols.get_mut(ws.active) else { return };
        c.tabbed = !c.tabbed;
        self.settle();
    }

    pub fn toggle_maximized(&mut self) {
        let Some(ws) = self.ws() else { return };
        let Some(c) = ws.cols.get_mut(ws.active) else { return };
        c.maximized = !c.maximized;
        self.settle();
    }

    pub fn center_column(&mut self) {
        let o = self.opts.clone();
        let Some(m) = self.mons.get_mut(self.active_mon) else { return };
        let Some(ws) = m.wss.get(m.active) else { return };
        let area = m.strip_area(m.ws_vertical(ws, &o));
        let Some(ws) = m.wss.get_mut(m.active) else { return };
        if ws.cols.is_empty() {
            return;
        }
        let x = ws.col_x(ws.active, &area, &o) as f64;
        let w = ws.col_width(ws.active, &area, &o) as f64;
        ws.view_to = x - ((area.w - 2 * o.gaps_out) as f64 - w) / 2.0;
    }

    pub fn set_fullscreen(&mut self, id: WinId, on: Option<bool>) {
        let Some((mi, wi)) = self.find(id) else { return };
        let ws = &mut self.mons[mi].wss[wi];
        let on = on.unwrap_or(ws.fullscreen != Some(id));
        if on {
            ws.fullscreen = Some(id);
        } else if ws.fullscreen == Some(id) {
            ws.fullscreen = None;
        }
        self.settle();
    }

    /// Take a tiled window from where it is and put it down at a spot; it has the focus there.
    pub fn drop_window(&mut self, id: WinId, spot: Spot) {
        let Some((mi, wi)) = self.find(id) else { return };
        if matches!(spot, Spot::Before(a) | Spot::After(a) | Spot::Above(a) | Spot::Below(a) if a == id) || self.mons[mi].wss[wi].floating.contains(&id) {
            return;
        }
        // A window that had a column to itself keeps that column's width.
        let from = &self.mons[mi].wss[wi];
        let alone = from.cols.iter().find(|c| c.wins == [id]).map(|c| (c.width, c.maximized));
        let (width, maximized) = alone.unwrap_or((self.opts.default_width, false));
        let col = Column { wins: vec![id], active: 0, width, maximized, tabbed: false };
        self.mons[mi].wss[wi].remove(id);
        self.heights.remove(&id);
        let (tm, tw) = match spot {
            Spot::Last(m) if m < self.mons.len() => (m, self.mons[m].active),
            Spot::Before(a) | Spot::After(a) | Spot::Above(a) | Spot::Below(a) if self.find(a).is_some() => self.find(a).unwrap(),
            // Nowhere to go after all: back as a column where it was.
            _ => (mi, wi.min(self.mons[mi].wss.len() - 1)),
        };
        let ws = &mut self.mons[tm].wss[tw];
        let anchor = |ws: &Workspace, a: WinId| ws.cols.iter().enumerate().find_map(|(c, col)| col.wins.iter().position(|w| *w == a).map(|r| (c, r)));
        match spot {
            Spot::Before(a) | Spot::After(a) if anchor(ws, a).is_some() => {
                let at = anchor(ws, a).unwrap().0 + usize::from(matches!(spot, Spot::After(_)));
                ws.cols.insert(at, col);
                ws.active = at;
            }
            Spot::Above(a) | Spot::Below(a) if anchor(ws, a).is_some() => {
                let (c, r) = anchor(ws, a).unwrap();
                let at = r + usize::from(matches!(spot, Spot::Below(_)));
                ws.cols[c].wins.insert(at, id);
                ws.cols[c].active = at;
                ws.active = c;
            }
            _ => {
                ws.cols.push(col);
                ws.active = ws.cols.len() - 1;
            }
        }
        ws.float_focus = None;
        ws.fullscreen = None;
        self.active_mon = tm;
        self.mons[tm].active = tw;
        self.settle();
    }

    /// Send a window to another display, a column of its own on the workspace in view there.
    /// A floating window floats there too, at its size, as far across and down the room
    /// around it as it was, and all of it on that display. `float_size`: the size each
    /// floating window has chosen.
    pub fn move_window_to_monitor(&mut self, id: WinId, name: &str, float_size: &dyn Fn(WinId) -> (i32, i32)) {
        let (Some((mi, wi)), Some(to)) = (self.find(id), self.monitor(name)) else { return };
        if mi == to {
            return;
        }
        let floating = self.mons[mi].wss[wi].floating.contains(&id);
        if floating && self.float(id).pos.is_some() {
            let (from, area) = (self.mons[mi].area, self.mons[to].area);
            let r = self.float_rect(id, &from, self.float_size(id).unwrap_or_else(|| float_size(id)), self.bar_for(id, true));
            let across = |at: i32, room: i32, len: i32, to_room: i32| {
                let part = if room > len { (at as f64 / (room - len) as f64).clamp(0.0, 1.0) } else { 0.5 };
                (part * (to_room - len.min(to_room)) as f64).round() as i32
            };
            let pos = (across(r.x - from.x, from.w, r.w, area.w), across(r.y - from.y, from.h, r.h, area.h));
            let size = self.float(id).size;
            self.parked.remove(&id);
            self.floats.insert(id, Float { pos: Some(pos), size, ..Default::default() });
        }
        let width = self.opts.default_width;
        self.mons[mi].wss[wi].remove(id);
        self.heights.remove(&id);
        let t = &mut self.mons[to];
        let ws = &mut t.wss[t.active];
        if floating {
            ws.floating.push(id);
            ws.float_focus = Some(id);
        } else {
            ws.insert_column(Column { wins: vec![id], active: 0, width, maximized: false, tabbed: false });
        }
        self.active_mon = to;
        self.settle();
    }

    // ---- the scratchpad ----

    /// Put the focused window away: out of sight, on no workspace, until asked for. With a
    /// name it goes into that scratchpad, which has a key of its own.
    pub fn move_to_scratchpad(&mut self, name: Option<&str>) {
        let Some(id) = self.active_window() else { return };
        if let Some(ws) = self.ws() {
            ws.remove(id);
        }
        self.put_away(id, name);
        self.settle();
    }

    /// Put a window that is on no workspace into a scratchpad: one that opens there.
    pub fn put_away(&mut self, id: WinId, name: Option<&str>) {
        self.heights.remove(&id);
        self.shown.retain(|w| *w != id);
        self.scratch.retain(|w| *w != id);
        self.scratch.push(id);
        match name {
            Some(n) => self.scratch_names.insert(id, n.to_string()),
            None => self.scratch_names.remove(&id),
        };
    }

    /// Put a window away into its scratchpad (the plain one, unless it came from one with a
    /// name), as a taskbar minimizes it.
    pub fn minimize(&mut self, id: WinId) {
        let Some((mi, wi)) = self.find(id) else { return };
        self.mons[mi].wss[wi].remove(id);
        let name = self.scratch_names.get(&id).cloned();
        self.put_away(id, name.as_deref());
        self.settle();
    }

    /// Bring one window that was put away back, floating over the workspace in view, with
    /// the focus.
    pub fn bring_back(&mut self, id: WinId) {
        let Some(i) = self.scratch.iter().position(|w| *w == id) else { return };
        if self.ws().is_none() {
            return;
        }
        self.scratch.remove(i);
        if !self.shown.contains(&id) {
            self.shown.push(id);
        }
        let Some(ws) = self.ws() else { return };
        ws.floating.push(id);
        ws.float_focus = Some(id);
        self.settle();
    }

    /// How much of the screen each named scratchpad's window takes, where its line says.
    pub fn set_scratchpad_sizes(&mut self, sizes: HashMap<String, f64>) {
        self.scratch_sizes = sizes;
    }

    fn in_scratchpad(&self, id: WinId, name: Option<&str>) -> bool {
        self.scratch_names.get(&id).map(String::as_str) == name
    }

    /// A scratchpad's windows on show on the workspace in view.
    pub fn scratchpad_in_view(&self, name: Option<&str>) -> Vec<WinId> {
        self.active_workspace().map(|ws| ws.floating.iter().copied().filter(|w| self.shown.contains(w) && self.in_scratchpad(*w, name)).collect()).unwrap_or_default()
    }

    /// The scratchpad key: put away what is on show here; else show the next window put
    /// away, floating over this workspace; else bring over one on show somewhere else.
    pub fn toggle_scratchpad(&mut self, name: Option<&str>) -> Scratch {
        let here = self.scratchpad_in_view(name);
        if !here.is_empty() {
            for id in here {
                if let Some(ws) = self.ws() {
                    ws.remove(id);
                }
                self.shown.retain(|w| *w != id);
                self.scratch.push(id);
            }
            self.settle();
            return Scratch::Hidden;
        }
        let id = match self.scratch.iter().position(|w| self.in_scratchpad(*w, name)) {
            Some(i) => self.scratch.remove(i),
            None => match self.shown.iter().find(|w| self.in_scratchpad(**w, name)) {
                Some(id) => *id,
                None => return Scratch::Empty,
            },
        };
        if let Some((mi, wi)) = self.find(id) {
            self.mons[mi].wss[wi].remove(id);
        }
        if !self.shown.contains(&id) {
            self.shown.push(id);
        }
        let Some(ws) = self.ws() else { return Scratch::Empty };
        ws.floating.push(id);
        ws.float_focus = Some(id);
        self.settle();
        Scratch::Shown(id)
    }

    // ---- floating windows ----

    pub fn float(&self, id: WinId) -> Float {
        self.floats.get(&id).copied().unwrap_or_default()
    }

    /// Put a floating window somewhere, or give it a size; it stays there, and that size,
    /// through being put in a column and floated again.
    pub fn set_float(&mut self, id: WinId, f: Float) {
        self.parked.remove(&id);
        self.floats.insert(id, Float { size: f.size.map(|(w, h)| (w.max(80), h.max(60))), ..f });
    }

    /// Where a floating window of the size it has is drawn in the part of a display panels
    /// leave free: where it was put, else the middle, and never so far off that it can't be
    /// reached. `bar`: its title bar, which goes above it and stays on the display too.
    fn float_rect(&self, id: WinId, area: &Rect, size: (i32, i32), bar: i32) -> Rect {
        let (w, h) = (size.0.clamp(1, area.w.max(1)), size.1.clamp(1, (area.h - bar).max(1)));
        let f = self.float(id);
        let (x, y) = match f.pos {
            Some((x, y)) => {
                let (rw, rh) = f.size.unwrap_or((w, h));
                (area.x + x + if f.hold.0 { rw - w } else { 0 }, area.y + y + if f.hold.1 { rh - h } else { 0 })
            }
            None => {
                let k = self.cascade.get(&id).copied().unwrap_or(0) * CASCADE;
                (area.x + (area.w - w) / 2 + k, area.y + bar + (area.h - bar - h) / 2 + k)
            }
        };
        let x = x.min(area.x + area.w - HOLD).max(area.x + HOLD - w);
        let y = y.min(area.y + area.h - HOLD).max(area.y + bar);
        Rect::new(x, y, w, h)
    }

    /// How tall a window's title bar is, 0 for none: as its rule says, else as the setting
    /// says for a window that floats or not.
    pub fn bar_for(&self, id: WinId, floating: bool) -> i32 {
        self.bar_height(self.bar_rules.get(&id).copied(), floating)
    }

    /// How tall the title bar of a window with this rule is.
    pub fn bar_height(&self, rule: Option<bool>, floating: bool) -> i32 {
        let on = rule.unwrap_or(match self.opts.title_bars {
            TitleBars::Off => false,
            TitleBars::Floating => floating,
            TitleBars::On => true,
        });
        if on { self.opts.title_bar } else { 0 }
    }

    /// What a window's rule says about its title bar.
    pub fn set_bar_rule(&mut self, id: WinId, rule: Option<bool>) {
        match rule {
            Some(on) => self.bar_rules.insert(id, on),
            None => self.bar_rules.remove(&id),
        };
    }

    /// The room a floating window may fill: what panels leave, less the gaps at the edges.
    pub fn room(&self, area: Rect) -> Rect {
        let g = self.opts.gaps_out;
        Rect::new(area.x + g, area.y + g, (area.w - 2 * g).max(1), (area.h - 2 * g).max(1))
    }

    /// Make a floating window fill `outer` (on its display, as its area is), its border and
    /// title bar inside it, remembering where it was to go back to.
    pub fn snap_float(&mut self, id: WinId, outer: Rect) {
        self.parked.remove(&id);
        let Some(area) = self.area_of(id) else { return };
        let (pos, size) = self.snapped(id, outer, area);
        let f = self.float(id);
        let before = f.before.or(Some((f.pos, f.size)));
        self.floats.insert(id, Float { pos: Some(pos), size: Some(size), hold: (false, false), before });
    }

    /// Where a floating window snapped to fill `outer` stands in `area`, and its size.
    fn snapped(&self, id: WinId, outer: Rect, area: Rect) -> ((i32, i32), (i32, i32)) {
        let (b, t) = (self.opts.border, self.bar_for(id, true));
        let r = Rect::new(outer.x + b, outer.y + b + t, (outer.w - 2 * b).max(1), (outer.h - 2 * b - t).max(1));
        ((r.x - area.x, r.y - area.y), (r.w.max(80), r.h.max(60)))
    }

    /// A floating window fills the room on its display, or goes back to how it was.
    pub fn toggle_float_maximized(&mut self, id: WinId) {
        self.parked.remove(&id);
        if self.float(id).before.is_some() {
            self.unsnap(id);
            return;
        }
        if let Some(area) = self.area_of(id) {
            self.snap_float(id, self.room(area));
        }
    }

    /// Back to where a snapped floating window was and the size it had. The size it goes
    /// back to, when it had one; None when it wasn't snapped.
    pub fn unsnap(&mut self, id: WinId) -> Option<Option<(i32, i32)>> {
        let (pos, size) = self.float(id).before?;
        self.floats.insert(id, Float { pos, size, ..Default::default() });
        Some(size)
    }

    /// The display a window is on, by its name.
    pub fn output_of(&self, id: WinId) -> Option<&str> {
        self.find(id).map(|(mi, _)| self.mons[mi].name.as_str())
    }

    /// The part of the display a window's workspace has, panels left out.
    pub fn area_of(&self, id: WinId) -> Option<Rect> {
        self.find(id).map(|(mi, _)| self.mons[mi].area)
    }

    /// The size a floating window is asked to be. None: its own choice.
    pub fn float_size(&self, id: WinId) -> Option<(i32, i32)> {
        self.float(id).size.or_else(|| self.scratchpad_size(id))
    }

    /// The size a window shown from the scratchpad is asked to be.
    fn scratchpad_size(&self, id: WinId) -> Option<(i32, i32)> {
        if !self.shown.contains(&id) {
            return None;
        }
        let m = &self.mons[self.find(id)?.0];
        let by = self.scratch_names.get(&id).and_then(|n| self.scratch_sizes.get(n)).copied().unwrap_or(self.opts.scratchpad_size);
        Some((((m.area.w as f64 * by).round() as i32).max(1), ((m.area.h as f64 * by).round() as i32).max(1)))
    }

    pub fn toggle_floating(&mut self, id: WinId) {
        let Some((mi, wi)) = self.find(id) else { return };
        let width = self.opts.default_width;
        // Back to how its workspace places windows, it goes along with that again; the other
        // way, it stays as it is put.
        let floats = self.mons[mi].ws_floats(&self.mons[mi].wss[wi], &self.opts);
        let ws = &mut self.mons[mi].wss[wi];
        let now = !ws.floating.contains(&id);
        if now == floats {
            self.chosen.remove(&id);
        } else {
            self.chosen.insert(id, now);
        }
        let ws = &mut self.mons[mi].wss[wi];
        if ws.floating.contains(&id) {
            // Into a column, it is a window like any other again.
            self.shown.retain(|w| *w != id);
            self.scratch_names.remove(&id);
            let ws = &mut self.mons[mi].wss[wi];
            ws.floating.retain(|w| *w != id);
            ws.float_focus = None;
            ws.insert_column(Column { wins: vec![id], active: 0, width, maximized: false, tabbed: false });
        } else {
            ws.remove(id);
            ws.floating.push(id);
            ws.float_focus = Some(id);
        }
        self.settle();
    }

    // ---- workspaces ----

    /// Show a workspace of the focused display (from 0).
    pub fn focus_workspace(&mut self, idx: usize) {
        let Some(m) = self.mons.get_mut(self.active_mon) else { return };
        m.active = idx.min(m.wss.len() - 1);
        self.settle();
    }

    pub fn focus_workspace_by(&mut self, by: i32) {
        let Some(m) = self.mons.get(self.active_mon) else { return };
        let to = (m.active as i32 + by).max(0) as usize;
        self.focus_workspace(to);
    }

    /// Send the focused column (or just the focused window) to another workspace of the same
    /// display (from 0); the focus goes with it.
    pub fn move_to_workspace(&mut self, idx: usize, whole_column: bool) {
        self.move_to_workspace_ref(&WorkspaceRef::Index(idx), whole_column);
    }

    pub fn move_to_workspace_by(&mut self, by: i32, whole_column: bool) {
        let Some(m) = self.mons.get(self.active_mon) else { return };
        let to = (m.active as i32 + by).max(0) as usize;
        self.move_to_workspace(to, whole_column);
    }

    // ---- across displays ----

    /// The next display in a direction, by the order they were added.
    fn neighbour(&self, by: i32) -> Option<usize> {
        let n = self.mons.iter().filter(|m| !m.orphan).count();
        if n < 2 {
            return None;
        }
        let to = self.active_mon as i32 + by;
        (to >= 0 && (to as usize) < self.mons.len()).then_some(to as usize)
    }

    pub fn focus_monitor(&mut self, by: i32) -> bool {
        match self.neighbour(by) {
            Some(i) => {
                self.active_mon = i;
                true
            }
            None => false,
        }
    }

    /// Send the focused column to the next display in a direction, or the floating window
    /// with the focus (as `move_window_to_monitor` does).
    pub fn move_column_to_monitor(&mut self, by: i32, float_size: &dyn Fn(WinId) -> (i32, i32)) {
        let Some(to) = self.neighbour(by) else { return };
        let from = self.active_mon;
        let m = &mut self.mons[from];
        let ws = &mut m.wss[m.active];
        if let Some(f) = ws.float_focus {
            let name = self.mons[to].name.clone();
            self.move_window_to_monitor(f, &name, float_size);
            return;
        }
        if ws.cols.is_empty() {
            return;
        }
        let a = ws.active;
        if ws.cols[a].wins.iter().any(|w| ws.fullscreen == Some(*w)) {
            ws.fullscreen = None;
        }
        let col = ws.cols.remove(a);
        ws.active = a.saturating_sub(1);
        let t = &mut self.mons[to];
        let ta = t.active;
        t.wss[ta].insert_column(col);
        self.active_mon = to;
        self.settle();
    }

    // ---- fingers on the touchpad ----

    /// Fingers down: what is in view follows them from here.
    pub fn swipe_begin(&mut self) {
        self.swipe = Some(Swipe { moved: (0.0, 0.0), along: None });
    }

    /// The fingers moved by this much on the screen. Along the strip, the windows scroll
    /// with them; across it, the workspaces do.
    pub fn swipe_update(&mut self, dx: f64, dy: f64) {
        let Some(mut sw) = self.swipe else { return };
        let o = self.opts.clone();
        let Some(m) = self.mons.get_mut(self.active_mon) else { return };
        let vertical = m.wss.get(m.active).is_some_and(|ws| m.ws_vertical(ws, &o));
        sw.moved.0 += dx;
        sw.moved.1 += dy;
        // Which way they are going is clear once they have gone a little way.
        let (mut along_by, mut across_by) = if vertical { (dy, dx) } else { (dx, dy) };
        if sw.along.is_none() {
            let (a, c) = if vertical { (sw.moved.1, sw.moved.0) } else { (sw.moved.0, sw.moved.1) };
            if a.abs().max(c.abs()) < 8.0 {
                self.swipe = Some(sw);
                return;
            }
            sw.along = Some(a.abs() >= c.abs());
            (along_by, across_by) = (a, c);
        }
        if sw.along == Some(true) {
            let area = m.strip_area(vertical);
            let ws = &mut m.wss[m.active];
            if let Some(last) = ws.cols.len().checked_sub(1) {
                let room = (area.w - 2 * o.gaps_out) as f64;
                let end = (ws.col_x(last, &area, &o) + ws.col_width(last, &area, &o)) as f64;
                ws.view = (ws.view - along_by).clamp(0.0, (end - room).max(0.0));
                ws.view_to = ws.view;
                ws.view_speed = 0.0;
            }
        } else {
            // Workspaces lie the other way from the windows of the display.
            let screen = if m.vertical(&o) { m.size.0 } else { m.size.1 }.max(1) as f64;
            m.pos = (m.pos - across_by / screen).clamp(0.0, (m.wss.len() - 1) as f64);
            m.pos_speed = 0.0;
        }
        self.swipe = Some(sw);
    }

    /// Fingers up, at rest: the nearest column, or workspace, is the one that stays.
    #[cfg(test)]
    pub fn swipe_end(&mut self) {
        self.swipe_end_with(0.0, 0.0);
    }

    /// Fingers up, going `vx`, `vy` a second on the screen. What is in view keeps going at
    /// their speed and springs to where that would carry it: the column with the focus if it
    /// is whole in view there, else the one nearest the middle; or the workspace nearest, at
    /// most one on from where the fingers left it.
    pub fn swipe_end_with(&mut self, vx: f64, vy: f64) {
        let Some(sw) = self.swipe.take() else { return };
        let o = self.opts.clone();
        let Some(m) = self.mons.get_mut(self.active_mon) else { return };
        let vertical = m.wss.get(m.active).is_some_and(|ws| m.ws_vertical(ws, &o));
        let (v_along, v_across) = if vertical { (vy, vx) } else { (vx, vy) };
        match sw.along {
            Some(true) => {
                let area = m.strip_area(vertical);
                let ws = &mut m.wss[m.active];
                let room = (area.w - 2 * o.gaps_out) as f64;
                let max = ws.cols.len().checked_sub(1).map_or(0.0, |last| ((ws.col_x(last, &area, &o) + ws.col_width(last, &area, &o)) as f64 - room).max(0.0));
                let speed = -v_along;
                let to = (ws.view + speed * crate::gestures::FLING).clamp(0.0, max);
                if to != ws.view {
                    (ws.view_to, ws.view_speed) = (to, speed);
                }
                let whole = |ws: &Workspace, i: usize| {
                    let (x, w) = (ws.col_x(i, &area, &o) as f64, ws.col_width(i, &area, &o) as f64);
                    x >= ws.view_to - 0.5 && x + w <= ws.view_to + room + 0.5
                };
                if !ws.cols.is_empty() && !whole(ws, ws.active) {
                    let mid = ws.view_to + room / 2.0;
                    let near = (0..ws.cols.len()).min_by(|a, b| {
                        let d = |i: usize| (ws.col_x(i, &area, &o) as f64 + ws.col_width(i, &area, &o) as f64 / 2.0 - mid).abs();
                        d(*a).total_cmp(&d(*b))
                    });
                    ws.active = near.unwrap_or(ws.active);
                    ws.float_focus = None;
                    if ws.fullscreen.is_some() {
                        ws.fullscreen = None;
                    }
                }
            }
            Some(false) => {
                let screen = if m.vertical(&o) { m.size.0 } else { m.size.1 }.max(1) as f64;
                let speed = -v_across / screen;
                let to = (m.pos + speed * crate::gestures::FLING).round().clamp(m.pos.floor(), m.pos.ceil());
                m.active = (to.max(0.0) as usize).min(m.wss.len() - 1);
                m.pos_speed = speed;
            }
            None => {}
        }
        self.settle();
    }

    // ---- keeping it tidy ----

    /// After any change: an empty workspace last and nowhere else (but the one in view), and
    /// each strip scrolled to its focused column.
    fn settle(&mut self) {
        self.follow_layouts();
        let o = self.opts.clone();
        for mi in 0..self.mons.len() {
            let mut i = 0;
            while i + 1 < self.mons[mi].wss.len() {
                let m = &mut self.mons[mi];
                if m.wss[i].is_empty() && m.wss[i].name.is_none() && i != m.active {
                    m.wss.remove(i);
                    if m.active > i {
                        m.active -= 1;
                        m.pos = (m.pos - 1.0).max(0.0);
                    }
                } else {
                    i += 1;
                }
            }
            if self.mons[mi].wss.last().is_none_or(|w| !w.is_empty() || w.name.is_some()) {
                let ws = self.new_ws();
                self.mons[mi].wss.push(ws);
            }
            let m = &mut self.mons[mi];
            m.active = m.active.min(m.wss.len() - 1);
            if !m.orphan {
                for ws in m.wss.iter_mut().filter(|w| (w.is_empty() && w.name.is_none()) || w.home.is_empty()) {
                    ws.home.clone_from(&m.ident);
                }
            }
            for wi in 0..m.wss.len() {
                let area = m.strip_area(m.ws_vertical(&m.wss[wi], &o));
                m.wss[wi].settle_view(&area, &o);
            }
        }
        if self.active_mon >= self.mons.len() {
            self.active_mon = 0;
        }
        self.note_places();
    }

    /// The windows nothing has floated or tiled on purpose go as their workspace places
    /// windows: a workspace that floats floats them where they stand on screen, at the size
    /// they have; one that scrolls puts them in columns, left to right as they stood.
    fn follow_layouts(&mut self) {
        let o = self.opts.clone();
        for mi in 0..self.mons.len() {
            for wi in 0..self.mons[mi].wss.len() {
                let m = &self.mons[mi];
                let ws = &m.wss[wi];
                let free = |id: &WinId| !self.chosen.contains_key(id) && !self.shown.contains(id) && ws.fullscreen != Some(*id);
                let vertical = m.ws_vertical(ws, &o);
                if m.ws_floats(ws, &o) {
                    let ids: Vec<WinId> = ws.cols.iter().flat_map(|c| c.wins.iter().copied()).filter(free).collect();
                    if ids.is_empty() {
                        continue;
                    }
                    let (area, view, focus) = (m.area, ws.view_to.round() as i32, ws.active_window());
                    let at: Vec<(WinId, Rect)> = ids
                        .iter()
                        .filter_map(|id| {
                            let (_, r) = self.places.get(id)?;
                            Some((*id, if vertical { Rect::new(r.x, r.y - view, r.w, r.h) } else { Rect::new(r.x - view, r.y, r.w, r.h) }))
                        })
                        .collect();
                    let ws = &mut self.mons[mi].wss[wi];
                    for id in &ids {
                        ws.remove(*id);
                        ws.floating.push(*id);
                    }
                    if let Some(f) = focus.filter(|f| ids.contains(f)) {
                        ws.floating.retain(|w| *w != f);
                        ws.floating.push(f);
                        ws.float_focus = Some(f);
                    }
                    for (id, r) in at {
                        let (x, y) = ((r.x - area.x).clamp(0, (area.w - r.w).max(0)), (r.y - area.y).clamp(0, (area.h - r.h).max(0)));
                        self.floats.insert(id, Float { pos: Some((x, y)), size: Some((r.w, r.h)), ..Default::default() });
                    }
                } else {
                    let mut ids: Vec<WinId> = ws.floating.iter().copied().filter(free).collect();
                    if ids.is_empty() {
                        continue;
                    }
                    ids.sort_by_key(|id| self.floats.get(id).and_then(|f| f.pos).map_or(0, |p| if vertical { p.1 } else { p.0 }));
                    let ws = &mut self.mons[mi].wss[wi];
                    let focus = ws.float_focus.filter(|f| ids.contains(f));
                    for id in &ids {
                        ws.floating.retain(|w| w != id);
                        ws.cols.push(Column { wins: vec![*id], active: 0, width: o.default_width, maximized: false, tabbed: false });
                    }
                    if let Some(f) = focus {
                        ws.float_focus = None;
                        ws.active = ws.cols.iter().position(|c| c.wins.contains(&f)).unwrap_or(ws.active);
                    }
                }
            }
        }
    }

    /// See where every tiled window stands on its strip now. One that stood elsewhere on the
    /// same strip starts from there and slides over, rather than jumping.
    fn note_places(&mut self) {
        let mut now = HashMap::new();
        let mut tiles = Vec::new();
        for m in &self.mons {
            for ws in &m.wss {
                tiles.clear();
                self.ws_tiles(m, ws, false, &|_| (1, 1), None, &mut tiles);
                now.extend(tiles.iter().filter(|t| !t.floating).map(|t| (t.id, (ws.id, t.rect))));
            }
        }
        self.offsets.retain(|id, _| now.contains_key(id));
        if self.opts.animation_speed > 0.0 {
            for (id, (ws, to)) in &now {
                if let Some((was_ws, from)) = self.places.get(id)
                    && was_ws == ws
                    && from != to
                {
                    let (o, _) = self.offsets.entry(*id).or_insert(([0.0; 4], [0.0; 4]));
                    for (o, d) in o.iter_mut().zip([from.x - to.x, from.y - to.y, from.w - to.w, from.h - to.h]) {
                        *o += d as f64;
                    }
                }
            }
        } else {
            self.offsets.clear();
        }
        self.places = now;
    }

    pub fn set_options(&mut self, opts: Options) {
        if self.opts != opts {
            self.opts = opts;
            self.settle();
        }
    }

    /// Move what is sliding (the strips, the workspaces) by `dt` seconds. True while anything
    /// still has somewhere to go.
    pub fn advance(&mut self, dt: f64) -> bool {
        // With animations off everything is where it is going at once.
        let spring = Spring::new(self.opts.animation_speed, self.opts.spring.then_some(self.opts.spring_strength));
        let mut moving = false;
        self.offsets.retain(|_, (o, v)| {
            let mut on = false;
            for (o, v) in o.iter_mut().zip(v.iter_mut()) {
                on |= crate::spring::towards(&spring, o, v, 0.0, dt, 0.5);
            }
            on
        });
        moving |= !self.offsets.is_empty();
        // Under the fingers, the workspaces are where the fingers put them.
        let held = self.swipe.is_some_and(|s| s.along == Some(false)).then_some(self.active_mon);
        for (mi, m) in self.mons.iter_mut().enumerate() {
            // Workspaces slide by whole screens, so they settle in screen heights (widths, where
            // the windows scroll up and down and the workspaces go sideways).
            let h = if m.vertical(&self.opts) { m.size.0 } else { m.size.1 }.max(1) as f64;
            if held != Some(mi) {
                let (mut p, mut v) = (m.pos * h, m.pos_speed * h);
                moving |= crate::spring::towards(&spring, &mut p, &mut v, m.active as f64 * h, dt, 0.5);
                (m.pos, m.pos_speed) = (p / h, v / h);
            }
            for ws in &mut m.wss {
                moving |= crate::spring::towards(&spring, &mut ws.view, &mut ws.view_speed, ws.view_to, dt, 0.5);
            }
        }
        moving
    }

    /// Jump to where everything is heading.
    #[cfg(test)]
    pub fn finish_animations(&mut self) {
        self.offsets.clear();
        for m in &mut self.mons {
            (m.pos, m.pos_speed) = (m.active as f64, 0.0);
            for ws in &mut m.wss {
                (ws.view, ws.view_speed) = (ws.view_to, 0.0);
            }
        }
    }

    // ---- where things are ----

    /// `view`: how far the strip is scrolled, as drawn now (windows still sliding are where
    /// they have got to). None: where every window stands on the strip itself, at rest.
    fn ws_tiles(&self, m: &Monitor, ws: &Workspace, focused: bool, float_size: &dyn Fn(WinId) -> (i32, i32), view: Option<f64>, out: &mut Vec<Tile>) {
        let o = &self.opts;
        let vertical = m.ws_vertical(ws, o);
        let area = &m.strip_area(vertical);
        let sliding = view.is_some();
        let view = view.unwrap_or(0.0);
        let b = o.border;
        for (ci, col) in ws.cols.iter().enumerate() {
            let w = ws.col_width(ci, area, o);
            let x = area.x + o.gaps_out + ws.col_x(ci, area, o) - view.round() as i32;
            let n = col.wins.len() as i32;
            let room = area.h - 2 * o.gaps_out - o.gaps * (n - 1);
            // Tabs: a strip across the top, and under it every window has the whole column.
            let strip = o.tab_bar + (o.gaps / 2).max(2);
            let (heights, down) = if col.tabbed { (vec![(area.h - 2 * o.gaps_out - strip).max(1); col.wins.len()], strip) } else { self.column_heights(col, room) };
            let mut next = area.y + o.gaps_out + down;
            for (ri, id) in col.wins.iter().enumerate() {
                let (y, h) = (next, heights[ri]);
                if !col.tabbed {
                    next += h + o.gaps;
                }
                let active = focused && ws.float_focus.is_none() && ci == ws.active && ri == col.active;
                let mut rect = Rect::new(x + b, y + b, (w - 2 * b).max(1), (h - 2 * b).max(1));
                // Its piece of the strip, a little room between the pieces.
                let mut tab = col.tabbed.then(|| {
                    let edge = |i: i32| x + (w + TAB_GAP) * i / n;
                    Rect::new(edge(ri as i32), area.y + o.gaps_out, (edge(ri as i32 + 1) - TAB_GAP - edge(ri as i32)).max(1), o.tab_bar)
                });
                if vertical {
                    rect = turned(rect);
                    tab = tab.map(turned);
                }
                let bar = self.bar_for(*id, false);
                rect.y += bar;
                rect.h = (rect.h - bar).max(1);
                // The strip goes along with a column that is sliding to its place.
                if let (Some(t), Some((o, _))) = (&mut tab, self.offsets.get(id).filter(|_| sliding)) {
                    if vertical { t.y += o[1].round() as i32 } else { t.x += o[0].round() as i32 }
                }
                let off = self.offsets.get(id).filter(|_| sliding).map(|(o, _)| o);
                if let Some(o) = off {
                    rect = Rect::new(rect.x + o[0].round() as i32, rect.y + o[1].round() as i32, (rect.w + o[2].round() as i32).max(1), (rect.h + o[3].round() as i32).max(1));
                }
                if ws.fullscreen != Some(*id) {
                    out.push(Tile { id: *id, rect, border: b > 0, active, floating: false, fullscreen: false, above: false, moving: off.is_some(), resizing: off.is_some_and(|o| o[2] != 0.0 || o[3] != 0.0), zoom: 1.0, tab, bar, hidden: col.tabbed && ri != col.active });
                }
            }
        }
        let float = |id: WinId, above: bool| {
            let bar = self.bar_for(id, true);
            let rect = self.float_rect(id, &m.area, float_size(id), bar);
            Tile { id, rect, border: b > 0, active: focused && ws.float_focus == Some(id), floating: true, fullscreen: false, above, moving: false, resizing: false, zoom: 1.0, tab: None, bar, hidden: false }
        };
        for id in &ws.floating {
            if ws.fullscreen != Some(*id) && !ws.is_over(*id) {
                out.push(float(*id, false));
            }
        }
        if let Some(id) = ws.fullscreen {
            // On the strip, the whole screen is where the strip is scrolled to: so a window
            // going to full screen, or back, slides from where it was seen.
            let by = if sliding { 0 } else { ws.view_to.round() as i32 };
            let mut rect = if vertical { Rect::new(0, by, m.size.0, m.size.1) } else { Rect::new(by, 0, m.size.0, m.size.1) };
            let off = self.offsets.get(&id).filter(|_| sliding).map(|(o, _)| o);
            if let Some(o) = off {
                rect = Rect::new(rect.x + o[0].round() as i32, rect.y + o[1].round() as i32, (rect.w + o[2].round() as i32).max(1), (rect.h + o[3].round() as i32).max(1));
            }
            out.push(Tile { id, rect, border: false, active: focused && !ws.float_focus.is_some_and(|d| ws.is_over(d)), floating: false, fullscreen: true, above: false, moving: off.is_some(), resizing: off.is_some(), zoom: 1.0, tab: None, bar: 0, hidden: false });
            for d in ws.floating.iter().filter(|d| ws.is_over(**d)) {
                out.push(float(*d, true));
            }
        }
    }

    /// The windows to draw on a display now, bottom first, with the strip's scroll and the
    /// slide between workspaces applied. Windows wholly off screen are left out.
    pub fn tiles(&self, mon: usize, float_size: &dyn Fn(WinId) -> (i32, i32)) -> Vec<Tile> {
        let Some(m) = self.mons.get(mon) else { return Vec::new() };
        let mut out = Vec::new();
        let screen = Rect::new(0, 0, m.size.0, m.size.1);
        for (wi, ws) in m.wss.iter().enumerate() {
            let off = wi as f64 - m.pos;
            if off.abs() >= 1.0 {
                continue;
            }
            // Workspaces go the other way from the windows: one under the other where the
            // windows scroll sideways, side by side where they scroll up and down.
            let vertical = m.vertical(&self.opts);
            let (dx, dy) = if vertical { ((off * m.size.0 as f64).round() as i32, 0) } else { (0, (off * m.size.1 as f64).round() as i32) };
            let start = out.len();
            self.ws_tiles(m, ws, mon == self.active_mon && wi == m.active, float_size, Some(ws.view), &mut out);
            for t in &mut out[start..] {
                t.rect.x += dx;
                t.rect.y += dy;
                if let Some(tab) = &mut t.tab {
                    tab.x += dx;
                    tab.y += dy;
                }
            }
        }
        out.retain(|t| t.rect.intersects(&screen));
        out
    }

    /// The windows of every workspace of a display, each where it is on its own workspace
    /// (the strip's scroll applied, the slide between workspaces not), with the workspace's
    /// place in the stack.
    pub fn all_tiles(&self, mon: usize, float_size: &dyn Fn(WinId) -> (i32, i32)) -> Vec<(usize, Tile)> {
        let Some(m) = self.mons.get(mon) else { return Vec::new() };
        let mut out = Vec::new();
        let mut tiles = Vec::new();
        for (wi, ws) in m.wss.iter().enumerate() {
            tiles.clear();
            self.ws_tiles(m, ws, mon == self.active_mon && wi == m.active, float_size, Some(ws.view), &mut tiles);
            out.extend(tiles.iter().map(|t| (wi, *t)));
        }
        out
    }

    /// The size every window of a display should be, whether in view or not.
    pub fn sizes(&self, mon: usize, float_size: &dyn Fn(WinId) -> (i32, i32)) -> Vec<Tile> {
        let Some(m) = self.mons.get(mon) else { return Vec::new() };
        let mut out = Vec::new();
        for (wi, ws) in m.wss.iter().enumerate() {
            let start = out.len();
            self.ws_tiles(m, ws, mon == self.active_mon && wi == m.active, float_size, None, &mut out);
            // Not that it matters to a size, but as it was: where the strip is heading.
            for t in &mut out[start..] {
                if !t.floating && !t.fullscreen {
                    let by = ws.view_to.round() as i32;
                    if m.ws_vertical(ws, &self.opts) { t.rect.y -= by } else { t.rect.x -= by }
                }
            }
        }
        out
    }

    /// The size a window about to open would get, so its first frame is already the right one.
    /// `bar`: how tall its title bar is.
    pub fn new_window_size(&self, on: Option<&str>, bar: i32) -> Option<(i32, i32)> {
        let m = on.and_then(|n| self.monitor(n)).and_then(|i| self.mons.get(i)).or(self.mons.get(self.active_mon))?;
        let o = &self.opts;
        let vertical = m.wss.get(m.active).is_some_and(|ws| m.ws_vertical(ws, o));
        let area = m.strip_area(vertical);
        let full = area.w - 2 * o.gaps_out;
        let w = (((full + o.gaps) as f64) * o.default_width).round() as i32 - o.gaps;
        let (w, h) = ((w - 2 * o.border).max(1), (area.h - 2 * o.gaps_out - 2 * o.border).max(1));
        let (w, h) = if vertical { (h, w) } else { (w, h) };
        Some((w, (h - bar).max(1)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout() -> Layout {
        let mut l = Layout::new(Options { gaps: 10, gaps_out: 10, border: 2, ..Options::default() });
        l.add_monitor("A", (1000, 600));
        l
    }

    fn fs(_: WinId) -> (i32, i32) {
        (300, 200)
    }

    #[test]
    fn windows_scroll_up_and_down() {
        let mut l = layout();
        l.set_options(Options { scroll: Scroll::Vertical, ..l.opts.clone() });
        for id in 1..=3 {
            l.add_window(id, false, None);
        }
        l.finish_animations();
        let rect = |l: &Layout, id| l.tiles(0, &fs).iter().find(|t| t.id == id).map(|t| t.rect);
        // Rows as wide as the screen, half its height each: 600 high, so 285 and a gap.
        // The third is in view, so the first has scrolled off the top.
        assert_eq!(rect(&l, 1), None);
        assert_eq!(rect(&l, 2), Some(Rect::new(12, 12, 976, 281)));
        assert_eq!(rect(&l, 3), Some(Rect::new(12, 307, 976, 281)));
        // Up is the row before, and the strip scrolls back down to show it.
        l.focus(Dir::Up);
        l.focus(Dir::Up);
        l.finish_animations();
        assert_eq!(l.active_window(), Some(1));
        assert_eq!(rect(&l, 1), Some(Rect::new(12, 12, 976, 281)));
        assert_eq!(rect(&l, 3), None);
        // Two windows in a row sit side by side, and left and right go between them.
        l.focus(Dir::Down);
        l.consume_or_expel(Dir::Left);
        l.finish_animations();
        assert_eq!(rect(&l, 1), Some(Rect::new(12, 12, 481, 281)));
        assert_eq!(rect(&l, 2), Some(Rect::new(507, 12, 481, 281)));
        l.focus(Dir::Left);
        assert_eq!(l.active_window(), Some(1));
        // A new window is asked to be the size of a row.
        assert_eq!(l.new_window_size(None, 0), Some((976, 281)));
        // Sideways again, the same windows are columns.
        l.set_options(Options { scroll: Scroll::Horizontal, ..l.opts.clone() });
        l.finish_animations();
        assert_eq!(rect(&l, 1), Some(Rect::new(12, 12, 481, 281)));
        assert_eq!(rect(&l, 2), Some(Rect::new(12, 307, 481, 281)));
    }

    #[test]
    fn past_the_end_of_a_column_is_the_next_workspace() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.add_window(2, false, None);
        l.consume_or_expel(Dir::Left);
        // Two windows in one column, the lower one focused: up is the window above, and up
        // again has nowhere to go; down from the lower one is the workspace below.
        l.focus_or_workspace(Dir::Up);
        assert_eq!(l.active_window(), Some(1));
        l.focus_or_workspace(Dir::Up);
        assert_eq!((l.mons[0].active, l.active_window()), (0, Some(1)));
        l.focus_or_workspace(Dir::Down);
        l.focus_or_workspace(Dir::Down);
        assert_eq!((l.mons[0].active, l.active_window()), (1, None));
        l.focus_or_workspace(Dir::Up);
        assert_eq!(l.mons[0].active, 0);
        // Every workspace's windows, for the overview: both of these on the first.
        assert_eq!(l.all_tiles(0, &fs).iter().map(|(ws, t)| (*ws, t.id)).collect::<Vec<_>>(), vec![(0, 1), (0, 2)]);
    }

    #[test]
    fn a_tabbed_column_shows_one_window() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.add_window(2, false, None);
        l.consume_or_expel(Dir::Left);
        l.toggle_tabbed();
        l.finish_animations();
        let t = l.tiles(0, &fs);
        // Both have the whole column under the strip: 600 high, 10 at each edge, a strip of
        // 8 and 5 under it. The second, focused, is the one showing.
        assert_eq!(t.iter().map(|t| (t.id, t.rect, t.hidden)).collect::<Vec<_>>(), vec![(1, Rect::new(12, 25, 481, 563), true), (2, Rect::new(12, 25, 481, 563), false)]);
        // The strip: the column's 485 in two pieces with 4 between.
        assert_eq!(t.iter().map(|t| t.tab.unwrap()).collect::<Vec<_>>(), vec![Rect::new(10, 10, 240, 8), Rect::new(254, 10, 241, 8)]);
        // Up is the tab before.
        l.focus(Dir::Up);
        assert_eq!(l.active_window(), Some(1));
        assert!(l.tiles(0, &fs).iter().all(|t| t.hidden == (t.id == 2)));
        // And all showing again.
        l.toggle_tabbed();
        l.finish_animations();
        assert!(l.tiles(0, &fs).iter().all(|t| !t.hidden && t.tab.is_none() && t.rect.h == 281));
    }

    #[test]
    fn a_workspace_scrolls_its_own_way() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.focus_workspace(1);
        l.add_window(2, false, None);
        // The second workspace up and down, the first left as it was.
        l.set_workspace_scroll(None);
        l.finish_animations();
        let size = |l: &Layout, id| l.sizes(0, &fs).iter().find(|t| t.id == id).map(|t| (t.rect.w, t.rect.h)).unwrap();
        assert_eq!((size(&l, 1), size(&l, 2)), ((481, 576), (976, 281)));
        // Down is along the strip here, and across it on the first.
        assert_eq!(l.along(true), Dir::Down);
        l.focus_workspace(0);
        assert_eq!(l.along(true), Dir::Right);
        // The display turned the other way takes only the workspace that wasn't told.
        l.set_options(Options { scroll: Scroll::Vertical, ..l.opts.clone() });
        assert_eq!((size(&l, 1), size(&l, 2)), ((976, 281), (976, 281)));
        l.focus_workspace(1);
        l.set_workspace_scroll(Some(Some(Scroll::Horizontal)));
        assert_eq!(size(&l, 2), (481, 576));
        l.set_workspace_scroll(Some(None));
        assert_eq!(size(&l, 2), (976, 281));
    }

    #[test]
    fn full_screen_grows_from_the_window_and_ends_when_the_focus_goes() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.add_window(2, false, None);
        l.finish_animations();
        let tile = |l: &Layout, id| l.tiles(0, &fs).into_iter().find(|t| t.id == id).unwrap();
        let was = tile(&l, 2).rect;
        l.set_fullscreen(2, Some(true));
        // It starts where it stood, on its way to the whole screen.
        let t = tile(&l, 2);
        assert!(t.fullscreen && t.moving && t.rect == was);
        l.finish_animations();
        assert_eq!(tile(&l, 2).rect, Rect::new(0, 0, 1000, 600));
        assert_eq!(l.sizes(0, &fs).iter().find(|t| t.id == 2).map(|t| (t.rect.w, t.rect.h)), Some((1000, 600)));
        // The focus going to the window beside it ends it.
        l.focus(Dir::Left);
        assert_eq!((l.active_window(), tile(&l, 2).fullscreen), (Some(1), false));
        // And so does a window opening on the workspace.
        l.set_fullscreen(1, Some(true));
        l.add_window(3, false, None);
        assert_eq!((l.active_window(), tile(&l, 1).fullscreen), (Some(3), false));
        // Asked for on another display, it goes there.
        l.add_monitor("B", (800, 600));
        l.move_window_to_monitor(3, "B", &fs);
        l.set_fullscreen(3, Some(true));
        l.finish_animations();
        assert_eq!(l.tiles(1, &fs).iter().map(|t| (t.id, t.rect)).collect::<Vec<_>>(), vec![(3, Rect::new(0, 0, 800, 600))]);
    }

    #[test]
    fn a_floating_window_goes_to_another_display() {
        let mut l = layout();
        l.add_monitor("B", (800, 400));
        l.add_window(1, false, None);
        l.add_window(2, true, None);
        let at = |l: &Layout| l.mons.iter().enumerate().find_map(|(mi, m)| m.wss[m.active].floating.contains(&2).then(|| (mi, l.tiles(mi, &fs).iter().find(|t| t.id == 2).unwrap().rect)));
        // Put near the right edge of A: 1000 wide, so 700 of room around a window 300 wide.
        l.set_float(2, Float { pos: Some((560, 100)), ..Default::default() });
        // The key takes it, not the column under it, and the focus goes with it.
        l.move_column_to_monitor(1, &fs);
        assert_eq!((l.active_mon, l.active_window(), l.is_floating(2)), (1, Some(2), true));
        assert_eq!(l.mons[0].wss[0].cols.len(), 1);
        // As far across the room there (500) and down it (200) as it was: 0.8 and 0.25.
        assert_eq!(at(&l), Some((1, Rect::new(400, 50, 300, 200))));
        l.move_column_to_monitor(-1, &fs);
        assert_eq!(at(&l), Some((0, Rect::new(560, 100, 300, 200))));
        // In the middle, it is in the middle there too.
        l.set_float(2, Float::default());
        l.move_column_to_monitor(1, &fs);
        assert_eq!(at(&l), Some((1, Rect::new(250, 100, 300, 200))));
        // The size it was given stays, and it is put where all of it fits on the smaller display.
        l.move_column_to_monitor(-1, &fs);
        l.set_float(2, Float { pos: Some((900, 500)), size: Some((600, 500)), ..Default::default() });
        l.move_column_to_monitor(1, &fs);
        assert_eq!((l.float(2).pos, l.float_size(2)), (Some((200, 0)), Some((600, 500))));
        // Opened by a rule on a display, it floats there.
        l.open_window(3, Open { floating: Some(true), output: Some("A"), ..Default::default() });
        assert_eq!((l.output_of(3), l.is_floating(3), l.active_window()), (Some("A"), true, Some(3)));
    }

    #[test]
    fn a_window_is_put_down_by_another() {
        let mut l = layout();
        for id in 1..=3 {
            l.add_window(id, false, None);
        }
        let cols = |l: &Layout| l.active_workspace().unwrap().cols.iter().map(|c| c.wins.clone()).collect::<Vec<_>>();
        l.drop_window(3, Spot::Before(1));
        assert_eq!((cols(&l), l.active_window()), (vec![vec![3], vec![1], vec![2]], Some(3)));
        l.drop_window(3, Spot::Below(2));
        assert_eq!((cols(&l), l.active_window()), (vec![vec![1], vec![2, 3]], Some(3)));
        l.drop_window(2, Spot::Above(1));
        assert_eq!(cols(&l), vec![vec![2, 1], vec![3]]);
        l.drop_window(2, Spot::After(3));
        assert_eq!(cols(&l), vec![vec![1], vec![3], vec![2]]);
        // On itself, nothing; onto another display, its last column.
        l.drop_window(2, Spot::Above(2));
        assert_eq!(cols(&l), vec![vec![1], vec![3], vec![2]]);
        l.add_monitor("B", (800, 600));
        l.drop_window(1, Spot::Last(1));
        assert_eq!((l.active_mon, cols(&l)), (1, vec![vec![1]]));
    }

    #[test]
    fn a_tall_display_scrolls_up_and_down_when_left_to_choose() {
        let mut l = Layout::new(Options { scroll: Scroll::Auto, ..Options::default() });
        l.add_monitor("wide", (1000, 600));
        l.add_monitor("tall", (600, 1000));
        assert!(!l.mons[0].vertical(&l.opts));
        assert!(l.mons[1].vertical(&l.opts));
        // A display's own line says otherwise.
        l.set_scroll("tall", Some(Scroll::Horizontal));
        assert!(!l.mons[1].vertical(&l.opts));
    }

    #[test]
    fn a_shorter_window_sits_in_the_middle() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.finish_animations();
        let rect = |l: &Layout, id| l.sizes(0, &fs).iter().find(|t| t.id == id).map(|t| (t.rect.y, t.rect.h)).unwrap();
        // 600 high, 10 at each edge, a border of 2: 580 for the column.
        assert_eq!(rect(&l, 1), (12, 576));
        l.set_height(Some(0.5), false);
        assert_eq!(rect(&l, 1), (10 + 145 + 2, 290 - 4));
        l.set_height(Some(0.1), true);
        assert_eq!(rect(&l, 1), (10 + 116 + 2, 348 - 4));
        // At the top instead, when the settings say so.
        l.set_options(Options { center_short_columns: false, ..l.opts.clone() });
        assert_eq!(rect(&l, 1), (12, 348 - 4));
        l.set_options(Options { center_short_columns: true, ..l.opts.clone() });

        // A second window in the column takes what is left: nothing to centre.
        l.add_window(2, false, None);
        l.consume_or_expel(Dir::Left);
        let (a, b) = (rect(&l, 1), rect(&l, 2));
        assert_eq!((a.0, b.0 + b.1), (12, 588));
        assert_eq!(a.1 + 4, (570.0_f64 * 0.6).round() as i32);
        // Both with heights of their own: together in the middle.
        l.set_height(Some(0.2), false);
        let (a, b) = (rect(&l, 1), rect(&l, 2));
        assert_eq!(a.0 - 12, 588 - (b.0 + b.1));
        // And back to filling the column.
        l.set_height(None, false);
        l.focus(Dir::Up);
        l.set_height(None, false);
        let (a, b) = (rect(&l, 1), rect(&l, 2));
        assert_eq!((a.0, b.0 + b.1, a.1), (12, 588, 281));
    }

    #[test]
    fn the_scratchpad_puts_windows_away_and_brings_them_back() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.add_window(2, false, None);
        l.move_to_scratchpad(None);
        assert_eq!((l.find(2), l.active_window(), l.scratch.clone()), (None, Some(1), vec![2]));
        // Shown: floating, focused, at the scratchpad's size.
        assert_eq!(l.toggle_scratchpad(None), Scratch::Shown(2));
        assert_eq!((l.is_floating(2), l.active_window(), l.float_size(2)), (true, Some(2), Some((700, 420))));
        assert_eq!(l.float_size(1), None);
        // And away again, with the focus back where it was.
        assert_eq!(l.toggle_scratchpad(None), Scratch::Hidden);
        assert_eq!((l.find(2), l.active_window()), (None, Some(1)));
        // On show on one workspace, asked for on another: it comes over.
        l.toggle_scratchpad(None);
        l.focus_workspace_by(1);
        assert_eq!(l.toggle_scratchpad(None), Scratch::Shown(2));
        assert_eq!(l.find(2), Some((0, 1)));
        // Two put away take turns.
        l.toggle_scratchpad(None);
        l.focus_workspace_by(-1);
        l.move_to_scratchpad(None);
        assert_eq!(l.scratch, vec![2, 1]);
        assert_eq!(l.toggle_scratchpad(None), Scratch::Shown(2));
        l.toggle_scratchpad(None);
        assert_eq!(l.toggle_scratchpad(None), Scratch::Shown(1));
        // Put into a column, it is an ordinary window again; closed, it is forgotten.
        l.toggle_floating(1);
        assert_eq!((l.toggle_scratchpad(None), l.is_floating(1)), (Scratch::Shown(2), false));
        l.remove_window(2);
        assert_eq!(l.toggle_scratchpad(None), Scratch::Empty);
        assert!(l.scratch.is_empty());
    }

    #[test]
    fn a_taskbar_minimizes_into_the_scratchpad_and_brings_one_window_back() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.add_window(2, false, None);
        l.add_window(3, false, None);
        l.minimize(2);
        l.minimize(3);
        assert_eq!((l.find(2), l.find(3), l.active_window(), l.scratch.clone()), (None, None, Some(1), vec![2, 3]));
        // Not the next in line: the one asked for.
        l.focus_workspace_by(1);
        l.bring_back(3);
        assert_eq!((l.find(3), l.is_floating(3), l.active_window(), l.scratch.clone()), (Some((0, 1)), true, Some(3), vec![2]));
        // Minimized again from on show, it goes back to the same scratchpad.
        l.minimize(3);
        assert_eq!(l.scratch, vec![2, 3]);
        l.bring_back(7);
        assert_eq!(l.scratch, vec![2, 3]);
    }

    #[test]
    fn maximized_is_a_wide_column_or_a_floating_window_filling_the_room() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.add_window(2, true, None);
        assert!(!l.is_maximized(1) && !l.is_maximized(2));
        l.focus_window(1);
        l.toggle_maximized();
        assert!(l.is_maximized(1));
        l.toggle_float_maximized(2);
        assert!(l.is_maximized(2));
        // Snapped to half the screen is not maximized.
        l.toggle_float_maximized(2);
        let room = l.room(l.area_of(2).unwrap());
        l.snap_float(2, Rect::new(room.x, room.y, room.w / 2, room.h));
        assert!(!l.is_maximized(2));
    }

    #[test]
    fn a_floating_window_stays_where_it_is_put() {
        let mut l = layout();
        l.add_window(1, true, None);
        let rect = |l: &Layout| l.tiles(0, &fs)[0].rect;
        assert_eq!(rect(&l), Rect::new(350, 200, 300, 200));
        l.set_float(1, Float { pos: Some((20, 30)), size: Some((400, 10)), ..Default::default() });
        // Where it was put (its picture is still the size the window itself has), and the
        // size it is asked to be, which is never tiny.
        assert_eq!((rect(&l), l.float_size(1)), (Rect::new(20, 30, 300, 200), Some((400, 60))));
        // Through a column and back.
        l.toggle_floating(1);
        l.toggle_floating(1);
        assert_eq!(rect(&l), Rect::new(20, 30, 300, 200));
        // Dragged off the display, enough stays on to take hold of.
        l.set_float(1, Float { pos: Some((5000, -500)), size: None, ..Default::default() });
        assert_eq!(rect(&l), Rect::new(952, 0, 300, 200));
        l.set_float(1, Float { pos: Some((-5000, 5000)), size: None, ..Default::default() });
        assert_eq!(rect(&l), Rect::new(-252, 552, 300, 200));
        // Resized by its left and top edges, its far corner stays where it is while the
        // window itself is still the old size.
        l.set_float(1, Float { pos: Some((100, 100)), size: Some((400, 300)), hold: (true, true), before: None });
        assert_eq!(rect(&l), Rect::new(200, 200, 300, 200));
    }

    #[test]
    fn windows_slide_to_their_places() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.add_window(2, false, None);
        l.finish_animations();
        let x = |l: &Layout, id| l.tiles(0, &fs).iter().find(|t| t.id == id).map(|t| (t.rect.x, t.moving)).unwrap();
        let (from, to) = (x(&l, 2).0, x(&l, 1).0);
        l.move_column(Dir::Left);
        // It starts where it stood, is somewhere between a moment later, and arrives.
        assert_eq!(x(&l, 2), (from, true));
        assert!(l.advance(0.05));
        let (mid, moving) = x(&l, 2);
        assert!(moving && to < mid && mid < from, "{to} < {mid} < {from}");
        // The size windows are told is the one they are heading for, from the start.
        assert_eq!(l.sizes(0, &fs).iter().find(|t| t.id == 2).unwrap().rect.x, to);
        for _ in 0..100 {
            l.advance(0.05);
        }
        assert_eq!(x(&l, 2), (to, false));

        // With animations off nothing slides.
        l.set_options(Options { animation_speed: 0.0, ..l.opts.clone() });
        l.move_column(Dir::Right);
        assert_eq!(x(&l, 2), (from, false));
    }

    #[test]
    fn two_halves_fill_the_screen() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.add_window(2, false, None);
        l.finish_animations();
        let t = l.tiles(0, &fs);
        assert_eq!(t.len(), 2);
        // Tile = window + border: 10 | 485 | 10 | 485 | 10.
        assert_eq!(t[0].rect, Rect::new(12, 12, 481, 576));
        assert_eq!(t[1].rect, Rect::new(507, 12, 481, 576));
        assert!(t[1].active && !t[0].active);
        assert_eq!(l.new_window_size(None, 0), Some((481, 576)));
    }

    #[test]
    fn the_strip_scrolls_to_the_focused_column() {
        let mut l = layout();
        for id in 1..=3 {
            l.add_window(id, false, None);
        }
        l.finish_animations();
        // The third column is in view; the first has scrolled off.
        let ids: Vec<WinId> = l.tiles(0, &fs).iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![2, 3]);
        l.focus(Dir::Left);
        l.focus(Dir::Left);
        assert_eq!(l.active_window(), Some(1));
        // Sliding there: part way first, then arrived.
        assert!(l.advance(0.016));
        l.finish_animations();
        let ids: Vec<WinId> = l.tiles(0, &fs).iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![1, 2]);
        assert!(!l.advance(0.016));
    }

    #[test]
    fn a_centered_column_stays_centered_when_it_is_clicked() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.center_column();
        l.finish_animations();
        let at = |l: &Layout| l.tiles(0, &fs).iter().find(|t| t.id == 1).map(|t| t.rect.x);
        let centred = at(&l);
        let middle = l.tiles(0, &fs).iter().find(|t| t.id == 1).map(|t| t.rect.x + t.rect.w / 2);
        assert!(middle.is_some_and(|m| (m - 500).abs() <= 1), "{middle:?}");
        l.focus_window(1);
        l.finish_animations();
        assert_eq!(at(&l), centred);
        // A second column fits beside it: the strip goes back to filling the screen.
        l.add_window(2, false, None);
        l.finish_animations();
        assert_eq!(at(&l), Some(12));
    }

    #[test]
    fn a_centered_column_on_a_long_strip_stays_centered_when_it_is_clicked() {
        let mut l = layout();
        for id in 1..=3 {
            l.add_window(id, false, None);
        }
        l.focus(Dir::Left);
        l.center_column();
        l.finish_animations();
        let view = l.mons[0].wss[0].view;
        l.focus_window(2);
        l.finish_animations();
        assert_eq!(l.mons[0].wss[0].view, view);
        // The first column is only partly in view: clicking it scrolls it whole into view.
        l.focus_window(1);
        l.finish_animations();
        assert_eq!(l.mons[0].wss[0].view, 0.0);
    }

    #[test]
    fn closing_moves_the_focus_left() {
        let mut l = layout();
        for id in 1..=3 {
            l.add_window(id, false, None);
        }
        l.remove_window(3);
        assert_eq!(l.active_window(), Some(2));
        l.focus(Dir::Left);
        l.remove_window(1);
        assert_eq!(l.active_window(), Some(2));
        l.remove_window(2);
        assert_eq!(l.active_window(), None);
    }

    #[test]
    fn consume_and_expel() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.add_window(2, false, None);
        l.consume_or_expel(Dir::Left);
        assert_eq!(l.position(2), Some((1, 2)));
        assert_eq!(l.active_window(), Some(2));
        l.finish_animations();
        let t = l.tiles(0, &fs);
        assert_eq!(t[0].rect.h + t[1].rect.h + 4 * 2 + 10, 600 - 20);
        l.focus(Dir::Up);
        assert_eq!(l.active_window(), Some(1));
        l.consume_or_expel(Dir::Right);
        assert_eq!(l.position(1), Some((2, 1)));
        assert_eq!(l.position(2), Some((1, 1)));
    }

    fn names(l: &Layout, mon: usize) -> Vec<Option<&str>> {
        l.mons[mon].wss.iter().map(|w| w.name.as_deref()).collect()
    }

    #[test]
    fn named_workspaces_stay_and_are_found_by_name() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.set_named_workspaces(&[("chat".into(), None, Some(Scroll::Vertical), None), ("mail".into(), Some("B".into()), None, None)]);
        // First in the stack, in the settings' order; what was in view still is.
        assert_eq!(names(&l, 0), vec![Some("chat"), Some("mail"), None, None]);
        assert_eq!((l.mons[0].active, l.active_window()), (2, Some(1)));
        // Empty, and it stays; and it scrolls as its line says.
        l.focus_workspace_ref(&WorkspaceRef::Name("chat".into()));
        assert_eq!((l.mons[0].active, l.vertical()), (0, true));
        l.focus_workspace(2);
        l.move_to_workspace_ref(&WorkspaceRef::Name("mail".into()), true);
        assert_eq!((l.mons[0].active, l.active_window()), (1, Some(1)));
        assert_eq!(names(&l, 0), vec![Some("chat"), Some("mail"), None]);
        // Its display arrives: it goes there with what is on it, and can be gone to by name.
        l.add_monitor("B", (800, 600));
        l.set_named_workspaces(&[("chat".into(), None, None, None), ("mail".into(), Some("B".into()), None, None)]);
        assert_eq!((names(&l, 0), names(&l, 1)), (vec![Some("chat"), None], vec![Some("mail"), None]));
        l.active_mon = 0;
        l.focus_workspace_ref(&WorkspaceRef::Name("mail".into()));
        assert_eq!((l.active_mon, l.active_window()), (1, Some(1)));
        // Its line goes: it is a workspace like any other, and goes when it is empty.
        l.set_named_workspaces(&[("mail".into(), Some("B".into()), None, None)]);
        assert_eq!(names(&l, 0), vec![None]);
    }

    #[test]
    fn a_column_is_sized_by_its_window_whichever_has_the_focus() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.add_window(2, false, None);
        let (was, whole, down) = l.column_width_of(1).unwrap();
        assert!(!down && whole > 0.0);
        // 100 pixels wider, as the pointer would ask.
        l.set_column_width_of(1, was + 100.0 / whole, false);
        let (now, ..) = l.column_width_of(1).unwrap();
        assert!(((now - was) * whole - 100.0).abs() < 1e-6);
        assert_eq!(l.column_width_of(2).unwrap().0, was);
        assert_eq!(l.active_window(), Some(2));
        // Never narrower than a tenth, nor wider than the screen.
        l.set_column_width_of(1, -3.0, false);
        assert_eq!(l.column_width_of(1).unwrap().0, 0.1);
        assert!(l.column_width_of(99).is_none());
    }

    #[test]
    fn a_column_sized_from_its_near_edge_keeps_what_is_after_it_in_place() {
        let mut l = layout();
        for id in 1..=4 {
            l.add_window(id, false, None);
        }
        l.finish_animations();
        let at = |l: &Layout, id| l.tiles(0, &|_| (1, 1)).into_iter().find(|t| t.id == id).unwrap().rect;
        let (two, three) = (at(&l, 3), at(&l, 4));
        let (was, whole, _) = l.column_width_of(3).unwrap();
        l.set_column_width_of(3, was + 100.0 / whole, true);
        l.finish_animations();
        // Its left edge went left; its right edge and the column after it are where they were.
        assert_eq!((at(&l, 3).x, at(&l, 3).w), (two.x - 100, two.w + 100));
        assert_eq!(at(&l, 4), three);
        // With nothing scrolled off before it there is nowhere for the edge to go: the far one moves.
        let mut l = layout();
        l.add_window(1, false, None);
        l.add_window(2, false, None);
        l.finish_animations();
        let one = at(&l, 1);
        l.set_column_width_of(1, was - 100.0 / whole, true);
        l.finish_animations();
        assert_eq!((at(&l, 1).x, at(&l, 1).w), (one.x, one.w - 100));
    }

    #[test]
    fn a_window_opens_where_and_how_it_is_told() {
        let mut l = layout();
        l.set_named_workspaces(&[("chat".into(), None, None, None)]);
        l.focus_workspace(1);
        l.add_window(1, false, None);
        // On another workspace without the focus: nothing in view changes.
        let chat = WorkspaceRef::Name("chat".into());
        l.open_window(2, Open { workspace: Some(&chat), focus: false, width: Some(0.25), ..Default::default() });
        assert_eq!((l.mons[0].active, l.active_window(), l.find(2)), (1, Some(1), Some((0, 0))));
        assert_eq!(l.mons[0].wss[0].cols[0].width, 0.25);
        // Beside the focused window without taking the focus from it.
        l.open_window(3, Open { focus: false, ..Default::default() });
        assert_eq!((l.active_window(), l.position(3)), (Some(1), Some((2, 1))));
        // And with the focus, the workspace it names comes into view.
        l.open_window(4, Open { workspace: Some(&chat), floating: Some(true), ..Default::default() });
        assert_eq!((l.mons[0].active, l.active_window(), l.is_floating(4)), (0, Some(4), true));
    }

    #[test]
    fn a_window_opening_without_the_focus_leaves_the_whole_display_alone() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.set_fullscreen(1, Some(true));
        assert_eq!(l.fullscreen_where(None, None), Some(1));
        l.open_window(2, Open { focus: false, ..Default::default() });
        assert_eq!((l.fullscreen_where(None, None), l.active_window()), (Some(1), Some(1)));
        l.open_window(3, Open { focus: true, ..Default::default() });
        assert_eq!((l.fullscreen_where(None, None), l.active_window()), (None, Some(3)));
    }

    #[test]
    fn each_scratchpad_has_its_own_windows() {
        let mut l = layout();
        l.set_scratchpad_sizes([("term".to_string(), 0.5)].into_iter().collect());
        l.add_window(1, false, None);
        l.add_window(2, false, None);
        l.move_to_scratchpad(Some("term"));
        // A window that opens put away.
        l.put_away(3, Some("notes"));
        assert_eq!(l.toggle_scratchpad(None), Scratch::Empty);
        assert_eq!(l.toggle_scratchpad(Some("notes")), Scratch::Shown(3));
        assert_eq!(l.toggle_scratchpad(Some("term")), Scratch::Shown(2));
        assert_eq!((l.float_size(2), l.float_size(3)), (Some((500, 300)), Some((700, 420))));
        // One key puts its own away and leaves the other's on show.
        assert_eq!(l.toggle_scratchpad(Some("notes")), Scratch::Hidden);
        assert_eq!((l.scratchpad_in_view(Some("term")), l.scratchpad_in_view(Some("notes"))), (vec![2], vec![]));
        assert_eq!(l.toggle_scratchpad(Some("missing")), Scratch::Empty);
    }

    #[test]
    fn fingers_scroll_the_strip_and_the_workspaces() {
        let mut l = layout();
        for id in 1..=4 {
            l.add_window(id, false, None);
        }
        l.focus_column_edge(false);
        l.finish_animations();
        assert_eq!((l.active_window(), l.mons[0].wss[0].view), (Some(1), 0.0));
        // Fingers to the left: the strip follows, and the nearest column takes the focus.
        l.swipe_begin();
        l.swipe_update(-30.0, 2.0);
        l.swipe_update(-900.0, 0.0);
        assert_eq!(l.mons[0].wss[0].view, 930.0);
        assert!(!l.advance(0.016) || l.mons[0].wss[0].view == 930.0);
        l.swipe_end();
        assert_eq!(l.active_window(), Some(3));
        // It can't be pulled past the end, and a column still whole in view keeps the focus.
        l.swipe_begin();
        l.swipe_update(-9000.0, 0.0);
        let end = l.mons[0].wss[0].view;
        l.swipe_end();
        assert_eq!((l.active_window(), end), (Some(3), 990.0));
        // Fingers up: the workspace below comes with them, and stays when let go past half.
        l.finish_animations();
        l.swipe_begin();
        l.swipe_update(0.0, -400.0);
        assert!((l.mons[0].pos - 400.0 / 600.0).abs() < 1e-9);
        l.advance(0.5);
        assert!((l.mons[0].pos - 400.0 / 600.0).abs() < 1e-9);
        l.swipe_end();
        assert_eq!(l.mons[0].active, 1);
        // Not far enough: back where it was.
        l.finish_animations();
        l.swipe_begin();
        l.swipe_update(0.0, 200.0);
        l.swipe_end();
        assert_eq!(l.mons[0].active, 1);
    }

    #[test]
    fn a_flick_carries_on_and_springs_into_place() {
        let mut l = layout();
        for id in 1..=6 {
            l.add_window(id, false, None);
        }
        l.focus_column_edge(false);
        l.finish_animations();
        // A short push, let go still: the strip stays where the fingers left it.
        l.swipe_begin();
        l.swipe_update(-200.0, 0.0);
        l.swipe_end_with(0.0, 0.0);
        let pushed = l.active_window();
        assert_eq!((pushed, l.mons[0].wss[0].view_to), (Some(2), 200.0));
        // The same push flicked: the strip keeps going and the column it lands on has the focus.
        l.focus_column_edge(false);
        l.finish_animations();
        l.swipe_begin();
        l.swipe_update(-200.0, 0.0);
        l.swipe_end_with(-6000.0, 0.0);
        let ws = &l.mons[0].wss[0];
        assert!(ws.view_to > 900.0 && ws.view_speed == 6000.0, "{} {}", ws.view_to, ws.view_speed);
        assert!(l.active_window() > pushed, "{:?}", l.active_window());
        // It moves on at the fingers' speed, then settles where it was sent.
        let before = l.mons[0].wss[0].view;
        l.advance(0.01);
        assert!(l.mons[0].wss[0].view - before > 40.0);
        while l.advance(1.0 / 60.0) {}
        assert_eq!(l.mons[0].wss[0].view, l.mons[0].wss[0].view_to);
        // A flick past the end stops at the end, with a column there in focus.
        l.swipe_begin();
        l.swipe_update(-20.0, 0.0);
        l.swipe_update(-9000.0, 0.0);
        let end = l.mons[0].wss[0].view;
        l.focus_column_edge(false);
        l.finish_animations();
        l.swipe_begin();
        l.swipe_update(-20.0, 0.0);
        l.swipe_end_with(-1e6, 0.0);
        assert_eq!(l.mons[0].wss[0].view_to, end);
        assert!(l.active_window() >= Some(5), "{:?}", l.active_window());
        // Up and down: a flick goes one workspace on, however hard.
        l.add_window(7, false, None);
        l.move_to_workspace_by(1, true);
        l.focus_workspace_by(-1);
        l.finish_animations();
        let from = l.mons[0].active;
        l.swipe_begin();
        l.swipe_update(0.0, -40.0);
        l.swipe_end_with(0.0, -1e6);
        assert_eq!(l.mons[0].active, from + 1);
        assert!(l.mons[0].pos_speed > 0.0);
        // The same short push let go still goes back.
        l.finish_animations();
        l.swipe_begin();
        l.swipe_update(0.0, 40.0);
        l.swipe_end_with(0.0, 0.0);
        assert_eq!(l.mons[0].active, from + 1);
    }

    #[test]
    fn workspaces_come_and_go() {
        let mut l = layout();
        assert_eq!(l.mons[0].wss.len(), 1);
        l.add_window(1, false, None);
        assert_eq!(l.mons[0].wss.len(), 2);
        l.add_window(2, false, None);
        l.move_to_workspace_by(1, true);
        assert_eq!(l.mons[0].active, 1);
        assert_eq!(l.mons[0].wss.len(), 3);
        assert_eq!(l.active_window(), Some(2));
        l.focus_workspace(0);
        assert_eq!(l.active_window(), Some(1));
        // The first workspace empties while we are elsewhere: it goes.
        l.focus_workspace(1);
        l.remove_window(1);
        assert_eq!(l.mons[0].wss.len(), 2);
        assert_eq!(l.mons[0].active, 0);
        assert_eq!(l.active_window(), Some(2));
    }

    #[test]
    fn widths_and_fullscreen() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.switch_preset_width();
        assert!((l.active_workspace().unwrap().cols[0].width - 2.0 / 3.0).abs() < 1e-9);
        l.switch_preset_width();
        assert!((l.active_workspace().unwrap().cols[0].width - 1.0 / 3.0).abs() < 1e-9);
        l.toggle_maximized();
        l.finish_animations();
        assert_eq!(l.tiles(0, &fs)[0].rect.w, 1000 - 20 - 4);
        l.set_fullscreen(1, None);
        l.finish_animations();
        let t = l.tiles(0, &fs);
        assert_eq!((t[0].rect, t[0].border), (Rect::new(0, 0, 1000, 600), false));
    }

    #[test]
    fn floating_windows_sit_in_the_middle() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.add_window(2, true, None);
        assert_eq!(l.active_window(), Some(2));
        l.finish_animations();
        let t = l.tiles(0, &fs);
        assert_eq!(t[1].rect, Rect::new(350, 200, 300, 200));
        l.switch_floating_focus();
        assert_eq!(l.active_window(), Some(1));
        l.toggle_floating(2);
        assert_eq!(l.position(2), Some((2, 1)));
    }

    #[test]
    fn a_display_leaving_hands_over_its_workspaces() {
        let mut l = layout();
        l.add_monitor("B", (800, 600));
        l.add_window(1, false, Some("B"));
        assert_eq!(l.find(1), Some((1, 0)));
        l.remove_monitor("B");
        assert_eq!(l.find(1), Some((0, 0)));
        assert_eq!(l.mons.len(), 1);
        // Back again, it gets its own back, and only its own.
        l.focus_workspace_by(1);
        l.add_window(2, false, None);
        l.add_monitor("B", (800, 600));
        assert_eq!((l.find(1), l.find(2)), (Some((1, 0)), Some((0, 0))));
        assert!(l.mons.iter().all(|m| m.wss.last().is_some_and(|w| w.is_empty())));
        // A window moved to another display by hand stays there.
        l.focus_window(1);
        l.move_column_to_monitor(-1, &fs);
        l.remove_monitor("B");
        l.add_monitor("B", (800, 600));
        assert_eq!(l.find(1).map(|p| p.0), Some(0));

        // The last display going keeps everything for the next one, and still gives
        // back what belongs to one that returns.
        l.add_window(3, false, Some("B"));
        l.remove_monitor("B");
        l.remove_monitor("A");
        l.add_monitor("C", (800, 600));
        assert_eq!((l.find(1).map(|p| p.0), l.find(3).map(|p| p.0), l.mons[0].name.as_str()), (Some(0), Some(0), "C"));
        l.add_monitor("B", (800, 600));
        assert_eq!((l.find(1).map(|p| p.0), l.find(3).map(|p| p.0)), (Some(0), Some(1)));
    }
    /// Where each window is: its display's name and its workspace's place there.
    fn spots(l: &Layout, ids: &[WinId]) -> Vec<(String, usize)> {
        ids.iter().map(|id| l.find(*id).map(|(mi, wi)| (l.mons[mi].name.clone(), wi)).unwrap()).collect()
    }

    /// A laptop panel and three displays on a dock, each with two workspaces of windows:
    /// windows 10 and 11 on the panel, 20 and 21 on the first, and so on.
    fn docked() -> Layout {
        let mut l = Layout::new(Options::default());
        l.add_monitor_as("eDP-1", "eDP-1", (1000, 600));
        l.add_monitor_as("DP-5", "Dell U2720Q AAA", (1600, 900));
        l.add_monitor_as("DP-6", "Dell U2720Q BBB", (1600, 900));
        l.add_monitor_as("DP-7", "LG 27UL850 CCC", (1600, 900));
        for (k, out) in ["eDP-1", "DP-5", "DP-6", "DP-7"].iter().enumerate() {
            let base = (k as u32 + 1) * 10;
            l.add_window(base, false, Some(out));
            l.focus_window(base);
            l.focus_workspace_by(1);
            l.add_window(base + 1, false, None);
        }
        l
    }

    const ALL: [WinId; 8] = [10, 11, 20, 21, 30, 31, 40, 41];

    #[test]
    fn undocking_moves_every_workspace_and_docking_brings_each_home() {
        let mut l = docked();
        let before = spots(&l, &ALL);
        assert_eq!(before[2], ("DP-5".to_string(), 0));
        // Pulled out: everything is on the panel, nothing left behind.
        l.remove_monitor("DP-5");
        l.remove_monitor("DP-6");
        l.remove_monitor("DP-7");
        assert_eq!(l.mons.len(), 1);
        assert!(spots(&l, &ALL).iter().all(|(o, _)| o == "eDP-1"));
        // The person was on the last display to go: they stay with what they had in view.
        assert_eq!(l.active_window(), Some(41));
        // The dock numbers its connectors anew; the displays are still the same ones, and
        // they come one at a time, in another order.
        l.add_monitor_as("DP-9", "Dell U2720Q BBB", (1600, 900));
        assert_eq!(spots(&l, &[30, 31]), vec![("DP-9".to_string(), 0), ("DP-9".to_string(), 1)]);
        assert_eq!(spots(&l, &[20, 40]).iter().map(|s| s.0.as_str()).collect::<Vec<_>>(), ["eDP-1", "eDP-1"]);
        l.add_monitor_as("DP-8", "Dell U2720Q AAA", (1600, 900));
        l.add_monitor_as("DP-10", "LG 27UL850 CCC", (1600, 900));
        let renamed = |o: &str| -> String {
            match o {
                "DP-5" => "DP-8",
                "DP-6" => "DP-9",
                "DP-7" => "DP-10",
                o => o,
            }
            .to_string()
        };
        let after = spots(&l, &ALL);
        assert_eq!(after, before.iter().map(|(o, w)| (renamed(o), *w)).collect::<Vec<_>>());
        // Each display shows the workspace it showed when it went.
        for m in &l.mons {
            assert_eq!(m.active, 1, "{}", m.name);
        }
    }

    #[test]
    fn closing_the_lid_and_opening_it_is_the_same_rule() {
        let mut l = docked();
        let before = spots(&l, &ALL);
        l.focus_window(31);
        // The panel turned off for the lid: its workspaces go to a display that is on.
        l.remove_monitor("eDP-1");
        assert!(spots(&l, &ALL).iter().all(|(o, _)| o != "eDP-1"));
        assert_eq!(l.active_window(), Some(31));
        // Opened: they come back, and the focus stays where the person is.
        l.add_monitor_as("eDP-1", "eDP-1", (1000, 600));
        assert_eq!(spots(&l, &ALL), before);
        assert_eq!(l.active_window(), Some(31));
        assert_eq!(l.active_monitor().map(|m| m.name.as_str()), Some("DP-6"));
    }

    #[test]
    fn the_focus_goes_along_with_its_workspace_when_that_goes_home() {
        let mut l = docked();
        l.remove_monitor("DP-7");
        l.focus_window(40);
        assert_eq!(l.active_monitor().map(|m| m.name.as_str()), Some("DP-6"));
        l.add_monitor_as("DP-7", "LG 27UL850 CCC", (1600, 900));
        assert_eq!((l.active_window(), l.active_monitor().map(|m| m.name.as_str())), (Some(40), Some("DP-7")));
    }

    #[test]
    fn any_number_of_cycles_ends_where_it_started() {
        let mut l = docked();
        let before = spots(&l, &ALL);
        for round in 0..6 {
            // Lid closed while docked, then pulled out, which turns the panel back on.
            l.remove_monitor("eDP-1");
            for out in ["DP-7", "DP-5", "DP-6"] {
                l.remove_monitor(out);
            }
            assert_eq!(l.mons.len(), 1);
            l.add_monitor_as("eDP-1", "eDP-1", (1000, 600));
            assert_eq!(l.mons.iter().filter(|m| !m.orphan).count(), 1);
            assert!(spots(&l, &ALL).iter().all(|(o, _)| o == "eDP-1"), "round {round}");
            // Docked again, displays one at a time; every other round the lid is closed.
            let names = if round % 2 == 0 { ["DP-5", "DP-6", "DP-7"] } else { ["DP-11", "DP-12", "DP-13"] };
            l.add_monitor_as(names[2], "LG 27UL850 CCC", (1600, 900));
            l.add_monitor_as(names[0], "Dell U2720Q AAA", (1600, 900));
            l.add_monitor_as(names[1], "Dell U2720Q BBB", (1600, 900));
            let rename = |o: &str| -> String {
                match o {
                    "DP-5" => names[0],
                    "DP-6" => names[1],
                    "DP-7" => names[2],
                    o => o,
                }
                .to_string()
            };
            let now: Vec<_> = spots(&l, &ALL);
            let want: Vec<_> = before.iter().map(|(o, w)| (rename(o), *w)).collect();
            assert_eq!(now, want, "round {round}");
            // Back to the first names for the next round.
            for n in names {
                l.remove_monitor(n);
            }
            for (n, id) in [("DP-5", "Dell U2720Q AAA"), ("DP-6", "Dell U2720Q BBB"), ("DP-7", "LG 27UL850 CCC")] {
                l.add_monitor_as(n, id, (1600, 900));
            }
            assert_eq!(spots(&l, &ALL), before, "round {round}");
        }
        // No display is left with empty workspaces piling up.
        assert!(l.mons.iter().all(|m| m.wss.len() == 3));
    }

    #[test]
    fn a_workspace_made_while_undocked_stays_where_it_was_made() {
        let mut l = docked();
        for out in ["DP-5", "DP-6", "DP-7"] {
            l.remove_monitor(out);
        }
        let m = &l.mons[0];
        l.focus_workspace(m.wss.len() - 1);
        l.add_window(50, false, None);
        l.add_monitor_as("DP-5", "Dell U2720Q AAA", (1600, 900));
        l.add_monitor_as("DP-6", "Dell U2720Q BBB", (1600, 900));
        assert_eq!(l.find(50).map(|p| l.mons[p.0].name.as_str()), Some("eDP-1"));
        // A window moved by hand while away stays where it was moved.
        l.focus_window(41);
        let to_dp5 = l.monitor("DP-5").unwrap() as i32 - l.find(41).unwrap().0 as i32;
        l.move_column_to_monitor(to_dp5, &fs);
        l.add_monitor_as("DP-7", "LG 27UL850 CCC", (1600, 900));
        assert_eq!((l.find(41).map(|p| l.mons[p.0].name.as_str()), l.find(40).map(|p| l.mons[p.0].name.as_str())), (Some("DP-5"), Some("DP-7")));
    }

    #[test]
    fn two_displays_alike_are_told_apart_by_their_connectors() {
        let mut l = Layout::new(Options::default());
        l.add_monitor_as("DP-1", "Acme X 0", (800, 600));
        l.add_monitor_as("DP-2", "Acme X 0", (800, 600));
        assert_eq!(l.mons.iter().map(|m| m.ident.as_str()).collect::<Vec<_>>(), ["Acme X 0", "DP-2"]);
        l.add_window(1, false, Some("DP-2"));
        l.remove_monitor("DP-2");
        l.add_monitor_as("DP-2", "Acme X 0", (800, 600));
        assert_eq!(l.find(1).map(|p| l.mons[p.0].name.as_str()), Some("DP-2"));
    }

    #[test]
    fn floating_windows_fit_the_display_they_go_to_and_stand_where_they_were_back_home() {
        let mut l = docked();
        l.focus_window(20);
        l.open_window(60, Open { floating: Some(true), ..Default::default() });
        l.set_float(60, Float { pos: Some((1300, 700)), size: Some((250, 150)), ..Default::default() });
        l.open_window(61, Open { floating: Some(true), ..Default::default() });
        l.set_float(61, Float { pos: Some((100, 100)), size: Some((300, 200)), ..Default::default() });
        l.remove_monitor("DP-5");
        // On the panel (1000x600) it is all on screen, as far across and down as it was.
        let on = l.mons[l.find(60).unwrap().0].area;
        let p = l.float(60).pos.unwrap();
        assert!(p.0 >= 0 && p.1 >= 0 && p.0 + 250 <= on.w && p.1 + 150 <= on.h, "{p:?}");
        assert_eq!(p, (722, 420));
        // One that fits anyway stays put.
        assert_eq!(l.float(61).pos, Some((100, 100)));
        l.add_monitor_as("DP-5", "Dell U2720Q AAA", (1600, 900));
        assert_eq!(l.float(60).pos, Some((1300, 700)));
        assert_eq!(l.mons[l.find(60).unwrap().0].name, "DP-5");
        // Moved by hand while away: where it was put is where it stays.
        l.remove_monitor("DP-5");
        l.set_float(60, Float { pos: Some((10, 10)), size: Some((250, 150)), ..Default::default() });
        l.add_monitor_as("DP-5", "Dell U2720Q AAA", (1600, 900));
        assert_eq!(l.float(60).pos, Some((10, 10)));
    }

    #[test]
    fn a_dialog_floats_over_a_full_screen_window_which_stays_full_screen() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.set_fullscreen(1, Some(true));
        // Opened as its dialog: drawn over it, with the keyboard, and it stays full screen.
        l.open_window(2, Open { floating: Some(true), over: true, ..Default::default() });
        assert!(l.is_fullscreen(1));
        assert_eq!(l.active_window(), Some(2));
        let tiles = l.tiles(0, &fs);
        assert_eq!(tiles.iter().map(|t| (t.id, t.fullscreen, t.above)).collect::<Vec<_>>(), vec![(1, true, false), (2, false, true)]);
        // Back to the window and to the dialog, full screen all along.
        l.focus_window(1);
        assert_eq!((l.active_window(), l.is_fullscreen(1)), (Some(1), true));
        l.focus_window(2);
        assert_eq!((l.active_window(), l.is_fullscreen(1)), (Some(2), true));
        // Closed: the window has the keyboard again, still full screen.
        l.remove_window(2);
        assert_eq!((l.active_window(), l.is_fullscreen(1)), (Some(1), true));
        // Made a dialog once open (xdg-foreign, a portal's chooser), the same.
        l.open_window(3, Open { floating: Some(true), focus: false, ..Default::default() });
        assert_eq!(l.active_window(), Some(1));
        l.put_over_fullscreen(3, 1);
        l.focus_window(3);
        assert_eq!((l.active_window(), l.is_fullscreen(1)), (Some(3), true));
        // Another window opening takes full screen away, as before.
        l.open_window(4, Open { floating: Some(true), ..Default::default() });
        assert!(!l.is_fullscreen(1));
        assert!(l.tiles(0, &fs).iter().all(|t| !t.above));
    }

    #[test]
    fn a_workspace_floats_every_window_where_it_stands() {
        let mut l = layout();
        l.add_window(1, false, None);
        l.add_window(2, false, None);
        l.open_window(3, Open { floating: Some(true), ..Default::default() });
        let rect = |l: &Layout, id| l.tiles(0, &fs).iter().find(|t| t.id == id).map(|t| (t.floating, t.rect));
        let was = (rect(&l, 1), rect(&l, 2));
        l.set_workspace_layout(None);
        assert!(l.floats());
        // Floated where they stood, at the size they had, the focus kept.
        assert_eq!((was.0.map(|r| r.1), was.1.map(|r| r.1)), (Some(Rect::new(12, 12, 481, 576)), Some(Rect::new(507, 12, 481, 576))));
        assert_eq!((l.is_floating(1), l.float(1).pos, l.float_size(1)), (true, Some((12, 12)), Some((481, 576))));
        assert_eq!((l.float(2).pos, l.float_size(2)), (Some((507, 12)), Some((481, 576))));
        assert_eq!(l.active_window(), Some(3));
        // A new window floats too, and one put in a column stays there.
        l.add_window(4, false, None);
        assert!(l.is_floating(4));
        // Not on top of the one already in the middle: a step down and across from it.
        assert_eq!(rect(&l, 4).map(|r| r.1), Some(Rect::new(386, 236, 300, 200)));
        l.toggle_floating(4);
        assert!(!l.is_floating(4));
        // Back to scrolling: columns again, left to right as they stood. The window floated
        // on purpose stays floating.
        l.set_workspace_layout(None);
        let cols = l.active_workspace().unwrap().cols.iter().map(|c| c.wins.clone()).collect::<Vec<_>>();
        assert_eq!(cols, vec![vec![4], vec![1], vec![2]]);
        assert!(l.is_floating(3));
        assert_eq!(rect(&l, 1).map(|r| r.0), Some(false));
        // Floated by the key on a scrolling workspace, it floats on a floating one too.
        l.toggle_floating(1);
        l.set_workspace_layout(Some(Some(WindowLayout::Floating)));
        l.set_workspace_layout(Some(None));
        assert!(l.is_floating(1) && !l.is_floating(2));
    }

    #[test]
    fn the_setting_a_display_and_a_workspace_say_how_windows_are_placed() {
        let mut l = Layout::new(Options { layout: WindowLayout::Floating, ..Options::default() });
        l.add_monitor("A", (1000, 600));
        assert!(l.floats_new(None, None));
        l.add_window(1, false, None);
        assert!(l.is_floating(1));
        l.set_output_layout("A", Some(WindowLayout::Scrolling));
        assert!(!l.is_floating(1) && !l.floats_new(None, None));
        let chat = WorkspaceRef::Name("chat".into());
        l.set_named_workspaces(&[("chat".into(), None, None, Some(WindowLayout::Floating))]);
        assert!(l.floats_new(None, Some(&chat)));
        l.open_window(2, Open { workspace: Some(&chat), ..Default::default() });
        assert!(l.is_floating(2));
    }

    #[test]
    fn a_title_bar_takes_room_above_the_window() {
        let mut l = Layout::new(Options { gaps: 10, gaps_out: 10, border: 2, title_bars: TitleBars::On, title_bar: 30, ..Options::default() });
        l.add_monitor("A", (1000, 600));
        l.add_window(1, false, None);
        l.add_window(2, true, None);
        let tile = |l: &Layout, id| *l.tiles(0, &fs).iter().find(|t| t.id == id).unwrap();
        assert_eq!((tile(&l, 1).rect, tile(&l, 1).bar), (Rect::new(12, 42, 481, 546), 30));
        // In the middle with its bar, and its bar never off the top.
        assert_eq!(tile(&l, 2).rect, Rect::new(350, 215, 300, 200));
        l.set_float(2, Float { pos: Some((100, 0)), ..Default::default() });
        assert_eq!(tile(&l, 2).rect.y, 30);
        assert_eq!(l.new_window_size(None, l.bar_height(None, false)), Some((481, 546)));
        // A rule says otherwise; floating windows only.
        l.set_bar_rule(1, Some(false));
        l.set_options(Options { title_bars: TitleBars::Floating, ..l.opts.clone() });
        assert_eq!((tile(&l, 1).bar, tile(&l, 2).bar), (0, 30));
    }

    /// Where each window stands, as a session keeps it.
    fn stands(l: &Layout, ids: &[WinId]) -> Vec<Stand> {
        ids.iter().map(|id| l.stand(*id).unwrap()).collect()
    }

    #[test]
    fn a_sessions_windows_go_back_to_their_columns_in_any_order() {
        // Workspace 1: [1] [2 over 3, as tabs] [4], with 5 floating; workspace 2: [6].
        let mut l = layout();
        for id in 1..=4 {
            l.add_window(id, false, None);
        }
        l.focus_window(3);
        l.consume_or_expel(Dir::Left);
        l.toggle_tabbed();
        l.focus_window(1);
        l.set_width(0.3);
        l.add_window(5, true, None);
        l.set_float(5, Float { pos: Some((40, 30)), size: Some((320, 240)), ..Float::default() });
        l.focus_workspace(1);
        l.add_window(6, false, None);
        let ids = [1, 2, 3, 4, 5, 6];
        let before = stands(&l, &ids);
        assert_eq!(before[2].column.map(|c| (c.column, c.row, c.tabbed)), Some((1, 1, true)));
        assert_eq!((before[5].workspace, before[4].column, before[4].pos), (1, None, Some((40, 30))));

        // The next session: the same windows open in every order, with a window of its own
        // among them, and stand where they stood.
        for order in [[1, 2, 3, 4, 5, 6], [6, 5, 4, 3, 2, 1], [3, 6, 1, 5, 4, 2], [4, 2, 6, 3, 5, 1]] {
            let mut l = layout();
            for id in order {
                l.open_restored(id, &before[id as usize - 1], id == 6);
            }
            assert_eq!(stands(&l, &ids), before, "opened as {order:?}");
            assert_eq!(l.active_window(), Some(6));
            assert_eq!(l.mons[0].wss.len(), 3, "two workspaces and the empty one after them");
        }
    }

    #[test]
    fn a_window_put_back_leaves_the_others_and_the_focus_alone() {
        let mut l = layout();
        l.add_window(9, false, None);
        let at = |workspace: usize, column: usize| Stand { output: "A".into(), output_name: "A".into(), workspace, column: Some(InColumn { column, row: 0, width: 0.4, ..Default::default() }), ..Default::default() };
        // Its workspace was the third; the windows open now are on the first, which stays in view.
        l.open_restored(2, &at(2, 1), false);
        assert_eq!((l.find(9), l.find(2), l.active_window()), (Some((0, 0)), Some((0, 1)), Some(9)));
        // The one from the second workspace goes between them, the one from its own column
        // before it.
        l.open_restored(3, &at(1, 0), false);
        l.open_restored(1, &at(2, 0), false);
        assert_eq!((l.find(3), l.find(2), l.find(1)), (Some((0, 1)), Some((0, 2)), Some((0, 2))));
        assert_eq!((l.position(1), l.position(2), l.active_window()), (Some((1, 1)), Some((2, 1)), Some(9)));
        assert_eq!(l.column_width_of(2).map(|w| w.0), Some(0.4));
        // Once the session is back, a window that names a place opens as any window does.
        l.restored_done();
        l.open_restored(4, &at(2, 5), false);
        assert_eq!(l.find(4), Some((0, 3)));
        // A display that isn't there: on the one that is.
        l.open_restored(5, &Stand { output: "Gone 1".into(), output_name: "DP-9".into(), ..at(0, 0) }, true);
        assert_eq!(l.output_of(5), Some("A"));
    }

    #[test]
    fn a_floating_window_snaps_and_goes_back() {
        let mut l = Layout::new(Options { gaps: 10, gaps_out: 10, border: 2, title_bars: TitleBars::Floating, title_bar: 30, ..Options::default() });
        l.add_monitor("A", (1000, 600));
        l.add_window(1, true, None);
        l.set_float(1, Float { pos: Some((100, 100)), size: Some((400, 300)), ..Default::default() });
        l.toggle_float_maximized(1);
        // The room less the gaps, its border and its bar inside that.
        assert_eq!((l.float(1).pos, l.float_size(1)), (Some((12, 42)), Some((976, 546))));
        l.toggle_float_maximized(1);
        assert_eq!((l.float(1).pos, l.float_size(1), l.float(1).before), (Some((100, 100)), Some((400, 300)), None));
        l.snap_float(1, Rect::new(10, 10, 485, 580));
        l.snap_float(1, Rect::new(505, 10, 485, 580));
        // Snapped twice, it still goes back to where it was before the first.
        assert_eq!(l.unsnap(1), Some(Some((400, 300))));
        assert_eq!(l.unsnap(1), None);
    }
}
