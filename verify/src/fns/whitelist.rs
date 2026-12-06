use crate::*;

/// `whitelist`: `chars` goes into `new RegExp(`[^${chars}]+`, 'g')` as `String(chars)`.
pub fn whitelist(str: Value, chars: Option<Value>) -> Result<String, String> {
    let s = assert_string(&str)?;
    let chars = present(&chars).map_or_else(|| "undefined".to_string(), js_string);
    validatorjs_rs::whitelist(&s, &chars)
        .ok_or_else(|| super::matches::invalid_regex(&format!("[^{chars}]+"), "g"))
}
