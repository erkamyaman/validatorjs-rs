use crate::*;

/// `isUppercase`.
pub fn is_uppercase(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_uppercase(&s))
}
