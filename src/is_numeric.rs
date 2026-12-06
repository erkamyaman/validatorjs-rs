//! Port of validator.js `src/lib/isNumeric.js`.

use crate::js::{Re, re};

/// Options for [`is_numeric`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NumericOptions {
    /// Digits only: no sign, no decimal separator. Default `false`.
    pub no_symbols: bool,
    /// The locale whose decimal separator is allowed (`,` for `fr-FR`). Default `None`: `.`.
    pub locale: Option<String>,
}

/// Whether `s` is a number: an optional sign, digits, and an optional decimal part (the
/// separator of `locale`, `.` by default). With `no_symbols`, ASCII digits only.
///
/// An unknown locale behaves as in validator.js, where the separator is `undefined`: the
/// characters of the word `undefined` then act as separators.
///
/// ```
/// use validatorjs_rs::{is_numeric, NumericOptions};
/// assert!(is_numeric("-.5", &NumericOptions::default()));
/// assert!(!is_numeric("1,5", &NumericOptions::default()));
/// let fr = NumericOptions { locale: Some("fr-FR".into()), ..Default::default() };
/// assert!(is_numeric("1,5", &fr));
/// assert!(!is_numeric("+1", &NumericOptions { no_symbols: true, locale: None }));
/// ```
pub fn is_numeric(s: &str, options: &NumericOptions) -> bool {
    if options.no_symbols {
        return re!(r"^[0-9]+$").test(s);
    }
    let separator = match options.locale.as_deref() {
        Some(locale) if !locale.is_empty() => crate::alpha::decimal(locale).unwrap_or("undefined"),
        _ => ".",
    };
    Re::dynamic(&format!("^[+-]?([0-9]*[{separator}])?[0-9]+$"), "").is_some_and(|re| re.test(s))
}
