//! Port of validator.js `src/lib/isJWT.js`.

use crate::{Base64Options, is_base64};

/// Whether `s` looks like a JSON Web Token: three URL-safe Base64 parts separated by dots.
///
/// ```
/// assert!(validatorjs_rs::is_jwt("eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.c2lnbmF0dXJl"));
/// assert!(!validatorjs_rs::is_jwt("a.b"));
/// ```
pub fn is_jwt(s: &str) -> bool {
    let url_safe = Base64Options {
        url_safe: true,
        padding: false,
    };
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| is_base64(p, &url_safe))
}
