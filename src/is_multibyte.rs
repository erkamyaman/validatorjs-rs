//! Port of validator.js `src/lib/isMultibyte.js`.

use crate::js::re;

/// Whether `s` contains at least one character outside ASCII.
///
/// ```
/// assert!(validatorjs_rs::is_multibyte("ひらがな"));
/// assert!(!validatorjs_rs::is_multibyte("abc"));
/// ```
pub fn is_multibyte(s: &str) -> bool {
    re!(r"[^\x00-\x7F]").test(s)
}
