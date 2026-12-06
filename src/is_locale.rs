//! Port of validator.js `src/lib/isLocale.js`.

use crate::js::re;

/// Whether `s` is a BCP 47 language tag (RFC 5646), such as `en-US` or `zh-Hant-TW`. Like
/// validator.js, `_` is accepted as a delimiter too.
///
/// ```
/// assert!(validatorjs_rs::is_locale("en_US"));
/// assert!(validatorjs_rs::is_locale("zh-Hant-TW"));
/// assert!(!validatorjs_rs::is_locale("en-"));
/// ```
pub fn is_locale(s: &str) -> bool {
    re!(concat!(
        r"(^(x(-[A-Za-z0-9]{1,8})+)$)",
        r"|(^(((en-GB-oed)|(i-ami)|(i-bnn)|(i-default)|(i-enochian)|",
        r"(i-hak)|(i-klingon)|(i-lux)|(i-mingo)|(i-navajo)|(i-pwn)|(i-tao)|",
        r"(i-tay)|(i-tsu)|(sgn-BE-FR)|(sgn-BE-NL)|(sgn-CH-DE))",
        r"|((art-lojban)|(cel-gaulish)|(no-bok)|(no-nyn)|(zh-guoyu)|",
        r"(zh-hakka)|(zh-min)|(zh-min-nan)|(zh-xiang)))$)",
        r"|(^(([a-zA-Z]{2,3}(-([A-Za-z]{3}(-[A-Za-z]{3}){0,2}))?)|([a-zA-Z]{5,8}))",
        r"((-|_)([A-Za-z]{4}))?",
        r"((-|_)([A-Za-z]{2}|\d{3}))?",
        r"((-|_)([A-Za-z0-9]{5,8}|(\d[A-Z-a-z0-9]{3})))*",
        r"((-|_)((\d|[A-W]|[Y-Z]|[a-w]|[y-z])(-[A-Za-z0-9]{2,8})+))*",
        r"((-|_)(x(-[A-Za-z0-9]{1,8})+))?$)",
    ))
    .test(s)
}
