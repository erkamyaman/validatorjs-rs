use crate::*;

/// `toBoolean`.
pub fn to_boolean(str: Value, strict: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let strict = present(&strict).is_some_and(truthy);
    Ok(validatorjs_rs::to_boolean(&s, strict))
}
