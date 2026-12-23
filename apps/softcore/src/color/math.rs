//! The numbers of color: transfer functions, primaries and the matrices between them, BT.2390
//! tone mapping, and the `Conversion` from one image description to another, both as the
//! uniforms and GLSL a shader runs and as the same steps on the CPU (`Conversion::apply`).

#![allow(dead_code)]

use super::{Description, Primaries, Tf};

/// A 3x3 matrix, row by row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3(pub [[f64; 3]; 3]);

impl Mat3 {
    pub const IDENTITY: Mat3 = Mat3([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);

    pub fn diag(v: [f64; 3]) -> Mat3 {
        Mat3([[v[0], 0.0, 0.0], [0.0, v[1], 0.0], [0.0, 0.0, v[2]]])
    }

    /// The matrix whose columns are `a`, `b` and `c`.
    pub fn from_columns(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Mat3 {
        Mat3([[a[0], b[0], c[0]], [a[1], b[1], c[1]], [a[2], b[2], c[2]]])
    }

    /// `self` × `o`: `o` happens first.
    pub fn mul(&self, o: &Mat3) -> Mat3 {
        let mut r = [[0.0; 3]; 3];
        for (i, row) in r.iter_mut().enumerate() {
            for (j, v) in row.iter_mut().enumerate() {
                *v = (0..3).map(|k| self.0[i][k] * o.0[k][j]).sum();
            }
        }
        Mat3(r)
    }

    pub fn mul_vec(&self, v: [f64; 3]) -> [f64; 3] {
        let m = &self.0;
        [m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2], m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2], m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2]]
    }

    pub fn det(&self) -> f64 {
        let m = &self.0;
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0]) + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    }

    /// The inverse, or none when the matrix flattens space (its determinant is about 0).
    pub fn inverse(&self) -> Option<Mat3> {
        let m = &self.0;
        let d = self.det();
        if !d.is_finite() || d.abs() < 1e-12 {
            return None;
        }
        let c = |a: usize, b: usize, e: usize, f: usize| m[a][b] * m[e][f] - m[a][f] * m[e][b];
        Some(Mat3([[c(1, 1, 2, 2) / d, -c(0, 1, 2, 2) / d, c(0, 1, 1, 2) / d], [-c(1, 0, 2, 2) / d, c(0, 0, 2, 2) / d, -c(0, 0, 1, 2) / d], [c(1, 0, 2, 1) / d, -c(0, 0, 2, 1) / d, c(0, 0, 1, 1) / d]]))
    }

    pub fn transpose(&self) -> Mat3 {
        let m = &self.0;
        Mat3([[m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]], [m[0][2], m[1][2], m[2][2]]])
    }

    /// Whether every entry is within `eps` of `o`'s.
    pub fn near(&self, o: &Mat3, eps: f64) -> bool {
        (0..3).all(|i| (0..3).all(|j| (self.0[i][j] - o.0[i][j]).abs() <= eps))
    }

    /// Column by column, as GL takes a mat3 uniform.
    pub fn to_gl(&self) -> [f32; 9] {
        let m = &self.0;
        [m[0][0], m[1][0], m[2][0], m[0][1], m[1][1], m[2][1], m[0][2], m[1][2], m[2][2]].map(|v| v as f32)
    }
}

// SMPTE ST 2084's constants.
const PQ_M1: f64 = 2610.0 / 16384.0;
const PQ_M2: f64 = 2523.0 / 4096.0 * 128.0;
const PQ_C1: f64 = 3424.0 / 4096.0;
const PQ_C2: f64 = 2413.0 / 4096.0 * 32.0;
const PQ_C3: f64 = 2392.0 / 4096.0 * 32.0;

// BT.2100 HLG's constants, and its system gamma at the nominal 1000 cd/m² peak.
const HLG_A: f64 = 0.17883277;
const HLG_B: f64 = 0.28466892;
const HLG_C: f64 = 0.55991073;
const HLG_GAMMA: f64 = 1.2;

/// PQ's signal (0 to 1) as cd/m² (0 to 10000), ST 2084's EOTF.
pub fn pq_decode(e: f64) -> f64 {
    let p = e.clamp(0.0, 1.0).powf(1.0 / PQ_M2);
    10000.0 * ((p - PQ_C1).max(0.0) / (PQ_C2 - PQ_C3 * p)).powf(1.0 / PQ_M1)
}

/// cd/m² (0 to 10000) as PQ's signal, ST 2084's inverse EOTF.
pub fn pq_encode(nits: f64) -> f64 {
    let y = (nits / 10000.0).clamp(0.0, 1.0).powf(PQ_M1);
    ((PQ_C1 + PQ_C2 * y) / (1.0 + PQ_C3 * y)).powf(PQ_M2)
}

/// BT.2100 HLG's OETF: scene light (0 to 1) to the signal.
pub fn hlg_oetf(e: f64) -> f64 {
    let e = e.max(0.0);
    if e <= 1.0 / 12.0 { (3.0 * e).sqrt() } else { HLG_A * (12.0 * e - HLG_B).ln() + HLG_C }
}

/// BT.2100 HLG's inverse OETF: the signal to scene light (0 to 1).
pub fn hlg_inverse_oetf(v: f64) -> f64 {
    let v = v.max(0.0);
    if v <= 0.5 { v * v / 3.0 } else { (((v - HLG_C) / HLG_A).exp() + HLG_B) / 12.0 }
}

/// A transfer function as the shader's code and its one parameter: 0 linear, 1 sRGB, 2 a pure
/// power (the exponent), 3 SMPTE 240M, 4 logarithmic (how many tens of range per 1.0 of
/// signal: 2 or 2.5), 5 PQ, 6 HLG, 7 ST 428-1.
pub fn tf_code(tf: Tf) -> (f64, f64) {
    match tf {
        Tf::Linear => (0.0, 1.0),
        Tf::Srgb => (1.0, 2.4),
        Tf::Gamma22 => (2.0, 2.2),
        Tf::Gamma28 => (2.0, 2.8),
        Tf::Bt1886 => (2.0, 2.4),
        Tf::Power(p) => (2.0, p),
        Tf::St240 => (3.0, 0.45),
        Tf::Log100 => (4.0, 2.0),
        Tf::Log316 => (4.0, 2.5),
        Tf::Pq => (5.0, 0.0),
        Tf::Hlg => (6.0, 1.2),
        Tf::St428 => (7.0, 2.6),
    }
}

/// The signal as light, the way the shader's `sc_decode` does it: for HLG this is scene light
/// (before the OOTF), which `Conversion` adds from all three channels.
fn light(tf: Tf, e: f64) -> f64 {
    let (a, s) = (e.abs(), if e < 0.0 { -1.0 } else { 1.0 });
    match tf {
        Tf::Linear => e,
        Tf::Srgb => s * if a <= 0.04045 { a / 12.92 } else { ((a + 0.055) / 1.055).powf(2.4) },
        Tf::Gamma22 | Tf::Gamma28 | Tf::Bt1886 | Tf::Power(_) => s * a.powf(tf_code(tf).1),
        Tf::St240 => {
            let e = e.max(0.0);
            if e < 4.0 * 0.0228 { e / 4.0 } else { ((e + 0.1115) / 1.1115).powf(1.0 / 0.45) }
        }
        Tf::Log100 | Tf::Log316 => {
            if e <= 0.0 {
                0.0
            } else {
                10f64.powf((e - 1.0) * tf_code(tf).1)
            }
        }
        Tf::Pq => pq_decode(e),
        Tf::Hlg => hlg_inverse_oetf(e),
        Tf::St428 => 52.37 / 48.0 * e.max(0.0).powf(2.6),
    }
}

/// Light as the signal, the way the shader's `sc_encode` does it (HLG from scene light).
fn signal(tf: Tf, l: f64) -> f64 {
    let (a, s) = (l.abs(), if l < 0.0 { -1.0 } else { 1.0 });
    match tf {
        Tf::Linear => l,
        Tf::Srgb => s * if a <= 0.0031308 { a * 12.92 } else { 1.055 * a.powf(1.0 / 2.4) - 0.055 },
        Tf::Gamma22 | Tf::Gamma28 | Tf::Bt1886 | Tf::Power(_) => s * a.powf(1.0 / tf_code(tf).1),
        Tf::St240 => {
            let l = l.max(0.0);
            if l < 0.0228 { 4.0 * l } else { 1.1115 * l.powf(0.45) - 0.1115 }
        }
        Tf::Log100 | Tf::Log316 => {
            let k = tf_code(tf).1;
            if l < 10f64.powf(-k) { 0.0 } else { 1.0 + l.log10() / k }
        }
        Tf::Pq => pq_encode(l),
        Tf::Hlg => hlg_oetf(l),
        Tf::St428 => (l.max(0.0) * 48.0 / 52.37).powf(1.0 / 2.6),
    }
}

/// A channel's signal as light. Relative transfer functions give 1.0 at their nominal peak
/// (ST 428-1 gives 52.37/48 there, its 1.0 being the 48 cd/m² white); PQ gives cd/m².
/// sRGB, linear and the pure powers are mirrored below 0 and carry on above 1, as extended
/// sRGB in a half-float buffer needs. The logarithmic ones give 0 for a signal of 0 and
/// below (their range's floor is 0.01 or 0.00316).
///
/// HLG is BT.2100's EOTF: the inverse OETF, then the OOTF with a system gamma of 1.2 (the
/// 1000 cd/m² nominal display), giving 0 to 1 of 1000 cd/m². BT.2100's OOTF scales by the
/// scene luminance of all three channels; one channel alone can only be treated as gray, so
/// this applies `E^1.2`, which is exact for grays. `Conversion` applies the real OOTF.
pub fn decode(tf: Tf, e: f64) -> f64 {
    match tf {
        Tf::Hlg => hlg_inverse_oetf(e).powf(HLG_GAMMA),
        _ => light(tf, e),
    }
}

/// Light as a channel's signal: the inverse of `decode`, in the same units.
pub fn encode(tf: Tf, l: f64) -> f64 {
    match tf {
        Tf::Hlg => hlg_oetf(l.max(0.0).powf(1.0 / HLG_GAMMA)),
        _ => signal(tf, l),
    }
}

/// CIE xy as XYZ with a Y of 1.
fn xy_to_xyz(xy: [f64; 2]) -> [f64; 3] {
    [xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]]
}

/// Linear RGB in `p` to CIE XYZ, with `p`'s white at a Y of 1.
pub fn rgb_to_xyz(p: &Primaries) -> Mat3 {
    let m = Mat3::from_columns(xy_to_xyz(p.r), xy_to_xyz(p.g), xy_to_xyz(p.b));
    let s = m.inverse().unwrap_or(Mat3::IDENTITY).mul_vec(xy_to_xyz(p.w));
    m.mul(&Mat3::diag(s))
}

/// The Bradford cone response matrix.
const BRADFORD: Mat3 = Mat3([[0.8951, 0.2664, -0.1614], [-0.7502, 1.7135, 0.0367], [0.0389, -0.0685, 1.0296]]);

/// XYZ seen under the white `from` (xy) to XYZ under `to`, by Bradford's chromatic
/// adaptation.
pub fn bradford(from: [f64; 2], to: [f64; 2]) -> Mat3 {
    let a = BRADFORD.mul_vec(xy_to_xyz(from));
    let b = BRADFORD.mul_vec(xy_to_xyz(to));
    let inv = BRADFORD.inverse().unwrap_or(Mat3::IDENTITY);
    inv.mul(&Mat3::diag([b[0] / a[0], b[1] / a[1], b[2] / a[2]])).mul(&BRADFORD)
}

/// Linear RGB in `from` to linear RGB in `to`, adapting the white by Bradford when the two
/// whites differ (so `from`'s white comes out as `to`'s, 1, 1, 1).
pub fn primaries_matrix(from: &Primaries, to: &Primaries) -> Mat3 {
    let back = rgb_to_xyz(to).inverse().unwrap_or(Mat3::IDENTITY);
    let same_white = (from.w[0] - to.w[0]).abs() < 1e-9 && (from.w[1] - to.w[1]).abs() < 1e-9;
    let adapt = if same_white { Mat3::IDENTITY } else { bradford(from.w, to.w) };
    back.mul(&adapt).mul(&rgb_to_xyz(from))
}

/// The numbers BT.2390's EETF works from, worked out once per source and target range.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Eetf {
    /// The source's black and peak as PQ signals.
    lb: f64,
    lw: f64,
    /// The target's black and peak on the source's 0 to 1 PQ scale; `min` is at least 0.
    min: f64,
    max: f64,
    /// Where the knee starts.
    ks: f64,
    /// The target's peak in cd/m², which nothing passes.
    peak: f64,
}

impl Eetf {
    fn new(src: (f64, f64), dst: (f64, f64)) -> Eetf {
        let (lb, lw) = (pq_encode(src.0), pq_encode(src.1));
        let span = (lw - lb).max(1e-9);
        let min = ((pq_encode(dst.0) - lb) / span).max(0.0);
        let max = (pq_encode(dst.1) - lb) / span;
        Eetf { lb, lw, min, max, ks: (1.5 * max - 0.5).max(0.0), peak: dst.1 }
    }

    fn map(&self, nits: f64) -> f64 {
        let span = (self.lw - self.lb).max(1e-9);
        let e1 = ((pq_encode(nits) - self.lb) / span).clamp(0.0, 1.0);
        let mut e2 = e1;
        if e1 > self.ks {
            let t = (e1 - self.ks) / (1.0 - self.ks);
            let (t2, t3) = (t * t, t * t * t);
            e2 = (2.0 * t3 - 3.0 * t2 + 1.0) * self.ks + (t3 - 2.0 * t2 + t) * (1.0 - self.ks) + (-2.0 * t3 + 3.0 * t2) * self.max;
        }
        e2 += self.min * (1.0 - e2).powi(4);
        pq_decode(e2 * span + self.lb).min(self.peak)
    }
}

/// BT.2390's EETF: a luminance in cd/m² from a source whose black and peak are `src` onto a
/// display whose black and peak are `dst`, in the PQ domain: a straight line up to the knee
/// (1.5 × the target's peak − 0.5, on the source's PQ scale), a Hermite curve that rolls
/// off from there to the target's peak, and black lifted to the target's when it's higher.
/// Unchanged when `dst` covers `src`; never above `dst`'s peak.
pub fn eetf(nits: f64, src: (f64, f64), dst: (f64, f64)) -> f64 {
    if dst.0 <= src.0 && dst.1 >= src.1 {
        return nits;
    }
    Eetf::new(src, dst).map(nits)
}

/// How to convert: see `Conversion::new`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ConvertOpts {
    /// The target's reference white in cd/m², in place of its description's (a window's
    /// "SDR white").
    pub reference: Option<f64>,
    /// The target is the half-float composition space: keep values below 0 and above 1.
    pub extended: bool,
    /// Tone map (BT.2390) when the source goes brighter than the target can.
    pub tone_map: bool,
}

/// One image description to another, worked out once: what `apply` and the shader do.
#[derive(Clone, Debug, PartialEq)]
pub struct Conversion {
    src: Tf,
    dst: Tf,
    /// Source linear RGB to target linear RGB.
    matrix: Mat3,
    /// Source light to the target's cd/m² (with reference white onto reference white).
    scale_in: f64,
    /// The target's cd/m² to its light: 1 over what its 1.0 is.
    scale_out: f64,
    /// Each primaries' luminance (the Y row), for HLG's OOTF and its inverse.
    src_luma: [f64; 3],
    dst_luma: [f64; 3],
    tone: Option<Eetf>,
    extended: bool,
}

/// What a transfer function's light of 1.0 is in cd/m²: 1 for PQ, which is in cd/m² already,
/// else the description's maximum luminance (a relative transfer function's 1.0 is the
/// peak of the display it's meant for; the black of that display is left out, so a signal
/// of 0 stays 0 cd/m²).
fn unit(d: &Description) -> f64 {
    if d.tf.absolute() { 1.0 } else { d.luminances.max }
}

impl Conversion {
    /// From `src` to `dst`. The steps, the same in `apply` and `GLSL`:
    ///
    /// 1. Each channel's signal to light with `src`'s transfer function (for HLG, scene light,
    ///    then BT.2100's OOTF from its luminance with a gamma of 1.2).
    /// 2. `src`'s primaries to `dst`'s (Bradford when the whites differ), and into the
    ///    target's cd/m²: `light × unit(src) × ref(dst) / ref(src)`, where `unit` is what the
    ///    light of 1.0 is (`luminances.max`, or 1 for PQ) and `ref` the reference white
    ///    (`opts.reference` overriding `dst`'s). So reference white lands on reference white,
    ///    as wp-color-management asks: sRGB's 1.0 at 80 of 80 cd/m² into BT.2100 PQ at 203 is
    ///    203 cd/m², and sRGB to sRGB with the same reference is 1.0 to 1.0.
    /// 3. With `opts.tone_map`, when the source's peak (its mastering peak, or its max_cll when
    ///    that's lower, scaled as in step 2) passes the target's (`dst.target_range()`), BT.2390's
    ///    EETF on the brightest of the three channels, and all three scaled by what it did to that
    ///    one, so the hue and saturation stay.
    /// 4. Back to the target's light: `cd/m² / unit(dst)` (for HLG, BT.2100's inverse OOTF).
    /// 5. Each channel to a signal with `dst`'s transfer function, then clipped to 0 to 1
    ///    unless `opts.extended`.
    ///
    /// Colors outside `dst`'s gamut are clipped, not mapped; the target primaries are not used.
    pub fn new(src: &Description, dst: &Description, opts: ConvertOpts) -> Conversion {
        let dst_ref = opts.reference.unwrap_or(dst.luminances.reference);
        let src_ref = src.luminances.reference;
        let anchor = if src_ref > 0.0 && dst_ref > 0.0 { dst_ref / src_ref } else { 1.0 };
        let scale_in = unit(src) * anchor;
        let scale_out = 1.0 / unit(dst).max(1e-9);
        let (src_min, mut src_max) = src.target_range();
        if let Some(cll) = src.max_cll.filter(|c| *c > 0.0) {
            src_max = src_max.min(cll);
        }
        let from = (src_min * anchor, src_max * anchor);
        let to = dst.target_range();
        let tone = (opts.tone_map && from.1 > to.1 * (1.0 + 1e-6)).then(|| Eetf::new(from, to));
        Conversion { src: src.tf, dst: dst.tf, matrix: primaries_matrix(&src.primaries, &dst.primaries), scale_in, scale_out, src_luma: rgb_to_xyz(&src.primaries).0[1], dst_luma: rgb_to_xyz(&dst.primaries).0[1], tone, extended: opts.extended }
    }

    /// Whether the conversion changes nothing (the same transfer function, primaries and
    /// reference white, and no tone mapping), so no shader is needed and direct scanout works.
    pub fn is_identity(&self) -> bool {
        self.src == self.dst && self.matrix.near(&Mat3::IDENTITY, 1e-6) && (self.scale_in * self.scale_out - 1.0).abs() < 1e-6 && self.tone.is_none()
    }

    /// The conversion on one straight (not premultiplied) color, on the CPU: exactly the steps
    /// of `GLSL`'s `sc_convert`.
    pub fn apply(&self, rgb: [f64; 3]) -> [f64; 3] {
        // 1. Decode to light, per channel.
        let mut v = rgb.map(|e| light(self.src, e));
        // 2. HLG source: BT.2100's OOTF from the scene luminance.
        if self.src == Tf::Hlg {
            let y = dot(self.src_luma, v).max(0.0);
            v = v.map(|c| c * y.powf(HLG_GAMMA - 1.0));
        }
        // 3. Primaries, and into the target's cd/m².
        v = self.matrix.mul_vec(v).map(|c| c * self.scale_in);
        // 4. Tone mapping on the brightest channel, all three scaled alike.
        if let Some(t) = &self.tone {
            let m = v[0].max(v[1]).max(v[2]);
            if m > 0.0 {
                let k = t.map(m) / m;
                v = v.map(|c| c * k);
            }
        }
        // 5. Into the target's light.
        v = v.map(|c| c * self.scale_out);
        // 6. HLG target: BT.2100's inverse OOTF from the display luminance.
        if self.dst == Tf::Hlg {
            let y = dot(self.dst_luma, v);
            let k = if y > 0.0 { y.powf((1.0 - HLG_GAMMA) / HLG_GAMMA) } else { 0.0 };
            v = v.map(|c| c * k);
        }
        // 7. Encode, per channel.
        v = v.map(|l| signal(self.dst, l));
        // 8. Clip unless the target is the extended composition space.
        if !self.extended {
            v = v.map(|c| c.clamp(0.0, 1.0));
        }
        v
    }

    /// The uniforms `GLSL` declares, in `UNIFORMS`' order.
    pub fn params(&self) -> ShaderParams {
        let (sc, sp) = tf_code(self.src);
        let (dc, dp) = tf_code(self.dst);
        let t = self.tone.unwrap_or(Eetf { lb: 0.0, lw: 1.0, min: 0.0, max: 1.0, ks: 1.0, peak: 10000.0 });
        let f = |v: f64| v as f32;
        ShaderParams {
            src_tf: [f(sc), f(sp)],
            dst_tf: [f(dc), f(dp)],
            matrix: self.matrix.to_gl(),
            scale: [f(self.scale_in), f(self.scale_out)],
            src_luma: self.src_luma.map(f),
            dst_luma: self.dst_luma.map(f),
            tone: [f(t.lb), f(t.lw), f(t.min), f(t.max)],
            tone2: [f(t.ks), f(t.peak), if self.tone.is_some() { 1.0 } else { 0.0 }],
            extended: if self.extended { 1.0 } else { 0.0 },
        }
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `Conversion`'s uniforms as plain numbers; each field is the uniform named `sc_` and its
/// name, of the GLSL type its length says (1 float, 2 vec2, 3 vec3, 4 vec4, 9 mat3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShaderParams {
    /// The source's transfer function: its code and parameter (`tf_code`).
    pub src_tf: [f32; 2],
    /// The target's transfer function: its code and parameter.
    pub dst_tf: [f32; 2],
    /// Source to target primaries, column by column (GL's order; upload untransposed).
    pub matrix: [f32; 9],
    /// Source light to the target's cd/m², and the target's cd/m² to its light.
    pub scale: [f32; 2],
    /// Each source and target primary's luminance, for HLG.
    pub src_luma: [f32; 3],
    pub dst_luma: [f32; 3],
    /// Tone mapping: the source's black and peak as PQ signals, the target's black and peak on
    /// the source's PQ scale.
    pub tone: [f32; 4],
    /// Tone mapping: the knee, the target's peak in cd/m², and 1 when on.
    pub tone2: [f32; 3],
    /// 1 when values below 0 and above 1 are kept.
    pub extended: f32,
}

/// The uniforms `GLSL` declares, in `ShaderParams::values`' order.
pub const UNIFORMS: &[&str] = &["sc_src_tf", "sc_dst_tf", "sc_matrix", "sc_scale", "sc_src_luma", "sc_dst_luma", "sc_tone", "sc_tone2", "sc_extended"];

impl ShaderParams {
    /// Each uniform's name and value; the value's length says its type.
    pub fn values(&self) -> [(&'static str, &[f32]); 9] {
        [
            (UNIFORMS[0], &self.src_tf[..]),
            (UNIFORMS[1], &self.dst_tf[..]),
            (UNIFORMS[2], &self.matrix[..]),
            (UNIFORMS[3], &self.scale[..]),
            (UNIFORMS[4], &self.src_luma[..]),
            (UNIFORMS[5], &self.dst_luma[..]),
            (UNIFORMS[6], &self.tone[..]),
            (UNIFORMS[7], &self.tone2[..]),
            (UNIFORMS[8], std::slice::from_ref(&self.extended)),
        ]
    }
}

/// GLSL ES 1.00 for a fragment shader that includes it after `precision highp float;`: the
/// `sc_` uniforms and `vec3 sc_convert(vec3 rgb)`, which does what `Conversion::apply` does to a
/// straight (not premultiplied) color. Each step is numbered as in `apply`.
pub const GLSL: &str = r#"
uniform vec2 sc_src_tf;
uniform vec2 sc_dst_tf;
uniform mat3 sc_matrix;
uniform vec2 sc_scale;
uniform vec3 sc_src_luma;
uniform vec3 sc_dst_luma;
uniform vec4 sc_tone;
uniform vec3 sc_tone2;
uniform float sc_extended;

float sc_pq_decode(float e) {
    float p = pow(clamp(e, 0.0, 1.0), 1.0 / 78.84375);
    return 10000.0 * pow(max(p - 0.8359375, 0.0) / (18.8515625 - 18.6875 * p), 1.0 / 0.1593017578125);
}

float sc_pq_encode(float l) {
    float y = pow(clamp(l / 10000.0, 0.0, 1.0), 0.1593017578125);
    return pow((0.8359375 + 18.8515625 * y) / (1.0 + 18.6875 * y), 78.84375);
}

float sc_hlg_oetf(float e) {
    e = max(e, 0.0);
    return e <= 1.0 / 12.0 ? sqrt(3.0 * e) : 0.17883277 * log(12.0 * e - 0.28466892) + 0.55991073;
}

float sc_hlg_inverse_oetf(float v) {
    v = max(v, 0.0);
    return v <= 0.5 ? v * v / 3.0 : (exp((v - 0.55991073) / 0.17883277) + 0.28466892) / 12.0;
}

// Codes: 0 linear, 1 sRGB, 2 power, 3 SMPTE 240M, 4 log, 5 PQ, 6 HLG (scene light), 7 ST 428-1.
float sc_decode(vec2 tf, float e) {
    float a = abs(e);
    float s = e < 0.0 ? -1.0 : 1.0;
    if (tf.x < 0.5) return e;
    if (tf.x < 1.5) return s * (a <= 0.04045 ? a / 12.92 : pow((a + 0.055) / 1.055, 2.4));
    if (tf.x < 2.5) return s * pow(a, tf.y);
    if (tf.x < 3.5) { e = max(e, 0.0); return e < 0.0912 ? e / 4.0 : pow((e + 0.1115) / 1.1115, 1.0 / 0.45); }
    if (tf.x < 4.5) return e <= 0.0 ? 0.0 : pow(10.0, (e - 1.0) * tf.y);
    if (tf.x < 5.5) return sc_pq_decode(e);
    if (tf.x < 6.5) return sc_hlg_inverse_oetf(e);
    return 52.37 / 48.0 * pow(max(e, 0.0), 2.6);
}

float sc_encode(vec2 tf, float l) {
    float a = abs(l);
    float s = l < 0.0 ? -1.0 : 1.0;
    if (tf.x < 0.5) return l;
    if (tf.x < 1.5) return s * (a <= 0.0031308 ? a * 12.92 : 1.055 * pow(a, 1.0 / 2.4) - 0.055);
    if (tf.x < 2.5) return s * pow(a, 1.0 / tf.y);
    if (tf.x < 3.5) { l = max(l, 0.0); return l < 0.0228 ? 4.0 * l : 1.1115 * pow(l, 0.45) - 0.1115; }
    if (tf.x < 4.5) return l < pow(10.0, -tf.y) ? 0.0 : 1.0 + log(l) / (2.302585093 * tf.y);
    if (tf.x < 5.5) return sc_pq_encode(l);
    if (tf.x < 6.5) return sc_hlg_oetf(l);
    return pow(max(l, 0.0) * 48.0 / 52.37, 1.0 / 2.6);
}

// BT.2390's EETF, in cd/m².
float sc_eetf(float nits) {
    float span = max(sc_tone.y - sc_tone.x, 1e-9);
    float e1 = clamp((sc_pq_encode(nits) - sc_tone.x) / span, 0.0, 1.0);
    float ks = sc_tone2.x;
    float e2 = e1;
    if (e1 > ks) {
        float t = (e1 - ks) / (1.0 - ks);
        float t2 = t * t;
        float t3 = t2 * t;
        e2 = (2.0 * t3 - 3.0 * t2 + 1.0) * ks + (t3 - 2.0 * t2 + t) * (1.0 - ks) + (-2.0 * t3 + 3.0 * t2) * sc_tone.w;
    }
    float r = 1.0 - e2;
    e2 += sc_tone.z * r * r * r * r;
    return min(sc_pq_decode(e2 * span + sc_tone.x), sc_tone2.y);
}

vec3 sc_convert(vec3 rgb) {
    // 1. Decode to light, per channel.
    vec3 v = vec3(sc_decode(sc_src_tf, rgb.r), sc_decode(sc_src_tf, rgb.g), sc_decode(sc_src_tf, rgb.b));
    // 2. HLG source: BT.2100's OOTF from the scene luminance.
    if (sc_src_tf.x > 5.5 && sc_src_tf.x < 6.5) v *= pow(max(dot(sc_src_luma, v), 0.0), 0.2);
    // 3. Primaries, and into the target's cd/m2.
    v = sc_matrix * v * sc_scale.x;
    // 4. Tone mapping on the brightest channel, all three scaled alike.
    if (sc_tone2.z > 0.5) {
        float m = max(max(v.r, v.g), v.b);
        if (m > 0.0) v *= sc_eetf(m) / m;
    }
    // 5. Into the target's light.
    v *= sc_scale.y;
    // 6. HLG target: BT.2100's inverse OOTF from the display luminance.
    if (sc_dst_tf.x > 5.5 && sc_dst_tf.x < 6.5) {
        float y = dot(sc_dst_luma, v);
        v *= y > 0.0 ? pow(y, -0.2 / 1.2) : 0.0;
    }
    // 7. Encode, per channel.
    v = vec3(sc_encode(sc_dst_tf, v.r), sc_encode(sc_dst_tf, v.g), sc_encode(sc_dst_tf, v.b));
    // 8. Clip unless the target is the extended composition space.
    if (sc_extended < 0.5) v = clamp(v, 0.0, 1.0);
    return v;
}
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Luminances;

    const ALL: [Tf; 12] = [Tf::Srgb, Tf::Gamma22, Tf::Gamma28, Tf::Bt1886, Tf::St240, Tf::Linear, Tf::Log100, Tf::Log316, Tf::Pq, Tf::Hlg, Tf::St428, Tf::Power(1.8)];

    fn close(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn matrix_inverse() {
        let m = Mat3([[2.0, 1.0, 0.5], [0.0, 3.0, -1.0], [1.0, 0.0, 1.0]]);
        assert!(m.mul(&m.inverse().unwrap()).near(&Mat3::IDENTITY, 1e-12));
        assert!(Mat3([[1.0, 2.0, 3.0], [2.0, 4.0, 6.0], [0.0, 0.0, 1.0]]).inverse().is_none());
        assert_eq!(Mat3([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]]).to_gl(), [1.0, 4.0, 7.0, 2.0, 5.0, 8.0, 3.0, 6.0, 9.0]);
    }

    #[test]
    fn srgb_to_xyz_matches_iec_61966_2_1() {
        let iec = Mat3([[0.4124, 0.3576, 0.1805], [0.2126, 0.7152, 0.0722], [0.0193, 0.1192, 0.9505]]);
        let m = rgb_to_xyz(&Primaries::SRGB);
        assert!(m.near(&iec, 1e-4), "{m:?}");
    }

    #[test]
    fn srgb_to_bt2020_matches_bt2087() {
        let bt2087 = Mat3([[0.6274, 0.3293, 0.0433], [0.0691, 0.9195, 0.0114], [0.0164, 0.0880, 0.8956]]);
        let m = primaries_matrix(&Primaries::SRGB, &Primaries::BT2020);
        assert!(m.near(&bt2087, 1e-4), "{m:?}");
        assert!(primaries_matrix(&Primaries::BT2020, &Primaries::SRGB).mul(&m).near(&Mat3::IDENTITY, 1e-12));
    }

    #[test]
    fn bradford_moves_white_onto_white() {
        let m = primaries_matrix(&Primaries::DCI_P3, &Primaries::SRGB);
        let w = m.mul_vec([1.0, 1.0, 1.0]);
        assert!(w.iter().all(|c| close(*c, 1.0, 1e-9)), "{w:?}");
        // Bradford's D65 to D50, as published (Lindbloom).
        let d50 = bradford([0.31271, 0.32902], [0.34567, 0.35850]);
        let known = Mat3([[1.0478112, 0.0228866, -0.0501270], [0.0295424, 0.9904844, -0.0170491], [-0.0092345, 0.0150436, 0.7521316]]);
        assert!(d50.near(&known, 2e-4), "{d50:?}");
    }

    #[test]
    fn transfer_functions_reference_values() {
        assert!(close(encode(Tf::Pq, 203.0), 0.5806, 1e-4));
        assert!(close(encode(Tf::Pq, 100.0), 0.5081, 1e-4));
        assert!(close(encode(Tf::Pq, 10000.0), 1.0, 1e-12));
        assert!(close(decode(Tf::Pq, 0.0), 0.0, 1e-12));
        assert!(close(decode(Tf::Srgb, 0.5), 0.21404, 1e-5));
        assert!(close(decode(Tf::Srgb, -0.5), -0.21404, 1e-5));
        assert!(close(decode(Tf::Srgb, 2.0), ((2.055f64) / 1.055).powf(2.4), 1e-12));
        assert!(close(hlg_oetf(1.0 / 12.0), 0.5, 1e-9));
        assert!(close(hlg_oetf(1.0), 1.0, 1e-6));
        assert!(close(decode(Tf::Hlg, 0.75), hlg_inverse_oetf(0.75).powf(1.2), 1e-12));
        // HLG at 75% is BT.2408's reference white, 203 of 1000 cd/m².
        assert!(close(decode(Tf::Hlg, 0.75) * 1000.0, 203.0, 2.0), "{}", decode(Tf::Hlg, 0.75) * 1000.0);
        assert!(close(decode(Tf::St240, 1.0), 1.0, 1e-4));
        assert!(close(encode(Tf::Log100, 0.01), 0.0, 1e-12));
        assert!(close(encode(Tf::Log100, 0.1), 0.5, 1e-12));
        assert!(close(encode(Tf::Log316, 1.0), 1.0, 1e-12));
        assert!(close(decode(Tf::St428, 1.0), 52.37 / 48.0, 1e-12));
        assert!(close(encode(Tf::Bt1886, 0.5), 0.5f64.powf(1.0 / 2.4), 1e-12));
    }

    #[test]
    fn transfer_functions_round_trip() {
        for tf in ALL {
            let top = if tf == Tf::Pq { 10000.0 } else { 1.0 };
            for i in 0..=100 {
                let x = top * i as f64 / 100.0;
                if matches!(tf, Tf::Log100) && x <= 0.01 || matches!(tf, Tf::Log316) && x < 0.0032 {
                    continue;
                }
                let back = decode(tf, encode(tf, x));
                assert!(close(back, x, 1e-6 * top), "{tf:?} {x} {back}");
                let s = i as f64 / 100.0;
                let again = encode(tf, decode(tf, s));
                if !matches!(tf, Tf::Log100 | Tf::Log316) || s > 0.0 {
                    assert!(close(again, s, 1e-6), "{tf:?} {s} {again}");
                }
            }
        }
        for tf in [Tf::Srgb, Tf::Linear, Tf::Gamma22, Tf::Power(2.4)] {
            for x in [-2.0, -0.3, -0.001, 1.5, 4.0] {
                assert!(close(decode(tf, encode(tf, x)), x, 1e-9), "{tf:?} {x}");
            }
        }
    }

    #[test]
    fn eetf_identity_monotonic_and_capped() {
        assert_eq!(eetf(123.0, (0.005, 1000.0), (0.0, 1000.0)), 123.0);
        let (src, dst) = ((0.005, 4000.0), (0.1, 600.0));
        let mut last = 0.0;
        for i in 0..=2000 {
            let n = 5000.0 * i as f64 / 2000.0;
            let o = eetf(n, src, dst);
            assert!(o >= last - 1e-9, "{n} {o} {last}");
            assert!(o <= 600.0 + 1e-9);
            last = o;
        }
        assert!(close(eetf(4000.0, src, dst), 600.0, 1.0));
        // Low and mid tones stay put.
        assert!(close(eetf(100.0, (0.0, 1000.0), (0.0, 600.0)), 100.0, 0.5));
    }

    #[test]
    fn srgb_to_srgb_is_identity() {
        let c = Conversion::new(&Description::srgb(), &Description::srgb(), ConvertOpts::default());
        assert!(c.is_identity());
        for v in [[0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [0.2, 0.5, 0.9]] {
            let o = c.apply(v);
            assert!((0..3).all(|i| close(o[i], v[i], 1e-9)), "{o:?}");
        }
        let brighter = Conversion::new(&Description::srgb(), &Description::srgb(), ConvertOpts { reference: Some(160.0), ..Default::default() });
        assert!(!brighter.is_identity());
        assert!(!Conversion::new(&Description::srgb(), &Description::bt2100_pq(), ConvertOpts::default()).is_identity());
    }

    #[test]
    fn srgb_white_into_pq_at_203() {
        let c = Conversion::new(&Description::srgb(), &Description::bt2100_pq(), ConvertOpts { reference: Some(203.0), extended: false, tone_map: true });
        let o = c.apply([1.0, 1.0, 1.0]);
        assert!(o.iter().all(|v| close(*v, 0.5806, 1e-4)), "{o:?}");
        assert!(close(o[0], pq_encode(203.0), 1e-9));
        let back = Conversion::new(&Description::bt2100_pq(), &Description::srgb(), ConvertOpts::default()).apply(o);
        assert!(back.iter().all(|v| close(*v, 1.0, 1e-6)), "{back:?}");
    }

    #[test]
    fn pq_1000_onto_600_display() {
        let mut src = Description::bt2100_pq();
        src.target_luminance = Some((0.005, 1000.0));
        let mut dst = Description::bt2100_pq();
        dst.target_luminance = Some((0.05, 600.0));
        let c = Conversion::new(&src, &dst, ConvertOpts { reference: None, extended: false, tone_map: true });
        for n in [100.0, 600.0, 800.0, 1000.0, 4000.0] {
            let p = pq_encode(n);
            let o = c.apply([p, p * 0.9, p * 0.5]);
            assert!(decode(Tf::Pq, o[0]) <= 600.0 + 1e-6, "{n} {o:?}");
        }
        let top = decode(Tf::Pq, c.apply([pq_encode(1000.0); 3])[0]);
        assert!(top > 550.0 && top <= 600.0 + 1e-6, "{top}");
        let off = Conversion::new(&src, &dst, ConvertOpts { tone_map: false, ..Default::default() });
        assert!(close(decode(Tf::Pq, off.apply([pq_encode(1000.0); 3])[0]), 1000.0, 1e-3));
    }

    #[test]
    fn extended_keeps_out_of_gamut() {
        let src = Description::new(Tf::Srgb, Primaries::BT2020);
        let lin = Description::new(Tf::Linear, Primaries::SRGB);
        let c = Conversion::new(&src, &lin, ConvertOpts { extended: true, ..Default::default() });
        let g = c.apply([0.0, 1.0, 0.0]);
        assert!(g[0] < -0.1 && g[1] > 1.0, "{g:?}");
        let s = Conversion::new(&src, &Description::srgb(), ConvertOpts { extended: true, ..Default::default() }).apply([0.0, 1.0, 0.0]);
        assert!(s[0] < 0.0 && s[1] > 1.0, "{s:?}");
        // Back again, losslessly.
        let back = Conversion::new(&lin, &src, ConvertOpts { extended: true, ..Default::default() }).apply(g);
        assert!(close(back[0], 0.0, 1e-9) && close(back[1], 1.0, 1e-9) && close(back[2], 0.0, 1e-9), "{back:?}");
        let clipped = Conversion::new(&src, &lin, ConvertOpts::default()).apply([0.0, 1.0, 0.0]);
        assert!(clipped[0] == 0.0 && clipped[1] == 1.0, "{clipped:?}");
    }

    #[test]
    fn hlg_round_trips_through_pq() {
        let hlg = Description::new(Tf::Hlg, Primaries::BT2020);
        let to_pq = Conversion::new(&hlg, &Description::bt2100_pq(), ConvertOpts::default());
        // HLG's reference white (75%) is PQ's (203 cd/m²).
        let w = decode(Tf::Pq, to_pq.apply([0.75; 3])[0]);
        assert!(close(w, 203.0, 2.0), "{w}");
        let back = Conversion::new(&Description::bt2100_pq(), &hlg, ConvertOpts::default());
        let v = [0.3, 0.6, 0.45];
        let o = back.apply(to_pq.apply(v));
        assert!((0..3).all(|i| close(o[i], v[i], 1e-6)), "{o:?}");
        assert!(Conversion::new(&hlg, &hlg, ConvertOpts::default()).is_identity());
    }

    #[test]
    fn relative_luminances_scale_by_reference() {
        let mut bright = Description::srgb();
        bright.luminances = Luminances { min: 0.2, max: 400.0, reference: 200.0 };
        // sRGB's 1.0 is reference white; on a target whose 1.0 is 400 with white at 200, it's 0.5 light.
        let c = Conversion::new(&Description::srgb(), &Description { tf: Tf::Linear, ..bright }, ConvertOpts { extended: true, ..Default::default() });
        assert!(close(c.apply([1.0; 3])[0], 0.5, 1e-9));
    }

    #[test]
    fn params_match_uniforms() {
        let p = Conversion::new(&Description::srgb(), &Description::bt2100_pq(), ConvertOpts::default()).params();
        let v = p.values();
        assert_eq!(v.len(), UNIFORMS.len());
        for (name, value) in v {
            assert!(
                GLSL.contains(&format!(
                    "uniform {} {name};",
                    match value.len() {
                        1 => "float",
                        2 => "vec2",
                        3 => "vec3",
                        4 => "vec4",
                        _ => "mat3",
                    }
                )),
                "{name}"
            );
        }
        assert_eq!(p.src_tf, [1.0, 2.4]);
        assert_eq!(p.dst_tf[0], 5.0);
        assert!(GLSL.contains("vec3 sc_convert(vec3 rgb)"));
        assert!(!GLSL.contains("switch") && !GLSL.contains("int "));
    }
}
