use crate::*;
use validatorjs_rs::HostMatcher;

/// A `host_whitelist` or `host_blacklist` value as `checkHost` walks it: by index up to
/// `length`. Entries that are not strings never equal a host; a RegExp reaches the recording
/// as `{}`, so it is read the same way.
pub(crate) fn host_list(v: &Value) -> Vec<HostMatcher> {
    let never = || HostMatcher::Regex {
        pattern: "[]".into(),
        flags: String::new(),
    };
    match v {
        Value::Array(items) => items
            .iter()
            .map(|item| as_js_string(item).map_or_else(never, HostMatcher::Exact))
            .collect(),
        _ => match as_js_string(v) {
            Some(s) => s
                .encode_utf16()
                .map(|u| match char::from_u32(u32::from(u)) {
                    Some(c) => HostMatcher::Exact(c.to_string()),
                    None => never(),
                })
                .collect(),
            None => Vec::new(),
        },
    }
}

/// `isURL`.
pub fn is_url(url: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&url)?;
    let o = Opts::from_arg(&options);
    let fqdn = super::is_fqdn::fqdn_options(&o);
    let protocols = match o.get("protocols") {
        Some(Value::Array(items)) => items.iter().filter_map(as_js_string).collect(),
        Some(_) => Vec::new(),
        None => validatorjs_rs::UrlOptions::default().protocols,
    };
    // `url.length > max_allowed_length` is false for NaN; any length passes a negative bound
    // the same way 0 does, since an empty URL is rejected first.
    let max_len = o.get("max_allowed_length").map_or(2084.0, to_number);
    let options = validatorjs_rs::UrlOptions {
        protocols,
        require_tld: fqdn.require_tld,
        require_protocol: o.flag("require_protocol", false),
        require_host: o.flag("require_host", true),
        require_port: o.flag("require_port", false),
        require_valid_protocol: o.flag("require_valid_protocol", true),
        allow_underscores: fqdn.allow_underscores,
        allow_trailing_dot: fqdn.allow_trailing_dot,
        allow_protocol_relative_urls: o.flag("allow_protocol_relative_urls", false),
        allow_fragments: o.flag("allow_fragments", true),
        allow_query_components: o.flag("allow_query_components", true),
        disallow_auth: o.flag("disallow_auth", false),
        validate_length: o.flag("validate_length", true) && !max_len.is_nan(),
        max_allowed_length: max_len.max(0.0).floor().min(usize::MAX as f64) as usize,
        host_whitelist: o.get("host_whitelist").filter(|v| truthy(v)).map(host_list),
        host_blacklist: o
            .get("host_blacklist")
            .filter(|v| truthy(v))
            .map(host_list)
            .unwrap_or_default(),
        allow_numeric_tld: fqdn.allow_numeric_tld,
        allow_wildcard: fqdn.allow_wildcard,
        ignore_max_length: fqdn.ignore_max_length,
    };
    Ok(validatorjs_rs::is_url(&s, &options))
}
