use crate::*;

/// validator.js's `util/toString`: `String(x)`, except that `null`, `undefined` and `NaN` give
/// the empty string.
pub(crate) fn validator_to_string(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(v) if as_js_number(v).is_some_and(f64::is_nan) => String::new(),
        Some(v) => js_string(v),
    }
}

/// `contains`: `str.split(toString(elem)).length > options.minOccurrences`.
pub fn contains(str: Value, elem: Option<Value>, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    let elem = validator_to_string(present(&elem));
    // `length > minOccurrences` compares numbers: a NaN bound never passes, a negative one
    // always does, a fractional one rounds down.
    let min = o.get("minOccurrences").map_or(1.0, to_number);
    if min.is_nan() {
        return Ok(false);
    }
    if min < 0.0 {
        return Ok(true);
    }
    let options = validatorjs_rs::ContainsOptions {
        ignore_case: o.flag("ignoreCase", false),
        min_occurrences: min.floor().min(usize::MAX as f64) as usize,
    };
    Ok(validatorjs_rs::contains(&s, &elem, &options))
}
