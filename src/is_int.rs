//! Port of validator.js `src/lib/isInt.js`.

use crate::js::{re, to_number};

/// Options for [`is_int`].
#[derive(Debug, Clone, PartialEq)]
pub struct IntOptions {
    /// Accept leading zeroes (`007`). Default `true`.
    pub allow_leading_zeroes: bool,
    /// The smallest value allowed. Default: no limit.
    pub min: Option<f64>,
    /// The largest value allowed. Default: no limit.
    pub max: Option<f64>,
    /// The value must be greater than this. Default: no limit.
    pub gt: Option<f64>,
    /// The value must be less than this. Default: no limit.
    pub lt: Option<f64>,
}

impl Default for IntOptions {
    fn default() -> Self {
        IntOptions {
            allow_leading_zeroes: true,
            min: None,
            max: None,
            gt: None,
            lt: None,
        }
    }
}

/// Whether `s` is an integer (optional sign, decimal digits) within the bounds.
///
/// ```
/// use validatorjs_rs::{is_int, IntOptions};
/// assert!(is_int("-42", &IntOptions::default()));
/// assert!(is_int("007", &IntOptions::default()));
/// assert!(!is_int("007", &IntOptions { allow_leading_zeroes: false, ..Default::default() }));
/// assert!(!is_int("16", &IntOptions { lt: Some(15.0), ..Default::default() }));
/// assert!(!is_int("1.5", &IntOptions::default()));
/// ```
pub fn is_int(s: &str, options: &IntOptions) -> bool {
    let regex = if options.allow_leading_zeroes {
        re!(r"^[-+]?[0-9]+$")
    } else {
        re!(r"^(?:[-+]?(?:0|[1-9][0-9]*))$")
    };
    // `str >= options.min` compares a string with a number, so the string is read as a number.
    let value = to_number(s);
    regex.test(s)
        && options.min.is_none_or(|min| value >= min)
        && options.max.is_none_or(|max| value <= max)
        && options.lt.is_none_or(|lt| value < lt)
        && options.gt.is_none_or(|gt| value > gt)
}
