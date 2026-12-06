use crate::*;

/// `isEthereumAddress`.
pub fn is_ethereum_address(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_ethereum_address(&s))
}
