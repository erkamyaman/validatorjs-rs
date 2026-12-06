use crate::*;

/// `isMACAddress`.
pub fn is_mac_address(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    let eui = match o.get("eui").filter(|v| truthy(v)).map(js_string).as_deref() {
        Some("48") => Some(validatorjs_rs::MacEui::Eui48),
        Some("64") => Some(validatorjs_rs::MacEui::Eui64),
        _ => None,
    };
    let options = validatorjs_rs::MacAddressOptions {
        no_separators: o.flag("no_colons", false) || o.flag("no_separators", false),
        eui,
    };
    Ok(validatorjs_rs::is_mac_address(&s, &options))
}
