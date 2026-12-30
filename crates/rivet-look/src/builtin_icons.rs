//! Rivet's own icon set: small SVG templates recolored from the desktop palette
//! (matugen / GTK colors / the chosen accent). All vector, so recoloring is just
//! string substitution + one rasterisation per size, cached by the icon theme.
//!
//! Two kinds:
//! * full-color icons (folders, files, drives, places) — 48×48, filled from the palette;
//! * symbolic UI icons (toolbar, window buttons) — 24×24 white strokes, tinted at draw time.

use eframe::egui::Color32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BuiltinColors {
    pub accent: Color32,
    pub bg: Color32,
    pub fg: Color32,
    pub dark: bool,
}

impl BuiltinColors {
    /// Rivet's icons in this accent, on these visuals' colors.
    pub fn new(accent: Color32, v: &eframe::egui::Visuals) -> Self {
        BuiltinColors { accent, bg: v.extreme_bg_color, fg: v.text_color(), dark: v.dark_mode }
    }
}

// ---------------------------------------------------------------- color maths

fn hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    crate::palette::mix(a, b, t)
}

pub(crate) fn to_hsv(c: Color32) -> (f32, f32, f32) {
    let (r, g, b) = (c.r() as f32 / 255.0, c.g() as f32 / 255.0, c.b() as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let s = if max == 0.0 { 0.0 } else { d / max };
    (h, s, max)
}

pub(crate) fn from_hsv(h: f32, s: f32, v: f32) -> Color32 {
    let h = h.rem_euclid(360.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let f = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(f(r), f(g), f(b))
}

/// A sibling color: the accent's hue turned by `deg`, kept vivid enough to read.
pub fn hue(accent: Color32, deg: f32) -> Color32 {
    let (h, s, v) = to_hsv(accent);
    from_hsv(h + deg, s.clamp(0.42, 0.8), v.clamp(0.62, 0.86))
}

/// Material-style secondary: the accent's hue, much calmer.
pub fn derive_secondary(accent: Color32) -> Color32 {
    let (h, s, v) = to_hsv(accent);
    from_hsv(h, (s * 0.45).clamp(0.12, 0.4), v.clamp(0.55, 0.85))
}

/// Material-style tertiary: a neighbouring hue with similar strength.
pub fn derive_tertiary(accent: Color32) -> Color32 {
    let (h, s, v) = to_hsv(accent);
    from_hsv(h + 60.0, (s * 0.8).clamp(0.3, 0.7), v.clamp(0.6, 0.85))
}

fn darken(c: Color32, t: f32) -> Color32 {
    mix(c, Color32::BLACK, t)
}

// ---------------------------------------------------------------- lookup

/// Which built-in icon (if any) answers this freedesktop icon name.
/// Returns (key, symbolic).
pub fn lookup(name: &str) -> Option<(&'static str, bool)> {
    if let Some(base) = name.strip_suffix("-symbolic") {
        let k = match base {
            "go-previous" => "s:back",
            "go-next" => "s:forward",
            "go-up" => "s:up",
            "view-refresh" => "s:reload",
            "user-home" | "go-home" => "s:home",
            "computer" => "s:computer",
            "drive-harddisk" => "s:drive",
            "document-edit" | "edit" | "text-editor" => "s:edit",
            "edit-find" | "system-search" => "s:search",
            "view-grid" | "view-app-grid" => "s:grid",
            "rivet-launcher" => "s:launcher",
            "view-list" | "format-list-bulleted" | "rivet-list-bulleted" => "s:list",
            "format-list-numbered" | "rivet-list-numbered" => "s:list-numbered",
            "format-text-blockquote" | "rivet-quote" => "s:quote",
            "view-compact" | "view-more-horizontal" => "s:compact",
            "folder-new" => "s:folder-new",
            "tab-new" | "list-add" => "s:add",
            "utilities-terminal" | "terminal" => "s:terminal",
            "view-reveal" | "view-visible" | "eye-open" => "s:eye",
            "user-trash" => "s:trash",
            "document-properties" | "dialog-information" | "help-about" => "s:info",
            "bookmark-new" | "starred" | "user-bookmarks" => "s:star",
            "rivet-provider-claude" => "s:provider-claude",
            "rivet-provider-codex" => "s:provider-codex",
            "rivet-provider-grok" => "s:provider-grok",
            "rivet-provider-opencode" => "s:provider-opencode",
            "object-select" | "rivet-check" => "s:check",
            "sidebar-show" | "view-sidebar" | "view-dual" | "view-left-pane" => "s:sidebar",
            "view-list-tree" => "s:tree",
            "media-eject" => "s:eject",
            "window-minimize" => "s:min",
            "window-maximize" => "s:max",
            "window-restore" => "s:restore",
            "window-close" => "s:close",
            "open-menu" | "application-menu" | "view-more" => "s:menu",
            "folder" => "s:folder",
            "network-workgroup" | "network-server" => "s:network",
            "document-open-recent" => "s:recent",
            "tag" | "tag-new" => "s:tag",
            "preferences-system" | "emblem-system" | "settings" => "s:settings",
            "rivet-sliders" => "s:sliders",
            "document-new" | "note-new" => "s:note-new",
            "insert-link" | "link" => "s:link",
            "rivet-link-add" | "insert-link-add" => "s:link-add",
            "sidebar-show-right" | "view-right-pane" => "s:sidebar-right",
            "vault" => "s:vault",
            "rivet-board" | "view-columns" => "s:board",
            "rivet-columns" | "view-column" => "s:columns",
            "rivet-full-width" | "format-justify-fill" => "s:width-full",
            "rivet-centered" | "format-justify-center" => "s:width-center",
            "rivet-live" | "live-mode" => "s:bolt",
            "rivet-graph" => "s:graph",
            "rivet-source" | "text-x-script" | "code-context" => "s:code",
            "document-open" | "rivet-open" => "s:open",
            "view-sort-ascending" | "view-sort-descending" | "rivet-sort" => "s:sort",
            "rivet-extract" | "archive-extract" | "extract-archive" => "s:extract",
            "rivet-extract-selected" => "s:extract-selected",
            "rivet-archive-new" | "archive-new" => "s:archive-new",
            "rivet-archive-add" | "archive-insert" => "s:archive-add",
            // Settings pages and quick settings.
            "avatar-default" | "system-users" | "rivet-user" => "s:user",
            "rivet-accounts" | "goa-panel" => "s:account-add",
            "rivet-burrow-bubble" => "s:cloud",
            "preferences-desktop-wallpaper" | "rivet-wallpaper" => "s:wallpaper",
            "preferences-desktop-appearance" | "rivet-appearance" => "s:appearance",
            "preferences-desktop-theme" | "rivet-themed-apps" => "s:themed-apps",
            "network-wireless" | "rivet-wifi" => "s:wifi",
            "bluetooth" | "bluetooth-active" | "rivet-bluetooth" => "s:bluetooth",
            "network-vpn" | "rivet-vpn" => "s:vpn",
            "audio-volume-high" | "audio-speakers" | "rivet-sound" => "s:sound",
            "printer" | "rivet-printers" => "s:printer",
            "rivet-panel" => "s:panel",
            "rivet-dock" => "s:dock",
            "rivet-widgets" => "s:widgets",
            "rivet-overview" => "s:overview",
            "rivet-keyboard" => "s:keyboard",
            "rivet-mouse" => "s:mouse",
            "rivet-touchpad" => "s:touchpad",
            "rivet-stylus" => "s:stylus",
            "preferences-system-notifications" | "rivet-notifications" => "s:bell",
            "notifications-disabled" | "rivet-dnd" => "s:bell-off",
            "video-display" | "rivet-displays" => "s:displays",
            "system-lock-screen" | "rivet-lock" => "s:lock",
            "dialog-password" | "rivet-passwords" => "s:key",
            "preferences-desktop-accessibility" | "rivet-accessibility" => "s:accessibility",
            "edit-paste" | "rivet-clipboard" => "s:clipboard",
            "preferences-desktop-default-applications" | "rivet-default-apps" => "s:default-apps",
            "preferences-system-privacy" | "rivet-privacy" => "s:privacy",
            "application-x-addon" | "rivet-plugins" => "s:plugin",
            "rivet-softcore" => "s:softcore",
            "rivet-sign-in" => "s:sign-in",
            "rivet-update" | "software-update-available" => "s:update",
            "weather-clear-night" | "night-light" | "rivet-night-light" => "s:moon",
            "rivet-keep-awake" => "s:cup",
            "power-profile-balanced" | "rivet-power-profile" => "s:bolt",
            "rivet-dark-style" => "s:contrast",
            // Mail.
            "mail-unread" | "mail-message" => "s:mail",
            "mail-inbox" | "rivet-inbox" => "s:inbox",
            "mail-send" | "mail-sent" | "rivet-send" => "s:send",
            "mail-reply-sender" | "rivet-reply" => "s:reply",
            "mail-reply-all" | "rivet-reply-all" => "s:reply-all",
            "mail-forward" | "rivet-forward" => "s:mail-forward",
            "mail-archive" | "rivet-archive" => "s:archive",
            "mail-attachment" | "rivet-attach" => "s:attach",
            "mail-mark-important" | "flag" | "rivet-flag" => "s:flag",
            "mail-drafts" | "rivet-drafts" => "s:draft",
            "mail-mark-junk" | "rivet-junk" => "s:junk",
            "mail-message-new" | "rivet-compose" => "s:compose",
            "rivet-pop-out" | "window-pop-out" => "s:pop-out",
            "rivet-pop-in" | "window-pop-in" => "s:pop-in",
            // Riveting's views and its usage meter.
            "rivet-chat" | "chat" | "user-available" => "s:chat",
            "rivet-memory" | "accessories-dictionary" => "s:memory",
            "rivet-routines" | "alarm" => "s:routines",
            "rivet-usage" | "power-meter" => "s:gauge",
            // Rivet Calendar's toolbar: Today, and the arrow after a choice.
            "x-office-calendar" | "rivet-today" => "s:today",
            "pan-down" | "rivet-chevron-down" => "s:chevron-down",
            _ => return None,
        };
        return Some((k, true));
    }
    let k = match name {
        "folder" | "inode-directory" | "folder-open" | "system-file-manager" | "org.gnome.Nautilus" => "folder",
        "user-home" => "folder-home",
        "user-desktop" => "folder-desktop",
        "folder-documents" => "folder-documents",
        "folder-download" => "folder-download",
        "folder-music" => "folder-music",
        "folder-pictures" => "folder-pictures",
        "folder-videos" => "folder-videos",
        "folder-templates" => "folder-templates",
        "folder-publicshare" => "folder-public",
        "folder-remote" | "network-workgroup" | "network-server" => "network",
        "document-open-recent" | "folder-recent" => "recent",
        "user-trash" => "trash",
        "user-trash-full" => "trash-full",
        "drive-removable-media" | "media-removable" => "usb",
        "emblem-symbolic-link" | "emblem-shared" => "emblem-link",
        "emblem-unreadable" | "unknown" | "application-x-generic" | "application-octet-stream" => "file-unknown",
        "package-x-generic" => "file-archive",
        "application-x-executable" | "application-x-sharedlib" | "application-x-pie-executable" => "file-exec",
        "application-pdf" => "file-pdf",
        "text-csv" => "file-sheet",
        "text-x-generic" | "text-plain" | "application-x-zerosize" | "text-x-readme" => "file-text",
        "text-rust" | "text-x-rust" | "text-markdown" | "application-toml" | "application-x-yaml" => "file-code",
        "text-html" | "text-css" | "application-json" | "application-xml" | "application-javascript" | "application-x-shellscript" => "file-code",
        n if n.starts_with("drive-harddisk") => "drive",
        n if n.starts_with("image-") => "file-image",
        n if n.starts_with("audio-") => "file-audio",
        n if n.starts_with("video-") => "file-video",
        n if n.starts_with("font-") || n.contains("font") => "file-font",
        n if n.contains("spreadsheet") || n.contains("ms-excel") => "file-sheet",
        n if n.contains("presentation") || n.contains("powerpoint") => "file-slides",
        n if n.contains("compressed") || n.contains("zip") || n.contains("-tar") || n.contains("archive") || n.contains("rar") || n.contains("7z") => "file-archive",
        n if n.contains("document") || n.contains("msword") || n.contains("opendocument.text") || n.contains("rtf") => "file-doc",
        n if n.starts_with("text-x-") || n.contains("script") => "file-code",
        n if n.starts_with("text-") => "file-text",
        _ => return None,
    };
    Some((k, false))
}

// ---------------------------------------------------------------- SVGs

const SVG48: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48">"##;
const SVG24: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"##;

fn folder(c: &BuiltinColors, emblem: &str) -> String {
    let front = mix(c.accent, c.bg, 0.08);
    let back = darken(c.accent, 0.28);
    let glyph = darken(c.accent, 0.55);
    let emblem = emblem.replace("G", &hex(glyph));
    format!(
        r##"{SVG48}<path d="M5 13a4 4 0 0 1 4-4h10.3a3 3 0 0 1 2.1.9L24 12.5h15a4 4 0 0 1 4 4V20H5z" fill="{b}"/><rect x="5" y="16" width="38" height="26" rx="4" fill="{f}"/><rect x="5" y="16" width="38" height="2.5" rx="1.2" fill="#fff" fill-opacity="0.22"/>{emblem}</svg>"##,
        b = hex(back),
        f = hex(front),
    )
}

const STROKE_G: &str = r##"fill="none" stroke="G" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round""##;

fn folder_emblem(key: &str) -> String {
    let s = STROKE_G;
    match key {
        "folder-home" => format!(r##"<path d="M18 30l6-5.5 6 5.5M20 28.5V35h8v-6.5" {s}/>"##),
        "folder-desktop" => format!(r##"<rect x="17.5" y="23.5" width="13" height="9" rx="1.5" {s}/><path d="M21.5 36h5M24 32.5V36" {s}/>"##),
        "folder-documents" => format!(r##"<path d="M20 23h5.5l3 3v10H20z M22.5 30h3.5M22.5 33h3.5" {s}/>"##),
        "folder-download" => format!(r##"<path d="M24 23v10M19.5 28.5L24 33l4.5-4.5M19 36h10" {s}/>"##),
        "folder-music" => format!(r##"<path d="M22 33.5V24.5l7-1.5v8.5" {s}/><circle cx="20.5" cy="33.5" r="1.8" fill="G"/><circle cx="27.5" cy="31.5" r="1.8" fill="G"/>"##),
        "folder-pictures" => format!(r##"<rect x="17.5" y="23.5" width="13" height="11.5" rx="1.5" {s}/><path d="M18 33.5l4-4 3 3 2-2 3 3" {s}/>"##),
        "folder-videos" => r##"<path d="M21 23.5v11l9-5.5z" fill="G"/>"##.to_string(),
        "folder-templates" => format!(r##"<path d="M18 35l6-11 6 11z" {s}/>"##),
        "folder-public" => format!(r##"<circle cx="20" cy="29.5" r="1.9" fill="G"/><circle cx="28" cy="25.5" r="1.9" fill="G"/><circle cx="28" cy="33.5" r="1.9" fill="G"/><path d="M21.7 28.6l4.6-2.3M21.7 30.4l4.6 2.3" {s}/>"##),
        _ => String::new(),
    }
}

fn file_page(c: &BuiltinColors, inner: &str) -> String {
    // On light backgrounds the page is tinted a little more and gets a thin outline,
    // so it never melts into a white window.
    let page = if c.dark { mix(Color32::from_rgb(0xee, 0xee, 0xee), c.accent, 0.10) } else { mix(Color32::from_rgb(0xf7, 0xf7, 0xf8), c.accent, 0.10) };
    let fold = darken(page, if c.dark { 0.16 } else { 0.22 });
    let line = mix(page, darken(c.accent, 0.5), 0.5);
    let inner = inner.replace("LINE", &hex(line));
    let edge = if c.dark { String::new() } else { format!(r##" stroke="{}" stroke-width="0.7""##, hex(mix(page, darken(c.accent, 0.5), 0.2))) };
    format!(r##"{SVG48}<path d="M12 4h16.5L38 13.5V41a3 3 0 0 1-3 3H12a3 3 0 0 1-3-3V7a3 3 0 0 1 3-3z" fill="{p}"{edge}/><path d="M28.5 4v7a2.5 2.5 0 0 0 2.5 2.5h7z" fill="{f}"/>{inner}</svg>"##, p = hex(page), f = hex(fold),)
}

fn badge(color: Color32, glyph: &str) -> String {
    format!(r##"<rect x="12.5" y="24" width="22" height="15" rx="3.5" fill="{c}"/><g fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{glyph}</g>"##, c = hex(color))
}

fn full_colour(key: &str, c: &BuiltinColors) -> String {
    let lines = r##"<path d="M14 21h14M14 26h19M14 31h19M14 36h12" fill="none" stroke="LINE" stroke-width="2" stroke-linecap="round"/>"##;
    match key {
        "folder" => folder(c, ""),
        k if k.starts_with("folder-") => folder(c, &folder_emblem(k)),
        "file-text" => file_page(c, lines),
        "file-image" => file_page(c, &badge(hue(c.accent, 120.0), r##"<path d="M15.5 36.5l4.5-4.5 3.5 3.5 2.5-2.5 4 4"/><circle cx="27.5" cy="28.5" r="1.2" fill="#fff"/>"##)),
        "file-audio" => file_page(c, &badge(hue(c.accent, 60.0), r##"<path d="M22 35V28l6-1.5V33"/><circle cx="20.6" cy="35" r="1.4" fill="#fff"/><circle cx="26.6" cy="33" r="1.4" fill="#fff"/>"##)),
        "file-video" => file_page(c, &badge(hue(c.accent, -60.0), r##"<path d="M21 27.5v8l6.5-4z" fill="#fff"/>"##)),
        "file-archive" => file_page(c, &badge(hue(c.accent, 30.0), r##"<path d="M23.5 26v1.6M23.5 29.4V31M23.5 32.8v1.6"/><rect x="21.5" y="34.5" width="4" height="3" rx="1"/>"##)),
        "file-code" => file_page(c, &badge(c.accent, r##"<path d="M20 28.5l-3 3 3 3M27 28.5l3 3-3 3M24.6 27.5l-2.2 8"/>"##)),
        "file-pdf" => file_page(c, &badge(hue(c.accent, 180.0), r##"<path d="M17 28h13M17 31.5h13M17 35h8"/>"##)),
        "file-doc" => file_page(c, &badge(darken(c.accent, 0.1), r##"<path d="M17 28h13M17 31.5h13M17 35h8"/>"##)),
        "file-sheet" => file_page(c, &badge(hue(c.accent, 90.0), r##"<rect x="16.5" y="27" width="14" height="9" rx="1"/><path d="M16.5 31.5h14M21.5 27v9M26 27v9"/>"##)),
        "file-slides" => file_page(c, &badge(hue(c.accent, -30.0), r##"<path d="M18.5 36v-3M23.5 36v-7M28.5 36v-5"/>"##)),
        "file-font" => file_page(c, &badge(hue(c.accent, -90.0), r##"<path d="M19.5 36.5l4-9 4 9M21 33.3h5"/>"##)),
        "file-exec" => file_page(c, &badge(darken(c.accent, 0.25), r##"<path d="M17.5 28.5l3 2.5-3 2.5M23 35h7"/>"##)),
        "file-unknown" => file_page(c, &badge(mix(c.accent, Color32::GRAY, 0.6), r##"<path d="M21.5 29.5a2.2 2.2 0 1 1 3.2 2c-.8.4-1.2.9-1.2 1.8M23.5 36.2v.1"/>"##)),
        "drive" => {
            let body = mix(c.accent, c.bg, 0.25);
            format!(
                r##"{SVG48}<rect x="6" y="13" width="36" height="24" rx="5" fill="{b}"/><rect x="6" y="27" width="36" height="10" rx="4" fill="{d}"/><circle cx="35" cy="32" r="2" fill="{l}"/><path d="M11 32h14" stroke="{l}" stroke-width="2" stroke-linecap="round"/></svg>"##,
                b = hex(body),
                d = hex(darken(body, 0.25)),
                l = hex(mix(c.accent, Color32::WHITE, 0.55)),
            )
        }
        "usb" => {
            let body = mix(c.accent, c.bg, 0.15);
            format!(r##"{SVG48}<rect x="13" y="16" width="22" height="28" rx="4" fill="{b}"/><rect x="17" y="6" width="14" height="11" rx="1.5" fill="{d}"/><path d="M21 10v3M27 10v3" stroke="{b}" stroke-width="2" stroke-linecap="round"/></svg>"##, b = hex(body), d = hex(darken(body, 0.3)),)
        }
        "trash" | "trash-full" => {
            let body = mix(c.accent, c.bg, 0.2);
            let lid = darken(body, 0.25);
            let papers = if key == "trash-full" { format!(r##"<path d="M16 15l4-6 6 4 4-5 3 7z" fill="{}"/>"##, hex(mix(Color32::WHITE, c.accent, 0.1))) } else { String::new() };
            format!(
                r##"{SVG48}{papers}<path d="M12 15h24l-2.2 25.5a3 3 0 0 1-3 2.5H17.2a3 3 0 0 1-3-2.5z" fill="{b}"/><rect x="9" y="12" width="30" height="5" rx="2.5" fill="{l}"/><path d="M20 22v15M24 22v15M28 22v15" stroke="{l}" stroke-width="2" stroke-linecap="round"/></svg>"##,
                b = hex(body),
                l = hex(lid),
            )
        }
        "network" => {
            let body = mix(c.accent, c.bg, 0.1);
            let g = hex(darken(c.accent, 0.5));
            format!(r##"{SVG48}<circle cx="24" cy="24" r="18" fill="{b}"/><g fill="none" stroke="{g}" stroke-width="2" stroke-linecap="round"><circle cx="24" cy="24" r="17"/><ellipse cx="24" cy="24" rx="7.5" ry="17"/><path d="M7 24h34M10 15h28M10 33h28"/></g></svg>"##, b = hex(body),)
        }
        "recent" => {
            let body = mix(c.accent, c.bg, 0.1);
            let g = hex(darken(c.accent, 0.55));
            format!(r##"{SVG48}<circle cx="24" cy="24" r="18" fill="{b}"/><path d="M24 13v11l7 5" fill="none" stroke="{g}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/></svg>"##, b = hex(body))
        }
        "emblem-link" => format!(r##"{SVG48}<circle cx="24" cy="24" r="20" fill="{a}"/><path d="M17 31L31 17M21 17h10v10" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##, a = hex(darken(c.accent, 0.1))),
        _ => folder(c, ""),
    }
}

fn symbolic(key: &str) -> String {
    let body = match key {
        "s:back" => r##"<path d="M19 12H5M11 6l-6 6 6 6"/>"##,
        "s:chat" => r##"<path d="M5 5h14a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-8l-4 3.5V16H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z"/>"##,
        "s:memory" => r##"<path d="M6 4h11a1 1 0 0 1 1 1v15H7a2 2 0 0 1-2-2V5a1 1 0 0 1 1-1zM5 18a2 2 0 0 1 2-2h11M10 4v6l2-1.5 2 1.5V4"/>"##,
        "s:routines" => r##"<circle cx="12" cy="13" r="7.5"/><path d="M12 9v4l2.5 2M9.5 3h5M18.5 5.5l1.5 1.5"/>"##,
        "s:gauge" => r##"<path d="M4.5 18a8.5 8.5 0 1 1 15 0M12 16l3.5-4.5"/><circle cx="12" cy="16" r="1.2"/>"##,
        "s:forward" => r##"<path d="M5 12h14M13 6l6 6-6 6"/>"##,
        "s:up" => r##"<path d="M12 19V5M6 11l6-6 6 6"/>"##,
        "s:reload" => r##"<path d="M20 12a8 8 0 1 1-2.4-5.7M20 4v5h-5"/>"##,
        "s:home" => r##"<path d="M4 11l8-7 8 7M6 9.5V20h12V9.5M10 20v-5h4v5"/>"##,
        "s:computer" | "s:displays" => r##"<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M9 20h6M12 16v4"/>"##,
        "s:drive" => r##"<rect x="3" y="6" width="18" height="12" rx="3"/><path d="M7 14h6"/><circle cx="17" cy="14" r=".6" fill="#fff"/>"##,
        "s:edit" => r##"<path d="M4 20l4.5-1L19 8.5 15.5 5 5 15.5z M13.5 7l3.5 3.5"/>"##,
        "s:search" => r##"<circle cx="10.5" cy="10.5" r="6"/><path d="M15 15l5 5"/>"##,
        "s:launcher" => r##"<rect x="4" y="4" width="6.5" height="6.5" rx="1.6"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1.6"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="1.6"/><circle cx="16.5" cy="16.5" r="3.2"/><path d="M18.8 18.8l2.2 2.2"/>"##,
        "s:grid" => r##"<g fill="#fff" stroke="none"><rect x="4" y="4" width="7" height="7" rx="1.6"/><rect x="13" y="4" width="7" height="7" rx="1.6"/><rect x="4" y="13" width="7" height="7" rx="1.6"/><rect x="13" y="13" width="7" height="7" rx="1.6"/></g>"##,
        "s:list" => r##"<path d="M10 6h10M10 12h10M10 18h10"/><g fill="#fff" stroke="none"><rect x="3.5" y="4.5" width="3" height="3" rx="1"/><rect x="3.5" y="10.5" width="3" height="3" rx="1"/><rect x="3.5" y="16.5" width="3" height="3" rx="1"/></g>"##,
        "s:list-numbered" => r##"<path d="M10 6h10M10 12h10M10 18h10M4 4.5l1.5-1V8M3.8 10.8a1.4 1.4 0 0 1 2.6.6c0 1-2.6 2.1-2.6 2.6h2.7M3.8 16h2.4l-1.2 1.6a1.2 1.2 0 1 1-1.2 1.6"/>"##,
        "s:quote" => r##"<path d="M5 5v14M10 7h10M10 12h10M10 17h6"/>"##,
        "s:compact" => r##"<path d="M4 6h4M4 12h4M4 18h4M10 6h4M10 12h4M10 18h4M16 6h4M16 12h4M16 18h4"/>"##,
        "s:folder-new" => r##"<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z M12 11v6M9 14h6"/>"##,
        "s:folder" => r##"<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"##,
        "s:add" => r##"<path d="M12 5v14M5 12h14"/>"##,
        "s:terminal" => r##"<rect x="3" y="4" width="18" height="16" rx="2.5"/><path d="M7 10l3 2.5L7 15M12.5 15.5h4.5"/>"##,
        "s:eye" => r##"<path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>"##,
        "s:trash" => r##"<path d="M4 7h16M9.5 7V4.5h5V7M6 7l1 13h10l1-13M10 11v5M14 11v5"/>"##,
        "s:info" => r##"<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7.6v.2"/>"##,
        "s:star" => r##"<path d="M12 3.5l2.6 5.4 5.9.8-4.3 4.1 1 5.8L12 16.8l-5.2 2.8 1-5.8-4.3-4.1 5.9-.8z"/>"##,
        // Rivet's own marks for the AI providers, drawn here rather than taken from their logos:
        // a spark for Claude, a prompt in a window for Codex, a broken ring for Grok, angle brackets for OpenCode.
        "s:provider-claude" => r##"<path d="M12 3.5v5.5M12 15v5.5M3.5 12H9M15 12h5.5M6 6l3.9 3.9M14.1 14.1L18 18M18 6l-3.9 3.9M9.9 14.1L6 18"/>"##,
        "s:provider-codex" => r##"<rect x="3.5" y="4.5" width="17" height="15" rx="3.5"/><path d="M8 9.5l3 2.5-3 2.5M13.5 15h3"/>"##,
        "s:provider-grok" => r##"<path d="M17.8 7.2A7.5 7.5 0 1 0 19.4 13"/><path d="M5.5 18.5l13-13"/>"##,
        "s:provider-opencode" => r##"<path d="M9 6.5L3.5 12 9 17.5M15 6.5l5.5 5.5-5.5 5.5"/>"##,
        "s:check" => r##"<path d="M5 12.5l4.5 4.5L19 7.5"/>"##,
        "s:mail" => r##"<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3.5 6.5l8.5 6.5 8.5-6.5"/>"##,
        "s:inbox" => r##"<path d="M3 13l2.5-8h13L21 13v5a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18z"/><path d="M3 13h5l1.5 2.5h5L16 13h5"/>"##,
        "s:send" => r##"<path d="M21 3L10 14M21 3l-6.5 18-4.5-7-7-4.5z"/>"##,
        "s:reply" => r##"<path d="M10 5L4 11l6 6M4 11h9a7 7 0 0 1 7 7v1"/>"##,
        "s:reply-all" => r##"<path d="M8 5L2 11l6 6M13 5l-6 6 6 6M7 11h7a7 7 0 0 1 7 7v1"/>"##,
        "s:mail-forward" => r##"<path d="M14 5l6 6-6 6M20 11h-9a7 7 0 0 0-7 7v1"/>"##,
        "s:archive" => r##"<rect x="3" y="4" width="18" height="4.5" rx="1.2"/><path d="M4.5 8.5v10A1.5 1.5 0 0 0 6 20h12a1.5 1.5 0 0 0 1.5-1.5v-10M10 12.5h4"/>"##,
        "s:attach" => r##"<path d="M20 11.5l-8.3 8.3a5 5 0 0 1-7.1-7.1l8.5-8.5a3.3 3.3 0 0 1 4.7 4.7l-8.5 8.5a1.7 1.7 0 0 1-2.4-2.4l7.8-7.8"/>"##,
        "s:flag" => r##"<path d="M5 21V4M5 4h11l-2 4 2 4H5"/>"##,
        "s:draft" => r##"<path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8zM14 3v5h5M9 13h6M9 17h4"/>"##,
        "s:junk" => r##"<circle cx="12" cy="12" r="8.5"/><path d="M6 6l12 12"/>"##,
        "s:compose" => r##"<path d="M12 4H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-6M17.5 3.5a2.1 2.1 0 0 1 3 3L12 15l-4 1 1-4z"/>"##,
        "s:pop-out" => r##"<path d="M11 5H6.5A1.5 1.5 0 0 0 5 6.5v11A1.5 1.5 0 0 0 6.5 19h11a1.5 1.5 0 0 0 1.5-1.5V13M14 5h5v5M19 5l-8 8"/>"##,
        "s:pop-in" => r##"<path d="M11 5H6.5A1.5 1.5 0 0 0 5 6.5v11A1.5 1.5 0 0 0 6.5 19h11a1.5 1.5 0 0 0 1.5-1.5V13M11 8v5h5M11 13l8-8"/>"##,
        "s:today" => r##"<rect x="3.5" y="5" width="17" height="15.5" rx="2.2"/><path d="M3.5 9.5h17M8 3v4M16 3v4"/><circle cx="12" cy="15" r="2.2" fill="#fff"/>"##,
        "s:chevron-down" => r##"<path d="M7 10l5 5 5-5"/>"##,
        "s:sidebar" => r##"<rect x="3" y="4" width="18" height="16" rx="2.5"/><path d="M9.5 4v16"/>"##,
        "s:tree" => r##"<path d="M5 4v13a1 1 0 0 0 1 1h5M5 10h6"/><rect x="13" y="7.5" width="7" height="5" rx="1.2"/><rect x="13" y="15.5" width="7" height="5" rx="1.2"/>"##,
        "s:eject" => r##"<path d="M5 14.5h14L12 6z" fill="#fff"/><path d="M5 19h14"/>"##,
        "s:min" => r##"<path d="M6 12h12"/>"##,
        "s:max" => r##"<rect x="6" y="6" width="12" height="12" rx="1.5"/>"##,
        "s:restore" => r##"<rect x="5" y="9" width="10" height="10" rx="1.5"/><path d="M9 9V6.5A1.5 1.5 0 0 1 10.5 5H17.5A1.5 1.5 0 0 1 19 6.5v7a1.5 1.5 0 0 1-1.5 1.5H15"/>"##,
        "s:close" => r##"<path d="M6 6l12 12M18 6L6 18"/>"##,
        "s:menu" => r##"<path d="M4 7h16M4 12h16M4 17h16"/>"##,
        "s:network" => r##"<circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="3.8" ry="9"/><path d="M3 12h18"/>"##,
        "s:recent" => r##"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3.5 2.5"/>"##,
        "s:tag" => r##"<path d="M3.5 12.2V4.5a1 1 0 0 1 1-1h7.7l8.3 8.3a1.4 1.4 0 0 1 0 2l-6.7 6.7a1.4 1.4 0 0 1-2 0z"/><circle cx="8" cy="8" r="1.2" fill="#fff"/>"##,
        "s:sliders" => r##"<path d="M4 6h9M17 6h3M4 12h3M11 12h9M4 18h11M19 18h1"/><circle cx="15" cy="6" r="2"/><circle cx="9" cy="12" r="2"/><circle cx="17" cy="18" r="2"/>"##,
        "s:settings" => r##"<circle cx="12" cy="12" r="3"/><path d="M12 2.8v2.7M12 18.5v2.7M2.8 12h2.7M18.5 12h2.7M5.5 5.5l1.9 1.9M16.6 16.6l1.9 1.9M5.5 18.5l1.9-1.9M16.6 7.4l1.9-1.9"/><circle cx="12" cy="12" r="6.5"/>"##,
        "s:graph" => r##"<circle cx="4.5" cy="4.5" r="2.5"/><circle cx="19" cy="5.5" r="2.5"/><circle cx="12" cy="12.5" r="3"/><circle cx="4.5" cy="19.5" r="2.5"/><circle cx="19" cy="18.5" r="2.5"/><path d="M6 6.5L10 10.5M17 7.5L14 10.5M10 14.5L6.5 18M14.5 14.5L17 17M19 8L19 16"/>"##,
        "s:bolt" => r##"<path d="M13.5 2.8L5 13.6h6.2L10.2 21.2l8.6-10.9h-6.3z"/>"##,
        "s:code" => r##"<path d="M8.5 6.5L3 12l5.5 5.5M15.5 6.5L21 12l-5.5 5.5"/>"##,
        "s:width-full" => r##"<path d="M3 5v14M21 5v14M6.5 12h11M6.5 12l3-3M6.5 12l3 3M17.5 12l-3-3M17.5 12l-3 3"/>"##,
        "s:width-center" => r##"<path d="M5 6h14M8.5 10h7M5 14h14M8.5 18h7"/>"##,
        "s:columns" => r##"<rect x="3" y="4.5" width="18" height="15" rx="2.2"/><path d="M9 4.5v15M15 4.5v15M17 10.5l1.5 1.5-1.5 1.5"/>"##,
        "s:board" => r##"<rect x="3.5" y="4" width="4.5" height="15" rx="1.3"/><rect x="9.75" y="4" width="4.5" height="10" rx="1.3"/><rect x="16" y="4" width="4.5" height="12.5" rx="1.3"/>"##,
        "s:vault" => r##"<rect x="3" y="4" width="18" height="15" rx="2.5"/><circle cx="12" cy="11.5" r="3.6"/><path d="M12 7.9v1.4M12 13.7v1.4M8.4 11.5h1.4M14.2 11.5h1.4M6.5 19v1.5M17.5 19v1.5"/>"##,
        "s:sidebar-right" => r##"<rect x="3" y="4" width="18" height="16" rx="2.5"/><path d="M14.5 4v16"/>"##,
        "s:link" => r##"<path d="M10 14a4 4 0 0 0 5.7 0l3.6-3.6a4 4 0 0 0-5.7-5.7l-1.2 1.2M14 10a4 4 0 0 0-5.7 0l-3.6 3.6a4 4 0 0 0 5.7 5.7l1.2-1.2"/>"##,
        "s:link-add" => r##"<path d="M8.5 15.5a3.4 3.4 0 0 0 4.8 0l3-3a3.4 3.4 0 0 0-4.8-4.8l-1 1M11.5 12.5a3.4 3.4 0 0 0-4.8 0l-3 3a3.4 3.4 0 0 0 4.8 4.8l1-1 M18.5 2.5v6M15.5 5.5h6"/>"##,
        "s:note-new" => r##"<path d="M14 3.5H7a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8.5z M14 3.5v5h5 M12 11.5v6M9 14.5h6"/>"##,
        "s:open" => r##"<path d="M3 18.5V6a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v2 M3 18.5L6 11h16l-3 7.5a1.5 1.5 0 0 1-1.4 1H4.4A1.4 1.4 0 0 1 3 18.5z"/>"##,
        "s:sort" => r##"<path d="M7 4v16M3.5 16.5L7 20l3.5-3.5M13 6h8M13 11h6M13 16h4"/>"##,
        // An archive box with an arrow coming out of it (Extract), going into it (Add), or a
        // plus on its front (a new one).
        "s:extract" => r##"<path d="M4.5 11v7.5A1.5 1.5 0 0 0 6 20h12a1.5 1.5 0 0 0 1.5-1.5V11M12 15.5V3.5M7.5 8L12 3.5 16.5 8"/>"##,
        "s:extract-selected" => r##"<rect x="3" y="3.5" width="7.5" height="7.5" rx="1.5"/><path d="M5 7.4l1.5 1.5 2.4-2.6M3.5 15.5h6M3.5 19.5h6M17 20.5V8.5M13 12.5l4-4 4 4"/>"##,
        "s:archive-add" => r##"<path d="M4.5 12v6.5A1.5 1.5 0 0 0 6 20h12a1.5 1.5 0 0 0 1.5-1.5V12M12 3.5v11M7.5 10L12 14.5 16.5 10"/>"##,
        "s:archive-new" => r##"<rect x="3" y="4" width="18" height="4.5" rx="1.2"/><path d="M4.5 8.5v10A1.5 1.5 0 0 0 6 20h12a1.5 1.5 0 0 0 1.5-1.5v-10M12 11.5v6M9 14.5h6"/>"##,
        // The settings pages': a person; a picture; half light, half dark; a window with a
        // swatch; and so on down Rivet Shell's sidebar.
        "s:user" => r##"<circle cx="12" cy="8" r="4"/><path d="M4.5 20.5a7.5 7.5 0 0 1 15 0"/>"##,
        "s:wallpaper" => r##"<rect x="3" y="4.5" width="18" height="15" rx="2.5"/><circle cx="8.5" cy="9.5" r="1.4" fill="#fff"/><path d="M3.5 17l5-4.5 3.5 3 3-2.5 5.5 4.5"/>"##,
        "s:appearance" => r##"<circle cx="12" cy="12" r="8.5"/><path d="M12 3.5a8.5 8.5 0 0 1 0 17z" fill="#fff"/>"##,
        "s:themed-apps" => r##"<rect x="3" y="4" width="18" height="16" rx="2.5"/><path d="M3 8.5h18"/><circle cx="12" cy="14.2" r="2.6" fill="#fff"/>"##,
        "s:wifi" => r##"<path d="M2.5 9.5a13.5 13.5 0 0 1 19 0M5.8 13a9 9 0 0 1 12.4 0M9 16.5a4.5 4.5 0 0 1 6 0"/><circle cx="12" cy="19.8" r="1.2" fill="#fff" stroke="none"/>"##,
        "s:bluetooth" => r##"<path d="M7 7.5l10 9-5 4.5V3l5 4.5-10 9"/>"##,
        "s:vpn" => r##"<path d="M12 3l7.5 3v5.5c0 4.5-3.2 8-7.5 9.5-4.3-1.5-7.5-5-7.5-9.5V6z"/><path d="M9 12l2.2 2.2L15.2 10"/>"##,
        "s:sound" => r##"<path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11"/>"##,
        "s:printer" => r##"<path d="M7 8V3.5h10V8M7 17H5a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/><rect x="7" y="14" width="10" height="6.5" rx="1.2"/>"##,
        "s:panel" => r##"<rect x="3" y="4" width="18" height="16" rx="2.5"/><rect x="6" y="7" width="12" height="2.6" rx="1.2" fill="#fff" stroke="none"/>"##,
        "s:dock" => r##"<rect x="3" y="4" width="18" height="16" rx="2.5"/><rect x="8" y="14.4" width="8" height="2.6" rx="1.2" fill="#fff" stroke="none"/>"##,
        "s:widgets" => r##"<rect x="3.5" y="3.5" width="7.5" height="17" rx="2"/><rect x="13" y="3.5" width="7.5" height="7.5" rx="2"/><rect x="13" y="13" width="7.5" height="7.5" rx="2" fill="#fff"/>"##,
        "s:bell" => r##"<path d="M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15z"/><path d="M10 20.5a2.2 2.2 0 0 0 4 0"/>"##,
        "s:bell-off" => r##"<path d="M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15z"/><path d="M10 20.5a2.2 2.2 0 0 0 4 0M3.5 3.5l17 17"/>"##,
        "s:key" => r##"<circle cx="7" cy="15" r="4"/><path d="M10 12L19 3M16 6L19 9M14 8L16 10"/>"##,
        "s:lock" => r##"<rect x="5" y="10.5" width="14" height="10" rx="2"/><path d="M8 10.5V8a4 4 0 0 1 8 0v2.5M12 14.5v2"/>"##,
        "s:accessibility" => r##"<circle cx="12" cy="12" r="9"/><circle cx="12" cy="7.6" r="1.4"/><path d="M7.5 10.4l4.5 1 4.5-1M12 11.4v3.3l-2.4 3.6M12 14.7l2.4 3.6"/>"##,
        "s:clipboard" => r##"<rect x="5" y="5" width="14" height="16" rx="2"/><rect x="9" y="3" width="6" height="4" rx="1.2" fill="#fff"/><path d="M9 12h6M9 16h4"/>"##,
        "s:privacy" => r##"<path d="M12 3l8 3v5c0 5-3.5 8.5-8 10-4.5-1.5-8-5-8-10V6z"/><path d="M8.5 11.5c1-1.4 2.2-2 3.5-2s2.5.6 3.5 2c-1 1.4-2.2 2-3.5 2s-2.5-.6-3.5-2z"/>"##,
        "s:default-apps" => r##"<rect x="4" y="4" width="7" height="7" rx="1.6" fill="#fff"/><rect x="13" y="4" width="7" height="7" rx="1.6"/><rect x="4" y="13" width="7" height="7" rx="1.6"/><rect x="13" y="13" width="7" height="7" rx="1.6"/>"##,
        "s:overview" => r##"<rect x="3" y="4" width="18" height="7" rx="1.6"/><rect x="3" y="14" width="7" height="6" rx="1.6"/><rect x="13" y="14" width="8" height="6" rx="1.6"/>"##,
        "s:keyboard" => r##"<rect x="3" y="6" width="18" height="12" rx="2"/><path d="M7.5 10h2M14.5 10h2M9 14h6"/>"##,
        "s:mouse" => r##"<rect x="6" y="3" width="12" height="18" rx="6"/><path d="M12 7v4"/>"##,
        "s:touchpad" => r##"<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3 14h18M12 14v5"/>"##,
        "s:stylus" => r##"<path d="M16 3l5 5L9 20H4v-5zM13 6l5 5"/>"##,
        "s:plugin" => r##"<path d="M4.5 8h4a2.5 2.5 0 1 1 5 0h4v4a2.5 2.5 0 1 1 0 5v3.5h-13z"/>"##,
        "s:update" => r##"<path d="M12 3v11M7 9l5 5 5-5M4 18v3h16v-3"/>"##,
        "s:sign-in" => r##"<path d="M14 3h6v18h-6M3 12h11M10 8l4 4-4 4"/>"##,
        "s:softcore" => r##"<rect x="8" y="3" width="8" height="14" rx="1.6" fill="#fff"/><path d="M2 5h3v10H2M22 5h-3v10h3M2 21h20"/>"##,
        "s:contrast" => r##"<circle cx="12" cy="12" r="8.5"/><path d="M12 3.5a8.5 8.5 0 0 1 0 17z" fill="#fff"/>"##,
        "s:moon" => r##"<path d="M19.5 14.5A8 8 0 0 1 9.5 4.5a8 8 0 1 0 10 10z"/>"##,
        "s:cup" => r##"<path d="M4.5 9.5h11V14a5 5 0 0 1-5 5h-1a5 5 0 0 1-5-5z M15.5 11h1.5a2.5 2.5 0 0 1 0 5h-1.5 M8 3.5v3M11.5 3.5v3"/>"##,
        _ => "",
    };
    format!("{SVG24}{body}</svg>")
}

/// The finished SVG for a key, colored for this palette.
pub fn svg(key: &str, c: &BuiltinColors) -> String {
    if key.starts_with("s:") { symbolic(key) } else { full_colour(key, c) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_renders() {
        let c = BuiltinColors { accent: Color32::from_rgb(0x62, 0xc1, 0xff), bg: Color32::from_rgb(0x0b, 0x0f, 0x11), fg: Color32::WHITE, dark: true };
        let names = [
            "folder",
            "user-home",
            "user-desktop",
            "folder-documents",
            "folder-download",
            "folder-music",
            "folder-pictures",
            "folder-videos",
            "folder-templates",
            "folder-publicshare",
            "folder-remote",
            "document-open-recent",
            "user-trash",
            "user-trash-full",
            "drive-harddisk",
            "drive-removable-media",
            "emblem-symbolic-link",
            "unknown",
            "image-png",
            "audio-x-generic",
            "video-mp4",
            "font-ttf",
            "application-pdf",
            "text-x-python",
            "text-plain",
            "application-zip",
            "x-office-spreadsheet",
            "x-office-presentation",
            "x-office-document",
            "application-x-executable",
            "go-previous-symbolic",
            "go-next-symbolic",
            "go-up-symbolic",
            "view-refresh-symbolic",
            "user-home-symbolic",
            "computer-symbolic",
            "document-edit-symbolic",
            "edit-find-symbolic",
            "view-grid-symbolic",
            "view-list-symbolic",
            "view-compact-symbolic",
            "folder-new-symbolic",
            "tab-new-symbolic",
            "utilities-terminal-symbolic",
            "view-reveal-symbolic",
            "user-trash-symbolic",
            "document-properties-symbolic",
            "bookmark-new-symbolic",
            "sidebar-show-symbolic",
            "x-office-calendar-symbolic",
            "pan-down-symbolic",
            "view-list-tree-symbolic",
            "media-eject-symbolic",
            "window-minimize-symbolic",
            "window-maximize-symbolic",
            "window-restore-symbolic",
            "window-close-symbolic",
            "open-menu-symbolic",
            "tag-symbolic",
            "preferences-system-symbolic",
            "document-new-symbolic",
            "insert-link-symbolic",
            "rivet-link-add-symbolic",
            "sidebar-show-right-symbolic",
            "vault-symbolic",
            "rivet-board-symbolic",
            "rivet-columns-symbolic",
            "rivet-full-width-symbolic",
            "rivet-centered-symbolic",
            "rivet-live-symbolic",
            "rivet-graph-symbolic",
            "rivet-source-symbolic",
            "document-open-symbolic",
            "view-sort-ascending-symbolic",
            "rivet-extract-symbolic",
            "rivet-extract-selected-symbolic",
            "rivet-archive-new-symbolic",
            "rivet-archive-add-symbolic",
            "avatar-default-symbolic",
            "preferences-desktop-wallpaper-symbolic",
            "preferences-desktop-appearance-symbolic",
            "preferences-desktop-theme-symbolic",
            "network-wireless-symbolic",
            "bluetooth-symbolic",
            "network-vpn-symbolic",
            "printer-symbolic",
            "audio-volume-high-symbolic",
            "rivet-panel-symbolic",
            "rivet-dock-symbolic",
            "rivet-widgets-symbolic",
            "rivet-overview-symbolic",
            "rivet-keyboard-symbolic",
            "rivet-mouse-symbolic",
            "rivet-touchpad-symbolic",
            "rivet-stylus-symbolic",
            "preferences-system-notifications-symbolic",
            "rivet-dnd-symbolic",
            "video-display-symbolic",
            "system-lock-screen-symbolic",
            "dialog-password-symbolic",
            "preferences-desktop-accessibility-symbolic",
            "edit-paste-symbolic",
            "preferences-desktop-default-applications-symbolic",
            "application-x-addon-symbolic",
            "rivet-softcore-symbolic",
            "rivet-sign-in-symbolic",
            "rivet-update-symbolic",
            "help-about-symbolic",
            "night-light-symbolic",
            "rivet-keep-awake-symbolic",
            "rivet-power-profile-symbolic",
            "rivet-launcher-symbolic",
            "rivet-dark-style-symbolic",
            "mail-unread-symbolic",
            "mail-inbox-symbolic",
            "mail-send-symbolic",
            "mail-reply-sender-symbolic",
            "mail-reply-all-symbolic",
            "mail-forward-symbolic",
            "mail-archive-symbolic",
            "mail-attachment-symbolic",
            "mail-mark-important-symbolic",
            "mail-drafts-symbolic",
            "mail-mark-junk-symbolic",
            "mail-message-new-symbolic",
            "rivet-pop-out-symbolic",
            "rivet-pop-in-symbolic",
            "rivet-chat-symbolic",
            "rivet-memory-symbolic",
            "rivet-routines-symbolic",
            "rivet-usage-symbolic",
            "rivet-sliders-symbolic",
        ];
        for n in names {
            let (k, _) = lookup(n).unwrap_or_else(|| panic!("no built-in icon for {n}"));
            let img = crate::icons::render_svg(svg(k, &c).as_bytes(), 32).unwrap_or_else(|| panic!("{n} did not render"));
            assert!(img.pixels.iter().any(|p| p.a() > 0), "{n} is empty");
        }
        assert_eq!(lookup("text-x-generic"), Some(("file-text", false)));
        assert_eq!(lookup("firefox"), None);
    }
}
