use crate::*;

/// `isJWT`.
pub fn is_jwt(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_jwt(&s))
}
