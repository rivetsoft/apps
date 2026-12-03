//! The copy kept beside a note when it changed on two devices and couldn't be merged:
//! "Note (conflict, Laptop, 2026-12-01).md", named for the device whose text it holds and the day.
//! The name is all that marks a copy, so every device and the server find them the same way.

/// A conflict copy, read from its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Copy {
    /// The note it's a copy of, by its place in the vault.
    pub note: String,
    /// The device whose text the copy holds.
    pub device: String,
    /// The day it was made, as 2026-12-01.
    pub day: String,
}

fn split(rel: &str) -> (&str, &str, &str) {
    let (dir, name) = rel.rsplit_once('/').map_or(("", rel), |(d, n)| (d, n));
    let (stem, ext) = name.rfind('.').filter(|i| *i > 0).map_or((name, ""), |i| name.split_at(i));
    (dir, stem, ext)
}

fn join(dir: &str, file: String) -> String {
    if dir.is_empty() { file } else { format!("{dir}/{file}") }
}

/// The first of a run of names nothing has yet: the plain one, then " 2", " 3" and so on.
fn free(taken: &dyn Fn(&str) -> bool, name: impl Fn(&str) -> String) -> String {
    (1..).map(|n| name(&if n == 1 { String::new() } else { format!(" {n}") })).find(|p| !taken(p)).expect("a free name")
}

/// Where a device's copy of the note at `rel` goes: beside it, named for the device and the day.
pub fn name(rel: &str, device: &str, day: &str, taken: &dyn Fn(&str) -> bool) -> String {
    let (dir, stem, ext) = split(rel);
    let device = device.replace(['/', '\\'], "-");
    free(taken, |more| join(dir, format!("{stem} (conflict, {device}, {day}{more}){ext}")))
}

/// The conflict copy a file is, by its name. None for any other file.
pub fn parse(rel: &str) -> Option<Copy> {
    let (dir, stem, ext) = split(rel);
    let (note, inside) = stem.strip_suffix(')')?.rsplit_once(" (conflict, ")?;
    let (device, when) = inside.rsplit_once(", ")?;
    let day = when.split(' ').next()?;
    let b = day.as_bytes();
    let dated = b.len() == 10 && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() });
    let numbered = when.len() == day.len() || when[day.len()..].strip_prefix(' ').is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()));
    if note.is_empty() || device.is_empty() || !dated || !numbered {
        return None;
    }
    Some(Copy { note: join(dir, format!("{note}{ext}")), device: device.to_string(), day: day.to_string() })
}

/// The name a copy takes when both are kept: an ordinary note beside the one it was a copy of.
pub fn kept(copy: &Copy, taken: &dyn Fn(&str) -> bool) -> String {
    let (dir, stem, ext) = split(&copy.note);
    free(taken, |more| join(dir, format!("{stem} (copy from {}{more}){ext}", copy.device)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_are_named_for_the_device_and_day() {
        assert_eq!(name("Plans/Q1 goals.md", "Laptop", "2026-12-01", &|_| false), "Plans/Q1 goals (conflict, Laptop, 2026-12-01).md");
        assert_eq!(name("Ideas.md", "Work/PC", "2026-12-01", &|p| p == "Ideas (conflict, Work-PC, 2026-12-01).md"), "Ideas (conflict, Work-PC, 2026-12-01 2).md");
        assert_eq!(name("README", "Laptop", "2026-12-01", &|_| false), "README (conflict, Laptop, 2026-12-01)");
        assert_eq!(name(".hidden", "Laptop", "2026-12-01", &|_| false), ".hidden (conflict, Laptop, 2026-12-01)");
    }

    #[test]
    fn a_copy_is_known_by_its_name() {
        let copy = |note: &str, device: &str, day: &str| Some(Copy { note: note.into(), device: device.into(), day: day.into() });
        assert_eq!(parse("Plans/Q1 goals (conflict, Laptop, 2026-12-01).md"), copy("Plans/Q1 goals.md", "Laptop", "2026-12-01"));
        assert_eq!(parse("Ideas (conflict, Work-PC, 2026-12-01 2).md"), copy("Ideas.md", "Work-PC", "2026-12-01"));
        assert_eq!(parse("2026-08-17 01.05.57 (conflict, RiveNotesFedora, 2026-12-03).md"), copy("2026-08-17 01.05.57.md", "RiveNotesFedora", "2026-12-03"));
        assert_eq!(parse("README (conflict, Sam's phone, 2026-12-01)"), copy("README", "Sam's phone", "2026-12-01"));
        // A copy of a copy is a copy of the first one.
        assert_eq!(parse("A (conflict, Desk, 2026-12-01) (conflict, Laptop, 2026-12-02).md"), copy("A (conflict, Desk, 2026-12-01).md", "Laptop", "2026-12-02"));
        for other in ["Plans/Q1 goals.md", "Notes (conflict).md", "A (conflict, Laptop, soon).md", "A (conflict, Laptop, 2026-12-01 x).md", " (conflict, Laptop, 2026-12-01).md", "A (conflict, Laptop, 2026-12-01)/B.md"] {
            assert_eq!(parse(other), None, "{other}");
        }
    }

    #[test]
    fn a_copy_kept_as_a_note_gets_a_plain_name() {
        let c = parse("Plans/Q1 goals (conflict, Laptop, 2026-12-01).md").unwrap();
        assert_eq!(kept(&c, &|_| false), "Plans/Q1 goals (copy from Laptop).md");
        assert_eq!(kept(&c, &|p| p == "Plans/Q1 goals (copy from Laptop).md"), "Plans/Q1 goals (copy from Laptop 2).md");
        assert_eq!(parse(&kept(&c, &|_| false)), None, "it's no longer a copy to resolve");
    }
}
