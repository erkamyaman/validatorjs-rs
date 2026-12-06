use crate::*;

/// `isPort`.
pub fn is_port(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_port(&s))
}
