//! Port of validator.js `src/lib/toFloat.js`.

use crate::is_float::{FloatOptions, is_float};
use crate::js::parse_float;

/// `s` as a number when [`is_float`] accepts it (with `.` as the separator), else NaN.
///
/// ```
/// use validatorjs_rs::to_float;
/// assert_eq!(to_float("2.5"), 2.5);
/// assert_eq!(to_float("1e3"), 1000.0);
/// assert!(to_float(" 1").is_nan());
/// assert!(to_float("1,5").is_nan());
/// ```
pub fn to_float(s: &str) -> f64 {
    if !is_float(s, &FloatOptions::default()) {
        return f64::NAN;
    }
    parse_float(s)
}
