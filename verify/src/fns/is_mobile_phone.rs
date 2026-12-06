use crate::*;

/// `isMobilePhone`: `(str, locale, options)`, the locale a string, an array of locales, `'any'`
/// or anything falsy (also any).
pub fn is_mobile_phone(
    str: Value,
    locale: Option<Value>,
    options: Option<Value>,
) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    let options = validatorjs_rs::MobilePhoneOptions {
        strict_mode: o.flag("strictMode", false),
    };
    let locale = locale.unwrap_or_else(|| serde_json::json!({ "$undefined": true }));
    if let Value::Array(items) = &locale {
        let keys: Vec<String> = items.iter().map(js_string).collect();
        return Ok(validatorjs_rs::is_mobile_phone_any_of(&s, &keys, &options));
    }
    let key = if truthy(&locale) {
        js_string(&locale)
    } else {
        String::new()
    };
    validatorjs_rs::is_mobile_phone(&s, &key, &options).map_err(lib_err)
}
