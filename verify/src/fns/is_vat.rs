use crate::*;

/// `isVAT`: `(str, countryCode)`, both checked with `assertString`.
pub fn is_vat(str: Value, country_code: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let code = country_code.unwrap_or_else(|| serde_json::json!({ "$undefined": true }));
    let code = assert_string(&code)?;
    validatorjs_rs::is_vat(&s, &code).map_err(lib_err)
}
