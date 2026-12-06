use crate::*;

/// `isFullWidth`.
pub fn is_full_width(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_full_width(&s))
}
