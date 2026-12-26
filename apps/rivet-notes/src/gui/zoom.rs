//! Zooming into a journal bullet, and the window's history: back and forward through the
//! notes and zooms it has shown. Both last for the session only.

use std::path::PathBuf;

use eframe::egui;

use crate::outline;

/// Somewhere the window has been: a note, the bullet it was zoomed into (by key), and how far
/// down it was scrolled.
#[derive(Clone, Debug)]
pub(super) struct Place {
    pub path: PathBuf,
    pub zoom: Option<String>,
    pub scroll: f32,
}

/// The same place, however far it's scrolled.
impl PartialEq for Place {
    fn eq(&self, other: &Self) -> bool {
        self.path == other.path && self.zoom == other.zoom
    }
}

/// The line of the bullet kept under `key`.
pub(super) fn line_of(body: &str, key: &str) -> Option<usize> {
    let all = outline::bullets(body);
    let keys = outline::keys(body, &all);
    keys.iter().position(|k| k == key).map(|i| all[i].line)
}

/// The key a zoom into the bullet on `line` is kept under (like its fold's).
pub(super) fn key_at(body: &str, line: usize) -> Option<String> {
    let all = outline::bullets(body);
    let keys = outline::keys(body, &all);
    all.iter().position(|b| b.line == line).map(|i| keys[i].clone())
}

/// How many places back and forward are kept.
const KEEP: usize = 100;

impl super::NotesApp {
    /// Where the window is now.
    pub(super) fn place(&self) -> Option<Place> {
        self.doc.as_ref().map(|d| Place { path: d.path.clone(), zoom: d.zoom.clone(), scroll: d.scroll })
    }

    /// The line of the bullet the open note is zoomed into.
    pub(super) fn zoom_line(&self) -> Option<usize> {
        let d = self.doc.as_ref()?;
        line_of(&d.body, d.zoom.as_deref()?)
    }

    /// After a move from `before`: it goes on the back list, and forward starts over.
    pub(super) fn record(&mut self, before: Option<Place>) {
        let Some(before) = before else { return };
        if self.going || self.place().as_ref() == Some(&before) {
            return;
        }
        if self.back.last() != Some(&before) {
            self.back.push(before);
            if self.back.len() > KEEP {
                self.back.remove(0);
            }
        }
        self.forward.clear();
    }

    /// Zoom into the bullet on `line`, or all the way out with None. The caret goes to the
    /// end of the bullet's words. Without the Journal blocks module there's no zooming in.
    pub(super) fn zoom_to(&mut self, ctx: &egui::Context, line: Option<usize>) {
        let line = line.filter(|_| self.s.journal_blocks);
        let before = self.place();
        let Some(d) = self.doc.as_mut() else { return };
        let key = line.and_then(|l| key_at(&d.body, l));
        if key == d.zoom {
            return;
        }
        d.zoom = key;
        d.flash = None;
        d.node = None;
        let body_id = egui::Id::unique("note-body");
        let at = match line.filter(|_| d.zoom.is_some()) {
            Some(l) => {
                d.scroll_to = Some(l);
                d.body.split_inclusive('\n').take(l + 1).map(|s| s.chars().count()).sum::<usize>() - usize::from(d.body.split_inclusive('\n').nth(l).is_some_and(|s| s.ends_with('\n')))
            }
            None => 0,
        };
        if line.is_some() {
            let mut st = egui::TextEdit::load_state(ctx, body_id).unwrap_or_default();
            st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(at))));
            st.store(ctx, body_id);
            d.live_hold = None;
        }
        self.record(before);
        ctx.request_repaint();
    }

    /// Zoom out one level (to the bullet this one sits in, or the whole note), or all the way.
    pub(super) fn zoom_out(&mut self, ctx: &egui::Context, all: bool) {
        let Some(z) = self.zoom_line() else { return };
        let Some(d) = self.doc.as_ref() else { return };
        let up = if all { None } else { outline::ancestors(&outline::bullets(&d.body), z).last().copied() };
        let from = z;
        self.zoom_to(ctx, up);
        // Out of it: the bullet that was zoomed into, where it is.
        if let Some(d) = self.doc.as_mut() {
            d.scroll_to = Some(from);
        }
    }

    /// Show the heading or bullet a link named. A bullet in live mode is zoomed into (with the
    /// Journal blocks module on), unless `whole` asks for the whole note scrolled to it;
    /// anything else is scrolled to and lit up.
    pub(super) fn show_section(&mut self, section: &str, whole: bool) {
        let live = self.s.live_mode && self.s.journal_blocks;
        if let Some(d) = self.doc.as_mut()
            && !whole
            && live
            && section.starts_with('^')
            && let Some(line) = outline::find(&d.body, section)
            && outline::at_line(&outline::bullets(&d.body), line).is_some()
        {
            d.zoom = key_at(&d.body, line);
            d.scroll_to = Some(line);
            return;
        }
        if let Some(d) = self.doc.as_mut() {
            d.zoom = None;
        }
        self.reveal(section);
    }

    /// Back (or forward) one place.
    pub(super) fn go(&mut self, ctx: &egui::Context, back: bool) {
        let to = if back { self.back.pop() } else { self.forward.pop() };
        let Some(to) = to else { return };
        let here = self.place();
        self.going = true;
        self.open_note(&to.path);
        let arrived = self.doc.as_ref().is_some_and(|d| d.path == to.path);
        if arrived {
            let line = to.zoom.as_deref().and_then(|k| self.doc.as_ref().and_then(|d| line_of(&d.body, k)));
            self.zoom_to(ctx, line);
            if let Some(d) = self.doc.as_mut() {
                d.scroll_to = None;
                d.restore_scroll = Some((to.scroll, 3));
            }
        }
        self.going = false;
        if !arrived {
            return;
        }
        if let Some(h) = here {
            if back { self.forward.push(h) } else { self.back.push(h) }
        }
    }
}
