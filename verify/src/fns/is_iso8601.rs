use crate::*;

/// `isISO8601`: `options` defaults to `{}` only when undefined, so `null` throws.
pub fn is_iso8601(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    if let Some(Value::Null) = present(&options) {
        return Err(type_error(
            "Cannot read properties of null (reading 'strictSeparator')",
        ));
    }
    let o = Opts::from_arg(&options);
    let options = validatorjs_rs::Iso8601Options {
        strict: o.flag("strict", false),
        strict_separator: o.flag("strictSeparator", false),
    };
    Ok(validatorjs_rs::is_iso8601(&s, &options))
}
