//! Port of validator.js `src/lib/isRgbColor.js`.

use crate::js::re;

/// Options for [`is_rgb_color`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbColorOptions {
    /// Allow whitespace inside the parentheses (`rgb( 1, 2, 3 )`). Default `false`.
    pub allow_spaces: bool,
    /// Allow percentages (`rgb(10%,20%,30%)`). Default `true`.
    pub include_percent_values: bool,
}

impl Default for RgbColorOptions {
    fn default() -> Self {
        RgbColorOptions {
            allow_spaces: false,
            include_percent_values: true,
        }
    }
}

/// Whether `s` is a CSS `rgb()` or `rgba()` color, with 0 to 255 channels or percentages.
///
/// ```
/// use validatorjs_rs::{is_rgb_color, RgbColorOptions};
/// assert!(is_rgb_color("rgba(255,255,255,0.5)", &RgbColorOptions::default()));
/// assert!(is_rgb_color("rgb(5%,5%,5%)", &RgbColorOptions::default()));
/// let spaced = RgbColorOptions { allow_spaces: true, ..Default::default() };
/// assert!(is_rgb_color("rgb( 255, 255, 255 )", &spaced));
/// assert!(!is_rgb_color("rgb( 255, 255, 255 )", &RgbColorOptions::default()));
/// ```
pub fn is_rgb_color(s: &str, options: &RgbColorOptions) -> bool {
    let stripped;
    let s = if options.allow_spaces {
        if !re!(r"^rgba?").test(s) {
            return false;
        }
        stripped = re!(r"\s", "g").replace(s, true, "");
        stripped.as_str()
    } else {
        s
    };
    let rgb = re!(
        r"^rgb\((([0-9]|[1-9][0-9]|1[0-9][0-9]|2[0-4][0-9]|25[0-5]),){2}([0-9]|[1-9][0-9]|1[0-9][0-9]|2[0-4][0-9]|25[0-5])\)$"
    );
    let rgba = re!(
        r"^rgba\((([0-9]|[1-9][0-9]|1[0-9][0-9]|2[0-4][0-9]|25[0-5]),){3}(0?\.\d\d?|1(\.0)?|0(\.0)?)\)$"
    );
    if rgb.test(s) || rgba.test(s) {
        return true;
    }
    options.include_percent_values
        && (re!(r"^rgb\((([0-9]%|[1-9][0-9]%|100%),){2}([0-9]%|[1-9][0-9]%|100%)\)$").test(s)
            || re!(r"^rgba\((([0-9]%|[1-9][0-9]%|100%),){3}(0?\.\d\d?|1(\.0)?|0(\.0)?)\)$").test(s))
}
