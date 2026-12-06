use std::fmt;

/// What validator.js throws for an argument it cannot use. `Display` gives validator.js's own
/// message.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// A locale the validator has no rules for: `Invalid locale 'xx-XX'`.
    InvalidLocale(String),
    /// A country code `is_vat` has no rules for: `Invalid country code: 'XX'`.
    InvalidCountryCode(String),
    /// A card provider `is_credit_card` does not know: `foo is not a valid credit card provider.`
    InvalidCardProvider(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidLocale(l) => write!(f, "Invalid locale '{l}'"),
            Error::InvalidCountryCode(c) => write!(f, "Invalid country code: '{c}'"),
            Error::InvalidCardProvider(p) => write!(f, "{p} is not a valid credit card provider."),
        }
    }
}

impl std::error::Error for Error {}
