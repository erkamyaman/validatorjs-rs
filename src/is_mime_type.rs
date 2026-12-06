//! Port of validator.js `src/lib/isMimeType.js`.

use crate::js::re;

/// Whether `s` is a MIME type (`image/png`, `text/html; charset=utf-8`,
/// `multipart/form-data; boundary=x`). Only the format is checked, not the IANA registry.
///
/// ```
/// assert!(validatorjs_rs::is_mime_type("application/json"));
/// assert!(validatorjs_rs::is_mime_type("text/plain; charset=utf-8"));
/// assert!(!validatorjs_rs::is_mime_type("application"));
/// ```
pub fn is_mime_type(s: &str) -> bool {
    re!(
        r"^(application|audio|font|image|message|model|multipart|text|video)\/[a-zA-Z0-9\.\-\+_]{1,100}$",
        "i"
    )
    .test(s)
        || re!(
            r#"^text\/[a-zA-Z0-9\.\-\+]{1,100};\s?charset=("[a-zA-Z0-9\.\-\+\s]{0,70}"|[a-zA-Z0-9\.\-\+]{0,70})(\s?\([a-zA-Z0-9\.\-\+\s]{1,20}\))?$"#,
            "i"
        )
        .test(s)
        || re!(
            r#"^multipart\/[a-zA-Z0-9\.\-\+]{1,100}(;\s?(boundary|charset)=("[a-zA-Z0-9\.\-\+\s]{0,70}"|[a-zA-Z0-9\.\-\+]{0,70})(\s?\([a-zA-Z0-9\.\-\+\s]{1,20}\))?){0,2}$"#,
            "i"
        )
        .test(s)
}
