//! Port of validator.js `src/lib/isMailtoURI.js`.

use crate::{EmailOptions, is_email, trim};

/// The `cc` and `bcc` values of a mailto query, `None` when a key is unknown or repeated or
/// there are more than four parameters.
fn parse_query(query: &str) -> Option<(String, String)> {
    let params: Vec<&str> = query.split('&').collect();
    if params.len() > 4 {
        return None;
    }
    let mut allowed = vec!["subject", "body", "cc", "bcc"];
    let (mut cc, mut bcc) = (String::new(), String::new());
    for q in params {
        let mut kv = q.split('=');
        let key = kv.next().unwrap_or_default();
        let value = kv.next().unwrap_or_default();
        if !key.is_empty() && !allowed.contains(&key) {
            return None;
        }
        if !value.is_empty() {
            match key {
                "cc" => cc = value.to_string(),
                "bcc" => bcc = value.to_string(),
                _ => {}
            }
        }
        allowed.retain(|k| *k != key);
    }
    Some((cc, bcc))
}

/// Whether `s` is a `mailto:` URI whose recipients (the address list and any `cc` and `bcc`)
/// are emails under `options`, with at most the `subject`, `body`, `cc` and `bcc` parameters,
/// each once.
///
/// ```
/// use validatorjs_rs::{is_mailto_uri, EmailOptions};
/// let opts = EmailOptions::default();
/// assert!(is_mailto_uri("mailto:a@example.com?cc=b@example.com&subject=hi", &opts));
/// assert!(is_mailto_uri("mailto:", &opts));
/// assert!(!is_mailto_uri("mailto:a@example.com?foo=bar", &opts));
/// ```
pub fn is_mailto_uri(s: &str, options: &EmailOptions) -> bool {
    let Some(rest) = s.strip_prefix("mailto:") else {
        return false;
    };
    let mut split = rest.split('?');
    let to = split.next().unwrap_or_default();
    let query = split.next().unwrap_or_default();
    if to.is_empty() && query.is_empty() {
        return true;
    }
    let Some((cc, bcc)) = parse_query(query) else {
        return false;
    };
    format!("{to},{cc},{bcc}").split(',').all(|email| {
        let email = trim(email, Some(" "));
        email.is_empty() || is_email(&email, options)
    })
}
