//! What a display says it can show, from its EDID (VESA E-EDID 1.4) and the CTA-861-H
//! extension blocks after it: its primaries, whether it takes BT.2020 and HDR signals, and how
//! bright it gets.

#![allow(dead_code)]

use super::Primaries;

/// What the EDID says about color. Anything missing or malformed is left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edid {
    /// The panel's primaries and white (base block bytes 25 to 34), when given.
    pub primaries: Option<Primaries>,
    /// It takes BT.2020 RGB (the Colorimetry Data Block).
    pub bt2020_rgb: bool,
    /// It takes SMPTE ST 2084 (PQ) and HLG signals (the HDR Static Metadata Data Block).
    pub pq: bool,
    pub hlg: bool,
    /// The brightest content it wants (its peak), the brightest frame average and the darkest
    /// black, in cd/m², when given.
    pub max_luminance: Option<f64>,
    pub max_fall: Option<f64>,
    pub min_luminance: Option<f64>,
}

const HEADER: [u8; 8] = [0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00];

/// Reads an EDID. Short or garbled input gives what could be read, never a panic.
pub fn parse(bytes: &[u8]) -> Edid {
    let mut edid = Edid::default();
    if bytes.len() < 128 || bytes[..8] != HEADER {
        return edid;
    }
    edid.primaries = primaries(&bytes[25..35]);
    let extensions = bytes[126] as usize;
    for block in bytes[128..].chunks_exact(128).take(extensions) {
        if block[0] == 0x02 {
            cta(block, &mut edid);
        }
    }
    edid
}

/// The ten bytes of chromaticity: two low bits each in the first two, then the high eight.
fn primaries(c: &[u8]) -> Option<Primaries> {
    let low = |byte: u8, shift: u8| ((byte >> shift) & 3) as u16;
    let v = |hi: u8, lo: u16| ((hi as u16) << 2 | lo) as f64 / 1024.0;
    let p = Primaries { r: [v(c[2], low(c[0], 6)), v(c[3], low(c[0], 4))], g: [v(c[4], low(c[0], 2)), v(c[5], low(c[0], 0))], b: [v(c[6], low(c[1], 6)), v(c[7], low(c[1], 4))], w: [v(c[8], low(c[1], 2)), v(c[9], low(c[1], 0))] };
    let ok = [p.r, p.g, p.b, p.w].iter().all(|xy| xy[1] > 0.0 && xy[0] + xy[1] <= 1.0);
    ok.then_some(p)
}

/// A CTA-861 extension: its data block collection runs from byte 4 to the byte its third byte
/// names (where the detailed timings start).
fn cta(block: &[u8], edid: &mut Edid) {
    let end = (block[2] as usize).min(127);
    let mut at = 4;
    while at < end {
        let tag = block[at] >> 5;
        let len = (block[at] & 0x1f) as usize;
        let Some(data) = block.get(at + 1..at + 1 + len).filter(|_| at + 1 + len <= end) else { break };
        if tag == 7 && !data.is_empty() {
            extended(data[0], &data[1..], edid);
        }
        at += 1 + len;
    }
}

/// An extended-tag data block's payload, after its extended tag.
fn extended(tag: u8, d: &[u8], edid: &mut Edid) {
    match tag {
        // Colorimetry: BT2020_RGB is the top bit of its first byte.
        0x05 => edid.bt2020_rgb |= d.first().is_some_and(|b| b & 0x80 != 0),
        // HDR Static Metadata: the EOTFs (bit 2 ST 2084, bit 3 HLG), the metadata kinds, then
        // the optional luminance code values.
        0x06 => {
            let eotf = d.first().copied().unwrap_or(0);
            edid.pq |= eotf & 0x04 != 0;
            edid.hlg |= eotf & 0x08 != 0;
            let code = |i: usize| d.get(i).copied().filter(|c| *c != 0);
            let peak = code(2).map(|cv| 50.0 * 2f64.powf(cv as f64 / 32.0));
            edid.max_luminance = peak.or(edid.max_luminance);
            edid.max_fall = code(3).map(|cv| 50.0 * 2f64.powf(cv as f64 / 32.0)).or(edid.max_fall);
            if let (Some(max), Some(cv)) = (peak, d.get(4)) {
                edid.min_luminance = Some(max * (*cv as f64 / 255.0).powi(2) / 100.0);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A base block with sRGB-ish primaries, and `extensions` extension blocks.
    pub(crate) fn base(extensions: u8) -> Vec<u8> {
        let mut b = vec![0u8; 128];
        b[..8].copy_from_slice(&HEADER);
        // Red 0.640 0.330, green 0.300 0.600, blue 0.150 0.060, white 0.3125 0.3291, in 1024ths.
        let v = [655u16, 338, 307, 614, 154, 61, 320, 337];
        let lo = |i: usize| (v[i] & 3) as u8;
        b[25] = lo(0) << 6 | lo(1) << 4 | lo(2) << 2 | lo(3);
        b[26] = lo(4) << 6 | lo(5) << 4 | lo(6) << 2 | lo(7);
        for i in 0..8 {
            b[27 + i] = (v[i] >> 2) as u8;
        }
        b[126] = extensions;
        b
    }

    /// A CTA-861 block holding `blocks` (each a data block with its header byte).
    pub(crate) fn cta_block(blocks: &[Vec<u8>]) -> Vec<u8> {
        let mut c = vec![0x02, 0x03, 0, 0];
        blocks.iter().for_each(|b| c.extend(b));
        c[2] = c.len() as u8;
        c.resize(128, 0);
        c
    }

    pub(crate) fn hdr_block(eotf: u8, codes: &[u8]) -> Vec<u8> {
        let mut b = vec![0xe0 | (3 + codes.len()) as u8, 0x06, eotf, 0x01];
        b.extend(codes);
        b
    }

    #[test]
    fn reads_primaries() {
        let e = parse(&base(0));
        let p = e.primaries.unwrap();
        assert!((p.r[0] - 0.640).abs() < 1e-3 && (p.r[1] - 0.330).abs() < 1e-3);
        assert!((p.g[1] - 0.600).abs() < 1e-3 && (p.b[0] - 0.150).abs() < 1e-3);
        assert!((p.w[0] - 0.3125).abs() < 1e-3 && (p.w[1] - 0.3291).abs() < 1e-3);
        assert!(!e.pq && !e.bt2020_rgb && e.max_luminance.is_none());
    }

    #[test]
    fn reads_hdr_blocks() {
        let mut bytes = base(2);
        bytes.extend(cta_block(&[vec![0x43, 0x10, 0x04, 0x03], vec![0xe3, 0x05, 0xc0, 0x00], hdr_block(0x0d, &[]), vec![0x23, 0x09, 0x07, 0x07]]));
        // 96 → 50·2³ = 400 cd/m², frame average 64 → 200, min 26 → 400·(26/255)²/100.
        bytes.extend(cta_block(&[hdr_block(0x05, &[96, 64, 26])]));
        let e = parse(&bytes);
        assert!(e.bt2020_rgb && e.pq && e.hlg);
        assert!((e.max_luminance.unwrap() - 400.0).abs() < 1e-9);
        assert!((e.max_fall.unwrap() - 200.0).abs() < 1e-9);
        assert!((e.min_luminance.unwrap() - 400.0 * (26.0f64 / 255.0).powi(2) / 100.0).abs() < 1e-9);
    }

    #[test]
    fn short_and_garbled_input() {
        assert_eq!(parse(&[]), Edid::default());
        assert_eq!(parse(&base(0)[..100]), Edid::default());
        let mut bytes = base(3);
        bytes.extend(cta_block(&[hdr_block(0x04, &[96])]));
        // Says three extensions, has one: the one there is read.
        assert!(parse(&bytes).pq);
        let mut bad = base(1);
        let mut c = vec![0x02, 0x03, 200, 0, 0xff, 0x06];
        c.resize(128, 0xff);
        bad.extend(c);
        let _ = parse(&bad);
        let mut seed = 0x2545f4914f6cdd1du64;
        for _ in 0..3000 {
            let mut b = base(2);
            b.extend((0..256).map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed as u8
            }));
            b[128] = 0x02;
            let _ = parse(&b);
        }
    }
}
