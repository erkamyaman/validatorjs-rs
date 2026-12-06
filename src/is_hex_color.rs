//! Port of validator.js `src/lib/isHexColor.js`.

use crate::js::re;

/// Options for [`is_hex_color`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HexColorOptions {
    /// Require the leading `#`. Default `false`.
    pub require_hashtag: bool,
}

/// Whether `s` is a hex color: 3, 4, 6 or 8 hex digits, with an optional `#`.
///
/// ```
/// use validatorjs_rs::{is_hex_color, HexColorOptions};
/// assert!(is_hex_color("#ff0034", &HexColorOptions::default()));
/// assert!(is_hex_color("fff", &HexColorOptions::default()));
/// assert!(!is_hex_color("fff", &HexColorOptions { require_hashtag: true }));
/// ```
pub fn is_hex_color(s: &str, options: &HexColorOptions) -> bool {
    if options.require_hashtag {
        re!(r"^#([0-9A-F]{3}|[0-9A-F]{4}|[0-9A-F]{6}|[0-9A-F]{8})$", "i").test(s)
    } else {
        re!(
            r"^#?([0-9A-F]{3}|[0-9A-F]{4}|[0-9A-F]{6}|[0-9A-F]{8})$",
            "i"
        )
        .test(s)
    }
}
