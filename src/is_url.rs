//! Port of validator.js `src/lib/isURL.js` and `src/lib/util/checkHost.js`.

use crate::js::{Re, len16, re};
use crate::{FqdnOptions, IpVersion, is_fqdn, is_ip};

/// One entry of a host allow or deny list: a host name, or a JS regular expression the host
/// must match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostMatcher {
    /// The host must equal this string.
    Exact(String),
    /// The host must match this JS regex (`pattern` as between the slashes, `flags` as after).
    Regex {
        /// The regex source.
        pattern: String,
        /// The regex flags, such as `"i"`.
        flags: String,
    },
}

/// validator.js's `checkHost`: whether `host` equals or matches any entry.
pub(crate) fn check_host(host: &str, matches: &[HostMatcher]) -> bool {
    matches.iter().any(|m| match m {
        HostMatcher::Exact(h) => h == host,
        HostMatcher::Regex { pattern, flags } => {
            Re::dynamic(pattern, flags).is_some_and(|re| re.test(host))
        }
    })
}

/// Options for [`is_url`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UrlOptions {
    /// The protocols allowed when `require_valid_protocol` is set. Default
    /// `["http", "https", "ftp"]`.
    pub protocols: Vec<String>,
    /// Require a top-level domain in the host. Default `true`.
    pub require_tld: bool,
    /// Require a protocol. Default `false`.
    pub require_protocol: bool,
    /// Require a host. Default `true`.
    pub require_host: bool,
    /// Require a port. Default `false`.
    pub require_port: bool,
    /// Require the protocol to be one of `protocols`. Default `true`.
    pub require_valid_protocol: bool,
    /// Allow `_` in the host. Default `false`.
    pub allow_underscores: bool,
    /// Allow a trailing `.` in the host. Default `false`.
    pub allow_trailing_dot: bool,
    /// Allow `//host` with no protocol. Default `false`.
    pub allow_protocol_relative_urls: bool,
    /// Allow a `#fragment`. Default `true`.
    pub allow_fragments: bool,
    /// Allow `?` and `&` query components. Default `true`.
    pub allow_query_components: bool,
    /// Reject `user:password@` credentials. Default `false`.
    pub disallow_auth: bool,
    /// Check the length against `max_allowed_length`. Default `true`.
    pub validate_length: bool,
    /// The longest URL allowed, in UTF-16 code units. Default `2084`.
    pub max_allowed_length: usize,
    /// When set, the host must match one of these; an empty list rejects every URL. Default
    /// `None`.
    pub host_whitelist: Option<Vec<HostMatcher>>,
    /// The host must match none of these. Default empty.
    pub host_blacklist: Vec<HostMatcher>,
    /// Allow an all-digit top-level domain (passed to [`is_fqdn`]). Default `false`.
    pub allow_numeric_tld: bool,
    /// Allow a leading `*.` in the host (passed to [`is_fqdn`]). Default `false`.
    pub allow_wildcard: bool,
    /// Skip the 63-character limit on host labels (passed to [`is_fqdn`]). Default `false`.
    pub ignore_max_length: bool,
}

impl Default for UrlOptions {
    fn default() -> Self {
        UrlOptions {
            protocols: vec!["http".into(), "https".into(), "ftp".into()],
            require_tld: true,
            require_protocol: false,
            require_host: true,
            require_port: false,
            require_valid_protocol: true,
            allow_underscores: false,
            allow_trailing_dot: false,
            allow_protocol_relative_urls: false,
            allow_fragments: true,
            allow_query_components: true,
            disallow_auth: false,
            validate_length: true,
            max_allowed_length: 2084,
            host_whitelist: None,
            host_blacklist: Vec::new(),
            allow_numeric_tld: false,
            allow_wildcard: false,
            ignore_max_length: false,
        }
    }
}

/// Whether `s` is a URL.
///
/// ```
/// use validatorjs_rs::{is_url, UrlOptions};
/// assert!(is_url("https://user:pass@example.com:8080/path?q=1#top", &UrlOptions::default()));
/// assert!(is_url("example.com", &UrlOptions::default()));
/// assert!(!is_url("javascript:alert(1)", &UrlOptions::default()));
/// let opts = UrlOptions { require_protocol: true, ..Default::default() };
/// assert!(!is_url("example.com", &opts));
/// ```
pub fn is_url(s: &str, options: &UrlOptions) -> bool {
    if s.is_empty() || re!(r"[\s<>]").test(s) {
        return false;
    }
    if s.starts_with("mailto:") {
        return false;
    }
    if options.validate_length && len16(s) > options.max_allowed_length {
        return false;
    }
    if !options.allow_fragments && s.contains('#') {
        return false;
    }
    if !options.allow_query_components && (s.contains('?') || s.contains('&')) {
        return false;
    }

    let mut url = s.split('#').next().unwrap_or_default();
    url = url.split('?').next().unwrap_or_default();

    let mut had_explicit_protocol = false;
    if let Some(m) = re!(r"^([a-z][a-z0-9+\-.]*):", "i").exec(url) {
        let whole_len = m[0].as_deref().unwrap_or_default().len();
        let potential_protocol = m[1].as_deref().unwrap_or_default();
        let after_colon = &url[whole_len..];
        let mut consume = true;
        if !after_colon.starts_with("//") {
            let before_slash = after_colon.split('/').next().unwrap_or_default();
            if let Some(at) = before_slash.find('@') {
                let before_at = &before_slash[..at];
                let is_valid_auth = re!(r"^[a-zA-Z0-9\-_.%:]*$").test(before_at);
                let has_encoded_content = re!(r"%[0-9a-fA-F]{2}").test(before_at);
                if is_valid_auth && !has_encoded_content {
                    if options.require_protocol {
                        return false;
                    }
                    consume = false;
                }
            } else if re!(r"^[0-9]").test(after_colon) {
                if options.require_protocol {
                    return false;
                }
                consume = false;
            }
        }
        if consume {
            had_explicit_protocol = true;
            let protocol = potential_protocol.to_lowercase();
            if options.require_valid_protocol && !options.protocols.contains(&protocol) {
                return false;
            }
            url = after_colon;
        }
    } else if options.require_protocol {
        return false;
    }

    if let Some(rest) = url.strip_prefix("//") {
        if !had_explicit_protocol && !options.allow_protocol_relative_urls {
            return false;
        }
        url = rest;
    }

    if url.is_empty() {
        return false;
    }

    let url = url.split('/').next().unwrap_or_default();
    if url.is_empty() && !options.require_host {
        return true;
    }

    let mut split: Vec<&str> = url.split('@').collect();
    if split.len() > 1 {
        if options.disallow_auth {
            return false;
        }
        if split[0].is_empty() {
            return false;
        }
        let auth = split.remove(0);
        if auth.split(':').count() > 2 {
            return false;
        }
        if auth == ":" {
            return false;
        }
    }
    let hostname = split.join("@");

    let mut host: String;
    let mut ipv6 = None;
    let port_str: Option<String>;
    if let Some(m) = re!(r"^\[([^\]]+)\](?::([0-9]+))?$").exec(&hostname) {
        host = String::new();
        ipv6 = m[1].clone();
        port_str = m[2].clone().filter(|p| !p.is_empty());
    } else {
        let mut parts = hostname.split(':');
        host = parts.next().unwrap_or_default().to_string();
        let rest: Vec<&str> = parts.collect();
        port_str = (!rest.is_empty()).then(|| rest.join(":"));
    }

    match port_str {
        Some(p) if !p.is_empty() => {
            if !re!(r"^[0-9]+$").test(&p) {
                return false;
            }
            let port = p
                .bytes()
                .fold(0.0, |acc, d| acc * 10.0 + f64::from(d - b'0'));
            if port <= 0.0 || port > 65535.0 {
                return false;
            }
        }
        _ if options.require_port => return false,
        _ => {}
    }

    if let Some(whitelist) = &options.host_whitelist {
        return check_host(&host, whitelist);
    }

    if host.is_empty() && !options.require_host {
        return true;
    }

    let fqdn = FqdnOptions {
        require_tld: options.require_tld,
        allow_underscores: options.allow_underscores,
        allow_trailing_dot: options.allow_trailing_dot,
        allow_numeric_tld: options.allow_numeric_tld,
        allow_wildcard: options.allow_wildcard,
        ignore_max_length: options.ignore_max_length,
    };
    if !is_ip(&host, None)
        && !is_fqdn(&host, &fqdn)
        && ipv6
            .as_deref()
            .is_none_or(|v6| !is_ip(v6, Some(IpVersion::V6)))
    {
        return false;
    }

    if host.is_empty() {
        host = ipv6.unwrap_or_default();
    }

    !check_host(&host, &options.host_blacklist)
}
