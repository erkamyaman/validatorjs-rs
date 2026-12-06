use crate::*;

/// `isJSON`.
pub fn is_json(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    let options = validatorjs_rs::JsonOptions {
        allow_primitives: o.flag("allow_primitives", false),
        allow_any_value: o.flag("allow_any_value", false),
    };
    Ok(validatorjs_rs::is_json(&s, &options))
}
