use crate::*;

/// `isNumeric`: `options.locale` is read when truthy, as `decimal[options.locale]`.
pub fn is_numeric(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    let options = validatorjs_rs::NumericOptions {
        no_symbols: o.flag("no_symbols", false),
        locale: o.get("locale").filter(|v| truthy(v)).map(js_string),
    };
    Ok(validatorjs_rs::is_numeric(&s, &options))
}
