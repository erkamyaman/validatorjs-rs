use super::is_uuid::object_prototype_key;
use crate::*;
use validatorjs_rs::{HourFormat, TimeMode, TimeOptions};

/// `isTime`: `false` for a non-string input; `hourFormat` and `mode` index validator.js's
/// table of regexes, so other values throw as the lookup does.
pub fn is_time(input: Value, options: Option<Value>) -> Result<bool, String> {
    let o = Opts::from_arg(&options);
    let hour_format = o.string("hourFormat", "hour24");
    let mode = o.string("mode", "default");
    let Some(s) = as_js_string(&input) else {
        return Ok(false);
    };
    let hour_format = match hour_format.as_str() {
        "hour24" => HourFormat::Hour24,
        "hour12" => HourFormat::Hour12,
        key if object_prototype_key(key) => {
            return Err(type_error(
                "Cannot read properties of undefined (reading 'test')",
            ));
        }
        _ => {
            return Err(type_error(format!(
                "Cannot read properties of undefined (reading '{mode}')"
            )));
        }
    };
    let mode = match mode.as_str() {
        "default" => TimeMode::Default,
        "withSeconds" => TimeMode::WithSeconds,
        "withOptionalSeconds" => TimeMode::WithOptionalSeconds,
        key if object_prototype_key(key) => {
            return Err(type_error(
                "formats[options.hourFormat][options.mode].test is not a function",
            ));
        }
        _ => {
            return Err(type_error(
                "Cannot read properties of undefined (reading 'test')",
            ));
        }
    };
    Ok(validatorjs_rs::is_time(
        &s,
        &TimeOptions { hour_format, mode },
    ))
}
