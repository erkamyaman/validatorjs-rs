use crate::*;

/// `toInt`: `parseInt(str, radix || 10)`.
pub fn to_int(str: Value, radix: Option<Value>) -> Result<f64, String> {
    let s = assert_string(&str)?;
    let radix = match present(&radix) {
        Some(r) if truthy(r) => js::to_int32(to_number(r)),
        _ => 10,
    };
    Ok(validatorjs_rs::to_int(&s, radix))
}
