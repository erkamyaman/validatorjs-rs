use crate::*;

/// `isLocale`.
pub fn is_locale(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_locale(&s))
}
