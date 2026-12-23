//! A display's own color steps: HDR (BT.2100 PQ, with the HDR metadata and colorimetry the
//! display is sent) and a color profile, put into the display hardware's gamma and degamma
//! tables and color matrix. The hardware applies them to everything shown, a window's own
//! buffer and a torn frame included, so neither direct scanout nor tearing is given up.
//!
//! What a GPU or driver lacks is left out and said: no `Colorspace` or `HDR_OUTPUT_METADATA`
//! means no HDR; no color matrix means the profile's curves without its gamut; no gamma table
//! at all means the legacy gamma ramp, and failing that nothing.

use std::path::PathBuf;

use serde_json::{Value, json};
use smithay::backend::allocator::Fourcc;
use smithay::backend::drm::{DrmSurface, PropertyOwner};
use smithay::reexports::drm::control::{Device as ControlDevice, connector, crtc, property};

use super::edid::Edid;
use super::icc::Profile;
use super::kms::{self, Correction};

/// What the display, its connector and its CRTC can do with color.
#[derive(Clone, Debug, Default)]
pub struct Caps {
    pub edid: Option<Edid>,
    /// `Colorspace`'s values for BT.2020 RGB and for the default.
    pub bt2020: Option<u64>,
    pub colorspace_default: Option<u64>,
    /// `Colorspace` as the connector has it now.
    pub colorspace_now: Option<u64>,
    pub hdr_metadata: bool,
    /// Whether `HDR_OUTPUT_METADATA` holds something now (another program's HDR).
    pub hdr_metadata_now: bool,
    /// `max bpc`'s range.
    pub max_bpc: Option<(u64, u64)>,
    pub gamma_size: usize,
    pub degamma_size: usize,
    pub ctm: bool,
    /// Entries in the legacy gamma ramp.
    pub legacy_gamma: usize,
}

fn props<D: ControlDevice, H: smithay::reexports::drm::control::ResourceHandle>(dev: &D, handle: H) -> Vec<(String, property::Info, u64)> {
    let Ok(set) = dev.get_properties(handle) else { return Vec::new() };
    let (handles, values) = set.as_props_and_values();
    handles.iter().zip(values).filter_map(|(h, v)| dev.get_property(*h).ok().map(|i| (i.name().to_string_lossy().into_owned(), i, *v))).collect()
}

/// Look at what the display's connector and CRTC have.
pub fn probe<D: ControlDevice>(dev: &D, connector: connector::Handle, crtc: crtc::Handle) -> Caps {
    let mut caps = Caps::default();
    for (name, info, value) in props(dev, connector) {
        match name.as_str() {
            "EDID" if value != 0 => caps.edid = dev.get_property_blob(value).ok().map(|b| super::edid::parse(&b)),
            "Colorspace" => {
                if let property::ValueType::Enum(e) = info.value_type() {
                    let (_, entries) = e.values();
                    let find = |n: &str| entries.iter().find(|v| v.name().to_bytes() == n.as_bytes()).map(|v| v.value());
                    caps.bt2020 = find("BT2020_RGB");
                    caps.colorspace_default = find("Default");
                    caps.colorspace_now = Some(value);
                }
            }
            "HDR_OUTPUT_METADATA" => {
                caps.hdr_metadata = true;
                caps.hdr_metadata_now = value != 0;
            }
            "max bpc" => {
                if let property::ValueType::UnsignedRange(lo, hi) = info.value_type() {
                    caps.max_bpc = Some((lo, hi));
                }
            }
            _ => {}
        }
    }
    for (name, _, value) in props(dev, crtc) {
        match name.as_str() {
            "GAMMA_LUT_SIZE" => caps.gamma_size = value as usize,
            "DEGAMMA_LUT_SIZE" => caps.degamma_size = value as usize,
            "CTM" => caps.ctm = true,
            _ => {}
        }
    }
    caps.legacy_gamma = dev.get_crtc(crtc).map(|c| c.gamma_length() as usize).unwrap_or(0);
    caps
}

/// What the settings ask of a display.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Want {
    pub hdr: bool,
    pub icc: Option<PathBuf>,
    pub sdr_white: f64,
}

/// What a display is doing with color, and why not when it isn't.
#[derive(Clone, Debug)]
pub struct Status {
    pub hdr_supported: Result<(), String>,
    pub hdr: bool,
    pub hdr_why: Option<String>,
    pub icc: Option<String>,
    pub icc_applied: Option<Correction>,
    pub icc_why: Option<String>,
    pub icc_name: Option<String>,
    /// The display's peak and black, as used for tone mapping.
    pub range: Option<(f64, f64)>,
    pub format: Option<Fourcc>,
}

impl Default for Status {
    fn default() -> Self {
        Status { hdr_supported: Err(String::new()), hdr: false, hdr_why: None, icc: None, icc_applied: None, icc_why: None, icc_name: None, range: None, format: None }
    }
}

impl Status {
    pub fn json(&self) -> Value {
        json!({
            "hdr_supported": self.hdr_supported.is_ok(),
            "hdr": self.hdr,
            "hdr_why": self.hdr_why.clone().or_else(|| self.hdr_supported.clone().err()),
            "luminance": self.range.map(|(min, max)| json!({"min": min, "max": max})),
            "format": self.format.map(|f| format!("{f:?}")),
            "icc": self.icc,
            "icc_profile": self.icc_name,
            "icc_applied": self.icc_applied.as_ref().map(|c| match c {
                Correction::Full => "full",
                Correction::Curves => "curves",
                Correction::Calibration => "calibration",
                Correction::None(_) => "none",
            }),
            "icc_why": self.icc_why,
        })
    }
}

/// Whether HDR can be shown, and why not.
pub fn hdr_supported(caps: &Caps, atomic: bool) -> Result<(), String> {
    if !atomic {
        return Err("the GPU's driver has no atomic modesetting".into());
    }
    if caps.bt2020.is_none() {
        return Err("the GPU's driver has no BT.2020 Colorspace for this connector".into());
    }
    if !caps.hdr_metadata {
        return Err("the GPU's driver has no HDR_OUTPUT_METADATA for this connector".into());
    }
    match &caps.edid {
        Some(e) if e.pq => Ok(()),
        Some(_) => Err("the display doesn't say it takes HDR (PQ)".into()),
        None => Err("the display didn't say what it can show (no EDID)".into()),
    }
}

/// The color steps set on one display: the blobs Softcore made, and what it set.
#[derive(Debug, Default)]
pub struct Applied {
    blobs: Vec<u64>,
    /// The gamma tables or matrix were set through properties, so turning the profile off
    /// sets them back.
    luts: bool,
    /// The tables set, by name, with the blob each holds (0 for none), to set again in a
    /// commit of their own.
    tables: Vec<(&'static str, u64)>,
    legacy: bool,
    /// HDR's connector properties were set (now or by an earlier HDR), so turning it off sets
    /// them back to SDR.
    hdr_props: bool,
    pub want: Option<Want>,
}

fn blob<D: ControlDevice>(dev: &D, data: &[u8]) -> Result<u64, String> {
    let mut data = data.to_vec();
    let made = drm_ffi::mode::create_property_blob(dev.as_fd(), &mut data).map_err(|e| e.to_string())?;
    Ok(made.blob_id as u64)
}

impl Applied {
    fn forget_blobs<D: ControlDevice>(&mut self, dev: &D) {
        for b in self.blobs.drain(..) {
            let _ = dev.destroy_property_blob(b);
        }
    }

    pub fn drop_blobs<D: ControlDevice>(&mut self, dev: &D) {
        self.forget_blobs(dev);
    }
}

fn set(surface: &DrmSurface, owner: PropertyOwner, name: &'static str, value: Option<u64>) -> Result<(), String> {
    surface.set_property(owner, name, value).map_err(|e| format!("{name}: {e}"))
}

/// Read a color profile: `~` is the home folder, and a bare name is looked for in the usual
/// places for ICC profiles.
pub fn read_profile(path: &std::path::Path) -> Result<(Profile, PathBuf), String> {
    let found = locate(path).ok_or_else(|| format!("{} doesn't exist", path.display()))?;
    let bytes = std::fs::read(&found).map_err(|e| format!("couldn't read {}: {e}", found.display()))?;
    let profile = super::icc::parse(&bytes).map_err(|e| format!("{} isn't a color profile Softcore can use: {e}", found.display()))?;
    Ok((profile, found))
}

fn locate(path: &std::path::Path) -> Option<PathBuf> {
    let home = rivet_xdg::places::home();
    let p = match path.to_str().and_then(|s| s.strip_prefix("~/")) {
        Some(rest) => home.join(rest),
        None => path.to_path_buf(),
    };
    if p.is_absolute() {
        return p.exists().then_some(p);
    }
    let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".local/share"));
    [data.join("icc"), home.join(".color/icc"), PathBuf::from("/usr/share/color/icc"), PathBuf::from("/usr/local/share/color/icc"), PathBuf::from("/var/lib/colord/icc")].into_iter().map(|d| d.join(&p)).find(|c| c.exists())
}

/// The 10-bit formats HDR is drawn in, in order of preference.
pub const DEEP: [Fourcc; 4] = [Fourcc::Xrgb2101010, Fourcc::Xbgr2101010, Fourcc::Argb2101010, Fourcc::Abgr2101010];

/// Set the display's HDR properties, or set them back to SDR. Errors leave nothing changed.
pub fn set_hdr<D: ControlDevice>(dev: &D, surface: &DrmSurface, connector: connector::Handle, caps: &Caps, applied: &mut Applied, on: bool, sdr_white: f64) -> Result<(), String> {
    let conn = PropertyOwner::Connector(connector);
    if on {
        let edid = caps.edid.clone().unwrap_or_default();
        let meta = kms::HdrMetadata::from_edid(&edid);
        let id = blob(dev, &kms::hdr_metadata_blob(&meta))?;
        let _ = sdr_white;
        let result = (|| {
            set(surface, conn, "HDR_OUTPUT_METADATA", Some(id))?;
            set(surface, conn, "Colorspace", caps.bt2020)?;
            if let Some((lo, hi)) = caps.max_bpc {
                // 10 bits at least, or the panel gets 8 and PQ bands.
                let _ = set(surface, conn, "max bpc", Some(10u64.clamp(lo, hi).max(lo)));
            }
            Ok(())
        })();
        if let Err(e) = result {
            let _ = surface.set_property(conn, "HDR_OUTPUT_METADATA", None);
            let _ = surface.set_property(conn, "Colorspace", None);
            let _ = surface.set_property(conn, "max bpc", None);
            let _ = dev.destroy_property_blob(id);
            return Err(e);
        }
        applied.blobs.push(id);
        applied.hdr_props = true;
        Ok(())
    } else if applied.hdr_props || caps.hdr_metadata_now || caps.colorspace_now.is_some_and(|c| Some(c) != caps.colorspace_default) {
        // Back to SDR, also when an earlier program left HDR on.
        if caps.hdr_metadata {
            set(surface, conn, "HDR_OUTPUT_METADATA", Some(0))?;
        }
        if caps.colorspace_default.is_some() {
            set(surface, conn, "Colorspace", caps.colorspace_default)?;
        }
        let _ = surface.set_property(conn, "max bpc", None);
        applied.hdr_props = false;
        Ok(())
    } else {
        Ok(())
    }
}

/// The entries in each gamma ramp a program may set on this display (wlr-gamma-control): the
/// atomic gamma table's, else the legacy ramp's. None when it has neither.
pub fn gamma_size(surface: &DrmSurface, caps: &Caps) -> Option<usize> {
    if caps.gamma_size >= 2 && surface.has_property(PropertyOwner::Crtc, "GAMMA_LUT") { Some(caps.gamma_size) } else { (caps.legacy_gamma >= 2).then_some(caps.legacy_gamma) }
}

/// Put a profile and a program's gamma ramp into the display hardware, or take them out
/// (both `None`). Says how much of the profile is applied (`Correction::None` with no
/// profile), or why nothing could be.
pub fn set_tables<D: ControlDevice>(dev: &D, surface: &DrmSurface, crtc: crtc::Handle, caps: &Caps, applied: &mut Applied, profile: Option<&Profile>, ramp: Option<&kms::Ramp>) -> Result<Correction, String> {
    let crtc_owner = PropertyOwner::Crtc;
    if profile.is_none() && ramp.is_none() {
        // Held at 0 rather than left alone, so every full commit (the first, and the one after
        // the TTY comes back) takes off whatever tables another program left.
        for name in TABLES {
            if surface.has_property(crtc_owner, name)
                && let Err(e) = set(surface, crtc_owner, name, Some(0))
                && applied.luts
            {
                return Err(e);
            }
        }
        applied.luts = false;
        applied.tables.clear();
        if applied.legacy {
            let ramp = identity_ramp(caps.legacy_gamma);
            let _ = dev.set_gamma(crtc, &ramp, &ramp, &ramp);
            applied.legacy = false;
        }
        return Ok(Correction::None("no profile"));
    };
    let atomic = surface.has_property(crtc_owner, "GAMMA_LUT");
    if atomic && caps.gamma_size > 0 {
        let kcaps = kms::Caps { gamma_size: caps.gamma_size, degamma_size: if surface.has_property(crtc_owner, "DEGAMMA_LUT") { caps.degamma_size } else { 0 }, ctm: caps.ctm && surface.has_property(crtc_owner, "CTM") };
        let plan = kms::plan_with(profile, &kcaps, ramp);
        let mut made = Vec::new();
        let mut mk = |data: Option<Vec<u8>>| -> Result<u64, String> {
            match data {
                Some(d) => {
                    let id = blob(dev, &d)?;
                    made.push(id);
                    Ok(id)
                }
                None => Ok(0),
            }
        };
        let degamma = mk(plan.degamma.as_deref().map(kms::lut_blob))?;
        let ctm = mk(plan.ctm.as_ref().map(kms::ctm_blob))?;
        let gamma = mk(plan.gamma.as_deref().map(kms::lut_blob))?;
        let mut tables = Vec::new();
        if kcaps.degamma_size > 0 {
            tables.push(("DEGAMMA_LUT", degamma));
        }
        if kcaps.ctm {
            tables.push(("CTM", ctm));
        }
        tables.push(("GAMMA_LUT", gamma));
        let result = tables.iter().try_for_each(|(name, value)| set(surface, crtc_owner, name, Some(*value)));
        if let (Correction::None(why), None) = (&plan.what, &plan.gamma) {
            return Err(why.to_string());
        }
        match result {
            Ok(()) => {
                applied.forget_blobs(dev);
                applied.blobs.extend(made);
                applied.luts = true;
                applied.tables = tables;
                return Ok(plan.what);
            }
            Err(e) => {
                for name in ["DEGAMMA_LUT", "CTM", "GAMMA_LUT"] {
                    let _ = surface.set_property(crtc_owner, name, None);
                }
                for id in made {
                    let _ = dev.destroy_property_blob(id);
                }
                tracing::info!("the color tables were refused ({e}): trying the legacy gamma ramp");
            }
        }
    }
    if caps.legacy_gamma >= 2 {
        let p = kms::plan_with(profile, &kms::Caps { gamma_size: caps.legacy_gamma, degamma_size: 0, ctm: false }, ramp);
        let gamma = p.gamma.ok_or("the profile has nothing for a gamma ramp")?;
        let [r, g, b] = [0, 1, 2].map(|c| gamma.iter().map(|e| e[c]).collect::<Vec<u16>>());
        dev.set_gamma(crtc, &r, &g, &b).map_err(|e| format!("the GPU's driver refused the gamma ramp: {e}"))?;
        applied.legacy = true;
        return Ok(p.what);
    }
    Err("the GPU's driver has no gamma table for this display".into())
}

/// The CRTC's color tables, in the order the hardware applies them.
const TABLES: [&str; 3] = ["DEGAMMA_LUT", "CTM", "GAMMA_LUT"];

fn identity_ramp(n: usize) -> Vec<u16> {
    let n = n.max(2);
    (0..n).map(|i| (i * 0xffff / (n - 1)) as u16).collect()
}

/// Set the legacy gamma ramp again, after another program had the display: the profile's and
/// the night light's, or a straight one when the driver has only the legacy ramp and there
/// is neither. The atomic tables need nothing here: smithay's state is reset when the TTY
/// comes back, so the next frame is a full commit that sets them again.
pub fn restore_legacy<D: ControlDevice>(dev: &D, crtc: crtc::Handle, caps: &Caps, applied: &Applied, profile: Option<&Profile>, ramp: Option<&kms::Ramp>) {
    if applied.legacy
        && let Some([r, g, b]) = kms::legacy_ramp(profile, caps.legacy_gamma, ramp)
    {
        let _ = dev.set_gamma(crtc, &r, &g, &b);
    } else if caps.gamma_size == 0 && caps.legacy_gamma >= 2 {
        let ramp = identity_ramp(caps.legacy_gamma);
        let _ = dev.set_gamma(crtc, &ramp, &ramp, &ramp);
    }
}

/// Take the color tables Softcore set off a CRTC now, in a commit of its own: before
/// Softcore switches to another TTY, and when it quits, so neither shows this profile. It
/// needs DRM master, which logind has already taken when another program switches the TTY.
/// Smithay still counts them as set; `put_back`, `restore_legacy` and the next full commit
/// put them back.
pub fn take_off<D: ControlDevice>(dev: &D, crtc: crtc::Handle, caps: &Caps, applied: &Applied) -> Result<(), String> {
    if applied.legacy {
        let ramp = identity_ramp(caps.legacy_gamma);
        dev.set_gamma(crtc, &ramp, &ramp, &ramp).map_err(|e| e.to_string())?;
    }
    if applied.luts {
        zero_tables(dev, &[crtc], true)?;
    }
    Ok(())
}

/// Set the tables `take_off` took off again, when the display stayed Softcore's: a TTY switch
/// that didn't happen.
pub fn put_back<D: ControlDevice>(dev: &D, crtc: crtc::Handle, caps: &Caps, applied: &Applied, profile: Option<&Profile>, ramp: Option<&kms::Ramp>) {
    use smithay::reexports::drm::control::AtomicCommitFlags;
    use smithay::reexports::drm::control::atomic::AtomicModeReq;
    restore_legacy(dev, crtc, caps, applied, profile, ramp);
    if !applied.luts {
        return;
    }
    let mut req = AtomicModeReq::new();
    for (name, info, _) in props(dev, crtc) {
        if let Some((_, value)) = applied.tables.iter().find(|(n, _)| *n == name) {
            req.add_raw_property(crtc.into(), info.handle(), *value);
        }
    }
    if let Err(e) = dev.atomic_commit(AtomicCommitFlags::empty(), req) {
        tracing::warn!("couldn't put the color tables back on the display: {e}");
    }
}

/// At start, before smithay notes the display's state to restore on quitting: take off any
/// color tables an earlier program left on any CRTC (a Softcore that crashed, or another
/// compositor), so a display with no `icc=` shows none. Says how many CRTCs had some.
pub fn clear_left_over<D: ControlDevice>(dev: &D) -> usize {
    let Ok(res) = dev.resource_handles() else { return 0 };
    let crtcs = res.crtcs();
    if dev.set_client_capability(smithay::reexports::drm::ClientCapability::Atomic, true).is_ok() {
        return zero_tables(dev, crtcs, false).unwrap_or_else(|e| {
            tracing::warn!("couldn't take off the color tables an earlier program left: {e}");
            0
        });
    }
    // Only the legacy ramp: put a straight one wherever it isn't.
    let mut cleared = 0;
    for crtc in crtcs {
        let n = dev.get_crtc(*crtc).map(|c| c.gamma_length() as usize).unwrap_or(0);
        if n < 2 {
            continue;
        }
        let (mut r, mut g, mut b) = (vec![0u16; n], vec![0u16; n], vec![0u16; n]);
        let straight = identity_ramp(n);
        if dev.get_gamma(*crtc, &mut r, &mut g, &mut b).is_ok() && (r != straight || g != straight || b != straight) && dev.set_gamma(*crtc, &straight, &straight, &straight).is_ok() {
            cleared += 1;
        }
    }
    cleared
}

/// One atomic commit setting every color table on the CRTCs to none: all of them, or only
/// those that hold one now. Says how many CRTCs it changed.
fn zero_tables<D: ControlDevice>(dev: &D, crtcs: &[crtc::Handle], all: bool) -> Result<usize, String> {
    use smithay::reexports::drm::control::AtomicCommitFlags;
    use smithay::reexports::drm::control::atomic::AtomicModeReq;
    let mut req = AtomicModeReq::new();
    let mut changed = 0;
    for crtc in crtcs {
        let mut any = false;
        for (name, info, value) in props(dev, *crtc) {
            if TABLES.contains(&name.as_str()) && (all || value != 0) {
                req.add_raw_property((*crtc).into(), info.handle(), 0);
                any = true;
            }
        }
        changed += any as usize;
    }
    if changed > 0 {
        dev.atomic_commit(AtomicCommitFlags::empty(), req).map_err(|e| e.to_string())?;
    }
    Ok(changed)
}
