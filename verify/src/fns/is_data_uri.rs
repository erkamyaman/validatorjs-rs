use crate::*;

/// `isDataURI`.
pub fn is_data_uri(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_data_uri(&s))
}
