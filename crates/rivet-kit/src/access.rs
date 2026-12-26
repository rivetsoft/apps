//! Checks that a window reads to a screen reader: run a frame with AccessKit on and look for
//! controls a person can click or Tab to that have no name. egui gives its own widgets a name
//! from their text; a control drawn by hand has none until it is given one
//! (`rivet_look::a11y::Access`). The rule is in `docs/accessibility.md`.

use eframe::egui::accesskit::{Action, Node, NodeId, Role, TreeUpdate};
use eframe::egui::{self, Vec2};

/// The AccessKit tree of `ui` drawn in a window of `size`, after a few frames so that
/// anything laid out from last frame's sizes has settled.
pub fn tree(ctx: &egui::Context, size: Vec2, mut ui: impl FnMut(&mut egui::Ui)) -> TreeUpdate {
    ctx.enable_accesskit();
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), ..Default::default() };
    let mut last = None;
    for _ in 0..3 {
        let mut out = ctx.run_ui(input(), &mut ui);
        out.textures_delta.clear();
        last = out.platform_output.accesskit_update;
    }
    last.expect("AccessKit is on, so each frame has a tree")
}

/// Can a person act on it: click it, Tab to it, type in it?
fn interactive(n: &Node) -> bool {
    n.supports_action(Action::Click) || n.supports_action(Action::Focus) || matches!(n.role(), Role::Button | Role::CheckBox | Role::Switch | Role::RadioButton | Role::Tab | Role::MenuItem | Role::ListBoxOption | Role::TextInput | Role::Slider | Role::ComboBox | Role::Link)
}

/// Does it have a name a screen reader can say?
fn named(n: &Node) -> bool {
    let some = |s: Option<&str>| s.is_some_and(|s| !s.trim().is_empty());
    some(n.label()) || !n.labelled_by().is_empty() || (n.role() == Role::Label && some(n.value())) || (n.role() == Role::TextInput && some(n.placeholder()))
}

/// The controls a person can act on that have no name, or no role beyond "unknown", each as
/// its role and where it is on the window (to find it in a screenshot).
pub fn unlabeled(update: &TreeUpdate) -> Vec<String> {
    let skipped = hidden(update);
    update
        .nodes
        .iter()
        .filter(|(id, _)| !skipped.contains(id))
        // A scroll bar is said by its role and where it is, as GTK's are, so it needs no name.
        .filter(|(_, n)| interactive(n) && n.role() != Role::ScrollBar && (!named(n) || n.role() == Role::Unknown))
        .map(|(id, n)| {
            let at = n.bounds().map(|b| format!(" at {:.0},{:.0} {:.0}×{:.0}", b.x0, b.y0, b.x1 - b.x0, b.y1 - b.y0)).unwrap_or_default();
            format!("{:?} {:?} (label {:?}){at}", id, n.role(), n.label())
        })
        .collect()
}

/// The nodes a screen reader never reaches: hidden ones and everything under them.
fn hidden(update: &TreeUpdate) -> std::collections::HashSet<NodeId> {
    let by_id: std::collections::HashMap<NodeId, &Node> = update.nodes.iter().map(|(id, n)| (*id, n)).collect();
    let mut out = std::collections::HashSet::new();
    let mut stack: Vec<NodeId> = update.nodes.iter().filter(|(_, n)| n.is_hidden()).map(|(id, _)| *id).collect();
    while let Some(id) = stack.pop() {
        if out.insert(id)
            && let Some(n) = by_id.get(&id)
        {
            stack.extend(n.children().iter().copied());
        }
    }
    out
}

/// Every node with its role, name and where it is, one per line, for reading what a window says.
pub fn describe(update: &TreeUpdate) -> String {
    let mut out = String::new();
    for (id, n) in &update.nodes {
        let name = n.label().or(n.value()).unwrap_or("");
        let at = n.bounds().filter(|b| b.x0.is_finite()).map(|b| format!(" at {:.0},{:.0} {:.0}×{:.0}", b.x0, b.y0, b.x1 - b.x0, b.y1 - b.y0)).unwrap_or_default();
        out.push_str(&format!("{id:?} {:?} {name:?}{at}\n", n.role()));
    }
    out
}

/// The outlined rectangles in a frame's shapes that frame `area`: their edges within 6 points of
/// its edges. The focus ring around a control is one; a check that Tab inside a terminal or an
/// editor draws no frame around the whole of it asks for none.
pub fn frames_around(shapes: &[egui::epaint::ClippedShape], area: egui::Rect) -> Vec<egui::Rect> {
    fn walk(s: &egui::Shape, area: egui::Rect, out: &mut Vec<egui::Rect>) {
        match s {
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, area, out)),
            egui::Shape::Rect(r) if r.stroke.width > 0.0 && r.stroke.color.a() > 0 => {
                let near = |a: f32, b: f32| (a - b).abs() <= 6.0;
                if near(r.rect.left(), area.left()) && near(r.rect.right(), area.right()) && near(r.rect.top(), area.top()) && near(r.rect.bottom(), area.bottom()) {
                    out.push(r.rect);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for c in shapes {
        walk(&c.shape, area, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_around_an_area_is_found_and_a_small_one_inside_is_not() {
        let area = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(400.0, 300.0));
        let ring = |r: egui::Rect| egui::epaint::ClippedShape { clip_rect: egui::Rect::EVERYTHING, shape: egui::Shape::rect_stroke(r, 4.0, egui::Stroke::new(2.0, egui::Color32::LIGHT_BLUE), egui::StrokeKind::Outside), transform_after_tessellation: egui::emath::TSTransform::IDENTITY };
        assert_eq!(frames_around(&[ring(area.expand(2.0))], area).len(), 1);
        assert!(frames_around(&[ring(egui::Rect::from_min_size(egui::pos2(20.0, 20.0), egui::vec2(8.0, 16.0)))], area).is_empty());
    }
}
