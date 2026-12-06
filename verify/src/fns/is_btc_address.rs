use crate::*;

/// `isBtcAddress`.
pub fn is_btc_address(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_btc_address(&s))
}
