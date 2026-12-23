//! Color: what the numbers in a picture mean (its image description), and turning a picture
//! from one description into another.
//!
//! - `math`: transfer functions, primaries and the matrices between them, tone mapping, and the
//!   `Conversion` a shader applies (with the same steps on the CPU, for tests).
//! - `icc`: reading a display's ICC profile (matrix and curves, and its calibration curves).
//! - `edid`: what a display says it can show (its primaries, HDR and how bright it gets).
//! - `kms`: the display hardware's color steps (gamma and degamma tables, the color matrix)
//!   made from a profile, and the HDR metadata blob.
//! - `protocol`: wp-color-management-v1, so programs can say what their colors mean.

pub mod display;
pub mod edid;
pub mod icc;
pub mod kms;
pub mod math;
pub mod protocol;
pub mod render;

/// A color space's red, green and blue primaries and its white point, as CIE 1931 xy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Primaries {
    pub r: [f64; 2],
    pub g: [f64; 2],
    pub b: [f64; 2],
    pub w: [f64; 2],
}

/// D65, the white of sRGB, BT.2020 and Display P3.
pub const D65: [f64; 2] = [0.3127, 0.3290];
/// D50, the white ICC profiles' connection space is in.
#[cfg(test)]
pub const D50: [f64; 2] = [0.3457, 0.3585];

impl Primaries {
    /// sRGB and BT.709.
    pub const SRGB: Primaries = Primaries { r: [0.64, 0.33], g: [0.30, 0.60], b: [0.15, 0.06], w: D65 };
    /// BT.2020 and BT.2100.
    pub const BT2020: Primaries = Primaries { r: [0.708, 0.292], g: [0.170, 0.797], b: [0.131, 0.046], w: D65 };
    /// Display P3: DCI-P3's primaries with a D65 white.
    pub const DISPLAY_P3: Primaries = Primaries { r: [0.680, 0.320], g: [0.265, 0.690], b: [0.150, 0.060], w: D65 };
    /// DCI-P3, with the DCI white.
    pub const DCI_P3: Primaries = Primaries { r: [0.680, 0.320], g: [0.265, 0.690], b: [0.150, 0.060], w: [0.314, 0.351] };
    /// Adobe RGB (1998).
    pub const ADOBE_RGB: Primaries = Primaries { r: [0.64, 0.33], g: [0.21, 0.71], b: [0.15, 0.06], w: D65 };
    /// BT.470 System M (NTSC 1953), Illuminant C white.
    pub const PAL_M: Primaries = Primaries { r: [0.67, 0.33], g: [0.21, 0.71], b: [0.14, 0.08], w: [0.310, 0.316] };
    /// BT.601 625 lines (PAL, SECAM).
    pub const PAL: Primaries = Primaries { r: [0.64, 0.33], g: [0.29, 0.60], b: [0.15, 0.06], w: D65 };
    /// BT.601 525 lines and SMPTE 170M (NTSC).
    pub const NTSC: Primaries = Primaries { r: [0.630, 0.340], g: [0.310, 0.595], b: [0.155, 0.070], w: D65 };
    /// Generic film (H.273 ColourPrimaries 8), Illuminant C white.
    pub const GENERIC_FILM: Primaries = Primaries { r: [0.681, 0.319], g: [0.243, 0.692], b: [0.145, 0.049], w: [0.310, 0.316] };
    /// CIE 1931 XYZ as RGB, with an equal-energy white.
    pub const CIE1931_XYZ: Primaries = Primaries { r: [1.0, 0.0], g: [0.0, 1.0], b: [0.0, 0.0], w: [1.0 / 3.0, 1.0 / 3.0] };
}

/// How a channel's stored number relates to the light it stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tf {
    /// IEC 61966-2-1 sRGB, piecewise (also wp-color-management's compound_power_2_4). What
    /// every program that says nothing is taken to use.
    Srgb,
    /// A pure power of 2.2.
    Gamma22,
    /// A pure power of 2.8.
    Gamma28,
    /// BT.1886 with a black of 0, a pure power of 2.4.
    Bt1886,
    /// SMPTE 240M.
    St240,
    /// Linear light, and it may go below 0 and above 1 (scRGB and other extended linear).
    Linear,
    /// Logarithmic, 100:1.
    Log100,
    /// Logarithmic, 100·√10:1.
    Log316,
    /// SMPTE ST 2084, PQ: absolute, 0 to 10000 cd/m².
    Pq,
    /// ARIB STD-B67, Hybrid Log-Gamma, with a nominal peak of 1000 cd/m².
    Hlg,
    /// SMPTE ST 428-1, DCI's power of 2.6 on 52.37/48.
    St428,
    /// A pure power: the exponent, from 1.0 to 10.0.
    Power(f64),
}

impl Tf {
    /// Whether the numbers are absolute light (PQ), rather than relative to the display's.
    pub fn absolute(self) -> bool {
        matches!(self, Tf::Pq)
    }
}

/// How bright the darkest black, the brightest white and the white of a plain page (the
/// reference white, which an SDR picture's 1.0 is shown at) are, in cd/m².
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Luminances {
    pub min: f64,
    pub max: f64,
    pub reference: f64,
}

impl Luminances {
    /// What wp-color-management takes when a program gives none: by the transfer function.
    pub fn default_for(tf: Tf) -> Luminances {
        match tf {
            // 0.005 to 10000, with BT.2408's reference white.
            Tf::Pq => Luminances { min: 0.005, max: 10000.0, reference: 203.0 },
            // BT.2100 HLG's nominal display.
            Tf::Hlg => Luminances { min: 0.005, max: 1000.0, reference: 203.0 },
            // BT.1886's reference display.
            Tf::Bt1886 => Luminances { min: 0.01, max: 100.0, reference: 100.0 },
            // sRGB's reference display, for every other relative transfer function.
            _ => Luminances { min: 0.2, max: 80.0, reference: 80.0 },
        }
    }
}

/// What a picture's numbers mean: wp-color-management's image description.
#[derive(Clone, Debug, PartialEq)]
pub struct Description {
    pub tf: Tf,
    pub primaries: Primaries,
    pub luminances: Luminances,
    /// The colors the picture was made for (its mastering display), when said.
    pub target_primaries: Option<Primaries>,
    /// The mastering display's black and peak, in cd/m², when said.
    pub target_luminance: Option<(f64, f64)>,
    /// The brightest single pixel and the brightest frame average, in cd/m², when said.
    pub max_cll: Option<f64>,
    pub max_fall: Option<f64>,
}

impl Description {
    pub fn new(tf: Tf, primaries: Primaries) -> Description {
        Description { tf, primaries, luminances: Luminances::default_for(tf), target_primaries: None, target_luminance: None, max_cll: None, max_fall: None }
    }

    /// What a picture that says nothing is: sRGB.
    pub fn srgb() -> Description {
        Description::new(Tf::Srgb, Primaries::SRGB)
    }

    /// BT.2100 PQ: what HDR displays take.
    pub fn bt2100_pq() -> Description {
        Description::new(Tf::Pq, Primaries::BT2020)
    }

    /// The darkest and brightest the picture really uses: its mastering display's if said,
    /// else its luminances'.
    pub fn target_range(&self) -> (f64, f64) {
        self.target_luminance.unwrap_or((self.luminances.min, self.luminances.max))
    }
}
