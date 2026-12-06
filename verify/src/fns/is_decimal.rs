use crate::*;

/// `isDecimal`: `(str, options)`, merged over `{ force_decimal: false, decimal_digits: '1,',
/// locale: 'en-US' }`; the locale and digits are used as strings.
pub fn is_decimal(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    let options = validatorjs_rs::DecimalOptions {
        force_decimal: o.flag("force_decimal", false),
        decimal_digits: o.string("decimal_digits", "1,"),
        locale: o.string("locale", "en-US"),
    };
    validatorjs_rs::is_decimal(&s, &options).map_err(lib_err)
}
