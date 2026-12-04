//! Faces: Rivet the mascot, from the set in `docs/mascot`, with a palette shift per Rivet.
//! No new character and no generated faces. The sidebar and the room show the pixel snap
//! (`docs/mascot/pixel/rivet-pixel.svg`, written by `pixel.py` from the solo pose); the
//! Rivet's own card shows the Rivet's pose from `docs/mascot/scenes-retro/bare/` (written by
//! `retro.py`), drawn without the scene behind it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, Rect, TextureHandle, TextureOptions, Vec2};
use rivet_look::{ink, palette::mix, theme};
use rivet_team::desk::{Desk, Face};

/// How wide a picture face is kept, in pixels: sharp on the 96-point card at 2x, small to sync.
const PICTURE_SIDE: usize = 256;

/// A picture made into a face: the middle square of it, scaled down to [PICTURE_SIDE], as a
/// PNG. Slow on a big picture, so it runs on a thread.
pub fn picture_face(path: &Path) -> Result<Vec<u8>, String> {
    let pic = rivet_media::picture::decode(path, 1024)?;
    let img = &pic.frames.first().ok_or("This picture has nothing in it.")?.image;
    let [w, h] = img.size;
    let side = w.min(h);
    if side == 0 {
        return Err("This picture has nothing in it.".into());
    }
    let (x0, y0) = ((w - side) / 2, (h - side) / 2);
    let out = PICTURE_SIDE.min(side);
    // Each pixel is the average of the block of the picture it covers.
    let mut pixels = Vec::with_capacity(out * out);
    for y in 0..out {
        let (ya, yb) = (y * side / out, ((y + 1) * side / out).max(y * side / out + 1));
        for x in 0..out {
            let (xa, xb) = (x * side / out, ((x + 1) * side / out).max(x * side / out + 1));
            let mut sum = [0u32; 4];
            for sy in ya..yb {
                for sx in xa..xb {
                    let c = img.pixels[(y0 + sy) * w + x0 + sx];
                    for (s, v) in sum.iter_mut().zip([c.r(), c.g(), c.b(), c.a()]) {
                        *s += v as u32;
                    }
                }
            }
            let n = ((yb - ya) * (xb - xa)) as u32;
            pixels.push(Color32::from_rgba_premultiplied((sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, (sum[3] / n) as u8));
        }
    }
    rivet_kit::png_bytes(&egui::ColorImage::new([out, out], pixels))
}

/// The pixel snap of the solo pose: 34 by 39 pixels on the site palette.
const PIXEL: &str = include_str!("../../../docs/mascot/pixel/rivet-pixel.svg");

/// The poses a Rivet can wear, by name, each from `docs/mascot/scenes-retro/bare/`.
pub const POSES: [(&str, &str); 8] = [
    // Leaning on Rivet's folder (the home page).
    ("hello", include_str!("../../../docs/mascot/scenes-retro/bare/hello.svg")),
    // Leaning on a page of notes, pencil at the ready (Rivet Notes).
    ("notes", include_str!("../../../docs/mascot/scenes-retro/bare/notes.svg")),
    // Reading up, glasses on (the docs).
    ("docs", include_str!("../../../docs/mascot/scenes-retro/bare/docs.svg")),
    // Popping up out of an open folder (Rivet Files).
    ("files", include_str!("../../../docs/mascot/scenes-retro/bare/files.svg")),
    // With something to tell (the blog).
    ("blog", include_str!("../../../docs/mascot/scenes-retro/bare/blog.svg")),
    // At the prompt (Rivet Terminal).
    ("terminal", include_str!("../../../docs/mascot/scenes-retro/bare/terminal.svg")),
    // Popping out of a parcel (Rivet Welcome).
    ("welcome", include_str!("../../../docs/mascot/scenes-retro/bare/welcome.svg")),
    // Alone, startled: the drawing the pixel snap comes from.
    ("solo", include_str!("../../../docs/mascot/scenes-retro/bare/solo.svg")),
];

/// The drawing's paper and its shade, the two colors a shift replaces. Ink, white and pink
/// stay, so every Rivet is still the mascot.
const PAPER: &str = "#e9dee5";
const SHADE: &str = "#b09aa2";

fn hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

/// A drawing from the set with its paper shifted to `color`.
pub fn tinted(svg: &str, color: [u8; 3]) -> String {
    let paper = Color32::from_rgb(color[0], color[1], color[2]);
    if hex(paper) == PAPER {
        return svg.to_string();
    }
    let shade = mix(paper, ink::INK, 0.3);
    svg.replace(PAPER, &hex(paper)).replace(SHADE, &hex(shade))
}

/// Faces drawn so far, by drawing, color and size.
#[derive(Default)]
pub struct Faces {
    made: HashMap<(String, [u8; 3], u32), Option<TextureHandle>>,
    /// Picture faces drawn so far, round, by stamp.
    pictures: HashMap<String, Option<TextureHandle>>,
    /// Where each picture face is, by stamp (see [Faces::know]).
    files: HashMap<String, PathBuf>,
}

impl Faces {
    /// Learns where the Rivets' picture faces are, so a face can be drawn from its stamp alone.
    pub fn know(&mut self, desk: &Desk) {
        for r in desk.rivets.iter().filter(|r| !r.face.picture.is_empty()) {
            if !self.files.contains_key(&r.face.picture)
                && let Some(f) = desk.picture_file(&r.id)
            {
                self.files.insert(r.face.picture.clone(), f);
            }
        }
        // A change card shows the picture it would make the face, kept with the card.
        for c in desk.changes.iter().filter(|c| c.state == rivet_team::changes::State::Waiting && !c.after.face.picture.is_empty()) {
            if !self.files.contains_key(&c.after.face.picture)
                && let Some(f) = desk.change_picture(&c.id, false)
            {
                self.files.insert(c.after.face.picture.clone(), f);
            }
        }
    }

    /// A picture face, cut round with a soft edge. None until [Faces::know] has its file, or
    /// when the file can't be read; the drawing shows instead.
    fn picture(&mut self, ctx: &egui::Context, stamp: &str) -> Option<TextureHandle> {
        if let Some(t) = self.pictures.get(stamp) {
            return t.clone();
        }
        // A picture still on its way from Rivet Cloud is tried again next frame.
        let file = self.files.get(stamp).filter(|f| f.exists())?;
        let made = rivet_media::picture::decode(file, PICTURE_SIDE as u32).ok().and_then(|p| p.frames.into_iter().next()).map(|f| {
            let mut img = f.image;
            let [w, h] = img.size;
            let (cx, cy, rad) = (w as f32 / 2.0, h as f32 / 2.0, w.min(h) as f32 / 2.0);
            for (i, c) in img.pixels.iter_mut().enumerate() {
                let (x, y) = ((i % w) as f32 + 0.5 - cx, (i / w) as f32 + 0.5 - cy);
                let keep = (rad - (x * x + y * y).sqrt()).clamp(0.0, 1.0);
                if keep < 1.0 {
                    *c = c.gamma_multiply(keep);
                }
            }
            ctx.load_texture(format!("riveting-face-picture-{stamp}"), img, TextureOptions::LINEAR)
        });
        self.pictures.insert(stamp.to_string(), made.clone());
        made
    }

    /// Draws a picture face round in `r`, with a ring that reads on light and dark (ink in
    /// Retro). False when there's no picture to draw.
    fn round(&mut self, ui: &egui::Ui, r: Rect, face: &Face, line: f32) -> bool {
        if face.picture.is_empty() {
            return false;
        }
        let Some(t) = self.picture(ui.ctx(), &face.picture) else { return false };
        let v = ui.visuals();
        let p = ui.painter();
        let c = Rect::from_center_size(r.center(), Vec2::splat(r.width().min(r.height())));
        if theme::retro() {
            p.circle_filled(c.center() + Vec2::splat(line + 0.5), c.width() / 2.0, theme::retro_ink(v));
        }
        p.image(t.id(), c, Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)), Color32::WHITE);
        let ring = if theme::retro() { theme::retro_frame(v) } else { v.widgets.noninteractive.bg_stroke.color };
        p.circle_stroke(c.center(), c.width() / 2.0 - line / 2.0, egui::Stroke::new(line, ring));
        true
    }

    /// A Rivet's small face: its picture, round, or its drawing as [Faces::small] draws it.
    pub fn small_face(&mut self, ui: &egui::Ui, r: Rect, face: &Face) {
        if !self.round(ui, r, face, 1.0) {
            self.small(ui, r, face.color);
        }
    }

    /// A Rivet's large face: its picture, round, or its pose as [Faces::card] draws it.
    pub fn card_face(&mut self, ui: &egui::Ui, r: Rect, face: &Face) {
        if !self.round(ui, r, face, 1.5) {
            self.card(ui, r, &face.pose, face.color);
        }
    }

    fn get(&mut self, ctx: &egui::Context, which: &str, color: [u8; 3], px: u32) -> Option<TextureHandle> {
        self.made
            .entry((which.to_string(), color, px))
            .or_insert_with(|| {
                let (svg, filter) = match which {
                    "pixel" => (PIXEL, TextureOptions::NEAREST),
                    pose => (POSES.iter().find(|p| p.0 == pose).unwrap_or(&POSES[0]).1, TextureOptions::LINEAR),
                };
                let img = rivet_look::icons::render_svg(tinted(svg, color).as_bytes(), px)?;
                Some(ctx.load_texture(format!("riveting-face-{which}-{color:?}-{px}"), img, filter))
            })
            .clone()
    }

    /// The small face, for the sidebar and the room: the pixel snap on a tile. In Retro the
    /// tile is a sticker with an ink outline and a hard shadow.
    pub fn small(&mut self, ui: &egui::Ui, r: Rect, color: [u8; 3]) {
        let v = ui.visuals();
        let p = ui.painter();
        let tile = mix(v.extreme_bg_color, v.panel_fill, 0.5);
        if theme::retro() {
            ink::sticker(p, r, &ink::Sticker { fill: tile, ink: theme::retro_frame(v), shadow: theme::retro_ink(v), radius: theme::r_button() as f32, tilt: 0.0, lift: 2.0, line: 1.5 });
        } else {
            p.rect_filled(r, theme::r_sm(), tile);
        }
        // The snap is 34 by 39: drawn at a whole multiple, so its pixels stay square.
        let px = (78.0 * ui.ctx().pixels_per_point()).round() as u32;
        if let Some(t) = self.get(ui.ctx(), "pixel", color, px) {
            theme::paint_tex(p, &t, Rect::from_center_size(r.center(), Vec2::splat(r.height() - 4.0)), Color32::WHITE);
        }
    }

    /// The large face, for the Rivet's card in Preferences: the Rivet's pose on its own card,
    /// so the ink outline reads on light and dark.
    pub fn card(&mut self, ui: &egui::Ui, r: Rect, pose: &str, color: [u8; 3]) {
        let v = ui.visuals();
        let p = ui.painter();
        let fill = Color32::from_rgb(0xf7, 0xf2, 0xf4);
        if theme::retro() {
            ink::sticker(p, r, &ink::Sticker { fill, ink: ink::INK, shadow: theme::retro_ink(v), radius: theme::r_button() as f32, tilt: 0.0, lift: 3.0, line: 1.5 });
        } else {
            p.rect_filled(r, theme::r_md(), fill);
        }
        let px = (r.width().max(r.height()) * ui.ctx().pixels_per_point()).round() as u32;
        if let Some(t) = self.get(ui.ctx(), pose, color, px) {
            theme::paint_tex(p, &t, Rect::from_center_size(r.center(), Vec2::splat(r.width().max(r.height()) - 8.0)), Color32::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shift_changes_the_paper_and_keeps_the_ink() {
        let pink = tinted(PIXEL, [0xe0, 0x7a, 0xab]);
        assert!(!pink.contains(PAPER));
        assert!(pink.contains("#24121b"));
        assert_eq!(tinted(PIXEL, [0xe9, 0xde, 0xe5]), PIXEL, "paper is the drawing as it is");
    }

    #[test]
    fn every_pose_is_from_the_set_and_draws() {
        for (name, svg) in POSES {
            assert!(svg.contains("Rivet the mascot"), "{name}");
            assert!(svg.contains(PAPER), "{name} has paper to shift");
            assert!(rivet_look::icons::render_svg(svg.as_bytes(), 32).is_some(), "{name}");
        }
        assert!(rivet_look::icons::render_svg(PIXEL.as_bytes(), 34).is_some());
    }
}
