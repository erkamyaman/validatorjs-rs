//! Port of validator.js `src/lib/isSlug.js`.

use crate::js::re;

/// Whether `s` is a slug: lowercase letters and digits joined by single `-` or `_`.
///
/// ```
/// assert!(validatorjs_rs::is_slug("foo-bar_baz"));
/// assert!(!validatorjs_rs::is_slug("foo--bar"));
/// ```
pub fn is_slug(s: &str) -> bool {
    re!(r"^[a-z0-9](?!.*[-_]{2,})(?:[a-z0-9_-]*[a-z0-9])?$").test(s)
}
