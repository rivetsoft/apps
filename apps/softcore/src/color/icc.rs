//! Reading a display's ICC profile (ICC.1:2010, v4.4, and the v2.4 tags displays still ship):
//! its white, the panel's colorants and tone curves (a matrix and shaper profile), and the
//! calibration curves Apple's `vcgt` tag holds for the video card's gamma table.

// Parts of a profile Softcore doesn't use yet are read too, and checked by the tests.
#![cfg_attr(not(test), allow(dead_code))]


/// One channel's tone curve: from 0 to 1 of signal to 0 to 1 of light.
#[derive(Clone, Debug, PartialEq)]
pub enum Curve {
    /// `curv` with no entries.
    Identity,
    /// `curv` with one entry: a pure power.
    Gamma(f64),
    /// `curv` with entries, spread evenly over 0 to 1, each 0 to 1.
    Table(Vec<f64>),
    /// `para`: function type 0 to 4 and its parameters g, a, b, c, d, e, f (unused ones 0).
    Param { kind: u16, p: [f64; 7] },
}

impl Curve {
    /// The light for a signal `x` (clamped to 0 to 1).
    pub fn eval(&self, x: f64) -> f64 {
        let x = x.clamp(0.0, 1.0);
        match self {
            Curve::Identity => x,
            Curve::Gamma(g) => x.powf(*g),
            Curve::Table(t) => lut_eval(t, x),
            Curve::Param { kind, p } => {
                let [g, a, b, c, d, e, f] = *p;
                let pow = |v: f64| if v > 0.0 { v.powf(g) } else { 0.0 };
                let y = match kind {
                    0 => pow(x),
                    1 => pow(a * x + b),
                    2 => {
                        if a * x + b >= 0.0 {
                            pow(a * x + b) + c
                        } else {
                            c
                        }
                    }
                    3 => {
                        if x >= d {
                            pow(a * x + b)
                        } else {
                            c * x
                        }
                    }
                    _ => {
                        if x >= d {
                            pow(a * x + b) + e
                        } else {
                            c * x + f
                        }
                    }
                };
                y.clamp(0.0, 1.0)
            }
        }
    }

    /// The signal that gives light `y`: the inverse of `eval`, taking the curve as monotonic
    /// (rising or falling); flat stretches give their first signal.
    pub fn eval_inverse(&self, y: f64) -> f64 {
        match self {
            Curve::Identity => y.clamp(0.0, 1.0),
            Curve::Gamma(g) if *g > 0.0 => y.clamp(0.0, 1.0).powf(1.0 / g),
            _ => {
                let rising = self.eval(1.0) >= self.eval(0.0);
                let (mut lo, mut hi) = (0.0f64, 1.0f64);
                for _ in 0..48 {
                    let mid = 0.5 * (lo + hi);
                    if (self.eval(mid) < y) == rising {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                if rising { hi } else { lo }
            }
        }
    }
}

/// A table spread evenly over 0 to 1, read at `x` with straight lines between its entries.
pub fn lut_eval(t: &[f64], x: f64) -> f64 {
    match t.len() {
        0 => x,
        1 => t[0],
        n => {
            let pos = x.clamp(0.0, 1.0) * (n - 1) as f64;
            let i = (pos.floor() as usize).min(n - 2);
            let f = pos - i as f64;
            t[i] + (t[i + 1] - t[i]) * f
        }
    }
}

/// What a display profile says.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    /// Its name: the `desc` tag (v2's ASCII, or v4's first `mluc` record); empty when it has none.
    pub description: String,
    /// The media white point (`wtpt`) as XYZ; D50 when the tag is missing.
    pub white: [f64; 3],
    /// The red, green and blue colorants (`rXYZ`, `gXYZ`, `bXYZ`) as XYZ, adapted to D50 as the
    /// profile stores them. None for a profile without all three.
    pub colorants: Option<[[f64; 3]; 3]>,
    /// The red, green and blue tone curves (`rTRC`, `gTRC`, `bTRC`). None without all three.
    pub trc: Option<[Curve; 3]>,
    /// The calibration curves for the video card (`vcgt`), each a table from 0 to 1 spread
    /// evenly over 0 to 1 (as stored, or 1024 points for the formula kind).
    pub vcgt: Option<[Vec<f64>; 3]>,
}

impl Profile {
    /// Whether it's a matrix and shaper profile, the kind the display hardware can apply.
    pub fn matrix_shaper(&self) -> bool {
        self.colorants.is_some() && self.trc.is_some()
    }
}

/// The ICC connection space's white, D50, as XYZ.
pub const PCS_WHITE: [f64; 3] = [0.9642, 1.0, 0.8249];

fn sig(s: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*s)
}

/// Bounds-checked big-endian reads.
struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn slice(&self, at: usize, len: usize) -> Result<&'a [u8], String> {
        at.checked_add(len).and_then(|end| self.0.get(at..end)).ok_or_else(|| format!("{len} bytes at {at} run past the end"))
    }

    fn u16(&self, at: usize) -> Result<u16, String> {
        Ok(u16::from_be_bytes(self.slice(at, 2)?.try_into().unwrap_or_default()))
    }

    fn u32(&self, at: usize) -> Result<u32, String> {
        Ok(u32::from_be_bytes(self.slice(at, 4)?.try_into().unwrap_or_default()))
    }

    /// An s15Fixed16Number.
    fn s15(&self, at: usize) -> Result<f64, String> {
        Ok(self.u32(at)? as i32 as f64 / 65536.0)
    }

    fn xyz(&self, at: usize) -> Result<[f64; 3], String> {
        Ok([self.s15(at)?, self.s15(at + 4)?, self.s15(at + 8)?])
    }
}

/// Reads a profile. Errors (never panics) on anything malformed: a short or inconsistent
/// header, a tag past the end, a tag of the wrong type or size.
pub fn parse(bytes: &[u8]) -> Result<Profile, String> {
    let all = Bytes(bytes);
    let size = all.u32(0).map_err(|_| "shorter than a profile header".to_string())? as usize;
    if size < 132 || size > bytes.len() {
        return Err(format!("the header says {size} bytes, there are {}", bytes.len()));
    }
    let b = Bytes(&bytes[..size]);
    if b.u32(36)? != sig(b"acsp") {
        return Err("not an ICC profile (no acsp)".into());
    }
    if b.u32(16)? != sig(b"RGB ") {
        return Err("not an RGB profile".into());
    }
    let pcs = b.u32(20)?;
    if pcs != sig(b"XYZ ") && pcs != sig(b"Lab ") {
        return Err("its connection space is neither XYZ nor Lab".into());
    }
    let count = b.u32(128)? as usize;
    if count > (size - 132) / 12 {
        return Err(format!("{count} tags can't fit"));
    }
    let mut tags = Vec::with_capacity(count);
    for i in 0..count {
        let at = 132 + 12 * i;
        let (s, off, len) = (b.u32(at)?, b.u32(at + 4)? as usize, b.u32(at + 8)? as usize);
        if len < 8 {
            return Err(format!("tag {i} is too small"));
        }
        tags.push((s, Bytes(b.slice(off, len)?)));
    }
    let tag = |s: &[u8; 4]| tags.iter().find(|(t, _)| *t == sig(s)).map(|(_, d)| d);
    let typ = |d: &Bytes| d.u32(0).unwrap_or(0);

    let xyz = |s: &[u8; 4]| -> Result<Option<[f64; 3]>, String> {
        match tag(s) {
            None => Ok(None),
            Some(d) if typ(d) == sig(b"XYZ ") => d.xyz(8).map(Some),
            Some(_) => Err(format!("{} isn't XYZ", String::from_utf8_lossy(s))),
        }
    };
    let white = xyz(b"wtpt")?.unwrap_or(PCS_WHITE);
    let colorants = match (xyz(b"rXYZ")?, xyz(b"gXYZ")?, xyz(b"bXYZ")?) {
        (Some(r), Some(g), Some(bl)) => Some([r, g, bl]),
        _ => None,
    };
    let curve = |s: &[u8; 4]| tag(s).map(curve).transpose();
    let trc = match (curve(b"rTRC")?, curve(b"gTRC")?, curve(b"bTRC")?) {
        (Some(r), Some(g), Some(bl)) => Some([r, g, bl]),
        _ => None,
    };
    let description = match tag(b"desc") {
        Some(d) => description(d)?,
        None => String::new(),
    };
    let vcgt = tag(b"vcgt").map(vcgt).transpose()?;
    Ok(Profile { description, white, colorants, trc, vcgt })
}

fn curve(d: &Bytes) -> Result<Curve, String> {
    let t = d.u32(0)?;
    if t == sig(b"curv") {
        let n = d.u32(8)? as usize;
        let data = d.slice(12, n.checked_mul(2).ok_or("curv is too long")?)?;
        let v: Vec<f64> = data.as_chunks::<2>().0.iter().map(|c| u16::from_be_bytes(*c) as f64).collect();
        return Ok(match n {
            0 => Curve::Identity,
            1 => Curve::Gamma(v[0] / 256.0),
            _ => Curve::Table(v.into_iter().map(|x| x / 65535.0).collect()),
        });
    }
    if t == sig(b"para") {
        let kind = d.u16(8)?;
        let n = match kind {
            0 => 1,
            1 => 3,
            2 => 4,
            3 => 5,
            4 => 7,
            _ => return Err(format!("para function type {kind}")),
        };
        let mut p = [0.0; 7];
        for (i, v) in p.iter_mut().take(n).enumerate() {
            *v = d.s15(12 + 4 * i)?;
        }
        return Ok(Curve::Param { kind, p });
    }
    Err("a tone curve that's neither curv nor para".into())
}

fn description(d: &Bytes) -> Result<String, String> {
    let t = d.u32(0)?;
    if t == sig(b"desc") {
        let n = d.u32(8)? as usize;
        let s = d.slice(12, n)?;
        let end = s.iter().position(|c| *c == 0).unwrap_or(s.len());
        return Ok(String::from_utf8_lossy(&s[..end]).into_owned());
    }
    if t == sig(b"mluc") {
        if d.u32(8)? == 0 {
            return Ok(String::new());
        }
        let (len, off) = (d.u32(20)? as usize, d.u32(24)? as usize);
        let s = d.slice(off, len)?;
        let units: Vec<u16> = s.as_chunks::<2>().0.iter().map(|c| u16::from_be_bytes(*c)).collect();
        return Ok(String::from_utf16_lossy(&units).trim_end_matches('\0').to_string());
    }
    Err("desc is neither textDescription nor mluc".into())
}

fn vcgt(d: &Bytes) -> Result<[Vec<f64>; 3], String> {
    match d.u32(8)? {
        0 => {
            let (channels, n, width) = (d.u16(12)? as usize, d.u16(14)? as usize, d.u16(16)? as usize);
            if !(1..=3).contains(&channels) || n < 2 || !(1..=2).contains(&width) {
                return Err(format!("vcgt table of {channels} channels, {n} entries of {width} bytes"));
            }
            let data = d.slice(18, channels * n * width)?;
            let max = if width == 1 { 255.0 } else { 65535.0 };
            let read = |c: usize| -> Vec<f64> {
                (0..n)
                    .map(|i| {
                        let at = (c * n + i) * width;
                        let v = if width == 1 { data[at] as f64 } else { u16::from_be_bytes([data[at], data[at + 1]]) as f64 };
                        v / max
                    })
                    .collect()
            };
            Ok([read(0), read(1.min(channels - 1)), read(2.min(channels - 1))])
        }
        1 => {
            let mut out: [Vec<f64>; 3] = Default::default();
            for (c, table) in out.iter_mut().enumerate() {
                let at = 12 + 12 * c;
                let (g, lo, hi) = (d.s15(at)?, d.s15(at + 4)?, d.s15(at + 8)?);
                if g.is_nan() || g <= 0.0 {
                    return Err(format!("vcgt gamma {g}"));
                }
                *table = (0..1024).map(|i| (lo + (hi - lo) * (i as f64 / 1023.0).powf(g)).clamp(0.0, 1.0)).collect();
            }
            Ok(out)
        }
        k => Err(format!("vcgt kind {k}")),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Builds a profile from its tags, for tests.
    pub(crate) fn build(class: &[u8; 4], tags: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
        let mut head = vec![0u8; 128];
        head[8..12].copy_from_slice(&[4, 0x40, 0, 0]);
        head[12..16].copy_from_slice(class);
        head[16..20].copy_from_slice(b"RGB ");
        head[20..24].copy_from_slice(b"XYZ ");
        head[36..40].copy_from_slice(b"acsp");
        head.extend((tags.len() as u32).to_be_bytes());
        let mut data = Vec::new();
        let start = 132 + 12 * tags.len();
        for (s, d) in tags {
            head.extend(*s);
            head.extend(((start + data.len()) as u32).to_be_bytes());
            head.extend((d.len() as u32).to_be_bytes());
            data.extend(d);
            while data.len() % 4 != 0 {
                data.push(0);
            }
        }
        head.extend(data);
        let n = head.len() as u32;
        head[0..4].copy_from_slice(&n.to_be_bytes());
        head
    }

    fn s15(v: f64) -> [u8; 4] {
        ((v * 65536.0).round() as i32).to_be_bytes()
    }

    pub(crate) fn xyz_tag(v: [f64; 3]) -> Vec<u8> {
        let mut d = b"XYZ \0\0\0\0".to_vec();
        v.iter().for_each(|c| d.extend(s15(*c)));
        d
    }

    pub(crate) fn para_tag(kind: u16, p: &[f64]) -> Vec<u8> {
        let mut d = b"para\0\0\0\0".to_vec();
        d.extend(kind.to_be_bytes());
        d.extend([0, 0]);
        p.iter().for_each(|c| d.extend(s15(*c)));
        d
    }

    fn curv_tag(v: &[u16]) -> Vec<u8> {
        let mut d = b"curv\0\0\0\0".to_vec();
        d.extend((v.len() as u32).to_be_bytes());
        v.iter().for_each(|c| d.extend(c.to_be_bytes()));
        d
    }

    pub(crate) fn vcgt_table(channels: &[Vec<u16>]) -> Vec<u8> {
        let mut d = b"vcgt\0\0\0\0".to_vec();
        d.extend(0u32.to_be_bytes());
        d.extend((channels.len() as u16).to_be_bytes());
        d.extend((channels[0].len() as u16).to_be_bytes());
        d.extend(2u16.to_be_bytes());
        channels.iter().flatten().for_each(|c| d.extend(c.to_be_bytes()));
        d
    }

    fn mluc(text: &str) -> Vec<u8> {
        let mut d = b"mluc\0\0\0\0".to_vec();
        d.extend(1u32.to_be_bytes());
        d.extend(12u32.to_be_bytes());
        d.extend(b"enUS");
        let units: Vec<u8> = text.encode_utf16().flat_map(|u| u.to_be_bytes()).collect();
        d.extend((units.len() as u32).to_be_bytes());
        d.extend(28u32.to_be_bytes());
        d.extend(units);
        d
    }

    /// sRGB's colorants, adapted to D50 by Bradford, as an sRGB profile stores them.
    pub(crate) fn srgb_colorants() -> [[f64; 3]; 3] {
        use crate::color::math::{bradford, rgb_to_xyz};
        use crate::color::{D50, D65, Primaries};
        let m = bradford(D65, D50).mul(&rgb_to_xyz(&Primaries::SRGB));
        [0, 1, 2].map(|c| [m.0[0][c], m.0[1][c], m.0[2][c]])
    }

    /// An sRGB-like v4 profile: sRGB's colorants, its curve as `para` type 3, and an identity
    /// `vcgt` table.
    pub(crate) fn srgb_profile() -> Vec<u8> {
        let c = srgb_colorants();
        let trc = para_tag(3, &[2.4, 1.0 / 1.055, 0.055 / 1.055, 1.0 / 12.92, 0.04045]);
        let ramp: Vec<u16> = (0..256).map(|i| (i * 65535 / 255) as u16).collect();
        build(b"mntr", &[(b"desc", mluc("sRGB test")), (b"wtpt", xyz_tag(PCS_WHITE)), (b"rXYZ", xyz_tag(c[0])), (b"gXYZ", xyz_tag(c[1])), (b"bXYZ", xyz_tag(c[2])), (b"rTRC", trc.clone()), (b"gTRC", trc.clone()), (b"bTRC", trc), (b"vcgt", vcgt_table(&[ramp.clone(), ramp.clone(), ramp]))])
    }

    #[test]
    fn reads_an_srgb_profile() {
        let p = parse(&srgb_profile()).unwrap();
        assert_eq!(p.description, "sRGB test");
        assert!(p.matrix_shaper());
        let c = p.colorants.unwrap();
        let want = srgb_colorants();
        for i in 0..3 {
            for j in 0..3 {
                assert!((c[i][j] - want[i][j]).abs() < 1e-4, "{c:?}");
            }
        }
        // Each colorant sums to the D50 white.
        assert!(((0..3).map(|i| c[i][1]).sum::<f64>() - 1.0).abs() < 1e-3);
        let trc = p.trc.unwrap();
        assert!((trc[0].eval(0.5) - 0.21404).abs() < 1e-4);
        assert!((trc[1].eval(0.02) - 0.02 / 12.92).abs() < 1e-4);
        assert!((trc[2].eval_inverse(0.21404) - 0.5).abs() < 1e-4);
        let v = p.vcgt.unwrap();
        assert_eq!(v[0].len(), 256);
        assert!((v[2][128] - 128.0 / 255.0).abs() < 1e-4);
        assert!((p.white[0] - 0.9642).abs() < 1e-4);
    }

    #[test]
    fn reads_v2_tags_and_curve_kinds() {
        let mut desc = b"desc\0\0\0\0".to_vec();
        desc.extend(6u32.to_be_bytes());
        desc.extend(b"Panel\0");
        desc.extend([0u8; 79]);
        let mut formula = b"vcgt\0\0\0\0".to_vec();
        formula.extend(1u32.to_be_bytes());
        for (g, lo, hi) in [(1.0, 0.0, 1.0), (2.0, 0.0, 1.0), (1.0, 0.1, 0.9)] {
            formula.extend(s15(g));
            formula.extend(s15(lo));
            formula.extend(s15(hi));
        }
        let table: Vec<u16> = (0..5).map(|i| (i * i * 65535 / 16) as u16).collect();
        let bytes = build(b"mntr", &[(b"desc", desc), (b"rTRC", curv_tag(&[])), (b"gTRC", curv_tag(&[563])), (b"bTRC", curv_tag(&table)), (b"vcgt", formula)]);
        let p = parse(&bytes).unwrap();
        assert_eq!(p.description, "Panel");
        assert_eq!(p.colorants, None);
        assert_eq!(p.white, PCS_WHITE);
        let trc = p.trc.unwrap();
        assert_eq!(trc[0], Curve::Identity);
        assert!((trc[1].eval(0.5) - 0.5f64.powf(563.0 / 256.0)).abs() < 1e-12);
        assert!((trc[1].eval_inverse(trc[1].eval(0.3)) - 0.3).abs() < 1e-9);
        assert!((trc[2].eval(0.5) - 0.25).abs() < 1e-4);
        assert!((trc[2].eval(0.625) - (0.25 + 0.5 * (9.0 - 4.0) / 16.0)).abs() < 1e-4);
        assert!((trc[2].eval_inverse(0.25) - 0.5).abs() < 1e-4);
        let v = p.vcgt.unwrap();
        assert_eq!(v[0].len(), 1024);
        assert!((lut_eval(&v[1], 0.5) - 0.25).abs() < 1e-3);
        assert!((v[2][0] - 0.1).abs() < 1e-4 && (v[2][1023] - 0.9).abs() < 1e-4);
    }

    #[test]
    fn para_function_types() {
        let p = |kind: u16, v: &[f64]| {
            let mut a = [0.0; 7];
            a[..v.len()].copy_from_slice(v);
            Curve::Param { kind, p: a }
        };
        assert!((p(0, &[2.2]).eval(0.5) - 0.5f64.powf(2.2)).abs() < 1e-12);
        assert_eq!(p(1, &[1.0, 2.0, -1.0]).eval(0.25), 0.0);
        assert!((p(1, &[1.0, 2.0, -1.0]).eval(0.75) - 0.5).abs() < 1e-12);
        assert!((p(2, &[1.0, 1.0, 0.0, 0.1]).eval(0.5) - 0.6).abs() < 1e-12);
        assert!((p(4, &[1.0, 1.0, 0.0, 0.5, 0.5, 0.0, 0.1]).eval(0.2) - 0.2).abs() < 1e-12);
        let c = p(4, &[2.4, 1.0 / 1.055, 0.055 / 1.055, 1.0 / 12.92, 0.04045, 0.0, 0.0]);
        for i in 0..=20 {
            let x = i as f64 / 20.0;
            assert!((c.eval_inverse(c.eval(x)) - x).abs() < 1e-6);
        }
    }

    #[test]
    fn lut_only_profile_keeps_its_calibration() {
        let ramp: Vec<u16> = (0..16).map(|i| (i * 4000) as u16).collect();
        let bytes = build(b"mntr", &[(b"A2B0", b"mft2\0\0\0\0\0\0\0\0".to_vec()), (b"vcgt", vcgt_table(&[ramp]))]);
        let p = parse(&bytes).unwrap();
        assert!(p.colorants.is_none() && p.trc.is_none());
        let v = p.vcgt.unwrap();
        assert_eq!(v[0], v[2]);
        assert!((v[1][1] - 4000.0 / 65535.0).abs() < 1e-9);
    }

    #[test]
    fn rejects_malformed_profiles() {
        assert!(parse(&[]).is_err());
        let good = srgb_profile();
        for n in 0..good.len() {
            assert!(parse(&good[..n]).is_err(), "{n}");
        }
        let mut wrong = good.clone();
        wrong[16..20].copy_from_slice(b"GRAY");
        assert!(parse(&wrong).is_err());
        let mut past = good.clone();
        past[132 + 4..132 + 8].copy_from_slice(&(good.len() as u32).to_be_bytes());
        assert!(parse(&past).is_err());
        let mut many = good.clone();
        many[128..132].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(parse(&many).is_err());
        let mut huge = good.clone();
        huge[132 + 8..132 + 12].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(parse(&huge).is_err());
    }

    #[test]
    fn random_bytes_never_panic() {
        let mut seed = 0x9e3779b97f4a7c15u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let good = srgb_profile();
        for _ in 0..3000 {
            let mut b = good.clone();
            for _ in 0..(next() % 8 + 1) {
                let i = (next() as usize) % b.len();
                b[i] = next() as u8;
            }
            let _ = parse(&b);
            let noise: Vec<u8> = (0..(next() % 600)).map(|_| next() as u8).collect();
            let _ = parse(&noise);
        }
    }

    #[test]
    #[ignore]
    fn parses_installed_profiles() {
        let home = std::env::var("HOME").unwrap_or_default();
        let mut todo: Vec<std::path::PathBuf> = [format!("{home}/.local/share/icc"), "/usr/share/color/icc".into()].into_iter().map(Into::into).collect();
        while let Some(dir) = todo.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for e in entries.flatten() {
                let path = e.path();
                if path.is_dir() {
                    todo.push(path);
                } else if let Ok(bytes) = std::fs::read(&path) {
                    match parse(&bytes) {
                        Ok(p) => println!("{}: {:?} matrix={} vcgt={}", path.display(), p.description, p.matrix_shaper(), p.vcgt.is_some()),
                        Err(e) => println!("{}: {e}", path.display()),
                    }
                }
            }
        }
    }
}
