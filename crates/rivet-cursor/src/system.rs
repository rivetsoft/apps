//! The system's Xcursor themes: a folder with a `cursors` folder in it, in one of
//! [crate::icon_dirs].

use crate::{Cursor, Image};

/// Every Xcursor theme here, by its folder's name and the name its `index.theme` gives it,
/// sorted by name. `default` is left out: it's only which of the others is the default. So are
/// the ones `rivet-cursors` wrote ([crate::export]), which are Rivet's or a plugin's, listed
/// as themselves.
pub fn themes() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for dir in crate::icon_dirs() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let Some(id) = e.file_name().to_str().map(String::from) else { continue };
            if id == "default" || id.starts_with('.') || out.iter().any(|(i, _)| *i == id) || !e.path().join("cursors").is_dir() || crate::export::written_id(&e.path()).is_some() {
                continue;
            }
            let name = std::fs::read_to_string(e.path().join("index.theme")).ok().and_then(|t| t.lines().find_map(|l| l.trim().strip_prefix("Name=").map(|n| n.trim().to_string()))).filter(|n| !n.is_empty()).unwrap_or_else(|| id.clone());
            out.push((id, name));
        }
    }
    out.sort_by_key(|(id, name)| (name.to_lowercase(), id.clone()));
    out
}

/// True when an Xcursor theme by this name is here.
pub fn exists(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\0']) && crate::icon_dirs().iter().any(|d| d.join(name).join("cursors").is_dir())
}

/// A cursor from an Xcursor theme: the pictures nearest `size` at `scale`, with their frames.
/// One with no picture that big comes at its own scale, and the compositor scales it up.
pub fn cursor(theme: &xcursor::CursorTheme, name: &str, size: u32, scale: f64) -> Option<Cursor> {
    let path = theme.load_icon(name)?;
    let bytes = std::fs::read(path).ok()?;
    let images = xcursor::parser::parse_xcursor(&bytes)?;
    let want = (size as f64 * scale).round() as i64;
    let nearest = images.iter().min_by_key(|i| (i.size as i64 - want).abs())?.size;
    let scale = (nearest as f64 / size as f64).clamp(0.25, scale.max(1.0));
    let frames: Vec<&xcursor::parser::Image> = images.iter().filter(|i| i.size == nearest).collect();
    let delay_ms = if frames.len() > 1 { frames[0].delay.max(16) } else { 0 };
    let frames = frames.into_iter().map(|img| Image { width: img.width, height: img.height, pixels: img.pixels_rgba.clone(), hot: (img.xhot, img.yhot), scale }).collect();
    Some(Cursor { frames, delay_ms })
}
