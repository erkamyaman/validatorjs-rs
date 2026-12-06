use crate::*;

/// The adapter's `locales(name)`: a copy of one of validator.js's exported locale lists.
pub fn locales(name: String) -> Result<Vec<String>, String> {
    let list: &[&str] = match name.as_str() {
        "isAlphaLocales" => validatorjs_rs::ALPHA_LOCALES,
        "isAlphanumericLocales" => validatorjs_rs::ALPHANUMERIC_LOCALES,
        "passportNumberLocales" => validatorjs_rs::PASSPORT_NUMBER_LOCALES,
        "isFloatLocales" => validatorjs_rs::FLOAT_LOCALES,
        "isMobilePhoneLocales" => validatorjs_rs::MOBILE_PHONE_LOCALES,
        "isPostalCodeLocales" => validatorjs_rs::POSTAL_CODE_LOCALES,
        "ibanLocales" => validatorjs_rs::IBAN_LOCALES,
        _ => return Err(type_error(format!("unknown locale list {name}"))),
    };
    Ok(list.iter().map(|l| l.to_string()).collect())
}
