//! The display hardware's color steps, as the kernel takes them (Linux DRM UAPI,
//! include/uapi/drm/drm_mode.h): a degamma table, a 3x3 color matrix and a gamma table on the
//! CRTC, made from a display's ICC profile; and the HDR output metadata blob that tells an HDR
//! display what's coming.

use std::mem::{offset_of, size_of};

use super::edid::Edid;
use super::icc::{Profile, lut_eval};
use super::math::{Mat3, bradford, decode, rgb_to_xyz};
use super::{D65, Primaries, Tf};

/// A table as `struct drm_color_lut` entries: red, green, blue and a reserved 0, each a u16 in
/// the machine's byte order.
pub fn lut_blob(entries: &[[u16; 3]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(entries.len() * 8);
    for e in entries {
        for v in [e[0], e[1], e[2], 0] {
            out.extend(v.to_ne_bytes());
        }
    }
    out
}

/// One number as S31.32 sign-magnitude: the top bit the sign, the rest the size × 2³².
pub fn s31_32(v: f64) -> u64 {
    let mag = (v.abs() * 4294967296.0).round().min((1u64 << 63) as f64 - 1.0) as u64;
    if v < 0.0 && mag != 0 { mag | 1 << 63 } else { mag }
}

/// A matrix as `struct drm_color_ctm`: nine S31.32 sign-magnitude u64s, row by row, in the
/// machine's byte order.
pub fn ctm_blob(m: &Mat3) -> Vec<u8> {
    m.0.iter().flatten().flat_map(|v| s31_32(*v).to_ne_bytes()).collect()
}

/// What the CRTC can do: the sizes of its gamma and degamma tables (0 for none), and whether
/// it has a color matrix.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Caps {
    pub gamma_size: usize,
    pub degamma_size: usize,
    pub ctm: bool,
}

/// How much of a profile the hardware applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Correction {
    /// Color and tone: degamma decodes sRGB, the matrix takes sRGB to the panel's colorants,
    /// and gamma is the panel's tone curve inverted, then the calibration.
    Full,
    /// Tone only, with no matrix: gamma decodes sRGB, inverts the panel's tone curve, then
    /// the calibration.
    Curves,
    /// The calibration curves alone, from a profile that's only lookup tables.
    Calibration,
    /// Nothing, and why.
    None(&'static str),
}

/// What to put on the CRTC.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub degamma: Option<Vec<[u16; 3]>>,
    pub ctm: Option<Mat3>,
    pub gamma: Option<Vec<[u16; 3]>>,
    pub what: Correction,
}

fn u16_of(v: f64) -> u16 {
    (v.clamp(0.0, 1.0) * 65535.0).round() as u16
}

fn ramp_of(size: usize, f: impl Fn(usize, f64) -> f64) -> Vec<[u16; 3]> {
    let last = size.saturating_sub(1).max(1) as f64;
    (0..size).map(|i| [0, 1, 2].map(|c| u16_of(f(c, i as f64 / last)))).collect()
}

/// The calibration curve for channel `c`, identity when the profile has none.
fn vcgt(p: &Profile, c: usize, x: f64) -> f64 {
    match &p.vcgt {
        Some(v) => lut_eval(&v[c], x),
        None => x,
    }
}

/// sRGB (D65) linear RGB to the panel's linear RGB: through XYZ, with sRGB's white adapted
/// (Bradford) to the white the panel's colorants add up to, so white stays white.
fn srgb_to_panel(colorants: &[[f64; 3]; 3]) -> Option<Mat3> {
    let panel = Mat3::from_columns(colorants[0], colorants[1], colorants[2]);
    let w = panel.mul_vec([1.0, 1.0, 1.0]);
    let sum = w[0] + w[1] + w[2];
    if !(sum > 0.0 && w[1] > 0.0) {
        return None;
    }
    let adapt = bradford(D65, [w[0] / sum, w[1] / sum]);
    let scale = Mat3::diag([w[1]; 3]);
    Some(panel.inverse()?.mul(&scale).mul(&adapt).mul(&rgb_to_xyz(&Primaries::SRGB)))
}

/// A gamma ramp a program set (wlr-gamma-control): red, green and blue, the same number of
/// entries each, from black to white.
pub type Ramp = [Vec<u16>; 3];

/// What to put on the CRTC for `profile`, given what it can do. Every gamma value goes through
/// the calibration curves last.
#[cfg(test)]
pub fn plan(profile: &Profile, caps: &Caps) -> Plan {
    plan_with(Some(profile), caps, None)
}

/// What to put on the CRTC for a profile and a program's gamma ramp, either or both. The ramp
/// comes first, on the picture as it is sent (sRGB), as if the display were a standard one;
/// then the profile turns that into what this display needs, with its calibration curves
/// last, as they were when it was measured. So a warmer white from a night light program is
/// still the white the profile makes, just warmer.
pub fn plan_with(profile: Option<&Profile>, caps: &Caps, ramp: Option<&Ramp>) -> Plan {
    let none = |why| Plan { degamma: None, ctm: None, gamma: None, what: Correction::None(why) };
    if caps.gamma_size < 2 {
        return none("the display has no gamma table");
    }
    let pre: Option<[Vec<f64>; 3]> = ramp.map(|r| r.each_ref().map(|c| c.iter().map(|v| *v as f64 / 65535.0).collect()));
    let pre = |c: usize, x: f64| match &pre {
        Some(r) => lut_eval(&r[c], x),
        None => x,
    };
    let only_ramp = |why| match ramp {
        Some(_) => Plan { degamma: None, ctm: None, gamma: Some(ramp_of(caps.gamma_size, pre)), what: Correction::None(why) },
        None => none(why),
    };
    let Some(profile) = profile else { return only_ramp("no profile") };
    if let (Some(colorants), Some(trc)) = (&profile.colorants, &profile.trc) {
        if caps.ctm
            && caps.degamma_size >= 2
            && let Some(ctm) = srgb_to_panel(colorants)
        {
            return Plan { degamma: Some(ramp_of(caps.degamma_size, |c, x| decode(Tf::Srgb, pre(c, x)))), ctm: Some(ctm), gamma: Some(ramp_of(caps.gamma_size, |c, x| vcgt(profile, c, trc[c].eval_inverse(x)))), what: Correction::Full };
        }
        return Plan { degamma: None, ctm: None, gamma: Some(ramp_of(caps.gamma_size, |c, x| vcgt(profile, c, trc[c].eval_inverse(decode(Tf::Srgb, pre(c, x)))))), what: Correction::Curves };
    }
    if profile.vcgt.is_some() {
        return Plan { degamma: None, ctm: None, gamma: Some(ramp_of(caps.gamma_size, |c, x| vcgt(profile, c, pre(c, x)))), what: Correction::Calibration };
    }
    only_ramp("the profile has neither a matrix and curves nor calibration curves")
}

/// For drivers with only the legacy gamma ioctl: `size` entries per channel of what
/// `plan_with` puts in gamma with no color matrix. None when there is nothing to put there.
pub fn legacy_ramp(profile: Option<&Profile>, size: usize, ramp: Option<&Ramp>) -> Option<[Vec<u16>; 3]> {
    let p = plan_with(profile, &Caps { gamma_size: size, degamma_size: 0, ctm: false }, ramp);
    let gamma = p.gamma?;
    Some([0, 1, 2].map(|c| gamma.iter().map(|e| e[c]).collect()))
}

/// What to tell an HDR display about the picture: `struct hdr_output_metadata`'s contents.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HdrMetadata {
    /// PQ (SMPTE ST 2084) rather than traditional SDR.
    pub eotf_pq: bool,
    /// The mastering display's primaries and white.
    pub primaries: Primaries,
    /// The mastering display's peak and black, in cd/m².
    pub max_luminance: f64,
    pub min_luminance: f64,
    /// The brightest pixel and brightest frame average, in cd/m².
    pub max_cll: f64,
    pub max_fall: f64,
}

impl HdrMetadata {
    /// PQ for what the display says it can show: its primaries (BT.2020 when it gives none), its
    /// peak (1000 cd/m² when it gives none), black (0.005) and frame average (its peak).
    pub fn from_edid(edid: &Edid) -> HdrMetadata {
        let max = edid.max_luminance.unwrap_or(1000.0);
        HdrMetadata { eotf_pq: true, primaries: edid.primaries.unwrap_or(Primaries::BT2020), max_luminance: max, min_luminance: edid.min_luminance.unwrap_or(0.005), max_cll: max, max_fall: edid.max_fall.unwrap_or(max) }
    }
}

/// `struct hdr_metadata_infoframe`.
#[repr(C)]
struct Infoframe {
    eotf: u8,
    metadata_type: u8,
    display_primaries: [[u16; 2]; 3],
    white_point: [u16; 2],
    max_display_mastering_luminance: u16,
    min_display_mastering_luminance: u16,
    max_cll: u16,
    max_fall: u16,
}

/// `struct hdr_output_metadata`: a u32 kind, then the infoframe.
#[repr(C)]
struct OutputMetadata {
    metadata_type: u32,
    hdmi_metadata_type1: Infoframe,
}

/// The `HDR_OUTPUT_METADATA` blob: `struct hdr_output_metadata` with C's layout and padding, in
/// the machine's byte order. Static metadata type 1; EOTF 2 (ST 2084) or 0 (traditional SDR);
/// primaries red, green, blue and the white in units of 0.00002; the mastering peak in
/// cd/m², its black in 0.0001 cd/m², max_cll and max_fall in cd/m².
pub fn hdr_metadata_blob(m: &HdrMetadata) -> Vec<u8> {
    let mut out = vec![0u8; size_of::<OutputMetadata>()];
    let f = offset_of!(OutputMetadata, hdmi_metadata_type1);
    let mut put = |at: usize, bytes: &[u8]| out[at..at + bytes.len()].copy_from_slice(bytes);
    let chroma = |v: f64| ((v / 0.00002).round().clamp(0.0, 50000.0) as u16).to_ne_bytes();
    let nits = |v: f64| (v.round().clamp(0.0, 65535.0) as u16).to_ne_bytes();
    put(offset_of!(OutputMetadata, metadata_type), &0u32.to_ne_bytes());
    put(f + offset_of!(Infoframe, eotf), &[if m.eotf_pq { 2 } else { 0 }]);
    put(f + offset_of!(Infoframe, metadata_type), &[0]);
    let p = &m.primaries;
    for (i, xy) in [p.r, p.g, p.b].iter().enumerate() {
        let at = f + offset_of!(Infoframe, display_primaries) + 4 * i;
        put(at, &chroma(xy[0]));
        put(at + 2, &chroma(xy[1]));
    }
    put(f + offset_of!(Infoframe, white_point), &chroma(p.w[0]));
    put(f + offset_of!(Infoframe, white_point) + 2, &chroma(p.w[1]));
    put(f + offset_of!(Infoframe, max_display_mastering_luminance), &nits(m.max_luminance));
    put(f + offset_of!(Infoframe, min_display_mastering_luminance), &((m.min_luminance / 0.0001).round().clamp(0.0, 65535.0) as u16).to_ne_bytes());
    put(f + offset_of!(Infoframe, max_cll), &nits(m.max_cll));
    put(f + offset_of!(Infoframe, max_fall), &nits(m.max_fall));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::icc::{self, Curve};
    use crate::color::math::{encode, primaries_matrix};
    use crate::color::{D50, edid};

    fn u16_at(b: &[u8], at: usize) -> u16 {
        u16::from_ne_bytes([b[at], b[at + 1]])
    }

    #[test]
    fn blob_encodings() {
        assert_eq!(s31_32(1.0), 0x0000_0001_0000_0000);
        assert_eq!(s31_32(-0.5), 0x8000_0000_8000_0000);
        assert_eq!(s31_32(0.0), 0);
        assert_eq!(s31_32(-0.0), 0);
        let blob = ctm_blob(&Mat3([[1.0, -0.5, 0.0], [0.0; 3], [0.0, 0.0, 2.0]]));
        assert_eq!(blob.len(), 72);
        assert_eq!(&blob[0..8], &0x0000_0001_0000_0000u64.to_ne_bytes());
        assert_eq!(&blob[8..16], &0x8000_0000_8000_0000u64.to_ne_bytes());
        assert_eq!(&blob[64..72], &0x0000_0002_0000_0000u64.to_ne_bytes());
        let lut = lut_blob(&[[1, 2, 3], [65535, 0, 7]]);
        assert_eq!(lut.len(), 16);
        assert_eq!((u16_at(&lut, 0), u16_at(&lut, 2), u16_at(&lut, 4), u16_at(&lut, 6)), (1, 2, 3, 0));
        assert_eq!(u16_at(&lut, 8), 65535);
    }

    fn profile(colorants: [[f64; 3]; 3]) -> Profile {
        let trc = Curve::Param { kind: 3, p: [2.4, 1.0 / 1.055, 0.055 / 1.055, 1.0 / 12.92, 0.04045, 0.0, 0.0] };
        Profile { description: String::new(), white: icc::PCS_WHITE, colorants: Some(colorants), trc: Some([trc.clone(), trc.clone(), trc]), vcgt: None }
    }

    const CAPS: Caps = Caps { gamma_size: 1024, degamma_size: 1024, ctm: true };

    #[test]
    fn srgb_profile_changes_nothing() {
        let p = icc::parse(&icc::tests::srgb_profile()).unwrap();
        let plan = plan(&p, &CAPS);
        assert_eq!(plan.what, Correction::Full);
        assert!(plan.ctm.unwrap().near(&Mat3::IDENTITY, 2e-4), "{:?}", plan.ctm);
        let (de, ga) = (plan.degamma.unwrap(), plan.gamma.unwrap());
        for i in (0..1024).step_by(7) {
            let lin = de[i][0] as f64 / 65535.0;
            let out = lut_eval(&ga.iter().map(|e| e[1] as f64 / 65535.0).collect::<Vec<_>>(), lin);
            assert!((out - i as f64 / 1023.0).abs() < 2e-3, "{i} {out}");
        }
        let curves = super::plan(&p, &Caps { ctm: false, ..CAPS });
        assert_eq!(curves.what, Correction::Curves);
        for (i, e) in curves.gamma.unwrap().iter().enumerate() {
            assert!((e[2] as f64 / 65535.0 - i as f64 / 1023.0).abs() < 1e-3, "{i} {e:?}");
        }
        let legacy = legacy_ramp(Some(&p), 256, None).unwrap();
        assert!(legacy.iter().all(|c| c.len() == 256 && (c[128] as i32 - 32896).abs() < 100));
    }

    #[test]
    fn wide_panel_keeps_white() {
        let m = bradford(D65, D50).mul(&rgb_to_xyz(&Primaries::DISPLAY_P3));
        let p = profile([0, 1, 2].map(|c| [m.0[0][c], m.0[1][c], m.0[2][c]]));
        let ctm = plan(&p, &CAPS).ctm.unwrap();
        for row in ctm.0 {
            assert!((row.iter().sum::<f64>() - 1.0).abs() < 1e-6, "{ctm:?}");
        }
        assert!(ctm.near(&primaries_matrix(&Primaries::SRGB, &Primaries::DISPLAY_P3), 1e-3), "{ctm:?}");
        assert!(!ctm.near(&Mat3::IDENTITY, 0.05));
    }

    #[test]
    fn calibration_and_nothing() {
        let mut lut = profile(icc::tests::srgb_colorants());
        lut.colorants = None;
        lut.trc = None;
        assert!(matches!(plan(&lut, &CAPS).what, Correction::None(_)));
        assert!(legacy_ramp(Some(&lut), 256, None).is_none());
        lut.vcgt = Some([vec![0.0, 0.5], vec![0.0, 1.0], vec![0.2, 1.0]]);
        let p = plan(&lut, &CAPS);
        assert_eq!(p.what, Correction::Calibration);
        assert!(p.ctm.is_none() && p.degamma.is_none());
        assert_eq!(p.gamma.unwrap()[1023], [32768, 65535, 65535]);
        assert!(matches!(plan(&lut, &Caps::default()).what, Correction::None(_)));
        // Calibration is applied last, after the panel's curve.
        let mut cal = profile(icc::tests::srgb_colorants());
        cal.vcgt = Some([vec![0.0, 0.5], vec![0.0, 0.5], vec![0.0, 0.5]]);
        let g = plan(&cal, &CAPS).gamma.unwrap();
        assert_eq!(g[1023][0], 32768);
        assert!((g[200][0] as f64 / 65535.0 - 0.5 * encode(Tf::Srgb, 200.0 / 1023.0)).abs() < 1e-3);
    }

    /// A night light's ramp: red as it is, green at 0.8 and blue at half, straight lines.
    fn warm(size: usize) -> Ramp {
        [1.0, 0.8, 0.5].map(|top| (0..size).map(|i| (top * i as f64 / (size - 1) as f64 * 65535.0).round() as u16).collect())
    }

    fn at(table: &[[u16; 3]], c: usize, x: f64) -> f64 {
        lut_eval(&table.iter().map(|e| e[c] as f64 / 65535.0).collect::<Vec<_>>(), x)
    }

    #[test]
    fn a_ramp_alone_is_the_gamma_table() {
        let p = plan_with(None, &CAPS, Some(&warm(256)));
        assert!(p.degamma.is_none() && p.ctm.is_none());
        assert_eq!(p.what, Correction::None("no profile"));
        let g = p.gamma.unwrap();
        assert_eq!(g.len(), 1024);
        assert_eq!(g[1023], [65535, 52428, 32768]);
        assert!((at(&g, 2, 0.5) - 0.25).abs() < 1e-3);
        assert!(plan_with(None, &CAPS, None).gamma.is_none());
        let [r, _, b] = legacy_ramp(None, 256, Some(&warm(256))).unwrap();
        assert_eq!((r[255], b[255]), (65535, 32768));
    }

    #[test]
    fn the_ramp_goes_before_the_profile() {
        // Through degamma, the matrix and gamma, an sRGB profile changes nothing, so what comes
        // out is the ramp.
        let p = icc::parse(&icc::tests::srgb_profile()).unwrap();
        let full = plan_with(Some(&p), &CAPS, Some(&warm(256)));
        assert_eq!(full.what, Correction::Full);
        let (de, ga, ctm) = (full.degamma.unwrap(), full.gamma.unwrap(), full.ctm.unwrap());
        for (c, top) in [1.0, 0.8, 0.5].into_iter().enumerate() {
            for x in [0.25, 0.5, 1.0] {
                let lin = ctm.mul_vec([0, 1, 2].map(|k| at(&de, k, x)));
                let out = at(&ga, c, lin[c]);
                assert!((out - top * x).abs() < 3e-3, "channel {c} at {x}: {out}");
            }
        }
        // Calibration last: a profile that halves red, under a ramp that keeps it.
        let mut cal = profile(icc::tests::srgb_colorants());
        cal.colorants = None;
        cal.trc = None;
        cal.vcgt = Some([vec![0.0, 0.5], vec![0.0, 1.0], vec![0.0, 1.0]]);
        let g = plan_with(Some(&cal), &CAPS, Some(&warm(256))).gamma.unwrap();
        assert_eq!(g[1023], [32768, 52428, 32768]);
        // A profile with nothing usable still lets the ramp through.
        let mut empty = cal.clone();
        empty.vcgt = None;
        let p = plan_with(Some(&empty), &CAPS, Some(&warm(256)));
        assert!(matches!(p.what, Correction::None(_)) && p.gamma.unwrap()[1023] == [65535, 52428, 32768]);
    }

    #[test]
    fn hdr_metadata_layout() {
        assert_eq!(size_of::<Infoframe>(), 26);
        assert_eq!(size_of::<OutputMetadata>(), 32);
        assert_eq!(offset_of!(OutputMetadata, hdmi_metadata_type1), 4);
        assert_eq!(offset_of!(Infoframe, display_primaries), 2);
        assert_eq!(offset_of!(Infoframe, max_fall), 24);
        let m = HdrMetadata { eotf_pq: true, primaries: Primaries::BT2020, max_luminance: 1000.0, min_luminance: 0.005, max_cll: 800.0, max_fall: 400.0 };
        let b = hdr_metadata_blob(&m);
        assert_eq!(b.len(), 32);
        assert_eq!(&b[0..4], &[0; 4]);
        assert_eq!((b[4], b[5]), (2, 0));
        assert_eq!(u16_at(&b, 6), 35400);
        assert_eq!(u16_at(&b, 8), 14600);
        assert_eq!(u16_at(&b, 10), 8500);
        assert_eq!(u16_at(&b, 18), 15635);
        assert_eq!(u16_at(&b, 20), 16450);
        assert_eq!(u16_at(&b, 22), 1000);
        assert_eq!(u16_at(&b, 24), 50);
        assert_eq!(u16_at(&b, 26), 800);
        assert_eq!(u16_at(&b, 28), 400);
        assert_eq!(&b[30..32], &[0, 0]);
        assert_eq!(hdr_metadata_blob(&HdrMetadata { eotf_pq: false, ..m })[4], 0);
    }

    #[test]
    fn metadata_from_edid() {
        let none = HdrMetadata::from_edid(&Edid::default());
        assert_eq!(none.primaries, Primaries::BT2020);
        assert_eq!(none.max_luminance, 1000.0);
        let mut bytes = edid::tests::base(1);
        bytes.extend(edid::tests::cta_block(&[edid::tests::hdr_block(0x05, &[96, 64, 26])]));
        let m = HdrMetadata::from_edid(&edid::parse(&bytes));
        assert!(m.eotf_pq);
        assert!((m.primaries.r[0] - 0.64).abs() < 1e-3);
        assert!((m.max_luminance - 400.0).abs() < 1e-9 && (m.max_fall - 200.0).abs() < 1e-9);
    }
}
