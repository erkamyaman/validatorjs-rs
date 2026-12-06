use crate::*;

/// `isBIC`.
pub fn is_bic(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_bic(&s))
}
