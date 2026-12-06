//! Port of validator.js `src/lib/isFullWidth.js`.

use crate::js::{Re, re};

pub(crate) fn full_width() -> &'static Re {
    re!(r"[^ -~｡-ﾟﾠ-ￜ￨-￮0-9a-zA-Z]")
}

/// Whether `s` contains at least one full-width character (anything outside ASCII printables
/// and the half-width forms).
///
/// ```
/// assert!(validatorjs_rs::is_full_width("ひらがな"));
/// assert!(!validatorjs_rs::is_full_width("abc"));
/// ```
pub fn is_full_width(s: &str) -> bool {
    full_width().test(s)
}
