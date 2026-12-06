use crate::*;

/// `isMultibyte`.
pub fn is_multibyte(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_multibyte(&s))
}
