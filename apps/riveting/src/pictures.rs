//! Pictures attached to a message, shown in place under it at the size Burrow Bubble's web app
//! shows them. Each is decoded on a thread, at the size it's drawn, when it first comes on
//! screen. The textures are kept under a size in bytes, and one let go of is decoded again the
//! next time it's on screen.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, SystemTime};

use eframe::egui::{self, Vec2};
use rivet_kit::mem::ByteCache;

/// The most room a picture takes under a message, in points: the web app's.
pub(crate) const MAX: Vec2 = Vec2::new(260.0, 220.0);
/// The room held for a picture until its size is known.
const WAITING: Vec2 = Vec2::new(260.0, 146.0);
/// Memory the pictures shown may take: about 50 at twice the screen's scale.
const BUDGET: usize = 48 << 20;

/// How a picture under a message stands.
pub(crate) enum Shown {
    /// Not decoded yet, or let go of: the room to hold for it.
    Waiting(Vec2),
    /// Decoded: its texture and the room it takes.
    Ready(egui::TextureHandle, Vec2),
    /// It can't be decoded, so it shows as a file chip.
    Chip,
}

/// A picture's own size in pixels for the file as it was at this modified time, or None when it
/// couldn't be decoded.
struct Known {
    mtime: Option<SystemTime>,
    size: Option<[u32; 2]>,
}

type Job = (PathBuf, Option<SystemTime>, u32);
type Decoded = (PathBuf, Option<SystemTime>, Option<(egui::ColorImage, [u32; 2])>);

pub(crate) struct Pictures {
    tx: Sender<Job>,
    rx: Receiver<Decoded>,
    pending: HashSet<PathBuf>,
    /// Kept after a texture is let go of, so the picture's room stays the same while it's
    /// decoded again and a picture that can't be decoded isn't tried every frame.
    known: HashMap<PathBuf, Known>,
    textures: ByteCache<PathBuf, egui::TextureHandle>,
}

/// The room a picture of this size takes: its own size as points, made smaller to fit [MAX],
/// never larger.
pub(crate) fn fit(size: [u32; 2]) -> Vec2 {
    let (w, h) = (size[0].max(1) as f32, size[1].max(1) as f32);
    let scale = (MAX.x / w).min(MAX.y / h).min(1.0);
    Vec2::new((w * scale).round().max(1.0), (h * scale).round().max(1.0))
}

/// The first frame of the picture in a file, no larger than px on its longest side, with the
/// picture's own size.
fn decode(path: &Path, px: u32) -> Option<(egui::ColorImage, [u32; 2])> {
    let picture = rivet_media::picture::decode(path, px).ok()?;
    let size = [picture.width, picture.height];
    let frame = picture.frames.into_iter().next()?;
    (size[0] > 0 && size[1] > 0 && frame.image.size[0] > 0 && frame.image.size[1] > 0).then_some((frame.image, size))
}

impl Pictures {
    pub(crate) fn new(ctx: egui::Context) -> Pictures {
        let (tx, jobs) = channel::<Job>();
        let (done, rx) = channel::<Decoded>();
        std::thread::spawn(move || {
            while let Ok((path, mtime, px)) = jobs.recv() {
                let made = decode(&path, px);
                if done.send((path, mtime, made)).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        Pictures { tx, rx, pending: HashSet::new(), known: HashMap::new(), textures: ByteCache::new(BUDGET) }
    }

    /// How the picture in this file stands, for the file as it was last modified at mtime.
    pub(crate) fn get(&mut self, path: &Path, mtime: Option<SystemTime>) -> Shown {
        match self.known.get(path).filter(|k| k.mtime == mtime) {
            None => Shown::Waiting(WAITING),
            Some(Known { size: None, .. }) => Shown::Chip,
            Some(Known { size: Some(size), .. }) => {
                let room = fit(*size);
                match self.textures.get(&path.to_path_buf()) {
                    Some(t) => Shown::Ready(t.clone(), room),
                    None => Shown::Waiting(room),
                }
            }
        }
    }

    /// Asks for a picture that is waiting and on screen to be decoded, once, for showing at
    /// this many pixels to a point.
    pub(crate) fn want(&mut self, path: &Path, mtime: Option<SystemTime>, pixels_per_point: f32) {
        if self.pending.insert(path.to_path_buf()) {
            let px = (MAX.x.max(MAX.y) * pixels_per_point).ceil() as u32;
            let _ = self.tx.send((path.to_path_buf(), mtime, px));
        }
    }

    /// Takes in the pictures decoded since the last frame.
    pub(crate) fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(decoded) = self.rx.try_recv() {
            self.take(ctx, decoded);
        }
    }

    /// Waits for the pictures asked for, 10 seconds at most. For screenshot runs, which draw a
    /// fixed number of frames; a window never waits.
    pub(crate) fn settle(&mut self, ctx: &egui::Context) {
        while !self.pending.is_empty() {
            let Ok(decoded) = self.rx.recv_timeout(Duration::from_secs(10)) else { break };
            self.take(ctx, decoded);
        }
    }

    fn take(&mut self, ctx: &egui::Context, (path, mtime, made): Decoded) {
        self.pending.remove(&path);
        self.textures.remove(&path);
        let size = made.map(|(image, size)| {
            let bytes = image.pixels.len() * 4;
            let texture = ctx.load_texture(format!("attached:{}", path.display()), image, egui::TextureOptions::LINEAR);
            self.textures.insert(path.clone(), texture, bytes);
            size
        });
        self.known.insert(path, Known { mtime, size });
    }

    /// Memory the pictures held take now.
    #[cfg(test)]
    pub(crate) fn bytes(&self) -> usize {
        self.textures.bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_fits_the_room_without_growing() {
        assert_eq!(fit([1280, 800]), Vec2::new(260.0, 163.0), "a wide picture is as wide as the room");
        assert_eq!(fit([800, 1600]), Vec2::new(110.0, 220.0), "a tall one is as tall");
        assert_eq!(fit([120, 80]), Vec2::new(120.0, 80.0), "a small one keeps its size");
        assert_eq!(fit([0, 0]), Vec2::new(1.0, 1.0));
        assert_eq!(fit([4000, 2]), Vec2::new(260.0, 1.0));
    }

    fn png(dir: &Path, name: &str, size: [usize; 2]) -> PathBuf {
        let path = dir.join(name);
        rivet_kit::save_png(&path, &egui::ColorImage::filled(size, egui::Color32::from_rgb(200, 60, 40))).unwrap();
        path
    }

    #[test]
    fn pictures_are_decoded_off_the_frame_and_kept_small() {
        let dir = std::env::temp_dir().join(format!("riveting-pictures-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let ctx = egui::Context::default();
        let mut pictures = Pictures::new(ctx.clone());

        let wide = png(&dir, "wide.png", [1300, 650]);
        assert!(matches!(pictures.get(&wide, None), Shown::Waiting(room) if room == WAITING), "nothing is decoded until it's asked for");
        assert_eq!(pictures.bytes(), 0);
        pictures.want(&wide, None, 2.0);
        pictures.want(&wide, None, 2.0);
        pictures.settle(&ctx);
        let Shown::Ready(texture, room) = pictures.get(&wide, None) else { panic!("the picture is ready once decoded") };
        assert_eq!(room, Vec2::new(260.0, 130.0));
        assert_eq!(texture.size(), [520, 260], "decoded at the size it's drawn, not the file's");
        assert_eq!(pictures.bytes(), 520 * 260 * 4);

        let broken = dir.join("broken.png");
        std::fs::write(&broken, b"not a picture").unwrap();
        pictures.want(&broken, None, 1.0);
        pictures.settle(&ctx);
        assert!(matches!(pictures.get(&broken, None), Shown::Chip), "a file that isn't a picture shows as a chip");
        assert_eq!(pictures.bytes(), 520 * 260 * 4);

        let later = Some(SystemTime::UNIX_EPOCH + Duration::from_secs(60));
        assert!(matches!(pictures.get(&broken, later), Shown::Waiting(_)), "a file that changed is tried again");

        pictures.textures.set_budget(1);
        let small = png(&dir, "small.png", [40, 30]);
        pictures.want(&small, None, 1.0);
        pictures.settle(&ctx);
        assert!(matches!(pictures.get(&small, None), Shown::Ready(_, room) if room == Vec2::new(40.0, 30.0)));
        assert!(matches!(pictures.get(&wide, None), Shown::Waiting(room) if room == Vec2::new(260.0, 130.0)), "one let go of keeps its room and waits to be asked for again");
        assert_eq!(pictures.bytes(), 40 * 30 * 4);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
