use crate::*;

/// `isPostalCode`: `(str, locale)`, the locale looked up with `in` and compared with `=== 'any'`.
pub fn is_postal_code(str: Value, locale: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let locale = locale.unwrap_or_else(|| serde_json::json!({ "$undefined": true }));
    let key = js_string(&locale);
    if key == "any" && as_js_string(&locale).is_none() {
        return Err(lib_err(validatorjs_rs::Error::InvalidLocale(key)));
    }
    validatorjs_rs::is_postal_code(&s, &key).map_err(lib_err)
}
