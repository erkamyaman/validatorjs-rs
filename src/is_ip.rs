//! Port of validator.js `src/lib/isIP.js`.

use crate::js::re;

/// An IP version for [`is_ip`] and [`is_ip_range`](crate::is_ip_range).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IpVersion {
    /// IPv4: four decimal octets.
    V4,
    /// IPv6, with an optional zone id (`%eth0`) and an embedded IPv4 tail.
    V6,
}

const IPV4_SEGMENT: &str = "(?:[0-9]|[1-9][0-9]|1[0-9][0-9]|2[0-4][0-9]|25[0-5])";
const IPV6_SEGMENT: &str = "(?:[0-9a-fA-F]{1,4})";

fn ipv4_address() -> String {
    format!("({IPV4_SEGMENT}[.]){{3}}{IPV4_SEGMENT}")
}

fn ipv6_pattern() -> String {
    let (s, v4) = (IPV6_SEGMENT, ipv4_address());
    format!(
        "^((?:{s}:){{7}}(?:{s}|:)|\
         (?:{s}:){{6}}(?:{v4}|:{s}|:)|\
         (?:{s}:){{5}}(?::{v4}|(:{s}){{1,2}}|:)|\
         (?:{s}:){{4}}(?:(:{s}){{0,1}}:{v4}|(:{s}){{1,3}}|:)|\
         (?:{s}:){{3}}(?:(:{s}){{0,2}}:{v4}|(:{s}){{1,4}}|:)|\
         (?:{s}:){{2}}(?:(:{s}){{0,3}}:{v4}|(:{s}){{1,5}}|:)|\
         (?:{s}:){{1}}(?:(:{s}){{0,4}}:{v4}|(:{s}){{1,6}}|:)|\
         (?::((?::{s}){{0,5}}:{v4}|(?::{s}){{1,7}}|:))\
         )(%[0-9a-zA-Z.]{{1,}})?$"
    )
}

/// Whether `s` is an IP address of the given version, or of either version when `None`.
///
/// ```
/// use validatorjs_rs::{is_ip, IpVersion};
/// assert!(is_ip("127.0.0.1", None));
/// assert!(is_ip("fe80::1234%1", Some(IpVersion::V6)));
/// assert!(!is_ip("::1", Some(IpVersion::V4)));
/// assert!(!is_ip("256.0.0.1", None));
/// ```
pub fn is_ip(s: &str, version: Option<IpVersion>) -> bool {
    match version {
        None => is_ip(s, Some(IpVersion::V4)) || is_ip(s, Some(IpVersion::V6)),
        Some(IpVersion::V4) => re!(&format!("^{}$", ipv4_address())).test(s),
        Some(IpVersion::V6) => re!(&ipv6_pattern()).test(s),
    }
}
