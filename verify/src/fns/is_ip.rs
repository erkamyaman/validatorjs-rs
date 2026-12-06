use crate::*;

/// The `version` argument of `isIP` (also passed on by `isIPRange`): `Ok(None)` for either
/// version, `Err(false)` for a version validator.js rejects every address for.
pub(crate) fn ip_version(
    options: Option<&Value>,
) -> Result<Result<Option<validatorjs_rs::IpVersion>, bool>, String> {
    let version = match options {
        None => None,
        Some(Value::Null) => {
            return Err(type_error(
                "Cannot read properties of null (reading 'version')",
            ));
        }
        Some(v) if type_of(v) == "object" => Opts::new(Some(v)).get("version"),
        Some(v) => Some(v),
    };
    Ok(
        match version.filter(|v| truthy(v)).map(js_string).as_deref() {
            None => Ok(None),
            Some("4") => Ok(Some(validatorjs_rs::IpVersion::V4)),
            Some("6") => Ok(Some(validatorjs_rs::IpVersion::V6)),
            Some(_) => Err(false),
        },
    )
}

/// `isIP`: `(str, { version })`, or the older `(str, version)`.
pub fn is_ip(ip_address: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&ip_address)?;
    match ip_version(present(&options))? {
        Ok(version) => Ok(validatorjs_rs::is_ip(&s, version)),
        Err(answer) => Ok(answer),
    }
}
