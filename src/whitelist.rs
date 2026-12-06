//! Port of validator.js `src/lib/whitelist.js`.

use crate::js::Re;

/// Keeps only the characters of `s` that are in `chars`. `chars` is the inside of a JS regex
/// character class, so ranges and escapes work (`a-z`, `\d`). `None` when it does not make a
/// valid class (JS throws a `SyntaxError`).
///
/// ```
/// use validatorjs_rs::whitelist;
/// assert_eq!(whitelist("abcdef", "abc").as_deref(), Some("abc"));
/// assert_eq!(whitelist("a1b2", r"\d").as_deref(), Some("12"));
/// ```
pub fn whitelist(s: &str, chars: &str) -> Option<String> {
    let re = Re::dynamic(&format!("[^{chars}]+"), "g")?;
    Some(re.replace(s, true, ""))
}
