//! Pictures in the terminal, through the kitty graphics protocol: a program sends a picture in
//! an escape code (`ESC _ G keys ; data ESC \`), then shows it at the cursor, moves it, or
//! deletes it. Written from the protocol's description at
//! <https://sw.kovidgoyal.net/kitty/graphics-protocol/>.
//!
//! The commands reach [Graphics::command] from [crate::pump], at the point in the output they
//! were sent, with the screen locked. Where a picture is shown is marked in the screen's own
//! cells, as hidden characters (four per cell: the placement's number in two halves, then the
//! cell's row and column in it), so a picture scrolls with the text, goes into the scrollback
//! with it, and leaves with its lines when the screen is cleared or the program switches to
//! the other screen. A picture stays while any of its cells is still on screen, since erasing
//! text must not erase pictures. Pictures drawn with Unicode placeholders (U+10EEEE) are text
//! already, and are drawn where those characters are.
//!
//! Decoded pictures are kept under [QUOTA] bytes in a [ByteCache]; the least recently used go
//! first. Not done yet: animation (`a=f`, `a=a`, `a=c`), placements relative to another
//! (`P`, `Q`), and pictures in the terminal's own colors (`f=8`, `f=16`).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::Term;
use alacritty_terminal::vte::ansi::{Color, Handler};
use base64::Engine;
use eframe::egui::{self, Pos2, Rect, Vec2};
use rivet_mem::ByteCache;

/// The most decoded picture data a session keeps, in bytes (4 a pixel). A new picture that
/// doesn't fit pushes out the ones used least recently.
pub const QUOTA: usize = 192 << 20;
/// The most placements a session remembers; the oldest are forgotten first.
const MAX_PLACEMENTS: usize = 4096;
/// The most virtual placements (for Unicode placeholders) a session remembers.
const MAX_VIRTUAL: usize = 1024;
/// The longest side of a picture, in pixels.
const MAX_SIDE: u32 = 10_000;
/// The most base64 one picture may arrive as.
const MAX_PAYLOAD: usize = QUOTA / 3 * 4 + 4096;

/// The character a picture is drawn in, for Unicode placeholders.
pub const PLACEHOLDER: char = '\u{10EEEE}';

/// Hidden marks in a cell (the zero-width characters alacritty_terminal keeps with it) start
/// here, in the Supplementary Private Use Area A.
const MARK: u32 = 0xF0000;

/// The one answer for every file that can't be read, so a program can't learn about files
/// it couldn't read itself.
const BAD_FILE: &str = "EBADF:Failed to read image file";

/// The diacritics that number a placeholder's row, column and the top byte of its picture's id
/// (the protocol's rowcolumn-diacritics.txt): the first is 0, the next 1, and so on.
const DIACRITICS: [char; 297] = [
    '\u{305}',
    '\u{30d}',
    '\u{30e}',
    '\u{310}',
    '\u{312}',
    '\u{33d}',
    '\u{33e}',
    '\u{33f}',
    '\u{346}',
    '\u{34a}',
    '\u{34b}',
    '\u{34c}',
    '\u{350}',
    '\u{351}',
    '\u{352}',
    '\u{357}',
    '\u{35b}',
    '\u{363}',
    '\u{364}',
    '\u{365}',
    '\u{366}',
    '\u{367}',
    '\u{368}',
    '\u{369}',
    '\u{36a}',
    '\u{36b}',
    '\u{36c}',
    '\u{36d}',
    '\u{36e}',
    '\u{36f}',
    '\u{483}',
    '\u{484}',
    '\u{485}',
    '\u{486}',
    '\u{487}',
    '\u{592}',
    '\u{593}',
    '\u{594}',
    '\u{595}',
    '\u{597}',
    '\u{598}',
    '\u{599}',
    '\u{59c}',
    '\u{59d}',
    '\u{59e}',
    '\u{59f}',
    '\u{5a0}',
    '\u{5a1}',
    '\u{5a8}',
    '\u{5a9}',
    '\u{5ab}',
    '\u{5ac}',
    '\u{5af}',
    '\u{5c4}',
    '\u{610}',
    '\u{611}',
    '\u{612}',
    '\u{613}',
    '\u{614}',
    '\u{615}',
    '\u{616}',
    '\u{617}',
    '\u{657}',
    '\u{658}',
    '\u{659}',
    '\u{65a}',
    '\u{65b}',
    '\u{65d}',
    '\u{65e}',
    '\u{6d6}',
    '\u{6d7}',
    '\u{6d8}',
    '\u{6d9}',
    '\u{6da}',
    '\u{6db}',
    '\u{6dc}',
    '\u{6df}',
    '\u{6e0}',
    '\u{6e1}',
    '\u{6e2}',
    '\u{6e4}',
    '\u{6e7}',
    '\u{6e8}',
    '\u{6eb}',
    '\u{6ec}',
    '\u{730}',
    '\u{732}',
    '\u{733}',
    '\u{735}',
    '\u{736}',
    '\u{73a}',
    '\u{73d}',
    '\u{73f}',
    '\u{740}',
    '\u{741}',
    '\u{743}',
    '\u{745}',
    '\u{747}',
    '\u{749}',
    '\u{74a}',
    '\u{7eb}',
    '\u{7ec}',
    '\u{7ed}',
    '\u{7ee}',
    '\u{7ef}',
    '\u{7f0}',
    '\u{7f1}',
    '\u{7f3}',
    '\u{816}',
    '\u{817}',
    '\u{818}',
    '\u{819}',
    '\u{81b}',
    '\u{81c}',
    '\u{81d}',
    '\u{81e}',
    '\u{81f}',
    '\u{820}',
    '\u{821}',
    '\u{822}',
    '\u{823}',
    '\u{825}',
    '\u{826}',
    '\u{827}',
    '\u{829}',
    '\u{82a}',
    '\u{82b}',
    '\u{82c}',
    '\u{82d}',
    '\u{951}',
    '\u{953}',
    '\u{954}',
    '\u{f82}',
    '\u{f83}',
    '\u{f86}',
    '\u{f87}',
    '\u{135d}',
    '\u{135e}',
    '\u{135f}',
    '\u{17dd}',
    '\u{193a}',
    '\u{1a17}',
    '\u{1a75}',
    '\u{1a76}',
    '\u{1a77}',
    '\u{1a78}',
    '\u{1a79}',
    '\u{1a7a}',
    '\u{1a7b}',
    '\u{1a7c}',
    '\u{1b6b}',
    '\u{1b6d}',
    '\u{1b6e}',
    '\u{1b6f}',
    '\u{1b70}',
    '\u{1b71}',
    '\u{1b72}',
    '\u{1b73}',
    '\u{1cd0}',
    '\u{1cd1}',
    '\u{1cd2}',
    '\u{1cda}',
    '\u{1cdb}',
    '\u{1ce0}',
    '\u{1dc0}',
    '\u{1dc1}',
    '\u{1dc3}',
    '\u{1dc4}',
    '\u{1dc5}',
    '\u{1dc6}',
    '\u{1dc7}',
    '\u{1dc8}',
    '\u{1dc9}',
    '\u{1dcb}',
    '\u{1dcc}',
    '\u{1dd1}',
    '\u{1dd2}',
    '\u{1dd3}',
    '\u{1dd4}',
    '\u{1dd5}',
    '\u{1dd6}',
    '\u{1dd7}',
    '\u{1dd8}',
    '\u{1dd9}',
    '\u{1dda}',
    '\u{1ddb}',
    '\u{1ddc}',
    '\u{1ddd}',
    '\u{1dde}',
    '\u{1ddf}',
    '\u{1de0}',
    '\u{1de1}',
    '\u{1de2}',
    '\u{1de3}',
    '\u{1de4}',
    '\u{1de5}',
    '\u{1de6}',
    '\u{1dfe}',
    '\u{20d0}',
    '\u{20d1}',
    '\u{20d4}',
    '\u{20d5}',
    '\u{20d6}',
    '\u{20d7}',
    '\u{20db}',
    '\u{20dc}',
    '\u{20e1}',
    '\u{20e7}',
    '\u{20e9}',
    '\u{20f0}',
    '\u{2cef}',
    '\u{2cf0}',
    '\u{2cf1}',
    '\u{2de0}',
    '\u{2de1}',
    '\u{2de2}',
    '\u{2de3}',
    '\u{2de4}',
    '\u{2de5}',
    '\u{2de6}',
    '\u{2de7}',
    '\u{2de8}',
    '\u{2de9}',
    '\u{2dea}',
    '\u{2deb}',
    '\u{2dec}',
    '\u{2ded}',
    '\u{2dee}',
    '\u{2def}',
    '\u{2df0}',
    '\u{2df1}',
    '\u{2df2}',
    '\u{2df3}',
    '\u{2df4}',
    '\u{2df5}',
    '\u{2df6}',
    '\u{2df7}',
    '\u{2df8}',
    '\u{2df9}',
    '\u{2dfa}',
    '\u{2dfb}',
    '\u{2dfc}',
    '\u{2dfd}',
    '\u{2dfe}',
    '\u{2dff}',
    '\u{a66f}',
    '\u{a67c}',
    '\u{a67d}',
    '\u{a6f0}',
    '\u{a6f1}',
    '\u{a8e0}',
    '\u{a8e1}',
    '\u{a8e2}',
    '\u{a8e3}',
    '\u{a8e4}',
    '\u{a8e5}',
    '\u{a8e6}',
    '\u{a8e7}',
    '\u{a8e8}',
    '\u{a8e9}',
    '\u{a8ea}',
    '\u{a8eb}',
    '\u{a8ec}',
    '\u{a8ed}',
    '\u{a8ee}',
    '\u{a8ef}',
    '\u{a8f0}',
    '\u{a8f1}',
    '\u{aab0}',
    '\u{aab2}',
    '\u{aab3}',
    '\u{aab7}',
    '\u{aab8}',
    '\u{aabe}',
    '\u{aabf}',
    '\u{aac1}',
    '\u{fe20}',
    '\u{fe21}',
    '\u{fe22}',
    '\u{fe23}',
    '\u{fe24}',
    '\u{fe25}',
    '\u{fe26}',
    '\u{10a0f}',
    '\u{10a38}',
    '\u{1d185}',
    '\u{1d186}',
    '\u{1d187}',
    '\u{1d188}',
    '\u{1d189}',
    '\u{1d1aa}',
    '\u{1d1ab}',
    '\u{1d1ac}',
    '\u{1d1ad}',
    '\u{1d242}',
    '\u{1d243}',
    '\u{1d244}',
];

/// Whether a hidden character is one of a placement's marks.
pub fn is_mark(c: char) -> bool {
    (MARK..=MARK + 0xFFFF).contains(&(c as u32))
}

fn mark(v: u32) -> char {
    char::from_u32(MARK + (v & 0xFFFF)).unwrap_or(' ')
}

/// Calls `f` with each placement a cell's hidden characters say it shows: the placement's
/// number, and the cell's row and column in it.
pub fn each_mark(hidden: &[char], mut f: impl FnMut(u32, u32, u32)) {
    let mut v = [0u32; 4];
    let mut n = 0;
    for c in hidden.iter().filter(|c| is_mark(**c)) {
        v[n] = *c as u32 - MARK;
        n += 1;
        if n == 4 {
            f(v[0] << 16 | v[1], v[2], v[3]);
            n = 0;
        }
    }
}

/// The number a placeholder diacritic stands for.
pub fn diacritic(c: char) -> Option<u32> {
    DIACRITICS.iter().position(|d| *d == c).map(|i| i as u32)
}

/// The number a color stands for in a placeholder: the picture's id in its foreground, the
/// placement's in its underline.
pub fn color_number(c: Option<Color>) -> u32 {
    match c {
        Some(Color::Spec(rgb)) => (rgb.r as u32) << 16 | (rgb.g as u32) << 8 | rgb.b as u32,
        Some(Color::Indexed(i)) => i as u32,
        Some(Color::Named(n)) if (n as usize) < 256 => n as u32,
        _ => 0,
    }
}

/// One graphics command: its keys, and the data after them (still base64).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Command {
    /// `a`: t (send), T (send and show), q (ask), p (show), d (delete), f, a, c (animation).
    pub action: Option<u8>,
    /// `q`: 1 keeps the OK answers back, 2 every answer.
    pub quiet: u32,
    /// `f`: 24 (RGB), 32 (RGBA), 100 (PNG); 0 is 32.
    pub format: u32,
    /// `t`: d (in the escape code), f (a file), t (a temporary file), s (shared memory).
    pub medium: Option<u8>,
    /// `s`, `v`: the picture's size for RGB and RGBA.
    pub width: u32,
    pub height: u32,
    /// `S`, `O`: how much of a file to read, from where.
    pub size: u32,
    pub offset: u32,
    /// `i`, `I`, `p`: the picture's id, its number, and the placement's id.
    pub id: u32,
    pub number: u32,
    pub placement: u32,
    /// `o`: z for zlib.
    pub compression: Option<u8>,
    /// `m`: more chunks follow.
    pub more: bool,
    /// `x`, `y`, `w`, `h`: the part of the picture to show, in pixels (`x`, `y` are a cell for
    /// some deletes).
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    /// `X`, `Y`: where in its first cell the picture starts, in pixels.
    pub cell_x: u32,
    pub cell_y: u32,
    /// `c`, `r`: the columns and rows to fit the picture to.
    pub cols: u32,
    pub rows: u32,
    /// `C`: 1 leaves the cursor where it is.
    pub stay: bool,
    /// `U`: 1 makes a virtual placement, shown by Unicode placeholders.
    pub virtual_: bool,
    /// `z`: above the text (0 and up) or below it.
    pub z: i32,
    /// `P`: a parent picture (relative placements, not done).
    pub parent: u32,
    /// `d`: what to delete.
    pub delete: Option<u8>,
    /// `e`: the action a feature query asks about.
    pub feature: Option<u8>,
    /// Every key as sent, for a feature query's answer.
    pub keys: Vec<(u8, String)>,
    /// A key whose value made no sense.
    pub bad: Option<String>,
    pub payload: Vec<u8>,
}

impl Command {
    /// Reads what follows `ESC _ G`.
    pub fn parse(body: &[u8]) -> Command {
        let (control, payload) = match body.iter().position(|b| *b == b';') {
            Some(i) => (&body[..i], &body[i + 1..]),
            None => (body, &[][..]),
        };
        let mut c = Command { payload: payload.to_vec(), ..Default::default() };
        for pair in control.split(|b| *b == b',').filter(|p| !p.is_empty()) {
            let (k, v) = match pair.iter().position(|b| *b == b'=') {
                Some(1) => (pair[0], &pair[2..]),
                _ => {
                    c.bad.get_or_insert_with(|| "EINVAL:malformed key".into());
                    continue;
                }
            };
            let text = String::from_utf8_lossy(v).into_owned();
            let one = || match v {
                [b] => Some(*b),
                _ => None,
            };
            let num = || text.parse::<u32>().ok();
            let signed = || text.parse::<i32>().ok();
            let ok = match k {
                b'a' => one().map(|b| c.action = Some(b)),
                b't' => one().map(|b| c.medium = Some(b)),
                b'o' => one().map(|b| c.compression = Some(b)),
                b'd' => one().map(|b| c.delete = Some(b)),
                b'e' => one().map(|b| c.feature = Some(b)),
                b'z' => signed().map(|n| c.z = n),
                b'H' | b'V' => signed().map(|_| ()),
                _ => num().map(|n| match k {
                    b'q' => c.quiet = n,
                    b'f' => c.format = n,
                    b's' => c.width = n,
                    b'v' => c.height = n,
                    b'S' => c.size = n,
                    b'O' => c.offset = n,
                    b'i' => c.id = n,
                    b'I' => c.number = n,
                    b'p' => c.placement = n,
                    b'm' => c.more = n == 1,
                    b'x' => c.x = n,
                    b'y' => c.y = n,
                    b'w' => c.w = n,
                    b'h' => c.h = n,
                    b'X' => c.cell_x = n,
                    b'Y' => c.cell_y = n,
                    b'c' => c.cols = n,
                    b'r' => c.rows = n,
                    b'C' => c.stay = n == 1,
                    b'U' => c.virtual_ = n == 1,
                    b'P' => c.parent = n,
                    _ => {}
                }),
            };
            if ok.is_none() {
                c.bad.get_or_insert_with(|| format!("EINVAL:bad value for {}", k as char));
            }
            c.keys.push((k, text));
        }
        c
    }

    fn action(&self) -> u8 {
        self.action.unwrap_or(b't')
    }
}

/// A picture that was sent.
pub struct Picture {
    pub id: u32,
    pub number: u32,
    pub width: u32,
    pub height: u32,
    /// RGBA, until it becomes a texture.
    pixels: Option<Vec<u8>>,
    texture: Option<egui::TextureHandle>,
}

/// Where a picture is shown, relative to the cell its marks start from.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
    pub key: u64,
    /// The picture's id and the placement's (0 when none was given).
    pub image: u32,
    pub id: u32,
    pub z: i32,
    /// The part of the picture shown, in its pixels.
    pub src: Rect,
    /// Where it's drawn, in cells from the first cell's corner.
    pub dest: Rect,
    /// The cells it covers.
    pub cols: u32,
    pub rows: u32,
}

/// A placement shown by Unicode placeholders: the picture fit to `cols` by `rows` cells.
#[derive(Clone, Debug, PartialEq)]
pub struct Virtual {
    pub key: u64,
    pub id: u32,
    pub src: Rect,
    pub cols: u32,
    pub rows: u32,
}

/// A picture arriving in chunks.
struct Pending {
    cmd: Command,
    data: Vec<u8>,
    /// Base64 left over from the last chunk (less than four characters).
    carry: Vec<u8>,
    failed: Option<String>,
}

impl Pending {
    fn push(&mut self, chunk: &[u8]) {
        if self.failed.is_some() {
            return;
        }
        if self.data.len() / 3 * 4 + chunk.len() > MAX_PAYLOAD {
            self.failed = Some("EFBIG:image is too large".into());
            self.data = Vec::new();
            return;
        }
        self.carry.extend(chunk.iter().filter(|b| !b.is_ascii_whitespace()));
        let whole = self.carry.len() / 4 * 4;
        if whole > 0 {
            match ENGINE.decode_vec(&self.carry[..whole], &mut self.data) {
                Ok(()) => {
                    self.carry.drain(..whole);
                }
                Err(_) => self.failed = Some("EINVAL:bad base64 data".into()),
            }
        }
    }

    fn finish(mut self) -> (Command, Result<Vec<u8>, String>) {
        if self.failed.is_none() && !self.carry.is_empty() && ENGINE.decode_vec(&self.carry, &mut self.data).is_err() {
            self.failed = Some("EINVAL:bad base64 data".into());
        }
        match self.failed {
            Some(e) => (self.cmd, Err(e)),
            None => (self.cmd, Ok(self.data)),
        }
    }
}

const ENGINE: base64::engine::GeneralPurpose = base64::engine::GeneralPurpose::new(&base64::alphabet::STANDARD, base64::engine::GeneralPurposeConfig::new().with_decode_padding_mode(base64::engine::DecodePaddingMode::Indifferent).with_decode_allow_trailing_bits(true));

/// A session's pictures and where they're shown.
pub struct Graphics {
    images: ByteCache<u64, Picture>,
    ids: HashMap<u32, u64>,
    numbers: HashMap<u32, u64>,
    placements: BTreeMap<u32, Placement>,
    virtuals: Vec<Virtual>,
    pending: Option<Pending>,
    next_key: u64,
    next_serial: u32,
    next_id: u32,
    /// Whether the program shares this machine, so its files and shared memory can be read.
    pub local: bool,
    /// A cell's size in pixels, as the program is told it.
    pub cell: (u16, u16),
}

/// What the screen shows of each placement: its number, and the screen line and column of its
/// first cell (above or left of the screen when it's partly scrolled off).
pub type Shown = HashMap<u32, (i32, i32)>;

impl Graphics {
    pub fn new(local: bool, cell: (u16, u16)) -> Graphics {
        Graphics { images: ByteCache::new(QUOTA), ids: HashMap::new(), numbers: HashMap::new(), placements: BTreeMap::new(), virtuals: Vec::new(), pending: None, next_key: 1, next_serial: 1, next_id: 0xF000_0000, local, cell }
    }

    /// Carries out one command (what followed `ESC _ G`) and returns the answer for the
    /// program, if it gets one.
    pub fn command<T: EventListener>(&mut self, term: &mut Term<T>, body: &[u8]) -> Option<String> {
        let cmd = Command::parse(body);
        if let Some(mut p) = self.pending.take() {
            // A delete ends a picture that is still arriving; anything else is its next chunk.
            if cmd.action != Some(b'd') {
                p.push(&cmd.payload);
                if cmd.more {
                    self.pending = Some(p);
                    return None;
                }
                let (mut first, data) = p.finish();
                if cmd.keys.iter().any(|(k, _)| *k == b'q') {
                    first.quiet = cmd.quiet;
                }
                return self.loaded(term, first, data);
            }
        }
        if let Some(e) = &cmd.bad {
            return answer(&cmd, cmd.id, Err(e.clone()));
        }
        if cmd.id != 0 && cmd.number != 0 {
            return answer(&cmd, cmd.id, Err("EINVAL:both i and I were given".into()));
        }
        match cmd.action() {
            b'q' if cmd.feature.is_some() => self.features(&cmd),
            b't' | b'T' | b'q' => {
                if cmd.more && matches!(cmd.medium, None | Some(b'd')) {
                    let mut p = Pending { cmd: Command { payload: Vec::new(), ..cmd.clone() }, data: Vec::new(), carry: Vec::new(), failed: None };
                    p.push(&cmd.payload);
                    self.pending = Some(p);
                    return None;
                }
                let mut p = Pending { cmd: Command { payload: Vec::new(), ..cmd.clone() }, data: Vec::new(), carry: Vec::new(), failed: None };
                p.push(&cmd.payload);
                let (cmd, data) = p.finish();
                self.loaded(term, cmd, data)
            }
            b'p' => {
                let found = if cmd.id != 0 { self.ids.get(&cmd.id) } else { self.numbers.get(&cmd.number) }.copied().filter(|k| self.images.contains(k));
                let Some(key) = found else {
                    return answer(&cmd, cmd.id, Err("ENOENT:no image with this id".into()));
                };
                let id = self.images.peek(&key).map_or(0, |p| p.id);
                let shown = self.place(term, &cmd, key);
                answer(&cmd, id, shown)
            }
            b'd' => {
                self.delete(term, &cmd);
                None
            }
            b'f' | b'a' | b'c' => answer(&cmd, cmd.id, Err("ENOTSUP:animation is not supported".into())),
            _ => answer(&cmd, cmd.id, Err("EINVAL:unknown action".into())),
        }
    }

    /// The data of a send (or query) has all arrived: read it, keep it, show it.
    fn loaded<T: EventListener>(&mut self, term: &mut Term<T>, cmd: Command, data: Result<Vec<u8>, String>) -> Option<String> {
        let decoded = data.and_then(|d| self.read(&cmd, d)).and_then(|d| inflate(&cmd, d)).and_then(|d| decode(&cmd, d));
        if cmd.action() == b'q' {
            return answer(&cmd, cmd.id, decoded.map(|_| ()));
        }
        let (width, height, pixels) = match decoded {
            Ok(p) => p,
            Err(e) => return answer(&cmd, cmd.id, Err(e)),
        };
        let id = if cmd.id != 0 {
            cmd.id
        } else if cmd.number != 0 {
            self.fresh_id()
        } else {
            0
        };
        // Sending a picture again under its id replaces it, and takes down where it was shown.
        if cmd.id != 0
            && let Some(old) = self.ids.remove(&cmd.id)
        {
            self.forget(old);
        }
        let key = self.next_key;
        self.next_key += 1;
        let bytes = pixels.len();
        self.images.insert(key, Picture { id, number: cmd.number, width, height, pixels: Some(pixels), texture: None }, bytes);
        if id != 0 {
            self.ids.insert(id, key);
        }
        if cmd.number != 0 {
            self.numbers.insert(cmd.number, key);
        }
        self.tidy();
        let shown = if cmd.action() == b'T' { self.place(term, &cmd, key) } else { Ok(()) };
        answer(&cmd, id, shown)
    }

    /// An id for a picture sent with only a number, from the top of the range so it doesn't
    /// meet the ids programs pick.
    fn fresh_id(&mut self) -> u32 {
        loop {
            self.next_id = self.next_id.checked_add(1).unwrap_or(0xF000_0000);
            if !self.ids.contains_key(&self.next_id) {
                return self.next_id;
            }
        }
    }

    /// The bytes a command points to: its own data, or a file or shared memory named by it.
    fn read(&self, cmd: &Command, data: Vec<u8>) -> Result<Vec<u8>, String> {
        let medium = cmd.medium.unwrap_or(b'd');
        if medium == b'd' {
            return Ok(data);
        }
        if !matches!(medium, b'f' | b't' | b's') {
            return Err("EINVAL:unknown transmission medium".into());
        }
        // A program elsewhere names files on its own computer, not this one.
        if !self.local {
            return Err(BAD_FILE.into());
        }
        let name = String::from_utf8(data).map_err(|_| BAD_FILE.to_string())?;
        let read = if medium == b's' { read_shared(&name, cmd.offset, cmd.size) } else { read_file(&name, cmd.offset, cmd.size, medium == b't') };
        read.ok_or_else(|| BAD_FILE.to_string())
    }

    /// Show a picture at the cursor (or set up its virtual placement).
    fn place<T: EventListener>(&mut self, term: &mut Term<T>, cmd: &Command, key: u64) -> Result<(), String> {
        let Some(pic) = self.images.get(&key) else {
            return Err("ENOENT:no image with this id".into());
        };
        let (iw, ih, image) = (pic.width as f32, pic.height as f32, pic.id);
        let x = (cmd.x as f32).min(iw);
        let y = (cmd.y as f32).min(ih);
        let w = if cmd.w == 0 { iw - x } else { (cmd.w as f32).min(iw - x) };
        let h = if cmd.h == 0 { ih - y } else { (cmd.h as f32).min(ih - y) };
        if w <= 0.0 || h <= 0.0 {
            return Err("EINVAL:the source rectangle is outside the image".into());
        }
        let src = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h));
        let (cw, ch) = (self.cell.0.max(1) as f32, self.cell.1.max(1) as f32);
        if cmd.virtual_ {
            let (cols, rows) = match (cmd.cols, cmd.rows) {
                (0, 0) => ((w / cw).ceil() as u32, (h / ch).ceil() as u32),
                (c, 0) => (c, (c as f32 * cw * h / w / ch).ceil() as u32),
                (0, r) => ((r as f32 * ch * w / h / cw).ceil() as u32, r),
                (c, r) => (c, r),
            };
            self.virtuals.retain(|v| !(v.key == key && v.id == cmd.placement));
            self.virtuals.push(Virtual { key, id: cmd.placement, src, cols: cols.max(1), rows: rows.max(1) });
            if self.virtuals.len() > MAX_VIRTUAL {
                self.virtuals.remove(0);
            }
            return Ok(());
        }
        if cmd.parent != 0 {
            return Err("EINVAL:relative placements are not supported".into());
        }
        let ox = (cmd.cell_x as f32).min(cw - 1.0) / cw;
        let oy = (cmd.cell_y as f32).min(ch - 1.0) / ch;
        let (dest, cols, rows) = match (cmd.cols, cmd.rows) {
            (0, 0) => {
                let size = Vec2::new(w / cw, h / ch);
                (Rect::from_min_size(Pos2::new(ox, oy), size), (ox + size.x).ceil() as u32, (oy + size.y).ceil() as u32)
            }
            (c, 0) => {
                let size = Vec2::new(c as f32, c as f32 * cw * h / w / ch);
                (Rect::from_min_size(Pos2::new(ox, oy), size), c, (oy + size.y).ceil() as u32)
            }
            (0, r) => {
                let size = Vec2::new(r as f32 * ch * w / h / cw, r as f32);
                (Rect::from_min_size(Pos2::new(ox, oy), size), (ox + size.x).ceil() as u32, r)
            }
            (c, r) => (fit(Rect::from_min_size(Pos2::new(ox, oy), Vec2::new(c as f32, r as f32)), src.size(), Vec2::new(cw, ch)), c, r),
        };
        let (cols, rows) = (cols.clamp(1, 0xFFFF), rows.clamp(1, 0xFFFF));
        // The same picture and placement id again moves it: the old one goes.
        if cmd.placement != 0 && image != 0 {
            self.placements.retain(|_, p| !(p.key == key && p.id == cmd.placement));
        }
        let serial = self.next_serial;
        self.next_serial = self.next_serial.wrapping_add(1).max(1);
        // The cursor moves to the picture's right, on its last row (the screen scrolls when
        // that is below it), unless C=1.
        let at = term.grid().cursor.point;
        let top = if cmd.stay {
            at.line.0
        } else {
            for _ in 1..rows {
                term.linefeed();
            }
            let last = term.columns().saturating_sub(1);
            let end = term.grid().cursor.point.line.0;
            term.goto_col((at.column.0 + cols as usize).min(last));
            end - (rows as i32 - 1)
        };
        let grid = term.grid_mut();
        let (oldest, lines, columns) = (-(grid.history_size() as i32), grid.screen_lines() as i32, grid.columns());
        for r in 0..rows {
            let line = top + r as i32;
            if line < oldest || line >= lines {
                continue;
            }
            for c in 0..cols {
                let col = at.column.0 + c as usize;
                if col >= columns {
                    break;
                }
                let cell = &mut grid[Line(line)][Column(col)];
                for m in [serial >> 16, serial, r, c] {
                    cell.push_zerowidth(mark(m));
                }
            }
        }
        self.placements.insert(serial, Placement { key, image, id: cmd.placement, z: cmd.z, src, dest, cols, rows });
        while self.placements.len() > MAX_PLACEMENTS {
            self.placements.pop_first();
        }
        Ok(())
    }

    /// The placements on the screen now (not the scrollback): see [Shown].
    pub fn shown<T: EventListener>(&self, term: &Term<T>) -> Shown {
        let grid = term.grid();
        let mut shown = Shown::new();
        for line in 0..grid.screen_lines() as i32 {
            let row = &grid[Line(line)];
            for col in 0..grid.columns() {
                if let Some(hidden) = row[Column(col)].zerowidth() {
                    each_mark(hidden, |serial, r, c| {
                        shown.entry(serial).or_insert((line - r as i32, col as i32 - c as i32));
                    });
                }
            }
        }
        shown.retain(|s, _| self.placements.contains_key(s));
        shown
    }

    fn delete<T: EventListener>(&mut self, term: &Term<T>, cmd: &Command) {
        let what = cmd.delete.unwrap_or(b'a');
        let free = what.is_ascii_uppercase();
        let mut touched = HashSet::new();
        match what.to_ascii_lowercase() {
            b'i' | b'n' => {
                let key = if what.eq_ignore_ascii_case(&b'i') { self.ids.get(&cmd.id) } else { self.numbers.get(&cmd.number) }.copied();
                if let Some(key) = key {
                    let one = cmd.placement;
                    self.placements.retain(|_, p| !(p.key == key && (one == 0 || p.id == one)));
                    self.virtuals.retain(|v| !(v.key == key && (one == 0 || v.id == one)));
                    touched.insert(key);
                }
            }
            b'r' => {
                let (lo, hi) = (cmd.x, cmd.y);
                let keys: Vec<u64> = self.ids.iter().filter(|(id, _)| (lo..=hi).contains(*id)).map(|(_, k)| *k).collect();
                for key in keys {
                    self.placements.retain(|_, p| p.key != key);
                    self.virtuals.retain(|v| v.key != key);
                    touched.insert(key);
                }
            }
            b'z' => {
                self.placements.retain(|_, p| {
                    let hit = p.z == cmd.z;
                    if hit {
                        touched.insert(p.key);
                    }
                    !hit
                });
            }
            what @ (b'a' | b'c' | b'p' | b'q' | b'x' | b'y') => {
                let cursor = term.grid().cursor.point;
                let (cx, cy) = match what {
                    b'c' => (cursor.column.0 as i32, cursor.line.0),
                    _ => (cmd.x as i32 - 1, cmd.y as i32 - 1),
                };
                for (serial, (line, col)) in self.shown(term) {
                    let Some(p) = self.placements.get(&serial) else { continue };
                    let rows = line..line + p.rows as i32;
                    let cols = col..col + p.cols as i32;
                    let hit = match what {
                        b'a' => true,
                        b'c' | b'p' => rows.contains(&cy) && cols.contains(&cx),
                        b'q' => rows.contains(&cy) && cols.contains(&cx) && p.z == cmd.z,
                        b'x' => cols.contains(&cx),
                        _ => rows.contains(&cy),
                    };
                    if hit {
                        touched.insert(p.key);
                        self.placements.remove(&serial);
                    }
                }
            }
            _ => {}
        }
        if free {
            for key in touched {
                if !self.placements.values().any(|p| p.key == key) && !self.virtuals.iter().any(|v| v.key == key) {
                    self.images.remove(&key);
                }
            }
            self.tidy();
        }
    }

    /// Drop a picture and everything showing it.
    fn forget(&mut self, key: u64) {
        self.images.remove(&key);
        self.placements.retain(|_, p| p.key != key);
        self.virtuals.retain(|v| v.key != key);
        self.tidy();
    }

    /// Forget names and placements of pictures that are gone (deleted, or pushed out by newer
    /// ones).
    fn tidy(&mut self) {
        let images = &self.images;
        self.ids.retain(|_, k| images.contains(k));
        self.numbers.retain(|_, k| images.contains(k));
        self.placements.retain(|_, p| images.contains(&p.key));
        self.virtuals.retain(|v| images.contains(&v.key));
    }

    /// A feature query (`a=q,e=…`): says which of its keys and values are understood.
    fn features(&self, cmd: &Command) -> Option<String> {
        if cmd.id == 0 || cmd.quiet >= 1 {
            return None;
        }
        let e = cmd.feature.unwrap_or(0);
        let mut keys = format!("i={}", cmd.id);
        if matches!(e, b't' | b'T' | b'q' | b'p' | b'd') {
            keys.push_str(&format!(",e={}", e as char));
            for (k, v) in &cmd.keys {
                let default = v == "0" || (*k == b'f' && v == "32") || (*k == b't' && v == "d");
                if default || matches!(k, b'a' | b'i' | b'I' | b'm' | b'q' | b'e') {
                    continue;
                }
                let sends = matches!(e, b't' | b'T' | b'q');
                let shows = matches!(e, b'T' | b'p');
                let ok = match k {
                    b'f' => sends && matches!(v.as_str(), "24" | "32" | "100"),
                    b't' => sends && (v == "d" || (self.local && matches!(v.as_str(), "f" | "t" | "s"))),
                    b'o' => sends && v == "z",
                    b's' | b'v' | b'S' | b'O' | b'N' => sends,
                    b'x' | b'y' | b'w' | b'h' | b'X' | b'Y' | b'c' | b'r' | b'z' | b'p' => shows || (e == b'd' && matches!(k, b'x' | b'y' | b'z' | b'p')),
                    b'C' | b'U' => shows && v == "1",
                    b'd' => e == b'd' && v.len() == 1 && "aAiInNcCfFpPqQrRxXyYzZ".contains(v.as_str()),
                    _ => false,
                };
                if ok {
                    keys.push_str(&format!(",{}={v}", *k as char));
                }
            }
        }
        Some(format!("\x1b_G{keys};OK\x1b\\"))
    }

    /// A placement by its number.
    pub fn placement(&self, serial: u32) -> Option<&Placement> {
        self.placements.get(&serial)
    }

    /// The virtual placement of the picture with this id (and placement id, when not 0).
    pub fn virtual_for(&self, image: u32, id: u32) -> Option<Virtual> {
        let key = *self.ids.get(&image)?;
        self.virtuals.iter().rev().find(|v| v.key == key && (id == 0 || v.id == id)).cloned()
    }

    /// A picture's texture and its size in pixels, made when it's first drawn (then the
    /// picture's pixels are let go of, since the texture holds them).
    pub fn texture(&mut self, ctx: &egui::Context, key: u64) -> Option<(egui::TextureId, Vec2)> {
        let pic = self.images.get_mut(&key)?;
        let size = Vec2::new(pic.width as f32, pic.height as f32);
        if pic.texture.is_none() {
            let pixels = pic.pixels.take()?;
            let image = egui::ColorImage::from_rgba_unmultiplied([pic.width as usize, pic.height as usize], &pixels);
            pic.texture = Some(ctx.load_texture(format!("rivet-term-picture-{key}"), image, egui::TextureOptions::LINEAR));
        }
        pic.texture.as_ref().map(|t| (t.id(), size))
    }

    /// Keep at most this many bytes of pictures from now on.
    pub fn set_quota(&mut self, bytes: usize) {
        self.images.set_budget(bytes);
        self.tidy();
    }

    /// How many pictures are kept, and their size in bytes.
    pub fn usage(&self) -> (usize, usize) {
        (self.images.len(), self.images.bytes())
    }
}

/// The answer to a command, unless it asked for none (or gave no id or number to answer to).
fn answer(cmd: &Command, id: u32, result: Result<(), String>) -> Option<String> {
    if id == 0 && cmd.number == 0 {
        return None;
    }
    let message = match result {
        Ok(()) if cmd.quiet >= 1 => return None,
        Err(_) if cmd.quiet >= 2 => return None,
        Ok(()) => "OK".to_string(),
        Err(e) => e,
    };
    let mut keys = Vec::new();
    if id != 0 {
        keys.push(format!("i={id}"));
    }
    if cmd.number != 0 {
        keys.push(format!("I={}", cmd.number));
    }
    if cmd.placement != 0 {
        keys.push(format!("p={}", cmd.placement));
    }
    Some(format!("\x1b_G{};{message}\x1b\\", keys.join(",")))
}

/// `rect` made as large as fits in it while keeping the picture's proportions, centered.
fn fit(rect: Rect, picture: Vec2, cell: Vec2) -> Rect {
    let room = rect.size() * cell;
    let scale = (room.x / picture.x).min(room.y / picture.y);
    let size = picture * scale / cell;
    Rect::from_center_size(rect.center(), size)
}

/// Where in a placeholder cell a virtual placement's picture shows: the part of the cell (as
/// fractions of it) and the part of the picture (in its pixels), or None for a cell outside it.
pub fn placeholder_part(v: &Virtual, row: u32, col: u32, cell: Vec2) -> Option<(Rect, Rect)> {
    let whole = fit(Rect::from_min_size(Pos2::ZERO, Vec2::new(v.cols as f32, v.rows as f32)), v.src.size(), cell);
    let square = Rect::from_min_size(Pos2::new(col as f32, row as f32), Vec2::splat(1.0));
    let part = whole.intersect(square);
    if part.width() <= 0.0 || part.height() <= 0.0 {
        return None;
    }
    let scale = v.src.size() / whole.size();
    let src = Rect::from_min_max(v.src.min + ((part.min - whole.min) * scale), v.src.min + ((part.max - whole.min) * scale));
    Some((part.translate(-square.min.to_vec2()), src))
}

fn inflate(cmd: &Command, data: Vec<u8>) -> Result<Vec<u8>, String> {
    match cmd.compression {
        None => Ok(data),
        Some(b'z') => {
            let mut out = Vec::new();
            flate2::read::ZlibDecoder::new(&data[..]).take(QUOTA as u64 + 1).read_to_end(&mut out).map_err(|_| "EINVAL:the data could not be inflated".to_string())?;
            if out.len() > QUOTA {
                return Err("EFBIG:image is too large".into());
            }
            Ok(out)
        }
        Some(_) => Err("EINVAL:unknown compression".into()),
    }
}

/// Pixels from the data: width, height and RGBA.
fn decode(cmd: &Command, data: Vec<u8>) -> Result<(u32, u32, Vec<u8>), String> {
    let too_large = |w: u32, h: u32| w > MAX_SIDE || h > MAX_SIDE || w as usize * h as usize * 4 > QUOTA;
    match cmd.format {
        0 | 24 | 32 => {
            let (w, h) = (cmd.width, cmd.height);
            if w == 0 || h == 0 {
                return Err("EINVAL:the width and height are missing".into());
            }
            if too_large(w, h) {
                return Err("EFBIG:image is too large".into());
            }
            let per = if cmd.format == 24 { 3 } else { 4 };
            let n = w as usize * h as usize;
            if data.len() < n * per {
                return Err("ENODATA:insufficient image data".into());
            }
            let mut data = data;
            if per == 4 {
                data.truncate(n * 4);
                return Ok((w, h, data));
            }
            let mut rgba = Vec::with_capacity(n * 4);
            for p in data[..n * 3].as_chunks::<3>().0 {
                rgba.extend_from_slice(&[p[0], p[1], p[2], 255]);
            }
            Ok((w, h, rgba))
        }
        100 => {
            let bad = |_| "EINVAL:the PNG could not be read".to_string();
            let mut decoder = png::Decoder::new(std::io::Cursor::new(&data[..]));
            decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA);
            let mut reader = decoder.read_info().map_err(bad)?;
            let (w, h) = (reader.info().width, reader.info().height);
            if too_large(w, h) {
                return Err("EFBIG:image is too large".into());
            }
            let mut buf = vec![0; reader.output_buffer_size().ok_or("EINVAL:the PNG could not be read")?];
            let info = reader.next_frame(&mut buf).map_err(bad)?;
            buf.truncate(info.buffer_size());
            let rgba = match info.color_type {
                png::ColorType::Rgba => buf,
                png::ColorType::Rgb => buf.as_chunks::<3>().0.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
                png::ColorType::GrayscaleAlpha => buf.as_chunks::<2>().0.iter().flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
                png::ColorType::Grayscale => buf.iter().flat_map(|g| [*g, *g, *g, 255]).collect(),
                png::ColorType::Indexed => return Err("EINVAL:the PNG could not be read".into()),
            };
            if rgba.len() < w as usize * h as usize * 4 {
                return Err("ENODATA:insufficient image data".into());
            }
            Ok((w, h, rgba))
        }
        _ => Err("EINVAL:unsupported format".into()),
    }
}

/// Folders a temporary file may be deleted from.
fn temp_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/tmp"), PathBuf::from("/dev/shm"), std::env::temp_dir()];
    if let Some(t) = std::env::var_os("TMPDIR") {
        dirs.push(PathBuf::from(t));
    }
    dirs.iter().filter_map(|d| std::fs::canonicalize(d).ok()).collect()
}

/// A regular file's bytes (at most `size` of them from `offset`, or all when `size` is 0). Nothing
/// under /proc, /sys or /dev (but /dev/shm) is read. A temporary file is deleted afterwards when
/// it is in a temporary folder and its path says it's for this protocol.
fn read_file(name: &str, offset: u32, size: u32, temporary: bool) -> Option<Vec<u8>> {
    let path = Path::new(name);
    if !path.is_absolute() {
        return None;
    }
    let real = std::fs::canonicalize(path).ok()?;
    let special = ["/proc", "/sys", "/dev"].iter().any(|d| real.starts_with(d)) && !real.starts_with("/dev/shm");
    if special || !std::fs::metadata(&real).ok()?.is_file() {
        return None;
    }
    let bytes = std::fs::File::open(&real).ok().and_then(|f| read_part(f, offset, size));
    if temporary && real.to_string_lossy().contains("tty-graphics-protocol") && temp_dirs().iter().any(|d| real.starts_with(d)) {
        let _ = std::fs::remove_file(&real);
    }
    bytes
}

fn read_part(mut f: std::fs::File, offset: u32, size: u32) -> Option<Vec<u8>> {
    f.seek(SeekFrom::Start(offset as u64)).ok()?;
    let mut out = Vec::new();
    let limit = if size == 0 { QUOTA as u64 + 1 } else { size as u64 };
    f.take(limit).read_to_end(&mut out).ok()?;
    // A file shorter than `size` is read whole (some programs give a larger size); whether that
    // is enough for the picture is up to its format.
    if out.len() > QUOTA {
        return None;
    }
    Some(out)
}

/// A POSIX shared memory object's bytes; the object is unlinked afterwards, as the protocol asks.
fn read_shared(name: &str, offset: u32, size: u32) -> Option<Vec<u8>> {
    let c = std::ffi::CString::new(name).ok()?;
    // SAFETY: a valid C string; the descriptor is owned by the File made from it.
    let fd = unsafe { libc::shm_open(c.as_ptr(), libc::O_RDONLY, 0) };
    if fd < 0 {
        return None;
    }
    let file = unsafe { <std::fs::File as std::os::fd::FromRawFd>::from_raw_fd(fd) };
    let regular = file.metadata().is_ok_and(|m| m.is_file());
    let bytes = if regular { read_part(file, offset, size) } else { None };
    // SAFETY: the same valid C string.
    unsafe { libc::shm_unlink(c.as_ptr()) };
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pump::Pump;
    use crate::session::Size;
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::term::Config;
    use std::io::Write;
    use std::sync::{Arc, Mutex, mpsc};

    struct Screen {
        term: Term<VoidListener>,
        pump: Pump,
        answers: mpsc::Receiver<String>,
    }

    /// A screen of `cols` by `lines` cells of 10 by 20 pixels, fed through the pump.
    fn screen(cols: u16, lines: u16, local: bool) -> Screen {
        let size = Size { cols, lines, cell_w: 10, cell_h: 20 };
        let term = Term::new(Config { scrolling_history: 100, ..Default::default() }, &size, VoidListener);
        let (tx, answers) = mpsc::channel();
        let pump = Pump::new(Arc::new(Mutex::new(Graphics::new(local, (10, 20)))), move |a| {
            let _ = tx.send(a);
        });
        Screen { term, pump, answers }
    }

    impl Screen {
        fn feed(&mut self, bytes: &[u8]) {
            self.pump.feed(&mut self.term, bytes);
        }
        fn answers(&self) -> Vec<String> {
            self.answers.try_iter().collect()
        }
        fn gfx(&self) -> std::sync::MutexGuard<'_, Graphics> {
            self.pump.graphics.lock().unwrap()
        }
        fn shown(&self) -> Vec<(i32, i32)> {
            let mut v: Vec<_> = self.gfx().shown(&self.term).into_values().collect();
            v.sort();
            v
        }
        fn cursor(&self) -> (i32, usize) {
            let p = self.term.grid().cursor.point;
            (p.line.0, p.column.0)
        }
        /// Whether a line (negative: the scrollback) has a picture's marks.
        fn marked(&self, line: i32) -> bool {
            let grid = self.term.grid();
            (0..grid.columns()).any(|c| grid[Line(line)][Column(c)].zerowidth().is_some_and(|z| z.iter().any(|c| is_mark(*c))))
        }
    }

    fn b64(bytes: &[u8]) -> String {
        base64::engine::general_purpose::STANDARD.encode(bytes)
    }

    /// An RGBA picture's escape code: `keys`, then its data in chunks of at most 4096.
    fn send(keys: &str, w: u32, h: u32) -> Vec<u8> {
        let data = b64(&vec![200u8; (w * h * 4) as usize]);
        let chunks: Vec<&str> = data.as_bytes().chunks(4096).map(|c| std::str::from_utf8(c).unwrap()).collect();
        let mut out = String::new();
        for (i, c) in chunks.iter().enumerate() {
            let more = if i + 1 < chunks.len() { 1 } else { 0 };
            let head = if i == 0 { format!("{keys},f=32,s={w},v={h},") } else { String::new() };
            out.push_str(&format!("\x1b_G{head}m={more};{c}\x1b\\"));
        }
        out.into_bytes()
    }

    #[test]
    fn commands_are_read_key_by_key() {
        let c = Command::parse(b"a=T,f=100,i=7,z=-3,m=1,C=1,U=1;QUJD");
        assert_eq!((c.action, c.format, c.id, c.z, c.more, c.stay, c.virtual_), (Some(b'T'), 100, 7, -3, true, true, true));
        assert_eq!(c.payload, b"QUJD");
        assert!(c.bad.is_none());
        assert!(Command::parse(b"i=x").bad.is_some());
        assert!(Command::parse(b"ab=1").bad.is_some());
    }

    #[test]
    fn queries_are_answered_and_store_nothing() {
        let mut s = screen(20, 5, true);
        // What ratatui-image and others send to find out whether pictures work.
        s.feed(b"\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[16t\x1b[");
        s.feed(b"c");
        assert_eq!(s.answers(), ["\x1b_Gi=31;OK\x1b\\", "\x1b[6;20;10t", "\x1b[?62;22c"], "a request split across two reads is still answered once");
        assert_eq!(s.gfx().usage(), (0, 0), "a query keeps nothing");
        // Compressed data.
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(&[1, 2, 3]).unwrap();
        s.feed(format!("\x1b_Gi=32,s=1,v=1,a=q,t=d,f=24,o=z;{}\x1b\\", b64(&z.finish().unwrap())).as_bytes());
        assert_eq!(s.answers(), ["\x1b_Gi=32;OK\x1b\\"]);
        // Too little data, a quiet query, and one with no id get what they asked for.
        s.feed(b"\x1b_Gi=33,s=2,v=2,a=q,f=24;AAAA\x1b\\\x1b_Gi=34,q=2,s=2,v=2,a=q,f=24;AAAA\x1b\\\x1b_Ga=q,s=1,v=1,f=24;AAAA\x1b\\");
        assert_eq!(s.answers(), ["\x1b_Gi=33;ENODATA:insufficient image data\x1b\\"]);
        // Features.
        s.feed(b"\x1b_Ga=q,i=35,e=T,U=1,C=1,f=100,t=s,P=3\x1b\\\x1b_Ga=q,i=36,e=f\x1b\\");
        assert_eq!(s.answers(), ["\x1b_Gi=35,e=T,U=1,C=1,f=100,t=s;OK\x1b\\", "\x1b_Gi=36;OK\x1b\\"]);
        // Both i and I.
        s.feed(b"\x1b_Gi=1,I=2,a=q;AAAA\x1b\\");
        assert_eq!(s.answers(), ["\x1b_Gi=1,I=2;EINVAL:both i and I were given\x1b\\"]);
    }

    #[test]
    fn a_program_elsewhere_cannot_name_files_here() {
        let mut s = screen(20, 5, false);
        s.feed(format!("\x1b_Gi=1,a=q,t=f,f=100;{}\x1b\\", b64(b"/etc/hostname")).as_bytes());
        assert_eq!(s.answers(), ["\x1b_Gi=1;EBADF:Failed to read image file\x1b\\"]);
        s.feed(b"\x1b_Ga=q,i=2,e=t,t=f\x1b\\");
        assert_eq!(s.answers(), ["\x1b_Gi=2,e=t;OK\x1b\\"], "nor say it can");
    }

    #[test]
    fn a_picture_is_shown_at_the_cursor_and_the_cursor_moves_past_it() {
        let mut s = screen(10, 5, true);
        s.feed(b"\x1b[2;4H");
        // 20 by 40 pixels: two columns, two rows. Sent in chunks.
        s.feed(&send("a=T,i=5", 20, 40));
        assert_eq!(s.answers(), ["\x1b_Gi=5;OK\x1b\\"]);
        assert_eq!(s.shown(), [(1, 3)]);
        assert_eq!(s.cursor(), (2, 5), "to the right of its last row");
        assert_eq!(s.gfx().usage(), (1, 20 * 40 * 4));
        // Shown again with C=1: the cursor stays.
        s.feed(b"\x1b[1;1H\x1b_Ga=p,i=5,C=1\x1b\\");
        assert_eq!(s.answers(), ["\x1b_Gi=5;OK\x1b\\"]);
        assert_eq!(s.shown(), [(0, 0), (1, 3)]);
        assert_eq!(s.cursor(), (0, 0));
        // An unknown picture.
        s.feed(b"\x1b_Ga=p,i=9\x1b\\");
        assert_eq!(s.answers(), ["\x1b_Gi=9;ENOENT:no image with this id\x1b\\"]);
    }

    #[test]
    fn placing_one_again_by_its_placement_id_moves_it() {
        let mut s = screen(10, 5, true);
        s.feed(&send("a=t,i=2,q=1", 10, 20));
        s.feed(b"\x1b_Ga=p,i=2,p=7,C=1\x1b\\\x1b[3;5H\x1b_Ga=p,i=2,p=7,C=1\x1b\\");
        assert_eq!(s.answers(), ["\x1b_Gi=2,p=7;OK\x1b\\", "\x1b_Gi=2,p=7;OK\x1b\\"]);
        assert_eq!(s.shown(), [(2, 4)]);
    }

    #[test]
    fn pictures_scroll_with_the_text_into_the_scrollback() {
        let mut s = screen(10, 4, true);
        s.feed(b"top\r\n");
        s.feed(&send("a=T,q=2", 10, 40));
        assert_eq!(s.shown(), [(1, 0)]);
        s.feed(b"\r\n\r\n");
        assert_eq!(s.shown(), [(0, 0)]);
        s.feed(b"\r\n");
        assert_eq!(s.shown(), [(-1, 0)], "half off the top, still shown by its second row");
        s.feed(b"\r\n\r\n");
        assert!(s.shown().is_empty());
        assert!(s.marked(-2) && s.marked(-3), "it's in the scrollback, with its text");
        assert!(!s.marked(-1) && !s.marked(-4));
    }

    #[test]
    fn clearing_and_the_other_screen_take_pictures_with_the_text_but_erasing_text_does_not() {
        let mut s = screen(10, 5, true);
        s.feed(&send("a=T,i=1,q=2", 20, 40));
        assert_eq!(s.shown(), [(0, 0)]);
        // Erasing one of its rows leaves it.
        s.feed(b"\x1b[1;1H\x1b[2K");
        assert_eq!(s.shown(), [(0, 0)]);
        // The other screen starts empty, and coming back shows it again.
        s.feed(b"\x1b[?1049h");
        assert!(s.shown().is_empty());
        s.feed(b"\x1b[?1049l");
        assert_eq!(s.shown(), [(0, 0)]);
        // Clearing the screen (and the scrollback, as `clear` does).
        s.feed(b"\x1b[H\x1b[2J\x1b[3J");
        assert!(s.shown().is_empty());
        // A resize keeps it with its cells.
        s.feed(b"\x1b[3;3H");
        s.feed(&send("a=T,i=2,q=2", 10, 20));
        s.term.resize(Size { cols: 12, lines: 8, cell_w: 10, cell_h: 20 });
        assert_eq!(s.shown(), [(2, 2)]);
    }

    #[test]
    fn deleting() {
        let mut s = screen(20, 6, true);
        s.feed(&send("a=t,i=1,q=2", 10, 20));
        s.feed(&send("a=t,i=2,q=2", 10, 20));
        let at = |row: u32, col: u32, id: u32| format!("\x1b[{row};{col}H\x1b_Ga=p,i={id},C=1,q=1\x1b\\");
        s.feed(format!("{}{}{}", at(1, 1, 1), at(3, 5, 1), at(5, 10, 2)).as_bytes());
        assert_eq!(s.shown(), [(0, 0), (2, 4), (4, 9)]);
        // The one over a cell (1-based x and y).
        s.feed(b"\x1b_Ga=d,d=p,x=5,y=3\x1b\\");
        assert_eq!(s.shown(), [(0, 0), (4, 9)]);
        // A picture's: its data stays with lower case, so it can be shown again.
        s.feed(b"\x1b_Ga=d,d=i,i=2\x1b\\");
        assert_eq!(s.shown(), [(0, 0)]);
        assert_eq!(s.gfx().usage().0, 2);
        s.feed(at(5, 10, 2).as_bytes());
        assert_eq!(s.shown(), [(0, 0), (4, 9)]);
        // Upper case lets go of the data too.
        s.feed(b"\x1b_Ga=d,d=I,i=2\x1b\\");
        assert_eq!(s.gfx().usage().0, 1);
        // Under the cursor, then everything.
        s.feed(b"\x1b[6;10H\x1b_Ga=d,d=c\x1b\\");
        assert_eq!(s.shown(), [(0, 0)]);
        s.feed(b"\x1b_Ga=d\x1b\\");
        assert!(s.shown().is_empty());
        // A delete ends a picture still arriving.
        s.feed(b"\x1b_Ga=t,i=3,f=32,s=1,v=1,m=1;AAAA\x1b\\\x1b_Ga=d,d=A\x1b\\\x1b_Ga=p,i=3\x1b\\");
        assert_eq!(s.answers(), ["\x1b_Gi=3;ENOENT:no image with this id\x1b\\"]);
        assert_eq!(s.gfx().usage().0, 1, "picture 1 was only taken down (lower case), so its data stays");
    }

    #[test]
    fn numbers_get_ids_from_the_terminal() {
        let mut s = screen(20, 6, true);
        s.feed(&send("a=t,I=13", 1, 1));
        let a = s.answers();
        assert_eq!(a.len(), 1);
        assert!(a[0].starts_with("\x1b_Gi=") && a[0].ends_with(",I=13;OK\x1b\\"), "{a:?}");
        s.feed(b"\x1b_Ga=p,I=13,C=1\x1b\\");
        assert_eq!(s.shown(), [(0, 0)]);
    }

    #[test]
    fn png_and_rgb() {
        let mut png = Vec::new();
        let mut e = png::Encoder::new(&mut png, 3, 2);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&[9; 18]).unwrap();
        let mut s = screen(20, 6, true);
        s.feed(format!("\x1b_Ga=t,i=1,f=100;{}\x1b\\", b64(&png)).as_bytes());
        s.feed(format!("\x1b_Ga=t,i=2,f=24,s=2,v=1;{}\x1b\\", b64(&[1, 2, 3, 4, 5, 6])).as_bytes());
        s.feed(b"\x1b_Ga=t,i=3,f=100;AAAA\x1b\\");
        assert_eq!(s.answers(), ["\x1b_Gi=1;OK\x1b\\", "\x1b_Gi=2;OK\x1b\\", "\x1b_Gi=3;EINVAL:the PNG could not be read\x1b\\"]);
        assert_eq!(s.gfx().usage(), (2, 3 * 2 * 4 + 2 * 4));
    }

    #[test]
    fn files_temporary_files_and_shared_memory() {
        let mut s = screen(20, 6, true);
        let dir = std::env::temp_dir();
        let pixel = [10u8, 20, 30, 255];
        let plain = dir.join(format!("rivet-term-picture-{}", std::process::id()));
        std::fs::write(&plain, pixel).unwrap();
        let temp = dir.join(format!("tty-graphics-protocol-rivet-{}", std::process::id()));
        std::fs::write(&temp, pixel).unwrap();
        s.feed(format!("\x1b_Ga=t,i=1,t=f,s=1,v=1;{}\x1b\\", b64(plain.to_str().unwrap().as_bytes())).as_bytes());
        s.feed(format!("\x1b_Ga=t,i=2,t=t,s=1,v=1;{}\x1b\\", b64(temp.to_str().unwrap().as_bytes())).as_bytes());
        s.feed(format!("\x1b_Ga=t,i=3,t=f,s=1,v=1;{}\x1b\\", b64(b"/proc/self/environ")).as_bytes());
        s.feed(format!("\x1b_Ga=t,i=4,t=f,s=1,v=1;{}\x1b\\", b64(b"/no/such/file")).as_bytes());
        assert_eq!(s.answers(), ["\x1b_Gi=1;OK\x1b\\", "\x1b_Gi=2;OK\x1b\\", "\x1b_Gi=3;EBADF:Failed to read image file\x1b\\", "\x1b_Gi=4;EBADF:Failed to read image file\x1b\\"]);
        assert!(plain.exists() && !temp.exists(), "only the temporary file is deleted");
        std::fs::remove_file(&plain).unwrap();

        let name = format!("/rivet-term-test-{}", std::process::id());
        let c = std::ffi::CString::new(name.clone()).unwrap();
        unsafe {
            let fd = libc::shm_open(c.as_ptr(), libc::O_CREAT | libc::O_RDWR, 0o600);
            assert!(fd >= 0);
            assert_eq!(libc::write(fd, pixel.as_ptr().cast(), 4), 4);
            libc::close(fd);
        }
        s.feed(format!("\x1b_Ga=t,i=5,t=s,s=1,v=1;{}\x1b\\", b64(name.as_bytes())).as_bytes());
        assert_eq!(s.answers(), ["\x1b_Gi=5;OK\x1b\\"]);
        assert!(unsafe { libc::shm_open(c.as_ptr(), libc::O_RDONLY, 0) } < 0, "the shared memory is unlinked");
    }

    #[test]
    fn the_quota_lets_the_oldest_go() {
        let mut s = screen(20, 6, true);
        s.gfx().set_quota(1000);
        for id in 1..=3 {
            s.feed(&send(&format!("a=t,i={id},q=1"), 10, 10));
        }
        assert_eq!(s.gfx().usage(), (2, 800));
        s.feed(b"\x1b_Ga=p,i=1\x1b\\\x1b_Ga=p,i=3,C=1,q=1\x1b\\");
        assert_eq!(s.answers(), ["\x1b_Gi=1;ENOENT:no image with this id\x1b\\"]);
    }

    #[test]
    fn placeholders_show_their_part_of_the_picture() {
        let mut s = screen(20, 6, true);
        // A virtual placement: no marks, the cursor stays.
        s.feed(&send("a=T,U=1,i=42,c=2,r=1,q=2", 10, 20));
        assert!(s.shown().is_empty());
        assert_eq!(s.cursor(), (0, 0));
        let v = s.gfx().virtual_for(42, 0).unwrap();
        assert_eq!((v.cols, v.rows), (2, 1));
        // A 10 by 20 picture in two 10 by 20 cells sits centered: half of each cell.
        let cell = Vec2::new(10.0, 20.0);
        let (part, src) = placeholder_part(&v, 0, 0, cell).unwrap();
        assert_eq!(part, Rect::from_min_max(Pos2::new(0.5, 0.0), Pos2::new(1.0, 1.0)));
        assert_eq!(src, Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(5.0, 20.0)));
        let (part, src) = placeholder_part(&v, 0, 1, cell).unwrap();
        assert_eq!((part.min.x, part.max.x, src.min.x, src.max.x), (0.0, 0.5, 5.0, 10.0));
        assert!(placeholder_part(&v, 1, 0, cell).is_none());
        assert_eq!(diacritic('\u{305}'), Some(0));
        assert_eq!(diacritic('\u{30d}'), Some(1));
        assert_eq!(color_number(Some(Color::Indexed(42))), 42);
    }
}
