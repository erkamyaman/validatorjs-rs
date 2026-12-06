//! Port of validator.js `src/lib/isAscii.js`.

use crate::js::re;

/// Whether `s` is not empty and holds only ASCII characters.
///
/// ```
/// assert!(validatorjs_rs::is_ascii("foo bar"));
/// assert!(!validatorjs_rs::is_ascii("ｆｏｏ"));
/// assert!(!validatorjs_rs::is_ascii(""));
/// ```
pub fn is_ascii(s: &str) -> bool {
    re!(r"^[\x00-\x7F]+$").test(s)
}
