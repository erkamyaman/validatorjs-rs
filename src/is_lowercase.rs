//! Port of validator.js `src/lib/isLowercase.js`.

/// Whether `s` is unchanged by lowercasing (so a string without letters counts).
///
/// ```
/// assert!(validatorjs_rs::is_lowercase("abc123"));
/// assert!(!validatorjs_rs::is_lowercase("aBc"));
/// ```
pub fn is_lowercase(s: &str) -> bool {
    s == s.to_lowercase()
}
