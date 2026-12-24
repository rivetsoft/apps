//! SVG text in and out: another theme's picture made plain enough to put inside ours (resvg's
//! own parser resolves its styles, uses and units, and writes it back with its ids made unique),
//! its colors changed, pictures embedded as PNG, and a picture drawn to pixels.

use resvg::tiny_skia;

use crate::colors::{Rgb, hex, parse_hex};

/// Another picture's drawing, ready to place inside one of ours: its elements (ids made unique)
/// and its size in their units.
#[derive(Clone, Debug)]
pub struct Art {
    pub body: String,
    pub width: f32,
    pub height: f32,
}

impl Art {
    /// The drawing scaled to fit a square of `side` at (`x`, `y`), centered.
    pub fn placed(&self, x: f32, y: f32, side: f32) -> String {
        let k = side / self.width.max(self.height).max(1e-3);
        let (dx, dy) = (x + (side - self.width * k) / 2.0, y + (side - self.height * k) / 2.0);
        format!("<g transform=\"matrix({k:.5} 0 0 {k:.5} {dx:.3} {dy:.3})\">{}</g>", self.body)
    }

    /// Every color in it changed by `f`, opacity kept: fills, strokes and gradient stops.
    pub fn recolored(&self, f: impl Fn(Rgb) -> Rgb) -> Art {
        Art { body: recolor(&self.body, f), ..self.clone() }
    }
}

pub fn options() -> usvg::Options<'static> {
    usvg::Options::default()
}

/// An SVG file's drawing, its ids starting with `prefix`. None when it doesn't parse or draws
/// nothing.
pub fn art(data: &[u8], prefix: &str) -> Option<Art> {
    let tree = usvg::Tree::from_data(data, &options()).ok()?;
    if !tree.root().has_children() {
        return None;
    }
    let size = tree.size();
    let text = tree.to_string(&usvg::WriteOptions { id_prefix: Some(prefix.to_string()), coordinates_precision: 3, transforms_precision: 5, indent: usvg::Indent::None, ..Default::default() });
    let start = text.find("<svg")?;
    let open = start + text[start..].find('>')? + 1;
    let close = text.rfind("</svg>")?;
    (open <= close).then(|| Art { body: text[open..close].to_string(), width: size.width(), height: size.height() })
}

/// Picture pixels (RGBA, not premultiplied) as a PNG embedded in an `<image>`.
pub fn png_art(rgba: &[u8], w: u32, h: u32) -> Option<Art> {
    let mut png = Vec::new();
    let img = image::RgbaImage::from_raw(w, h, rgba.to_vec())?;
    image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).ok()?;
    Some(Art { body: format!("<image width=\"{w}\" height=\"{h}\" xlink:href=\"data:image/png;base64,{}\"/>", base64(&png)), width: w as f32, height: h as f32 })
}

/// `#rrggbb` in attribute values changed by `f`.
pub fn recolor(body: &str, f: impl Fn(Rgb) -> Rgb) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(i) = rest.find("\"#") {
        out.push_str(&rest[..i + 1]);
        let after = &rest[i + 1..];
        match after.get(..7).filter(|_| after.as_bytes().get(7) == Some(&b'"')).and_then(parse_hex) {
            Some(c) => {
                out.push_str(&hex(f(c)));
                rest = &after[7..];
            }
            None => {
                out.push('#');
                rest = &after[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// A whole SVG drawn `px` square, as premultiplied RGBA.
pub fn render(svg: &[u8], px: u32) -> Option<tiny_skia::Pixmap> {
    let tree = usvg::Tree::from_data(svg, &options()).ok()?;
    render_tree(&tree, px)
}

pub fn render_tree(tree: &usvg::Tree, px: u32) -> Option<tiny_skia::Pixmap> {
    let size = tree.size();
    let mut pixmap = tiny_skia::Pixmap::new(px.max(1), px.max(1))?;
    let k = px as f32 / size.width().max(size.height());
    let (dx, dy) = ((px as f32 - size.width() * k) / 2.0, (px as f32 - size.height() * k) / 2.0);
    resvg::render(tree, tiny_skia::Transform::from_scale(k, k).post_translate(dx, dy), &mut pixmap.as_mut());
    Some(pixmap)
}

/// Pixels without premultiplied alpha.
pub fn straight(p: &tiny_skia::Pixmap) -> Vec<u8> {
    p.pixels()
        .iter()
        .flat_map(|c| {
            let c = c.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { T[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// A whole icon: a 128-unit square holding `body`.
pub fn document(body: &str) -> String {
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"128\" height=\"128\" viewBox=\"0 0 128 128\">{body}</svg>\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_pads() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
    }

    #[test]
    fn reads_another_picture_with_unique_ids() {
        let a = art(br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><defs><linearGradient id="g"><stop offset="0" stop-color="red"/><stop offset="1" stop-color="blue"/></linearGradient></defs><rect width="16" height="16" fill="url(#g)"/></svg>"##, "x7-").unwrap();
        assert_eq!((a.width, a.height), (16.0, 16.0));
        assert!(a.body.contains("x7-") && a.body.contains("#ff0000"), "{}", a.body);
        let gray = a.recolored(|_| [9, 9, 9]);
        assert!(!gray.body.contains("#ff0000") && gray.body.contains("#090909"));
        assert!(gray.placed(10.0, 10.0, 32.0).starts_with("<g transform=\"matrix(2.00000"));
        assert!(art(b"not svg", "y-").is_none());
    }
}
