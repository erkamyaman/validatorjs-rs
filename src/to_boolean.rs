//! Port of validator.js `src/lib/toBoolean.js`.

use crate::js::re;

/// Converts `s` to a boolean. Strict: only `1` and `true` (any case) are `true`. Otherwise
/// everything is `true` except `0`, `false` (any case) and the empty string.
///
/// ```
/// use validatorjs_rs::to_boolean;
/// assert!(to_boolean("yes", false));
/// assert!(!to_boolean("FALSE", false));
/// assert!(!to_boolean("yes", true));
/// assert!(to_boolean("True", true));
/// ```
pub fn to_boolean(s: &str, strict: bool) -> bool {
    if strict {
        return s == "1" || re!(r"^true$", "i").test(s);
    }
    s != "0" && !re!(r"^false$", "i").test(s) && !s.is_empty()
}
