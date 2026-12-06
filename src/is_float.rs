//! Port of validator.js `src/lib/isFloat.js`.

use crate::alpha::decimal;
use crate::js::{parse_float, re};

/// Options for [`is_float`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FloatOptions {
    /// The locale whose decimal separator is allowed. Default: none, which allows `.`.
    pub locale: Option<String>,
    /// The smallest value allowed. Default: no limit.
    pub min: Option<f64>,
    /// The largest value allowed. Default: no limit.
    pub max: Option<f64>,
    /// The value must be greater than this. Default: no limit.
    pub gt: Option<f64>,
    /// The value must be less than this. Default: no limit.
    pub lt: Option<f64>,
}

/// Whether `s` is a decimal number (sign, digits, separator, exponent), within the bounds. The
/// bounds compare `parseFloat` of `s` with its first `,` read as `.`.
///
/// ```
/// use validatorjs_rs::{is_float, FloatOptions};
/// assert!(is_float("-1.5e3", &FloatOptions::default()));
/// assert!(!is_float("1,5", &FloatOptions::default()));
/// let de = FloatOptions { locale: Some("de-DE".into()), min: Some(1.0), ..Default::default() };
/// assert!(is_float("1,5", &de));
/// assert!(!is_float("0,5", &de));
/// ```
pub fn is_float(s: &str, options: &FloatOptions) -> bool {
    // An unknown locale's separator is `undefined`, so the pattern's `\undefined` matches that text.
    let float = match options
        .locale
        .as_deref()
        .filter(|l| !l.is_empty())
        .map(decimal)
    {
        None | Some(Some(".")) => {
            re!(r"^(?:[-+])?(?:[0-9]+)?(?:\.[0-9]*)?(?:[eE][\+\-]?(?:[0-9]+))?$")
        }
        Some(Some(",")) => re!(r"^(?:[-+])?(?:[0-9]+)?(?:\,[0-9]*)?(?:[eE][\+\-]?(?:[0-9]+))?$"),
        Some(Some(_)) => re!(r"^(?:[-+])?(?:[0-9]+)?(?:\٫[0-9]*)?(?:[eE][\+\-]?(?:[0-9]+))?$"),
        Some(None) => re!(r"^(?:[-+])?(?:[0-9]+)?(?:\undefined[0-9]*)?(?:[eE][\+\-]?(?:[0-9]+))?$"),
    };
    if matches!(s, "" | "." | "," | "-" | "+") {
        return false;
    }
    let value = parse_float(&s.replacen(',', ".", 1));
    float.test(s)
        && options.min.is_none_or(|min| value >= min)
        && options.max.is_none_or(|max| value <= max)
        && options.lt.is_none_or(|lt| value < lt)
        && options.gt.is_none_or(|gt| value > gt)
}
