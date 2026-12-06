//! Port of validator.js `src/lib/equals.js`.

/// Whether `s` is exactly `comparison`.
///
/// ```
/// assert!(validatorjs_rs::equals("abc", "abc"));
/// assert!(!validatorjs_rs::equals("abc", "Abc"));
/// ```
pub fn equals(s: &str, comparison: &str) -> bool {
    s == comparison
}
