use crate::*;

/// `isHexadecimal`.
pub fn is_hexadecimal(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_hexadecimal(&s))
}
