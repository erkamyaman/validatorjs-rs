//! Port of validator.js `src/lib/isHalfWidth.js`.

use crate::js::{Re, re};

pub(crate) fn half_width() -> &'static Re {
    re!(r"[ -~｡-ﾟﾠ-ￜ￨-￮0-9a-zA-Z]")
}

/// Whether `s` contains at least one half-width character (ASCII printables or the half-width
/// forms).
///
/// ```
/// assert!(validatorjs_rs::is_half_width("ｶﾀｶﾅ"));
/// assert!(!validatorjs_rs::is_half_width("ひらがな"));
/// ```
pub fn is_half_width(s: &str) -> bool {
    half_width().test(s)
}
