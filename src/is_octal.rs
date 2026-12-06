//! Port of validator.js `src/lib/isOctal.js`.

use crate::js::re;

/// Whether `s` is an octal number, with an optional `0o` prefix.
///
/// ```
/// assert!(validatorjs_rs::is_octal("0o076"));
/// assert!(!validatorjs_rs::is_octal("08"));
/// ```
pub fn is_octal(s: &str) -> bool {
    re!(r"^(0o)?[0-7]+$", "i").test(s)
}
