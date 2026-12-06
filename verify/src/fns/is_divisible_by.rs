use crate::*;

/// `isDivisibleBy`: `(str, num)`, the divisor read with `parseInt(num, 10)`.
pub fn is_divisible_by(str: Value, num: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let num = present(&num).map_or_else(|| "undefined".to_string(), js_string);
    Ok(validatorjs_rs::is_divisible_by(&s, js::parse_int(&num, 10)))
}
