//! Where a request may go. A server that fetches addresses people give it (Burrow Bubble's CalDAV
//! accounts, its bookmark icons) checks each one here first: the name is looked up, every address
//! it has must pass the check, and curl is then pinned to the address checked, so a name can't
//! turn private between the check and the request.

use std::net::{IpAddr, ToSocketAddrs};

/// Whether an address is on the public internet: not this machine, its network, a link-local,
/// shared, reserved or documentation range, nor IPv6's ways of carrying one of those.
pub fn public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => {
            let o = a.octets();
            !(a.is_private()
                || a.is_loopback()
                || a.is_link_local()
                || a.is_broadcast()
                || a.is_documentation()
                || a.is_unspecified()
                || a.is_multicast()
                || o[0] == 0
                || o[0] >= 240
                || (o[0] == 100 && (o[1] & 0xc0) == 64)
                || (o[0] == 192 && o[1] == 0 && o[2] == 0)
                || (o[0] == 198 && (o[1] & 0xfe) == 18))
        }
        IpAddr::V6(a) => {
            if let Some(v4) = a.to_ipv4_mapped() {
                return public(IpAddr::V4(v4));
            }
            let s = a.segments();
            !(a.is_loopback() || a.is_unspecified() || a.is_multicast() || s[0] == 0 || (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xffc0) == 0xfe80 || (s[0] == 0x2001 && s[1] == 0xdb8) || (s[0] == 0x64 && s[1] == 0xff9b) || s[0] == 0x2002)
        }
    }
}

/// Any address at all: for a server whose owner lets it reach their own network.
pub fn anywhere(_: IpAddr) -> bool {
    true
}

/// An http or https address's host (an IPv6 one without its brackets) and port. None for any other
/// kind of address, or one with a name and password in it.
pub fn host_port(url: &str) -> Option<(String, u16)> {
    let (scheme, rest) = url.split_once("://")?;
    let default = match scheme.to_ascii_lowercase().as_str() {
        "http" => 80,
        "https" => 443,
        _ => return None,
    };
    let auth = rest.split(['/', '?', '#']).next()?;
    if auth.contains('@') || auth.is_empty() || !auth.bytes().all(|b| b.is_ascii_alphanumeric() || b".-:[]_".contains(&b)) {
        return None;
    }
    let (host, port) = match auth.strip_prefix('[') {
        Some(v6) => {
            let (h, after) = v6.split_once(']')?;
            (h, after.strip_prefix(':'))
        }
        None => match auth.split_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (auth, None),
        },
    };
    let port = match port {
        Some(p) => p.parse().ok()?,
        None => default,
    };
    (!host.is_empty()).then(|| (host.to_ascii_lowercase(), port))
}

/// An address's scheme, host and port, as `https://host:443`: two addresses with the same one are
/// on the same site. None for anything but http and https.
pub fn origin(url: &str) -> Option<String> {
    let (host, port) = host_port(url)?;
    let scheme = url.split_once("://")?.0.to_ascii_lowercase();
    Some(if host.contains(':') { format!("{scheme}://[{host}]:{port}") } else { format!("{scheme}://{host}:{port}") })
}

/// An address a server gave (a redirect's Location), made whole against the one it came from.
pub fn join(base: &str, next: &str) -> String {
    if next.contains("://") {
        return next.to_string();
    }
    let scheme_end = base.find("://").map(|i| i + 3).unwrap_or(0);
    if let Some(rest) = next.strip_prefix("//") {
        return format!("{}{rest}", &base[..scheme_end]);
    }
    let host_end = base[scheme_end..].find(['/', '?', '#']).map(|i| i + scheme_end).unwrap_or(base.len());
    if next.starts_with('/') {
        return format!("{}{next}", &base[..host_end]);
    }
    let path = &base[host_end..];
    let path = &path[..path.find(['?', '#']).unwrap_or(path.len())];
    let dir = &path[..path.rfind('/').map(|i| i + 1).unwrap_or(0)];
    let dir = if dir.is_empty() { "/" } else { dir };
    format!("{}{dir}{next}", &base[..host_end])
}

/// Checks an address before a request to it: http or https, no name and password in it, and every
/// address its host has passing `allow`. Gives the line that pins curl to the address checked
/// (`resolve = "host:port:ip"`), empty when the host is already an address.
pub fn pin(url: &str, allow: fn(IpAddr) -> bool) -> Result<String, String> {
    let (host, port) = host_port(url).ok_or("Only web addresses (http or https) can be reached.")?;
    let ips: Vec<IpAddr> = (host.as_str(), port).to_socket_addrs().map_err(|_| format!("{host} couldn't be found."))?.map(|a| a.ip()).collect();
    if ips.is_empty() {
        return Err(format!("{host} couldn't be found."));
    }
    if !ips.iter().all(|ip| allow(*ip)) {
        return Err(format!("{host} is on a private network, which this server doesn't reach."));
    }
    if host.parse::<IpAddr>().is_ok() {
        return Ok(String::new());
    }
    let ip = match ips[0] {
        IpAddr::V6(a) => format!("[{a}]"),
        a => a.to_string(),
    };
    Ok(format!("resolve = \"{host}:{port}:{ip}\"\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_public_addresses_pass() {
        for ip in ["127.0.0.1", "10.1.2.3", "172.16.0.1", "192.168.1.1", "169.254.169.254", "100.64.0.1", "0.0.0.0", "224.0.0.1", "255.255.255.255", "::1", "::", "fd00::1", "fe80::1", "::ffff:127.0.0.1", "::ffff:10.0.0.1", "64:ff9b::a00:1", "2001:db8::1", "2002:a00:1::1"] {
            assert!(!public(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["93.184.215.14", "1.1.1.1", "2606:4700::1111", "::ffff:8.8.8.8"] {
            assert!(public(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn private_hosts_are_refused_before_any_request() {
        for url in ["http://127.0.0.1:8080/x", "http://169.254.169.254/latest/meta-data/", "http://localhost/", "http://[::1]/", "https://10.0.0.1/dav/"] {
            assert!(pin(url, public).is_err(), "{url}");
        }
        for url in ["gopher://example.org/", "dict://example.org/", "file:///etc/passwd", "https://u:p@example.org/"] {
            assert!(pin(url, anywhere).is_err(), "{url}");
        }
        assert_eq!(pin("http://127.0.0.1:8080/x", anywhere), Ok(String::new()));
        assert_eq!(pin("http://localhost:8080/x", anywhere).map(|p| p.starts_with("resolve = \"localhost:8080:")), Ok(true));
    }

    #[test]
    fn origins_and_joins() {
        assert_eq!(origin("https://Example.org/x?y").as_deref(), Some("https://example.org:443"));
        assert_eq!(origin("http://[::1]:81/"), Some("http://[::1]:81".into()));
        assert_eq!(origin("https://example.org:443/a"), origin("https://example.org/b"));
        assert_ne!(origin("https://example.org/"), origin("http://example.org/"));
        assert_eq!(join("https://h.org/dav/cal/", "/x/"), "https://h.org/x/");
        assert_eq!(join("https://h.org/dav/cal/", "a.ics"), "https://h.org/dav/cal/a.ics");
        assert_eq!(join("https://h.org", "a"), "https://h.org/a");
        assert_eq!(join("https://h.org/a", "//o.org/b"), "https://o.org/b");
        assert_eq!(join("https://h.org/a", "http://o.org/b"), "http://o.org/b");
    }
}
