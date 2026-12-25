//! The introduction: five short steps, with Rivet the mascot, shown the first time the window
//! opens and again from Settings. Its words are messages named in STEPS; each step's drawing is one of the
//! mascot's poses from docs/mascot/scenes-retro/bare, the set the website and Riveting use.

use eframe::egui::{self, Align, Key, Layout, RichText, Vec2};
use rivet_i18n::t;
use rivet_look::{fonts, icons, palette};

/// A step: the pose, and the messages of its heading and of what it says.
pub struct Step {
    pub pose: &'static str,
    svg: &'static str,
    pub heading: &'static str,
    pub body: &'static str,
}

impl Step {
    pub fn heading(&self) -> &'static str {
        crate::I18N.text(self.heading)
    }

    pub fn body(&self) -> &'static str {
        crate::I18N.text(self.body)
    }
}

pub const STEPS: [Step; 5] = [
    Step { pose: "welcome", svg: include_str!("../../../../docs/mascot/scenes-retro/bare/welcome.svg"), heading: "intro-welcome-heading", body: "intro-welcome-body" },
    Step { pose: "files", svg: include_str!("../../../../docs/mascot/scenes-retro/bare/files.svg"), heading: "intro-files-heading", body: "intro-files-body" },
    Step { pose: "docs", svg: include_str!("../../../../docs/mascot/scenes-retro/bare/docs.svg"), heading: "intro-docs-heading", body: "intro-docs-body" },
    Step { pose: "island", svg: include_str!("../../../../docs/mascot/scenes-retro/bare/island.svg"), heading: "intro-island-heading", body: "intro-island-body" },
    Step { pose: "hello", svg: include_str!("../../../../docs/mascot/scenes-retro/bare/hello.svg"), heading: "intro-hello-heading", body: "intro-hello-body" },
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
    let focused = ui.ctx().memory(|m| m.focused().is_some());
    let (next, back, skip) = ui.ctx().input_mut(|i| ((!focused && i.consume_key(egui::Modifiers::NONE, Key::Enter)) || i.consume_key(egui::Modifiers::NONE, Key::ArrowRight), i.consume_key(egui::Modifiers::NONE, Key::ArrowLeft), i.consume_key(egui::Modifiers::NONE, Key::Escape)));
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
                    ui.label(RichText::new(step.heading()).font(fonts::ui_font(21.0)).strong().color(v.strong_text_color()));
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(RichText::new(step.body()).font(fonts::ui_font(14.0))).wrap());
                    ui.add_space(14.0);
                    dots(ui, *at);
                    ui.add_space(14.0);
                });
                ui.horizontal(|ui| {
                    if !last && ui.button(t!("intro-skip")).clicked() {
                        done = Some(Done::Close);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if super::primary(ui, if last { t!("intro-get-started") } else { t!("intro-next") }) {
                            forward = true;
                        }
                        if *at > 0 && ui.button(t!("intro-back")).clicked() {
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

    /// A message's English words, from the source file.
    fn english(id: &str) -> String {
        let src = include_str!("../../locales/en/rivet-manager.ftl");
        let line = src.lines().find_map(|l| l.strip_prefix(id).and_then(|r| r.strip_prefix(" = ")));
        line.unwrap_or_else(|| panic!("{id} isn't in English")).to_string()
    }

    #[test]
    fn each_step_is_short() {
        for s in &STEPS {
            let (heading, body) = (english(s.heading), english(s.body));
            assert!(heading.len() <= 32, "{heading}");
            assert!(body.len() <= 160, "{body}");
            assert!(!body.contains('!') && !body.contains(" just ") && !body.contains("simply"), "{body}");
        }
    }
}
