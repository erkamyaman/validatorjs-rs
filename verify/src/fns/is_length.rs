use crate::*;

/// `isLength`: `(str, options)`, or the older `(str, min, max)`.
pub fn is_length(str: Value, options: Option<Value>, max: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    if present(&options).is_some_and(Value::is_null) {
        return Err(type_error("Cannot read properties of null (reading 'min')"));
    }
    let o = Opts::from_arg(&options);
    let (min, max_arg) = if o.is_object() {
        (o.get("min"), o.get("max"))
    } else {
        (present(&options), present(&max))
    };
    // `len >= (min || 0)` and `len <= max` compare numbers, so a fractional bound rounds inward.
    let min = min.filter(|v| truthy(v)).map_or(0.0, to_number);
    if min.is_nan() {
        return Ok(false);
    }
    let max = match max_arg {
        None => None,
        Some(v) => {
            let m = to_number(v);
            if m.is_nan() || m < 0.0 {
                return Ok(false);
            }
            Some(m.floor().min(usize::MAX as f64) as usize)
        }
    };
    let discrete_lengths = o
        .get("discreteLengths")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(as_js_number)
                .filter(|x| *x >= 0.0 && x.fract() == 0.0)
                .map(|x| x as usize)
                .collect()
        });
    let options = validatorjs_rs::LengthOptions {
        min: min.max(0.0).ceil() as usize,
        max,
        discrete_lengths,
    };
    Ok(validatorjs_rs::is_length(&s, &options))
}
