//! Port of validator.js `src/lib/isHexadecimal.js`.

use crate::js::re;

/// Whether `s` is a hexadecimal number, with an optional `0x` or `0h` prefix.
///
/// ```
/// assert!(validatorjs_rs::is_hexadecimal("0xdeadBEEF"));
/// assert!(validatorjs_rs::is_hexadecimal("0h1f"));
/// assert!(!validatorjs_rs::is_hexadecimal("abcdefg"));
/// ```
pub fn is_hexadecimal(s: &str) -> bool {
    re!(r"^(0x|0h)?[0-9A-F]+$", "i").test(s)
}
