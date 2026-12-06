use crate::*;

/// `isAscii`.
pub fn is_ascii(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_ascii(&s))
}
