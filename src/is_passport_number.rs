//! Port of validator.js `src/lib/isPassportNumber.js`.

use crate::js::{Re, re};

/// The country codes [`is_passport_number`] knows, in validator.js's order.
pub const PASSPORT_NUMBER_LOCALES: &[&str] = &[
    "AM", "AR", "AT", "AU", "AZ", "BE", "BG", "BR", "BY", "CA", "CH", "CN", "CY", "CZ", "DE", "DK",
    "DZ", "EE", "ES", "FI", "FR", "GB", "GR", "HR", "HU", "IE", "IN", "ID", "IR", "IS", "IT", "JM",
    "JP", "KR", "KZ", "LI", "LT", "LU", "LV", "LY", "MT", "MZ", "MY", "MX", "NL", "NZ", "PH", "PK",
    "PL", "PT", "RO", "RU", "SE", "SL", "SK", "TH", "TR", "UA", "US", "ZA",
];

fn pattern(country_code: &str) -> Option<&'static Re> {
    Some(match country_code {
        "AM" | "BY" | "FI" | "GR" | "JP" | "PK" | "PL" => re!(r#"^[A-Z]{2}\d{7}$"#, ""),
        "AR" => re!(r#"^[A-Z]{3}\d{6}$"#, ""),
        "AT" | "AU" | "CH" => re!(r#"^[A-Z]\d{7}$"#, ""),
        "AZ" => re!(r#"^[A-Z]{1}\d{8}$"#, ""),
        "BE" | "BR" | "UA" => re!(r#"^[A-Z]{2}\d{6}$"#, ""),
        "BG" | "DK" | "DZ" | "GB" | "HR" | "RU" => re!(r#"^\d{9}$"#, ""),
        "CA" => re!(r#"^[A-Z]{2}\d{6}$|^[A-Z]\d{6}[A-Z]{2}$"#, ""),
        "CN" => re!(r#"^G\d{8}$|^E(?![IO])[A-Z0-9]\d{7}$"#, ""),
        "CY" => re!(r#"^[A-Z](\d{6}|\d{8})$"#, ""),
        "CZ" | "SE" => re!(r#"^\d{8}$"#, ""),
        "DE" => re!(r#"^[CFGHJKLMNPRTVWXYZ0-9]{9}$"#, ""),
        "EE" => re!(r#"^([A-Z]\d{7}|[A-Z]{2}\d{7})$"#, ""),
        "ES" => re!(r#"^[A-Z0-9]{2}([A-Z0-9]?)\d{6}$"#, ""),
        "FR" => re!(r#"^\d{2}[A-Z]{2}\d{5}$"#, ""),
        "HU" => re!(r#"^[A-Z]{2}(\d{6}|\d{7})$"#, ""),
        "IE" | "IT" | "LV" => re!(r#"^[A-Z0-9]{2}\d{7}$"#, ""),
        "IN" => re!(r#"^[A-Z]{1}-?\d{7}$"#, ""),
        "ID" => re!(r#"^[A-C]\d{7}$"#, ""),
        "IR" | "MX" | "TR" => re!(r#"^[A-Z]\d{8}$"#, ""),
        "IS" => re!(r#"^(A)\d{7}$"#, ""),
        "JM" => re!(r#"^[Aa]\d{7}$"#, ""),
        "KR" => re!(r#"^[MS]\d{8}$"#, ""),
        "KZ" => re!(r#"^[a-zA-Z]\d{7}$"#, ""),
        "LI" => re!(r#"^[a-zA-Z]\d{5}$"#, ""),
        "LT" | "LU" | "LY" => re!(r#"^[A-Z0-9]{8}$"#, ""),
        "MT" => re!(r#"^\d{7}$"#, ""),
        "MZ" => re!(r#"^([A-Z]{2}\d{7})|(\d{2}[A-Z]{2}\d{5})$"#, ""),
        "MY" => re!(r#"^[AHK]\d{8}$"#, ""),
        "NL" => re!(r#"^[A-Z]{2}[A-Z0-9]{6}\d$"#, ""),
        "NZ" => re!(
            r#"^([Ll]([Aa]|[Dd]|[Ff]|[Hh])|[Ee]([Aa]|[Pp])|[Nn])\d{6}$"#,
            ""
        ),
        "PH" => re!(r#"^([A-Z](\d{6}|\d{7}[A-Z]))|([A-Z]{2}(\d{6}|\d{7}))$"#, ""),
        "PT" => re!(r#"^[A-Z]\d{6}$"#, ""),
        "RO" => re!(r#"^\d{8,9}$"#, ""),
        "SL" => re!(r#"^(P)[A-Z]\d{7}$"#, ""),
        "SK" => re!(r#"^[0-9A-Z]\d{7}$"#, ""),
        "TH" => re!(r#"^[A-Z]{1,2}\d{6,7}$"#, ""),
        "US" => re!(r#"^\d{9}$|^[A-Z]\d{8}$"#, ""),
        "ZA" => re!(r#"^[TAMD]\d{8}$"#, ""),
        _ => return None,
    })
}

/// Whether `s` is a passport number of the country `country_code` (an ISO 3166-1 alpha-2 code
/// in capitals, such as `"US"`). Whitespace is removed and letters are uppercased first. An
/// unknown code gives `false`.
///
/// ```
/// use validatorjs_rs::is_passport_number;
/// assert!(is_passport_number("AB 0123456", "FI"));
/// assert!(is_passport_number("ab0123456", "FI"));
/// assert!(!is_passport_number("AB0123456", "XX"));
/// ```
pub fn is_passport_number(s: &str, country_code: &str) -> bool {
    let normalized = re!(r"\s", "g").replace(s, true, "").to_uppercase();
    pattern(country_code).is_some_and(|re| re.test(&normalized))
}
