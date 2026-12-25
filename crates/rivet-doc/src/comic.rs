//! Comic book archives: a zip (.cbz) read here, or a rar or 7z (.cbr, .cb7) taken apart by the
//! system's archive tools into a folder of this program's own, removed when the comic closes.
//! The pages are the pictures inside, in the order their names count.

use std::collections::VecDeque;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use image::RgbaImage;

use crate::cover::{Cover, CoverError};
use crate::picture::{decode, draw};
use crate::{Bitmap, Document, Kind, OpenError, PICTURE_ENDS, natural_cmp};

enum Source {
    Zip(zip::ZipArchive<File>),
    /// Taken apart into a folder of our own (the first), the pages under the second.
    Folder(PathBuf, PathBuf),
}

pub struct Comic {
    source: Source,
    /// The pages' names in the archive, in order.
    pages: Vec<String>,
    sizes: Vec<[f32; 2]>,
    /// The last few pages read, so zooming doesn't read a page again.
    decoded: VecDeque<(usize, RgbaImage)>,
}

fn is_picture(name: &str) -> bool {
    let lower = name.to_lowercase();
    !lower.starts_with("__macosx/") && !lower.rsplit('/').next().unwrap_or("").starts_with('.') && PICTURE_ENDS.iter().any(|e| lower.ends_with(&format!(".{e}")))
}

/// A picture's width and height from its first bytes.
fn dimensions(head: &[u8]) -> Option<[f32; 2]> {
    let r = image::ImageReader::new(std::io::Cursor::new(head)).with_guessed_format().ok()?;
    r.into_dimensions().ok().map(|(w, h)| [w as f32, h as f32])
}

pub fn open(path: &Path, limit: rivet_archive::Limit, stop: &AtomicBool) -> Result<Comic, OpenError> {
    let zipped = File::open(path).ok().and_then(|f| zip::ZipArchive::new(f).ok());
    let mut comic = match zipped {
        Some(mut z) => {
            let mut pages: Vec<String> = z.file_names().filter_map(|n| n.ok().map(|n| n.into_owned())).filter(|n| is_picture(n)).collect();
            pages.sort_by(|a, b| natural_cmp(a, b));
            let mut sizes = Vec::with_capacity(pages.len());
            for name in &pages {
                let mut head = Vec::new();
                if let Ok(f) = z.by_name(name) {
                    let _ = f.take(256 * 1024).read_to_end(&mut head);
                }
                sizes.push(dimensions(&head).unwrap_or([0.0, 0.0]));
            }
            Comic { source: Source::Zip(z), pages, sizes, decoded: VecDeque::new() }
        }
        None => {
            let dir = crate::scratch_dir("comic");
            std::fs::create_dir_all(&dir).map_err(|e| OpenError::Failed(rivet_i18n::t!("error-no-room", error = e.to_string())))?;
            let made = rivet_archive::extract_within(path, &dir, limit, stop, &rivet_archive::free_name).map_err(|e| {
                let _ = std::fs::remove_dir_all(&dir);
                if e == rivet_archive::OVER_LIMIT { OpenError::TooBig } else { OpenError::Failed(rivet_i18n::t!("error-unpack", error = e.to_string())) }
            })?;
            let made = if made.is_dir() { made } else { dir.clone() };
            let mut pages = Vec::new();
            walk(&made, &made, &mut pages);
            pages.sort_by(|a, b| natural_cmp(a, b));
            let sizes = pages
                .iter()
                .map(|p| {
                    let mut head = Vec::new();
                    let _ = File::open(made.join(p)).and_then(|f| f.take(256 * 1024).read_to_end(&mut head));
                    dimensions(&head).unwrap_or([0.0, 0.0])
                })
                .collect();
            Comic { source: Source::Folder(dir, made), pages, sizes, decoded: VecDeque::new() }
        }
    };
    if comic.pages.is_empty() {
        return Err(OpenError::Failed(rivet_i18n::t!("error-no-pictures").into()));
    }
    // A page whose size couldn't be read takes the size of the first one that could.
    let known = comic.sizes.iter().copied().find(|s| s[0] > 0.0).unwrap_or([1000.0, 1500.0]);
    for s in comic.sizes.iter_mut().filter(|s| s[0] <= 0.0) {
        *s = known;
    }
    Ok(comic)
}

/// A comic zip's first page. Only that page is read; rar and 7z comics would have to be taken
/// apart whole, so they have no cover.
pub(crate) fn cover(path: &Path, px: u32) -> Result<Cover, CoverError> {
    let mut zip = File::open(path).ok().and_then(|f| zip::ZipArchive::new(f).ok()).ok_or(CoverError::Failed)?;
    let pages: Vec<String> = zip.file_names().filter_map(|n| n.ok().map(|n| n.into_owned())).filter(|n| is_picture(n)).collect();
    let first = pages.iter().min_by(|a, b| natural_cmp(a, b)).ok_or(CoverError::Failed)?;
    let mut bytes = Vec::new();
    let entry = zip.by_name(first).map_err(|_| CoverError::Failed)?;
    entry.take(MAX_PAGE + 1).read_to_end(&mut bytes).map_err(|_| CoverError::Failed)?;
    if bytes.len() as u64 > MAX_PAGE {
        return Err(CoverError::Failed);
    }
    let img = decode(&bytes).map_err(|_| CoverError::Failed)?;
    let (width, height) = crate::cover::fit(img.width() as f32, img.height() as f32, px);
    let small = image::imageops::thumbnail(&img, width, height);
    Ok(Cover { bitmap: Bitmap { width, height, rgba: small.into_raw() }, pages: pages.len(), title: None, author: None })
}

/// The biggest page read, unpacked: a few bytes in a zip can say they are any size.
const MAX_PAGE: u64 = 64 << 20;

/// A page's bytes, or an error for one over `most`, read no further than that.
fn page_bytes(page: impl Read, most: u64) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    page.take(most + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > most {
        return Err(rivet_i18n::t!("error-picture", error = format!("over {} MB", most >> 20)));
    }
    Ok(bytes)
}

/// The pictures under a folder, as paths relative to `top`.
fn walk(top: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        // What the entry is itself: a link is not followed (it can point at any folder on the
        // computer), and a pipe would never finish being read.
        let Ok(kind) = e.file_type() else { continue };
        if kind.is_dir() {
            walk(top, &p, out);
        } else if !kind.is_file() {
            continue;
        } else if let Ok(rel) = p.strip_prefix(top) {
            let rel = rel.to_string_lossy().into_owned();
            if is_picture(&rel) {
                out.push(rel);
            }
        }
    }
}

impl Comic {
    fn page(&mut self, i: usize) -> Result<&RgbaImage, String> {
        if let Some(at) = self.decoded.iter().position(|(p, _)| *p == i) {
            let hit = self.decoded.remove(at).expect("present");
            self.decoded.push_front(hit);
            return Ok(&self.decoded[0].1);
        }
        let name = self.pages.get(i).ok_or(rivet_i18n::t!("error-no-page"))?;
        let bytes = match &mut self.source {
            Source::Zip(z) => page_bytes(z.by_name(name).map_err(|e| e.to_string())?, MAX_PAGE)?,
            Source::Folder(_, root) => page_bytes(File::open(root.join(name)).map_err(|e| e.to_string())?, MAX_PAGE)?,
        };
        let img = decode(&bytes)?;
        self.decoded.push_front((i, img));
        self.decoded.truncate(3);
        Ok(&self.decoded[0].1)
    }
}

impl Drop for Comic {
    fn drop(&mut self) {
        if let Source::Folder(scratch, _) = &self.source {
            let _ = std::fs::remove_dir_all(scratch);
        }
    }
}

impl Document for Comic {
    fn kind(&self) -> Kind {
        Kind::Comic
    }

    fn page_count(&self) -> usize {
        self.pages.len()
    }

    fn page_sizes(&mut self) -> Vec<[f32; 2]> {
        self.sizes.clone()
    }

    fn render(&mut self, page: usize, width: u32, height: u32, clip: Option<[u32; 4]>) -> Result<Bitmap, String> {
        let img = self.page(page)?;
        Ok(draw(img, width, height, clip))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page that unpacks to more than the most a page may be is refused, not read whole.
    #[test]
    fn a_page_too_big_is_refused() {
        let base = std::env::temp_dir().join(format!("rivet-doc-bomb-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let path = base.join("Story.cbz");
        let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
        zip.start_file("page 1.png", zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut zip, &vec![0u8; 3 << 20]).unwrap();
        zip.finish().unwrap();
        assert!(std::fs::metadata(&path).unwrap().len() < 64 * 1024, "a few bytes in the zip");
        let mut z = zip::ZipArchive::new(File::open(&path).unwrap()).unwrap();
        assert!(page_bytes(z.by_name("page 1.png").unwrap(), 1 << 20).is_err());
        assert_eq!(page_bytes(z.by_name("page 1.png").unwrap(), 3 << 20).unwrap().len(), 3 << 20);
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A comic book that unpacks to more than its limit says so, for the person to be asked;
    /// one being unpacked stops when told to. Neither leaves its pages in the cache.
    #[test]
    fn a_comic_over_its_limit_asks_and_stopping_ends_it() {
        if !rivet_archive::has("tar") {
            return;
        }
        let base = std::env::temp_dir().join(format!("rivet-doc-big-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("pages")).unwrap();
        RgbaImage::new(20, 40).save(base.join("pages/page 1.png")).unwrap();
        std::fs::write(base.join("pages/page 2.png"), vec![0u8; 3 << 20]).unwrap();
        let comic = base.join("Story.cbt");
        assert!(std::process::Command::new("tar").arg("-czf").arg(&comic).args(["page 1.png", "page 2.png"]).current_dir(base.join("pages")).output().unwrap().status.success());
        let small = rivet_archive::Limit { bytes: 1 << 20, files: 100 };
        assert!(matches!(open(&comic, small, &AtomicBool::new(false)), Err(OpenError::TooBig)));
        assert!(matches!(open(&comic, rivet_archive::Limit::NONE, &AtomicBool::new(true)), Err(OpenError::Failed(_))));
        let c = open(&comic, rivet_archive::Limit::USUAL, &AtomicBool::new(false)).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(c.pages.len(), 2);
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A comic that is a tar holding a link to a folder elsewhere and a pipe named like a
    /// page: neither is a page, and opening it ends.
    #[test]
    fn links_and_pipes_are_not_pages() {
        if !rivet_archive::has("tar") {
            return;
        }
        let base = std::env::temp_dir().join(format!("rivet-doc-cbt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("elsewhere")).unwrap();
        std::fs::create_dir_all(base.join("pages")).unwrap();
        RgbaImage::new(20, 40).save(base.join("elsewhere/secret.png")).unwrap();
        RgbaImage::new(20, 40).save(base.join("pages/page 1.png")).unwrap();
        std::os::unix::fs::symlink(base.join("elsewhere"), base.join("pages/more")).unwrap();
        std::os::unix::fs::symlink(base.join("elsewhere/secret.png"), base.join("pages/page 2.png")).unwrap();
        let pipe = std::ffi::CString::new(base.join("pages/page 3.png").to_string_lossy().as_bytes()).unwrap();
        // SAFETY: mkfifo(3) with a path that ends in a zero byte.
        assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0);
        let comic = base.join("Story.cbt");
        let packed = std::process::Command::new("tar").arg("-cf").arg(&comic).args(["page 1.png", "page 2.png", "page 3.png", "more"]).current_dir(base.join("pages")).output().unwrap();
        assert!(packed.status.success());
        let c = open(&comic, rivet_archive::Limit::USUAL, &AtomicBool::new(false)).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(c.pages, ["page 1.png"]);
        drop(c);
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A .cb7 made here with the system's tools opens as pages, in order, at their sizes.
    #[test]
    fn opens_a_cb7() {
        let base = std::env::temp_dir().join(format!("rivet-doc-cb7-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("pages")).unwrap();
        for (name, w) in [("page 10.png", 30), ("page 2.png", 20)] {
            RgbaImage::new(w, 40).save(base.join("pages").join(name)).unwrap();
        }
        let comic = base.join("Story.cb7");
        let made = ["7z", "7zz", "7za"].into_iter().chain(["bsdtar"]).find_map(|tool| {
            let mut cmd = std::process::Command::new(tool);
            if tool == "bsdtar" {
                cmd.args(["--format", "7zip", "-cf"]);
            } else {
                cmd.args(["a", "-bd", "-y"]);
            }
            cmd.arg(&comic).args(["page 10.png", "page 2.png"]).current_dir(base.join("pages"));
            cmd.output().ok().filter(|o| o.status.success())
        });
        if made.is_none() {
            eprintln!("no 7-Zip or bsdtar to make a .cb7 with");
            return;
        }
        let mut doc = open(&comic, rivet_archive::Limit::USUAL, &AtomicBool::new(false)).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(doc.page_count(), 2);
        assert_eq!(doc.page_sizes(), [[20.0, 40.0], [30.0, 40.0]]);
        drop(doc);
        let _ = std::fs::remove_dir_all(&base);
    }
}
