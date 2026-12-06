use crate::*;

/// `isMailtoURI`: the options go to `isEmail` for each address.
pub fn is_mailto_uri(url: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&url)?;
    let options = super::is_email::email_options(&Opts::from_arg(&options))?;
    Ok(validatorjs_rs::is_mailto_uri(&s, &options))
}
