//! Port of validator.js `src/lib/isMagnetURI.js`.

use crate::js::re;

/// Whether `s` is a magnet URI with an `xt` parameter of a known hash type.
///
/// ```
/// assert!(validatorjs_rs::is_magnet_uri(
///     "magnet:?xt=urn:btih:06E2A9683BF4DA92C73A661AC56F0ECC9C63C5B4&dn=x"
/// ));
/// assert!(!validatorjs_rs::is_magnet_uri("magnet:?xt=urn:btih:abc"));
/// ```
pub fn is_magnet_uri(s: &str) -> bool {
    if !s.starts_with("magnet:?") {
        return false;
    }
    re!(
        r"(?:^magnet:\?|[^?&]&)xt(?:\.1)?=urn:(?:(?:aich|bitprint|btih|ed2k|ed2khash|kzhash|md5|sha1|tree:tiger):[a-z0-9]{32}(?:[a-z0-9]{8})?|btmh:1220[a-z0-9]{64})(?:$|&)",
        "i"
    )
    .test(s)
}
