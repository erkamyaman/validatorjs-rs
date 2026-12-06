use crate::*;

/// `isEmpty`.
pub fn is_empty(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    let options = validatorjs_rs::EmptyOptions {
        ignore_whitespace: o.flag("ignore_whitespace", false),
    };
    Ok(validatorjs_rs::is_empty(&s, &options))
}
