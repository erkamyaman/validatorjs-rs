use crate::*;
use validatorjs_rs::PASSPORT_NUMBER_LOCALES;

/// `isPassportNumber`: `(str, countryCode)`. validator.js checks `countryCode.toUpperCase() in`
/// its table but then reads the table with `countryCode` as given.
pub fn is_passport_number(str: Value, country_code: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let code = match country_code.as_ref().filter(|v| !is_undefined(v)) {
        None => {
            return Err(type_error(
                "Cannot read properties of undefined (reading 'toUpperCase')",
            ));
        }
        Some(Value::Null) => {
            return Err(type_error(
                "Cannot read properties of null (reading 'toUpperCase')",
            ));
        }
        Some(v) => match as_js_string(v) {
            Some(code) => code,
            None => return Err(type_error("countryCode.toUpperCase is not a function")),
        },
    };
    let known = |c: &str| PASSPORT_NUMBER_LOCALES.contains(&c);
    if known(&code.to_uppercase()) && !known(&code) {
        return Err(type_error(
            "Cannot read properties of undefined (reading 'test')",
        ));
    }
    Ok(validatorjs_rs::is_passport_number(&s, &code))
}
