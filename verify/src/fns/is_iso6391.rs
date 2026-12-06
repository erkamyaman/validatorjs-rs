use crate::*;

/// `isISO6391`.
pub fn is_iso6391(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_iso6391(&s))
}
