//! Port of validator.js `src/lib/isISRC.js`.

use crate::js::re;

/// Whether `s` is an ISRC (International Standard Recording Code), without hyphens.
///
/// ```
/// assert!(validatorjs_rs::is_isrc("USAT29900609"));
/// assert!(!validatorjs_rs::is_isrc("US-AT2-99-00609"));
/// ```
pub fn is_isrc(s: &str) -> bool {
    re!(r"^[A-Z]{2}[0-9A-Z]{3}\d{2}\d{5}$").test(s)
}
