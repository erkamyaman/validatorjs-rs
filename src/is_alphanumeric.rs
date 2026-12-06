//! Port of validator.js `src/lib/isAlphanumeric.js`.

use crate::alpha::alphanumeric;
use crate::error::Error;
use crate::is_alpha::strip_ignored;

/// Options for [`is_alphanumeric`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AlphanumericOptions {
    /// Characters to remove from the string before checking it. Default: none.
    pub ignore: Option<String>,
}

/// Whether `s` holds only letters of the locale's alphabet and digits.
///
/// # Errors
///
/// [`Error::InvalidLocale`] for a locale not in [`ALPHANUMERIC_LOCALES`](crate::ALPHANUMERIC_LOCALES).
///
/// ```
/// use validatorjs_rs::{is_alphanumeric, AlphanumericOptions};
/// assert_eq!(is_alphanumeric("abc123", "en-US", &AlphanumericOptions::default()), Ok(true));
/// assert_eq!(is_alphanumeric("abc 123", "en-US", &AlphanumericOptions::default()), Ok(false));
/// let ignore = AlphanumericOptions { ignore: Some("@_- ".into()) };
/// assert_eq!(is_alphanumeric("foo_bar-1 2@", "en-US", &ignore), Ok(true));
/// ```
pub fn is_alphanumeric(
    s: &str,
    locale: &str,
    options: &AlphanumericOptions,
) -> Result<bool, Error> {
    let s = strip_ignored(s, options.ignore.as_deref());
    match alphanumeric(locale) {
        Some(re) => Ok(re.test(&s)),
        None => Err(Error::InvalidLocale(locale.to_string())),
    }
}
