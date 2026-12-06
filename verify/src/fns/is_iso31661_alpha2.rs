use crate::*;

/// `isISO31661Alpha2`: `options` defaults to `{}` only when undefined. Each user-assigned code
/// is tested as `String(code)` but uppercased with its own `toUpperCase`.
pub fn is_iso31661_alpha2(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    if let Some(Value::Null) = present(&options) {
        return Err(type_error(
            "Cannot destructure property 'userAssignedCodes' of 'options' as it is null.",
        ));
    }
    let o = Opts::from_arg(&options);
    let mut user_assigned_codes = Vec::new();
    if let Some(codes) = o.get("userAssignedCodes").filter(|v| truthy(v)) {
        let Value::Array(codes) = codes else {
            return Err(type_error(
                "(userAssignedCodes || []).reduce is not a function",
            ));
        };
        for code in codes {
            match as_js_string(code) {
                Some(code) => user_assigned_codes.push(code),
                None => {
                    let text = js_string(code);
                    if text.len() == 2 && text.bytes().all(|b| b.is_ascii_alphabetic()) {
                        return Err(type_error("userAssignedCode.toUpperCase is not a function"));
                    }
                }
            }
        }
    }
    let options = validatorjs_rs::Iso31661Alpha2Options {
        user_assigned_codes,
    };
    Ok(validatorjs_rs::is_iso31661_alpha2(&s, &options))
}
