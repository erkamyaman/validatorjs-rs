use crate::*;

/// `unescape`.
pub fn unescape(str: Value) -> Result<String, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::unescape(&s))
}
