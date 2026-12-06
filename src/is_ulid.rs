//! Port of validator.js `src/lib/isULID.js`.

use crate::js::re;

/// Whether `s` is a ULID: 26 Crockford base32 characters, the first one `0` to `7`.
///
/// ```
/// assert!(validatorjs_rs::is_ulid("01HBGW8CWQ5Q6DTT7XP89VV4KT"));
/// assert!(!validatorjs_rs::is_ulid("81HBGW8CWQ5Q6DTT7XP89VV4KT"));
/// ```
pub fn is_ulid(s: &str) -> bool {
    re!(r"^[0-7][0-9A-HJKMNP-TV-Z]{25}$", "i").test(s)
}
