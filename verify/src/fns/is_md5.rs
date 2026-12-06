use crate::*;

/// `isMD5`.
pub fn is_md5(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_md5(&s))
}
