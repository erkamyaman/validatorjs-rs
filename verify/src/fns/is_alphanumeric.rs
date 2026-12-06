use crate::*;

/// `isAlphanumeric`: `(str, locale = 'en-US', options = {})`, `options.ignore` a string.
pub fn is_alphanumeric(
    str: Value,
    locale: Option<Value>,
    options: Option<Value>,
) -> Result<bool, String> {
    let s = assert_string(&str)?;
    if options.as_ref().is_some_and(Value::is_null) {
        return Err(type_error(
            "Cannot destructure property 'ignore' of 'options' as it is null.",
        ));
    }
    let ignore = match Opts::from_arg(&options).get("ignore") {
        Some(v) if truthy(v) => match as_js_string(v) {
            Some(text) => Some(text),
            None => return Err("ignore should be instance of a String or RegExp".into()),
        },
        _ => None,
    };
    let locale = present(&locale).map_or_else(|| "en-US".to_string(), js_string);
    let options = validatorjs_rs::AlphanumericOptions { ignore };
    validatorjs_rs::is_alphanumeric(&s, &locale, &options).map_err(lib_err)
}
