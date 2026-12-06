//! Port of validator.js `src/lib/ltrim.js`.

use crate::js::{Re, is_space};

/// The JS character class body for `chars`, with the regex syntax characters escaped as
/// validator.js escapes them (`-` is left alone, so `a-z` stays a range).
pub(crate) fn char_class(chars: &str) -> String {
    let mut out = String::with_capacity(chars.len() * 2);
    for c in chars.chars() {
        if ".*+?^${}()|[]\\".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Removes leading characters from `s`: those in `chars`, or JS whitespace when `chars` is
/// `None` or empty. A `-` between two characters of `chars` makes a range, as in a regex class.
///
/// ```
/// use validatorjs_rs::ltrim;
/// assert_eq!(ltrim("  foo  ", None), "foo  ");
/// assert_eq!(ltrim("0010100", Some("01")), "");
/// assert_eq!(ltrim("xxabc", Some("x")), "abc");
/// ```
pub fn ltrim(s: &str, chars: Option<&str>) -> String {
    match chars.filter(|c| !c.is_empty()) {
        None => s.trim_start_matches(is_space).to_string(),
        Some(chars) => match Re::dynamic(&format!("^[{}]+", char_class(chars)), "g") {
            Some(re) => re.replace(s, true, ""),
            None => s.to_string(),
        },
    }
}
