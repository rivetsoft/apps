//! The Graph view (Ctrl+G, or View → Graph): every note as a node and every link between two
//! notes as an edge, laid out by `crate::graph`. It fills the page in place of the note, as the
//! Todos page does, either for the whole vault or for the open note and its neighbors. Peek's
//! Graph card draws the same local graph small, with a button that opens it here.

use rivet_i18n::t;
use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::glyphs::Glyph;
use rivet_look::search::SearchBox;
use rivet_look::{builtin_icons, fonts, theme, toolbar, widgets};

use crate::graph::{self, Filter, Graph, Key, Layout};

use super::*;

/// The share of each frame the layout may take while it settles, so the window stays smooth
/// (a vault of 2,000 notes settles in about 200 steps of a few milliseconds each).
/// Tests give it all the time it needs, so a busy machine settles in as many frames as an idle one.
pub(super) const FRAME_SHARE: Duration = if cfg!(test) { Duration::from_secs(10) } else { Duration::from_millis(4) };

/// Above this zoom every node is named; below it, only the ones lit up.
const NAMES_FROM: f32 = 1.3;

/// What a graph was built from: the vault's list of notes (its generation), the filter, and for
/// a local graph its note and depth.
type Built = (u64, Filter, Option<(PathBuf, usize)>);

/// One drawn graph: its nodes and edges, where they sit, and how it's looked at.
pub(super) struct GraphView {
    graph: Graph,
    layout: Layout,
    built: Option<Built>,
    /// The point of the graph in the middle of the view, and how many points a unit is.
    center: [f32; 2],
    zoom: f32,
    /// Panned or zoomed by hand: the view stops framing the graph as it settles.
    moved: bool,
    /// The node being dragged.
    dragging: Option<usize>,
    /// The node under the pointer (or named by a check).
    pub(super) hover: Option<usize>,
}

impl Default for GraphView {
    fn default() -> GraphView {
        GraphView { graph: Graph::default(), layout: Layout::new(&Graph::default()), built: None, center: [0.0; 2], zoom: 0.0, moved: false, dragging: None, hover: None }
    }
}

/// The Graph page: its view, whether it shows the open note's neighbors or the whole vault,
/// and the name being searched for.
#[derive(Default)]
pub(super) struct GraphPage {
    pub(super) view: GraphView,
    pub(super) local: bool,
    pub(super) search: String,
}

/// What a click in a graph asks for.
pub(super) enum GraphHit {
    /// Open the note; with Ctrl held, keep the graph up.
    Open(PathBuf, bool),
    /// Show the notes with this tag.
    Tag(String),
}

/// How a graph is drawn this frame.
struct Paint<'a> {
    /// The open note, marked with the selected node's ring.
    current: Option<&'a Path>,
    /// The nodes whose names match the search.
    matching: Vec<bool>,
    /// Folder colors, when nodes are tinted by folder.
    tints: Option<Vec<Option<Color32>>>,
    accent: Color32,
    /// Pan, zoom and drag nodes (the page); else hover and click only (Peek's card).
    roam: bool,
}

impl GraphView {
    /// Builds the graph again when the notes, the filter or the local graph's note changed,
    /// keeping the layout of what was there.
    fn update(&mut self, notes: &[Note], generation: u64, filter: Filter, local: Option<(PathBuf, usize)>, settle: bool) {
        let want = (generation, filter, local);
        if self.built.as_ref() == Some(&want) {
            return;
        }
        let (generation, mut f, local) = want;
        if let Some((p, _)) = &local {
            f.keep = Some(p.clone());
        }
        let all = graph::build(notes, &f);
        let g = match &local {
            Some((p, depth)) => all.find(&Key::Note(p.clone())).map(|c| all.local(c, *depth)).unwrap_or_default(),
            None => all,
        };
        f.keep = None;
        if self.built.is_none() {
            self.layout = Layout::new(&g);
        } else {
            self.layout.adopt(&g);
        }
        let key = |i: Option<usize>| i.and_then(|h| self.graph.nodes.get(h)).map(|n| n.key.clone());
        let (hovered, dragged) = (key(self.hover), key(self.dragging));
        self.hover = hovered.and_then(|k| g.find(&k));
        self.dragging = dragged.and_then(|k| g.find(&k));
        self.graph = g;
        self.built = Some((generation, f, local));
        if settle {
            self.layout.settle();
        }
    }

    fn to_screen(&self, rect: Rect, p: [f32; 2]) -> Pos2 {
        rect.center() + Vec2::new(p[0] - self.center[0], p[1] - self.center[1]) * self.zoom
    }

    fn to_graph(&self, rect: Rect, p: Pos2) -> [f32; 2] {
        let d = (p - rect.center()) / self.zoom;
        [self.center[0] + d.x, self.center[1] + d.y]
    }

    /// The zoom and middle that frame the whole graph in `rect`, with room round it for the
    /// biggest node and for the names under the nodes.
    fn fit(&self, rect: Rect) -> Option<(f32, [f32; 2])> {
        let (mut lo, mut hi) = self.layout.bounds()?;
        let r = self.graph.nodes.iter().map(|n| graph::radius(n.links)).fold(0.0, f32::max);
        (lo, hi) = ([lo[0] - r, lo[1] - r], [hi[0] + r, hi[1] + r]);
        // A name is about 6 points a letter at its size, and sits under its node.
        let name = self.graph.nodes.iter().map(|n| n.label.chars().count()).max().unwrap_or(0) as f32 * 6.0;
        let (side, top, bottom) = ((name / 2.0).clamp(12.0, 70.0) + 8.0, 10.0, 30.0);
        let (w, h) = ((hi[0] - lo[0]).max(1.0), (hi[1] - lo[1]).max(1.0));
        let zoom = ((rect.width() - side * 2.0).max(40.0) / w).min((rect.height() - top - bottom).max(40.0) / h).clamp(0.08, 2.2);
        Some((zoom, [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0 - (top - bottom) / 2.0 / zoom]))
    }

    /// Eases toward framing the whole graph (at once the first time). True while it still has a
    /// way to go.
    fn frame(&mut self, rect: Rect) -> bool {
        let Some((zoom, center)) = self.fit(rect) else { return false };
        let far = (zoom - self.zoom).abs() > zoom * 0.002 || (center[0] - self.center[0]).abs().max((center[1] - self.center[1]).abs()) * zoom > 0.5;
        if self.zoom == 0.0 || !far {
            (self.zoom, self.center) = (zoom, center);
            return false;
        }
        let t = 0.25;
        self.zoom += (zoom - self.zoom) * t;
        self.center = [self.center[0] + (center[0] - self.center[0]) * t, self.center[1] + (center[1] - self.center[1]) * t];
        true
    }

    /// The node at a point on the screen, if any.
    fn node_at(&self, rect: Rect, at: Pos2) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (i, n) in self.graph.nodes.iter().enumerate() {
            let s = self.to_screen(rect, self.layout.pos[i]);
            let reach = node_size(n.links, self.zoom) + 4.0;
            let d = s.distance(at);
            if d <= reach && best.is_none_or(|(_, b)| d < b) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    }

    /// Draws the graph in `rect` and answers the pointer: hover, click, and on the page panning,
    /// zooming and dragging nodes.
    fn show(&mut self, ui: &mut egui::Ui, rect: Rect, id: egui::Id, p: &Paint) -> Option<GraphHit> {
        let ctx = ui.ctx().clone();
        if !self.layout.settled() {
            self.layout.advance(ctx.input(|i| i.stable_dt), FRAME_SHARE);
            if !self.layout.settled() {
                ctx.request_repaint();
            }
        }
        if !self.moved && self.frame(rect) {
            ctx.request_repaint();
        }
        let sense = if p.roam { Sense::click_and_drag() } else { Sense::click() };
        let resp = ui.interact(rect, id, sense).role(Role::Image, t!("graph-image"));
        let pointer = resp.hover_pos();
        let mut hit = None;
        // A check names the node to light (RIVET_NOTES_GRAPH_HOVER); otherwise the pointer does.
        if !(self.hover.is_some() && pointer.is_none() && std::env::var_os("RIVET_NOTES_GRAPH_HOVER").is_some()) {
            self.hover = if self.dragging.is_some() { self.dragging } else { pointer.and_then(|at| self.node_at(rect, at)) };
        }
        if p.roam {
            if resp.drag_started() {
                self.dragging = resp.interact_pointer_pos().and_then(|at| self.node_at(rect, at));
                // Nodes placed by hand stay where they were put on the screen too: the view
                // stops framing the graph, as it does once panned.
                self.moved |= self.dragging.is_some();
            }
            if resp.dragged() {
                match (self.dragging, resp.interact_pointer_pos()) {
                    (Some(i), Some(at)) => {
                        let g = self.to_graph(rect, at);
                        self.layout.hold(i, g);
                        ctx.request_repaint();
                    }
                    _ => {
                        let d = resp.drag_delta() / self.zoom;
                        self.center = [self.center[0] - d.x, self.center[1] - d.y];
                        self.moved = true;
                    }
                }
            }
            if resp.drag_stopped() && self.dragging.take().is_some() {
                self.layout.release();
            }
            if resp.hovered() {
                let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
                let factor = pinch * (scroll / 300.0).exp();
                if (factor - 1.0).abs() > 1e-4
                    && let Some(at) = pointer
                {
                    let under = self.to_graph(rect, at);
                    self.zoom = (self.zoom * factor).clamp(0.05, 8.0);
                    let d = (at - rect.center()) / self.zoom;
                    self.center = [under[0] - d.x, under[1] - d.y];
                    self.moved = true;
                }
            }
            if resp.double_clicked() && self.hover.is_none() {
                self.moved = false;
            }
        }
        if resp.clicked()
            && let Some(i) = self.hover
        {
            let ctrl = ui.input(|i| i.modifiers.command);
            hit = match &self.graph.nodes[i].key {
                Key::Note(path) => Some(GraphHit::Open(path.clone(), ctrl)),
                Key::Tag(t) => Some(GraphHit::Tag(t.clone())),
            };
        }
        if self.dragging.is_some() {
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if self.hover.is_some() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        self.paint(ui, rect, p);
        hit
    }

    fn paint(&self, ui: &egui::Ui, rect: Rect, p: &Paint) {
        let v = ui.visuals().clone();
        let painter = ui.painter_at(rect);
        let g = &self.graph;
        let retro = theme::retro();
        // What's lit: the hovered node and its neighbors, else what the search found.
        let mut lit = vec![false; g.nodes.len()];
        let lighting = match self.hover {
            Some(h) => {
                lit[h] = true;
                for &j in &g.near[h] {
                    lit[j] = true;
                }
                true
            }
            None if p.matching.iter().any(|m| *m) => {
                lit.clone_from(&p.matching);
                true
            }
            None => false,
        };
        let dim = |c: Color32, i: usize| if lighting && !lit[i] { c.gamma_multiply(0.16) } else { c };
        let ink = if retro { theme::retro_line(&v) } else { v.text_color() };
        let edge = if retro { ink.gamma_multiply(0.55) } else { ink.gamma_multiply(0.2) };
        let node = if retro { ink } else { v.weak_text_color() };
        let width = (self.zoom.sqrt() * 0.9).clamp(0.6, 1.4);
        let screen: Vec<Pos2> = self.layout.pos.iter().map(|q| self.to_screen(rect, *q)).collect();
        let view = rect.expand(40.0);
        // The edges, as one mesh; the hovered node's on top, in the accent.
        let mut mesh = egui::Mesh::default();
        let mut hot = Vec::new();
        for &(a, b) in &g.edges {
            let (sa, sb) = (screen[a], screen[b]);
            if !view.intersects(Rect::from_two_pos(sa, sb)) {
                continue;
            }
            if self.hover.is_some_and(|h| h == a || h == b) {
                hot.push((sa, sb));
                continue;
            }
            let faded = lighting && !(lit[a] && lit[b]);
            line_quad(&mut mesh, sa, sb, width, if faded { edge.gamma_multiply(0.25) } else { edge });
        }
        for (sa, sb) in hot {
            line_quad(&mut mesh, sa, sb, width + 0.6, p.accent);
        }
        painter.add(egui::Shape::mesh(mesh));
        // The nodes.
        let mut names: Vec<(usize, bool)> = Vec::new();
        for (i, n) in g.nodes.iter().enumerate() {
            let s = screen[i];
            if !view.contains(s) {
                continue;
            }
            let r = node_size(n.links, self.zoom);
            let current = p.current.is_some_and(|c| n.path() == Some(c));
            let base = if n.is_tag() { p.accent.gamma_multiply(0.75) } else { p.tints.as_ref().and_then(|t| t[i]).unwrap_or(node) };
            let fill = if self.hover == Some(i) || current { p.accent } else { dim(base, i) };
            if n.is_tag() {
                painter.rect_filled(Rect::from_center_size(s, Vec2::splat(r * 1.7)), theme::r_xs(), fill);
            } else {
                painter.circle_filled(s, r, fill);
                if retro && r >= 3.0 && !current {
                    painter.circle_stroke(s, r, Stroke::new(1.0, dim(ink, i)));
                }
            }
            if current {
                // The open note wears the ring a selected bullet's node does: the accent in
                // Modern, ink in Retro.
                let ring = if retro { Stroke::new(1.5, v.text_color()) } else { Stroke::new(1.6, p.accent) };
                painter.circle_stroke(s, r + 4.0, ring);
            }
            if self.hover == Some(i) || current || (lighting && lit[i]) || (!lighting && self.zoom >= NAMES_FROM) {
                names.push((i, self.hover == Some(i)));
            }
        }
        // The names, under their nodes; the hovered one last, on a label of its own.
        let font = fonts::ui_font(11.5);
        names.sort_by_key(|(_, hovered)| *hovered);
        for (i, hovered) in names {
            let n = &g.nodes[i];
            let at = screen[i] + Vec2::new(0.0, node_size(n.links, self.zoom) + 4.0);
            if hovered {
                let galley = painter.layout_no_wrap(n.label.clone(), fonts::ui_font(12.5), v.strong_text_color());
                let r = Rect::from_min_size(Pos2::new(at.x - galley.size().x / 2.0, at.y + 2.0), galley.size()).expand2(Vec2::new(7.0, 3.0));
                let r = r.translate(Vec2::new((rect.left() + 4.0 - r.left()).max(0.0) + (rect.right() - 4.0 - r.right()).min(0.0), 0.0));
                if retro {
                    painter.rect_filled(r.translate(Vec2::splat(2.0)), theme::r_sm(), theme::retro_ink(&v));
                }
                painter.rect_filled(r, theme::r_sm(), v.window_fill);
                painter.rect_stroke(r, theme::r_sm(), if retro { Stroke::new(1.0, theme::retro_strong(&v)) } else { v.window_stroke }, egui::StrokeKind::Inside);
                painter.galley(r.min + Vec2::new(7.0, 3.0), galley, v.strong_text_color());
            } else {
                let col = if lighting { v.text_color() } else { v.text_color().gamma_multiply(((self.zoom - NAMES_FROM) * 2.0 + 0.55).clamp(0.55, 0.9)) };
                painter.text(at, Align2::CENTER_TOP, &n.label, font.clone(), col);
            }
        }
    }
}

/// A node's radius on the screen: its size in the graph, zoomed, never too small to see.
fn node_size(links: usize, zoom: f32) -> f32 {
    (graph::radius(links) * zoom).max(2.0)
}

/// A line from `a` to `b`, as two triangles in the mesh.
fn line_quad(mesh: &mut egui::Mesh, a: Pos2, b: Pos2, width: f32, color: Color32) {
    let d = b - a;
    let len = d.length();
    if len < 0.5 {
        return;
    }
    let n = Vec2::new(-d.y, d.x) / len * (width / 2.0);
    let i = mesh.vertices.len() as u32;
    for q in [a + n, a - n, b - n, b + n] {
        mesh.colored_vertex(q, color);
    }
    mesh.add_triangle(i, i + 1, i + 2);
    mesh.add_triangle(i, i + 2, i + 3);
}

impl NotesApp {
    /// The graph's filter, from the settings.
    fn graph_filter(&self) -> Filter {
        Filter { tags: self.s.graph_tags, orphans: self.s.graph_orphans, templates: self.s.graph_templates, daily: self.s.graph_daily, templates_folder: self.s.templates_folder.clone(), daily_folder: self.s.daily_folder.clone(), keep: None }
    }

    /// Opens the Graph page for the whole vault, or for the open note (`local`), or closes it
    /// when it already shows that.
    pub(super) fn toggle_graph(&mut self, local: bool) {
        let local = local && self.doc.is_some();
        if self.graph_open && self.graph.local == local {
            self.graph_open = false;
            return;
        }
        self.save_now();
        self.todo_page = false;
        self.comparing = None;
        self.graph_open = self.vault.is_some();
        self.graph.local = local;
    }

    /// How a graph is drawn: the open note, the search, the folder colors and the accent.
    fn graph_paint(&self, matching: Vec<bool>, g: &Graph, roam: bool) -> Paint<'_> {
        let accent = self.look.accent(&self.choice());
        let tints = self.s.graph_folder_colors.then(|| {
            // Folders take the palette's colors in turn: the accent, its secondary and tertiary,
            // then the accent's hue turned.
            let pal = rivet_look::palette::shown(self.look.palette(), self.s.look.follow_desktop_colors);
            let colors = [
                accent,
                pal.and_then(|p| p.secondary).unwrap_or_else(|| builtin_icons::derive_secondary(accent)),
                pal.and_then(|p| p.tertiary).unwrap_or_else(|| builtin_icons::derive_tertiary(accent)),
                builtin_icons::hue(accent, 120.0),
                builtin_icons::hue(accent, 180.0),
                builtin_icons::hue(accent, 240.0),
            ];
            g.folder_groups().into_iter().map(|f| f.map(|k| colors[k % colors.len()])).collect()
        });
        Paint { current: self.doc.as_ref().map(|d| d.path.as_path()), matching, tints, accent, roam }
    }

    /// Carries out a click in a graph.
    fn graph_hit(&mut self, hit: GraphHit) {
        match hit {
            GraphHit::Open(p, keep) => {
                let shown = self.graph_open;
                self.open_note(&p);
                self.graph_open = shown && keep;
            }
            GraphHit::Tag(t) => {
                self.search = format!("#{t}");
                self.s.show_sidebar = true;
            }
        }
    }

    /// The Graph page, in `ui`'s whole rectangle: a bar with the choice of graph, the search, the
    /// filters and Close, and the graph under it.
    pub(super) fn graph_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let local_note = self.doc.as_ref().map(|d| d.path.clone());
        if local_note.is_none() {
            self.graph.local = false;
        }
        // ---- the bar
        let bar = Rect::from_min_size(full.min + Vec2::new(14.0, 10.0), Vec2::new(full.width() - 28.0, 32.0));
        let mut changed = false;
        let mut close = false;
        let mut bar_ui = ui.new_child(egui::UiBuilder::new().max_rect(bar).layout(egui::Layout::left_to_right(egui::Align::Center)));
        bar_ui.spacing_mut().item_spacing.x = 8.0;
        let mut local = self.graph.local;
        if local_note.is_some() {
            widgets::segmented(&mut bar_ui, &mut local, &[(false, t!("graph-vault")), (true, t!("graph-this-note"))]);
            if local {
                let mut depth = self.s.graph_depth;
                widgets::segmented(&mut bar_ui, &mut depth, &[(1, t!("graph-one-link")), (2, t!("graph-two-links"))]);
                if depth != self.s.graph_depth {
                    self.s.graph_depth = depth;
                    changed = true;
                }
            }
        }
        self.graph.local = local;
        let filter_icon = self.icon(&ctx, &["funnel-symbolic", "view-filter-symbolic", "preferences-system-symbolic"], 16.0);
        let find_icon = self.icon(&ctx, &["edit-find-symbolic", "system-search-symbolic"], 14.0);
        bar_ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if toolbar::icon_button(ui, Glyph::Close, "", t!("graph-close"), true, false, true, toolbar::BUTTON).clicked() {
                close = true;
            }
            let filters: toolbar::Icon = match &filter_icon {
                Some(t) => t.into(),
                None => Glyph::More.into(),
            };
            toolbar::icon_menu_button(ui, filters, "", t!("graph-filters"), true, |ui| {
                rivet_menu::Menus::popup(ui);
                for (on, label) in [(&mut self.s.graph_tags, t!("graph-tags")), (&mut self.s.graph_orphans, t!("graph-orphans")), (&mut self.s.graph_templates, t!("graph-templates")), (&mut self.s.graph_daily, t!("graph-daily"))] {
                    if rivet_menu::check_row(ui, *on, label, "") {
                        *on = !*on;
                        changed = true;
                    }
                }
                ui.separator();
                if rivet_menu::check_row(ui, self.s.graph_folder_colors, t!("graph-folder-colors"), "") {
                    self.s.graph_folder_colors = !self.s.graph_folder_colors;
                    changed = true;
                }
            });
            let w = (ui.available_width() - 8.0).clamp(0.0, 260.0);
            if w >= 120.0 {
                SearchBox::new(&mut self.graph.search, "notes-graph-search", t!("graph-find")).width(w).icon(find_icon.as_ref()).show(ui);
            }
        });
        if changed {
            self.s.save();
        }
        // ---- the graph
        let area = Rect::from_min_max(Pos2::new(full.left(), bar.bottom() + 6.0), full.max);
        let local = if self.graph.local { local_note.map(|p| (p, self.s.graph_depth)) } else { None };
        let filter = self.graph_filter();
        let settle = self.shot.is_some();
        self.graph.view.update(&self.notes, self.notes_gen, filter, local, settle);
        if settle && let Ok(t) = std::env::var("RIVET_NOTES_GRAPH_HOVER") {
            self.graph.view.hover = self.graph.view.graph.nodes.iter().position(|n| n.label == t);
        }
        if self.graph.view.graph.nodes.is_empty() {
            let text = if self.notes.is_empty() { t!("empty-title") } else { t!("graph-none") };
            ui.painter().text(area.center(), Align2::CENTER_CENTER, text, fonts::ui_font(14.0), ui.visuals().weak_text_color());
        } else {
            let mut view = std::mem::take(&mut self.graph.view);
            let paint = self.graph_paint(view.graph.matching(&self.graph.search), &view.graph, true);
            let hit = view.show(ui, area, egui::Id::unique("notes-graph"), &paint);
            self.graph.view = view;
            if let Some(h) = hit {
                self.graph_hit(h);
            }
        }
        if close {
            self.graph_open = false;
        }
    }

    /// Peek's Graph card: the open note and its neighbors, the depth, and a button that opens
    /// it on the Graph page.
    pub(super) fn graph_card(&mut self, ui: &mut egui::Ui) {
        let Some(path) = self.doc.as_ref().map(|d| d.path.clone()) else { return };
        let ctx = ui.ctx().clone();
        let expand_icon = self.icon(&ctx, &["view-fullscreen-symbolic", "zoom-fit-best-symbolic"], 16.0);
        let mut open = false;
        let mut hit = None;
        super::peek::card(ui, t!("toolbar-graph"), |ui| {
            ui.horizontal(|ui| {
                let mut depth = self.s.graph_depth;
                widgets::segmented(ui, &mut depth, &[(1, t!("graph-one-link")), (2, t!("graph-two-links"))]);
                if depth != self.s.graph_depth {
                    self.s.graph_depth = depth;
                    self.s.save();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let icon: toolbar::Icon = match &expand_icon {
                        Some(t) => t.into(),
                        None => Glyph::Fullscreen.into(),
                    };
                    open = toolbar::icon_button(ui, icon, "", t!("graph-open-page"), true, false, true, toolbar::BUTTON).clicked();
                });
            });
            ui.add_space(4.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 180.0), Sense::hover());
            let filter = self.graph_filter();
            let settle = self.shot.is_some();
            self.peek_graph.update(&self.notes, self.notes_gen, filter, Some((path.clone(), self.s.graph_depth)), settle);
            if self.peek_graph.graph.nodes.len() <= 1 {
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, t!("graph-no-links"), fonts::ui_font(12.5), ui.visuals().weak_text_color());
                return;
            }
            let mut view = std::mem::take(&mut self.peek_graph);
            let paint = self.graph_paint(Vec::new(), &view.graph, false);
            hit = view.show(ui, rect, egui::Id::unique("notes-peek-graph"), &paint);
            self.peek_graph = view;
        });
        if open {
            self.graph_open = false;
            self.toggle_graph(true);
        }
        if let Some(h) = hit {
            self.graph_hit(h);
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{self, Event, Key, Modifiers, Pos2, Rect};

    struct Window {
        app: crate::gui::NotesApp,
        ctx: egui::Context,
        frame: eframe::Frame,
        time: f64,
    }

    impl Window {
        fn new(name: &str) -> (Window, std::path::PathBuf) {
            let dir = std::env::temp_dir().join(format!("rivet-notes-graph-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("Plan.md"), "The plan links to [[Ideas#^k1]].\n").unwrap();
            std::fs::write(dir.join("Ideas.md"), "- An idea ^k1\n").unwrap();
            let ctx = egui::Context::default();
            let cc = eframe::CreationContext::_new_kittest(ctx.clone());
            let mut app = crate::gui::NotesApp::new(&cc, Some(dir.clone()), Some(dir.join("shot.png")));
            app.open_note(&dir.join("Plan.md"));
            let mut w = Window { app, ctx, frame: eframe::Frame::_new_kittest(), time: 0.0 };
            w.pass(vec![]);
            (w, dir)
        }

        fn pass(&mut self, events: Vec<Event>) {
            use eframe::App;
            self.time += 0.1;
            let raw = egui::RawInput { time: Some(self.time), screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1100.0, 700.0))), events, ..Default::default() };
            let (app, frame) = (&mut self.app, &mut self.frame);
            let mut out = self.ctx.run_ui(raw, |ui| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx, frame);
                app.ui(ui, frame);
            });
            out.textures_delta.clear();
        }

        fn key(&mut self, key: Key, modifiers: Modifiers) {
            self.pass(vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }]);
            self.pass(vec![]);
        }

        fn click(&mut self, at: Pos2, modifiers: Modifiers) {
            let press = |pressed| Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers };
            self.pass(vec![Event::ModifiersChanged(modifiers), Event::PointerMoved(at)]);
            self.pass(vec![press(true)]);
            self.pass(vec![press(false)]);
            self.pass(vec![Event::ModifiersChanged(Modifiers::NONE)]);
        }

        /// Where a note's node is on the screen.
        fn node(&self, title: &str) -> Pos2 {
            let rect = self.ctx.read_response(egui::Id::unique("notes-graph")).unwrap().rect;
            let v = &self.app.graph.view;
            let i = v.graph.nodes.iter().position(|n| n.label == title).unwrap();
            v.to_screen(rect, v.layout.pos[i])
        }
    }

    #[test]
    fn opens_with_ctrl_g_and_a_click_opens_a_note() {
        let (mut w, dir) = Window::new("open");
        w.key(Key::G, Modifiers::COMMAND);
        assert!(w.app.graph_open);
        // The block link counts toward its note.
        assert_eq!(w.app.graph.view.graph.edges.len(), 1);
        w.key(Key::Escape, Modifiers::NONE);
        assert!(!w.app.graph_open, "Esc closes it");
        w.key(Key::G, Modifiers::COMMAND);
        // Ctrl+click opens the note behind the graph; a click opens it and closes the graph.
        let at = w.node("Ideas");
        w.click(at, Modifiers::COMMAND);
        assert!(w.app.graph_open);
        assert_eq!(w.app.doc.as_ref().map(|d| d.path.clone()), Some(dir.join("Ideas.md")));
        let at = w.node("Plan");
        w.click(at, Modifiers::NONE);
        assert!(!w.app.graph_open);
        assert_eq!(w.app.doc.as_ref().map(|d| d.path.clone()), Some(dir.join("Plan.md")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_dragged_node_stays_where_it_was_dropped_and_the_view_goes_quiet() {
        let (mut w, dir) = Window::new("drag");
        w.app.shot = None;
        w.key(Key::G, Modifiers::COMMAND);
        let (from, ideas) = (w.node("Ideas"), w.app.graph.view.graph.nodes.iter().position(|n| n.label == "Ideas").unwrap());
        let press = |pressed, pos| Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        w.pass(vec![Event::PointerMoved(from)]);
        w.pass(vec![press(true, from)]);
        let mut at = from;
        for _ in 0..12 {
            at += egui::vec2(12.0, -6.0);
            w.pass(vec![Event::PointerMoved(at)]);
            // The node follows the pointer, and the view holds still around it.
            assert!(w.node("Ideas").distance(at) < 1.0, "{:?} under {at:?}", w.node("Ideas"));
        }
        w.pass(vec![press(false, at)]);
        let dropped = w.app.graph.view.layout.pos[ideas];
        for _ in 0..10 {
            w.pass(vec![]);
        }
        let v = &w.app.graph.view;
        assert!(v.layout.settled(), "at rest a second after the drop");
        assert_eq!(v.layout.pos[ideas], dropped);
        assert!(w.node("Ideas").distance(at) < 1.0);
        // Once at rest, it asks for no more frames.
        w.pass(vec![]);
        w.pass(vec![]);
        assert!(!w.ctx.has_requested_repaint(), "frames asked for at rest: {:?}", w.ctx.repaint_causes());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn follows_a_new_note_without_starting_over() {
        let (mut w, dir) = Window::new("live");
        w.key(Key::G, Modifiers::COMMAND);
        let plan = w.app.graph.view.layout.pos[w.app.graph.view.graph.nodes.iter().position(|n| n.label == "Plan").unwrap()];
        std::fs::write(dir.join("Later.md"), "Back to [[Plan]].\n").unwrap();
        w.app.rescan();
        w.pass(vec![]);
        let v = &w.app.graph.view;
        assert_eq!(v.graph.nodes.len(), 3);
        assert_eq!(v.graph.edges.len(), 2);
        // Settled for checks, the old nodes move only a little to make room.
        let now = v.layout.pos[v.graph.nodes.iter().position(|n| n.label == "Plan").unwrap()];
        assert!((now[0] - plan[0]).abs() < 60.0 && (now[1] - plan[1]).abs() < 60.0, "{plan:?} → {now:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
