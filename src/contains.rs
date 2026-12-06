//! Port of validator.js `src/lib/contains.js`.

use crate::js::len16;

/// Options for [`contains`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainsOptions {
    /// Compare lowercased. Default `false`.
    pub ignore_case: bool,
    /// How many times `elem` must occur. Default `1`.
    pub min_occurrences: usize,
}

impl Default for ContainsOptions {
    fn default() -> Self {
        ContainsOptions {
            ignore_case: false,
            min_occurrences: 1,
        }
    }
}

/// Whether `elem` occurs in `s` at least `min_occurrences` times (non-overlapping). An empty
/// `elem` counts once per UTF-16 code unit of `s`, as `s.split('')` does.
///
/// ```
/// use validatorjs_rs::{contains, ContainsOptions};
/// assert!(contains("foobar", "oo", &ContainsOptions::default()));
/// assert!(contains("FOObar", "oo", &ContainsOptions { ignore_case: true, ..Default::default() }));
/// assert!(!contains("foo", "o", &ContainsOptions { min_occurrences: 3, ..Default::default() }));
/// ```
pub fn contains(s: &str, elem: &str, options: &ContainsOptions) -> bool {
    let (s, elem) = if options.ignore_case {
        (s.to_lowercase(), elem.to_lowercase())
    } else {
        (s.to_string(), elem.to_string())
    };
    // `str.split(elem).length`: occurrences plus one, or the code units for an empty `elem`.
    let pieces = if elem.is_empty() {
        len16(&s)
    } else {
        s.matches(elem.as_str()).count() + 1
    };
    pieces > options.min_occurrences
}
