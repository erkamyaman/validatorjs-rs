//! Port of validator.js `src/lib/stripLow.js`.

use crate::blacklist;

/// Removes ASCII control characters (U+0000 to U+001F and U+007F). With `keep_new_lines`, `\n`
/// and `\r` stay.
///
/// ```
/// use validatorjs_rs::strip_low;
/// assert_eq!(strip_low("a\x00b\nc\x7F", false), "abc");
/// assert_eq!(strip_low("a\x00b\r\nc", true), "ab\r\nc");
/// ```
pub fn strip_low(s: &str, keep_new_lines: bool) -> String {
    let chars = if keep_new_lines {
        r"\x00-\x09\x0B\x0C\x0E-\x1F\x7F"
    } else {
        r"\x00-\x1F\x7F"
    };
    blacklist(s, chars).unwrap_or_default()
}
