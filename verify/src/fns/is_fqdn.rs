use crate::*;

/// The `isFQDN` options as `merge` leaves them on an options object (also `isURL`'s).
pub(crate) fn fqdn_options(o: &Opts) -> validatorjs_rs::FqdnOptions {
    validatorjs_rs::FqdnOptions {
        require_tld: o.flag("require_tld", true),
        allow_underscores: o.flag("allow_underscores", false),
        allow_trailing_dot: o.flag("allow_trailing_dot", false),
        allow_numeric_tld: o.flag("allow_numeric_tld", false),
        // `options.allow_wildcard === true`: only the boolean counts.
        allow_wildcard: o.get("allow_wildcard") == Some(&Value::Bool(true)),
        ignore_max_length: o.flag("ignore_max_length", false),
    }
}

/// `isFQDN`.
pub fn is_fqdn(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    Ok(validatorjs_rs::is_fqdn(&s, &fqdn_options(&o)))
}
