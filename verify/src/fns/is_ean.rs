use crate::*;

/// `isEAN`.
pub fn is_ean(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_ean(&s))
}
