//! The look every Rivet app shares: the theme built from the light/dark choice, the accent
//! and the desktop's palette; one scale of corner radii (square in terminal mode); and the
//! info / danger / warning / success colors.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::palette::{self, Palette, mix};

/// The accent colors every Rivet app offers, with their names.
pub const ACCENTS: [([u8; 3], &str); 9] =
    [([0x35, 0x84, 0xe4], "Blue"), ([0x5e, 0x9c, 0x3c], "Green"), ([0x1f, 0x9e, 0x9a], "Teal"), ([0x91, 0x41, 0xac], "Purple"), ([0xd5, 0x3f, 0x8c], "Pink"), ([0xe5, 0xa5, 0x0a], "Yellow"), ([0xe6, 0x61, 0x00], "Orange"), ([0xc0, 0x1c, 0x28], "Red"), ([0x77, 0x76, 0x7b], "Gray")];

/// An accent's name from [ACCENTS] in the person's language.
pub fn accent_words(name: &'static str) -> &'static str {
    crate::I18N.get(&format!("accent-{}", rivet_i18n::slug(name))).unwrap_or(name)
}

/// The usual surface grays, dark and light: what bars and panels are when no surface is chosen.
pub const SURFACES: [[u8; 3]; 2] = [[0x30, 0x30, 0x30], [0xea, 0xea, 0xec]];

/// The surface colors on offer for a dark look, most contrast first (None: the usual gray), with
/// their names. Rivet Shell's Appearance page and Burrow Bubble's web app show the same scale.
pub const SURFACES_DARK: [(Option<[u8; 3]>, &str); 6] = [(Some([0x00, 0x00, 0x00]), "Black"), (Some([0x0c, 0x0c, 0x0c]), "Near Black"), (Some([0x17, 0x17, 0x17]), "Darker"), (Some([0x22, 0x22, 0x22]), "Dark"), (None, "Default"), (Some([0x3e, 0x3e, 0x3e]), "Soft")];
/// The same for a light look.
pub const SURFACES_LIGHT: [(Option<[u8; 3]>, &str); 5] = [(Some([0xff, 0xff, 0xff]), "White"), (Some([0xf5, 0xf5, 0xf6]), "Bright"), (None, "Default"), (Some([0xdd, 0xdd, 0xe0]), "Dim"), (Some([0xce, 0xce, 0xd2]), "Gray")];

/// Light, dark, or whatever the desktop prefers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    System,
    Light,
    Dark,
}

/// What an app chooses; `apply` turns it into egui styles for both light and dark.
#[derive(Clone, Copy, Debug)]
pub struct Look<'a> {
    pub mode: Mode,
    pub accent: Color32,
    /// The desktop's generated colors, when the app follows them.
    pub palette: Option<&'a Palette>,
    /// Terminal mode: flat, boxed, square.
    pub terminal: bool,
    /// Modern, Retro, Glass or Aged Beige (see `style::current`).
    pub style: crate::style::Style,
}

/// One radius scale for the whole app. Nested shapes use the next step down by the
/// padding between them, so corners stay concentric (e.g. a MD bar with 4 px
/// padding holds SM pills).
/// Corner radii. Terminal mode squares everything off (see `set_square`).
static SQUARE: AtomicBool = AtomicBool::new(false);
pub fn set_square(on: bool) {
    SQUARE.store(on, Ordering::Relaxed);
}
pub fn square() -> bool {
    SQUARE.load(Ordering::Relaxed)
}
/// The style the theme last applied draws in, for drawing code with no context.
fn drawn_now() -> crate::style::Style {
    use crate::style::Style;
    if retro() {
        Style::Retro
    } else if beige_drawn() {
        Style::Beige
    } else if glass_drawn() {
        Style::Glass
    } else {
        Style::Modern
    }
}
fn radius(style: crate::style::Style, r: u8) -> u8 {
    if square() || style == crate::style::Style::Beige { 0 } else { r }
}
fn glass(style: crate::style::Style) -> bool {
    style == crate::style::Style::Glass
}
pub fn r_xs() -> u8 {
    radius(drawn_now(), 4)
} // tiny things: swatches, selection band
pub fn r_sm() -> u8 {
    r_sm_in(drawn_now())
} // controls: buttons, pills, tabs, items, list rows
pub fn r_md() -> u8 {
    r_md_in(drawn_now())
} // bars and cards: location bar, sidebar rows, menus, settings cards
pub fn r_lg() -> u8 {
    r_lg_in(drawn_now())
} // big surfaces: the file area, in-app windows
/// Buttons and the controls drawn like them (choices, dropdowns, symbol buttons): the control
/// radius, in Retro 4 px, as on the website's buttons, and in Glass a capsule.
pub fn r_button() -> u8 {
    r_button_in(drawn_now())
}
/// The radii in a given style, for code that knows it (`apply` while it sets the style, and
/// widget themes, which have the window's context): the flags behind `r_sm` and the rest are
/// one per process, and another window or thread may set them in between.
fn r_sm_in(style: crate::style::Style) -> u8 {
    radius(style, if glass(style) { 8 } else { 6 })
}
fn r_md_in(style: crate::style::Style) -> u8 {
    radius(style, if glass(style) { 16 } else { 10 })
}
fn r_lg_in(style: crate::style::Style) -> u8 {
    radius(style, if glass(style) { 22 } else { 14 })
}
pub(crate) fn r_button_in(style: crate::style::Style) -> u8 {
    match style {
        crate::style::Style::Retro => radius(style, 4),
        crate::style::Style::Glass => radius(style, u8::MAX),
        _ => r_sm_in(style),
    }
}

/// Info / danger / warning / success: a fixed base hue (70%) tinted by the theme accent (30%),
/// so action colors belong to the current palette.
#[derive(Clone, Copy, Debug)]
pub struct StatusColors {
    pub info: Color32,
    pub danger: Color32,
    pub warning: Color32,
    pub success: Color32,
}

impl StatusColors {
    pub fn from_theme(theme: Color32) -> Self {
        let m = |b: Color32| mix(b, theme, 0.3);
        StatusColors { info: m(Color32::from_rgb(0x35, 0x84, 0xe4)), danger: m(Color32::from_rgb(0xe0, 0x1b, 0x24)), warning: m(Color32::from_rgb(0xe5, 0xa5, 0x0a)), success: m(Color32::from_rgb(0x26, 0xa2, 0x69)) }
    }

    /// Readable text on a filled button of this color, by a plain brightness cut. New code uses
    /// [`on`], which measures contrast.
    pub fn on(c: Color32) -> Color32 {
        if palette::luminance(c) > 0.62 { Color32::from_gray(20) } else { Color32::WHITE }
    }
}

/// The current status colors (set whenever the visuals change).
pub fn status(ctx: &egui::Context) -> StatusColors {
    ctx.data(|d| d.get_temp::<StatusColors>(egui::Id::unique("rivet-status-colors"))).unwrap_or_else(|| StatusColors::from_theme(Color32::from_rgb(0x35, 0x84, 0xe4)))
}

/// `t` of the way from one theme's colors to another's, for a fade between them (Softcore's panels
/// and title bars, Rivet Shell's surfaces). What isn't a color is the new one's.
pub fn mix_visuals(a: &egui::Visuals, b: &egui::Visuals, t: f32) -> egui::Visuals {
    let c = |x: Color32, y: Color32| x.lerp_to_gamma(y, t);
    let s = |x: egui::Stroke, y: egui::Stroke| egui::Stroke { color: c(x.color, y.color), ..y };
    let o = |x: Option<Color32>, y: Option<Color32>| match (x, y) {
        (Some(x), Some(y)) => Some(c(x, y)),
        _ => y,
    };
    let w = |x: &egui::style::WidgetVisuals, y: &egui::style::WidgetVisuals| egui::style::WidgetVisuals { bg_fill: c(x.bg_fill, y.bg_fill), weak_bg_fill: c(x.weak_bg_fill, y.weak_bg_fill), bg_stroke: s(x.bg_stroke, y.bg_stroke), fg_stroke: s(x.fg_stroke, y.fg_stroke), ..*y };
    let mut v = b.clone();
    v.override_text_color = o(a.override_text_color, b.override_text_color);
    v.weak_text_color = o(a.weak_text_color, b.weak_text_color);
    v.text_edit_bg_color = o(a.text_edit_bg_color, b.text_edit_bg_color);
    let (aw, bw) = (&a.widgets, &b.widgets);
    v.widgets = egui::style::Widgets { noninteractive: w(&aw.noninteractive, &bw.noninteractive), inactive: w(&aw.inactive, &bw.inactive), hovered: w(&aw.hovered, &bw.hovered), active: w(&aw.active, &bw.active), open: w(&aw.open, &bw.open) };
    v.selection.bg_fill = c(a.selection.bg_fill, b.selection.bg_fill);
    v.selection.stroke = s(a.selection.stroke, b.selection.stroke);
    v.hyperlink_color = c(a.hyperlink_color, b.hyperlink_color);
    v.faint_bg_color = c(a.faint_bg_color, b.faint_bg_color);
    v.extreme_bg_color = c(a.extreme_bg_color, b.extreme_bg_color);
    v.code_bg_color = c(a.code_bg_color, b.code_bg_color);
    v.warn_fg_color = c(a.warn_fg_color, b.warn_fg_color);
    v.error_fg_color = c(a.error_fg_color, b.error_fg_color);
    v.window_fill = c(a.window_fill, b.window_fill);
    v.window_stroke = s(a.window_stroke, b.window_stroke);
    v.window_shadow.color = c(a.window_shadow.color, b.window_shadow.color);
    v.popup_shadow.color = c(a.popup_shadow.color, b.popup_shadow.color);
    v.panel_fill = c(a.panel_fill, b.panel_fill);
    v
}

/// Set egui's light and dark styles from a look. A generated palette is made for one mode,
/// so when there is one, the app follows that mode.
pub fn apply(ctx: &egui::Context, look: &Look) {
    apply_at(ctx, look, crate::style::strength(), Wishes { high_contrast: crate::a11y::high_contrast(), reduced_motion: crate::a11y::reduced_motion() });
}

/// The desktop's accessibility wishes a theme is built for, read once by `apply`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Wishes {
    pub high_contrast: bool,
    pub reduced_motion: bool,
}

/// `apply`, with Retro's strength and the accessibility wishes given instead of read from the
/// desktop, so a check never sees another's.
pub(crate) fn apply_at(ctx: &egui::Context, look: &Look, strength: crate::style::Strength, wishes: Wishes) {
    crate::keys::quit_exactly(ctx);
    ctx.set_theme(match (look.palette, look.mode) {
        (Some(p), _) => {
            if p.is_dark() {
                egui::ThemePreference::Dark
            } else {
                egui::ThemePreference::Light
            }
        }
        (None, Mode::System) => egui::ThemePreference::System,
        (None, Mode::Light) => egui::ThemePreference::Light,
        (None, Mode::Dark) => egui::ThemePreference::Dark,
    });
    let accent = look.accent;
    let pal = look.palette;
    let status = StatusColors::from_theme(accent);
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("rivet-status-colors"), status));
    let retro = look.style == crate::style::Style::Retro && !look.terminal;
    let beige = look.style == crate::style::Style::Beige && !look.terminal;
    // Glass gives way to solid surfaces where text must be strongest.
    let glass = (look.style == crate::style::Style::Glass && !look.terminal && !wishes.high_contrast).then(crate::glass::desktop);
    RETRO.store(retro, Ordering::Relaxed);
    GLASS.store(glass.is_some(), Ordering::Relaxed);
    BEIGE.store(beige, Ordering::Relaxed);
    let drawn = if retro {
        crate::style::Style::Retro
    } else if beige {
        crate::style::Style::Beige
    } else if glass.is_some() {
        crate::style::Style::Glass
    } else {
        crate::style::Style::Modern
    };
    crate::style::set_drawn(ctx, crate::style::Drawn::new(drawn, accent, pal.and_then(|p| p.secondary), pal.and_then(|p| p.tertiary)));
    if beige {
        ctx.add_plugin(crate::beige::Bevels);
    }
    if let Some(g) = glass {
        crate::glass::remember(ctx, g);
    }
    ctx.add_widget_theme::<egui::widget_style::TextEditStyle>(Fields);
    ctx.add_widget_theme::<egui::widget_style::ButtonStyle>(Buttons);
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let dark = theme == egui::Theme::Dark;
        // Start from a clean style each time so colors from an old palette never linger.
        let mut style = egui::Style { visuals: if dark { egui::Visuals::dark() } else { egui::Visuals::light() }, ..Default::default() };
        style.visuals.dark_mode = dark;
        ctx.set_style_of(theme, style);
        ctx.style_mut_of(theme, |st| {
            let v = &mut st.visuals;
            v.selection.bg_fill = accent;
            v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
            v.hyperlink_color = accent;
            v.error_fg_color = status.danger;
            v.warn_fg_color = status.warning;
            if dark {
                // Elevation by surface: content (lowest) < chrome < pop-ups.
                v.extreme_bg_color = Color32::from_rgb(0x24, 0x24, 0x24);
                v.panel_fill = Color32::from_rgb(0x30, 0x30, 0x30);
                v.window_fill = Color32::from_rgb(0x3a, 0x3a, 0x3a);
                v.faint_bg_color = Color32::from_rgb(0x2b, 0x2b, 0x2b);
                // Text as the apps' own colors have it (palette::own_css): egui's gray reads
                // under 4.5 to 1 on pop-ups, below the secondary text that must.
                v.widgets.noninteractive.fg_stroke.color = Color32::from_gray(0xd6);
            } else {
                // Light: a slightly deeper chrome and darker secondary text, so
                // edges, labels and pale icons keep enough contrast on white.
                v.extreme_bg_color = Color32::WHITE;
                v.panel_fill = Color32::from_rgb(0xea, 0xea, 0xec);
                v.window_fill = Color32::from_rgb(0xfb, 0xfb, 0xfc);
                v.faint_bg_color = Color32::from_rgb(0xf3, 0xf3, 0xf5);
                v.weak_text_color = Some(Color32::from_gray(104));
                v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0xe2, 0xe2, 0xe5);
                v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0xdc, 0xdc, 0xe0);
            }
            for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
                w.corner_radius = CornerRadius::same(r_sm_in(drawn));
            }
            v.window_corner_radius = CornerRadius::same(r_lg_in(drawn));
            v.menu_corner_radius = CornerRadius::same(r_md_in(drawn));
            if let Some(p) = pal.filter(|p| p.is_dark() == dark) {
                let bg = p.window_bg.or(p.view_bg).unwrap_or(v.panel_fill);
                let fg = p.window_fg.or(p.view_fg).unwrap_or(if dark { Color32::from_gray(225) } else { Color32::from_gray(30) });
                let view = p.view_bg.unwrap_or(bg);
                // Toolbar, sidebar, menu bar and status bar share one raised surface.
                v.panel_fill = p.headerbar_bg.or(p.sidebar_bg).unwrap_or_else(|| mix(bg, fg, 0.05));
                v.extreme_bg_color = view;
                v.faint_bg_color = mix(view, fg, 0.035);
                if v.panel_fill == view {
                    v.panel_fill = mix(view, fg, 0.05); // keep the two levels distinguishable
                }
                let chrome = v.panel_fill;
                v.window_fill = p.popover_bg.filter(|c| *c != chrome && *c != view).unwrap_or_else(|| mix(chrome, fg, 0.07));
                v.text_edit_bg_color = Some(mix(view, fg, 0.05));
                // Secondary text: lighter than the main text, but readable on light schemes too.
                v.weak_text_color = Some(mix(fg, view, if dark { 0.4 } else { 0.32 }));
                v.selection.stroke = Stroke::new(1.0, p.accent_fg.unwrap_or(if palette::luminance(accent) > 0.6 { Color32::BLACK } else { Color32::WHITE }));
                v.widgets.noninteractive.bg_fill = bg;
                v.widgets.noninteractive.weak_bg_fill = bg;
                v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, mix(bg, fg, 0.12));
                for (w, t) in [(&mut v.widgets.inactive, 0.08), (&mut v.widgets.hovered, 0.15), (&mut v.widgets.active, 0.22), (&mut v.widgets.open, 0.12)] {
                    w.bg_fill = mix(bg, fg, t);
                    w.weak_bg_fill = mix(bg, fg, t);
                }
                for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
                    w.fg_stroke.color = fg;
                }
                v.widgets.hovered.bg_stroke = Stroke::new(1.0, mix(bg, fg, 0.25));
                if let Some(d) = p.destructive {
                    v.error_fg_color = d;
                }
            }
            // In-app windows (Preferences, About) and pop-ups sit above the app: their surface is
            // kept a clear step from both the app's chrome and its content, however close a
            // palette puts its own levels, with a hairline edge and a soft shadow under it.
            let fg = v.text_color();
            v.window_fill = raised(v.window_fill, [v.panel_fill, v.extreme_bg_color], fg, dark);
            v.window_stroke = Stroke::new(1.0, mix(v.window_fill, fg, if dark { 0.16 } else { 0.18 }));
            let shade = |y: i8, blur: u8, alpha: u8| egui::Shadow { offset: [0, y], blur, spread: 0, color: Color32::from_black_alpha(alpha) };
            (v.window_shadow, v.popup_shadow) = if dark { (shade(10, 32, 170), shade(4, 16, 120)) } else { (shade(8, 28, 64), shade(3, 12, 40)) };
            // Checkbox and radio wells and slider rails are drawn in bg_fill. Keep them a clear
            // step from the pop-up surface they mostly sit on, or an unticked box disappears.
            v.widgets.inactive.bg_fill = mix(v.window_fill, fg, 0.16);
            v.widgets.hovered.bg_fill = mix(v.window_fill, fg, 0.24);
            if look.terminal {
                // Terminal mode: one flat background, thin box lines, nothing floating.
                let fg = v.text_color();
                v.panel_fill = v.extreme_bg_color;
                v.faint_bg_color = v.extreme_bg_color;
                let line = mix(v.extreme_bg_color, fg, 0.28);
                v.window_stroke = Stroke::new(1.0, line);
                v.window_shadow = egui::Shadow::NONE;
                v.popup_shadow = egui::Shadow::NONE;
                v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, line);
                v.widgets.inactive.bg_stroke = Stroke::new(1.0, line);
                v.window_fill = mix(v.extreme_bg_color, fg, 0.04);
            }
            // Secondary text reads at WCAG AA on every surface it sits on: content, cards, bars
            // and pop-ups. Glass sets its own.
            let surfaces = [v.extreme_bg_color, v.faint_bg_color, v.panel_fill, v.window_fill];
            v.weak_text_color = Some(readable(v.weak_text_color(), &surfaces, v.text_color()));
            if let Some(g) = &glass {
                crate::glass::apply(v, g, accent, dark);
            }
            if retro {
                // Retro: the website's sticker look. Outlines on windows, menus and controls,
                // hard shadows that fall down and right with no blur, roomier controls, and
                // hovers and presses in the accent.
                let bg = v.panel_fill;
                // The outline is the text color made more intense in the palette's hue: bright on
                // dark surfaces, deep on light ones. Dark surfaces would swallow the shadow's ink,
                // so there it is pure black.
                let line = retro_outline(v.text_color(), accent, dark);
                let ink = if dark { Color32::BLACK } else { crate::ink::INK };
                // Calm draws that ink in layers. Frames (windows, menus, cards, dividers) are the
                // quietest, close to the web app's Retro outline. Controls at rest keep a line that
                // stands 3:1 off every surface they sit on. The full ink is left for what is
                // pointed at, pressed or chosen, and the hard shadows soften with the frames.
                // Loud is the full ink everywhere.
                let (frame, control, ink) = match strength {
                    crate::style::Strength::Loud => (line, line, ink),
                    crate::style::Strength::Calm => {
                        let t = CALM;
                        let under = [bg, v.extreme_bg_color, v.window_fill, v.faint_bg_color, if dark { mix(bg, Color32::WHITE, 0.06) } else { v.widgets.inactive.weak_bg_fill }];
                        let control = (0..=20).map(|i| mix(bg, line, (t[1][dark as usize] + i as f32 * 0.05).min(1.0))).find(|c| under.iter().all(|s| contrast(*c, *s) >= 3.0)).unwrap_or(line);
                        (mix(bg, line, t[0][dark as usize]), control, mix(bg, ink, t[2][dark as usize]))
                    }
                };
                let loud = frame == line;
                v.window_stroke = Stroke::new(2.0, frame);
                v.window_corner_radius = CornerRadius::same(r_button_in(drawn));
                v.menu_corner_radius = CornerRadius::same(r_button_in(drawn));
                v.window_shadow = egui::Shadow { offset: [6, 6], blur: 0, spread: 0, color: ink };
                v.popup_shadow = egui::Shadow { offset: [4, 4], blur: 0, spread: 0, color: ink };
                v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, if loud { mix(bg, line, if dark { 0.6 } else { 0.45 }) } else { frame });
                for (w, c) in [(&mut v.widgets.inactive, control), (&mut v.widgets.hovered, line), (&mut v.widgets.active, line), (&mut v.widgets.open, control)] {
                    w.bg_stroke = Stroke::new(1.5, c);
                    w.expansion = 0.0;
                    w.corner_radius = CornerRadius::same(r_button_in(drawn));
                }
                let tint = |t: f32| mix(bg, accent, t);
                v.widgets.hovered.weak_bg_fill = tint(0.3);
                v.widgets.hovered.bg_fill = tint(0.4);
                v.widgets.active.weak_bg_fill = tint(0.55);
                v.widgets.active.bg_fill = tint(0.6);
                v.widgets.open.weak_bg_fill = tint(0.25);
                if dark {
                    v.widgets.inactive.weak_bg_fill = mix(bg, Color32::WHITE, 0.06);
                }
                v.selection.stroke = Stroke::new(1.5, crate::ink::on(accent));
            }
            if beige {
                aged_beige(v, accent, dark);
            }
            if wishes.high_contrast {
                // Higher contrast: plain black or white surfaces, text at full strength,
                // secondary text close to it, every edge drawn, and the accent dark or light
                // enough to read against the surface, in whichever style.
                let fg = if v.dark_mode { Color32::from_gray(248) } else { Color32::from_gray(8) };
                let bg = if v.dark_mode { Color32::from_gray(6) } else { Color32::WHITE };
                v.panel_fill = bg;
                v.window_fill = bg;
                v.extreme_bg_color = bg;
                v.faint_bg_color = mix(bg, fg, 0.07);
                v.code_bg_color = mix(bg, fg, 0.1);
                let accent = strong_against(v.selection.bg_fill, bg, fg);
                v.selection.bg_fill = accent;
                v.selection.stroke = Stroke::new(1.5, crate::ink::on(accent));
                v.hyperlink_color = accent;
                v.widgets.inactive.weak_bg_fill = mix(bg, fg, 0.1);
                v.widgets.inactive.bg_fill = mix(bg, fg, 0.1);
                v.widgets.hovered.weak_bg_fill = mix(bg, fg, 0.2);
                v.widgets.hovered.bg_fill = mix(bg, fg, 0.2);
                v.widgets.active.weak_bg_fill = mix(bg, fg, 0.3);
                v.widgets.active.bg_fill = mix(bg, fg, 0.3);
                for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
                    w.fg_stroke.color = fg;
                }
                v.weak_text_color = Some(mix(fg, bg, 0.2));
                let edge = Stroke::new(1.0, mix(bg, fg, 0.65));
                v.window_stroke = edge;
                v.widgets.noninteractive.bg_stroke = edge;
                v.widgets.inactive.bg_stroke = edge;
                v.widgets.hovered.bg_stroke = Stroke::new(1.5, fg);
                v.widgets.active.bg_stroke = Stroke::new(1.5, fg);
                v.widgets.open.bg_stroke = edge;
            }
            if wishes.reduced_motion {
                st.animation_time = 0.0;
                st.scroll_animation = egui::style::ScrollAnimation::none();
            }
            st.spacing.item_spacing = Vec2::new(6.0, 4.0);
            st.spacing.button_padding = if retro {
                Vec2::new(9.0, 4.0)
            } else if beige {
                Vec2::new(8.0, 3.0)
            } else {
                Vec2::new(6.0, 3.0)
            };
            if beige {
                st.spacing.scroll = crate::beige::scroll_style();
            }
            st.spacing.interact_size.y = if retro { 26.0 } else { 24.0 };
            // A little more room inside every pop-up menu.
            st.spacing.menu_margin = egui::Margin::same(8);
            // Aged Beige sets its words a little tighter, as the desktops it remembers did.
            let tight = if beige { 0.5 } else { 0.0 };
            for (ts, size) in [(egui::TextStyle::Body, 13.5 - tight), (egui::TextStyle::Button, 13.5 - tight), (egui::TextStyle::Small, 11.0), (egui::TextStyle::Heading, 18.0 - 2.0 * tight)] {
                if let Some(f) = st.text_styles.get_mut(&ts) {
                    f.size = size * crate::fonts::scale();
                }
            }
            if retro && let Some(f) = st.text_styles.get_mut(&egui::TextStyle::Heading) {
                // Headings in the website's mono, as on its tags.
                f.family = egui::FontFamily::Monospace;
            }
        });
    }
}

/// Aged Beige's surfaces, edges and controls, over whatever the palette gave: the style keeps
/// its own faces and wells and takes only the accent (`beige::accent`). Edges that are frames
/// (controls, windows, menus) ask for bevels; lines that divide stay plain.
fn aged_beige(v: &mut egui::Visuals, accent: Color32, dark: bool) {
    use crate::beige::{self, Bevel};
    let c = beige::colors(dark, beige::accent(accent, dark));
    v.panel_fill = c.face;
    v.window_fill = c.face;
    v.extreme_bg_color = c.well;
    v.faint_bg_color = c.well_alt;
    v.code_bg_color = c.well_alt;
    v.text_edit_bg_color = Some(c.well);
    v.override_text_color = None;
    v.weak_text_color = Some(c.weak);
    v.selection.bg_fill = c.accent;
    v.selection.stroke = Stroke::new(1.0, on(c.accent));
    v.hyperlink_color = if dark { mix(c.accent, Color32::WHITE, 0.2) } else { c.accent };
    v.window_stroke = beige::stroke(Bevel::Window, &c);
    v.window_shadow = egui::Shadow::NONE;
    v.popup_shadow = egui::Shadow::NONE;
    v.window_corner_radius = CornerRadius::ZERO;
    v.menu_corner_radius = CornerRadius::ZERO;
    v.widgets.noninteractive.bg_fill = c.face;
    v.widgets.noninteractive.weak_bg_fill = c.face;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, c.shadow);
    // Check boxes, radio buttons and drop-downs sit in wells; buttons are drawn by `Buttons`.
    for (w, well) in [(&mut v.widgets.inactive, c.well), (&mut v.widgets.hovered, c.well), (&mut v.widgets.active, c.light), (&mut v.widgets.open, c.well)] {
        w.bg_fill = well;
        w.weak_bg_fill = c.face;
        w.bg_stroke = beige::stroke(Bevel::Sunken, &c);
        w.expansion = 0.0;
        w.corner_radius = CornerRadius::ZERO;
    }
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.fg_stroke.color = c.text;
        w.corner_radius = CornerRadius::ZERO;
    }
    // What an app paints under the pointer itself (a row, a tab's close button) is the list's
    // hover: on the face's own color it would not show. Buttons are drawn by `Buttons`.
    v.widgets.hovered.weak_bg_fill = crate::list::hover_fill(v, c.face);
}

/// The surface of a window above the app: `fill` moved toward the text (dark) or white (light)
/// until it stands a clear step above every surface in `below`.
fn raised(fill: Color32, below: [Color32; 2], fg: Color32, dark: bool) -> Color32 {
    let top = below.iter().map(|c| palette::luminance(*c)).fold(0.0, f32::max);
    let (toward, target) = if dark { (fg, top + 0.05) } else { (Color32::WHITE, (top + 0.03).min(0.985)) };
    (0..=30).map(|i| mix(fill, toward, i as f32 / 100.0)).find(|c| palette::luminance(*c) >= target).unwrap_or_else(|| mix(fill, toward, 0.3))
}

/// Secondary text `weak` (see-through: as it shows over the first surface) moved toward the text
/// `fg` as little as it takes to read at 4.5 to 1 on every one of `surfaces`, and never past the
/// text: a scheme whose own text reads under that gets its text. Burrow Bubble's web app makes
/// the same step (`themeOf` in look.js).
fn readable(weak: Color32, surfaces: &[Color32], fg: Color32) -> Color32 {
    let weak = if weak.a() == 255 { weak } else { surfaces.first().map_or(weak, |s| s.blend(weak)) };
    let ok = |c: &Color32| surfaces.iter().all(|s| contrast(*c, *s) >= 4.5);
    (0..=100).map(|i| mix(weak, fg, i as f32 / 100.0)).find(ok).unwrap_or(fg)
}

/// Paint a texture fitted (aspect kept) and centred in `rect`, tinted. One of Rivet's icons is
/// drawn again for the pixels it covers.
pub fn paint_tex(painter: &egui::Painter, tex: &egui::TextureHandle, rect: Rect, tint: Color32) {
    if crate::icon::paint_texture(painter, tex.id(), rect, tint) {
        return;
    }
    let size = tex.size_vec2();
    let scale = (rect.width() / size.x).min(rect.height() / size.y);
    let r = Rect::from_center_size(rect.center(), size * scale);
    painter.image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), tint);
}

/// The tile behind a selected item on a surface `bg`: a light accent tint and an accent edge.
/// In Retro: a solid half-and-half of the surface and the accent, outlined in ink, so it reads
/// as a sticker and never as glass.
pub fn selected_tile(v: &egui::Visuals, bg: Color32) -> (Color32, Stroke) {
    if beige_drawn() {
        return (v.selection.bg_fill, Stroke::NONE);
    }
    if RETRO.load(Ordering::Relaxed) {
        return (mix(bg, v.selection.bg_fill, 0.5), Stroke::new(1.5, retro_strong(v)));
    }
    (mix(bg, v.selection.bg_fill, lit(v, 0.30)), Stroke::new(1.0, v.selection.bg_fill.gamma_multiply(lit(v, 0.65).min(1.0))))
}

/// Retro's hard shadows: the website's ink, or black on dark surfaces, softened when Retro is
/// Calm so a shadow stays in step with the line above it.
pub fn retro_ink(v: &egui::Visuals) -> Color32 {
    if retro() {
        return v.window_shadow.color;
    }
    if v.dark_mode { Color32::BLACK } else { crate::ink::INK }
}

/// Retro's quietest line: round windows, menus, bars and cards, which only hold other things.
pub fn retro_frame(v: &egui::Visuals) -> Color32 {
    v.window_stroke.color
}

/// Retro's line round a control at rest (a button, a field, a switch): at least 3:1 against
/// the surfaces controls sit on, so it still reads as something to press.
pub fn retro_line(v: &egui::Visuals) -> Color32 {
    v.widgets.inactive.bg_stroke.color
}

/// Retro's full ink, from `retro_outline`: round what is chosen, pressed or pointed at.
pub fn retro_strong(v: &egui::Visuals) -> Color32 {
    v.widgets.active.bg_stroke.color
}

/// How much of the ink Calm's lines take, each for light then dark surfaces: frames, controls
/// (the least, raised until it reads) and hard shadows.
const CALM: [[f32; 2]; 3] = [[0.34, 0.3], [0.5, 0.5], [0.6, 0.7]];

/// The color for text and symbols on a fill (an accent button, a status badge, a colored chip,
/// a calendar's event): white, then Retro's ink, then black, the first that reads on it at
/// WCAG AA (4.5 to 1). The one on-color every app uses; the web app's `onFill` matches it.
pub fn on(fill: Color32) -> Color32 {
    palette::on_fill(fill)
}

/// `accent` moved toward `fg` until it reads against `bg` at 4.5 to 1 (WCAG AA for text), so
/// a link, a chosen row's fill or a focus ring stands out with high contrast on.
fn strong_against(accent: Color32, bg: Color32, fg: Color32) -> Color32 {
    (0..=20).map(|i| mix(accent, fg, i as f32 / 20.0)).find(|c| contrast(*c, bg) >= 4.5).unwrap_or(fg)
}

/// How far apart two colors are, as WCAG counts it: 1 (the same) to 21 (black on white).
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let l = |c: Color32| {
        let [r, g, b, _] = c.to_srgba_unmultiplied();
        let [r, g, b] = [r, g, b].map(|x| {
            let x = x as f32 / 255.0;
            if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (a, b) = (l(a), l(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Retro's outline color for text `fg` and `accent`: the text color made more intense, in the
/// accent's hue. On dark surfaces a bright tinted line, on light ones a deep tinted one, so it
/// reads as ink and never as a muted gray. A gray accent gives a gray line.
pub fn retro_outline(fg: Color32, accent: Color32, dark: bool) -> Color32 {
    use egui::ecolor::HsvaGamma;
    let a = HsvaGamma::from(accent);
    let f = HsvaGamma::from(fg);
    let tint = (a.s / 0.4).min(1.0);
    let (s, v) = if dark { (0.45 * tint, f.v.max(0.97)) } else { (0.7 * tint, f.v.min(0.3)) };
    Color32::from(HsvaGamma { h: a.h, s: s.max(f.s), v, a: 1.0 })
}

/// The color for text and symbols on a selected tile, for text that is `fg` anywhere else.
/// Aged Beige's tile is the accent itself, so what sits on it takes the selection's own text
/// color, which reads on it at WCAG AA; the other styles' tiles are a light tint under `fg`.
pub fn selected_text(v: &egui::Visuals, fg: Color32) -> Color32 {
    if beige_drawn() { on(v.selection.bg_fill) } else { fg }
}

/// Secondary text on a selected tile (a size, a hint), for text that is `weak` anywhere else.
pub fn selected_weak(v: &egui::Visuals, weak: Color32) -> Color32 {
    if beige_drawn() { weak_on(v.selection.bg_fill) } else { weak }
}

/// Secondary text on a fill (Aged Beige's accent, a toggle that is on): the text color `on`
/// gives it, a step toward the fill, as far as it still reads at 4.5 to 1.
pub fn weak_on(fill: Color32) -> Color32 {
    let text = on(fill);
    [0.3, 0.2, 0.1].into_iter().map(|t| mix(text, fill, t)).find(|c| contrast(*c, fill) >= 4.5).unwrap_or(text)
}

/// A selected item's tile, painted: `selected_tile`, and in Retro a hard shadow under it. With
/// `full`, Retro fills it with the accent itself, as a sticker. Gives the color for the text and
/// symbols on it.
pub fn paint_selected(p: &egui::Painter, r: Rect, radius: impl Into<CornerRadius>, v: &egui::Visuals, bg: Color32, full: bool) -> Color32 {
    let radius = radius.into();
    let (mut fill, stroke) = selected_tile(v, bg);
    let mut text = selected_text(v, v.strong_text_color());
    if RETRO.load(Ordering::Relaxed) {
        p.rect_filled(r.translate(Vec2::splat(3.0)), radius, retro_ink(v));
        if full {
            fill = v.selection.bg_fill;
            text = crate::ink::on(fill);
        }
    }
    p.rect_filled(r, radius, fill);
    p.rect_stroke(r, radius, stroke, egui::StrokeKind::Inside);
    text
}

/// Whether the theme last applied was Retro, for drawing that has visuals but no context.
static RETRO: AtomicBool = AtomicBool::new(false);

/// Whether the theme last applied was Glass.
static GLASS: AtomicBool = AtomicBool::new(false);

/// Whether the theme last applied was Aged Beige.
static BEIGE: AtomicBool = AtomicBool::new(false);

/// Whether the window is drawn in Aged Beige. Set by `apply`, so drawing code with no context
/// can ask.
pub fn beige_drawn() -> bool {
    BEIGE.load(Ordering::Relaxed)
}

/// How far toward the accent a lit tile goes: further on light glass, whose milky surface
/// takes a faint tint for what shows through.
pub fn lit(v: &egui::Visuals, modern: f32) -> f32 {
    if GLASS.load(Ordering::Relaxed) && !v.dark_mode { modern * 1.6 } else { modern }
}

/// Whether the window is drawn in Glass. Set by `apply`, so drawing code with no context can ask.
pub fn glass_drawn() -> bool {
    GLASS.load(Ordering::Relaxed)
}

/// Whether the window is drawn Retro. Set by `apply`, so drawing code with no context can ask.
pub fn retro() -> bool {
    RETRO.load(Ordering::Relaxed)
}

/// The class of a button that is the main thing to do ([`crate::widgets::primary`]). In Retro
/// it is filled in the accent here, so it lightens under the pointer and darkens when pressed.
pub const PRIMARY: &str = "rivet::button::primary";

/// The class of a button, or of a ui holding buttons, that stays flat until it is pointed at
/// ([`crate::widgets::quiet`]): a "…" menu, a row of tool buttons.
pub const QUIET: &str = "rivet::button::quiet";

/// How far a Retro button stands off its hard shadow, in points.
pub const RETRO_BUTTON_LIFT: i8 = 3;

/// Buttons as egui draws them, and in Retro as the website's stickers: an ink edge and a hard
/// shadow that the button sinks into, halfway under the pointer and all the way when pressed,
/// in the same room so nothing beside it moves. In every style, a button that does something
/// that matters glows under the pointer (`glow`). Quiet buttons (and those egui hides at rest)
/// stay flat, with a tint under the pointer. Buttons a ui draws without an edge (a menu bar)
/// and chosen ones (tabs, toggles) are left as they are.
struct Buttons;

impl egui::theme::StyleProvider<egui::widget_style::ButtonStyle> for Buttons {
    fn style(&mut self, args: &egui::widget_style::StyleArgs<'_>) -> egui::widget_style::ButtonStyle {
        use egui::class::HasClasses as _;
        use egui::widget_style::{StyleArgs, WidgetState as W};
        let default = |a: &StyleArgs<'_>| egui::theme::StyleProvider::<egui::widget_style::ButtonStyle>::style(&mut egui::theme::DefaultStyle, a);
        match crate::style::of(args.ctx) {
            crate::style::Style::Retro => {}
            crate::style::Style::Glass => return glowing(crate::glass::button(args), args, false),
            crate::style::Style::Beige => return glowing(beige_button(args), args, true),
            crate::style::Style::Modern => return glowing(default(args), args, true),
        }
        // egui counts a focused button as pressed; only a held pointer presses one here.
        let focus = args.state == W::Active && !args.ctx.input(|i| i.pointer.any_down());
        let state = if focus { W::Inactive } else { args.state };
        let at = StyleArgs { state, ..*args };
        let mut s = default(&at);
        let classes = args.classes;
        let selected = classes.has_class(&egui::Button::CLASS_SELECTED);
        let hides = classes.has_class(&egui::Button::CLASS_HIDE_FRAME_WHEN_INACTIVE);
        let edged = default(&StyleArgs { state: W::Inactive, ..*args }).atom_layout.frame.stroke.width > 0.0;
        if selected || !(edged || hides) {
            return if focus { default(args) } else { s };
        }
        let v = &args.style.visuals;
        let accent = v.selection.bg_fill;
        let pad: egui::Margin = args.style.spacing.button_padding.into();
        let primary = args.has_class(PRIMARY);
        let f = &mut s.atom_layout.frame;
        let ring = Stroke::new(2.0, if primary { retro_strong(v) } else { accent });
        if hides || args.has_class(QUIET) {
            f.fill = match state {
                W::Hovered => mix(v.panel_fill, accent, 0.22),
                W::Active => mix(v.panel_fill, accent, 0.45),
                _ => Color32::TRANSPARENT,
            };
            f.stroke = if focus { ring } else { Stroke::NONE };
            f.shadow = egui::Shadow::NONE;
            if let Some(halo) = crate::glow::halo(args) {
                f.shadow = halo;
                f.fill = crate::glow::solid(args, f.fill);
            }
            f.corner_radius = CornerRadius::same(r_button_in(crate::style::Style::Retro));
            f.inner_margin = pad - egui::Margin::same(f.stroke.width.round() as i8);
            return s;
        }
        let lift = RETRO_BUTTON_LIFT;
        let sunk = match state {
            W::Hovered => lift / 2,
            W::Active => lift,
            _ => 0,
        };
        f.fill = match (primary, state) {
            (true, W::Hovered) => mix(accent, Color32::WHITE, if v.dark_mode { 0.12 } else { 0.1 }),
            (true, W::Active) => mix(accent, Color32::BLACK, 0.12),
            (true, _) => accent,
            (false, W::Hovered) => mix(v.panel_fill, accent, 0.25),
            (false, W::Active) => mix(v.panel_fill, accent, 0.45),
            (false, _) => v.widgets.inactive.weak_bg_fill,
        };
        // A see-through fill (an outlined danger button) would show the hard shadow through it.
        f.fill = crate::glow::solid(args, f.fill);
        f.stroke = if focus { Stroke::new(ring.width, ring.color) } else { Stroke::new(1.5, retro_strong(v)) };
        f.corner_radius = CornerRadius::same(r_button_in(crate::style::Style::Retro));
        f.inner_margin = pad - egui::Margin::same(f.stroke.width.round() as i8);
        f.outer_margin = egui::Margin { left: sunk, top: sunk, right: lift - sunk, bottom: lift - sunk };
        f.shadow = egui::Shadow { offset: [lift - sunk; 2], blur: 0, spread: 0, color: v.window_shadow.color };
        if primary {
            s.atom_layout.text_style.color = on(f.fill);
        }
        // The hard shadow keeps the frame's shadow, so the glow goes under the button.
        if let Some(halo) = crate::glow::halo(args) {
            crate::glow::paint_behind(args.ctx, halo, f.corner_radius, f.outer_margin);
        }
        s
    }
}

/// Aged Beige's buttons: square, raised on the face, pressed in while held (their words move
/// down and right a pixel), the main one inside a dark line. Buttons that stay flat until
/// pointed at rise a pixel under the pointer, and in a menu light up in the accent. Chosen
/// ones (a toggle that is on) stay pressed in, filled in the accent.
fn beige_button(args: &egui::widget_style::StyleArgs<'_>) -> egui::widget_style::ButtonStyle {
    use crate::beige::{self, Bevel};
    use egui::class::HasClasses as _;
    use egui::widget_style::{StyleArgs, WidgetState as W};
    let focus = args.state == W::Active && !args.ctx.input(|i| i.pointer.any_down());
    let state = if focus { W::Inactive } else { args.state };
    let at = StyleArgs { state, ..*args };
    let mut s = egui::theme::StyleProvider::<egui::widget_style::ButtonStyle>::style(&mut egui::theme::DefaultStyle, &at);
    let v = &args.style.visuals;
    let c = beige::of(v);
    let selected = args.classes.has_class(&egui::Button::CLASS_SELECTED);
    let hides = args.classes.has_class(&egui::Button::CLASS_HIDE_FRAME_WHEN_INACTIVE);
    let edged = egui::theme::StyleProvider::<egui::widget_style::ButtonStyle>::style(&mut egui::theme::DefaultStyle, &StyleArgs { state: W::Inactive, ..*args }).atom_layout.frame.stroke.width > 0.0;
    let primary = args.has_class(PRIMARY);
    let menu = args.stack.iter().any(|u| matches!(u.kind(), Some(egui::UiKind::Menu | egui::UiKind::Popup)));
    let pad: egui::Margin = args.style.spacing.button_padding.into();
    let f = &mut s.atom_layout.frame;
    f.corner_radius = CornerRadius::ZERO;
    f.shadow = egui::Shadow::NONE;
    let (fill, bevel) = if selected {
        // Held in, in the accent, as a chosen item is.
        s.atom_layout.text_style.color = on(c.accent);
        (c.accent, Some(Bevel::Pressed))
    } else if hides || args.has_class(QUIET) || !edged {
        match (menu, state) {
            (true, W::Hovered | W::Active) => {
                s.atom_layout.text_style.color = on(c.accent);
                (c.accent, None)
            }
            (false, W::Hovered) => (c.face, Some(Bevel::Thin)),
            (false, W::Active) => (c.face, Some(Bevel::ThinSunken)),
            _ => (Color32::TRANSPARENT, None),
        }
    } else {
        let down = state == W::Active;
        let bevel = if down {
            Bevel::Pressed
        } else if primary || focus {
            Bevel::Default
        } else {
            Bevel::Raised
        };
        let fill = if primary { if down { mix(c.accent, Color32::BLACK, 0.15) } else { c.accent } } else { c.face };
        s.atom_layout.text_style.color = if primary { on(fill) } else { c.text };
        (fill, Some(bevel))
    };
    f.fill = fill;
    f.stroke = bevel.map_or(Stroke::NONE, |b| beige::stroke(b, &c));
    let w = f.stroke.width.round() as i8;
    f.inner_margin = pad - egui::Margin::same(w);
    if matches!(bevel, Some(Bevel::Pressed | Bevel::ThinSunken)) {
        // Pressed in: the words move with it.
        f.inner_margin.left += 1;
        f.inner_margin.top += 1;
        f.inner_margin.right -= 1;
        f.inner_margin.bottom -= 1;
    }
    s
}

/// `s` with the glow under the pointer for a button that does something that matters
/// ([`crate::glow`]), in its frame's shadow. With `solid`, a see-through button is made solid
/// so the glow stays outside it; Glass's buttons stay clear, as its own halo already does.
fn glowing(mut s: egui::widget_style::ButtonStyle, args: &egui::widget_style::StyleArgs<'_>, solid: bool) -> egui::widget_style::ButtonStyle {
    if let Some(halo) = crate::glow::halo(args) {
        let f = &mut s.atom_layout.frame;
        f.shadow = halo;
        if solid {
            f.fill = crate::glow::solid(args, f.fill);
        }
    }
    s
}

/// Text fields as egui draws them, plus an outline when the look gives them none (Modern).
/// Without it a field is a fill a few shades off the surface under it, which disappears on
/// white pop-ups in light schemes and on the content surface in dark ones.
///
/// A field's corners are at most a card's (`r_md`): a one-line field in Glass is still a
/// capsule, while a box of several lines is a rounded rectangle, not an ellipse.
struct Fields;

impl egui::theme::StyleProvider<egui::widget_style::TextEditStyle> for Fields {
    fn style(&mut self, args: &egui::widget_style::StyleArgs<'_>) -> egui::widget_style::TextEditStyle {
        let mut s = egui::theme::StyleProvider::<egui::widget_style::TextEditStyle>::style(&mut egui::theme::DefaultStyle, args);
        let frame = &mut s.atom_layout.frame;
        let style = crate::style::of(args.ctx);
        frame.corner_radius = field_corners(frame.corner_radius, style);
        if style == crate::style::Style::Beige && frame.fill != Color32::TRANSPARENT {
            // Sunk into the face, two pixels deep, with no shift on focus.
            let c = crate::beige::of(&args.style.visuals);
            let old = frame.stroke.width.round() as i8;
            frame.stroke = crate::beige::stroke(crate::beige::Bevel::Sunken, &c);
            frame.fill = c.well;
            frame.corner_radius = CornerRadius::ZERO;
            frame.inner_margin = frame.inner_margin - egui::Margin::same(2 - old);
            return s;
        }
        if style == crate::style::Style::Glass && frame.fill != Color32::TRANSPARENT {
            crate::glass::field(&mut s, args);
            return s;
        }
        if frame.stroke.width > 0.0 || frame.fill == Color32::TRANSPARENT {
            return s;
        }
        let v = &args.style.visuals;
        let t = if args.state == egui::widget_style::WidgetState::Hovered { 0.32 } else { 0.2 };
        frame.stroke = Stroke::new(1.0, mix(v.window_fill, v.text_color(), t));
        // The focus outline is drawn inside the margin, so this one is too: no shift on focus.
        frame.inner_margin = frame.inner_margin - egui::Margin::same(1);
        s
    }
}

/// A text field's corners: the widgets' own, held to a card's radius.
fn field_corners(c: CornerRadius, style: crate::style::Style) -> CornerRadius {
    let most = r_md_in(style);
    CornerRadius { nw: c.nw.min(most), ne: c.ne.min(most), sw: c.sw.min(most), se: c.se.min(most) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::{Strength, Style};

    #[test]
    fn colors_fade_from_one_theme_to_the_other() {
        let (dark, light) = (egui::Visuals::dark(), egui::Visuals::light());
        assert_eq!(mix_visuals(&dark, &light, 1.0), light);
        let start = mix_visuals(&dark, &light, 0.0);
        assert_eq!((start.window_fill, start.widgets.inactive.bg_fill, start.selection.bg_fill), (dark.window_fill, dark.widgets.inactive.bg_fill, dark.selection.bg_fill));
        let half = mix_visuals(&dark, &light, 0.5);
        assert!(half.window_fill.r() > dark.window_fill.r() && half.window_fill.r() < light.window_fill.r());
    }

    #[test]
    fn a_tall_field_is_never_an_ellipse() {
        // Glass's controls are capsules (a radius of 255); a field keeps at most a card's corners.
        assert_eq!(field_corners(CornerRadius::same(u8::MAX), Style::Glass), CornerRadius::same(r_md_in(Style::Glass)));
        assert_eq!(field_corners(CornerRadius::same(4), Style::Glass), CornerRadius::same(4));
    }

    fn visuals(dark: bool, accent: Color32, pal: Option<&Palette>, style: Style, strength: Strength) -> egui::Visuals {
        let ctx = egui::Context::default();
        apply_at(&ctx, &Look { mode: if dark { Mode::Dark } else { Mode::Light }, accent, palette: pal, terminal: false, style }, strength, Wishes::default());
        ctx.style_of(if dark { egui::Theme::Dark } else { egui::Theme::Light }).visuals.clone()
    }

    /// Every accent on the usual surfaces, and every scheme as a desktop palette.
    fn looks() -> Vec<(bool, Color32, Option<Palette>)> {
        let own = ACCENTS.iter().flat_map(|(c, _)| [true, false].map(|dark| (dark, Color32::from_rgb(c[0], c[1], c[2]), None)));
        let schemes = crate::schemes::SCHEMES.iter().filter_map(|s| palette::from_css(&s.palette_css())).map(|p| (p.is_dark(), p.accent.unwrap_or(Color32::GRAY), Some(p)));
        own.chain(schemes).collect()
    }

    #[test]
    fn what_an_app_paints_under_the_pointer_shows_in_every_style() {
        for style in Style::ALL {
            for (dark, accent, pal) in looks() {
                let v = visuals(dark, accent, pal.as_ref(), style, Strength::Calm);
                let hover = v.widgets.hovered.weak_bg_fill;
                assert!(hover != v.panel_fill && hover != v.window_fill, "{style:?} {accent:?} dark={dark}: a hover in the surface's own color");
                if style == Style::Beige {
                    assert_eq!(hover, crate::list::hover_fill(&v, v.panel_fill), "Aged Beige's hover is the list's");
                }
            }
        }
    }

    #[test]
    fn calm_retro_is_layered_and_its_controls_still_read() {
        for (dark, accent, pal) in looks() {
            let v = visuals(dark, accent, pal.as_ref(), Style::Retro, Strength::Calm);
            let (frame, line, strong) = (retro_frame(&v), retro_line(&v), retro_strong(&v));
            assert_eq!(strong, retro_outline(v.text_color(), accent, dark));
            let bg = v.panel_fill;
            // Quietest to strongest: frames, controls at rest, then the full ink.
            assert!(contrast(frame, bg) < contrast(line, bg), "{accent:?} dark={dark}: a frame is quieter than a control");
            assert!(contrast(line, bg) <= contrast(strong, bg), "{accent:?} dark={dark}: a control is no louder than the ink");
            for under in [v.panel_fill, v.extreme_bg_color, v.window_fill, v.faint_bg_color, v.widgets.inactive.weak_bg_fill] {
                assert!(contrast(line, under) >= 3.0, "{accent:?} dark={dark}: a control's line on {under:?} is {}", contrast(line, under));
            }
            assert_eq!(v.widgets.hovered.bg_stroke.color, strong);
            assert_eq!(v.window_stroke.color, frame);
        }
    }

    #[test]
    fn loud_retro_is_the_full_ink_everywhere() {
        for (dark, accent, pal) in looks() {
            let v = visuals(dark, accent, pal.as_ref(), Style::Retro, Strength::Loud);
            let ink = retro_outline(v.text_color(), accent, dark);
            assert_eq!([retro_frame(&v), retro_line(&v), retro_strong(&v)], [ink; 3]);
            assert_eq!(v.window_shadow.color, if dark { Color32::BLACK } else { crate::ink::INK });
        }
    }

    #[test]
    fn on_reads_on_any_fill() {
        let mut fills: Vec<Color32> = ACCENTS.iter().map(|(c, _)| Color32::from_rgb(c[0], c[1], c[2])).collect();
        let s = StatusColors::from_theme(Color32::from_rgb(0xd5, 0x3f, 0x8c));
        fills.extend([s.info, s.danger, s.warning, s.success]);
        fills.extend((0..=255).step_by(15).flat_map(|g| [Color32::from_gray(g), Color32::from_rgb(g, 255 - g, 128)]));
        for fill in fills {
            assert!(contrast(on(fill), fill) >= 4.5, "{fill:?}: {:?} reads at {}", on(fill), contrast(on(fill), fill));
        }
        assert_eq!(on(Color32::from_rgb(0x1e, 0x13, 0x1a)), Color32::WHITE);
        assert_ne!(on(Color32::from_rgb(0xff, 0xf5, 0xd0)), Color32::WHITE);
    }

    /// Palettes as matugen makes them from a wallpaper (Material's tonal spot, through
    /// `MATUGEN_TEMPLATE`): for a blue, an orange and a teal wallpaper, dark and light. Each is
    /// primary, on primary, surface, its container, low and high, and on surface.
    fn from_wallpapers() -> Vec<Palette> {
        let schemes: [[&str; 7]; 6] = [
            ["#b6c6ee", "#304060", "#0d0e12", "#171a1f", "#111318", "#1d2026", "#e3e5f0"],
            ["#495f8b", "#f9f8ff", "#faf9fe", "#ededf6", "#f3f3fa", "#e7e7f1", "#2f323a"],
            ["#f6b998", "#5f361d", "#130d09", "#211712", "#1a120d", "#281d17", "#f8e1d6"],
            ["#89512f", "#fff7f5", "#fff8f6", "#feeae1", "#fff1eb", "#f9e4da", "#3d3028"],
            ["#9bd0cf", "#0c4848", "#0a0f0f", "#131b1b", "#0e1514", "#192121", "#dce8e7"],
            ["#1b6969", "#e0fffe", "#f6faf9", "#e7f0ef", "#eef5f4", "#e1eae9", "#2a3434"],
        ];
        schemes
            .iter()
            .map(|[primary, on_primary, surface, container, low, high, on_surface]| {
                let css = format!(
                    "@define-color accent_bg_color {primary}; @define-color accent_fg_color {on_primary}; @define-color window_bg_color {container}; @define-color window_fg_color {on_surface}; @define-color headerbar_bg_color {container}; @define-color sidebar_bg_color {low}; @define-color view_bg_color {surface}; @define-color view_fg_color {on_surface}; @define-color popover_bg_color {high};"
                );
                palette::from_css(&css).expect("a wallpaper palette")
            })
            .collect()
    }

    #[test]
    fn modern_secondary_text_reads_on_every_surface() {
        let blue = Color32::from_rgb(ACCENTS[0].0[0], ACCENTS[0].0[1], ACCENTS[0].0[2]);
        let mut cases: Vec<(bool, Color32, Option<Palette>)> = Vec::new();
        for dark in [true, false] {
            // The default accent with no palette, with the app's own colors, and on every surface.
            cases.push((dark, blue, None));
            let scale: Vec<Option<[u8; 3]>> = if dark { SURFACES_DARK.iter().map(|s| s.0).collect() } else { SURFACES_LIGHT.iter().map(|s| s.0).collect() };
            for chosen in scale {
                for tint in [false, true] {
                    let surface = palette::surface(blue, chosen.map(|[r, g, b]| Color32::from_rgb(r, g, b)), tint, dark);
                    cases.push((dark, blue, palette::from_css(&palette::own_css(dark, blue, surface))));
                }
            }
        }
        cases.extend(from_wallpapers().into_iter().map(|p| (p.is_dark(), p.accent.unwrap_or(blue), Some(p))));
        assert!(cases.iter().any(|c| c.0) && cases.iter().any(|c| !c.0));
        // The built-in schemes too, but a scheme whose own text reads under 4.5 to 1 (Solarized's)
        // can only give its secondary text that much.
        let count = cases.len();
        for (i, (dark, accent, pal)) in cases.into_iter().chain(looks()).enumerate() {
            let v = visuals(dark, accent, pal.as_ref(), Style::Modern, Strength::Calm);
            let (weak, text) = (v.weak_text_color(), v.text_color());
            assert_eq!(weak.a(), 255);
            let surfaces = [("base", v.extreme_bg_color), ("card", v.faint_bg_color), ("panel", v.panel_fill), ("popup", v.window_fill)];
            let want = i < count || surfaces.iter().all(|(_, s)| contrast(text, *s) >= 4.5);
            for (name, under) in surfaces {
                let c = contrast(weak, under);
                assert!(!want || c >= 4.5, "{accent:?} dark={dark} {:?}: secondary text on the {name} reads at {c}", pal.as_ref().and_then(|p| p.view_bg));
                assert!(c <= contrast(text, under), "{accent:?} dark={dark}: secondary text is no louder than the text on the {name}");
            }
            assert!(weak != text || !want, "{accent:?} dark={dark}: secondary text is quieter than the text");
        }
    }

    #[test]
    fn retro_buttons_stand_on_a_hard_shadow_and_quiet_ones_stay_flat() {
        use egui::class::HasClasses as _;
        use egui::widget_style::ButtonStyle;
        let accent = Color32::from_rgb(ACCENTS[0].0[0], ACCENTS[0].0[1], ACCENTS[0].0[2]);
        for (style, dark) in [(Style::Retro, true), (Style::Retro, false), (Style::Modern, true)] {
            let ctx = egui::Context::default();
            apply_at(&ctx, &Look { mode: if dark { Mode::Dark } else { Mode::Light }, accent, palette: None, terminal: false, style }, Strength::Calm, Wishes::default());
            let mut out = ctx.run_ui(Default::default(), |ui| {
                let none = egui::class::Classes::default();
                let plain: ButtonStyle = ui.widget_style(ui.next_auto_id(), &none);
                let primary: ButtonStyle = ui.widget_style(ui.next_auto_id(), &egui::class::Classes::default().with_class(PRIMARY));
                let quiet: ButtonStyle = ui.scope_builder(egui::UiBuilder::new().with_class(QUIET), |ui| ui.widget_style(ui.next_auto_id(), &none)).inner;
                let v = ui.visuals().clone();
                if style == Style::Modern {
                    assert_eq!(plain.atom_layout.frame.shadow, egui::Shadow::NONE, "Modern buttons stay as egui draws them");
                    return;
                }
                let lift = RETRO_BUTTON_LIFT;
                for s in [&plain, &primary] {
                    let f = &s.atom_layout.frame;
                    assert_eq!(f.shadow, egui::Shadow { offset: [lift; 2], blur: 0, spread: 0, color: v.window_shadow.color }, "dark={dark}");
                    assert_eq!(f.outer_margin, egui::Margin { left: 0, top: 0, right: lift, bottom: lift }, "the shadow's room is kept, so a press moves nothing beside it");
                    assert_eq!(f.stroke, Stroke::new(1.5, retro_strong(&v)));
                }
                assert_eq!(primary.atom_layout.frame.fill, v.selection.bg_fill);
                assert!(contrast(primary.atom_layout.text_style.color, v.selection.bg_fill) >= 4.5);
                let q = &quiet.atom_layout.frame;
                assert_eq!((q.fill, q.stroke, q.shadow), (Color32::TRANSPARENT, Stroke::NONE, egui::Shadow::NONE), "a quiet button is flat at rest");
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn modern_never_looks_at_retros_strength() {
        for (dark, accent, pal) in looks() {
            assert_eq!(visuals(dark, accent, pal.as_ref(), Style::Modern, Strength::Calm), visuals(dark, accent, pal.as_ref(), Style::Modern, Strength::Loud));
        }
    }
}
