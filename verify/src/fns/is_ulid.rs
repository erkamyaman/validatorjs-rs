use crate::*;

/// `isULID`.
pub fn is_ulid(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_ulid(&s))
}
