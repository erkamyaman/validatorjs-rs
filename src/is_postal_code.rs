//! Port of validator.js `src/lib/isPostalCode.js`.

use crate::error::Error;
use crate::js::{Re, re};

/// The country codes [`is_postal_code`] knows, in validator.js's order.
pub const POSTAL_CODE_LOCALES: &[&str] = &[
    "AD", "AT", "AU", "AZ", "BA", "BD", "BE", "BG", "BR", "BY", "CA", "CH", "CN", "CO", "CZ", "DE",
    "DK", "DO", "DZ", "EE", "ES", "FI", "FR", "GB", "GR", "HR", "HT", "HU", "ID", "IE", "IL", "IN",
    "IR", "IS", "IT", "JP", "KE", "KR", "LI", "LT", "LU", "LV", "LK", "MC", "MG", "MX", "MT", "MY",
    "NL", "NO", "NP", "NZ", "PK", "PL", "PR", "PT", "RO", "RU", "SA", "SE", "SG", "SI", "SK", "TH",
    "TN", "TW", "UA", "US", "ZA", "ZM",
];

fn pattern(locale: &str) -> Option<&'static Re> {
    Some(match locale {
        "AD" => re!(r#"^AD\d{3}$"#, ""),
        "AT" | "AU" | "BE" | "BG" | "CH" | "DK" | "HU" | "LU" | "NO" | "NZ" | "SI" | "TN"
        | "ZA" => re!(r#"^\d{4}$"#, ""),
        "AZ" => re!(r#"^AZ\d{4}$"#, ""),
        "BA" => re!(r#"^([7-8]\d{4}$)"#, ""),
        "BD" => re!(r#"^([1-8][0-9]{3}|9[0-4][0-9]{2})$"#, ""),
        "BR" => re!(r#"^\d{5}-?\d{3}$"#, ""),
        "BY" => re!(r#"^2[1-4]\d{4}$"#, ""),
        "CA" => re!(
            r#"^[ABCEGHJKLMNPRSTVXY]\d[ABCEGHJ-NPRSTV-Z][\s\-]?\d[ABCEGHJ-NPRSTV-Z]\d$"#,
            "i"
        ),
        "CN" => re!(
            r#"^(0[1-7]|1[012356]|2[0-7]|3[0-6]|4[0-7]|5[1-7]|6[1-7]|7[1-5]|8[1345]|9[09])\d{4}$"#,
            ""
        ),
        "CO" => re!(
            r#"^(05|08|11|13|15|17|18|19|20|23|25|27|41|44|47|50|52|54|63|66|68|70|73|76|81|85|86|88|91|94|95|97|99)(\d{4})$"#,
            ""
        ),
        "CZ" | "GR" | "SK" => re!(r#"^\d{3}\s?\d{2}$"#, ""),
        "DE" | "DO" | "DZ" | "EE" | "FI" | "ID" | "IT" | "KE" | "LK" | "MX" | "MY" | "PK"
        | "SA" | "TH" | "UA" | "ZM" => re!(r#"^\d{5}$"#, ""),
        "ES" => re!(r#"^(5[0-2]{1}|[0-4]{1}\d{1})\d{3}$"#, ""),
        "FR" => re!(r#"^(?:(?:0[1-9]|[1-8]\d|9[0-5])\d{3}|97[1-46]\d{2})$"#, ""),
        "GB" => re!(r#"^(gir\s?0aa|[a-z]{1,2}\d[\da-z]?\s?(\d[a-z]{2})?)$"#, "i"),
        "HR" => re!(r#"^([1-5]\d{4}$)"#, ""),
        "HT" => re!(r#"^HT\d{4}$"#, ""),
        "IE" => re!(r#"^(?!.*(?:o))[A-Za-z]\d[\dw]\s\w{4}$"#, "i"),
        "IL" => re!(r#"^(\d{5}|\d{7})$"#, ""),
        "IN" => re!(
            r#"^((?!10|29|35|54|55|65|66|86|87|88|89)[1-9][0-9]{5})$"#,
            ""
        ),
        "IR" => re!(r#"^(?!(\d)\1{3})[13-9]{4}[1346-9][013-9]{5}$"#, ""),
        "IS" | "MG" => re!(r#"^\d{3}$"#, ""),
        "JP" => re!(r#"^\d{3}\-\d{4}$"#, ""),
        "KR" => re!(r#"^(\d{5}|\d{6})$"#, ""),
        "LI" => re!(r#"^(948[5-9]|949[0-7])$"#, ""),
        "LT" => re!(r#"^LT\-\d{5}$"#, ""),
        "LV" => re!(r#"^LV\-\d{4}$"#, ""),
        "MC" => re!(r#"^980\d{2}$"#, ""),
        "MT" => re!(r#"^[A-Za-z]{3}\s{0,1}\d{4}$"#, ""),
        "NL" => re!(r#"^[1-9]\d{3}\s?(?!sa|sd|ss)[a-z]{2}$"#, "i"),
        "NP" => re!(r#"^(10|21|22|32|33|34|44|45|56|57)\d{3}$|^(977)$"#, "i"),
        "PL" => re!(r#"^\d{2}\-\d{3}$"#, ""),
        "PR" => re!(r#"^00[679]\d{2}([ -]\d{4})?$"#, ""),
        "PT" => re!(r#"^\d{4}\-\d{3}?$"#, ""),
        "RO" | "RU" | "SG" => re!(r#"^\d{6}$"#, ""),
        "SE" => re!(r#"^[1-9]\d{2}\s?\d{2}$"#, ""),
        "TW" => re!(r#"^\d{3}(\d{2,3})?$"#, ""),
        "US" => re!(r#"^\d{5}(-\d{4})?$"#, ""),
        _ => return None,
    })
}

/// Whether `s` is a postal code of the country `locale` (an ISO 3166-1 alpha-2 code such as
/// `"US"`), or of any country for `"any"`.
///
/// # Errors
///
/// [`Error::InvalidLocale`] for a code not in [`POSTAL_CODE_LOCALES`] and not `"any"`.
///
/// ```
/// use validatorjs_rs::is_postal_code;
/// assert_eq!(is_postal_code("10001-1234", "US"), Ok(true));
/// assert_eq!(is_postal_code("SW1A 1AA", "GB"), Ok(true));
/// assert_eq!(is_postal_code("ABC", "any"), Ok(false));
/// assert!(is_postal_code("10001", "XX").is_err());
/// ```
pub fn is_postal_code(s: &str, locale: &str) -> Result<bool, Error> {
    if let Some(re) = pattern(locale) {
        return Ok(re.test(s));
    }
    if locale == "any" {
        return Ok(POSTAL_CODE_LOCALES
            .iter()
            .any(|l| pattern(l).is_some_and(|re| re.test(s))));
    }
    Err(Error::InvalidLocale(locale.to_string()))
}
