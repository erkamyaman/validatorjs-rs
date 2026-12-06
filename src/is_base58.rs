//! Port of validator.js `src/lib/isBase58.js`.

use crate::js::re;

/// Whether `s` uses only the Base58 alphabet (no `0`, `O`, `I`, `l`). The empty string counts.
///
/// ```
/// assert!(validatorjs_rs::is_base58("BukQL"));
/// assert!(!validatorjs_rs::is_base58("0OIl"));
/// ```
pub fn is_base58(s: &str) -> bool {
    re!(r"^[A-HJ-NP-Za-km-z1-9]*$").test(s)
}
