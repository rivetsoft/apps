//! UI fonts: the desktop's font (from GTK settings / gsettings), any installed family
//! (found with fontconfig's command-line tools — no library linked), and a size.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use crate::places;

/// Default UI text size in points (egui units) at a font scale of 1.0.
pub const BASE_SIZE: f32 = 13.5;

static SCALE_BITS: AtomicU32 = AtomicU32::new(0x3f80_0000); // 1.0f32

/// Current text scale (chosen size ÷ base size), used by every hand-drawn label.
pub fn scale() -> f32 {
    f32::from_bits(SCALE_BITS.load(Ordering::Relaxed))
}

pub fn set_scale(s: f32) {
    SCALE_BITS.store(s.clamp(0.6, 2.0).to_bits(), Ordering::Relaxed);
}

/// A proportional font id that follows the chosen text size.
pub fn ui_font(size: f32) -> eframe::egui::FontId {
    eframe::egui::FontId::proportional(size * scale())
}

fn run(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd).args(args).stderr(Stdio::null()).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

/// The desktop's UI font as (family, size in points), e.g. ("Cantarell", 10.0).
pub fn desktop_font() -> Option<(String, f32)> {
    let parse = |v: &str| -> Option<(String, f32)> {
        let v = v.trim().trim_matches(|c| c == '\'' || c == '"');
        let (fam, size) = v.rsplit_once(' ')?;
        Some((fam.trim().trim_end_matches(',').to_string(), size.parse().ok()?))
    };
    let c = places::config_home();
    for f in ["gtk-4.0/settings.ini", "gtk-3.0/settings.ini"] {
        if let Ok(t) = std::fs::read_to_string(c.join(f)) {
            for l in t.lines() {
                if let Some(v) = l.trim().strip_prefix("gtk-font-name")
                    && let Some(r) = parse(v.trim_start_matches([' ', '=']))
                {
                    return Some(r);
                }
            }
        }
    }
    for schema in ["org.cinnamon.desktop.interface", "org.gnome.desktop.interface"] {
        if let Some(v) = run("gsettings", &["get", schema, "font-name"])
            && let Some(r) = parse(&v)
        {
            return Some(r);
        }
    }
    None
}

/// When the files `desktop_font` reads from last changed: GTK's settings files and dconf's
/// database, where `gsettings` keeps what it's told.
fn font_files_changed() -> [Option<std::time::SystemTime>; 3] {
    let c = places::config_home();
    let at = |p: PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    [at(c.join("gtk-4.0/settings.ini")), at(c.join("gtk-3.0/settings.ini")), at(c.join("dconf/user"))]
}

/// `desktop_font`, looked up once and again when theme tools change it: every few seconds the
/// files it comes from are looked at, and only when one of them changed is it looked up again.
/// Apps ask every frame, so a lookup runs on a thread and the frame keeps the last answer:
/// without a GTK settings file the lookup runs `gsettings`, which takes several milliseconds.
pub fn desktop_font_cached() -> Option<(String, f32)> {
    use std::sync::Mutex;
    use std::time::{Instant, SystemTime};
    type Cached = Option<(Instant, [Option<SystemTime>; 3], Option<(String, f32)>)>;
    static CACHE: Mutex<Cached> = Mutex::new(None);
    let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    match g.as_mut() {
        Some((t, files, v)) => {
            if t.elapsed().as_secs() >= 5 {
                *t = Instant::now();
                let now = font_files_changed();
                if now != *files {
                    // Marked as read now, so only one lookup is ever under way.
                    *files = now;
                    std::thread::spawn(|| {
                        let v = desktop_font();
                        if let Some((_, _, old)) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                            *old = v;
                        }
                    });
                }
            }
            v.clone()
        }
        None => {
            let files = font_files_changed();
            let v = desktop_font();
            *g = Some((Instant::now(), files, v.clone()));
            v
        }
    }
}

/// Points (as GTK uses them) to egui units: 1pt = 4/3 px at 96 dpi.
pub fn points_to_ui(pt: f32) -> f32 {
    (pt * 4.0 / 3.0).clamp(9.0, 28.0)
}

/// Installed font families that have a regular style, sorted.
pub fn families() -> Vec<String> {
    let text = run("fc-list", &["--format", "%{family[0]}\n", ":style=Regular"]).unwrap_or_default();
    let mut v: Vec<String> = text.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    v.sort_by_key(|a| a.to_lowercase());
    v.dedup();
    v
}

/// A font file ready for egui, shared by the whole process: every egui context that loads the
/// same file (Rivet Shell has one per surface) uses the one copy of its bytes.
pub fn data(path: &Path) -> Option<Arc<eframe::egui::FontData>> {
    let bytes = rivet_mem::shared_file(path)?;
    Some(Arc::new(eframe::egui::FontData::from_blob(bytes, 0)))
}

/// fontconfig's answers, kept for the life of the process: every egui context asks the same
/// questions, and each answer is a program run. Only finds are kept, so a font installed while
/// the app runs is still found.
fn remembered(question: String, ask: impl FnOnce() -> Option<(String, PathBuf)>) -> Option<(String, PathBuf)> {
    static ANSWERS: Mutex<Option<HashMap<String, (String, PathBuf)>>> = Mutex::new(None);
    if let Some(a) = ANSWERS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).get(&question) {
        return Some(a.clone());
    }
    let a = ask()?;
    ANSWERS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(question, a.clone());
    Some(a)
}

/// The file for a family's regular face.
pub fn file_for(family: &str) -> Option<PathBuf> {
    remembered(format!("regular:{family}"), || Some((String::new(), ask_file_for(family)?))).map(|(_, p)| p)
}

fn ask_file_for(family: &str) -> Option<PathBuf> {
    let pattern = format!("{family}:style=Regular");
    let out = run("fc-match", &["-f", "%{family[0]}|%{file}", &pattern])?;
    let (got, file) = out.split_once('|')?;
    // fc-match always answers; only accept it when it really found this family.
    if !got.eq_ignore_ascii_case(family) && family != "sans-serif" {
        return None;
    }
    let p = PathBuf::from(file.trim());
    if p.is_file() { Some(p) } else { None }
}

/// A weight of the interface font other than its regular one. egui has no weight axis, so
/// each weight an app asks for (`LiveLook::set_weights`) is a family of its own: the font's
/// face in that weight, a variable font at that weight, or the nearest the font has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Weight {
    Medium,
    SemiBold,
    Bold,
    ExtraBold,
    Black,
}

impl Weight {
    pub const ALL: [Weight; 5] = [Weight::Medium, Weight::SemiBold, Weight::Bold, Weight::ExtraBold, Weight::Black];

    /// Its style name, as fontconfig and font files name it.
    pub fn style(self) -> &'static str {
        match self {
            Weight::Medium => "Medium",
            Weight::SemiBold => "SemiBold",
            Weight::Bold => "Bold",
            Weight::ExtraBold => "ExtraBold",
            Weight::Black => "Black",
        }
    }

    /// Its value on a variable font's `wght` axis (CSS's numbers).
    pub fn value(self) -> f32 {
        match self {
            Weight::Medium => 500.0,
            Weight::SemiBold => 600.0,
            Weight::Bold => 700.0,
            Weight::ExtraBold => 800.0,
            Weight::Black => 900.0,
        }
    }

    /// The egui family that draws in this weight.
    pub fn family(self) -> eframe::egui::FontFamily {
        eframe::egui::FontFamily::Name(format!("ui-{}", self.style().to_lowercase()).into())
    }

    /// The faces to look for when a font has no face in this weight: this one, then the
    /// nearest, heavier before lighter, so a heavy weight never ends up near regular.
    fn nearest(self) -> Vec<Weight> {
        let mut v = Weight::ALL.to_vec();
        let at = |w: Weight| Weight::ALL.iter().position(|x| *x == w).unwrap_or(0) as i32;
        v.sort_by_key(|w| {
            let d = at(*w) - at(self);
            (d.abs(), d < 0)
        });
        v
    }
}

/// A proportional font id in a weight; the family must be set up by `LiveLook`, which sets
/// up every weight's (one it wasn't asked for draws in the regular face).
pub fn ui_font_weight(size: f32, weight: Weight) -> eframe::egui::FontId {
    eframe::egui::FontId::new(size * scale(), weight.family())
}

/// The face of `family` in a style ("Bold"): its own file, or a named instance of a variable
/// font, at the instance's weight.
fn face_for_style(family: &str, weight: Weight) -> Option<Arc<eframe::egui::FontData>> {
    let style = weight.style();
    let found = remembered(format!("face {style}:{family}"), || {
        let out = run("fc-match", &["-f", "%{family[0]}|%{style[0]}|%{index}|%{file}", &format!("{family}:style={style}")])?;
        let mut it = out.splitn(4, '|');
        let (got, got_style, index, file) = (it.next()?, it.next()?, it.next()?, it.next()?);
        if !got.eq_ignore_ascii_case(family) || !got_style.replace([' ', '-'], "").eq_ignore_ascii_case(style) {
            return None;
        }
        let p = PathBuf::from(file.trim());
        p.is_file().then(|| (index.trim().to_string(), p))
    })?;
    let (index, path) = (found.0.parse::<u32>().unwrap_or(0), found.1);
    let bytes = rivet_mem::shared_file(&path)?;
    let data = eframe::egui::FontData::from_blob(bytes, index & 0xffff);
    // A named instance (fontconfig puts its number in the top half): the same file at a weight.
    let data = if index >> 16 != 0 { at_weight(data, weight)? } else { data };
    Some(Arc::new(data))
}

/// A variable font's face at a weight, held to the font's range; None when it has no weight axis.
fn at_weight(data: eframe::egui::FontData, weight: Weight) -> Option<eframe::egui::FontData> {
    let axis = data.variation_axes().into_iter().find(|a| a.tag == eframe::egui::epaint::text::Tag::new(b"wght"))?;
    let mut tweak = data.tweak.clone();
    tweak.coords.push("wght", weight.value().clamp(axis.range.min, axis.range.max));
    Some(data.tweak(tweak))
}

/// The face to draw each weight in, from the regular face (`regular`, `None` when egui's own
/// font is used) and a way to find a static face (`find`). A variable regular face gives every
/// weight; otherwise a weight without a face takes the nearest one found, heavier first, and
/// none when the font has no other weights at all. Only the `wanted` weights are looked up.
pub fn weight_faces(regular: Option<&eframe::egui::FontData>, wanted: &[Weight], mut find: impl FnMut(Weight) -> Option<Arc<eframe::egui::FontData>>) -> Vec<(Weight, String, Arc<eframe::egui::FontData>)> {
    let mut found: HashMap<Weight, Option<Arc<eframe::egui::FontData>>> = HashMap::new();
    let mut out = Vec::new();
    for &w in wanted {
        if let Some(r) = regular
            && let Some(d) = at_weight(r.clone(), w)
        {
            out.push((w, format!("ui-font-{}", w.style().to_lowercase()), Arc::new(d)));
            continue;
        }
        for near in w.nearest() {
            // Medium falls back only to lighter-than-bold faces: a bold "medium" reads as unread.
            if w == Weight::Medium && near > Weight::SemiBold {
                break;
            }
            if let Some(d) = found.entry(near).or_insert_with(|| find(near)).clone() {
                out.push((w, format!("ui-font-{}", near.style().to_lowercase()), d));
                break;
            }
        }
    }
    out
}

/// The face of `family` (its regular face `regular`) in one weight, as `weight_faces` finds it;
/// None when the font has no heavier or lighter face to give.
pub fn weight_face(family: Option<&str>, regular: Option<&eframe::egui::FontData>, weight: Weight) -> Option<Arc<eframe::egui::FontData>> {
    weight_faces(regular, &[weight], |w| family.and_then(|f| face_for_style(f, w))).into_iter().next().map(|(_, _, d)| d)
}

/// Set up every weight's family in `defs`: the interface's family (`family`, its regular face
/// `regular`) in the `wanted` weights, and the regular face for the rest. Call after the
/// interface font is first in the Proportional family.
pub fn add_weights(defs: &mut eframe::egui::FontDefinitions, family: Option<&str>, regular: Option<&eframe::egui::FontData>, wanted: &[Weight]) {
    let faces = weight_faces(regular, wanted, |w| family.and_then(|f| face_for_style(f, w)));
    insert_weights(defs, &faces);
}

fn insert_weights(defs: &mut eframe::egui::FontDefinitions, faces: &[(Weight, String, Arc<eframe::egui::FontData>)]) {
    let base: Vec<String> = defs.families.get(&eframe::egui::FontFamily::Proportional).cloned().unwrap_or_default();
    for w in Weight::ALL {
        let mut list = base.clone();
        if let Some((_, key, data)) = faces.iter().find(|(x, _, _)| *x == w) {
            defs.font_data.insert(key.clone(), data.clone());
            list.insert(0, key.clone());
        }
        defs.families.insert(w.family(), list);
    }
}

/// Installed monospace families (for the monospace font picker), sorted.
pub fn mono_families() -> Vec<String> {
    let text = run("fc-list", &["--format", "%{family[0]}\n", ":spacing=mono:style=Regular"]).unwrap_or_default();
    let mut v: Vec<String> = text.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    v.sort_by_key(|a| a.to_lowercase());
    v.dedup();
    v
}

/// The system's monospace family name, looked up once (for the "System (…)" entry).
pub fn system_mono_name() -> String {
    static NAME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    NAME.get_or_init(|| resolve_mono("").map(|(f, _)| f).unwrap_or_else(|| "Monospace".into())).clone()
}

/// The monospace font file: the chosen family, else the system's "monospace".
pub fn resolve_mono(choice: &str) -> Option<(String, PathBuf)> {
    if !choice.is_empty()
        && let Some(p) = file_for(choice)
    {
        return Some((choice.to_string(), p));
    }
    remembered("system monospace".into(), || {
        let out = run("fc-match", &["-f", "%{family[0]}|%{file}", "monospace:style=Regular"])?;
        let (fam, file) = out.split_once('|')?;
        let p = PathBuf::from(file.trim());
        p.is_file().then(|| (fam.to_string(), p))
    })
}

/// Fallback when fontconfig's tools are missing: look for a few common files.
fn common_sans() -> Option<PathBuf> {
    let candidates = ["NotoSans-Regular.ttf", "Cantarell-Regular.otf", "Ubuntu-R.ttf", "DejaVuSans.ttf", "LiberationSans-Regular.ttf"];
    for c in candidates {
        let mut stack = vec![(PathBuf::from("/usr/share/fonts"), 0), (PathBuf::from("/usr/local/share/fonts"), 0), (places::data_home().join("fonts"), 0)];
        while let Some((d, depth)) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() && depth < 3 {
                    stack.push((p, depth + 1));
                } else if e.file_name().to_string_lossy() == c {
                    return Some(p);
                }
            }
        }
    }
    None
}

/// Resolve the font file to use: the chosen family, else the desktop's, else a common sans.
pub fn resolve(choice: &str) -> Option<(String, PathBuf)> {
    if !choice.is_empty()
        && let Some(p) = file_for(choice)
    {
        return Some((choice.to_string(), p));
    }
    if let Some((fam, _)) = desktop_font_cached()
        && let Some(p) = file_for(&fam)
    {
        return Some((fam, p));
    }
    remembered("system sans".into(), || {
        let p = file_for("sans-serif").or_else(common_sans)?;
        // Its family name (as fontconfig knows it), so its bold face can be found too.
        let name = run("fc-scan", &["-f", "%{family[0]}", &p.to_string_lossy()]).map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Sans".into()));
        Some((name, p))
    })
}

/// Finds a font for any character the app's fonts don't have (an emoji or a symbol in a
/// window title, say), by asking fontconfig, so nothing is drawn as an empty box.
struct FcFallback;

impl eframe::egui::FontProvider for FcFallback {
    fn font_for(&self, request: &eframe::egui::FallbackRequest<'_>) -> Option<eframe::egui::FontInsert> {
        use std::collections::HashMap;
        use std::sync::Mutex;
        let c = request.cluster.chars().next()?;
        let base = if *request.family == eframe::egui::FontFamily::Monospace { "monospace" } else { "sans-serif" };
        let out = run("fc-match", &["-f", "%{file}|%{index}", &format!("{base}:charset={:x}", c as u32)])?;
        let (file, index) = out.trim().split_once('|')?;
        let index: u32 = index.trim().parse().unwrap_or(0);
        // Each file is read once and shared (there are only ever a few).
        static LOADED: Mutex<Option<HashMap<String, eframe::egui::epaint::text::Blob>>> = Mutex::new(None);
        let mut g = LOADED.lock().unwrap_or_else(|e| e.into_inner());
        let map = g.get_or_insert_with(HashMap::new);
        let blob = match map.get(file) {
            Some(b) => b.clone(),
            None => {
                let b: eframe::egui::epaint::text::Blob = std::sync::Arc::new(std::fs::read(file).ok()?);
                map.insert(file.to_string(), b.clone());
                b
            }
        };
        let data = eframe::egui::FontData::from_blob(blob, index);
        Some(eframe::egui::FontInsert::new(&format!("fallback:{file}#{index}"), data, Vec::new()))
    }
}

/// Use the fontconfig fallback for characters no loaded font has.
pub fn install_fallback(ctx: &eframe::egui::Context) {
    ctx.set_font_providers(vec![std::sync::Arc::new(FcFallback)]);
}

/// Set an app's fonts from faces it has already loaded (one loaded on a worker, so the window
/// opens without waiting): `ui` first for the interface (None: the usual), `mono` first for
/// monospace, and with `mono_everywhere` (a terminal look) first for the interface too. The
/// editor's families draw in the interface's font, its bold one in `bold` when given, so
/// headings drawn with `ink::heavy` have their letters.
pub fn set_loaded(ctx: &eframe::egui::Context, ui: Option<Arc<eframe::egui::FontData>>, mono: Option<Arc<eframe::egui::FontData>>, bold: Option<Arc<eframe::egui::FontData>>, mono_everywhere: bool) {
    use eframe::egui::{FontDefinitions, FontFamily};
    let mut defs = FontDefinitions::default();
    if let Some(data) = ui {
        defs.font_data.insert("ui-font".into(), data);
        defs.families.entry(FontFamily::Proportional).or_default().insert(0, "ui-font".into());
    }
    if let Some(data) = mono {
        defs.font_data.insert("mono-font".into(), data);
        defs.families.entry(FontFamily::Monospace).or_default().insert(0, "mono-font".into());
        if mono_everywhere {
            defs.families.entry(FontFamily::Proportional).or_default().insert(0, "mono-font".into());
        }
    }
    let ui_list = defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mut bold_list = ui_list.clone();
    if let Some(data) = bold.filter(|_| !mono_everywhere) {
        defs.font_data.insert("editor-bold".into(), data);
        bold_list.insert(0, "editor-bold".into());
    }
    defs.families.insert(crate::live::editor_family(), ui_list);
    defs.families.insert(crate::live::editor_bold_family(), bold_list);
    ctx.set_fonts(defs);
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{FontDefinitions, FontFamily};

    fn some_face() -> Arc<eframe::egui::FontData> {
        FontDefinitions::default().font_data.into_values().next().unwrap()
    }

    #[test]
    fn a_missing_weight_takes_the_nearest_heavier_first() {
        assert_eq!(Weight::ExtraBold.nearest(), [Weight::ExtraBold, Weight::Black, Weight::Bold, Weight::SemiBold, Weight::Medium]);
        assert_eq!(Weight::Bold.nearest()[..3], [Weight::Bold, Weight::ExtraBold, Weight::SemiBold]);
    }

    #[test]
    fn a_font_with_only_bold_draws_heavy_weights_in_it_and_medium_in_regular() {
        let mut asked = Vec::new();
        let faces = weight_faces(None, &[Weight::Medium, Weight::ExtraBold, Weight::Bold], |w| {
            asked.push(w);
            (w == Weight::Bold).then(some_face)
        });
        let keys: Vec<(Weight, &str)> = faces.iter().map(|(w, k, _)| (*w, k.as_str())).collect();
        assert_eq!(keys, [(Weight::ExtraBold, "ui-font-bold"), (Weight::Bold, "ui-font-bold")]);
        assert_eq!(asked.iter().filter(|w| **w == Weight::Bold).count(), 1, "each face is looked for once");
    }

    #[test]
    fn every_weight_has_a_family_even_with_no_faces() {
        let mut defs = FontDefinitions::default();
        add_weights(&mut defs, None, None, &[Weight::Bold]);
        let base = defs.families[&FontFamily::Proportional].clone();
        for w in Weight::ALL {
            assert_eq!(defs.families[&w.family()], base);
        }
    }

    #[test]
    fn a_weight_found_comes_before_the_regular_face() {
        let mut defs = FontDefinitions::default();
        let base = defs.families[&FontFamily::Proportional].clone();
        let faces = weight_faces(None, &[Weight::Black], |w| (w == Weight::Black).then(some_face));
        insert_weights(&mut defs, &faces);
        let black = &defs.families[&Weight::Black.family()];
        assert_eq!(black[0], "ui-font-black");
        assert_eq!(black[1..], base[..]);
        assert!(defs.font_data.contains_key("ui-font-black"));
        assert_eq!(defs.families[&Weight::Bold.family()], base);
    }
}
