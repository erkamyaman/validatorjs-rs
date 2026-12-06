use crate::*;

/// `ltrim`.
pub fn ltrim(str: Value, chars: Option<Value>) -> Result<String, String> {
    let s = assert_string(&str)?;
    let chars = super::ltrim::chars_arg(&chars)?;
    Ok(validatorjs_rs::ltrim(&s, chars.as_deref()))
}

/// The `chars` argument: only used when truthy, then `chars.replace(...)` needs a string.
pub(crate) fn chars_arg(chars: &Option<Value>) -> Result<Option<String>, String> {
    match present(chars).filter(|c| truthy(c)) {
        None => Ok(None),
        Some(c) => match as_js_string(c) {
            Some(s) => Ok(Some(s)),
            None => Err(type_error("chars.replace is not a function")),
        },
    }
}
