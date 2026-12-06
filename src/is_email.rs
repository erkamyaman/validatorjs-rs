//! Port of validator.js `src/lib/isEmail.js`.

use crate::is_url::check_host;
use crate::js::{Re, len16, re};
use crate::{ByteLengthOptions, FqdnOptions, HostMatcher, is_byte_length, is_fqdn, is_ip};

/// Options for [`is_email`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailOptions {
    /// Allow a display name, as in `Name <user@example.com>`. Default `false`.
    pub allow_display_name: bool,
    /// Require a display name. Default `false`.
    pub require_display_name: bool,
    /// Allow non-ASCII characters in the local part. Default `true`.
    pub allow_utf8_local_part: bool,
    /// Require a top-level domain. Default `true`.
    pub require_tld: bool,
    /// Allow `_` in the domain. Default `false`.
    pub allow_underscores: bool,
    /// Allow an IP address as the domain, bare or in brackets. Default `false`.
    pub allow_ip_domain: bool,
    /// Apply Gmail's rules to `gmail.com` and `googlemail.com` addresses. Default `false`.
    pub domain_specific_validation: bool,
    /// Characters the local part must not contain, as the body of a JS character class.
    /// Default empty.
    pub blacklisted_chars: String,
    /// Skip the length limits (254 in all, 64 bytes for the local part). Default `false`.
    pub ignore_max_length: bool,
    /// The lowercased domain must match none of these. Default empty.
    pub host_blacklist: Vec<HostMatcher>,
    /// When not empty, the lowercased domain must match one of these. Default empty.
    pub host_whitelist: Vec<HostMatcher>,
}

impl Default for EmailOptions {
    fn default() -> Self {
        EmailOptions {
            allow_display_name: false,
            require_display_name: false,
            allow_utf8_local_part: true,
            require_tld: true,
            allow_underscores: false,
            allow_ip_domain: false,
            domain_specific_validation: false,
            blacklisted_chars: String::new(),
            ignore_max_length: false,
            host_blacklist: Vec::new(),
            host_whitelist: Vec::new(),
        }
    }
}

const MAX_EMAIL_LENGTH: usize = 254;

fn validate_display_name(display_name: &str) -> bool {
    let without_quotes = match re!(r#"^"(.+)"$"#).exec(display_name) {
        Some(m) => m[1].clone().unwrap_or_default(),
        None => display_name.to_string(),
    };
    if crate::js::trim(&without_quotes).is_empty() {
        return false;
    }
    if re!(r#"[\.";<>]"#).test(&without_quotes) {
        if without_quotes == display_name {
            return false;
        }
        if without_quotes.matches('"').count() != without_quotes.matches("\\\"").count() {
            return false;
        }
    }
    true
}

/// Whether `s` is an email address.
///
/// ```
/// use validatorjs_rs::{is_email, EmailOptions};
/// assert!(is_email("foo@bar.com", &EmailOptions::default()));
/// assert!(!is_email("foo@bar", &EmailOptions::default()));
/// let opts = EmailOptions { allow_display_name: true, ..Default::default() };
/// assert!(is_email("Foo Bar <foo@bar.com>", &opts));
/// ```
pub fn is_email(s: &str, options: &EmailOptions) -> bool {
    let mut s = s.to_string();
    if options.require_display_name || options.allow_display_name {
        if let Some(m) = re!(r"^([^\x00-\x1F\x7F-\x9F\cX]+)<", "i").exec(&s) {
            let mut display_name = m[1].clone().unwrap_or_default();
            s = s.replacen(&display_name, "", 1);
            s = re!(r"(^<|>$)", "g").replace(&s, true, "");
            if display_name.ends_with(' ') {
                display_name.pop();
            }
            if !validate_display_name(&display_name) {
                return false;
            }
        } else if options.require_display_name {
            return false;
        }
    }
    if !options.ignore_max_length && len16(&s) > MAX_EMAIL_LENGTH {
        return false;
    }

    let (user, domain) = s.rsplit_once('@').unwrap_or(("", &s));
    let mut user = user.to_string();
    let lower_domain = domain.to_lowercase();

    if !options.host_blacklist.is_empty() && check_host(&lower_domain, &options.host_blacklist) {
        return false;
    }
    if !options.host_whitelist.is_empty() && !check_host(&lower_domain, &options.host_whitelist) {
        return false;
    }

    if options.domain_specific_validation
        && (lower_domain == "gmail.com" || lower_domain == "googlemail.com")
    {
        user = user.to_lowercase();
        let username = user.split('+').next().unwrap_or_default();
        let gmail_length = ByteLengthOptions {
            min: 6,
            max: Some(30),
        };
        if !is_byte_length(&username.replace('.', ""), &gmail_length) {
            return false;
        }
        if !username
            .split('.')
            .all(|part| re!(r"^[a-z\d]+$").test(part))
        {
            return false;
        }
    }

    if !options.ignore_max_length
        && (!is_byte_length(
            &user,
            &ByteLengthOptions {
                min: 0,
                max: Some(64),
            },
        ) || !is_byte_length(
            domain,
            &ByteLengthOptions {
                min: 0,
                max: Some(254),
            },
        ))
    {
        return false;
    }

    let fqdn = FqdnOptions {
        require_tld: options.require_tld,
        ignore_max_length: options.ignore_max_length,
        allow_underscores: options.allow_underscores,
        ..FqdnOptions::default()
    };
    if !is_fqdn(domain, &fqdn) {
        if !options.allow_ip_domain {
            return false;
        }
        if !is_ip(domain, None) {
            let Some(inner) = domain.strip_prefix('[').and_then(|d| d.strip_suffix(']')) else {
                return false;
            };
            if inner.is_empty() || !is_ip(inner, None) {
                return false;
            }
        }
    }

    if !options.blacklisted_chars.is_empty()
        && Re::dynamic(&format!("[{}]+", options.blacklisted_chars), "g")
            .is_some_and(|re| re.test(&user))
    {
        return false;
    }

    if user.starts_with('"') && user.ends_with('"') {
        let inner = user.get(1..user.len() - 1).unwrap_or_default();
        return if options.allow_utf8_local_part {
            re!(
                r"^([\s\x01-\x08\x0b\x0c\x0e-\x1f\x7f\x21\x23-\x5b\x5d-\x7e -퟿豈-﷏ﷰ-￯]|(\\[\x01-\x09\x0b\x0c\x0d-\x7f -퟿豈-﷏ﷰ-￯]))*$",
                "i"
            )
            .test(inner)
        } else {
            re!(
                r"^([\s\x01-\x08\x0b\x0c\x0e-\x1f\x7f\x21\x23-\x5b\x5d-\x7e]|(\\[\x01-\x09\x0b\x0c\x0d-\x7f]))*$",
                "i"
            )
            .test(inner)
        };
    }

    let pattern = if options.allow_utf8_local_part {
        re!(r"^[a-z\d!#\$%&'\*\+\-\/=\?\^_`{\|}~¡-퟿豈-﷏ﷰ-￯]+$", "i")
    } else {
        re!(r"^[a-z\d!#\$%&'\*\+\-\/=\?\^_`{\|}~]+$", "i")
    };
    user.split('.').all(|part| pattern.test(part))
}
