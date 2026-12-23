//! wp-drm-lease: a VR headset is a display that isn't for the desktop (its connector says
//! `non-desktop`). Softcore leaves it alone and offers it to be leased instead, so SteamVR or
//! Monado drive it themselves: a lease hands over the connector, a CRTC free for it and that
//! CRTC's main plane, until the program lets it go or quits. Only on displays of Softcore's own,
//! and only for programs outside a sandbox.

use std::collections::HashMap;

use smithay::backend::drm::{DrmDevice, DrmNode};
use smithay::reexports::drm::control::{Device, connector, crtc};
use smithay::wayland::drm_lease::{DrmLease, DrmLeaseBuilder, DrmLeaseHandler, DrmLeaseRequest, DrmLeaseState, LeaseRejected};

use crate::state::State;

pub struct Lease {
    state: DrmLeaseState,
    /// The connectors on offer, with the CRTC each would get.
    offered: HashMap<connector::Handle, crtc::Handle>,
    active: Vec<DrmLease>,
}

impl Lease {
    pub fn new(dh: &smithay::reexports::wayland_server::DisplayHandle, node: &DrmNode) -> Option<Lease> {
        match DrmLeaseState::new_with_filter::<State, _>(dh, node, crate::sandbox::trusted) {
            Ok(state) => Some(Lease { state, offered: HashMap::new(), active: Vec::new() }),
            Err(e) => {
                tracing::warn!("VR headsets can't be leased: {e}");
                None
            }
        }
    }

    /// A headset was plugged in, with the CRTC it would get.
    pub fn offer(&mut self, connector: connector::Handle, crtc: crtc::Handle, name: String, description: String) {
        tracing::info!("{name}: not for the desktop (a VR headset), offered to be leased");
        self.offered.insert(connector, crtc);
        self.state.add_connector::<State>(connector, name, description);
    }

    /// A headset was pulled out: no longer on offer, and its lease, if it has one, ends.
    pub fn withdraw(&mut self, connector: connector::Handle) {
        if self.offered.remove(&connector).is_some() {
            self.state.withdraw_connector(connector);
        }
    }

    /// Another TTY took the display: leases end, and the headsets are offered again on return.
    pub fn suspend(&mut self) {
        self.state.suspend();
    }

    pub fn resume(&mut self) {
        self.state.resume::<State>();
    }

    pub fn has(&self, connector: connector::Handle) -> bool {
        self.offered.contains_key(&connector)
    }
}

/// Whether a connector says it isn't for the desktop.
pub fn non_desktop(device: &DrmDevice, connector: connector::Handle) -> bool {
    let Ok(props) = device.get_properties(connector) else { return false };
    let (ids, values) = props.as_props_and_values();
    ids.iter().zip(values).any(|(id, value)| *value == 1 && device.get_property(*id).is_ok_and(|p| p.name().to_str() == Ok("non-desktop")))
}

fn build(device: &DrmDevice, offered: &HashMap<connector::Handle, crtc::Handle>, request: DrmLeaseRequest) -> Result<DrmLeaseBuilder, String> {
    let mut builder = DrmLeaseBuilder::new(device);
    for connector in request.connectors {
        let crtc = *offered.get(&connector).ok_or("the connector isn't on offer")?;
        let planes = device.planes(&crtc).map_err(|e| format!("its CRTC's planes: {e}"))?;
        let primary = planes.primary.first().ok_or("its CRTC has no main plane")?;
        let claim = device.claim_plane(primary.handle, crtc).ok_or("its CRTC's main plane is in use")?;
        builder.add_connector(connector);
        builder.add_crtc(crtc);
        builder.add_plane(primary.handle, claim);
    }
    Ok(builder)
}

impl DrmLeaseHandler for State {
    fn drm_lease_state(&mut self, _node: DrmNode) -> &mut DrmLeaseState {
        &mut self.lease.as_mut().expect("a lease request without the lease global").state
    }

    fn lease_request(&mut self, _node: DrmNode, request: DrmLeaseRequest) -> Result<DrmLeaseBuilder, LeaseRejected> {
        let (Some(crate::backend::Backend::Udev(udev)), Some(lease)) = (&self.backend, &self.lease) else { return Err(LeaseRejected::default()) };
        let ids: Vec<u32> = request.connectors.iter().map(|c| u32::from(*c)).collect();
        build(udev.device(), &lease.offered, request).map_err(|why| {
            tracing::warn!("refused to lease connector(s) {ids:?}: {why}");
            LeaseRejected::default()
        })
    }

    fn new_active_lease(&mut self, _node: DrmNode, lease: DrmLease) {
        tracing::info!("leased a VR headset (lease {})", lease.id());
        if let Some(l) = &mut self.lease {
            l.active.push(lease);
        }
    }

    fn lease_destroyed(&mut self, _node: DrmNode, lease_id: u32) {
        tracing::info!("a VR headset's lease {lease_id} ended");
        if let Some(l) = &mut self.lease {
            l.active.retain(|l| l.id() != lease_id);
        }
    }
}
