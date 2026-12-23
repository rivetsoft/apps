//! wp-color-management-v1: programs say what the numbers in their pictures mean (an image
//! description: transfer function, primaries, luminances, HDR metadata), and ask what each
//! display wants. Only parametric descriptions are made (no ICC files).
//!
//! - A surface's description is kept with its other state and applied on commit;
//!   `surface_description` reads it.
//! - Each display has a description (`set_output_description`, sRGB until one is set), which
//!   programs read through wp_color_management_output_v1, and which is the preferred one for
//!   the surfaces on that display (wp_color_management_surface_feedback_v1).
//! - Every description record has an identity, a number never used twice; two image
//!   description objects with the same identity are the same record.
//!
//! Rendering intents: perceptual and relative are both shown the same way, reference white to
//! reference white.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::{Value, json};
use smithay::desktop::{WindowSurfaceType, find_popup_root_surface, layer_map_for_output};
use smithay::output::{Output, WeakOutput};
use smithay::reexports::wayland_protocols::wp::color_management::v1::server::wp_color_management_output_v1::{self, WpColorManagementOutputV1};
use smithay::reexports::wayland_protocols::wp::color_management::v1::server::wp_color_management_surface_feedback_v1::{self, WpColorManagementSurfaceFeedbackV1};
use smithay::reexports::wayland_protocols::wp::color_management::v1::server::wp_color_management_surface_v1::{self, WpColorManagementSurfaceV1};
use smithay::reexports::wayland_protocols::wp::color_management::v1::server::wp_color_manager_v1::{self, Feature, RenderIntent, TransferFunction, WpColorManagerV1};
use smithay::reexports::wayland_protocols::wp::color_management::v1::server::wp_image_description_creator_params_v1::{self, WpImageDescriptionCreatorParamsV1};
use smithay::reexports::wayland_protocols::wp::color_management::v1::server::wp_image_description_info_v1::WpImageDescriptionInfoV1;
use smithay::reexports::wayland_protocols::wp::color_management::v1::server::wp_image_description_v1::{self, WpImageDescriptionV1};
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{Client, DataInit, DisplayHandle, New, Resource, Weak};
use smithay::wayland::compositor::{Cacheable, with_states};
use smithay::wayland::{Dispatch2, GlobalDispatch2};

use super::{Description, Luminances, Primaries, Tf};
use crate::state::State;

const VERSION: u32 = 3;

pub fn init(dh: &DisplayHandle) {
    dh.create_global::<State, WpColorManagerV1, _>(VERSION, Manager);
}

/// The protocol objects that hear about changes (each display's color-management objects and
/// each surface's feedback object), and the surfaces that were given a color-management
/// surface object. Kept in `State`.
#[derive(Default)]
pub struct Objects {
    outputs: Vec<WpColorManagementOutputV1>,
    feedbacks: Vec<WpColorManagementSurfaceFeedbackV1>,
    surfaces: Vec<Weak<WlSurface>>,
}

/// One image description record: what it is, and its identity.
#[derive(Debug)]
struct Record {
    desc: Arc<Description>,
    identity: u64,
}

impl Record {
    fn new(desc: Description) -> Arc<Record> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Arc::new(Record { desc: Arc::new(desc), identity: NEXT.fetch_add(1, Ordering::Relaxed) })
    }

    /// The one record every display without a description of its own shares: sRGB.
    fn srgb() -> Arc<Record> {
        static SRGB: OnceLock<Arc<Record>> = OnceLock::new();
        SRGB.get_or_init(|| Record::new(Description::srgb())).clone()
    }
}

// ---- displays ----

/// A display's description, kept with the display.
struct OutputRecord(Mutex<Arc<Record>>);

fn output_record(output: &Output) -> Arc<Record> {
    output.user_data().get::<OutputRecord>().map(|r| r.0.lock().unwrap().clone()).unwrap_or_else(Record::srgb)
}

/// What a display takes: sRGB until `set_output_description` says otherwise.
pub fn output_description(_state: &State, output: &Output) -> Arc<Description> {
    output_record(output).desc.clone()
}

/// Say what a display takes from now on. Programs watching the display hear of it (and surfaces
/// on it, after the next `refresh_feedback`); nothing is sent when it is the same.
pub fn set_output_description(state: &mut State, output: &Output, desc: Description) {
    if *output_record(output).desc == desc {
        return;
    }
    let record = Record::new(desc);
    output.user_data().insert_if_missing_threadsafe(|| OutputRecord(Mutex::new(Record::srgb())));
    *output.user_data().get::<OutputRecord>().unwrap().0.lock().unwrap() = record;
    state.color.outputs.retain(|o| o.is_alive());
    let mut told: Vec<Client> = Vec::new();
    for obj in &state.color.outputs {
        if obj.data::<OutputObject>().and_then(|d| d.output.as_ref()).is_some_and(|w| *output == *w) {
            obj.image_description_changed();
            if let Some(client) = obj.client()
                && !told.iter().any(|c| c.id() == client.id())
            {
                told.push(client);
            }
        }
    }
    // Each display's changes end with one wl_output.done.
    for client in told {
        for wl in output.client_outputs(&client) {
            if wl.version() >= 2 {
                wl.done();
            }
        }
    }
}

// ---- surfaces ----

/// What a surface's program said its colors mean, double-buffered with its other state.
#[derive(Clone, Debug, Default)]
struct SurfaceColor(Option<Arc<Record>>);

impl Cacheable for SurfaceColor {
    fn commit(&mut self, _dh: &DisplayHandle) -> Self {
        self.clone()
    }

    fn merge_into(self, into: &mut Self, _dh: &DisplayHandle) {
        *into = self;
    }
}

/// What the surface's colors mean, as of its last commit. None when its program said nothing,
/// which means sRGB.
pub fn surface_description(surface: &WlSurface) -> Option<Arc<Description>> {
    with_states(surface, |s| s.cached_state.get::<SurfaceColor>().current().0.as_ref().map(|r| r.desc.clone()))
}

/// Every surface whose program said what its colors mean, as of its last commit, with that
/// description. Only surfaces that ever had a color-management surface object are looked at.
pub fn described(state: &State) -> Vec<(WlSurface, Arc<Description>)> {
    state.color.surfaces.iter().filter_map(|w| w.upgrade().ok()).filter_map(|s| surface_description(&s).map(|d| (s, d))).collect()
}

/// A surface has a color-management surface object: a second one is an error.
#[derive(Default)]
struct Taken(AtomicBool);

/// The display a surface is shown on: its window's (a window is on one display at a time), its
/// layer's, or its lock screen's; popups and subsurfaces go with what they belong to. Anything
/// else (a cursor, say) is on the display with the focus.
fn output_of(state: &State, surface: &WlSurface) -> Option<Output> {
    let mut root = crate::state::root_surface(surface);
    if let Some(popup) = state.popups.find_popup(&root)
        && let Ok(parent) = find_popup_root_surface(&popup)
    {
        root = crate::state::root_surface(&parent);
    }
    if let Some(id) = state.win_for_surface(&root)
        && let Some(o) = state.wins.get(&id).and_then(|w| w.output.as_deref()).and_then(|name| state.output_named(name))
    {
        return Some(o.clone());
    }
    if let Some(o) = state.outputs.iter().find(|o| layer_map_for_output(o).layer_for_surface(&root, WindowSurfaceType::TOPLEVEL).is_some()) {
        return Some(o.clone());
    }
    if let Some((o, _)) = state.lock.surfaces.iter().find(|(_, l)| *l.wl_surface() == root) {
        return Some(o.clone());
    }
    state.active_output().cloned()
}

/// The description a surface would best be drawn in: its display's.
fn preferred(state: &State, surface: &WlSurface) -> Arc<Record> {
    output_of(state, surface).map(|o| output_record(&o)).unwrap_or_else(Record::srgb)
}

/// Tell every program watching a surface when the display it is on, or that display's
/// description, changed. Called after each frame; it only compares identities.
pub fn refresh_feedback(state: &mut State) {
    state.color.outputs.retain(|o| o.is_alive());
    state.color.surfaces.retain(|w| w.upgrade().is_ok());
    state.color.feedbacks.retain(|f| f.is_alive());
    let state = &*state;
    for f in &state.color.feedbacks {
        let Some(data) = f.data::<Feedback>() else { continue };
        let Ok(surface) = data.surface.upgrade() else { continue };
        let identity = preferred(state, &surface).identity;
        if data.last.swap(identity, Ordering::Relaxed) != identity {
            if f.version() >= wp_color_management_surface_feedback_v1::EVT_PREFERRED_CHANGED2_SINCE {
                f.preferred_changed2((identity >> 32) as u32, identity as u32);
            } else {
                f.preferred_changed(identity as u32);
            }
        }
    }
}

// ---- making descriptions from parameters ----

/// Why a parametric creator's request is refused (its protocol errors).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamError {
    IncompleteSet,
    AlreadySet,
    InvalidTf,
    InvalidPrimariesNamed,
    InvalidLuminance,
}

impl ParamError {
    fn code(self) -> wp_image_description_creator_params_v1::Error {
        use wp_image_description_creator_params_v1::Error as E;
        match self {
            ParamError::IncompleteSet => E::IncompleteSet,
            ParamError::AlreadySet => E::AlreadySet,
            ParamError::InvalidTf => E::InvalidTf,
            ParamError::InvalidPrimariesNamed => E::InvalidPrimariesNamed,
            ParamError::InvalidLuminance => E::InvalidLuminance,
        }
    }

    fn message(self) -> &'static str {
        match self {
            ParamError::IncompleteSet => "the transfer function and the primaries must both be set",
            ParamError::AlreadySet => "this property was already set",
            ParamError::InvalidTf => "transfer function not supported",
            ParamError::InvalidPrimariesNamed => "named primaries not supported",
            ParamError::InvalidLuminance => "invalid luminance or luminance range",
        }
    }
}

/// The named transfer functions Softcore takes, as advertised to a client of this version:
/// the deprecated srgb for version 1, compound_power_2_4 from version 2.
fn named_tfs(version: u32) -> Vec<(TransferFunction, Tf)> {
    use TransferFunction as T;
    let srgb = if version >= 2 { T::CompoundPower24 } else { T::Srgb };
    vec![(srgb, Tf::Srgb), (T::Gamma22, Tf::Gamma22), (T::Gamma28, Tf::Gamma28), (T::Bt1886, Tf::Bt1886), (T::St240, Tf::St240), (T::ExtLinear, Tf::Linear), (T::Log100, Tf::Log100), (T::Log316, Tf::Log316), (T::St2084Pq, Tf::Pq), (T::Hlg, Tf::Hlg), (T::St428, Tf::St428)]
}

/// A named transfer function's meaning, if a client of this version may use it.
pub fn tf_from_named(value: u32, version: u32) -> Option<Tf> {
    named_tfs(version).into_iter().find(|(n, _)| u32::from(*n) == value).map(|(_, tf)| tf)
}

fn tf_named(tf: Tf, version: u32) -> Option<TransferFunction> {
    named_tfs(version).into_iter().find(|(_, t)| *t == tf).map(|(n, _)| n)
}

/// The named primaries Softcore takes, and their names in `softcore msg`.
fn named_primaries() -> [(wp_color_manager_v1::Primaries, Primaries, &'static str); 10] {
    use wp_color_manager_v1::Primaries as P;
    [
        (P::Srgb, Primaries::SRGB, "srgb"),
        (P::PalM, Primaries::PAL_M, "pal_m"),
        (P::Pal, Primaries::PAL, "pal"),
        (P::Ntsc, Primaries::NTSC, "ntsc"),
        (P::GenericFilm, Primaries::GENERIC_FILM, "generic_film"),
        (P::Bt2020, Primaries::BT2020, "bt2020"),
        (P::Cie1931Xyz, Primaries::CIE1931_XYZ, "cie1931_xyz"),
        (P::DciP3, Primaries::DCI_P3, "dci_p3"),
        (P::DisplayP3, Primaries::DISPLAY_P3, "display_p3"),
        (P::AdobeRgb, Primaries::ADOBE_RGB, "adobe_rgb"),
    ]
}

pub fn primaries_from_named(value: u32) -> Option<Primaries> {
    named_primaries().into_iter().find(|(n, _, _)| u32::from(*n) == value).map(|(_, p, _)| p)
}

/// The named set these primaries are, to the protocol's precision (a millionth).
fn primaries_name(p: &Primaries) -> Option<(wp_color_manager_v1::Primaries, &'static str)> {
    let close = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() <= 1e-6 && (a[1] - b[1]).abs() <= 1e-6;
    named_primaries().into_iter().find(|(_, q, _)| close(p.r, q.r) && close(p.g, q.g) && close(p.b, q.b) && close(p.w, q.w)).map(|(n, _, name)| (n, name))
}

/// Primaries from the protocol's millionths.
pub fn primaries_from_wire(c: [i32; 8]) -> Primaries {
    let v = |i: usize| [c[i] as f64 / 1e6, c[i + 1] as f64 / 1e6];
    Primaries { r: v(0), g: v(2), b: v(4), w: v(6) }
}

fn primaries_to_wire(p: &Primaries) -> [i32; 8] {
    let v = |x: f64| (x * 1e6).round() as i32;
    [v(p.r[0]), v(p.r[1]), v(p.g[0]), v(p.g[1]), v(p.b[0]), v(p.b[1]), v(p.w[0]), v(p.w[1])]
}

/// What a parametric creator was told so far.
#[derive(Clone, Debug, Default)]
pub struct Params {
    tf: Option<Tf>,
    primaries: Option<Primaries>,
    /// Minimum, maximum and reference white, in cd/m².
    luminances: Option<(f64, f64, f64)>,
    target_primaries: Option<Primaries>,
    target_luminance: Option<(f64, f64)>,
    max_cll: Option<f64>,
    max_fall: Option<f64>,
}

fn set_once<T>(slot: &mut Option<T>, value: T) -> Result<(), ParamError> {
    if slot.is_some() {
        return Err(ParamError::AlreadySet);
    }
    *slot = Some(value);
    Ok(())
}

impl Params {
    pub fn set_tf_named(&mut self, value: u32, version: u32) -> Result<(), ParamError> {
        if self.tf.is_some() {
            return Err(ParamError::AlreadySet);
        }
        set_once(&mut self.tf, tf_from_named(value, version).ok_or(ParamError::InvalidTf)?)
    }

    /// A pure power, the exponent times 10000: from 1.0 to 10.0.
    pub fn set_tf_power(&mut self, eexp: u32) -> Result<(), ParamError> {
        if self.tf.is_some() {
            return Err(ParamError::AlreadySet);
        }
        if !(10000..=100000).contains(&eexp) {
            return Err(ParamError::InvalidTf);
        }
        set_once(&mut self.tf, Tf::Power(eexp as f64 / 10000.0))
    }

    pub fn set_primaries_named(&mut self, value: u32) -> Result<(), ParamError> {
        if self.primaries.is_some() {
            return Err(ParamError::AlreadySet);
        }
        set_once(&mut self.primaries, primaries_from_named(value).ok_or(ParamError::InvalidPrimariesNamed)?)
    }

    pub fn set_primaries(&mut self, p: Primaries) -> Result<(), ParamError> {
        set_once(&mut self.primaries, p)
    }

    /// The minimum times 10000; the maximum and reference white in cd/m².
    pub fn set_luminances(&mut self, min: u32, max: u32, reference: u32) -> Result<(), ParamError> {
        if self.luminances.is_some() {
            return Err(ParamError::AlreadySet);
        }
        let min = min as f64 / 10000.0;
        if max as f64 <= min || reference as f64 <= min {
            return Err(ParamError::InvalidLuminance);
        }
        set_once(&mut self.luminances, (min, max as f64, reference as f64))
    }

    pub fn set_mastering_display_primaries(&mut self, p: Primaries) -> Result<(), ParamError> {
        set_once(&mut self.target_primaries, p)
    }

    /// The minimum times 10000; the maximum in cd/m².
    pub fn set_mastering_luminance(&mut self, min: u32, max: u32) -> Result<(), ParamError> {
        if self.target_luminance.is_some() {
            return Err(ParamError::AlreadySet);
        }
        let min = min as f64 / 10000.0;
        if max as f64 <= min {
            return Err(ParamError::InvalidLuminance);
        }
        set_once(&mut self.target_luminance, (min, max as f64))
    }

    pub fn set_max_cll(&mut self, v: u32) -> Result<(), ParamError> {
        set_once(&mut self.max_cll, v as f64)
    }

    pub fn set_max_fall(&mut self, v: u32) -> Result<(), ParamError> {
        set_once(&mut self.max_fall, v as f64)
    }

    /// The description, with the protocol's defaults for what wasn't said. Version 1 also
    /// holds max_cll and max_fall inside the mastering luminance range.
    pub fn build(&self, version: u32) -> Result<Description, ParamError> {
        let (Some(tf), Some(primaries)) = (self.tf, self.primaries) else { return Err(ParamError::IncompleteSet) };
        let mut desc = Description::new(tf, primaries);
        if let Some((min, max, reference)) = self.luminances {
            // PQ always spans 10000 cd/m² above its black.
            let max = if tf == Tf::Pq { min + 10000.0 } else { max };
            desc.luminances = Luminances { min, max, reference };
        }
        desc.target_primaries = self.target_primaries;
        desc.target_luminance = self.target_luminance;
        desc.max_cll = self.max_cll;
        desc.max_fall = self.max_fall;
        if let (Some(cll), Some(fall)) = (self.max_cll, self.max_fall)
            && fall > cll
        {
            return Err(ParamError::InvalidLuminance);
        }
        if version < 2 {
            let (lo, hi) = desc.target_range();
            if [self.max_cll, self.max_fall].into_iter().flatten().any(|v| v <= lo || v > hi) {
                return Err(ParamError::InvalidLuminance);
            }
        }
        Ok(desc)
    }
}

/// Whether Softcore can show pictures in this description: its primaries (and its mastering
/// display's) must make a color space, three colors that aren't on one line and a white that
/// isn't black.
pub fn can_show(desc: &Description) -> bool {
    let ok = |p: &Primaries| {
        let all = [p.r, p.g, p.b, p.w];
        if all.iter().flatten().any(|v| !v.is_finite()) || p.w[1] <= 0.0 {
            return false;
        }
        let z = |c: [f64; 2]| 1.0 - c[0] - c[1];
        let det = p.r[0] * (p.g[1] * z(p.b) - z(p.g) * p.b[1]) - p.g[0] * (p.r[1] * z(p.b) - z(p.r) * p.b[1]) + p.b[0] * (p.r[1] * z(p.g) - z(p.r) * p.g[1]);
        det.abs() > 1e-9
    };
    ok(&desc.primaries) && desc.target_primaries.as_ref().is_none_or(ok)
}

/// Windows-scRGB, as the protocol defines it: extended linear on sRGB's primaries, where 1.0
/// is 80 cd/m² and 125.0 is 10000 cd/m², with BT.2408's 203 cd/m² (2.5375) as reference white.
/// What it was made for is unknown, up to BT.2100.
pub fn windows_scrgb() -> Description {
    Description { luminances: Luminances { min: 0.0, max: 80.0, reference: 203.0 }, target_primaries: Some(Primaries::BT2020), target_luminance: Some((0.0, 10000.0)), ..Description::new(Tf::Linear, Primaries::SRGB) }
}

/// Windows-BT.2100: PQ on BT.2020's primaries, with PQ's default luminances.
pub fn windows_bt2100() -> Description {
    Description::bt2100_pq()
}

// ---- how `softcore msg` shows a description ----

fn tf_name(tf: Tf) -> String {
    match tf {
        Tf::Srgb => "srgb".into(),
        Tf::Gamma22 => "gamma22".into(),
        Tf::Gamma28 => "gamma28".into(),
        Tf::Bt1886 => "bt1886".into(),
        Tf::St240 => "st240".into(),
        Tf::Linear => "ext_linear".into(),
        Tf::Log100 => "log_100".into(),
        Tf::Log316 => "log_316".into(),
        Tf::Pq => "st2084_pq".into(),
        Tf::Hlg => "hlg".into(),
        Tf::St428 => "st428".into(),
        Tf::Power(e) => format!("power {e}"),
    }
}

/// A description for the IPC's JSON: its transfer function, its primaries (a name, or their
/// xy), and its reference white in cd/m².
pub fn json(desc: &Description) -> Value {
    let p = &desc.primaries;
    let primaries = match primaries_name(p) {
        Some((_, name)) => json!(name),
        None => json!({"r": p.r, "g": p.g, "b": p.b, "w": p.w}),
    };
    json!({"tf": tf_name(desc.tf), "primaries": primaries, "reference": desc.luminances.reference})
}

// ---- protocol objects ----

pub struct Manager;

/// An object that never answers: what a refused request's new object gets.
struct Inert;

struct OutputObject {
    output: Option<WeakOutput>,
}

struct SurfaceObject {
    surface: Option<Weak<WlSurface>>,
}

struct Feedback {
    surface: Weak<WlSurface>,
    /// The identity of the preferred description the client last heard of.
    last: AtomicU64,
}

struct Creator(Mutex<Params>);

/// An image description object: its record (None when it failed), and whether its client may
/// ask what is in it.
struct Image {
    record: Option<Arc<Record>>,
    info: bool,
}

/// Make an image description object for a record, ready, or failed when there's none.
fn make_image(id: New<WpImageDescriptionV1>, data_init: &mut DataInit<'_, State>, record: Result<Arc<Record>, (wp_image_description_v1::Cause, &str)>, info: bool) {
    let ready = record.as_ref().ok().cloned();
    let image = data_init.init(id, Image { record: ready, info });
    match record {
        Ok(r) if image.version() >= wp_image_description_v1::EVT_READY2_SINCE => image.ready2((r.identity >> 32) as u32, r.identity as u32),
        Ok(r) => image.ready(r.identity as u32),
        Err((cause, msg)) => image.failed(cause, msg.to_string()),
    }
}

impl GlobalDispatch2<WpColorManagerV1, State> for Manager {
    fn bind(&self, _state: &mut State, _dh: &DisplayHandle, _client: &Client, resource: New<WpColorManagerV1>, data_init: &mut DataInit<'_, State>) {
        let manager = data_init.init(resource, Manager);
        let version = manager.version();
        manager.supported_intent(RenderIntent::Perceptual);
        manager.supported_intent(RenderIntent::Relative);
        for f in [Feature::Parametric, Feature::SetPrimaries, Feature::SetTfPower, Feature::SetLuminances, Feature::SetMasteringDisplayPrimaries, Feature::ExtendedTargetVolume, Feature::WindowsScrgb] {
            manager.supported_feature(f);
        }
        if version >= wp_color_manager_v1::REQ_CREATE_WINDOWS_BT2100_SINCE {
            manager.supported_feature(Feature::WindowsBt2100);
        }
        for (name, _) in named_tfs(version) {
            manager.supported_tf_named(name);
        }
        for (name, _, _) in named_primaries() {
            manager.supported_primaries_named(name);
        }
        manager.done();
    }
}

impl Dispatch2<WpColorManagerV1, State> for Manager {
    fn request(&self, state: &mut State, _client: &Client, manager: &WpColorManagerV1, request: wp_color_manager_v1::Request, _dh: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        use wp_color_manager_v1::Request;
        match request {
            Request::GetOutput { id, output } => {
                let output = Output::from_resource(&output).map(|o| o.downgrade());
                let obj = data_init.init(id, OutputObject { output });
                state.color.outputs.push(obj);
            }
            Request::GetSurface { id, surface } => {
                let taken = with_states(&surface, |s| {
                    s.data_map.insert_if_missing_threadsafe(Taken::default);
                    s.data_map.get::<Taken>().unwrap().0.swap(true, Ordering::SeqCst)
                });
                if taken {
                    manager.post_error(wp_color_manager_v1::Error::SurfaceExists, "the surface already has a color management surface object");
                    data_init.init(id, SurfaceObject { surface: None });
                    return;
                }
                data_init.init(id, SurfaceObject { surface: Some(surface.downgrade()) });
                let weak = surface.downgrade();
                if !state.color.surfaces.contains(&weak) {
                    state.color.surfaces.push(weak);
                }
            }
            Request::GetSurfaceFeedback { id, surface } => {
                let last = AtomicU64::new(preferred(state, &surface).identity);
                let obj = data_init.init(id, Feedback { surface: surface.downgrade(), last });
                state.color.feedbacks.push(obj);
            }
            Request::CreateIccCreator { obj } => {
                manager.post_error(wp_color_manager_v1::Error::UnsupportedFeature, "ICC profiles are not supported");
                data_init.init(obj, Inert);
            }
            Request::CreateParametricCreator { obj } => {
                data_init.init(obj, Creator(Mutex::new(Params::default())));
            }
            Request::CreateWindowsScrgb { image_description } => make_image(image_description, data_init, Ok(Record::new(windows_scrgb())), false),
            Request::CreateWindowsBt2100 { image_description } => make_image(image_description, data_init, Ok(Record::new(windows_bt2100())), false),
            // No other protocol Softcore speaks makes references, so there's nothing to look up.
            Request::GetImageDescription { image_description, .. } => make_image(image_description, data_init, Err((wp_image_description_v1::Cause::Unsupported, "unknown reference")), false),
            _ => {}
        }
    }
}

impl<I: Resource + 'static> Dispatch2<I, State> for Inert {
    fn request(&self, _state: &mut State, _client: &Client, _resource: &I, _request: I::Request, _dh: &DisplayHandle, _data_init: &mut DataInit<'_, State>) {}
}

impl Dispatch2<WpColorManagementOutputV1, State> for OutputObject {
    fn request(&self, state: &mut State, _client: &Client, _resource: &WpColorManagementOutputV1, request: wp_color_management_output_v1::Request, _dh: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        if let wp_color_management_output_v1::Request::GetImageDescription { image_description } = request {
            let output = self.output.as_ref().and_then(|w| w.upgrade()).filter(|o| state.outputs.contains(o));
            let record = output.map(|o| output_record(&o)).ok_or((wp_image_description_v1::Cause::NoOutput, "the display is gone"));
            make_image(image_description, data_init, record, true);
        }
    }
}

impl Dispatch2<WpColorManagementSurfaceV1, State> for SurfaceObject {
    fn request(&self, _state: &mut State, _client: &Client, resource: &WpColorManagementSurfaceV1, request: wp_color_management_surface_v1::Request, _dh: &DisplayHandle, _data_init: &mut DataInit<'_, State>) {
        use wp_color_management_surface_v1::{Error, Request};
        let surface = self.surface.as_ref().and_then(|w| w.upgrade().ok());
        let pending = match request {
            Request::SetImageDescription { image_description, render_intent } => {
                let Some(record) = image_description.data::<Image>().and_then(|i| i.record.clone()) else {
                    resource.post_error(Error::ImageDescription, "the image description isn't ready");
                    return;
                };
                if !matches!(render_intent.into_result(), Ok(RenderIntent::Perceptual | RenderIntent::Relative)) {
                    resource.post_error(Error::RenderIntent, "rendering intent not supported");
                    return;
                }
                Some(record)
            }
            Request::UnsetImageDescription => None,
            _ => return,
        };
        let Some(surface) = surface else {
            resource.post_error(Error::Inert, "the surface is gone");
            return;
        };
        with_states(&surface, |s| s.cached_state.get::<SurfaceColor>().pending().0 = pending);
    }

    // Destroying the object unsets the description, from the next commit on.
    fn destroyed(&self, _state: &mut State, _client: ClientId, _resource: &WpColorManagementSurfaceV1) {
        let Some(Ok(surface)) = self.surface.as_ref().map(|w| w.upgrade()) else { return };
        with_states(&surface, |s| {
            s.cached_state.get::<SurfaceColor>().pending().0 = None;
            if let Some(t) = s.data_map.get::<Taken>() {
                t.0.store(false, Ordering::SeqCst);
            }
        });
    }
}

impl Dispatch2<WpColorManagementSurfaceFeedbackV1, State> for Feedback {
    fn request(&self, state: &mut State, _client: &Client, resource: &WpColorManagementSurfaceFeedbackV1, request: wp_color_management_surface_feedback_v1::Request, _dh: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        use wp_color_management_surface_feedback_v1::Request;
        // Every description Softcore makes is parametric, so both requests are the same.
        let (Request::GetPreferred { image_description } | Request::GetPreferredParametric { image_description }) = request else { return };
        let Ok(surface) = self.surface.upgrade() else {
            resource.post_error(wp_color_management_surface_feedback_v1::Error::Inert, "the surface is gone");
            data_init.init(image_description, Inert);
            return;
        };
        let record = preferred(state, &surface);
        self.last.store(record.identity, Ordering::Relaxed);
        make_image(image_description, data_init, Ok(record), true);
    }
}

impl Dispatch2<WpImageDescriptionCreatorParamsV1, State> for Creator {
    fn request(&self, _state: &mut State, _client: &Client, resource: &WpImageDescriptionCreatorParamsV1, request: wp_image_description_creator_params_v1::Request, _dh: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        use wp_image_description_creator_params_v1::Request;
        let version = resource.version();
        let mut params = self.0.lock().unwrap();
        let wire = |c: [i32; 8]| primaries_from_wire(c);
        let result = match request {
            Request::SetTfNamed { tf } => params.set_tf_named(raw(tf), version),
            Request::SetTfPower { eexp } => params.set_tf_power(eexp),
            Request::SetPrimariesNamed { primaries } => params.set_primaries_named(raw(primaries)),
            Request::SetPrimaries { r_x, r_y, g_x, g_y, b_x, b_y, w_x, w_y } => params.set_primaries(wire([r_x, r_y, g_x, g_y, b_x, b_y, w_x, w_y])),
            Request::SetLuminances { min_lum, max_lum, reference_lum } => params.set_luminances(min_lum, max_lum, reference_lum),
            Request::SetMasteringDisplayPrimaries { r_x, r_y, g_x, g_y, b_x, b_y, w_x, w_y } => params.set_mastering_display_primaries(wire([r_x, r_y, g_x, g_y, b_x, b_y, w_x, w_y])),
            Request::SetMasteringLuminance { min_lum, max_lum } => params.set_mastering_luminance(min_lum, max_lum),
            Request::SetMaxCll { max_cll } => params.set_max_cll(max_cll),
            Request::SetMaxFall { max_fall } => params.set_max_fall(max_fall),
            Request::Create { image_description } => match params.build(version) {
                Ok(desc) if can_show(&desc) => {
                    make_image(image_description, data_init, Ok(Record::new(desc)), false);
                    Ok(())
                }
                Ok(_) => {
                    make_image(image_description, data_init, Err((wp_image_description_v1::Cause::Unsupported, "these primaries don't make a color space")), false);
                    Ok(())
                }
                Err(e) => {
                    data_init.init(image_description, Inert);
                    Err(e)
                }
            },
            _ => Ok(()),
        };
        if let Err(e) = result {
            resource.post_error(e.code(), e.message());
        }
    }
}

/// An enum argument's number, known to the protocol or not.
fn raw<T: Into<u32>>(v: smithay::reexports::wayland_server::WEnum<T>) -> u32 {
    match v {
        smithay::reexports::wayland_server::WEnum::Value(v) => v.into(),
        smithay::reexports::wayland_server::WEnum::Unknown(n) => n,
    }
}

impl Dispatch2<WpImageDescriptionV1, State> for Image {
    fn request(&self, state: &mut State, _client: &Client, resource: &WpImageDescriptionV1, request: wp_image_description_v1::Request, _dh: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        let wp_image_description_v1::Request::GetInformation { information } = request else { return };
        let info = data_init.init(information, Inert);
        let Some(record) = &self.record else {
            resource.post_error(wp_image_description_v1::Error::NotReady, "the image description isn't ready");
            return;
        };
        if !self.info {
            resource.post_error(wp_image_description_v1::Error::NoInformation, "this image description doesn't allow get_information");
            return;
        }
        // Sent once this request is done with: done destroys the object, which must outlive
        // the request that made it.
        let desc = record.desc.clone();
        state.handle.insert_idle(move |_| send_info(&info, &desc));
    }
}

/// Everything in a description, as the info object's events, then done.
fn send_info(info: &WpImageDescriptionInfoV1, desc: &Description) {
    let [rx, ry, gx, gy, bx, by, wx, wy] = primaries_to_wire(&desc.primaries);
    info.primaries(rx, ry, gx, gy, bx, by, wx, wy);
    if let Some((name, _)) = primaries_name(&desc.primaries) {
        info.primaries_named(name);
    }
    match desc.tf {
        Tf::Power(e) => info.tf_power((e * 10000.0).round() as u32),
        tf => {
            if let Some(name) = tf_named(tf, info.version()) {
                info.tf_named(name);
            }
        }
    }
    let l = desc.luminances;
    info.luminances((l.min * 10000.0).round() as u32, l.max.round() as u32, l.reference.round() as u32);
    let [rx, ry, gx, gy, bx, by, wx, wy] = primaries_to_wire(desc.target_primaries.as_ref().unwrap_or(&desc.primaries));
    info.target_primaries(rx, ry, gx, gy, bx, by, wx, wy);
    let (lo, hi) = desc.target_range();
    info.target_luminance((lo * 10000.0).round() as u32, hi.round() as u32);
    if let Some(v) = desc.max_cll {
        info.target_max_cll(v.round() as u32);
    }
    if let Some(v) = desc.max_fall {
        info.target_max_fall(v.round() as u32);
    }
    info.done();
}

#[cfg(test)]
mod tests {
    use super::*;

    const PQ: u32 = 11;
    const SRGB_V1: u32 = 9;
    const COMPOUND: u32 = 14;
    const BT2020: u32 = 6;

    fn complete() -> Params {
        let mut p = Params::default();
        p.set_tf_named(PQ, 3).unwrap();
        p.set_primaries_named(BT2020).unwrap();
        p
    }

    #[test]
    fn needs_tf_and_primaries() {
        let mut p = Params::default();
        assert_eq!(p.build(3), Err(ParamError::IncompleteSet));
        p.set_tf_named(PQ, 3).unwrap();
        assert_eq!(p.build(3), Err(ParamError::IncompleteSet));
        p.set_primaries_named(BT2020).unwrap();
        let d = p.build(3).unwrap();
        assert_eq!(d, Description::bt2100_pq());
    }

    #[test]
    fn each_property_once() {
        let mut p = complete();
        assert_eq!(p.set_tf_named(PQ, 3), Err(ParamError::AlreadySet));
        assert_eq!(p.set_tf_power(22000), Err(ParamError::AlreadySet));
        assert_eq!(p.set_primaries_named(1), Err(ParamError::AlreadySet));
        assert_eq!(p.set_primaries(Primaries::SRGB), Err(ParamError::AlreadySet));
        p.set_luminances(0, 1000, 203).unwrap();
        assert_eq!(p.set_luminances(0, 1000, 203), Err(ParamError::AlreadySet));
        p.set_mastering_luminance(50, 1000).unwrap();
        assert_eq!(p.set_mastering_luminance(50, 1000), Err(ParamError::AlreadySet));
        p.set_mastering_display_primaries(Primaries::DISPLAY_P3).unwrap();
        assert_eq!(p.set_mastering_display_primaries(Primaries::DISPLAY_P3), Err(ParamError::AlreadySet));
    }

    #[test]
    fn named_tfs_by_version() {
        assert_eq!(tf_from_named(SRGB_V1, 1), Some(Tf::Srgb));
        assert_eq!(tf_from_named(SRGB_V1, 2), None);
        assert_eq!(tf_from_named(COMPOUND, 1), None);
        assert_eq!(tf_from_named(COMPOUND, 3), Some(Tf::Srgb));
        // ext_srgb and xvycc aren't supported; 0 and unknown numbers never are.
        for n in [0, 8, 10, 15, 99] {
            assert_eq!(Params::default().set_tf_named(n, 3), Err(ParamError::InvalidTf));
        }
        assert_eq!(Params::default().set_primaries_named(0), Err(ParamError::InvalidPrimariesNamed));
        assert_eq!(Params::default().set_primaries_named(11), Err(ParamError::InvalidPrimariesNamed));
    }

    #[test]
    fn power_from_1_to_10() {
        assert_eq!(Params::default().set_tf_power(9999), Err(ParamError::InvalidTf));
        assert_eq!(Params::default().set_tf_power(100001), Err(ParamError::InvalidTf));
        let mut p = Params::default();
        p.set_tf_power(24000).unwrap();
        p.set_primaries_named(1).unwrap();
        assert_eq!(p.build(3).unwrap().tf, Tf::Power(2.4));
    }

    #[test]
    fn luminance_checks() {
        assert_eq!(Params::default().set_luminances(10000, 1, 80), Err(ParamError::InvalidLuminance));
        assert_eq!(Params::default().set_luminances(2000, 80, 0), Err(ParamError::InvalidLuminance));
        assert!(Params::default().set_luminances(2000, 80, 1000).is_ok());
        assert_eq!(Params::default().set_mastering_luminance(10000, 1), Err(ParamError::InvalidLuminance));
        // max_fall above max_cll, in every version.
        let mut p = complete();
        p.set_max_cll(500).unwrap();
        p.set_max_fall(600).unwrap();
        assert_eq!(p.build(3), Err(ParamError::InvalidLuminance));
        // Outside the mastering range: an error in version 1 only.
        let mut p = complete();
        p.set_mastering_luminance(50, 1000).unwrap();
        p.set_max_cll(4000).unwrap();
        assert_eq!(p.build(1), Err(ParamError::InvalidLuminance));
        assert!(p.build(2).is_ok());
    }

    #[test]
    fn pq_spans_10000_above_its_black() {
        let mut p = complete();
        p.set_luminances(50, 400, 203).unwrap();
        assert_eq!(p.build(3).unwrap().luminances, Luminances { min: 0.005, max: 10000.005, reference: 203.0 });
    }

    #[test]
    fn default_luminances_by_tf() {
        let mut p = Params::default();
        p.set_tf_named(1, 3).unwrap();
        p.set_primaries_named(1).unwrap();
        assert_eq!(p.build(3).unwrap().luminances, Luminances { min: 0.01, max: 100.0, reference: 100.0 });
    }

    #[test]
    fn named_primaries_round_trip() {
        for (name, p, _) in named_primaries() {
            let wire = primaries_from_wire(primaries_to_wire(&p));
            assert_eq!(primaries_name(&wire).map(|n| n.0), Some(name));
        }
    }

    #[test]
    fn color_spaces_softcore_can_show() {
        assert!(named_primaries().iter().all(|(_, p, _)| can_show(&Description::new(Tf::Srgb, *p))));
        let line = Primaries { r: [0.1, 0.1], g: [0.2, 0.2], b: [0.3, 0.3], w: [0.3127, 0.329] };
        assert!(!can_show(&Description::new(Tf::Srgb, line)));
        let black = Primaries { w: [0.3, 0.0], ..Primaries::SRGB };
        assert!(!can_show(&Description::new(Tf::Srgb, black)));
        let mut d = Description::srgb();
        d.target_primaries = Some(line);
        assert!(!can_show(&d));
    }

    #[test]
    fn windows_scrgb_is_80_nits_at_one() {
        let d = windows_scrgb();
        assert_eq!((d.tf, d.primaries), (Tf::Linear, Primaries::SRGB));
        assert_eq!(d.luminances.max, 80.0);
        assert_eq!(d.luminances.reference, 203.0);
        assert_eq!(d.target_range(), (0.0, 10000.0));
        assert_eq!(json(&windows_bt2100()), json!({"tf": "st2084_pq", "primaries": "bt2020", "reference": 203.0}));
    }
}
