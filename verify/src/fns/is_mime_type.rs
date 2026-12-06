use crate::*;

/// `isMimeType`.
pub fn is_mime_type(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_mime_type(&s))
}
