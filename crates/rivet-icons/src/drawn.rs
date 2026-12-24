//! Everything the theme draws: an app's icon on its tile, and the folders, places, trash and
//! file types, which are drawn here in the theme's colors rather than framed. The marks on
//! them are Rivet's own simple shapes, on a square of 24 units.

use crate::art::Found;
use crate::colors::{Colors, Rgb, WHITE, contrast, from_hsl, hex, in_tune, luma, mix, on, shade, to_hsl};
use crate::svg::document;
use crate::tile::{self, Look, Paint};
use crate::{AppStyle, Finish, Folders, Resolved, Shape, Tiles};

/// A mark: its path on a square of 24 units, and whether shapes inside others are holes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark(pub &'static str, pub bool);

pub mod marks {
    use super::Mark;
    pub const APP: Mark = Mark("M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z", true);
    pub const FOLDER: Mark = Mark("M3 5a1 1 0 0 1 1-1h6l2 2.2h8a1 1 0 0 1 1 1V19a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z", true);
    pub const FOLDER_OPEN: Mark = Mark("M3 5a1 1 0 0 1 1-1h6l2 2.2h6a1 1 0 0 1 1 1V9.4H7.6a1.6 1.6 0 0 0-1.5 1.1L3.6 17.6H3zM7.6 11H22l-3 9H4.4z", true);
    pub const HOME: Mark = Mark("M12 2.5 22 11h-3v10h-5v-6h-4v6H5V11H2z", true);
    pub const DESKTOP: Mark = Mark("M3 4h18a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM4 6v9h16V6zM10 17h4v2.5h3V21H7v-1.5h3z", true);
    pub const DOCUMENTS: Mark = Mark("M6 2h8.5L20 7.5V21a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1zM8 11h8v1.8H8zM8 14.6h8v1.8H8zM8 18.2h5.5V20H8z", true);
    pub const DOWNLOAD: Mark = Mark("M10.8 3h2.4v9.6l3.4-3.4 1.7 1.7L12 17.2 5.7 10.9l1.7-1.7 3.4 3.4zM4 18.5h16V21H4z", true);
    pub const MUSIC: Mark = Mark("M20 2.5v13.2a3.3 3.3 0 1 1-2.2-3.1V7.1L10 8.6v9.1a3.3 3.3 0 1 1-2.2-3.1V4.9z", false);
    pub const PICTURES: Mark = Mark("M3 4h18a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM4.2 6.2v11.6h15.6V6.2zM5.5 16.5l4-5 3 3.6 2.2-2.6 3.8 4zM16 7.3a1.8 1.8 0 1 0 0 3.6 1.8 1.8 0 1 0 0-3.6z", true);
    pub const VIDEOS: Mark = Mark("M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM9.5 8v8l7-4z", true);
    pub const TEMPLATES: Mark = Mark("M3 3h8v8H3zM13 3h8v8h-8zM3 13h8v8H3zM13 13h8v8h-8zM15 15v4h4v-4z", true);
    pub const PUBLIC: Mark = Mark("M9 4a3.5 3.5 0 1 1 0 7 3.5 3.5 0 1 1 0-7zM2 20c0-3.9 3.1-7 7-7s7 3.1 7 7zM16.5 5a3 3 0 1 1 0 6 3 3 0 1 1 0-6zM17 13c2.9.2 5 2.5 5 5.5V20h-4.5c0-2.6-.9-5-2.6-6.6.6-.3 1.4-.4 2.1-.4z", false);
    pub const CLOUD: Mark = Mark("M7 19a5 5 0 0 1-.7-9.95A6.5 6.5 0 0 1 18.6 8.6 4.8 4.8 0 0 1 18 19z", true);
    pub const NETWORK: Mark = Mark("M10 3h4v4h-4zM3 16h4v4H3zM17 16h4v4h-4zM11.2 7h1.6v4H19v5h-1.6v-3.4H6.6V16H5v-5h6.2z", false);
    pub const SERVER: Mark = Mark("M4 3h16v7H4zM4 14h16v7H4zM6 5.5v2h2v-2zM6 16.5v2h2v-2z", true);
    pub const TRASH: Mark = Mark("M9 2h6l1 2h5v2.2H3V4h5zM5 8h14l-1.2 13.2a1 1 0 0 1-1 .8H7.2a1 1 0 0 1-1-.8zM9 10.5v8.5h1.6v-8.5zM13.4 10.5v8.5H15v-8.5z", true);
    pub const TRASH_FULL: Mark = Mark("M7 .8l7-1 .8 5.2-7 1zM3 6.2h18V8H3zM4.6 9h14.8l-1.2 12.2a1 1 0 0 1-1 .8H6.8a1 1 0 0 1-1-.8zM8 12h8v1.8H8z", true);
    pub const LINES: Mark = Mark("M4 5h16v2H4zM4 9h16v2H4zM4 13h16v2H4zM4 17h10v2H4z", true);
    pub const PLAY: Mark = Mark("M7 4.5v15l12-7.5z", true);
    pub const ARCHIVE: Mark = Mark("M4 3h16a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM11 5v2h2V5zM11 9v2h2V9zM11 13v2h2v-2zM10 16.5h4V20h-4z", true);
    pub const CODE: Mark = Mark("M8.6 6.2 10.2 7.8 6 12l4.2 4.2-1.6 1.6L2.8 12zM15.4 6.2 21.2 12l-5.8 5.8-1.6-1.6L18 12l-4.2-4.2z", true);
    pub const SHEET: Mark = Mark("M3 4h18v16H3zM5 6v3h5V6zM12 6v3h7V6zM5 11v3h5v-3zM12 11v3h7v-3zM5 16v2h5v-2zM12 16v2h7v-2z", true);
    pub const BARS: Mark = Mark("M4 20v-8h4v8zM10 20V6h4v14zM16 20V9h4v11z", true);
    pub const FONT: Mark = Mark("M10 3h4l6.5 18h-3.3l-1.5-4.5H8.3L6.8 21H3.5zM9.3 13.6h5.4L12 5.8z", true);
    pub const PROMPT: Mark = Mark("M3.5 6.6 5.1 5l7 7-7 7-1.6-1.6 5.4-5.4zM12 17h8.5v2.2H12z", true);
    pub const PACKAGE: Mark = Mark("M12 2 21 6.5v11L12 22l-9-4.5v-11zM5.4 7.4 12 10.7l6.6-3.3L12 4.2zM5 9v7.3l6 3v-7.3zM13 12v7.3l6-3V9z", true);
    pub const DISC: Mark = Mark("M12 3a9 9 0 1 1 0 18 9 9 0 1 1 0-18zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 1 0 0-5z", true);
    pub const BOOK: Mark = Mark("M6 3h12v18l-6-4.5L6 21z", true);
}

/// A mark in `color` filling the square of `side` at (`x`, `y`).
pub fn mark(m: Mark, x: f32, y: f32, side: f32, color: Rgb, opacity: f32) -> String {
    let k = side / 24.0;
    let rule = if m.1 { " fill-rule=\"evenodd\"" } else { "" };
    let op = if opacity < 0.999 { format!(" fill-opacity=\"{opacity:.2}\"") } else { String::new() };
    format!("<path transform=\"matrix({k:.4} 0 0 {k:.4} {x:.2} {y:.2})\" d=\"{}\" fill=\"{}\"{op}{rule}/>", m.0, hex(color))
}

/// What a folder or place shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Folder(Option<Mark>),
    Open,
    Trash,
    TrashFull,
    /// A network place: a folder with its mark.
    Network(Mark),
}

/// The places and folders, by icon name.
pub const PLACES: &[(&str, Place)] = &[
    ("folder", Place::Folder(None)),
    ("inode-directory", Place::Folder(None)),
    ("folder-open", Place::Open),
    ("folder-drag-accept", Place::Open),
    ("folder-visiting", Place::Open),
    ("user-home", Place::Folder(Some(marks::HOME))),
    ("folder-home", Place::Folder(Some(marks::HOME))),
    ("user-desktop", Place::Folder(Some(marks::DESKTOP))),
    ("folder-desktop", Place::Folder(Some(marks::DESKTOP))),
    ("folder-documents", Place::Folder(Some(marks::DOCUMENTS))),
    ("folder-download", Place::Folder(Some(marks::DOWNLOAD))),
    ("folder-downloads", Place::Folder(Some(marks::DOWNLOAD))),
    ("folder-music", Place::Folder(Some(marks::MUSIC))),
    ("folder-pictures", Place::Folder(Some(marks::PICTURES))),
    ("folder-images", Place::Folder(Some(marks::PICTURES))),
    ("folder-videos", Place::Folder(Some(marks::VIDEOS))),
    ("folder-video", Place::Folder(Some(marks::VIDEOS))),
    ("folder-templates", Place::Folder(Some(marks::TEMPLATES))),
    ("folder-publicshare", Place::Folder(Some(marks::PUBLIC))),
    ("folder-public", Place::Folder(Some(marks::PUBLIC))),
    ("folder-remote", Place::Folder(Some(marks::CLOUD))),
    ("folder-cloud", Place::Folder(Some(marks::CLOUD))),
    ("user-trash", Place::Trash),
    ("user-trash-full", Place::TrashFull),
    ("network-workgroup", Place::Network(marks::NETWORK)),
    ("network-server", Place::Network(marks::SERVER)),
];

/// Named folder colors, for file managers that let a folder be colored: `folder-red` and so on.
/// None is a gray.
pub const FOLDER_COLORS: &[(&str, Option<f32>)] =
    &[("red", Some(0.99)), ("orange", Some(0.07)), ("yellow", Some(0.13)), ("green", Some(0.36)), ("teal", Some(0.48)), ("cyan", Some(0.53)), ("blue", Some(0.6)), ("violet", Some(0.74)), ("magenta", Some(0.84)), ("pink", Some(0.92)), ("brown", Some(0.08)), ("grey", None), ("gray", None)];

/// A file type: its mark, its hue in Color (None: the accent's), and the names it's drawn for,
/// its generic name first.
pub struct FileKind {
    pub mark: Option<Mark>,
    pub hue: Option<f32>,
    pub names: &'static [&'static str],
}

pub const FILES: &[FileKind] = &[
    FileKind { mark: None, hue: None, names: &["application-x-generic", "unknown", "application-octet-stream", "empty"] },
    FileKind { mark: Some(marks::LINES), hue: None, names: &["text-x-generic", "text-plain", "text-x-log", "text-markdown", "text-x-readme", "application-rtf", "text-rtf"] },
    FileKind { mark: Some(marks::DOCUMENTS), hue: Some(0.99), names: &["application-pdf", "application-x-pdf"] },
    FileKind { mark: Some(marks::PICTURES), hue: Some(0.38), names: &["image-x-generic", "image-png", "image-jpeg", "image-gif", "image-webp", "image-svg+xml", "image-bmp", "image-tiff", "image-avif", "image-heif", "image-x-xcf"] },
    FileKind { mark: Some(marks::MUSIC), hue: Some(0.07), names: &["audio-x-generic", "audio-mpeg", "audio-flac", "audio-x-wav", "audio-ogg", "audio-x-vorbis+ogg", "audio-mp4", "audio-x-opus+ogg"] },
    FileKind { mark: Some(marks::PLAY), hue: Some(0.93), names: &["video-x-generic", "video-mp4", "video-x-matroska", "video-webm", "video-quicktime", "video-x-msvideo"] },
    FileKind {
        mark: Some(marks::ARCHIVE),
        hue: Some(0.1),
        names: &[
            "package-x-generic",
            "application-zip",
            "application-x-tar",
            "application-x-compressed-tar",
            "application-gzip",
            "application-x-gzip",
            "application-x-xz",
            "application-x-xz-compressed-tar",
            "application-x-bzip",
            "application-x-bzip-compressed-tar",
            "application-x-7z-compressed",
            "application-x-rar",
            "application-vnd.rar",
            "application-zstd",
            "application-x-zstd-compressed-tar",
            "application-x-archive",
        ],
    },
    FileKind {
        mark: Some(marks::CODE),
        hue: Some(0.76),
        names: &["text-x-source", "text-html", "text-css", "text-x-csrc", "text-x-chdr", "text-x-c++src", "text-x-c++hdr", "text-rust", "text-x-rust", "text-x-go", "text-x-java", "application-json", "application-xml", "text-xml", "application-x-yaml", "text-x-toml", "application-toml"],
    },
    FileKind { mark: Some(marks::PROMPT), hue: Some(0.3), names: &["text-x-script", "application-x-shellscript", "text-x-python", "text-x-python3", "application-x-python-code", "application-javascript", "text-javascript", "application-x-perl", "application-x-ruby", "text-x-lua"] },
    FileKind { mark: Some(marks::LINES), hue: Some(0.6), names: &["x-office-document", "application-vnd.oasis.opendocument.text", "application-msword", "application-vnd.openxmlformats-officedocument.wordprocessingml.document"] },
    FileKind { mark: Some(marks::SHEET), hue: Some(0.4), names: &["x-office-spreadsheet", "application-vnd.oasis.opendocument.spreadsheet", "application-vnd.ms-excel", "application-vnd.openxmlformats-officedocument.spreadsheetml.sheet", "text-csv"] },
    FileKind { mark: Some(marks::BARS), hue: Some(0.05), names: &["x-office-presentation", "application-vnd.oasis.opendocument.presentation", "application-vnd.ms-powerpoint", "application-vnd.openxmlformats-officedocument.presentationml.presentation"] },
    FileKind { mark: Some(marks::FONT), hue: Some(0.56), names: &["font-x-generic", "font-ttf", "font-otf", "font-woff", "font-woff2", "application-x-font-ttf"] },
    FileKind { mark: Some(marks::PROMPT), hue: Some(0.47), names: &["application-x-executable", "application-x-sharedlib", "application-x-appimage", "application-x-elf"] },
    FileKind { mark: Some(marks::DISC), hue: Some(0.65), names: &["application-x-cd-image", "application-x-iso9660-image", "application-x-raw-disk-image"] },
    FileKind { mark: Some(marks::BOOK), hue: Some(0.03), names: &["x-office-book", "application-epub+zip", "application-x-mobipocket-ebook"] },
    FileKind { mark: Some(marks::PACKAGE), hue: Some(0.12), names: &["application-x-rpm", "application-vnd.debian.binary-package", "application-x-deb", "application-vnd.flatpak.ref", "application-x-msi"] },
];

/// The theme's drawing, in one set of colors and choices.
pub struct Painter {
    pub colors: Colors,
    pub r: Resolved,
}

/// Retro's ink.
fn ink() -> Rgb {
    let c = rivet_look::ink::INK;
    [c.r(), c.g(), c.b()]
}

impl Painter {
    pub fn new(colors: Colors, r: Resolved) -> Painter {
        Painter { colors, r }
    }

    pub fn look(&self) -> Look {
        Look { shape: self.r.shape, finish: self.r.finish, strength: self.r.strength, ink: ink() }
    }

    /// What a tile is painted, and the color drawn on it, for an app with these colors.
    fn tile_paint(&self, colors: Option<crate::art::Colors>) -> (Paint, Rgb) {
        let c = &self.colors;
        let main = colors.and_then(|a| a.main);
        let (paint, glyph) = match self.r.tiles {
            Tiles::Theme => (Paint::solid(c.accent), c.on_accent),
            Tiles::Logo => match (colors.and_then(|a| a.plate), main) {
                (Some(plate), _) => (Paint::solid(plate), on(plate)),
                (None, Some(m)) => {
                    let (h, s, _) = to_hsl(m);
                    let tile = from_hsl(h, (s * 0.6).min(0.55), if c.dark { 0.3 } else { 0.9 });
                    (Paint::solid(tile), from_hsl(h, s.max(0.5), if c.dark { 0.82 } else { 0.32 }))
                }
                (None, None) => (Paint::solid(c.quiet()), c.on_surface),
            },
            Tiles::Ring => {
                let ring = main.unwrap_or(c.accent);
                (Paint { fill: c.quiet(), opacity: 1.0, ring: Some(ring) }, if contrast(ring, c.quiet()) > 2.5 { ring } else { c.on_surface })
            }
        };
        if !self.r.see_through() {
            return (paint, glyph);
        }
        let (fill, opacity) = if c.dark { (mix(WHITE, paint.fill, 0.25), 0.16 + 0.12 * self.r.strength) } else { (mix(WHITE, paint.fill, 0.12), 0.5 + 0.2 * self.r.strength) };
        (Paint { fill, opacity, ring: paint.ring }, if c.dark { WHITE } else { mix(c.on_surface, paint.fill, 0.25) })
    }

    /// An app's icon: its artwork on the tile, in its own colors or tinted.
    pub fn app(&self, found: Option<&Found>) -> String {
        let (paint, glyph) = self.tile_paint(found.map(|f| f.colors));
        let t = tile::draw(&self.look(), &paint, "t");
        let Some(f) = found else {
            // Nothing to frame: the tile's own mark.
            let (x, y, s) = t.inner(0.5);
            return document(&format!("{}{}", t.svg, mark(marks::APP, x, y, s, glyph, 1.0)));
        };
        let (x, y, s) = self.fit(f, &t);
        let art = match self.r.apps {
            AppStyle::Color => Some(f.art.placed(x, y, s)),
            AppStyle::Tinted => {
                let (dark, light) = self.tones(&paint);
                let (lo, hi) = f.lightness;
                let span = (hi - lo).max(0.25);
                let lo = lo.min(1.0 - span);
                f.recolored(|c| mix(dark, light, ((luma(c) - lo) / span).clamp(0.0, 1.0))).map(|a| a.placed(x, y, s))
            }
        };
        document(&format!("{}{}", t.svg, art.unwrap_or_default()))
    }

    /// Where an app's picture goes on its tile: the square its canvas fills, sized by what shows
    /// on it, centered on the tile. A picture on its own plate nearly fills the tile, anything
    /// else about three quarters of it, and either is kept inside the tile's shape. A ring
    /// keeps the room it needs.
    fn fit(&self, f: &Found, t: &tile::Drawn) -> (f32, f32, f32) {
        let plate = f.colors.plate.is_some();
        if self.r.tiles == Tiles::Ring {
            return t.inner(0.66);
        }
        let b = f.bounds;
        let span = if plate { if self.r.tiles == Tiles::Logo { 0.96 } else { 0.88 } } else { 0.76 };
        // How far from the middle what shows may reach, as a part of the tile's side: a
        // circle's edge, or the corners of the others.
        let reach = match self.r.shape {
            Shape::Circle => 0.46,
            Shape::Squircle => 0.56,
            Shape::Rounded => 0.57,
            Shape::Square => 0.64,
            Shape::Block => 0.66,
        } - if plate { 0.0 } else { 0.04 };
        let s = t.side * (span / b.span()).min(reach / b.reach.max(1e-3));
        let (cx, cy) = (t.x + t.side / 2.0, t.y + t.side / 2.0);
        (cx - s * (b.left + b.right) / 2.0, cy - s * (b.top + b.bottom) / 2.0, s)
    }

    /// The two tones a tinted picture is drawn in, its darkest parts in the first: the tile's
    /// color, or the accent on a see-through tile, from a shade of it to a light tint, whichever
    /// end the tile is far from reaching furthest.
    fn tones(&self, paint: &Paint) -> (Rgb, Rgb) {
        let c = &self.colors;
        let (hue, under) = if self.r.see_through() { (c.accent, mix(c.surface, paint.fill, paint.opacity)) } else { (paint.fill, paint.fill) };
        if luma(under) < 0.55 { (shade(hue, -0.45), mix(hue, WHITE, 0.92)) } else { (shade(hue, -0.72), mix(hue, WHITE, 0.6)) }
    }

    /// A shape dressed in the finish: `d` is its path in 128 units.
    fn dressed(&self, d: &str, fill: Rgb, id: &str) -> String {
        let k = self.r.strength;
        match self.r.finish {
            Finish::Flat => format!("<path d=\"{d}\" fill=\"{}\"/>", hex(fill)),
            Finish::Shaded | Finish::Rim => {
                let by = if self.r.finish == Finish::Shaded { 0.2 } else { 0.06 };
                let mut s = format!("<defs>{}</defs><path d=\"{d}\" fill=\"url(#{id})\"/>", tile::gradient(id, shade(fill, by * k), shade(fill, -by * k), 1.0, 1.0));
                if self.r.finish == Finish::Rim {
                    s.push_str(&format!("<path d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-opacity=\"{:.2}\" stroke-width=\"2\"/>", hex(WHITE), 0.25 + 0.4 * k));
                }
                s
            }
            Finish::Raised => {
                let mut s = String::new();
                for (i, dy) in [5.0f32, 3.5, 2.0].iter().enumerate() {
                    s.push_str(&format!("<path transform=\"translate(0 {dy})\" d=\"{d}\" fill=\"#000000\" fill-opacity=\"{:.2}\"/>", 0.05 + 0.06 * k + i as f32 * 0.01));
                }
                s.push_str(&format!("<defs>{}</defs><path d=\"{d}\" fill=\"url(#{id})\"/>", tile::gradient(id, shade(fill, 0.16 * k), shade(fill, -0.12 * k), 1.0, 1.0)));
                s
            }
            Finish::Bevel => {
                // Lit from the top left: a light copy up and left, a dark one down and right.
                let (o, l) = (2.0 + 2.0 * k, 1.0 + 1.0 * k);
                format!("<path transform=\"translate({o:.1} {o:.1})\" d=\"{d}\" fill=\"{}\"/><path transform=\"translate(-{l:.1} -{l:.1})\" d=\"{d}\" fill=\"{}\"/><path d=\"{d}\" fill=\"{}\"/>", hex(shade(fill, -0.5)), hex(shade(fill, 0.55)), hex(fill))
            }
            Finish::Ink => {
                let o = 3.0 + 4.0 * k;
                format!("<path transform=\"translate({o:.1} {o:.1})\" d=\"{d}\" fill=\"{ink}\"/><path d=\"{d}\" fill=\"{}\" stroke=\"{ink}\" stroke-width=\"{:.1}\" stroke-linejoin=\"round\"/>", hex(fill), 3.0 + k, ink = hex(ink()))
            }
        }
    }

    /// The tile Standard folders and files sit on, with a mark.
    fn on_tile(&self, m: Mark) -> String {
        let (paint, glyph) = self.tile_paint(None);
        let paint = if self.r.tiles == Tiles::Ring { Paint { ring: Some(self.colors.accent), ..paint } } else { paint };
        let glyph = if self.r.tiles == Tiles::Ring { self.colors.accent } else { glyph };
        let t = tile::draw(&self.look(), &paint, "t");
        let (x, y, s) = t.inner(0.5);
        document(&format!("{}{}", t.svg, mark(m, x, y, s, glyph, 1.0)))
    }

    /// A folder or place, in `color` (the accent when None).
    pub fn place(&self, p: Place, color: Option<Rgb>) -> String {
        let fill = color.unwrap_or(self.colors.accent);
        if self.r.folders == Folders::Standard && color.is_none() {
            return self.on_tile(match p {
                Place::Folder(m) => m.unwrap_or(marks::FOLDER),
                Place::Open => marks::FOLDER_OPEN,
                Place::Trash => marks::TRASH,
                Place::TrashFull => marks::TRASH_FULL,
                Place::Network(m) => m,
            });
        }
        const BACK: &str = "M12 30a8 8 0 0 1 8-8h26a8 8 0 0 1 5.7 2.3L58 30h50a8 8 0 0 1 8 8v56a8 8 0 0 1-8 8H20a8 8 0 0 1-8-8z";
        const FRONT: &str = "M12 46a8 8 0 0 1 8-8h88a8 8 0 0 1 8 8v48a8 8 0 0 1-8 8H20a8 8 0 0 1-8-8z";
        const FRONT_OPEN: &str = "M14 52a8 8 0 0 1 7.6-6h92a6 6 0 0 1 5.8 7.6l-10 42.4a8 8 0 0 1-7.8 6H20a8 8 0 0 1-8-8z";
        const PAPER: &str = "M24 30h80v40H24z";
        let mark_on = |m: Mark, cy: f32| mark(m, 64.0 - 17.0, cy - 17.0, 34.0, on(fill), 0.9);
        let back = shade(fill, -0.22);
        match p {
            Place::Folder(m) => {
                let mut s = self.dressed(BACK, back, "b");
                s.push_str(&self.dressed(FRONT, fill, "f"));
                if let Some(m) = m {
                    s.push_str(&mark_on(m, 72.0));
                }
                document(&s)
            }
            Place::Open => {
                let mut s = self.dressed(BACK, back, "b");
                s.push_str(&format!("<path d=\"{PAPER}\" fill=\"{}\"/>", hex(mix(WHITE, fill, 0.08))));
                s.push_str(&self.dressed(FRONT_OPEN, fill, "f"));
                document(&s)
            }
            Place::Trash | Place::TrashFull => {
                let m = if p == Place::Trash { marks::TRASH } else { marks::TRASH_FULL };
                let metal = mix(self.colors.quiet(), fill, 0.35);
                let k = 104.0 / 24.0;
                let d = scaled(m.0, k, 12.0, 12.0);
                let body = self.dressed(&d, metal, "m");
                document(&body.replace("<path ", if m.1 { "<path fill-rule=\"evenodd\" " } else { "<path " }))
            }
            Place::Network(m) => self.place(Place::Folder(Some(m)), color),
        }
    }

    /// A file of a kind.
    pub fn file(&self, kind: &FileKind) -> String {
        if self.r.folders == Folders::Standard {
            return self.on_tile(kind.mark.unwrap_or(marks::DOCUMENTS));
        }
        let c = &self.colors;
        let paper = if c.dark { mix(c.surface, WHITE, 0.82) } else { mix(c.surface, WHITE, 0.9) };
        let fill = match (kind.mark, kind.hue) {
            (None, _) => paper,
            (Some(_), None) => c.accent,
            (Some(_), Some(h)) => in_tune(h, c.accent),
        };
        const PAGE: &str = "M30 10h42.7a8 8 0 0 1 5.6 2.3l25.4 25.4a8 8 0 0 1 2.3 5.6V110a8 8 0 0 1-8 8H30a8 8 0 0 1-8-8V18a8 8 0 0 1 8-8z";
        const FOLD: &str = "M74 11v19a8 8 0 0 0 8 8h19z";
        let mut s = self.dressed(PAGE, fill, "p");
        let fold = if kind.mark.is_none() { shade(c.accent, 0.1) } else { shade(fill, -0.25) };
        s.push_str(&format!("<path d=\"{FOLD}\" fill=\"{}\"/>", hex(fold)));
        if let Some(m) = kind.mark {
            s.push_str(&mark(m, 64.0 - 20.0, 76.0 - 20.0, 40.0, on(fill), 0.92));
        }
        document(&s)
    }
}

/// A mark's path, `k` times as big and moved by (`dx`, `dy`), written out so it can be
/// dressed and offset like any other shape. Only absolute and relative moves, lines, curves
/// and arcs appear in the marks.
pub fn scaled(d: &str, k: f32, dx: f32, dy: f32) -> String {
    let mut out = String::new();
    let mut cmd = 'M';
    let mut idx = 0usize;
    let bytes: Vec<char> = d.chars().collect();
    let mut i = 0;
    let mut num = String::new();
    let flush = |num: &mut String, out: &mut String, cmd: char, idx: &mut usize| {
        if num.is_empty() {
            return;
        }
        let v: f32 = num.parse().unwrap_or(0.0);
        num.clear();
        let abs = cmd.is_ascii_uppercase();
        let lower = cmd.to_ascii_lowercase();
        // Which of a command's numbers are x, y, or neither (an arc's radii count, its angle
        // and flags don't).
        let at = *idx;
        let val = match lower {
            'a' => match at % 7 {
                0 | 1 => v * k,
                2..=4 => v,
                5 => {
                    if abs {
                        v * k + dx
                    } else {
                        v * k
                    }
                }
                _ => {
                    if abs {
                        v * k + dy
                    } else {
                        v * k
                    }
                }
            },
            'h' => {
                if abs {
                    v * k + dx
                } else {
                    v * k
                }
            }
            'v' => {
                if abs {
                    v * k + dy
                } else {
                    v * k
                }
            }
            _ => {
                if abs {
                    if at.is_multiple_of(2) { v * k + dx } else { v * k + dy }
                } else {
                    v * k
                }
            }
        };
        *idx += 1;
        if !out.ends_with(|c: char| c.is_ascii_alphabetic()) {
            out.push(' ');
        }
        out.push_str(&format!("{}", (val * 100.0).round() / 100.0));
    };
    while i < bytes.len() {
        let ch = bytes[i];
        if ch.is_ascii_alphabetic() {
            flush(&mut num, &mut out, cmd, &mut idx);
            cmd = ch;
            idx = 0;
            out.push(ch);
        } else if ch == '-' || (ch == '.' && num.contains('.')) {
            flush(&mut num, &mut out, cmd, &mut idx);
            num.push(ch);
        } else if ch.is_ascii_digit() || ch == '.' {
            num.push(ch);
        } else {
            flush(&mut num, &mut out, cmd, &mut idx);
        }
        // An arc's flags may be written together ("0 1 0" or "011").
        if cmd.eq_ignore_ascii_case(&'a') && (idx % 7 == 3 || idx % 7 == 4) && num.len() == 1 && (num == "0" || num == "1") {
            flush(&mut num, &mut out, cmd, &mut idx);
        }
        i += 1;
    }
    flush(&mut num, &mut out, cmd, &mut idx);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Options;
    use rivet_look::style::Style;

    fn colors() -> Colors {
        Colors { accent: [0x35, 0x84, 0xe4], on_accent: WHITE, surface: [0x30, 0x30, 0x30], on_surface: [0xd6, 0xd6, 0xd6], secondary: [0x60, 0x70, 0x90], tertiary: [0x80, 0x60, 0x90], dark: true }
    }

    fn drawn(svg: &str) -> f32 {
        let p = crate::svg::render(svg.as_bytes(), 64).expect("it parses");
        p.pixels().iter().filter(|c| c.alpha() > 0).count() as f32 / (64.0 * 64.0)
    }

    #[test]
    fn scaled_marks_land_where_asked() {
        assert_eq!(scaled("M1 2h3v-1z", 2.0, 10.0, 20.0), "M12 24h6v-2z");
        assert_eq!(scaled("M10 3h4v4", 1.0, 0.0, 0.0), "M10 3h4v4");
        assert_eq!(scaled("M7 19a5 5 0 0 1-.7-9.95", 2.0, 0.0, 0.0), "M14 38a10 10 0 0 1 -1.4 -19.9");
    }

    #[test]
    fn every_place_and_file_draws_in_every_style() {
        for style in Style::ALL {
            for folders in [Folders::Standard, Folders::Color] {
                let r = Resolved { folders, ..Options::default().resolve(style) };
                let p = Painter::new(colors(), r);
                for (name, place) in PLACES {
                    assert!(drawn(&p.place(*place, None)) > 0.2, "{name} in {style:?} {folders:?}");
                }
                for kind in FILES {
                    assert!(drawn(&p.file(kind)) > 0.2, "{} in {style:?} {folders:?}", kind.names[0]);
                }
            }
        }
    }

    #[test]
    fn an_app_without_artwork_still_gets_a_tile() {
        for &apps in AppStyle::ALL {
            for &tiles in Tiles::ALL {
                let r = Resolved { apps, tiles, shape: Shape::Rounded, ..Options::default().resolve(Style::Modern) };
                assert!(drawn(&Painter::new(colors(), r).app(None)) > 0.3, "{apps:?} {tiles:?}");
            }
        }
    }

    #[test]
    fn art_fills_the_tile_by_what_shows() {
        // A small mark with a lot of empty canvas round it, and a picture on its own plate.
        let mark = Found::from_svg(br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128"><rect x="44" y="34" width="40" height="40" fill="#e04020"/></svg>"##).unwrap();
        let plate = Found::from_svg(br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128"><circle cx="64" cy="64" r="56" fill="#2060e0"/><rect x="54" y="40" width="20" height="48" fill="#ffffff"/></svg>"##).unwrap();
        for &shape in Shape::ALL {
            let p = Painter::new(colors(), Resolved { shape, ..Options::default().resolve(Style::Modern) });
            let t = tile::draw(&p.look(), &Paint::solid(colors().accent), "t");
            let (x, y, s) = p.fit(&mark, &t);
            let shown = s * mark.bounds.span() / t.side;
            assert!((0.6..=0.8).contains(&shown), "{shape:?}: {shown}");
            let middle = (x + s * (mark.bounds.left + mark.bounds.right) / 2.0, y + s * (mark.bounds.top + mark.bounds.bottom) / 2.0);
            assert!((middle.0 - (t.x + t.side / 2.0)).abs() < 0.5 && (middle.1 - (t.y + t.side / 2.0)).abs() < 0.5, "centered on what shows");
            let (_, _, s) = p.fit(&plate, &t);
            let shown = s * plate.bounds.span() / t.side;
            assert!(shown > 0.85 && s * plate.bounds.reach / t.side <= 0.57, "{shape:?}: {shown}");
        }
        let ring = Painter::new(colors(), Resolved { tiles: Tiles::Ring, ..Options::default().resolve(Style::Modern) });
        let t = tile::draw(&ring.look(), &Paint::solid(colors().accent), "t");
        assert_eq!(ring.fit(&mark, &t), t.inner(0.66));
    }

    #[test]
    fn glass_puts_the_art_in_color_on_see_through_tiles() {
        let r = Options::default().resolve(Style::Glass);
        assert_eq!(r.apps, AppStyle::Color);
        let (paint, _) = Painter::new(colors(), r).tile_paint(None);
        assert!(paint.opacity < 0.5);
    }

    #[test]
    fn every_file_name_is_drawn_once() {
        let mut all: Vec<&str> = FILES.iter().flat_map(|k| k.names.iter().copied()).chain(PLACES.iter().map(|p| p.0)).collect();
        let n = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), n);
    }
}
