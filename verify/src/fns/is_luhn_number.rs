use crate::*;

/// `isLuhnNumber`.
pub fn is_luhn_number(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_luhn_number(&s))
}
