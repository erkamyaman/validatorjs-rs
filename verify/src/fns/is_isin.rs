use crate::*;

/// `isISIN`.
pub fn is_isin(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_isin(&s))
}
