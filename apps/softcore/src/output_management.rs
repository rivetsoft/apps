//! wlr-output-management: wlr-randr, kanshi, wdisplays and other display tools that aren't
//! Rivet's own see every display, on or off, and change its mode, place, turn and scale.
//!
//! What a tool applies is kept for as long as Softcore runs and never written to the file. Only
//! what a tool can set (on or off, mode, place, turn, scale and VRR) is kept, laid over the
//! settings file's rule each time the file is read, so the display's other settings (`icc`,
//! `hdr`, `sdr-white`, `tearing`, `scroll`, `layout`) still follow the file.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use smithay::reexports::wayland_protocols_wlr::output_management::v1::server::zwlr_output_configuration_head_v1::{self, ZwlrOutputConfigurationHeadV1};
use smithay::reexports::wayland_protocols_wlr::output_management::v1::server::zwlr_output_configuration_v1::{self, ZwlrOutputConfigurationV1};
use smithay::reexports::wayland_protocols_wlr::output_management::v1::server::zwlr_output_head_v1::{self, AdaptiveSyncState, ZwlrOutputHeadV1};
use smithay::reexports::wayland_protocols_wlr::output_management::v1::server::zwlr_output_manager_v1::{self, ZwlrOutputManagerV1};
use smithay::reexports::wayland_protocols_wlr::output_management::v1::server::zwlr_output_mode_v1::{self, ZwlrOutputModeV1};
use smithay::reexports::wayland_server::protocol::wl_output::Transform;
use smithay::reexports::wayland_server::{Client, DataInit, DisplayHandle, New, Resource, WEnum};
use smithay::wayland::{Dispatch2, GlobalDispatch2};
use softcore_settings::{OutputRule, Vrr};

use crate::state::State;

/// Width, height and refresh rate in mHz.
type ModeKey = (i32, i32, i32);

#[derive(Default)]
pub struct OutputManagement {
    managers: Vec<Manager>,
    /// Counts the changes; a configuration made before the last one is cancelled.
    serial: u32,
    last: Vec<Head>,
    /// What tools applied, by display, laid over the settings file's rules.
    applied: Vec<Applied>,
}

struct Manager {
    obj: ZwlrOutputManagerV1,
    heads: HashMap<String, ClientHead>,
}

struct ClientHead {
    obj: ZwlrOutputHeadV1,
    modes: Vec<(ModeKey, ZwlrOutputModeV1)>,
    sent: Option<Head>,
}

/// A display as tools see it.
#[derive(Clone, Debug, PartialEq)]
struct Head {
    name: String,
    make: String,
    model: String,
    serial: String,
    size: (i32, i32),
    modes: Vec<ModeKey>,
    preferred: Option<ModeKey>,
    enabled: bool,
    current: Option<ModeKey>,
    position: (i32, i32),
    transform: Transform,
    scale: f64,
    /// None: the display can't follow what is drawn.
    vrr: Option<bool>,
}

/// What tools set on one display: the fields of its rule they can change, None where no tool
/// has said anything.
#[derive(Clone, Debug, Default, PartialEq)]
struct Applied {
    name: String,
    off: bool,
    mode: Option<(i32, i32, Option<i32>)>,
    position: Option<(i32, i32)>,
    transform: Option<(u32, bool)>,
    scale: Option<f64>,
    vrr: Option<Vrr>,
}

impl Applied {
    /// A later configuration over an earlier one: what it says wins, the rest is kept.
    fn and(mut self, later: Applied) -> Applied {
        self.off = later.off;
        self.mode = later.mode.or(self.mode);
        self.position = later.position.or(self.position);
        self.transform = later.transform.or(self.transform);
        self.scale = later.scale.or(self.scale);
        self.vrr = later.vrr.or(self.vrr);
        self
    }

    fn lay_on(&self, rule: &mut OutputRule) {
        rule.off = self.off;
        if let Some(m) = self.mode {
            rule.mode = Some(m);
        }
        if let Some(p) = self.position {
            rule.position = Some(p);
        }
        if let Some(t) = self.transform {
            rule.transform = Some(t);
        }
        if let Some(s) = self.scale {
            rule.scale = Some(s);
        }
        if let Some(v) = self.vrr {
            rule.vrr = Some(v);
        }
    }
}

/// What a configuration asks of one display.
#[derive(Clone, Debug, Default, PartialEq)]
struct HeadConf {
    mode: Option<ModeKey>,
    /// A size and refresh rate not in the list; 0 Hz is any.
    custom: Option<ModeKey>,
    position: Option<(i32, i32)>,
    transform: Option<Transform>,
    scale: Option<f64>,
    vrr: Option<bool>,
}

#[derive(Default)]
struct Pending {
    /// Each display named once, None for turned off.
    heads: Vec<(String, Option<HeadConf>)>,
    used: bool,
}

pub struct Global;
pub struct ManagerData;
pub struct HeadData(String);
pub struct ModeData(ModeKey);
pub struct ConfigData {
    serial: u32,
    pending: Arc<Mutex<Pending>>,
}
pub struct ConfigHeadData {
    name: String,
    pending: Arc<Mutex<Pending>>,
}

pub fn init(dh: &DisplayHandle) {
    dh.create_global::<State, ZwlrOutputManagerV1, _>(4, Global);
}

impl GlobalDispatch2<ZwlrOutputManagerV1, State> for Global {
    fn can_view(&self, client: &Client) -> bool {
        crate::sandbox::trusted(client)
    }

    fn bind(&self, state: &mut State, _: &DisplayHandle, _: &Client, resource: New<ZwlrOutputManagerV1>, data_init: &mut DataInit<'_, State>) {
        let obj = data_init.init(resource, ManagerData);
        // The next refresh tells it everything.
        state.output_management.managers.push(Manager { obj, heads: HashMap::new() });
    }
}

impl Dispatch2<ZwlrOutputManagerV1, State> for ManagerData {
    fn request(&self, state: &mut State, _: &Client, resource: &ZwlrOutputManagerV1, request: zwlr_output_manager_v1::Request, _: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        match request {
            zwlr_output_manager_v1::Request::CreateConfiguration { id, serial } => {
                data_init.init(id, ConfigData { serial, pending: Arc::default() });
            }
            zwlr_output_manager_v1::Request::Stop => {
                state.output_management.managers.retain(|m| m.obj != *resource);
                resource.finished();
            }
            _ => {}
        }
    }

    fn destroyed(&self, state: &mut State, _: smithay::reexports::wayland_server::backend::ClientId, resource: &ZwlrOutputManagerV1) {
        state.output_management.managers.retain(|m| m.obj != *resource);
    }
}

impl Dispatch2<ZwlrOutputHeadV1, State> for HeadData {
    fn request(&self, _: &mut State, _: &Client, _: &ZwlrOutputHeadV1, _: zwlr_output_head_v1::Request, _: &DisplayHandle, _: &mut DataInit<'_, State>) {}
}

impl Dispatch2<ZwlrOutputModeV1, State> for ModeData {
    fn request(&self, _: &mut State, _: &Client, _: &ZwlrOutputModeV1, _: zwlr_output_mode_v1::Request, _: &DisplayHandle, _: &mut DataInit<'_, State>) {}
}

impl Dispatch2<ZwlrOutputConfigurationV1, State> for ConfigData {
    fn request(&self, state: &mut State, _: &Client, resource: &ZwlrOutputConfigurationV1, request: zwlr_output_configuration_v1::Request, _: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        use zwlr_output_configuration_v1::{Error, Request};
        let mut pending = self.pending.lock().unwrap();
        let named = |p: &Pending, head: &ZwlrOutputHeadV1| head.data::<HeadData>().map(|d| d.0.clone()).filter(|n| !p.heads.iter().any(|(h, _)| h == n));
        match request {
            Request::EnableHead { id, head } => {
                let name = head.data::<HeadData>().map(|d| d.0.clone()).unwrap_or_default();
                data_init.init(id, ConfigHeadData { name: name.clone(), pending: self.pending.clone() });
                if pending.used {
                    resource.post_error(Error::AlreadyUsed, "the configuration was applied or tested already");
                } else if named(&pending, &head).is_none() {
                    resource.post_error(Error::AlreadyConfiguredHead, "the display is in the configuration already");
                } else {
                    pending.heads.push((name, Some(HeadConf::default())));
                }
            }
            Request::DisableHead { head } => {
                if pending.used {
                    resource.post_error(Error::AlreadyUsed, "the configuration was applied or tested already");
                } else if let Some(name) = named(&pending, &head) {
                    pending.heads.push((name, None));
                } else {
                    resource.post_error(Error::AlreadyConfiguredHead, "the display is in the configuration already");
                }
            }
            Request::Apply | Request::Test => {
                if pending.used {
                    resource.post_error(Error::AlreadyUsed, "the configuration was applied or tested already");
                    return;
                }
                pending.used = true;
                let om = &state.output_management;
                if self.serial != om.serial {
                    resource.cancelled();
                    return;
                }
                if let Some(missing) = om.last.iter().find(|h| !pending.heads.iter().any(|(n, _)| *n == h.name)) {
                    resource.post_error(Error::UnconfiguredHead, format!("{} isn't in the configuration", missing.name));
                    return;
                }
                let wanted = match asked(&om.last, &state.config.outputs, &pending.heads) {
                    Ok(r) => r,
                    Err(e) => {
                        tracing::info!("a display configuration was refused: {e}");
                        resource.failed();
                        return;
                    }
                };
                if matches!(request, Request::Apply) {
                    tracing::info!("displays configured by a tool: {}", wanted.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", "));
                    let om = &mut state.output_management;
                    for a in wanted {
                        match om.applied.iter_mut().find(|o| o.name == a.name) {
                            Some(o) => *o = o.clone().and(a),
                            None => om.applied.push(a),
                        }
                    }
                    lay(&mut state.config.outputs, &state.output_management.applied);
                    state.apply_output_rules();
                }
                resource.succeeded();
            }
            Request::Destroy => {}
            _ => {}
        }
    }
}

impl Dispatch2<ZwlrOutputConfigurationHeadV1, State> for ConfigHeadData {
    fn request(&self, _: &mut State, _: &Client, resource: &ZwlrOutputConfigurationHeadV1, request: zwlr_output_configuration_head_v1::Request, _: &DisplayHandle, _: &mut DataInit<'_, State>) {
        use zwlr_output_configuration_head_v1::{Error, Request};
        let mut pending = self.pending.lock().unwrap();
        let Some(conf) = pending.heads.iter_mut().find(|(n, _)| *n == self.name).and_then(|(_, c)| c.as_mut()) else { return };
        let twice = |set: bool| {
            if set {
                resource.post_error(Error::AlreadySet, "set twice");
            }
            set
        };
        match request {
            Request::SetMode { mode } => {
                if !twice(conf.mode.is_some() || conf.custom.is_some()) {
                    match mode.data::<ModeData>() {
                        Some(m) => conf.mode = Some(m.0),
                        None => resource.post_error(Error::InvalidMode, "not a mode of this display"),
                    }
                }
            }
            Request::SetCustomMode { width, height, refresh } => {
                if width <= 0 || height <= 0 || refresh < 0 {
                    resource.post_error(Error::InvalidCustomMode, "the size must be more than 0");
                } else if !twice(conf.mode.is_some() || conf.custom.is_some()) {
                    conf.custom = Some((width, height, refresh));
                }
            }
            Request::SetPosition { x, y } => {
                if !twice(conf.position.is_some()) {
                    conf.position = Some((x, y));
                }
            }
            Request::SetTransform { transform } => match transform {
                WEnum::Value(t) => {
                    if !twice(conf.transform.is_some()) {
                        conf.transform = Some(t);
                    }
                }
                WEnum::Unknown(_) => resource.post_error(Error::InvalidTransform, "not a transform"),
            },
            Request::SetScale { scale } => {
                if !scale.is_finite() || scale <= 0.0 {
                    resource.post_error(Error::InvalidScale, "the scale must be more than 0");
                } else if !twice(conf.scale.is_some()) {
                    conf.scale = Some(scale);
                }
            }
            Request::SetAdaptiveSync { state } => match state {
                WEnum::Value(s) => {
                    if !twice(conf.vrr.is_some()) {
                        conf.vrr = Some(s == AdaptiveSyncState::Enabled);
                    }
                }
                WEnum::Unknown(_) => resource.post_error(Error::InvalidAdaptiveSyncState, "not an adaptive sync state"),
            },
            _ => {}
        }
    }
}

/// Lays what tools applied over the display rules: a display with no rule gets one.
fn lay(rules: &mut Vec<OutputRule>, applied: &[Applied]) {
    for a in applied {
        match rules.iter_mut().find(|r| r.name == a.name) {
            Some(r) => a.lay_on(r),
            None => {
                let mut r = OutputRule { name: a.name.clone(), ..Default::default() };
                a.lay_on(&mut r);
                rules.push(r);
            }
        }
    }
}

fn to_turn(t: Transform) -> (u32, bool) {
    match t {
        Transform::_90 => (90, false),
        Transform::_180 => (180, false),
        Transform::_270 => (270, false),
        Transform::Flipped => (0, true),
        Transform::Flipped90 => (90, true),
        Transform::Flipped180 => (180, true),
        Transform::Flipped270 => (270, true),
        _ => (0, false),
    }
}

/// What a configuration sets on each display, or why it can't be used.
fn asked(heads: &[Head], current: &[OutputRule], asked: &[(String, Option<HeadConf>)]) -> Result<Vec<Applied>, String> {
    if !asked.iter().any(|(_, c)| c.is_some()) {
        return Err("every display would be off".into());
    }
    let mut out = Vec::new();
    for (name, conf) in asked {
        let Some(head) = heads.iter().find(|h| h.name == *name) else { return Err(format!("{name} is gone")) };
        let has_mode = current.iter().any(|r| r.name == *name && r.mode.is_some());
        let mut rule = Applied { name: name.clone(), ..Default::default() };
        match conf {
            None => rule.off = true,
            Some(c) => {
                let mode = match (c.mode, c.custom) {
                    (Some(m), _) => Some(m),
                    (None, Some((w, h, hz))) => {
                        // Only a mode the display has: Softcore makes no modes of its own.
                        let found = head.modes.iter().filter(|m| m.0 == w && m.1 == h).min_by_key(|m| if hz == 0 { -m.2 } else { (m.2 - hz).abs() }).copied();
                        match found {
                            Some(m) if hz == 0 || (m.2 - hz).abs() <= 500 => Some(m),
                            _ => return Err(format!("{name} has no mode {w}x{h}")),
                        }
                    }
                    (None, None) => None,
                };
                if let Some(m) = mode {
                    if !head.modes.contains(&m) {
                        return Err(format!("{name} has no mode {}x{}", m.0, m.1));
                    }
                    if Some(m) != head.current || has_mode {
                        rule.mode = Some((m.0, m.1, Some(m.2)));
                    }
                }
                if let Some(p) = c.position {
                    rule.position = Some(p);
                }
                if let Some(t) = c.transform {
                    rule.transform = Some(to_turn(t));
                }
                if let Some(s) = c.scale {
                    rule.scale = Some(s);
                }
                if let Some(v) = c.vrr {
                    if v && head.vrr.is_none() {
                        return Err(format!("{name} can't follow what is drawn"));
                    }
                    rule.vrr = Some(if v { Vrr::On } else { Vrr::Off });
                }
            }
        }
        out.push(rule);
    }
    Ok(out)
}

/// Lays what tools applied over the rules just read from the settings file.
pub fn keep_applied(state: &mut State) {
    lay(&mut state.config.outputs, &state.output_management.applied);
}

fn mode_key(m: smithay::output::Mode) -> ModeKey {
    (m.size.w, m.size.h, m.refresh)
}

fn heads(state: &State) -> Vec<Head> {
    let mut heads: Vec<Head> = state
        .outputs
        .iter()
        .map(|o| {
            let p = o.physical_properties();
            let vrr = match &state.backend {
                Some(crate::backend::Backend::Udev(u)) => u.vrr(&o.name()).and_then(|(supported, on, _)| supported.then_some(on)),
                _ => None,
            };
            Head {
                name: o.name(),
                make: p.make,
                model: p.model,
                serial: p.serial_number,
                size: (p.size.w, p.size.h),
                modes: o.modes().into_iter().map(mode_key).collect(),
                preferred: o.preferred_mode().map(mode_key),
                enabled: true,
                current: o.current_mode().map(mode_key),
                position: (o.current_location().x, o.current_location().y),
                transform: o.current_transform().into(),
                scale: o.current_scale().fractional_scale(),
                vrr,
            }
        })
        .collect();
    for o in &state.off_outputs {
        if heads.iter().any(|h| h.name == o.name) {
            continue;
        }
        heads.push(Head {
            name: o.name.clone(),
            make: o.make.clone(),
            model: o.model.clone(),
            serial: String::new(),
            size: (0, 0),
            modes: o.modes.iter().map(|m| (m.0, m.1, m.2)).collect(),
            preferred: o.modes.iter().find(|m| m.3).map(|m| (m.0, m.1, m.2)),
            enabled: false,
            current: None,
            position: (0, 0),
            transform: Transform::Normal,
            scale: 1.0,
            vrr: None,
        });
    }
    heads.sort_by(|a, b| a.name.cmp(&b.name));
    heads
}

/// Tells every client what has changed since it was last told.
pub fn refresh(state: &mut State) {
    let now = heads(state);
    let om = &mut state.output_management;
    if now != om.last {
        om.serial = om.serial.wrapping_add(1);
        om.last = now;
    }
    if om.managers.is_empty() {
        return;
    }
    let dh = state.dh.clone();
    let (serial, want) = (om.serial, &om.last);
    om.managers.retain(|m| m.obj.is_alive());
    for m in &mut om.managers {
        let Some(client) = m.obj.client() else { continue };
        let version = m.obj.version();
        let mut changed = false;
        m.heads.retain(|name, ch| {
            let stays = want.iter().any(|h| h.name == *name);
            if !stays {
                for (_, mo) in &ch.modes {
                    mo.finished();
                }
                ch.obj.finished();
                changed = true;
            }
            stays
        });
        for h in want {
            if !m.heads.contains_key(&h.name) {
                let Ok(obj) = client.create_resource::<ZwlrOutputHeadV1, _, State>(&dh, version, HeadData(h.name.clone())) else { continue };
                m.obj.head(&obj);
                m.heads.insert(h.name.clone(), ClientHead { obj, modes: Vec::new(), sent: None });
            }
            let Some(ch) = m.heads.get_mut(&h.name) else { continue };
            if ch.sent.as_ref() == Some(h) {
                continue;
            }
            changed = true;
            let first = ch.sent.is_none();
            let old = ch.sent.take();
            let differs = |f: &dyn Fn(&Head) -> bool| old.as_ref().is_none_or(f);
            if first {
                ch.obj.name(h.name.clone());
                ch.obj.description(format!("{} {} ({})", h.make, h.model, h.name));
                if h.size.0 > 0 && h.size.1 > 0 {
                    ch.obj.physical_size(h.size.0, h.size.1);
                }
                if version >= 2 {
                    ch.obj.make(h.make.clone());
                    ch.obj.model(h.model.clone());
                    if !h.serial.is_empty() {
                        ch.obj.serial_number(h.serial.clone());
                    }
                }
            }
            // Modes gone, then modes new.
            ch.modes.retain(|(k, mo)| {
                let stays = h.modes.contains(k);
                if !stays {
                    mo.finished();
                }
                stays
            });
            for k in &h.modes {
                if ch.modes.iter().any(|(m, _)| m == k) {
                    continue;
                }
                let Ok(mo) = client.create_resource::<ZwlrOutputModeV1, _, State>(&dh, version.min(3), ModeData(*k)) else { continue };
                ch.obj.mode(&mo);
                mo.size(k.0, k.1);
                if k.2 > 0 {
                    mo.refresh(k.2);
                }
                if h.preferred == Some(*k) {
                    mo.preferred();
                }
                ch.modes.push((*k, mo));
            }
            if differs(&|o| o.enabled != h.enabled) {
                ch.obj.enabled(h.enabled as i32);
            }
            if h.enabled {
                let back_on = old.as_ref().is_some_and(|o| !o.enabled);
                if (back_on || differs(&|o| o.current != h.current))
                    && let Some(mo) = h.current.and_then(|c| ch.modes.iter().find(|(k, _)| *k == c))
                {
                    ch.obj.current_mode(&mo.1);
                }
                if back_on || differs(&|o| o.position != h.position) {
                    ch.obj.position(h.position.0, h.position.1);
                }
                if back_on || differs(&|o| o.transform != h.transform) {
                    ch.obj.transform(h.transform);
                }
                if back_on || differs(&|o| o.scale != h.scale) {
                    ch.obj.scale(h.scale);
                }
                if version >= 4 && (back_on || differs(&|o| o.vrr != h.vrr)) {
                    ch.obj.adaptive_sync(if h.vrr == Some(true) { AdaptiveSyncState::Enabled } else { AdaptiveSyncState::Disabled });
                }
            }
            ch.sent = Some(h.clone());
        }
        if changed {
            m.obj.done(serial);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(name: &str) -> Head {
        Head {
            name: name.into(),
            make: "Maker".into(),
            model: "Model".into(),
            serial: String::new(),
            size: (600, 340),
            modes: vec![(1920, 1080, 60_000), (1920, 1080, 144_000), (1280, 720, 60_000)],
            preferred: Some((1920, 1080, 60_000)),
            enabled: true,
            current: Some((1920, 1080, 60_000)),
            position: (0, 0),
            transform: Transform::Normal,
            scale: 1.0,
            vrr: None,
        }
    }

    #[test]
    fn a_configuration_becomes_the_displays_rules() {
        let heads = [head("DP-1"), head("HDMI-A-1")];
        let asked = vec![("DP-1".to_string(), Some(HeadConf { mode: Some((1920, 1080, 144_000)), position: Some((1920, 0)), transform: Some(Transform::Flipped90), scale: Some(1.5), ..Default::default() })), ("HDMI-A-1".to_string(), None)];
        let mut current = vec![OutputRule { name: "DP-1".into(), tearing: true, ..Default::default() }];
        let a = super::asked(&heads, &current, &asked).unwrap();
        lay(&mut current, &a);
        let r = &current;
        assert_eq!(r[0].mode, Some((1920, 1080, Some(144_000))));
        assert_eq!((r[0].position, r[0].transform, r[0].scale, r[0].off), (Some((1920, 0)), Some((90, true)), Some(1.5), false));
        // What the configuration doesn't say is kept from the settings.
        assert!(r[0].tearing);
        assert!(r[1].off);
    }

    #[test]
    fn settings_a_tool_cant_set_still_follow_the_file() {
        let heads = [head("eDP-1")];
        let mode = vec![("eDP-1".to_string(), Some(HeadConf { mode: Some((1280, 720, 60_000)), ..Default::default() }))];
        let applied = super::asked(&heads, &[], &mode).unwrap();
        // The file is read again with a color profile added: it applies, and the tool's mode stays.
        let mut read = vec![OutputRule { name: "eDP-1".into(), icc: Some("panel.icc".into()), hdr: Some(false), sdr_white: Some(240.0), scale: Some(2.0), ..Default::default() }];
        lay(&mut read, &applied);
        assert_eq!(read[0].icc.as_deref(), Some("panel.icc"));
        assert_eq!((read[0].hdr, read[0].sdr_white), (Some(false), Some(240.0)));
        assert_eq!(read[0].mode, Some((1280, 720, Some(60_000))));
        // What the tool didn't set is the file's.
        assert_eq!(read[0].scale, Some(2.0));
        // And read again with the profile taken out: it's gone.
        let mut read = vec![OutputRule { name: "eDP-1".into(), ..Default::default() }];
        lay(&mut read, &applied);
        assert_eq!(read[0].icc, None);
        assert_eq!(read[0].mode, Some((1280, 720, Some(60_000))));
    }

    #[test]
    fn a_later_configuration_keeps_what_an_earlier_one_set() {
        let first = Applied { name: "DP-1".into(), mode: Some((1920, 1080, Some(144_000))), scale: Some(1.5), ..Default::default() };
        let later = Applied { name: "DP-1".into(), position: Some((0, 0)), scale: Some(1.25), ..Default::default() };
        let both = first.and(later);
        assert_eq!((both.mode, both.position, both.scale), (Some((1920, 1080, Some(144_000))), Some((0, 0)), Some(1.25)));
        let off = both.clone().and(Applied { name: "DP-1".into(), off: true, ..Default::default() });
        assert!(off.off);
        assert_eq!(off.mode, both.mode);
    }

    #[test]
    fn a_custom_mode_is_one_the_display_has() {
        let heads = [head("DP-1")];
        let custom = |w, h, hz| vec![("DP-1".to_string(), Some(HeadConf { custom: Some((w, h, hz)), ..Default::default() }))];
        assert_eq!(asked(&heads, &[], &custom(1920, 1080, 0)).unwrap()[0].mode, Some((1920, 1080, Some(144_000))));
        assert_eq!(asked(&heads, &[], &custom(1920, 1080, 143_856)).unwrap()[0].mode, Some((1920, 1080, Some(144_000))));
        // The mode it has now, with no rule asking for one, leaves it to the display's own choice.
        assert_eq!(asked(&heads, &[], &custom(1920, 1080, 59_940)).unwrap()[0].mode, None);
        assert!(super::asked(&heads, &[], &custom(2560, 1440, 0)).is_err());
        assert!(super::asked(&heads, &[], &custom(1920, 1080, 75_000)).is_err());
    }

    #[test]
    fn not_every_display_may_be_off_and_vrr_needs_support() {
        let heads = [head("DP-1")];
        assert!(asked(&heads, &[], &[("DP-1".to_string(), None)]).is_err());
        let vrr = [("DP-1".to_string(), Some(HeadConf { vrr: Some(true), ..Default::default() }))];
        assert!(asked(&heads, &[], &vrr).is_err());
        let mut able = head("DP-1");
        able.vrr = Some(false);
        assert_eq!(asked(&[able], &[], &vrr).unwrap()[0].vrr, Some(Vrr::On));
    }
}
