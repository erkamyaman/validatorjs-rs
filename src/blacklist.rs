//! Port of validator.js `src/lib/blacklist.js`.

use crate::js::Re;

/// Removes every character of `s` that is in `chars`. `chars` is the inside of a JS regex
/// character class, so ranges and escapes work (`a-z`, `\x00-\x1F`, `\]`). `None` when it does
/// not make a valid class (JS throws a `SyntaxError`).
///
/// ```
/// use validatorjs_rs::blacklist;
/// assert_eq!(blacklist("foo[bar]", r"\[\]").as_deref(), Some("foobar"));
/// assert_eq!(blacklist("abc123", "a-z").as_deref(), Some("123"));
/// assert_eq!(blacklist("abc", r"\"), None);
/// ```
pub fn blacklist(s: &str, chars: &str) -> Option<String> {
    let re = Re::dynamic(&format!("[{chars}]+"), "g")?;
    Some(re.replace(s, true, ""))
}
