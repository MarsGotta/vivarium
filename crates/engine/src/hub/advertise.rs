//! Announces the Mac with Bonjour as `_vivarium._tcp`, so a phone on the same Wi-Fi finds it again when its address changes.
//! The announcement carries the first sixteen characters of the certificate's fingerprint, never anything secret.

use mdns_sd::{ServiceDaemon, ServiceInfo};

/// The service type phones browse for.
pub(super) const SERVICE_TYPE: &str = "_vivarium._tcp.local.";

/// A live announcement; dropping it withdraws it.
pub(super) struct Announcement {
    daemon: ServiceDaemon,
    fullname: String,
}

impl Announcement {
    /// Starts announcing; `None` when the system's multicast is not available, which leaves pairing by address working.
    pub(super) fn start(name: &str, fingerprint: &str, port: u16) -> Option<Self> {
        let daemon = ServiceDaemon::new().ok()?;
        let host = format!("vivarium-{}.local.", fingerprint.get(..8).unwrap_or("mac"));
        let short = fingerprint.get(..16).unwrap_or_default();
        let properties = [("fp", short), ("v", "1")];
        let info = ServiceInfo::new(SERVICE_TYPE, name, &host, "", port, &properties[..])
            .ok()?
            .enable_addr_auto();
        let fullname = info.get_fullname().to_owned();
        daemon.register(info).ok()?;
        Some(Self { daemon, fullname })
    }
}

impl Drop for Announcement {
    fn drop(&mut self) {
        if let Ok(done) = self.daemon.unregister(&self.fullname) {
            let _ = done.recv_timeout(std::time::Duration::from_millis(500));
        }
        let _ = self.daemon.shutdown();
    }
}
