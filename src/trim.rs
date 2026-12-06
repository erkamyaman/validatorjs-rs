//! Port of validator.js `src/lib/trim.js`.

use crate::{ltrim, rtrim};

/// Removes leading and trailing characters from `s`: those in `chars`, or JS whitespace when
/// `chars` is `None` or empty.
///
/// ```
/// use validatorjs_rs::trim;
/// assert_eq!(trim("  foo  ", None), "foo");
/// assert_eq!(trim("010abc010", Some("01")), "abc");
/// ```
pub fn trim(s: &str, chars: Option<&str>) -> String {
    rtrim(&ltrim(s, chars), chars)
}
