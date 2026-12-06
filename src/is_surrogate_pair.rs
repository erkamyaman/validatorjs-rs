//! Port of validator.js `src/lib/isSurrogatePair.js`.

use crate::js::re;

/// Whether `s` contains a character outside the Basic Multilingual Plane (a UTF-16 surrogate
/// pair), such as most emoji.
///
/// ```
/// assert!(validatorjs_rs::is_surrogate_pair("hi 😀"));
/// assert!(!validatorjs_rs::is_surrogate_pair("hi"));
/// ```
pub fn is_surrogate_pair(s: &str) -> bool {
    re!(r"[\uD800-\uDBFF][\uDC00-\uDFFF]").test(s)
}
