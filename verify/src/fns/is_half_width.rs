use crate::*;

/// `isHalfWidth`.
pub fn is_half_width(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_half_width(&s))
}
