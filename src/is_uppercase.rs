//! Port of validator.js `src/lib/isUppercase.js`.

/// Whether `s` is unchanged by uppercasing (so a string without letters counts).
///
/// ```
/// assert!(validatorjs_rs::is_uppercase("ABC123"));
/// assert!(!validatorjs_rs::is_uppercase("AbC"));
/// ```
pub fn is_uppercase(s: &str) -> bool {
    s == s.to_uppercase()
}
