use crate::*;

/// `equals`: `str === comparison`, so a comparison that is not a string never matches.
pub fn equals(str: Value, comparison: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(present(&comparison)
        .and_then(as_js_string)
        .is_some_and(|c| validatorjs_rs::equals(&s, &c)))
}
