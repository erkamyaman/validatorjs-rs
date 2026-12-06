use crate::*;

/// `escape`.
pub fn escape(str: Value) -> Result<String, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::escape(&s))
}
