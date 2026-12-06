//! Port of validator.js `src/lib/isVariableWidth.js`.

use crate::is_full_width::full_width;
use crate::is_half_width::half_width;

/// Whether `s` mixes full-width and half-width characters.
///
/// ```
/// assert!(validatorjs_rs::is_variable_width("ひらがなabc"));
/// assert!(!validatorjs_rs::is_variable_width("abc"));
/// ```
pub fn is_variable_width(s: &str) -> bool {
    full_width().test(s) && half_width().test(s)
}
