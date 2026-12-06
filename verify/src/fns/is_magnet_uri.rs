use crate::*;

/// `isMagnetURI`.
pub fn is_magnet_uri(url: Value) -> Result<bool, String> {
    let s = assert_string(&url)?;
    Ok(validatorjs_rs::is_magnet_uri(&s))
}
