use crate::*;

/// `trim`.
pub fn trim(str: Value, chars: Option<Value>) -> Result<String, String> {
    let s = assert_string(&str)?;
    let chars = super::ltrim::chars_arg(&chars)?;
    Ok(validatorjs_rs::trim(&s, chars.as_deref()))
}
