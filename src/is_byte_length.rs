//! Port of validator.js `src/lib/isByteLength.js`.

/// Options for [`is_byte_length`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ByteLengthOptions {
    /// The fewest bytes allowed. Default `0`.
    pub min: usize,
    /// The most bytes allowed. Default: no limit.
    pub max: Option<usize>,
}

/// Whether the UTF-8 length of `s` in bytes is within the bounds.
///
/// ```
/// use validatorjs_rs::{is_byte_length, ByteLengthOptions};
/// let opts = ByteLengthOptions { min: 2, max: Some(3) };
/// assert!(is_byte_length("abc", &opts));
/// assert!(is_byte_length("ü", &opts));
/// assert!(!is_byte_length("abcd", &opts));
/// ```
pub fn is_byte_length(s: &str, options: &ByteLengthOptions) -> bool {
    let len = s.len();
    len >= options.min && options.max.is_none_or(|max| len <= max)
}
