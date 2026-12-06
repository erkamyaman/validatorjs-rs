use crate::*;

/// `isRgbColor`: `(str, options)`, or the older `(str, includePercentValues)`. A missing and an
/// explicit `undefined` second argument both count as missing.
pub fn is_rgb_color(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let mut opts = validatorjs_rs::RgbColorOptions::default();
    match present(&options) {
        None => {}
        Some(Value::Null) => {
            return Err(type_error(
                "Cannot read properties of null (reading 'allowSpaces')",
            ));
        }
        Some(v) if type_of(v) == "object" => {
            let o = Opts::new(Some(v));
            opts.allow_spaces = o.flag("allowSpaces", false);
            opts.include_percent_values = o.flag("includePercentValues", true);
        }
        Some(v) => opts.include_percent_values = truthy(v),
    }
    Ok(validatorjs_rs::is_rgb_color(&s, &opts))
}
