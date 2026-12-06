use crate::*;

/// `isOctal`.
pub fn is_octal(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_octal(&s))
}
