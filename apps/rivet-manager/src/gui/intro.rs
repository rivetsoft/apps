//! The introduction: five short steps, with Rivet the mascot, shown the first time the window
//! opens and again from Settings. Its words are in STEPS; each step's drawing is one of the
//! mascot's poses from docs/mascot/scenes-retro/bare, the set the website and Riveting use.

use eframe::egui::{self, Align, Key, Layout, RichText, Vec2};
use rivet_look::{fonts, icons, palette};

/// A step: the pose, its heading and what it says.
pub struct Step {
    pub pose: &'static str,
    svg: &'static str,
    pub heading: &'static str,
    pub body: &'static str,
}

pub const STEPS: [Step; 5] = [
    Step { pose: "welcome", svg: include_str!("../../../../docs/mascot/scenes-retro/bare/welcome.svg"), heading: "Hello, I'm Rivet", body: "Rivet Manager installs the Rivet apps and keeps them up to date. Here's the short tour." },
    Step { pose: "files", svg: include_str!("../../../../docs/mascot/scenes-retro/bare/files.svg"), heading: "Install and update", body: "Pick an app on the Apps page and choose Install. When a new version is out, Update shows on its card, and the tray icon lets you know." },
    Step { pose: "docs", svg: include_str!("../../../../docs/mascot/scenes-retro/bare/docs.svg"), heading: "Ask the Doctor", body: "Some apps do more with a program or two from your system. The Doctor page lists what's missing and the command that adds it." },
    Step { pose: "island", svg: include_str!("../../../../docs/mascot/scenes-retro/bare/island.svg"), heading: "Burrow Bubble, if you want it", body: "Burrow Bubble is a server you host yourself, so your apps stay the same on every computer. Every app works without it." },
    Step { pose: "hello", svg: include_str!("../../../../docs/mascot/scenes-retro/bare/hello.svg"), heading: "Find it all later", body: "Settings has the tray, updates and the look. This tour waits there too, under Show the Introduction." },
];

/// What the person chose.
pub enum Done {
    /// Skip, or Get Started on the last step.
    Close,
}

/// Draws a step in the whole window, and moves on to another on Back and Next.
pub fn show(ui: &mut egui::Ui, at: &mut usize, textures: &mut std::collections::HashMap<String, egui::TextureHandle>) -> Option<Done> {
    let v = ui.visuals().clone();
    let retro = rivet_look::style::retro(ui.ctx());
    *at = (*at).min(STEPS.len() - 1);
    let step = &STEPS[*at];
    let last = *at + 1 == STEPS.len();
    let (next, back, skip) = ui.ctx().input_mut(|i| (i.consume_key(egui::Modifiers::NONE, Key::Enter) || i.consume_key(egui::Modifiers::NONE, Key::ArrowRight), i.consume_key(egui::Modifiers::NONE, Key::ArrowLeft), i.consume_key(egui::Modifiers::NONE, Key::Escape)));
    let mut done = None;
    let mut forward = false;
    let w = ui.available_width().min(620.0);
    let card_h = 420.0;
    let top = ((ui.available_height() - card_h) / 2.0).max(8.0);
    ui.add_space(top);
    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
        let fill = palette::mix(v.panel_fill, v.text_color(), if v.dark_mode { 0.05 } else { 0.035 });
        super::card_frame(&v, fill, retro).inner_margin(egui::Margin::same(24)).show(ui, |ui| {
            ui.set_width(w - 48.0 - if retro { 5.0 } else { 0.0 });
            ui.vertical(|ui| {
                ui.vertical_centered(|ui| {
                    let px = 190.0;
                    let key = format!("intro-{}", step.pose);
                    let tex = textures.get(&key).cloned().or_else(|| {
                        let img = icons::render_svg(step.svg.as_bytes(), (px * ui.ctx().pixels_per_point()) as u32)?;
                        let t = ui.ctx().load_texture(&key, img, egui::TextureOptions::LINEAR);
                        textures.insert(key.clone(), t.clone());
                        Some(t)
                    });
                    if let Some(t) = tex {
                        let size = t.size_vec2();
                        let scale = px / size.x.max(size.y);
                        ui.add(egui::Image::new(&t).fit_to_exact_size(size * scale));
                    }
                    ui.add_space(14.0);
                    ui.label(RichText::new(step.heading).font(fonts::ui_font(21.0)).strong().color(v.strong_text_color()));
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(RichText::new(step.body).font(fonts::ui_font(14.0))).wrap());
                    ui.add_space(14.0);
                    dots(ui, *at);
                    ui.add_space(14.0);
                });
                ui.horizontal(|ui| {
                    if !last && ui.button("Skip").clicked() {
                        done = Some(Done::Close);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if super::primary(ui, if last { "Get Started" } else { "Next" }) {
                            forward = true;
                        }
                        if *at > 0 && ui.button("Back").clicked() {
                            *at -= 1;
                        }
                    });
                });
            });
        });
    });
    if skip {
        done = Some(Done::Close);
    } else if next || forward {
        if last {
            done = Some(Done::Close);
        } else {
            *at += 1;
        }
    } else if back && *at > 0 {
        *at -= 1;
    }
    done
}

/// Where the step is in the tour.
fn dots(ui: &mut egui::Ui, at: usize) {
    let v = ui.visuals().clone();
    let (gap, r) = (14.0, 3.5);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(gap * STEPS.len() as f32, 10.0), egui::Sense::hover());
    for i in 0..STEPS.len() {
        let c = rect.left_center() + Vec2::new(gap * (i as f32 + 0.5), 0.0);
        let color = if i == at { v.selection.bg_fill } else { palette::mix(v.panel_fill, v.text_color(), 0.25) };
        ui.painter().circle_filled(c, r, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_step_is_short() {
        for s in &STEPS {
            assert!(s.heading.len() <= 32, "{}", s.heading);
            assert!(s.body.len() <= 160, "{}", s.body);
            assert!(!s.body.contains('!') && !s.body.contains(" just ") && !s.body.contains("simply"), "{}", s.body);
        }
    }
}
