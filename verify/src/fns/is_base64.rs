use crate::*;

/// The `isBase64` options: `padding` defaults to `!options.urlSafe`.
pub(crate) fn base64_options(o: &Opts) -> validatorjs_rs::Base64Options {
    let url_safe = o.flag("urlSafe", false);
    validatorjs_rs::Base64Options {
        url_safe,
        padding: o.flag("padding", !url_safe),
    }
}

/// `isBase64`.
pub fn is_base64(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    Ok(validatorjs_rs::is_base64(&s, &base64_options(&o)))
}
