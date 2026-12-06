use crate::*;

/// V8's `SyntaxError` for a regex that does not compile. The reason V8 gives is not
/// reproduced (no recorded case has one).
pub(crate) fn invalid_regex(source: &str, flags: &str) -> String {
    format!(
        "SyntaxError: Invalid regular expression: /{source}/{flags}: Invalid regular expression"
    )
}

/// `matches`: `new RegExp(pattern, modifiers)` reads both as `String(x)`, `undefined` as empty.
pub fn matches(
    str: Value,
    pattern: Option<Value>,
    modifiers: Option<Value>,
) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let pattern = present(&pattern).map_or_else(String::new, js_string);
    let flags = present(&modifiers).map_or_else(String::new, js_string);
    validatorjs_rs::matches(&s, &pattern, &flags).map_err(|e| match e {
        validatorjs_rs::InvalidRegExp::Flags => {
            format!("SyntaxError: Invalid flags supplied to RegExp constructor '{flags}'")
        }
        validatorjs_rs::InvalidRegExp::Pattern => {
            let source = if pattern.is_empty() {
                "(?:)"
            } else {
                pattern.as_str()
            };
            invalid_regex(source, &flags)
        }
    })
}
