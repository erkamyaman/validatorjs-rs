use crate::*;

/// `isVariableWidth`.
pub fn is_variable_width(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_variable_width(&s))
}
