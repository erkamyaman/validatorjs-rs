//! Port of validator.js `src/lib/rtrim.js`.

use crate::js::{Re, is_space};
use crate::ltrim::char_class;

/// Removes trailing characters from `s`: those in `chars`, or JS whitespace when `chars` is
/// `None` or empty. A `-` between two characters of `chars` makes a range, as in a regex class.
///
/// ```
/// use validatorjs_rs::rtrim;
/// assert_eq!(rtrim("  foo  ", None), "  foo");
/// assert_eq!(rtrim("abc0010", Some("01")), "abc");
/// ```
pub fn rtrim(s: &str, chars: Option<&str>) -> String {
    match chars.filter(|c| !c.is_empty()) {
        None => s.trim_end_matches(is_space).to_string(),
        Some(chars) => match Re::dynamic(&format!("[{}]+$", char_class(chars)), "g") {
            Some(re) => re.replace(s, true, ""),
            None => s.to_string(),
        },
    }
}
