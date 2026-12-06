//! Port of validator.js `src/lib/isWhitelisted.js`.

/// Whether every character of `s` appears in `chars` (compared by UTF-16 code unit, as
/// `chars.indexOf(str[i])` does). The empty string is whitelisted.
///
/// ```
/// use validatorjs_rs::is_whitelisted;
/// assert!(is_whitelisted("foo-bar", "abfor-"));
/// assert!(!is_whitelisted("foo bar", "abfor-"));
/// assert!(is_whitelisted("", ""));
/// ```
pub fn is_whitelisted(s: &str, chars: &str) -> bool {
    let allowed: Vec<u16> = chars.encode_utf16().collect();
    s.encode_utf16().all(|u| allowed.contains(&u))
}
