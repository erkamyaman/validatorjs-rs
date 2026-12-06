use crate::*;

/// `isBase32`.
pub fn is_base32(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    let options = validatorjs_rs::Base32Options {
        crockford: o.flag("crockford", false),
    };
    Ok(validatorjs_rs::is_base32(&s, &options))
}
