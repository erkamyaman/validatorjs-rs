use crate::*;

/// `isCreditCard`.
pub fn is_credit_card(card: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&card)?;
    if present(&options).is_some_and(Value::is_null) {
        return Err(type_error(
            "Cannot destructure property 'provider' of 'options' as it is null.",
        ));
    }
    let provider = match Opts::from_arg(&options)
        .get("provider")
        .filter(|v| truthy(v))
    {
        None => None,
        Some(v) => {
            let Some(p) = as_js_string(v) else {
                return Err(type_error("provider.toLowerCase is not a function"));
            };
            // `provider.toLowerCase() in cards` also finds `Object.prototype` members.
            if matches!(p.to_lowercase().as_str(), "constructor" | "__proto__") {
                return Err(type_error(
                    "cards[provider.toLowerCase(...)].test is not a function",
                ));
            }
            Some(p)
        }
    };
    let options = validatorjs_rs::CreditCardOptions { provider };
    validatorjs_rs::is_credit_card(&s, &options).map_err(lib_err)
}
