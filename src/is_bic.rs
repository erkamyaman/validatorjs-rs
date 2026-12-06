//! Port of validator.js `src/lib/isBIC.js`.

use crate::js::re;

/// The ISO 3166-1 alpha-2 country codes, as validator.js's `isISO31661Alpha2` lists them.
/// Whether `s` is a BIC (SWIFT code): bank, country and location codes, and an optional branch
/// code. The country code (any case) must be an ISO 3166-1 alpha-2 code or `XK`.
///
/// ```
/// use validatorjs_rs::is_bic;
/// assert!(is_bic("SBICKEN1345"));
/// assert!(is_bic("SBICKEN1"));
/// assert!(!is_bic("SBIZZZN1"));
/// ```
pub fn is_bic(s: &str) -> bool {
    if !re!(r"^[A-Za-z]{6}[A-Za-z0-9]{2}([A-Za-z0-9]{3})?$").test(s) {
        return false;
    }
    let country = s[4..6].to_ascii_uppercase();
    country == "XK" || crate::is_iso31661_alpha2::CODES.contains(&country.as_str())
}
