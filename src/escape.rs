//! Port of validator.js `src/lib/escape.js`.

/// Replaces `&`, `"`, `'`, `<`, `>`, `/`, `\` and `` ` `` with HTML entities.
///
/// ```
/// assert_eq!(validatorjs_rs::escape("<a href=\"/x\">&</a>"), "&lt;a href=&quot;&#x2F;x&quot;&gt;&amp;&lt;&#x2F;a&gt;");
/// ```
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + s.len() / 4);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '/' => out.push_str("&#x2F;"),
            '\\' => out.push_str("&#x5C;"),
            '`' => out.push_str("&#96;"),
            _ => out.push(c),
        }
    }
    out
}
