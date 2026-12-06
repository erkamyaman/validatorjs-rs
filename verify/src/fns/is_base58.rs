use crate::*;

/// `isBase58`.
pub fn is_base58(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_base58(&s))
}
