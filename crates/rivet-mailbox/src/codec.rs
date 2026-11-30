//! The encodings mail is written in: base64 and quoted-printable for bodies, RFC 2047's encoded
//! words for headers, character sets, and IMAP's modified UTF-7 for folder names.

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Base64 (RFC 4648), padded.
pub fn b64(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() { B64[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// Base64 in lines of 76, as a message body carries it.
pub fn b64_lines(data: &[u8]) -> String {
    let s = b64(data);
    let mut out = String::with_capacity(s.len() + s.len() / 76 * 2 + 2);
    for line in s.as_bytes().chunks(76) {
        out.push_str(std::str::from_utf8(line).unwrap_or_default());
        out.push_str("\r\n");
    }
    out
}

/// Base64 read back; what isn't base64 (line ends, spaces) is skipped.
pub fn unb64(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for &c in s {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            _ => continue,
        } as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits & 0xff) as u8);
        }
    }
    out
}

fn hex(c: u8) -> Option<u8> {
    (c as char).to_digit(16).map(|d| d as u8)
}

/// Quoted-printable read back (RFC 2045). `header`: the header form, where `_` is a space.
pub fn unqp(s: &[u8], header: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        match s[i] {
            b'=' if s.get(i + 1).copied().and_then(hex).is_some() && s.get(i + 2).copied().and_then(hex).is_some() => {
                out.push(hex(s[i + 1]).unwrap_or(0) << 4 | hex(s[i + 2]).unwrap_or(0));
                i += 3;
            }
            b'=' if s.get(i + 1) == Some(&b'\r') && s.get(i + 2) == Some(&b'\n') => i += 3,
            b'=' if s.get(i + 1) == Some(&b'\n') => i += 2,
            b'_' if header => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

/// Quoted-printable for a body of text (lines of at most 76, CRLF line ends).
pub fn qp(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 10);
    for (n, line) in text.split('\n').enumerate() {
        if n > 0 {
            out.push_str("\r\n");
        }
        let line = line.strip_suffix('\r').unwrap_or(line);
        let bytes = line.as_bytes();
        let mut len = 0;
        for (i, &b) in bytes.iter().enumerate() {
            let last = i + 1 == bytes.len();
            let plain = (b == b' ' || b == b'\t') && !last || (33..=126).contains(&b) && b != b'=';
            let piece = if plain { (b as char).to_string() } else { format!("={b:02X}") };
            if len + piece.len() > 75 {
                out.push_str("=\r\n");
                len = 0;
            }
            out.push_str(&piece);
            len += piece.len();
        }
    }
    out
}

/// Text in a character set, by its label (`utf-8`, `iso-8859-1`, `windows-1252`, `shift_jis`…).
/// An unknown label is read as UTF-8, with what isn't replaced.
pub fn decode(bytes: &[u8], charset: &str) -> String {
    let enc = encoding_rs::Encoding::for_label(charset.trim().as_bytes()).unwrap_or(encoding_rs::UTF_8);
    // US-ASCII is labelled windows-1252 by the Encoding Standard, which reads it the same.
    enc.decode_without_bom_handling(bytes).0.into_owned()
}

/// A header's value with its encoded words (`=?utf-8?B?…?=`) decoded. Spaces between two encoded
/// words are dropped, as RFC 2047 says.
pub fn decode_words(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    let mut after_word = false;
    while let Some(start) = rest.find("=?") {
        let (before, from) = rest.split_at(start);
        let Some((word, len)) = encoded_word(from) else {
            out.push_str(before);
            out.push_str("=?");
            rest = &from[2..];
            after_word = false;
            continue;
        };
        if !(after_word && before.trim().is_empty()) {
            out.push_str(before);
        }
        out.push_str(&word);
        rest = &from[len..];
        after_word = true;
    }
    out.push_str(rest);
    out
}

/// One encoded word at the start of `s`: its text and how long it was.
fn encoded_word(s: &str) -> Option<(String, usize)> {
    let body = s.strip_prefix("=?")?;
    let (charset, body) = body.split_once('?')?;
    let (enc, body) = body.split_once('?')?;
    let end = body.find("?=")?;
    let text = &body[..end];
    if text.contains(' ') {
        return None;
    }
    let bytes = match enc {
        "B" | "b" => unb64(text.as_bytes()),
        "Q" | "q" => unqp(text.as_bytes(), true),
        _ => return None,
    };
    // A language may follow the charset (`utf-8*en`).
    let charset = charset.split('*').next().unwrap_or(charset);
    let whole = 2 + s[2..].find('?')? + 1 + enc.len() + 1 + end + 2;
    Some((decode(&bytes, charset), whole))
}

/// A header's value made safe for a header: as it is when it's plain ASCII, else as encoded
/// words of UTF-8 (base64, in pieces short enough for a line).
pub fn encode_words(s: &str) -> String {
    if s.bytes().all(|b| (32..127).contains(&b)) {
        return s.to_string();
    }
    let mut words = Vec::new();
    let mut piece = String::new();
    for c in s.chars() {
        if piece.len() + c.len_utf8() > 45 {
            words.push(format!("=?UTF-8?B?{}?=", b64(piece.as_bytes())));
            piece.clear();
        }
        piece.push(c);
    }
    if !piece.is_empty() {
        words.push(format!("=?UTF-8?B?{}?=", b64(piece.as_bytes())));
    }
    words.join("\r\n ")
}

/// A folder's name as IMAP sends it (modified UTF-7, RFC 3501 §5.1.3), made readable.
pub fn utf7_decode(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let Some(end) = after.find('-') else {
            out.push_str(&rest[i..]);
            return out;
        };
        let b = &after[..end];
        if b.is_empty() {
            out.push('&');
        } else {
            let bytes = unb64(b.replace(',', "/").as_bytes());
            let units: Vec<u16> = bytes.chunks(2).filter(|c| c.len() == 2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
            out.push_str(&String::from_utf16_lossy(&units));
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

/// A folder's name as IMAP wants it.
pub fn utf7_encode(s: &str) -> String {
    let mut out = String::new();
    let mut run: Vec<u16> = Vec::new();
    let flush = |run: &mut Vec<u16>, out: &mut String| {
        if !run.is_empty() {
            let bytes: Vec<u8> = run.iter().flat_map(|u| u.to_be_bytes()).collect();
            out.push('&');
            out.push_str(b64(&bytes).trim_end_matches('=').replace('/', ",").as_str());
            out.push('-');
            run.clear();
        }
    };
    for c in s.chars() {
        if (' '..='~').contains(&c) {
            flush(&mut run, &mut out);
            if c == '&' {
                out.push_str("&-");
            } else {
                out.push(c);
            }
        } else {
            let mut buf = [0u16; 2];
            run.extend_from_slice(c.encode_utf16(&mut buf));
        }
    }
    flush(&mut run, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trips() {
        for s in [&b""[..], b"f", b"fo", b"foo", b"foob", b"fooba", b"foobar", &[0u8, 255, 128, 7][..]] {
            assert_eq!(unb64(b64(s).as_bytes()), s);
        }
        assert_eq!(b64(b"foobar"), "Zm9vYmFy");
        assert_eq!(b64(b"fo"), "Zm8=");
        assert_eq!(unb64(b"Zm9v\r\nYmFy"), b"foobar");
    }

    #[test]
    fn quoted_printable_round_trips() {
        assert_eq!(unqp(b"caf=C3=A9 =\r\nau lait", false), "café au lait".as_bytes());
        assert_eq!(unqp(b"a_b=3F", true), b"a b?");
        let text = "Café, ".repeat(30) + "\nline two = ok \n";
        let enc = qp(&text);
        assert!(enc.lines().all(|l| l.len() <= 76), "{enc}");
        assert_eq!(String::from_utf8(unqp(enc.as_bytes(), false)).unwrap(), text.replace('\n', "\r\n"));
    }

    #[test]
    fn encoded_words_are_read_and_written() {
        assert_eq!(decode_words("=?utf-8?B?Q2Fmw6k=?= =?utf-8?Q?_au_lait?="), "Café au lait");
        assert_eq!(decode_words("Re: =?ISO-8859-1?Q?Andr=E9?= Pirard"), "Re: André Pirard");
        assert_eq!(decode_words("plain =? not a word"), "plain =? not a word");
        assert_eq!(decode_words("=?iso-2022-jp?B?GyRCJEgkahsoQg==?="), "とり");
        let long = "Ünïcödé ".repeat(12);
        assert_eq!(decode_words(&encode_words(&long).replace("\r\n", "")), long);
        assert_eq!(encode_words("plain"), "plain");
    }

    #[test]
    fn folder_names_in_modified_utf7() {
        assert_eq!(utf7_decode("&ZeVnLIqe-"), "日本語");
        assert_eq!(utf7_decode("Entw&APw-rfe"), "Entwürfe");
        assert_eq!(utf7_decode("A &- B"), "A & B");
        for s in ["Entwürfe", "日本語", "A & B", "[Gmail]/Sent Mail"] {
            assert_eq!(utf7_decode(&utf7_encode(s)), s);
        }
        assert_eq!(utf7_encode("Entwürfe"), "Entw&APw-rfe");
    }
}
