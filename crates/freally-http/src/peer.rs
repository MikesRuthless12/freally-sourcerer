//! Who may connect: a peer on a private home-network address, and no one else.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Whether `ip` is a private home-network address: IPv4's private ranges (RFC 1918),
/// link-local and loopback; IPv6's unique-local (`fc00::/7`), link-local (`fe80::/10`) and
/// loopback; an IPv4 address carried in IPv6 as the IPv4 address it is. Never a public
/// address, and never the carrier-grade shared range (`100.64.0.0/10`), which an ISP
/// shares between its customers.
pub fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => private_v4(v4),
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => private_v4(v4),
            None => private_v6(v6),
        },
    }
}

fn private_v4(ip: Ipv4Addr) -> bool {
    ip.is_private() || ip.is_link_local() || ip.is_loopback()
}

fn private_v6(ip: Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    ip.is_loopback() || (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn a_home_network_is_private() {
        for s in [
            "10.0.0.5",
            "172.16.0.1",
            "172.31.255.254",
            "192.168.1.20",
            "169.254.10.10",
            "127.0.0.1",
            "::1",
            "fd12:3456::1",
            "fe80::1",
            "::ffff:192.168.1.20",
        ] {
            assert!(is_private(ip(s)), "{s} is a home-network address");
        }
    }

    #[test]
    fn the_internet_is_not() {
        for s in [
            "8.8.8.8",
            "172.32.0.1",
            "100.64.0.1",
            "192.169.0.1",
            "0.0.0.0",
            "255.255.255.255",
            "2001:4860:4860::8888",
            "::ffff:8.8.8.8",
            "::",
        ] {
            assert!(!is_private(ip(s)), "{s} is not a home-network address");
        }
    }
}
