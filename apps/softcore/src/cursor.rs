//! The pointer's pictures (rivet-cursor, docs/cursors.md). With `cursor_theme` empty they're
//! Rivet's own for the desktop's style, so choosing Retro in Rivet Shell brings Retro's cursors;
//! else the theme it names, Rivet's, a plugin's or an Xcursor theme, or `system` for
//! XCURSOR_THEME. A shape the theme doesn't have comes from the desktop's Xcursor theme. Each is
//! drawn for the exact scale of the display it's on, fractional scales included, so one of its
//! pixels is one of the display's.

use std::collections::HashMap;

use rivet_cursor::{Choice, Cursor, Image, Look, Theme};
use smithay::backend::allocator::Fourcc;
use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::element::memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement};
use smithay::backend::renderer::{ImportMem, Renderer};
use smithay::input::pointer::CursorIcon;
use smithay::utils::{Logical, Physical, Point, Rectangle, Transform};

/// What the pictures are drawn from: the setting, the size, the style and the accent.
#[derive(Clone, PartialEq, Debug)]
struct Key {
    choice: Choice,
    size: u32,
    look: Look,
    accent: [u8; 3],
}

impl Key {
    /// Only what changes the pictures: the style only while it's followed, the accent only for
    /// Rivet's own.
    fn counts(&self) -> Key {
        let style = matches!(self.choice, Choice::Style);
        let rivet = style || matches!(&self.choice, Choice::Theme(id) if id.starts_with("rivet-"));
        Key { choice: self.choice.clone(), size: self.size, look: if style { self.look } else { Look::Modern }, accent: if rivet { self.accent } else { [0; 3] } }
    }
}

/// One frame, ready to draw: the picture, its hot spot and its size, both in logical pixels,
/// and the whole of its picture in the buffer's own units, which it's drawn from.
#[derive(Clone)]
pub struct Frame {
    pub buffer: MemoryRenderBuffer,
    pub hot: (f64, f64),
    pub size: (i32, i32),
    pub src: Rectangle<f64, Logical>,
}

/// A cursor's frames, and how long each shows (0: still).
#[derive(Clone)]
struct Loaded {
    frames: Vec<Frame>,
    delay_ms: u32,
}

fn frame(img: &Image) -> Frame {
    let buffer = MemoryRenderBuffer::from_slice(&img.pixels, Fourcc::Argb8888, (img.width as i32, img.height as i32), 1, Transform::Normal, None);
    // Drawn at its logical size from all of its pixels: left to Smithay, the part drawn would be
    // the logical size in pixels, the top-left corner of a picture drawn for a scale past one.
    let src = Rectangle::from_size((img.width as f64, img.height as f64).into());
    Frame { buffer, hot: (img.hot.0 as f64 / img.scale, img.hot.1 as f64 / img.scale), size: img.logical(), src }
}

impl Frame {
    /// What draws it with its top left at `loc`: at its logical size, from all of its pixels.
    pub fn element<R>(&self, renderer: &mut R, loc: Point<f64, Physical>) -> Result<MemoryRenderBufferRenderElement<R>, R::Error>
    where
        R: Renderer + ImportMem,
        R::TextureId: Send + Clone + 'static,
    {
        MemoryRenderBufferRenderElement::from_buffer(renderer, loc, &self.buffer, None, Some(self.src), Some(self.size.into()), Kind::Cursor)
    }
}

fn loaded(c: Cursor) -> Option<Loaded> {
    let frames: Vec<Frame> = c.frames.iter().map(frame).collect();
    (!frames.is_empty()).then_some(Loaded { frames, delay_ms: c.delay_ms })
}

/// The installed Xcursor theme for `cursor_theme=` (`choice`) in a style (`look`): see
/// `Cursors::xcursor_theme`. The Settings portal tells apps it too (`appearance.rs`).
pub fn xcursor_theme(choice: &Choice, look: Look) -> Option<String> {
    use rivet_cursor::export;
    let id = match choice {
        Choice::Style => rivet_cursor::rivet_id(look),
        Choice::Theme(id) => id.clone(),
        Choice::System => return None,
    };
    if !id.starts_with("rivet-") && !id.contains('/') {
        return rivet_cursor::system::exists(&id).then_some(id);
    }
    let folder = export::folder_name(&id);
    rivet_cursor::icon_dirs().iter().any(|d| export::written_id(&d.join(&folder)).as_deref() == Some(id.as_str())).then_some(folder)
}

pub struct Cursors {
    theme: Theme,
    /// The desktop's Xcursor theme, for shapes the chosen one doesn't have (None: it's the chosen one).
    system: Option<Theme>,
    key: Key,
    /// By name and scale (its bits); None: no theme has it.
    loaded: HashMap<(String, u64), Option<Loaded>>,
}

impl Cursors {
    pub fn new(theme: &str, size: u32, style: rivet_look::style::Style, accent: [u8; 3]) -> Cursors {
        let key = Key { choice: Choice::parse(theme), size, look: Look::parse(style.name()).unwrap_or_default(), accent };
        let system = (key.choice != Choice::System).then(Theme::system);
        let theme = match &key.choice {
            Choice::Theme(id) => Theme::open(id, accent).unwrap_or_else(|| {
                tracing::warn!("cursor_theme={id}: there's no such cursor theme here, so the pointer is drawn from {}", if id.contains('/') || id.starts_with("rivet-") { "the style's" } else { "the desktop's Xcursor theme" });
                Theme::fallback(id, key.look, accent)
            }),
            c => Theme::choose(c, key.look, accent),
        };
        Cursors { theme, system, key, loaded: HashMap::new() }
    }

    /// Draws them again when the setting, the style or the accent changed. True when it did.
    pub fn update(&mut self, theme: &str, size: u32, style: rivet_look::style::Style, accent: [u8; 3]) -> bool {
        let new = Cursors::new(theme, size, style, accent);
        if new.key.counts() == self.key.counts() {
            return false;
        }
        *self = new;
        true
    }

    fn load(&self, icon: CursorIcon, scale: f64) -> Option<Loaded> {
        let (name, also, size) = (icon.name(), icon.alt_names(), self.key.size);
        let from = |t: &Theme, n: &str, a: &[&str]| t.cursor(n, a, size, scale).and_then(loaded);
        from(&self.theme, name, also)
            .or_else(|| self.system.as_ref().and_then(|s| from(s, name, also)))
            .or_else(|| from(&self.theme, "default", &["left_ptr"]))
            .or_else(|| self.system.as_ref().and_then(|s| from(s, "default", &["left_ptr"])))
            // No arrow anywhere: Rivet's own for the style, so the pointer is never invisible.
            .or_else(|| from(&Theme::rivet(self.key.look, self.key.accent), "default", &[]))
    }

    /// The installed Xcursor theme that is the one in use, for programs that load their cursor
    /// themselves (GTK 3, Xwayland's): Rivet's or a plugin's when `rivet-cursors` or
    /// `softcore install` wrote it, an Xcursor theme chosen by name, and None for `system`,
    /// which is XCURSOR_THEME already.
    pub fn xcursor_theme(&self) -> Option<String> {
        xcursor_theme(&self.key.choice, self.key.look)
    }

    /// A cursor's frame for a display at `scale` at this moment (milliseconds since any fixed
    /// start), and when the next frame is due (None: it's still).
    pub fn get(&mut self, icon: CursorIcon, scale: f64, now_ms: u64) -> Option<(Frame, Option<u32>)> {
        let key = (icon.name().to_string(), scale.to_bits());
        if !self.loaded.contains_key(&key) {
            let l = self.load(icon, scale);
            self.loaded.insert(key.clone(), l);
        }
        let l = self.loaded.get(&key)?.as_ref()?;
        if l.delay_ms == 0 || l.frames.len() < 2 {
            return Some((l.frames[0].clone(), None));
        }
        let step = now_ms / l.delay_ms as u64;
        let next = l.delay_ms - (now_ms % l.delay_ms as u64) as u32;
        Some((l.frames[(step % l.frames.len() as u64) as usize].clone(), Some(next)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawn_whole_at_every_scale() {
        let theme = Theme::rivet(Look::Modern, [0xe0, 0x5a, 0x2b]);
        for scale in [1.0, 1.25, 1.5, 2.0, 3.0] {
            let img = theme.image("default", &[], 48, scale).unwrap();
            let f = frame(&img);
            // All of its pixels, onto 48 logical ones: as many of the display's as it has.
            assert_eq!((f.src.loc.x, f.src.loc.y, f.src.size.w, f.src.size.h), (0.0, 0.0, img.width as f64, img.height as f64), "at {scale}");
            assert_eq!(f.size, (48, 48), "at {scale}");
            assert_eq!((f.size.0 as f64 * scale).round() as u32, img.width, "at {scale}");
        }
    }
}
