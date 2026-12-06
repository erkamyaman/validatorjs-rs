//! The Rust port of `src/verify/adapter.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `toDate` (`src/verify/adapter.js:9`).
pub fn to_date(date: serde_json::Value) -> Result<Option<f64>, String> {
    validatorjs_verify::fns::to_date(date)
}

/// Port of `toFloat` (`src/verify/adapter.js:18`).
pub fn to_float(str: serde_json::Value) -> Result<f64, String> {
    validatorjs_verify::fns::to_float(str)
}

/// Port of `toInt` (`src/verify/adapter.js:27`).
pub fn to_int(str: serde_json::Value, radix: serde_json::Value) -> Result<f64, String> {
    validatorjs_verify::fns::to_int(str, Some(radix))
}

/// Port of `toBoolean` (`src/verify/adapter.js:36`).
pub fn to_boolean(str: serde_json::Value, strict: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::to_boolean(str, Some(strict))
}

/// Port of `equals` (`src/verify/adapter.js:45`).
pub fn equals(str: serde_json::Value, comparison: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::equals(str, Some(comparison))
}

/// Port of `contains` (`src/verify/adapter.js:55`).
pub fn contains(
    str: serde_json::Value,
    elem: serde_json::Value,
    options: serde_json::Value,
) -> Result<bool, String> {
    validatorjs_verify::fns::contains(str, Some(elem), Some(options))
}

/// Port of `matches` (`src/verify/adapter.js:65`).
pub fn matches(
    str: serde_json::Value,
    pattern: serde_json::Value,
    modifiers: serde_json::Value,
) -> Result<bool, String> {
    validatorjs_verify::fns::matches(str, Some(pattern), Some(modifiers))
}

/// Port of `isEmail` (`src/verify/adapter.js:74`).
pub fn is_email(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_email(str, Some(options))
}

/// Port of `isURL` (`src/verify/adapter.js:83`).
pub fn is_url(url: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_url(url, Some(options))
}

/// Port of `isMACAddress` (`src/verify/adapter.js:92`).
pub fn is_mac_address(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_mac_address(str, Some(options))
}

/// Port of `isIP` (`src/verify/adapter.js:101`).
pub fn is_ip(ip_address: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_ip(ip_address, Some(options))
}

/// Port of `isIPRange` (`src/verify/adapter.js:110`).
pub fn is_ip_range(str: serde_json::Value, version: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_ip_range(str, Some(version))
}

/// Port of `isFQDN` (`src/verify/adapter.js:119`).
pub fn is_fqdn(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_fqdn(str, Some(options))
}

/// Port of `isBoolean` (`src/verify/adapter.js:128`).
pub fn is_boolean(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_boolean(str, Some(options))
}

/// Port of `isIBAN` (`src/verify/adapter.js:137`).
pub fn is_iban(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_iban(str, Some(options))
}

/// Port of `isBIC` (`src/verify/adapter.js:145`).
pub fn is_bic(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_bic(str)
}

/// Port of `isAbaRouting` (`src/verify/adapter.js:153`).
pub fn is_aba_routing(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_aba_routing(str)
}

/// Port of `isAlpha` (`src/verify/adapter.js:163`).
pub fn is_alpha(
    str: serde_json::Value,
    locale: serde_json::Value,
    options: serde_json::Value,
) -> Result<bool, String> {
    validatorjs_verify::fns::is_alpha(str, Some(locale), Some(options))
}

/// Port of `isAlphanumeric` (`src/verify/adapter.js:173`).
pub fn is_alphanumeric(
    str: serde_json::Value,
    locale: serde_json::Value,
    options: serde_json::Value,
) -> Result<bool, String> {
    validatorjs_verify::fns::is_alphanumeric(str, Some(locale), Some(options))
}

/// Port of `isNumeric` (`src/verify/adapter.js:182`).
pub fn is_numeric(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_numeric(str, Some(options))
}

/// Port of `isPassportNumber` (`src/verify/adapter.js:191`).
pub fn is_passport_number(
    str: serde_json::Value,
    country_code: serde_json::Value,
) -> Result<bool, String> {
    validatorjs_verify::fns::is_passport_number(str, Some(country_code))
}

/// Port of `isPort` (`src/verify/adapter.js:199`).
pub fn is_port(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_port(str)
}

/// Port of `isLowercase` (`src/verify/adapter.js:207`).
pub fn is_lowercase(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_lowercase(str)
}

/// Port of `isUppercase` (`src/verify/adapter.js:215`).
pub fn is_uppercase(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_uppercase(str)
}

/// Port of `isAscii` (`src/verify/adapter.js:223`).
pub fn is_ascii(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_ascii(str)
}

/// Port of `isFullWidth` (`src/verify/adapter.js:231`).
pub fn is_full_width(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_full_width(str)
}

/// Port of `isHalfWidth` (`src/verify/adapter.js:239`).
pub fn is_half_width(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_half_width(str)
}

/// Port of `isVariableWidth` (`src/verify/adapter.js:247`).
pub fn is_variable_width(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_variable_width(str)
}

/// Port of `isMultibyte` (`src/verify/adapter.js:255`).
pub fn is_multibyte(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_multibyte(str)
}

/// Port of `isSemVer` (`src/verify/adapter.js:263`).
pub fn is_sem_ver(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_sem_ver(str)
}

/// Port of `isSurrogatePair` (`src/verify/adapter.js:271`).
pub fn is_surrogate_pair(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_surrogate_pair(str)
}

/// Port of `isInt` (`src/verify/adapter.js:280`).
pub fn is_int(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_int(str, Some(options))
}

/// Port of `isIMEI` (`src/verify/adapter.js:289`).
pub fn is_imei(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_imei(str, Some(options))
}

/// Port of `isFloat` (`src/verify/adapter.js:298`).
pub fn is_float(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_float(str, Some(options))
}

/// Port of `isDecimal` (`src/verify/adapter.js:307`).
pub fn is_decimal(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_decimal(str, Some(options))
}

/// Port of `isHexadecimal` (`src/verify/adapter.js:315`).
pub fn is_hexadecimal(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_hexadecimal(str)
}

/// Port of `isOctal` (`src/verify/adapter.js:323`).
pub fn is_octal(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_octal(str)
}

/// Port of `isDivisibleBy` (`src/verify/adapter.js:332`).
pub fn is_divisible_by(str: serde_json::Value, num: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_divisible_by(str, Some(num))
}

/// Port of `isHexColor` (`src/verify/adapter.js:341`).
pub fn is_hex_color(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_hex_color(str, Some(options))
}

/// Port of `isRgbColor` (`src/verify/adapter.js:350`).
pub fn is_rgb_color(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_rgb_color(str, Some(options))
}

/// Port of `isHSL` (`src/verify/adapter.js:358`).
pub fn is_hsl(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_hsl(str)
}

/// Port of `isISRC` (`src/verify/adapter.js:366`).
pub fn is_isrc(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_isrc(str)
}

/// Port of `isMD5` (`src/verify/adapter.js:374`).
pub fn is_md5(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_md5(str)
}

/// Port of `isHash` (`src/verify/adapter.js:383`).
pub fn is_hash(str: serde_json::Value, algorithm: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_hash(str, Some(algorithm))
}

/// Port of `isJWT` (`src/verify/adapter.js:391`).
pub fn is_jwt(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_jwt(str)
}

/// Port of `isJSON` (`src/verify/adapter.js:400`).
pub fn is_json(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_json(str, Some(options))
}

/// Port of `isEmpty` (`src/verify/adapter.js:409`).
pub fn is_empty(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_empty(str, Some(options))
}

/// Port of `isLength` (`src/verify/adapter.js:419`).
pub fn is_length(
    str: serde_json::Value,
    options: serde_json::Value,
    max: serde_json::Value,
) -> Result<bool, String> {
    validatorjs_verify::fns::is_length(str, Some(options), Some(max))
}

/// Port of `isLocale` (`src/verify/adapter.js:427`).
pub fn is_locale(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_locale(str)
}

/// Port of `isByteLength` (`src/verify/adapter.js:437`).
pub fn is_byte_length(
    str: serde_json::Value,
    options: serde_json::Value,
    max: serde_json::Value,
) -> Result<bool, String> {
    validatorjs_verify::fns::is_byte_length(str, Some(options), Some(max))
}

/// Port of `isULID` (`src/verify/adapter.js:445`).
pub fn is_ulid(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_ulid(str)
}

/// Port of `isUUID` (`src/verify/adapter.js:454`).
pub fn is_uuid(str: serde_json::Value, version: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_uuid(str, Some(version))
}

/// Port of `isMongoId` (`src/verify/adapter.js:462`).
pub fn is_mongo_id(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_mongo_id(str)
}

/// Port of `isAfter` (`src/verify/adapter.js:471`).
pub fn is_after(date: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_after(date, Some(options))
}

/// Port of `isBefore` (`src/verify/adapter.js:480`).
pub fn is_before(date: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_before(date, Some(options))
}

/// Port of `isIn` (`src/verify/adapter.js:489`).
pub fn is_in(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_in(str, Some(options))
}

/// Port of `isLuhnNumber` (`src/verify/adapter.js:497`).
pub fn is_luhn_number(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_luhn_number(str)
}

/// Port of `isCreditCard` (`src/verify/adapter.js:506`).
pub fn is_credit_card(card: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_credit_card(card, Some(options))
}

/// Port of `isIdentityCard` (`src/verify/adapter.js:515`).
pub fn is_identity_card(str: serde_json::Value, locale: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_identity_card(str, Some(locale))
}

/// Port of `isEAN` (`src/verify/adapter.js:523`).
pub fn is_ean(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_ean(str)
}

/// Port of `isISIN` (`src/verify/adapter.js:531`).
pub fn is_isin(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_isin(str)
}

/// Port of `isISBN` (`src/verify/adapter.js:540`).
pub fn is_isbn(isbn: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_isbn(isbn, Some(options))
}

/// Port of `isISSN` (`src/verify/adapter.js:549`).
pub fn is_issn(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_issn(str, Some(options))
}

/// Port of `isMobilePhone` (`src/verify/adapter.js:559`).
pub fn is_mobile_phone(
    str: serde_json::Value,
    locale: serde_json::Value,
    options: serde_json::Value,
) -> Result<bool, String> {
    validatorjs_verify::fns::is_mobile_phone(str, Some(locale), Some(options))
}

/// Port of `isPostalCode` (`src/verify/adapter.js:568`).
pub fn is_postal_code(str: serde_json::Value, locale: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_postal_code(str, Some(locale))
}

/// Port of `isEthereumAddress` (`src/verify/adapter.js:576`).
pub fn is_ethereum_address(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_ethereum_address(str)
}

/// Port of `isCurrency` (`src/verify/adapter.js:585`).
pub fn is_currency(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_currency(str, Some(options))
}

/// Port of `isBtcAddress` (`src/verify/adapter.js:593`).
pub fn is_btc_address(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_btc_address(str)
}

/// Port of `isISO6346` (`src/verify/adapter.js:601`).
pub fn is_iso6346(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_iso6346(str)
}

/// Port of `isISO6391` (`src/verify/adapter.js:609`).
pub fn is_iso6391(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_iso6391(str)
}

/// Port of `isISO8601` (`src/verify/adapter.js:618`).
pub fn is_iso8601(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_iso8601(str, Some(options))
}

/// Port of `isISO15924` (`src/verify/adapter.js:626`).
pub fn is_iso15924(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_iso15924(str)
}

/// Port of `isRFC3339` (`src/verify/adapter.js:634`).
pub fn is_rfc3339(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_rfc3339(str)
}

/// Port of `isISO31661Alpha2` (`src/verify/adapter.js:643`).
pub fn is_iso31661_alpha2(
    str: serde_json::Value,
    options: serde_json::Value,
) -> Result<bool, String> {
    validatorjs_verify::fns::is_iso31661_alpha2(str, Some(options))
}

/// Port of `isISO31661Alpha3` (`src/verify/adapter.js:652`).
pub fn is_iso31661_alpha3(
    str: serde_json::Value,
    options: serde_json::Value,
) -> Result<bool, String> {
    validatorjs_verify::fns::is_iso31661_alpha3(str, Some(options))
}

/// Port of `isISO31661Numeric` (`src/verify/adapter.js:660`).
pub fn is_iso31661_numeric(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_iso31661_numeric(str)
}

/// Port of `isISO4217` (`src/verify/adapter.js:668`).
pub fn is_iso4217(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_iso4217(str)
}

/// Port of `isBase32` (`src/verify/adapter.js:677`).
pub fn is_base32(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_base32(str, Some(options))
}

/// Port of `isBase58` (`src/verify/adapter.js:685`).
pub fn is_base58(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_base58(str)
}

/// Port of `isBase64` (`src/verify/adapter.js:694`).
pub fn is_base64(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_base64(str, Some(options))
}

/// Port of `isDataURI` (`src/verify/adapter.js:702`).
pub fn is_data_uri(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_data_uri(str)
}

/// Port of `isMagnetURI` (`src/verify/adapter.js:710`).
pub fn is_magnet_uri(url: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_magnet_uri(url)
}

/// Port of `isMailtoURI` (`src/verify/adapter.js:719`).
pub fn is_mailto_uri(url: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_mailto_uri(url, Some(options))
}

/// Port of `isMimeType` (`src/verify/adapter.js:727`).
pub fn is_mime_type(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_mime_type(str)
}

/// Port of `isLatLong` (`src/verify/adapter.js:736`).
pub fn is_lat_long(str: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_lat_long(str, Some(options))
}

/// Port of `ltrim` (`src/verify/adapter.js:745`).
pub fn ltrim(str: serde_json::Value, chars: serde_json::Value) -> Result<String, String> {
    validatorjs_verify::fns::ltrim(str, Some(chars))
}

/// Port of `rtrim` (`src/verify/adapter.js:754`).
pub fn rtrim(str: serde_json::Value, chars: serde_json::Value) -> Result<String, String> {
    validatorjs_verify::fns::rtrim(str, Some(chars))
}

/// Port of `trim` (`src/verify/adapter.js:763`).
pub fn trim(str: serde_json::Value, chars: serde_json::Value) -> Result<String, String> {
    validatorjs_verify::fns::trim(str, Some(chars))
}

/// Port of `escape` (`src/verify/adapter.js:771`).
pub fn escape(str: serde_json::Value) -> Result<String, String> {
    validatorjs_verify::fns::escape(str)
}

/// Port of `unescape` (`src/verify/adapter.js:779`).
pub fn unescape(str: serde_json::Value) -> Result<String, String> {
    validatorjs_verify::fns::unescape(str)
}

/// Port of `stripLow` (`src/verify/adapter.js:788`).
pub fn strip_low(
    str: serde_json::Value,
    keep_new_lines: serde_json::Value,
) -> Result<String, String> {
    validatorjs_verify::fns::strip_low(str, Some(keep_new_lines))
}

/// Port of `whitelist` (`src/verify/adapter.js:797`).
pub fn whitelist(str: serde_json::Value, chars: serde_json::Value) -> Result<String, String> {
    validatorjs_verify::fns::whitelist(str, Some(chars))
}

/// Port of `blacklist` (`src/verify/adapter.js:806`).
pub fn blacklist(str: serde_json::Value, chars: serde_json::Value) -> Result<String, String> {
    validatorjs_verify::fns::blacklist(str, Some(chars))
}

/// Port of `isWhitelisted` (`src/verify/adapter.js:815`).
pub fn is_whitelisted(str: serde_json::Value, chars: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_whitelisted(str, Some(chars))
}

/// Port of `normalizeEmail` (`src/verify/adapter.js:824`).
pub fn normalize_email(
    email: serde_json::Value,
    options: serde_json::Value,
) -> Result<serde_json::Value, String> {
    validatorjs_verify::fns::normalize_email(email, Some(options))
}

/// Port of `isSlug` (`src/verify/adapter.js:832`).
pub fn is_slug(str: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_slug(str)
}

/// Port of `isStrongPassword` (`src/verify/adapter.js:841`).
pub fn is_strong_password(
    str: serde_json::Value,
    options: serde_json::Value,
) -> Result<serde_json::Value, String> {
    validatorjs_verify::fns::is_strong_password(str, Some(options))
}

/// Port of `isTaxID` (`src/verify/adapter.js:850`).
pub fn is_tax_id(str: serde_json::Value, locale: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_tax_id(str, Some(locale))
}

/// Port of `isDate` (`src/verify/adapter.js:859`).
pub fn is_date(input: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_date(input, Some(options))
}

/// Port of `isTime` (`src/verify/adapter.js:868`).
pub fn is_time(input: serde_json::Value, options: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_time(input, Some(options))
}

/// Port of `isLicensePlate` (`src/verify/adapter.js:877`).
pub fn is_license_plate(str: serde_json::Value, locale: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_license_plate(str, Some(locale))
}

/// Port of `isVAT` (`src/verify/adapter.js:886`).
pub fn is_vat(str: serde_json::Value, country_code: serde_json::Value) -> Result<bool, String> {
    validatorjs_verify::fns::is_vat(str, Some(country_code))
}

/// Port of `locales` (`src/verify/adapter.js:894`).
pub fn locales(name: String) -> Result<Vec<String>, String> {
    validatorjs_verify::fns::locales(name)
}
