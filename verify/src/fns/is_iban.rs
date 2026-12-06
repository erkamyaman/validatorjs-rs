use super::is_uuid::object_prototype_key;
use crate::*;
use validatorjs_rs::IBAN_LOCALES;

/// `isIBAN`: `options` defaults to `{}` only when undefined. A whitelist entry that is in the
/// country table without being that string (an inherited key like `toString`, or `["DK"]`)
/// passes validator.js's `in` check but never equals a code, so it is dropped.
pub fn is_iban(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    if let Some(Value::Null) = present(&options) {
        return Err(type_error(
            "Cannot read properties of null (reading 'whitelist')",
        ));
    }
    let o = Opts::from_arg(&options);
    let whitelist = match o.get("whitelist").filter(|v| truthy(v)) {
        None => None,
        Some(Value::Array(items)) => Some(
            items
                .iter()
                .filter_map(|item| {
                    let key = js_string(item);
                    let known = IBAN_LOCALES.contains(&key.as_str()) || object_prototype_key(&key);
                    match as_js_string(item) {
                        Some(code) if !object_prototype_key(&code) => Some(code),
                        _ if known => None,
                        _ => Some(key),
                    }
                })
                .collect::<Vec<_>>(),
        ),
        Some(_) => return Err(type_error("countryCodeArray.filter is not a function")),
    };
    let blacklist = match o.get("blacklist").filter(|v| truthy(v)) {
        None => None,
        Some(Value::Array(items)) => Some(items.iter().filter_map(as_js_string).collect()),
        Some(_) => {
            let country: String = s
                .chars()
                .filter(|c| !js::is_space(*c) && *c != '-')
                .collect::<String>()
                .to_uppercase()
                .chars()
                .take(2)
                .collect();
            let whitelist_passes = whitelist.as_ref().is_none_or(|w| {
                w.iter().all(|c| IBAN_LOCALES.contains(&c.as_str())) && w.contains(&country)
            });
            if whitelist_passes {
                return Err(type_error("arr.some is not a function"));
            }
            return Ok(false);
        }
    };
    let options = validatorjs_rs::IbanOptions {
        whitelist,
        blacklist,
    };
    Ok(validatorjs_rs::is_iban(&s, &options))
}
