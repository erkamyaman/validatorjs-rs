use crate::*;

/// `isAbaRouting`.
pub fn is_aba_routing(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_aba_routing(&s))
}
