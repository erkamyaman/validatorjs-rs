//! Port of validator.js `src/lib/isEmpty.js`.

use crate::js::trim;

/// Options for [`is_empty`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EmptyOptions {
    /// Count a string of only whitespace as empty. Default `false`.
    pub ignore_whitespace: bool,
}

/// Whether `s` has length zero (after trimming JS whitespace, with `ignore_whitespace`).
///
/// ```
/// use validatorjs_rs::{is_empty, EmptyOptions};
/// assert!(is_empty("", &EmptyOptions::default()));
/// assert!(!is_empty(" ", &EmptyOptions::default()));
/// assert!(is_empty(" \u{3000}", &EmptyOptions { ignore_whitespace: true }));
/// ```
pub fn is_empty(s: &str, options: &EmptyOptions) -> bool {
    if options.ignore_whitespace {
        trim(s).is_empty()
    } else {
        s.is_empty()
    }
}
