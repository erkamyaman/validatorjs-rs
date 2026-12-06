use std::cmp::Ordering;

use crate::*;

/// `isInt`: `(str, options)`. Leading zeroes are refused only for `allow_leading_zeroes ===
/// false`; a bound counts when it is set and not null.
pub fn is_int(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    // `str >= bound` compares numbers for a number or boolean bound, and UTF-16 code units for
    // any other bound (a string, or an array or object turned into one); that answer becomes
    // no bound (passes) or a NaN bound (fails).
    let bound = |key: &str, passes: fn(Ordering) -> bool| -> Option<f64> {
        let v = o.get(key).filter(|v| !v.is_null())?;
        if matches!(type_of(v), "number" | "boolean") {
            return Some(to_number(v));
        }
        let order = s.encode_utf16().cmp(js_string(v).encode_utf16());
        (!passes(order)).then_some(f64::NAN)
    };
    let options = validatorjs_rs::IntOptions {
        allow_leading_zeroes: o.get("allow_leading_zeroes") != Some(&Value::Bool(false)),
        min: bound("min", Ordering::is_ge),
        max: bound("max", Ordering::is_le),
        gt: bound("gt", Ordering::is_gt),
        lt: bound("lt", Ordering::is_lt),
    };
    Ok(validatorjs_rs::is_int(&s, &options))
}
