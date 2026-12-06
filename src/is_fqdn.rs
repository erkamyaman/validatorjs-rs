//! Port of validator.js `src/lib/isFQDN.js`.

use crate::js::{len16, re};

/// Options for [`is_fqdn`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FqdnOptions {
    /// Require a top-level domain (`example.com`, not `localhost`). Default `true`.
    pub require_tld: bool,
    /// Allow `_` in labels. Default `false`.
    pub allow_underscores: bool,
    /// Allow one trailing `.`. Default `false`.
    pub allow_trailing_dot: bool,
    /// Allow an all-digit top-level domain. Default `false`.
    pub allow_numeric_tld: bool,
    /// Allow a leading `*.` wildcard label. Default `false`.
    pub allow_wildcard: bool,
    /// Skip the 63-character limit on labels. Default `false`.
    pub ignore_max_length: bool,
}

impl Default for FqdnOptions {
    fn default() -> Self {
        FqdnOptions {
            require_tld: true,
            allow_underscores: false,
            allow_trailing_dot: false,
            allow_numeric_tld: false,
            allow_wildcard: false,
            ignore_max_length: false,
        }
    }
}

/// Whether `s` is a fully qualified domain name.
///
/// ```
/// use validatorjs_rs::{is_fqdn, FqdnOptions};
/// assert!(is_fqdn("domain.com", &FqdnOptions::default()));
/// assert!(!is_fqdn("localhost", &FqdnOptions::default()));
/// let opts = FqdnOptions { allow_wildcard: true, ..Default::default() };
/// assert!(is_fqdn("*.example.com", &opts));
/// ```
pub fn is_fqdn(s: &str, options: &FqdnOptions) -> bool {
    let mut s = s;
    if options.allow_trailing_dot {
        s = s.strip_suffix('.').unwrap_or(s);
    }
    if options.allow_wildcard {
        s = s.strip_prefix("*.").unwrap_or(s);
    }
    let parts: Vec<&str> = s.split('.').collect();
    let tld = parts[parts.len() - 1];

    if options.require_tld {
        if parts.len() < 2 {
            return false;
        }
        if !options.allow_numeric_tld
            && !re!(r"^([a-z¡-¨ª-퟿豈-﷏ﷰ-￯]{2,}|xn[a-z0-9-]{2,})$", "i").test(tld)
        {
            return false;
        }
        if re!(r"\s").test(tld) {
            return false;
        }
    }

    if !options.allow_numeric_tld && re!(r"^\d+$").test(tld) {
        return false;
    }

    parts.iter().all(|part| {
        if len16(part) > 63 && !options.ignore_max_length {
            return false;
        }
        if !re!(r"^[a-z_¡-￿0-9-]+$", "i").test(part) {
            return false;
        }
        if re!(r"[！-～]").test(part) {
            return false;
        }
        if re!(r"^-|-$").test(part) {
            return false;
        }
        if !options.allow_underscores && re!(r"_").test(part) {
            return false;
        }
        true
    })
}
