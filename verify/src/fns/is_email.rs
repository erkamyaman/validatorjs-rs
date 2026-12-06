use crate::*;

/// The `isEmail` options as `merge` leaves them (also `isMailtoURI`'s).
pub(crate) fn email_options(o: &Opts) -> Result<validatorjs_rs::EmailOptions, String> {
    let host_list = |key: &str| match o.get(key) {
        Some(Value::Null) => Err(type_error(
            "Cannot read properties of null (reading 'length')",
        )),
        Some(v) => Ok(super::is_url::host_list(v)),
        None => Ok(Vec::new()),
    };
    Ok(validatorjs_rs::EmailOptions {
        allow_display_name: o.flag("allow_display_name", false),
        require_display_name: o.flag("require_display_name", false),
        allow_utf8_local_part: o.flag("allow_utf8_local_part", true),
        require_tld: o.flag("require_tld", true),
        allow_underscores: o.flag("allow_underscores", false),
        allow_ip_domain: o.flag("allow_ip_domain", false),
        domain_specific_validation: o.flag("domain_specific_validation", false),
        blacklisted_chars: o
            .get("blacklisted_chars")
            .filter(|v| truthy(v))
            .map(js_string)
            .unwrap_or_default(),
        ignore_max_length: o.flag("ignore_max_length", false),
        host_blacklist: host_list("host_blacklist")?,
        host_whitelist: host_list("host_whitelist")?,
    })
}

/// `isEmail`.
pub fn is_email(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let options = email_options(&Opts::from_arg(&options))?;
    Ok(validatorjs_rs::is_email(&s, &options))
}
