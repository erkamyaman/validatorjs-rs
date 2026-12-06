use crate::*;

/// `isISO15924`.
pub fn is_iso15924(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_iso15924(&s))
}
