use crate::*;

/// `isISO6346`.
pub fn is_iso6346(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_iso6346(&s))
}
