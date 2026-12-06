//! Port of validator.js `src/lib/isISSN.js`.

use crate::js::re;

/// Options for [`is_issn`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IssnOptions {
    /// Require the hyphen in `NNNN-NNNN`. Default `false`.
    pub require_hyphen: bool,
    /// Require an uppercase `X` check digit. Default `false`.
    pub case_sensitive: bool,
}

/// Whether `s` is an ISSN (International Standard Serial Number) with a valid check digit.
///
/// ```
/// use validatorjs_rs::{is_issn, IssnOptions};
/// assert!(is_issn("0378-5955", &IssnOptions::default()));
/// assert!(is_issn("2434-561x", &IssnOptions::default()));
/// assert!(!is_issn("2434-561x", &IssnOptions { case_sensitive: true, ..Default::default() }));
/// assert!(!is_issn("03785955", &IssnOptions { require_hyphen: true, ..Default::default() }));
/// ```
pub fn is_issn(s: &str, options: &IssnOptions) -> bool {
    let shape = match (options.require_hyphen, options.case_sensitive) {
        (false, false) => re!(r"^\d{4}-?\d{3}[\dX]$", "i"),
        (false, true) => re!(r"^\d{4}-?\d{3}[\dX]$"),
        (true, false) => re!(r"^\d{4}-\d{3}[\dX]$", "i"),
        (true, true) => re!(r"^\d{4}-\d{3}[\dX]$"),
    };
    if !shape.test(s) {
        return false;
    }
    let checksum: u32 = s
        .bytes()
        .filter(|&b| b != b'-')
        .zip((1..=8).rev())
        .map(|(b, w)| {
            w * if b.eq_ignore_ascii_case(&b'X') {
                10
            } else {
                u32::from(b - b'0')
            }
        })
        .sum();
    checksum.is_multiple_of(11)
}
