use crate::*;

/// `isISO4217`.
pub fn is_iso4217(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_iso4217(&s))
}
