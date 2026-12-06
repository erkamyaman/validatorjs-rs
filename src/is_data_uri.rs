//! Port of validator.js `src/lib/isDataURI.js`.

use crate::js::{re, trim};

/// Whether `s` is a `data:` URI: an optional media type, `name=value` attributes, an optional
/// final `;base64`, then the data after a comma.
///
/// ```
/// assert!(validatorjs_rs::is_data_uri("data:text/plain;base64,SGVsbG8="));
/// assert!(validatorjs_rs::is_data_uri("data:,Hello%2C%20World!"));
/// assert!(!validatorjs_rs::is_data_uri("data:HelloWorld"));
/// ```
pub fn is_data_uri(s: &str) -> bool {
    let mut data = s.split(',');
    let Some(head) = data.next() else {
        return false;
    };
    let data: Vec<&str> = data.collect();
    if data.is_empty() {
        return false;
    }
    let attributes: Vec<&str> = trim(head).split(';').collect();
    let Some(media_type) = attributes[0].strip_prefix("data:") else {
        return false;
    };
    if !media_type.is_empty() && !re!(r"^[a-z]+\/[a-z0-9\-\+\._]+$", "i").test(media_type) {
        return false;
    }
    let attributes = &attributes[1..];
    for (i, attribute) in attributes.iter().enumerate() {
        let base64_last = i == attributes.len() - 1 && attribute.to_lowercase() == "base64";
        if !base64_last && !re!(r"^[a-z\-]+=[a-z0-9\-]+$", "i").test(attribute) {
            return false;
        }
    }
    data.iter()
        .all(|d| re!(r"^[a-z0-9!\$&'\(\)\*\+,;=\-\._~:@\/\?%\s]*$", "i").test(d))
}
