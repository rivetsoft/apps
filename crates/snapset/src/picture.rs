use std::io;
use std::path::Path;

use egui::{Color32, ColorImage};

/// A drawn picture and what it was drawn with: the fonts' fingerprint and the pixels per point.
#[derive(Clone)]
pub struct Picture {
    pub image: ColorImage,
    /// [`crate::Fonts::fingerprint`] of the fonts that drew it, when known.
    pub fonts: Option<String>,
    pub scale: f32,
}

impl From<ColorImage> for Picture {
    fn from(image: ColorImage) -> Picture {
        Picture { image, fonts: None, scale: 1.0 }
    }
}

impl From<&Picture> for Picture {
    fn from(p: &Picture) -> Picture {
        p.clone()
    }
}

impl Picture {
    pub fn size(&self) -> [usize; 2] {
        self.image.size
    }

    /// Straight (not premultiplied) RGBA bytes, as a PNG holds them.
    pub fn rgba(&self) -> Vec<u8> {
        self.image.pixels.iter().flat_map(|p| p.to_srgba_unmultiplied()).collect()
    }

    /// Save as a PNG, with the fonts and scale in its text chunks.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let [w, h] = self.image.size;
        let file = std::fs::File::create(path)?;
        let mut enc = png::Encoder::new(io::BufWriter::new(file), w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::High);
        let bad = |e: png::EncodingError| io::Error::other(e.to_string());
        enc.add_text_chunk("snapset".into(), "1".into()).map_err(bad)?;
        enc.add_text_chunk("scale".into(), self.scale.to_string()).map_err(bad)?;
        if let Some(f) = &self.fonts {
            enc.add_text_chunk("fonts".into(), f.clone()).map_err(bad)?;
        }
        let mut writer = enc.write_header().map_err(bad)?;
        writer.write_image_data(&self.rgba()).map_err(bad)?;
        writer.finish().map_err(bad)
    }

    /// Read a PNG of any color type, with the text chunks [`Picture::save`] writes.
    pub fn load(path: &Path) -> io::Result<Picture> {
        let file = std::fs::File::open(path)?;
        let mut dec = png::Decoder::new(io::BufReader::new(file));
        dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let bad = |e: png::DecodingError| io::Error::new(io::ErrorKind::InvalidData, format!("{}: {e}", path.display()));
        let mut reader = dec.read_info().map_err(bad)?;
        let mut buf = vec![0; reader.output_buffer_size().ok_or_else(|| io::Error::other("picture too big"))?];
        let info = reader.next_frame(&mut buf).map_err(bad)?;
        let (w, h) = (info.width as usize, info.height as usize);
        let bytes = &buf[..info.buffer_size()];
        let pixels: Vec<Color32> = match info.color_type {
            png::ColorType::Rgba => bytes.as_chunks::<4>().0.iter().map(|p| Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3])).collect(),
            png::ColorType::Rgb => bytes.as_chunks::<3>().0.iter().map(|p| Color32::from_rgb(p[0], p[1], p[2])).collect(),
            png::ColorType::GrayscaleAlpha => bytes.as_chunks::<2>().0.iter().map(|p| Color32::from_rgba_unmultiplied(p[0], p[0], p[0], p[1])).collect(),
            png::ColorType::Grayscale => bytes.iter().map(|&g| Color32::from_gray(g)).collect(),
            png::ColorType::Indexed => return Err(io::Error::other("indexed PNG left unexpanded")),
        };
        let mut fonts = None;
        let mut scale = 1.0;
        for t in &reader.info().uncompressed_latin1_text {
            match t.keyword.as_str() {
                "fonts" => fonts = Some(t.text.clone()),
                "scale" => scale = t.text.parse().unwrap_or(1.0),
                _ => {}
            }
        }
        Ok(Picture { image: ColorImage::new([w, h], pixels), fonts, scale })
    }
}

/// Pictures side by side in rows of `columns`, `gap` pixels apart over a transparent
/// background: the frames of an animation in one reference.
pub fn filmstrip(frames: &[Picture], columns: usize, gap: usize) -> Picture {
    let columns = columns.max(1);
    let (cw, ch) = frames.iter().fold((0, 0), |(w, h), f| (w.max(f.image.size[0]), h.max(f.image.size[1])));
    let rows = frames.len().div_ceil(columns);
    let cols = frames.len().min(columns);
    let w = (cw * cols + gap * cols.saturating_sub(1)).max(1);
    let h = (ch * rows + gap * rows.saturating_sub(1)).max(1);
    let mut out = ColorImage::filled([w, h], Color32::TRANSPARENT);
    for (i, f) in frames.iter().enumerate() {
        let (x0, y0) = ((i % columns) * (cw + gap), (i / columns) * (ch + gap));
        let [fw, fh] = f.image.size;
        for y in 0..fh {
            let src = &f.image.pixels[y * fw..(y + 1) * fw];
            out.pixels[(y0 + y) * w + x0..(y0 + y) * w + x0 + fw].copy_from_slice(src);
        }
    }
    let first = frames.first();
    Picture { image: out, fonts: first.and_then(|f| f.fonts.clone()), scale: first.map_or(1.0, |f| f.scale) }
}
