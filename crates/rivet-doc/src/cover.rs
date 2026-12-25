//! The first page of a PDF or a comic zip (.cbz) as a small picture, for thumbnails and
//! previews in an app that shows files rather than reads them (Rivet Files).
//!
//! [`fetch`] draws in a process of its own: the program runs itself with [`HELPER_ARG`], so
//! the app must call [`helper`] first thing in `main`. PDFium is then only ever loaded there, a
//! file that crashes or hangs it takes that process and not the window, and what it used goes
//! back to the system when it ends. A few run at once at most; the helper holds its own memory
//! to a limit and ends itself if its parent is gone or it runs too long.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::{Bitmap, OpenError, PdfiumStatus};

/// The argument that makes the program draw a cover and quit: `--doc-cover PX FILE`.
pub const HELPER_ARG: &str = "--doc-cover";
/// A cover that takes longer than this is given up on.
const TIMEOUT: Duration = Duration::from_secs(15);
/// The longest edge a cover can be asked for.
const MAX_PX: u32 = 4096;
/// Helpers drawing at once; the rest wait their turn.
const AT_ONCE: usize = 3;
/// The most memory a helper may take for its data: room for a scanned page's pictures, not for a
/// file built to eat the computer.
const MEMORY: u64 = 1 << 30;

/// Set once PDFium was found but wouldn't load in a helper, so PDFs stop asking for covers.
static PDFIUM_BROKEN: AtomicBool = AtomicBool::new(false);

pub struct Cover {
    pub bitmap: Bitmap,
    pub pages: usize,
    pub title: Option<String>,
    pub author: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoverError {
    Locked,
    NoPdfium,
    Failed,
}

impl CoverError {
    fn code(self) -> i32 {
        match self {
            CoverError::Failed => 1,
            CoverError::Locked => 2,
            CoverError::NoPdfium => 3,
        }
    }
}

impl From<OpenError> for CoverError {
    fn from(e: OpenError) -> CoverError {
        match e {
            OpenError::NeedsPassword { .. } => CoverError::Locked,
            OpenError::NoPdfium(_) => CoverError::NoPdfium,
            OpenError::Failed(_) | OpenError::TooBig => CoverError::Failed,
        }
    }
}

fn is_pdf(mime: &str) -> bool {
    matches!(mime, "application/pdf" | "application/x-pdf")
}

fn is_comic_zip(mime: &str) -> bool {
    matches!(mime, "application/vnd.comicbook+zip" | "application/x-cbz")
}

/// Whether a cover can be drawn for this kind of file: comic zips always, PDFs when PDFium is
/// here (looked for once).
pub fn supported(mime: &str) -> bool {
    static PDFIUM: OnceLock<bool> = OnceLock::new();
    is_comic_zip(mime) || (is_pdf(mime) && !PDFIUM_BROKEN.load(Ordering::Relaxed) && *PDFIUM.get_or_init(|| crate::pdfium_status() != PdfiumStatus::Missing))
}

/// The cover's size: the page's shape with its longest edge `px`.
pub(crate) fn fit(width: f32, height: f32, px: u32) -> (u32, u32) {
    let scale = px as f32 / width.max(height).max(1.0);
    (((width * scale).round() as u32).clamp(1, px), ((height * scale).round() as u32).clamp(1, px))
}

/// Draw the cover here. PDFium can't be called from two threads at once: this is for the
/// helper process, which has one.
pub fn draw(path: &Path, px: u32) -> Result<Cover, CoverError> {
    let px = px.clamp(1, MAX_PX);
    // By what the file holds, not its name: a zip is a comic, anything else goes to PDFium.
    let mut head = [0u8; 4];
    let zipped = std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_ok() && head == *b"PK\x03\x04";
    if zipped { crate::comic::cover(path, px) } else { crate::pdf::cover(path, px) }
}

/// In `main`: when the program was started to draw a cover, draw it and give the code to exit
/// with.
pub fn helper() -> Option<i32> {
    let mut args = std::env::args_os().skip(1);
    if args.next()? != HELPER_ARG {
        return None;
    }
    let px = args.next().and_then(|p| p.to_str()?.parse().ok());
    let (Some(px), Some(path)) = (px, args.next()) else { return Some(CoverError::Failed.code()) };
    limit_self();
    Some(match draw(Path::new(&path), px) {
        Ok(cover) => match write(&cover, &mut std::io::stdout().lock()) {
            Ok(()) => 0,
            Err(_) => CoverError::Failed.code(),
        },
        Err(e) => e.code(),
    })
}

/// Hold the helper to its memory, and have it end on its own a little after its parent would
/// have stopped it, even when the parent is gone.
fn limit_self() {
    #[cfg(unix)]
    unsafe {
        let data = libc::rlimit { rlim_cur: MEMORY as libc::rlim_t, rlim_max: MEMORY as libc::rlim_t };
        libc::setrlimit(libc::RLIMIT_DATA, &data);
        libc::alarm(TIMEOUT.as_secs() as libc::c_uint + 5);
    }
}

/// One of the few places to draw a cover in, held until dropped.
struct Turn;

static TURNS: (Mutex<usize>, Condvar) = (Mutex::new(0), Condvar::new());

impl Turn {
    fn wait() -> Turn {
        let mut busy = TURNS.0.lock().unwrap_or_else(|e| e.into_inner());
        while *busy >= AT_ONCE {
            busy = TURNS.1.wait(busy).unwrap_or_else(|e| e.into_inner());
        }
        *busy += 1;
        Turn
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        *TURNS.0.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
        TURNS.1.notify_one();
    }
}

/// Three lines (width, height and pages; the title; the author) and then the pixels.
fn write(c: &Cover, out: &mut impl Write) -> std::io::Result<()> {
    let line = |s: &Option<String>| s.as_deref().unwrap_or("").replace(['\n', '\r'], " ").chars().take(500).collect::<String>();
    writeln!(out, "{} {} {}\n{}\n{}", c.bitmap.width, c.bitmap.height, c.pages, line(&c.title), line(&c.author))?;
    out.write_all(&c.bitmap.rgba)?;
    out.flush()
}

fn read(mut bytes: &[u8]) -> Option<Cover> {
    let mut line = || {
        let end = bytes.iter().position(|b| *b == b'\n')?;
        let s = String::from_utf8_lossy(&bytes[..end]).into_owned();
        bytes = &bytes[end + 1..];
        Some(s)
    };
    let (size, title, author) = (line()?, line()?, line()?);
    let mut n = size.split(' ').map(|n| n.parse::<usize>().ok());
    let (width, height, pages) = (n.next()??, n.next()??, n.next()??);
    let some = |s: String| Some(s.trim().to_string()).filter(|s| !s.is_empty());
    (bytes.len() == width.checked_mul(height)?.checked_mul(4)?).then(|| Cover { bitmap: Bitmap { width: width as u32, height: height as u32, rgba: bytes.to_vec() }, pages, title: some(title), author: some(author) })
}

/// Draw the cover in a process of its own. Slow: call it from a background thread.
pub fn fetch(path: &Path, px: u32) -> Result<Cover, CoverError> {
    let result = run_helper(path, px.clamp(1, MAX_PX));
    if result.as_ref().err() == Some(&CoverError::NoPdfium) {
        PDFIUM_BROKEN.store(true, Ordering::Relaxed);
    }
    result
}

fn run_helper(path: &Path, px: u32) -> Result<Cover, CoverError> {
    let _turn = Turn::wait();
    // The running program, even after an update has replaced its file.
    let program = if cfg!(target_os = "linux") { "/proc/self/exe".into() } else { std::env::current_exe().map_err(|_| CoverError::Failed)? };
    let mut child = Command::new(program).arg(HELPER_ARG).arg(px.to_string()).arg(path).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_| CoverError::Failed)?;
    let Some(out) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(CoverError::Failed);
    };
    // Read while it writes, so a big cover can't fill the pipe and stall it. More than a cover
    // can be closes the pipe, which ends the helper.
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = out.take(u64::from(px) * u64::from(px) * 4 + 4096).read_to_end(&mut bytes);
        bytes
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s.code(),
            Ok(None) if start.elapsed() < TIMEOUT => std::thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let bytes = reader.join().map_err(|_| CoverError::Failed)?;
    match status {
        Some(0) => read(&bytes).ok_or(CoverError::Failed),
        Some(c) if c == CoverError::Locked.code() => Err(CoverError::Locked),
        Some(c) if c == CoverError::NoPdfium.code() => Err(CoverError::NoPdfium),
        _ => Err(CoverError::Failed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A comic's cover is its first page by the way people count, at the size asked for.
    #[test]
    fn a_comic_cover_is_its_first_page() {
        let dir = std::env::temp_dir().join(format!("rivet-doc-cover-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Story.cbz");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        for (name, w) in [("page 10.png", 400), ("page 2.png", 200)] {
            let mut png = std::io::Cursor::new(Vec::new());
            image::RgbaImage::new(w, 400).write_to(&mut png, image::ImageFormat::Png).unwrap();
            zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(png.get_ref()).unwrap();
        }
        zip.finish().unwrap();
        let cover = draw(&path, 100).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!((cover.bitmap.width, cover.bitmap.height, cover.pages), (50, 100, 2));
        let mut sent = Vec::new();
        write(&cover, &mut sent).unwrap();
        let got = read(&sent).unwrap();
        assert_eq!((got.bitmap.width, got.bitmap.height, got.pages, got.bitmap.rgba.len()), (50, 100, 2, 50 * 100 * 4));
        assert!(read(&sent[..sent.len() - 1]).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A PDF's cover is its first page, with what the document says about itself. Skipped
    /// where there's no PDFium.
    #[test]
    fn a_pdf_cover_is_its_first_page() {
        if crate::pdfium_status() == PdfiumStatus::Missing {
            return;
        }
        let path = std::env::temp_dir().join(format!("rivet-doc-cover-{}.pdf", std::process::id()));
        // No cross-reference table: PDFium finds the objects itself.
        std::fs::write(
            &path,
            "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Count 2 /Kids [3 0 R 3 0 R] >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 200 400] >> endobj\n4 0 obj << /Title (Field guide) >> endobj\ntrailer << /Root 1 0 R /Info 4 0 R >>\n%%EOF\n",
        )
        .unwrap();
        let cover = draw(&path, 100).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!((cover.bitmap.width, cover.bitmap.height, cover.pages), (50, 100, 2));
        assert_eq!(cover.title.as_deref(), Some("Field guide"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn covers_keep_the_pages_shape() {
        assert_eq!(fit(612.0, 792.0, 256), (198, 256));
        assert_eq!(fit(1000.0, 10.0, 256), (256, 3));
    }
}
