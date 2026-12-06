use crate::*;

/// `isLowercase`.
pub fn is_lowercase(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_lowercase(&s))
}
