use crate::*;

/// `isRFC3339`.
pub fn is_rfc3339(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_rfc3339(&s))
}
