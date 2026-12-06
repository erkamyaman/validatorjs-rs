//! Port of validator.js `src/lib/unescape.js`.

use crate::js::re;

/// Reverses [`escape`](crate::escape). `&amp;` is replaced last, so `&amp;lt;` becomes `&lt;`,
/// not `<`.
///
/// ```
/// assert_eq!(validatorjs_rs::unescape("&lt;b&gt; &amp;lt;"), "<b> &lt;");
/// ```
pub fn unescape(s: &str) -> String {
    let s = re!(r"&quot;", "g").replace(s, true, "\"");
    let s = re!(r"&#x27;", "g").replace(&s, true, "'");
    let s = re!(r"&lt;", "g").replace(&s, true, "<");
    let s = re!(r"&gt;", "g").replace(&s, true, ">");
    let s = re!(r"&#x2F;", "g").replace(&s, true, "/");
    let s = re!(r"&#x5C;", "g").replace(&s, true, "\\");
    let s = re!(r"&#96;", "g").replace(&s, true, "`");
    re!(r"&amp;", "g").replace(&s, true, "&")
}
