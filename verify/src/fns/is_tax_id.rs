use crate::*;

/// `isTaxID`.
pub fn is_tax_id(str: Value, locale: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let locale = present(&locale).map_or_else(|| "en-US".to_string(), js_string);
    // `locale in taxIdFormat` also finds `Object.prototype` members, which have no `.test`.
    if OBJECT_PROTOTYPE.contains(&locale.as_str()) {
        return Err(type_error("taxIdFormat[locale].test is not a function"));
    }
    validatorjs_rs::is_tax_id(&s, &locale).map_err(lib_err)
}

const OBJECT_PROTOTYPE: &[&str] = &[
    "__proto__",
    "__defineGetter__",
    "__defineSetter__",
    "__lookupGetter__",
    "__lookupSetter__",
    "constructor",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toLocaleString",
    "toString",
    "valueOf",
];
