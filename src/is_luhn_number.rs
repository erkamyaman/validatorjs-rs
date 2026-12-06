//! Port of validator.js `src/lib/isLuhnNumber.js`.

use crate::js::re;

/// Whether `s` passes the Luhn (mod 10) check once spaces and hyphens are removed. It must
/// hold at least one digit and nothing else.
///
/// ```
/// use validatorjs_rs::is_luhn_number;
/// assert!(is_luhn_number("4111-1111-1111-1111"));
/// assert!(!is_luhn_number("4111111111111112"));
/// assert!(!is_luhn_number(""));
/// ```
pub fn is_luhn_number(s: &str) -> bool {
    let sanitized = re!(r"[- ]+", "g").replace(s, true, "");
    !sanitized.is_empty() && crate::algorithms::luhn_check(&sanitized)
}
