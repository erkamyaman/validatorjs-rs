use crate::*;

/// `rtrim`.
pub fn rtrim(str: Value, chars: Option<Value>) -> Result<String, String> {
    let s = assert_string(&str)?;
    let chars = super::ltrim::chars_arg(&chars)?;
    Ok(validatorjs_rs::rtrim(&s, chars.as_deref()))
}
