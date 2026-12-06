//! Port of validator.js `src/lib/escape.js`.

use crate::js::re;

/// Replaces `&`, `"`, `'`, `<`, `>`, `/`, `\` and `` ` `` with HTML entities.
///
/// ```
/// assert_eq!(validatorjs_rs::escape("<a href=\"/x\">&</a>"), "&lt;a href=&quot;&#x2F;x&quot;&gt;&amp;&lt;&#x2F;a&gt;");
/// ```
pub fn escape(s: &str) -> String {
    let s = re!(r"&", "g").replace(s, true, "&amp;");
    let s = re!(r#"""#, "g").replace(&s, true, "&quot;");
    let s = re!(r"'", "g").replace(&s, true, "&#x27;");
    let s = re!(r"<", "g").replace(&s, true, "&lt;");
    let s = re!(r">", "g").replace(&s, true, "&gt;");
    let s = re!(r"\/", "g").replace(&s, true, "&#x2F;");
    let s = re!(r"\\", "g").replace(&s, true, "&#x5C;");
    re!(r"`", "g").replace(&s, true, "&#96;")
}
