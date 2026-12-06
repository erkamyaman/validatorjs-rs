//! Port of validator.js `src/lib/isDivisibleBy.js`.

use crate::to_float::to_float;

/// Whether `s`, read by [`to_float`], is a multiple of `num` (validator.js passes the divisor
/// through `parseInt(num, 10)` first). A string that is not a number, or a divisor of 0 or NaN,
/// gives `false`.
///
/// ```
/// use validatorjs_rs::is_divisible_by;
/// assert!(is_divisible_by("10", 5.0));
/// assert!(is_divisible_by("-7.5", 2.5));
/// assert!(!is_divisible_by("10", 3.0));
/// assert!(!is_divisible_by("abc", 1.0));
/// ```
pub fn is_divisible_by(s: &str, num: f64) -> bool {
    to_float(s) % num == 0.0
}
