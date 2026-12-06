use crate::*;

/// `toFloat`.
pub fn to_float(str: Value) -> Result<f64, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::to_float(&s))
}
