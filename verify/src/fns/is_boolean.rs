use crate::*;

/// `isBoolean`: `options` defaults only when `undefined`, so `null` throws reading `loose`.
pub fn is_boolean(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    if present(&options).is_some_and(Value::is_null) {
        return Err(type_error(
            "Cannot read properties of null (reading 'loose')",
        ));
    }
    let o = Opts::from_arg(&options);
    let options = validatorjs_rs::BooleanOptions {
        loose: o.flag("loose", false),
    };
    Ok(validatorjs_rs::is_boolean(&s, &options))
}
