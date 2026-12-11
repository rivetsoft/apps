//! The drawn Rivets from the website (rivetsoft.github.io's `src/rivets/art.ts`, in its softInk
//! look), as SVG in `bots/`, written by `bots/export.mjs`. The colors a Rivet's color or the theme
//! changes are stand-ins there, which [tinted] replaces. Riveting draws them, and Burrow Bubble
//! serves them to its web app, so a Rivet looks the same in both.

/// The head and shoulders, for the sidebar, the chat and anywhere small.
pub const FACE: &str = include_str!("../bots/face.svg");

/// The pose each of a Rivet's poses (`desk::POSES`) is drawn in, for its card.
pub const POSES: [(&str, &str); 8] = [
    ("hello", include_str!("../bots/hello.svg")),
    ("notes", include_str!("../bots/todo.svg")),
    ("docs", include_str!("../bots/reading.svg")),
    ("files", include_str!("../bots/wave.svg")),
    ("blog", include_str!("../bots/thinking.svg")),
    ("terminal", include_str!("../bots/typing.svg")),
    ("welcome", include_str!("../bots/cheer.svg")),
    ("solo", include_str!("../bots/asleep.svg")),
];

/// The drawing for `pose`, or the first for a name it doesn't know.
pub fn pose(name: &str) -> &'static str {
    POSES.iter().find(|p| p.0 == name).unwrap_or(&POSES[0]).1
}

/// The stand-ins in the drawings.
const FILL: &str = "#f7f2f4";
const SHADE: &str = "#d3c2cb";
const BLUSH: &str = "#e07aab";
const HARD: &str = "#010101";
const MARK: &str = "#020202";
const PROP: &str = "#3b2731";
const ACCENT: &str = "#0084b9";
const SCREEN: &str = "#0084b8";

const INK: [u8; 3] = [0x24, 0x12, 0x1b];
/// The paper color a Rivet has by default, drawn as the site's white Rivet.
const PAPER: [u8; 3] = [0xe9, 0xde, 0xe5];

fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

fn near(a: [u8; 3], b: [u8; 3], by: i32) -> bool {
    a.iter().zip(b).map(|(x, y)| (*x as i32 - y as i32).abs()).sum::<i32>() < by
}

/// A drawing in a Rivet's `color`, for a light or a dark window: the body takes the color and a
/// shade of it, the blush and the props stay clear of it, and the hard shadow and marks follow
/// the theme as on the site.
pub fn tinted(svg: &str, color: [u8; 3], dark: bool) -> String {
    let fill = if color == PAPER { [0xf7, 0xf2, 0xf4] } else { color };
    let shade = mix(fill, INK, 0.16);
    let blush = if near(fill, [0xe0, 0x7a, 0xab], 140) { "#b8387a" } else { BLUSH };
    let bluish = fill[2] > fill[0] && fill[2] > fill[1];
    let accent = if bluish {
        "#fff270"
    } else if near(fill, [0xe0, 0x7a, 0xab], 140) {
        "#3ecf9a"
    } else {
        "#0084b8"
    };
    let screen = if bluish { "#d53f8c" } else { "#0084b8" };
    let (hard, mark, prop) = if dark { ("#000000", "#e9dee5", "#5a3d4b") } else { ("#24121b", "#24121b", "#3b2731") };
    let (fill, shade) = (hex(fill), hex(shade));
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(i) = rest.find('#') {
        out.push_str(&rest[..i]);
        let token = rest.get(i..i + 7).unwrap_or("");
        let to = match token {
            FILL => fill.as_str(),
            SHADE => shade.as_str(),
            BLUSH => blush,
            HARD => hard,
            MARK => mark,
            PROP => prop,
            ACCENT => accent,
            SCREEN => screen,
            _ => "#",
        };
        out.push_str(to);
        rest = &rest[i + if to == "#" { 1 } else { 7 }..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rivet_takes_its_color_and_keeps_its_ink() {
        let pink = tinted(FACE, [0xe0, 0x7a, 0xab], false);
        assert!(pink.contains("#e07aab") && !pink.contains(FILL), "the body is the Rivet's color");
        assert!(pink.contains("#b8387a"), "a pink Rivet's blush is darker so it shows");
        assert!(pink.contains("#24121b"), "the ink stays");
        let paper = tinted(FACE, PAPER, true);
        assert!(paper.contains(FILL) && paper.contains("#000000") && !paper.contains(HARD), "paper is the site's white Rivet, its shadow black in the dark");
    }

    #[test]
    fn every_pose_has_a_body_to_tint() {
        for (name, svg) in POSES.iter().chain([&("face", FACE)]) {
            assert!(svg.starts_with("<svg") && svg.contains(FILL) && svg.contains(SHADE), "{name}");
            assert!(!svg.contains("var("), "{name} has no CSS left in it");
        }
    }

    #[cfg(feature = "team")]
    #[test]
    fn a_drawing_for_each_pose_a_rivet_can_wear() {
        assert_eq!(POSES.map(|p| p.0), crate::desk::POSES);
    }
}
