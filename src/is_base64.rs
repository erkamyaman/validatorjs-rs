//! Port of validator.js `src/lib/isBase64.js`.

use crate::js::{len16, re};

/// Options for [`is_base64`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Base64Options {
    /// Use the URL-safe alphabet (`-` and `_` in place of `+` and `/`). Default `false`.
    pub url_safe: bool,
    /// Require `=` padding to a multiple of 4 characters. Default `true` (validator.js makes it
    /// `!url_safe` when left out).
    pub padding: bool,
}

impl Default for Base64Options {
    fn default() -> Self {
        Base64Options {
            url_safe: false,
            padding: true,
        }
    }
}

/// Whether `s` is Base64. The empty string counts.
///
/// ```
/// use validatorjs_rs::{is_base64, Base64Options};
/// assert!(is_base64("Zm9vYmFy", &Base64Options::default()));
/// assert!(!is_base64("Zm9vYmE", &Base64Options::default()));
/// let url = Base64Options { url_safe: true, padding: false };
/// assert!(is_base64("Zm9vYmE_-w", &url));
/// ```
pub fn is_base64(s: &str, options: &Base64Options) -> bool {
    if s.is_empty() {
        return true;
    }
    if options.padding && !len16(s).is_multiple_of(4) {
        return false;
    }
    let regex = match (options.url_safe, options.padding) {
        (true, true) => re!(r"^[A-Za-z0-9_-]+={0,2}$"),
        (true, false) => re!(r"^[A-Za-z0-9_-]+$"),
        (false, true) => re!(r"^[A-Za-z0-9+/]+={0,2}$"),
        (false, false) => re!(r"^[A-Za-z0-9+/]+$"),
    };
    regex.test(s)
}
