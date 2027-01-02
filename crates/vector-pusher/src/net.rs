//! Where a push may go: a registered address is a stranger's word, so never into the pusher's
//! own network.

use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::sync::Arc;

use reqwest::dns::{Addrs, Name, Resolve, Resolving};

pub fn is_public(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let [a, b, c, _] = v.octets();
            !(v.is_private()
                || v.is_loopback()
                || v.is_link_local()
                || v.is_multicast()
                || v.is_broadcast()
                || v.is_documentation()
                || a == 0
                || a >= 240
                || (a == 100 && (64..128).contains(&b))
                || (a, b, c) == (192, 0, 0)
                || (a == 198 && (18..20).contains(&b)))
        }
        IpAddr::V6(v) => {
            if let Some(v4) = v.to_ipv4_mapped() {
                return is_public(&IpAddr::V4(v4));
            }
            // Global unicast, less the ranges that wrap a v4 address or document one.
            let [a, b, ..] = v.segments();
            (a & 0xe000) == 0x2000 && a != 0x2002 && (a, b) != (0x2001, 0) && (a, b) != (0x2001, 0xdb8)
        }
    }
}

/// Whether the address names a host by an IP that isn't public. A name is checked once resolved.
pub fn is_private_literal(url: &str) -> bool {
    let Ok(u) = reqwest::Url::parse(url) else { return true };
    let Some(host) = u.host_str() else { return true };
    host.trim_start_matches('[').trim_end_matches(']').parse::<IpAddr>().is_ok_and(|ip| !is_public(&ip))
}

pub struct PublicOnly;

impl Resolve for PublicOnly {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            let host = name.as_str().to_string();
            let found = tokio::task::spawn_blocking(move || (host.as_str(), 0).to_socket_addrs().map(|a| a.collect::<Vec<SocketAddr>>())).await??;
            let public: Vec<SocketAddr> = found.into_iter().filter(|a| is_public(&a.ip())).collect();
            if public.is_empty() {
                return Err("no public address".into());
            }
            Ok(Box::new(public.into_iter()) as Addrs)
        })
    }
}

pub fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .tls_backend_preconfigured(crate::tls_config())
        .timeout(std::time::Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .dns_resolver(Arc::new(PublicOnly))
        .build()
        .expect("http client")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_public_addresses_are_pushed_to() {
        for ip in ["127.0.0.1", "10.1.2.3", "172.16.0.1", "192.168.1.1", "169.254.169.254", "100.64.0.1", "0.0.0.0", "::1", "fe80::1", "fc00::1", "::ffff:10.0.0.1", "2002:a00:1::", "::"] {
            assert!(!is_public(&ip.parse().unwrap()), "{ip}");
        }
        for ip in ["17.253.144.10", "142.250.70.78", "2607:f8b0:4006::200e"] {
            assert!(is_public(&ip.parse().unwrap()), "{ip}");
        }
        assert!(is_private_literal("https://[::1]/x") && is_private_literal("https://169.254.169.254/x"));
        assert!(is_private_literal("https://2130706433/x"), "an IP written as a number");
        assert!(!is_private_literal("https://web.push.apple.com/x"));
    }
}
