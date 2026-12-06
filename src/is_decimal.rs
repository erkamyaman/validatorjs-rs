//! Port of validator.js `src/lib/isDecimal.js`.

use crate::alpha::decimal;
use crate::error::Error;
use crate::js::{Re, re};

/// Options for [`is_decimal`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecimalOptions {
    /// Require the decimal part. Default `false`.
    pub force_decimal: bool,
    /// How many digits the decimal part may have, as a regex quantifier body (`"2"`, `"1,3"`).
    /// Default `"1,"` (one or more).
    pub decimal_digits: String,
    /// The locale whose decimal separator is used, one of [`FLOAT_LOCALES`](crate::FLOAT_LOCALES).
    /// Default `"en-US"`.
    pub locale: String,
}

impl Default for DecimalOptions {
    fn default() -> Self {
        DecimalOptions {
            force_decimal: false,
            decimal_digits: "1,".into(),
            locale: "en-US".into(),
        }
    }
}

/// Whether `s` is a decimal number: an optional sign, digits, and a decimal part with the
/// locale's separator.
///
/// # Errors
///
/// [`Error::InvalidLocale`] for a locale not in [`FLOAT_LOCALES`](crate::FLOAT_LOCALES).
///
/// ```
/// use validatorjs_rs::{is_decimal, DecimalOptions};
/// assert_eq!(is_decimal("-0.25", &DecimalOptions::default()), Ok(true));
/// assert_eq!(is_decimal("12", &DecimalOptions::default()), Ok(true));
/// let opts = DecimalOptions { force_decimal: true, decimal_digits: "2".into(), ..Default::default() };
/// assert_eq!(is_decimal("12", &opts), Ok(false));
/// assert_eq!(is_decimal("12.50", &opts), Ok(true));
/// let de = DecimalOptions { locale: "de-DE".into(), ..Default::default() };
/// assert_eq!(is_decimal("12,5", &de), Ok(true));
/// ```
pub fn is_decimal(s: &str, options: &DecimalOptions) -> Result<bool, Error> {
    let Some(separator) = decimal(&options.locale) else {
        return Err(Error::InvalidLocale(options.locale.clone()));
    };
    if matches!(re!(r" ", "g").replace(s, true, "").as_str(), "" | "-" | "+") {
        return Ok(false);
    }
    let pattern = format!(
        r"^[-+]?([0-9]+)?(\{separator}[0-9]{{{}}}){}$",
        options.decimal_digits,
        if options.force_decimal { "" } else { "?" },
    );
    Ok(Re::dynamic(&pattern, "").is_some_and(|re| re.test(s)))
}
