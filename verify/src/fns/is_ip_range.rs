use crate::*;

/// `isIPRange`.
pub fn is_ip_range(str: Value, version: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    if present(&version).is_some_and(Value::is_null) {
        // `isIP(parts[0], null)` throws once the subnet checks pass.
        let reaches_is_ip = match s.split('/').collect::<Vec<_>>()[..] {
            [_, subnet] => {
                (1..=3).contains(&subnet.len())
                    && subnet.bytes().all(|b| b.is_ascii_digit())
                    && !(subnet.len() > 1 && subnet.starts_with('0'))
            }
            _ => false,
        };
        if !reaches_is_ip {
            return Ok(false);
        }
    }
    match super::is_ip::ip_version(present(&version))? {
        Ok(version) => Ok(validatorjs_rs::is_ip_range(&s, version)),
        Err(answer) => Ok(answer),
    }
}
