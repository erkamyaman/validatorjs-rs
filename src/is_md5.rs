//! Port of validator.js `src/lib/isMD5.js`.

use crate::js::re;

/// Whether `s` is an MD5 hash: 32 lowercase hex digits.
///
/// ```
/// assert!(validatorjs_rs::is_md5("d94f3f016ae679c3008de268209132f2"));
/// assert!(!validatorjs_rs::is_md5("D94F3F016AE679C3008DE268209132F2"));
/// ```
pub fn is_md5(s: &str) -> bool {
    re!(r"^[a-f0-9]{32}$").test(s)
}
