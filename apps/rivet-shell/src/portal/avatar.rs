//! The picture the Account portal hands an app when the person has none of their own: their
//! initials on the desktop's accent, as the lock screen shows them. xdg-desktop-portal passes a
//! sandboxed app only a picture that is a real file, so it is written out, to the cache.

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Vec2};
use rivet_kit::soft;
use std::path::{Path, PathBuf};

/// How big the picture is: square, this many pixels a side.
const SIDE: usize = 256;

/// Draw `name`'s initials as the picture, written to the cache. Drawn each time it's asked
/// for, so it follows a new accent or name.
pub fn stand_in(name: &str) -> Option<PathBuf> {
    let path = rivet_xdg::places::cache_home().join("rivet-shell/account-picture.png");
    match write(name, &path) {
        Ok(()) => Some(path),
        Err(e) => {
            eprintln!("rivet-shell: couldn't make the account picture: {e}");
            None
        }
    }
}

fn write(name: &str, path: &Path) -> Result<(), String> {
    let dir = path.parent().ok_or("no folder")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let part = dir.join("account-picture.part.png");
    rivet_kit::save_png(&part, &draw(name))?;
    std::fs::rename(&part, path).map_err(|e| e.to_string())
}

/// The initials, in the desktop's heavy face, on a disc of its accent.
fn draw(name: &str) -> egui::ColorImage {
    let s = crate::config::Settings::load();
    let ctx = egui::Context::default();
    let mut kit = crate::ui::Kit::new(false);
    let mut tex = soft::Textures::default();
    let side = SIDE as f32;
    let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::splat(side))), ..Default::default() };
    let mut delta = kit.dress(&ctx, &s, &raw);
    tex.update(&delta);
    delta.clear();
    let initials = rivet_look::widgets::initials(name);
    let mut out = ctx.run_ui(raw, |ui| {
        kit.begin(ui.ctx(), &s);
        let fill = kit.look.accent(&s.choice());
        let c = Pos2::new(side / 2.0, side / 2.0);
        ui.painter().circle_filled(c, side / 2.0, fill);
        ui.painter().text(c, Align2::CENTER_CENTER, &initials, rivet_look::ink::heavy(side * 0.4), rivet_look::theme::on(fill));
    });
    tex.update(&out.textures_delta);
    out.textures_delta.clear();
    let prims = ctx.tessellate(out.shapes, 1.0);
    let mut buf = vec![0u8; SIDE * SIDE * 4];
    soft::draw(&mut buf, SIDE, SIDE, soft::Order::Rgba, &prims, &tex, 1.0);
    egui::ColorImage::new([SIDE, SIDE], buf.as_chunks::<4>().0.iter().map(|&[r, g, b, a]| Color32::from_rgba_premultiplied(r, g, b, a)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_is_a_disc_of_the_accent_with_the_initials_on_it() {
        let img = draw("Sam Example");
        assert_eq!(img.size, [SIDE, SIDE]);
        let at = |x: usize, y: usize| img.pixels[y * SIDE + x];
        assert_eq!(at(2, 2).a(), 0, "the corners are clear");
        let edge = at(SIDE / 2, 6);
        assert_eq!(edge.a(), 255, "the disc is solid");
        assert!(img.pixels.iter().any(|p| p.a() == 255 && *p != edge), "the initials are drawn over the disc");
    }

    #[test]
    fn it_is_written_where_it_says() {
        let dir = std::env::temp_dir().join(format!("rivet-shell-account-picture-{}", std::process::id()));
        let path = dir.join("account-picture.png");
        write("Sam Example", &path).unwrap();
        let read = image::open(&path).unwrap();
        assert_eq!((read.width(), read.height()), (SIDE as u32, SIDE as u32));
        assert!(!dir.join("account-picture.part.png").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
