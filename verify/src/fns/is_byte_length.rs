use crate::*;

/// `isByteLength`: `(str, options)`, or the older `(str, min, max)`.
pub fn is_byte_length(
    str: Value,
    options: Option<Value>,
    max: Option<Value>,
) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let (min, max) = match present(&options) {
        Some(Value::Null) => {
            return Err(type_error("Cannot read properties of null (reading 'min')"));
        }
        Some(v) if type_of(v) == "object" => {
            let o = Opts::new(Some(v));
            (
                Some(o.get("min").filter(|m| truthy(m)).map_or(0.0, to_number)),
                o.get("max").map(to_number),
            )
        }
        min => (min.map(to_number), present(&max).map(to_number)),
    };
    // `encodeURI` runs before the bounds are compared.
    if has_lone_surrogates(&str) {
        return Err("URIError: URI malformed".into());
    }
    // `len >= undefined` is false, as is any comparison with NaN.
    let Some(min) = min.filter(|m| !m.is_nan()) else {
        return Ok(false);
    };
    let max = match max {
        None => None,
        Some(m) if m.is_nan() || m < 0.0 => return Ok(false),
        Some(m) => Some(m.floor().min(usize::MAX as f64) as usize),
    };
    let options = validatorjs_rs::ByteLengthOptions {
        min: min.max(0.0).ceil().min(usize::MAX as f64) as usize,
        max,
    };
    Ok(validatorjs_rs::is_byte_length(&s, &options))
}
