use crate::*;

/// What `Date().toString()` gave in the recording (TZ=UTC, clock at 1700000000000 ms).
pub(crate) const RECORDED_NOW: &str =
    "Tue Nov 14 2023 22:13:20 GMT+0000 (Coordinated Universal Time)";

/// `(typeof options === 'object' ? options.comparisonDate : options) || Date().toString()`,
/// then `toDate` of it (whose `assertString` runs before the one on `date`).
pub(crate) fn comparison_date(options: &Option<Value>) -> Result<String, String> {
    let picked = match present(options) {
        Some(Value::Null) => {
            return Err(type_error(
                "Cannot read properties of null (reading 'comparisonDate')",
            ));
        }
        Some(v @ (Value::Object(_) | Value::Array(_))) if is_js_object(v) => {
            v.get("comparisonDate").filter(|c| !is_undefined(c))
        }
        other => other,
    };
    match picked {
        Some(c) if truthy(c) => assert_string(c),
        _ => Ok(RECORDED_NOW.to_string()),
    }
}

/// `isAfter`: `(date, options)`, or the older `(date, comparisonDate)`.
pub fn is_after(date: Value, options: Option<Value>) -> Result<bool, String> {
    let comparison = comparison_date(&options)?;
    let s = assert_string(&date)?;
    let options = validatorjs_rs::AfterOptions {
        comparison_date: Some(comparison),
    };
    Ok(validatorjs_rs::is_after(&s, &options))
}

/// `typeof v === 'object'` for a non-null value: a plain object (one whose only key is
/// `$undefined` but not `true` included) or an array.
pub(crate) fn is_js_object(v: &Value) -> bool {
    match v {
        Value::Array(_) => true,
        Value::Object(o) => {
            type_of(v) == "object" || (o.contains_key("$undefined") && !is_undefined(v))
        }
        _ => false,
    }
}
