//! Port of validator.js `src/lib/isCreditCard.js`.

use crate::Error;
use crate::js::{Re, re};

/// Options for [`is_credit_card`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreditCardOptions {
    /// The card provider the number must belong to, any case: `amex`, `dinersclub`,
    /// `discover`, `jcb`, `mastercard`, `unionpay` or `visa`. Default: any of them.
    pub provider: Option<String>,
}

fn cards() -> [(&'static str, &'static Re); 7] {
    [
        ("amex", re!(r"^3[47][0-9]{13}$")),
        ("dinersclub", re!(r"^3(?:0[0-5]|[68][0-9])[0-9]{11}$")),
        ("discover", re!(r"^6(?:011|5[0-9][0-9])[0-9]{12,15}$")),
        ("jcb", re!(r"^(?:2131|1800|35\d{3})\d{11}$")),
        (
            "mastercard",
            re!(
                r"^5[1-5][0-9]{2}|(222[1-9]|22[3-9][0-9]|2[3-6][0-9]{2}|27[01][0-9]|2720)[0-9]{12}$"
            ),
        ),
        ("unionpay", re!(r"^(6[27][0-9]{14}|^(81[0-9]{14,17}))$")),
        ("visa", re!(r"^(?:4[0-9]{12})(?:[0-9]{3,6})?$")),
    ]
}

/// Whether `s` is a credit card number (spaces and hyphens allowed) of a known provider, or of
/// `options.provider`, that passes the Luhn check. An unknown provider is an error.
///
/// ```
/// use validatorjs_rs::{is_credit_card, CreditCardOptions};
/// assert_eq!(is_credit_card("4716-4612-3456-7895", &CreditCardOptions::default()), Ok(false));
/// assert_eq!(is_credit_card("375556917985515", &CreditCardOptions::default()), Ok(true));
/// let visa = CreditCardOptions { provider: Some("Visa".into()) };
/// assert_eq!(is_credit_card("375556917985515", &visa), Ok(false));
/// let bad = CreditCardOptions { provider: Some("Plorf".into()) };
/// assert!(is_credit_card("375556917985515", &bad).is_err());
/// ```
pub fn is_credit_card(s: &str, options: &CreditCardOptions) -> Result<bool, Error> {
    let sanitized = re!(r"[- ]+", "g").replace(s, true, "");
    let cards = cards();
    let known = match options.provider.as_deref().filter(|p| !p.is_empty()) {
        Some(provider) => {
            let lower = provider.to_lowercase();
            let Some((_, card)) = cards.iter().find(|(name, _)| *name == lower) else {
                return Err(Error::InvalidCardProvider(provider.to_string()));
            };
            card.test(&sanitized)
        }
        None => cards.iter().any(|(_, card)| card.test(&sanitized)),
    };
    Ok(known && crate::is_luhn_number(s))
}
