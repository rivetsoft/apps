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

/// One face in a font file, as fontconfig names it: a collection (`.ttc`) holds several, and
/// the top half of `index` is the named instance of a variable font.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontFile {
    pub path: PathBuf,
    pub index: u32,
}

impl FontFile {
    /// From fontconfig's `%{index}` and `%{file}`; None when the file isn't there.
    fn found(index: &str, file: &str) -> Option<FontFile> {
        let path = PathBuf::from(file.trim());
        path.is_file().then(|| FontFile { path, index: index.trim().parse().unwrap_or(0) })
    }
}

/// A font's face ready for egui, shared by the whole process: every egui context that loads the
/// same file (Rivet Shell has one per surface) uses the one copy of its bytes.
pub fn data(font: &FontFile) -> Option<Arc<eframe::egui::FontData>> {
    let data = eframe::egui::FontData::from_blob(blob(&font.path)?, font.index & 0xffff);
    // A named instance of a variable font, at its regular weight.
    let data = if font.index >> 16 != 0 { at_wght(data.clone(), 400.0).unwrap_or(data) } else { data };
    Some(Arc::new(data))
}

/// A font file's bytes, once per process: mapped where it can be (`rivet_mem::mapped_file`),
/// so a big font (a CJK one is 20 to 30 MB, and fontconfig's sans-serif in a Japanese or
/// Chinese locale) costs only the glyphs drawn, else read.
fn blob(path: &Path) -> Option<eframe::egui::epaint::text::Blob> {
    match rivet_mem::mapped_file(path) {
        Some(m) => Some(m),
        None => Some(rivet_mem::shared_file(path)?),
    }
}

/// fontconfig's answers, kept for the life of the process: every egui context asks the same
/// questions, and each answer is a program run. Only finds are kept, so a font installed while
/// the app runs is still found.
fn remembered(question: String, ask: impl FnOnce() -> Option<(String, FontFile)>) -> Option<(String, FontFile)> {
    static ANSWERS: Mutex<Option<HashMap<String, (String, FontFile)>>> = Mutex::new(None);
    if let Some(a) = ANSWERS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).get(&question) {
        return Some(a.clone());
    }
    let a = ask()?;
    ANSWERS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(question, a.clone());
    Some(a)
}

/// A family's regular face.
pub fn file_for(family: &str) -> Option<FontFile> {
    regular(family).map(|(_, f)| f)
}

/// A family's regular face, with the family name fontconfig gives it.
fn regular(family: &str) -> Option<(String, FontFile)> {
    remembered(format!("regular:{family}"), || {
        let pattern = format!("{family}:style=Regular");
        let out = run("fc-match", &["-f", "%{family[0]}|%{index}|%{file}", &pattern])?;
        let (got, font) = matched(&out)?;
        // fc-match always answers; only accept it when it really found this family.
        (got.eq_ignore_ascii_case(family) || family == "sans-serif").then_some((got, font))
    })
}

/// fontconfig's `%{family[0]}|%{index}|%{file}` answer.
fn matched(out: &str) -> Option<(String, FontFile)> {
    let mut it = out.splitn(3, '|');
    let (family, index, file) = (it.next()?, it.next()?, it.next()?);
    Some((family.to_string(), FontFile::found(index, file)?))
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
        Some((got.to_string(), FontFile::found(index, file)?))
    })?;
    let index = found.1.index;
    let data = eframe::egui::FontData::from_blob(blob(&found.1.path)?, index & 0xffff);
    // A named instance (fontconfig puts its number in the top half): the same file at a weight.
    let data = if index >> 16 != 0 { at_weight(data, weight)? } else { data };
    Some(Arc::new(data))
}

/// A variable font's face at a weight, held to the font's range; None when it has no weight axis.
fn at_weight(data: eframe::egui::FontData, weight: Weight) -> Option<eframe::egui::FontData> {
    at_wght(data, weight.value())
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

/// The monospace font: the chosen family, else the system's "monospace".
pub fn resolve_mono(choice: &str) -> Option<(String, FontFile)> {
    if !choice.is_empty()
        && let Some(f) = file_for(choice)
    {
        return Some((choice.to_string(), f));
    }
    remembered("system monospace".into(), || matched(&run("fc-match", &["-f", "%{family[0]}|%{index}|%{file}", "monospace:style=Regular"])?))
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

/// Resolve the font to use: the chosen family, else the desktop's, else a common sans.
pub fn resolve(choice: &str) -> Option<(String, FontFile)> {
    if !choice.is_empty()
        && let Some(f) = file_for(choice)
    {
        return Some((choice.to_string(), f));
    }
    if let Some((fam, _)) = desktop_font_cached()
        && let Some(f) = file_for(&fam)
    {
        return Some((fam, f));
    }
    // Its family name (as fontconfig knows it) comes with it, so its bold face can be found too.
    regular("sans-serif").or_else(|| {
        remembered("common sans".into(), || {
            let path = common_sans()?;
            let name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Sans".into());
            Some((name, FontFile { path, index: 0 }))
        })
    })
}

/// Characters written in Chinese, Japanese or Korean: Han, kana, hangul, bopomofo, and their
/// punctuation and full-width forms. The interface font has none of them.
pub fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x1100..=0x11FF | 0x2E80..=0x2FDF | 0x2FF0..=0x31FF | 0x3200..=0x33FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xA960..=0xA97F | 0xAC00..=0xD7FF | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFFEF | 0x20000..=0x3FFFF)
}

/// The language whose glyphs to draw Han characters in, as fontconfig names it: the same
/// character is drawn differently in Japanese and in Chinese (`rivet_i18n::cjk`).
pub fn cjk_lang() -> Option<&'static str> {
    rivet_i18n::cjk()
}

/// The CJK language the interface's words are in, when they are.
fn ui_cjk_lang() -> Option<&'static str> {
    match rivet_i18n::lang() {
        "ja" => Some("ja"),
        "zh-CN" => Some("zh-cn"),
        _ => None,
    }
}

/// The system's font for a CJK language (`ja`, `zh-cn`): what fontconfig picks for sans-serif
/// in that language (Noto Sans CJK, Source Han Sans, WenQuanYi), only when it covers the
/// language. Mapped rather than read (`blob`), so its 20 to 30 MB stay in the page cache and
/// only the glyphs drawn count toward the app; every egui context shares it.
/// `weight` None is its regular face. None when no such font is installed.
pub fn cjk_face(lang: &str, weight: Option<Weight>) -> Option<Arc<eframe::egui::FontData>> {
    type Faces = HashMap<(String, Option<Weight>), Arc<eframe::egui::FontData>>;
    static FACES: Mutex<Option<Faces>> = Mutex::new(None);
    let key = (lang.to_string(), weight);
    if let Some(d) = FACES.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).get(&key) {
        return Some(d.clone());
    }
    let style = weight.map_or("Regular", Weight::style);
    let (_, font) = remembered(format!("cjk {lang} {style}"), || {
        let out = run("fc-match", &["-f", "%{family[0]}\n%{style[0]}\n%{index}\n%{file}\n%{lang}", &format!("sans-serif:lang={lang}:style={style}")])?;
        let mut it = out.split('\n');
        let (family, _style, index, file, langs) = (it.next()?, it.next()?, it.next()?, it.next()?, it.next()?);
        if !langs.split('|').any(|l| l.eq_ignore_ascii_case(lang)) {
            return None;
        }
        Some((family.to_string(), FontFile::found(index, file)?))
    })?;
    let data = eframe::egui::FontData::from_blob(blob(&font.path)?, font.index & 0xffff);
    // A variable font (Noto Sans CJK's -VF files) is set to the weight, regular at 400.
    let data = at_wght(data.clone(), weight.map_or(400.0, Weight::value)).unwrap_or(data);
    let data = Arc::new(data);
    FACES.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(key, data.clone());
    Some(data)
}

/// A variable font's face at a `wght` value, held to the font's range.
fn at_wght(data: eframe::egui::FontData, value: f32) -> Option<eframe::egui::FontData> {
    let axis = data.variation_axes().into_iter().find(|a| a.tag == eframe::egui::epaint::text::Tag::new(b"wght"))?;
    let mut tweak = data.tweak.clone();
    tweak.coords.push("wght", value.clamp(axis.range.min, axis.range.max));
    Some(data.tweak(tweak))
}

/// Put the CJK font in every family when the interface's words are Japanese or Chinese, right
/// after each family's first font, so Latin letters keep the interface font and every Han or
/// kana character is drawn from the start in the language's own glyphs (a heavy family gets the
/// font in its weight). For any other language nothing is loaded here; a CJK character in a
/// file's name still draws, through the fallback (`install_fallback`), which loads the font the
/// first time one is shown.
pub fn add_cjk(defs: &mut eframe::egui::FontDefinitions) {
    if let Some(lang) = ui_cjk_lang() {
        add_cjk_for(defs, lang);
    }
}

fn add_cjk_for(defs: &mut eframe::egui::FontDefinitions, lang: &str) {
    let Some(regular) = cjk_face(lang, None) else { return };
    let weight_of = |f: &eframe::egui::FontFamily| Weight::ALL.into_iter().find(|w| w.family() == *f).or((*f == crate::live::editor_bold_family()).then_some(Weight::Bold));
    let families: Vec<eframe::egui::FontFamily> = defs.families.keys().cloned().collect();
    for family in families {
        let (key, data) = match weight_of(&family).and_then(|w| Some((w, cjk_face(lang, Some(w))?))) {
            Some((w, d)) => (format!("cjk-{}", w.style().to_lowercase()), d),
            None => ("cjk".to_string(), regular.clone()),
        };
        defs.font_data.insert(key.clone(), data);
        let list = defs.families.entry(family).or_default();
        list.retain(|k| *k != key);
        let at = usize::from(!list.is_empty());
        list.insert(at, key);
    }
}

/// Finds a font for any character the app's fonts don't have (an emoji or a symbol in a
/// window title, say), by asking fontconfig, so nothing is drawn as an empty box. A Chinese,
/// Japanese or Korean character gets the font for the person's CJK language (`cjk_face`), in
/// the family's weight, so a name mixing Han and kana is drawn in one font.
struct FcFallback;

impl eframe::egui::FontProvider for FcFallback {
    fn font_for(&self, request: &eframe::egui::FallbackRequest<'_>) -> Option<eframe::egui::FontInsert> {
        let c = request.cluster.chars().next()?;
        let weight = Weight::ALL.into_iter().find(|w| w.family() == *request.family);
        if is_cjk(c)
            && let Some(lang) = cjk_lang().or_else(|| script_lang(c))
            && let Some(data) = weight.and_then(|w| cjk_face(lang, Some(w))).or_else(|| cjk_face(lang, None))
        {
            let name = format!("cjk-fallback:{lang}:{}", weight.map_or("regular", Weight::style));
            return Some(eframe::egui::FontInsert::new(&name, Arc::unwrap_or_clone(data), Vec::new()));
        }
        if wants_color(request.cluster)
            && let Some((_, font)) = color_emoji(c)
            && let Some(data) = data(&font)
        {
            return Some(eframe::egui::FontInsert::new(&format!("fallback:{}#{}", font.path.display(), font.index), Arc::unwrap_or_clone(data), Vec::new()));
        }
        let base = if *request.family == eframe::egui::FontFamily::Monospace { "monospace" } else { "sans-serif" };
        let out = run("fc-match", &["-f", "%{file}|%{index}", &format!("{base}:charset={:x}", c as u32)])?;
        let (file, index) = out.trim().split_once('|')?;
        let index: u32 = index.trim().parse().unwrap_or(0);
        // Once per file, mapped where it can be: there are only ever a few, and some are big.
        let data = eframe::egui::FontData::from_blob(blob(Path::new(file))?, index & 0xffff);
        // A named instance of a variable font (its number in the top half) at its regular weight.
        let data = if index >> 16 != 0 { at_wght(data.clone(), 400.0).unwrap_or(data) } else { data };
        Some(eframe::egui::FontInsert::new(&format!("fallback:{file}#{index}"), data, Vec::new()))
    }
}

/// Whether a cluster is an emoji to draw in color: one asked for with VS16 (U+FE0F), or a
/// character shown as an emoji unless asked otherwise (Unicode's Emoji_Presentation), such as
/// 🚀 or ☕. Symbols drawn as text by default (✓, ★, ♥) aren't.
fn wants_color(cluster: &str) -> bool {
    let mut chars = cluster.chars();
    let Some(c) = chars.next() else { return false };
    if cluster.contains('\u{FE0E}') {
        return false;
    }
    cluster.contains('\u{FE0F}')
        || matches!(c as u32,
            0x1F004 | 0x1F0CF | 0x1F18E | 0x1F191..=0x1F19A | 0x1F1E6..=0x1F1FF | 0x1F201 | 0x1F21A | 0x1F22F | 0x1F232..=0x1F236 | 0x1F238..=0x1F23A | 0x1F250..=0x1F251
            | 0x1F300..=0x1F64F | 0x1F680..=0x1F6FF | 0x1F7E0..=0x1F7F0 | 0x1F90C..=0x1F9FF | 0x1FA70..=0x1FAFF
            | 0x231A..=0x231B | 0x23E9..=0x23EC | 0x23F0 | 0x23F3 | 0x25FD..=0x25FE | 0x2614..=0x2615 | 0x2648..=0x2653 | 0x267F | 0x2693 | 0x26A1 | 0x26AA..=0x26AB
            | 0x26BD..=0x26BE | 0x26C4..=0x26C5 | 0x26CE | 0x26D4 | 0x26EA | 0x26F2..=0x26F3 | 0x26F5 | 0x26FA | 0x26FD | 0x2705 | 0x270A..=0x270B | 0x2728 | 0x274C | 0x274E
            | 0x2753..=0x2755 | 0x2757 | 0x2795..=0x2797 | 0x27B0 | 0x27BF | 0x2B1B..=0x2B1C | 0x2B50 | 0x2B55)
}

/// A color emoji font with `c` in it: Noto Color Emoji, else Twemoji, else any color font
/// fontconfig knows. None when none has it, and the character goes to the general fallback,
/// which may draw it in black and white (Symbola, Noto Emoji).
fn color_emoji(c: char) -> Option<(String, FontFile)> {
    remembered(format!("color-emoji:{:x}", c as u32), || {
        let out = run("fc-list", &["-f", "%{family[0]}|%{index}|%{file}\n", &format!(":color=true:charset={:x}", c as u32)])?;
        pick_color_emoji(&out)
    })
}

/// The preferred font from fc-list's lines.
fn pick_color_emoji(out: &str) -> Option<(String, FontFile)> {
    let found: Vec<(String, FontFile)> = out.lines().filter_map(matched).collect();
    let rank = |f: &str| ["noto color emoji", "twemoji"].iter().position(|n| f.to_lowercase().contains(n)).unwrap_or(2);
    found.into_iter().min_by_key(|(f, _)| rank(f))
}

/// The CJK language a character can only be, when no locale says which: kana is Japanese,
/// hangul Korean. Han alone is left to fontconfig.
fn script_lang(c: char) -> Option<&'static str> {
    match c as u32 {
        0x3040..=0x30FF | 0x31F0..=0x31FF | 0xFF66..=0xFF9F => Some("ja"),
        0x1100..=0x11FF | 0x3130..=0x318F | 0xA960..=0xA97F | 0xAC00..=0xD7FF => Some("ko"),
        _ => None,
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
    add_cjk(&mut defs);
    ctx.set_fonts(defs);
    install_fallback(ctx);
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{FontDefinitions, FontFamily};

    fn some_face() -> Arc<eframe::egui::FontData> {
        FontDefinitions::default().font_data.into_values().next().unwrap()
    }

    #[test]
    fn emoji_ask_for_color_and_text_symbols_dont() {
        for s in ["🚀", "📊", "☕", "🎉", "🇺🇸", "👍🏽", "❤\u{FE0F}", "⭐", "✅"] {
            assert!(wants_color(s), "{s}");
        }
        for s in ["a", "✓", "★", "♥", "→", "©", "☕\u{FE0E}", "漢", ""] {
            assert!(!wants_color(s), "{s:?}");
        }
    }

    #[test]
    fn noto_color_emoji_comes_first_then_twemoji() {
        // Any file that's there stands in for the fonts: only the families are compared.
        let f = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
        let out = format!("Some Color Font|0|{f}\nTwemoji|0|{f}\nNoto Color Emoji|0|{f}\n");
        assert_eq!(pick_color_emoji(&out).unwrap().0, "Noto Color Emoji");
        assert_eq!(pick_color_emoji(&format!("Some Color Font|0|{f}\nTwemoji Mozilla|0|{f}\n")).unwrap().0, "Twemoji Mozilla");
        assert_eq!(pick_color_emoji(&format!("Some Color Font|0|{f}\n")).unwrap().0, "Some Color Font");
        assert!(pick_color_emoji("").is_none());
    }

    #[test]
    fn a_color_font_is_found_for_emoji_when_one_is_installed() {
        // Only where fontconfig knows a color emoji font: CI's runners may have none.
        if run("fc-list", &[":color=true"]).is_none_or(|o| o.trim().is_empty()) {
            return;
        }
        for c in ['🚀', '📊'] {
            assert!(color_emoji(c).is_some(), "{c}");
        }
    }

    #[test]
    fn han_kana_and_hangul_are_cjk_and_latin_isnt() {
        for c in ['漢', 'か', 'カ', '한', '。', '「', '（', 'Ａ', '𠀋'] {
            assert!(is_cjk(c), "{c}");
        }
        for c in ['a', 'é', 'Ж', '…', '—', '😀'] {
            assert!(!is_cjk(c), "{c}");
        }
        assert_eq!(script_lang('か'), Some("ja"));
        assert_eq!(script_lang('한'), Some("ko"));
        assert_eq!(script_lang('漢'), None);
    }

    #[test]
    fn the_cjk_font_comes_after_each_familys_latin_font_in_its_weight() {
        // Only where a CJK font is installed: CI's runners have none, and that's checked below.
        if cjk_face("ja", None).is_none() {
            return;
        }
        let mut defs = FontDefinitions::default();
        add_weights(&mut defs, None, None, &[Weight::Bold]);
        let latin = defs.families[&FontFamily::Proportional][0].clone();
        add_cjk_for(&mut defs, "ja");
        assert_eq!(defs.families[&FontFamily::Proportional][..2], [latin.clone(), "cjk".to_string()]);
        assert_eq!(defs.families[&Weight::Bold.family()][1], "cjk-bold");
        assert_eq!(defs.families[&FontFamily::Monospace][1], "cjk");
        let regular = cjk_face("ja", None).unwrap();
        assert!(Arc::ptr_eq(&regular, &cjk_face("ja", None).unwrap()), "every context shares one face");
        add_cjk_for(&mut defs, "ja");
        assert_eq!(defs.families[&FontFamily::Proportional].iter().filter(|k| *k == "cjk").count(), 1);
    }

    #[test]
    fn a_face_inside_a_collection_is_the_one_loaded() {
        // fontconfig's answer under Japanese: the monospace face of a .ttc, not its first.
        let file = std::env::current_exe().unwrap();
        let (family, font) = matched(&format!("Noto Sans Mono CJK KR|6|{}", file.display())).unwrap();
        assert_eq!((family.as_str(), font.index), ("Noto Sans Mono CJK KR", 6));
        assert_eq!(data(&font).unwrap().index, 6);
        // A variable font's named instance, in the top half, isn't a face number.
        assert_eq!(data(&FontFile { index: (2 << 16) | 3, ..font }).unwrap().index, 3);
    }

    #[test]
    fn no_cjk_font_leaves_the_families_alone() {
        if cjk_face("zz", None).is_some() {
            return;
        }
        let mut defs = FontDefinitions::default();
        let before = defs.families.clone();
        add_cjk_for(&mut defs, "zz");
        assert_eq!(defs.families, before);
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
