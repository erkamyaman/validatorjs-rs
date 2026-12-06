//! JS bindings for `src/verify/adapter.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `toDate`.
#[napi(js_name = "toDate")]
pub fn to_date(date: String) -> napi::Result<Option<f64>> {
    run(move || {
        let date = crate::js::from_json(&date)?;
        let out = port::to_date(date)?;
        Ok(out)
    })
}

/// `toFloat`.
#[napi(js_name = "toFloat")]
pub fn to_float(str: String) -> napi::Result<f64> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::to_float(str)?;
        Ok(out)
    })
}

/// `toInt`.
#[napi(js_name = "toInt")]
pub fn to_int(str: String, radix: String) -> napi::Result<f64> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let radix = crate::js::from_json(&radix)?;
        let out = port::to_int(str, radix)?;
        Ok(out)
    })
}

/// `toBoolean`.
#[napi(js_name = "toBoolean")]
pub fn to_boolean(str: String, strict: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let strict = crate::js::from_json(&strict)?;
        let out = port::to_boolean(str, strict)?;
        Ok(out)
    })
}

/// `equals`.
#[napi(js_name = "equals")]
pub fn equals(str: String, comparison: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let comparison = crate::js::from_json(&comparison)?;
        let out = port::equals(str, comparison)?;
        Ok(out)
    })
}

/// `contains`.
#[napi(js_name = "contains")]
pub fn contains(str: String, elem: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let elem = crate::js::from_json(&elem)?;
        let options = crate::js::from_json(&options)?;
        let out = port::contains(str, elem, options)?;
        Ok(out)
    })
}

/// `matches`.
#[napi(js_name = "matches")]
pub fn matches(str: String, pattern: String, modifiers: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let pattern = crate::js::from_json(&pattern)?;
        let modifiers = crate::js::from_json(&modifiers)?;
        let out = port::matches(str, pattern, modifiers)?;
        Ok(out)
    })
}

/// `isEmail`.
#[napi(js_name = "isEmail")]
pub fn is_email(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_email(str, options)?;
        Ok(out)
    })
}

/// `isURL`.
#[napi(js_name = "isURL")]
pub fn is_url(url: String, options: String) -> napi::Result<bool> {
    run(move || {
        let url = crate::js::from_json(&url)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_url(url, options)?;
        Ok(out)
    })
}

/// `isMACAddress`.
#[napi(js_name = "isMACAddress")]
pub fn is_mac_address(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_mac_address(str, options)?;
        Ok(out)
    })
}

/// `isIP`.
#[napi(js_name = "isIP")]
pub fn is_ip(ip_address: String, options: String) -> napi::Result<bool> {
    run(move || {
        let ip_address = crate::js::from_json(&ip_address)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_ip(ip_address, options)?;
        Ok(out)
    })
}

/// `isIPRange`.
#[napi(js_name = "isIPRange")]
pub fn is_ip_range(str: String, version: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let version = crate::js::from_json(&version)?;
        let out = port::is_ip_range(str, version)?;
        Ok(out)
    })
}

/// `isFQDN`.
#[napi(js_name = "isFQDN")]
pub fn is_fqdn(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_fqdn(str, options)?;
        Ok(out)
    })
}

/// `isBoolean`.
#[napi(js_name = "isBoolean")]
pub fn is_boolean(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_boolean(str, options)?;
        Ok(out)
    })
}

/// `isIBAN`.
#[napi(js_name = "isIBAN")]
pub fn is_iban(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_iban(str, options)?;
        Ok(out)
    })
}

/// `isBIC`.
#[napi(js_name = "isBIC")]
pub fn is_bic(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_bic(str)?;
        Ok(out)
    })
}

/// `isAbaRouting`.
#[napi(js_name = "isAbaRouting")]
pub fn is_aba_routing(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_aba_routing(str)?;
        Ok(out)
    })
}

/// `isAlpha`.
#[napi(js_name = "isAlpha")]
pub fn is_alpha(str: String, locale: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let locale = crate::js::from_json(&locale)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_alpha(str, locale, options)?;
        Ok(out)
    })
}

/// `isAlphanumeric`.
#[napi(js_name = "isAlphanumeric")]
pub fn is_alphanumeric(str: String, locale: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let locale = crate::js::from_json(&locale)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_alphanumeric(str, locale, options)?;
        Ok(out)
    })
}

/// `isNumeric`.
#[napi(js_name = "isNumeric")]
pub fn is_numeric(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_numeric(str, options)?;
        Ok(out)
    })
}

/// `isPassportNumber`.
#[napi(js_name = "isPassportNumber")]
pub fn is_passport_number(str: String, country_code: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let country_code = crate::js::from_json(&country_code)?;
        let out = port::is_passport_number(str, country_code)?;
        Ok(out)
    })
}

/// `isPort`.
#[napi(js_name = "isPort")]
pub fn is_port(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_port(str)?;
        Ok(out)
    })
}

/// `isLowercase`.
#[napi(js_name = "isLowercase")]
pub fn is_lowercase(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_lowercase(str)?;
        Ok(out)
    })
}

/// `isUppercase`.
#[napi(js_name = "isUppercase")]
pub fn is_uppercase(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_uppercase(str)?;
        Ok(out)
    })
}

/// `isAscii`.
#[napi(js_name = "isAscii")]
pub fn is_ascii(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_ascii(str)?;
        Ok(out)
    })
}

/// `isFullWidth`.
#[napi(js_name = "isFullWidth")]
pub fn is_full_width(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_full_width(str)?;
        Ok(out)
    })
}

/// `isHalfWidth`.
#[napi(js_name = "isHalfWidth")]
pub fn is_half_width(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_half_width(str)?;
        Ok(out)
    })
}

/// `isVariableWidth`.
#[napi(js_name = "isVariableWidth")]
pub fn is_variable_width(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_variable_width(str)?;
        Ok(out)
    })
}

/// `isMultibyte`.
#[napi(js_name = "isMultibyte")]
pub fn is_multibyte(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_multibyte(str)?;
        Ok(out)
    })
}

/// `isSemVer`.
#[napi(js_name = "isSemVer")]
pub fn is_sem_ver(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_sem_ver(str)?;
        Ok(out)
    })
}

/// `isSurrogatePair`.
#[napi(js_name = "isSurrogatePair")]
pub fn is_surrogate_pair(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_surrogate_pair(str)?;
        Ok(out)
    })
}

/// `isInt`.
#[napi(js_name = "isInt")]
pub fn is_int(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_int(str, options)?;
        Ok(out)
    })
}

/// `isIMEI`.
#[napi(js_name = "isIMEI")]
pub fn is_imei(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_imei(str, options)?;
        Ok(out)
    })
}

/// `isFloat`.
#[napi(js_name = "isFloat")]
pub fn is_float(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_float(str, options)?;
        Ok(out)
    })
}

/// `isDecimal`.
#[napi(js_name = "isDecimal")]
pub fn is_decimal(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_decimal(str, options)?;
        Ok(out)
    })
}

/// `isHexadecimal`.
#[napi(js_name = "isHexadecimal")]
pub fn is_hexadecimal(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_hexadecimal(str)?;
        Ok(out)
    })
}

/// `isOctal`.
#[napi(js_name = "isOctal")]
pub fn is_octal(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_octal(str)?;
        Ok(out)
    })
}

/// `isDivisibleBy`.
#[napi(js_name = "isDivisibleBy")]
pub fn is_divisible_by(str: String, num: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let num = crate::js::from_json(&num)?;
        let out = port::is_divisible_by(str, num)?;
        Ok(out)
    })
}

/// `isHexColor`.
#[napi(js_name = "isHexColor")]
pub fn is_hex_color(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_hex_color(str, options)?;
        Ok(out)
    })
}

/// `isRgbColor`.
#[napi(js_name = "isRgbColor")]
pub fn is_rgb_color(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_rgb_color(str, options)?;
        Ok(out)
    })
}

/// `isHSL`.
#[napi(js_name = "isHSL")]
pub fn is_hsl(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_hsl(str)?;
        Ok(out)
    })
}

/// `isISRC`.
#[napi(js_name = "isISRC")]
pub fn is_isrc(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_isrc(str)?;
        Ok(out)
    })
}

/// `isMD5`.
#[napi(js_name = "isMD5")]
pub fn is_md5(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_md5(str)?;
        Ok(out)
    })
}

/// `isHash`.
#[napi(js_name = "isHash")]
pub fn is_hash(str: String, algorithm: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let algorithm = crate::js::from_json(&algorithm)?;
        let out = port::is_hash(str, algorithm)?;
        Ok(out)
    })
}

/// `isJWT`.
#[napi(js_name = "isJWT")]
pub fn is_jwt(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_jwt(str)?;
        Ok(out)
    })
}

/// `isJSON`.
#[napi(js_name = "isJSON")]
pub fn is_json(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_json(str, options)?;
        Ok(out)
    })
}

/// `isEmpty`.
#[napi(js_name = "isEmpty")]
pub fn is_empty(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_empty(str, options)?;
        Ok(out)
    })
}

/// `isLength`.
#[napi(js_name = "isLength")]
pub fn is_length(str: String, options: String, max: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let max = crate::js::from_json(&max)?;
        let out = port::is_length(str, options, max)?;
        Ok(out)
    })
}

/// `isLocale`.
#[napi(js_name = "isLocale")]
pub fn is_locale(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_locale(str)?;
        Ok(out)
    })
}

/// `isByteLength`.
#[napi(js_name = "isByteLength")]
pub fn is_byte_length(str: String, options: String, max: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let max = crate::js::from_json(&max)?;
        let out = port::is_byte_length(str, options, max)?;
        Ok(out)
    })
}

/// `isULID`.
#[napi(js_name = "isULID")]
pub fn is_ulid(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_ulid(str)?;
        Ok(out)
    })
}

/// `isUUID`.
#[napi(js_name = "isUUID")]
pub fn is_uuid(str: String, version: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let version = crate::js::from_json(&version)?;
        let out = port::is_uuid(str, version)?;
        Ok(out)
    })
}

/// `isMongoId`.
#[napi(js_name = "isMongoId")]
pub fn is_mongo_id(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_mongo_id(str)?;
        Ok(out)
    })
}

/// `isAfter`.
#[napi(js_name = "isAfter")]
pub fn is_after(date: String, options: String) -> napi::Result<bool> {
    run(move || {
        let date = crate::js::from_json(&date)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_after(date, options)?;
        Ok(out)
    })
}

/// `isBefore`.
#[napi(js_name = "isBefore")]
pub fn is_before(date: String, options: String) -> napi::Result<bool> {
    run(move || {
        let date = crate::js::from_json(&date)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_before(date, options)?;
        Ok(out)
    })
}

/// `isIn`.
#[napi(js_name = "isIn")]
pub fn is_in(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_in(str, options)?;
        Ok(out)
    })
}

/// `isLuhnNumber`.
#[napi(js_name = "isLuhnNumber")]
pub fn is_luhn_number(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_luhn_number(str)?;
        Ok(out)
    })
}

/// `isCreditCard`.
#[napi(js_name = "isCreditCard")]
pub fn is_credit_card(card: String, options: String) -> napi::Result<bool> {
    run(move || {
        let card = crate::js::from_json(&card)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_credit_card(card, options)?;
        Ok(out)
    })
}

/// `isIdentityCard`.
#[napi(js_name = "isIdentityCard")]
pub fn is_identity_card(str: String, locale: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let locale = crate::js::from_json(&locale)?;
        let out = port::is_identity_card(str, locale)?;
        Ok(out)
    })
}

/// `isEAN`.
#[napi(js_name = "isEAN")]
pub fn is_ean(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_ean(str)?;
        Ok(out)
    })
}

/// `isISIN`.
#[napi(js_name = "isISIN")]
pub fn is_isin(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_isin(str)?;
        Ok(out)
    })
}

/// `isISBN`.
#[napi(js_name = "isISBN")]
pub fn is_isbn(isbn: String, options: String) -> napi::Result<bool> {
    run(move || {
        let isbn = crate::js::from_json(&isbn)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_isbn(isbn, options)?;
        Ok(out)
    })
}

/// `isISSN`.
#[napi(js_name = "isISSN")]
pub fn is_issn(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_issn(str, options)?;
        Ok(out)
    })
}

/// `isMobilePhone`.
#[napi(js_name = "isMobilePhone")]
pub fn is_mobile_phone(str: String, locale: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let locale = crate::js::from_json(&locale)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_mobile_phone(str, locale, options)?;
        Ok(out)
    })
}

/// `isPostalCode`.
#[napi(js_name = "isPostalCode")]
pub fn is_postal_code(str: String, locale: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let locale = crate::js::from_json(&locale)?;
        let out = port::is_postal_code(str, locale)?;
        Ok(out)
    })
}

/// `isEthereumAddress`.
#[napi(js_name = "isEthereumAddress")]
pub fn is_ethereum_address(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_ethereum_address(str)?;
        Ok(out)
    })
}

/// `isCurrency`.
#[napi(js_name = "isCurrency")]
pub fn is_currency(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_currency(str, options)?;
        Ok(out)
    })
}

/// `isBtcAddress`.
#[napi(js_name = "isBtcAddress")]
pub fn is_btc_address(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_btc_address(str)?;
        Ok(out)
    })
}

/// `isISO6346`.
#[napi(js_name = "isISO6346")]
pub fn is_iso6346(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_iso6346(str)?;
        Ok(out)
    })
}

/// `isISO6391`.
#[napi(js_name = "isISO6391")]
pub fn is_iso6391(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_iso6391(str)?;
        Ok(out)
    })
}

/// `isISO8601`.
#[napi(js_name = "isISO8601")]
pub fn is_iso8601(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_iso8601(str, options)?;
        Ok(out)
    })
}

/// `isISO15924`.
#[napi(js_name = "isISO15924")]
pub fn is_iso15924(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_iso15924(str)?;
        Ok(out)
    })
}

/// `isRFC3339`.
#[napi(js_name = "isRFC3339")]
pub fn is_rfc3339(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_rfc3339(str)?;
        Ok(out)
    })
}

/// `isISO31661Alpha2`.
#[napi(js_name = "isISO31661Alpha2")]
pub fn is_iso31661_alpha2(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_iso31661_alpha2(str, options)?;
        Ok(out)
    })
}

/// `isISO31661Alpha3`.
#[napi(js_name = "isISO31661Alpha3")]
pub fn is_iso31661_alpha3(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_iso31661_alpha3(str, options)?;
        Ok(out)
    })
}

/// `isISO31661Numeric`.
#[napi(js_name = "isISO31661Numeric")]
pub fn is_iso31661_numeric(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_iso31661_numeric(str)?;
        Ok(out)
    })
}

/// `isISO4217`.
#[napi(js_name = "isISO4217")]
pub fn is_iso4217(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_iso4217(str)?;
        Ok(out)
    })
}

/// `isBase32`.
#[napi(js_name = "isBase32")]
pub fn is_base32(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_base32(str, options)?;
        Ok(out)
    })
}

/// `isBase58`.
#[napi(js_name = "isBase58")]
pub fn is_base58(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_base58(str)?;
        Ok(out)
    })
}

/// `isBase64`.
#[napi(js_name = "isBase64")]
pub fn is_base64(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_base64(str, options)?;
        Ok(out)
    })
}

/// `isDataURI`.
#[napi(js_name = "isDataURI")]
pub fn is_data_uri(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_data_uri(str)?;
        Ok(out)
    })
}

/// `isMagnetURI`.
#[napi(js_name = "isMagnetURI")]
pub fn is_magnet_uri(url: String) -> napi::Result<bool> {
    run(move || {
        let url = crate::js::from_json(&url)?;
        let out = port::is_magnet_uri(url)?;
        Ok(out)
    })
}

/// `isMailtoURI`.
#[napi(js_name = "isMailtoURI")]
pub fn is_mailto_uri(url: String, options: String) -> napi::Result<bool> {
    run(move || {
        let url = crate::js::from_json(&url)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_mailto_uri(url, options)?;
        Ok(out)
    })
}

/// `isMimeType`.
#[napi(js_name = "isMimeType")]
pub fn is_mime_type(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_mime_type(str)?;
        Ok(out)
    })
}

/// `isLatLong`.
#[napi(js_name = "isLatLong")]
pub fn is_lat_long(str: String, options: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_lat_long(str, options)?;
        Ok(out)
    })
}

/// `ltrim`.
#[napi(js_name = "ltrim")]
pub fn ltrim(str: String, chars: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let chars = crate::js::from_json(&chars)?;
        let out = port::ltrim(str, chars)?;
        Ok(out)
    })
}

/// `rtrim`.
#[napi(js_name = "rtrim")]
pub fn rtrim(str: String, chars: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let chars = crate::js::from_json(&chars)?;
        let out = port::rtrim(str, chars)?;
        Ok(out)
    })
}

/// `trim`.
#[napi(js_name = "trim")]
pub fn trim(str: String, chars: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let chars = crate::js::from_json(&chars)?;
        let out = port::trim(str, chars)?;
        Ok(out)
    })
}

/// `escape`.
#[napi(js_name = "escape")]
pub fn escape(str: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::escape(str)?;
        Ok(out)
    })
}

/// `unescape`.
#[napi(js_name = "unescape")]
pub fn unescape(str: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::unescape(str)?;
        Ok(out)
    })
}

/// `stripLow`.
#[napi(js_name = "stripLow")]
pub fn strip_low(str: String, keep_new_lines: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let keep_new_lines = crate::js::from_json(&keep_new_lines)?;
        let out = port::strip_low(str, keep_new_lines)?;
        Ok(out)
    })
}

/// `whitelist`.
#[napi(js_name = "whitelist")]
pub fn whitelist(str: String, chars: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let chars = crate::js::from_json(&chars)?;
        let out = port::whitelist(str, chars)?;
        Ok(out)
    })
}

/// `blacklist`.
#[napi(js_name = "blacklist")]
pub fn blacklist(str: String, chars: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let chars = crate::js::from_json(&chars)?;
        let out = port::blacklist(str, chars)?;
        Ok(out)
    })
}

/// `isWhitelisted`.
#[napi(js_name = "isWhitelisted")]
pub fn is_whitelisted(str: String, chars: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let chars = crate::js::from_json(&chars)?;
        let out = port::is_whitelisted(str, chars)?;
        Ok(out)
    })
}

/// `normalizeEmail`.
#[napi(js_name = "normalizeEmail")]
pub fn normalize_email(email: String, options: String) -> napi::Result<String> {
    run(move || {
        let email = crate::js::from_json(&email)?;
        let options = crate::js::from_json(&options)?;
        let out = port::normalize_email(email, options)?;
        crate::js::to_json(&out)
    })
}

/// `isSlug`.
#[napi(js_name = "isSlug")]
pub fn is_slug(str: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let out = port::is_slug(str)?;
        Ok(out)
    })
}

/// `isStrongPassword`.
#[napi(js_name = "isStrongPassword")]
pub fn is_strong_password(str: String, options: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_strong_password(str, options)?;
        crate::js::to_json(&out)
    })
}

/// `isTaxID`.
#[napi(js_name = "isTaxID")]
pub fn is_tax_id(str: String, locale: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let locale = crate::js::from_json(&locale)?;
        let out = port::is_tax_id(str, locale)?;
        Ok(out)
    })
}

/// `isDate`.
#[napi(js_name = "isDate")]
pub fn is_date(input: String, options: String) -> napi::Result<bool> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_date(input, options)?;
        Ok(out)
    })
}

/// `isTime`.
#[napi(js_name = "isTime")]
pub fn is_time(input: String, options: String) -> napi::Result<bool> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let options = crate::js::from_json(&options)?;
        let out = port::is_time(input, options)?;
        Ok(out)
    })
}

/// `isLicensePlate`.
#[napi(js_name = "isLicensePlate")]
pub fn is_license_plate(str: String, locale: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let locale = crate::js::from_json(&locale)?;
        let out = port::is_license_plate(str, locale)?;
        Ok(out)
    })
}

/// `isVAT`.
#[napi(js_name = "isVAT")]
pub fn is_vat(str: String, country_code: String) -> napi::Result<bool> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let country_code = crate::js::from_json(&country_code)?;
        let out = port::is_vat(str, country_code)?;
        Ok(out)
    })
}

/// `locales`.
#[napi(js_name = "locales")]
pub fn locales(name: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::locales(name)?;
        Ok(out)
    })
}

// ---- the binary wire ------------------------------------------------------------------------

type WireBuffers = (
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint32Array,
);

thread_local! {
    static WIRE: std::cell::RefCell<Option<WireBuffers>> = const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument, result and argument-length buffers `index.cjs` uses.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    mut len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        if let Some((_, _, old)) = w.as_mut() {
            // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
            let old = unsafe { old.as_mut() };
            if let Some(owner) = old.get_mut(1) {
                *owner = 0;
            }
        }
        // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
        if let Some(owner) = unsafe { len.as_mut() }.get_mut(1) {
            *owner = 1;
        }
        *w = Some((input, output, len));
    });
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output, _)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads the argument bytes (`wLen[0]` of them), runs `f`, and writes its result; a negative
/// return is the size of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = wire::Writer::default();
                m.string16(&e.reason);
                // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
                let out = unsafe { output.as_mut() };
                if m.0.len() > out.len() {
                    return Err(e);
                }
                out[..m.0.len()].copy_from_slice(&m.0);
                return Ok(f64::INFINITY);
            }
            Ok(()) => {}
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        keep(w);
        Ok(n as f64)
    })
}

static S_TO_DATE_0: wire::Schema = wire::Schema::Dyn;

/// `toDate` over the binary wire.
#[napi(js_name = "toDateWire")]
pub fn to_date_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let date: serde_json::Value = wire::read_value(r, &S_TO_DATE_0)?;
        let out = &port::to_date(date)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.f64(*x0);
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_TO_FLOAT_0: wire::Schema = wire::Schema::Dyn;

/// `toFloat` over the binary wire.
#[napi(js_name = "toFloatWire")]
pub fn to_float_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_TO_FLOAT_0)?;
        let out = &port::to_float(str)?;
        w.f64(*out);
        Ok(())
    })
}

static S_TO_INT_0: wire::Schema = wire::Schema::Dyn;
static S_TO_INT_1: wire::Schema = wire::Schema::Dyn;

/// `toInt` over the binary wire.
#[napi(js_name = "toIntWire")]
pub fn to_int_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_TO_INT_0)?;
        let radix: serde_json::Value = wire::read_value(r, &S_TO_INT_1)?;
        let out = &port::to_int(str, radix)?;
        w.f64(*out);
        Ok(())
    })
}

static S_TO_BOOLEAN_0: wire::Schema = wire::Schema::Dyn;
static S_TO_BOOLEAN_1: wire::Schema = wire::Schema::Dyn;

/// `toBoolean` over the binary wire.
#[napi(js_name = "toBooleanWire")]
pub fn to_boolean_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_TO_BOOLEAN_0)?;
        let strict: serde_json::Value = wire::read_value(r, &S_TO_BOOLEAN_1)?;
        let out = &port::to_boolean(str, strict)?;
        w.bool(*out);
        Ok(())
    })
}

static S_EQUALS_0: wire::Schema = wire::Schema::Dyn;
static S_EQUALS_1: wire::Schema = wire::Schema::Dyn;

/// `equals` over the binary wire.
#[napi(js_name = "equalsWire")]
pub fn equals_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_EQUALS_0)?;
        let comparison: serde_json::Value = wire::read_value(r, &S_EQUALS_1)?;
        let out = &port::equals(str, comparison)?;
        w.bool(*out);
        Ok(())
    })
}

static S_CONTAINS_0: wire::Schema = wire::Schema::Dyn;
static S_CONTAINS_1: wire::Schema = wire::Schema::Dyn;
static S_CONTAINS_2: wire::Schema = wire::Schema::Dyn;

/// `contains` over the binary wire.
#[napi(js_name = "containsWire")]
pub fn contains_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_CONTAINS_0)?;
        let elem: serde_json::Value = wire::read_value(r, &S_CONTAINS_1)?;
        let options: serde_json::Value = wire::read_value(r, &S_CONTAINS_2)?;
        let out = &port::contains(str, elem, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_MATCHES_0: wire::Schema = wire::Schema::Dyn;
static S_MATCHES_1: wire::Schema = wire::Schema::Dyn;
static S_MATCHES_2: wire::Schema = wire::Schema::Dyn;

/// `matches` over the binary wire.
#[napi(js_name = "matchesWire")]
pub fn matches_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_MATCHES_0)?;
        let pattern: serde_json::Value = wire::read_value(r, &S_MATCHES_1)?;
        let modifiers: serde_json::Value = wire::read_value(r, &S_MATCHES_2)?;
        let out = &port::matches(str, pattern, modifiers)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_EMAIL_0: wire::Schema = wire::Schema::Dyn;
static S_IS_EMAIL_1: wire::Schema = wire::Schema::Dyn;

/// `isEmail` over the binary wire.
#[napi(js_name = "isEmailWire")]
pub fn is_email_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_EMAIL_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_EMAIL_1)?;
        let out = &port::is_email(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_URL_0: wire::Schema = wire::Schema::Dyn;
static S_IS_URL_1: wire::Schema = wire::Schema::Dyn;

/// `isURL` over the binary wire.
#[napi(js_name = "isURLWire")]
pub fn is_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: serde_json::Value = wire::read_value(r, &S_IS_URL_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_URL_1)?;
        let out = &port::is_url(url, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_MAC_ADDRESS_0: wire::Schema = wire::Schema::Dyn;
static S_IS_MAC_ADDRESS_1: wire::Schema = wire::Schema::Dyn;

/// `isMACAddress` over the binary wire.
#[napi(js_name = "isMACAddressWire")]
pub fn is_mac_address_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_MAC_ADDRESS_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_MAC_ADDRESS_1)?;
        let out = &port::is_mac_address(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_IP_0: wire::Schema = wire::Schema::Dyn;
static S_IS_IP_1: wire::Schema = wire::Schema::Dyn;

/// `isIP` over the binary wire.
#[napi(js_name = "isIPWire")]
pub fn is_ip_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let ip_address: serde_json::Value = wire::read_value(r, &S_IS_IP_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_IP_1)?;
        let out = &port::is_ip(ip_address, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_IP_RANGE_0: wire::Schema = wire::Schema::Dyn;
static S_IS_IP_RANGE_1: wire::Schema = wire::Schema::Dyn;

/// `isIPRange` over the binary wire.
#[napi(js_name = "isIPRangeWire")]
pub fn is_ip_range_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_IP_RANGE_0)?;
        let version: serde_json::Value = wire::read_value(r, &S_IS_IP_RANGE_1)?;
        let out = &port::is_ip_range(str, version)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_FQDN_0: wire::Schema = wire::Schema::Dyn;
static S_IS_FQDN_1: wire::Schema = wire::Schema::Dyn;

/// `isFQDN` over the binary wire.
#[napi(js_name = "isFQDNWire")]
pub fn is_fqdn_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_FQDN_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_FQDN_1)?;
        let out = &port::is_fqdn(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_BOOLEAN_0: wire::Schema = wire::Schema::Dyn;
static S_IS_BOOLEAN_1: wire::Schema = wire::Schema::Dyn;

/// `isBoolean` over the binary wire.
#[napi(js_name = "isBooleanWire")]
pub fn is_boolean_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_BOOLEAN_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_BOOLEAN_1)?;
        let out = &port::is_boolean(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_IBAN_0: wire::Schema = wire::Schema::Dyn;
static S_IS_IBAN_1: wire::Schema = wire::Schema::Dyn;

/// `isIBAN` over the binary wire.
#[napi(js_name = "isIBANWire")]
pub fn is_iban_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_IBAN_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_IBAN_1)?;
        let out = &port::is_iban(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_BIC_0: wire::Schema = wire::Schema::Dyn;

/// `isBIC` over the binary wire.
#[napi(js_name = "isBICWire")]
pub fn is_bic_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_BIC_0)?;
        let out = &port::is_bic(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ABA_ROUTING_0: wire::Schema = wire::Schema::Dyn;

/// `isAbaRouting` over the binary wire.
#[napi(js_name = "isAbaRoutingWire")]
pub fn is_aba_routing_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ABA_ROUTING_0)?;
        let out = &port::is_aba_routing(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ALPHA_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ALPHA_1: wire::Schema = wire::Schema::Dyn;
static S_IS_ALPHA_2: wire::Schema = wire::Schema::Dyn;

/// `isAlpha` over the binary wire.
#[napi(js_name = "isAlphaWire")]
pub fn is_alpha_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ALPHA_0)?;
        let locale: serde_json::Value = wire::read_value(r, &S_IS_ALPHA_1)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_ALPHA_2)?;
        let out = &port::is_alpha(str, locale, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ALPHANUMERIC_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ALPHANUMERIC_1: wire::Schema = wire::Schema::Dyn;
static S_IS_ALPHANUMERIC_2: wire::Schema = wire::Schema::Dyn;

/// `isAlphanumeric` over the binary wire.
#[napi(js_name = "isAlphanumericWire")]
pub fn is_alphanumeric_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ALPHANUMERIC_0)?;
        let locale: serde_json::Value = wire::read_value(r, &S_IS_ALPHANUMERIC_1)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_ALPHANUMERIC_2)?;
        let out = &port::is_alphanumeric(str, locale, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_NUMERIC_0: wire::Schema = wire::Schema::Dyn;
static S_IS_NUMERIC_1: wire::Schema = wire::Schema::Dyn;

/// `isNumeric` over the binary wire.
#[napi(js_name = "isNumericWire")]
pub fn is_numeric_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_NUMERIC_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_NUMERIC_1)?;
        let out = &port::is_numeric(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_PASSPORT_NUMBER_0: wire::Schema = wire::Schema::Dyn;
static S_IS_PASSPORT_NUMBER_1: wire::Schema = wire::Schema::Dyn;

/// `isPassportNumber` over the binary wire.
#[napi(js_name = "isPassportNumberWire")]
pub fn is_passport_number_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_PASSPORT_NUMBER_0)?;
        let country_code: serde_json::Value = wire::read_value(r, &S_IS_PASSPORT_NUMBER_1)?;
        let out = &port::is_passport_number(str, country_code)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_PORT_0: wire::Schema = wire::Schema::Dyn;

/// `isPort` over the binary wire.
#[napi(js_name = "isPortWire")]
pub fn is_port_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_PORT_0)?;
        let out = &port::is_port(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_LOWERCASE_0: wire::Schema = wire::Schema::Dyn;

/// `isLowercase` over the binary wire.
#[napi(js_name = "isLowercaseWire")]
pub fn is_lowercase_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_LOWERCASE_0)?;
        let out = &port::is_lowercase(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_UPPERCASE_0: wire::Schema = wire::Schema::Dyn;

/// `isUppercase` over the binary wire.
#[napi(js_name = "isUppercaseWire")]
pub fn is_uppercase_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_UPPERCASE_0)?;
        let out = &port::is_uppercase(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ASCII_0: wire::Schema = wire::Schema::Dyn;

/// `isAscii` over the binary wire.
#[napi(js_name = "isAsciiWire")]
pub fn is_ascii_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ASCII_0)?;
        let out = &port::is_ascii(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_FULL_WIDTH_0: wire::Schema = wire::Schema::Dyn;

/// `isFullWidth` over the binary wire.
#[napi(js_name = "isFullWidthWire")]
pub fn is_full_width_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_FULL_WIDTH_0)?;
        let out = &port::is_full_width(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_HALF_WIDTH_0: wire::Schema = wire::Schema::Dyn;

/// `isHalfWidth` over the binary wire.
#[napi(js_name = "isHalfWidthWire")]
pub fn is_half_width_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_HALF_WIDTH_0)?;
        let out = &port::is_half_width(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_VARIABLE_WIDTH_0: wire::Schema = wire::Schema::Dyn;

/// `isVariableWidth` over the binary wire.
#[napi(js_name = "isVariableWidthWire")]
pub fn is_variable_width_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_VARIABLE_WIDTH_0)?;
        let out = &port::is_variable_width(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_MULTIBYTE_0: wire::Schema = wire::Schema::Dyn;

/// `isMultibyte` over the binary wire.
#[napi(js_name = "isMultibyteWire")]
pub fn is_multibyte_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_MULTIBYTE_0)?;
        let out = &port::is_multibyte(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_SEM_VER_0: wire::Schema = wire::Schema::Dyn;

/// `isSemVer` over the binary wire.
#[napi(js_name = "isSemVerWire")]
pub fn is_sem_ver_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_SEM_VER_0)?;
        let out = &port::is_sem_ver(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_SURROGATE_PAIR_0: wire::Schema = wire::Schema::Dyn;

/// `isSurrogatePair` over the binary wire.
#[napi(js_name = "isSurrogatePairWire")]
pub fn is_surrogate_pair_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_SURROGATE_PAIR_0)?;
        let out = &port::is_surrogate_pair(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_INT_0: wire::Schema = wire::Schema::Dyn;
static S_IS_INT_1: wire::Schema = wire::Schema::Dyn;

/// `isInt` over the binary wire.
#[napi(js_name = "isIntWire")]
pub fn is_int_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_INT_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_INT_1)?;
        let out = &port::is_int(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_IMEI_0: wire::Schema = wire::Schema::Dyn;
static S_IS_IMEI_1: wire::Schema = wire::Schema::Dyn;

/// `isIMEI` over the binary wire.
#[napi(js_name = "isIMEIWire")]
pub fn is_imei_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_IMEI_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_IMEI_1)?;
        let out = &port::is_imei(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_FLOAT_0: wire::Schema = wire::Schema::Dyn;
static S_IS_FLOAT_1: wire::Schema = wire::Schema::Dyn;

/// `isFloat` over the binary wire.
#[napi(js_name = "isFloatWire")]
pub fn is_float_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_FLOAT_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_FLOAT_1)?;
        let out = &port::is_float(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_DECIMAL_0: wire::Schema = wire::Schema::Dyn;
static S_IS_DECIMAL_1: wire::Schema = wire::Schema::Dyn;

/// `isDecimal` over the binary wire.
#[napi(js_name = "isDecimalWire")]
pub fn is_decimal_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_DECIMAL_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_DECIMAL_1)?;
        let out = &port::is_decimal(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_HEXADECIMAL_0: wire::Schema = wire::Schema::Dyn;

/// `isHexadecimal` over the binary wire.
#[napi(js_name = "isHexadecimalWire")]
pub fn is_hexadecimal_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_HEXADECIMAL_0)?;
        let out = &port::is_hexadecimal(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_OCTAL_0: wire::Schema = wire::Schema::Dyn;

/// `isOctal` over the binary wire.
#[napi(js_name = "isOctalWire")]
pub fn is_octal_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_OCTAL_0)?;
        let out = &port::is_octal(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_DIVISIBLE_BY_0: wire::Schema = wire::Schema::Dyn;
static S_IS_DIVISIBLE_BY_1: wire::Schema = wire::Schema::Dyn;

/// `isDivisibleBy` over the binary wire.
#[napi(js_name = "isDivisibleByWire")]
pub fn is_divisible_by_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_DIVISIBLE_BY_0)?;
        let num: serde_json::Value = wire::read_value(r, &S_IS_DIVISIBLE_BY_1)?;
        let out = &port::is_divisible_by(str, num)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_HEX_COLOR_0: wire::Schema = wire::Schema::Dyn;
static S_IS_HEX_COLOR_1: wire::Schema = wire::Schema::Dyn;

/// `isHexColor` over the binary wire.
#[napi(js_name = "isHexColorWire")]
pub fn is_hex_color_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_HEX_COLOR_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_HEX_COLOR_1)?;
        let out = &port::is_hex_color(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_RGB_COLOR_0: wire::Schema = wire::Schema::Dyn;
static S_IS_RGB_COLOR_1: wire::Schema = wire::Schema::Dyn;

/// `isRgbColor` over the binary wire.
#[napi(js_name = "isRgbColorWire")]
pub fn is_rgb_color_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_RGB_COLOR_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_RGB_COLOR_1)?;
        let out = &port::is_rgb_color(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_HSL_0: wire::Schema = wire::Schema::Dyn;

/// `isHSL` over the binary wire.
#[napi(js_name = "isHSLWire")]
pub fn is_hsl_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_HSL_0)?;
        let out = &port::is_hsl(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ISRC_0: wire::Schema = wire::Schema::Dyn;

/// `isISRC` over the binary wire.
#[napi(js_name = "isISRCWire")]
pub fn is_isrc_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ISRC_0)?;
        let out = &port::is_isrc(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_MD5_0: wire::Schema = wire::Schema::Dyn;

/// `isMD5` over the binary wire.
#[napi(js_name = "isMD5Wire")]
pub fn is_md5_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_MD5_0)?;
        let out = &port::is_md5(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_HASH_0: wire::Schema = wire::Schema::Dyn;
static S_IS_HASH_1: wire::Schema = wire::Schema::Dyn;

/// `isHash` over the binary wire.
#[napi(js_name = "isHashWire")]
pub fn is_hash_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_HASH_0)?;
        let algorithm: serde_json::Value = wire::read_value(r, &S_IS_HASH_1)?;
        let out = &port::is_hash(str, algorithm)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_JWT_0: wire::Schema = wire::Schema::Dyn;

/// `isJWT` over the binary wire.
#[napi(js_name = "isJWTWire")]
pub fn is_jwt_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_JWT_0)?;
        let out = &port::is_jwt(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_JSON_0: wire::Schema = wire::Schema::Dyn;
static S_IS_JSON_1: wire::Schema = wire::Schema::Dyn;

/// `isJSON` over the binary wire.
#[napi(js_name = "isJSONWire")]
pub fn is_json_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_JSON_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_JSON_1)?;
        let out = &port::is_json(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_EMPTY_0: wire::Schema = wire::Schema::Dyn;
static S_IS_EMPTY_1: wire::Schema = wire::Schema::Dyn;

/// `isEmpty` over the binary wire.
#[napi(js_name = "isEmptyWire")]
pub fn is_empty_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_EMPTY_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_EMPTY_1)?;
        let out = &port::is_empty(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_LENGTH_0: wire::Schema = wire::Schema::Dyn;
static S_IS_LENGTH_1: wire::Schema = wire::Schema::Dyn;
static S_IS_LENGTH_2: wire::Schema = wire::Schema::Dyn;

/// `isLength` over the binary wire.
#[napi(js_name = "isLengthWire")]
pub fn is_length_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_LENGTH_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_LENGTH_1)?;
        let max: serde_json::Value = wire::read_value(r, &S_IS_LENGTH_2)?;
        let out = &port::is_length(str, options, max)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_LOCALE_0: wire::Schema = wire::Schema::Dyn;

/// `isLocale` over the binary wire.
#[napi(js_name = "isLocaleWire")]
pub fn is_locale_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_LOCALE_0)?;
        let out = &port::is_locale(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_BYTE_LENGTH_0: wire::Schema = wire::Schema::Dyn;
static S_IS_BYTE_LENGTH_1: wire::Schema = wire::Schema::Dyn;
static S_IS_BYTE_LENGTH_2: wire::Schema = wire::Schema::Dyn;

/// `isByteLength` over the binary wire.
#[napi(js_name = "isByteLengthWire")]
pub fn is_byte_length_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_BYTE_LENGTH_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_BYTE_LENGTH_1)?;
        let max: serde_json::Value = wire::read_value(r, &S_IS_BYTE_LENGTH_2)?;
        let out = &port::is_byte_length(str, options, max)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ULID_0: wire::Schema = wire::Schema::Dyn;

/// `isULID` over the binary wire.
#[napi(js_name = "isULIDWire")]
pub fn is_ulid_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ULID_0)?;
        let out = &port::is_ulid(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_UUID_0: wire::Schema = wire::Schema::Dyn;
static S_IS_UUID_1: wire::Schema = wire::Schema::Dyn;

/// `isUUID` over the binary wire.
#[napi(js_name = "isUUIDWire")]
pub fn is_uuid_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_UUID_0)?;
        let version: serde_json::Value = wire::read_value(r, &S_IS_UUID_1)?;
        let out = &port::is_uuid(str, version)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_MONGO_ID_0: wire::Schema = wire::Schema::Dyn;

/// `isMongoId` over the binary wire.
#[napi(js_name = "isMongoIdWire")]
pub fn is_mongo_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_MONGO_ID_0)?;
        let out = &port::is_mongo_id(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_AFTER_0: wire::Schema = wire::Schema::Dyn;
static S_IS_AFTER_1: wire::Schema = wire::Schema::Dyn;

/// `isAfter` over the binary wire.
#[napi(js_name = "isAfterWire")]
pub fn is_after_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let date: serde_json::Value = wire::read_value(r, &S_IS_AFTER_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_AFTER_1)?;
        let out = &port::is_after(date, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_BEFORE_0: wire::Schema = wire::Schema::Dyn;
static S_IS_BEFORE_1: wire::Schema = wire::Schema::Dyn;

/// `isBefore` over the binary wire.
#[napi(js_name = "isBeforeWire")]
pub fn is_before_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let date: serde_json::Value = wire::read_value(r, &S_IS_BEFORE_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_BEFORE_1)?;
        let out = &port::is_before(date, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_IN_0: wire::Schema = wire::Schema::Dyn;
static S_IS_IN_1: wire::Schema = wire::Schema::Dyn;

/// `isIn` over the binary wire.
#[napi(js_name = "isInWire")]
pub fn is_in_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_IN_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_IN_1)?;
        let out = &port::is_in(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_LUHN_NUMBER_0: wire::Schema = wire::Schema::Dyn;

/// `isLuhnNumber` over the binary wire.
#[napi(js_name = "isLuhnNumberWire")]
pub fn is_luhn_number_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_LUHN_NUMBER_0)?;
        let out = &port::is_luhn_number(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_CREDIT_CARD_0: wire::Schema = wire::Schema::Dyn;
static S_IS_CREDIT_CARD_1: wire::Schema = wire::Schema::Dyn;

/// `isCreditCard` over the binary wire.
#[napi(js_name = "isCreditCardWire")]
pub fn is_credit_card_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let card: serde_json::Value = wire::read_value(r, &S_IS_CREDIT_CARD_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_CREDIT_CARD_1)?;
        let out = &port::is_credit_card(card, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_IDENTITY_CARD_0: wire::Schema = wire::Schema::Dyn;
static S_IS_IDENTITY_CARD_1: wire::Schema = wire::Schema::Dyn;

/// `isIdentityCard` over the binary wire.
#[napi(js_name = "isIdentityCardWire")]
pub fn is_identity_card_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_IDENTITY_CARD_0)?;
        let locale: serde_json::Value = wire::read_value(r, &S_IS_IDENTITY_CARD_1)?;
        let out = &port::is_identity_card(str, locale)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_EAN_0: wire::Schema = wire::Schema::Dyn;

/// `isEAN` over the binary wire.
#[napi(js_name = "isEANWire")]
pub fn is_ean_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_EAN_0)?;
        let out = &port::is_ean(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ISIN_0: wire::Schema = wire::Schema::Dyn;

/// `isISIN` over the binary wire.
#[napi(js_name = "isISINWire")]
pub fn is_isin_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ISIN_0)?;
        let out = &port::is_isin(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ISBN_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ISBN_1: wire::Schema = wire::Schema::Dyn;

/// `isISBN` over the binary wire.
#[napi(js_name = "isISBNWire")]
pub fn is_isbn_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let isbn: serde_json::Value = wire::read_value(r, &S_IS_ISBN_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_ISBN_1)?;
        let out = &port::is_isbn(isbn, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ISSN_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ISSN_1: wire::Schema = wire::Schema::Dyn;

/// `isISSN` over the binary wire.
#[napi(js_name = "isISSNWire")]
pub fn is_issn_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ISSN_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_ISSN_1)?;
        let out = &port::is_issn(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_MOBILE_PHONE_0: wire::Schema = wire::Schema::Dyn;
static S_IS_MOBILE_PHONE_1: wire::Schema = wire::Schema::Dyn;
static S_IS_MOBILE_PHONE_2: wire::Schema = wire::Schema::Dyn;

/// `isMobilePhone` over the binary wire.
#[napi(js_name = "isMobilePhoneWire")]
pub fn is_mobile_phone_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_MOBILE_PHONE_0)?;
        let locale: serde_json::Value = wire::read_value(r, &S_IS_MOBILE_PHONE_1)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_MOBILE_PHONE_2)?;
        let out = &port::is_mobile_phone(str, locale, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_POSTAL_CODE_0: wire::Schema = wire::Schema::Dyn;
static S_IS_POSTAL_CODE_1: wire::Schema = wire::Schema::Dyn;

/// `isPostalCode` over the binary wire.
#[napi(js_name = "isPostalCodeWire")]
pub fn is_postal_code_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_POSTAL_CODE_0)?;
        let locale: serde_json::Value = wire::read_value(r, &S_IS_POSTAL_CODE_1)?;
        let out = &port::is_postal_code(str, locale)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ETHEREUM_ADDRESS_0: wire::Schema = wire::Schema::Dyn;

/// `isEthereumAddress` over the binary wire.
#[napi(js_name = "isEthereumAddressWire")]
pub fn is_ethereum_address_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ETHEREUM_ADDRESS_0)?;
        let out = &port::is_ethereum_address(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_CURRENCY_0: wire::Schema = wire::Schema::Dyn;
static S_IS_CURRENCY_1: wire::Schema = wire::Schema::Dyn;

/// `isCurrency` over the binary wire.
#[napi(js_name = "isCurrencyWire")]
pub fn is_currency_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_CURRENCY_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_CURRENCY_1)?;
        let out = &port::is_currency(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_BTC_ADDRESS_0: wire::Schema = wire::Schema::Dyn;

/// `isBtcAddress` over the binary wire.
#[napi(js_name = "isBtcAddressWire")]
pub fn is_btc_address_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_BTC_ADDRESS_0)?;
        let out = &port::is_btc_address(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ISO6346_0: wire::Schema = wire::Schema::Dyn;

/// `isISO6346` over the binary wire.
#[napi(js_name = "isISO6346Wire")]
pub fn is_iso6346_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ISO6346_0)?;
        let out = &port::is_iso6346(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ISO6391_0: wire::Schema = wire::Schema::Dyn;

/// `isISO6391` over the binary wire.
#[napi(js_name = "isISO6391Wire")]
pub fn is_iso6391_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ISO6391_0)?;
        let out = &port::is_iso6391(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ISO8601_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ISO8601_1: wire::Schema = wire::Schema::Dyn;

/// `isISO8601` over the binary wire.
#[napi(js_name = "isISO8601Wire")]
pub fn is_iso8601_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ISO8601_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_ISO8601_1)?;
        let out = &port::is_iso8601(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ISO15924_0: wire::Schema = wire::Schema::Dyn;

/// `isISO15924` over the binary wire.
#[napi(js_name = "isISO15924Wire")]
pub fn is_iso15924_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ISO15924_0)?;
        let out = &port::is_iso15924(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_RFC3339_0: wire::Schema = wire::Schema::Dyn;

/// `isRFC3339` over the binary wire.
#[napi(js_name = "isRFC3339Wire")]
pub fn is_rfc3339_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_RFC3339_0)?;
        let out = &port::is_rfc3339(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ISO31661_ALPHA2_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ISO31661_ALPHA2_1: wire::Schema = wire::Schema::Dyn;

/// `isISO31661Alpha2` over the binary wire.
#[napi(js_name = "isISO31661Alpha2Wire")]
pub fn is_iso31661_alpha2_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ISO31661_ALPHA2_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_ISO31661_ALPHA2_1)?;
        let out = &port::is_iso31661_alpha2(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ISO31661_ALPHA3_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ISO31661_ALPHA3_1: wire::Schema = wire::Schema::Dyn;

/// `isISO31661Alpha3` over the binary wire.
#[napi(js_name = "isISO31661Alpha3Wire")]
pub fn is_iso31661_alpha3_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ISO31661_ALPHA3_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_ISO31661_ALPHA3_1)?;
        let out = &port::is_iso31661_alpha3(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ISO31661_NUMERIC_0: wire::Schema = wire::Schema::Dyn;

/// `isISO31661Numeric` over the binary wire.
#[napi(js_name = "isISO31661NumericWire")]
pub fn is_iso31661_numeric_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ISO31661_NUMERIC_0)?;
        let out = &port::is_iso31661_numeric(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_ISO4217_0: wire::Schema = wire::Schema::Dyn;

/// `isISO4217` over the binary wire.
#[napi(js_name = "isISO4217Wire")]
pub fn is_iso4217_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_ISO4217_0)?;
        let out = &port::is_iso4217(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_BASE32_0: wire::Schema = wire::Schema::Dyn;
static S_IS_BASE32_1: wire::Schema = wire::Schema::Dyn;

/// `isBase32` over the binary wire.
#[napi(js_name = "isBase32Wire")]
pub fn is_base32_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_BASE32_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_BASE32_1)?;
        let out = &port::is_base32(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_BASE58_0: wire::Schema = wire::Schema::Dyn;

/// `isBase58` over the binary wire.
#[napi(js_name = "isBase58Wire")]
pub fn is_base58_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_BASE58_0)?;
        let out = &port::is_base58(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_BASE64_0: wire::Schema = wire::Schema::Dyn;
static S_IS_BASE64_1: wire::Schema = wire::Schema::Dyn;

/// `isBase64` over the binary wire.
#[napi(js_name = "isBase64Wire")]
pub fn is_base64_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_BASE64_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_BASE64_1)?;
        let out = &port::is_base64(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_DATA_URI_0: wire::Schema = wire::Schema::Dyn;

/// `isDataURI` over the binary wire.
#[napi(js_name = "isDataURIWire")]
pub fn is_data_uri_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_DATA_URI_0)?;
        let out = &port::is_data_uri(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_MAGNET_URI_0: wire::Schema = wire::Schema::Dyn;

/// `isMagnetURI` over the binary wire.
#[napi(js_name = "isMagnetURIWire")]
pub fn is_magnet_uri_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: serde_json::Value = wire::read_value(r, &S_IS_MAGNET_URI_0)?;
        let out = &port::is_magnet_uri(url)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_MAILTO_URI_0: wire::Schema = wire::Schema::Dyn;
static S_IS_MAILTO_URI_1: wire::Schema = wire::Schema::Dyn;

/// `isMailtoURI` over the binary wire.
#[napi(js_name = "isMailtoURIWire")]
pub fn is_mailto_uri_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: serde_json::Value = wire::read_value(r, &S_IS_MAILTO_URI_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_MAILTO_URI_1)?;
        let out = &port::is_mailto_uri(url, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_MIME_TYPE_0: wire::Schema = wire::Schema::Dyn;

/// `isMimeType` over the binary wire.
#[napi(js_name = "isMimeTypeWire")]
pub fn is_mime_type_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_MIME_TYPE_0)?;
        let out = &port::is_mime_type(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_LAT_LONG_0: wire::Schema = wire::Schema::Dyn;
static S_IS_LAT_LONG_1: wire::Schema = wire::Schema::Dyn;

/// `isLatLong` over the binary wire.
#[napi(js_name = "isLatLongWire")]
pub fn is_lat_long_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_LAT_LONG_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_LAT_LONG_1)?;
        let out = &port::is_lat_long(str, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_LTRIM_0: wire::Schema = wire::Schema::Dyn;
static S_LTRIM_1: wire::Schema = wire::Schema::Dyn;

/// `ltrim` over the binary wire.
#[napi(js_name = "ltrimWire")]
pub fn ltrim_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_LTRIM_0)?;
        let chars: serde_json::Value = wire::read_value(r, &S_LTRIM_1)?;
        let out = &port::ltrim(str, chars)?;
        w.string16(out);
        Ok(())
    })
}

static S_RTRIM_0: wire::Schema = wire::Schema::Dyn;
static S_RTRIM_1: wire::Schema = wire::Schema::Dyn;

/// `rtrim` over the binary wire.
#[napi(js_name = "rtrimWire")]
pub fn rtrim_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_RTRIM_0)?;
        let chars: serde_json::Value = wire::read_value(r, &S_RTRIM_1)?;
        let out = &port::rtrim(str, chars)?;
        w.string16(out);
        Ok(())
    })
}

static S_TRIM_0: wire::Schema = wire::Schema::Dyn;
static S_TRIM_1: wire::Schema = wire::Schema::Dyn;

/// `trim` over the binary wire.
#[napi(js_name = "trimWire")]
pub fn trim_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_TRIM_0)?;
        let chars: serde_json::Value = wire::read_value(r, &S_TRIM_1)?;
        let out = &port::trim(str, chars)?;
        w.string16(out);
        Ok(())
    })
}

static S_ESCAPE_0: wire::Schema = wire::Schema::Dyn;

/// `escape` over the binary wire.
#[napi(js_name = "escapeWire")]
pub fn escape_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_ESCAPE_0)?;
        let out = &port::escape(str)?;
        w.string16(out);
        Ok(())
    })
}

static S_UNESCAPE_0: wire::Schema = wire::Schema::Dyn;

/// `unescape` over the binary wire.
#[napi(js_name = "unescapeWire")]
pub fn unescape_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_UNESCAPE_0)?;
        let out = &port::unescape(str)?;
        w.string16(out);
        Ok(())
    })
}

static S_STRIP_LOW_0: wire::Schema = wire::Schema::Dyn;
static S_STRIP_LOW_1: wire::Schema = wire::Schema::Dyn;

/// `stripLow` over the binary wire.
#[napi(js_name = "stripLowWire")]
pub fn strip_low_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_STRIP_LOW_0)?;
        let keep_new_lines: serde_json::Value = wire::read_value(r, &S_STRIP_LOW_1)?;
        let out = &port::strip_low(str, keep_new_lines)?;
        w.string16(out);
        Ok(())
    })
}

static S_WHITELIST_0: wire::Schema = wire::Schema::Dyn;
static S_WHITELIST_1: wire::Schema = wire::Schema::Dyn;

/// `whitelist` over the binary wire.
#[napi(js_name = "whitelistWire")]
pub fn whitelist_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_WHITELIST_0)?;
        let chars: serde_json::Value = wire::read_value(r, &S_WHITELIST_1)?;
        let out = &port::whitelist(str, chars)?;
        w.string16(out);
        Ok(())
    })
}

static S_BLACKLIST_0: wire::Schema = wire::Schema::Dyn;
static S_BLACKLIST_1: wire::Schema = wire::Schema::Dyn;

/// `blacklist` over the binary wire.
#[napi(js_name = "blacklistWire")]
pub fn blacklist_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_BLACKLIST_0)?;
        let chars: serde_json::Value = wire::read_value(r, &S_BLACKLIST_1)?;
        let out = &port::blacklist(str, chars)?;
        w.string16(out);
        Ok(())
    })
}

static S_IS_WHITELISTED_0: wire::Schema = wire::Schema::Dyn;
static S_IS_WHITELISTED_1: wire::Schema = wire::Schema::Dyn;

/// `isWhitelisted` over the binary wire.
#[napi(js_name = "isWhitelistedWire")]
pub fn is_whitelisted_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_WHITELISTED_0)?;
        let chars: serde_json::Value = wire::read_value(r, &S_IS_WHITELISTED_1)?;
        let out = &port::is_whitelisted(str, chars)?;
        w.bool(*out);
        Ok(())
    })
}

static S_NORMALIZE_EMAIL_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_EMAIL_1: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_EMAIL_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeEmail` over the binary wire.
#[napi(js_name = "normalizeEmailWire")]
pub fn normalize_email_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let email: serde_json::Value = wire::read_value(r, &S_NORMALIZE_EMAIL_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_NORMALIZE_EMAIL_1)?;
        let out = &port::normalize_email(email, options)?;
        wire::write_value(w, out, &S_NORMALIZE_EMAIL_OUT)?;
        Ok(())
    })
}

static S_IS_SLUG_0: wire::Schema = wire::Schema::Dyn;

/// `isSlug` over the binary wire.
#[napi(js_name = "isSlugWire")]
pub fn is_slug_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_SLUG_0)?;
        let out = &port::is_slug(str)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_STRONG_PASSWORD_0: wire::Schema = wire::Schema::Dyn;
static S_IS_STRONG_PASSWORD_1: wire::Schema = wire::Schema::Dyn;
static S_IS_STRONG_PASSWORD_OUT: wire::Schema = wire::Schema::Bool;

/// `isStrongPassword` over the binary wire.
#[napi(js_name = "isStrongPasswordWire")]
pub fn is_strong_password_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_STRONG_PASSWORD_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_STRONG_PASSWORD_1)?;
        let out = &port::is_strong_password(str, options)?;
        wire::write_value(w, out, &S_IS_STRONG_PASSWORD_OUT)?;
        Ok(())
    })
}

static S_IS_TAX_ID_0: wire::Schema = wire::Schema::Dyn;
static S_IS_TAX_ID_1: wire::Schema = wire::Schema::Dyn;

/// `isTaxID` over the binary wire.
#[napi(js_name = "isTaxIDWire")]
pub fn is_tax_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_TAX_ID_0)?;
        let locale: serde_json::Value = wire::read_value(r, &S_IS_TAX_ID_1)?;
        let out = &port::is_tax_id(str, locale)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_DATE_0: wire::Schema = wire::Schema::Dyn;
static S_IS_DATE_1: wire::Schema = wire::Schema::Dyn;

/// `isDate` over the binary wire.
#[napi(js_name = "isDateWire")]
pub fn is_date_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_IS_DATE_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_DATE_1)?;
        let out = &port::is_date(input, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_TIME_0: wire::Schema = wire::Schema::Dyn;
static S_IS_TIME_1: wire::Schema = wire::Schema::Dyn;

/// `isTime` over the binary wire.
#[napi(js_name = "isTimeWire")]
pub fn is_time_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_IS_TIME_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_IS_TIME_1)?;
        let out = &port::is_time(input, options)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_LICENSE_PLATE_0: wire::Schema = wire::Schema::Dyn;
static S_IS_LICENSE_PLATE_1: wire::Schema = wire::Schema::Dyn;

/// `isLicensePlate` over the binary wire.
#[napi(js_name = "isLicensePlateWire")]
pub fn is_license_plate_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_LICENSE_PLATE_0)?;
        let locale: serde_json::Value = wire::read_value(r, &S_IS_LICENSE_PLATE_1)?;
        let out = &port::is_license_plate(str, locale)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_VAT_0: wire::Schema = wire::Schema::Dyn;
static S_IS_VAT_1: wire::Schema = wire::Schema::Dyn;

/// `isVAT` over the binary wire.
#[napi(js_name = "isVATWire")]
pub fn is_vat_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_IS_VAT_0)?;
        let country_code: serde_json::Value = wire::read_value(r, &S_IS_VAT_1)?;
        let out = &port::is_vat(str, country_code)?;
        w.bool(*out);
        Ok(())
    })
}

/// `locales` over the binary wire.
#[napi(js_name = "localesWire")]
pub fn locales_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let name: String = r.string16()?;
        let out = &port::locales(name)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}
