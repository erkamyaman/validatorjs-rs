use crate::*;

/// `isSurrogatePair`.
pub fn is_surrogate_pair(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_surrogate_pair(&s))
}
