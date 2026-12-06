use crate::*;

/// `isHSL`.
pub fn is_hsl(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_hsl(&s))
}
