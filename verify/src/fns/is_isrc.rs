use crate::*;

/// `isISRC`.
pub fn is_isrc(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_isrc(&s))
}
