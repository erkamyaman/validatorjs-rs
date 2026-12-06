use crate::*;

/// `isISO31661Numeric`.
pub fn is_iso31661_numeric(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_iso31661_numeric(&s))
}
