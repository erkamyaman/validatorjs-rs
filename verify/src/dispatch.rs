//! Calls a function by its validator.js name with the recorded arguments.

use crate::{Value, fns, number_value};

fn arg(args: &[Value], i: usize) -> Value {
    args.get(i)
        .cloned()
        .unwrap_or_else(|| serde_json::json!({ "$undefined": true }))
}

/// `Ok` with the JS result, or `Err("Class: message")`. `None` for an unknown name.
pub fn call(name: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match name {
        "toDate" => {
            fns::to_date(arg(args, 0)).map(|x: Option<f64>| x.map_or(Value::Null, number_value))
        }
        "toFloat" => fns::to_float(arg(args, 0)).map(number_value),
        "toInt" => fns::to_int(arg(args, 0), args.get(1).cloned()).map(number_value),
        "toBoolean" => fns::to_boolean(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "equals" => fns::equals(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "contains" => {
            fns::contains(arg(args, 0), args.get(1).cloned(), args.get(2).cloned()).map(Value::Bool)
        }
        "matches" => {
            fns::matches(arg(args, 0), args.get(1).cloned(), args.get(2).cloned()).map(Value::Bool)
        }
        "isEmail" => fns::is_email(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isURL" => fns::is_url(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isMACAddress" => fns::is_mac_address(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isIP" => fns::is_ip(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isIPRange" => fns::is_ip_range(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isFQDN" => fns::is_fqdn(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isBoolean" => fns::is_boolean(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isIBAN" => fns::is_iban(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isBIC" => fns::is_bic(arg(args, 0)).map(Value::Bool),
        "isAbaRouting" => fns::is_aba_routing(arg(args, 0)).map(Value::Bool),
        "isAlpha" => {
            fns::is_alpha(arg(args, 0), args.get(1).cloned(), args.get(2).cloned()).map(Value::Bool)
        }
        "isAlphanumeric" => {
            fns::is_alphanumeric(arg(args, 0), args.get(1).cloned(), args.get(2).cloned())
                .map(Value::Bool)
        }
        "isNumeric" => fns::is_numeric(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isPassportNumber" => {
            fns::is_passport_number(arg(args, 0), args.get(1).cloned()).map(Value::Bool)
        }
        "isPort" => fns::is_port(arg(args, 0)).map(Value::Bool),
        "isLowercase" => fns::is_lowercase(arg(args, 0)).map(Value::Bool),
        "isUppercase" => fns::is_uppercase(arg(args, 0)).map(Value::Bool),
        "isAscii" => fns::is_ascii(arg(args, 0)).map(Value::Bool),
        "isFullWidth" => fns::is_full_width(arg(args, 0)).map(Value::Bool),
        "isHalfWidth" => fns::is_half_width(arg(args, 0)).map(Value::Bool),
        "isVariableWidth" => fns::is_variable_width(arg(args, 0)).map(Value::Bool),
        "isMultibyte" => fns::is_multibyte(arg(args, 0)).map(Value::Bool),
        "isSemVer" => fns::is_sem_ver(arg(args, 0)).map(Value::Bool),
        "isSurrogatePair" => fns::is_surrogate_pair(arg(args, 0)).map(Value::Bool),
        "isInt" => fns::is_int(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isIMEI" => fns::is_imei(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isFloat" => fns::is_float(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isDecimal" => fns::is_decimal(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isHexadecimal" => fns::is_hexadecimal(arg(args, 0)).map(Value::Bool),
        "isOctal" => fns::is_octal(arg(args, 0)).map(Value::Bool),
        "isDivisibleBy" => {
            fns::is_divisible_by(arg(args, 0), args.get(1).cloned()).map(Value::Bool)
        }
        "isHexColor" => fns::is_hex_color(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isRgbColor" => fns::is_rgb_color(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isHSL" => fns::is_hsl(arg(args, 0)).map(Value::Bool),
        "isISRC" => fns::is_isrc(arg(args, 0)).map(Value::Bool),
        "isMD5" => fns::is_md5(arg(args, 0)).map(Value::Bool),
        "isHash" => fns::is_hash(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isJWT" => fns::is_jwt(arg(args, 0)).map(Value::Bool),
        "isJSON" => fns::is_json(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isEmpty" => fns::is_empty(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isLength" => fns::is_length(arg(args, 0), args.get(1).cloned(), args.get(2).cloned())
            .map(Value::Bool),
        "isLocale" => fns::is_locale(arg(args, 0)).map(Value::Bool),
        "isByteLength" => {
            fns::is_byte_length(arg(args, 0), args.get(1).cloned(), args.get(2).cloned())
                .map(Value::Bool)
        }
        "isULID" => fns::is_ulid(arg(args, 0)).map(Value::Bool),
        "isUUID" => fns::is_uuid(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isMongoId" => fns::is_mongo_id(arg(args, 0)).map(Value::Bool),
        "isAfter" => fns::is_after(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isBefore" => fns::is_before(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isIn" => fns::is_in(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isLuhnNumber" => fns::is_luhn_number(arg(args, 0)).map(Value::Bool),
        "isCreditCard" => fns::is_credit_card(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isIdentityCard" => {
            fns::is_identity_card(arg(args, 0), args.get(1).cloned()).map(Value::Bool)
        }
        "isEAN" => fns::is_ean(arg(args, 0)).map(Value::Bool),
        "isISIN" => fns::is_isin(arg(args, 0)).map(Value::Bool),
        "isISBN" => fns::is_isbn(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isISSN" => fns::is_issn(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isMobilePhone" => {
            fns::is_mobile_phone(arg(args, 0), args.get(1).cloned(), args.get(2).cloned())
                .map(Value::Bool)
        }
        "isPostalCode" => fns::is_postal_code(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isEthereumAddress" => fns::is_ethereum_address(arg(args, 0)).map(Value::Bool),
        "isCurrency" => fns::is_currency(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isBtcAddress" => fns::is_btc_address(arg(args, 0)).map(Value::Bool),
        "isISO6346" => fns::is_iso6346(arg(args, 0)).map(Value::Bool),
        "isISO6391" => fns::is_iso6391(arg(args, 0)).map(Value::Bool),
        "isISO8601" => fns::is_iso8601(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isISO15924" => fns::is_iso15924(arg(args, 0)).map(Value::Bool),
        "isRFC3339" => fns::is_rfc3339(arg(args, 0)).map(Value::Bool),
        "isISO31661Alpha2" => {
            fns::is_iso31661_alpha2(arg(args, 0), args.get(1).cloned()).map(Value::Bool)
        }
        "isISO31661Alpha3" => {
            fns::is_iso31661_alpha3(arg(args, 0), args.get(1).cloned()).map(Value::Bool)
        }
        "isISO31661Numeric" => fns::is_iso31661_numeric(arg(args, 0)).map(Value::Bool),
        "isISO4217" => fns::is_iso4217(arg(args, 0)).map(Value::Bool),
        "isBase32" => fns::is_base32(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isBase58" => fns::is_base58(arg(args, 0)).map(Value::Bool),
        "isBase64" => fns::is_base64(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isDataURI" => fns::is_data_uri(arg(args, 0)).map(Value::Bool),
        "isMagnetURI" => fns::is_magnet_uri(arg(args, 0)).map(Value::Bool),
        "isMailtoURI" => fns::is_mailto_uri(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isMimeType" => fns::is_mime_type(arg(args, 0)).map(Value::Bool),
        "isLatLong" => fns::is_lat_long(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "ltrim" => fns::ltrim(arg(args, 0), args.get(1).cloned()).map(Value::String),
        "rtrim" => fns::rtrim(arg(args, 0), args.get(1).cloned()).map(Value::String),
        "trim" => fns::trim(arg(args, 0), args.get(1).cloned()).map(Value::String),
        "escape" => fns::escape(arg(args, 0)).map(Value::String),
        "unescape" => fns::unescape(arg(args, 0)).map(Value::String),
        "stripLow" => fns::strip_low(arg(args, 0), args.get(1).cloned()).map(Value::String),
        "whitelist" => fns::whitelist(arg(args, 0), args.get(1).cloned()).map(Value::String),
        "blacklist" => fns::blacklist(arg(args, 0), args.get(1).cloned()).map(Value::String),
        "isWhitelisted" => fns::is_whitelisted(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "normalizeEmail" => fns::normalize_email(arg(args, 0), args.get(1).cloned()),
        "isSlug" => fns::is_slug(arg(args, 0)).map(Value::Bool),
        "isStrongPassword" => fns::is_strong_password(arg(args, 0), args.get(1).cloned()),
        "isTaxID" => fns::is_tax_id(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isDate" => fns::is_date(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isTime" => fns::is_time(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "isLicensePlate" => {
            fns::is_license_plate(arg(args, 0), args.get(1).cloned()).map(Value::Bool)
        }
        "isVAT" => fns::is_vat(arg(args, 0), args.get(1).cloned()).map(Value::Bool),
        "locales" => fns::locales(arg(args, 0).as_str().unwrap_or_default().to_string())
            .map(|v: Vec<String>| Value::from(v)),
        _ => return None,
    })
}

/// Every name `call` knows.
pub const NAMES: &[&str] = &[
    "toDate",
    "toFloat",
    "toInt",
    "toBoolean",
    "equals",
    "contains",
    "matches",
    "isEmail",
    "isURL",
    "isMACAddress",
    "isIP",
    "isIPRange",
    "isFQDN",
    "isBoolean",
    "isIBAN",
    "isBIC",
    "isAbaRouting",
    "isAlpha",
    "isAlphanumeric",
    "isNumeric",
    "isPassportNumber",
    "isPort",
    "isLowercase",
    "isUppercase",
    "isAscii",
    "isFullWidth",
    "isHalfWidth",
    "isVariableWidth",
    "isMultibyte",
    "isSemVer",
    "isSurrogatePair",
    "isInt",
    "isIMEI",
    "isFloat",
    "isDecimal",
    "isHexadecimal",
    "isOctal",
    "isDivisibleBy",
    "isHexColor",
    "isRgbColor",
    "isHSL",
    "isISRC",
    "isMD5",
    "isHash",
    "isJWT",
    "isJSON",
    "isEmpty",
    "isLength",
    "isLocale",
    "isByteLength",
    "isULID",
    "isUUID",
    "isMongoId",
    "isAfter",
    "isBefore",
    "isIn",
    "isLuhnNumber",
    "isCreditCard",
    "isIdentityCard",
    "isEAN",
    "isISIN",
    "isISBN",
    "isISSN",
    "isMobilePhone",
    "isPostalCode",
    "isEthereumAddress",
    "isCurrency",
    "isBtcAddress",
    "isISO6346",
    "isISO6391",
    "isISO8601",
    "isISO15924",
    "isRFC3339",
    "isISO31661Alpha2",
    "isISO31661Alpha3",
    "isISO31661Numeric",
    "isISO4217",
    "isBase32",
    "isBase58",
    "isBase64",
    "isDataURI",
    "isMagnetURI",
    "isMailtoURI",
    "isMimeType",
    "isLatLong",
    "ltrim",
    "rtrim",
    "trim",
    "escape",
    "unescape",
    "stripLow",
    "whitelist",
    "blacklist",
    "isWhitelisted",
    "normalizeEmail",
    "isSlug",
    "isStrongPassword",
    "isTaxID",
    "isDate",
    "isTime",
    "isLicensePlate",
    "isVAT",
    "locales",
];
