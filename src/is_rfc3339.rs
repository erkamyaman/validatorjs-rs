//! Port of validator.js `src/lib/isRFC3339.js`.

use crate::js::re;

/// Whether `s` is an RFC 3339 date-time, such as `2020-04-15T12:30:00Z`.
///
/// ```
/// assert!(validatorjs_rs::is_rfc3339("2009-05-19T14:39:22.500+03:00"));
/// assert!(!validatorjs_rs::is_rfc3339("2009-05-19"));
/// ```
pub fn is_rfc3339(s: &str) -> bool {
    re!(concat!(
        r"^[0-9]{4}-(0[1-9]|1[0-2])-([12]\d|0[1-9]|3[01])[ tT]",
        r"([01][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)(\.[0-9]+)?",
        r"([zZ]|[-+]([01][0-9]|2[0-3]):[0-5][0-9])$",
    ))
    .test(s)
}
