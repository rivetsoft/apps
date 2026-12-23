//! A cursor theme written out as an ordinary one, for every desktop and every app: Rivet's own
//! and plugins' themes as an Xcursor theme (what GNOME, KDE Plasma, niri, Sway, GTK 3 and
//! Xwayland's apps read) and a hyprcursor theme (Hyprland's), both in one folder of an `icons`
//! folder, such as `~/.local/share/icons/Rivet-Modern`. The `rivet-cursors` program writes them.
//!
//! The Xcursor files hold each cursor drawn at [SIZES], every frame of a turning one. The
//! hyprcursor theme holds the SVGs themselves, so Hyprland draws them at any size, except a
//! theme drawn in whole pixels (Retro), which it holds as PNGs drawn at [SIZES].

use std::io;
use std::path::{Path, PathBuf};

use crate::{ALIASES, Theme};

/// The sizes, in pixels, each cursor is drawn at in an Xcursor file: the usual 24, and what a
/// display at 1.25x, 2x, 2.5x and 4x asks for.
pub const SIZES: &[u32] = &[24, 32, 48, 64, 96];

/// The line in a written theme's `index.theme` that says which theme it is, so it isn't also
/// listed as one of the system's, and a folder that hasn't it is never written over.
pub const MARK: &str = "X-Rivet-Cursor";

/// The folder a theme is written to: `Rivet-Modern` for `rivet-modern`, `PLUGIN-ID` for a
/// plugin's `PLUGIN/ID`.
pub fn folder_name(id: &str) -> String {
    if let Some(look) = id.strip_prefix("rivet-") {
        return format!("Rivet-{}", crate::title(look));
    }
    id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '-' }).collect()
}

/// One cursor as a theme draws it: its frames as SVGs, its hot spot in their units, how long a
/// frame shows, and the names it also stands for.
pub struct Shape {
    pub name: String,
    pub svgs: Vec<String>,
    pub hot: (f32, f32),
    pub delay_ms: u32,
    pub also: Vec<&'static str>,
}

/// Every cursor a theme draws itself, with the names that are aliases of each. None for the
/// system's themes, which are Xcursor themes already.
pub fn shapes(theme: &Theme) -> Option<Vec<Shape>> {
    let names = theme.names()?;
    Some(
        names
            .iter()
            .filter_map(|n| {
                let (svgs, hot, delay_ms) = theme.svgs(n)?;
                let also = ALIASES.iter().filter(|(a, to)| to == n && !names.iter().any(|m| m == a)).map(|(a, _)| *a).collect();
                Some(Shape { name: n.clone(), svgs, hot, delay_ms, also })
            })
            .collect(),
    )
}

/// An Xcursor file holding these images, each with its nominal size and the milliseconds it
/// shows: a header, a table of contents, then each image's chunk, all little endian.
pub fn xcursor(images: &[(u32, &crate::Image, u32)]) -> Vec<u8> {
    const HEADER: u32 = 16;
    const VERSION: u32 = 0x1_0000;
    const IMAGE: u32 = 0xfffd_0002;
    const CHUNK: u32 = 36;
    let mut out = Vec::new();
    let put = |out: &mut Vec<u8>, v: u32| out.extend_from_slice(&v.to_le_bytes());
    out.extend_from_slice(b"Xcur");
    put(&mut out, HEADER);
    put(&mut out, VERSION);
    put(&mut out, images.len() as u32);
    let mut at = HEADER + 12 * images.len() as u32;
    for (size, img, _) in images {
        put(&mut out, IMAGE);
        put(&mut out, *size);
        put(&mut out, at);
        at += CHUNK + 4 * img.width * img.height;
    }
    for (size, img, delay) in images {
        for v in [CHUNK, IMAGE, *size, 1, img.width, img.height, img.hot.0, img.hot.1, *delay] {
            put(&mut out, v);
        }
        // Premultiplied ARGB, little endian: the bytes as an Image keeps them.
        out.extend_from_slice(&img.pixels);
    }
    out
}

/// A cursor's Xcursor file, drawn at each size.
pub fn xcursor_file(theme: &Theme, name: &str, sizes: &[u32]) -> Option<Vec<u8>> {
    let drawn: Vec<(u32, crate::Cursor)> = sizes.iter().filter_map(|&s| Some((s, theme.cursor(name, &[], s, 1.0)?))).collect();
    let images: Vec<(u32, &crate::Image, u32)> = drawn.iter().flat_map(|(s, c)| c.frames.iter().map(move |f| (*s, f, c.delay_ms))).collect();
    (!images.is_empty()).then(|| xcursor(&images))
}

/// A cursor's hyprcursor file (`.hlc`): a zip of its pictures and a `meta.hl` that says its hot
/// spot, the names it also stands for and its frames. The pictures are its SVGs, which Hyprland
/// draws at any size, or for a theme drawn in whole pixels (Retro), PNGs drawn at each of
/// `sizes` as Softcore draws them, since an SVG drawn smooth would lose its pixels.
pub fn hyprcursor_file(theme: &Theme, shape: &Shape, sizes: &[u32]) -> Vec<u8> {
    let side = shape.svgs.first().and_then(|s| svg_side(s)).unwrap_or(crate::draw::UNITS);
    let crisp = theme.crisp();
    let mut meta = format!("resize_algorithm = {}\nhotspot_x = {:.4}\nhotspot_y = {:.4}\n", if crisp { "nearest" } else { "bilinear" }, (shape.hot.0 / side).clamp(0.0, 1.0), (shape.hot.1 / side).clamp(0.0, 1.0));
    if !shape.also.is_empty() {
        meta.push_str(&format!("define_override = {}\n", shape.also.join(";")));
    }
    let turning = shape.svgs.len() > 1;
    let delay = if turning { format!(", {}", shape.delay_ms.max(1)) } else { String::new() };
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    if crisp {
        for &size in sizes {
            let Some(c) = theme.cursor(&shape.name, &[], size, 1.0) else { continue };
            for (i, f) in c.frames.iter().enumerate() {
                let file = if turning { format!("{}-{size}-{i}.png", shape.name) } else { format!("{}-{size}.png", shape.name) };
                meta.push_str(&format!("define_size = {}, {file}{delay}\n", f.width));
                files.push((file, png(f)));
            }
        }
    } else {
        for (i, svg) in shape.svgs.iter().enumerate() {
            // An SVG's size is its own, so hyprcursor takes 0 for it.
            let file = if turning { format!("{}-{i}.svg", shape.name) } else { format!("{}.svg", shape.name) };
            meta.push_str(&format!("define_size = 0, {file}{delay}\n"));
            files.push((file, svg.clone().into_bytes()));
        }
    }
    files.insert(0, ("meta.hl".into(), meta.into_bytes()));
    zip(&files)
}

/// A picture as a PNG: straight RGBA, its scanlines in zlib's stored (uncompressed) blocks,
/// since the zip around it is what keeps it small enough.
pub fn png(img: &crate::Image) -> Vec<u8> {
    let mut raw = Vec::with_capacity(((img.width * 4 + 1) * img.height) as usize);
    for row in img.pixels.chunks((img.width * 4) as usize) {
        raw.push(0);
        for p in row.chunks(4) {
            let (b, g, r, a) = (p[0] as u32, p[1] as u32, p[2] as u32, p[3] as u32);
            let un = |c: u32| (c * 255 + a / 2).checked_div(a).map_or(0, |v| v.min(255) as u8);
            raw.extend_from_slice(&[un(r), un(g), un(b), a as u8]);
        }
    }
    let mut z = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = if raw.is_empty() { vec![&[][..]] } else { raw.chunks(0xffff).collect() };
    for (i, block) in blocks.iter().enumerate() {
        z.push((i + 1 == blocks.len()) as u8);
        let len = block.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8; 4], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc32(&body).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&img.width.to_be_bytes());
    ihdr.extend_from_slice(&img.height.to_be_bytes());
    // 8 bits a channel, RGBA, deflate, the usual filters, not interlaced.
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(b"IHDR", &ihdr);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    out
}

fn svg_side(svg: &str) -> Option<f32> {
    let tree = resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default()).ok()?;
    Some(tree.size().width().max(tree.size().height()))
}

/// A zip archive of files kept as they are (stored, not compressed), laid out as PKWARE's
/// APPNOTE has it: each file's local header and bytes, then the central directory and its end.
pub fn zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    // 1980-01-01 00:00, the earliest a zip can say, so the same theme makes the same bytes.
    const DATE: u16 = (1 << 5) | 1;
    let mut out = Vec::new();
    let mut central = Vec::new();
    let le16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let le32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    for (name, data) in files {
        let (crc, len, offset) = (crc32(data), data.len() as u32, out.len() as u32);
        le32(&mut out, 0x0403_4b50);
        for x in [10, 0, 0, 0, DATE] {
            le16(&mut out, x);
        }
        for x in [crc, len, len] {
            le32(&mut out, x);
        }
        le16(&mut out, name.len() as u16);
        le16(&mut out, 0);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        le32(&mut central, 0x0201_4b50);
        // Made on Unix (3), by version 1.0 of the format.
        for x in [(3 << 8) | 10, 10, 0, 0, 0, DATE] {
            le16(&mut central, x);
        }
        for x in [crc, len, len] {
            le32(&mut central, x);
        }
        for x in [name.len() as u16, 0, 0, 0, 0] {
            le16(&mut central, x);
        }
        // rw-r--r--, in the high half.
        le32(&mut central, 0o100644 << 16);
        le32(&mut central, offset);
        central.extend_from_slice(name.as_bytes());
    }
    let (at, size, n) = (out.len() as u32, central.len() as u32, files.len() as u16);
    out.extend_from_slice(&central);
    le32(&mut out, 0x0605_4b50);
    for x in [0, 0, n, n] {
        le16(&mut out, x);
    }
    le32(&mut out, size);
    le32(&mut out, at);
    le16(&mut out, 0);
    out
}

/// CRC-32 as zip uses it (the reflected polynomial 0xedb88320).
fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}

/// What to write a theme as.
#[derive(Clone, Debug)]
pub struct Options {
    pub sizes: Vec<u32>,
    pub hyprcursor: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options { sizes: SIZES.to_vec(), hyprcursor: true }
    }
}

/// Writes a theme to `icons/FOLDER` ([folder_name]) in place of the one written there before,
/// and returns the folder. `name` is what desktops show.
pub fn write(theme: &Theme, id: &str, name: &str, icons: &Path, opts: &Options) -> io::Result<PathBuf> {
    let shapes = shapes(theme).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, format!("{id} is an Xcursor theme already")))?;
    if shapes.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, format!("{id} has no cursors")));
    }
    let folder = icons.join(folder_name(id));
    if folder.exists() && !is_ours(&folder) {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, format!("{} holds another theme, so it's left alone", folder.display())));
    }
    // Written beside it, then swapped in, so a desktop never reads half a theme.
    let tmp = icons.join(format!(".{}.new-{}", folder_name(id), std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let written = fill(theme, id, name, &shapes, &tmp, opts);
    if let Err(e) = written {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(e);
    }
    if folder.exists() {
        std::fs::remove_dir_all(&folder)?;
    }
    std::fs::rename(&tmp, &folder)?;
    Ok(folder)
}

fn fill(theme: &Theme, id: &str, name: &str, shapes: &[Shape], dir: &Path, opts: &Options) -> io::Result<()> {
    std::fs::create_dir_all(dir.join("cursors"))?;
    std::fs::write(dir.join("index.theme"), format!("[Icon Theme]\nName={name}\nComment={name} cursors\n{MARK}={id}\n"))?;
    for s in shapes {
        let Some(bytes) = xcursor_file(theme, &s.name, &opts.sizes) else { continue };
        std::fs::write(dir.join("cursors").join(&s.name), bytes)?;
        for a in &s.also {
            std::os::unix::fs::symlink(&s.name, dir.join("cursors").join(a))?;
        }
    }
    if opts.hyprcursor {
        std::fs::create_dir_all(dir.join("hyprcursors"))?;
        std::fs::write(dir.join("manifest.hl"), format!("name = {name}\ndescription = {name} cursors\nversion = 1\nauthor = Rivetsoft\ncursors_directory = hyprcursors\n"))?;
        for s in shapes {
            std::fs::write(dir.join("hyprcursors").join(format!("{}.hlc", s.name)), hyprcursor_file(theme, s, &opts.sizes))?;
        }
    }
    Ok(())
}

/// Takes away a theme [write] wrote. A folder of the same name it didn't write stays.
pub fn remove(id: &str, icons: &Path) -> io::Result<Option<PathBuf>> {
    let folder = icons.join(folder_name(id));
    if !folder.exists() {
        return Ok(None);
    }
    if !is_ours(&folder) {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, format!("{} holds another theme, so it's left alone", folder.display())));
    }
    std::fs::remove_dir_all(&folder)?;
    Ok(Some(folder))
}

/// The id of the theme a folder [write] wrote holds, from its `index.theme`.
pub fn written_id(folder: &Path) -> Option<String> {
    let text = std::fs::read_to_string(folder.join("index.theme")).ok()?;
    text.lines().find_map(|l| l.trim().strip_prefix(MARK)?.trim_start().strip_prefix('=').map(|v| v.trim().to_string()))
}

fn is_ours(folder: &Path) -> bool {
    written_id(folder).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Look;

    fn u32_at(b: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
    }

    #[test]
    fn xcursor_reads_back() {
        let t = Theme::rivet(Look::Modern, [0xe0, 0x5a, 0x2b]);
        let bytes = xcursor_file(&t, "default", SIZES).unwrap();
        // The xcursor crate, which Softcore reads the system's themes with, reads it as written.
        let images = xcursor::parser::parse_xcursor(&bytes).unwrap();
        assert_eq!(images.iter().map(|i| i.size).collect::<Vec<_>>(), SIZES);
        for i in &images {
            assert_eq!((i.width, i.height), (i.size, i.size));
            let drawn = t.image("default", &[], i.size, 1.0).unwrap();
            assert_eq!((i.xhot, i.yhot), drawn.hot);
        }
        assert_eq!(u32_at(&bytes, 4), 16);
        let busy = xcursor::parser::parse_xcursor(&xcursor_file(&t, "wait", &[24]).unwrap()).unwrap();
        assert_eq!(busy.len() as u32, crate::draw::TURN_FRAMES);
        assert!(busy.iter().all(|i| i.delay == crate::draw::TURN_DELAY_MS));
    }

    #[test]
    fn zip_is_a_zip() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        let z = zip(&[("meta.hl".into(), b"hotspot_x = 0.2\n".to_vec()), ("a.svg".into(), b"<svg/>".to_vec())]);
        assert_eq!(&z[..4], b"PK\x03\x04");
        // The end record: two files, and where the central directory starts.
        let end = z.len() - 22;
        assert_eq!(u32_at(&z, end), 0x0605_4b50);
        assert_eq!(u16::from_le_bytes([z[end + 10], z[end + 11]]), 2);
        assert_eq!(u32_at(&z, u32_at(&z, end + 16) as usize), 0x0201_4b50);
    }

    #[test]
    fn a_hyprcursor_shape() {
        let t = Theme::rivet(Look::Modern, [0xe0, 0x5a, 0x2b]);
        let shapes = shapes(&t).unwrap();
        let arrow = shapes.iter().find(|s| s.name == "default").unwrap();
        assert!(arrow.also.contains(&"left_ptr") && arrow.also.contains(&"arrow"));
        let text = String::from_utf8_lossy(&hyprcursor_file(&t, arrow, SIZES)).to_string();
        assert!(text.contains("define_override = ") && text.contains("define_size = 0, default.svg\n"), "{text}");
        let busy = shapes.iter().find(|s| s.name == "wait").unwrap();
        let text = String::from_utf8_lossy(&hyprcursor_file(&t, busy, SIZES)).to_string();
        assert_eq!(text.matches("define_size = 0, wait-").count() as u32, crate::draw::TURN_FRAMES);
        // Retro in whole pixels: a PNG at each size, every frame.
        let retro = Theme::rivet(Look::Retro, [0xe0, 0x5a, 0x2b]);
        let text = String::from_utf8_lossy(&hyprcursor_file(&retro, &super::shapes(&retro).unwrap().into_iter().find(|s| s.name == "wait").unwrap(), &[24, 48])).to_string();
        assert!(text.contains("resize_algorithm = nearest") && text.contains("define_size = 48, wait-48-11.png, 75\n"), "{text}");
        // Every alias goes to a cursor that's there.
        for (a, to) in ALIASES {
            assert!(shapes.iter().any(|s| s.name == *to && s.also.contains(a)), "{a}");
        }
    }

    #[test]
    fn writes_and_replaces_only_its_own() {
        let icons = std::env::temp_dir().join(format!("rivet-cursor-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&icons);
        std::fs::create_dir_all(&icons).unwrap();
        let t = Theme::rivet(Look::Retro, [0xe0, 0x5a, 0x2b]);
        let opts = Options { sizes: vec![24], hyprcursor: true };
        let dir = write(&t, "rivet-retro", "Rivet Retro", &icons, &opts).unwrap();
        assert_eq!(dir, icons.join("Rivet-Retro"));
        assert_eq!(written_id(&dir).as_deref(), Some("rivet-retro"));
        assert!(dir.join("cursors/default").is_file() && dir.join("cursors/left_ptr").is_symlink());
        assert!(dir.join("hyprcursors/default.hlc").is_file() && dir.join("manifest.hl").is_file());
        // Again, in place of the first.
        write(&t, "rivet-retro", "Rivet Retro", &icons, &opts).unwrap();
        assert_eq!(std::fs::read_dir(&icons).unwrap().count(), 1);
        // A theme of the same name that isn't one written here stays.
        std::fs::create_dir_all(icons.join("Rivet-Glass/cursors")).unwrap();
        assert!(write(&Theme::rivet(Look::Glass, [0; 3]), "rivet-glass", "Rivet Glass", &icons, &opts).is_err());
        assert!(remove("rivet-glass", &icons).is_err());
        assert!(icons.join("Rivet-Glass/cursors").is_dir());
        assert_eq!(remove("rivet-retro", &icons).unwrap(), Some(dir));
        assert_eq!(folder_name("my-plugin/neon"), "my-plugin-neon");
        let _ = std::fs::remove_dir_all(&icons);
    }
}
