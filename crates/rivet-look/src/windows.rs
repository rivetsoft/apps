//! Windows that live inside the app: a title bar with a close button, drag to move,
//! resize from the edges, and kept within the app's area. Several can be open at once and they don't block the file view.

use eframe::egui::{self, Align2, Color32, Id, Pos2, Rect, Sense, Stroke, Vec2};

use crate::a11y::{Access, Role};
use crate::palette::{luminance, mix};
use crate::theme::paint_tex;
use rivet_i18n::t;

pub struct WinState {
    pub id: u64,
    pub pos: Option<Pos2>,
    pub size: Vec2,
    pub maximized: bool,
    pub shaded: bool,
    /// Nudge for the first placement, so new windows cascade.
    pub cascade: Vec2,
}

impl WinState {
    pub fn new(id: u64, size: Vec2) -> Self {
        WinState { id, pos: None, size, maximized: false, shaded: false, cascade: Vec2::ZERO }
    }
}

/// Textures for the title bar: (window icon, roll-up, maximize/restore, close).
pub struct Chrome {
    pub title: String,
    pub icon: Option<egui::TextureHandle>,
    pub close: Option<egui::TextureHandle>,
    /// No padding around the content (the window draws its own layout edge to edge).
    pub flush: bool,
}

pub struct Shown {
    pub open: bool,
    pub rect: Option<Rect>,
    /// Whether it's in front of the other in-app windows.
    pub front: bool,
}

const HEADER_H: f32 = 36.0;

/// The order for what an app floats over its own content: notices and toasts, a player's
/// controls, hover hints, the drop highlight. Above the app's panels, and under its in-app
/// windows (Preferences, About, dialogs), menus and tooltips, so a window open over the app
/// covers them and takes the clicks where it is.
pub const OVER_CONTENT: egui::Order = egui::Order::Background;

/// The surface of an in-app window: on dark looks a step above the pop-up level (menus, cards),
/// which is itself above the app's chrome and content, so a window over any of them reads as
/// raised. Light looks are already near white there, and lean on the edge and the shadow;
/// terminal mode stays flat.
pub fn surface(v: &egui::Visuals) -> Color32 {
    if !v.dark_mode || crate::theme::square() {
        return v.window_fill;
    }
    let target = luminance(v.window_fill) + 0.035;
    (0..=20).map(|i| mix(v.window_fill, v.text_color(), i as f32 / 100.0)).find(|c| luminance(*c) >= target).unwrap_or_else(|| mix(v.window_fill, v.text_color(), 0.2))
}

/// The fill of an in-app window's sidebar (the page list in Preferences): a step down from
/// the window's surface, so the two read apart, while staying clear of the app's own chrome.
/// Call it with the visuals inside the window.
pub fn sidebar_fill(v: &egui::Visuals) -> Color32 {
    if !v.dark_mode {
        return mix(v.window_fill, v.panel_fill, 0.6);
    }
    let target = luminance(v.window_fill) - 0.03;
    (0..=40).map(|i| mix(v.window_fill, v.extreme_bg_color, i as f32 / 100.0)).find(|c| luminance(*c) <= target).unwrap_or_else(|| mix(v.window_fill, v.extreme_bg_color, 0.4))
}

/// A light dim over the app while a window is open, painted first on the window's own layer so
/// it falls under the window, and once per frame however many are open. The app still takes
/// clicks: the windows don't block it. Terminal mode keeps its flat look, with no dim.
fn dim_behind(ctx: &egui::Context, v: &egui::Visuals, window: Id) {
    if crate::theme::square() {
        return;
    }
    let pass = ctx.cumulative_pass_nr();
    let key = Id::unique("rivet-window-dim");
    if ctx.data(|d| d.get_temp::<u64>(key)) == Some(pass) {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(key, pass));
    let alpha = if v.dark_mode { 56 } else { 22 };
    ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, window)).rect_filled(ctx.content_rect(), 0.0, Color32::from_black_alpha(alpha));
}

/// The frame of a window above the app, for one drawn with egui's own `Window` rather than
/// [`show`]: the raised surface, its edge and shadow, and the dim behind it. `window` is the
/// window's id.
pub fn frame(ctx: &egui::Context, window: Id) -> egui::Frame {
    let style = ctx.global_style();
    dim_behind(ctx, &style.visuals, window);
    egui::Frame::window(&style).fill(surface(&style.visuals))
}

/// Draw one in-app window. `area` is where it may live (the app minus a margin).
pub fn show<R>(ctx: &egui::Context, st: &mut WinState, chrome: &Chrome, area: Rect, min: Vec2, add: impl FnOnce(&mut egui::Ui) -> R) -> Shown {
    draw(ctx, st, chrome, area, min, false, add)
}

/// An in-app window with no title bar, for a layout that runs edge to edge and names itself in
/// its body (Preferences): its top strip drags it, and the close button sits at its top right.
pub fn show_bare<R>(ctx: &egui::Context, st: &mut WinState, chrome: &Chrome, area: Rect, min: Vec2, add: impl FnOnce(&mut egui::Ui) -> R) -> Shown {
    draw(ctx, st, chrome, area, min, true, add)
}

fn draw<R>(ctx: &egui::Context, st: &mut WinState, chrome: &Chrome, area: Rect, min: Vec2, bare: bool, add: impl FnOnce(&mut egui::Ui) -> R) -> Shown {
    // Separate memory for the maximized state, so restoring brings back the old size.
    let id = Id::unique(("inner-window", st.id, st.maximized, st.shaded));
    let size = st.size.min(area.size());
    let mut pos = st.pos.unwrap_or_else(|| area.center() - size / 2.0 + st.cascade);
    // Keep at least the title bar inside the app.
    pos.x = pos.x.clamp(area.left(), (area.right() - size.x).max(area.left()));
    pos.y = pos.y.clamp(area.top(), (area.bottom() - HEADER_H).max(area.top()));
    st.pos = Some(pos);

    let body = surface(&ctx.global_style().visuals);
    let frame = self::frame(ctx, id).inner_margin(egui::Margin::ZERO);
    let mut w = egui::Window::new(chrome.title.as_str()).id(id).title_bar(false).collapsible(false).movable(false).frame(frame).constrain_to(area);
    w = if st.maximized {
        w.fixed_rect(area).resizable(false)
    } else if st.shaded {
        w.current_pos(pos).resizable(false).fixed_size(Vec2::new(size.x, HEADER_H))
    } else {
        w.current_pos(pos).default_size(size).min_size(min).resizable(true)
    };

    let mut open = true;
    let mut toggle_max = false;
    let mut toggle_shade = false;
    let mut drag = Vec2::ZERO;
    let shaded = st.shaded;
    let maximized = st.maximized;
    let r = w.show(ctx, |ui| {
        // What the window draws inside (its sidebar, cards, fields) is measured from its own
        // surface, not the pop-up level below it.
        ui.visuals_mut().window_fill = body;
        ui.set_min_width(if maximized { area.width() } else { size.x.min(area.width()) });
        if bare {
            // Added first, so what the window draws in the strip still takes its own clicks.
            let whole = ui.max_rect();
            let strip = Rect::from_min_size(whole.min, Vec2::new(whole.width(), HEADER_H + 8.0));
            let hresp = ui.interact(strip, ui.scope_id().with("bare-drag"), Sense::DRAG).role(Role::TitleBar, chrome.title.as_str());
            if hresp.dragged() && !maximized {
                drag = hresp.drag_delta();
            }
            let inner = add(ui);
            if close_button(ui, Rect::from_center_size(Pos2::new(whole.right() - 22.0, whole.top() + 22.0), Vec2::splat(24.0)), chrome.close.as_ref()) {
                open = false;
            }
            return Some(inner);
        }
        // ---- title bar
        let (hrect, hresp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), HEADER_H), Sense::DRAG);
        let hresp = hresp.role(Role::TitleBar, chrome.title.as_str());
        let v = ui.visuals().clone();
        let beige = crate::theme::beige_drawn().then(|| crate::beige::of(&v));
        let fg = v.text_color();
        if let Some(c) = &beige {
            // Aged Beige: the title on its gradient, at the left, as the desktops it remembers had it.
            let bar = hrect.shrink(2.0);
            let active = ctx.top_layer_id() == Some(ui.layer_id());
            let ink = crate::beige::paint_title(ui.painter(), bar, c, active || ctx.top_layer_id().is_none());
            let mut x = bar.left() + 8.0;
            if let Some(t) = &chrome.icon {
                paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(x + 8.0, bar.center().y), Vec2::splat(16.0)), if t.name().contains("symbolic") { ink } else { Color32::WHITE });
                x += 22.0;
            }
            let g = crate::widgets::one_line(ui.painter(), &chrome.title, crate::fonts::ui_font(13.0), ink, bar.right() - x - 40.0);
            ui.painter().galley(Pos2::new(x, bar.center().y - g.size().y / 2.0), g.clone(), ink);
            ui.painter().galley(Pos2::new(x + 0.6, bar.center().y - g.size().y / 2.0), g, ink);
        } else if let Some(t) = &chrome.icon {
            // Symbolic title icons take the text color so they read on light and dark.
            let tint = if t.name().contains("symbolic") { fg } else { Color32::WHITE };
            paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(hrect.left() + 20.0, hrect.center().y), Vec2::splat(16.0)), tint);
        }
        if beige.is_none() {
            ui.painter().text(hrect.center(), Align2::CENTER_CENTER, &chrome.title, crate::fonts::ui_font(13.5), v.strong_text_color());
        }
        // Pop-up windows only get a close button (no roll-up or maximize).
        let buttons: [(&Option<egui::TextureHandle>, u8); 1] = [(&chrome.close, 2)];
        let mut x = hrect.right() - 8.0;
        for (tex, kind) in buttons.iter().rev() {
            let r = Rect::from_center_size(Pos2::new(x - 12.0, hrect.center().y), Vec2::splat(24.0));
            x -= 28.0;
            let resp = ui.interact(r, ui.scope_id().with(("winbtn", *kind)), Sense::click());
            let hover = resp.hovered();
            let r = if let Some(c) = &beige {
                let b = Rect::from_center_size(r.center(), Vec2::new(18.0, 16.0));
                crate::beige::paint_title_button(ui.painter(), b, c, resp.is_pointer_button_down_on(), hover);
                b
            } else {
                r
            };
            if hover && beige.is_none() {
                let c = if *kind == 2 { crate::theme::status(ui.ctx()).danger } else { v.widgets.hovered.bg_fill };
                if crate::theme::retro() {
                    ui.painter().rect_filled(r, crate::theme::r_button(), c);
                } else {
                    ui.painter().circle_filled(r.center(), 11.0, c);
                }
            }
            let tint = if beige.is_none() && hover && *kind == 2 { crate::theme::StatusColors::on(crate::theme::status(ui.ctx()).danger) } else { fg };
            match tex {
                Some(t) => paint_tex(ui.painter(), t, Rect::from_center_size(r.center(), Vec2::splat(14.0)), tint),
                None => {
                    let c = r.center();
                    let s = Stroke::new(1.5, tint);
                    match kind {
                        0 => {
                            ui.painter().line_segment([c + Vec2::new(-5.0, 0.0), c + Vec2::new(5.0, 0.0)], s);
                        }
                        1 => {
                            ui.painter().rect_stroke(Rect::from_center_size(c, Vec2::splat(9.0)), 1.0, s, egui::StrokeKind::Middle);
                        }
                        _ => {
                            ui.painter().line_segment([c + Vec2::new(-4.5, -4.5), c + Vec2::new(4.5, 4.5)], s);
                            ui.painter().line_segment([c + Vec2::new(4.5, -4.5), c + Vec2::new(-4.5, 4.5)], s);
                        }
                    }
                }
            }
            let tip = match kind {
                0 => {
                    if shaded {
                        t!("window-unroll")
                    } else {
                        t!("window-roll-up")
                    }
                }
                1 => {
                    if maximized {
                        t!("window-restore")
                    } else {
                        t!("window-maximize")
                    }
                }
                _ => t!("window-close"),
            };
            if resp.role(Role::Button, tip).on_hover_text(tip).clicked() {
                match kind {
                    0 => toggle_shade = true,
                    1 => toggle_max = true,
                    _ => open = false,
                }
            }
        }
        if hresp.dragged() && !maximized {
            drag = hresp.drag_delta();
        }
        if shaded {
            return None;
        }
        // ---- content
        let margin = if chrome.flush { egui::Margin::ZERO } else { egui::Margin { left: 16, right: 16, top: 2, bottom: 16 } };
        let inner = egui::Frame::NONE.inner_margin(margin).show(ui, |ui| add(ui)).inner;
        Some(inner)
    });

    let rect = r.as_ref().map(|r| r.response.rect);
    if let Some(rect) = rect {
        if !st.maximized && !st.shaded {
            // Store the inside size: the outline (terminal mode has one) sits outside it, and
            // counting it would make the window grow by its width on every repaint.
            st.size = rect.size() - Vec2::splat(2.0 * frame.stroke.width);
        }
        // Clicking anywhere on a window brings it to the front.
        if r.as_ref().is_some_and(|r| r.response.contains_pointer()) && ctx.input(|i| i.pointer.any_pressed()) {
            ctx.move_to_top(r.as_ref().unwrap().response.layer_id);
        }
    }
    if drag != Vec2::ZERO {
        st.pos = Some(pos + drag);
    }
    if toggle_max {
        st.maximized = !st.maximized;
        st.shaded = false;
    }
    if toggle_shade {
        st.shaded = !st.shaded;
        st.maximized = false;
    }
    let front = r.as_ref().is_some_and(|r| ctx.memory(|m| m.areas().top_layer_id(r.response.layer_id.order)) == Some(r.response.layer_id));
    Shown { open, rect, front }
}

/// The close button of a window with no title bar.
fn close_button(ui: &mut egui::Ui, r: Rect, tex: Option<&egui::TextureHandle>) -> bool {
    let resp = ui.interact(r, ui.scope_id().with("bare-close"), Sense::click());
    let danger = crate::theme::status(ui.ctx()).danger;
    let tint = if crate::theme::beige_drawn() {
        // Aged Beige: flat until pointed at, then raised a pixel, and pressed in while held, as
        // its quiet buttons are. No red disc.
        let c = crate::beige::of(ui.visuals());
        if resp.is_pointer_button_down_on() {
            crate::beige::paint_filled(ui.painter(), r.shrink(1.0), c.face, crate::beige::Bevel::ThinSunken, &c);
        } else if resp.hovered() {
            crate::beige::paint_filled(ui.painter(), r.shrink(1.0), c.face, crate::beige::Bevel::Thin, &c);
        }
        c.text
    } else if resp.hovered() {
        if crate::theme::retro() {
            ui.painter().rect_filled(r, crate::theme::r_button(), danger);
        } else {
            ui.painter().circle_filled(r.center(), 11.0, danger);
        }
        crate::theme::StatusColors::on(danger)
    } else {
        ui.visuals().text_color()
    };
    match tex {
        Some(t) => paint_tex(ui.painter(), t, Rect::from_center_size(r.center(), Vec2::splat(14.0)), tint),
        None => {
            let (c, s) = (r.center(), Stroke::new(1.5, tint));
            ui.painter().line_segment([c + Vec2::new(-4.5, -4.5), c + Vec2::new(4.5, 4.5)], s);
            ui.painter().line_segment([c + Vec2::new(4.5, -4.5), c + Vec2::new(-4.5, 4.5)], s);
        }
    }
    resp.role(Role::Button, t!("window-close")).on_hover_text(t!("window-close")).clicked()
}
