//! Port of validator.js `src/lib/isLength.js`.

use crate::js::{len16, re};

/// Options for [`is_length`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LengthOptions {
    /// The shortest length allowed. Default `0`.
    pub min: usize,
    /// The longest length allowed. Default: no limit.
    pub max: Option<usize>,
    /// When set, the length must also be one of these.
    pub discrete_lengths: Option<Vec<usize>>,
}

/// The length validator.js measures: UTF-16 code units, with a surrogate pair (an emoji) and a
/// character followed by a variation selector (U+FE0E, U+FE0F) each counted once.
pub(crate) fn validator_length(s: &str) -> usize {
    let presentation = re!(r"[^️︎][️︎]", "g");
    let pairs = re!(r"[\uD800-\uDBFF][\uDC00-\uDFFF]", "g");
    let count = |r: &crate::js::Re| {
        let units: Vec<u16> = s.encode_utf16().collect();
        let searchable = r.searchable(&units);
        let mut n = 0;
        let mut at = 0;
        while let Some(m) = r.find_in(&searchable, at) {
            n += 1;
            at = m.end.max(m.start + 1);
        }
        n
    };
    len16(s) - count(presentation) - count(pairs)
}

/// Whether the length of `s` is within the bounds. The length is counted in UTF-16 code units,
/// with a surrogate pair (an emoji) and a character followed by a variation selector (U+FE0E,
/// U+FE0F) each counted once.
///
/// ```
/// use validatorjs_rs::{is_length, LengthOptions};
/// let opts = LengthOptions { min: 2, max: Some(3), ..Default::default() };
/// assert!(is_length("abc", &opts));
/// assert!(is_length("a😀", &opts));
/// assert!(!is_length("abcd", &opts));
/// ```
pub fn is_length(s: &str, options: &LengthOptions) -> bool {
    let len = validator_length(s);
    let inside = len >= options.min && options.max.is_none_or(|max| len <= max);
    match &options.discrete_lengths {
        Some(lengths) if inside => lengths.contains(&len),
        _ => inside,
    }
}
