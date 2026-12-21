//! Where a Mac can be reached, and which way a given address goes: across the local network or over Tailscale.

use std::net::{IpAddr, Ipv4Addr};

/// How an address reaches the Mac.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// The local network, the Wi-Fi the two devices share.
    Local,
    /// A Tailscale address: the shared range 100.64.0.0/10.
    Tailscale,
}

/// Which route an address belongs to.
#[must_use]
pub fn route_of(address: &str) -> Option<Route> {
    match address.parse::<IpAddr>().ok()? {
        IpAddr::V4(ip) if is_tailscale(ip) => Some(Route::Tailscale),
        IpAddr::V4(ip) if ip.is_loopback() || ip.is_link_local() || ip.is_unspecified() => None,
        IpAddr::V4(_) => Some(Route::Local),
        IpAddr::V6(_) => None,
    }
}

fn is_tailscale(ip: Ipv4Addr) -> bool {
    let [first, second, ..] = ip.octets();
    first == 100 && (64..128).contains(&second)
}

/// The Mac's own addresses, local and Tailscale, each in the order the phone should try it.
#[cfg(target_os = "macos")]
#[must_use]
pub(super) fn own_addresses() -> (Vec<String>, Vec<String>) {
    let mut local = Vec::new();
    let mut tailscale = Vec::new();
    for interface in if_addrs::get_if_addrs().unwrap_or_default() {
        if !interface.is_oper_up() {
            continue;
        }
        let address = interface.ip().to_string();
        match route_of(&address) {
            Some(Route::Local) if !local.contains(&address) => local.push(address),
            Some(Route::Tailscale) if !tailscale.contains(&address) => tailscale.push(address),
            _ => {}
        }
    }
    (local, tailscale)
}

/// Off the Mac nothing is announced.
#[cfg(not(target_os = "macos"))]
#[must_use]
pub(super) fn own_addresses() -> (Vec<String>, Vec<String>) {
    (Vec::new(), Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_go_by_the_local_network_or_by_tailscale() {
        assert_eq!(route_of("192.168.1.20"), Some(Route::Local));
        assert_eq!(route_of("10.0.0.7"), Some(Route::Local));
        assert_eq!(route_of("100.101.102.103"), Some(Route::Tailscale));
        assert_eq!(
            route_of("100.63.0.1"),
            Some(Route::Local),
            "just under the shared range"
        );
        assert_eq!(route_of("100.128.0.1"), Some(Route::Local), "just over it");
        assert_eq!(route_of("127.0.0.1"), None);
        assert_eq!(route_of("169.254.3.4"), None);
        assert_eq!(
            route_of("fd7a:115c:a1e0::1"),
            None,
            "IPv6 is not offered yet"
        );
        assert_eq!(route_of("mac.local"), None);
    }
}
