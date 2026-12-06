//! Port of validator.js `src/lib/isIPRange.js`.

use crate::js::re;
use crate::{IpVersion, is_ip};

/// Whether `s` is an IP range in CIDR notation (`192.168.0.0/16`, `fe80::/64`) of the given
/// version, or of either version when `None`. The prefix length has no leading zero and is at
/// most 32 for IPv4 and 128 for IPv6.
///
/// ```
/// use validatorjs_rs::{is_ip_range, IpVersion};
/// assert!(is_ip_range("127.0.0.1/24", None));
/// assert!(is_ip_range("2001::/128", Some(IpVersion::V6)));
/// assert!(!is_ip_range("127.0.0.1/33", None));
/// assert!(!is_ip_range("127.0.0.1/01", None));
/// ```
pub fn is_ip_range(s: &str, version: Option<IpVersion>) -> bool {
    let parts: Vec<&str> = s.split('/').collect();
    let [ip, subnet] = parts[..] else {
        return false;
    };
    if !re!(r"^\d{1,3}$").test(subnet) {
        return false;
    }
    if subnet.len() > 1 && subnet.starts_with('0') {
        return false;
    }
    if !is_ip(ip, version) {
        return false;
    }
    let expected = match version {
        Some(IpVersion::V4) => 32,
        Some(IpVersion::V6) => 128,
        None if is_ip(ip, Some(IpVersion::V6)) => 128,
        None => 32,
    };
    subnet.parse::<u32>().is_ok_and(|n| n <= expected)
}
