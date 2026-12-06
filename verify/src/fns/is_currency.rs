use crate::*;

/// `isCurrency`: string options become `String(x)` in the pattern, flags their truthiness,
/// `digits_after_decimal` each element's digit count.
pub fn is_currency(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    let d = validatorjs_rs::CurrencyOptions::default();
    let symbol = match o.get("symbol") {
        None => d.symbol,
        Some(Value::Null) => {
            return Err(type_error(
                "Cannot read properties of null (reading 'replace')",
            ));
        }
        Some(v) => {
            as_js_string(v).ok_or_else(|| type_error("options.symbol.replace is not a function"))?
        }
    };
    let digits_after_decimal = match o.get("digits_after_decimal") {
        None => d.digits_after_decimal,
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(as_js_number)
            .filter(|x| *x >= 0.0 && x.fract() == 0.0)
            .map(|x| x as usize)
            .collect(),
        Some(_) => {
            return Err(type_error(
                "options.digits_after_decimal.forEach is not a function",
            ));
        }
    };
    let options = validatorjs_rs::CurrencyOptions {
        symbol,
        require_symbol: o.flag("require_symbol", d.require_symbol),
        allow_space_after_symbol: o.flag("allow_space_after_symbol", d.allow_space_after_symbol),
        symbol_after_digits: o.flag("symbol_after_digits", d.symbol_after_digits),
        allow_negatives: o.flag("allow_negatives", d.allow_negatives),
        parens_for_negatives: o.flag("parens_for_negatives", d.parens_for_negatives),
        negative_sign_before_digits: o
            .flag("negative_sign_before_digits", d.negative_sign_before_digits),
        negative_sign_after_digits: o
            .flag("negative_sign_after_digits", d.negative_sign_after_digits),
        allow_negative_sign_placeholder: o.flag(
            "allow_negative_sign_placeholder",
            d.allow_negative_sign_placeholder,
        ),
        thousands_separator: o.string("thousands_separator", &d.thousands_separator),
        decimal_separator: o.string("decimal_separator", &d.decimal_separator),
        allow_decimal: o.flag("allow_decimal", d.allow_decimal),
        require_decimal: o.flag("require_decimal", d.require_decimal),
        digits_after_decimal,
        allow_space_after_digits: o.flag("allow_space_after_digits", d.allow_space_after_digits),
    };
    Ok(validatorjs_rs::is_currency(&s, &options))
}
