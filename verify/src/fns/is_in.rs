use crate::*;

/// `isIn`: an array is compared by `toString` of each element, an object by its own keys
/// (`hasOwnProperty`), a string by `indexOf`; anything else gives `false`.
pub fn is_in(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let options = match present(&options) {
        Some(Value::Array(items)) => validatorjs_rs::InOptions::OneOf(
            items
                .iter()
                .map(|x| super::contains::validator_to_string(Some(x).filter(|x| !is_undefined(x))))
                .collect(),
        ),
        Some(Value::Null) => {
            return Err(type_error(
                "Cannot read properties of null (reading 'hasOwnProperty')",
            ));
        }
        Some(v) if as_js_string(v).is_some() => {
            validatorjs_rs::InOptions::SubstringOf(as_js_string(v).unwrap_or_default())
        }
        Some(v @ Value::Object(o)) if super::is_after::is_js_object(v) => {
            if o.contains_key("hasOwnProperty") {
                return Err(type_error("options.hasOwnProperty is not a function"));
            }
            validatorjs_rs::InOptions::OneOf(o.keys().cloned().collect())
        }
        _ => return Ok(false),
    };
    Ok(validatorjs_rs::is_in(&s, &options))
}
