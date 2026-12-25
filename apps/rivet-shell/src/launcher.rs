//! The launcher: a search field over the apps, as a grid of icons or a list (Settings,
//! Launcher), with sums answered as they're typed. On its own so it can grow (files, commands,
//! plugins' results…): each kind of result is found from the query, then drawn by the view.

use eframe::egui::{self, Align2, Color32, Key, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::quick;
use rivet_look::search::SearchBox;
use rivet_look::theme::r_md;
use rivet_xdg::launch::DesktopApp;

use crate::config::{LaunchSize, LaunchView, Settings};
use crate::ui::{Act, Kit, Model, calc, calc_text, find_app, hover_fill, ui_font};

/// The launcher's size on a screen.
pub fn size(s: &Settings, full: Rect) -> Vec2 {
    let (w, h) = match (s.launch_view, s.launch_size) {
        (LaunchView::Grid, LaunchSize::Small) => (500.0, 400.0),
        (LaunchView::Grid, LaunchSize::Medium) => (620.0, 480.0),
        (LaunchView::Grid, LaunchSize::Large) => (800.0, 600.0),
        (LaunchView::List, LaunchSize::Small) => (400.0, 400.0),
        (LaunchView::List, LaunchSize::Medium) => (480.0, 480.0),
        (LaunchView::List, LaunchSize::Large) => (580.0, 600.0),
    };
    // A grid as wide as the columns asked for take, each a tile (the icon over its name) with
    // the room between, inside the card's padding.
    let w = if s.launch_view == LaunchView::Grid && s.launch_cols > 0 { s.launch_cols as f32 * (s.launch_icon.clamp(24, 64) as f32 + 56.0 + 6.0) - 6.0 + 14.0 * 2.0 + 0.5 } else { w };
    let tallest = full.height() - 120.0;
    let h = f32::min(h, tallest);
    // As tall as whole rows take (no strip left under the last one): the card's padding, the
    // search field and the room under it, then the rows.
    const CHROME: f32 = 14.0 * 2.0 + 60.0;
    let (pitch, gap) = pitch(s);
    // The favourites' row with the line under it, and the directions.
    let extra = if s.launch_favorites { s.launch_icon.clamp(24, 64) as f32 + 50.0 + FAV_GAP + 4.0 + FOOT + 8.0 } else { 0.0 };
    let fit = |h: f32| ((h - CHROME - extra + gap) / pitch).floor().max(1.0);
    // The rows asked for, as far as the screen has room; else as many as the size holds.
    let rows = if s.launch_rows > 0 { (s.launch_rows as f32).min(fit(tallest)) } else { fit(h) };
    Vec2::new(f32::min(w, full.width() - 40.0), CHROME + extra + rows * pitch - gap)
}

/// How far apart rows start, and the room between them.
fn pitch(s: &Settings) -> (f32, f32) {
    let icon = s.launch_icon.clamp(24, 64) as f32;
    if s.launch_view == LaunchView::List { (list_icon(icon) + 14.0 + 2.0, 2.0) } else { (icon + 50.0 + 6.0, 6.0) }
}

/// The panel the launcher opens from when it's opened by a key (the first on this screen):
/// the panel, its edge and how far from it to open, whether it joins the panel, and where
/// along it (the end the panel's Apps button is at, else the middle: NaN).
pub fn home(s: &Settings, output: &str) -> Option<(usize, (crate::config::Edge, f32), bool, f32)> {
    home_for(s, output, "launcher")
}

/// `home` for any item: the first panel on this screen that has it (else the first panel),
/// and the end it's at.
pub fn home_for(s: &Settings, output: &str, item: &str) -> Option<(usize, (crate::config::Edge, f32), bool, f32)> {
    let idx = s.panels.iter().position(|p| p.on(output) && p.has(item)).or_else(|| s.panels.iter().position(|p| p.on(output)))?;
    let c = &s.panels[idx];
    let look = s.panel_look(idx);
    let reach = crate::panels::reach(&s.panels, idx, output);
    // As the panel's own popups open (bar.rs).
    let from = if look.attach { reach - c.gap() } else { reach + 4.0 };
    let at = match c.zones.iter().position(|z| z.iter().any(|i| i == item)) {
        Some(0) => 0.0,
        Some(2) => f32::MAX,
        _ => f32::NAN,
    };
    Some((idx, (c.edge, from), look.attach, at))
}

/// A list row's icon for the grid's icon size.
fn list_icon(icon: f32) -> f32 {
    (icon * 0.67).round().max(18.0)
}

/// The apps the launcher and the apps widget leave out, by their desktop IDs: each hidden entry
/// found as the dock's pins and the favorites are (`find_app`), so an entry for an app that's
/// gone hides nothing.
pub(crate) fn hidden<'a>(s: &Settings, apps: &'a [DesktopApp]) -> Vec<&'a str> {
    s.launch_hidden_apps.iter().filter_map(|h| find_app(apps, h)).map(|a| a.id.as_str()).collect()
}

/// Something the launcher lists: an app, or an entry a plugin gave.
enum Entry<'a> {
    App(&'a DesktopApp),
    Plugin {
        pid: String,
        id: String,
        name: String,
        sub: String,
        icon: String,
        query: String,
    },
    /// A command's word (`@ftp`), for the plugin called `sub`: choosing it types it.
    Keyword {
        word: String,
        name: String,
        sub: String,
        icon: String,
    },
    /// A copy in the clipboard history (`@clip`): choosing it puts it back on the clipboard.
    Clip {
        id: u64,
        name: String,
        sub: String,
        pic: Option<std::sync::Arc<crate::clip::Picture>>,
    },
    /// A file the words found: `sub` is the words around the first match with `marks` where
    /// they are in it, or the folder it's in when only its name matched.
    File {
        path: std::path::PathBuf,
        name: String,
        sub: String,
        marks: Vec<(usize, usize)>,
    },
}

/// What an app's menu is called for when it is a file's: this, then the file's path.
const FILE_MENU: &str = "file:";

impl<'a> Entry<'a> {
    fn file(hit: &rivet_search::Hit) -> Entry<'a> {
        let path = std::path::PathBuf::from(&hit.path);
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let (sub, marks) = if hit.snippet.is_empty() { (path.parent().map(rivet_xdg::text::tidy_path).unwrap_or_default(), Vec::new()) } else { (hit.snippet.clone(), hit.marks.clone()) };
        Entry::File { path, name, sub, marks }
    }
}

/// The clipboard history's command, shown while there is a history.
const CLIP_WORD: &str = "clip";
const CLIP_ICON: &str = "edit-paste";

/// The commands there are, as their word, name and icon: the clipboard history's, then the
/// plugins'.
fn commands(m: &Model) -> Vec<(String, String, String)> {
    let clip = m.extra.clip.is_some().then(|| (CLIP_WORD.to_string(), t!("launcher-clipboard-history").to_string(), CLIP_ICON.to_string()));
    clip.into_iter().chain(m.extra.plugins.iter().filter(|(_, it)| !it.keyword.is_empty()).map(|(_, it)| (it.keyword.clone(), it.name.clone(), it.icon.clone()))).collect()
}

impl Entry<'_> {
    fn name(&self) -> &str {
        match self {
            Entry::App(a) => &a.name,
            Entry::Plugin { name, .. } | Entry::Keyword { name, .. } | Entry::Clip { name, .. } | Entry::File { name, .. } => name,
        }
    }
    /// A second, weaker part after the name (a list's rows show it).
    fn sub(&self) -> &str {
        match self {
            Entry::App(_) => "",
            Entry::Plugin { sub, .. } | Entry::Keyword { sub, .. } | Entry::Clip { sub, .. } | Entry::File { sub, .. } => sub,
        }
    }
    /// A picture's width over its height, for its thumbnail (None: a square icon).
    fn aspect(&self) -> Option<f32> {
        match self {
            Entry::Clip { pic: Some(p), .. } if p.thumb.1 > 0 => Some(p.thumb.0 as f32 / p.thumb.1 as f32),
            _ => None,
        }
    }
    fn icon(&self, ctx: &egui::Context, kit: &mut Kit, px: f32) -> Option<egui::TextureHandle> {
        match self {
            Entry::App(a) => kit.app_icon(ctx, a, px),
            Entry::Plugin { icon, .. } | Entry::Keyword { icon, .. } => kit.named_icon(ctx, icon, px).or_else(|| kit.named_icon(ctx, "application-x-executable", px)),
            Entry::Clip { id, pic: Some(p), .. } => kit.clip_thumb(ctx, *id, p),
            Entry::Clip { .. } => kit.named_icon(ctx, "text-x-generic", px).or_else(|| kit.named_icon(ctx, CLIP_ICON, px)),
            Entry::File { path, .. } => crate::places_pop::file_icon(kit, ctx, path, px),
        }
    }
    /// Choosing it: the app starts, or the plugin is told (with what was typed).
    fn acts(&self) -> Vec<Act> {
        match self {
            Entry::App(a) => vec![Act::Launch(a.id.clone())],
            Entry::Keyword { .. } => Vec::new(),
            Entry::Plugin { pid, id, query, .. } => vec![Act::Plugin(pid.clone(), crate::plugins::Event::new("launch", &[("id", id), ("query", query)])), Act::Close],
            Entry::Clip { id, .. } => vec![Act::Clip(crate::clip::Job::Restore(*id)), Act::Close],
            Entry::File { path, .. } => vec![Act::Close, Act::OpenFile(path.clone(), crate::places_pop::mime_of(path))],
        }
    }
}

pub fn launcher(ui: &mut egui::Ui, query: &mut String, sel: &mut usize, focus: bool, m: &mut Model, kit: &mut Kit) {
    // A steady cursor: a blinking one redraws the whole launcher twice a second.
    ui.visuals_mut().text_cursor.blink = false;
    // The launcher's size counts on the search field's height (see `size`), so it stays the
    // same whatever the theme's control height is (Retro's controls are taller).
    ui.spacing_mut().interact_size.y = 24.0;
    let v = ui.visuals().clone();
    let id = egui::Id::unique("launcher-search");
    // A command's word, typed in full (or with a space after it), is locked in: it becomes a
    // badge before the field, and the field holds only the words that search its entries. The
    // query keeps both, as `@word words`.
    let mut badge = locked(query, m);
    if let Some((word, ..)) = &badge
        && !query.trim_start().contains(char::is_whitespace)
    {
        *query = format!("@{word} ");
        cursor_to_end(ui.ctx(), id, 0);
    }
    // A command: `@word` shows only that plugin's entries, and the words after it search them
    // (`@ftp work`); `@` alone, or the start of a word, lists the words there are.
    let command = query.trim_start().strip_prefix('@').map(|q| {
        let (word, rest) = q.split_once(char::is_whitespace).unwrap_or((q, ""));
        (word.to_lowercase(), rest.trim().to_string())
    });
    // Commands' entries have a second line: always a list.
    // Files the words found, under the apps. Their rows show words from inside them: a list too.
    let found: &[rivet_search::Hit] = match &m.extra.files {
        Some(a) if command.is_none() && !query.trim().is_empty() => &a.hits,
        _ => &[],
    };
    let list = m.s.launch_view == LaunchView::List || command.is_some() || !found.is_empty();
    let icon = m.s.launch_icon.clamp(24, 64) as f32;
    let has_words = !commands(m).is_empty();
    let hint = match (m.s.find_files, m.s.launch_calc, has_words) {
        (false, true, true) => t!("launcher-search-apps-type-a-sum-or-for-commands"),
        (false, true, false) => t!("launcher-search-apps-or-type-a-sum"),
        (false, false, true) => t!("launcher-search-apps-or-for-commands"),
        (false, false, false) => t!("launcher-search-apps"),
        (true, true, true) => t!("launcher-search-apps-and-files-type-a-sum-or-for-commands"),
        (true, true, false) => t!("launcher-search-apps-and-files-or-type-a-sum"),
        (true, false, true) => t!("launcher-search-apps-and-files-or-for-commands"),
        (true, false, false) => t!("launcher-search-apps-and-files"),
    };
    // Backspace in an empty field takes the badge off, back to the list of commands.
    if let Some((word, ..)) = &badge
        && query.trim_start().strip_prefix(&format!("@{word}")).is_some_and(|r| r.trim().is_empty())
        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Backspace))
    {
        *query = "@".into();
        *sel = 0;
        badge = None;
        cursor_to_end(ui.ctx(), id, 1);
    }
    // The shared search box, on the launcher's own surface; a locked-in command's badge sits
    // before it.
    let well = mix(v.panel_fill, v.text_color(), 0.07);
    let resp = match &badge {
        Some((word, name, icon)) => {
            ui.horizontal(|ui| {
                let (fill, edge) = rivet_look::theme::selected_tile(&v, v.panel_fill);
                egui::Frame::NONE.fill(fill).stroke(edge).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.horizontal(|ui| {
                        if let Some(t) = kit.named_icon(ui.ctx(), icon, 16.0) {
                            ui.image((t.id(), Vec2::splat(16.0)));
                        }
                        ui.label(egui::RichText::new(name).font(ui_font(14.0)).color(rivet_look::theme::selected_text(&v, v.strong_text_color())));
                    });
                });
                let mut words = query.trim_start().strip_prefix(&format!("@{word}")).unwrap_or("").trim_start().to_string();
                let hint = t!("launcher-search-in", name = name.as_str());
                let out = SearchBox::new(&mut words, "launcher-search", &hint).size(38.0, 16.0).fill(well).hold_focus(true).focus(focus).show(ui);
                *query = format!("@{word} {words}");
                out.response
            })
            .inner
        }
        None => SearchBox::new(query, "launcher-search", hint).size(38.0, 16.0).fill(well).hold_focus(true).focus(focus).show(ui).response,
    };
    if resp.changed() {
        *sel = 0;
        // The files for the new words are asked for as the next frame is put together.
        ui.ctx().request_repaint();
    }
    ui.add_space(12.0);
    let accent = kit.accent(m.s);
    // The chosen row: a tint of the accent, or in Retro a solid sticker with a hard shadow.
    // The text on a row or tile: the selection's own on the chosen one.
    let ink = |chosen: bool| if chosen { rivet_look::theme::selected_text(&v, v.text_color()) } else { v.text_color() };
    let mark = |p: &egui::Painter, r: Rect, chosen: bool, hovered: bool| {
        if chosen {
            rivet_look::theme::paint_selected(p, r, r_md(), &v, v.panel_fill, false);
        } else if hovered {
            hover_fill(p, r, &v);
        }
    };
    // With an app's menu open, the arrow keys, Enter and Escape are the menu's.
    let menu_open = egui::Popup::is_id_open(ui.ctx(), menu_id());
    let enter = !menu_open && ui.input(|i| i.key_pressed(Key::Enter));
    // A sum: its answer, and Enter copies it.
    if m.s.launch_calc
        && command.is_none()
        && let Some(answer) = calc(query)
    {
        let text = calc_text(answer);
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::click());
        let resp = resp.role(Role::Button, format!("= {text}"));
        mark(ui.painter(), r, true, false);
        ui.painter().text(Pos2::new(r.left() + 16.0, r.center().y), Align2::LEFT_CENTER, format!("= {text}"), ui_font(20.0), rivet_look::theme::selected_text(&v, v.strong_text_color()));
        ui.painter().text(Pos2::new(r.right() - 16.0, r.center().y), Align2::RIGHT_CENTER, t!("launcher-enter-to-copy"), ui_font(12.0), rivet_look::theme::selected_weak(&v, v.weak_text_color()));
        if enter || resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            m.acts.push(Act::Copy(text));
        }
        return;
    }
    let hide = hidden(m.s, m.apps);
    // The apps: best matches first when searching, else by name.
    let mut ranked: Vec<(i32, Entry)> = Vec::new();
    let typed = query.trim().to_string();
    let entry = |pid: &str, row: &crate::plugins::LaunchRow, words: &str| Entry::Plugin {
        pid: pid.to_string(),
        id: row.id.clone(),
        name: if words.is_empty() { row.label.clone() } else { t!("launcher-plugin-row-words", label = row.label.as_str(), words = words) },
        sub: row.sub.clone(),
        icon: row.icon.clone(),
        query: words.to_string(),
    };
    match &command {
        // The clipboard history: newest first under the pinned copies, or the ones the words find.
        Some((word, rest)) if word == CLIP_WORD && m.extra.clip.is_some() => {
            let list = m.extra.clip.as_deref().unwrap_or_default();
            for (k, c) in crate::clip::shown(list).into_iter().enumerate() {
                let score = if rest.is_empty() { Some(-(k as i32)) } else { quick::fuzzy_score(&c.line(200), rest) };
                let Some(score) = score else { continue };
                let when = chrono::DateTime::from_timestamp(c.at, 0).map(|t| crate::ui::ago(t.with_timezone(&chrono::Local))).unwrap_or_default();
                let pic = match &c.body {
                    crate::clip::Body::Image(p) => Some(p.clone()),
                    crate::clip::Body::Text(_) => None,
                };
                ranked.push((score, Entry::Clip { id: c.id, name: c.line(120), sub: if c.pinned { t!("launcher-pinned-when", when = when.as_str()) } else { when }, pic }));
            }
            ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
        }
        Some((word, rest)) => match m.extra.plugins.iter().find(|(_, it)| !word.is_empty() && &it.keyword == word) {
            // One plugin's entries: all of them, or the ones the words find; an entry that
            // takes words comes last with them.
            Some((pid, it)) => {
                for (k, row) in it.launcher.iter().enumerate() {
                    let found = quick::fuzzy_score(&row.label, rest).or_else(|| quick::fuzzy_score(&row.sub, rest).map(|s| s - 1000));
                    match found {
                        Some(s) => ranked.push((if rest.is_empty() { -(k as i32) } else { s }, entry(pid, row, ""))),
                        None if row.query => ranked.push((i32::MIN, entry(pid, row, rest))),
                        None => {}
                    }
                }
                ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
            }
            // The words there are, as far as it's typed.
            None => {
                for (w, name, icon) in commands(m).into_iter().filter(|(w, ..)| w.starts_with(word.as_str())) {
                    ranked.push((0, Entry::Keyword { name: format!("@{w}"), word: w, sub: name, icon }));
                }
            }
        },
        None => {
            // The apps: best matches first when searching, else by name.
            ranked.extend(m.apps.iter().filter(|a| !hide.contains(&a.id.as_str())).filter_map(|a| quick::fuzzy_score(&a.name, query).map(|s| (s, Entry::App(a)))));
            // What plugins add, once something is typed: entries whose name matches, and after
            // everything else the ones that take the words typed (New Note “words”).
            if !typed.is_empty() {
                for (pid, it) in &m.extra.plugins {
                    for row in it.launcher.iter().filter(|r| !r.scoped) {
                        match quick::fuzzy_score(&row.label, query) {
                            Some(s) => ranked.push((s, entry(pid, row, ""))),
                            None if row.query => ranked.push((i32::MIN, entry(pid, row, &typed))),
                            None => {}
                        }
                    }
                }
                ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
            }
        }
    }
    // The files come after everything else, under a heading of their own.
    let first_file = ranked.len();
    ranked.extend(found.iter().map(|h| (i32::MIN, Entry::file(h))));
    let mut picked: Option<usize> = None;
    // A grid's tile holds the icon over two lines of name.
    let tile = Vec2::new(icon + 56.0, icon + 50.0);
    let cols = if list { 1 } else { ((ui.available_width() + 6.0) / (tile.x + 6.0)).floor().max(1.0) as usize };
    // Favourites: a row of their own above the rest while nothing is typed, which Left and
    // Right move along. Selection counts them first, then the entries below.
    let faving = m.s.launch_favorites;
    let all_favs: Vec<&DesktopApp> = if faving { m.s.launch_favorite_apps.iter().filter_map(|id| find_app(m.apps, id)).filter(|a| !hide.contains(&a.id.as_str())).collect() } else { Vec::new() };
    let fav_row = faving && command.is_none() && typed.is_empty();
    let favs: &[&DesktopApp] = if fav_row { &all_favs } else { &[] };
    let nf = favs.len();
    let is_fav = |a: &DesktopApp| all_favs.iter().any(|f| f.id == a.id);
    let n = ranked.len();
    *sel = (*sel).min((nf + n).saturating_sub(1));
    let in_favs = *sel < nf;
    // An app's menu: what it is for and the item the keys are on, kept from frame to frame.
    let mut menu: Option<Menu> = if menu_open { ui.data(|d| d.get_temp(menu_id())) } else { None };
    let mut picked_act: Option<Act> = None;
    let items_for = |key: &str| match key.strip_prefix(FILE_MENU) {
        Some(path) => Some(file_items(std::path::Path::new(path))),
        None => find_app(m.apps, key).map(|app| menu_items(m, app, faving, is_fav(app))),
    };
    if let Some(mn) = &mut menu
        && let Some(items) = items_for(&mn.app)
    {
        let (up, down, enter, esc) = ui.input_mut(|i| (i.consume_key(egui::Modifiers::NONE, Key::ArrowUp), i.consume_key(egui::Modifiers::NONE, Key::ArrowDown), i.consume_key(egui::Modifiers::NONE, Key::Enter), i.consume_key(egui::Modifiers::NONE, Key::Escape)));
        if down {
            mn.item = Some(mn.item.map_or(0, |k| (k + 1).min(items.len() - 1)));
        }
        if up {
            mn.item = Some(mn.item.map_or(0, |k| k.saturating_sub(1)));
        }
        if enter {
            picked_act = mn.item.and_then(|k| items.into_iter().nth(k)).map(|(_, act)| act);
        }
        if esc || picked_act.is_some() {
            egui::Popup::close_id(ui.ctx(), menu_id());
            menu = None;
        }
    }
    let (up, down, left, right) = ui.input_mut(|i| {
        let grab = in_favs || !list;
        let side = in_favs || query.is_empty();
        (i.consume_key(egui::Modifiers::NONE, Key::ArrowUp), i.consume_key(egui::Modifiers::NONE, Key::ArrowDown), grab && i.consume_key(egui::Modifiers::NONE, Key::ArrowLeft) && side, grab && i.consume_key(egui::Modifiers::NONE, Key::ArrowRight) && side)
    });
    if in_favs {
        if right {
            *sel = (*sel + 1).min(nf - 1);
        }
        if left {
            *sel = sel.saturating_sub(1);
        }
        // Down to the entry under it, as near as the first row goes.
        if down && n > 0 {
            *sel = nf + (*sel).min(cols.min(n) - 1);
        }
    } else if n > 0 {
        let mut k = (*sel - nf).min(n - 1);
        if up && k < cols && nf > 0 {
            *sel = k.min(nf - 1);
        } else {
            if down {
                k = (k + cols).min(n - 1);
            }
            if up {
                k = k.saturating_sub(cols);
            }
            if right {
                k = (k + 1).min(n - 1);
            }
            if left {
                k = k.saturating_sub(1);
            }
            *sel = nf + k;
        }
    }
    if enter && *sel < nf + n {
        picked = Some(*sel);
    }
    // Ctrl+D adds the selected app to the favourites or takes it off, as a browser's bookmark key.
    let mut toggle: Option<String> = None;
    if faving && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::D)) {
        let app = if *sel < nf {
            Some(favs[*sel])
        } else {
            match ranked.get(*sel - nf) {
                Some((_, Entry::App(a))) => Some(*a),
                _ => None,
            }
        };
        toggle = app.map(|a| a.id.trim_end_matches(".desktop").to_string());
    }
    // The menu key, or Shift+F10, opens the selected app's menu.
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Menu) || i.consume_key(egui::Modifiers::SHIFT, Key::F10)) || SHOT_MENU.swap(false, std::sync::atomic::Ordering::Relaxed) {
        let key = if *sel < nf {
            Some(favs[*sel].id.clone())
        } else {
            match ranked.get(*sel - nf) {
                Some((_, Entry::App(a))) => Some(a.id.clone()),
                Some((_, Entry::File { path, .. })) => Some(format!("{FILE_MENU}{}", path.display())),
                _ => None,
            }
        };
        if let Some(key) = key {
            menu = Some(Menu { app: key, item: Some(0) });
            egui::Popup::open_id(ui.ctx(), menu_id());
        }
    }
    let moved = up || down || left || right;
    // The directions along the bottom, kept clear of the rows.
    let foot = faving.then(|| {
        let r = ui.max_rect();
        Rect::from_min_max(Pos2::new(r.left(), r.bottom() - FOOT), r.max)
    });
    if fav_row {
        // The row and the line under it, in a block exactly as tall as size() leaves for it.
        let (block, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), tile.y + FAV_GAP), Sense::hover());
        ui.painter().hline(block.x_range(), block.bottom() - FAV_GAP / 2.0, Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.1)));
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(block.min, Vec2::new(block.width(), tile.y))));
        let ui = &mut ui;
        if favs.is_empty() {
            let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), tile.y), Sense::hover());
            ui.painter().rect_stroke(r.shrink(1.0), r_md(), Stroke::new(1.0, v.weak_text_color().gamma_multiply(0.35)), egui::StrokeKind::Inside);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, t!("launcher-favorites-go-here-right-click-an-app-below-to-ad"), ui_font(13.0), v.weak_text_color());
        } else {
            egui::ScrollArea::horizontal().id_salt("launcher-favs").auto_shrink([false, true]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (j, a) in favs.iter().enumerate() {
                        let (r, resp) = ui.allocate_exact_size(tile, Sense::click());
                        let resp = resp.role(Role::ListBoxOption, a.name.as_str()).selected(j == *sel).described(t!("launcher-favorite"));
                        if j == *sel {
                            ui.ctx().accesskit_node_builder(egui::Id::unique("launcher-search"), |n| n.set_active_descendant(resp.id.accesskit_id()));
                        }
                        mark(ui.painter(), r, j == *sel, resp.hovered());
                        let tex = kit.app_icon(ui.ctx(), a, icon);
                        if let (Some(at), Some(label)) = (draw_tile(ui.painter(), r, &a.name, tex, icon, &v, ink(j == *sel), source_of(m.s, a)), source_of(m.s, a)) {
                            package_tip(ui, at, &format!("fav-{}", a.id), label);
                        }
                        if ui.rect_contains_pointer(r) && star_button(ui, Pos2::new(r.right() - 13.0, r.top() + 13.0), true, accent, &v, egui::Id::unique(("launcher-fav-star", &a.id))) {
                            toggle = Some(a.id.trim_end_matches(".desktop").to_string());
                        }
                        app_menu(&resp, &a.id, || menu_items(m, a, faving, true), &mut menu, &mut picked_act);
                        if j == *sel && moved {
                            ui.scroll_to_rect(r, None);
                        }
                        if resp.clicked() {
                            picked = Some(j);
                        }
                    }
                });
            });
        }
    }
    // Whole rows only: the list is as tall as the rows that fit, and while it scrolls a row
    // that's partly out of it isn't drawn (rather than cut through).
    let (pitch, gap) = if list { (list_icon(icon) + 14.0 + 2.0, 2.0) } else { pitch(m.s) };
    let room = ui.available_height() - if foot.is_some() { FOOT + 8.0 } else { 0.0 };
    let rows = ((room + gap) / pitch).floor().max(1.0);
    let whole = |ui: &egui::Ui, r: Rect| ui.clip_rect().expand(0.5).contains_rect(r);
    egui::ScrollArea::vertical().auto_shrink([false, false]).max_height(rows * pitch - gap).show(ui, |ui| {
        if list {
            let li = list_icon(icon);
            ui.spacing_mut().item_spacing.y = 2.0;
            for (k, (_, a)) in ranked.iter().enumerate() {
                let chosen = nf + k == *sel;
                if k == first_file {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), FILES_HEAD), Sense::hover());
                    ui.painter().text(Pos2::new(r.left() + 10.0, r.bottom() - 4.0), Align2::LEFT_BOTTOM, t!("launcher-files"), ui_font(12.0), v.weak_text_color());
                }
                let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), li + 14.0), Sense::click());
                let resp = resp.role(Role::ListBoxOption, a.name().to_string()).selected(chosen);
                if chosen {
                    ui.ctx().accesskit_node_builder(egui::Id::unique("launcher-search"), |n| n.set_active_descendant(resp.id.accesskit_id()));
                }
                // Only what's in view is drawn (and only its icons made).
                let shown = whole(ui, r);
                // An app's star, at the end of its row: always on a favourite, else under the pointer.
                let star = match a {
                    Entry::App(app) if faving && shown => {
                        let on = is_fav(app);
                        (on || ui.rect_contains_pointer(r)).then_some((*app, on))
                    }
                    _ => None,
                };
                if shown {
                    mark(ui.painter(), r, chosen, resp.hovered());
                    let ir = Rect::from_center_size(Pos2::new(r.left() + 10.0 + li / 2.0, r.center().y), Vec2::splat(li));
                    if let Some(t) = a.icon(ui.ctx(), kit, li) {
                        // A picture's thumbnail keeps its shape inside the icon's square.
                        let tr = match a.aspect() {
                            Some(k) if k >= 1.0 => Rect::from_center_size(ir.center(), Vec2::new(li, li / k)),
                            Some(k) => Rect::from_center_size(ir.center(), Vec2::new(li * k, li)),
                            None => ir,
                        };
                        ui.painter().image(t.id(), tr, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                    }
                    let end = r.right() - if star.is_some() { 30.0 } else { 0.0 };
                    let room = end - ir.right() - 24.0 - if chosen { 44.0 } else { 0.0 };
                    let (fg, weak) = (ink(chosen), if chosen { rivet_look::theme::selected_weak(&v, v.weak_text_color()) } else { v.weak_text_color() });
                    let g = crate::ui::one_line(ui.painter(), a.name(), ui_font(14.0), fg, room);
                    let after = ir.right() + 12.0 + g.size().x + 12.0;
                    ui.painter().galley(Pos2::new(ir.right() + 12.0, r.center().y - g.size().y / 2.0), g, fg);
                    // What a plugin's entry says of itself, after its name.
                    let sub_room = ir.right() + 12.0 + room - after;
                    if let Entry::File { sub, marks, .. } = a {
                        if sub_room > 40.0 {
                            let g = marked_line(ui.painter(), sub, marks, ui_font(12.0), weak, fg, (!chosen).then(|| accent.gamma_multiply(0.22)), sub_room);
                            ui.painter().galley(Pos2::new(after, r.center().y - g.size().y / 2.0 + 0.5), g, weak);
                        }
                    } else if !a.sub().is_empty() && sub_room > 40.0 {
                        let g = crate::ui::one_line(ui.painter(), a.sub(), ui_font(12.0), weak, sub_room);
                        ui.painter().galley(Pos2::new(after, r.center().y - g.size().y / 2.0 + 0.5), g, weak);
                    }
                    // An app from a Flatpak, Snap or AppImage: a package after its name.
                    if let Entry::App(app) = a
                        && let Some(label) = source_of(m.s, app)
                        && sub_room > 20.0
                    {
                        let at = Rect::from_center_size(Pos2::new(after + 4.0, r.center().y), Vec2::splat(16.0));
                        crate::glyph::package(ui.painter(), at.center(), 6.0, weak);
                        package_tip(ui, at, &app.id, label);
                    }
                    if chosen {
                        ui.painter().text(Pos2::new(end - 12.0, r.center().y), Align2::RIGHT_CENTER, t!("launcher-enter"), ui_font(11.5), weak);
                    }
                }
                if let Some((app, on)) = star
                    && star_button(ui, Pos2::new(r.right() - 18.0, r.center().y), on, accent, &v, egui::Id::unique(("launcher-star", &app.id)))
                {
                    toggle = Some(app.id.trim_end_matches(".desktop").to_string());
                }
                if let Entry::App(app) = a {
                    app_menu(&resp, &app.id, || menu_items(m, app, faving, is_fav(app)), &mut menu, &mut picked_act);
                }
                if let Entry::File { path, .. } = a {
                    app_menu(&resp, &format!("{FILE_MENU}{}", path.display()), || file_items(path), &mut menu, &mut picked_act);
                }
                if chosen && moved {
                    ui.scroll_to_rect(r, None);
                }
                if shown && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    picked = Some(nf + k);
                }
            }
        } else {
            egui::Grid::new("launcher-grid").spacing([6.0, 6.0]).show(ui, |ui| {
                for (k, (_, a)) in ranked.iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(tile, Sense::click());
                    let resp = resp.role(Role::ListBoxOption, a.name().to_string()).selected(nf + k == *sel);
                    if nf + k == *sel {
                        ui.ctx().accesskit_node_builder(egui::Id::unique("launcher-search"), |n| n.set_active_descendant(resp.id.accesskit_id()));
                    }
                    let shown = whole(ui, r);
                    if shown {
                        mark(ui.painter(), r, nf + k == *sel, resp.hovered());
                        let tex = a.icon(ui.ctx(), kit, icon);
                        let source = if let Entry::App(app) = a { source_of(m.s, app) } else { None };
                        if let (Some(at), Some(label), Entry::App(app)) = (draw_tile(ui.painter(), r, a.name(), tex, icon, &v, ink(nf + k == *sel), source), source, a) {
                            package_tip(ui, at, &app.id, label);
                        }
                        // An app's star, in its corner: always on a favourite, else under the pointer.
                        if let Entry::App(app) = a
                            && faving
                        {
                            let on = is_fav(app);
                            if (on || ui.rect_contains_pointer(r)) && star_button(ui, Pos2::new(r.right() - 13.0, r.top() + 13.0), on, accent, &v, egui::Id::unique(("launcher-star", &app.id))) {
                                toggle = Some(app.id.trim_end_matches(".desktop").to_string());
                            }
                        }
                        if let Entry::App(app) = a {
                            app_menu(&resp, &app.id, || menu_items(m, app, faving, is_fav(app)), &mut menu, &mut picked_act);
                        }
                    }
                    if nf + k == *sel && moved {
                        ui.scroll_to_rect(r, None);
                    }
                    if shown && resp.clicked() {
                        picked = Some(nf + k);
                    }
                    if (k + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });
        }
        if ranked.is_empty() {
            let text = match &command {
                Some((word, _)) if word == CLIP_WORD && m.extra.clip.as_ref().is_some_and(|l| l.is_empty()) => t!("launcher-text-and-pictures-you-copy-appear-here"),
                Some((word, _)) if commands(m).iter().any(|(w, ..)| !word.is_empty() && w == word) => t!("launcher-no-matches"),
                Some(_) if !has_words => t!("launcher-no-commands-yet-plugins-add-them"),
                Some(_) => t!("launcher-no-command-by-that-name"),
                None => t!("launcher-no-apps-match"),
            };
            ui.label(egui::RichText::new(text).color(v.weak_text_color()));
        }
    });
    if let Some(r) = foot {
        // Each with how much it matters: what doesn't fit goes from the least, so the
        // favourite key stays when the launcher is narrow.
        let on_file = matches!(ranked.get(sel.wrapping_sub(nf)), Some((_, Entry::File { .. })));
        let keys: &[(&str, &str, u8)] = if on_file {
            &[(t!("launcher-arrows"), t!("launcher-move"), 1), (t!("launcher-enter"), t!("launcher-open"), 0), (t!("launcher-ctrl-enter"), t!("launcher-show-in-files"), 2)]
        } else if in_favs {
            &[("← →", t!("launcher-favorites"), 2), ("↓", t!("launcher-all-apps"), 1), (t!("launcher-enter"), t!("launcher-open"), 0), (t!("launcher-ctrl-d-or-right-click"), t!("launcher-remove"), 3)]
        } else if nf > 0 {
            &[("↑", t!("launcher-favorites"), 2), (t!("launcher-arrows"), t!("launcher-move"), 1), (t!("launcher-enter"), t!("launcher-open"), 0), (t!("launcher-ctrl-d-or-right-click"), t!("launcher-add-to-favorites"), 3)]
        } else {
            &[(t!("launcher-arrows"), t!("launcher-move"), 1), (t!("launcher-enter"), t!("launcher-open"), 0), (t!("launcher-ctrl-d-or-right-click"), t!("launcher-add-to-favorites"), 3)]
        };
        directions(ui.painter(), r, keys, &v);
    }
    if let Some(id) = toggle {
        m.acts.push(Act::Favorite(id));
    }
    if let Some(mn) = menu {
        ui.data_mut(|d| d.insert_temp(menu_id(), mn));
    }
    // A file opened from its menu: the launcher closes, as it does on Enter.
    if matches!(picked_act, Some(Act::OpenFile(..))) {
        m.acts.push(Act::Close);
    }
    m.acts.extend(picked_act);
    // What was chosen: an app or a plugin's entry is told; a command's word is typed in, for
    // its entries to show.
    let mut fill = None;
    match picked {
        Some(k) if k < nf => m.acts.push(Act::Launch(favs[k].id.clone())),
        Some(k) => match ranked.get(k - nf).map(|(_, e)| e) {
            Some(Entry::Keyword { word, .. }) => fill = Some(format!("@{word} ")),
            // Ctrl+Enter on a file opens the folder it's in.
            Some(Entry::File { path, .. }) if enter && ui.input(|i| i.modifiers.command) => m.acts.push(Act::ShowFile(path.clone())),
            Some(e) => m.acts.extend(e.acts()),
            None => {}
        },
        None => {}
    }
    if let Some(text) = fill {
        // It shows as a badge, with the field empty after it.
        *query = text;
        *sel = 0;
        cursor_to_end(ui.ctx(), id, 0);
    }
}

/// The height of the heading over the files.
const FILES_HEAD: f32 = 26.0;

/// What a file's menu offers.
fn file_items(path: &std::path::Path) -> Vec<(String, Act)> {
    vec![(t!("launcher-open").to_string(), Act::OpenFile(path.to_path_buf(), crate::places_pop::mime_of(path))), (t!("launcher-show-in-files").to_string(), Act::ShowFile(path.to_path_buf()))]
}

/// One line of `text`, cut with an ellipsis at `width`, with the parts in `marks` (byte
/// ranges) in `strong` over `wash`: the words a search found, among the words around them.
#[allow(clippy::too_many_arguments)]
fn marked_line(p: &egui::Painter, text: &str, marks: &[(usize, usize)], font: egui::FontId, color: Color32, strong: Color32, wash: Option<Color32>, width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    let plain = egui::TextFormat { font_id: font.clone(), color, ..Default::default() };
    let marked = egui::TextFormat { font_id: font, color: strong, background: wash.unwrap_or(Color32::TRANSPARENT), ..Default::default() };
    let mut at = 0;
    for &(a, b) in marks {
        if a < at || b > text.len() || a >= b || !text.is_char_boundary(a) || !text.is_char_boundary(b) {
            continue;
        }
        job.append(&text[at..a], 0.0, plain.clone());
        job.append(&text[a..b], 0.0, marked.clone());
        at = b;
    }
    job.append(&text[at..], 0.0, plain);
    job.wrap = egui::text::TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    p.layout_job(job)
}

/// The height of the directions along the launcher's bottom.
const FOOT: f32 = 22.0;

/// The room under the favourites' row, with a line across its middle.
const FAV_GAP: f32 = 12.0;

/// Where an app came from, to mark it by, when the launcher marks them.
fn source_of(s: &Settings, app: &DesktopApp) -> Option<&'static str> {
    s.launch_source.then(|| app.source()).flatten().map(|x| x.label())
}

/// A grid tile's icon over two lines of its name, and, for an app from a Flatpak, Snap or
/// AppImage, a package on the icon's corner. Gives where that package is, to say which on hover.
/// `fg`: the name's color (on the chosen tile, `selected_text`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_tile(p: &egui::Painter, r: Rect, name: &str, tex: Option<egui::TextureHandle>, icon: f32, v: &egui::Visuals, fg: Color32, source: Option<&str>) -> Option<Rect> {
    let ir = Rect::from_center_size(Pos2::new(r.center().x, r.top() + 9.0 + icon / 2.0), Vec2::splat(icon));
    if let Some(t) = tex {
        p.image(t.id(), ir, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
    }
    let badge = source.map(|_| {
        // Over the icon's lower right corner, kept inside the tile.
        let d = (icon * 0.42).clamp(15.0, 22.0);
        let c = Pos2::new((ir.right() + 2.0).min(r.right() - 3.0 - d / 2.0), ir.bottom() - 1.0);
        p.circle_filled(c, d / 2.0, v.panel_fill);
        p.circle_stroke(c, d / 2.0, Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.25)));
        crate::glyph::package(p, c, d * 0.3, v.text_color());
        Rect::from_center_size(c, Vec2::splat(d))
    });
    let mut job = egui::text::LayoutJob::single_section(name.to_string(), egui::TextFormat { font_id: ui_font(12.0), color: fg, ..Default::default() });
    job.wrap = egui::text::TextWrapping { max_width: r.width() - 8.0, max_rows: 2, break_anywhere: false, overflow_character: Some('…') };
    job.halign = egui::Align::Center;
    let g = p.layout_job(job);
    p.galley(Pos2::new(r.center().x, r.top() + icon + 16.0), g, fg);
    badge
}

/// Which of Flatpak, Snap and AppImage a package mark is, said when the pointer is on it.
fn package_tip(ui: &egui::Ui, at: Rect, id: &str, label: &str) {
    ui.interact(at, egui::Id::unique(("launcher-source", id)), Sense::hover()).on_hover_text(label);
}

/// The star that adds an app to the favourites or takes it off: filled on a favourite. True
/// when it's clicked.
fn star_button(ui: &mut egui::Ui, at: Pos2, on: bool, accent: Color32, v: &egui::Visuals, id: egui::Id) -> bool {
    let r = Rect::from_center_size(at, Vec2::splat(22.0));
    let resp = ui.interact(r, id, Sense::click()).role(Role::Button, if on { t!("launcher-remove-from-favorites") } else { t!("launcher-add-to-favorites") }).toggled(on);
    if resp.hovered() {
        hover_fill(ui.painter(), r, v);
    }
    star(ui.painter(), r.center(), 7.0, on, if on { accent } else { v.text_color() });
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(if on { t!("launcher-remove-from-favorites-ctrl-d") } else { t!("launcher-add-to-favorites-ctrl-d") }).clicked()
}

/// A five-pointed star, filled or outlined.
fn star(p: &egui::Painter, c: Pos2, r: f32, filled: bool, color: Color32) {
    use std::f32::consts::{FRAC_PI_2, PI};
    let pts: Vec<Pos2> = (0..10).map(|i| c + Vec2::angled(-FRAC_PI_2 + i as f32 * PI / 5.0) * if i % 2 == 0 { r } else { r * 0.45 }).collect();
    if filled {
        // A star isn't convex: its middle, then each point on it.
        p.add(egui::Shape::convex_polygon(pts.iter().skip(1).step_by(2).copied().collect(), color, Stroke::NONE));
        for i in (0..10).step_by(2) {
            p.add(egui::Shape::convex_polygon(vec![pts[(i + 9) % 10], pts[i], pts[i + 1]], color, Stroke::NONE));
        }
    }
    p.add(egui::Shape::closed_line(pts, Stroke::new(1.3, color)));
}

/// Checks: open the selected app's menu once, as the menu key does (RIVET_SHELL_APP_MENU=1).
pub static SHOT_MENU: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The one app menu the launcher has open at a time.
pub fn menu_id() -> egui::Id {
    egui::Id::unique("launcher-app-menu")
}

/// Which app the menu is for, and the item the arrow keys are on (None after a right-click,
/// until a key is pressed).
#[derive(Clone)]
struct Menu {
    app: String,
    item: Option<usize>,
}

/// What an app's menu offers: the favorites, when the launcher has them, the dock, with the
/// same pins as the dock's own menu, and hiding it from the launcher.
fn menu_items(m: &Model, app: &DesktopApp, faving: bool, fav: bool) -> Vec<(String, Act)> {
    let id = app.id.trim_end_matches(".desktop").to_string();
    let mut items = Vec::new();
    if faving {
        items.push((if fav { t!("launcher-remove-from-favorites-2") } else { t!("launcher-add-to-favorites-2") }, Act::Favorite(id.clone())));
    }
    let pinned = m.s.dock_apps.iter().any(|d| find_app(m.apps, d).is_some_and(|a| a.id == app.id));
    items.push(if pinned { (t!("launcher-unpin-from-dock"), Act::Unpin(id)) } else { (t!("launcher-pin-to-dock"), Act::Pin(id)) });
    items.push((t!("launcher-hide-from-launcher"), Act::Hide(app.id.trim_end_matches(".desktop").to_string())));
    let mut items: Vec<(String, Act)> = items.into_iter().map(|(l, a)| (l.to_string(), a)).collect();
    // What plugins put in apps' menus.
    let id = app.id.trim_end_matches(".desktop");
    items.extend(crate::plugins::slots_in(&m.extra.plugins, "app", &[("app", id)]).into_iter().map(|(pid, label, ev)| (label, Act::Plugin(pid, ev))));
    items
}

/// An app's menu in the launcher, under its row or tile: opened by a right-click here, or by
/// the menu key on the selected app.
fn app_menu(resp: &egui::Response, key: &str, items: impl FnOnce() -> Vec<(String, Act)>, menu: &mut Option<Menu>, chosen: &mut Option<Act>) {
    if resp.secondary_clicked() {
        *menu = Some(Menu { app: key.to_string(), item: None });
        egui::Popup::open_id(&resp.ctx, menu_id());
    }
    let Some(item) = menu.as_ref().filter(|mn| mn.app == key).map(|mn| mn.item) else { return };
    egui::Popup::from_response(resp).id(menu_id()).open_memory(None).kind(egui::PopupKind::Menu).layout(egui::Layout::top_down_justified(egui::Align::Min)).style(egui::containers::menu::menu_style).show(|ui| {
        for (k, (label, act)) in items().into_iter().enumerate() {
            if ui.add(egui::Button::new(label).selected(item == Some(k))).clicked() {
                *chosen = Some(act);
                ui.close();
            }
        }
    });
}

/// How to get around, along the bottom: each key in a chip, then what it does, centred. When
/// they don't all fit, the ones that matter least are left out.
fn directions(p: &egui::Painter, r: Rect, keys: &[(&str, &str, u8)], v: &egui::Visuals) {
    let chip = mix(v.panel_fill, v.text_color(), 0.1);
    let mut pieces: Vec<_> = keys.iter().map(|(k, what, rank)| (p.layout_no_wrap(k.to_string(), ui_font(11.0), v.text_color()), p.layout_no_wrap(what.to_string(), ui_font(11.5), v.weak_text_color()), *rank)).collect();
    let width = |(k, w, _): &(std::sync::Arc<egui::Galley>, std::sync::Arc<egui::Galley>, u8)| k.size().x + 10.0 + 5.0 + w.size().x;
    let total = |pieces: &[(std::sync::Arc<egui::Galley>, std::sync::Arc<egui::Galley>, u8)]| pieces.iter().map(width).sum::<f32>() + 16.0 * pieces.len().saturating_sub(1) as f32;
    while pieces.len() > 1 && total(&pieces) > r.width() {
        let least = pieces.iter().enumerate().min_by_key(|(_, (.., rank))| *rank).map(|(i, _)| i).unwrap_or(0);
        pieces.remove(least);
    }
    let mut x = r.center().x - total(&pieces) / 2.0;
    let y = r.center().y;
    for (k, w, _) in pieces {
        let cr = Rect::from_min_size(Pos2::new(x, y - 9.0), Vec2::new(k.size().x + 10.0, 18.0));
        p.rect_filled(cr, rivet_look::theme::r_xs(), chip);
        p.galley(Pos2::new(cr.left() + 5.0, y - k.size().y / 2.0), k, v.text_color());
        x = cr.right() + 5.0;
        let ww = w.size().x;
        p.galley(Pos2::new(x, y - w.size().y / 2.0), w, v.weak_text_color());
        x += ww + 16.0;
    }
}

/// The command locked in by the query, as its word, its plugin's name and its icon: `@word`
/// followed by a space, or a whole word that no other command's word goes on from.
fn locked(query: &str, m: &Model) -> Option<(String, String, String)> {
    let q = query.trim_start().strip_prefix('@')?;
    let (word, spaced) = match q.split_once(char::is_whitespace) {
        Some((w, _)) => (w.to_lowercase(), true),
        None => (q.to_lowercase(), false),
    };
    let cmds = commands(m);
    let (_, name, icon) = cmds.iter().find(|(w, ..)| !word.is_empty() && *w == word)?;
    (spaced || cmds.iter().all(|(k, ..)| *k == word || !k.starts_with(word.as_str()))).then(|| (word.clone(), name.clone(), icon.clone()))
}

/// Puts the search field's cursor after its first `chars` characters, next frame.
fn cursor_to_end(ctx: &egui::Context, id: egui::Id, chars: usize) {
    let mut st = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
    st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(chars))));
    st.store(ctx, id);
    ctx.request_repaint();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_entries_find_their_apps() {
        let app = |id: &str| DesktopApp { id: id.into(), name: id.into(), exec: id.into(), icon: String::new(), mimes: Vec::new(), categories: Vec::new(), terminal: false };
        let apps = [app("htop.desktop"), app("org.example.htop.desktop"), app("org.gnome.Calculator.desktop"), app("org.mozilla.firefox.desktop"), app("vim.desktop")];
        let s = Settings { launch_hidden_apps: vec!["htop".into(), "org.gnome.calculator.desktop".into(), "firefox".into(), "gone-app".into()], ..Settings::default() };
        let ids = hidden(&s, &apps);
        assert_eq!(ids, ["htop.desktop", "org.gnome.Calculator.desktop", "org.mozilla.firefox.desktop"], "with or without .desktop, any case, a short name as the dock's pins take it");
        assert!(!ids.contains(&"org.example.htop.desktop"), "the exact match wins over a namesake");
        assert!(!ids.contains(&"vim.desktop"));
    }
}
