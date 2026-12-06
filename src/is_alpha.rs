//! Port of validator.js `src/lib/isAlpha.js`.

use std::borrow::Cow;

use crate::alpha::alpha;
use crate::error::Error;
use crate::js::{Re, re};

/// Options for [`is_alpha`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AlphaOptions {
    /// Characters to remove from the string before checking it. Default: none.
    pub ignore: Option<String>,
}

/// Removes every character of `ignore` from `s`, as validator.js does by building a character
/// class from it.
pub(crate) fn strip_ignored<'a>(s: &'a str, ignore: Option<&str>) -> Cow<'a, str> {
    let Some(ignore) = ignore.filter(|i| !i.is_empty()) else {
        return Cow::Borrowed(s);
    };
    // The escape list holds `\\s`, so an `s` becomes `\s` in the class and ignores whitespace.
    let escaped = re!(r"[-[\]{}()*+?.,\\^$|#\\s]", "g").replace_with(ignore, true, |m| {
        format!("\\{}", m[0].as_deref().unwrap_or_default())
    });
    match Re::dynamic(&format!("[{escaped}]"), "g") {
        Some(class) => Cow::Owned(class.replace(s, true, "")),
        None => Cow::Borrowed(s),
    }
}

/// Whether `s` holds only letters of the locale's alphabet (`en-US` is A to Z, either case).
///
/// # Errors
///
/// [`Error::InvalidLocale`] for a locale not in [`ALPHA_LOCALES`](crate::ALPHA_LOCALES).
///
/// ```
/// use validatorjs_rs::{is_alpha, AlphaOptions};
/// assert_eq!(is_alpha("abc", "en-US", &AlphaOptions::default()), Ok(true));
/// assert_eq!(is_alpha("Ärger", "de-DE", &AlphaOptions::default()), Ok(true));
/// let ignore = AlphaOptions { ignore: Some(" -".into()) };
/// assert_eq!(is_alpha("en-US with spaces", "en-US", &ignore), Ok(true));
/// assert!(is_alpha("abc", "xx-XX", &AlphaOptions::default()).is_err());
/// ```
pub fn is_alpha(s: &str, locale: &str, options: &AlphaOptions) -> Result<bool, Error> {
    let s = strip_ignored(s, options.ignore.as_deref());
    match alpha(locale) {
        Some(re) => Ok(re.test(&s)),
        None => Err(Error::InvalidLocale(locale.to_string())),
    }
}
