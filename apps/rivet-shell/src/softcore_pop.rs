//! The Softcore popover, opened from the panel's Softcore item: the layout of the workspace in
//! view, the title bars, the gaps between windows and the focused display. Read and changed
//! through softcore_live.rs, which says where each is kept.

use rivet_i18n::t;
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::theme::r_sm;

use crate::conn::{head, note, section, text_button};
use crate::glyph;
use crate::quick::tool_button;
use crate::softcore_live::{GAPS_MAX, Job, Layout, Now, Screen};
use crate::ui::{Act, Kit, Model, one_line, ui_font};

pub const WIDTH: f32 = 340.0;
const HEAD: f32 = 46.0;
const SECTION: f32 = 26.0;
const CHOICE: f32 = 36.0;
const SLIDER: f32 = 36.0;
const NAME: f32 = 40.0;
const STEP: f32 = 32.0;
const NOTE: f32 = 40.0;
const ERR: f32 = 40.0;
const FOOT: f32 = 34.0;
const GAP: f32 = 6.0;

/// The title bars' choices: the setting's words, and what each is called here.
fn title_bars() -> [(&'static str, &'static str); 3] {
    [("off", t!("softcore-pop-off")), ("floating", t!("softcore-pop-floating-windows")), ("on", t!("softcore-pop-all-windows"))]
}

/// Wider than usual when a row of choices needs it in the person's language.
pub fn width(ctx: &egui::Context) -> f32 {
    let row = |words: &[&str]| words.iter().map(|w| ctx.fonts_mut(|f| f.layout_no_wrap(w.to_string(), rivet_look::fonts::ui_font(13.0), egui::Color32::WHITE).size().x) + 24.0).sum::<f32>() + 4.0;
    let layouts: Vec<&str> = Layout::ALL.iter().map(|l| l.label()).collect();
    let bars: Vec<&str> = title_bars().iter().map(|(_, l)| *l).collect();
    WIDTH.max(row(&layouts).max(row(&bars)).ceil() + 32.0)
}

pub fn height(m: &Model) -> f32 {
    let n = &m.extra.softcore;
    let mut h = 28.0 + HEAD + 6.0;
    if !n.read {
        return h + NOTE;
    }
    if n.layout.is_some() {
        h += SECTION + CHOICE + GAP;
    }
    h += SECTION + CHOICE + GAP + SECTION + SLIDER + GAP;
    if let Some(s) = &n.screen {
        h += SECTION + NAME;
        h += if s.settable { STEP * if s.modes.is_empty() { 1.0 } else { 3.0 } } else { NOTE };
        if n.keep.is_some() {
            h += STEP + 4.0;
        }
        h += GAP;
    }
    if n.error.is_some() {
        h += ERR;
    }
    h + FOOT * 2.0
}

fn hz(mhz: u32) -> String {
    let hz = mhz as f32 / 1000.0;
    if (hz - hz.round()).abs() < 0.01 { format!("{:.0} Hz", hz.round()) } else { format!("{hz:.2} Hz") }
}

/// A slider for the gaps, 0 to GAPS_MAX; Some(new value) while dragged.
fn slider(ui: &mut egui::Ui, r: Rect, value: u32, drag: &mut Option<u32>, accent: Color32) -> Option<u32> {
    let v = ui.visuals().clone();
    let resp = ui.interact(r, egui::Id::unique("softcore-gaps"), Sense::click_and_drag()).role(Role::Slider, t!("softcore-pop-gaps-between-windows"));
    resp.ctx.accesskit_node_builder(resp.id, |n| {
        n.set_numeric_value(value as f64);
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(GAPS_MAX as f64);
        n.set_value(format!("{value} px"));
    });
    let track = Rect::from_center_size(r.center(), Vec2::new(r.width() - 12.0, 4.0));
    let mut out = None;
    if resp.is_pointer_button_down_on()
        && let Some(p) = resp.interact_pointer_pos()
    {
        let nv = (((p.x - track.left()) / track.width()).clamp(0.0, 1.0) * GAPS_MAX as f32).round() as u32;
        if *drag != Some(nv) {
            *drag = Some(nv);
            out = Some(nv);
        }
    } else if drag.is_some() {
        *drag = None;
    }
    let shown = drag.unwrap_or(value);
    let frac = shown.min(GAPS_MAX) as f32 / GAPS_MAX as f32;
    let p = ui.painter();
    p.rect_filled(track, track.height() / 2.0, mix(v.panel_fill, v.text_color(), 0.16));
    p.rect_filled(Rect::from_min_size(track.min, Vec2::new(track.width() * frac, track.height())), 2.0, accent);
    let knob = Rect::from_center_size(Pos2::new(track.left() + track.width() * frac, track.center().y), Vec2::new(12.0, 18.0));
    let hot = resp.hovered() || resp.dragged();
    p.rect_filled(knob, knob.height() / 2.0, v.panel_fill);
    p.rect_stroke(knob, knob.height() / 2.0, Stroke::new(1.5, if hot { accent } else { mix(v.panel_fill, v.text_color(), 0.45) }), egui::StrokeKind::Inside);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    out
}

/// A row with a name on the left and `‹ value ›` on the right; -1 or 1 when an arrow is clicked.
fn stepper(ui: &mut egui::Ui, id: &str, label: &str, value: &str, tips: (&str, &str), can: (bool, bool)) -> i32 {
    let v = ui.visuals().clone();
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), STEP), Sense::hover());
    let p = ui.painter().clone();
    p.text(Pos2::new(r.left() + 4.0, r.center().y), Align2::LEFT_CENTER, label, ui_font(12.5), v.text_color());
    let next = Rect::from_center_size(Pos2::new(r.right() - 14.0, r.center().y), Vec2::splat(26.0));
    let g = p.layout_no_wrap(value.to_string(), ui_font(12.5), v.strong_text_color());
    let vx = next.left() - 4.0 - g.size().x;
    p.galley(Pos2::new(vx, r.center().y - g.size().y / 2.0), g, v.strong_text_color());
    let prev = Rect::from_center_size(Pos2::new(vx - 17.0, r.center().y), Vec2::splat(26.0));
    let mut out = 0;
    for (rect, dir, tip, on) in [(prev, -1, tips.0, can.0), (next, 1, tips.1, can.1)] {
        if on {
            if tool_button(ui, rect, &format!("softcore-{id}-{dir}"), tip, &|p, c, col| glyph::chevron(p, c, col, dir > 0)) {
                out = dir;
            }
        } else {
            glyph::chevron(&p, rect.center(), v.weak_text_color().gamma_multiply(0.5), dir > 0);
        }
    }
    out
}

/// One step along a list from `now` (its nearest entry when it isn't in it).
fn step<T: Copy>(list: &[T], at: Option<usize>, dir: i32) -> Option<T> {
    let i = at? as i32 + dir;
    (i >= 0).then(|| list.get(i as usize).copied()).flatten()
}

fn display(ui: &mut egui::Ui, n: &Now, sc: &Screen, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    section(ui, t!("softcore-pop-display"));
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), NAME), Sense::hover());
    let p = ui.painter().clone();
    let g = one_line(&p, &sc.name, ui_font(13.0), v.strong_text_color(), r.width() - 8.0);
    p.galley(Pos2::new(r.left() + 4.0, r.top() + 4.0), g, v.strong_text_color());
    let mode = sc.mode.map(|m| format!("{} × {} · {}", m.w, m.h, hz(m.mhz))).unwrap_or_default();
    let sub = [sc.what.as_str(), if sc.settable { "" } else { mode.as_str() }].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ");
    let g = one_line(&p, &sub, ui_font(11.5), v.weak_text_color(), r.width() - 8.0);
    p.galley(Pos2::new(r.left() + 4.0, r.top() + 22.0), g, v.weak_text_color());
    if !sc.settable {
        wrapped(ui, t!("softcore-pop-set-this-display-up-on-the-displays-page-first"), ui.visuals().weak_text_color());
        return;
    }
    let scales = crate::displays::scales(sc.scale);
    let at = scales.iter().position(|s| (s - sc.scale).abs() < 0.005);
    let d = stepper(ui, "scale", t!("softcore-pop-scale"), &format!("{:.0}%", sc.scale * 100.0), (t!("softcore-pop-smaller"), t!("softcore-pop-larger")), (at.is_some_and(|i| i > 0), at.is_some_and(|i| i + 1 < scales.len())));
    if let Some(s) = step(&scales, at, d).filter(|_| d != 0) {
        acts.push(Act::Softcore(Job::Scale(s)));
    }
    if sc.modes.is_empty() {
        return;
    }
    // Largest first, so the arrow to the right goes down the list.
    let sizes = sc.sizes();
    let size = sc.mode.map(|m| (m.w, m.h));
    let at = size.and_then(|s| sizes.iter().position(|x| *x == s));
    let label = size.map(|(w, h)| format!("{w} × {h}")).unwrap_or_default();
    let d = stepper(ui, "size", t!("softcore-pop-resolution"), &label, (t!("softcore-pop-higher"), t!("softcore-pop-lower")), (at.is_some_and(|i| i > 0), at.is_some_and(|i| i + 1 < sizes.len())));
    if let Some(m) = step(&sizes, at, d).filter(|_| d != 0).and_then(|s| sc.at_size(s)) {
        acts.push(Act::Softcore(Job::Mode(m)));
    }
    let rates = size.map(|s| sc.rates(s)).unwrap_or_default();
    let at = sc.mode.and_then(|m| rates.iter().position(|x| *x == m));
    let label = sc.mode.map(|m| hz(m.mhz)).unwrap_or_default();
    let d = stepper(ui, "rate", t!("softcore-pop-refresh-rate"), &label, (t!("softcore-pop-faster"), t!("softcore-pop-slower")), (at.is_some_and(|i| i > 0), at.is_some_and(|i| i + 1 < rates.len())));
    if let Some(m) = step(&rates, at, d).filter(|_| d != 0) {
        acts.push(Act::Softcore(Job::Mode(m)));
    }
    if let Some(until) = n.keep {
        ui.add_space(4.0);
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), STEP), Sense::hover());
        let left = until.saturating_duration_since(std::time::Instant::now()).as_secs_f32().ceil() as u32;
        let (back, x) = text_button(ui, r, r.right(), "softcore-undo", t!("softcore-pop-go-back"));
        let (keep, x) = text_button(ui, r, x - 6.0, "softcore-keep", t!("softcore-pop-keep"));
        let g = one_line(ui.painter(), &t!("softcore-pop-goes-back-in", seconds = left.to_string()), ui_font(12.0), v.text_color(), x - r.left() - 10.0);
        ui.painter().galley(Pos2::new(r.left() + 4.0, r.center().y - g.size().y / 2.0), g, v.text_color());
        if keep {
            acts.push(Act::Softcore(Job::Keep));
        }
        if back {
            acts.push(Act::Softcore(Job::Undo));
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
    }
}

/// A line of text in the popover's width, on two lines when it needs them (more is cut short),
/// in a row of the note's height.
fn wrapped(ui: &mut egui::Ui, text: &str, col: Color32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), NOTE), Sense::hover());
    let mut job = egui::text::LayoutJob::simple(text.to_string(), ui_font(12.0), col, r.width() - 8.0);
    job.wrap.max_rows = 2;
    let g = ui.painter().layout_job(job);
    ui.painter().galley(Pos2::new(r.left() + 4.0, r.center().y - g.size().y / 2.0), g, col);
}

/// A row that opens a page of Settings.
fn foot(ui: &mut egui::Ui, label: &str, page: &'static str, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), FOOT), Sense::click());
    let resp = resp.role(Role::Button, label);
    let col = if resp.hovered() { v.strong_text_color() } else { v.text_color() };
    if resp.hovered() {
        ui.painter().rect_filled(r.shrink2(Vec2::new(0.0, 2.0)), r_sm(), mix(v.panel_fill, v.text_color(), 0.07));
    }
    glyph::gear(ui.painter(), Pos2::new(r.left() + 14.0, r.center().y), col);
    ui.painter().text(Pos2::new(r.left() + 30.0, r.center().y), Align2::LEFT_CENTER, label, ui_font(12.5), col);
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        acts.extend([Act::Close, Act::SettingsPage(page)]);
    }
}

/// A section's name with a reset button at its right, shown when there's something to reset.
fn section_reset(ui: &mut egui::Ui, name: &str, id: &str, tip: &str, shown: bool) -> bool {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), SECTION), Sense::hover());
    ui.painter().text(Pos2::new(r.left() + 4.0, r.center().y + 2.0), Align2::LEFT_CENTER, name, ui_font(12.0), ui.visuals().weak_text_color());
    shown && tool_button(ui, Rect::from_center_size(Pos2::new(r.right() - 13.0, r.center().y + 1.0), Vec2::splat(24.0)), id, tip, &|p, c, col| glyph::refresh(p, c, col))
}

pub fn popup(ui: &mut egui::Ui, drag: &mut Option<u32>, m: &mut Model, kit: &mut Kit) {
    let accent = kit.tone(m.s, crate::style::Slot::Slider);
    let v = ui.visuals().clone();
    ui.spacing_mut().item_spacing.y = 0.0;
    let n = m.extra.softcore.clone();
    let mut acts: Vec<Act> = Vec::new();
    let sub = match (&n.workspace, &n.screen) {
        (w, Some(s)) if !w.is_empty() => t!("softcore-pop-workspace-on", name = w, display = s.name.as_str()),
        (w, None) if !w.is_empty() => t!("softcore-pop-workspace", name = w),
        _ => String::new(),
    };
    head(ui, "Softcore", &sub, None, accent);
    if !n.read {
        note(ui, t!("softcore-pop-reading"));
        return;
    }
    if let Some(now) = n.layout {
        if section_reset(ui, t!("softcore-pop-layout-of-this-workspace"), "softcore-layout-reset", t!("softcore-pop-back-to-the-displays-layout"), n.own) {
            acts.push(Act::Softcore(Job::LayoutDefault));
        }
        let mut pick = now;
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), CHOICE), Sense::hover());
        let mut row = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink2(Vec2::new(2.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let choices: Vec<(Layout, &str)> = Layout::ALL.iter().map(|l| (*l, l.label())).collect();
        if rivet_look::widgets::segmented(&mut row, &mut pick, &choices).changed() {
            acts.push(Act::Softcore(Job::Layout(pick)));
        }
        ui.add_space(GAP);
    }
    section(ui, t!("softcore-pop-title-bars"));
    let mut pick = title_bars().iter().position(|(k, _)| *k == n.title_bars).unwrap_or(0);
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), CHOICE), Sense::hover());
    let mut row = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink2(Vec2::new(2.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let choices: Vec<(usize, &str)> = title_bars().iter().enumerate().map(|(i, (_, l))| (i, *l)).collect();
    if rivet_look::widgets::segmented(&mut row, &mut pick, &choices).changed() {
        acts.push(Act::Softcore(Job::TitleBars(title_bars()[pick].0.to_string())));
    }
    ui.add_space(GAP);
    let shown = drag.unwrap_or(n.gaps);
    if section_reset(ui, t!("softcore-pop-gaps-between-windows"), "softcore-gaps-reset", &t!("softcore-pop-back-to-px", px = n.gaps_default.to_string()), shown != n.gaps_default) {
        acts.push(Act::Softcore(Job::GapsReset));
    }
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), SLIDER), Sense::hover());
    ui.painter().text(Pos2::new(r.right() - 2.0, r.center().y), Align2::RIGHT_CENTER, format!("{shown} px"), ui_font(12.5), v.weak_text_color());
    let sr = Rect::from_min_max(r.min, Pos2::new(r.right() - 50.0, r.bottom()));
    if let Some(g) = slider(ui, sr, n.gaps, drag, accent) {
        acts.push(Act::Softcore(Job::Gaps(g)));
    }
    ui.add_space(GAP);
    if let Some(sc) = &n.screen {
        display(ui, &n, sc, &mut acts);
        ui.add_space(GAP);
    }
    if let Some(e) = &n.error {
        let danger = rivet_look::theme::status(ui.ctx()).danger;
        wrapped(ui, e, danger);
    }
    foot(ui, t!("softcore-pop-display-settings"), t!("softcore-pop-displays"), &mut acts);
    foot(ui, t!("softcore-pop-softcore-settings"), "Softcore", &mut acts);
    m.acts.extend(acts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_read_as_people_say_them() {
        assert_eq!(hz(143_998), "144 Hz");
        assert_eq!(hz(60_000), "60 Hz");
        assert_eq!(hz(59_951), "59.95 Hz");
    }

    #[test]
    fn a_step_stays_in_the_list() {
        let l = [1, 2, 3];
        assert_eq!(step(&l, Some(0), 1), Some(2));
        assert_eq!(step(&l, Some(0), -1), None);
        assert_eq!(step(&l, Some(2), 1), None);
        assert_eq!(step(&l, None, 1), None);
    }
}
