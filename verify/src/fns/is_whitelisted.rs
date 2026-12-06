use crate::*;

/// `isWhitelisted`: `chars.indexOf(str[i])` for each code unit, last first. A string `chars`
/// finds the unit in it; an array finds an element equal to it (so only one-unit strings
/// count); anything else throws as soon as `str` has a character.
pub fn is_whitelisted(str: Value, chars: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let chars = match present(&chars) {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(as_js_string)
            .filter(|c| c.encode_utf16().count() == 1)
            .collect(),
        Some(v) if as_js_string(v).is_some() => as_js_string(v).unwrap_or_default(),
        _ if s.is_empty() => return Ok(true),
        None => {
            return Err(type_error(
                "Cannot read properties of undefined (reading 'indexOf')",
            ));
        }
        Some(Value::Null) => {
            return Err(type_error(
                "Cannot read properties of null (reading 'indexOf')",
            ));
        }
        Some(_) => return Err(type_error("chars.indexOf is not a function")),
    };
    Ok(validatorjs_rs::is_whitelisted(&s, &chars))
}
