//! What the live view's program in a computer says, read by whoever shows the screen: Rivet
//! Cloud for a browser, and a window on this machine for a computer that runs here. The program
//! is `rivet-computer-session view`, started through [crate::Computer::pipe], and its side is
//! described there.

use std::io::BufRead;

use serde_json::Value;

/// The program in the computer whose standard output [read] reads.
pub const PROGRAM: [&str; 2] = ["rivet-computer-session", "view"];
/// The biggest message taken; a whole 1280x800 screen is well under it.
pub const MESSAGE_MAX: u64 = 12 * 1024 * 1024;
/// The longest line of JSON a message starts with, its line break included.
pub const HEAD_MAX: usize = 64 * 1024;

/// The next message: its line of JSON, and the bytes that follow it (a PNG for a frame). None
/// when the program ended, or said something that isn't a message, such as a line longer than
/// [HEAD_MAX].
pub fn read(from: &mut impl BufRead) -> Option<(Value, Vec<u8>)> {
    let line = crate::line(from, HEAD_MAX)?;
    let head: Value = serde_json::from_str(line.trim()).ok()?;
    let n = head["bytes"].as_u64().unwrap_or(0);
    if n > MESSAGE_MAX {
        return None;
    }
    let mut bytes = vec![0; n as usize];
    from.read_exact(&mut bytes).ok()?;
    Some((head, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_read_one_after_another_until_the_program_ends() {
        let mut out: &[u8] = b"{\"bytes\":0,\"size\":[1280,800]}\n{\"bytes\":4,\"frame\":0,\"x\":2}\n\x89PNG{\"bytes\":0,\"error\":\"The view doesn't know dance.\"}\n";
        let (head, bytes) = read(&mut out).unwrap();
        assert_eq!((head["size"][0].as_u64(), bytes.len()), (Some(1280), 0));
        let (head, bytes) = read(&mut out).unwrap();
        assert_eq!((head["x"].as_u64(), &bytes[..]), (Some(2), &b"\x89PNG"[..]));
        assert_eq!(read(&mut out).unwrap().0["error"], "The view doesn't know dance.");
        assert!(read(&mut out).is_none());
    }

    #[test]
    fn a_message_cut_short_or_too_big_ends_the_reading() {
        assert!(read(&mut &b"{\"bytes\":9,\"frame\":1}\nshort"[..]).is_none());
        assert!(read(&mut &b"not a message\n"[..]).is_none());
        let big = format!("{{\"bytes\":{}}}\n", MESSAGE_MAX + 1);
        assert!(read(&mut big.as_bytes()).is_none());
    }

    #[test]
    fn a_line_without_end_is_never_held_whole() {
        let mut endless = std::io::BufReader::new(std::io::repeat(b'{'));
        assert!(read(&mut endless).is_none(), "it stops at the most a line may be");
        let long = format!("{{\"bytes\":0,\"pad\":\"{}\"}}\n", "x".repeat(HEAD_MAX));
        assert!(read(&mut long.as_bytes()).is_none());
        let fits = format!("{{\"bytes\":0,\"pad\":\"{}\"}}\n", "x".repeat(HEAD_MAX - 100));
        assert!(read(&mut fits.as_bytes()).is_some());
    }
}
