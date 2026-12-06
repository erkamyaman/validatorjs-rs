use crate::*;

/// `isIMEI`.
pub fn is_imei(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    let options = validatorjs_rs::ImeiOptions {
        allow_hyphens: o.flag("allow_hyphens", false),
    };
    Ok(validatorjs_rs::is_imei(&s, &options))
}
