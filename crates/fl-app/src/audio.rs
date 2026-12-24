//! The audio systems and devices of this computer.

use std::sync::Arc;

use fc_backends::{
    AudioBackend, Availability, NullBackend, choose_default_backend, system_backends,
};
use fl_link::Device;
use fl_model::DeviceRef;

use crate::record::Record;

/// Every audio system, or only the one in `FAUSTE_LIVE_BACKEND`.
pub fn backends() -> Vec<Arc<dyn AudioBackend>> {
    let only = std::env::var("FAUSTE_LIVE_BACKEND").ok();
    let mut all = system_backends();
    if let Some(only) = only.filter(|id| !id.is_empty()) {
        all.push(Arc::new(NullBackend));
        let file = std::env::var_os("FAUSTE_LIVE_RECORD");
        all.extend(file.map(|file| Arc::new(Record::new(file.into())) as Arc<dyn AudioBackend>));
        all.retain(|backend| backend.id().0 == only);
    }
    all
}

/// The device of the outputs that have no patch. It may take long.
pub fn default_device(backends: &[Arc<dyn AudioBackend>]) -> Option<DeviceRef> {
    let ids: Vec<(String, bool)> = backends
        .iter()
        .map(|b| (b.id().0, b.availability() == Availability::Available))
        .collect();
    let ids: Vec<(&str, bool)> = ids.iter().map(|(id, ok)| (id.as_str(), *ok)).collect();
    let chosen = choose_default_backend(None, &ids, std::env::consts::OS)?;
    let backend = backends.iter().find(|b| b.id().0 == chosen)?;
    Some(DeviceRef {
        backend: backend.id().0,
        device: backend.default_device()?.0,
    })
}

/// It may take long. The default one is always there, without a name when
/// the system does not list it.
pub fn devices(backends: &[Arc<dyn AudioBackend>]) -> Vec<Device> {
    let default = default_device(backends);
    let of_backend = |backend: &Arc<dyn AudioBackend>| {
        let id = backend.id().0;
        let infos = backend.enumerate_devices().unwrap_or_default();
        infos.into_iter().map(move |info| (id.clone(), info))
    };
    let device = |(backend, info): (String, fc_backends::DeviceInfo)| {
        let device = DeviceRef {
            backend,
            device: info.id.0,
        };
        Device {
            default: default.as_ref() == Some(&device),
            device,
            name: info.name,
            detail: info.detail,
            channels: info.channels,
        }
    };
    let mut all: Vec<Device> = backends.iter().flat_map(of_backend).map(device).collect();
    if let Some(device) = default.as_ref().filter(|_| !all.iter().any(|d| d.default)) {
        let unlisted = Device {
            device: device.clone(),
            name: String::new(),
            detail: None,
            channels: 2,
            default: true,
        };
        all.insert(0, unlisted);
    }
    all
}
