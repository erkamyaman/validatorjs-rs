//! Port of validator.js `src/lib/isBase32.js`.

use crate::js::{len16, re};

/// Options for [`is_base32`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Base32Options {
    /// Use Crockford's alphabet (no padding, no `I`, `L`, `O`, `U`). Default `false`.
    pub crockford: bool,
}

/// Whether `s` is Base32 (RFC 4648, padded to a multiple of 8), or Crockford Base32.
///
/// ```
/// use validatorjs_rs::{is_base32, Base32Options};
/// assert!(is_base32("MZXW6YQ=", &Base32Options::default()));
/// assert!(!is_base32("mzxw6yq=", &Base32Options::default()));
/// assert!(is_base32("91JPRV3F", &Base32Options { crockford: true }));
/// ```
pub fn is_base32(s: &str, options: &Base32Options) -> bool {
    if options.crockford {
        return re!(r"^[A-HJKMNP-TV-Z0-9]+$").test(s);
    }
    len16(s).is_multiple_of(8) && re!(r"^[A-Z2-7]+=*$").test(s)
}
