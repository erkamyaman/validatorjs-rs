use crate::*;

/// `isHexColor`.
pub fn is_hex_color(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    let options = validatorjs_rs::HexColorOptions {
        require_hashtag: o.flag("require_hashtag", false),
    };
    Ok(validatorjs_rs::is_hex_color(&s, &options))
}
