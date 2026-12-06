//! Port of validator.js `src/lib/isHSL.js`.

use crate::js::re;

/// Whether `s` is a CSS `hsl()` or `hsla()` color, comma or space separated. Runs of
/// whitespace are collapsed first.
///
/// ```
/// assert!(validatorjs_rs::is_hsl("hsl(360,0000000000100%,000000100%)"));
/// assert!(validatorjs_rs::is_hsl("hsla(120deg 100% 50% / 0.5)"));
/// assert!(!validatorjs_rs::is_hsl("hsl(120, 100%)"));
/// ```
pub fn is_hsl(s: &str) -> bool {
    let collapsed = re!(r"\s+", "g").replace(s, true, " ");
    let stripped = re!(r"\s?(hsla?\(|\)|,)\s?", "ig")
        .replace_with(&collapsed, true, |m| m[1].clone().unwrap_or_default());
    if stripped.contains(',') {
        re!(
            r"^hsla?\(((\+|\-)?([0-9]+(\.[0-9]+)?(e(\+|\-)?[0-9]+)?|\.[0-9]+(e(\+|\-)?[0-9]+)?))(deg|grad|rad|turn)?(,(\+|\-)?([0-9]+(\.[0-9]+)?(e(\+|\-)?[0-9]+)?|\.[0-9]+(e(\+|\-)?[0-9]+)?)%){2}(,((\+|\-)?([0-9]+(\.[0-9]+)?(e(\+|\-)?[0-9]+)?|\.[0-9]+(e(\+|\-)?[0-9]+)?)%?))?\)$",
            "i"
        )
        .test(&stripped)
    } else {
        re!(
            r"^hsla?\(((\+|\-)?([0-9]+(\.[0-9]+)?(e(\+|\-)?[0-9]+)?|\.[0-9]+(e(\+|\-)?[0-9]+)?))(deg|grad|rad|turn)?(\s(\+|\-)?([0-9]+(\.[0-9]+)?(e(\+|\-)?[0-9]+)?|\.[0-9]+(e(\+|\-)?[0-9]+)?)%){2}\s?(\/\s((\+|\-)?([0-9]+(\.[0-9]+)?(e(\+|\-)?[0-9]+)?|\.[0-9]+(e(\+|\-)?[0-9]+)?)%?)\s?)?\)$",
            "i"
        )
        .test(&stripped)
    }
}
