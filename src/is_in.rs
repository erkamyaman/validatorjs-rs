//! Port of validator.js `src/lib/isIn.js`.

/// What [`is_in`] looks `s` up in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InOptions {
    /// `s` must equal one of these (validator.js's array form, or an object's own keys).
    OneOf(Vec<String>),
    /// `s` must be a substring of this (validator.js's string form, `options.indexOf(str)`).
    SubstringOf(String),
}

impl Default for InOptions {
    fn default() -> Self {
        InOptions::OneOf(Vec::new())
    }
}

/// Whether `s` is one of the allowed values, or a substring of the allowed string.
///
/// ```
/// use validatorjs_rs::{is_in, InOptions};
/// let values = InOptions::OneOf(vec!["foo".into(), "bar".into()]);
/// assert!(is_in("foo", &values));
/// assert!(!is_in("fo", &values));
/// assert!(is_in("oob", &InOptions::SubstringOf("foobar".into())));
/// ```
pub fn is_in(s: &str, options: &InOptions) -> bool {
    match options {
        InOptions::OneOf(values) => values.iter().any(|v| v == s),
        InOptions::SubstringOf(text) => !text.is_empty() && text.contains(s),
    }
}
