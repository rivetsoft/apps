//! The graph of a vault, as the Graph view draws it: one node per note (and per tag, when tags
//! are shown), one edge per pair of notes that link to each other, and where each node sits.
//! A link to a heading or a block counts toward its note. No interface here: the view is
//! `gui/graph.rs`.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::vault::Note;

/// What a node stands for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// A note, by its file.
    Note(PathBuf),
    /// A tag, in lower case, without its `#`.
    Tag(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub key: Key,
    /// What the view writes beside it: the note's title, or the tag with its `#`.
    pub label: String,
    /// The folder a note is in, inside the vault ("" for the top, and for tags).
    pub folder: String,
    /// How many edges it has.
    pub links: usize,
}

impl Node {
    /// The note's file, for a note.
    pub fn path(&self) -> Option<&Path> {
        match &self.key {
            Key::Note(p) => Some(p),
            Key::Tag(_) => None,
        }
    }

    pub fn is_tag(&self) -> bool {
        matches!(self.key, Key::Tag(_))
    }
}

/// A node's radius in the graph's own units: a little bigger the more links it has.
pub fn radius(links: usize) -> f32 {
    3.5 + (links as f32).sqrt().min(8.0) * 1.1
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Graph {
    pub nodes: Vec<Node>,
    /// Each edge once, the lower node first.
    pub edges: Vec<(usize, usize)>,
    /// Each node's neighbors.
    pub near: Vec<Vec<usize>>,
}

/// Which notes the graph shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    /// Tags as nodes of their own, linked to their notes.
    pub tags: bool,
    /// Notes with no links.
    pub orphans: bool,
    /// Notes in the templates folder.
    pub templates: bool,
    /// Daily notes (named for their date, in the daily notes folder).
    pub daily: bool,
    pub templates_folder: String,
    pub daily_folder: String,
    /// A note shown whatever the rest says (the open one, for its local graph).
    pub keep: Option<PathBuf>,
}

impl Default for Filter {
    fn default() -> Filter {
        Filter { tags: false, orphans: true, templates: false, daily: true, templates_folder: crate::templates::FOLDER.into(), daily_folder: "Daily".into(), keep: None }
    }
}

/// Whether a note (by its path inside the vault) is a daily note: named for a date, in the
/// daily notes folder ("" for the top of the vault).
pub fn is_daily(rel: &str, folder: &str) -> bool {
    let (dir, file) = rel.rsplit_once('/').unwrap_or(("", rel));
    let stem = file.trim_end_matches(".md").trim_end_matches(".markdown");
    dir == folder.trim_matches('/') && chrono::NaiveDate::parse_from_str(stem, "%Y-%m-%d").is_ok()
}

/// Links resolved by lookup rather than by searching every note, as `vault::resolve` does
/// (with the same answers), so a vault of thousands of notes builds its graph in milliseconds.
pub struct Index {
    path: HashMap<PathBuf, usize>,
    rel: HashMap<String, usize>,
    stem: HashMap<String, usize>,
    title: HashMap<String, usize>,
}

impl Index {
    pub fn new(notes: &[Note]) -> Index {
        let mut ix = Index { path: HashMap::new(), rel: HashMap::new(), stem: HashMap::new(), title: HashMap::new() };
        // The first note wins each name, as the first match does in vault::resolve.
        for (i, n) in notes.iter().enumerate() {
            ix.path.entry(n.path.clone()).or_insert(i);
            ix.rel.entry(n.rel.trim_end_matches(".md").to_lowercase()).or_insert(i);
            ix.stem.entry(n.path.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default()).or_insert(i);
            ix.title.entry(n.title.to_lowercase()).or_insert(i);
        }
        ix
    }

    /// The note a link names, seen from the note at `from`.
    pub fn resolve(&self, from: &Path, target: &str) -> Option<usize> {
        let t = target.trim().replace("%20", " ");
        let t = t.trim_end_matches(".md").trim_end_matches(".markdown");
        if t.is_empty() {
            return None;
        }
        if let Some(dir) = from.parent()
            && let Some(&i) = self.path.get(&dir.join(format!("{t}.md")))
        {
            return Some(i);
        }
        let low = t.to_lowercase();
        self.rel.get(&low).or_else(|| self.stem.get(&low)).or_else(|| self.title.get(&low)).copied()
    }
}

/// The graph of these notes, as the filter has it.
pub fn build(notes: &[Note], f: &Filter) -> Graph {
    let index = Index::new(notes);
    let shown = |n: &Note| f.keep.as_deref() == Some(n.path.as_path()) || ((f.templates || !crate::templates::is_template(&n.rel, &f.templates_folder)) && (f.daily || !is_daily(&n.rel, &f.daily_folder)));
    let mut slot: Vec<Option<usize>> = vec![None; notes.len()];
    let mut nodes = Vec::new();
    for (i, n) in notes.iter().enumerate().filter(|(_, n)| shown(n)) {
        slot[i] = Some(nodes.len());
        nodes.push(Node { key: Key::Note(n.path.clone()), label: n.title.clone(), folder: n.folder().to_string(), links: 0 });
    }
    let mut seen = HashSet::new();
    let mut edges = Vec::new();
    let mut tags: HashMap<String, usize> = HashMap::new();
    for (i, n) in notes.iter().enumerate() {
        let Some(a) = slot[i] else { continue };
        for l in &n.links {
            if let Some(b) = index.resolve(&n.path, &l.target).and_then(|j| slot[j])
                && a != b
                && seen.insert((a.min(b), a.max(b)))
            {
                edges.push((a.min(b), a.max(b)));
            }
        }
        if f.tags {
            for t in &n.tags {
                let k = t.to_lowercase();
                let b = *tags.entry(k.clone()).or_insert_with(|| {
                    nodes.push(Node { key: Key::Tag(k), label: format!("#{t}"), folder: String::new(), links: 0 });
                    nodes.len() - 1
                });
                if seen.insert((a, b)) {
                    edges.push((a, b));
                }
            }
        }
    }
    let keep = f.keep.clone().map(Key::Note);
    finish(nodes, edges, |_, n, links| f.orphans || links > 0 || keep.as_ref() == Some(&n.key))
}

/// The graph of these nodes and edges, keeping only the nodes `keep` accepts (given each one's
/// place in the list and number of links).
fn finish(mut nodes: Vec<Node>, edges: Vec<(usize, usize)>, keep: impl Fn(usize, &Node, usize) -> bool) -> Graph {
    let mut links = vec![0; nodes.len()];
    for &(a, b) in &edges {
        links[a] += 1;
        links[b] += 1;
    }
    let mut new = vec![usize::MAX; nodes.len()];
    let mut kept = Vec::with_capacity(nodes.len());
    for (i, mut n) in nodes.drain(..).enumerate() {
        if keep(i, &n, links[i]) {
            n.links = links[i];
            new[i] = kept.len();
            kept.push(n);
        }
    }
    let edges: Vec<(usize, usize)> = edges.into_iter().filter(|&(a, b)| new[a] != usize::MAX && new[b] != usize::MAX).map(|(a, b)| (new[a].min(new[b]), new[a].max(new[b]))).collect();
    let mut near = vec![Vec::new(); kept.len()];
    for &(a, b) in &edges {
        near[a].push(b);
        near[b].push(a);
    }
    Graph { nodes: kept, edges, near }
}

impl Graph {
    pub fn find(&self, key: &Key) -> Option<usize> {
        self.nodes.iter().position(|n| n.key == *key)
    }

    /// The node and what's within `depth` links of it.
    pub fn local(&self, center: usize, depth: usize) -> Graph {
        let mut dist = vec![usize::MAX; self.nodes.len()];
        let mut queue = VecDeque::from([center]);
        dist[center] = 0;
        while let Some(i) = queue.pop_front() {
            if dist[i] >= depth {
                continue;
            }
            for &j in &self.near[i] {
                if dist[j] == usize::MAX {
                    dist[j] = dist[i] + 1;
                    queue.push_back(j);
                }
            }
        }
        finish(self.nodes.clone(), self.edges.clone(), |i, _, _| dist[i] != usize::MAX)
    }

    /// Which nodes' names hold the words searched for (any case). Nothing searched: none.
    pub fn matching(&self, query: &str) -> Vec<bool> {
        let q = query.trim().to_lowercase();
        self.nodes.iter().map(|n| !q.is_empty() && n.label.to_lowercase().contains(&q)).collect()
    }

    /// Each note's top folder as a number (folders in order), for tinting by folder. Notes at the
    /// top of the vault and tags have none.
    pub fn folder_groups(&self) -> Vec<Option<usize>> {
        let top = |f: &str| f.split('/').next().unwrap_or("").to_string();
        let mut all: Vec<String> = self.nodes.iter().filter(|n| !n.is_tag()).map(|n| top(&n.folder)).filter(|f| !f.is_empty()).collect();
        all.sort_by_key(|f| f.to_lowercase());
        all.dedup();
        self.nodes.iter().map(|n| if n.is_tag() { None } else { all.iter().position(|f| *f == top(&n.folder)) }).collect()
    }
}

/// Below this the layout has settled and stops moving.
pub const ALPHA_MIN: f32 = 0.002;
/// How fast the layout cools each step: from hot to settled in about 200 steps.
const DECAY: f32 = 0.03;
/// How much of its speed a node keeps from one step to the next.
const KEEP: f32 = 0.6;
/// How long a link pulls toward, in the graph's units.
const LINK: f32 = 34.0;
/// How hard every node pushes every other away.
const CHARGE: f32 = -70.0;
/// The pull toward the middle, which keeps unlinked notes from drifting off.
const GRAVITY: f32 = 0.045;
/// Barnes-Hut's opening angle, squared: a group of nodes this far away pushes as one.
const THETA2: f32 = 0.81;
/// How warm a settled layout gets again when the graph changes: enough for the neighbors to make
/// room, not enough to move the rest.
pub const REHEAT: f32 = 0.25;
/// How warm a node being dragged keeps the layout: its neighbors ease after it, and once it stops
/// moving the layout is at rest again in about half a second.
pub const DRAG_HEAT: f32 = 0.1;
/// Steps a second of the view's time, whatever the frame rate.
pub const RATE: f32 = 240.0;
/// The longest a frame counts for: a frame after a pause doesn't catch up all at once.
const MAX_DT: f32 = 1.0 / 20.0;

/// Where each node is, worked out by a force-directed simulation: links pull like springs,
/// nodes push each other apart (Barnes-Hut, so a step is about n log n) and a weak pull keeps
/// it all near the middle. It runs a step at a time, so the view can spend a few milliseconds
/// of each frame on it and stay smooth while it settles.
#[derive(Clone, Debug)]
pub struct Layout {
    pub pos: Vec<[f32; 2]>,
    vel: Vec<[f32; 2]>,
    keys: Vec<Key>,
    labels: Vec<String>,
    edges: Vec<(usize, usize)>,
    links: Vec<usize>,
    /// How much the layout still moves: 1 when started, settled below ALPHA_MIN.
    pub alpha: f32,
    held: Option<usize>,
    /// Nodes put somewhere by hand: they stay there, and the rest move around them.
    pinned: Vec<bool>,
    /// Where each node put by hand was put, kept while it's out of the graph (another filter,
    /// the open note's graph), so it comes back to the same place.
    pins: HashMap<Key, [f32; 2]>,
    /// While a drag warms a layout that had settled: the nodes free to move (the dragged ones'
    /// neighbors), so the rest of the graph stays still. Empty: all of them.
    moving: Vec<bool>,
    /// Steps owed to the time gone by, not yet taken.
    owed: f32,
    /// Steps taken since it was last started or warmed again.
    pub steps: usize,
}

/// Where the n-th new node starts: a sunflower spiral, so none start on top of another.
fn spiral(i: usize) -> [f32; 2] {
    let r = 12.0 * (0.5 + i as f32).sqrt();
    let a = i as f32 * std::f32::consts::PI * (3.0 - 5f32.sqrt());
    [r * a.cos(), r * a.sin()]
}

impl Layout {
    pub fn new(g: &Graph) -> Layout {
        Layout {
            pos: (0..g.nodes.len()).map(spiral).collect(),
            vel: vec![[0.0; 2]; g.nodes.len()],
            keys: g.nodes.iter().map(|n| n.key.clone()).collect(),
            labels: g.nodes.iter().map(|n| n.label.clone()).collect(),
            edges: g.edges.clone(),
            links: g.nodes.iter().map(|n| n.links).collect(),
            alpha: 1.0,
            held: None,
            pinned: vec![false; g.nodes.len()],
            pins: HashMap::new(),
            moving: Vec::new(),
            owed: 0.0,
            steps: 0,
        }
    }

    /// Takes on a changed graph without starting over: nodes that were there keep their places,
    /// a renamed note keeps its old one, and a new node starts among its neighbors. The layout
    /// warms only a little, so the rest stays where it was.
    pub fn adopt(&mut self, g: &Graph) {
        let keys: Vec<Key> = g.nodes.iter().map(|n| n.key.clone()).collect();
        if keys == self.keys && g.edges == self.edges {
            self.labels = g.nodes.iter().map(|n| n.label.clone()).collect();
            return;
        }
        let old: HashMap<&Key, usize> = self.keys.iter().enumerate().map(|(i, k)| (k, i)).collect();
        let n = g.nodes.len();
        let mut pos = vec![[0.0f32; 2]; n];
        let mut vel = vec![[0.0f32; 2]; n];
        let mut placed = vec![false; n];
        for (i, k) in keys.iter().enumerate() {
            if let Some(&o) = old.get(k) {
                (pos[i], vel[i], placed[i]) = (self.pos[o], self.vel[o], true);
            }
        }
        let kept = placed.iter().filter(|p| **p).count();
        // A note renamed or moved is a node gone and one come: the new one takes the old one's
        // place when they share a title or a file name, or when it's the only one of each.
        let now: HashSet<&Key> = keys.iter().collect();
        let mut gone: Vec<usize> = (0..self.keys.len()).filter(|&o| matches!(self.keys[o], Key::Note(_)) && !now.contains(&self.keys[o])).collect();
        let fresh: Vec<usize> = (0..n).filter(|&i| !placed[i] && !g.nodes[i].is_tag()).collect();
        let stem = |k: &Key| match k {
            Key::Note(p) => p.file_stem().map(|s| s.to_string_lossy().to_lowercase()),
            Key::Tag(_) => None,
        };
        for &i in &fresh {
            let same = gone.iter().position(|&o| self.labels[o] == g.nodes[i].label || stem(&self.keys[o]) == stem(&keys[i]));
            let same = same.or_else(|| (fresh.len() == 1 && gone.len() == 1).then_some(0));
            if let Some(j) = same {
                let o = gone.remove(j);
                (pos[i], vel[i], placed[i]) = (self.pos[o], self.vel[o], true);
                if let Some(p) = self.pins.remove(&self.keys[o]) {
                    self.pins.insert(keys[i].clone(), p);
                }
            }
        }
        // Nodes put somewhere by hand go back there, however long they were away.
        let mut pinned = vec![false; n];
        for (i, k) in keys.iter().enumerate() {
            if let Some(&p) = self.pins.get(k) {
                (pos[i], vel[i], pinned[i], placed[i]) = (p, [0.0; 2], true, true);
            }
        }
        // The rest start among the neighbors already placed, a little out from them.
        let mut outer = self.pos.len();
        for i in 0..n {
            if placed[i] {
                continue;
            }
            let around: Vec<[f32; 2]> = g.near[i].iter().filter(|&&j| placed[j]).map(|&j| pos[j]).collect();
            pos[i] = if around.is_empty() {
                outer += 1;
                spiral(outer)
            } else {
                let [x, y] = around.iter().fold([0.0, 0.0], |s, p| [s[0] + p[0], s[1] + p[1]]);
                let k = around.len() as f32;
                let a = i as f32 * 2.399_963;
                [x / k + LINK * 0.5 * a.cos(), y / k + LINK * 0.5 * a.sin()]
            };
            placed[i] = true;
        }
        self.held = self.held.and_then(|h| keys.iter().position(|k| *k == self.keys[h]));
        self.pos = pos;
        self.vel = vel;
        self.pinned = pinned;
        self.moving.clear();
        self.keys = keys;
        self.labels = g.nodes.iter().map(|n| n.label.clone()).collect();
        self.edges = g.edges.clone();
        self.links = g.nodes.iter().map(|n| n.links).collect();
        self.alpha = if kept == 0 { 1.0 } else { self.alpha.max(REHEAT) };
        self.steps = 0;
    }

    pub fn settled(&self) -> bool {
        self.alpha < ALPHA_MIN
    }

    /// A node held under the pointer, at this place; the rest move around it. Moving it warms
    /// the layout a little, so its neighbors ease after it; holding it still lets it cool.
    pub fn hold(&mut self, i: usize, at: [f32; 2]) {
        if i >= self.pos.len() {
            return;
        }
        if self.pos[i] != at {
            // A layout cooler than a drag warms only around the node; a hotter one is still
            // finding its shape, and all of it moves.
            if self.alpha < DRAG_HEAT || !self.moving.is_empty() {
                if self.moving.is_empty() {
                    self.moving = vec![false; self.pos.len()];
                }
                for &(a, b) in &self.edges {
                    if a == i || b == i {
                        (self.moving[a], self.moving[b]) = (true, true);
                    }
                }
            }
            self.alpha = self.alpha.max(DRAG_HEAT);
        }
        self.held = Some(i);
        self.pinned[i] = true;
        self.pins.insert(self.keys[i].clone(), at);
        self.pos[i] = at;
        self.vel[i] = [0.0; 2];
    }

    /// Lets go of the held node: it stays pinned where it was put, and the layout settles.
    pub fn release(&mut self) {
        self.held = None;
    }

    /// Whether a node stays where it was put by hand.
    #[cfg(test)]
    pub fn pinned(&self, i: usize) -> bool {
        self.pinned.get(i).copied().unwrap_or(false)
    }

    /// How much the nodes moved in the last step: the mean of each one's distance squared.
    #[cfg(test)]
    pub fn energy(&self) -> f32 {
        if self.vel.is_empty() {
            return 0.0;
        }
        self.vel.iter().map(|v| v[0] * v[0] + v[1] * v[1]).sum::<f32>() / self.vel.len() as f32
    }

    /// One step of the simulation.
    pub fn step(&mut self) {
        let n = self.pos.len();
        if n == 0 {
            self.alpha = 0.0;
            return;
        }
        self.alpha *= 1.0 - DECAY;
        let alpha = self.alpha;
        // Links pull their ends toward LINK apart; the end with fewer links moves more.
        for &(s, t) in &self.edges {
            let (ls, lt) = (self.links[s].max(1) as f32, self.links[t].max(1) as f32);
            let mut dx = self.pos[t][0] + self.vel[t][0] - self.pos[s][0] - self.vel[s][0];
            let mut dy = self.pos[t][1] + self.vel[t][1] - self.pos[s][1] - self.vel[s][1];
            if dx == 0.0 && dy == 0.0 {
                dx = 1e-3 * ((s + t) % 7) as f32 + 1e-3;
            }
            let l = (dx * dx + dy * dy).sqrt();
            let k = (l - LINK) / l * alpha / ls.min(lt);
            (dx, dy) = (dx * k, dy * k);
            let bias = ls / (ls + lt);
            self.vel[t][0] -= dx * bias;
            self.vel[t][1] -= dy * bias;
            self.vel[s][0] += dx * (1.0 - bias);
            self.vel[s][1] += dy * (1.0 - bias);
        }
        // Every node pushes the others away.
        let tree = Quad::build(&self.pos);
        for i in 0..n {
            let [vx, vy] = tree.push(i as u32, self.pos[i], CHARGE * alpha);
            self.vel[i][0] += vx - self.pos[i][0] * GRAVITY * alpha;
            self.vel[i][1] += vy - self.pos[i][1] * GRAVITY * alpha;
        }
        for i in 0..n {
            if self.pinned[i] || self.moving.get(i) == Some(&false) {
                self.vel[i] = [0.0; 2];
                continue;
            }
            self.vel[i][0] *= KEEP;
            self.vel[i][1] *= KEEP;
            self.pos[i][0] += self.vel[i][0];
            self.pos[i][1] += self.vel[i][1];
        }
        self.steps += 1;
        if self.settled() {
            self.moving.clear();
        }
    }

    /// Steps until settled or the time is up (a frame's share). Returns how many it took.
    #[cfg(test)]
    pub fn run(&mut self, budget: Duration) -> usize {
        let start = Instant::now();
        let mut k = 0;
        while !self.settled() && (k == 0 || start.elapsed() < budget) {
            self.step();
            k += 1;
        }
        k
    }

    /// Steps for `dt` seconds of the view's time (at RATE steps a second, whatever the frame
    /// rate), until settled or the time is up (a frame's share). Steps the frame had no time for
    /// are dropped rather than caught up later. Returns how many it took.
    pub fn advance(&mut self, dt: f32, budget: Duration) -> usize {
        if self.settled() {
            self.owed = 0.0;
            return 0;
        }
        self.owed += dt.clamp(0.0, MAX_DT) * RATE;
        let start = Instant::now();
        let mut k = 0;
        while self.owed >= 1.0 && !self.settled() && (k == 0 || start.elapsed() < budget) {
            self.step();
            self.owed -= 1.0;
            k += 1;
        }
        self.owed = self.owed.min(1.0);
        k
    }

    /// Steps until settled (for pictures and checks).
    pub fn settle(&mut self) {
        let mut k = 0;
        while !self.settled() && k < 5000 {
            self.step();
            k += 1;
        }
    }

    /// The corners of the box round every node: least, then most.
    pub fn bounds(&self) -> Option<([f32; 2], [f32; 2])> {
        let mut it = self.pos.iter();
        let first = *it.next()?;
        Some(it.fold((first, first), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])])))
    }
}

/// A quadtree of the nodes, each square knowing how many nodes are in it and their middle, for
/// pushing a node away from a far group as from one heavy node.
struct Quad {
    cells: Vec<Cell>,
}

#[derive(Clone, Copy)]
struct Cell {
    x0: f32,
    y0: f32,
    size: f32,
    /// How many nodes, and the sum of their places.
    mass: f32,
    sx: f32,
    sy: f32,
    /// The node in a square of one, or SPLIT for a square divided in four.
    body: u32,
    /// The four quarters (0: not made; the root is never a quarter).
    kids: [u32; 4],
}

const EMPTY: u32 = u32::MAX;
const SPLIT: u32 = u32::MAX - 1;

impl Quad {
    fn build(pos: &[[f32; 2]]) -> Quad {
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in pos {
            lo = [lo[0].min(p[0]), lo[1].min(p[1])];
            hi = [hi[0].max(p[0]), hi[1].max(p[1])];
        }
        let size = (hi[0] - lo[0]).max(hi[1] - lo[1]) + 1.0;
        let mut q = Quad { cells: Vec::with_capacity(pos.len() * 2) };
        q.cells.push(Cell { x0: lo[0], y0: lo[1], size, mass: 0.0, sx: 0.0, sy: 0.0, body: EMPTY, kids: [0; 4] });
        for b in 0..pos.len() {
            q.insert(pos, b as u32);
        }
        q
    }

    fn quarter(&mut self, c: usize, p: [f32; 2]) -> usize {
        let cell = self.cells[c];
        let h = cell.size / 2.0;
        let (right, down) = (p[0] >= cell.x0 + h, p[1] >= cell.y0 + h);
        let q = usize::from(right) + 2 * usize::from(down);
        if cell.kids[q] == 0 {
            let x0 = if right { cell.x0 + h } else { cell.x0 };
            let y0 = if down { cell.y0 + h } else { cell.y0 };
            self.cells.push(Cell { x0, y0, size: h, mass: 0.0, sx: 0.0, sy: 0.0, body: EMPTY, kids: [0; 4] });
            self.cells[c].kids[q] = (self.cells.len() - 1) as u32;
        }
        self.cells[c].kids[q] as usize
    }

    fn insert(&mut self, pos: &[[f32; 2]], b: u32) {
        let p = pos[b as usize];
        let mut c = 0;
        for depth in 0.. {
            let cell = &mut self.cells[c];
            cell.mass += 1.0;
            cell.sx += p[0];
            cell.sy += p[1];
            if cell.body == EMPTY {
                cell.body = b;
                return;
            }
            if cell.body != SPLIT {
                // Nodes this close together share a square: it pushes as their sum.
                if depth >= 24 {
                    return;
                }
                let o = cell.body;
                cell.body = SPLIT;
                let op = pos[o as usize];
                let k = self.quarter(c, op);
                let kid = &mut self.cells[k];
                (kid.mass, kid.sx, kid.sy, kid.body) = (1.0, op[0], op[1], o);
            }
            c = self.quarter(c, p);
        }
    }

    /// How much the others push node `i` at `p` (a speed to add), with this strength.
    fn push(&self, i: u32, p: [f32; 2], strength: f32) -> [f32; 2] {
        let mut v = [0.0f32; 2];
        let mut stack = [0u32; 128];
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let cell = &self.cells[stack[top] as usize];
            let (mut m, mut sx, mut sy) = (cell.mass, cell.sx, cell.sy);
            if cell.body == i {
                (m, sx, sy) = (m - 1.0, sx - p[0], sy - p[1]);
            }
            if m <= 0.0 {
                continue;
            }
            let (dx, dy) = (sx / m - p[0], sy / m - p[1]);
            let d2 = dx * dx + dy * dy;
            if cell.body == SPLIT && cell.size * cell.size >= THETA2 * d2 {
                for &k in cell.kids.iter().filter(|k| **k != 0) {
                    if top < stack.len() {
                        stack[top] = k;
                        top += 1;
                    }
                }
                continue;
            }
            let w = strength * m / d2.max(1.0);
            v[0] += dx * w;
            v[1] += dy * w;
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::Link;

    fn note(rel: &str, title: &str, links: &[&str], tags: &[&str]) -> Note {
        let path = PathBuf::from("/v").join(rel);
        let links = links
            .iter()
            .map(|l| {
                let (target, section) = match l.split_once('#') {
                    Some((t, s)) => (t.to_string(), Some(s.to_string())),
                    None => (l.to_string(), None),
                };
                Link { target, section, context: String::new(), range: 0..0 }
            })
            .collect();
        Note { path, rel: rel.into(), title: title.into(), tags: tags.iter().map(|t| t.to_string()).collect(), modified: None, snippet: String::new(), links, tasks: Vec::new(), ids: Vec::new() }
    }

    fn labels(g: &Graph) -> Vec<&str> {
        g.nodes.iter().map(|n| n.label.as_str()).collect()
    }

    fn edges(g: &Graph) -> Vec<(&str, &str)> {
        let mut e: Vec<(&str, &str)> = g.edges.iter().map(|&(a, b)| (g.nodes[a].label.as_str(), g.nodes[b].label.as_str())).collect();
        e.sort();
        e
    }

    fn vault() -> Vec<Note> {
        vec![
            note("A.md", "A", &["B", "B", "C#Plans", "Gone", "A"], &["work"]),
            note("B.md", "B", &["A"], &["work", "Ideas"]),
            note("C.md", "C", &[], &[]),
            note("D.md", "D", &["A#^q1"], &[]),
            note("Projects/Plan.md", "The plan", &["projects/plan"], &[]),
            note("E.md", "E", &["Projects/Plan"], &[]),
            note("Lonely.md", "Lonely", &["Not made yet"], &["ideas"]),
            note("Templates/Meeting.md", "Meeting", &["A"], &[]),
            note("Daily/2026-12-14.md", "2026-12-14", &["B"], &[]),
        ]
    }

    #[test]
    fn edges_from_links_block_links_and_heading_links() {
        let g = build(&vault(), &Filter::default());
        // One edge per pair, whichever way and however often they link; a link to a heading or
        // a block counts toward its note; a link to itself or to no note adds none.
        assert_eq!(edges(&g), [("A", "B"), ("A", "C"), ("A", "D"), ("B", "2026-12-14"), ("The plan", "E")]);
        assert_eq!(g.nodes[g.find(&Key::Note("/v/A.md".into())).unwrap()].links, 3);
        let a = g.find(&Key::Note("/v/A.md".into())).unwrap();
        let mut near: Vec<&str> = g.near[a].iter().map(|&j| g.nodes[j].label.as_str()).collect();
        near.sort();
        assert_eq!(near, ["B", "C", "D"]);
        // Templates are left out; daily notes and orphans are in.
        assert!(!labels(&g).contains(&"Meeting"));
        assert!(labels(&g).contains(&"Lonely") && labels(&g).contains(&"2026-12-14"));
        assert!(radius(3) > radius(0) && radius(400) <= radius(0) + 9.0);
    }

    #[test]
    fn tags_as_nodes_on_and_off() {
        let off = build(&vault(), &Filter::default());
        assert!(off.nodes.iter().all(|n| !n.is_tag()));
        let on = build(&vault(), &Filter { tags: true, ..Filter::default() });
        // One node per tag whatever its case, linked to each note that has it.
        let tags: Vec<&str> = on.nodes.iter().filter(|n| n.is_tag()).map(|n| n.label.as_str()).collect();
        assert_eq!(tags, ["#work", "#Ideas"]);
        let e = edges(&on);
        for pair in [("A", "#work"), ("B", "#work"), ("B", "#Ideas"), ("Lonely", "#Ideas")] {
            assert!(e.contains(&pair), "{pair:?} in {e:?}");
        }
        // A note with only a tag isn't an orphan any more.
        let no_orphans = build(&vault(), &Filter { tags: true, orphans: false, ..Filter::default() });
        assert!(labels(&no_orphans).contains(&"Lonely"));
    }

    #[test]
    fn filters() {
        let notes = vault();
        let g = build(&notes, &Filter { orphans: false, ..Filter::default() });
        assert!(!labels(&g).contains(&"Lonely"));
        assert!(g.edges.iter().all(|&(a, b)| a < g.nodes.len() && b < g.nodes.len()));
        let g = build(&notes, &Filter { templates: true, ..Filter::default() });
        assert!(edges(&g).contains(&("A", "Meeting")));
        let g = build(&notes, &Filter { daily: false, ..Filter::default() });
        assert!(!labels(&g).contains(&"2026-12-14"));
        // The open note stays, even when the filters would leave it out.
        let g = build(&notes, &Filter { orphans: false, keep: Some("/v/Lonely.md".into()), ..Filter::default() });
        assert!(labels(&g).contains(&"Lonely"));
        let g = build(&notes, &Filter { keep: Some("/v/Templates/Meeting.md".into()), ..Filter::default() });
        assert!(labels(&g).contains(&"Meeting"));
        assert!(is_daily("Daily/2026-12-14.md", "Daily") && is_daily("2026-12-14.md", "") && !is_daily("Daily/Plans.md", "Daily") && !is_daily("Other/2026-12-14.md", "Daily"));
    }

    #[test]
    fn local_graph_and_search() {
        let g = build(&vault(), &Filter::default());
        let d = g.find(&Key::Note("/v/D.md".into())).unwrap();
        let one = g.local(d, 1);
        assert_eq!(edges(&one), [("A", "D")]);
        let two = g.local(d, 2);
        let mut l = labels(&two);
        l.sort();
        assert_eq!(l, ["A", "B", "C", "D"]);
        assert_eq!(g.matching("pla").iter().filter(|m| **m).count(), 1);
        assert!(g.matching("  ").iter().all(|m| !m));
        let groups = g.folder_groups();
        let plan = g.find(&Key::Note("/v/Projects/Plan.md".into())).unwrap();
        let daily = g.find(&Key::Note("/v/Daily/2026-12-14.md".into())).unwrap();
        assert_eq!((groups[daily], groups[plan], groups[d]), (Some(0), Some(1), None));
    }

    #[test]
    fn resolves_as_the_vault_does() {
        let notes = vec![note("Plan.md", "Top plan", &[], &[]), note("Projects/Plan.md", "Plan", &[], &[]), note("Projects/Rivet.md", "Rivet", &[], &[]), note("Reading/Books.md", "My books", &[], &[]), note("Reading/Old.markdown", "Old", &[], &[])];
        let ix = Index::new(&notes);
        for from in ["/v/Projects/Rivet.md", "/v/Reading/Books.md", "/v"] {
            for t in ["Plan", "plan", "Projects/Plan", "projects/plan.md", "Books", "my books", "Top%20plan", "Old", "Nope", "", "Rivet.md"] {
                let want = crate::vault::resolve(&notes, Path::new(from), t).map(|n| n.path.clone());
                assert_eq!(ix.resolve(Path::new(from), t).map(|i| notes[i].path.clone()), want, "{t} from {from}");
            }
        }
    }

    #[test]
    fn a_changed_graph_keeps_its_layout() {
        let mut notes = vault();
        let g = build(&notes, &Filter::default());
        let mut l = Layout::new(&g);
        l.settle();
        let before = l.clone();
        // Scanned again with nothing changed: nothing moves and it stays settled.
        l.adopt(&build(&notes, &Filter::default()));
        assert!(l.settled() && l.pos == before.pos);
        // A new note linking to C starts beside C, and the rest stay where they were.
        notes.push(note("F.md", "F", &["C"], &[]));
        let g2 = build(&notes, &Filter::default());
        l.adopt(&g2);
        assert!(l.alpha <= REHEAT + 1e-6);
        let at = |l: &Layout, g: &Graph, p: &str| l.pos[g.find(&Key::Note(PathBuf::from(p))).unwrap()];
        for p in ["/v/A.md", "/v/B.md", "/v/E.md"] {
            assert_eq!(at(&l, &g2, p), at(&before, &g, p));
        }
        let (f, c) = (at(&l, &g2, "/v/F.md"), at(&l, &g2, "/v/C.md"));
        assert!(((f[0] - c[0]).powi(2) + (f[1] - c[1]).powi(2)).sqrt() <= LINK);
        l.settle();
        // Renamed: the note keeps its place.
        let was = at(&l, &g2, "/v/C.md");
        let i = notes.iter().position(|n| n.rel == "C.md").unwrap();
        notes[i] = note("Renamed.md", "Renamed", &[], &[]);
        for n in &mut notes {
            for l in &mut n.links {
                if l.target == "C" {
                    l.target = "Renamed".into();
                }
            }
        }
        let g3 = build(&notes, &Filter::default());
        l.adopt(&g3);
        assert_eq!(at(&l, &g3, "/v/Renamed.md"), was);
        // Deleted: the rest keep their places.
        let kept = at(&l, &g3, "/v/A.md");
        notes.retain(|n| n.rel != "E.md");
        let g4 = build(&notes, &Filter::default());
        l.adopt(&g4);
        assert_eq!(at(&l, &g4, "/v/A.md"), kept);
        // A node held under the pointer stays there while the rest move.
        l.hold(0, [500.0, 500.0]);
        for _ in 0..20 {
            l.step();
        }
        assert_eq!(l.pos[0], [500.0, 500.0]);
        assert!(!l.settled());
        l.release();
        l.settle();
        assert!(l.settled());
    }

    /// A vault of 2,000 notes in 20 folders, linked as real vaults are: most notes link to a few
    /// others, a few hubs are linked from many, and some notes link to nothing.
    fn big_vault() -> Vec<Note> {
        let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
        let mut rand = move |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        let n = 2000;
        (0..n)
            .map(|i| {
                let k = if i % 9 == 0 { 0 } else { 1 + rand(5) };
                let targets: Vec<String> = (0..k).map(|_| if rand(4) == 0 { format!("Note {}", rand(20)) } else { format!("Note {}", rand(n)) }).collect();
                let refs: Vec<&str> = targets.iter().map(String::as_str).collect();
                let folder = format!("Folder {}", i % 20);
                note(&format!("{folder}/Note {i}.md"), &format!("Note {i}"), &refs, &[["work", "ideas", "people", "reading"][i % 4]])
            })
            .collect()
    }

    /// Drags node `i` from where it is by `by` over `frames` frames of `dt` seconds, then lets go.
    fn drag(l: &mut Layout, i: usize, by: [f32; 2], frames: usize, dt: f32) -> [f32; 2] {
        let from = l.pos[i];
        for f in 1..=frames {
            let t = f as f32 / frames as f32;
            l.hold(i, [from[0] + by[0] * t, from[1] + by[1] * t]);
            l.advance(dt, Duration::from_secs(1));
        }
        l.release();
        l.pos[i]
    }

    /// Frames of `dt` until the layout is at rest (at most 10 seconds' worth).
    fn frames_to_rest(l: &mut Layout, dt: f32) -> usize {
        let mut frames = 0;
        while !l.settled() && (frames as f32) * dt < 10.0 {
            l.advance(dt, Duration::from_secs(1));
            frames += 1;
        }
        frames
    }

    #[test]
    fn a_dropped_node_stays_put_and_the_rest_come_to_rest_within_a_second() {
        for (name, notes) in [("small", vault()), ("2,000 notes", big_vault())] {
            let g = build(&notes, &Filter::default());
            let mut l = Layout::new(&g);
            l.settle();
            let i = (0..g.nodes.len()).max_by_key(|&i| g.nodes[i].links).unwrap();
            let start = l.pos.clone();
            let dropped = drag(&mut l, i, [60.0, -40.0], 30, 1.0 / 60.0);
            let before = l.pos.clone();
            let frames = frames_to_rest(&mut l, 1.0 / 60.0);
            eprintln!("{name}: at rest {frames} frames after the drop");
            assert!(frames <= 60, "{name}: at rest after {frames} frames");
            assert!(l.energy() < 0.01, "{name}: still moving {} a step", l.energy());
            // Nothing is flung once it's let go: the rest only ease into place.
            let eased = before.iter().zip(&l.pos).map(|(a, b)| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()).fold(0.0, f32::max);
            eprintln!("{name}: the most a node moved after the drop: {eased}");
            assert!(eased < LINK / 2.0, "{name}: a node moved {eased} after the drop");
            assert_eq!(l.pos[i], dropped, "{name}: the dropped node stays where it was put");
            assert!(l.pinned(i));
            // Only its neighbors moved: the rest of the graph stayed where it was.
            for j in (0..g.nodes.len()).filter(|&j| j != i && !g.near[i].contains(&j)) {
                assert_eq!(l.pos[j], start[j], "{name}: {} moved", g.nodes[j].label);
            }
            // At rest, nothing moves however long the view stays open.
            let rest = l.pos.clone();
            for _ in 0..300 {
                assert_eq!(l.advance(1.0 / 60.0, Duration::from_secs(1)), 0);
            }
            assert_eq!(l.pos, rest, "{name}: moved at rest");
            // Moving it again later only warms the layout a little, and it settles as quickly.
            l.hold(i, [dropped[0] + 5.0, dropped[1]]);
            assert!(l.alpha <= DRAG_HEAT + 1e-6);
            l.release();
            assert!(frames_to_rest(&mut l, 1.0 / 60.0) <= 60);
        }
    }

    #[test]
    fn a_node_held_still_lets_the_layout_cool() {
        let g = build(&vault(), &Filter::default());
        let mut l = Layout::new(&g);
        l.settle();
        let at = [l.pos[0][0] + 30.0, l.pos[0][1]];
        let mut frames = 0;
        while frames == 0 || (!l.settled() && frames < 600) {
            l.hold(0, at);
            l.advance(1.0 / 60.0, Duration::from_secs(1));
            frames += 1;
        }
        assert!(frames <= 60, "at rest after {frames} frames with the node held still");
        assert_eq!(l.pos[0], at);
    }

    #[test]
    fn settles_the_same_at_any_frame_rate() {
        let g = build(&big_vault(), &Filter::default());
        let mut l = Layout::new(&g);
        l.settle();
        drag(&mut l, 5, [50.0, 50.0], 20, 1.0 / 60.0);
        let mut rates = Vec::new();
        for fps in [30.0f32, 60.0, 144.0, 240.0] {
            let mut m = l.clone();
            let frames = frames_to_rest(&mut m, 1.0 / fps);
            rates.push((fps, frames as f32 / fps, m.steps, m.pos));
        }
        let (_, _, steps, pos) = &rates[0];
        for (fps, secs, s, p) in &rates {
            assert!(*secs <= 1.0, "{secs} seconds to rest at {fps} frames a second");
            assert_eq!(s, steps, "steps at {fps} frames a second");
            assert_eq!(p, pos, "where it came to rest at {fps} frames a second");
        }
        // A frame after a long pause doesn't make it jump.
        let mut m = l.clone();
        assert!(m.advance(5.0, Duration::from_secs(1)) <= (RATE * MAX_DT) as usize);
    }

    #[test]
    fn a_pinned_node_comes_back_to_its_place() {
        let mut notes = vault();
        let all = build(&notes, &Filter::default());
        let mut l = Layout::new(&all);
        l.settle();
        let key = Key::Note("/v/Lonely.md".into());
        let spot = [140.0, -90.0];
        l.hold(all.find(&key).unwrap(), spot);
        l.release();
        l.settle();
        // Out of the graph: the open note's graph, then a filter that hides notes without links.
        let d = all.find(&Key::Note("/v/D.md".into())).unwrap();
        let local = all.local(d, 1);
        assert!(local.find(&key).is_none());
        l.adopt(&local);
        l.settle();
        let linked = build(&notes, &Filter { orphans: false, ..Filter::default() });
        assert!(linked.find(&key).is_none());
        l.adopt(&linked);
        l.settle();
        // Back in the whole graph, it's where it was put, and still pinned there.
        l.adopt(&all);
        let i = all.find(&key).unwrap();
        assert_eq!(l.pos[i], spot);
        assert!(l.pinned(i));
        l.settle();
        assert_eq!(l.pos[i], spot);
        // Renamed, it keeps its place and its pin, away and back again.
        let at = notes.iter().position(|n| n.rel == "Lonely.md").unwrap();
        notes[at] = note("Alone.md", "Lonely", &["Not made yet"], &["ideas"]);
        let renamed = build(&notes, &Filter::default());
        l.adopt(&renamed);
        l.adopt(&local);
        l.adopt(&renamed);
        let j = renamed.find(&Key::Note("/v/Alone.md".into())).unwrap();
        assert_eq!(l.pos[j], spot);
        assert!(l.pinned(j));
    }

    /// The Graph view spends at most this much of a frame on the layout.
    const FRAME_SHARE: Duration = Duration::from_millis(4);

    #[test]
    fn a_vault_of_two_thousand_notes_settles_quickly() {
        let notes = big_vault();
        let t = Instant::now();
        let g = build(&notes, &Filter { tags: true, ..Filter::default() });
        let built = t.elapsed();
        assert_eq!(g.nodes.iter().filter(|n| !n.is_tag()).count(), 2000);
        assert!(g.edges.len() > 5000, "{} edges", g.edges.len());
        let mut l = Layout::new(&g);
        let t = Instant::now();
        let mut frames = 0;
        while !l.settled() && frames < 10_000 {
            l.run(FRAME_SHARE);
            frames += 1;
        }
        let took = t.elapsed();
        let per_step = took / l.steps as u32;
        eprintln!("2,000 notes: {} nodes, {} edges; graph built in {built:?}; settled in {} steps over {frames} frames of at most {FRAME_SHARE:?} ({took:?}, {per_step:?} a step)", g.nodes.len(), g.edges.len(), l.steps);
        // Settled in about 200 steps, whatever the machine.
        assert!(l.steps <= 210, "{} steps", l.steps);
        // Each step fits in a frame at 60 frames a second, even in a test build.
        assert!(per_step < Duration::from_millis(16), "{per_step:?} a step");
        assert!(built < Duration::from_millis(500), "built in {built:?}");
        assert!(l.pos.iter().all(|p| p[0].is_finite() && p[1].is_finite()));
        // Linked notes end up closer together than notes picked at random.
        let d = |a: usize, b: usize| ((l.pos[a][0] - l.pos[b][0]).powi(2) + (l.pos[a][1] - l.pos[b][1]).powi(2)).sqrt();
        let linked = g.edges.iter().map(|&(a, b)| d(a, b)).sum::<f32>() / g.edges.len() as f32;
        let any = (0..2000).map(|i| d(i, (i * 7919 + 13) % g.nodes.len())).sum::<f32>() / 2000.0;
        assert!(linked * 2.0 < any, "linked {linked}, any {any}");
    }
}
