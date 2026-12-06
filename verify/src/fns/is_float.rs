use crate::*;

/// `isFloat`: `(str, options)`, a bound counts when it is set and not null; it is compared as a
/// number.
pub fn is_float(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    let bound = |key: &str| o.get(key).filter(|v| !v.is_null()).map(to_number);
    let options = validatorjs_rs::FloatOptions {
        locale: o.get("locale").filter(|v| truthy(v)).map(js_string),
        min: bound("min"),
        max: bound("max"),
        gt: bound("gt"),
        lt: bound("lt"),
    };
    Ok(validatorjs_rs::is_float(&s, &options))
}
