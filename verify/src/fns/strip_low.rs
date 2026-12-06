use crate::*;

/// `stripLow`.
pub fn strip_low(str: Value, keep_new_lines: Option<Value>) -> Result<String, String> {
    let s = assert_string(&str)?;
    let keep = present(&keep_new_lines).is_some_and(truthy);
    Ok(validatorjs_rs::strip_low(&s, keep))
}
