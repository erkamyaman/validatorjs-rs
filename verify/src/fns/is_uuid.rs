use crate::*;
use validatorjs_rs::UuidVersion;

/// Whether `key` names a property every plain object inherits from `Object.prototype`, so
/// `key in obj` is true and `obj[key]` is not one of the object's own values.
pub(crate) fn object_prototype_key(key: &str) -> bool {
    matches!(
        key,
        "constructor"
            | "__defineGetter__"
            | "__defineSetter__"
            | "hasOwnProperty"
            | "__lookupGetter__"
            | "__lookupSetter__"
            | "isPrototypeOf"
            | "propertyIsEnumerable"
            | "toString"
            | "valueOf"
            | "__proto__"
            | "toLocaleString"
    )
}

/// `isUUID`: `version` is a number or string key (`1` to `8`, `nil`, `max`, `loose`, `all`),
/// `all` when undefined or null.
pub fn is_uuid(str: Value, version: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let version = match present(&version) {
        None | Some(Value::Null) => UuidVersion::All,
        Some(v) if type_of(v) == "undefined" => UuidVersion::All,
        Some(v) => match js_string(v).as_str() {
            "1" => UuidVersion::V1,
            "2" => UuidVersion::V2,
            "3" => UuidVersion::V3,
            "4" => UuidVersion::V4,
            "5" => UuidVersion::V5,
            "6" => UuidVersion::V6,
            "7" => UuidVersion::V7,
            "8" => UuidVersion::V8,
            "nil" => UuidVersion::Nil,
            "max" => UuidVersion::Max,
            "loose" => UuidVersion::Loose,
            "all" => UuidVersion::All,
            key if object_prototype_key(key) => {
                return Err(type_error("uuid[version].test is not a function"));
            }
            _ => return Ok(false),
        },
    };
    Ok(validatorjs_rs::is_uuid(&s, version))
}
